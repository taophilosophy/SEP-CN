//! q1 引文锁定扫描器（064 T090；`tools/cite_audit.py` 移植）。
//! 机检为筛、人审为判；`--init` 写 `state/axis/<slug>.cite.json`。

use crate::axis;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static QUOTE_MARK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*>\s?").unwrap());
static CJK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u4e00-\u9fff]").unwrap());

const FIELDS: [&str; 14] = [
    "id",
    "loc",
    "form",
    "quote_lang",
    "origin_lang",
    "original",
    "original_status",
    "english",
    "english_source",
    "register_system",
    "anchor",
    "hash",
    "verdict",
    "reviewer",
];

#[derive(Debug, Clone, Serialize)]
struct Item {
    id: String,
    loc: String,
    form: &'static str,
    quote_lang: String,
    origin_lang: String,
    original: String,
    original_status: String,
    english: String,
    english_source: String,
    register_system: String,
    anchor: String,
    hash: String,
    verdict: String,
    reviewer: String,
}

#[derive(Debug, Serialize)]
struct FileReport {
    path: String,
    slug: String,
    quote_level: usize,
    by_lang: BTreeMap<String, usize>,
    added: usize,
}

#[derive(Debug, Serialize)]
struct Report {
    schema: &'static str,
    files: Vec<FileReport>,
    problems: Vec<String>,
}

fn sha16(s: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(s.as_bytes());
    let hex = crate::hex_lower(hasher.finalize());
    hex[..16].to_string()
}

fn is_quote_level(inner: &str) -> bool {
    if CJK_RE.find_iter(inner).count() >= 6 {
        return true;
    }
    inner.chars().count() >= 12 && inner.split_whitespace().count() >= 3
}

fn blockquote_spans(text: &str) -> Vec<(usize, usize, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut spans = Vec::new();
    let mut cur: Vec<&str> = Vec::new();
    let mut start: Option<usize> = None;
    for (i, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with('>') {
            if start.is_none() {
                start = Some(i + 1);
            }
            cur.push(line);
        } else if !cur.is_empty() {
            spans.push((start.unwrap_or(1), i, cur.join("\n")));
            cur.clear();
            start = None;
        }
    }
    if !cur.is_empty() {
        spans.push((start.unwrap_or(1), lines.len(), cur.join("\n")));
    }
    let mut out = Vec::new();
    for (s, e, raw) in spans {
        let inner = raw
            .lines()
            .map(|x| QUOTE_MARK_RE.replace(x, "").to_string())
            .collect::<Vec<_>>()
            .join("\n");
        let inner = inner.trim().to_string();
        if inner.is_empty() {
            continue;
        }
        if inner.contains("首次发表于") || inner.contains("First published") {
            continue;
        }
        if inner.starts_with('|') || inner.contains("How to cite this entry") {
            continue;
        }
        if inner.contains("原文参考文献已转为脚注引用") {
            continue;
        }
        out.push((s, e, inner));
    }
    out
}

fn item(_slug: &str, line_no: usize, form: &'static str, inner: &str) -> Item {
    let qlang = axis::lang_of(inner);
    let plain = matches!(qlang, "none" | "unclassified-latin");
    Item {
        id: String::new(),
        loc: format!("L{line_no}"),
        form,
        quote_lang: axis::bcp47(qlang).to_string(),
        origin_lang: "unknown".to_string(),
        original: "—".to_string(),
        original_status: "unavailable".to_string(),
        english: if plain { inner.to_string() } else { "—".to_string() },
        english_source: if plain { "self".to_string() } else { "—".to_string() },
        register_system: "—".to_string(),
        anchor: String::new(),
        hash: sha16(inner),
        verdict: "pending".to_string(),
        reviewer: String::new(),
    }
}

