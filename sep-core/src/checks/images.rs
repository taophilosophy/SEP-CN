//! 图片引用检查（自 `tools/check_images.py` 迁移，rules/01 图片条款、ADR-0115 两套制）。
//!
//! 悬空引用、大小写不符、未本地化外链、站点绝对路径、镜像资产对账、中文引用基座。
//! `--gate`：悬空／大小写／外链／镜像缺失／镜像不一致／html 独有资产／中文基座任一 >0 退出 1；
//! `en/assets` 或 `html` 缺位时对账显式报错并硬拦（fail-closed）。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

static MD_IMG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"!\[(?:[^\[\]]|\[[^\[\]]*\])*\]\(\s*([^)\s]+)").unwrap());
static MD_REF_DEF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^\s*\[([^\]]+)\]:\s*(?:<([^>]+)>|(\S+))"#).unwrap());
static MD_REF_IMG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"!\[((?:[^\[\]]|\[[^\[\]]*\])*)\]\[([^\]]*)\]").unwrap());
static MD_SHORT_REF_IMG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"!\[([^\[\]]+)\]").unwrap());
static HTML_IMG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)<img[^>]*\bsrc=["']([^"']+)["']"#).unwrap());
static HTML_SRCSET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<(?:img|source)\b[^>]*\bsrcset=["']([^"']+)["']"#).unwrap());
static LINK_IMG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\]\(\s*([^)\s]+\.(?:png|jpe?g|gif|svg|webp|bmp))(?:\s|\))").unwrap());
static REMOTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(https?:|data:|mailto:|ftp:|//)").unwrap());
static ABS_PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/").unwrap());
static INLINE_CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").unwrap());

const SKIP_DIRS: [&str; 15] = [
    ".git",
    ".gitbook",
    "node_modules",
    "script",
    "state",
    ".zcode",
    ".vitepress",
    "public",
    "dist",
    "en",
    "html",
    ".mimosa",
    ".screenshots",
    "target",
    "sep-core",
];
const IMG_EXT: [&str; 7] = [".png", ".jpg", ".jpeg", ".gif", ".svg", ".webp", ".bmp"];
/// 中文图片引用的唯一基座（ADR-0115：根 assets 已注销，en/assets 是唯一派生库）。
const ZH_IMG_BASE: &str = "../../en/assets/";

fn walk_md(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            let name = p
                .file_name()
                .map(|x| x.to_string_lossy().to_string())
                .unwrap_or_default();
            if !SKIP_DIRS.contains(&name.as_str()) {
                walk_md(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "md") {
            out.push(p);
        }
    }
}

fn is_img(p: &Path) -> bool {
    let name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    IMG_EXT.iter().any(|ext| name.ends_with(ext))
}

fn walk_images(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.filter_map(|e| e.ok()) {
        let p = e.path();
        if p.is_dir() {
            walk_images(&p, out);
        } else if is_img(&p) {
            out.push(p);
        }
    }
}

fn norm(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                // 保留前导 `..`：`--root ..` 等相对根下引用 `../../en/assets/…`
                // 时，空串 pop 会静默丢掉上跳，导致全部解析成 cwd 相对路径（假悬空）。
                if matches!(out.components().next_back(), Some(Component::Normal(_))) {
                    out.pop();
                } else {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn norm_ref_label(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

fn iter_refs(text: &str) -> Vec<(String, &'static str)> {
    let mut out = Vec::new();
    // 先收集引用式图片定义（`[label]: target`），跨行解析需全文件可见。
    let mut defs: BTreeMap<String, String> = BTreeMap::new();
    let mut fence = false;
    for raw in text.split('\n') {
        let s = raw.trim();
        if s.starts_with("```") || s.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let line = INLINE_CODE.replace_all(raw, "").to_string();
        if let Some(c) = MD_REF_DEF.captures(&line) {
            let label = norm_ref_label(c.get(1).map_or("", |m| m.as_str()));
            let dest = c.get(2).or_else(|| c.get(3)).map_or("", |m| m.as_str());
            if !label.is_empty() && !label.starts_with('^') && !dest.is_empty() {
                defs.entry(label).or_insert_with(|| dest.to_string());
            }
        }
    }
    fence = false;
    for raw in text.split('\n') {
        let s = raw.trim();
        if s.starts_with("```") || s.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let line = INLINE_CODE.replace_all(raw, "").to_string();
        for m in MD_IMG.captures_iter(&line) {
            if let Some(g) = m.get(1) {
                out.push((g.as_str().to_string(), "img"));
            }
        }
        for m in MD_REF_IMG.captures_iter(&line) {
            let alt = m.get(1).map_or("", |x| x.as_str());
            let label = m.get(2).map_or("", |x| x.as_str());
            let key = norm_ref_label(if label.trim().is_empty() { alt } else { label });
            if let Some(dest) = defs.get(&key) {
                out.push((dest.clone(), "img"));
            }
        }
        for m in MD_SHORT_REF_IMG.captures_iter(&line) {
            let end = m.get(0).map_or(0, |x| x.end());
            let next = line[end..].chars().next();
            if matches!(next, Some('(' | '[' | ':')) {
                continue;
            }
            let key = norm_ref_label(m.get(1).map_or("", |x| x.as_str()));
            if let Some(dest) = defs.get(&key) {
                out.push((dest.clone(), "img"));
            }
        }
        for m in HTML_IMG.captures_iter(&line) {
            if let Some(g) = m.get(1) {
                out.push((g.as_str().to_string(), "html"));
            }
        }
        for m in HTML_SRCSET.captures_iter(&line) {
            if let Some(g) = m.get(1) {
                for cand in g.as_str().split(',') {
                    if let Some(url) = cand.split_whitespace().next()
                        && !url.is_empty()
                    {
                        out.push((url.to_string(), "html"));
                    }
                }
            }
        }
        for m in LINK_IMG.captures_iter(&line) {
            if let Some(g) = m.get(1) {
                let url = g.as_str();
                // 仅把资源路径本身以图片扩展名结尾的链接当图片；跳过
                // 形如 `https://wiki/Page#/media/File:X.jpg` 的页面链接（片段里的文件名）。
                let path = url.split('#').next().unwrap_or(url).to_ascii_lowercase();
                if IMG_EXT.iter().any(|ext| path.ends_with(ext)) {
                    out.push((url.to_string(), "link"));
                }
            }
        }
    }
    out
}

fn exact_exists(target: &Path) -> bool {
    if !target.is_file() {
        return false;
    }
    let (Some(dir), Some(base)) = (target.parent(), target.file_name()) else {
        return false;
    };
    let base = base.to_string_lossy().to_string();
    std::fs::read_dir(dir)
        .ok()
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .any(|e| e.file_name().to_string_lossy() == base)
        })
        .unwrap_or(false)
}

fn case_hit(target: &Path) -> Option<PathBuf> {
    let (dir, base) = (target.parent()?, target.file_name()?.to_string_lossy().to_lowercase());
    let rd = std::fs::read_dir(dir).ok()?;
    for e in rd.filter_map(|e| e.ok()) {
        if e.file_name().to_string_lossy().to_lowercase() == base {
            return Some(e.path());
        }
    }
    None
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

fn sha256(path: &Path) -> Option<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).ok()?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Some(crate::hex_lower(h.finalize()))
}

#[derive(Default)]
struct Mirror {
    orphan: Vec<(String, String)>,
    mismatch: Vec<(String, String)>,
    html_only: Vec<(String, String)>,
    skipped: bool,
}

/// en/assets 与 html 包内图片对账（ADR-0115）。
fn mirror_assets(root: &Path) -> Mirror {
    let en_root = root.join("en").join("assets");
    let html_root = root.join("html");
    if !en_root.is_dir() || !html_root.is_dir() {
        return Mirror {
            skipped: true,
            ..Mirror::default()
        };
    }
    let mut en_list = Vec::new();
    walk_images(&en_root, &mut en_list);
    let mut en_files: BTreeMap<String, PathBuf> = BTreeMap::new();
    for p in &en_list {
        en_files.insert(rel(&en_root, p), p.clone());
    }
    let mut m = Mirror::default();
    for (r, full) in &en_files {
        let html_full = html_root.join(r);
        if !html_full.is_file() {
            m.orphan.push((r.clone(), "html 无对应".into()));
            continue;
        }
        let (a, b) = (
            std::fs::metadata(full).map(|x| x.len()),
            std::fs::metadata(&html_full).map(|x| x.len()),
        );
        match (a, b) {
            (Ok(x), Ok(y)) if x != y => m.mismatch.push((r.clone(), format!("大小 {x}≠{y}"))),
            _ => match (sha256(full), sha256(&html_full)) {
                (Some(x), Some(y)) if x == y => {}
                (Some(_), Some(_)) => m.mismatch.push((r.clone(), "sha256 不一致".into())),
                (x, y) => m.mismatch.push((
                    r.clone(),
                    format!("sha256 读取失败（en={}, html={}）", x.is_some(), y.is_some()),
                )),
            },
        }
    }
    let mut html_list = Vec::new();
    walk_images(&html_root, &mut html_list);
    for p in &html_list {
        let r = rel(&html_root, p);
        let cand = r.strip_prefix("assets/").unwrap_or(&r).to_string();
        if !en_files.contains_key(&cand) {
            m.html_only.push((r, cand));
        }
    }
    m.html_only.sort();
    m
}

struct Report {
    md_files: usize,
    readable: usize,
    unreadable: Vec<String>,
    dangling: Vec<(String, String)>,
    case: Vec<(String, String, String)>,
    remote: Vec<(String, String)>,
    absolute: Vec<(String, String)>,
    zh_base_bad: Vec<(String, String)>,
    mirror: Mirror,
}

fn scan(root: &Path) -> Report {
    let mut md_files = Vec::new();
    walk_md(root, &mut md_files);
    let mut dangling = Vec::new();
    let mut case = Vec::new();
    let mut remote = Vec::new();
    let mut absolute = Vec::new();
    let mut zh_base_bad = Vec::new();
    let mut unreadable = Vec::new();
    let mut readable = 0usize;
    for path in &md_files {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(_) => {
                unreadable.push(rel(root, path));
                continue;
            }
        };
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        let rel_md = rel(root, path);
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for (r, _) in iter_refs(text) {
            if !seen.insert(r.clone()) || r.starts_with('#') {
                continue;
            }
            if rel_md.starts_with("zh/")
                && !(REMOTE.is_match(&r) || ABS_PATH.is_match(&r))
                && !r.starts_with(ZH_IMG_BASE)
            {
                zh_base_bad.push((rel_md.clone(), r.clone()));
            }
            if REMOTE.is_match(&r) {
                remote.push((rel_md.clone(), r));
                continue;
            }
            if ABS_PATH.is_match(&r) {
                absolute.push((rel_md.clone(), r));
                continue;
            }
            let clean = r.split('#').next().unwrap_or(&r);
            let target = norm(&path.parent().unwrap_or(root).join(clean));
            if exact_exists(&target) {
                readable += 1;
                continue;
            }
            let rel_target = rel(root, &target);
            if let Some(hit) = case_hit(&target) {
                case.push((rel_md.clone(), r, rel(root, &hit)));
            } else {
                let _ = rel_target;
                dangling.push((rel_md.clone(), r));
            }
        }
    }
    zh_base_bad.sort();
    zh_base_bad.dedup();
    unreadable.sort();
    Report {
        md_files: md_files.len(),
        readable,
        unreadable,
        dangling,
        case,
        remote,
        absolute,
        zh_base_bad,
        mirror: mirror_assets(root),
    }
}

