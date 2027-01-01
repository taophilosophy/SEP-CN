//! `sep check academic`：学术规范门禁（064 T083；specs/003、rules/07）。
//!
//! 逐项移植 `tools/check_academic.py`：文档级（pubinfo／参考文献节／脚注配对／译注／
//! 学术工具）与任务级（version_pin／done 步证据／语体留痕）。逐文档并行，按收集序输出。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::json;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const STUB_BODY_LINES: usize = 10;
const PUBINFO_WINDOW: usize = 30;
const DONE_MIN_STEPS: usize = 6;
const STYLE_ATTEST_FROM: &str = "2026-11-10T15:00:00Z";
/// ADR-0139：自 2026-12-27 起，语体留痕须含结构化前缀“语体：”与不少于 10 字的结论；
/// 此前历史步骤沿用“含‘语体’二字”的旧口径，不追溯改写。
const STRUCTURED_STYLE_FROM: &str = "2026-12-27T00:00:00Z";

static WESTERN_PUB_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(University Press|Journal|Studies|Review|Quarterly|ed\.|trans\.|eds\.|Proceedings|Archiv|Annals|Institute|Society|Handbook|Companion|Yearbook|Imprint|monographs?|Dissertation|Brill|SUNY|Press)\b|doi:",
    )
    .unwrap()
});
static EN_TITLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:“[A-Z][^”]{10,}”|\*[A-Z][^*]{10,}\*)").unwrap());
static RE_PUBINFO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"首次发表于").unwrap());
static RE_ZH_DATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d{4})\s*年\s*(\d{1,2})\s*月\s*(\d{1,2})\s*日").unwrap());
static RE_EN_DATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Za-z]+)\s+(\d{1,2})\s*,\s*(\d{4})").unwrap());
static RE_FOOTREF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\^([^\]\s]+)\]").unwrap());
static RE_FOOTDEF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\^([^\]\s]+)\]:").unwrap());
static RE_HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{1,6})\s+(.*?)\s*#*\s*$").unwrap());
static CJK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u3400-\u9fff]").unwrap());
static KANA_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u3040-\u30ff]").unwrap());
static CLASSIC_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(Analects|Lun\s?yu|Mencius|Mengzi|Mozi|Zhuangzi|Laozi|Lao\s?Tzu|Daodejing|Tao\s?Te\s?Ching|Xunzi|Han\s?Feizi|Yijing|I\s?Ching|Huainanzi|Shiji|Liezi|Guanzi|Chunqiu|Gongsun\s?Long|Wang\s?Yangming|Zhu\s?Xi|Xiong\s?Shili|Feng\s?Youlan|Hu\s?Shih|Liang\s?Shuming|Zhang\s?Dongsun|Nishida|Dogen)\b",
    )
    .unwrap()
});
static SURNAME_RE: LazyLock<Regex> = LazyLock::new(|| {
    let surnames = "Cai|Cao|Chang|Chao|Chen|Cheng|Cheung|Chiang|Chong|Chu|Chuan|Chung|Dong|Feng|Gao|Gong|Guo|Han|Hong|Hsieh|Hsiao|Hsu|Hu|Hua|Huang|Hui|Hung|Ji|Jia|Jiang|Jin|Kong|Kung|Kwong|Lao|Lei|Li|Liang|Liao|Lin|Ling|Liu|Lo|Long|Lu|Luo|Mei|Meng|Mi|Miao|Mo|Mou|Ni|Nie|Niu|Ou|Pan|Pang|Peng|Pi|Qi|Qian|Qin|Qiu|Qu|Ren|Ruan|Shang|Shao|Shen|Sheng|Shi|Shou|Shu|Si|Song|Su|Sui|Sun|Tai|Tan|Tang|Tao|Teng|Tian|Ting|Tong|Tu|Wan|Wang|Wei|Wen|Wong|Wu|Xi|Xia|Xiang|Xiao|Xie|Xin|Xing|Xiong|Xu|Xue|Yan|Yang|Yao|Ye|Yi|Yin|Ying|Yong|You|Yu|Yuan|Yue|Yun|Zeng|Zha|Zhai|Zhang|Zhao|Zhen|Zheng|Zhong|Zhou|Zhu|Zhuang|Zou";
    Regex::new(&format!(r"\b(?:{surnames}),\s*[A-Z]\.")).unwrap()
});
static NOTES_REF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"notes\.html#([A-Za-z0-9_-]+)").unwrap());
static YEAR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b\d{4}[a-z]?\b").unwrap());
static ND_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"-nd(-\d+)?$").unwrap());
static OLD_YEAR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"1[0-9]\d\?").unwrap());

const EXCLUDE_DIRS: [&str; 22] = [
    ".git",
    ".github",
    ".specify",
    ".zcode",
    "node_modules",
    "en",
    "html",
    "pending",
    "public",
    "script",
    "tools",
    "rules",
    "specs",
    "tasks",
    "baseline",
    "state",
    "assets",
    "qian-yan",
    "fang-fa-lun",
    // 外部参考译文（ADR-0133 §2.3c）：原在 `baseline/xref/texts/` 下即被排除，迁到根级后沿用。
    "translations",
    // 非词条容器：Rust 工程与日志目录的说明文档不属词条，不得计入 entry 或触发词条级告警。
    "sep-core",
    "journal",
];
const EXCLUDE_DIRS_EXTRA: [&str; 1] = ["guan-yu"];
const EXCLUDE_FILES: [&str; 13] = [
    "README.md",
    "SUMMARY.md",
    "mu-lu-s.md",
    "shu-yu-biao.md",
    "ren-ming-biao.md",
    "PROGRESS.md",
    "AGENTS.md",
    "CODE_OF_CONDUCT.md",
    "CONTRIBUTING.md",
    "RELEASE-NOTES.md",
    "CHANGELOG.md",
    "GOVERNANCE.md",
    "DEPENDENCIES.md",
];
const EXCLUDE_FILES_EXTRA: [&str; 1] = ["开源翻译.md"];
const BIBLIO_HEADINGS: [&str; 8] = [
    "参考文献",
    "bibliography",
    "secondary literature",
    "延伸阅读",
    "文献目录",
    "references（引用注释）",
    "参考文献（引用注释）",
    "bibliography",
];
const MONTHS: [(&str, u32); 12] = [
    ("jan", 1),
    ("feb", 2),
    ("mar", 3),
    ("apr", 4),
    ("may", 5),
    ("jun", 6),
    ("jul", 7),
    ("aug", 8),
    ("sep", 9),
    ("oct", 10),
    ("nov", 11),
    ("dec", 12),
];

