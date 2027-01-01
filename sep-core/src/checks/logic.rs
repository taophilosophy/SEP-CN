//! q2 逻辑一致性扫描器（064 T093；`tools/logic_audit.py` 移植）。
//! 机检为筛、人审为判；`--init` 写 `state/axis/<slug>.logic.jsonl`。

use crate::axis;
use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use fancy_regex::Regex as FRegex;
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

static OPERATORS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    vec![
        ("all", Regex::new(r"(?i)\b(all|every|each)\b").unwrap()),
        ("some", Regex::new(r"(?i)\b(some|several|a few)\b").unwrap()),
        ("no", Regex::new(r"(?i)\b(no|none|nobody|nothing)\b").unwrap()),
        ("not", Regex::new(r"(?i)\b(not|never)\b").unwrap()),
        ("if", Regex::new(r"(?i)\b(if|provided that|in case)\b").unwrap()),
        ("unless", Regex::new(r"(?i)\b(unless)\b").unwrap()),
        ("must", Regex::new(r"(?i)\b(must|has to|have to)\b").unwrap()),
        ("should", Regex::new(r"(?i)\b(should|ought)\b").unwrap()),
        ("may", Regex::new(r"(?i)\b(may|might|can)\b").unwrap()),
    ]
});
static ZH: LazyLock<Vec<(&'static str, Vec<Regex>)>> = LazyLock::new(|| {
    let mk = |pats: &[&str]| -> Vec<Regex> { pats.iter().map(|p| Regex::new(p).unwrap()).collect() };
    vec![
        (
            "all",
            mk(&["所有", "每个", "每一", "一切", "都", "全部", "凡", "均", "皆"]),
        ),
        (
            "some",
            mk(&["有些", "某些", "有的", "一些", "部分", "某个", "某种", "若干", "一部分"]),
        ),
        (
            "no",
            mk(&["没有", "无", "都不", "没有任何", "没有一个", "并不", "毫无"]),
        ),
        ("not", mk(&["不", "没", "非", "未", "别", "无"])),
        ("if", mk(&["如果", "若", "假如", "倘若", "要是", "一旦"])),
        ("unless", mk(&["除非"])),
        ("must", mk(&["必须", "务必", "一定要", "不得不", "只能"])),
        ("should", mk(&["应当", "应该", "理应", "应"])),
        ("may", mk(&["可以", "可能", "也许", "或许", "能够", "能", "可"])),
    ]
});
static STRONG_OPS: [&str; 35] = [
    "所有",
    "每个",
    "每一",
    "任何",
    "有些",
    "某些",
    "有的",
    "没有",
    "并非",
    "除非",
    "只有",
    "必须",
    "应当",
    "应该",
    "必然",
    "必定",
    "可能",
    "如果",
    "若",
    "假如",
    "一旦",
    "无论",
    "不管",
    "不仅",
    "而是",
    "或者",
    "要么",
    "全部",
    "无一",
    "至少",
    "至多",
    "至多",
    "充分",
    "必要",
    "当且仅当",
];
static EN_NEG: LazyLock<FRegex> = LazyLock::new(|| FRegex::new(r"(?i)\b(not|no|never|none)\b").unwrap());
static EN_QUANT: LazyLock<FRegex> = LazyLock::new(|| FRegex::new(r"(?i)\b(all|every|each|any|some)\b").unwrap());
static ZH_NEG: LazyLock<FRegex> = LazyLock::new(|| {
    FRegex::new(
        r"(?:并非|不是|没有|不(?!同|仅|但|断|久|妨|得|管|论|如|少|只|光|失|外|禁|觉|免|无|啻|过|由)|没|非(?!常|但|仅)|未(?!来|必))",
    )
    .unwrap()
});
static ZH_QUANT: LazyLock<FRegex> =
    LazyLock::new(|| FRegex::new(r"(所有|每个|每一|任何|任一|有些|某些|都|全部|无一)").unwrap());
static SENT_SPLIT: LazyLock<FRegex> = LazyLock::new(|| FRegex::new(r"(?<=[。！？；])\s*|(?<=[.!?])\s+").unwrap());

#[derive(Debug, Serialize)]
struct FileReport {
    path: String,
    slug: String,
    sentences: usize,
    candidates: usize,
    samples: Vec<Value>,
}

#[derive(Debug, Serialize)]
struct Report {
    schema: &'static str,
    files: Vec<FileReport>,
    problems: Vec<String>,
}

