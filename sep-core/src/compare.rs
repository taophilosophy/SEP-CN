//! 段落级变更比较（自 `tools/compare.py` 迁移，spec 001 US-3）。
//!
//! 抓取或读取最新 HTML，与**原始网页钉**比较，产出段落级变更清单并映射中文文档。
//! 快速无变更判定用 `baseline/entries.json` 的 `files[].sha256`；本地勘误经分歧账
//! `base_commit` 回溯原始字节，不伪装成上游变更（ADR-0045）。

use crate::http::{BASE, get};
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

// SEP 词条 h2 节标题的三种标记形态：2026-12 上游改版 `<h2 id="…">Title</h2>`；
// 旧页 `<h2><a name="…">Title</a></h2>`；历史 `<h2><a id="…">Title</a></h2>`。
// 旧实现只认 `<h2><a id="…">`，新旧两侧都不匹配 → 整篇退化为单节 (intro)。
static H2_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<h2\b[^>]*>(.*?)</h2>"#).unwrap());
static ATTR_ID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)(?:\s|^)id\s*=\s*"([^"]*)""#).unwrap());
static ATTR_NAME_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)(?:\s|^)name\s*=\s*"([^"]*)""#).unwrap());
static INNER_A_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<a\b[^>]*>"#).unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static HEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<!--\s*BEGIN ARTICLE HTML\s*-->").unwrap());
static TAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<!--\s*END ARTICLE HTML\s*-->").unwrap());
static P_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<p[^>]*>(.*?)</p>").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static HEADING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^##\s+(.*)$").unwrap());
static NORM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\s（）()]+").unwrap());
static TOKEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\p{L}\p{N}]+").unwrap());
static HREF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)href\s*=\s*"([^"]*)""#).unwrap());

const SPECIAL: [&str; 4] = [
    "References",
    "Academic Tools",
    "Other Internet Resources",
    "Related Entries",
];

fn strip_tags(html: &str) -> String {
    WS_RE
        .replace_all(&TAG_RE.replace_all(html, " "), " ")
        .trim()
        .to_string()
}

#[derive(Clone)]
struct Section {
    anchor: String,
    title: String,
    paras: Vec<String>,
}

/// 扫描 h2 节标题：锚取 h2 自身 `id`，否则取内层 `<a>` 的 `id`／`name`；
/// 标题取 h2 内文去标签。无锚 h2 跳过（不构成节，与旧行为一致）。
fn section_marks(article: &str) -> Vec<(String, String, usize, usize)> {
    let mut out = Vec::new();
    for c in H2_RE.captures_iter(article) {
        let Some(whole) = c.get(0) else { continue };
        let inner = c.get(1).map(|m| m.as_str()).unwrap_or("");
        let text = whole.as_str();
        let open_end = text.find('>').map(|i| i + 1).unwrap_or(0);
        let open = &text[..open_end];
        let mut anchor = ATTR_ID_RE.captures(open).map(|m| m[1].to_string());
        if anchor.is_none()
            && let Some(a) = INNER_A_RE.captures(inner)
        {
            anchor = ATTR_ID_RE
                .captures(&a[0])
                .map(|m| m[1].to_string())
                .or_else(|| ATTR_NAME_RE.captures(&a[0]).map(|m| m[1].to_string()));
        }
        let Some(anchor) = anchor.filter(|s| !s.is_empty()) else {
            continue;
        };
        out.push((anchor, strip_tags(inner), whole.start(), whole.end()));
    }
    out
}

fn parse_sections(html: &str) -> Vec<Section> {
    let m = HEAD_RE.find(html);
    let e = TAIL_RE.find(html);
    let article = match (m, e) {
        (Some(h), Some(t)) if h.end() <= t.start() => &html[h.end()..t.start()],
        _ => html,
    };
    let marks: Vec<(String, String, usize, usize)> = section_marks(article);
    if marks.is_empty() {
        let intro = strip_tags(article);
        return vec![Section {
            anchor: "(intro)".into(),
            title: "导言".into(),
            paras: if intro.is_empty() { vec![] } else { vec![intro] },
        }];
    }
    let mut secs = Vec::new();
    let intro = strip_tags(&article[..marks[0].2]);
    if !intro.is_empty() {
        secs.push(Section {
            anchor: "(intro)".into(),
            title: "导言".into(),
            paras: vec![intro],
        });
    }
    for (i, (anchor, title, _, end)) in marks.iter().enumerate() {
        let body_end = marks.get(i + 1).map_or(article.len(), |x| x.2);
        let body = &article[*end..body_end];
        let mut paras: Vec<String> = P_RE.captures_iter(body).map(|c| strip_tags(&c[1])).collect();
        let rest = strip_tags(&P_RE.replace_all(body, " "));
        if !rest.is_empty() {
            paras.push(rest);
        }
        paras.retain(|p| !p.is_empty());
        secs.push(Section {
            anchor: anchor.clone(),
            title: title.clone(),
            paras,
        });
    }
    secs
}

fn longest_match(
    a: &[String],
    b: &[String],
    b2j: &HashMap<&str, Vec<usize>>,
    alo: usize,
    ahi: usize,
    blo: usize,
    bhi: usize,
) -> (usize, usize, usize) {
    let mut besti = alo;
    let mut bestj = blo;
    let mut bestsize = 0usize;
    let mut j2len: HashMap<usize, usize> = HashMap::new();
    for (i, ai) in a.iter().enumerate().take(ahi).skip(alo) {
        let mut newj2len: HashMap<usize, usize> = HashMap::new();
        if let Some(js) = b2j.get(ai.as_str()) {
            for &j in js {
                if j < blo {
                    continue;
                }
                if j >= bhi {
                    break;
                }
                let prev = if j == 0 {
                    0
                } else {
                    j2len.get(&(j - 1)).copied().unwrap_or(0)
                };
                let k = prev + 1;
                newj2len.insert(j, k);
                if k > bestsize {
                    besti = i + 1 - k;
                    bestj = j + 1 - k;
                    bestsize = k;
                }
            }
        }
        j2len = newj2len;
    }
    while besti > alo && bestj > blo && a[besti - 1] == b[bestj - 1] {
        besti -= 1;
        bestj -= 1;
        bestsize += 1;
    }
    while besti + bestsize < ahi && bestj + bestsize < bhi && a[besti + bestsize] == b[bestj + bestsize] {
        bestsize += 1;
    }
    (besti, bestj, bestsize)
}

