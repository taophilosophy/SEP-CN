//! 多语种术语／人名候选提取（`tools/term_harvest.py` 的 Rust 主实现，073-A2.7／A5.7）。
//!
//! 路线与 Python 版一致：斜体／引语／-ism／高频短语／人名序列／阿位专名／主题词／
//! 非拉丁文字／罗马化外语重分类。`termhood_ok` 守卫沿用 `crate::term_hood`。
//! 输入为 `en/` 全量（含点号次级页）；缓存按 `<letter>.<slug>[.<base>].json` 落盘。
//! 默认只读（不写候选池）；`--write` 才写回。

use crate::term_hood::{NONASCII_LATIN_RE, WORD_RE, termhood_ok};
use crate::termbase::fold::{norm_key, norm_key_quote};
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const PHRASE_MIN_FREQ: u64 = 20;
const OTHER_MIN_FREQ: u64 = 2;
const CACHE_REL: &str = "specs/008-terminology-campaign/results/harvest-cache";
const POOL_REL: &str = "tasks/term-pool.json";

static QUOTED_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("\u{201c}([^\u{201c}\u{201d}]{2,80})\u{201d}").unwrap());
static ITALIC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*([^*\n]{2,80})\*").unwrap());
static ISM_RE: LazyLock<FancyRegex> = LazyLock::new(|| {
    // Python `\b` 的 word 含 Nd/No/Nl 与下划线；组合符不算。复刻其边界。
    let w = r"[\p{L}\p{Nl}\p{No}\p{Nd}_]";
    FancyRegex::new(&format!(r"(?i)(?<!{w})([A-Za-z][A-Za-z'\-]{{4,}}isms?)(?!{w})")).unwrap()
});
static CAP_PAIR_RE: LazyLock<FancyRegex> = LazyLock::new(|| {
    // Python `\b` 的词字符＝字母数字（组合符不算）；用 lookaround 复刻，避免组合符边界差异。
    let w = r"[\p{L}\p{Nl}\p{No}]";
    let b = r"[\p{L}\p{Nl}\p{No}\p{Nd}_]";
    let up = "A-Z\\u{00c0}-\\u{024f}\\u{1e00}-\\u{1eff}\\u{02be}\\u{02bf}";
    FancyRegex::new(&format!(r"(?<!{b})([{up}]{w}{{2,}})\s+([{up}]{w}{{2,}})(?!{b})")).unwrap()
});
static GERMAN_SUFFIX_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(heit|keit|ung|schaft|tät|isch|lichkeit|smus)$").unwrap());
static SCRIPT_ROUTES: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    vec![
        (
            "arabic",
            Regex::new(
                r"[\u{0600}-\u{06FF}\u{0750}-\u{077F}\u{08A0}-\u{08FF}\u{FB50}-\u{FDFF}\u{FE70}-\u{FEFF}]+(?:[\s\u{060C}\u{061B}][\u{0600}-\u{06FF}\u{0750}-\u{077F}\u{08A0}-\u{08FF}\u{FB50}-\u{FDFF}\u{FE70}-\u{FEFF}]+)*",
            )
            .unwrap(),
        ),
        (
            "greek",
            Regex::new(
                r"[\u{0370}-\u{03FF}\u{1F00}-\u{1FFF}]+(?:[\s\u{00B7},][\u{0370}-\u{03FF}\u{1F00}-\u{1FFF}]+)*",
            )
            .unwrap(),
        ),
        (
            "hebrew",
            Regex::new(r"[\u{0590}-\u{05FF}]+(?:\s[\u{0590}-\u{05FF}]+)*").unwrap(),
        ),
        (
            "cyrillic",
            Regex::new(r"[\u{0400}-\u{04FF}]+(?:\s[\u{0400}-\u{04FF}]+)*").unwrap(),
        ),
        (
            "devanagari",
            Regex::new(r"[\u{0900}-\u{097F}]+(?:\s[\u{0900}-\u{097F}]+)*").unwrap(),
        ),
        (
            "cjk",
            Regex::new(
                r"[\u{4E00}-\u{9FFF}\u{3400}-\u{4DBF}]+(?:[\u{3001}\u{00B7}]?[\u{4E00}-\u{9FFF}\u{3400}-\u{4DBF}]+)*",
            )
            .unwrap(),
        ),
    ]
});
static ARAB_NAME_RE: LazyLock<FancyRegex> = LazyLock::new(|| {
    let up = "A-Z\\u{00c0}-\\u{024f}\\u{1e00}-\\u{1eff}\\u{02be}\\u{02bf}";
    let w = r"[\p{L}\p{Nl}\p{No}]";
    let b = r"[\p{L}\p{Nl}\p{No}\p{Nd}_]";
    let part = format!(
        r"(?:[{up}]{w}*(?:-{w}+)*|(?:al|ad|as|at|an|ar|az|adh)-{w}*|ibn|bin|b\.(?=\s)|abu|ab\u{{016B}}|abd|umm|dhu|dh\u{{016B}})"
    );
    FancyRegex::new(&format!(
        r"(?<!{b})(?:{part})(?:[\s\u{{2019}}](?:{part}))+(?<={w})(?!{b})"
    ))
    .unwrap()
});
static ARAB_PARTICLES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:(?:al|ad|as|at|an|ar|az|adh)-|ibn|bin|b\.|abu|abū|abd|umm|dhu|dhū)").unwrap()
});
static TAIL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\n## (?:References|Bibliography|Academic Tools|Other Internet Resources|Related Entries)[^\n]*\n")
        .unwrap()
});
static FENCE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)```.*?```").unwrap());
static MATH_DISPLAY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\$\$.*?\$\$").unwrap());
static MATH_INLINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$[^$\n]*\$").unwrap());
static MATH_PAREN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\\\(.*?\\\)").unwrap());
static MATH_BRACKET_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\\\[.*?\\\]").unwrap());
static SLASH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*/\s*").unwrap());
static YEAR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(19|20)\d\d").unwrap());
static HEADING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{1,2})\s+(.+?)\s*$").unwrap());
static SECTION_NO_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+(\.\d+)*\.?\s*").unwrap());
static TAIL_PAREN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*[(\[][^)\]]*[)\]]\s*$").unwrap());
static TOPIC_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[:：;；—–]").unwrap());

use unicode_casefold::UnicodeCaseFold;

