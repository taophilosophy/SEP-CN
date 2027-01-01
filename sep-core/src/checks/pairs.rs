use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

/// 全部固定模式预编译（T065 基准：逐行 `Regex::new` 曾致 pairs 比 Python 慢 7 倍）。
static RE_H2: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^##\s+(.+)$").unwrap());
static RE_HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^(#{2,4})\s+(.+)$").unwrap());
static RE_NUM_TOP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d+)\.").unwrap());
static RE_NUM_DOTTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d+\.\d+)\s").unwrap());
static RE_NUM_TOP_SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d+)\.\s+\S").unwrap());
static RE_NOTE_SEC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^##\s*译者注释\s*$").unwrap());
static RE_ANY_HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^#{1,6}\s").unwrap());
static RE_FENCE_OR_CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"```[\s\S]*?```|`[^`]*`").unwrap());
static RE_FOOTNOTE_LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\^[^\]]+\]:").unwrap());
static RE_WS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static RE_H1_AUTHOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[（(].*[)）]\s*$").unwrap());
static RE_ERRATA_CARRIER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[（(]译注[：:]").unwrap());
static RE_MATH_INLINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\$.+?\$\$|\$[^$\n]+\$").unwrap());
static RE_CODE_ONLY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").unwrap());
static RE_CJK_BRACKETS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u4e00-\u9fff（）〔〕【】《》]").unwrap());
static RE_PUBINFO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^>?\s*\*[^*]+\*\s*$").unwrap());
static RE_CJK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u4e00-\u9fff]").unwrap());
static RE_LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[([^\]]+)\]\(([^)]+)\)").unwrap());
static RE_BIB_DEF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\[\^([^\]\n]+)\]:\s*(.+)$").unwrap());
static RE_AY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"（([A-Z][A-Za-zāáǎàéěèīíǐìóǒòūúǔùü\u{2019}\-]{1,20})\s+(\d{4})[a-z]?(?:,\s*\d{1,4})?）").unwrap()
});
static RE_DASH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[—–]{2,}").unwrap());
static RE_EN_BIB: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<h2[^>]*>\s*(?:Bibliography|References[^<]*)</h2>([\s\S]*?)(?:<h2|$)").unwrap());
static RE_ZH_H23: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^#{2,3}\s+(.+)$").unwrap());
static RE_EN_H23: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<h[23][\s>]").unwrap());
static RE_ZH_BIB: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\[\^[^\]\n]+\]:").unwrap());
static RE_EN_LI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<li").unwrap());
static RE_MATH_BLOCK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\$[^$]+\$\$|\$[^$\n]+\$").unwrap());
static RE_MATH_CMD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\$\\(?:alpha|beta|gamma|delta|epsilon|varepsilon|zeta|eta|theta|iota|kappa|lambda|mu|nu|xi|pi|rho|sigma|tau|upsilon|phi|varphi|chi|psi|omega|varpi|varrho|varsigma|vartheta|Gamma|Delta|Theta|Lambda|Xi|Pi|Sigma|Upsilon|Phi|Psi|Omega)\$",
    )
    .unwrap()
});
static RE_BIB_HEAD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^#{1,6}\s*(?:参考文献|Bibliography|References（引用注释）)\s*$").unwrap());
static CIRCLED_MAP: LazyLock<HashMap<char, usize>> = LazyLock::new(|| {
    let mut out = HashMap::new();
    for (lo, hi) in [(0x2460u32, 0x2473u32), (0x3251, 0x325F), (0x32B1, 0x32BF)] {
        for cp in lo..=hi {
            if let Some(c) = char::from_u32(cp) {
                out.insert(c, out.len() + 1);
            }
        }
    }
    out
});

const ZTAIL: [&str; 4] = ["参考文献", "学术工具", "其他网络资源", "相关词条"];
const ZNOTES: &str = "脚注";
const ZNOTE_SEC: &str = "译者注释";
const HARD_RULES: [&str; 6] = [
    "tail-order",
    "heading-number",
    "h1-form",
    "errata-apply",
    "pubinfo-form",
    "note-anchor",
];
/// 体例门禁须硬拦的状态：从 rv-01（术语与勘误锁定，体例轴起点）起的全部 review／signoff 态与 done。
const GATE_STATES: [&str; 13] = [
    "rv-01_checked",
    "rv-02_checked",
    "rv-03_checked",
    "rv-04_checked",
    "rv-05_checked",
    "rv-06_checked",
    "rv-07_checked",
    "rv-08_checked",
    "rv-09_checked",
    "sg-01_checked",
    "sg-02_checked",
    "sg-03_checked",
    "done",
];
/// 明确处于体例检查之前的在途状态：仅这些可降为告警。
/// 其它未登记状态、`pending`／`cleared` 及任务 JSON 缺失／损坏一律 fail-closed 计硬拦。
const PRE_GATE_STATES: [&str; 4] = ["ex-04_checked", "tr-02_checked", "tr-03_checked", "tr-04_checked"];
const ANCHOR_OK_PREV: [char; 11] = ['。', '！', '？', '；', '：', '…', '”', '』', '〉', '》', '）'];

#[derive(Debug, Serialize, Clone)]
struct Issue {
    path: String,
    line: usize,
    rule: &'static str,
    detail: String,
}

#[derive(Debug, Serialize)]
struct Report {
    files: usize,
    issues: Vec<Issue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    gate: Option<Gate>,
}

#[derive(Debug, Serialize)]
struct Gate {
    hard_in_scope: usize,
    out_of_scope_warn: usize,
    unverifiable_task: usize,
    scope_states: Vec<&'static str>,
    pre_gate_states: Vec<&'static str>,
}

fn read_text(path: &Path) -> std::io::Result<String> {
    let bytes = fs::read(path)?;
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    Ok(String::from_utf8_lossy(bytes).to_string())
}

fn circled_index(c: char) -> Option<usize> {
    CIRCLED_MAP.get(&c).copied()
}

fn is_circled(c: char) -> bool {
    CIRCLED_MAP.contains_key(&c)
}

const ERRATA_HEADER: [&str; 7] = ["slug", "位置", "上游原文", "缺陷定性", "参考读法", "中文承载", "凭证"];

fn is_errata_header(cells: &[&str]) -> bool {
    cells.len() == ERRATA_HEADER.len() && cells.iter().zip(ERRATA_HEADER).all(|(a, b)| *a == b)
}

fn is_table_separator(cells: &[&str]) -> bool {
    !cells.is_empty()
        && cells
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' '))
}