/// Python `difflib.SequenceMatcher(...).get_matching_blocks()` 的等价实现（含哨兵）。
fn matching_blocks_impl(a: &[String], b: &[String], autojunk: bool) -> Vec<(usize, usize, usize)> {
    let mut b2j: HashMap<&str, Vec<usize>> = HashMap::new();
    for (j, s) in b.iter().enumerate() {
        b2j.entry(s.as_str()).or_default().push(j);
    }
    // Python SequenceMatcher 默认 autojunk=True：b 长 ≥200 时，出现次数 > n//100+1
    // 的元素视为 popular，移出 b2j（仅影响锚点，延伸匹配仍可跨过）。
    if autojunk && b.len() >= 200 {
        let ntest = b.len() / 100 + 1;
        b2j.retain(|_, v| v.len() <= ntest);
    }
    let mut queue = vec![(0usize, a.len(), 0usize, b.len())];
    let mut blocks: Vec<(usize, usize, usize)> = Vec::new();
    while let Some((alo, ahi, blo, bhi)) = queue.pop() {
        let (i, j, k) = longest_match(a, b, &b2j, alo, ahi, blo, bhi);
        if k > 0 {
            blocks.push((i, j, k));
            if alo < i && blo < j {
                queue.push((alo, i, blo, j));
            }
            if i + k < ahi && j + k < bhi {
                queue.push((i + k, ahi, j + k, bhi));
            }
        }
    }
    blocks.sort();
    let mut merged: Vec<(usize, usize, usize)> = Vec::new();
    for (i, j, k) in blocks {
        if let Some(last) = merged.last_mut()
            && last.0 + last.2 == i
            && last.1 + last.2 == j
        {
            last.2 += k;
            continue;
        }
        merged.push((i, j, k));
    }
    merged.push((a.len(), b.len(), 0));
    merged
}

/// `autojunk=False`（`sep compare` 口径，与 `compare.py` 一致）。
pub(crate) fn matching_blocks(a: &[String], b: &[String]) -> Vec<(usize, usize, usize)> {
    matching_blocks_impl(a, b, false)
}

/// `autojunk=True`（Python `SequenceMatcher` 默认，`mech_audit` 口径）。
pub(crate) fn matching_blocks_autojunk(a: &[String], b: &[String]) -> Vec<(usize, usize, usize)> {
    matching_blocks_impl(a, b, true)
}

fn opcodes_from(merged: Vec<(usize, usize, usize)>) -> Vec<(&'static str, usize, usize, usize, usize)> {
    let mut out = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    for (ai, bj, size) in merged {
        let tag = if i < ai && j < bj {
            Some("replace")
        } else if i < ai {
            Some("delete")
        } else if j < bj {
            Some("insert")
        } else {
            None
        };
        if let Some(tag) = tag {
            out.push((tag, i, ai, j, bj));
        }
        i = ai + size;
        j = bj + size;
    }
    out
}

/// Python `difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes()` 的等价实现。
pub(crate) fn opcodes(a: &[String], b: &[String]) -> Vec<(&'static str, usize, usize, usize, usize)> {
    opcodes_from(matching_blocks(a, b))
}

/// 同 `opcodes`，但按 Python 默认 `autojunk=True`（`mech_audit` 用）。
pub(crate) fn opcodes_autojunk(a: &[String], b: &[String]) -> Vec<(&'static str, usize, usize, usize, usize)> {
    opcodes_from(matching_blocks_autojunk(a, b))
}

