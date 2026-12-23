//! SEP-CN Zola 试点暂存器。
//!
//! 只读 `zh/`、`en/`，把页面写入独立的 Zola `content/` 目录：
//! - 注入 TOML front matter（title / template / lang / pair / source）；
//! - 把相对 `.md` 链接改写为 Zola 的 `@/...` 形式；
//! - 把 `^{...}` / `_{...}` 转为 `<sup>` / `<sub>`；
//! - `README.md` 映射为 section 的 `_index.md`。
//!
//! 源文件不改。生成目录应放在仓库外（试点用 `%TEMP%`）。

use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(Default)]
struct Stats {
    pages: usize,
    sections: usize,
    bytes_in: u64,
    md_links: usize,
    rewritten: usize,
    unresolved: usize,
    sup: usize,
    sub: usize,
    skipped: usize,
}

struct Args {
    repo: PathBuf,
    out: PathBuf,
    only: Vec<String>,
}

struct Counts {
    md_links: usize,
    rewritten: usize,
    unresolved: usize,
    sup: usize,
    sub: usize,
}

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("stager: {e}");
            std::process::exit(2);
        }
    };
    if let Err(e) = run(&args) {
        eprintln!("stager: {e}");
        std::process::exit(1);
    }
}

fn parse_args() -> Result<Args, String> {
    let mut repo = PathBuf::from(".");
    let mut out = PathBuf::from("content");
    let mut only = Vec::new();
    let mut it = env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--repo" => {
                repo = it.next().ok_or("--repo 缺少参数")?.into();
            }
            "--out" => {
                out = it.next().ok_or("--out 缺少参数")?.into();
            }
            "--only" => {
                only.push(it.next().ok_or("--only 缺少参数")?.replace('\\', "/"));
            }
            "-h" | "--help" => {
                println!("用法: stager --repo <仓库根> --out <content 目录> [--only <相对路径> ...]");
                std::process::exit(0);
            }
            other => return Err(format!("未知参数: {other}")),
        }
    }
    Ok(Args { repo, out, only })
}

fn run(args: &Args) -> Result<(), String> {
    if !args.repo.join("zh").is_dir() && !args.repo.join("en").is_dir() {
        return Err(format!("{} 下找不到 zh/ 或 en/", args.repo.display()));
    }
    fs::create_dir_all(&args.out).map_err(|e| format!("创建输出目录失败: {e}"))?;
    write_root_index(&args.out)?;

    let mut stats = Stats::default();
    let rewrite_links = args.only.is_empty();

    for lang in ["en", "zh"] {
        let lang_root = args.repo.join(lang);
        if !lang_root.is_dir() {
            continue;
        }
        let out_lang = args.out.join(lang);
        fs::create_dir_all(&out_lang).map_err(|e| format!("创建 {lang} 输出目录失败: {e}"))?;
        write_section_index(&out_lang, lang)?;
        stats.sections += 1;
        walk_dir(&lang_root, &lang_root, args, lang, rewrite_links, &mut stats)?;
    }

    println!("pages={}", stats.pages);
    println!("sections={}", stats.sections);
    println!("bytes_in={}", stats.bytes_in);
    println!("md_links={}", stats.md_links);
    println!("rewritten={}", stats.rewritten);
    println!("unresolved={}", stats.unresolved);
    println!("sup={}", stats.sup);
    println!("sub={}", stats.sub);
    println!("skipped={}", stats.skipped);
    Ok(())
}

fn write_root_index(out: &Path) -> Result<(), String> {
    let body = "+++\ntitle = \"SEP-CN Zola pilot\"\ntemplate = \"index.html\"\n+++\n\nZola 试点首页。\n";
    fs::write(out.join("_index.md"), body).map_err(|e| format!("写根 _index.md 失败: {e}"))
}

fn write_section_index(out_lang: &Path, lang: &str) -> Result<(), String> {
    let title = if lang == "en" { "English" } else { "中文" };
    let body =
        format!("+++\ntitle = \"{title}\"\ntemplate = \"section.html\"\nrender = false\nsort_by = \"none\"\n+++\n");
    fs::write(out_lang.join("_index.md"), body).map_err(|e| format!("写 {lang}/_index.md 失败: {e}"))
}