fn errata(root: &Path) -> Result<HashMap<String, Vec<(String, String)>>, String> {
    let path = root.join("baseline").join("en-errata").join("en-errata.md");
    let text = read_text(&path).map_err(|e| format!("勘误表不可读 {}：{e}", path.display()))?;
    let mut out: HashMap<String, Vec<(String, String)>> = HashMap::new();
    let mut found_table = false;
    let mut in_table = false;
    let mut saw_separator = false;
    for (idx, raw) in text.lines().enumerate() {
        let lineno = idx + 1;
        let line = raw.trim();
        if in_table {
            if !line.starts_with('|') {
                if !saw_separator {
                    return Err(format!("勘误表第 {lineno} 行：表头后缺分隔行"));
                }
                in_table = false;
                continue;
            }
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            if !saw_separator {
                if !is_table_separator(&cells) || cells.len() != ERRATA_HEADER.len() {
                    return Err(format!("勘误表第 {lineno} 行：表头分隔行格式不符"));
                }
                saw_separator = true;
                continue;
            }
            if cells.len() != ERRATA_HEADER.len() {
                return Err(format!(
                    "勘误表第 {lineno} 行列数 {} 与表头 {} 列不符",
                    cells.len(),
                    ERRATA_HEADER.len()
                ));
            }
            if cells[0] == "slug" || cells[0].is_empty() || cells[0].chars().all(|c| c == '-' || c == ' ') {
                continue;
            }
            out.entry(cells[0].to_string())
                .or_default()
                .push((cells[2].to_string(), cells[5].to_string()));
        } else if line.starts_with('|') {
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            if is_errata_header(&cells) {
                in_table = true;
                saw_separator = false;
                found_table = true;
            } else if cells.len() == ERRATA_HEADER.len() && cells[0] == "slug" {
                return Err(format!(
                    "勘误表第 {lineno} 行：表头列名与期望不符（应 {}）",
                    ERRATA_HEADER.join("｜")
                ));
            }
        }
    }
    if in_table && !saw_separator {
        return Err("勘误表表头后缺分隔行".into());
    }
    if !found_table {
        return Err(format!("勘误表缺失：未找到表头（{}）", ERRATA_HEADER.join("｜")));
    }
    if out.is_empty() {
        return Err("勘误表无数据行：入表格式表读不出任何条目".into());
    }
    Ok(out)
}

fn h2_titles(text: &str) -> Vec<String> {
    RE_H2.captures_iter(text).map(|c| c[1].trim().to_string()).collect()
}

fn headings_in(text: &str) -> Vec<(usize, String)> {
    RE_HEADING
        .captures_iter(text)
        .map(|c| (c[1].len(), c[2].trim().to_string()))
        .collect()
}

fn check_tail_order(path: &str, text: &str, issues: &mut Vec<Issue>) {
    let h2 = h2_titles(text);
    if h2.is_empty() {
        return;
    }
    let present: Vec<&String> = h2.iter().filter(|t| ZTAIL.contains(&t.as_str())).collect();
    let missing: Vec<&str> = ZTAIL.iter().copied().filter(|t| !h2.iter().any(|x| x == t)).collect();
    if !missing.is_empty() {
        issues.push(Issue {
            path: path.into(),
            line: 0,
            rule: "tail-order",
            detail: format!("尾节缺失：{}", missing.join("、")),
        });
        return;
    }
    let idx: Vec<usize> = present
        .iter()
        .map(|t| ZTAIL.iter().position(|x| x == &t.as_str()).unwrap())
        .collect();
    if idx != {
        let mut sorted = idx.clone();
        sorted.sort();
        sorted
    } {
        issues.push(Issue {
            path: path.into(),
            line: 0,
            rule: "tail-order",
            detail: format!(
                "尾节顺序非正典（应 {}）：{}",
                ZTAIL.join(" > "),
                present.iter().map(|x| x.as_str()).collect::<Vec<_>>().join(" > ")
            ),
        });
    }
    if let Some(ni) = h2.iter().position(|t| t == ZNOTES) {
        let last_tail = h2.iter().rposition(|t| ZTAIL.contains(&t.as_str())).unwrap_or(0);
        if ni < last_tail {
            issues.push(Issue {
                path: path.into(),
                line: 0,
                rule: "tail-order",
                detail: "「脚注」不在末位（应置于「相关词条」之后，ADR-0063）".into(),
            });
        }
    }
    if let Some(ni) = h2.iter().position(|t| t == ZNOTE_SEC) {
        let mut anchor = h2.iter().rposition(|t| ZTAIL.contains(&t.as_str())).unwrap_or(0);
        if let Some(fi) = h2.iter().position(|t| t == ZNOTES) {
            anchor = anchor.max(fi);
        }
        if ni < anchor {
            issues.push(Issue {
                path: path.into(),
                line: 0,
                rule: "tail-order",
                detail: "「译者注释」不在末位（应置于「脚注」之后，ADR-0065）".into(),
            });
        } else if h2.last() != Some(&ZNOTE_SEC.to_string()) {
            let rest: Vec<String> = h2[ni + 1..].iter().take(3).cloned().collect();
            issues.push(Issue {
                path: path.into(),
                line: 0,
                rule: "tail-order",
                detail: format!("「译者注释」之后仍有其他二级标题：{}", rest.join("、")),
            });
        }
    }
}

fn check_heading_number(path: &str, text: &str, yw_text: Option<&str>, issues: &mut Vec<Issue>) {
    let yw = yw_text.map(headings_in).unwrap_or_default();
    let mut yw_h2 = Vec::new();
    for (lvl, title) in &yw {
        if let Some(c) = RE_NUM_TOP.captures(title)
            && *lvl == 2
        {
            yw_h2.push(c[1].parse::<usize>().unwrap_or(0));
        }
    }
    let mut h2_num = Vec::new();
    for c in RE_HEADING.captures_iter(text) {
        let level = c[1].len();
        let title = c[2].trim().to_string();
        if ZTAIL.contains(&title.as_str()) || title == ZNOTES || title == ZNOTE_SEC {
            continue;
        }
        if !title.chars().next().is_some_and(|x| x.is_ascii_digit()) {
            continue;
        }
        if level == 2 {
            if let Some(m) = RE_NUM_TOP_SPACE.captures(&title) {
                h2_num.push(m[1].parse::<usize>().unwrap_or(0));
            } else if let Some(m2) = RE_NUM_DOTTED.captures(&title) {
                if yw.iter().any(|(lvl, t)| *lvl == 2 && t.starts_with(&m2[1])) {
                    continue;
                }
                issues.push(Issue {
                    path: path.into(),
                    line: 0,
                    rule: "heading-number",
                    detail: format!(
                        "二级标题须点号式 `N. 标题`：{}",
                        title.chars().take(36).collect::<String>()
                    ),
                });
            } else {
                // 裸数字（`## 1 一`）与无法解析的编号：与 Python `test_bare_number_rejected` 同判。
                issues.push(Issue {
                    path: path.into(),
                    line: 0,
                    rule: "heading-number",
                    detail: format!(
                        "二级标题须点号式 `N. 标题`：{}",
                        title.chars().take(36).collect::<String>()
                    ),
                });
            }
        }
    }
    for pair in h2_num.windows(2) {
        let (prev, cur) = (pair[0], pair[1]);
        if cur != prev + 1 {
            if yw_h2.windows(2).any(|x| x[0] == prev && x[1] == cur) {
                continue;
            }
            issues.push(Issue {
                path: path.into(),
                line: 0,
                rule: "heading-number",
                detail: format!("小节编号跳号：{prev} → {cur}"),
            });
        }
    }
}

fn split_note_section(text: &str) -> (String, Vec<String>) {
    let Some(m) = RE_NOTE_SEC.find(text) else {
        return (text.to_string(), Vec::new());
    };
    let body = text[..m.start()].to_string();
    let rest = &text[m.end()..];
    let nxt = RE_ANY_HEADING.find(rest);
    let notes = nxt.map(|x| &rest[..x.start()]).unwrap_or(rest);
    (body, notes.lines().map(|x| x.to_string()).collect())
}

fn strip_anchors_zone(text: &str) -> String {
    RE_FENCE_OR_CODE.replace_all(text, "").to_string()
}