fn build_items(text: &str, slug: &str) -> Vec<Item> {
    let mut items: Vec<(usize, Item)> = Vec::new();
    let mut covered = std::collections::HashSet::new();
    for (s, e, inner) in blockquote_spans(text) {
        for ln in s..=e {
            covered.insert(ln);
        }
        if is_quote_level(&inner) {
            items.push((s, item(slug, s, "block", &inner)));
        }
    }
    for (line_no, _start, inner) in axis::quotes(text) {
        if covered.contains(&line_no) || !is_quote_level(&inner) {
            continue;
        }
        items.push((line_no, item(slug, line_no, "inline", &inner)));
    }
    items.sort_by_key(|x| x.0);
    items
        .into_iter()
        .enumerate()
        .map(|(i, (_line, mut it))| {
            it.id = format!("c-{slug}-{:03}", i + 1);
            it
        })
        .collect()
}

struct ParaInfo {
    heading: usize,
    ordinal: usize,
    start: usize,
    end: usize,
}

fn count_headings(text: &str) -> usize {
    let mut n = 0usize;
    let mut in_fence = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence && line.trim_start().starts_with('#') {
            n += 1;
        }
    }
    n
}

fn para_layout(text: &str) -> Vec<ParaInfo> {
    let mut out = Vec::new();
    let mut heading = 0usize;
    let mut ordinal = 0usize;
    let mut start = 0usize;
    let mut in_para = false;
    let mut in_fence = false;
    let mut last = 1usize;
    for (i, line) in text.lines().enumerate() {
        let ln = i + 1;
        last = ln;
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
        }
        if !in_fence && line.trim_start().starts_with('#') {
            if in_para {
                out.push(ParaInfo {
                    heading,
                    ordinal,
                    start,
                    end: ln - 1,
                });
                in_para = false;
            }
            heading += 1;
            ordinal = 0;
            continue;
        }
        if line.trim().is_empty() {
            if in_para {
                out.push(ParaInfo {
                    heading,
                    ordinal,
                    start,
                    end: ln - 1,
                });
                in_para = false;
                ordinal += 1;
            }
            continue;
        }
        if !in_para {
            start = ln;
            in_para = true;
        }
    }
    if in_para {
        out.push(ParaInfo {
            heading,
            ordinal,
            start,
            end: last,
        });
    }
    out
}

/// G4 中文段→英文段自动对齐：按“标题序号＋节内段序”对齐 en/<letter>/<slug>.md，产出候选 anchor（en/...#Lnn）。
/// 对齐只在两侧标题数相等时进行；无主题词对齐处留空，由人审补；不代替 C-6 人审。
fn anchor_candidates(root: &Path, zh_path: &Path, items: &[Item]) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let rel = zh_path
        .strip_prefix(root)
        .map(|x| x.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| zh_path.to_string_lossy().replace('\\', "/"));
    let Some(rest) = rel.strip_prefix("zh/") else {
        return out;
    };
    let en_rel = format!("en/{rest}");
    let Some(en_text) = axis::read_doc(&root.join(&en_rel)) else {
        return out;
    };
    let zh_text = axis::read_doc(zh_path).unwrap_or_default();
    let n_zh = count_headings(&zh_text);
    if n_zh == 0 || n_zh != count_headings(&en_text) {
        return out;
    }
    let zmap = para_layout(&zh_text);
    let emap = para_layout(&en_text);
    for (i, it) in items.iter().enumerate() {
        if !it.anchor.is_empty() {
            continue;
        }
        let Some(num) = it.loc.strip_prefix("L") else {
            continue;
        };
        let Ok(line) = num.parse::<usize>() else {
            continue;
        };
        let Some(ze) = zmap.iter().find(|e| e.start <= line && line <= e.end) else {
            continue;
        };
        if let Some(ee) = emap.iter().find(|e| e.heading == ze.heading && e.ordinal == ze.ordinal) {
            out.push((i, format!("{en_rel}#L{}", ee.start)));
        }
    }
    out
}

fn manifest_path(root: &Path, slug: &str) -> PathBuf {
    root.join("state").join("axis").join(format!("{slug}.cite.json"))
}

