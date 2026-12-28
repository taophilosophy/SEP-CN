//! 候选池自动预筛（自 `tools/term_prescreen.py` 迁移，T068／specs/050）。
//!
//! 对 `term-pool.json` 的 new 候选逐条判非术语，确定性/高置信残渣与泛词标
//! `rejected:自动预筛-<类>`；默认实写，`--dry-run` 只报告。只动 new，不碰既有裁定账。

use crate::term_hood::termhood_ok;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::LazyLock;
use unicode_casefold::UnicodeCaseFold;

// 与 term_harvest 同源常量（Rust 侧唯一实现见 term_hood；此处复用其判定，仅本模块
// 需要额外细分标签所需的词表在此按 Python 原样镜像）。
static WORD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"[A-Z\u{00c0}-\u{024f}\u{1e00}-\u{1eff}\u{02be}\u{02bf}a-z\u{00df}-\u{024f}\u{1e00}-\u{1eff}\u{02be}\u{02bf}][A-Z\u{00c0}-\u{024f}\u{1e00}-\u{1eff}\u{02be}\u{02bf}a-z\u{00df}-\u{024f}\u{1e00}-\u{1eff}\u{02be}\u{02bf}\u{2018}\u{2019}'\-]+",
    )
    .unwrap()
});
static BIB_RE: LazyLock<fancy_regex::Regex> = LazyLock::new(|| {
    fancy_regex::Regex::new(
        r"(?i)(?<![A-Za-z])(b|p|pp|ed|eds|vol|vols|no|nos|trans|n\.d|s\.v|cf|et al|ibid|op\. ?cit|repr)\.",
    )
    .unwrap()
});
static STRUCT_HEAD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(introduction|chapter|appendix|supplement|notes?|references?|bibliograph|further reading|related entries|academic tools|other internet|acknowledg|summary|conclusion|see also|primary literat|secondary literat|glossary|historical dictionary|figure|table|preface|foreword|afterword)\b",
    )
    .unwrap()
});
static ASCII_LOWER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[a-z][a-z'\-]*").unwrap());

fn set(words: &'static str) -> std::collections::HashSet<&'static str> {
    words.split_whitespace().collect()
}

static MATH_TOKENS: LazyLock<std::collections::HashSet<&'static str>> = LazyLock::new(|| {
    set(
        "cdot rightarrow leftarrow uparrow downarrow langle rangle frac sqrt varnothing mathbb
vdash forall exists mapsto subseteq supseteq infty neg land lor leq geq equiv iff lim sum
prod int partial nabla otimes oplus ast circ simeq approx cong neq pm mp dagger bot top
notin subset supset cap cup emptyset mathcal textbf textsf mathrm texttt emph operatorname
mathrel mathbin bigcup bigcap dots quad qquad varepsilon imath ket bra vec bar amp colon",
    )
});
static PUB_BAD: LazyLock<std::collections::HashSet<&'static str>> = LazyLock::new(|| {
    set(
        "press university publishing publisher edition editions volume volumes translated
translation library bombay leiden leipzig dordrecht kluwer springer routledge blackwell
clarendon hackett kegan wiley elsevier brill tuebingen muenchen milano firenze louwain leuven",
    )
});
static CJK_FUNC: LazyLock<std::collections::HashSet<char>> = LazyLock::new(|| {
    "之乎者也矣焉哉而則乃然若如其此彼所以為於于與及皆亦又且夫蓋故可非有能得欲見聞知行成同明利虛則是一二三四五六七八九十"
        .chars()
        .collect()
});
static CLAUSE_TOKENS: LazyLock<std::collections::HashSet<&'static str>> = LazyLock::new(|| {
    set(
        "is are am was were be been has have had do does did would can could may might must
shall should said says wrote writes argues argued cannot isn't aren't wasn't weren't
doesn't don't didn't won't shouldn't couldn't wouldn't mightn't mustn't can't",
    )
});
static CLOSING_WORDS: LazyLock<std::collections::HashSet<&'static str>> = LazyLock::new(|| {
    set(
        "chap chapter vol volume ed edition trans translator pp himself herself itself
themselves works term person care disciple perspective structures section ibid",
    )
});

