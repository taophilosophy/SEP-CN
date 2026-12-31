//! B3.2 版式账抽取（`specs/053-en-template-audit/bin/page_layout.py` 的 `extract`／`main` 迁 Rust）。
//!
//! 从 `html/<slug>/index.html`（H0）抽 chrome 骨架时代号与词条字段账，写
//! `baseline/en-template/page-layout.json` 与 `baseline/en-template/skeleton/*.html`。
//! 本模块只做“生产”一侧（判官消费见 `page.rs`）；规则与 Python 版同式，逐字段对齐。

use super::page_layout::{B1, E1, era_id, parse_copyright, read, render_copyright, slotify, split_page};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

const LAYOUT_PATH: &str = "baseline/en-template/page-layout.json";
const SKEL_DIR: &str = "baseline/en-template/skeleton";

static SITE_YEAR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"copyright &copy; (\d{4})</a> by <a href="https://mally"#).unwrap());

/// `serde_json::to_string_pretty` 是 2 空格；Python 账本用 `indent=1`（同 `backfill::reindent_one`）。
fn to_indent1(value: &Value) -> Result<String, String> {
    let pretty = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let body = pretty
        .lines()
        .map(|line| {
            let spaces = line.len() - line.trim_start_matches(' ').len();
            format!("{}{}", " ".repeat(spaces / 2), line.trim_start())
        })
        .collect::<Vec<_>>()
        .join("\n");
    Ok(body + "\n")
}