fn check_note_anchor(path: &str, text: &str, issues: &mut Vec<Issue>) {
    let (body, notes) = split_note_section(text);
    let has_sec = RE_NOTE_SEC.is_match(text) || text.contains(&format!("## {ZNOTE_SEC}"));
    let mut sec_nums = Vec::new();
    for ln in &notes {
        if let Some(c) = ln.trim_start().chars().next().filter(|c| is_circled(*c)) {
            sec_nums.push(circled_index(c).unwrap());
        }
    }
    if !has_sec {
        for c in strip_anchors_zone(&body).chars().filter(|c| is_circled(*c)) {
            issues.push(Issue {
                path: path.into(),
                line: 0,
                rule: "note-anchor",
                detail: format!("正文有锚点 {c} 但无「译者注释」节（ADR-0065）"),
            });
        }
        return;
    }
    if notes.is_empty() || sec_nums.is_empty() {
        issues.push(Issue {
            path: path.into(),
            line: 0,
            rule: "note-anchor",
            detail: "「译者注释」节为空（节非强制，存在即须有条目）".into(),
        });
        return;
    }
    for pair in sec_nums.windows(2) {
        if pair[1] != pair[0] + 1 {
            issues.push(Issue {
                path: path.into(),
                line: 0,
                rule: "note-anchor",
                detail: format!("节内条目编号不连续：{} → {}", pair[0], pair[1]),
            });
        }
    }
    let mut body_nums = Vec::new();
    for ln in strip_anchors_zone(&body).split('\n') {
        let t = ln.trim();
        if t.is_empty() || t.starts_with('>') || t.starts_with('|') || RE_FOOTNOTE_LINE.is_match(t) {
            continue;
        }
        for (idx, c) in t.char_indices() {
            if let Some(num) = circled_index(c) {
                body_nums.push(num);
                let prev = t[..idx].trim_end().chars().last();
                if let Some(p) = prev
                    && !ANCHOR_OK_PREV.contains(&p)
                {
                    issues.push(Issue {
                        path: path.into(),
                        line: 0,
                        rule: "note-anchor",
                        detail: format!(
                            "锚点 {c} 未紧贴句末标点（前一字符 `{p}`）：{}",
                            t.chars().take(36).collect::<String>()
                        ),
                    });
                }
            }
        }
    }
    for pair in body_nums.windows(2) {
        if pair[1] != pair[0] + 1 {
            issues.push(Issue {
                path: path.into(),
                line: 0,
                rule: "note-anchor",
                detail: format!("正文锚点编号不连续：{} → {}", pair[0], pair[1]),
            });
        }
    }
    if body_nums != sec_nums {
        issues.push(Issue {
            path: path.into(),
            line: 0,
            rule: "note-anchor",
            detail: format!(
                "正文锚点与节内条目不对称：正文 {:?} vs 节内 {:?}",
                &body_nums[..body_nums.len().min(8)],
                &sec_nums[..sec_nums.len().min(8)]
            ),
        });
    }
}