fn split_sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut last = 0usize;
    for m in SENT_SPLIT.find_iter(text).flatten() {
        out.push(text[last..m.start()].to_string());
        last = m.end();
    }
    out.push(text[last..].to_string());
    out
}

fn scope_pattern(text: &str, neg: &FRegex, quant: &FRegex) -> Option<(bool, bool)> {
    let mn = neg.find(text).ok().flatten()?;
    let mq = quant.find(text).ok().flatten()?;
    Some((mn.start() < mq.start(), mq.start() < mn.start()))
}

fn scope_seq(text: &str, neg: &FRegex, quant: &FRegex) -> Vec<&'static str> {
    let mut seq = Vec::new();
    for sent in split_sentences(text) {
        if sent.chars().count() < 4 {
            continue;
        }
        if let Some((neg_first, _q)) = scope_pattern(&sent, neg, quant) {
            seq.push(if neg_first { "neg_first" } else { "quant_first" });
        }
    }
    seq
}

fn scope_candidates(sec: &str, eloc: usize, en: &str, zloc: usize, zh: &str) -> Vec<Value> {
    let es: BTreeSet<&str> = scope_seq(en, &EN_NEG, &EN_QUANT).into_iter().collect();
    let zs: BTreeSet<&str> = scope_seq(zh, &ZH_NEG, &ZH_QUANT).into_iter().collect();
    if es.is_empty() || zs.is_empty() || es == zs {
        return Vec::new();
    }
    let signal = if es.is_disjoint(&zs) { "strong" } else { "partial" };
    vec![json!({
        "rule": "L-3/4 scope",
        "signal": signal,
        "en_pattern": es.into_iter().collect::<Vec<_>>().join(","),
        "zh_pattern": zs.into_iter().collect::<Vec<_>>().join(","),
        "sec": sec,
        "en_block": eloc,
        "zh_block": zloc,
        "en": axis::snippet(en, 90),
        "zh": axis::snippet(zh, 90),
        "note": "否定与量词同句模式不一致：核对辖域（L-3/L-4）",
    })]
}

fn is_logic_bearing(sent: &str) -> bool {
    if STRONG_OPS.iter().any(|op| sent.contains(op)) {
        return true;
    }
    sent.matches('；').count() + sent.matches('，').count() >= 4
}

fn en_sections(root: &Path, slug: &str) -> Vec<(String, String)> {
    let first = slug.chars().next().map(|c| c.to_string()).unwrap_or_default();
    let path = root.join("en").join(first).join(format!("{slug}.md"));
    match axis::read_doc(&path) {
        Some(text) => axis::h2_sections(&text),
        None => Vec::new(),
    }
}

fn candidates(root: &Path, slug: &str, zh_text: &str) -> Vec<Value> {
    let es = en_sections(root, slug);
    let zs = axis::h2_sections(zh_text);
    if es.is_empty() || es.len() != zs.len() {
        return vec![
            json!({"rule": "align", "detail": format!("节数不对齐（en {} / zh {}），跳过配对", es.len(), zs.len())}),
        ];
    }
    let mut out = Vec::new();
    let mut skipped = 0usize;
    for ((eh, ebody), (_zh, zbody)) in es.iter().zip(zs.iter()) {
        let eb = axis::prose_blocks(ebody);
        let zb = axis::prose_blocks(zbody);
        if eb.len() != zb.len() {
            skipped += 1;
            continue;
        }
        for ((eloc, e), (zloc, z)) in eb.iter().zip(zb.iter()) {
            out.extend(scope_candidates(eh, *eloc, e, *zloc, z));
            for (op, ere) in OPERATORS.iter() {
                let ec = ere.find_iter(e).count();
                if ec == 0 {
                    continue;
                }
                let zc: usize = ZH
                    .iter()
                    .find(|(k, _)| k == op)
                    .map(|(_, pats)| pats.iter().map(|p| p.find_iter(z).count()).sum())
                    .unwrap_or(0);
                if ec > zc {
                    out.push(json!({
                        "rule": "L-3/4/5/6",
                        "op": op,
                        "sec": eh,
                        "en_block": eloc,
                        "zh_block": zloc,
                        "en_count": ec,
                        "zh_count": zc,
                        "en": axis::snippet(e, 70),
                        "zh": axis::snippet(z, 70),
                    }));
                }
            }
        }
    }
    if skipped > 0 {
        out.push(json!({"rule": "align", "detail": format!("{skipped} 节块数不一致，已跳过")}));
    }
    out
}

