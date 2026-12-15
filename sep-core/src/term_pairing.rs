//! 审定引用配对索引构建（自 `tools/term_pairing.py` 的 build／save 面迁移，T068／ADR-0088）。
//!
//! 扫 termonline 缓存 JSON，抽取 `[cn, en, std, code, lib]` 记录并按
//! `by_key`／`en`／`cn` 三映射建索引，gzip 落盘；供 `check terms` 的配对判据消费。
//! 判据正文见 ADR-0088；本模块先迁索引侧（2026-12-04），分类判定随后接线。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use fancy_regex::Regex as FancyRegex;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use unicode_casefold::UnicodeCaseFold;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

pub const INDEX_PATH: &str = "specs/058-term-full-reextraction/results/term-pair-index.json.gz";
pub const STD_INDEX_PATH: &str = "specs/058-term-full-reextraction/results/std-pair-index.json.gz";
pub const QD: &str = "specs/008-terminology-campaign/results/queries/termonline-all";
pub const STD_QD: &str = "specs/008-terminology-campaign/results/queries/termonline-standard";

pub const LIB_AUDIT: &str = "audit";
pub const LIB_TW: &str = "tw";
pub const LIB_STD: &str = "std";
pub const LIB_OTHER: &str = "other";

static GENITIVE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"['’][sS]?\b").unwrap());
static STRONG_KEEP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^a-z0-9\u{4e00}-\u{9fff}]+").unwrap());
static PART_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[;,]").unwrap());
static BRACKET_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[[^\]]*\]").unwrap());
static BRACKET_INNER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[([^\]]*)\]").unwrap());
static PAREN_CN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"（[^）]*）|\([^)]*\)").unwrap());
static CACHE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^0-9a-zA-Z]+").unwrap());
static KEY_SLASH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*/\s*").unwrap());
static ZH_QUOTE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"[“"]([^”"]{1,14})[”"]"#).unwrap());
static ZH_AUDIT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"审定[^；。，]{0,16}?[＝作]([一-鿿]{2,10})").unwrap());
static CJK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[一-鿿]").unwrap());
static CODE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d{2}\.\d{3,4}").unwrap());
static ACK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"不采|不收录|无收录|仅收|无相关|无对口|无直接|无查询件|无精确命中|无命中|无裸词|无“|无独立|未收|查无|0 条|未见|非本词|命中他义|非审定|无该条|对照库|其他来源|不一致|义近|异义|异形|形异|同形异|异构形|异拼|异序|异概念|分义|英文对|英文列作|通名|相邻形|全称形|形容词形|直接命中|同名噪声|同形噪声|噪声命中|佐证|撞形|降为亦作|审定形|《数学名词》形|非哲学义|语序|并行|分立|复数形|省略|缩略|本行为|研判|同族|核心词|复合|简称|上限|豁免|本库首译|首译|收“|有“|定名系|定名裁定|对照形|作废|保留现译|统一族形|无审定|审定公布库无",
    )
    .unwrap()
});
static NEG_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"无相关|无对口|未收|查无|无命中|0 条|未见|无“|无独立|不收录|仅收|非本词|命中他义|非审定|对照库|其他来源|不一致|无该键配对条目|无配对条目|无[^；，]{0,24}对口")
        .unwrap()
});
static CITE_CN_FANCY: LazyLock<FancyRegex> = LazyLock::new(|| FancyRegex::new(r"(?<!亦)作“([^”]{1,30})”").unwrap());
static EXPLICIT_FANCY: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"审定(?!库?无|库?未|公布库无)[^；“”]{0,60}?“|审定[^；]{0,40}?[＝=]").unwrap());
const OTHER_MARKS: [&str; 5] = ["中华思想文化术语传播工程", "其他术语库", "百科", "维基", "辞典"];
const TW_MARKS: [&str; 2] = ["海峡两岸", "对照库"];

/// 折叠形：剥属格 's、去变音符、小写，只留拉丁字母数字与 CJK。
pub fn strong(s: &str) -> String {
    let s = GENITIVE_RE.replace_all(s, "");
    let s: String = s.case_fold().collect();
    let s: String = s.nfkd().filter(|c| !is_combining_mark(*c)).collect();
    STRONG_KEEP_RE.replace_all(&s, "").to_string()
}