#[derive(Debug, Serialize, Default)]
struct Stats {
    entry: usize,
    stub: usize,
    nonentry: usize,
    inflight: usize,
}

#[derive(Debug, Serialize)]
struct Report {
    stats: Stats,
    tasks: Option<usize>,
    hard: Vec<String>,
    warnings: Vec<String>,
}

fn read_text(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    Some(String::from_utf8_lossy(bytes).to_string())
}

/// Python `str.splitlines()`。
fn splitlines(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut iter = text.char_indices().peekable();
    while let Some((i, c)) = iter.next() {
        let break_len = match c {
            '\n' => 1,
            '\r' => {
                if matches!(iter.peek(), Some((_, '\n'))) {
                    iter.next();
                    2
                } else {
                    1
                }
            }
            '\u{000b}' | '\u{000c}' | '\u{001c}' | '\u{001d}' | '\u{001e}' | '\u{0085}' | '\u{2028}' | '\u{2029}' => {
                c.len_utf8()
            }
            _ => 0,
        };
        if break_len > 0 {
            out.push(&text[start..i]);
            start = i + break_len;
        }
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

fn norm_rel(path: &Path, root: &Path) -> String {
    let base = fs::canonicalize(root).unwrap_or_else(|_| {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(root)
    });
    // WalkDir 以**相对 root** 遍历时返回的 path 已经相对当前目录且带 root 前缀
    // （如 cwd=sep-core、root=.. → `../sep-core/X.md`）；只有绝对路径或该相对
    // 路径不存在时才按 `root.join` 解析。旧实现无条件 join 会重复拼 root 得到
    // `../../sep-core/X.md`，canonicalize 失败后告警路径与 golden 录制不一致
    // （CI 在 sep-core 下以 `--root ..` 跑 `golden --all` 时 check_academic 两例红）。
    let candidate = if path.is_absolute() || path.exists() {
        path.to_path_buf()
    } else {
        root.join(path)
    };
    let abs = fs::canonicalize(&candidate).unwrap_or(candidate);
    let rel = abs.strip_prefix(&base).map(|p| p.to_path_buf()).unwrap_or(abs);
    rel.to_string_lossy().replace('\\', "/")
}

fn parse_en_date(text: &str) -> Option<(i32, u32, i32)> {
    let c = RE_EN_DATE.captures(text)?;
    let month = MONTHS
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(&c[1].chars().take(3).collect::<String>()))
        .map(|(_, v)| *v)?;
    Some((c[3].parse().ok()?, month, c[2].parse().ok()?))
}

fn fmt_zh(d: (i32, u32, i32)) -> String {
    format!("{} 年 {} 月 {} 日", d.0, d.1, d.2)
}

fn load_baseline(root: &Path) -> Result<(HashMap<String, serde_json::Value>, Vec<serde_json::Value>), String> {
    let path = root.join("baseline").join("entries.json");
    let text = read_text(&path).ok_or_else(|| format!("读 {} 失败（基线台账缺失或不可读）", path.display()))?;
    let data: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{} 非法 JSON: {e}", path.display()))?;
    let entries = data
        .get("entries")
        .and_then(|v| v.as_array())
        .ok_or_else(|| format!("{} 缺 entries 数组", path.display()))?;
    let records: Vec<serde_json::Value> = entries.iter().filter(|r| r.is_object()).cloned().collect();
    let mut by_zh = HashMap::new();
    for rec in &records {
        let zh = rec
            .get("zh_doc")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .replace('\\', "/")
            .trim()
            .to_lowercase();
        if !zh.is_empty() {
            by_zh.entry(zh).or_insert_with(|| rec.clone());
        }
    }
    Ok((by_zh, records))
}

fn resolve_record<'a>(
    rel: &str,
    by_zh: &'a HashMap<String, serde_json::Value>,
    records: &'a [serde_json::Value],
) -> Result<Option<&'a serde_json::Value>, String> {
    if let Some(rec) = by_zh.get(&rel.to_lowercase()) {
        return Ok(Some(rec));
    }
    let stem = Path::new(rel)
        .file_stem()
        .map(|x| x.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let wrap = format!("-{stem}-");
    let mut cands: Vec<&serde_json::Value> = records
        .iter()
        .filter(|r| {
            r.get("slug")
                .and_then(|v| v.as_str())
                .is_some_and(|s| wrap.contains(&format!("-{}-", s.to_lowercase())))
        })
        .collect();
    if cands.is_empty() {
        return Ok(None);
    }
    if cands.len() > 1 {
        let longest = cands
            .iter()
            .map(|r| r.get("slug").and_then(|v| v.as_str()).unwrap_or("").chars().count())
            .max()
            .unwrap_or(0);
        cands.retain(|r| r.get("slug").and_then(|v| v.as_str()).unwrap_or("").chars().count() == longest);
        if cands.len() > 1 {
            let pins: HashSet<String> = cands
                .iter()
                .map(|r| {
                    r.get("pubinfo")
                        .and_then(|p| p.get("first_published"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string()
                })
                .collect();
            if pins.len() > 1 {
                return Err(format!(
                    "[baseline-lookup-miss] {rel} slug 词元歧义（{}），pubinfo 无法核验",
                    cands
                        .iter()
                        .map(|r| r.get("slug").and_then(|v| v.as_str()).unwrap_or("").to_string())
                        .collect::<Vec<_>>()
                        .join("、")
                ));
            }
            cands.truncate(1);
        }
    }
    Ok(cands.first().copied())
}

fn load_task_states(root: &Path) -> HashMap<String, String> {
    let mut states = HashMap::new();
    let tasks = root.join("tasks");
    if !tasks.is_dir() {
        return states;
    }
    let mut dirs = vec![tasks];
    while let Some(dir) = dirs.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut files: Vec<PathBuf> = Vec::new();
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                // Python os.walk 可能任意序；状态映射与序无关。
                dirs.push(p);
            } else {
                files.push(p);
            }
        }
        files.sort();
        for fp in files {
            if fp.extension().is_none_or(|x| x != "json") {
                continue;
            }
            let Some(text) = read_text(&fp) else { continue };
            let Ok(rec) = serde_json::from_str::<serde_json::Value>(&text) else {
                continue;
            };
            let zh = crate::task::zh_doc(&rec)
                .unwrap_or_default()
                .replace('\\', "/")
                .trim()
                .to_lowercase();
            let state = rec
                .get("state")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .trim()
                .to_string();
            if !zh.is_empty() && !state.is_empty() {
                states.entry(zh).or_insert(state);
            }
        }
    }
    states
}