fn mask_notes(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = chars.clone();
    let mut i = 0;
    while i + 1 < chars.len() {
        if (chars[i] == '（' || chars[i] == '(') && chars[i + 1] == '译' && i + 2 < chars.len() && chars[i + 2] == '注'
        {
            let mut depth = 0i32;
            let mut j = i;
            while j < chars.len() {
                if chars[j] == '（' || chars[j] == '(' {
                    depth += 1;
                } else if chars[j] == '）' || chars[j] == ')' {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                j += 1;
            }
            for ch in out.iter_mut().take(j.min(chars.len() - 1) + 1).skip(i) {
                if *ch != '\n' {
                    *ch = ' ';
                }
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out.into_iter().collect()
}

fn norm_title(s: &str) -> String {
    let s = s
        .replace(['’', '‘'], "'")
        .replace(['“', '”'], "\"")
        .replace(['*', '`'], "");
    RE_WS.replace_all(&s, " ").trim().to_string()
}

fn check_h1_form(path: &str, text: &str, issues: &mut Vec<Issue>, yw_text: Option<&str>) {
    let first = text.split('\n').next().unwrap_or("");
    if !first.starts_with("# ") {
        return;
    }
    let h1 = first[2..].trim().to_string();
    if !RE_H1_AUTHOR.is_match(&h1) {
        issues.push(Issue {
            path: path.into(),
            line: 1,
            rule: "h1-form",
            detail: format!(
                "H1 缺作者括号（应 `# 中文题 英文题 (作者)`）：{}",
                h1.chars().take(40).collect::<String>()
            ),
        });
    }
    if let Some(yw) = yw_text {
        let yw_h1 = yw
            .split('\n')
            .find(|l| l.starts_with("# "))
            .map(|l| l[2..].trim().to_string())
            .unwrap_or_default();
        if !yw_h1.is_empty() && !norm_title(&h1).contains(&norm_title(&yw_h1)) {
            issues.push(Issue {
                path: path.into(),
                line: 1,
                rule: "h1-form",
                detail: format!("H1 缺原文英文题 `{}`", yw_h1.chars().take(40).collect::<String>()),
            });
        }
    }
}

fn check_errata(
    path: &str,
    slug: &str,
    text: &str,
    rows: &HashMap<String, Vec<(String, String)>>,
    issues: &mut Vec<Issue>,
) {
    let Some(list) = rows.get(slug) else { return };
    let (body, notes) = split_note_section(text);
    let mut lines = Vec::new();
    let mut in_bib = false;
    for line in body.split('\n') {
        if line.starts_with('#') {
            in_bib = line.trim() == "## 参考文献" || line.trim() == "## 参考文献 ";
            continue;
        }
        if in_bib || line.trim_start().starts_with('>') {
            continue;
        }
        lines.push(line);
    }
    let prose_raw = lines.join("\n");
    let prose = mask_notes(&prose_raw);
    let has_carrier = (!notes.is_empty()
        && notes
            .iter()
            .any(|ln| ln.trim_start().chars().next().is_some_and(is_circled)))
        || RE_ERRATA_CARRIER.is_match(&prose_raw);
    for (src, carrier) in list {
        if !carrier.contains("译注") || carrier.contains("无需译注") {
            continue;
        }
        let src = src.trim_matches('`');
        if src.chars().count() >= 6 && prose.contains(src) {
            issues.push(Issue {
                path: path.into(),
                line: 0,
                rule: "errata-apply",
                detail: format!(
                    "正文仍含上游错字形 `{}`（ADR-0062 决策 4：译文不复制错字）",
                    src.chars().take(40).collect::<String>()
                ),
            });
        }
        if !has_carrier {
            issues.push(Issue {
                path: path.into(),
                line: 0,
                rule: "errata-apply",
                detail: format!(
                    "勘误表命中但无译注承载（句内或「译者注释」节，上游 `{}`）",
                    src.chars().take(40).collect::<String>()
                ),
            });
        }
    }
}

fn mask_math_code(line: &str) -> String {
    let t = RE_MATH_INLINE.replace_all(line, "\u{0}");
    RE_CODE_ONLY.replace_all(&t, "\u{0}").to_string()
}

fn check_brackets(path: &str, lineno: usize, line: &str, issues: &mut Vec<Issue>) {
    let t = mask_math_code(line);
    if !RE_CJK_BRACKETS.is_match(&t) {
        return;
    }
    for (lo, hi) in [('（', '）'), ('《', '》'), ('〔', '〕'), ('【', '】')] {
        let mut depth = 0i32;
        let chars: Vec<char> = t.chars().collect();
        for (i, ch) in chars.iter().enumerate() {
            if *ch == lo {
                depth += 1;
            } else if *ch == hi {
                if depth == 0 {
                    let prev = if i > 0 { Some(chars[i - 1]) } else { None };
                    if prev.is_some_and(|p| p.is_ascii_digit() || "一二三四五六七八九十".contains(p)) {
                        continue;
                    }
                    issues.push(Issue {
                        path: path.into(),
                        line: lineno,
                        rule: "bracket-pair",
                        detail: format!("{lo}{hi} 右先于左：{}", t.trim().chars().take(44).collect::<String>()),
                    });
                    continue;
                }
                depth -= 1;
            }
        }
        if depth != 0 {
            issues.push(Issue {
                path: path.into(),
                line: lineno,
                rule: "bracket-pair",
                detail: format!(
                    "{lo}{hi} 不配对（深度 {depth}）：{}",
                    t.trim().chars().take(44).collect::<String>()
                ),
            });
        }
    }
}

fn check_pubinfo(path: &str, lineno: usize, line: &str, issues: &mut Vec<Issue>) {
    let s = line.trim();
    if (s.contains("首次发表于") || s.contains("First published")) && !RE_PUBINFO.is_match(s) {
        issues.push(Issue {
            path: path.into(),
            line: lineno,
            rule: "pubinfo-form",
            detail: format!(
                "出版信息行非斜体正典形（应 `*…*` 或 `> *…*`）：{}",
                s.chars().take(44).collect::<String>()
            ),
        });
    }
}

fn check_ellipsis(path: &str, lineno: usize, line: &str, issues: &mut Vec<Issue>) {
    let t = mask_math_code(line);
    if !RE_CJK.is_match(&t) {
        return;
    }
    let chars: Vec<char> = t.chars().collect();
    for i in 0..chars.len().saturating_sub(2) {
        if chars[i] == '.' && chars[i + 1] == '.' && chars[i + 2] == '.' {
            let prev_dot = i > 0 && chars[i - 1] == '.';
            let next_dot = i + 3 < chars.len() && chars[i + 3] == '.';
            if !prev_dot && !next_dot {
                issues.push(Issue {
                    path: path.into(),
                    line: lineno,
                    rule: "ellipsis-form",
                    detail: format!(
                        "中文语境三点省略号（应六连点 ……）：{}",
                        t.trim().chars().take(44).collect::<String>()
                    ),
                });
                break;
            }
        }
    }
}

fn check_links(root: &Path, path: &str, lineno: usize, line: &str, issues: &mut Vec<Issue>) {
    let t = mask_math_code(line);
    let base_dir = root.join(Path::new(path).parent().unwrap_or(Path::new("")));
    for c in RE_LINK.captures_iter(&t) {
        let target = c[2].trim();
        if target.starts_with("http://")
            || target.starts_with("https://")
            || target.starts_with('#')
            || target.starts_with("mailto:")
        {
            continue;
        }
        let cand1 = base_dir.join(target);
        let cand2 = base_dir.parent().unwrap_or(Path::new("")).join(target);
        if cand1.exists() || cand2.exists() {
            continue;
        }
        issues.push(Issue {
            path: path.into(),
            line: lineno,
            rule: "dangling-link",
            detail: format!(
                "相对链接目标缺失 [{}]({})",
                c[1].chars().take(20).collect::<String>(),
                target.chars().take(40).collect::<String>()
            ),
        });
    }
}

fn extract_bib_defs(text: &str) -> (Vec<(String, String)>, Vec<String>) {
    let mut ordered = Vec::new();
    let mut dups = Vec::new();
    for c in RE_BIB_DEF.captures_iter(text) {
        let k = c[1].to_string();
        if ordered.iter().any(|(kk, _): &(String, String)| kk == &k) {
            dups.push(k.clone());
        }
        ordered.push((k, c[2].to_string()));
    }
    (ordered, dups)
}

/// en 书目里 surname 后 0–120 字符内出现 year（等价原动态正则，免逐引注编译）。
fn bib_mentions(en_bib: &str, surname: &str, year: &str) -> bool {
    let mut from = 0;
    while let Some(pos) = en_bib[from..].find(surname) {
        let start = from + pos + surname.len();
        let window: String = en_bib[start..].chars().take(120 + year.chars().count()).collect();
        if window.contains(year) {
            return true;
        }
        from = start;
        if from >= en_bib.len() {
            break;
        }
    }
    false
}

fn check_authoryear(
    path: &str,
    lineno: usize,
    line: &str,
    issues: &mut Vec<Issue>,
    defs: &[(String, String)],
    en_bib: Option<&str>,
) {
    let t = mask_math_code(line);
    for c in RE_AY.captures_iter(&t) {
        let surname = &c[1];
        let year = &c[2];
        let mut prev = false;
        let mut hit = false;
        for (_, v) in defs {
            let dash = RE_DASH.is_match(v.trim());
            let cur = v.contains(surname);
            if (cur || (dash && prev)) && v.contains(year) {
                hit = true;
                break;
            }
            prev = cur || (dash && prev);
        }
        if hit {
            continue;
        }
        if let Some(en_bib) = en_bib
            && !en_bib.is_empty()
            && bib_mentions(en_bib, surname, year)
        {
            issues.push(Issue {
                path: path.into(),
                line: lineno,
                rule: "cite-authoryear",
                detail: format!(
                    "文内引注（{surname} {year}）在 en 书目有对应条目而 zh 书目缺失：{}",
                    t.trim().chars().take(40).collect::<String>()
                ),
            });
        }
    }
}

fn check_counts(path: &str, zh_text: &str, en_text: Option<&str>, yw_text: Option<&str>, issues: &mut Vec<Issue>) {
    let zh_h = RE_ZH_H23
        .captures_iter(zh_text)
        .filter(|c| c[1].trim() != ZNOTE_SEC)
        .count();
    if let Some(en) = en_text {
        let en_h = RE_EN_H23.find_iter(en).count();
        if (zh_h as i64 - en_h as i64).abs() > 2 {
            issues.push(Issue {
                path: path.into(),
                line: 0,
                rule: "count-vs-source",
                detail: format!("节标题数 zh {zh_h} vs en {en_h}（容差 2）"),
            });
        }
        let zh_bib = RE_ZH_BIB.find_iter(zh_text).count();
        if let Some(c) = RE_EN_BIB.captures(en) {
            let en_bib = RE_EN_LI.find_iter(&c[1]).count();
            if en_bib > 0 && (en_bib as i64 - zh_bib as i64).abs() > 2 {
                issues.push(Issue {
                    path: path.into(),
                    line: 0,
                    rule: "count-vs-source",
                    detail: format!("书目条数 zh {zh_bib} vs en {en_bib}（容差 2）"),
                });
            }
        }
    }
    if let Some(yw) = yw_text {
        let clean = |s: &str| RE_FENCE_OR_CODE.replace_all(s, "").to_string();
        let strip = |s: &str| RE_MATH_BLOCK.find_iter(s).count() - RE_MATH_CMD.find_iter(s).count();
        let a = strip(&clean(zh_text));
        let b = strip(&clean(yw));
        if a.max(b) > 20 && (a as i64 - b as i64).abs() > (a.max(b) / 10).max(3) as i64 {
            issues.push(Issue {
                path: path.into(),
                line: 0,
                rule: "count-vs-source",
                detail: format!("公式数 zh {a} vs yuanwen {b}（偏差超 10%）"),
            });
        }
    }
}

fn state_aliases(root: &Path) -> Result<HashMap<String, String>, String> {
    let path = root.join("rules").join("naming.json");
    let reg = fs::read_to_string(&path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    let reg: Value = serde_json::from_str(&reg).map_err(|e| format!("解析 {} 失败：{e}", path.display()))?;
    let map = reg
        .get("state_aliases")
        .and_then(|x| x.as_object())
        .ok_or_else(|| format!("{} 缺 state_aliases 对象", path.display()))?;
    let mut out = HashMap::new();
    for (k, v) in map {
        let s = v
            .as_str()
            .ok_or_else(|| format!("{} state_aliases.{k} 须为字符串", path.display()))?;
        out.insert(k.clone(), s.to_string());
    }
    Ok(out)
}

fn task_state(root: &Path, path: &str, aliases: &HashMap<String, String>) -> Result<String, String> {
    let rel = Path::new(path)
        .strip_prefix("zh")
        .map_err(|_| format!("路径不在 zh/ 下：{path}"))?;
    let mut cand = root.join("tasks");
    cand.push(rel);
    cand.set_extension("json");
    let text = fs::read_to_string(&cand).map_err(|e| format!("任务 JSON 不可读 {}：{e}", cand.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("任务 JSON 非法 {}：{e}", cand.display()))?;
    let state = v
        .get("state")
        .and_then(|x| x.as_str())
        .ok_or_else(|| format!("任务 JSON 缺 state：{}", cand.display()))?;
    Ok(aliases.get(state).cloned().unwrap_or_else(|| state.to_string()))
}

fn check_file(
    root: &Path,
    path: &str,
    errata_map: &HashMap<String, Vec<(String, String)>>,
) -> Result<Vec<Issue>, String> {
    let mut issues = Vec::new();
    let full = root.join(path);
    let text = read_text(&full).map_err(|e| format!("{}: {e}", full.display()))?;
    let slug = Path::new(path)
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let (defs, dups) = extract_bib_defs(&text);
    let letter = Path::new(path)
        .parent()
        .and_then(|x| x.file_name())
        .map(|x| x.to_string_lossy().to_string())
        .unwrap_or_default();
    let en_p = root.join("html").join(&slug).join("index.html");
    let en_text = if en_p.exists() {
        Some(read_text(&en_p).map_err(|e| format!("{}: {e}", en_p.display()))?)
    } else {
        None
    };
    let yw_p = root.join("en").join(&letter).join(format!("{slug}.md"));
    let yw_text = if yw_p.exists() {
        Some(read_text(&yw_p).map_err(|e| format!("{}: {e}", yw_p.display()))?)
    } else {
        None
    };
    let en_bib = en_text
        .as_deref()
        .and_then(|en| RE_EN_BIB.captures(en))
        .map(|c| c[1].to_string());
    for k in dups.iter().collect::<HashSet<_>>() {
        issues.push(Issue {
            path: path.into(),
            line: 0,
            rule: "bib-duplicate",
            detail: format!(
                "书目键重复定义 [^{k}]（{} 次）",
                dups.iter().filter(|x| *x == k).count() + 1
            ),
        });
    }
    let bib_head = &*RE_BIB_HEAD;
    let mut in_fence = false;
    let mut in_biblio = false;
    let mut seen_heading = false;
    for (lineno, line) in text.split('\n').enumerate() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if line.starts_with('#') {
            seen_heading = true;
            in_biblio = bib_head.is_match(line);
            continue;
        }
        if line.starts_with('|') {
            continue;
        }
        check_brackets(path, lineno + 1, line, &mut issues);
        if !seen_heading {
            check_pubinfo(path, lineno + 1, line, &mut issues);
        }
        check_ellipsis(path, lineno + 1, line, &mut issues);
        check_links(root, path, lineno + 1, line, &mut issues);
        if !in_biblio {
            check_authoryear(path, lineno + 1, line, &mut issues, &defs, en_bib.as_deref());
        }
    }
    check_counts(path, &text, en_text.as_deref(), yw_text.as_deref(), &mut issues);
    if !slug.contains('.') && text.contains("## ") {
        check_tail_order(path, &text, &mut issues);
        check_heading_number(path, &text, yw_text.as_deref(), &mut issues);
        check_h1_form(path, &text, &mut issues, yw_text.as_deref());
        check_errata(path, &slug, &text, errata_map, &mut issues);
        check_note_anchor(path, &text, &mut issues);
    }
    Ok(issues)
}

/// `--all`：在 `zh/<单字符字母或数字>/` 各目录下递归收集 `.md`（任意深度），
/// 读取或目录项错误显式上报，不静默跳过。
pub(crate) fn collect_all(root: &Path) -> Result<Vec<String>, String> {
    fn walk(dir: &Path, rel: &str, out: &mut Vec<String>) -> Result<(), String> {
        let entries = fs::read_dir(dir).map_err(|e| format!("读取目录失败 {}：{e}", dir.display()))?;
        for e in entries {
            let e = e.map_err(|e| format!("读取目录项失败 {}：{e}", dir.display()))?;
            let ft = e
                .file_type()
                .map_err(|e| format!("读取目录项类型失败 {}：{e}", dir.display()))?;
            let name = e.file_name().to_string_lossy().to_string();
            if ft.is_dir() {
                walk(&e.path(), &format!("{rel}/{name}"), out)?;
            } else if ft.is_file() && name.ends_with(".md") {
                out.push(format!("{rel}/{name}"));
            }
        }
        Ok(())
    }
    let zh = root.join("zh");
    let entries = fs::read_dir(&zh).map_err(|e| format!("读取目录失败 {}：{e}", zh.display()))?;
    let mut out = Vec::new();
    for e in entries {
        let e = e.map_err(|e| format!("读取目录项失败 {}：{e}", zh.display()))?;
        let name = e.file_name().to_string_lossy().to_string();
        if name.len() != 1 || !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()) {
            continue;
        }
        let ft = e
            .file_type()
            .map_err(|e| format!("读取目录项类型失败 {}：{e}", zh.display()))?;
        if ft.is_dir() {
            walk(&e.path(), &format!("zh/{name}"), &mut out)?;
        }
    }
    out.sort();
    Ok(out)
}

pub fn run(root: &Path, all: bool, gate: bool, args: &[String]) -> Envelope {
    let paths: Vec<String> = if all {
        match collect_all(root) {
            Ok(out) => out,
            Err(e) => {
                return Envelope::new("check.pairs", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_INPUT", e)]);
            }
        }
    } else {
        args.to_vec()
    };
    if paths.is_empty() {
        return Envelope::new("check.pairs", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "无路径")]);
    }
    let errata_map = match errata(root) {
        Ok(m) => m,
        Err(e) => {
            return Envelope::new("check.pairs", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_ERRATA", e)]);
        }
    };
    // 文件间无依赖：按路径索引并行、按原序收集，输出与 Python 逐条同序。
    let per_file: Vec<Result<Vec<Issue>, String>> =
        paths.par_iter().map(|p| check_file(root, p, &errata_map)).collect();
    let mut issues = Vec::new();
    for item in per_file {
        match item {
            Ok(v) => issues.extend(v),
            Err(e) => {
                return Envelope::new("check.pairs", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_INPUT", e)]);
            }
        }
    }
    let gate_info = if gate {
        let aliases = match state_aliases(root) {
            Ok(a) => a,
            Err(e) => {
                return Envelope::new("check.pairs", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_NAMING", e)]);
            }
        };
        let hard: Vec<&Issue> = issues.iter().filter(|i| HARD_RULES.contains(&i.rule)).collect();
        let mut in_scope = 0;
        let mut out_scope = 0;
        let mut unverifiable = 0;
        for i in hard {
            match task_state(root, &i.path, &aliases) {
                Ok(s) if PRE_GATE_STATES.contains(&s.as_str()) => out_scope += 1,
                Ok(s) if GATE_STATES.contains(&s.as_str()) => in_scope += 1,
                // 未登记状态（含 pending／cleared）与未知别名：fail-closed 计硬拦。
                Ok(_) => in_scope += 1,
                Err(_) => {
                    in_scope += 1;
                    unverifiable += 1;
                }
            }
        }
        Some(Gate {
            hard_in_scope: in_scope,
            out_of_scope_warn: out_scope,
            unverifiable_task: unverifiable,
            scope_states: GATE_STATES.to_vec(),
            pre_gate_states: PRE_GATE_STATES.to_vec(),
        })
    } else {
        None
    };
    let exit = if gate && gate_info.as_ref().is_some_and(|g| g.hard_in_scope > 0) {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    let report = Report {
        files: paths.len(),
        issues,
        gate: gate_info,
    };
    let mut envelope = Envelope::new("check.pairs", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_PAIRS", "体例轴硬错误")]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circled_ranges_are_continuous() {
        assert_eq!(circled_index('①'), Some(1));
        assert_eq!(circled_index('⑳'), Some(20));
        assert_eq!(circled_index('㉑'), Some(21));
    }

    #[test]
    fn ellipsis_three_dots_is_flagged() {
        let mut issues = Vec::new();
        check_ellipsis("x", 1, "中文...", &mut issues);
        assert_eq!(issues.len(), 1);
    }

    // 073-A3.1：对齐 `test_check_pairs_rules.py` 的正反例（规则函数级）。

    #[test]
    fn pubinfo_form_accepts_canonical_rejects_plain() {
        let mut ok = Vec::new();
        check_pubinfo("x.md", 3, "> *首次发表于 2020 年 1 月 1 日。*", &mut ok);
        assert!(ok.is_empty(), "{ok:?}");
        let mut bad = Vec::new();
        check_pubinfo("x.md", 3, "首次发表于 2020 年 1 月 1 日。", &mut bad);
        assert_eq!(bad.len(), 1);
        assert_eq!(bad[0].rule, "pubinfo-form");
    }

    #[test]
    fn bracket_pair_accepts_balanced_rejects_reversed() {
        let mut ok = Vec::new();
        check_brackets("x.md", 1, "文本（含括号）与《书名》。", &mut ok);
        assert!(ok.is_empty(), "{ok:?}");
        let mut bad = Vec::new();
        check_brackets("x.md", 1, "文本）含括号（。", &mut bad);
        assert!(bad.iter().any(|i| i.rule == "bracket-pair"), "{bad:?}");
    }

    #[test]
    fn ellipsis_six_dots_ok() {
        let mut issues = Vec::new();
        check_ellipsis("x.md", 1, "中文省略……完。", &mut issues);
        assert!(issues.is_empty(), "{issues:?}");
    }

    #[test]
    fn links_existing_ok_dangling_rejected() {
        let root = std::env::temp_dir().join(format!("sep-pairs-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("d")).unwrap();
        std::fs::write(root.join("d/ok.md"), "x").unwrap();
        let mut ok = Vec::new();
        check_links(&root, "d/x.md", 1, "[链接](ok.md)", &mut ok);
        assert!(ok.is_empty(), "{ok:?}");
        let mut bad = Vec::new();
        check_links(&root, "d/x.md", 1, "[链接](missing.md)", &mut bad);
        assert_eq!(bad.len(), 1);
        assert_eq!(bad[0].rule, "dangling-link");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn authoryear_hit_ok_miss_with_en_bib_rejected() {
        let defs = vec![("k".to_string(), "Smith, John, 2000, *Book*.".to_string())];
        let mut ok = Vec::new();
        check_authoryear("x.md", 1, "文本（Smith 2000）。", &mut ok, &defs, None);
        assert!(ok.is_empty(), "{ok:?}");
        let en = "<h2>Bibliography</h2><ul><li>Jones, Ann, 1999, *Book*.</li></ul>";
        let mut bad = Vec::new();
        check_authoryear("x.md", 1, "文本（Jones 1999）。", &mut bad, &defs, Some(en));
        assert_eq!(bad.len(), 1);
        assert_eq!(bad[0].rule, "cite-authoryear");
    }

    #[test]
    fn bib_defs_duplicate_detected() {
        let (ordered, dups) = extract_bib_defs("[^a]: Smith 2000.\n[^b]: Jones 2001.\n");
        assert_eq!(ordered.len(), 2);
        assert!(dups.is_empty());
        let (ordered, dups) = extract_bib_defs("[^a]: Smith 2000.\n[^a]: Smith 2000.\n");
        assert_eq!(ordered.len(), 2);
        assert_eq!(dups, vec!["a".to_string()]);
    }

    #[test]
    fn h1_form_accepts_author_rejects_missing() {
        let mut ok = Vec::new();
        check_h1_form("x.md", "# 题 Title (A. Author)\n", &mut ok, None);
        assert!(ok.is_empty(), "{ok:?}");
        let mut bad = Vec::new();
        check_h1_form("x.md", "# 题 Title\n", &mut bad, None);
        assert_eq!(bad.len(), 1);
        assert_eq!(bad[0].rule, "h1-form");
    }

    #[test]
    fn counts_aligned_ok_mismatch_rejected() {
        let zh3 = "# 题\n\n## 1. 节\n\n## 2. 节\n\n## 3. 节\n";
        // en_text 是 HTML 源（RE_EN_H23 匹配 <h2>/<h3>），与 Python 版同源。
        let en3 = "<html><h2>1</h2><h2>2</h2><h2>3</h2></html>";
        let mut ok = Vec::new();
        check_counts("x.md", zh3, Some(en3), None, &mut ok);
        assert!(ok.is_empty(), "{ok:?}");
        let zh2 = "# 题\n\n## 1. 节\n\n## 2. 节\n";
        let en8 = "<html><h2>1</h2><h2>2</h2><h2>3</h2><h2>4</h2><h2>5</h2><h2>6</h2><h2>7</h2><h2>8</h2></html>";
        let mut bad = Vec::new();
        check_counts("x.md", zh2, Some(en8), None, &mut bad);
        assert!(bad.iter().any(|i| i.rule == "count-vs-source"), "{bad:?}");
    }

    // 073-A3.1：对齐 `test_adr0063.py` 的编号与尾序组。

    #[test]
    fn heading_dotted_ok() {
        let mut issues = Vec::new();
        check_heading_number("x.md", "## 1. 一\n\n### 1.1 子\n\n## 2. 二\n", None, &mut issues);
        assert!(!issues.iter().any(|i| i.rule == "heading-number"), "{issues:?}");
    }

    #[test]
    fn heading_bare_number_rejected() {
        let mut issues = Vec::new();
        check_heading_number("x.md", "## 1 一\n", None, &mut issues);
        assert!(issues.iter().any(|i| i.rule == "heading-number"), "{issues:?}");
    }

    #[test]
    fn heading_skip_rejected() {
        let mut issues = Vec::new();
        check_heading_number("x.md", "## 1. 一\n\n## 3. 三\n", None, &mut issues);
        assert!(issues.iter().any(|i| i.detail.contains("跳号")), "{issues:?}");
    }

    #[test]
    fn tail_order_canonical_ok() {
        let text = "## 1. 一\n\n## 参考文献\n\n## 学术工具\n\n## 其他网络资源\n\n## 相关词条\n\n## 脚注\n";
        let mut issues = Vec::new();
        check_tail_order("x.md", text, &mut issues);
        assert!(issues.is_empty(), "{issues:?}");
    }

    #[test]
    fn tail_order_footnote_not_last_rejected() {
        let text = "## 脚注\n\n## 参考文献\n\n## 学术工具\n\n## 其他网络资源\n\n## 相关词条\n";
        let mut issues = Vec::new();
        check_tail_order("x.md", text, &mut issues);
        assert!(issues.iter().any(|i| i.rule == "tail-order"), "{issues:?}");
    }

    // 073-A3.1：对齐 `test_adr0063.py` 与 `test_greek_style.py` 的剩余断言。

    #[test]
    fn tail_order_missing_section_reported() {
        let text = "# 题\n\n## 1. 一\n\n## 参考文献\n\n## 学术工具\n";
        let mut issues = Vec::new();
        check_tail_order("t.md", text, &mut issues);
        assert_eq!(issues[0].rule, "tail-order");
        assert!(issues[0].detail.contains("相关词条"), "{issues:?}");
    }

    #[test]
    fn heading_tail_sections_untouched() {
        let mut issues = Vec::new();
        check_heading_number("t.md", "## 参考文献\n", None, &mut issues);
        assert!(issues.is_empty(), "{issues:?}");
    }

    #[test]
    fn h1_en_title_must_match_yuanwen() {
        let mut issues = Vec::new();
        check_h1_form("t.md", "# 溯因 (Igor Douven)\n", &mut issues, Some("# Abduction\n"));
        assert!(issues.iter().any(|i| i.detail.contains("英文题")), "{issues:?}");
    }

    #[test]
    fn hard_rules_membership() {
        for rule in [
            "tail-order",
            "heading-number",
            "h1-form",
            "errata-apply",
            "pubinfo-form",
        ] {
            assert!(HARD_RULES.contains(&rule), "{rule}");
        }
    }

    fn errata_demo() -> HashMap<String, Vec<(String, String)>> {
        let mut map = HashMap::new();
        map.insert(
            "demo".to_string(),
            vec![("`Calchi 2020`".to_string(), "句内译注".to_string())],
        );
        map
    }

    fn errata_rules(text: &str) -> Vec<&'static str> {
        let mut issues = Vec::new();
        check_errata("x/demo.md", "demo", text, &errata_demo(), &mut issues);
        issues
            .into_iter()
            .filter(|i| i.rule == "errata-apply")
            .map(|i| i.rule)
            .collect()
    }

    #[test]
    fn errata_note_quoting_wrong_form_exempt() {
        let text = "见 Calchi 2023（译注：上游正文此处作 Calchi 2020，译文从文献表。）\n";
        assert!(errata_rules(text).is_empty());
    }

    #[test]
    fn errata_body_wrong_form_still_reported() {
        let text = "正文仍作 Calchi 2020（译注：上游正文作 Calchi 2020。）\n";
        assert_eq!(errata_rules(text).len(), 1);
    }

    #[test]
    fn errata_nested_parens_inside_note_masked() {
        let text = "见 Calchi 2023（译注：上游作 Calchi 2020，与文献表唯一 Calchi 条目（2023）矛盾。）\n";
        assert!(errata_rules(text).is_empty());
    }

    #[test]
    fn errata_halfwidth_note_also_masked() {
        assert!(errata_rules("见 Calchi 2023(译注：上游作 Calchi 2020。)\n").is_empty());
    }

    #[test]
    fn errata_section_carrier_satisfies() {
        let text =
            "见 Calchi 2023。\n\n## 译者注释\n\n① 位置：首段。上游正文作 Calchi 2020，系年份笔误，译文从文献表。\n";
        assert!(errata_rules(text).is_empty());
    }

    #[test]
    fn errata_body_with_section_still_reported() {
        let text = "正文仍作 Calchi 2020。\n\n## 译者注释\n\n① 位置：首段。上游正文作 Calchi 2020，系年份笔误。\n";
        assert_eq!(errata_rules(text).len(), 1);
    }

    fn note_full(body_anchors: &str, entries: &str) -> String {
        format!(
            "# 测试条 (Author)\n\n{body_anchors}\n\n## 参考文献\n\n[^k]: Book.\n\n\
             ## 学术工具\n\n## 其他网络资源\n\n## 相关词条\n\n## 脚注\n\n\
             [^note-1]: note.\n\n## 译者注释\n\n{entries}\n"
        )
    }

    fn note_rules(text: &str) -> Vec<&'static str> {
        let mut issues = Vec::new();
        check_note_anchor("x/demo.md", text, &mut issues);
        issues
            .into_iter()
            .filter(|i| i.rule == "note-anchor")
            .map(|i| i.rule)
            .collect()
    }

    #[test]
    fn note_no_section_no_anchor_clean() {
        assert!(note_rules("# 测试条 (Author)\n\n正文没有锚点。\n").is_empty());
    }

    #[test]
    fn note_symmetric_clean() {
        let text = note_full(
            "第一句。① 第二句。②",
            "① 位置：首段。上游作“x”，系排印；译文按“x”处理。\n② 位置：次段。上游作“y”；译文按“y”处理。\n",
        );
        assert!(note_rules(&text).is_empty(), "{:?}", note_rules(&text));
    }

    #[test]
    fn note_empty_section_rejected() {
        assert_eq!(note_rules(&note_full("没有锚点。", "")).len(), 1);
    }

    #[test]
    fn note_asymmetric_rejected() {
        let text = note_full("第一句。①", "① 位置：首段。说明。\n② 位置：次段。说明。\n");
        assert_eq!(note_rules(&text).len(), 1);
    }

    #[test]
    fn note_broken_sequence_rejected() {
        let text = note_full("第一句。① 第二句。③", "① 位置：首段。说明。\n③ 位置：次段。说明。\n");
        assert!(!note_rules(&text).is_empty());
    }

    #[test]
    fn note_anchor_must_hug_sentence_end() {
        let text = note_full("一句① 又一句。②", "① 位置：首段。说明。\n② 位置：次段。说明。\n");
        assert_eq!(note_rules(&text).len(), 1);
    }

    #[test]
    fn note_anchor_without_section_rejected() {
        assert_eq!(note_rules("# 测试条 (Author)\n\n一句。①\n").len(), 1);
    }

    #[test]
    fn note_blockquote_and_footnote_defs_ignored() {
        let text = note_full(
            "> 引文里不应计锚 ①\n\n[^k]: 定义行 ②\n\n第一句。①",
            "① 位置：首段。说明。\n",
        );
        assert!(note_rules(&text).is_empty(), "{:?}", note_rules(&text));
    }

    const VALID_ERRATA: &str = "## 八、测试\n\n| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |\n| ---- | ---- | ---- | ---- | ---- | ---- | ---- |\n| demo | 正文 | `x` | ① | y | 译注 | 凭证 |\n";

    fn write_errata(root: &Path, body: &str) {
        let p = root.join("baseline/en-errata/en-errata.md");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    }

    fn gate_root(tag: &str, state: Option<&str>) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("sep-pairs-gate-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("zh/x")).unwrap();
        std::fs::create_dir_all(root.join("rules")).unwrap();
        write_errata(&root, VALID_ERRATA);
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap_or(Path::new("."));
        let _ = std::fs::copy(repo.join("rules/naming.json"), root.join("rules/naming.json"));
        std::fs::write(
            root.join("zh/x/x.md"),
            "# 测试条 (Author)\n\n## 1. 一\n\n## 参考文献\n\n## 学术工具\n",
        )
        .unwrap();
        if let Some(state) = state {
            std::fs::create_dir_all(root.join("tasks/x")).unwrap();
            std::fs::write(
                root.join("tasks/x/x.json"),
                json!({"slug": "x", "state": state}).to_string(),
            )
            .unwrap();
        }
        root
    }

    #[test]
    fn gate_in_scope_blocks_and_out_of_scope_warns() {
        let paths = vec!["zh/x/x.md".to_string()];
        for (tag, state, exit, want_in, want_out) in [
            ("rv02", Some("rv-02_checked"), EXIT_VIOLATION, true, false),
            ("rv01", Some("rv-01_checked"), EXIT_VIOLATION, true, false),
            ("rv05", Some("rv-05_checked"), EXIT_VIOLATION, true, false),
            ("tr04", Some("tr-04_checked"), EXIT_OK, false, true),
            ("cleared", Some("cleared"), EXIT_VIOLATION, true, false),
            ("unknown", Some("mystery_state"), EXIT_VIOLATION, true, false),
            ("none", None, EXIT_VIOLATION, true, false),
        ] {
            let root = gate_root(tag, state);
            let env = run(&root, false, true, &paths);
            assert_eq!(env.exit_code, exit, "{tag}: {}", env.data);
            let gate = &env.data["gate"];
            if want_in {
                assert!(gate["hard_in_scope"].as_u64().unwrap_or(0) >= 1, "{tag}: {gate}");
            }
            if want_out {
                assert!(gate["out_of_scope_warn"].as_u64().unwrap_or(0) >= 1, "{tag}: {gate}");
            }
            if state.is_none() {
                assert!(
                    gate["unverifiable_task"].as_u64().unwrap_or(0) >= 1,
                    "缺任务账须计 unverifiable：{tag}: {gate}"
                );
            }
            let _ = std::fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn gate_corrupt_task_json_is_fail_closed() {
        let root = gate_root("corrupt", Some("rv-02_checked"));
        std::fs::write(root.join("tasks/x/x.json"), "{not-json").unwrap();
        let env = run(&root, false, true, &["zh/x/x.md".to_string()]);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.data);
        assert!(env.data["gate"]["unverifiable_task"].as_u64().unwrap_or(0) >= 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn collect_all_recurses_under_letter_dirs_only() {
        let root = std::env::temp_dir().join(format!("sep-pairs-all-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for p in ["zh/a", "zh/a/sub/deep", "zh/ab"] {
            std::fs::create_dir_all(root.join(p)).unwrap();
        }
        for p in [
            "zh/a/a.md",
            "zh/a/sub/s.md",
            "zh/a/sub/deep/d.md",
            "zh/ab/x.md",
            "zh/root.md",
        ] {
            std::fs::write(root.join(p), "# T\n").unwrap();
        }
        let got = collect_all(&root).expect("收集成功");
        assert_eq!(got, vec!["zh/a/a.md", "zh/a/sub/deep/d.md", "zh/a/sub/s.md"]);
        // zh 目录缺失须显式报错，不静默返回空集。
        let _ = std::fs::remove_dir_all(root.join("zh"));
        assert!(collect_all(&root).is_err(), "zh 缺失须报错");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn greek_lone_regex_scope() {
        let s = "$\\omega$ $\\omega'$ $\\omega_1$ $\\le$";
        assert_eq!(RE_MATH_CMD.find_iter(s).count(), 1, "只剔纯孤立希腊字母");
    }

    #[test]
    fn counts_greek_normalization_parity() {
        let spans = (0..30).map(|i| format!("$x_{{{i}}}$")).collect::<Vec<_>>().join(" ");
        let lone = ["$\\omega$", "$\\varphi$", "$\\alpha$", "$\\beta$", "$\\pi$"].join(" ");
        let mut ok = Vec::new();
        check_counts("x.md", &spans, None, Some(&spans), &mut ok);
        assert!(ok.is_empty(), "未回改：30 对 30 应平：{ok:?}");
        let zh_converted = format!("{spans} 首现。 又见。");
        let yw = format!("{spans} {lone}");
        let mut ok = Vec::new();
        check_counts("x.md", &zh_converted, None, Some(&yw), &mut ok);
        assert!(ok.is_empty(), "回改后：归一 25 对 25 不告警：{ok:?}");
    }

    #[test]
    fn errata_located_by_header_and_rejects_malformed_tables() {
        let root = std::env::temp_dir().join(format!("sep-pairs-errata-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        // 章节标题改名不影响定位：按表头找勘误表。
        write_errata(
            &root,
            "## 八点五、改号\n\n| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |\n\
             | ---- | ---- | ---- | ---- | ---- | ---- | ---- |\n\
             | demo | 正文 | `x` | ① | y | 译注 | 凭证 |\n",
        );
        let map = errata(&root).expect("按表头应定位到勘误表");
        assert_eq!(map.get("demo").map(Vec::len), Some(1), "{map:?}");
        // 既无入表格式表头（仅 5 列其他表）→ 缺失报错。
        write_errata(
            &root,
            "| slug | 位置 | 上游原文 | 疑问 | 处置 |\n| ---- | ---- | ---- | ---- | ---- |\n\
             | demo | 正文 | `x` | 待考 | 保持 |\n",
        );
        assert!(errata(&root).is_err(), "缺勘误表头应报错");
        // 行内列数不符 → 格式报错。
        write_errata(
            &root,
            "| slug | 位置 | 上游原文 | 缺陷定性 | 参考读法 | 中文承载 | 凭证 |\n\
             | ---- | ---- | ---- | ---- | ---- | ---- | ---- |\n\
             | demo | 正文 | `x` | ① | y | 译注 |\n",
        );
        assert!(errata(&root).is_err(), "列数不符应报错");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn state_aliases_missing_or_invalid_naming_is_error() {
        let root = std::env::temp_dir().join(format!("sep-pairs-naming-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("zh/x")).unwrap();
        std::fs::create_dir_all(root.join("rules")).unwrap();
        write_errata(&root, VALID_ERRATA);
        std::fs::write(
            root.join("zh/x/x.md"),
            "# 测试条 (Author)\n\n## 1. 一\n\n## 参考文献\n\n## 学术工具\n",
        )
        .unwrap();
        // naming.json 非法 JSON：gate 不得静默按空别名放行。
        std::fs::write(root.join("rules/naming.json"), "{not-json").unwrap();
        let env = run(&root, false, true, &["zh/x/x.md".to_string()]);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_NAMING"), "{:?}", env.errors);
        // naming.json 缺失：同样报错。
        std::fs::remove_file(root.join("rules/naming.json")).unwrap();
        let env = run(&root, false, true, &["zh/x/x.md".to_string()]);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn run_reports_missing_explicit_path() {
        let root = std::env::temp_dir().join(format!("sep-pairs-missing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        write_errata(&root, VALID_ERRATA);
        let env = run(&root, false, false, &["zh/x/missing.md".to_string()]);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_INPUT"), "{:?}", env.errors);
        let _ = std::fs::remove_dir_all(&root);
    }
}