fn render(res: &Report) -> String {
    let mut out = vec!["# 图片检查报告".to_string(), String::new()];
    out.push(format!(
        "扫描 md {} 个；可解析本地引用 {} 条；悬空 {}、大小写不符 {}、外部地址 {}、站点绝对路径 {}；镜像资产：en 无 html 对应 {}、字节不一致 {}、html 未镜像 {}；中文基座违规 {}。",
        res.md_files,
        res.readable,
        res.dangling.len(),
        res.case.len(),
        res.remote.len(),
        res.absolute.len(),
        res.mirror.orphan.len(),
        res.mirror.mismatch.len(),
        res.mirror.html_only.len(),
        res.zh_base_bad.len()
    ));
    if res.mirror.skipped {
        out.push(String::new());
        out.push("镜像资产对账已跳过（en/assets 或 html 目录缺位，稀疏检出）。".into());
    }
    if !res.dangling.is_empty() {
        out.push(String::new());
        out.push("## 悬空引用（引用的图片文件不存在）".into());
        for (a, b) in &res.dangling {
            out.push(format!("| {a} | `{b}` |"));
        }
    }
    if !res.case.is_empty() {
        out.push(String::new());
        out.push("## 大小写不符（Linux CI 会 404）".into());
        for (a, b, c) in &res.case {
            out.push(format!("| {a} | `{b}` | `{c}` |"));
        }
    }
    if !res.remote.is_empty() {
        out.push(String::new());
        out.push("## 未本地化（外部地址）".into());
        for (a, b) in &res.remote {
            out.push(format!("| {a} | `{b}` |"));
        }
    }
    if !res.absolute.is_empty() {
        out.push(String::new());
        out.push("## 站点绝对路径（`/...`，告警）".into());
        for (a, b) in &res.absolute {
            out.push(format!("| {a} | `{b}` |"));
        }
    }
    if !res.zh_base_bad.is_empty() {
        out.push(String::new());
        out.push("## 中文图片引用基座违规（应为 `../../en/assets/`，ADR-0115）".into());
        for (a, b) in &res.zh_base_bad {
            out.push(format!("| {a} | `{b}` |"));
        }
    }
    if !res.mirror.orphan.is_empty() {
        out.push(String::new());
        out.push("## 镜像资产缺失 html 对应（`en/assets` 有、`html` 无）".into());
        for (a, b) in &res.mirror.orphan {
            out.push(format!("| `{a}` | {b} |"));
        }
    }
    if !res.mirror.mismatch.is_empty() {
        out.push(String::new());
        out.push("## 镜像资产字节不一致（同名文件 sha256 不同）".into());
        for (a, b) in &res.mirror.mismatch {
            out.push(format!("| `{a}` | {b} |"));
        }
    }
    if !res.mirror.html_only.is_empty() {
        out.push(String::new());
        out.push("## html 包内资产未镜像（硬拦）".into());
        for (a, b) in &res.mirror.html_only {
            out.push(format!("| `{a}` | `{b}` |"));
        }
    }
    out.join("\n").trim_end().to_string() + "\n"
}