fn headings(ne: &[(usize, String)]) -> Vec<(usize, usize, String)> {
    ne.iter()
        .filter_map(|(lineno, line)| {
            RE_HEADING
                .captures(line.trim())
                .map(|c| (*lineno, c[1].len(), c[2].to_string()))
        })
        .collect()
}

fn find_biblio_span(heads: &[(usize, usize, String)]) -> Option<(usize, Option<usize>)> {
    for (pos, (lineno, level, text)) in heads.iter().enumerate() {
        if BIBLIO_HEADINGS.contains(&text.to_lowercase().as_str()) {
            for (next_lineno, next_level, _) in heads.iter().skip(pos + 1) {
                if next_level <= level {
                    return Some((*lineno, Some(*next_lineno)));
                }
            }
            return Some((*lineno, None));
        }
    }
    None
}

fn probe_text(text: &str) -> (bool, bool, bool, usize) {
    let cjk = CJK_RE.is_match(text);
    let kana = KANA_RE.is_match(text);
    let classic = CLASSIC_RE.is_match(text);
    let authorpos = SURNAME_RE.find_iter(text).count();
    (cjk, kana, classic, authorpos)
}

fn check_doc(
    rel: &str,
    ne: &[(usize, String)],
    warns: &mut Vec<String>,
    is_supp: bool,
    defer_tail: bool,
) -> (Option<usize>, Option<String>) {
    let heads = headings(ne);
    let biblio = find_biblio_span(&heads);
    if let Some((start, stop)) = biblio {
        if !defer_tail {
            let in_sec: Vec<&String> = ne
                .iter()
                .filter(|(ln, _)| *ln >= start && stop.is_none_or(|s| *ln < s))
                .map(|(_, line)| line)
                .collect();
            let note_lines: Vec<&&String> = in_sec
                .iter()
                .filter(|line| line.contains("照录") || line.contains("已转为脚注引用"))
                .collect();
            if note_lines.is_empty() {
                warns.push(format!("[biblio-note-missing] {rel}:{start} “参考文献”节缺“照录”说明"));
            } else if !note_lines.iter().any(|line| line.contains("中国文献"))
                && !note_lines.iter().any(|line| line.contains("已转为脚注引用"))
            {
                warns.push(format!(
                    "[biblio-note-outdated] {rel}:{start} 节首说明为 ADR-0011 前旧措辞，应含“中国文献译为中文”"
                ));
            }
            let mut zh_rows = 0usize;
            for line in &in_sec {
                let (cjk, kana, classic, authorpos) = probe_text(line);
                if cjk || kana {
                    continue;
                }
                if classic || authorpos >= 2 {
                    if WESTERN_PUB_RE.is_match(line) || EN_TITLE_RE.is_match(line) {
                        continue;
                    }
                    zh_rows += 1;
                }
            }
            if zh_rows > 0 {
                warns.push(format!(
                "[biblio-chinese-untranslated] {rel}:{start} 文献节约 {zh_rows} 行疑似中国文献仍全罗马化，按 ADR-0011 还原中文"
            ));
            }
        }
    } else if !is_supp && !defer_tail {
        warns.push(format!("[biblio-missing] {rel} 非存根词条无“参考文献”节"));
    }

    let mut fence = false;
    for (lineno, line) in ne {
        let s = line.trim();
        if s.starts_with("```") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let mut start_at = 0usize;
        while let Some(i) = line[start_at..].find("（译注：").map(|x| x + start_at) {
            if !line[i..].contains('）') {
                warns.push(format!("[trans-note] {rel}:{lineno} 译注未闭合"));
            }
            if biblio.is_some_and(|(b0, b1)| b0 <= *lineno && b1.is_none_or(|s| *lineno < s)) {
                warns.push(format!("[trans-note] {rel}:{lineno} 译注出现在参考文献节"));
            }
            start_at = i + '（'.len_utf8();
        }
    }

    let has_scholar = heads.iter().any(|(_, _, t)| {
        t.to_lowercase() == "学术工具" || t.to_lowercase() == "scholarly tools" || t.contains("如何引用")
    }) || ne.iter().any(|(_, line)| line.contains("如何引用本词条"));
    if !has_scholar && !is_supp && !defer_tail {
        warns.push(format!(
            "[scholar-tools-missing] {rel} 非存根词条无“学术工具/如何引用本词条”"
        ));
    }

    let pubinfo = ne
        .iter()
        .take(PUBINFO_WINDOW)
        .find(|(_, t)| RE_PUBINFO.is_match(t))
        .cloned();
    pubinfo.map(|(ln, t)| (Some(ln), Some(t))).unwrap_or((None, None))
}