/// 英文各义项（分号／逗号分隔）的折叠形与去复数形，-ise/-ize、-our/-or 互认。
pub fn en_stems(s: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    for part in PART_SPLIT_RE.split(s) {
        let t = strong(part);
        if t.chars().count() < 3 {
            continue;
        }
        let mut forms: HashSet<String> = HashSet::from([t.clone()]);
        for (a, b) in [("ise", "ize"), ("isation", "ization"), ("our", "or")] {
            if t.contains(a) {
                forms.insert(t.replace(a, b));
            }
            if t.contains(b) {
                forms.insert(t.replace(b, a));
            }
        }
        for (suf, rep) in [("ies", "y"), ("ses", "s"), ("es", ""), ("s", "")] {
            if t.ends_with(suf) && t.chars().count() > suf.chars().count() + 2 {
                forms.insert(format!("{}{}", &t[..t.len() - suf.len()], rep));
            }
        }
        out.extend(forms.into_iter().filter(|x| x.chars().count() >= 3));
    }
    out
}

/// 中文形归一：GB 方括号是可选字，两种都收；括注剥离。
pub fn cn_keys(s: &str) -> HashSet<String> {
    let base = PAREN_CN_RE.replace_all(s, "").to_string();
    let without = strong(&BRACKET_RE.replace_all(&base, ""));
    let with = strong(&BRACKET_INNER_RE.replace_all(&base, "$1"));
    [without, with].into_iter().filter(|x| !x.is_empty()).collect()
}

/// 来源名→库别；未知非空来源一律视为审定公布（历史缓存默认）。
pub fn lib_of(std: &str) -> Option<&'static str> {
    if std.is_empty() {
        return None;
    }
    if std.contains("海峡两岸") {
        return Some(LIB_TW);
    }
    if std.contains("国家标准") || std.contains("标准文件") {
        return Some(LIB_STD);
    }
    if std.contains("百科") || std.contains("辞典") || std.contains("维基") || std.contains("传播工程") {
        return Some(LIB_OTHER);
    }
    Some(LIB_AUDIT)
}

/// 缓存文件名推导（与 cnki_query.safe_key 同式：非字母数字折下划线）。
/// 分类判定接线（`classify_row` 等）前暂未被调用，保留为 Python API 对应实现。
#[allow(dead_code)]
pub fn cache_filename(key: &str) -> String {
    CACHE_RE
        .replace_all(&key.trim().to_lowercase(), "_")
        .trim_matches('_')
        .to_string()
}

/// 登记行内出现过的中文形集合：译法各形（分号／顿号／斜线分隔）＋所有引号内中文形
/// ＋「审定…作／＝X」的 X。
pub fn zh_forms(zh: &str, extra: &str) -> HashSet<String> {
    let raw = PAREN_CN_RE.replace_all(zh, "").to_string();
    let mut forms = HashSet::new();
    for part in raw.split(['；', ';', '、', '／', '/', '|']) {
        let p = part.trim_matches([' ', '《', '》', '\u{3000}']);
        if !p.is_empty() {
            forms.extend(cn_keys(p));
        }
    }
    let joined = format!("{zh} {extra}");
    for cap in ZH_QUOTE_RE.captures_iter(&joined) {
        if CJK_RE.is_match(&cap[1]) {
            forms.extend(cn_keys(&cap[1]));
        }
    }
    for cap in ZH_AUDIT_RE.captures_iter(&joined) {
        forms.extend(cn_keys(&cap[1]));
    }
    forms
}

/// 按分号切句，但括号内的分号不切。
pub fn split_segments(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut depth = 0i32;
    for ch in text.chars() {
        if ch == '（' || ch == '(' {
            depth += 1;
        } else if ch == '）' || ch == ')' {
            depth = (depth - 1).max(0);
        }
        if (ch == '；' || ch == ';') && depth == 0 {
            out.push(std::mem::take(&mut buf));
        } else {
            buf.push(ch);
        }
    }
    out.push(buf);
    out
}

/// 行内是否引出了审定的具体形：同一分段里出现「审定…作／形／收／有／＝“X”」或
/// 「审定“X”」即算交代清楚。
pub fn explicit_citation(text: &str) -> bool {
    for seg in split_segments(text) {
        if seg.contains("审定") && EXPLICIT_FANCY.is_match(&seg).unwrap_or(false) {
            return true;
        }
    }
    false
}

/// 待判文本：默认只看依据列；译法列自身写有“审定…”时才并入。
pub fn claim_text(trans: &str, basis: &str) -> String {
    if trans.contains("审定") {
        format!("{trans}；{basis}")
    } else {
        basis.to_string()
    }
}