fn walk_dir(
    dir: &Path,
    root: &Path,
    args: &Args,
    lang: &str,
    rewrite_links: bool,
    stats: &mut Stats,
) -> Result<(), String> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| format!("读目录 {} 失败: {e}", dir.display()))?
        .filter_map(|e| e.ok())
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|e| format!("取文件类型 {} 失败: {e}", path.display()))?;
        if file_type.is_dir() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name == "assets" || name.starts_with('.') {
                continue;
            }
            walk_dir(&path, root, args, lang, rewrite_links, stats)?;
            continue;
        }
        if path.extension().and_then(|s| s.to_str()) != Some("md") {
            continue;
        }
        let rel_from_root = match path.strip_prefix(root) {
            Ok(p) => p.to_path_buf(),
            Err(_) => continue,
        };
        let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if file_name.starts_with("SUMMARY") {
            stats.skipped += 1;
            continue;
        }
        let full_rel = format!("{}/{}", lang, rel_from_root.to_string_lossy().replace('\\', "/"));
        if !args.only.is_empty() && !args.only.iter().any(|p| p == &full_rel) {
            continue;
        }
        if let Err(e) = stage_page(&path, &rel_from_root, &full_rel, lang, args, rewrite_links, stats) {
            eprintln!("warn: {full_rel}: {e}");
            stats.skipped += 1;
        }
    }
    Ok(())
}

fn stage_page(
    src: &Path,
    rel_from_root: &Path,
    full_rel: &str,
    lang: &str,
    args: &Args,
    rewrite_links: bool,
    stats: &mut Stats,
) -> Result<(), String> {
    let raw = fs::read_to_string(src).map_err(|e| format!("读文件失败: {e}"))?;
    let raw = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    stats.bytes_in += raw.len() as u64;

    let (fm_title, body) = split_front_matter(raw);
    let title = fm_title
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| first_h1(body).unwrap_or_else(|| stem(src)));

    let is_readme = src.file_name().and_then(|s| s.to_str()) == Some("README.md");
    let staged_rel = if is_readme {
        let parent = rel_from_root.parent().unwrap_or(Path::new(""));
        parent.join("_index.md")
    } else {
        rel_from_root.to_path_buf()
    };
    let staged_abs = args.out.join(lang).join(&staged_rel);
    if let Some(parent) = staged_abs.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建目录 {} 失败: {e}", parent.display()))?;
    }

    let pair = if args.only.is_empty() {
        pair_path(lang, rel_from_root, &args.repo).unwrap_or_default()
    } else {
        String::new()
    };
    let (body_out, counts) = transform(body, full_rel, &args.repo, rewrite_links);

    let mut out = String::with_capacity(body_out.len() + 256);
    out.push_str("+++\n");
    out.push_str(&format!("title = {}\n", toml_string(&title)));
    if is_readme {
        out.push_str("template = \"section.html\"\nrender = false\nsort_by = \"none\"\n");
    } else {
        out.push_str("template = \"page.html\"\n");
    }
    out.push_str("\n[extra]\n");
    out.push_str(&format!("lang = {}\n", toml_string(lang)));
    out.push_str(&format!("pair = {}\n", toml_string(&pair)));
    out.push_str(&format!("source = {}\n", toml_string(full_rel)));
    out.push_str("+++\n\n");
    out.push_str(&body_out);
    if !body_out.ends_with('\n') {
        out.push('\n');
    }

    fs::write(&staged_abs, out).map_err(|e| format!("写 {} 失败: {e}", staged_abs.display()))?;
    if is_readme {
        stats.sections += 1;
    } else {
        stats.pages += 1;
    }
    stats.md_links += counts.md_links;
    stats.rewritten += counts.rewritten;
    stats.unresolved += counts.unresolved;
    stats.sup += counts.sup;
    stats.sub += counts.sub;
    Ok(())
}

fn pair_path(lang: &str, rel: &Path, repo: &Path) -> Option<String> {
    let other = if lang == "en" { "zh" } else { "en" };
    let candidate = repo.join(other).join(rel);
    if candidate.is_file() {
        Some(format!("{}/{}", other, rel.to_string_lossy().replace('\\', "/")))
    } else {
        None
    }
}

fn split_front_matter(raw: &str) -> (Option<String>, &str) {
    if !raw.starts_with("---") {
        return (None, raw);
    }
    if let Some(pos) = raw[3..].find("\n---") {
        let fm = &raw[3..3 + pos];
        let after = &raw[3 + pos + 4..];
        let after = after.strip_prefix('\n').unwrap_or(after);
        let title = fm.lines().find_map(|line| {
            let line = line.trim();
            line.strip_prefix("title:")
                .map(|v| v.trim().trim_matches('"').trim_matches('\'').to_string())
        });
        (title, after)
    } else {
        (None, raw)
    }
}

fn first_h1(body: &str) -> Option<String> {
    for line in body.lines() {
        if let Some(rest) = line.strip_prefix("# ") {
            let title = rest.trim();
            if !title.is_empty() {
                return Some(title.to_string());
            }
        }
    }
    None
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("untitled")
        .to_string()
}