fn check_pubinfo(
    rel: &str,
    pubinfo: (Option<usize>, Option<String>),
    rec: Option<&serde_json::Value>,
    hard: &mut Vec<String>,
) {
    let Some(pubv) = rec.and_then(|r| r.get("pubinfo")) else {
        return;
    };
    if !pubv.is_object() || pubv.as_object().is_none_or(|o| o.is_empty()) {
        return;
    }
    let first = pubv.get("first_published").and_then(|v| v.as_str()).unwrap_or("");
    let rev = pubv.get("substantive_revision").and_then(|v| v.as_str()).unwrap_or("");
    let b_first = parse_en_date(first);
    let b_rev = parse_en_date(rev);
    if b_first.is_none() {
        hard.push(format!(
            "[baseline-lookup-miss] {rel} baseline pubinfo 无法解析，pubinfo 无法核验"
        ));
        return;
    }
    let (lineno, line) = pubinfo;
    let Some(lineno) = lineno else {
        hard.push(format!(
            "[pubinfo-missing] {rel}:1 缺“首次发表于”版本事实行（baseline 首发: {first}）"
        ));
        return;
    };
    let line = line.unwrap_or_default();
    let dates: Vec<(i32, u32, i32)> = RE_ZH_DATE
        .captures_iter(&line)
        .filter_map(|c| Some((c[1].parse().ok()?, c[2].parse().ok()?, c[3].parse().ok()?)))
        .collect();
    if dates.is_empty() {
        hard.push(format!(
            "[pubinfo-mismatch] {rel}:{lineno} 版本事实行无中文日期（baseline 首发: {first}）"
        ));
        return;
    }
    let d_first = dates[0];
    if Some(d_first) != b_first {
        hard.push(format!(
            "[pubinfo-mismatch] {rel} 首发日期 文内 {} ≠ baseline {}",
            fmt_zh(d_first),
            fmt_zh(b_first.unwrap())
        ));
        return;
    }
    let d_rev = dates.get(1).copied();
    if b_rev.is_none() != d_rev.is_none() || (b_rev.is_some() && d_rev.is_some() && b_rev != d_rev) {
        hard.push(format!(
            "[pubinfo-mismatch] {rel} 修订日期 文内 {} ≠ baseline {}",
            d_rev.map(fmt_zh).unwrap_or_else(|| "（无）".to_string()),
            b_rev.map(fmt_zh).unwrap_or_else(|| "（无）".to_string())
        ));
    }
}

fn check_footnotes(
    ne: &[(usize, String)],
    rel: &str,
    hard: &mut Vec<String>,
    cross_refs: &HashSet<String>,
    biblio_span: Option<(usize, Option<usize>)>,
    defer_tail: bool,
    warns: &mut Vec<String>,
    cross_unverifiable: bool,
) {
    let mut refs: BTreeMap<String, usize> = BTreeMap::new();
    let mut defs: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut fence = false;
    for (lineno, line) in ne {
        let s = line.trim();
        if s.starts_with("```") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        if let Some(c) = RE_FOOTDEF.captures(s) {
            defs.entry(c[1].to_string()).or_insert_with(|| (*lineno, s.to_string()));
            continue;
        }
        if s.contains("已转为脚注引用") || s.contains("引用组后附") {
            continue;
        }
        for c in RE_FOOTREF.captures_iter(line) {
            let m = c.get(0).unwrap();
            if line[m.end()..].starts_with(':') {
                continue;
            }
            refs.entry(c[1].to_string()).or_insert(*lineno);
        }
    }
    for (key, lineno) in &refs {
        if !defs.contains_key(key) && !defer_tail {
            hard.push(format!("[orphan-ref] {rel}:{lineno} 脚注引注 [^{key}] 无文末定义"));
        }
    }
    for (key, (lineno, dline)) in &defs {
        if refs.contains_key(key) || defer_tail {
            continue;
        }
        if cross_refs.contains(key) {
            continue;
        }
        if cross_unverifiable && key.starts_with("note-") {
            warns.push(format!(
                "[orphan-def-unverified] {rel}:{lineno} 脚注定义 [^{key}] 正文未引用，en/ 原始包缺位无法核对补充材料跨文件引用（本地跑 check_all 复核）"
            ));
            continue;
        }
        if let Some((b0, b1)) = biblio_span
            && *lineno >= b0
            && b1.is_none_or(|s| *lineno < s)
        {
            continue;
        }
        if YEAR_RE.is_match(dline) || ND_RE.is_match(key) || OLD_YEAR_RE.is_match(dline) {
            continue;
        }
        hard.push(format!("[orphan-def] {rel}:{lineno} 文末定义 [^{key}]: 无正文引用"));
    }
}

fn step_matches(value: &str, expected: &[&str], aliases: &HashMap<String, String>) -> bool {
    let canonical = aliases.get(value).map(String::as_str).unwrap_or(value);
    expected.contains(&canonical)
}

fn load_naming(root: &Path) -> HashMap<String, String> {
    let path = root.join("rules").join("naming.json");
    let Some(text) = read_text(&path) else {
        return HashMap::new();
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
        return HashMap::new();
    };
    let mut aliases = HashMap::new();
    if let Some(nodes) = v.get("nodes").and_then(|x| x.as_array()) {
        for node in nodes {
            let Some(id) = node.get("identifier").and_then(|x| x.as_str()) else {
                continue;
            };
            aliases.insert(id.to_string(), id.to_string());
            if let Some(name) = node.get("name").and_then(|x| x.as_str()) {
                aliases.insert(name.to_string(), id.to_string());
            }
            for a in node.get("aliases").and_then(|x| x.as_array()).into_iter().flatten() {
                if let Some(a) = a.as_str() {
                    aliases.insert(a.to_string(), id.to_string());
                }
            }
        }
    }
    aliases
}