fn excerpt(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn tokenize(s: &str) -> Vec<String> {
    TOKEN_RE.find_iter(s).map(|m| m.as_str().to_string()).collect()
}

/// 元数据指纹（ADR-0151 T2）：题名／作者／pubinfo 三处。
fn metadata_fingerprint(html: &str) -> Value {
    let e = crate::parser::parse_entry(html);
    let pubinfo = e["blocks"]
        .as_array()
        .and_then(|a| a.iter().find(|b| b["type"] == "pubinfo"))
        .cloned()
        .unwrap_or(Value::Null);
    json!({"title": e["title"], "authors": e["authors"], "pubinfo": pubinfo})
}

fn link_targets(html: &str) -> std::collections::BTreeSet<String> {
    HREF_RE.captures_iter(html).map(|c| c[1].to_string()).collect()
}

/// 变更摘要与建议级（ADR-0151 §2 阈值：T4 词元 ≤5 同段；T5 ≤5 段且 ≤15% 词元；其余 T6）。
/// 建议级为人审裁定的起点，不是裁定；机检不可得时从重。
fn change_summary(
    old_secs: &[Section],
    new_secs: &[Section],
    old_html: &str,
    new_html: &str,
    changes: &[Value],
) -> Value {
    let old_by: HashMap<&str, &Section> = old_secs.iter().map(|s| (s.anchor.as_str(), s)).collect();
    let new_by: HashMap<&str, &Section> = new_secs.iter().map(|s| (s.anchor.as_str(), s)).collect();
    let sections_added = new_secs
        .iter()
        .filter(|s| !old_by.contains_key(s.anchor.as_str()))
        .count();
    let sections_removed = old_secs
        .iter()
        .filter(|s| !new_by.contains_key(s.anchor.as_str()))
        .count();
    let mut changed_paragraphs = 0usize;
    let mut changed_tokens = 0usize;
    for s in new_secs {
        let Some(o) = old_by.get(s.anchor.as_str()) else {
            continue;
        };
        for (tag, i1, i2, j1, j2) in opcodes(&o.paras, &s.paras) {
            if tag == "equal" {
                continue;
            }
            changed_paragraphs += (i2 - i1).max(j2 - j1);
            let a = tokenize(&o.paras[i1..i2].join(" "));
            let b = tokenize(&s.paras[j1..j2].join(" "));
            for (t, a1, a2, b1, b2) in opcodes_autojunk(&a, &b) {
                if t != "equal" {
                    changed_tokens += (a2 - a1).max(b2 - b1);
                }
            }
        }
    }
    let total_tokens: usize = new_secs
        .iter()
        .flat_map(|s| s.paras.iter())
        .map(|p| TOKEN_RE.find_iter(p).count())
        .sum();
    let token_ratio = if total_tokens == 0 {
        0.0
    } else {
        changed_tokens as f64 / total_tokens as f64
    };
    let metadata_changed = metadata_fingerprint(old_html) != metadata_fingerprint(new_html);
    let links_changed = link_targets(old_html) != link_targets(new_html);
    let changed_anchors: std::collections::BTreeSet<&str> =
        changes.iter().filter_map(|c| c["anchor"].as_str()).collect();
    let titles_all_oir = !changes.is_empty()
        && changes.iter().all(|c| {
            c["title"]
                .as_str()
                .is_some_and(|t| t.starts_with("Other Internet Resources"))
        });
    let suggested = if changes.is_empty() {
        if metadata_changed {
            "T2"
        } else if links_changed {
            "T3"
        } else {
            "T1"
        }
    } else if sections_added > 0 || sections_removed > 0 {
        "T6"
    } else if titles_all_oir {
        "T3"
    } else if metadata_changed && changed_paragraphs <= 1 && changed_tokens <= 20 {
        "T2"
    } else if changed_tokens <= 5 && changed_paragraphs <= 1 {
        "T4"
    } else if changed_paragraphs <= 5 && token_ratio <= 0.15 {
        "T5"
    } else {
        "T6"
    };
    json!({
        "sections_added": sections_added,
        "sections_removed": sections_removed,
        "changed_sections": changed_anchors.len(),
        "changed_paragraphs": changed_paragraphs,
        "changed_tokens": changed_tokens,
        "total_tokens": total_tokens,
        "token_ratio": (token_ratio * 10000.0).round() / 10000.0,
        "metadata_changed": metadata_changed,
        "links_changed": links_changed,
        "suggested_tier": suggested,
    })
}

fn diff_sections(old: &[Section], new: &[Section]) -> Vec<Value> {
    let old_by: HashMap<&str, &Section> = old.iter().map(|s| (s.anchor.as_str(), s)).collect();
    let new_by: HashMap<&str, &Section> = new.iter().map(|s| (s.anchor.as_str(), s)).collect();
    let mut changes = Vec::new();
    for s in new {
        if !old_by.contains_key(s.anchor.as_str()) {
            changes.push(json!({
                "type": "added",
                "anchor": s.anchor,
                "title": s.title,
                "excerpt": s.paras.first().map_or_else(String::new, |p| excerpt(p, 120)),
            }));
        }
    }
    for s in old {
        if !new_by.contains_key(s.anchor.as_str()) {
            changes.push(json!({
                "type": "removed",
                "anchor": s.anchor,
                "title": s.title,
                "excerpt": s.paras.first().map_or_else(String::new, |p| excerpt(p, 120)),
            }));
        }
    }
    let old_titles: HashMap<&str, &str> = old.iter().map(|s| (s.title.as_str(), s.anchor.as_str())).collect();
    for s in new {
        if old_by.contains_key(s.anchor.as_str()) || s.anchor == "(intro)" {
            continue;
        }
        if let Some(&old_anchor) = old_titles.get(s.title.as_str())
            && !new_by.contains_key(old_anchor)
        {
            changes.push(json!({
                "type": "moved",
                "anchor": s.anchor,
                "title": s.title,
                "excerpt": format!("自锚 {old_anchor} 移入"),
            }));
        }
    }
    for s in new {
        let Some(o) = old_by.get(s.anchor.as_str()) else {
            continue;
        };
        for (tag, i1, i2, j1, j2) in opcodes(&o.paras, &s.paras) {
            if tag == "equal" {
                continue;
            }
            for p in &o.paras[i1..i2] {
                changes.push(json!({
                    "type": "removed",
                    "anchor": s.anchor,
                    "title": s.title,
                    "excerpt": excerpt(p, 160),
                }));
            }
            for p in &s.paras[j1..j2] {
                changes.push(json!({
                    "type": "added",
                    "anchor": s.anchor,
                    "title": s.title,
                    "excerpt": excerpt(p, 160),
                }));
            }
            if tag == "replace" && i1 == i2 && j1 == j2 {
                changes.push(json!({
                    "type": "modified",
                    "anchor": s.anchor,
                    "title": s.title,
                    "excerpt": "",
                }));
            }
        }
    }
    changes
}

fn normalize_title(t: &str) -> String {
    NORM_RE.replace_all(t, "").to_lowercase()
}

fn map_zh(root: &Path, changes: &mut [Value], zh_doc: &str) {
    if zh_doc.is_empty() {
        for c in changes {
            c["zh_doc"] = Value::Null;
            c["zh_section"] = json!("待建任务/待译名登记（无对应中文文档）");
            c["zh_line"] = Value::Null;
        }
        return;
    }
    let fp = root.join(zh_doc);
    let mut heads: Vec<(usize, String)> = Vec::new();
    let mut stub = true;
    if let Ok(text) = std::fs::read_to_string(&fp) {
        let lines: Vec<&str> = text.lines().collect();
        stub = lines.iter().filter(|l| !l.trim().is_empty()).count() <= 10;
        for (i, line) in lines.iter().enumerate() {
            if let Some(h) = HEADING_RE.captures(line) {
                heads.push((i + 1, h[1].to_string()));
            }
        }
    }
    for c in changes {
        c["zh_doc"] = json!(zh_doc);
        let title = c["title"].as_str().unwrap_or("");
        let tn = normalize_title(title);
        let mut hit: Option<(usize, String)> = None;
        for (i, h) in &heads {
            let hn = normalize_title(h);
            if !tn.is_empty() && (hn.contains(&tn) || tn.contains(&hn)) {
                hit = Some((*i, h.clone()));
                break;
            }
        }
        if hit.is_none() {
            for (i, h) in &heads {
                if SPECIAL.iter().any(|s| h.starts_with(s)) && SPECIAL.iter().any(|s| title.starts_with(s)) {
                    hit = Some((*i, h.clone()));
                    break;
                }
            }
        }
        if let Some((line, heading)) = hit {
            c["zh_section"] = json!(heading);
            c["zh_line"] = json!(line);
        } else if stub {
            c["zh_section"] = json!("译文存根（未翻译），翻译后按节插入该变更");
            c["zh_line"] = Value::Null;
        } else {
            c["zh_section"] = json!("节未找到（标题待人工对照）");
            c["zh_line"] = Value::Null;
        }
    }
}

fn load_divergences(root: &Path) -> Vec<Value> {
    let p = root.join("baseline").join("en-errata").join("divergences.json");
    std::fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v["divergences"].as_array().cloned())
        .unwrap_or_default()
}