fn text_sha256(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    crate::hex_lower(hasher.finalize())
}

fn skeleton(slug: &str, text: &str, text_sha256: &str) -> Vec<Value> {
    axis::sentences(text)
        .into_iter()
        .enumerate()
        .map(|(i, (line_no, _start, sent))| {
            let bearing = is_logic_bearing(&sent);
            json!({
                "id": format!("p-{slug}-{:04}", i + 1),
                "loc": format!("L{line_no}"),
                "zh": sent,
                "props": [],
                "mapping": "1:1",
                "logic_bearing": bearing,
                "verdict": if bearing { "pending" } else { "trivial" },
                "reviewer": "",
                "text_sha256": text_sha256,
            })
        })
        .collect()
}

fn load_jsonl(path: &Path) -> Option<Vec<Value>> {
    let text = axis::read_doc(path)?;
    Some(
        text.lines()
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .collect(),
    )
}

/// 按句文＋出现序号认领旧骨架中同一句的裁定，重跑 `--init` 时保留人工 verdict／reviewer／note。
fn merge_old_verdicts(rows: &mut [Value], old: &[Value]) {
    let mut index: HashMap<(String, usize), &Value> = HashMap::new();
    let mut seen: HashMap<&str, usize> = HashMap::new();
    for r in old {
        let Some(zh) = r.get("zh").and_then(Value::as_str) else {
            continue;
        };
        let slot = seen.entry(zh).or_insert(0);
        index.insert((zh.to_string(), *slot), r);
        *slot += 1;
    }
    let mut seen_new: HashMap<String, usize> = HashMap::new();
    for r in rows.iter_mut() {
        let Some(zh) = r.get("zh").and_then(Value::as_str).map(str::to_string) else {
            continue;
        };
        let slot = {
            let entry = seen_new.entry(zh.clone()).or_insert(0);
            let cur = *entry;
            *entry += 1;
            cur
        };
        let Some(old_row) = index.get(&(zh, slot)) else {
            continue;
        };
        let Some(obj) = r.as_object_mut() else {
            continue;
        };
        if let Some(v) = old_row.get("verdict").and_then(Value::as_str)
            && !v.is_empty()
            && v != "pending"
        {
            obj.insert("verdict".to_string(), json!(v));
        }
        for field in ["reviewer", "note"] {
            if let Some(v) = old_row.get(field)
                && !v.is_null()
            {
                obj.insert(field.to_string(), v.clone());
            }
        }
    }
}

fn encode_jsonl(rows: &[Value]) -> Result<String, String> {
    let mut body = String::new();
    for r in rows {
        let line = serde_json::to_string(r).map_err(|e| e.to_string())?;
        body.push_str(&line);
        body.push('\n');
    }
    Ok(body)
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or_else(|| format!("无父目录：{}", path.display()))?;
    fs::create_dir_all(dir).map_err(|e| format!("建目录失败 {}：{e}", dir.display()))?;
    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("logic");
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    if let Err(e) = fs::write(&tmp, text) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("写临时文件失败 {}：{e}", tmp.display()));
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("替换失败 {}：{e}", path.display()));
    }
    Ok(())
}