fn toml_string(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn transform(body: &str, full_rel: &str, repo: &Path, rewrite_links: bool) -> (String, Counts) {
    let mut counts = Counts {
        md_links: 0,
        rewritten: 0,
        unresolved: 0,
        sup: 0,
        sub: 0,
    };
    let mut out = String::with_capacity(body.len() + 128);
    let mut in_fence = false;
    let mut fence_marker = String::new();

    for line in body.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let marker = &trimmed[..3];
            if !in_fence {
                in_fence = true;
                fence_marker = marker.to_string();
            } else if marker == fence_marker {
                in_fence = false;
            }
            out.push_str(line);
            continue;
        }
        if in_fence {
            out.push_str(line);
            continue;
        }
        for (idx, segment) in line.split('`').enumerate() {
            if idx > 0 {
                out.push('`');
            }
            if idx % 2 == 0 {
                out.push_str(&transform_segment(segment, full_rel, repo, rewrite_links, &mut counts));
            } else {
                out.push_str(segment);
            }
        }
    }
    (out, counts)
}

fn transform_segment(seg: &str, full_rel: &str, repo: &Path, rewrite_links: bool, counts: &mut Counts) -> String {
    let mut out = String::with_capacity(seg.len() + 32);
    let mut i = 0;
    while i < seg.len() {
        let rest = &seg[i..];
        let next_sup = rest.find("^{").map(|p| (p, 0));
        let next_sub = rest.find("_{").map(|p| (p, 1));
        let next_link = rest.find("](").map(|p| (p, 2));
        let next = [next_sup, next_sub, next_link]
            .into_iter()
            .flatten()
            .min_by_key(|(p, kind)| (*p, *kind));
        let Some((offset, kind)) = next else {
            out.push_str(rest);
            break;
        };
        let abs = i + offset;
        out.push_str(&seg[i..abs]);

        if kind == 0 || kind == 1 {
            let escaped = abs > 0 && seg.as_bytes()[abs - 1] == b'\\';
            if escaped {
                out.push_str(&seg[abs..abs + 2]);
                i = abs + 2;
                continue;
            }
            if let Some(end) = seg[abs + 2..].find('}') {
                let inner = &seg[abs + 2..abs + 2 + end];
                if kind == 0 {
                    out.push_str("<sup>");
                    out.push_str(inner);
                    out.push_str("</sup>");
                    counts.sup += 1;
                } else {
                    out.push_str("<sub>");
                    out.push_str(inner);
                    out.push_str("</sub>");
                    counts.sub += 1;
                }
                i = abs + 2 + end + 1;
            } else {
                out.push_str(&seg[abs..abs + 2]);
                i = abs + 2;
            }
            continue;
        }

        // kind == 2: markdown link `](...)`
        if let Some(close) = seg[abs + 2..].find(')') {
            let inside = &seg[abs + 2..abs + 2 + close];
            let (target, suffix) = split_target(inside);
            let is_md = target.ends_with(".md") || target.contains(".md#");
            if is_md {
                counts.md_links += 1;
            }
            if is_md && rewrite_links {
                if let Some(new_target) = resolve_link(target, full_rel, repo) {
                    out.push_str("](");
                    out.push_str(&new_target);
                    out.push_str(suffix);
                    out.push(')');
                    counts.rewritten += 1;
                    i = abs + 2 + close + 1;
                    continue;
                }
                counts.unresolved += 1;
            }
            out.push_str(&seg[abs..abs + 2 + close + 1]);
            i = abs + 2 + close + 1;
        } else {
            out.push_str(&seg[abs..abs + 2]);
            i = abs + 2;
        }
    }
    out
}

fn split_target(inside: &str) -> (&str, &str) {
    let inside = inside.trim();
    let inside = inside
        .strip_prefix('<')
        .and_then(|s| s.split_once('>'))
        .unwrap_or_else(|| {
            let end = inside.find(char::is_whitespace).unwrap_or(inside.len());
            (&inside[..end], &inside[end..])
        });
    inside
}

fn resolve_link(target: &str, full_rel: &str, repo: &Path) -> Option<String> {
    let (path_part, anchor) = match target.split_once('#') {
        Some((p, a)) => (p, Some(a)),
        None => (target, None),
    };
    if path_part.is_empty()
        || path_part.starts_with('/')
        || path_part.contains("://")
        || path_part.starts_with("mailto:")
        || path_part.starts_with('#')
    {
        return None;
    }
    if !path_part.ends_with(".md") {
        return None;
    }
    let base = Path::new(full_rel).parent().unwrap_or(Path::new(""));
    let joined = base.join(path_part);
    let normalized = normalize(&joined)?;
    if !(normalized.starts_with("en/") || normalized.starts_with("zh/")) {
        return None;
    }
    if !repo.join(&normalized).is_file() {
        return None;
    }
    let normalized = if normalized.ends_with("/README.md") {
        normalized.replace("/README.md", "/_index.md")
    } else {
        normalized
    };
    let mut out = format!("@/{normalized}");
    if let Some(anchor) = anchor {
        out.push('#');
        out.push_str(anchor);
    }
    Some(out)
}

fn normalize(path: &Path) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(s) => parts.push(s.to_string_lossy().into_owned()),
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}