pub fn run(root: &Path, gate: bool, out: Option<&str>) -> Envelope {
    let res = scan(root);
    let hard = !res.dangling.is_empty()
        || !res.case.is_empty()
        || !res.remote.is_empty()
        || !res.mirror.orphan.is_empty()
        || !res.mirror.mismatch.is_empty()
        || !res.mirror.html_only.is_empty()
        || !res.zh_base_bad.is_empty()
        || !res.unreadable.is_empty()
        || res.mirror.skipped;
    let hard_n = res.dangling.len()
        + res.case.len()
        + res.remote.len()
        + res.mirror.orphan.len()
        + res.mirror.mismatch.len()
        + res.mirror.html_only.len()
        + res.zh_base_bad.len()
        + res.unreadable.len();
    let total = hard_n + res.absolute.len();
    // 默认只读：仅显式 `--out` 才写／删报告（089 SEP-022）。
    let out_path = out
        .map(|x| root.join(x))
        .unwrap_or_else(|| root.join("state").join("image-report.md"));
    let mut written = false;
    if out.is_some() && !crate::golden::replaying() {
        if total > 0 {
            if let Some(parent) = out_path.parent()
                && let Err(e) = std::fs::create_dir_all(parent)
            {
                return Envelope::new("check.images", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                    "E_WRITE",
                    format!("建报告目录失败 {}：{e}", parent.display()),
                )]);
            }
            if let Err(e) = crate::atomic_file::write_atomic_str(&out_path, &render(&res)) {
                return Envelope::new("check.images", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                    "E_WRITE",
                    format!("写图片报告失败 {}：{e}", out_path.display()),
                )]);
            }
            written = true;
        } else if out_path.is_file()
            && let Err(e) = std::fs::remove_file(&out_path)
        {
            return Envelope::new("check.images", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_WRITE",
                format!("删旧图片报告失败 {}：{e}", out_path.display()),
            )]);
        }
    }
    let code = if gate && hard { EXIT_VIOLATION } else { EXIT_OK };
    let mut data = json!({
        "md_files": res.md_files,
        "readable": res.readable,
        "dangling": res.dangling,
        "case": res.case,
        "remote": res.remote,
        "absolute": res.absolute,
        "zh_base_bad": res.zh_base_bad,
        "asset_orphan": res.mirror.orphan,
        "asset_mismatch": res.mirror.mismatch,
        "html_only": res.mirror.html_only,
        "mirror_skipped": res.mirror.skipped,
        "report": out_path.to_string_lossy(),
        "report_written": written,
    });
    if !res.unreadable.is_empty() {
        data["unreadable"] = json!(res.unreadable);
    }
    Envelope::new("check.images", code).with_data(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    // 073-A3.1：对齐 `test_check_images.py` 的引用提取组。

    #[test]
    fn md_image_extracted() {
        // md 图片同时会被 LINK_IMG 命中（与 Python 同），只断言 img 通道存在。
        let refs = iter_refs("![图](../assets/a.png)");
        assert!(
            refs.iter().any(|(p, k)| p == "../assets/a.png" && *k == "img"),
            "{refs:?}"
        );
    }

    #[test]
    fn html_img_extracted() {
        let refs = iter_refs("<img src=\"x.png\" alt=\"x\">");
        assert_eq!(refs, vec![("x.png".to_string(), "html")]);
    }

    #[test]
    fn link_to_image_extracted() {
        let refs = iter_refs("[见图](pic.svg)");
        assert_eq!(refs, vec![("pic.svg".to_string(), "link")]);
    }

    #[test]
    fn link_to_page_with_image_fragment_is_not_an_image() {
        let refs =
            iter_refs("[公域](https://en.wikipedia.org/wiki/Haboku_sansui#/media/File:Sesshu-Haboku-Sansui.jpg)");
        assert!(refs.is_empty(), "{refs:?}");
    }

    #[test]
    fn code_fence_ignored() {
        let refs = iter_refs("```\n![图](a.png)\n```");
        assert!(refs.is_empty(), "{refs:?}");
    }

    #[test]
    fn inline_code_ignored() {
        let refs = iter_refs("行内 `![图](a.png)` 代码。");
        assert!(refs.is_empty(), "{refs:?}");
    }

    #[test]
    fn reference_style_and_shortcut_images_extracted() {
        let refs = iter_refs(
            "![图][pic]\n\n![Other][]\n\n![Short]\n\n[pic]: assets/p.png\n[other]: <assets/o.png>\n[short]: assets/s.png\n",
        );
        let imgs: Vec<&str> = refs
            .iter()
            .filter(|(_, k)| *k == "img")
            .map(|(p, _)| p.as_str())
            .collect();
        assert!(imgs.contains(&"assets/p.png"), "{refs:?}");
        assert!(imgs.contains(&"assets/o.png"), "{refs:?}");
        assert!(imgs.contains(&"assets/s.png"), "{refs:?}");
    }

    #[test]
    fn srcset_variants_extracted() {
        let refs =
            iter_refs("<img src=\"a.png\" srcset=\"b.png 1x, c.png 2x\" alt=\"x\">\n<source srcset=\"d.png 2x\">");
        let imgs: Vec<&str> = refs
            .iter()
            .filter(|(_, k)| *k == "html")
            .map(|(p, _)| p.as_str())
            .collect();
        for want in ["a.png", "b.png", "c.png", "d.png"] {
            assert!(imgs.contains(&want), "缺 {want}: {refs:?}");
        }
    }

    fn unique(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-img-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
        std::fs::write(p, content).expect("write");
    }

    #[test]
    fn norm_and_is_img_helpers() {
        let p = Path::new("a/../b/c.png");
        assert_eq!(norm(p), PathBuf::from("b/c.png"));
        // 相对根：前导 `..` 必须保留（--root .. 下 `../../en/assets/…` 判例）
        assert_eq!(
            norm(Path::new("../zh/i/../../en/assets/a/b.png")),
            PathBuf::from("../en/assets/a/b.png")
        );
        assert!(is_img(Path::new("X.PNG")));
        assert!(!is_img(Path::new("x.txt")));
        assert_eq!(rel(Path::new("/r"), Path::new("/r/a/b")), "a/b");
    }

    #[test]
    fn exact_exists_distinguishes_case() {
        let root = unique("case");
        write(&root, "dir/Img.png", "x");
        assert!(exact_exists(&root.join("dir/Img.png")));
        assert!(!exact_exists(&root.join("dir/img.png")));
        assert_eq!(
            case_hit(&root.join("dir/img.png")).map(|p| rel(&root, &p)),
            Some("dir/Img.png".to_string())
        );
        assert!(case_hit(&root.join("nope/x.png")).is_none());
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn walk_md_skips_cache_and_build_dirs() {
        let root = unique("walk-skip");
        write(&root, "zh/a/doc.md", "x");
        write(&root, "rules/b.md", "x");
        write(&root, ".mimosa/cache.md", "x");
        write(&root, "specs/p/.mimosa/nested.md", "x");
        write(&root, "specs/q/target/build.md", "x");
        write(&root, "sep-core/target/doc.md", "x");
        write(&root, "sep-core/README.md", "x");
        write(&root, ".screenshots/shot.md", "x");
        let mut out = Vec::new();
        walk_md(&root, &mut out);
        let rels: Vec<String> = out.iter().map(|p| rel(&root, p)).collect();
        assert_eq!(
            rels,
            vec!["rules/b.md".to_string(), "zh/a/doc.md".to_string()],
            "缓存／构建目录不得遍历"
        );
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn mirror_assets_flags_orphan_mismatch_and_html_only() {
        let root = unique("mirror");
        write(&root, "en/assets/demo/a.png", "same");
        write(&root, "html/demo/a.png", "same");
        write(&root, "en/assets/demo/orphan.png", "x");
        write(&root, "html/demo/mismatch.png", "aaaa");
        write(&root, "en/assets/demo/mismatch.png", "bbbb");
        write(&root, "html/demo/only.png", "x");
        let m = mirror_assets(&root);
        assert_eq!(
            m.orphan,
            vec![("demo/orphan.png".to_string(), "html 无对应".to_string())]
        );
        assert!(m.mismatch.iter().any(|(r, _)| r == "demo/mismatch.png"));
        assert!(m.html_only.iter().any(|(r, _)| r == "demo/only.png"));
        // 缺 en/assets → skipped
        let empty = unique("skip");
        std::fs::create_dir_all(empty.join("html")).expect("html");
        let m = mirror_assets(&empty);
        assert!(m.skipped);
        std::fs::remove_dir_all(&empty).ok();
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn scan_and_run_gate_detects_dangling_and_zh_base() {
        let root = unique("run");
        write(&root, "zh/z/demo.md", "![图](../../assets/demo/a.png)\n");
        write(&root, "zh/z/missing.md", "![图](../../en/assets/demo/none.png)\n");
        write(&root, "zh/z/good.md", "![图](../../en/assets/demo/a.png)\n");
        write(&root, "assets/demo/a.png", "x");
        write(&root, "en/assets/demo/a.png", "x");
        let res = scan(&root);
        assert_eq!(res.zh_base_bad.len(), 1);
        assert_eq!(res.dangling.len(), 1);
        // demo.md 的旧基座引用本身指向存在的 assets 文件 → 计入可解析；基座违规单列
        assert_eq!(res.readable, 2);
        let env = run(&root, true, None);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert!(!root.join("state/image-report.md").exists(), "默认只读不得写报告");
        let env = run(&root, true, Some("state/image-report.md"));
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert!(root.join("state/image-report.md").is_file(), "显式 --out 才写报告");
        // 无违规时默认不动旧报告；显式 --out 才删除旧报告
        let clean = unique("clean");
        write(&clean, "zh/z/good.md", "![图](../../en/assets/demo/a.png)\n");
        write(&clean, "en/assets/demo/a.png", "x");
        write(&clean, "html/demo/a.png", "x");
        write(&clean, "state/image-report.md", "old");
        let env = run(&clean, true, None);
        assert_eq!(env.exit_code, EXIT_OK);
        assert!(clean.join("state/image-report.md").exists(), "默认只读不得删旧报告");
        let env = run(&clean, true, Some("state/image-report.md"));
        assert_eq!(env.exit_code, EXIT_OK);
        assert!(!clean.join("state/image-report.md").exists());
        std::fs::remove_dir_all(&clean).expect("cleanup");
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn link_kind_remote_and_absolute_images_are_reported() {
        let root = unique("link-refs");
        std::fs::create_dir_all(root.join("en/assets")).expect("en assets");
        std::fs::create_dir_all(root.join("html")).expect("html");
        write(
            &root,
            "docs/a.md",
            "[外链](https://example.com/pic.png)\n[绝对](/assets/pic.png)\n",
        );
        let res = scan(&root);
        assert_eq!(
            res.remote,
            vec![("docs/a.md".to_string(), "https://example.com/pic.png".to_string())]
        );
        assert_eq!(
            res.absolute,
            vec![("docs/a.md".to_string(), "/assets/pic.png".to_string())]
        );
        assert!(res.dangling.is_empty());
        let env = run(&root, true, None);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "远端图片链接必须硬拦");
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn html_only_is_hard_in_gate() {
        let root = unique("html-only-hard");
        write(&root, "en/assets/demo/a.png", "same");
        write(&root, "html/demo/a.png", "same");
        write(&root, "html/demo/only.png", "x");
        let res = scan(&root);
        assert_eq!(
            res.mirror.html_only,
            vec![("demo/only.png".to_string(), "demo/only.png".to_string())]
        );
        let env = run(&root, true, None);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "html 独有资产必须入硬门");
        assert_eq!(
            env.data.get("html_only").and_then(|v| v.as_array()).map(|a| a.len()),
            Some(1)
        );
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn missing_en_assets_is_fail_closed_and_keeps_dangling_refs() {
        let root = unique("no-assets");
        write(&root, "zh/z/demo.md", "![missing](../../en/assets/z/none.png)\n");
        let res = scan(&root);
        assert!(res.mirror.skipped);
        assert_eq!(
            res.dangling,
            vec![("zh/z/demo.md".to_string(), "../../en/assets/z/none.png".to_string())]
        );
        let env = run(&root, true, None);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        std::fs::remove_dir_all(&root).expect("cleanup");
    }
}