fn divergence_for(root: &Path, path: &Path, pin: Option<&str>) -> Option<Value> {
    let rel = path
        .strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    load_divergences(root).into_iter().find(|d| {
        d["path"].as_str() == Some(rel.as_str()) && pin.is_none_or(|p| d["upstream_sha256"].as_str() == Some(p))
    })
}

fn sha256_file(path: &Path) -> Option<String> {
    std::fs::read(path).ok().map(|b| sha256_hex(&b))
}

fn main_pin(rec: &Value) -> Option<String> {
    rec["files"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|f| f["kind"].as_str() == Some("main"))
        .and_then(|f| f["sha256"].as_str())
        .map(str::to_string)
}

fn pristine_html(root: &Path, slug: &str, rec: &Value) -> Result<String, Value> {
    let old_path = root.join("html").join(slug).join("index.html");
    let pin = main_pin(rec);
    if let Some(pin) = &pin
        && sha256_file(&old_path).as_deref() == Some(pin.as_str())
    {
        return Ok(String::from_utf8_lossy(&std::fs::read(&old_path).unwrap_or_default()).to_string());
    }
    let Some(d) = divergence_for(root, &old_path, pin.as_deref()) else {
        return Err(json!({
            "slug": slug,
            "error": "本地 en/ 副本与原始钉不符且未登记分歧：先 `sep check divergence`（verify/register，ADR-0045）",
        }));
    };
    let rel = old_path
        .strip_prefix(root)
        .unwrap_or(&old_path)
        .to_string_lossy()
        .replace('\\', "/");
    let base = d["base_commit"].as_str().unwrap_or("");
    let out = std::process::Command::new("git")
        .args(["show", &format!("{base}:{rel}")])
        .current_dir(root)
        .output();
    match out {
        Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout).to_string()),
        _ => {
            let head: String = base.chars().take(10).collect();
            Err(json!({
                "slug": slug,
                "error": format!("原始字节不可取（base_commit {head}，需完整 git 历史）"),
            }))
        }
    }
}

fn relpath(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

/// 变更文件落 `specs/001-sep-sync-pipeline/compare/<slug>.json`。
/// 主文变更与 supplement-only 变更共用，避免后者只留在 envelope 里。
fn write_change_file(root: &Path, slug: &str, result: &mut Value) -> Result<(), String> {
    let outdir = root.join("specs").join("001-sep-sync-pipeline").join("compare");
    std::fs::create_dir_all(&outdir).map_err(|e| format!("建 {} 失败：{e}", outdir.display()))?;
    let out_path = outdir.join(format!("{slug}.json"));
    let text = serde_json::to_string_pretty(result).map_err(|e| format!("序列化变更文件失败：{e}"))? + "\n";
    crate::atomic_file::write_atomic_str(&out_path, &text)
        .map_err(|e| format!("写 {} 失败：{e}", out_path.display()))?;
    result["changes_file"] = json!(relpath(root, &out_path));
    Ok(())
}

fn write_change_error(slug: &str, err: &str) -> (Value, i32) {
    (
        json!({"slug": slug, "error": format!("E_WRITE: 写变更文件失败：{err}")}),
        EXIT_DATA_ERROR,
    )
}

/// 多包共享次级页的归属包（ADR-0112 裁定 A）：只由归属包建账，引用包不报。
/// 按包内文件名判定——引用包目录里出现的是同一文件名，但 `entries.files` 不登记它。
fn shared_file_owner(name: &str) -> Option<&'static str> {
    match name {
        "incompleteness-hilbert.html" => Some("goedel"),
        "basic-set-theory.html" => Some("set-theory"),
        _ => None,
    }
}

/// 按 `entries.files[]` 的 `kind=supplement` 与新包目录逐件比 sha256。
/// `added` 只收 bundle 目录出现而 entries 未登记的 html（排除 index.html 与 shared 引用件）。
fn compare_bundle(slug: &str, rec: &Value, bundle_dir: &Path) -> Vec<Value> {
    let mut out = Vec::new();
    let mut known: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for f in rec["files"].as_array().into_iter().flatten() {
        let Some(rel) = f["path"].as_str() else {
            continue;
        };
        known.insert(rel);
        if f["kind"].as_str() != Some("supplement") {
            continue;
        }
        let Some(name) = rel.rsplit('/').next() else {
            continue;
        };
        if let Some(owner) = shared_file_owner(name)
            && owner != slug
        {
            continue;
        }
        let old_sha = f["sha256"].as_str().unwrap_or("");
        match std::fs::read(bundle_dir.join(name)) {
            Ok(bytes) => {
                let new_sha = sha256_hex(&bytes);
                if new_sha != old_sha {
                    out.push(json!({
                        "path": rel,
                        "kind": "supplement",
                        "status": "changed",
                        "old_sha256": old_sha,
                        "new_sha256": new_sha,
                    }));
                }
            }
            Err(_) => out.push(json!({
                "path": rel,
                "kind": "supplement",
                "status": "missing",
                "old_sha256": old_sha,
                "new_sha256": "",
            })),
        }
    }
    if let Ok(entries) = std::fs::read_dir(bundle_dir) {
        let mut names: Vec<String> = entries
            .flatten()
            .filter_map(|e| e.file_name().to_str().map(str::to_string))
            .filter(|n| n.ends_with(".html") && n != "index.html")
            .collect();
        names.sort();
        for name in names {
            let rel = format!("html/{slug}/{name}");
            if known.contains(rel.as_str()) {
                continue;
            }
            if let Some(owner) = shared_file_owner(&name)
                && owner != slug
            {
                continue;
            }
            out.push(json!({
                "path": rel,
                "kind": "supplement",
                "status": "added",
                "old_sha256": "",
                "new_sha256": sha256_file(&bundle_dir.join(&name)).unwrap_or_default(),
            }));
        }
    }
    out
}