fn gate(root: &Path, slug: &str, rows: &[Value]) -> Vec<String> {
    let path = root.join("state").join("axis").join(format!("{slug}.logic.jsonl"));
    let Some(saved) = load_jsonl(&path) else {
        return vec!["骨架缺失：先跑 --init".to_string()];
    };
    let mut probs = Vec::new();
    let saved_hash = saved
        .first()
        .and_then(|r| r.get("text_sha256"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let current_hash = rows
        .first()
        .and_then(|r| r.get("text_sha256"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if !saved.is_empty() && saved_hash.is_empty() {
        probs.push("骨架缺 text_sha256（schema v2）：重跑 --init".to_string());
    } else if !saved.is_empty() && saved_hash != current_hash {
        probs.push("骨架过期：正文 text_sha256 已变化，重跑 --init 并复核".to_string());
    }
    if saved.len() != rows.len() {
        probs.push(format!(
            "覆盖率不足：骨架 {} / 当前散句 {}（应一一对应，重跑 --init）",
            saved.len(),
            rows.len()
        ));
    } else if !saved.is_empty() {
        for (old, cur) in saved.iter().zip(rows.iter()) {
            let old_id = old.get("id").and_then(Value::as_str).unwrap_or("");
            let cur_id = cur.get("id").and_then(Value::as_str).unwrap_or("");
            let same = old.get("zh").and_then(Value::as_str) == cur.get("zh").and_then(Value::as_str)
                && old.get("loc").and_then(Value::as_str) == cur.get("loc").and_then(Value::as_str);
            if old_id != cur_id || !same {
                probs.push(format!("骨架与正文错位：{old_id}（重跑 --init）"));
                break;
            }
        }
    }
    for r in &saved {
        let v = r.get("verdict").and_then(|x| x.as_str()).unwrap_or("");
        if v.is_empty() || v == "pending" {
            let bearing = r.get("logic_bearing").and_then(|x| x.as_bool()).unwrap_or(true);
            if bearing {
                probs.push(format!("{} 未裁定", r.get("id").and_then(|x| x.as_str()).unwrap_or("")));
            }
            continue;
        }
        if ![
            "equivalent",
            "weakened",
            "strengthened",
            "drifted",
            "unformalized",
            "trivial",
        ]
        .contains(&v)
        {
            probs.push(format!(
                "{} verdict 取值非法：'{v}'",
                r.get("id").and_then(|x| x.as_str()).unwrap_or("")
            ));
        }
    }
    probs.truncate(80);
    probs
}

type ScannedDoc = (String, Vec<Value>, Vec<Value>, String, usize);

pub fn run(
    root: &Path,
    paths: Option<&[String]>,
    init: bool,
    gate_flag: bool,
    limit: usize,
    out: Option<&str>,
) -> Envelope {
    let targets = axis::target_paths(root, paths);
    if targets.is_empty() && paths.is_some() {
        return Envelope::new("audit.logic", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "需要路径或 --all")]);
    }
    let fp_list = super::false_positives::List::load(root);
    let scanned: Vec<Result<ScannedDoc, String>> = targets
        .par_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(root)
                .map(|x| x.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| p.to_string_lossy().replace('\\', "/"));
            let Some(text) = axis::read_doc(p) else {
                return Err(format!("读取失败：{rel}"));
            };
            let slug = axis::slug_of(p);
            let hash = text_sha256(&text);
            let rows = skeleton(&slug, &text, &hash);
            let mut cand = candidates(root, &slug, &text);
            let before = cand.len();
            cand.retain(|c| {
                let rule = c.get("rule").and_then(Value::as_str).unwrap_or("");
                // 词表按算子字段精确匹配（each／all／some），不再扫 en／zh 文本，
                // 避免 op=no／must 等候选因句中出现 all 被误抑制。
                let op = c.get("op").and_then(Value::as_str).unwrap_or("");
                !fp_list.suppress("logic", rule, op, "")
            });
            let suppressed = before - cand.len();
            Ok((slug, rows, cand, rel, suppressed))
        })
        .collect();
    let mut read_errors = Vec::new();
    let mut docs: Vec<ScannedDoc> = Vec::with_capacity(scanned.len());
    for item in scanned {
        match item {
            Ok(doc) => docs.push(doc),
            Err(err) => read_errors.push(err),
        }
    }
    if !read_errors.is_empty() {
        return Envelope::new("audit.logic", EXIT_INPUT_MISSING).with_errors(
            read_errors
                .into_iter()
                .map(|e| Diagnostic::error("E_READ", e))
                .collect(),
        );
    }
    let mut files = Vec::new();
    let mut problems = Vec::new();
    let mut init_errors = Vec::new();
    let mut fp_suppressed = 0usize;
    for (slug, mut rows, cand, rel, suppressed) in docs {
        fp_suppressed += suppressed;
        if init {
            let dir = root.join("state").join("axis");
            let path = dir.join(format!("{slug}.logic.jsonl"));
            merge_old_verdicts(&mut rows, &load_jsonl(&path).unwrap_or_default());
            match encode_jsonl(&rows) {
                Ok(body) => {
                    if let Err(err) = write_atomic(&path, &body) {
                        init_errors.push(format!("{slug}: 骨架写入失败：{err}"));
                    }
                }
                Err(err) => init_errors.push(format!("{slug}: 骨架序列化失败：{err}")),
            }
            // rv 旁文件：逐句 jsonl 不适合嵌 meta，版本另存同目录，供 rv 记录引用同一清单。
            let fp = json!({
                "schema": "false-positive-ref/v1",
                "slug": slug,
                "logic": fp_list.summary(suppressed),
            });
            let fp_path = dir.join(format!("{slug}.logic.false-positive.json"));
            match serde_json::to_string_pretty(&fp) {
                Ok(text) => {
                    if let Err(err) = write_atomic(&fp_path, &(text + "\n")) {
                        init_errors.push(format!("{slug}: 旁文件写入失败：{err}"));
                    }
                }
                Err(err) => init_errors.push(format!("{slug}: 旁文件序列化失败：{err}")),
            }
        }
        if gate_flag {
            for x in gate(root, &slug, &rows) {
                problems.push(format!("{slug}: {x}"));
            }
        }
        files.push(FileReport {
            path: rel,
            slug,
            sentences: rows.len(),
            candidates: cand.len(),
            samples: cand.iter().take(limit).cloned().collect(),
        });
    }
    let report = Report {
        schema: "logic-audit/v1",
        files,
        problems: problems.clone(),
    };
    let fp_errors = fp_list.error_diagnostics();
    let gate_failed = gate_flag && !problems.is_empty();
    let init_failed = !init_errors.is_empty();
    let exit = if !fp_errors.is_empty() || gate_failed || init_failed {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    if let Some(out) = out
        && let Ok(text) = serde_json::to_string_pretty(&report)
    {
        let _ = fs::write(root.join(out), text + "\n");
    }
    let mut payload = serde_json::to_value(&report).unwrap_or(json!({}));
    payload["false_positive_list"] = fp_list.summary(fp_suppressed);
    let mut envelope = Envelope::new("audit.logic", exit).with_data(payload);
    let mut diagnostics = fp_errors;
    if gate_failed {
        diagnostics.push(Diagnostic::error("E_LOGIC", format!("{} 项未处置", problems.len())));
    }
    if init_failed {
        let detail = init_errors.iter().take(3).cloned().collect::<Vec<_>>().join("；");
        diagnostics.push(Diagnostic::error(
            "E_WRITE",
            format!("{} 项 init 写入失败：{detail}", init_errors.len()),
        ));
    }
    if !diagnostics.is_empty() {
        envelope = envelope.with_errors(diagnostics);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_pattern_en_zh_orders() {
        assert_eq!(
            scope_pattern("Not all A are B", &EN_NEG, &EN_QUANT),
            Some((true, false))
        );
        assert_eq!(
            scope_pattern("All A are not B", &EN_NEG, &EN_QUANT),
            Some((false, true))
        );
        assert_eq!(
            scope_pattern("并非所有 A 都是 B", &ZH_NEG, &ZH_QUANT),
            Some((true, false))
        );
        assert_eq!(
            scope_pattern("所有 A 都不是 B", &ZH_NEG, &ZH_QUANT),
            Some((false, true))
        );
        assert_eq!(
            scope_pattern("非所有 A 都是 B", &ZH_NEG, &ZH_QUANT),
            Some((true, false))
        );
        assert_eq!(scope_pattern("A 是 B", &ZH_NEG, &ZH_QUANT), None);
        assert_eq!(scope_pattern("Some A are B", &EN_NEG, &EN_QUANT), None);
    }

    #[test]
    fn scope_candidates_signal_levels() {
        let c = scope_candidates("## s", 1, "Not all A are B", 1, "所有 A 都不是 B");
        assert_eq!(c.len(), 1);
        assert_eq!(c[0]["rule"], "L-3/4 scope");
        assert_eq!(c[0]["signal"], "strong");
        assert_eq!(c[0]["en_pattern"], "neg_first");
        assert_eq!(c[0]["zh_pattern"], "quant_first");

        assert!(scope_candidates("## s", 1, "All A are not B", 1, "所有 A 都不是 B").is_empty());
        let c = scope_candidates("## s", 1, "All A are not B", 1, "非所有 A 都是 B");
        assert_eq!(c.len(), 1);
        assert_eq!(c[0]["signal"], "strong");
        let c = scope_candidates("## s", 1, "Not every A is B", 1, "每个 A 都不是 B");
        assert_eq!(c.len(), 1);
        assert_eq!(c[0]["signal"], "strong");
        let c = scope_candidates(
            "## s",
            1,
            "Not all A are B. All C are not D.",
            1,
            "所有 A 都不是 B。所有 C 都是 D。",
        );
        assert_eq!(c.len(), 1);
        assert_eq!(c[0]["signal"], "partial");
        assert!(scope_candidates("## s", 1, "No A is B", 1, "所有 A 都是 B").is_empty());
        assert!(scope_candidates("## s", 1, "All A are B", 1, "所有 A 都是 B").is_empty());
    }

    #[test]
    fn scope_known_blind_spots_silent() {
        for (en, zh) in [
            ("All ravens are black", "所有渡鸦都是黑色的"),
            ("It would seem to follow that P", "由此可以推出 P"),
        ] {
            assert!(scope_candidates("## s", 1, en, 1, zh).is_empty(), "{en} / {zh}");
        }
    }

    #[test]
    fn skeleton_pending_and_trivial_channels() {
        let rows = skeleton(
            "logic",
            "所有天鹅都是白的，但有些鸟不是。\n\n如果下雨，那么地面会湿。\n",
            "hash",
        );
        assert!(rows.len() >= 2, "{rows:?}");
        assert!(rows.iter().all(|r| r["verdict"] == "pending"), "{rows:?}");
        let rows = skeleton("triv", "他昨天去了图书馆，读了一本书，然后回家了。\n", "hash");
        assert!(rows.iter().any(|r| r["verdict"] == "trivial"), "{rows:?}");
        let rows = skeleton("uni", "如果\u{00a0}下雨，那么地面会湿。\n", "hash");
        assert!(!rows.is_empty(), "{rows:?}");
    }

    use std::fs;

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-logic-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("root");
        root
    }

    fn write_list(root: &std::path::Path, entries: &str) {
        fs::create_dir_all(root.join("tools/data")).expect("data dir");
        fs::write(
            root.join("tools/data/inspection-false-positives.json"),
            format!("{{\"version\": 3, \"updated\": \"2026-12-17\", \"entries\": [{entries}]}}"),
        )
        .expect("write list");
    }

    #[test]
    fn false_positive_list_suppresses_target_ops_only() {
        let root = temp_root("fp");
        fs::create_dir_all(root.join("zh/a")).expect("zh dir");
        fs::create_dir_all(root.join("en/s")).expect("en dir");
        fs::write(
            root.join("zh/a/sample.md"),
            "## 1. 示例\n\n猫是黑的。\n\n狗是白的。\n\n鸟不是蓝色的。\n",
        )
        .expect("write zh");
        fs::write(
            root.join("en/s/sample.md"),
            "## 1. Sample\n\nAll cats are black.\n\nSome dogs are white.\n\nNo birds are all blue.\n",
        )
        .expect("write en");
        write_list(
            &root,
            r#"{"detector":"logic","rule":"L-3/4/5/6","scope":"detail","pattern":"^(each|all|some)$","reason":"fixture","date":"2026-12-05"}"#,
        );
        let list = super::super::false_positives::List::load(&root);
        assert!(list.errors.is_empty(), "{:?}", list.errors);
        for op in ["each", "all", "some"] {
            assert!(list.suppress("logic", "L-3/4/5/6", op, ""), "{op}");
        }
        assert!(!list.suppress("logic", "L-3/4/5/6", "no", ""));
        let paths = ["zh/a/sample.md".to_string()];
        let env = run(&root, Some(&paths[..]), false, false, 50, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["false_positive_list"]["version"].as_u64(), Some(3));
        assert_eq!(env.data["false_positive_list"]["entries"].as_u64(), Some(1));
        assert_eq!(env.data["false_positive_list"]["suppressed"].as_u64(), Some(3));
        assert!(
            env.data["false_positive_list"]["errors"]
                .as_array()
                .is_some_and(|a| a.is_empty())
        );
        assert_eq!(env.data["files"][0]["candidates"].as_u64(), Some(1));
        let samples = env.data["files"][0]["samples"].as_array().expect("samples");
        assert_eq!(samples.len(), 1);
        assert_eq!(samples[0]["rule"].as_str(), Some("L-3/4/5/6"));
        assert_eq!(samples[0]["op"].as_str(), Some("no"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_false_positive_list_is_red() {
        let root = temp_root("fp-missing");
        fs::create_dir_all(root.join("zh/a")).expect("zh dir");
        fs::write(
            root.join("zh/a/sample.md"),
            "## 1. 节\n\n这是一段足够长的中文句子用于扫描。\n",
        )
        .expect("write zh");
        let paths = ["zh/a/sample.md".to_string()];
        let env = run(&root, Some(&paths[..]), false, false, 50, None);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "缺词表应判红");
        assert!(
            env.errors
                .iter()
                .any(|e| { e.code == "E_FALSE_POSITIVES" && e.message.contains("词表缺失") }),
            "{:?}",
            env.errors
        );
        assert!(
            env.data["false_positive_list"]["errors"]
                .as_array()
                .is_some_and(|a| a.iter().any(|x| x.as_str().is_some_and(|s| s.contains("词表缺失"))))
        );
        let _ = fs::remove_dir_all(&root);
    }

    fn logic_fixture(tag: &str, text: &str) -> (std::path::PathBuf, Vec<String>) {
        let root = temp_root(tag);
        fs::create_dir_all(root.join("zh/a")).expect("zh dir");
        fs::write(root.join("zh/a/sample.md"), text).expect("write zh");
        write_list(&root, "");
        let paths = vec!["zh/a/sample.md".to_string()];
        (root, paths)
    }

    fn rewrite_jsonl(path: &std::path::Path, edit: impl Fn(&mut Value)) {
        let text = fs::read_to_string(path).expect("read jsonl");
        let mut out = String::new();
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let mut v: Value = serde_json::from_str(line).expect("parse jsonl");
            edit(&mut v);
            out.push_str(&serde_json::to_string(&v).expect("serialize jsonl"));
            out.push('\n');
        }
        fs::write(path, out).expect("write jsonl");
    }

    #[test]
    fn logic_init_merges_old_verdicts_and_writes_hash() {
        let text = "## 1. 示例\n\n如果下雨，那么地面会湿。\n\n所有天鹅都是白的。\n";
        let (root, paths) = logic_fixture("merge", text);
        let state = root.join("state/axis/sample.logic.jsonl");
        let old_rows = skeleton("sample", text, "old-hash");
        assert_eq!(old_rows.len(), 2, "{old_rows:?}");
        let mut old_first = old_rows[0].clone();
        old_first["verdict"] = json!("equivalent");
        old_first["reviewer"] = json!("alice");
        old_first["note"] = json!("已核对");
        let old_body = format!(
            "{}\n{}\n",
            serde_json::to_string(&old_first).expect("ser old"),
            serde_json::to_string(&old_rows[1]).expect("ser old")
        );
        fs::create_dir_all(state.parent().expect("parent")).expect("state dir");
        fs::write(&state, old_body).expect("write old skeleton");

        let env = run(&root, Some(&paths[..]), true, false, 50, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let rows = load_jsonl(&state).expect("new skeleton");
        assert_eq!(rows.len(), old_rows.len());
        assert_eq!(rows[0]["verdict"], "equivalent");
        assert_eq!(rows[0]["reviewer"], "alice");
        assert_eq!(rows[0]["note"], "已核对");
        assert_eq!(rows[1]["verdict"], "pending");
        let hash = text_sha256(text);
        assert!(rows.iter().all(|r| r["text_sha256"] == hash.as_str()));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn logic_init_reports_write_failure() {
        let text = "## 1. 示例\n\n如果下雨，那么地面会湿。\n";
        let (root, paths) = logic_fixture("write-fail", text);
        let blocked = root.join("state/axis/sample.logic.jsonl");
        fs::create_dir_all(blocked.join("keep")).expect("blocking dir");
        fs::write(blocked.join("keep/x"), b"x").expect("keep file");
        let env = run(&root, Some(&paths[..]), true, false, 50, None);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "init 写盘失败不得判绿");
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_WRITE" && e.message.contains("写入失败")),
            "{:?}",
            env.errors
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn logic_gate_flags_stale_skeleton_after_text_change() {
        let text = "## 1. 示例\n\n如果下雨，那么地面会湿。\n\n所有天鹅都是白的。\n";
        let (root, paths) = logic_fixture("stale", text);
        let env = run(&root, Some(&paths[..]), true, false, 50, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let state = root.join("state/axis/sample.logic.jsonl");
        rewrite_jsonl(&state, |v| {
            if v["verdict"] == "pending" {
                v["verdict"] = json!("equivalent");
            }
        });
        let ok = run(&root, Some(&paths[..]), false, true, 50, None);
        assert_eq!(ok.exit_code, EXIT_OK, "{:?}", ok.data["problems"]);
        // 句数不变、仅改一句文本：旧骨架不得继续放行。
        let changed = "## 1. 示例\n\n如果刮风，那么地面会干。\n\n所有天鹅都是白的。\n";
        fs::write(root.join("zh/a/sample.md"), changed).expect("write changed zh");
        let stale = run(&root, Some(&paths[..]), false, true, 50, None);
        assert_eq!(stale.exit_code, EXIT_VIOLATION, "正文变化后旧骨架应判红");
        let problems = stale.data["problems"].as_array().expect("problems");
        assert!(
            problems
                .iter()
                .any(|p| p.as_str().is_some_and(|s| s.contains("text_sha256"))),
            "{problems:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn logic_gate_flags_legacy_skeleton_without_hash() {
        let text = "## 1. 示例\n\n如果下雨，那么地面会湿。\n";
        let (root, paths) = logic_fixture("legacy-hash", text);
        let env = run(&root, Some(&paths[..]), true, false, 50, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let state = root.join("state/axis/sample.logic.jsonl");
        rewrite_jsonl(&state, |v| {
            v["verdict"] = json!("equivalent");
            if let Some(obj) = v.as_object_mut() {
                obj.remove("text_sha256");
            }
        });
        let gate = run(&root, Some(&paths[..]), false, true, 50, None);
        assert_eq!(gate.exit_code, EXIT_VIOLATION, "旧骨架缺 hash 应判红");
        let problems = gate.data["problems"].as_array().expect("problems");
        assert!(
            problems
                .iter()
                .any(|p| p.as_str().is_some_and(|s| s.contains("text_sha256"))),
            "{problems:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn logic_gate_flags_row_mismatch() {
        let text = "## 1. 示例\n\n如果下雨，那么地面会湿。\n\n所有天鹅都是白的。\n";
        let (root, paths) = logic_fixture("row-mismatch", text);
        let env = run(&root, Some(&paths[..]), true, false, 50, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let state = root.join("state/axis/sample.logic.jsonl");
        rewrite_jsonl(&state, |v| {
            if v["verdict"] == "pending" {
                v["verdict"] = json!("equivalent");
            }
        });
        let lines: Vec<String> = fs::read_to_string(&state)
            .expect("read jsonl")
            .lines()
            .map(str::to_string)
            .collect();
        assert_eq!(lines.len(), 2, "{lines:?}");
        let mut first: Value = serde_json::from_str(&lines[0]).expect("parse first");
        first["zh"] = json!("篡改后的句子。");
        let body = format!("{}\n{}\n", serde_json::to_string(&first).expect("ser first"), lines[1]);
        fs::write(&state, body).expect("write tampered");
        let env = run(&root, Some(&paths[..]), false, true, 50, None);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "骨架与正文错位应判红");
        let problems = env.data["problems"].as_array().expect("problems");
        assert!(
            problems.iter().any(|p| p.as_str().is_some_and(|s| s.contains("错位"))),
            "{problems:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[cfg(windows)]
    struct FileLock {
        _file: fs::File,
    }

    #[cfg(windows)]
    fn lock_read_denied(path: &std::path::Path) -> FileLock {
        use std::os::windows::fs::OpenOptionsExt;
        let file = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path)
            .expect("锁定文件失败");
        FileLock { _file: file }
    }

    #[cfg(unix)]
    struct FileLock {
        path: std::path::PathBuf,
    }

    #[cfg(unix)]
    fn lock_read_denied(path: &std::path::Path) -> FileLock {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o000)).expect("修改权限失败");
        FileLock {
            path: path.to_path_buf(),
        }
    }

    #[cfg(unix)]
    impl Drop for FileLock {
        fn drop(&mut self) {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(0o644));
        }
    }

    #[cfg(any(windows, unix))]
    #[test]
    fn logic_read_failure_is_explicit_and_preserves_skeleton() {
        let text = "## 1. 示例\n\n如果下雨，那么地面会湿。\n";
        let (root, paths) = logic_fixture("unreadable", text);
        let state = root.join("state/axis/sample.logic.jsonl");
        fs::create_dir_all(state.parent().expect("parent")).expect("state dir");
        let old = "{\"id\":\"p-sample-0001\",\"zh\":\"旧骨架\"}\n";
        fs::write(&state, old).expect("write old skeleton");
        let lock = lock_read_denied(&root.join("zh/a/sample.md"));
        let env = run(&root, Some(&paths[..]), true, true, 50, None);
        drop(lock);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "读失败应显式报输入错误");
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_READ" && e.message.contains("读取失败")),
            "{:?}",
            env.errors
        );
        assert_eq!(
            fs::read_to_string(&state).expect("read skeleton"),
            old,
            "读失败时不得清空既有骨架"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