fn check_tasks(
    root: &Path,
    hard: &mut Vec<String>,
    records: &[serde_json::Value],
    aliases: &HashMap<String, String>,
) -> usize {
    let tasks_dir = root.join("tasks");
    if !tasks_dir.is_dir() {
        hard.push(format!(
            "[task-dir-missing] 任务目录不存在：{}",
            tasks_dir.to_string_lossy()
        ));
        return 0;
    }
    let mut n = 0usize;
    let mut files = Vec::new();
    collect_json(&tasks_dir, &mut files);
    for fp in files {
        let Some(text) = read_text(&fp) else {
            hard.push(format!("[task-parse-failed] {}（不可读）", norm_rel(&fp, root)));
            continue;
        };
        let rec: serde_json::Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(err) => {
                hard.push(format!("[task-parse-failed] {}（{}）", norm_rel(&fp, root), err));
                continue;
            }
        };
        if !rec.is_object() || rec.get("slug").is_none() || rec.get("state").is_none() {
            continue;
        }
        n += 1;
        let rel = norm_rel(&fp, root);
        let kind = rec.get("kind").and_then(|v| v.as_str()).unwrap_or_default();
        if kind == "glossary-maintenance" {
            continue;
        }
        if crate::task::zh_doc(&rec).is_none() {
            if kind != "daily-check" {
                hard.push(format!(
                    "[zh-docs-missing] {rel} 任务缺 zh_docs（拒绝跳过 I1/I2 与版本钉；非文档 kind 须显式登记）"
                ));
            }
            continue;
        }
        let mut missing: Vec<&str> = Vec::new();
        for k in ["pubinfo_date", "archive_edition", "sha256"] {
            let val = rec
                .get("version_pin")
                .and_then(|v| v.get(k))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if val.trim().is_empty() {
                missing.push(k);
            }
        }
        if missing.contains(&"archive_edition") {
            let slug = rec.get("slug").and_then(|v| v.as_str()).unwrap_or("");
            let recs: Vec<&serde_json::Value> = records
                .iter()
                .filter(|e| e.get("slug").and_then(|v| v.as_str()) == Some(slug))
                .collect();
            if !recs.is_empty()
                && !(recs[0]
                    .get("archive_edition")
                    .and_then(|v| v.as_str())
                    .is_some_and(|s| !s.is_empty())
                    || recs[0]
                        .get("archinfo")
                        .and_then(|a| a.get("latest_edition"))
                        .and_then(|v| v.as_str())
                        .is_some_and(|s| !s.is_empty()))
            {
                missing.retain(|k| *k != "archive_edition");
            }
        }
        if !missing.is_empty() {
            hard.push(format!("[task-pin-missing] {rel} version_pin 缺 {}", missing.join("/")));
        }
        if rec.get("state").and_then(|v| v.as_str()) == Some("done") {
            let steps = rec.get("steps").and_then(|v| v.as_array()).cloned().unwrap_or_default();
            if steps.len() < DONE_MIN_STEPS {
                hard.push(format!(
                    "[task-evidence-missing] {rel} done 任务仅 {} 步（应 ≥{DONE_MIN_STEPS}）",
                    steps.len()
                ));
            }
            for st in &steps {
                if st
                    .get("evidence")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .is_empty()
                {
                    hard.push(format!(
                        "[task-evidence-missing] {rel} 步骤 {} 缺 evidence",
                        st.get("step")
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "?".to_string())
                            .trim_matches('"')
                    ));
                }
            }
            let done_at = steps
                .iter()
                .rev()
                .find(|st| st.get("step").and_then(|v| v.as_str()) == Some("done"))
                .and_then(|st| st.get("at").and_then(|v| v.as_str()))
                .unwrap_or("");
            if done_at >= STYLE_ATTEST_FROM {
                for st in &steps {
                    let step = st.get("step").and_then(|v| v.as_str()).unwrap_or("");
                    let evidence = st.get("evidence").and_then(|v| v.as_str()).unwrap_or("");
                    let matched = step_matches(step, &["tr-04", "sg-01"], aliases);
                    if !matched {
                        continue;
                    }
                    let at = st.get("at").and_then(|v| v.as_str()).unwrap_or("");
                    if at < STYLE_ATTEST_FROM {
                        continue;
                    }
                    let ok = if at >= STRUCTURED_STYLE_FROM {
                        evidence
                            .split_once("语体：")
                            .map(|(_, rest)| rest.trim().chars().count() >= 10)
                            .unwrap_or(false)
                    } else {
                        evidence.contains("语体")
                    };
                    if ok {
                        continue;
                    }
                    hard.push(format!(
                        "[task-style-attest] {rel} 步骤 {step} 缺结构化语体核验结论（evidence 须含“语体：”＋不少于 10 字结论，rules/02／ADR-0139）"
                    ));
                }
            }
        }
    }
    n
}

fn collect_json(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut dirs = Vec::new();
    let mut files = Vec::new();
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            dirs.push(p);
        } else if p.extension().is_some_and(|x| x == "json") {
            files.push(p);
        }
    }
    files.sort();
    out.extend(files);
    for d in dirs {
        collect_json(&d, out);
    }
}

fn collect_docs(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut docs = Vec::new();
    fn walk(root: &Path, dir: &Path, docs: &mut Vec<PathBuf>) -> Result<(), String> {
        let rel_dir = dir.strip_prefix(root).unwrap_or(Path::new(""));
        let rel_str = rel_dir.to_string_lossy().replace('\\', "/");
        let parts: Vec<&str> = if rel_str.is_empty() || rel_str == "." {
            Vec::new()
        } else {
            rel_str.split('/').collect()
        };
        if !parts.is_empty()
            && (EXCLUDE_DIRS.contains(&parts[0])
                || EXCLUDE_DIRS_EXTRA.contains(&parts[0])
                || rel_str.starts_with('.')
                || parts.contains(&"target"))
        {
            return Ok(());
        }
        if parts.len() > 1
            && parts[0] == "zh"
            && (EXCLUDE_DIRS.contains(&parts[1]) || EXCLUDE_DIRS_EXTRA.contains(&parts[1]))
        {
            return Ok(());
        }
        let entries = fs::read_dir(dir).map_err(|e| format!("读取目录失败 {}：{e}", dir.display()))?;
        let mut dirs = Vec::new();
        let mut files = Vec::new();
        for e in entries {
            let e = e.map_err(|e| format!("读取目录项失败 {}：{e}", dir.display()))?;
            let p = e.path();
            let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
            if p.is_dir() {
                if !name.starts_with('_') {
                    dirs.push(p);
                }
            } else if name.ends_with(".md")
                && !EXCLUDE_FILES.contains(&name.as_str())
                && !EXCLUDE_FILES_EXTRA.contains(&name.as_str())
                && !name.starts_with('_')
            {
                files.push(p);
            }
        }
        files.sort();
        docs.extend(files);
        for d in dirs {
            walk(root, &d, docs)?;
        }
        Ok(())
    }
    walk(root, root, &mut docs)?;
    let mut out: Vec<String> = docs.iter().map(|p| p.to_string_lossy().replace('\\', "/")).collect();
    out.sort();
    Ok(out.into_iter().map(PathBuf::from).collect())
}