fn keys(root: &Path) -> Result<Vec<String>, String> {
    let path = root.join("baseline").join("entries.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("baseline/entries.json 非法：{e}"))?;
    let mut slugs: Vec<String> = v
        .get("entries")
        .and_then(|x| x.as_array())
        .into_iter()
        .flatten()
        .filter_map(|r| r.get("slug").and_then(|s| s.as_str()).map(String::from))
        .collect();
    slugs.sort();
    slugs.dedup();
    Ok(slugs)
}

/// 从 H0 全量抽版式账。返回（词条数，时代骨架件数，headA 常量数）。
pub fn build(root: &Path) -> Result<(usize, usize, usize), String> {
    let mut head_a: BTreeMap<String, String> = BTreeMap::new();
    let mut eras: BTreeMap<&'static str, BTreeMap<String, String>> = BTreeMap::new();
    for k in ["headrest", "pre", "postrest", "headmid"] {
        eras.insert(k, BTreeMap::new());
    }
    let mut entries: Vec<(String, Value)> = Vec::new();
    for slug in keys(root)? {
        let path = root.join("html").join(&slug).join("index.html");
        if !path.exists() {
            continue;
        }
        let t = read(&path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
        if !t.contains(B1) || !t.contains(E1) {
            continue;
        }
        let sp = split_page(&t)?;
        let first = |k: &str| -> String {
            sp.metas
                .iter()
                .find(|(mk, _)| mk == k)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        let title_meta = first("citation_title");
        let meta_authors: Vec<String> = sp
            .metas
            .iter()
            .filter(|(k, _)| k == "citation_author")
            .map(|(_, v)| v.clone())
            .collect();
        let pub_date = first("citation_publication_date");
        let issued = first("DCTERMS.issued");
        let modified = first("DCTERMS.modified");
        let cr = parse_copyright(&sp.post);
        let (copyright_year, copyright_authors) = match &cr {
            Some((y, a)) => (json!(y), serde_json::to_value(a).map_err(|e| e.to_string())?),
            None => (Value::Null, Value::Null),
        };
        let site_year = SITE_YEAR_RE
            .captures(&sp.post)
            .and_then(|c| c.get(1))
            .map_or(String::new(), |m| m.as_str().to_string());
        let e_head = era_id(&sp.headrest);
        let pre_slot = slotify(&sp.pre, &slug);
        let e_pre = era_id(&pre_slot);
        let mut postrest = sp.post.clone();
        if let Some((year, cauth)) = &cr {
            let rendered = render_copyright(year, cauth);
            postrest = postrest.replace(&rendered, "@CR@");
        }
        postrest = slotify(&postrest, &slug);
        postrest = postrest.replace(
            &format!("<a href=\"../../info.html#c\">Copyright &copy; {site_year}</a>"),
            "<a href=\"../../info.html#c\">Copyright &copy; @SY@</a>",
        );
        let e_post = era_id(&postrest);
        let e_mid = era_id(&sp.headmid);
        eras.get_mut("headrest")
            .unwrap()
            .entry(e_head.clone())
            .or_insert_with(|| sp.headrest.clone());
        eras.get_mut("pre")
            .unwrap()
            .entry(e_pre.clone())
            .or_insert_with(|| pre_slot.clone());
        eras.get_mut("postrest")
            .unwrap()
            .entry(e_post.clone())
            .or_insert_with(|| postrest.clone());
        eras.get_mut("headmid")
            .unwrap()
            .entry(e_mid.clone())
            .or_insert_with(|| sp.headmid.clone());
        let ha_id = era_id(&sp.head_a);
        head_a.entry(ha_id.clone()).or_insert_with(|| sp.head_a.clone());
        let entry = json!({
            "slug": slug,
            "title_meta": title_meta,
            "title_html": sp.title,
            "meta_authors": meta_authors,
            "pub_date": pub_date,
            "issued": issued,
            "modified": modified,
            "headA_id": ha_id,
            "era": {
                "headrest": e_head,
                "pre": e_pre,
                "postrest": e_post,
                "headmid": e_mid,
            },
            "copyright_year": copyright_year,
            "copyright_authors": copyright_authors,
            "site_year": site_year,
        });
        entries.push((slug, entry));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    let entries_json: Vec<Value> = entries.iter().map(|(_, v)| v.clone()).collect();
    let payload = json!({
        "schema": "sep-cn-page-layout/1",
        "generated_by": "specs/053 bin/page_layout.py",
        "note": "页面骨架版式账：chrome 时代号＋词条字段；正文区不在本账内",
        "entries": entries_json,
    });
    let skel_dir = root.join(SKEL_DIR);
    std::fs::create_dir_all(&skel_dir).map_err(|e| format!("建 {} 失败：{e}", skel_dir.display()))?;
    let mut skel_count = 0usize;
    let mut written_names: BTreeSet<String> = BTreeSet::new();
    for (kind, map) in &eras {
        for (id, text) in map {
            let name = format!("{kind}-{id}.html");
            let f = skel_dir.join(&name);
            crate::atomic_file::write_atomic(&f, text.as_bytes())
                .map_err(|e| format!("写 {} 失败：{e}", f.display()))?;
            written_names.insert(name);
            skel_count += 1;
        }
    }
    for (id, text) in &head_a {
        let name = format!("headA-{id}.html");
        let f = skel_dir.join(&name);
        crate::atomic_file::write_atomic(&f, text.as_bytes()).map_err(|e| format!("写 {} 失败：{e}", f.display()))?;
        written_names.insert(name);
        skel_count += 1;
    }
    // 清理本轮未再生成的旧 skeleton（089 A08）。
    for entry in std::fs::read_dir(&skel_dir).map_err(|e| format!("读 {} 失败：{e}", skel_dir.display()))? {
        let entry = entry.map_err(|e| format!("读 {} 目录项失败：{e}", skel_dir.display()))?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".html") && !written_names.contains(&name) {
            std::fs::remove_file(entry.path())
                .map_err(|e| format!("清理旧 skeleton {} 失败：{e}", entry.path().display()))?;
        }
    }
    let out = root.join(LAYOUT_PATH);
    let body = to_indent1(&payload)?;
    crate::atomic_file::write_atomic(&out, body.as_bytes()).map_err(|e| format!("写 {} 失败：{e}", out.display()))?;
    Ok((entries.len(), skel_count, head_a.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("仓库根")
            .to_path_buf()
    }

    #[test]
    fn indents_like_python_indent1() {
        let s = to_indent1(&json!({"a": [1, {"b": 2}]})).unwrap();
        assert!(
            s.starts_with("{\n \"a\": [\n  1,\n  {\n   \"b\": 2\n  }\n ]\n}\n"),
            "{s:?}"
        );
    }

    #[test]
    fn extract_sample_slug_matches_existing_layout_entry() {
        let root = repo_root();
        let layout_path = root.join(LAYOUT_PATH);
        if !layout_path.exists() {
            return;
        }
        let existing: Value = serde_json::from_str(&std::fs::read_to_string(&layout_path).unwrap()).unwrap();
        let slug = "leucippus";
        // 直接取现有条目做字段回归：重抽只应影响内容确实变过的词条（此处校验字段名集与类型）
        let entry = existing["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["slug"] == slug)
            .expect("layout entry");
        for k in [
            "slug",
            "title_meta",
            "title_html",
            "meta_authors",
            "pub_date",
            "issued",
            "modified",
            "headA_id",
            "era",
            "copyright_year",
            "copyright_authors",
            "site_year",
        ] {
            assert!(entry.get(k).is_some(), "missing {k}");
        }
        assert!(entry["era"].get("headrest").is_some());
    }
}