fn load_manifest(root: &Path, slug: &str) -> Option<Value> {
    let text = axis::read_doc(&manifest_path(root, slug))?;
    serde_json::from_str(&text).ok()
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or_else(|| format!("无父目录：{}", path.display()))?;
    fs::create_dir_all(dir).map_err(|e| format!("建目录失败 {}：{e}", dir.display()))?;
    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("cite");
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    if let Err(e) = fs::write(&tmp, text) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("写临时文件失败 {}：{e}", tmp.display()));
    }
    let res = match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(_) if path.exists() => fs::remove_file(path)
            .map_err(|e| format!("替换前删除旧文件失败 {}：{e}", path.display()))
            .and_then(|()| fs::rename(&tmp, path).map_err(|e| format!("替换失败 {}：{e}", path.display()))),
        Err(e) => Err(format!("替换失败 {}：{e}", path.display())),
    };
    if res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    res
}

fn merge_manifest(root: &Path, slug: &str, fresh: Vec<Item>) -> (Value, usize) {
    let old = load_manifest(root, slug).unwrap_or_else(|| json!({"slug": slug, "items": []}));
    let old_items: Vec<Value> = old.get("items").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let mut by_hash: BTreeMap<String, Value> = BTreeMap::new();
    for it in &old_items {
        if let Some(h) = it.get("hash").and_then(|v| v.as_str()) {
            by_hash.insert(h.to_string(), it.clone());
        }
    }
    let fresh_hashes: std::collections::HashSet<String> = fresh.iter().map(|it| it.hash.clone()).collect();
    let mut merged = Vec::new();
    let mut added = 0usize;
    for it in fresh {
        let mut val = serde_json::to_value(&it).unwrap_or_default();
        if let Some(prev) = by_hash.get(&it.hash) {
            if let Some(id) = prev.get("id").and_then(|v| v.as_str()) {
                val["id"] = json!(id);
            }
            for key in [
                "origin_lang",
                "original",
                "original_status",
                "english",
                "english_source",
                "register_system",
                "anchor",
                "verdict",
                "reviewer",
            ] {
                if let Some(v) = prev.get(key) {
                    let keep = match v {
                        Value::Null => false,
                        Value::String(s) => !s.is_empty(),
                        _ => true,
                    };
                    if keep {
                        val[key] = v.clone();
                    }
                }
            }
        } else {
            added += 1;
        }
        merged.push(val);
    }
    // 保留旧清单中本轮 fresh 未覆盖的条目（引文已变动或人工裁定记录），
    // 避免 --init 在引文改动/读取异常时静默清空人工裁定。
    for it in &old_items {
        let h = it.get("hash").and_then(|v| v.as_str()).unwrap_or("");
        if !fresh_hashes.contains(h) {
            merged.push(it.clone());
        }
    }
    (
        json!({"slug": slug, "schema": "cite-manifest/v1", "items": merged}),
        added,
    )
}

fn py_repr(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => "None".to_string(),
        Some(Value::String(s)) => format!("'{s}'"),
        Some(other) => other.to_string(),
    }
}