fn set(words: &'static str) -> HashSet<&'static str> {
    words.split_whitespace().collect()
}

fn lines_set(text: &'static str) -> HashSet<&'static str> {
    text.lines().map(str::trim).filter(|s| !s.is_empty()).collect()
}

fn fold_low(s: &str) -> String {
    s.case_fold().collect()
}

static STOPWORDS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    set("the a an and or of to in on for with as by at from is are was
were be been being that this these those it its their his her our your not no
nor but if then than so such can could may might must shall should will would
do does did done have has had having we they he she i you one two three first
second new other more most same own only very just also into over under about
between among through during before after above below up down out off again
further once all any both each few some what which who whom when where why how
there here whose which while because until against although though yet both
either neither whether rather quite even ever never always often sometimes
stanford encyclopedia philosophy press stanfordedu entry preview pdf version
substantive revision original publication academic tools friends pdfs Sep
sep society look references key doi isbn issn eds ed trans pp vol cited
available online internet philosophy ontology project inpho enhanced
bibliography google scholar crossref wikipedia wikimedia url http https www
edu archives acprof oso doi langle rangle begin end align varnothing mathbb
vdash forall exists frac sqrt textbf subsection appendix preprint scholar
oxford cambridge routledge princeton chicago dordrecht kluwer springer brill
blackwell clarendon wiley elsevier hackett university press handbook companion
edition translated translation issn furthermore moreover however therefore
hence thus namely perhaps possibly importantly consider suppose see section
criticism criticisms mechanisms different ways kinds sorts thing things
united")
});

static ISM_STOP: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    set(
        "organism organisms criticism criticisms mechanisms mechanism syllogism syllogisms witticism witticisms anachronism anachronisms neologism neologisms paradoxism",
    )
});

static FOREIGN_LEXICON: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    lines_set(
        "dasein
lebenswelt
weltanschauung
aufhebung
aufheben
bildung
geist
wissenschaft
urteil
erlebnis
einfuhlung
einfühlung
geltung
anschauung
begriff
vorstellung
ding an sich
polis
logos
nous
pathos
ethos
doxa
paideia
phronesis
eudaimonia
aretê
arete
techne
episteme
dharma
karma
nirvana
dao
qi
ren
xiao
tian
wu-wei
atman
ātman
sunyata",
    )
});

static TOPIC_GENERIC: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    lines_set(
        "introduction
references
bibliography
conclusion
further reading
academic tools
other internet resources
related entries
appendix
appendices
summary
notes
acknowledgments
primary literature
secondary literature
glossary
see also
historical dictionary
reading",
    )
});

fn script_types() -> &'static HashSet<&'static str> {
    static TYPES: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
        ["arabic", "greek", "hebrew", "cyrillic", "devanagari", "cjk"]
            .into_iter()
            .collect()
    });
    &TYPES
}

fn min_freq(typ: &str) -> u64 {
    match typ {
        "phrase" => PHRASE_MIN_FREQ,
        "quoted" => 3,
        "person" => 5,
        "topic" => 1,
        "greek" | "hebrew" | "cyrillic" | "devanagari" | "cjk" => 1,
        _ => OTHER_MIN_FREQ,
    }
}

pub struct HarvestArgs {
    pub letter: Option<String>,
    pub refresh: bool,
    pub corpus: Option<String>,
    pub pool: Option<String>,
    pub cache: Option<String>,
    pub docs: Vec<String>,
    pub write: bool,
}

#[derive(Default)]
struct Extraction {
    counts: BTreeMap<String, u64>,
    forms: BTreeMap<String, String>,
    types: BTreeMap<String, String>,
    source_sha256: String,
    corpus: String,
}

fn fail(msg: impl Into<String>) -> Envelope {
    Envelope::new("termbase.harvest", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("harvest", msg)])
}