/// 该依据是否主张审定命中且未说明（true = 需要配对否则告警）。
pub fn needs_pairing(basis: &str) -> bool {
    for seg in split_segments(basis) {
        if !seg.contains("审定") {
            continue;
        }
        if explicit_citation(&seg) {
            continue;
        }
        if ACK_RE.is_match(&seg) || NEG_RE.is_match(&seg) {
            continue;
        }
        return true;
    }
    false
}

/// 依据是否主张 GB 标准库命中且未说明（true = 需配对否则告警）。
pub fn needs_std_pairing(basis: &str) -> bool {
    if !basis.contains("GB 标准库") && !basis.contains("termonline-standard") {
        return false;
    }
    if ["无收录", "查无", "无配对", "无直接对应", "无该键配对条目"]
        .iter()
        .any(|x| basis.contains(x))
    {
        return false;
    }
    if explicit_citation(basis) || ACK_RE.is_match(basis) {
        return false;
    }
    true
}

fn tail_chars(s: &str, n: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    let start = chars.len().saturating_sub(n);
    chars[start..].iter().collect()
}

fn pool_ids(index: &Index, key: &str, stems: &HashSet<String>, forms: &HashSet<String>) -> HashSet<usize> {
    let mut ids = HashSet::new();
    let segs = KEY_SLASH_RE.split(key);
    for s in std::iter::once(key).chain(segs) {
        if let Some(v) = index.by_key.map.get(&cache_filename(s)) {
            ids.extend(v.iter().copied());
        }
    }
    for e in stems {
        if let Some(v) = index.en.map.get(e) {
            ids.extend(v.iter().copied());
        }
    }
    for f in forms {
        if let Some(v) = index.cn.map.get(f) {
            ids.extend(v.iter().copied());
        }
    }
    ids
}

fn stems_of(key: &str) -> HashSet<String> {
    let mut stems = en_stems(key);
    for s in KEY_SLASH_RE.split(key) {
        stems.extend(en_stems(s));
    }
    stems
}

fn en_hit(rec: &[String], stems: &HashSet<String>) -> bool {
    !en_stems(&rec[1]).is_disjoint(stems)
}

fn cn_hit(rec: &[String], forms: &HashSet<String>) -> bool {
    !cn_keys(&rec[0]).is_disjoint(forms)
}

/// 单行判定：返回 verdict ∈ pair/en-only/cn-only/tw-only/none（判据见 ADR-0088）。
pub fn classify_row(key: &str, zh: &str, basis: &str, index: &Index) -> &'static str {
    classify_row_hit(key, zh, basis, index).0
}

/// 单行判定并返回命中记录 `[cn, en, std, code, lib]`（none 时为空表；与 Python `classify_row` 同形）。
pub fn classify_row_hit(key: &str, zh: &str, basis: &str, index: &Index) -> (&'static str, Vec<String>) {
    let forms = zh_forms(zh, basis);
    let stems = stems_of(key);
    let ids = pool_ids(index, key, &stems, &forms);
    let audit_pool: Vec<&Vec<String>> = ids
        .iter()
        .map(|i| &index.records[*i])
        .filter(|r| r[4] == LIB_AUDIT)
        .collect();
    let mut en_hits: Vec<&Vec<String>> = Vec::new();
    let mut cn_hits: Vec<&Vec<String>> = Vec::new();
    for r in audit_pool.iter().copied() {
        let e = en_hit(r, &stems);
        let c = cn_hit(r, &forms);
        if e && c {
            return ("pair", r.clone());
        }
        if e {
            en_hits.push(r);
        }
        if c {
            cn_hits.push(r);
        }
    }
    if let Some(r) = en_hits.first() {
        return ("en-only", (*r).clone());
    }
    if let Some(r) = cn_hits.first() {
        return ("cn-only", (*r).clone());
    }
    for i in &ids {
        let r = &index.records[*i];
        if r[4] == LIB_TW && (en_hit(r, &stems) || cn_hit(r, &forms)) {
            return ("tw-only", r.clone());
        }
    }
    ("none", vec![String::new(); 5])
}

