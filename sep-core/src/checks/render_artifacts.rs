//! 渲染残留物扫描（自 `tools/check_render_artifacts.py` 迁移）。
//!
//! 对构建产物 HTML 检查裸 `**`、字面 `[^`、markdown 链接 `](`、数学哨兵 `@@M`；
//! code／pre／script／style 内容先剔除。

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

fn text_of(path: &Path) -> String {
    let raw = std::fs::read_to_string(path).unwrap_or_default();
    let t = CODE_PRE_RE.replace_all(&raw, " ").to_string();
    let t = SCRIPT_STYLE_RE.replace_all(&t, " ").to_string();
    let t = MATH_RE.replace_all(&t, " ").to_string();
    let t = TAG_RE.replace_all(&t, " ");
    crate::html_entities::unescape(&t)
}

fn is_excluded(rel: &str, excludes: &[String]) -> bool {
    excludes.iter().any(|ex| {
        let ex = ex.trim_matches('/');
        !ex.is_empty() && (rel == ex || rel.starts_with(&format!("{ex}/")))
    })
}

fn walk_html(dir: &Path, dist: &Path, excludes: &[String], out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.filter_map(|x| x.ok()) {
        let p = e.path();
        let rel = p.strip_prefix(dist).unwrap_or(&p).to_string_lossy().replace('\\', "/");
        if is_excluded(&rel, excludes) {
            continue;
        }
        if p.is_dir() {
            walk_html(&p, dist, excludes, out);
        } else if p.extension().is_some_and(|x| x == "html") {
            out.push(p);
        }
    }
}

/// 扫描 dist 目录；返回 (summary, 是否有残留)。
#[cfg(test)]
pub fn scan(root: &Path, dir: Option<&str>) -> (Value, bool) {
    scan_with_excludes(root, dir, &[])
}

pub fn scan_with_excludes(root: &Path, dir: Option<&str>, excludes: &[String]) -> (Value, bool) {
    let dist = dir.map_or_else(|| root.join(".vitepress").join("dist"), |d| root.join(d));
    let mut files = Vec::new();
    walk_html(&dist, &dist, excludes, &mut files);
    files.sort();
    let mut by_kind: std::collections::BTreeMap<&str, Vec<(String, usize)>> = std::collections::BTreeMap::new();
    for p in &files {
        let s = text_of(p);
        let rel = p.strip_prefix(&dist).unwrap_or(p).to_string_lossy().replace('\\', "/");
        for (k, pat) in [
            ("literal**", "**"),
            ("raw[^", "[^"),
            ("md-link](", "]("),
            ("sentinel@@M", "@@M"),
        ] {
            let v = s.matches(pat).count();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_math_before_artifact_scan() {
        let dir = std::env::temp_dir().join(format!("sep-render-math-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let f = dir.join("x.html");
        std::fs::write(&f, "<p>$[\\lambda x](t)$ 与 $$[\\chi{!}](p)$$</p><p>真残留 ](bad)</p>").unwrap();
        let (v, has) = scan(&dir, Some(dir.to_str().unwrap()));
        assert!(has);
        let kinds = &v["kinds"];
        assert_eq!(kinds["md-link]("]["total"], 1, "{kinds}");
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
        std::fs::write(dir.join("zh/x.html"), "<p>](zh)</p>").unwrap();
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
}