pub fn run(root: &Path, args: &HarvestArgs) -> Envelope {
    let corpus = args
        .corpus
        .as_ref()
        .map(|p| root.join(p))
        .unwrap_or_else(|| root.join("en"));
    if !corpus.is_dir() {
        return Envelope::new("termbase.harvest", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "harvest",
            format!("语料目录缺失: {}", corpus.display()),
        )]);
    }
    let cache_dir = args
        .cache
        .as_ref()
        .map(|p| root.join(p))
        .unwrap_or_else(|| root.join(CACHE_REL));
    let pool_path = args
        .pool
        .as_ref()
        .map(|p| root.join(p))
        .unwrap_or_else(|| root.join(POOL_REL));

    let registered = match load_registered_keys(root) {
        Ok(keys) => keys,
        Err(e) => return fail(e),
    };
    let corpus_id = corpus_id(root, &corpus);
    let mut pool = if pool_path.exists() {
        let text = match std::fs::read_to_string(&pool_path) {
            Ok(t) => t,
            Err(e) => return fail(format!("读取候选池 {} 失败: {e}", pool_path.display())),
        };
        let v: Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(e) => return fail(format!("解析候选池 {} 失败: {e}", pool_path.display())),
        };
        if v.get("candidates").and_then(Value::as_array).is_none() {
            return fail(format!("候选池 {} 缺 candidates 数组", pool_path.display()));
        }
        v
    } else {
        json!({"meta": {}, "candidates": []})
    };
    let old_candidates = pool
        .get("candidates")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let docs = match collect_docs(&corpus, args.letter.as_deref(), &args.docs) {
        Ok(docs) => docs,
        Err(e) => return fail(e),
    };
    if docs.is_empty() {
        return fail("未找到可抽取的 en/*.md".to_string());
    }
    if let Err(e) = std::fs::create_dir_all(&cache_dir) {
        return fail(format!("无法创建缓存目录 {}: {e}", cache_dir.display()));
    }

    let mut per_run: BTreeMap<String, u64> = BTreeMap::new();
    let mut run_types: HashMap<String, String> = HashMap::new();
    let mut run_forms: HashMap<String, String> = HashMap::new();
    let mut run_sources: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut supplement_files = 0usize;
    let mut written_cache = 0usize;
    let mut repaired_cache = 0usize;

    for (rel, path) in &docs {
        let cache_name = format!("{}.json", rel.trim_end_matches(".md").replace('/', "."));
        let cache_path = cache_dir.join(&cache_name);
        let source_sha = match file_sha256(path) {
            Ok(s) => s,
            Err(e) => return fail(format!("读取 {} 失败: {e}", path.display())),
        };
        let cached = if !args.refresh && cache_path.exists() {
            Some(load_cache(&cache_path))
        } else {
            None
        };
        let extraction = match cached {
            Some(Ok(ex)) if ex.source_sha256 == source_sha && ex.corpus == corpus_id => ex,
            other => {
                let was_corrupt = matches!(other, Some(Err(_)));
                let mut ex = match extract_slug(path) {
                    Ok(v) => v,
                    Err(e) => {
                        return fail(format!("读取 {} 失败: {e}", path.display()));
                    }
                };
                ex.source_sha256 = source_sha;
                ex.corpus = corpus_id.clone();
                if let Err(e) = write_cache(&cache_path, &ex) {
                    return fail(format!("写缓存 {} 失败: {e}", cache_path.display()));
                }
                written_cache += 1;
                if was_corrupt {
                    repaired_cache += 1;
                }
                ex
            }
        };
        let stem = rel.trim_end_matches(".md").replace('/', ".");
        if rel
            .split('/')
            .next_back()
            .is_some_and(|f| f.trim_end_matches(".md").split('.').count() >= 2)
        {
            supplement_files += 1;
        }
        for (key, freq) in &extraction.counts {
            *per_run.entry(key.clone()).or_default() += *freq;
            run_types
                .entry(key.clone())
                .or_insert_with(|| extraction.types.get(key).cloned().unwrap_or_else(|| "phrase".into()));
            run_forms
                .entry(key.clone())
                .or_insert_with(|| extraction.forms.get(key).cloned().unwrap_or_else(|| key.clone()));
            run_sources.entry(key.clone()).or_default().push(stem.clone());
        }
    }

    // 候选池更新（语义同 Python：旧池是裁定账本，未被本轮触达的条目保留）。
    let mut known: HashMap<String, usize> = HashMap::new();
    for (i, c) in old_candidates.iter().enumerate() {
        if let Some(en) = c.get("en").and_then(Value::as_str)
            && !en.contains('/')
        {
            known.insert(norm_key(en), i);
        }
    }
    let mut updated = old_candidates.clone();
    let mut touched: HashSet<String> = HashSet::new();
    let mut new_hits = 0usize;
    let mut run_keys: BTreeSet<String> = BTreeSet::new();
    for (key, freq) in &per_run {
        run_keys.insert(key.clone());
        let typ = run_types.get(key).cloned().unwrap_or_else(|| "phrase".into());
        let (idx, is_new) = match known.get(key) {
            Some(i) => (*i, false),
            None => {
                if norm_key_quote(key).is_empty() || registered.contains(&norm_key_quote(key)) {
                    continue;
                }
                if *freq < min_freq(&typ) {
                    continue;
                }
                new_hits += 1;
                (updated.len(), true)
            }
        };
        if is_new {
            let mut obj = Map::new();
            obj.insert(
                "en".into(),
                json!(run_forms.get(key).cloned().unwrap_or_else(|| key.clone())),
            );
            obj.insert("freq".into(), json!(*freq));
            obj.insert("type".into(), json!(typ));
            obj.insert("suggest".into(), json!(""));
            obj.insert("status".into(), json!("new"));
            obj.insert("sources".into(), json!([]));
            updated.push(Value::Object(obj));
        }
        let entry = &mut updated[idx];
        if let Some(obj) = entry.as_object_mut() {
            let freq_now = if args.letter.is_some() || !args.docs.is_empty() {
                obj.get("freq").and_then(Value::as_u64).unwrap_or(0).max(*freq)
            } else {
                *freq
            };
            obj.insert("freq".into(), json!(freq_now));
            obj.insert("type".into(), json!(typ));
            obj.insert(
                "en".into(),
                json!(run_forms.get(key).cloned().unwrap_or_else(|| key.clone())),
            );
            let sources: Vec<Value> = run_sources
                .get(key)
                .map(|v| v.iter().cloned().map(Value::String).collect())
                .unwrap_or_default();
            obj.insert("sources".into(), Value::Array(sources));
        }
        touched.insert(key.clone());
    }
    // 保留旧池中未被本轮触达的条目（含带斜线键）。
    for (i, c) in old_candidates.iter().enumerate() {
        if updated.get(i).map(|u| u == c).unwrap_or(false) {
            continue;
        }
        if let Some(en) = c.get("en").and_then(Value::as_str) {
            if !run_keys.contains(&norm_key(en)) {
                updated.push(c.clone());
            }
        } else {
            updated.push(c.clone());
        }
    }
    updated.sort_by(|a, b| {
        let af = a.get("freq").and_then(Value::as_u64).unwrap_or(0);
        let bf = b.get("freq").and_then(Value::as_u64).unwrap_or(0);
        bf.cmp(&af)
    });

    let meta = json!({
        "generated_at": crate::task::now_iso()[..10].to_string(),
        "script": "sep termbase harvest",
        "corpus": "en/ 全量（含点号次级页）",
        "scope": args.letter.clone().unwrap_or_else(|| "all".into()),
        "files_processed": docs.len(),
        "candidates": updated.len(),
        "new_this_run": new_hits,
    });
    if let Some(obj) = pool.as_object_mut() {
        obj.insert("candidates".into(), Value::Array(updated.clone()));
        obj.insert("meta".into(), meta.clone());
    }
    let mut pool_written = Value::Null;
    if args.write {
        if let Err(e) = write_json_atomic(&pool_path, &pool) {
            return fail(format!("写候选池 {} 失败: {e}", pool_path.display()));
        }
        pool_written = json!(
            pool_path
                .strip_prefix(root)
                .unwrap_or(&pool_path)
                .to_string_lossy()
                .replace('\\', "/")
        );
    }

    Envelope::new("termbase.harvest", EXIT_OK).with_data(json!({
        "files_processed": docs.len(),
        "supplement_files": supplement_files,
        "cache_written": written_cache,
        "cache_repaired": repaired_cache,
        "new_this_run": new_hits,
        "candidates": updated.len(),
        "touched_keys": touched.len(),
        "pool_written": pool_written,
        "meta": meta,
    }))
}

fn collect_docs(corpus: &Path, letter: Option<&str>, docs: &[String]) -> Result<Vec<(String, PathBuf)>, String> {
    if !docs.is_empty() {
        let corpus_canon =
            std::fs::canonicalize(corpus).map_err(|e| format!("解析语料目录 {} 失败: {e}", corpus.display()))?;
        let mut out = Vec::new();
        for d in docs {
            let p = PathBuf::from(d);
            let p = if p.is_absolute() {
                p
            } else {
                corpus.join(d.trim_start_matches("en/"))
            };
            if !p.is_file() {
                continue;
            }
            let canon = std::fs::canonicalize(&p).map_err(|e| format!("解析 --docs 路径 {} 失败: {e}", p.display()))?;
            let rel = canon
                .strip_prefix(&corpus_canon)
                .map_err(|_| format!("--docs 路径越出语料目录：{d}"))?
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, canon));
        }
        out.sort();
        return Ok(out);
    }
    let mut out = Vec::new();
    walk(corpus, corpus, letter, &mut out);
    out.sort();
    Ok(out)
}