fn classify(en: &str, typ: &str) -> Option<(&'static str, &'static str)> {
    let toks: Vec<&str> = WORD_RE.find_iter(en).map(|m| m.as_str()).collect();
    let low: Vec<String> = toks.iter().map(|w| w.case_fold().collect()).collect();
    if en.contains('\\') || low.iter().any(|w| MATH_TOKENS.contains(w.as_str())) {
        return Some(("残渣:latex", "数学/LaTeX 命令残留"));
    }
    if BIB_RE.is_match(en).unwrap_or(false) {
        return Some(("残渣:书目", "书目缩写（b./p./ed. 等）"));
    }
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for w in &low {
        *counts.entry(w.as_str()).or_insert(0) += 1;
    }
    if counts.values().copied().max().unwrap_or(0) >= 3 {
        return Some(("残渣:重复", "同一词元重复 ≥3 次（解析残片）"));
    }
    if toks.len() >= 2 && low.iter().any(|t| PUB_BAD.contains(t.as_str())) {
        return Some(("残渣:出版社", "含出版社/城市名（书目残片）"));
    }
    if typ == "cjk" {
        let s = en.trim();
        let han: Vec<char> = s
            .chars()
            .filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c) || ('\u{3400}'..='\u{4dbf}').contains(c))
            .collect();
        if s.chars().count() == 1 && s.chars().next().is_some_and(|c| CJK_FUNC.contains(&c)) {
            return Some(("残渣:cjk虚词", "单字古汉语虚词"));
        }
        if han.len() >= 2 && han.iter().all(|c| CJK_FUNC.contains(c)) {
            return Some(("残渣:cjk虚词", "纯虚词/常用字串"));
        }
        if s.chars().count() > 8 {
            return Some(("残渣:句子级", "汉字串 >8 字（句子级）"));
        }
    }
    if typ == "topic" && STRUCT_HEAD_RE.is_match(en.trim()) {
        return Some(("残渣:结构标题", "结构标题（Introduction/Appendix 等）"));
    }
    if !termhood_ok(en, typ) {
        for t in &toks {
            let b: String = t.case_fold().collect::<String>().replace(['\u{2019}', '\u{2018}'], "'");
            if CLAUSE_TOKENS.contains(b.as_str()) {
                return Some(("泛词:子句片段", "含系动词/助动词/报道动词（句子片段）"));
            }
        }
        if toks
            .iter()
            .any(|t| t.ends_with('-') && t.trim_matches('-').chars().count() >= 3)
        {
            return Some(("残渣:连字符", "连字符截断残片"));
        }
        let mut stem: HashMap<String, usize> = HashMap::new();
        for t in &toks {
            let k: String = t.trim_matches('-').case_fold().collect();
            *stem.entry(k).or_insert(0) += 1;
        }
        if stem.iter().any(|(k, v)| *v >= 2 && k.chars().count() >= 3) {
            return Some(("残渣:重复", "词干重复残片"));
        }
        if typ == "topic" {
            return Some(("泛词:标题", "标题/节名（结构词/连词/超长/supplement）"));
        }
        if typ == "foreign" {
            let closing = low.iter().any(|w| CLOSING_WORDS.contains(w.as_str()));
            let mixed = en.chars().any(|c| c as u32 > 127)
                && toks.iter().any(|t| {
                    ASCII_LOWER_RE.is_match(t)
                        && ASCII_LOWER_RE
                            .find(t)
                            .is_some_and(|m| m.start() == 0 && m.end() == t.len())
                });
            if closing || mixed {
                return Some(("残渣:外语残片", "英语普通词 + 原文混排（解析残片）"));
            }
        }
        if ["quoted", "italic", "foreign"].contains(&typ) && toks.len() == 1 {
            return Some(("泛词:单字", "单字普通英语词"));
        }
        if typ == "phrase" {
            return Some(("泛词:搭配", "通用搭配/全普通词"));
        }
        return Some(("泛词:其他", "术语性不足"));
    }
    None
}

#[derive(Serialize, Deserialize)]
struct Manifest {
    date: String,
    script: String,
    pool: String,
    dry_run: bool,
    touched: usize,
    counts: BTreeMap<String, usize>,
    rejected: BTreeMap<String, Vec<String>>,
}

fn to_indent1<T: Serialize>(v: &T) -> String {
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    v.serialize(&mut ser).expect("serialize");
    String::from_utf8(buf).expect("utf8")
}

fn json_indent1(v: &Value) -> String {
    to_indent1(v)
}

fn write_atomic(path: &Path, content: &str) -> std::io::Result<()> {
    let file = path.file_name().and_then(|s| s.to_str()).unwrap_or("file");
    let tmp = path.with_file_name(format!(".{file}.tmp-{}", std::process::id()));
    std::fs::write(&tmp, content)?;
    let res = std::fs::rename(&tmp, path);
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res
}

