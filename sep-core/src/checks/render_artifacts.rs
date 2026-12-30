//! 渲染残留物扫描（自 `tools/check_render_artifacts.py` 迁移）。
//!
//! 对构建产物 HTML 检查裸 `**`、字面 `[^`、markdown 链接 `](`、数学哨兵 `@@M`；
//! code／pre／script／style 内容先剔除。产物目录须显式 `--dir`（VitePress 的
//! `.vitepress/dist` 已删除），缺失或空目录不得判绿。

use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static CODE_PRE_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?is)<(code|pre)\b[^>]*>.*?</\1>").unwrap());
static SCRIPT_STYLE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<script\b[^>]*>.*?</script[^>]*>|<style\b[^>]*>.*?</style[^>]*>").unwrap());
/// 数学公式（`$…$`／`$$…$$`）：公式里的 `](`、`**` 是 LaTeX 而非 Markdown 残留。
static MATH_RE: LazyLock<FancyRegex> = LazyLock::new(|| FancyRegex::new(r"(?s)\$\$.*?\$\$|\$[^$\n]+\$").unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
/// 只把“成对的未渲染强调”当残留：`**残留**`、`1**/P**` 命中；刻意保留的字面
/// `(NAT**)`（上游 `\*\*`）没有闭合对，不算残留。
static LIT_STAR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*\*[^\s*][^*\s]*\*\*").unwrap());
/// 完整脚注引用 `[^key]`；裸 `[^` 可能是正文记号。
static RAW_FN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\^[A-Za-z0-9_-]+\]").unwrap());
/// 完整 Markdown 链接 `](目标)`：目标须含路径/锚点/协议字符（`/`、`.`、`:`、`#`），
/// 排除逻辑记号 `](x)` 与含空格的 `](x y)`。
static MD_LINK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\]\([^)\s]*[./:#][^)\s]*\)").unwrap());

fn text_of(path: &Path) -> Result<String, String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("HTML 不可读 {}：{e}", path.display()))?;
    let t = CODE_PRE_RE.replace_all(&raw, " ").to_string();
    let t = SCRIPT_STYLE_RE.replace_all(&t, " ").to_string();
    let t = MATH_RE.replace_all(&t, " ").to_string();
    let t = TAG_RE.replace_all(&t, " ");
    Ok(crate::html_entities::unescape(&t))
}

fn is_excluded(rel: &str, excludes: &[String]) -> bool {
    excludes.iter().any(|ex| {
        let ex = ex.trim_matches('/');
        !ex.is_empty() && (rel == ex || rel.starts_with(&format!("{ex}/")))
    })
}

fn walk_html(dir: &Path, dist: &Path, excludes: &[String], out: &mut Vec<PathBuf>) -> Result<(), String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("目录不可遍历 {}：{e}", dir.display()))?;
    for e in rd {
        let e = e.map_err(|e| format!("目录项不可读 {}：{e}", dir.display()))?;
        let p = e.path();
        let rel = p.strip_prefix(dist).unwrap_or(&p).to_string_lossy().replace('\\', "/");
        if is_excluded(&rel, excludes) {
            continue;
        }
        if p.is_dir() {
            walk_html(&p, dist, excludes, out)?;
        } else if p.extension().is_some_and(|x| x == "html") {
            out.push(p);
        }
    }
    Ok(())
}

/// 扫描 dist 目录；返回 (summary, 是否有残留)。
#[cfg(test)]
pub fn scan(root: &Path, dir: Option<&str>) -> (Value, bool) {
    scan_with_excludes(root, dir, &[])
}

fn scan_error(code: &str, message: String) -> (Value, bool) {
    (
        json!({
            "pages": 0,
            "pages_with_artifacts": 0,
            "kinds": {},
            "error": {"code": code, "message": message},
        }),
        true,
    )
}