fn corpus_id(root: &Path, corpus: &Path) -> String {
    corpus
        .strip_prefix(root)
        .unwrap_or(corpus)
        .to_string_lossy()
        .replace('\\', "/")
}

fn file_sha256(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut h = Sha256::new();
    h.update(&bytes);
    Ok(crate::hex_lower(h.finalize()))
}

fn walk(root: &Path, dir: &Path, letter: Option<&str>, out: &mut Vec<(String, PathBuf)>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.filter_map(Result::ok).map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk(root, &p, letter, out);
            continue;
        }
        if p.extension().is_none_or(|x| x != "md") {
            continue;
        }
        let rel = p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
        let top = rel.split('/').next().unwrap_or("");
        if top == "assets" || top == "ASSETS" || rel == "SUMMARY.md" {
            continue;
        }
        if let Some(l) = letter
            && !top.eq_ignore_ascii_case(l)
        {
            continue;
        }
        out.push((rel, p));
    }
}

fn load_cache(path: &Path) -> Result<Extraction, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("读取缓存 {} 失败: {e}", path.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("解析缓存 {} 失败: {e}", path.display()))?;
    if !v.is_object() {
        return Err(format!("解析缓存 {} 失败: 顶层须为 JSON 对象", path.display()));
    }
    let mut ex = Extraction {
        source_sha256: v.get("source_sha256").and_then(Value::as_str).unwrap_or("").to_string(),
        corpus: v.get("corpus").and_then(Value::as_str).unwrap_or("").to_string(),
        ..Extraction::default()
    };
    if let Some(m) = v.get("counts").and_then(Value::as_object) {
        for (k, n) in m {
            if let Some(n) = n.as_u64() {
                ex.counts.insert(k.clone(), n);
            }
        }
    }
    if let Some(m) = v.get("forms").and_then(Value::as_object) {
        for (k, s) in m {
            if let Some(s) = s.as_str() {
                ex.forms.insert(k.clone(), s.to_string());
            }
        }
    }
    if let Some(m) = v.get("types").and_then(Value::as_object) {
        for (k, s) in m {
            if let Some(s) = s.as_str() {
                ex.types.insert(k.clone(), s.to_string());
            }
        }
    }
    Ok(ex)
}

fn write_cache(path: &Path, ex: &Extraction) -> std::io::Result<()> {
    let v = json!({
        "counts": ex.counts,
        "forms": ex.forms,
        "types": ex.types,
        "source_sha256": ex.source_sha256,
        "corpus": ex.corpus,
    });
    let text = serde_json::to_string(&v).map_err(std::io::Error::other)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    crate::atomic_file::write_atomic_str(path, &format!("{text}\n"))
}

fn write_json_atomic(path: &Path, v: &Value) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(v).map_err(std::io::Error::other)?;
    crate::atomic_file::write_atomic_str(path, &format!("{text}\n"))
}

fn load_registered_keys(root: &Path) -> Result<HashSet<String>, String> {
    let mut keys = HashSet::new();
    for rel in ["zh/shu-yu-biao.md", "zh/ren-ming-biao.md"] {
        let path = root.join(rel);
        if !path.exists() {
            continue;
        }
        let (rows, _warns) = crate::checks::terms::parse_registry(&path)?;
        if rows.is_empty() {
            return Err(format!("解析登记册 {} 失败：无有效登记行", path.display()));
        }
        for row in rows {
            keys.insert(norm_key_quote(&row.term));
            for part in SLASH_RE.split(&row.term) {
                if !part.trim().is_empty() {
                    keys.insert(norm_key_quote(part));
                }
            }
        }
    }
    let pool_path = root.join(POOL_REL);
    if let Ok(text) = std::fs::read_to_string(pool_path)
        && let Ok(v) = serde_json::from_str::<Value>(&text)
        && let Some(cands) = v.get("candidates").and_then(Value::as_array)
    {
        for c in cands {
            if let Some(en) = c.get("en").and_then(Value::as_str) {
                for part in SLASH_RE.split(en) {
                    if !part.trim().is_empty() {
                        keys.insert(norm_key_quote(part));
                    }
                }
            }
        }
    }
    Ok(keys)
}

fn clean_phrase(text: &str) -> String {
    let text = text.trim().trim_matches(|c: char| ".,;:!?".contains(c));
    if text.is_empty() || text.chars().any(|c| "=<>()[]{}$\\|/数字".contains(c)) {
        return String::new();
    }
    let words: Vec<&str> = WORD_RE.find_iter(text).map(|m| m.as_str()).collect();
    if words.is_empty() || words.len() > 4 {
        return String::new();
    }
    let low: Vec<String> = words.iter().map(|w| fold_low(w)).collect();
    if low.iter().any(|w| STOPWORDS.contains(w.as_str())) && low.len() > 1 && STOPWORDS.contains(low[0].as_str()) {
        return String::new();
    }
    if low.iter().all(|w| STOPWORDS.contains(w.as_str())) {
        return String::new();
    }
    if low.iter().any(|w| w.chars().count() < 2) {
        return String::new();
    }
    words.join(" ")
}

fn clean_topic(text: &str) -> String {
    let mut words: Vec<&str> = WORD_RE
        .find_iter(text.trim().trim_matches(|c: char| ".,;:!?".contains(c)))
        .map(|m| m.as_str())
        .collect();
    if words.is_empty() || words.len() > 4 {
        return String::new();
    }
    while words.first().is_some_and(|w| STOPWORDS.contains(fold_low(w).as_str())) {
        words.remove(0);
    }
    while words.last().is_some_and(|w| STOPWORDS.contains(fold_low(w).as_str())) {
        words.pop();
    }
    if words.is_empty() || words.iter().any(|w| w.chars().count() < 2) {
        return String::new();
    }
    words.join(" ")
}

fn split_sentences(para: &str) -> Vec<&str> {
    let marks: HashSet<char> = ['.', '!', '?', ':', '；', ';'].into_iter().collect();
    let mut out = Vec::new();
    let mut start = 0usize;
    let chars: Vec<(usize, char)> = para.char_indices().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let (byte, ch) = chars[i];
        if marks.contains(&ch) {
            // 跳过后随空白，作为切点。
            let mut j = i + 1;
            while j < chars.len() && chars[j].1.is_whitespace() {
                j += 1;
            }
            if j > i + 1 {
                let end = if j < chars.len() { chars[j].0 } else { para.len() };
                out.push(&para[start..end]);
                start = end;
                i = j;
                continue;
            }
        }
        let _ = byte;
        i += 1;
    }
    if start < para.len() {
        out.push(&para[start..]);
    }
    out
}

