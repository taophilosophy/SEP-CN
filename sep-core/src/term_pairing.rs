//! 审定引用配对索引构建（自 `tools/term_pairing.py` 的 build／save 面迁移，T068／ADR-0088）。
//!
//! 扫 termonline 缓存 JSON，抽取 `[cn, en, std, code, lib]` 记录并按
//! `by_key`／`en`／`cn` 三映射建索引，gzip 落盘；供 `check terms` 的配对判据消费。
//! 判据正文见 ADR-0088；本模块先迁索引侧（2026-12-04），分类判定随后接线。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use flate2::Compression;
use flate2::write::GzEncoder;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::io::Write;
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
}