/// 扫描产物目录；第二个返回值语义为“是否存在阻断项”（残留或输入错误）。
/// 未给 `--dir`、目录不存在或未扫到 HTML 均为输入错误，不得空集假绿。
pub fn scan_with_excludes(root: &Path, dir: Option<&str>, excludes: &[String]) -> (Value, bool) {
    let Some(dir) = dir else {
        return scan_error(
            "E_INPUT_MISSING",
            "缺少 --dir：请显式指定产物目录（如壳仓 public；.vitepress/dist 已删除）".to_string(),
        );
    };
    let dist = root.join(dir);
    if !dist.is_dir() {
        return scan_error("E_INPUT_MISSING", format!("产物目录不存在: {}", dist.display()));
    }
    let mut files = Vec::new();
    if let Err(e) = walk_html(&dist, &dist, excludes, &mut files) {
        return scan_error("E_WALK", e);
    }
    files.sort();
    if files.is_empty() {
        return scan_error(
            "E_INPUT_EMPTY",
            format!("产物目录无可扫描 HTML（检查 --dir 与 --exclude）: {}", dist.display()),
        );
    }
    let mut by_kind: std::collections::BTreeMap<&str, Vec<(String, usize)>> = std::collections::BTreeMap::new();
    for p in &files {
        let s = match text_of(p) {
            Ok(s) => s,
            Err(e) => return scan_error("E_READ", e),
        };
        let rel = p.strip_prefix(&dist).unwrap_or(p).to_string_lossy().replace('\\', "/");
        for (k, v) in [
            ("literal**", LIT_STAR_RE.find_iter(&s).count()),
            ("raw[^", RAW_FN_RE.find_iter(&s).count()),
            ("md-link](", MD_LINK_RE.find_iter(&s).count()),
            ("sentinel@@M", s.matches("@@M").count()),
        ] {
            if v > 0 {
                by_kind.entry(k).or_default().push((rel.clone(), v));
            }
        }
    }
    let pages_with: std::collections::HashSet<String> = by_kind.values().flatten().map(|(f, _)| f.clone()).collect();
    let pages_with_n = pages_with.len();
    let mut kinds = serde_json::Map::new();
    for (k, mut v) in by_kind {
        v.sort_by_key(|a| std::cmp::Reverse(a.1));
        let total: usize = v.iter().map(|(_, n)| *n).sum();
        let top: Vec<Value> = v.iter().take(8).map(|(f, n)| json!({"file": f, "count": n})).collect();
        kinds.insert(k.to_string(), json!({"pages": v.len(), "total": total, "top": top}));
    }
    let has = !kinds.is_empty();
    (
        json!({
            "pages": files.len(),
            "pages_with_artifacts": pages_with_n,
            "kinds": kinds,
        }),
        has,
    )
}