fn add(ex: &mut Extraction, raw: &str, mut typ: &'static str) {
    let key = norm_key(raw);
    if key.is_empty() || key.chars().count() > 60 {
        return;
    }
    let key_for_lex = key.clone();
    if matches!(typ, "italic" | "quoted" | "phrase")
        && (NONASCII_LATIN_RE.is_match(raw)
            || GERMAN_SUFFIX_RE.is_match(raw)
            || FOREIGN_LEXICON.contains(key_for_lex.as_str()))
    {
        typ = "foreign";
    }
    if !termhood_ok(raw, typ) {
        return;
    }
    *ex.counts.entry(key.clone()).or_default() += 1;
    ex.forms.entry(key.clone()).or_insert_with(|| raw.trim().to_string());
    let prev = ex.types.get(&key).cloned();
    let new_type = match prev.as_deref() {
        Some("arabic") => "arabic".to_string(),
        _ if typ == "arabic" => "arabic".to_string(),
        Some(p) if script_types().contains(p) => p.to_string(),
        _ if script_types().contains(typ) => typ.to_string(),
        Some(p) if p != typ => {
            if p == "person" || typ == "person" {
                "person".to_string()
            } else {
                p.to_string()
            }
        }
        Some(p) => p.to_string(),
        None => typ.to_string(),
    };
    ex.types.insert(key, new_type);
}

fn extract_slug(path: &Path) -> Result<Extraction, String> {
    let mut text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    text = FENCE_RE.replace_all(&text, " ").to_string();
    text = MATH_DISPLAY_RE.replace_all(&text, " ").to_string();
    text = MATH_INLINE_RE.replace_all(&text, " ").to_string();
    text = MATH_PAREN_RE.replace_all(&text, " ").to_string();
    text = MATH_BRACKET_RE.replace_all(&text, " ").to_string();
    text = match TAIL_RE.find(&text) {
        Some(m) => text[..m.start()].to_string(),
        None => text,
    };
    let body = text
        .split('\n')
        .filter(|ln| !(ln.starts_with('#') || ln.starts_with('>') || ln.starts_with('|') || ln.starts_with('!')))
        .collect::<Vec<_>>()
        .join("\n");

    let mut ex = Extraction::default();
    for m in ITALIC_RE.captures_iter(body.as_str()) {
        let c = clean_phrase(&m[1]);
        if !c.is_empty() && !YEAR_RE.is_match(&c) {
            add(&mut ex, &c, "italic");
        }
    }
    for m in QUOTED_RE.captures_iter(body.as_str()) {
        let c = clean_phrase(&m[1]);
        if !c.is_empty() {
            add(&mut ex, &c, "quoted");
        }
    }
    for m in ISM_RE.captures_iter(body.as_str()).flatten() {
        if !ISM_STOP.contains(fold_low(&m[1]).as_str()) {
            add(&mut ex, &m[1], "ism");
        }
    }
    for m in CAP_PAIR_RE.captures_iter(body.as_str()).flatten() {
        let pair = format!("{} {}", &m[1], &m[2]);
        if !STOPWORDS.contains(fold_low(&m[1]).as_str()) {
            add(&mut ex, &pair, "person");
        }
    }
    for m in ARAB_NAME_RE.find_iter(&body).flatten() {
        let seq = m.as_str().trim();
        let toks: Vec<&str> = seq.split(['\u{2019}', ' ']).filter(|t| !t.is_empty()).collect();
        if toks.iter().any(|t| ARAB_PARTICLES.is_match(t)) {
            add(&mut ex, seq, "arabic");
        }
    }
    for para in body.split('\n') {
        for sent in split_sentences(para) {
            let words: Vec<&str> = WORD_RE.find_iter(sent).map(|m| m.as_str()).collect();
            let low: Vec<String> = words.iter().map(|w| fold_low(w)).collect();
            let n = words.len();
            for i in 0..n {
                if STOPWORDS.contains(low[i].as_str()) || words[i].chars().count() < 3 {
                    continue;
                }
                for j in [i + 1, i + 2] {
                    if j >= n || STOPWORDS.contains(low[j].as_str()) || words[j].chars().count() < 3 {
                        break;
                    }
                    add(&mut ex, &words[i..=j].join(" "), "phrase");
                }
            }
        }
    }
    for line in text.split('\n') {
        let Some(m) = HEADING_RE.captures(line) else {
            continue;
        };
        let mut h = SECTION_NO_RE.replace(&m[2], "").to_string();
        h = TAIL_PAREN_RE.replace(&h, "").to_string();
        for seg in TOPIC_SPLIT_RE.split(&h) {
            let c = clean_topic(seg);
            if !c.is_empty() && !TOPIC_GENERIC.contains(fold_low(&c).as_str()) {
                add(&mut ex, &c, "topic");
            }
        }
    }
    for (typ, rx) in SCRIPT_ROUTES.iter() {
        for m in rx.find_iter(&body) {
            let seq = m.as_str().trim();
            if seq.chars().count() < 2 && *typ != "cjk" {
                continue;
            }
            add(&mut ex, seq, typ);
        }
    }
    Ok(ex)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_phrase_keeps_terms_and_rejects_sentences() {
        assert_eq!(clean_phrase("natural kind"), "natural kind");
        assert_eq!(clean_phrase("the argument is valid"), "");
        assert_eq!(clean_phrase("of theory"), "");
    }

    #[test]
    fn sentence_split_respects_boundaries() {
        let s = "First sentence. Second sentence; third";
        let v = split_sentences(s);
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].trim(), "First sentence.");
    }

    #[test]
    fn supplement_name_is_recognized() {
        assert_eq!(
            "a/abduction.peirce.md".trim_end_matches(".md").replace('/', "."),
            "a.abduction.peirce"
        );
    }

    // ---- 073-A3.1 第 26 批：对齐 test_term_harvest.py 五例 ----

    const DOC1: &str = "# Test Entry

The *quuxological realism* view and the *quuxological realism* again.
“florbian transfer” is quoted here. Florbian transfer appears often.
Many scholars defend quuxianism today. Quuxianism matters.
Zorpia Theoretica holds it. Zorpia Theoretica defends it.
Zorpia Theoretica rejects rivals.

dialetheism is already registered and must not enter the pool.
";
    const DOC2: &str = "# Test Entry Two