/// 标准文件术语库（GB 标准）配对判定：同 classify_row，条目全按标准库计。
pub fn classify_std_row(key: &str, zh: &str, basis: &str, index: &Index) -> &'static str {
    let forms = zh_forms(zh, basis);
    let stems = stems_of(key);
    let ids = pool_ids(index, key, &stems, &forms);
    let pool: Vec<&Vec<String>> = ids.iter().map(|i| &index.records[*i]).collect();
    let en_hits: Vec<&&Vec<String>> = pool.iter().filter(|r| en_hit(r, &stems)).collect();
    if en_hits.iter().any(|r| cn_hit(r, &forms)) {
        return "pair";
    }
    if !en_hits.is_empty() {
        return "en-only";
    }
    if pool.iter().any(|r| cn_hit(r, &forms)) {
        return "cn-only";
    }
    "none"
}

/// 显式引证清单 [(声称库别, 所引中文形, 前文窗口, 是否带条文号)]。
pub fn citation_claims(text: &str) -> Vec<(&'static str, String, String, bool)> {
    let mut out = Vec::new();
    for seg in split_segments(text) {
        for cap in CITE_CN_FANCY.captures_iter(&seg).flatten() {
            let cn = cap.get(1).map_or("", |m| m.as_str()).to_string();
            if !CJK_RE.is_match(&cn) {
                continue;
            }
            let start = cap.get(0).map_or(0, |m| m.start());
            let w = tail_chars(&seg[..start], 90);
            let audit = w.contains("审定")
                && !["非审定", "审定公布库无", "审定库无", "审定无"]
                    .iter()
                    .any(|x| w.contains(x));
            let tw = TW_MARKS.iter().any(|x| w.contains(x));
            let other = OTHER_MARKS.iter().any(|x| w.contains(x));
            let lib = if audit && (tw || other) {
                "mixed"
            } else if audit {
                LIB_AUDIT
            } else if tw {
                LIB_TW
            } else if other {
                LIB_OTHER
            } else {
                continue;
            };
            out.push((lib, cn, tail_chars(&w, 46), CODE_RE.is_match(&w)));
        }
    }
    out
}

/// 库名如实检查：返回问题描述列表（空＝无问题）。
pub fn audit_citation_libs(index: &Index, key: &str, basis: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for (lib, cn, _ctx, coded) in citation_claims(basis) {
        if coded && lib != "mixed" {
            continue;
        }
        let mut ids = HashSet::new();
        for k in cn_keys(&cn) {
            if let Some(v) = index.cn.map.get(&k) {
                ids.extend(v.iter().copied());
            }
        }
        if ids.is_empty() {
            continue;
        }
        let libs: HashSet<&str> = ids.iter().map(|i| index.records[*i][4].as_str()).collect();
        if lib == "mixed" {
            bad.push(format!("{key}：同段既称审定又称对照库／其他库（引“{cn}”）"));
        } else if !libs.contains(lib) {
            let mut sorted: Vec<&str> = libs.into_iter().collect();
            sorted.sort();
            bad.push(format!("{key}：引“{cn}”作{lib}，索引内只见{}", sorted.join("／")));
        }
    }
    bad
}

#[derive(Default)]
struct OrderedIndex {
    order: Vec<String>,
    map: HashMap<String, Vec<usize>>,
}

impl OrderedIndex {
    fn push(&mut self, key: &str, id: usize) {
        if !self.map.contains_key(key) {
            self.order.push(key.to_string());
        }
        self.map.entry(key.to_string()).or_default().push(id);
    }

    fn to_json(&self) -> Value {
        let mut m = Map::new();
        for k in &self.order {
            m.insert(k.clone(), json!(self.map[k]));
        }
        Value::Object(m)
    }

    fn len(&self) -> usize {
        self.order.len()
    }
}

#[derive(Default)]
pub struct Index {
    records: Vec<Vec<String>>,
    by_key: OrderedIndex,
    en: OrderedIndex,
    cn: OrderedIndex,
}

impl Index {
    pub fn records_len(&self) -> usize {
        self.records.len()
    }

    pub fn by_key_len(&self) -> usize {
        self.by_key.len()
    }

    pub fn en_len(&self) -> usize {
        self.en.len()
    }

    pub fn cn_len(&self) -> usize {
        self.cn.len()
    }

    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("records".to_string(), json!(self.records));
        m.insert("by_key".to_string(), self.by_key.to_json());
        m.insert("en".to_string(), self.en.to_json());
        m.insert("cn".to_string(), self.cn.to_json());
        Value::Object(m)
    }
}