fn gate(root: &Path, slug: &str, items: &[Item]) -> Vec<String> {
    let Some(m) = load_manifest(root, slug) else {
        let rel = manifest_path(root, slug)
            .strip_prefix(root)
            .map(|x| x.to_string_lossy().to_string())
            .unwrap_or_else(|_| manifest_path(root, slug).to_string_lossy().to_string());
        return vec![format!("清单缺失：先跑 --init（{rel}）")];
    };
    let mi = m.get("items").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let mut have: BTreeMap<String, &Value> = BTreeMap::new();
    for it in &mi {
        if let Some(h) = it.get("hash").and_then(|v| v.as_str()) {
            have.insert(h.to_string(), it);
        }
    }
    let mut problems = Vec::new();
    for it in items {
        let Some(got) = have.get(&it.hash) else {
            problems.push(format!("C-1 未登记直引 {}", it.loc));
            continue;
        };
        let missing: Vec<&str> = FIELDS.iter().copied().filter(|k| got.get(*k).is_none()).collect();
        if !missing.is_empty() {
            problems.push(format!("C-2 {} 缺字段 {}", it.id, missing.join(",")));
        }
        let valid = |key: &str, allowed: &[&str]| {
            got.get(key)
                .and_then(|v| v.as_str())
                .is_none_or(|v| !allowed.contains(&v))
        };
        if valid("form", &["block", "inline", "note"]) {
            problems.push(format!(
                "C-2 {} 字段 form 取值非法：{:?}",
                it.id,
                py_repr(got.get("form"))
            ));
        }
        if valid("original_status", &["na", "present", "verifiable", "unavailable"]) {
            problems.push(format!(
                "C-2 {} 字段 original_status 取值非法：{:?}",
                it.id,
                py_repr(got.get("original_status"))
            ));
        }
        if valid(
            "english_source",
            &["self", "sep-inline", "sep-paraphrase", "published", "editorial", "—"],
        ) {
            problems.push(format!(
                "C-2 {} 字段 english_source 取值非法：{:?}",
                it.id,
                py_repr(got.get("english_source"))
            ));
        }
        if valid("verdict", &["pass", "fail", "waived", "pending"]) {
            problems.push(format!(
                "C-2 {} 字段 verdict 取值非法：{:?}",
                it.id,
                py_repr(got.get("verdict"))
            ));
        }
        if got.get("quote_lang").and_then(|v| v.as_str()) != Some("en")
            && got
                .get("anchor")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .is_empty()
        {
            problems.push(format!("C-6 {} 缺 anchor", it.id));
        }
        if got.get("verdict").and_then(|v| v.as_str()) == Some("pending") {
            problems.push(format!("C-4 {} 未裁定（verdict=pending）", it.id));
        }
    }
    if mi.len() != items.len() {
        problems.push(format!("C-1 清单条数 {} ≠ 文中直引 {}", mi.len(), items.len()));
    }
    let current: std::collections::HashSet<String> = items.iter().map(|i| i.hash.clone()).collect();
    for it in &mi {
        if let Some(h) = it.get("hash").and_then(|v| v.as_str())
            && !h.is_empty()
            && !current.contains(h)
        {
            problems.push(format!(
                "C-7 {} 引文已变动（hash 不在当前文本）",
                it.get("id").and_then(|v| v.as_str()).unwrap_or("")
            ));
        }
    }
    problems
}

fn check_hash(root: &Path, slug: &str, items: &[Item]) -> Vec<String> {
    let Some(m) = load_manifest(root, slug) else {
        return vec!["清单缺失".to_string()];
    };
    let cur: std::collections::HashSet<String> = items.iter().map(|i| i.hash.clone()).collect();
    m.get("items")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter(|it| {
            it.get("hash")
                .and_then(|v| v.as_str())
                .is_some_and(|h| !h.is_empty() && !cur.contains(h))
        })
        .map(|it| format!("C-7 {} 引文已变动", it.get("id").and_then(|v| v.as_str()).unwrap_or("")))
        .collect()
}