Florbian transfer and florbian transfer once more, plus prose about
the quaristic sublation mechanism across pages. Zorpia Theoretica wrote it,
and Zorpia Theoretica revised it twice over.
";

    fn harvest_repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
    }

    fn harvest_tmp(tag: &str) -> PathBuf {
        let tmp = std::env::temp_dir().join(format!("sep-harvest-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("corpus/a")).unwrap();
        std::fs::write(tmp.join("corpus/a/doc-one.md"), DOC1).unwrap();
        std::fs::write(tmp.join("corpus/a/doc-two.md"), DOC2).unwrap();
        tmp
    }

    fn harvest_args(tmp: &Path, letter: Option<&str>) -> HarvestArgs {
        HarvestArgs {
            letter: letter.map(str::to_string),
            refresh: false,
            corpus: Some(tmp.join("corpus").to_string_lossy().into_owned()),
            pool: Some(tmp.join("pool.json").to_string_lossy().into_owned()),
            cache: Some(tmp.join("cache").to_string_lossy().into_owned()),
            docs: Vec::new(),
            write: true,
        }
    }

    fn read_pool(tmp: &Path) -> Value {
        let raw = std::fs::read_to_string(tmp.join("pool.json")).unwrap();
        serde_json::from_str(&raw).unwrap()
    }

    #[test]
    fn extraction_and_diff() {
        let tmp = harvest_tmp("extract");
        let env = run(&harvest_repo(), &harvest_args(&tmp, Some("a")));
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let pool = read_pool(&tmp);
        let mut keys: HashMap<String, &Value> = HashMap::new();
        for c in pool["candidates"].as_array().unwrap() {
            keys.insert(c["en"].as_str().unwrap_or("").case_fold().collect(), c);
        }
        assert!(keys.contains_key("quuxological realism"), "{keys:?}");
        assert_eq!(keys["quuxological realism"]["type"], "italic");
        assert!(keys.contains_key("quuxianism"));
        assert!(keys.contains_key("florbian transfer"));
        assert!(keys.contains_key("zorpia theoretica"));
        assert!(!keys.contains_key("dialetheism"));
        assert!(!keys.contains_key("the quaristic"));
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn resume_is_idempotent() {
        let tmp = harvest_tmp("resume");
        let repo = harvest_repo();
        run(&repo, &harvest_args(&tmp, Some("a")));
        let first = read_pool(&tmp);
        let n1 = first["meta"]["candidates"].as_u64().unwrap();
        let files1 = first["meta"]["files_processed"].as_u64().unwrap();
        let mut freq1: HashMap<String, u64> = HashMap::new();
        for c in first["candidates"].as_array().unwrap() {
            freq1.insert(
                c["en"].as_str().unwrap_or("").to_string(),
                c["freq"].as_u64().unwrap_or(0),
            );
        }
        run(&repo, &harvest_args(&tmp, Some("a")));
        let second = read_pool(&tmp);
        assert_eq!(second["meta"]["candidates"].as_u64().unwrap(), n1);
        assert_eq!(second["meta"]["files_processed"].as_u64().unwrap(), files1);
        for c in second["candidates"].as_array().unwrap() {
            let en = c["en"].as_str().unwrap_or("");
            assert_eq!(c["freq"].as_u64().unwrap_or(0), freq1[en], "{en}");
        }
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn arabic_names_and_folding() {
        let tmp = harvest_tmp("arabic");
        std::fs::write(
            tmp.join("corpus/a/doc-arabic.md"),
            "Fakhr al-Qūx al-Zâhir and Ibn Quxâz both wrote on kalam. \
             Ikhwān al-Quxāʾ compiled the epistles. Al-Qûxbârî met \
             al-Quxbari in thought. Ibn Quxâz reappears here. \
             Abu Nasr al-Quxbari agrees.",
        )
        .unwrap();
        let env = run(&harvest_repo(), &harvest_args(&tmp, Some("a")));
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let pool = read_pool(&tmp);
        let mut keys: HashMap<String, &Value> = HashMap::new();
        for c in pool["candidates"].as_array().unwrap() {
            keys.insert(c["en"].as_str().unwrap_or("").to_string(), c);
        }
        assert!(keys.contains_key("Fakhr al-Qūx al-Zâhir"), "{keys:?}");
        assert_eq!(keys["Fakhr al-Qūx al-Zâhir"]["type"], "arabic");
        let merged: Vec<&String> = keys
            .keys()
            .filter(|k| k.case_fold().collect::<String>().replace("abu nasr ", "") == "al-quxbari")
            .collect();
        assert!(!merged.is_empty(), "{:?}", keys.keys().collect::<Vec<_>>());
        assert!(keys.contains_key("Ibn Quxâz"));
        assert_eq!(keys["Ibn Quxâz"]["type"], "arabic");
        for c in pool["candidates"].as_array().unwrap() {
            if c["en"] == "United Provinces" {
                assert_ne!(c["type"], "arabic");
            }
        }
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn termhood_guard_rejects_noise() {
        let tmp = harvest_tmp("noise");
        std::fs::write(
            tmp.join("corpus/a/doc-noise.md"),
            "The reader says “good” and “true” and “yes” throughout.\n\
             It takes place too much; this makes sense in many cases.\n\
             之乎者也矣焉哉\n\
             ## Introduction\n\
             ## Further Reading\n\
             $$x \\rightarrow \\cdot$$ inline math\n\
             Thābit b. For wrote nothing. Zorpian mereology matters.\n",
        )
        .unwrap();
        let env = run(&harvest_repo(), &harvest_args(&tmp, Some("a")));
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let pool = read_pool(&tmp);
        let keys: HashSet<String> = pool["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["en"].as_str().unwrap_or("").case_fold().collect())
            .collect();
        for bad in [
            "good",
            "true",
            "yes",
            "take place",
            "takes place",
            "makes sense",
            "之乎者也矣焉哉",
            "introduction",
            "reading",
            "b. for",
        ] {
            assert!(!keys.contains(bad), "泛词/残渣不应入池: {bad}");
        }
        assert!(keys.contains("quuxological realism"));
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn missing_corpus_errors() {
        let tmp = harvest_tmp("missing");
        let mut args = harvest_args(&tmp, Some("a"));
        args.corpus = Some(tmp.join("nope").to_string_lossy().into_owned());
        let env = run(&harvest_repo(), &args);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn min_freq_by_type() {
        assert_eq!(min_freq("phrase"), PHRASE_MIN_FREQ);
        assert_eq!(min_freq("quoted"), 3);
        assert_eq!(min_freq("person"), 5);
        assert_eq!(min_freq("topic"), 1);
        for t in ["greek", "hebrew", "cyrillic", "devanagari", "cjk"] {
            assert_eq!(min_freq(t), 1);
        }
        // 未单列的类型（含 arabic）走 OTHER 门。
        assert_eq!(min_freq("other"), OTHER_MIN_FREQ);
        assert_eq!(min_freq("arabic"), OTHER_MIN_FREQ);
        assert_eq!(fold_low("ṢADRA"), "ṣadra");
    }

    #[test]
    fn clean_topic_trims_stopword_edges_and_limits() {
        assert_eq!(clean_topic("the nature of consciousness"), "nature of consciousness");
        assert_eq!(clean_topic("of the"), "");
        // 超过四词即弃（与 clean_phrase 同上门）。
        assert_eq!(clean_topic("a one b two c"), "");
        assert_eq!(clean_topic("consciousness"), "consciousness");
        assert_eq!(clean_topic("x"), "");
    }

    #[test]
    fn cache_roundtrip_and_corrupt_inputs() {
        let tmp = harvest_tmp("cache");
        let mut ex = Extraction::default();
        ex.counts.insert("natural kind".to_string(), 4);
        ex.forms.insert("natural kind".to_string(), "natural kinds".to_string());
        ex.types.insert("natural kind".to_string(), "phrase".to_string());
        let path = tmp.join("cache/a.json");
        write_cache(&path, &ex).expect("write cache");
        let loaded = load_cache(&path).expect("有效缓存");
        assert_eq!(loaded.counts.get("natural kind"), Some(&4));
        assert_eq!(
            loaded.forms.get("natural kind").map(String::as_str),
            Some("natural kinds")
        );
        assert_eq!(loaded.types.get("natural kind").map(String::as_str), Some("phrase"));
        // 缺失或非法缓存：显式报错（run 侧重抽取并刷新缓存）。
        assert!(load_cache(&tmp.join("none.json")).is_err());
        std::fs::write(tmp.join("bad.json"), "not json").unwrap();
        assert!(load_cache(&tmp.join("bad.json")).is_err());
        // 只有部分字段的缓存：缺的字段为空。
        std::fs::write(tmp.join("partial.json"), r#"{"counts":{"x":2}}"#).unwrap();
        let partial = load_cache(&tmp.join("partial.json")).expect("部分字段缓存仍可读");
        assert_eq!(partial.counts.get("x"), Some(&2));
        assert!(partial.forms.is_empty() && partial.types.is_empty());
        std::fs::remove_dir_all(&tmp).ok();
    }

    /// C-14：缓存损坏必须显式重抽取并刷新缓存，不得静默按零候选放行。
    #[test]
    fn corrupt_cache_is_repaired_by_reextraction() {
        let tmp = harvest_tmp("repair-cache");
        let repo = harvest_repo();
        let mut args = harvest_args(&tmp, Some("a"));
        args.docs = vec!["a/doc-one.md".to_string()];
        let env = run(&repo, &args);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["cache_written"], 1);
        let cache = tmp.join("cache/a.doc-one.json");
        std::fs::write(&cache, "not json").unwrap();
        let env2 = run(&repo, &args);
        assert_eq!(env2.exit_code, EXIT_OK, "{:?}", env2.errors);
        assert_eq!(env2.data["cache_written"], 1, "{:?}", env2.data);
        assert_eq!(env2.data["cache_repaired"], 1, "{:?}", env2.data);
        let repaired: Value = serde_json::from_str(&std::fs::read_to_string(&cache).unwrap()).unwrap();
        assert!(repaired.get("counts").is_some(), "{repaired}");
        let pool = read_pool(&tmp);
        assert!(
            pool["candidates"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["en"] == "quuxological realism"),
            "{pool}"
        );
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn registered_keys_include_registry_parts_and_pool() {
        let tmp = harvest_tmp("keys");
        std::fs::create_dir_all(tmp.join("zh")).unwrap();
        std::fs::create_dir_all(tmp.join("tasks")).unwrap();
        std::fs::write(
            tmp.join("zh/shu-yu-biao.md"),
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n\
             | --- | --- | --- | --- | --- | --- |\n\
             | supervenience | — | 随附性 | a/demo | ADR | 2026-12-01 |\n\
             | natural kind / kind | — | 自然类 | a/demo | ADR | 2026-12-01 |\n",
        )
        .unwrap();
        std::fs::write(
            tmp.join("zh/ren-ming-biao.md"),
            "| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现 | 依据 | 裁定日期 |\n\
             | --- | --- | --- | --- | --- | --- | --- | --- |\n\
             | Abelard | — | 阿伯拉尔 | 法国 | 1079-1142 | a/abelard | ADR | 2026-12-01 |\n",
        )
        .unwrap();
        std::fs::write(
            tmp.join(POOL_REL),
            serde_json::json!({"candidates": [{"en": "veil of ignorance / ignorance veil"}]}).to_string(),
        )
        .unwrap();
        let keys = load_registered_keys(&tmp).unwrap();
        // 术语表整键与斜线部件都算已登记。
        assert!(keys.contains(&norm_key_quote("supervenience")));
        assert!(keys.contains(&norm_key_quote("natural kind / kind")));
        assert!(keys.contains(&norm_key_quote("natural kind")));
        assert!(keys.contains(&norm_key_quote("kind")));
        assert!(keys.contains(&norm_key_quote("Abelard")));
        // 候选池只登记斜线部件（整键不拆时不含斜线本身）。
        assert!(keys.contains(&norm_key_quote("veil of ignorance")));
        assert!(keys.contains(&norm_key_quote("ignorance veil")));
        // 两表与池都缺失时为空集。
        let bare = harvest_tmp("keys-empty");
        assert!(load_registered_keys(&bare).unwrap().is_empty());
        std::fs::remove_dir_all(&tmp).ok();
        std::fs::remove_dir_all(&bare).ok();
    }

    #[test]
    fn collect_docs_filters_letter_excludes_assets_and_non_md() {
        let tmp = harvest_tmp("collect");
        let corpus = tmp.join("corpus");
        std::fs::create_dir_all(corpus.join("b")).unwrap();
        std::fs::write(corpus.join("b/doc-b.md"), "B doc").unwrap();
        std::fs::write(corpus.join("SUMMARY.md"), "# summary").unwrap();
        std::fs::write(corpus.join("a/notes.txt"), "not md").unwrap();
        std::fs::create_dir_all(corpus.join("assets")).unwrap();
        std::fs::write(corpus.join("assets/img.md"), "![x](y)").unwrap();
        let all = collect_docs(&corpus, None, &[]).unwrap();
        assert_eq!(all.len(), 3, "{all:?}");
        assert!(all.iter().all(|(rel, _)| rel.ends_with(".md")));
        assert!(
            !all.iter()
                .any(|(rel, _)| rel == "SUMMARY.md" || rel.starts_with("assets/"))
        );
        // 字母过滤大小写不敏感。
        assert_eq!(collect_docs(&corpus, Some("A"), &[]).unwrap().len(), 2);
        assert_eq!(collect_docs(&corpus, Some("b"), &[]).unwrap().len(), 1);
        // 显式 docs 列表：相对路径相对语料目录，缺失文件忽略。
        let explicit = collect_docs(&corpus, None, &["a/doc-one.md".to_string(), "missing.md".to_string()]).unwrap();
        assert_eq!(explicit.len(), 1);
        assert_eq!(explicit[0].0, "a/doc-one.md");
        // 绝对路径同样按语料目录取相对名。
        let abs = tmp.join("corpus/b/doc-b.md").to_string_lossy().into_owned();
        let abs_docs = collect_docs(&corpus, None, &[abs]).unwrap();
        assert_eq!(abs_docs.len(), 1);
        assert_eq!(abs_docs[0].0, "b/doc-b.md");
        // 语料目录外路径必须拒绝。
        let outside = tmp.join("outside.md");
        std::fs::write(&outside, "outside").unwrap();
        let err = collect_docs(&corpus, None, &[outside.to_string_lossy().into_owned()]).unwrap_err();
        assert!(err.contains("越出语料目录"), "{err}");
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn corrupt_registry_is_error_not_empty_keys() {
        let tmp = harvest_tmp("bad-registry");
        std::fs::create_dir_all(tmp.join("zh/shu-yu-biao.md")).unwrap();
        assert!(load_registered_keys(&tmp).is_err());
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn docs_mode_refresh_and_cache_reuse() {
        let tmp = harvest_tmp("docs-mode");
        let repo = harvest_repo();
        let mut args = harvest_args(&tmp, Some("a"));
        args.docs = vec!["a/doc-one.md".to_string()];
        let env = run(&repo, &args);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["files_processed"], 1);
        assert_eq!(env.data["cache_written"], 1);
        // 缓存命中：第二次不再重写。
        let env2 = run(&repo, &args);
        assert_eq!(env2.data["cache_written"], 0);
        // 强制刷新：重写缓存。
        args.refresh = true;
        let env3 = run(&repo, &args);
        assert_eq!(env3.data["cache_written"], 1);
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn cache_invalidates_when_source_changes() {
        let tmp = harvest_tmp("stale-cache");
        let repo = harvest_repo();
        let mut args = harvest_args(&tmp, Some("a"));
        args.docs = vec!["a/doc-one.md".to_string()];
        let env = run(&repo, &args);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["cache_written"], 1);
        let src = tmp.join("corpus/a/doc-one.md");
        let mut text = std::fs::read_to_string(&src).unwrap();
        text.push_str("\nQuuxological realism appears again.\n");
        std::fs::write(&src, text).unwrap();
        let env2 = run(&repo, &args);
        assert_eq!(env2.exit_code, EXIT_OK, "{:?}", env2.errors);
        assert_eq!(env2.data["cache_written"], 1, "{:?}", env2.data);
        let cache: Value =
            serde_json::from_str(&std::fs::read_to_string(tmp.join("cache/a.doc-one.json")).unwrap()).unwrap();
        assert!(
            cache["source_sha256"].as_str().is_some_and(|s| s.len() == 64),
            "{cache}"
        );
        assert_eq!(cache["corpus"], json!(corpus_id(&repo, &tmp.join("corpus"))));
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn docs_subset_keeps_existing_frequency_max() {
        let tmp = harvest_tmp("docs-max-freq");
        let repo = harvest_repo();
        std::fs::write(
            tmp.join("pool.json"),
            json!({"candidates": [
                {"en": "Quuxological realism", "freq": 999, "type": "italic", "status": "new"}
            ]})
            .to_string(),
        )
        .unwrap();
        let mut args = harvest_args(&tmp, Some("a"));
        args.docs = vec!["a/doc-one.md".to_string()];
        let env = run(&repo, &args);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let pool = read_pool(&tmp);
        let hit = pool["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| {
                c["en"]
                    .as_str()
                    .is_some_and(|s| s.eq_ignore_ascii_case("Quuxological realism"))
            })
            .unwrap();
        assert_eq!(hit["freq"], 999, "{pool}");
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn supplement_files_counted() {
        let tmp = harvest_tmp("supplement-count");
        std::fs::write(tmp.join("corpus/a/doc.extra.md"), "Quuxological realism again.\n").unwrap();
        let env = run(&harvest_repo(), &harvest_args(&tmp, Some("a")));
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["files_processed"], 3);
        assert_eq!(env.data["supplement_files"], 1);
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn dry_run_leaves_pool_untouched() {
        let tmp = harvest_tmp("nowrite");
        let mut args = harvest_args(&tmp, Some("a"));
        args.write = false;
        let env = run(&harvest_repo(), &args);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert!(env.data["pool_written"].is_null());
        assert!(!tmp.join("pool.json").exists());
        // 缓存与写池无关，照常落盘。
        assert!(tmp.join("cache/a.doc-one.json").exists());
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn whole_corpus_meta_scope_all() {
        let tmp = harvest_tmp("scope-all");
        std::fs::create_dir_all(tmp.join("corpus/b")).unwrap();
        std::fs::write(tmp.join("corpus/b/doc-b.md"), "Zorpia Theoretica agrees.\n").unwrap();
        let env = run(&harvest_repo(), &harvest_args(&tmp, None));
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["meta"]["scope"].as_str(), Some("all"));
        assert_eq!(env.data["files_processed"], 3);
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn invalid_or_candidate_missing_pool_errors_without_overwrite() {
        let tmp = harvest_tmp("bad-pool");
        let pool = tmp.join("tasks/term-pool.json");
        std::fs::create_dir_all(pool.parent().unwrap()).unwrap();
        let mut args = harvest_args(&tmp, Some("a"));
        args.pool = Some(pool.to_string_lossy().into_owned());
        for raw in ["{\"candidates\": [", "{\"meta\": {}}"] {
            std::fs::write(&pool, raw).unwrap();
            let env = run(&tmp, &args);
            assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{raw}: {:?}", env.errors);
            assert!(
                env.errors.iter().any(|e| e.message.contains("候选池")),
                "{:?}",
                env.errors
            );
            assert_eq!(std::fs::read_to_string(&pool).unwrap(), raw);
        }
        std::fs::remove_dir_all(&tmp).ok();
    }
}