fn compare_slug(root: &Path, slug: &str, new_html: Option<&str>, bundle_dir: Option<&Path>) -> (Value, i32) {
    if !crate::slug::is_valid(slug) {
        return (json!({"slug": slug, "error": format!("非法 slug: {slug:?}")}), 2);
    }
    if let Some(dir) = bundle_dir
        && !dir.is_dir()
    {
        return (
            json!({"slug": slug, "error": format!("bundle 目录不存在：{}", dir.display())}),
            2,
        );
    }
    let Ok(text) = std::fs::read_to_string(root.join("baseline").join("entries.json")) else {
        return (json!({"slug": slug, "error": "baseline/entries.json 缺失"}), 2);
    };
    let Ok(base) = serde_json::from_str::<Value>(&text) else {
        return (json!({"slug": slug, "error": "baseline/entries.json 不可解析"}), 2);
    };
    let Some(rec) = base["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|r| r["slug"].as_str() == Some(slug))
    else {
        return (
            json!({"slug": slug, "error": format!("词条不在 baseline，先 `sep fetch entry {slug}`")}),
            2,
        );
    };
    // 073-A5.6 兼容：优先 zh_docs[0]，回落 zh_doc。
    let zh_doc = rec["zh_docs"]
        .as_array()
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .or_else(|| rec["zh_doc"].as_str())
        .unwrap_or("");
    let tmp = if let Some(p) = new_html {
        let path = PathBuf::from(p);
        if !path.is_file() {
            return (
                json!({"slug": slug, "error": format!("--html 文件不存在或不可读：{}", path.display())}),
                2,
            );
        }
        path
    } else {
        let dir = root.join("script").join("tmp");
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join(format!("compare-{slug}.html"));
        let url = format!("{BASE}/entries/{slug}/");
        match get(root, &url, Some(&p), 2) {
            Ok((200, _)) => p,
            Ok((st, _)) => {
                return (json!({"slug": slug, "error": format!("抓取 HTTP {st}")}), 2);
            }
            Err(e) => {
                return (json!({"slug": slug, "error": e.to_string()}), 2);
            }
        }
    };
    let main = main_pin(rec);
    if let Some(pin) = &main
        && sha256_file(&tmp).as_deref() == Some(pin.as_str())
    {
        let supplement_changes = bundle_dir.map(|dir| compare_bundle(slug, rec, dir)).unwrap_or_default();
        if !supplement_changes.is_empty() {
            let mut result = json!({
                "slug": slug,
                "changed": true,
                "changed_kind": "supplement",
                "main_unchanged": true,
                "compared_at": crate::summary_sync::utcnow_iso(),
                "supplement_changes": supplement_changes,
            });
            if let Err(err) = write_change_file(root, slug, &mut result) {
                return write_change_error(slug, &err);
            }
            return (result, 1);
        }
        return (
            json!({"slug": slug, "changed": false, "note": "英文源与原始网页钉一致（files[].sha256），无变更"}),
            0,
        );
    }
    let pristine = match pristine_html(root, slug, rec) {
        Ok(t) => t,
        Err(e) => return (e, 2),
    };
    let Ok(new_bytes) = std::fs::read(&tmp) else {
        return (
            json!({"slug": slug, "error": format!("新 HTML 不可读：{}", tmp.display())}),
            2,
        );
    };
    if new_bytes.is_empty() {
        return (
            json!({"slug": slug, "error": format!("新 HTML 为空（拒绝按空文本比较）：{}", tmp.display())}),
            2,
        );
    }
    let new_text = String::from_utf8_lossy(&new_bytes).to_string();
    let old_secs = parse_sections(&pristine);
    let new_secs = parse_sections(&new_text);
    let mut changes = diff_sections(&old_secs, &new_secs);
    map_zh(root, &mut changes, zh_doc);
    let supplement_changes = bundle_dir.map(|dir| compare_bundle(slug, rec, dir)).unwrap_or_default();
    let main_changed = !changes.is_empty();
    let changed = main_changed || !supplement_changes.is_empty();
    let anchors: std::collections::HashSet<&str> = changes.iter().filter_map(|c| c["anchor"].as_str()).collect();
    let summary = change_summary(&old_secs, &new_secs, &pristine, &new_text, &changes);
    eprintln!(
        "[compare] {slug}: {} 处变更（建议级 {}）",
        changes.len(),
        summary["suggested_tier"].as_str().unwrap_or("—")
    );
    let mut result = json!({
        "slug": slug,
        "changed": changed,
        "changed_kind": if main_changed { "main" } else { "supplement" },
        "compared_at": crate::summary_sync::utcnow_iso(),
        "new_snapshot": relpath(root, &tmp),
        "sections_changed": anchors.len(),
        "summary": summary,
        "changes": changes,
        "supplement_changes": supplement_changes,
    });
    if changed && let Err(err) = write_change_file(root, slug, &mut result) {
        return write_change_error(slug, &err);
    }
    (result, if changed { 1 } else { 0 })
}

/// CLI 入口：`sep compare <slug>... [--html PATH] [--bundle DIR] [--en-lint-gate]`。
pub fn run(
    root: &Path,
    slugs: &[String],
    html_path: Option<&str>,
    bundle_path: Option<&str>,
    en_lint_gate: bool,
) -> Envelope {
    if slugs.is_empty() {
        return Envelope::new("compare", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_NO_SLUG", "至少给一个 slug")]);
    }
    let mut results = Vec::new();
    let mut code = EXIT_OK;
    let mut changed_slugs: Vec<String> = Vec::new();
    for slug in slugs {
        let single = slugs.len() == 1;
        let new_html = if single { html_path } else { None };
        let bundle_dir = if single { bundle_path.map(Path::new) } else { None };
        let (res, rc) = compare_slug(root, slug, new_html, bundle_dir);
        if rc == 1 {
            changed_slugs.push(slug.clone());
        }
        code = code.max(rc);
        results.push(res);
    }
    let mut data = json!({"results": results});
    // 1.3 门（073-A2.5b）：只对有变更的 slug 复检现盘 en 件。
    // 默认只报告不改退出码（1 已被“有变更”占用）；`--en-lint-gate` 时红→3。
    if !changed_slugs.is_empty() {
        let gate = crate::checks::en_lint::lint_slugs(root, &changed_slugs, en_lint_gate);
        if en_lint_gate && gate.get("status").and_then(|v| v.as_str()) == Some("fail") {
            code = 3.max(code);
        }
        data["en_gate"] = gate;
    }
    let env = Envelope::new("compare", code).with_data(data);
    if code == EXIT_DATA_ERROR {
        let mut errors: Vec<Diagnostic> = results
            .iter()
            .filter_map(|r| r["error"].as_str())
            .map(|e| {
                let code = if e.starts_with("E_WRITE") {
                    "E_WRITE"
                } else {
                    "E_COMPARE"
                };
                Diagnostic::error(code, e.to_string())
            })
            .collect();
        if errors.is_empty() {
            errors.push(Diagnostic::error("E_COMPARE", "比较失败"));
        }
        env.with_errors(errors)
    } else {
        env
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ss(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn opcodes_replace_insert_delete() {
        assert_eq!(
            opcodes(&ss(&["a", "b", "c"]), &ss(&["a", "x", "c"])),
            vec![("replace", 1, 2, 1, 2)]
        );
        assert_eq!(
            opcodes(&ss(&["a", "c"]), &ss(&["a", "b", "c"])),
            vec![("insert", 1, 1, 1, 2)]
        );
        assert_eq!(
            opcodes(&ss(&["a", "b", "c"]), &ss(&["a", "c"])),
            vec![("delete", 1, 2, 1, 1)]
        );
    }

    #[test]
    fn parse_sections_intro_and_h2() {
        let html = r#"<!-- BEGIN ARTICLE HTML -->
<p>intro</p>
<h2><a id="s1">One</a></h2><p>first</p><ul><li>x</li></ul>
<h2><a id="s2">Two</a></h2><p>second</p>
<!-- END ARTICLE HTML -->"#;
        let secs = parse_sections(html);
        assert_eq!(secs.len(), 3);
        assert_eq!(secs[0].anchor, "(intro)");
        assert_eq!(secs[0].paras, vec!["intro"]);
        assert_eq!(secs[1].anchor, "s1");
        assert_eq!(secs[1].paras[0], "first");
        assert_eq!(secs[2].title, "Two");
    }

    #[test]
    fn parse_sections_old_name_anchor_and_new_h2_id() {
        // 旧页形态：<h2><a name="…">Title</a></h2>
        let old = r#"<!-- BEGIN ARTICLE HTML -->
<p>intro</p>
<h2><a name="s1">One</a></h2><p>first</p>
<h2><a name="s2">Two</a></h2><p>second</p>
<!-- END ARTICLE HTML -->"#;
        let secs = parse_sections(old);
        assert_eq!(secs.len(), 3);
        assert_eq!(secs[1].anchor, "s1");
        assert_eq!(secs[1].title, "One");
        assert_eq!(secs[2].anchor, "s2");
        // 新页形态：<h2 id="…">Title</h2>
        let new = r#"<!-- BEGIN ARTICLE HTML -->
<p>intro</p>
<h2 id="s1">One</h2><p>first</p>
<h2 id="s2">Two</h2><p>second</p>
<!-- END ARTICLE HTML -->"#;
        let secs2 = parse_sections(new);
        assert_eq!(secs2.len(), 3);
        assert_eq!(secs2[1].anchor, "s1");
        assert_eq!(secs2[1].title, "One");
        assert_eq!(secs2[2].anchor, "s2");
        // 跨形态同锚同文：节级差集为空（改版只换标记不应报变更）
        assert!(diff_sections(&secs, &secs2).is_empty());
    }

    #[test]
    fn parse_sections_h2_without_anchor_skipped() {
        let html = r#"<!-- BEGIN ARTICLE HTML -->
<p>intro</p>
<h2>No anchor</h2><p>body</p>
<h2 id="s1">One</h2><p>first</p>
<!-- END ARTICLE HTML -->"#;
        let secs = parse_sections(html);
        assert_eq!(secs.len(), 2);
        assert_eq!(secs[1].anchor, "s1");
        assert_eq!(secs[1].title, "One");
    }

    #[test]
    fn change_summary_suggested_tiers() {
        let old = "<html><head><meta name=\"citation_author\" content=\"A\" /></head><body><!-- BEGIN ARTICLE HTML -->\n<h2 id=\"s1\">One</h2><p>alpha beta gamma delta epsilon zeta eta theta iota kappa <a href=\"https://example.com/old\">link</a></p>\n<h2 id=\"s2\">Two</h2><p>lambda mu nu xi omicron pi rho sigma tau upsilon</p>\n<!-- END ARTICLE HTML --></body></html>";
        let old_secs = parse_sections(old);
        let tier = |new: &str| -> Value {
            let ns = parse_sections(new);
            let ch = diff_sections(&old_secs, &ns);
            change_summary(&old_secs, &ns, old, new, &ch)
        };
        // T1 格式层：仅标记变（文本流相同）
        let s = tier(&old.replace("<h2 id=\"s1\">", "<h2 class=\"x\" id=\"s1\">"));
        assert_eq!(s["suggested_tier"], "T1", "{s}");
        // T3 链接层：仅 href 变
        let s = tier(&old.replace("https://example.com/old", "https://example.com/new"));
        assert_eq!(s["suggested_tier"], "T3", "{s}");
        // T2 元数据层：仅作者变
        let s = tier(&old.replace("content=\"A\"", "content=\"B\""));
        assert_eq!(s["suggested_tier"], "T2", "{s}");
        // T4 字词层：同段一词之改
        let s = tier(&old.replace("alpha", "alfa"));
        assert_eq!(s["suggested_tier"], "T4", "{s}");
        assert_eq!(s["changed_tokens"], 1, "{s}");
        // T5 段节层：两段各一词之改
        let s = tier(&old.replace("alpha", "alfa").replace("lambda", "lamda"));
        assert_eq!(s["suggested_tier"], "T5", "{s}");
        // T6 全量层：新增一节
        let s = tier(&old.replace(
            "<!-- END ARTICLE HTML -->",
            "<h2 id=\"s3\">Three</h2><p>new section</p>\n<!-- END ARTICLE HTML -->",
        ));
        assert_eq!(s["suggested_tier"], "T6", "{s}");
        assert_eq!(s["sections_added"], 1, "{s}");
    }

    #[test]
    fn diff_sections_add_remove_move_modify() {
        let old = vec![
            Section {
                anchor: "s1".into(),
                title: "A".into(),
                paras: ss(&["p1"]),
            },
            Section {
                anchor: "s2".into(),
                title: "B".into(),
                paras: ss(&["p2"]),
            },
        ];
        let new = vec![
            Section {
                anchor: "s1".into(),
                title: "A".into(),
                paras: ss(&["p1x"]),
            },
            Section {
                anchor: "s3".into(),
                title: "B".into(),
                paras: ss(&["p2"]),
            },
        ];
        let ch = diff_sections(&old, &new);
        let types: Vec<&str> = ch.iter().filter_map(|c| c["type"].as_str()).collect();
        assert!(types.contains(&"removed"));
        assert!(types.contains(&"moved"));
        assert!(types.contains(&"added"));
        assert!(ch.iter().any(|c| c["excerpt"] == "p1"));
        assert!(ch.iter().any(|c| c["excerpt"] == "p1x"));
    }

    #[test]
    fn bundle_detects_supplement_change_shared_and_added() {
        let dir = std::env::temp_dir().join(format!("sep-bundle-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("sup.html"), b"new-sup").unwrap();
        std::fs::write(dir.join("incompleteness-hilbert.html"), b"new-shared").unwrap();
        let rec = json!({"slug":"goedel","files":[
            {"path":"html/goedel/index.html","sha256":"m","kind":"main"},
            {"path":"html/goedel/sup.html","sha256":"old","kind":"supplement"},
            {"path":"html/goedel/incompleteness-hilbert.html","sha256":"old","kind":"supplement"},
            {"path":"html/goedel/documents.html","sha256":"x","kind":"supplement"}
        ]});
        let out = compare_bundle("goedel", &rec, &dir);
        let status = |path: &str| {
            out.iter()
                .find(|v| v["path"].as_str() == Some(path))
                .and_then(|v| v["status"].as_str())
                .unwrap_or("")
        };
        assert_eq!(status("html/goedel/sup.html"), "changed");
        assert_eq!(status("html/goedel/incompleteness-hilbert.html"), "changed");
        assert_eq!(status("html/goedel/documents.html"), "missing");

        let rec_ref = json!({"slug":"goedel-incompleteness","files":[
            {"path":"html/goedel-incompleteness/sup1.html","sha256":"s1","kind":"supplement"}
        ]});
        let out_ref = compare_bundle("goedel-incompleteness", &rec_ref, &dir);
        assert!(
            !out_ref
                .iter()
                .any(|v| v["path"].as_str().unwrap_or("").contains("incompleteness-hilbert")),
            "引用包不得对 shared 件建账：{out_ref:?}"
        );

        std::fs::write(dir.join("new-sup.html"), b"new").unwrap();
        let out_add = compare_bundle("goedel-incompleteness", &rec_ref, &dir);
        assert!(
            out_add
                .iter()
                .any(|v| { v["path"] == "html/goedel-incompleteness/new-sup.html" && v["status"] == "added" })
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn map_zh_finds_heading_and_stub() {
        let root = std::env::temp_dir().join(format!("sep-compare-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("zh").join("a")).unwrap();
        std::fs::write(root.join("zh").join("a").join("x.md"), "# X\n\n## 第一节\nbody\n").unwrap();
        let mut changes = vec![json!({"type":"added","anchor":"s1","title":"第一节","excerpt":""})];
        map_zh(&root, &mut changes, "zh/a/x.md");
        assert_eq!(changes[0]["zh_line"], 3);
        assert_eq!(changes[0]["zh_section"], "第一节");
        let mut none = vec![json!({"type":"added","anchor":"s1","title":"x","excerpt":""})];
        map_zh(&root, &mut none, "");
        assert!(none[0]["zh_section"].as_str().unwrap().contains("待建任务"));
        std::fs::remove_dir_all(&root).ok();
    }

    // 073-A3.1 第 19 批：对齐 `test_compare.py`。

    const HTML_TWO_SECTIONS: &str = r#"<!-- BEGIN ARTICLE HTML -->
<p>导言段落。</p>
<h2><a id="sec-1">1. First Section</a></h2>
<p>第一段。</p>
<p>第二段。</p>
<h2><a id="sec-2">2. Second Section</a></h2>
<p>表格与列表内容。</p>
<!-- END ARTICLE HTML -->
"#;

    #[test]
    fn parse_sections_two_sections_anchors_and_normalization() {
        let secs = parse_sections(HTML_TWO_SECTIONS);
        let anchors: Vec<&str> = secs.iter().map(|s| s.anchor.as_str()).collect();
        assert_eq!(anchors, vec!["(intro)", "sec-1", "sec-2"]);
        assert!(secs[0].paras[0].contains("导言段落。"), "{:?}", secs[0].paras);
        assert!(
            secs[1].paras.iter().any(|p| p.contains("第一段。")),
            "{:?}",
            secs[1].paras
        );
        for s in &secs {
            for p in &s.paras {
                assert_eq!(p, p.trim(), "段落须规范化：{p:?}");
            }
        }
    }

    #[test]
    fn diff_sections_no_change_is_empty() {
        let old = parse_sections(HTML_TWO_SECTIONS);
        let new = parse_sections(HTML_TWO_SECTIONS);
        assert!(diff_sections(&old, &new).is_empty());
    }

    #[test]
    fn diff_sections_modified_paragraph() {
        let modified = HTML_TWO_SECTIONS.replace("第二段。", "第二段（修订版）。");
        let changes = diff_sections(&parse_sections(HTML_TWO_SECTIONS), &parse_sections(&modified));
        let types: Vec<&str> = changes.iter().filter_map(|c| c["type"].as_str()).collect();
        assert!(types.contains(&"removed") && types.contains(&"added"), "{types:?}");
        assert!(
            changes
                .iter()
                .any(|c| c["type"] == "added" && c["excerpt"].as_str().unwrap_or("").contains("修订版")),
            "{changes:?}"
        );
        assert!(changes.iter().all(|c| c["anchor"] == "sec-1"), "{changes:?}");
    }

    #[test]
    fn diff_sections_removed_and_added_section() {
        let removed = HTML_TWO_SECTIONS.replace(
            "<h2><a id=\"sec-2\">2. Second Section</a></h2>\n<p>表格与列表内容。</p>\n",
            "",
        );
        let changes = diff_sections(&parse_sections(HTML_TWO_SECTIONS), &parse_sections(&removed));
        assert!(
            changes.iter().any(|c| c["type"] == "removed" && c["anchor"] == "sec-2"),
            "{changes:?}"
        );
        let added = HTML_TWO_SECTIONS.replace(
            "<!-- END ARTICLE HTML -->",
            "<h2><a id=\"sec-3\">3. Third Section</a></h2>\n<p>新节内容。</p>\n<!-- END ARTICLE HTML -->",
        );
        let changes = diff_sections(&parse_sections(HTML_TWO_SECTIONS), &parse_sections(&added));
        assert!(
            changes.iter().any(|c| c["type"] == "added" && c["anchor"] == "sec-3"),
            "{changes:?}"
        );
    }

    #[test]
    fn diff_sections_intro_modified_detected() {
        let old_html = r#"<!-- BEGIN ARTICLE HTML -->
<p>导言旧句。</p>
<h2><a id="sec-1">1. First Section</a></h2>
<p>第一段。</p>
<!-- END ARTICLE HTML -->
"#;
        let new_html = old_html.replace("导言旧句。", "导言新句（上游修订）。");
        let changes = diff_sections(&parse_sections(old_html), &parse_sections(&new_html));
        assert!(changes.iter().any(|c| c["anchor"] == "(intro)"), "{changes:?}");
    }

    #[test]
    fn map_zh_numbered_heading_line() {
        let root = std::env::temp_dir().join(format!("sep-compare-map-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("a")).unwrap();
        std::fs::write(root.join("a").join("x.md"), "# X\n\n## 3. Third Section\n\n正文。\n").unwrap();
        let mut changes = vec![json!({"type":"added","anchor":"sec-3","title":"3. Third Section","excerpt":""})];
        map_zh(&root, &mut changes, "a/x.md");
        assert_eq!(changes[0]["zh_line"], 3);
        assert_eq!(changes[0]["zh_section"], "3. Third Section");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn compare_slug_rejects_invalid_slug_before_path_use() {
        for bad in ["../x", "a/b", "-lead", ""] {
            let (res, code) = compare_slug(Path::new("."), bad, None, None);
            assert_eq!(code, 2, "slug {bad:?}");
            assert!(res["error"].as_str().unwrap_or("").contains("非法 slug"), "{res}");
        }
    }

    fn compare_fixture(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "sep-compare-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("baseline")).unwrap();
        std::fs::create_dir_all(root.join("html").join("alpha")).unwrap();
        let pristine = HTML_TWO_SECTIONS.as_bytes();
        std::fs::write(root.join("html").join("alpha").join("index.html"), pristine).unwrap();
        let entries = json!({"entries": [{
            "slug": "alpha",
            "zh_doc": "",
            "files": [{
                "path": "html/alpha/index.html",
                "sha256": sha256_hex(pristine),
                "kind": "main"
            }]
        }]});
        std::fs::write(
            root.join("baseline").join("entries.json"),
            serde_json::to_string_pretty(&entries).unwrap(),
        )
        .unwrap();
        root
    }

    /// C-40：--html 不存在必须报输入错误（退出码 2），不得按空文本比出“整篇删除”。
    #[test]
    fn compare_slug_missing_html_input_is_error_not_all_removed() {
        let root = compare_fixture("missing-html");
        let missing = root.join("no-such-input.html");
        let (res, code) = compare_slug(&root, "alpha", Some(missing.to_str().unwrap()), None);
        assert_eq!(code, 2, "{res}");
        assert!(
            res["error"].as_str().unwrap_or("").contains("不存在"),
            "缺 --html 应报输入错误：{res}"
        );
        assert!(res.get("changed").is_none(), "不得产出 changed 结果：{res}");
        assert!(!root.join("specs").exists(), "不得写变更文件");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// C-40：空 --html 文件不得被当成“旧文全部移除”。
    #[test]
    fn compare_slug_empty_html_input_is_error_not_all_removed() {
        let root = compare_fixture("empty-html");
        let empty = root.join("empty.html");
        std::fs::write(&empty, b"").unwrap();
        let (res, code) = compare_slug(&root, "alpha", Some(empty.to_str().unwrap()), None);
        assert_eq!(code, 2, "{res}");
        assert!(res["error"].as_str().unwrap_or("").contains("为空"), "{res}");
        assert!(res.get("changed").is_none(), "{res}");
        assert!(!root.join("specs").exists(), "不得写变更文件");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn compare_slug_change_file_write_failure_reports_e_write() {
        let root = compare_fixture("write-fail");
        let input = root.join("revised.html");
        let modified = HTML_TWO_SECTIONS.replace("第二段。", "第二段（修订）。");
        std::fs::write(&input, modified).unwrap();
        // specs 是文件 → 变更文件目录无法创建
        std::fs::write(root.join("specs"), "blocker").unwrap();
        let (res, code) = compare_slug(&root, "alpha", Some(input.to_str().unwrap()), None);
        assert_eq!(code, EXIT_DATA_ERROR, "{res}");
        assert!(res["error"].as_str().unwrap_or("").starts_with("E_WRITE"), "{res}");
        assert!(res.get("changes_file").is_none(), "写失败不得声称 changes_file：{res}");
        let env = run(
            &root,
            &["alpha".to_string()],
            Some(input.to_str().unwrap()),
            None,
            false,
        );
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_WRITE"), "{:?}", env.errors);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// C-42：base_commit 含非 ASCII 时错误信封不得按字节切片 panic。
    #[test]
    fn pristine_html_non_ascii_base_commit_does_not_panic() {
        let root = compare_fixture("non-ascii-base");
        let pin = sha256_hex(HTML_TWO_SECTIONS.as_bytes());
        // 本地 html 与钉不符 → 走 divergence 分支；base_commit 为非法提交名且含多字节字符。
        std::fs::write(root.join("html").join("alpha").join("index.html"), b"tampered").unwrap();
        std::fs::create_dir_all(root.join("baseline").join("en-errata")).unwrap();
        let base_commit = "中文基线提交（非 ASCII）";
        let div = json!({"divergences": [{
            "path": "html/alpha/index.html",
            "upstream_sha256": pin,
            "base_commit": base_commit,
        }]});
        std::fs::write(
            root.join("baseline").join("en-errata").join("divergences.json"),
            serde_json::to_string_pretty(&div).unwrap(),
        )
        .unwrap();
        let rec = json!({"files": [{
            "path": "html/alpha/index.html",
            "sha256": pin.clone(),
            "kind": "main",
        }]});
        let err = pristine_html(&root, "alpha", &rec).expect_err("git show 失败应返回错误信封");
        let msg = err["error"].as_str().unwrap_or("");
        assert!(msg.contains("base_commit"), "{msg}");
        let head: String = base_commit.chars().take(10).collect();
        assert!(msg.contains(&head), "应含截断的 10 个字符：{msg}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