pub fn run(
    root: &Path,
    paths: Option<&[String]>,
    init: bool,
    gate_flag: bool,
    check_hash_flag: bool,
    out: Option<&str>,
) -> Envelope {
    let targets = axis::target_paths(root, paths);
    if targets.is_empty() {
        let message = if paths.is_some() {
            "需要路径或 --all"
        } else {
            "无目标文件（zh/ 缺失或为空）"
        };
        return Envelope::new("audit.cite", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", message)]);
    }
    let mut report = Report {
        schema: "cite-audit/v1",
        files: Vec::new(),
        problems: Vec::new(),
    };
    let mut problems = Vec::new();
    let mut docs: Vec<(PathBuf, String, String)> = Vec::with_capacity(targets.len());
    let mut read_errors = Vec::new();
    for p in targets {
        let rel = p
            .strip_prefix(root)
            .map(|x| x.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| p.to_string_lossy().replace('\\', "/"));
        match axis::read_doc(&p) {
            Some(text) => docs.push((p, rel, text)),
            None => read_errors.push(format!("读取失败：{rel}")),
        }
    }
    if !read_errors.is_empty() {
        return Envelope::new("audit.cite", EXIT_INPUT_MISSING).with_errors(
            read_errors
                .into_iter()
                .map(|e| Diagnostic::error("E_READ", e))
                .collect(),
        );
    }
    for (p, rel, text) in docs {
        let slug = axis::slug_of(&p);
        let mut items = build_items(&text, &slug);
        if init {
            let anchors = anchor_candidates(root, &p, &items);
            if !anchors.is_empty() {
                for (i, it) in items.iter_mut().enumerate() {
                    if it.anchor.is_empty()
                        && let Some((_, a)) = anchors.iter().find(|(j, _)| *j == i)
                    {
                        it.anchor = a.clone();
                    }
                }
            }
        }
        let mut by_lang = BTreeMap::new();
        for it in &items {
            *by_lang.entry(it.quote_lang.clone()).or_insert(0) += 1;
        }
        let mut added = 0usize;
        if init {
            let (data, n) = merge_manifest(root, &slug, items.clone());
            added = n;
            let text = match serde_json::to_string_pretty(&data) {
                Ok(t) => format!("{t}\n"),
                Err(err) => {
                    return Envelope::new("audit.cite", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                        "E_WRITE",
                        format!("{slug}: 清单序列化失败：{err}"),
                    )]);
                }
            };
            if let Err(err) = write_atomic(&manifest_path(root, &slug), &text) {
                return Envelope::new("audit.cite", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                    "E_WRITE",
                    format!("{slug}: 清单写入失败：{err}"),
                )]);
            }
        }
        if gate_flag || check_hash_flag {
            let mut probs: Vec<String> = Vec::new();
            if gate_flag {
                probs.extend(gate(root, &slug, &items));
            }
            if check_hash_flag {
                for p in check_hash(root, &slug, &items) {
                    if !probs.contains(&p) {
                        probs.push(p);
                    }
                }
            }
            for x in probs {
                problems.push(format!("{slug}: {x}"));
            }
        }
        report.files.push(FileReport {
            path: rel,
            slug,
            quote_level: items.len(),
            by_lang,
            added,
        });
    }
    report.problems = problems.clone();
    let exit = if (gate_flag || check_hash_flag) && !problems.is_empty() {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    if let Some(out) = out
        && let Ok(text) = serde_json::to_string_pretty(&report)
    {
        let _ = fs::write(root.join(out), text + "\n");
    }
    let mut envelope = Envelope::new("audit.cite", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_CITE", format!("{} 项问题", problems.len()))]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blockquote_skips_pubinfo_and_note() {
        let text = "> *首次发表于 2023 年 9 月 15 日。*\n\n> 这是一个足够长的中文引块，用来验证引块抽取。\n\n> 原文参考文献已转为脚注引用：文内引用组后附标记。\n";
        let spans = blockquote_spans(text);
        assert_eq!(spans.len(), 1);
        assert!(spans[0].2.contains("这是一个足够长的中文引块"));
        assert_eq!(spans[0].0, 3);
    }

    #[test]
    fn blockquote_multiline_span() {
        let text = "> 第一行引文内容足够长，\n> 第二行继续同一引块。\n";
        let spans = blockquote_spans(text);
        assert_eq!(spans.len(), 1);
        assert_eq!((spans[0].0, spans[0].1), (1, 2));
        assert!(spans[0].2.contains("第二行"));
    }

    #[test]
    fn build_items_block_and_inline_without_duplicate() {
        let text = "导言段。\n\n> 外部引文包含“内层短语”的完整句子。\n\n正文又说“这是另一条行内引文候选”。\n";
        let items = build_items(text, "demo");
        assert_eq!(items.len(), 2);
        assert_eq!(
            items.iter().map(|i| i.form).collect::<Vec<_>>(),
            vec!["block", "inline"]
        );
        assert_eq!(
            items.iter().map(|i| i.id.as_str()).collect::<Vec<_>>(),
            vec!["c-demo-001", "c-demo-002"]
        );
        let block = &items[0];
        assert_eq!(block.quote_lang, "zh");
        assert_eq!(block.hash, sha16("外部引文包含“内层短语”的完整句子。"));
    }

    #[test]
    fn ids_follow_line_order() {
        let text = "行内引文“较早出现的一条候选”在前。\n\n> 引块在后，但内容也足够长。\n";
        let items = build_items(text, "demo");
        assert_eq!(
            items.iter().map(|i| i.loc.as_str()).collect::<Vec<_>>(),
            vec!["L1", "L3"]
        );
    }

    #[test]
    fn gap_cases_clean_inline_block_unicode() {
        assert!(build_items("# 样本\n\n正文没有引文。\n", "demo").is_empty());
        let items = build_items(
            "# 样本\n\n他说：“凡不可说的，应当沉默。”\n\n> 这是一段足够长的英文引文，用于引块候选测试。\n",
            "demo",
        );
        assert!(items.iter().any(|i| i.form == "inline"), "{items:?}");
        assert!(items.iter().any(|i| i.form == "block"), "{items:?}");
        let items = build_items(
            "# 样本\n\n“这是一段足够长的中文引文，用于 Unicode 引号测试。”\n",
            "demo",
        );
        assert!(!items.is_empty());
    }

    #[test]
    fn quote_level_and_scan_unicode() {
        assert!(!is_quote_level("dharma"));
        assert!(is_quote_level("the unexamined life is not worth living"));
        let items = build_items("# 样本\n\n他说：“凡不可说的，应当沉默。”\n", "demo");
        assert!(items.iter().any(|i| i.quote_lang == "zh"), "{items:?}");
    }

    #[test]
    fn anchor_prefilled_by_paragraph_layout() {
        let root = std::env::temp_dir().join(format!(
            "sep-cite-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("zh").join("a")).unwrap();
        std::fs::create_dir_all(root.join("en").join("a")).unwrap();
        let zh = "# 题 Demo（作者）\n\n## 1. 引文\n\n第一段正文。\n\n“这一句中文引文足够长且含引号。”\n";
        let en = "# Demo\n\n## 1. Quotes\n\nFirst paragraph.\n\n“This English quotation is long enough.”\n";
        let zp = root.join("zh").join("a").join("demo.md");
        std::fs::write(&zp, zh).unwrap();
        std::fs::write(root.join("en").join("a").join("demo.md"), en).unwrap();
        let text = std::fs::read_to_string(&zp).unwrap();
        let items = build_items(&text, "demo");
        let cand = anchor_candidates(&root, &zp, &items);
        assert_eq!(cand.len(), 1, "{cand:?}");
        assert_eq!(cand[0].1, "en/a/demo.md#L7".to_string());
        let _ = std::fs::remove_dir_all(&root);
    }

    fn cite_tmp(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "sep-cite-{}-{tag}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("zh").join("a")).unwrap();
        root
    }

    #[test]
    fn init_preserves_stale_manifest_entries() {
        let root = cite_tmp("stale");
        std::fs::write(
            root.join("zh/a/demo.md"),
            "# 题 Demo（作者）\n\n他说：“这是足够长的中文引文候选。”\n",
        )
        .unwrap();
        let mp = root.join("state/axis/demo.cite.json");
        std::fs::create_dir_all(mp.parent().unwrap()).unwrap();
        std::fs::write(
            &mp,
            r#"{"slug":"demo","schema":"cite-manifest/v1","items":[{"id":"c-demo-999","hash":"deadbeefdeadbeef","verdict":"pass"}]}"#,
        )
        .unwrap();
        let paths = vec!["zh/a/demo.md".to_string()];
        let env = run(&root, Some(&paths), true, false, false, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let m: Value = serde_json::from_str(&std::fs::read_to_string(&mp).unwrap()).unwrap();
        let items = m["items"].as_array().unwrap();
        assert!(
            items
                .iter()
                .any(|it| it["id"] == "c-demo-999" && it["verdict"] == "pass"),
            "{items:?}"
        );
        assert!(
            items.iter().any(|it| it["hash"].as_str() != Some("deadbeefdeadbeef")),
            "{items:?}"
        );
        // 原子写不留临时文件。
        assert!(
            std::fs::read_dir(mp.parent().unwrap())
                .unwrap()
                .filter_map(Result::ok)
                .all(|e| !e.file_name().to_string_lossy().contains(".tmp")),
            "残留临时文件"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn init_write_failure_is_reported() {
        let root = cite_tmp("write-fail");
        std::fs::write(
            root.join("zh/a/demo.md"),
            "# 题 Demo（作者）\n\n他说：“这是足够长的中文引文候选。”\n",
        )
        .unwrap();
        let mp = root.join("state/axis/demo.cite.json");
        std::fs::create_dir_all(&mp).unwrap();
        let paths = vec!["zh/a/demo.md".to_string()];
        let env = run(&root, Some(&paths), true, false, false, None);
        assert_ne!(env.exit_code, EXIT_OK, "写盘失败不得静默成功");
        assert!(env.errors.iter().any(|d| d.code == "E_WRITE"), "{:?}", env.errors);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn check_hash_affects_exit_and_gate_dual_runs_both() {
        let root = cite_tmp("hash");
        let text = "# 题 Demo（作者）\n\n他说：“这是足够长的中文引文候选。”\n";
        std::fs::write(root.join("zh/a/demo.md"), text).unwrap();
        let items = build_items(text, "demo");
        assert_eq!(items.len(), 1);
        let mp = root.join("state/axis/demo.cite.json");
        std::fs::create_dir_all(mp.parent().unwrap()).unwrap();
        let manifest = json!({
            "slug": "demo",
            "schema": "cite-manifest/v1",
            "items": [
                {"id": items[0].id, "hash": items[0].hash, "verdict": "pending"},
                {"id": "c-demo-999", "hash": "0000000000000000", "verdict": "pass"}
            ]
        });
        std::fs::write(&mp, serde_json::to_string_pretty(&manifest).unwrap()).unwrap();
        let paths = vec!["zh/a/demo.md".to_string()];
        let env = run(&root, Some(&paths), false, false, true, None);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "单 --check-hash 有问题须红");
        let probs = env.data["problems"].as_array().unwrap();
        assert!(
            probs.iter().any(|p| p.as_str().is_some_and(|s| s.contains("C-7"))),
            "{probs:?}"
        );
        let env = run(&root, Some(&paths), false, true, true, None);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let probs = env.data["problems"].as_array().unwrap();
        let joined = probs.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n");
        assert!(joined.contains("C-1 清单条数"), "{joined}");
        assert!(joined.contains("C-4"), "{joined}");
        assert!(joined.contains("C-7"), "{joined}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(windows)]
    struct CiteFileLock {
        _file: std::fs::File,
    }

    #[cfg(windows)]
    fn lock_read_denied_c(path: &std::path::Path) -> CiteFileLock {
        use std::os::windows::fs::OpenOptionsExt;
        let file = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path)
            .expect("锁定文件失败");
        CiteFileLock { _file: file }
    }

    #[cfg(unix)]
    struct CiteFileLock {
        path: std::path::PathBuf,
    }

    #[cfg(unix)]
    fn lock_read_denied_c(path: &std::path::Path) -> CiteFileLock {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o000)).expect("修改权限失败");
        CiteFileLock {
            path: path.to_path_buf(),
        }
    }

    #[cfg(unix)]
    impl Drop for CiteFileLock {
        fn drop(&mut self) {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.path, std::fs::Permissions::from_mode(0o644));
        }
    }

    #[cfg(any(windows, unix))]
    #[test]
    fn read_failure_is_explicit_and_preserves_manifest() {
        let root = cite_tmp("unreadable");
        let doc = root.join("zh/a/demo.md");
        std::fs::write(&doc, "# 题 Demo（作者）\n\n他说：“这是足够长的中文引文候选。”\n").unwrap();
        let mp = root.join("state/axis/demo.cite.json");
        std::fs::create_dir_all(mp.parent().unwrap()).unwrap();
        let old = r#"{"slug":"demo","schema":"cite-manifest/v1","items":[{"id":"c-demo-001","hash":"abc","verdict":"pass"}]}"#;
        std::fs::write(&mp, old).unwrap();
        let lock = lock_read_denied_c(&doc);
        let paths = vec!["zh/a/demo.md".to_string()];
        let env = run(&root, Some(&paths), true, false, false, None);
        drop(lock);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_READ" && e.message.contains("读取失败")),
            "{:?}",
            env.errors
        );
        assert_eq!(std::fs::read_to_string(&mp).unwrap(), old, "读失败不得重写清单");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn empty_all_targets_is_error_not_green() {
        let root = cite_tmp("empty-all");
        let env = run(&root, None, false, true, false, None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_INPUT" && e.message.contains("无目标文件")),
            "{:?}",
            env.errors
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