/// 扫描缓存目录建索引；`files` 为空时取目录下全部 `*.json`（排序）。
pub fn build_index(files: &[PathBuf], force_lib: Option<&str>) -> Index {
    let mut index = Index::default();
    let mut rec_ids: HashMap<(String, String, String, String, String), usize> = HashMap::new();
    for path in files {
        let Some(key) = path.file_stem().map(|s| s.to_string_lossy().to_string()) else {
            continue;
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        let Ok(j) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let Some(hits) = j.get("hits").and_then(Value::as_array) else {
            continue;
        };
        for h in hits {
            let std = h
                .get("standard")
                .and_then(Value::as_str)
                .or_else(|| h.get("source").and_then(Value::as_str))
                .unwrap_or("")
                .to_string();
            let Some(lib) = force_lib
                .map(str::to_string)
                .or_else(|| lib_of(&std).map(str::to_string))
            else {
                continue;
            };
            let cn = h.get("cn").and_then(Value::as_str).unwrap_or("").to_string();
            let en = h.get("en").and_then(Value::as_str).unwrap_or("").to_string();
            let code = h
                .get("code")
                .and_then(Value::as_str)
                .or_else(|| h.get("wordNumber").and_then(Value::as_str))
                .unwrap_or("")
                .to_string();
            let sig = (cn.clone(), en.clone(), std.clone(), code.clone(), lib.clone());
            let rid = match rec_ids.get(&sig) {
                Some(id) => *id,
                None => {
                    let id = index.records.len();
                    rec_ids.insert(sig, id);
                    index.records.push(vec![cn, en, std, code, lib]);
                    id
                }
            };
            index.by_key.push(&key, rid);
            for e in en_stems(&index.records[rid][1]) {
                index.en.push(&e, rid);
            }
            for ck in cn_keys(&index.records[rid][0]) {
                index.cn.push(&ck, rid);
            }
        }
    }
    index
}

fn json_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "json"))
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files
}

/// 序列化并 gzip 落盘；返回未压缩字节数。
pub fn save_index(index: &Index, path: &Path) -> Result<usize, String> {
    let payload = serde_json::to_vec(&index.to_json()).map_err(|e| format!("序列化失败: {e}"))?;
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| format!("建目录失败: {e}"))?;
    }
    let file = std::fs::File::create(path).map_err(|e| format!("写 {} 失败: {e}", path.display()))?;
    let mut enc = GzEncoder::new(file, Compression::new(9));
    enc.write_all(&payload).map_err(|e| format!("gzip 写失败: {e}"))?;
    enc.finish().map_err(|e| format!("gzip 收尾失败: {e}"))?;
    Ok(payload.len())
}

/// 读取 gzip 索引（`run_build` 的逆操作）。
pub fn load_index(path: &Path) -> Result<Index, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("读 {} 失败: {e}", path.display()))?;
    let mut dec = GzDecoder::new(file);
    let mut text = String::new();
    dec.read_to_string(&mut text).map_err(|e| format!("解压失败: {e}"))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("索引非法 JSON: {e}"))?;
    let records = v
        .get("records")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|r| {
                    r.as_array()
                        .map(|xs| xs.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect())
                        .unwrap_or_default()
                })
                .collect()
        })
        .unwrap_or_default();
    let ordered = |name: &str| -> OrderedIndex {
        let mut idx = OrderedIndex::default();
        if let Some(m) = v.get(name).and_then(Value::as_object) {
            for (k, arr) in m {
                let ids: Vec<usize> = arr
                    .as_array()
                    .map(|xs| xs.iter().filter_map(Value::as_u64).map(|n| n as usize).collect())
                    .unwrap_or_default();
                idx.order.push(k.clone());
                idx.map.insert(k.clone(), ids);
            }
        }
        idx
    };
    Ok(Index {
        records,
        by_key: ordered("by_key"),
        en: ordered("en"),
        cn: ordered("cn"),
    })
}