fn rel_display(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

pub fn run(root: &Path, pool: Option<&str>, out: Option<&str>, dry_run: bool) -> Envelope {
    let pool_path = pool.map_or_else(|| root.join("tasks/term-pool.json"), |p| root.join(p));
    let out_dir = out.map_or_else(|| root.join("specs/008-terminology-campaign/results"), |p| root.join(p));
    if !pool_path.is_file() {
        return Envelope::new("termbase.prescreen", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("候选池缺失: {}", pool_path.display()),
        )]);
    }
    let Ok(text) = std::fs::read_to_string(&pool_path) else {
        return Envelope::new("termbase.prescreen", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("读 {} 失败", pool_path.display()),
        )]);
    };
    let mut pool_json: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("termbase.prescreen", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_DATA_ERROR",
                format!("候选池非合法 JSON: {}: {e}", pool_path.display()),
            )]);
        }
    };
    if pool_json.get("candidates").and_then(Value::as_array).is_none() {
        return Envelope::new("termbase.prescreen", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_DATA_ERROR",
            format!("候选池缺 candidates 数组: {}", pool_path.display()),
        )]);
    }
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut rejected: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut touched = 0usize;
    if let Some(cands) = pool_json.get_mut("candidates").and_then(Value::as_array_mut) {
        for c in cands {
            let status = c.get("status").and_then(Value::as_str).unwrap_or("").to_string();
            if !status.starts_with("new") {
                continue;
            }
            let typ = c.get("type").and_then(Value::as_str).unwrap_or("").to_string();
            if typ == "person" {
                *counts.entry("跳过:person".to_string()).or_insert(0) += 1;
                continue;
            }
            let en = c.get("en").and_then(Value::as_str).unwrap_or("").to_string();
            let Some((cat, reason)) = classify(&en, &typ) else {
                *counts.entry("保留:术语候选".to_string()).or_insert(0) += 1;
                continue;
            };
            *counts.entry(cat.to_string()).or_insert(0) += 1;
            rejected.entry(cat.to_string()).or_default().push(en);
            if !dry_run {
                let note = c.get("note").and_then(Value::as_str).unwrap_or("");
                let new_note = if note.is_empty() {
                    format!("自动预筛 {reason}（specs/050，可凭 manifest 撤销）")
                } else {
                    format!("{note} | 自动预筛 {reason}（specs/050，可凭 manifest 撤销）")
                };
                c["status"] = json!(format!("rejected:自动预筛-{cat}"));
                c["note"] = json!(new_note);
                touched += 1;
            }
        }
    }
    let total: usize = counts
        .iter()
        .filter(|(k, _)| !k.starts_with("跳过"))
        .map(|(_, v)| *v)
        .sum();
    let noise: usize = counts
        .iter()
        .filter(|(k, _)| k.starts_with("残渣") || k.starts_with("泛词"))
        .map(|(_, v)| *v)
        .sum();
    let today = crate::task::now_iso()[..10].to_string();
    let mut manifest = Manifest {
        date: today.clone(),
        script: "tools/term_prescreen.py".to_string(),
        pool: rel_display(root, &pool_path),
        dry_run,
        touched,
        counts: counts.clone(),
        rejected: rejected.clone(),
    };
    let mut manifest_path = String::new();
    if !dry_run {
        if let Err(e) = std::fs::create_dir_all(&out_dir) {
            return Envelope::new("termbase.prescreen", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_WRITE",
                format!("创建输出目录 {} 失败: {e}", out_dir.display()),
            )]);
        }
        let mpath = out_dir.join(format!("prescreen-{today}.json"));
        if let Ok(old_text) = std::fs::read_to_string(&mpath)
            && let Ok(old) = serde_json::from_str::<Value>(&old_text)
        {
            let mut merged: BTreeMap<String, Vec<String>> = BTreeMap::new();
            if let Some(rej) = old.get("rejected").and_then(Value::as_object) {
                for (k, v) in rej {
                    if let Some(arr) = v.as_array() {
                        merged.insert(
                            k.clone(),
                            arr.iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
                        );
                    }
                }
            }
            for (k, v) in &mut merged {
                if let Some(new) = manifest.rejected.get(k) {
                    for x in new {
                        if !v.contains(x) {
                            v.push(x.clone());
                        }
                    }
                }
            }
            for (k, v) in &manifest.rejected {
                merged.entry(k.clone()).or_insert_with(|| v.clone());
            }
            if let Some(old_counts) = old.get("counts").and_then(Value::as_object) {
                for (k, v) in old_counts {
                    if let Some(n) = v.as_u64() {
                        let cur = manifest.counts.entry(k.clone()).or_insert(0);
                        *cur = (*cur).max(n as usize);
                    }
                }
            }
            if let Some(t) = old.get("touched").and_then(Value::as_u64) {
                manifest.touched = manifest.touched.max(t as usize);
            }
            manifest.rejected = merged;
        }
        let manifest_text = format!(
            "{}\n",
            json_indent1(&serde_json::to_value(&manifest).unwrap_or(Value::Null))
        );
        if let Err(e) = write_atomic(&mpath, &manifest_text) {
            return Envelope::new("termbase.prescreen", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_WRITE",
                format!("写 {} 失败: {e}", mpath.display()),
            )]);
        }
        manifest_path = rel_display(root, &mpath);
        if let Err(e) = write_atomic(&pool_path, &json_indent1(&pool_json)) {
            return Envelope::new("termbase.prescreen", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_WRITE",
                format!("写候选池 {} 失败: {e}", pool_path.display()),
            )]);
        }
    }
    Envelope::new("termbase.prescreen", EXIT_OK).with_data(json!({
        "dry_run": dry_run,
        "total": total,
        "noise": noise,
        "kept": counts.get("保留:术语候选").copied().unwrap_or(0),
        "touched": touched,
        "counts": counts,
        "manifest": manifest_path,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn unique(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-prescreen-{}-{tag}-{nanos}", std::process::id()));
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
    fn invalid_pool_json_or_missing_candidates_errors_without_overwrite() {
        let root = unique("invalid");
        write(&root, "tasks/term-pool.json", "{not json");
        let env = run(&root, None, None, false);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert_eq!(
            std::fs::read_to_string(root.join("tasks/term-pool.json")).unwrap(),
            "{not json"
        );
        let raw = "{\"meta\": {}}";
        write(&root, "tasks/term-pool.json", raw);
        let env = run(&root, None, None, false);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.message.contains("candidates")));
        assert_eq!(std::fs::read_to_string(root.join("tasks/term-pool.json")).unwrap(), raw);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn pool_write_failure_returns_data_error() {
        let root = unique("writefail");
        write(&root, "tasks/term-pool.json", "{\"candidates\": []}");
        // 用同名目录占住候选池写入的临时文件路径，确定性触发写失败。
        let tmp_dir = root.join(format!("tasks/.term-pool.json.tmp-{}", std::process::id()));
        std::fs::create_dir_all(&tmp_dir).unwrap();
        let env = run(&root, None, None, false);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_WRITE"));
        assert_eq!(
            std::fs::read_to_string(root.join("tasks/term-pool.json")).unwrap(),
            "{\"candidates\": []}"
        );
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn fixture_matches_python_classify() {
        let raw = include_str!("../../tests/fixtures/prescreen-cases.json");
        let data: serde_json::Value = serde_json::from_str(raw).expect("fixture json");
        let cases = data["cases"].as_array().expect("cases");
        assert!(cases.len() >= 200, "fixture too small: {}", cases.len());
        let mut bad = Vec::new();
        for c in cases {
            let en = c["en"].as_str().expect("en");
            let typ = c["type"].as_str().expect("type");
            let want_cat = c["cat"].as_str();
            let want_reason = c["reason"].as_str().unwrap_or("");
            let got = classify(en, typ);
            match (got, want_cat) {
                (Some((cat, reason)), Some(w)) if cat == w && reason == want_reason => {}
                (None, None) => {}
                (g, w) => bad.push(format!("{typ} {en:?}: got {g:?}, want {w:?}/{want_reason:?}")),
            }
        }
        assert!(
            bad.is_empty(),
            "prescreen parity failures ({}):\n{}",
            bad.len(),
            bad.join("\n")
        );
    }

    #[test]
    fn classify_rejects_deterministic_residue() {
        for (term, typ, want) in [
            ("mid cdot", "phrase", "残渣:latex"),
            ("am in pain", "quoted", "泛词:子句片段"),
            ("Kant argues", "phrase", "泛词:子句片段"),
            ("suárez- suárez-", "foreign", "残渣:连字符"),
            ("good", "quoted", "泛词:单字"),
            ("Thābit b. For", "arabic", "残渣:书目"),
            ("之乎者也矣焉哉", "cjk", "残渣:cjk虚词"),
        ] {
            let got = classify(term, typ).map(|(cat, _)| cat);
            assert_eq!(got, Some(want), "{term}");
        }
    }

    #[test]
    fn classify_keeps_real_terms() {
        for (term, typ) in [
            ("natural kind", "phrase"),
            ("ontological commitment", "phrase"),
            ("problem of evil", "topic"),
            ("identity of indiscernibles", "topic"),
            ("true belief", "phrase"),
            ("florbian transfer", "quoted"),
        ] {
            assert_eq!(classify(term, typ), None, "{term}");
        }
    }

    #[test]
    fn classify_rejects_foreign_fragment() {
        assert_eq!(
            classify("Gödel published", "foreign").map(|(cat, _)| cat),
            Some("残渣:外语残片")
        );
        assert_eq!(
            classify("Künne chap", "foreign").map(|(cat, _)| cat),
            Some("残渣:外语残片")
        );
        assert_eq!(classify("Wirklichkeit", "foreign"), None);
    }
}