fn check_one_doc(
    fp: &Path,
    root: &Path,
    by_zh: &HashMap<String, serde_json::Value>,
    records: &[serde_json::Value],
    hard: &mut Vec<String>,
    warns: &mut Vec<String>,
    stats: &mut Stats,
    task_states: &HashMap<String, String>,
) {
    let rel = norm_rel(fp, root);
    let Some(text) = read_text(fp) else {
        hard.push(format!("[read-failed] {rel}"));
        return;
    };
    let lines = splitlines(&text);
    let ne: Vec<(usize, String)> = lines
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.trim().is_empty())
        .map(|(i, t)| (i + 1, (*t).to_string()))
        .collect();
    if ne.is_empty() || !ne[0].1.starts_with("# ") {
        stats.nonentry += 1;
        return;
    }
    if ne.len() <= STUB_BODY_LINES {
        stats.stub += 1;
        return;
    }
    stats.entry += 1;
    let state = task_states.get(&rel.to_lowercase()).cloned();
    let in_flight = state.is_some_and(|s| s != "done");
    if in_flight {
        stats.inflight += 1;
    }
    let stem = Path::new(&rel)
        .file_stem()
        .map(|x| x.to_string_lossy().to_string())
        .unwrap_or_default();
    let is_supp = stem.contains('.') && !rel.starts_with("en/") && !rel.starts_with("html/");
    let pubinfo = check_doc(&rel, &ne, warns, is_supp, in_flight);
    if is_supp {
        // 尾节与版本钉由主词条承载
    } else {
        match resolve_record(&rel, by_zh, records) {
            Ok(Some(rec)) => check_pubinfo(&rel, pubinfo, Some(rec), hard),
            Ok(None) => hard.push(format!(
                "[baseline-lookup-miss] {rel} 未能在 baseline 定位，pubinfo 无法核验"
            )),
            Err(e) => hard.push(e),
        }
    }
    let mut cross_refs = HashSet::new();
    let mut en_available = false;
    let slug = Path::new(&rel)
        .file_stem()
        .map(|x| x.to_string_lossy().to_string())
        .unwrap_or_default();
    let en_dir = root.join("html").join(&slug);
    if !slug.is_empty() && en_dir.is_dir() {
        en_available = true;
        if let Ok(entries) = fs::read_dir(&en_dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.extension().is_none_or(|x| x != "html") {
                    continue;
                }
                if let Some(t) = read_text(&p) {
                    for c in NOTES_REF_RE.captures_iter(&t) {
                        cross_refs.insert(c[1].to_string());
                    }
                }
            }
        }
    }
    let heads2 = headings(&ne);
    let biblio_span = find_biblio_span(&heads2);
    check_footnotes(
        &ne,
        &rel,
        hard,
        &cross_refs,
        biblio_span,
        in_flight,
        warns,
        !en_available,
    );
}