pub fn run_build(root: &Path, out: Option<&str>, std_out: Option<&str>) -> Envelope {
    let qd = root.join(QD);
    let std_qd = root.join(STD_QD);
    if !qd.is_dir() {
        return Envelope::new("registry.pair-index", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("缓存目录缺失：{}", qd.display()),
        )]);
    }
    let files = json_files(&qd);
    let index = build_index(&files, None);
    let out_path = out.map_or_else(|| root.join(INDEX_PATH), |p| root.join(p));
    let size = match save_index(&index, &out_path) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("registry.pair-index", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_WRITE", err)]);
        }
    };
    let sfiles = json_files(&std_qd);
    let sindex = build_index(&sfiles, Some(LIB_STD));
    let std_path = std_out.map_or_else(|| root.join(STD_INDEX_PATH), |p| root.join(p));
    let ssize = match save_index(&sindex, &std_path) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("registry.pair-index", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_WRITE", err)]);
        }
    };
    let mut by_lib: HashMap<String, usize> = HashMap::new();
    for r in &index.records {
        *by_lib.entry(r[4].clone()).or_insert(0) += 1;
    }
    let mut libs: Vec<(String, usize)> = by_lib.into_iter().collect();
    libs.sort();
    Envelope::new("registry.pair-index", EXIT_OK).with_data(json!({
        "files": files.len(),
        "records": index.records_len(),
        "by_lib": libs.into_iter().map(|(k, v)| json!({"lib": k, "n": v})).collect::<Vec<_>>(),
        "by_key": index.by_key_len(),
        "en": index.en_len(),
        "cn": index.cn_len(),
        "out": out_path.strip_prefix(root).unwrap_or(&out_path).to_string_lossy().replace('\\', "/"),
        "bytes": size,
        "std_files": sfiles.len(),
        "std_records": sindex.records_len(),
        "std_out": std_path.strip_prefix(root).unwrap_or(&std_path).to_string_lossy().replace('\\', "/"),
        "std_bytes": ssize,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strong_folds_genitive_diacritics() {
        assert_eq!(strong("Kant's Critique"), "kantcritique");
        assert_eq!(strong("Nō"), "no");
        assert_eq!(strong("優先[方]法"), "優先方法");
    }

    #[test]
    fn en_stems_variants() {
        let s = en_stems("organise; color");
        assert!(s.contains("organise"));
        assert!(s.contains("organize"));
        assert!(s.contains("colour"));
        assert!(s.contains("color"));
    }

    #[test]
    fn cn_keys_brackets() {
        let s = cn_keys("优先[方]法");
        assert!(s.contains("优先法"));
        assert!(s.contains("优先方法"));
    }

    #[test]
    fn lib_classification() {
        assert_eq!(lib_of(""), None);
        assert_eq!(lib_of("海峡两岸名词对照库"), Some(LIB_TW));
        assert_eq!(lib_of("国家标准文件"), Some(LIB_STD));
        assert_eq!(lib_of("百科"), Some(LIB_OTHER));
        assert_eq!(lib_of("审定公布"), Some(LIB_AUDIT));
    }

    #[test]
    fn cache_name_normalizes() {
        assert_eq!(cache_filename("Café au lait"), "caf_au_lait");
    }

    fn demo_index() -> Index {
        let mut idx = Index {
            records: vec![
                vec![
                    "论证".into(),
                    "argument".into(),
                    "自然辩证法名词".into(),
                    "06.155".into(),
                    LIB_AUDIT.into(),
                ],
                vec![
                    "反本质论".into(),
                    "anti-essentialism".into(),
                    "海峡两岸名词对照库".into(),
                    "x".into(),
                    LIB_TW.into(),
                ],
            ],
            ..Default::default()
        };
        for (i, rec) in idx.records.iter().enumerate() {
            idx.by_key.push(&rec[1], i);
            for e in en_stems(&rec[1]) {
                idx.en.push(&e, i);
            }
            for ck in cn_keys(&rec[0]) {
                idx.cn.push(&ck, i);
            }
        }
        idx
    }

    #[test]
    fn pairing_needs_and_exemptions() {
        assert!(needs_pairing("审定公布名词库命中"));
        assert!(!needs_pairing("审定库无命中"));
        assert!(!needs_pairing("审定作“论证”"));
        assert!(!needs_pairing("海峡两岸对照库命中"));
        assert!(needs_std_pairing("GB 标准库有相关条目"));
        assert!(!needs_std_pairing("GB 标准库无收录"));
    }

    #[test]
    fn classify_pair_and_mismatch() {
        let idx = demo_index();
        assert_eq!(classify_row("argument", "论证", "", &idx), "pair");
        assert_eq!(classify_row("argument", "论据", "", &idx), "en-only");
        assert_eq!(classify_row("anti-essentialism", "反本质论", "", &idx), "tw-only");
        assert_eq!(classify_std_row("argument", "论证", "", &idx), "pair");
    }

    #[test]
    fn citation_lib_mismatch_reported() {
        let idx = demo_index();
        let bad = audit_citation_libs(&idx, "反本质论", "审定公布库作“反本质论”");
        assert!(bad.iter().any(|m| m.contains("索引内只见tw")));
    }

    // ---- 073-A3.1 第 25 批：对齐 test_term_pairing.py 35 例断言 ----

    fn mini_index(records: &[[&str; 5]]) -> Index {
        let mut idx = Index {
            records: records
                .iter()
                .map(|r| r.iter().map(|s| s.to_string()).collect())
                .collect(),
            ..Default::default()
        };
        let recs = idx.records.clone();
        for (i, rec) in recs.iter().enumerate() {
            for e in en_stems(&rec[1]) {
                idx.en.push(&e, i);
            }
            for ck in cn_keys(&rec[0]) {
                idx.cn.push(&ck, i);
            }
        }
        idx
    }

    #[test]
    fn strong_cases() {
        assert_eq!(strong("Bohr's principle"), "bohrprinciple");
        assert_eq!(strong("局域性"), "局域性");
        assert_eq!(strong("abc"), "abc");
    }

    #[test]
    fn en_stems_cases() {
        assert!(en_stems("analytic sets").contains("analyticset"));
        assert!(!en_stems("localization").is_disjoint(&en_stems("localisation")));
        assert!(!en_stems("causal relation; causation").is_disjoint(&en_stems("causation")));
    }

    #[test]
    fn cn_keys_cases() {
        let keys = cn_keys("优先[方]法");
        assert_eq!(keys.len(), 2);
        assert!(keys.contains("优先法") && keys.contains("优先方法"));
        assert!(cn_keys("初等等价[的]").contains("初等等价"));
        assert_eq!(cn_keys("范式（paradigm）"), HashSet::from(["范式".to_string()]));
    }

    #[test]
    fn zh_forms_quoted_and_shending() {
        let zh = "公民不服从（审定作“公民抗命”）";
        let forms = zh_forms(zh, "");
        assert!(forms.contains(&strong("公民抗命")));
        assert!(forms.contains(&strong("公民不服从")));
    }

    #[test]
    fn lib_of_physics_and_baike() {
        assert_eq!(lib_of("物理学名词"), Some(LIB_AUDIT));
        assert_eq!(lib_of("海峡两岸心理学名词"), Some(LIB_TW));
        assert_eq!(lib_of("国家标准文件"), Some(LIB_STD));
        assert_eq!(lib_of("大数据百科术语辞典"), Some(LIB_OTHER));
        assert_eq!(lib_of(""), None);
    }

    #[test]
    fn classify_row_cases() {
        let records = [
            ["停机问题", "halting problem", "自然辩证法名词", "03.662", "audit"],
            [
                "偶适概括",
                "accidental regularities; uniformities; generalizations",
                "自然辩证法名词",
                "03.210",
                "audit",
            ],
            ["个体主义者", "individualist", "海峡两岸心理学名词", "", "tw"],
            ["侏儒", "dwarf", "兽医学名词", "", "audit"],
        ];
        let idx = mini_index(&records);
        let (v, ev) = classify_row_hit("halting problem", "停机问题", "审定名词库", &idx);
        assert_eq!(v, "pair");
        assert_eq!(ev[0], "停机问题");
        let (v, _) = classify_row_hit("dwarf", "小矮人", "审定名词库", &idx);
        assert_eq!(v, "en-only");
        let (v, ev) = classify_row_hit("accidental generalization", "偶适概括", "审定名词库", &idx);
        assert_eq!(v, "cn-only");
        assert_eq!(ev[0], "偶适概括");
        let (v, ev) = classify_row_hit("individualist", "个体主义者", "审定名词库", &idx);
        assert_eq!(v, "tw-only");
        assert_eq!(ev[4], "tw");
        let (v, _) = classify_row_hit("knowing how", "知道如何", "审定名词库", &idx);
        assert_eq!(v, "none");
        let idx2 = mini_index(&[[
            "中文屋论证",
            "Chinese room argument",
            "自然辩证法名词",
            "03.581",
            "audit",
        ]]);
        let (v, _) = classify_row_hit(
            "Chinese Room / Chinese Room argument",
            "中文屋（亦作“中文屋论证”）",
            "审定名词库",
            &idx2,
        );
        assert_eq!(v, "pair");
    }

    #[test]
    fn needs_pairing_cases() {
        assert!(needs_pairing("审定名词库（termonline-all，凭证 2026-11-23）"));
        for text in [
            "审定库无对口条目（2026-11-26 界面精确匹配复核：未审定）",
            "学界通行汉译；审定库无查询件（目录现查）",
            "审定库无精确命中，2026-11-25",
            "审定作“局域性”（物理学名词；界面复核）；本行“定域性”为通行形",
            "学界通行译名；凭证 2026-11-07",
            "审定库无对口条目（2026-11-25 界面复核：未审定；原“审定库复核一致”表述作废）",
            "审定名词库“性别歧视”对应 gender discrimination（计划生育名词）",
            "审定作“潜变量”（社会学名词·数据分析，2025）",
            "审定库无 transcendence 对口（2026-11-26 配对复核）",
        ] {
            assert!(!needs_pairing(text), "{text}");
        }
        for text in [
            "审定名词库（termonline-all，凭证）；与本行义务论用法一致",
            "审定义务论；与本行差异在域",
            "审定库复核一致（termonline-all 浏览器通道凭证 2026-10-29）",
            "审定库命中；译法列作亦作“X”",
            "知网系 GB 标准库查证：首屏无该键配对条目（命中均为模糊邻居）；审定库复核一致（termonline-all 浏览器通道凭证 2026-10-29）",
        ] {
            assert!(needs_pairing(text), "{text}");
        }
    }

    #[test]
    fn claim_text_and_explicit_citation_cases() {
        assert_eq!(
            claim_text("建构主义（亦作“建构论”）", "学界通行；凭证 2026-11-07"),
            "学界通行；凭证 2026-11-07"
        );
        assert!(claim_text("建构主义（审定作“构造主义”）", "凭证 2026-11-07").contains("审定"));
        assert!(explicit_citation("审定作“诠释学”（hermeneutics，自然辩证法名词）"));
        assert!(!explicit_citation("审定名词库（termonline-all，凭证）；亦作“解释学”"));
    }

    #[test]
    fn citation_libs_cases() {
        let records = [
            ["畸形", "malformation", "海峡两岸解剖与组织胚胎学名词", "", "tw"],
            ["诠释学", "hermeneutics", "自然辩证法名词", "", "audit"],
            ["一阐提", "Icchantika", "中华思想文化术语传播工程", "", "other"],
        ];
        let idx = mini_index(&records);
        let claims = citation_claims("审定名词库（termonline-all·地理学）作“反本质论”");
        assert_eq!(claims[0].0, LIB_AUDIT);
        let claims = citation_claims("海峡两岸名词对照库·心理学作“亲和性”");
        assert_eq!(claims[0].0, LIB_TW);
        assert!(citation_claims("删亦作“纯音乐”（撞形处置）").is_empty());
        let bad = audit_citation_libs(
            &idx,
            "abnormality",
            "审定名词库（termonline-all·解剖与组织胚胎学，凭证）作“畸形”",
        );
        assert_eq!(bad.len(), 1, "{bad:?}");
        assert!(bad[0].contains("tw"), "{bad:?}");
        assert!(audit_citation_libs(&idx, "hermeneutics", "审定作“诠释学”（自然辩证法名词）").is_empty());
        let bad = audit_citation_libs(
            &idx,
            "icchantika",
            "审定名词库（termonline-all·中华思想文化术语传播工程）作“一阐提”",
        );
        assert!(bad.iter().any(|m| m.contains("既称审定")), "{bad:?}");
        let idx2 = mini_index(&[["平等", "Equality", "中华思想文化术语传播工程", "", "other"]]);
        let text = "审定库复核查无（缓存通道 2026-10-29）；2026-11-26 界面复核：审定公布库无，\
                    其他术语库“中华思想文化术语传播工程”作“平等”（Equality，历史）";
        assert!(
            audit_citation_libs(&idx2, "isonomia", text).is_empty(),
            "{:?}",
            audit_citation_libs(&idx2, "isonomia", text)
        );
        assert!(audit_citation_libs(&idx, "cardinal", "审定名词库（数学名词 01.0125，1993）作“基数”").is_empty());
    }

    #[test]
    fn multi_form_trans_cases() {
        let idx = mini_index(&[["构造主义", "constructivism", "自然辩证法名词", "03.272", "audit"]]);
        assert_eq!(
            classify_row("constructivism", "构造主义；建构主义", "审定名词库", &idx),
            "pair"
        );
        let idx = mini_index(&[["斯多葛学派", "Stoics", "自然辩证法名词", "02.142", "audit"]]);
        assert_eq!(
            classify_row("Stoic", "斯多葛／斯多葛学派（亦作“斯多亚”）", "审定名词库", &idx),
            "pair"
        );
    }
}
