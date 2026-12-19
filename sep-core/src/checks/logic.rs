#![allow(clippy::collapsible_if)]
//! q2 逻辑一致性扫描器（064 T093；`tools/logic_audit.py` 移植）。
//! 机检为筛、人审为判；`--init` 写 `state/axis/<slug>.logic.jsonl`。

use crate::axis;
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use fancy_regex::Regex as FRegex;
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;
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

fn skeleton(slug: &str, text: &str) -> Vec<Value> {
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

fn gate(root: &Path, slug: &str, rows: &[Value]) -> Vec<String> {
    let path = root.join("state").join("axis").join(format!("{slug}.logic.jsonl"));
    let Some(saved) = load_jsonl(&path) else {
        return vec!["骨架缺失：先跑 --init".to_string()];
    };
    let mut probs = Vec::new();
    if (saved.len() as f64) < 0.9 * rows.len() as f64 {
        probs.push(format!("覆盖率不足：骨架 {} / 散句 {}", saved.len(), rows.len()));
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
        return Envelope::new("audit.logic", 2).with_errors(vec![Diagnostic::error("E_INPUT", "需要路径或 --all")]);
    }
    let fp_list = super::false_positives::List::load(root);
    let scanned: Vec<ScannedDoc> = targets
        .par_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(root)
                .map(|x| x.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| p.to_string_lossy().replace('\\', "/"));
            let text = axis::read_doc(p).unwrap_or_default();
            let slug = axis::slug_of(p);
            let rows = skeleton(&slug, &text);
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
            (slug, rows, cand, rel, suppressed)
        })
        .collect();
    let mut files = Vec::new();
    let mut problems = Vec::new();
    let mut fp_suppressed = 0usize;
    for (slug, rows, cand, rel, suppressed) in scanned {
        fp_suppressed += suppressed;
        if init {
            let dir = root.join("state").join("axis");
            let _ = fs::create_dir_all(&dir);
            if let Ok(mut f) = fs::File::create(dir.join(format!("{slug}.logic.jsonl"))) {
                use std::io::Write;
                for r in &rows {
                    let _ = writeln!(f, "{}", serde_json::to_string(r).unwrap_or_default());
                }
            }
            // rv 旁文件：逐句 jsonl 不适合嵌 meta，版本另存同目录，供 rv 记录引用同一清单。
            let fp = json!({
                "schema": "false-positive-ref/v1",
                "slug": slug,
                "logic": fp_list.summary(suppressed),
            });
            if let Ok(text) = serde_json::to_string_pretty(&fp) {
                let _ = fs::write(dir.join(format!("{slug}.logic.false-positive.json")), text + "\n");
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
    let exit = if !fp_errors.is_empty() || gate_failed {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    if let Some(out) = out {
        if let Ok(text) = serde_json::to_string_pretty(&report) {
            let _ = fs::write(root.join(out), text + "\n");
        }
    }
    let mut payload = serde_json::to_value(&report).unwrap_or(json!({}));
    payload["false_positive_list"] = fp_list.summary(fp_suppressed);
    let mut envelope = Envelope::new("audit.logic", exit).with_data(payload);
    let mut diagnostics = fp_errors;
    if gate_failed {
        diagnostics.push(Diagnostic::error("E_LOGIC", format!("{} 项未处置", problems.len())));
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
        );
        assert!(rows.len() >= 2, "{rows:?}");
        assert!(rows.iter().all(|r| r["verdict"] == "pending"), "{rows:?}");
        let rows = skeleton("triv", "他昨天去了图书馆，读了一本书，然后回家了。\n");
        assert!(rows.iter().any(|r| r["verdict"] == "trivial"), "{rows:?}");
        let rows = skeleton("uni", "如果\u{00a0}下雨，那么地面会湿。\n");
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
}