pub fn run(root: &Path, docs: Option<&[String]>, strict: bool) -> Envelope {
    let (by_zh, records) = match load_baseline(root) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.academic", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_DATA", err)]);
        }
    };
    let task_states = load_task_states(root);
    let mut stats = Stats::default();
    let mut hard = Vec::new();
    let mut warns = Vec::new();
    let tasks_count;
    if let Some(docs) = docs {
        let mut paths = Vec::new();
        for p in docs {
            let path = Path::new(p);
            let fp = if path.is_absolute() {
                path.to_path_buf()
            } else {
                root.join(path)
            };
            if !fp.is_file() {
                return Envelope::new("check.academic", crate::EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_INPUT", format!("用法错误：文档不存在 {p}"))]);
            }
            paths.push(fp);
        }
        let results: Vec<(Vec<String>, Vec<String>, Stats)> = paths
            .par_iter()
            .map(|fp| {
                let mut h = Vec::new();
                let mut w = Vec::new();
                let mut s = Stats::default();
                check_one_doc(fp, root, &by_zh, &records, &mut h, &mut w, &mut s, &task_states);
                (h, w, s)
            })
            .collect();
        for (h, w, s) in results {
            hard.extend(h);
            warns.extend(w);
            stats.entry += s.entry;
            stats.stub += s.stub;
            stats.nonentry += s.nonentry;
            stats.inflight += s.inflight;
        }
        tasks_count = None;
    } else {
        let files = match collect_docs(root) {
            Ok(f) => f,
            Err(err) => {
                return Envelope::new("check.academic", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_DATA", err)]);
            }
        };
        let results: Vec<(Vec<String>, Vec<String>, Stats)> = files
            .par_iter()
            .map(|fp| {
                let mut h = Vec::new();
                let mut w = Vec::new();
                let mut s = Stats::default();
                check_one_doc(fp, root, &by_zh, &records, &mut h, &mut w, &mut s, &task_states);
                (h, w, s)
            })
            .collect();
        for (h, w, s) in results {
            hard.extend(h);
            warns.extend(w);
            stats.entry += s.entry;
            stats.stub += s.stub;
            stats.nonentry += s.nonentry;
            stats.inflight += s.inflight;
        }
        tasks_count = Some(check_tasks(root, &mut hard, &records, &load_naming(root)));
    }
    if strict && !warns.is_empty() {
        hard.append(&mut warns);
    }
    let exit = if hard.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    let report = Report {
        stats,
        tasks: tasks_count,
        hard: hard.clone(),
        warnings: warns,
    };
    let mut envelope =
        Envelope::new("check.academic", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_ACADEMIC",
            format!("{} 处学术规范硬错误", hard.len()),
        )]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    // 073-A3.1：复用 `tools/tests/fixtures/check_academic`（随 Python 测试退役前同源）。

    fn copy_dir(src: &Path, dst: &Path) {
        fs::create_dir_all(dst).unwrap();
        for entry in fs::read_dir(src).unwrap().flatten() {
            let p = entry.path();
            let target = dst.join(entry.file_name());
            if p.is_dir() {
                copy_dir(&p, &target);
            } else {
                fs::copy(&p, &target).unwrap();
            }
        }
    }

    fn fixture(tag: &str) -> PathBuf {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap_or(Path::new("."));
        let src = repo.join("tools/tests/fixtures/check_academic");
        let root = std::env::temp_dir().join(format!("sep-academic-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        copy_dir(&src, &root);
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::copy(root.join("baseline.json"), root.join("baseline/entries.json")).unwrap();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap_or(Path::new("."));
        fs::create_dir_all(root.join("rules")).unwrap();
        fs::copy(repo.join("rules/naming.json"), root.join("rules/naming.json")).unwrap();
        root
    }

    fn strings(env: &Envelope, key: &str) -> Vec<String> {
        env.data[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect()
    }

    #[test]
    fn fixture_hard_errors_match_python() {
        let root = fixture("hard");
        let env = run(&root, None, false);
        assert_eq!(env.exit_code, crate::EXIT_VIOLATION, "{:?}", env.errors);
        let hard = strings(&env, "hard");
        let joined = hard.join("\n");
        for needle in [
            "pubinfo-missing",
            "argument/beta-li-si.md",
            "pubinfo-mismatch",
            "argument/epsilon-wang-wu.md",
            "orphan-ref",
            "orphan-def",
            "task-pin-missing",
            "task-evidence-missing",
        ] {
            assert!(joined.contains(needle), "缺 {needle}：{joined}");
        }
        assert!(!joined.contains("alpha-zhang-san.md"), "{joined}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn structural_warnings_not_hard() {
        let root = fixture("warn");
        let env = run(&root, None, false);
        let hard = strings(&env, "hard").join("\n");
        let warns = strings(&env, "warnings").join("\n");
        for needle in ["biblio-missing", "scholar-tools-missing"] {
            assert!(warns.contains(needle), "缺告警 {needle}：{warns}");
            assert!(!hard.contains(needle), "告警被误升硬：{needle}");
        }
        // baseline 未命中属数据完整性失败：无论是否 --strict 都必须硬阻断。
        assert!(hard.contains("baseline-lookup-miss"), "baseline 未命中须硬错误：{hard}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_tasks_dir_and_corrupt_task_json_are_hard() {
        let root = fixture("task-integrity");
        fs::remove_dir_all(root.join("tasks")).unwrap();
        fs::create_dir_all(root.join("tasks/t")).unwrap();
        fs::write(root.join("tasks/t/broken.json"), "{not json").unwrap();
        let env = run(&root, None, false);
        let hard = strings(&env, "hard").join("\n");
        assert!(hard.contains("task-parse-failed"), "{hard}");
        assert_eq!(env.exit_code, crate::EXIT_VIOLATION);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_tasks_dir_is_hard() {
        let root = fixture("no-tasks");
        fs::remove_dir_all(root.join("tasks")).unwrap();
        let env = run(&root, None, false);
        let hard = strings(&env, "hard").join("\n");
        assert!(hard.contains("task-dir-missing"), "{hard}");
        assert_eq!(env.exit_code, crate::EXIT_VIOLATION);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn strict_promotes_warnings() {
        let root = fixture("strict");
        let env = run(&root, None, true);
        let hard = strings(&env, "hard").join("\n");
        assert!(hard.contains("biblio-missing"), "{hard}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn translations_dir_stays_outside_walk_scope() {
        // 2026-12-26 `translations/` 迁移后回归：外译本原在 `baseline/xref/texts/` 下不可见，
        // 迁到根级后被遍历，257 件计入 nonentry，黄金 check_academic 红。
        let root = fixture("translations");
        let docs_before = collect_docs(&root).unwrap();
        let nonentry_before = run(&root, None, false).data["stats"]["nonentry"].clone();
        let ext = root.join("translations/pt");
        fs::create_dir_all(&ext).unwrap();
        fs::write(ext.join("x--1.md"), "外部参考译文\n").unwrap();
        assert_eq!(
            collect_docs(&root).unwrap(),
            docs_before,
            "translations/ 不得进入遍历面"
        );
        assert_eq!(run(&root, None, false).data["stats"]["nonentry"], nonentry_before);
        // 对照：未登记的根级目录仍被遍历，排除表不是无差别放宽。
        let other = root.join("unregistered-dir");
        fs::create_dir_all(&other).unwrap();
        fs::write(other.join("y.md"), "# 标题\n\n正文\n").unwrap();
        assert_eq!(collect_docs(&root).unwrap().len(), docs_before.len() + 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn sep_core_and_journal_containers_stay_outside_walk_scope() {
        // A-15 回归：`sep-core/SUPPLY-CHAIN.md`、`journal/README.md` 等非词条容器文档
        // 曾进入遍历面，被当 entry 统计并产词条级告警，`--strict` 因此变红。
        let root = fixture("containers");
        let docs_before = collect_docs(&root).unwrap();
        let stats_before = run(&root, None, false).data["stats"].clone();
        let body = "# 非词条说明\n\n".to_string() + &"正文行。\n".repeat(12);
        for (dir, name) in [
            ("sep-core", "SUPPLY-CHAIN.md"),
            ("journal", "README.md"),
            (".workbuddy/memory", "MEMORY.md"),
        ] {
            let d = root.join(dir);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join(name), &body).unwrap();
        }
        assert_eq!(collect_docs(&root).unwrap(), docs_before, "非词条容器不得进入遍历面");
        assert_eq!(run(&root, None, false).data["stats"], stats_before);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn norm_rel_handles_relative_root_walk_paths() {
        // cargo test 的 cwd 是 sep-core，等价于 CI 的 `working-directory: sep-core`
        // + `--root ..`：WalkDir 返回 `../sep-core/<file>`，不得再拼一次 `..`。
        let got = norm_rel(Path::new("../sep-core/SUPPLY-CHAIN.md"), Path::new(".."));
        assert_eq!(got, "sep-core/SUPPLY-CHAIN.md");
        // 绝对 root 与 `.` 的常规形态保持原行为。
        assert_eq!(norm_rel(Path::new("src/lib.rs"), Path::new(".")), "src/lib.rs");
    }

    #[test]
    fn pubinfo_entries_and_dates() {
        let root = fixture("pubinfo");
        let env = run(&root, None, false);
        let hard = strings(&env, "hard").join("\n");
        assert!(hard.contains("[pubinfo-missing] argument/beta-li-si.md"), "{hard}");
        assert!(
            hard.contains("[pubinfo-mismatch] argument/epsilon-wang-wu.md"),
            "{hard}"
        );
        assert!(hard.contains("2002 年 4 月 10 日"), "{hard}");
        assert!(hard.contains("2003 年 4 月 10 日"), "{hard}");
        assert_eq!(hard.lines().filter(|l| l.contains("[pubinfo-missing]")).count(), 1);
        assert_eq!(hard.lines().filter(|l| l.contains("[pubinfo-mismatch]")).count(), 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn footnote_orphans_and_unverified_note_defs() {
        let root = fixture("footnote");
        let env = run(&root, None, false);
        let hard = strings(&env, "hard").join("\n");
        let warns = strings(&env, "warnings").join("\n");
        assert!(hard.contains("[orphan-ref] argument/delta-doc.md"), "{hard}");
        assert!(hard.contains("[orphan-def] argument/delta-doc.md"), "{hard}");
        assert!(hard.contains("[^k2]"), "{hard}");
        assert!(hard.contains("[^k3]"), "{hard}");
        assert!(
            warns.contains("[orphan-def-unverified] argument/eta-notes.md"),
            "{warns}"
        );
        assert!(warns.contains("[^note-7]"), "{warns}");
        assert!(!hard.contains("[orphan-def] argument/eta-notes.md"), "{hard}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn task_missing_zh_docs_is_hard_error() {
        let root = fixture("task-no-zh");
        fs::write(
            root.join("tasks/t/missing.json"),
            r#"{"slug":"missing","kind":"retranslate","state":"drafted","steps":[]}"#,
        )
        .unwrap();
        let env = run(&root, None, false);
        let hard = strings(&env, "hard").join("\n");
        assert!(hard.contains("[zh-docs-missing] tasks/t/missing.json"), "{hard}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn task_pin_and_evidence_reported() {
        let root = fixture("task");
        let env = run(&root, None, false);
        let hard = strings(&env, "hard").join("\n");
        assert!(hard.contains("[task-pin-missing]"), "{hard}");
        assert!(hard.contains("archive_edition"), "{hard}");
        assert!(hard.contains("[task-evidence-missing]"), "{hard}");
        assert!(hard.contains("步骤 s2"), "{hard}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn stub_inflight_and_scaffold_skips() {
        let root = fixture("stats");
        let env = run(&root, None, false);
        assert_eq!(env.data["stats"]["stub"], 1);
        assert_eq!(env.data["stats"]["inflight"], 3);
        let joined = format!(
            "{}\n{}",
            strings(&env, "hard").join("\n"),
            strings(&env, "warnings").join("\n")
        );
        for needle in [
            "[biblio-missing] argument/theta-inflight.md",
            "[orphan-ref] argument/theta-inflight.md",
            "[scholar-tools-missing] argument/theta-inflight.md",
            "_batch_prompts",
            "_workspace_note",
            "routine-drift",
        ] {
            assert!(!joined.contains(needle), "不应出现 {needle}：{joined}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn done_entry_tail_still_enforced() {
        let root = fixture("done");
        let env = run(&root, None, false);
        let hard = strings(&env, "hard").join("\n");
        let warns = strings(&env, "warnings").join("\n");
        assert!(
            format!("{hard}\n{warns}").contains("[biblio-missing] argument/zeta-done.md"),
            "{hard}\n{warns}"
        );
        assert!(hard.contains("[orphan-ref] argument/zeta-done.md"), "{hard}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn docs_mode_clean_and_missing_file() {
        let root = fixture("docs");
        let clean = root.join("argument/alpha-zhang-san.md");
        let env = run(&root, Some(&[clean.to_string_lossy().to_string()]), false);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert!(strings(&env, "hard").is_empty());
        let env = run(&root, Some(&["argument/no-such.md".into()]), false);
        assert_eq!(env.exit_code, 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_or_corrupt_baseline_is_data_error_even_non_strict() {
        let root = fixture("baseline-missing");
        fs::remove_file(root.join("baseline/entries.json")).unwrap();
        let env = run(&root, None, false);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_DATA"), "{:?}", env.errors);
        let _ = fs::remove_dir_all(&root);

        let root = fixture("baseline-corrupt");
        fs::write(root.join("baseline/entries.json"), "{not json").unwrap();
        let env = run(&root, None, false);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_DATA"), "{:?}", env.errors);
        let _ = fs::remove_dir_all(&root);

        let root = fixture("baseline-no-entries");
        fs::write(root.join("baseline/entries.json"), "{\"items\":[]}").unwrap();
        let env = run(&root, Some(&["argument/alpha-zhang-san.md".into()]), false);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{:?}", env.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn style_attest_cutoff_and_exemptions() {
        let root = fixture("attest");
        let env = run(&root, None, false);
        let hard = strings(&env, "hard").join("\n");
        let lines: Vec<&str> = hard
            .lines()
            .filter(|l| l.contains("task-style-attest") && l.contains("attest-cutoff"))
            .collect();
        assert_eq!(lines.len(), 1, "{hard}");
        assert!(lines[0].contains("步骤 r1"), "{hard}");
        assert!(!hard.contains("attest-cutoff.json 步骤 s2"), "{hard}");
        assert!(!hard.contains("[task-style-attest] tasks/t/attest-ok.json"), "{hard}");
        assert!(
            !hard.contains("[task-style-attest] tasks/t/attest-pre-done.json"),
            "{hard}"
        );
        let _ = fs::remove_dir_all(&root);
    }
}