/// 门禁入口：输入错误映射 `EXIT_INPUT_MISSING`，残留映射 `EXIT_VIOLATION`。
pub fn run(root: &Path, dir: Option<&str>, excludes: &[String]) -> Envelope {
    let (data, has) = scan_with_excludes(root, dir, excludes);
    if let Some(err) = data.get("error") {
        let code = err
            .get("code")
            .and_then(Value::as_str)
            .unwrap_or("E_INPUT_MISSING")
            .to_string();
        let message = err
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("渲染残留扫描输入不可用")
            .to_string();
        return Envelope::new("check.render-artifacts", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error(&code, message)])
            .with_data(data);
    }
    let code = if has { EXIT_VIOLATION } else { EXIT_OK };
    Envelope::new("check.render-artifacts", code).with_data(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_math_before_artifact_scan() {
        let dir = std::env::temp_dir().join(format!("sep-render-math-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let f = dir.join("x.html");
        std::fs::write(
            &f,
            "<p>$[\\lambda x](t)$ 与 $$[\\chi{!}](p)$$</p><p>真残留 ](bad/path)</p>",
        )
        .unwrap();
        let (v, has) = scan(&dir, Some(dir.to_str().unwrap()));
        assert!(has);
        let kinds = &v["kinds"];
        assert_eq!(kinds["md-link]("]["total"], 1, "{kinds}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ignores_intentional_literals_and_logic_notation() {
        let dir = temp_dir("intentional");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("x.html"),
            "<p>(NAT**)</p><p>[∀ x :W x ][∃ y :M y ]( x squeezed y )</p><p>(ibid., 122**)**</p>",
        )
        .unwrap();
        let (v, has) = scan(&dir, Some(dir.to_str().unwrap()));
        assert!(has, "{v}");
        let kinds = &v["kinds"];
        assert!(kinds.get("literal**").is_some(), "成对 ** 仍须命中：{kinds}");
        assert!(kinds.get("md-link](").is_none(), "逻辑记号不应命中：{kinds}");
        assert_eq!(kinds["literal**"]["total"], 1, "{kinds}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn strips_code_and_tags() {
        let dir = std::env::temp_dir().join(format!("sep-render-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let f = dir.join("x.html");
        std::fs::write(&f, "<p>ok</p><code>**</code><p>[^a]</p>").unwrap();
        let (v, has) = scan(&dir, Some(dir.to_str().unwrap()));
        assert!(has);
        assert_eq!(v["pages"], 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn excludes_language_dirs_but_keeps_root_pages() {
        let dir = std::env::temp_dir().join(format!(
            "sep-render-root-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir_all(dir.join("en")).unwrap();
        std::fs::create_dir_all(dir.join("zh")).unwrap();
        std::fs::create_dir_all(dir.join("a")).unwrap();
        std::fs::write(dir.join("index.html"), "<p>root **残留**</p>").unwrap();
        std::fs::write(dir.join("a/ok.html"), "<p>ok</p>").unwrap();
        std::fs::write(dir.join("en/x.html"), "<p>[^en]</p>").unwrap();
        std::fs::write(dir.join("zh/x.html"), "<p>](zh/page)</p>").unwrap();
        let excludes = vec!["en".to_string(), "zh".to_string()];
        let (v, has) = scan_with_excludes(&dir, Some(dir.to_str().unwrap()), &excludes);
        assert!(has);
        assert_eq!(v["pages"], 2, "{v}");
        assert_eq!(v["pages_with_artifacts"], 1);
        assert!(v["kinds"].get("literal**").is_some(), "{v}");
        assert!(v["kinds"].get("raw[^").is_none(), "{v}");
        assert!(v["kinds"].get("md-link](").is_none(), "{v}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sep-render-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn missing_dir_reports_error_instead_of_empty_pass() {
        let root = temp_dir("missing");
        let (v, has) = scan_with_excludes(&root, Some("no-such-dir"), &[]);
        assert!(has, "missing dir must fail, not pass: {v}");
        assert_eq!(v["error"]["code"], "E_INPUT_MISSING");
        assert_eq!(v["pages"], 0);
    }

    #[test]
    fn default_dir_requires_explicit_dir_flag() {
        let root = temp_dir("nodir");
        let (v, has) = scan_with_excludes(&root, None, &[]);
        assert!(has, "missing --dir must fail: {v}");
        assert_eq!(v["error"]["code"], "E_INPUT_MISSING");
    }

    #[test]
    fn empty_dir_is_error_not_green() {
        let dir = temp_dir("empty");
        std::fs::create_dir_all(&dir).unwrap();
        let (v, has) = scan_with_excludes(&dir, Some(dir.to_str().unwrap()), &[]);
        assert!(has, "{v}");
        assert_eq!(v["error"]["code"], "E_INPUT_EMPTY");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unreadable_html_is_error_not_empty_pass() {
        let dir = temp_dir("unreadable");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("bad.html"), [0xff_u8, 0xfe, 0xfd]).unwrap();
        let (v, has) = scan_with_excludes(&dir, Some(dir.to_str().unwrap()), &[]);
        assert!(has, "不可读 HTML 不得按空文本放行: {v}");
        assert_eq!(v["error"]["code"], "E_READ", "{v}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn walk_html_reports_directory_read_errors() {
        let dir = temp_dir("walkerr");
        let missing = dir.join("no-such-subdir");
        let mut out = Vec::new();
        let err = walk_html(&missing, &dir, &[], &mut out).expect_err("目录不可遍历须报错");
        assert!(err.contains("目录不可遍历"), "{err}");
    }

    #[test]
    fn run_maps_input_errors_and_clean_scan_ok() {
        let root = temp_dir("run-root");
        let missing = run(&root, None, &[]);
        assert_eq!(missing.exit_code, EXIT_INPUT_MISSING);
        assert!(!missing.errors.is_empty());

        let clean = temp_dir("run-clean");
        std::fs::create_dir_all(&clean).unwrap();
        std::fs::write(clean.join("x.html"), "<p>ok</p>").unwrap();
        let env = run(&root, Some(clean.to_str().unwrap()), &[]);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.data);
        assert_eq!(env.data["pages"], 1);
        assert!(env.data.get("error").is_none(), "{:?}", env.data);

        std::fs::write(clean.join("x.html"), "<p>**残留**</p>").unwrap();
        let bad = run(&root, Some(clean.to_str().unwrap()), &[]);
        assert_eq!(bad.exit_code, EXIT_VIOLATION, "{:?}", bad.data);
        let _ = std::fs::remove_dir_all(&clean);
    }
}
