#![allow(
    clippy::collapsible_if,
    clippy::regex_creation_in_loops,
    clippy::too_many_arguments
)]
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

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
const GATE_STATES: [&str; 7] = [
    "rv-01_checked",
    "rv-02_checked",
    "rv-09_checked",
    "sg-01_checked",
    "sg-02_checked",
    "sg-03_checked",
    "done",
];
const ANCHOR_OK_PREV: [char; 11] = [
    '。', '！', '？', '；', '：', '…', '”', '』', '〉', '》', '）',
];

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
    scope_states: Vec<&'static str>,
}

fn read_text(path: &Path) -> String {
    let bytes = fs::read(path).unwrap_or_default();
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    String::from_utf8_lossy(bytes).to_string()
}

fn circled() -> Vec<char> {
    let mut out = Vec::new();
    for (lo, hi) in [(0x2460u32, 0x2473u32), (0x3251, 0x325F), (0x32B1, 0x32BF)] {
        for cp in lo..=hi {
            if let Some(c) = char::from_u32(cp) {
                out.push(c);
            }
        }
    }
    out
}

fn circled_index(c: char) -> Option<usize> {
    circled().iter().position(|x| *x == c).map(|i| i + 1)
}

fn is_circled(c: char) -> bool {
    circled_index(c).is_some()
}

fn errata(root: &Path) -> HashMap<String, Vec<(String, String)>> {
    let path = root.join("baseline").join("en-errata").join("en-errata.md");
    let text = read_text(&path);
    let mut out: HashMap<String, Vec<(String, String)>> = HashMap::new();
    let Some(start) = text.find("## 八、") else {
        return out;
    };
    for line in text[start..].lines() {
        if !line.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line
            .trim_matches('|')
            .split('|')
            .map(|x| x.trim())
            .collect();
        if cells.len() != 7
            || cells[0] == "slug"
            || cells[0].is_empty()
            || cells[0].chars().all(|c| c == '-' || c == ' ')
        {
            continue;
        }
        out.entry(cells[0].to_string())
            .or_default()
            .push((cells[2].to_string(), cells[5].to_string()));
    }
    out
}

fn h2_titles(text: &str) -> Vec<String> {
    let re = Regex::new(r"(?m)^##\s+(.+)$").unwrap();
    re.captures_iter(text)
        .map(|c| c[1].trim().to_string())
        .collect()
}

fn yuanwen_headings(root: &Path, path: &str) -> Vec<(usize, String)> {
    let p = Path::new(path);
    let name = p
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let letter = p
        .parent()
        .and_then(|x| x.file_name())
        .map(|x| x.to_string_lossy().to_string())
        .unwrap_or_default();
    let cand = root.join("en").join(&letter).join(&name);
    let text = read_text(&cand);
    let re = Regex::new(r"(?m)^(#{2,4})\s+(.+)$").unwrap();
    re.captures_iter(&text)
        .map(|c| (c[1].len(), c[2].trim().to_string()))
        .collect()
}

fn check_tail_order(path: &str, text: &str, issues: &mut Vec<Issue>) {
    let h2 = h2_titles(text);
    if h2.is_empty() {
        return;
    }
    let present: Vec<&String> = h2.iter().filter(|t| ZTAIL.contains(&t.as_str())).collect();
    let missing: Vec<&str> = ZTAIL
        .iter()
        .copied()
        .filter(|t| !h2.iter().any(|x| x == t))
        .collect();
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
                present
                    .iter()
                    .map(|x| x.as_str())
                    .collect::<Vec<_>>()
                    .join(" > ")
            ),
        });
    }
    if let Some(ni) = h2.iter().position(|t| t == ZNOTES) {
        let last_tail = h2
            .iter()
            .rposition(|t| ZTAIL.contains(&t.as_str()))
            .unwrap_or(0);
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
        let mut anchor = h2
            .iter()
            .rposition(|t| ZTAIL.contains(&t.as_str()))
            .unwrap_or(0);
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

fn check_heading_number(root: &Path, path: &str, text: &str, issues: &mut Vec<Issue>) {
    let yw = yuanwen_headings(root, path);
    let mut yw_h2 = Vec::new();
    for (lvl, title) in &yw {
        if let Some(c) = Regex::new(r"^(\d+)\.").unwrap().captures(title) {
            if *lvl == 2 {
                yw_h2.push(c[1].parse::<usize>().unwrap_or(0));
            }
        }
    }
    let h_re = Regex::new(r"(?m)^(#{2,4})\s+(.+)$").unwrap();
    let mut h2_num = Vec::new();
    for c in h_re.captures_iter(text) {
        let level = c[1].len();
        let title = c[2].trim().to_string();
        if ZTAIL.contains(&title.as_str()) || title == ZNOTES || title == ZNOTE_SEC {
            continue;
        }
        if !title.chars().next().is_some_and(|x| x.is_ascii_digit()) {
            continue;
        }
        if level == 2 {
            if let Some(m) = Regex::new(r"^(\d+)\.\s+\S").unwrap().captures(&title) {
                h2_num.push(m[1].parse::<usize>().unwrap_or(0));
            } else if let Some(m2) = Regex::new(r"^(\d+\.\d+)\s").unwrap().captures(&title) {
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
    let re = Regex::new(&format!(r"(?m)^##\s*{}\s*$", ZNOTE_SEC)).unwrap();
    let Some(m) = re.find(text) else {
        return (text.to_string(), Vec::new());
    };
    let body = text[..m.start()].to_string();
    let rest = &text[m.end()..];
    let nxt = Regex::new(r"(?m)^#{1,6}\s").unwrap().find(rest);
    let notes = nxt.map(|x| &rest[..x.start()]).unwrap_or(rest);
    (body, notes.lines().map(|x| x.to_string()).collect())
}

fn strip_anchors_zone(text: &str) -> String {
    Regex::new(r"```[\s\S]*?```|`[^`]*`")
        .unwrap()
        .replace_all(text, "")
        .to_string()
}

fn check_note_anchor(path: &str, text: &str, issues: &mut Vec<Issue>) {
    let (body, notes) = split_note_section(text);
    let has_sec = Regex::new(&format!(r"(?m)^##\s*{}\s*$", ZNOTE_SEC))
        .unwrap()
        .is_match(text)
        || text.contains(&format!("## {ZNOTE_SEC}"));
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
        if t.is_empty()
            || t.starts_with('>')
            || t.starts_with('|')
            || Regex::new(r"^\[\^[^\]]+\]:").unwrap().is_match(t)
        {
            continue;
        }
        for (idx, c) in t.char_indices() {
            if let Some(num) = circled_index(c) {
                body_nums.push(num);
                let prev = t[..idx].trim_end().chars().last();
                if let Some(p) = prev {
                    if !ANCHOR_OK_PREV.contains(&p) {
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
        if (chars[i] == '（' || chars[i] == '(')
            && chars[i + 1] == '译'
            && i + 2 < chars.len()
            && chars[i + 2] == '注'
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
    Regex::new(r"\s+")
        .unwrap()
        .replace_all(&s, " ")
        .trim()
        .to_string()
}

fn check_h1_form(path: &str, text: &str, issues: &mut Vec<Issue>, yw_text: Option<&str>) {
    let first = text.split('\n').next().unwrap_or("");
    if !first.starts_with("# ") {
        return;
    }
    let h1 = first[2..].trim().to_string();
    if !Regex::new(r"[（(].*[)）]\s*$").unwrap().is_match(&h1) {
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
                detail: format!(
                    "H1 缺原文英文题 `{}`",
                    yw_h1.chars().take(40).collect::<String>()
                ),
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
        || Regex::new(r"[（(]译注[：:]").unwrap().is_match(&prose_raw);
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
    let t = Regex::new(r"\$\$.+?\$\$|\$[^$\n]+\$")
        .unwrap()
        .replace_all(line, "\u{0}");
    Regex::new(r"`[^`]*`")
        .unwrap()
        .replace_all(&t, "\u{0}")
        .to_string()
}

fn check_brackets(path: &str, lineno: usize, line: &str, issues: &mut Vec<Issue>) {
    let t = mask_math_code(line);
    if !Regex::new(r"[\u4e00-\u9fff（）〔〕【】《》]")
        .unwrap()
        .is_match(&t)
    {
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
                    if prev
                        .is_some_and(|p| p.is_ascii_digit() || "一二三四五六七八九十".contains(p))
                    {
                        continue;
                    }
                    issues.push(Issue {
                        path: path.into(),
                        line: lineno,
                        rule: "bracket-pair",
                        detail: format!(
                            "{lo}{hi} 右先于左：{}",
                            t.trim().chars().take(44).collect::<String>()
                        ),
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
    if s.contains("首次发表于") || s.contains("First published") {
        if !Regex::new(r"^>?\s*\*[^*]+\*\s*$").unwrap().is_match(s) {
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
}

fn check_ellipsis(path: &str, lineno: usize, line: &str, issues: &mut Vec<Issue>) {
    let t = mask_math_code(line);
    if !Regex::new(r"[\u4e00-\u9fff]").unwrap().is_match(&t) {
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
    let re = Regex::new(r"\[([^\]]+)\]\(([^)]+)\)").unwrap();
    let base_dir = root.join(Path::new(path).parent().unwrap_or(Path::new("")));
    for c in re.captures_iter(&t) {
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
    let re = Regex::new(r"(?m)^\[\^([^\]\n]+)\]:\s*(.+)$").unwrap();
    let mut ordered = Vec::new();
    let mut dups = Vec::new();
    for c in re.captures_iter(text) {
        let k = c[1].to_string();
        if ordered.iter().any(|(kk, _): &(String, String)| kk == &k) {
            dups.push(k.clone());
        }
        ordered.push((k, c[2].to_string()));
    }
    (ordered, dups)
}

fn check_authoryear(
    path: &str,
    lineno: usize,
    line: &str,
    issues: &mut Vec<Issue>,
    defs: &[(String, String)],
    en_text: Option<&str>,
) {
    let t = mask_math_code(line);
    let re = Regex::new(
        r"（([A-Z][A-Za-zāáǎàéěèīíǐìóǒòūúǔùü\u{2019}\-]{1,20})\s+(\d{4})[a-z]?(?:,\s*\d{1,4})?）",
    )
    .unwrap();
    for c in re.captures_iter(&t) {
        let surname = &c[1];
        let year = &c[2];
        let mut prev = false;
        let mut hit = false;
        for (_, v) in defs {
            let dash = Regex::new(r"^[—–]{2,}").unwrap().is_match(v.trim());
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
        if let Some(en) = en_text {
            let mb =
                Regex::new(r"<h2[^>]*>\s*(?:Bibliography|References[^<]*)</h2>([\s\S]*?)(?:<h2|$)")
                    .unwrap();
            let en_bib = mb
                .captures(en)
                .map(|c| c[1].to_string())
                .unwrap_or_default();
            if !en_bib.is_empty()
                && Regex::new(&format!(
                    "{}{}{}",
                    regex::escape(surname),
                    r"[\s\S]{0,120}",
                    year
                ))
                .unwrap()
                .is_match(&en_bib)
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
}

fn check_counts(root: &Path, path: &str, slug: &str, zh_text: &str, issues: &mut Vec<Issue>) {
    let p = Path::new(path);
    let letter = p
        .parent()
        .and_then(|x| x.file_name())
        .map(|x| x.to_string_lossy().to_string())
        .unwrap_or_default();
    let en_p = root.join("html").join(slug).join("index.html");
    let yw_p = root.join("en").join(&letter).join(format!("{slug}.md"));
    let en = if en_p.exists() {
        Some(read_text(&en_p))
    } else {
        None
    };
    let yw = if yw_p.exists() {
        Some(read_text(&yw_p))
    } else {
        None
    };
    let zh_h = Regex::new(r"(?m)^#{2,3}\s+(.+)$")
        .unwrap()
        .captures_iter(zh_text)
        .filter(|c| c[1].trim() != ZNOTE_SEC)
        .count();
    if let Some(en) = &en {
        let en_h = Regex::new(r"<h[23][\s>]").unwrap().find_iter(en).count();
        if (zh_h as i64 - en_h as i64).abs() > 2 {
            issues.push(Issue {
                path: path.into(),
                line: 0,
                rule: "count-vs-source",
                detail: format!("节标题数 zh {zh_h} vs en {en_h}（容差 2）"),
            });
        }
        let mb =
            Regex::new(r"<h2[^>]*>\s*(?:Bibliography|References[^<]*)</h2>([\s\S]*?)(?:<h2|$)")
                .unwrap();
        let zh_bib = Regex::new(r"(?m)^\[\^[^\]\n]+\]:")
            .unwrap()
            .find_iter(zh_text)
            .count();
        if let Some(c) = mb.captures(en) {
            let en_bib = Regex::new(r"<li").unwrap().find_iter(&c[1]).count();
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
    if let Some(yw) = &yw {
        let clean = |s: &str| {
            Regex::new(r"```[\s\S]*?```|`[^`]*`")
                .unwrap()
                .replace_all(s, "")
                .to_string()
        };
        let strip = |s: &str| {
            Regex::new(r"\$\$[^$]+\$\$|\$[^$\n]+\$").unwrap().find_iter(s).count()
                - Regex::new(r"\$\\(?:alpha|beta|gamma|delta|epsilon|varepsilon|zeta|eta|theta|iota|kappa|lambda|mu|nu|xi|pi|rho|sigma|tau|upsilon|phi|varphi|chi|psi|omega|varpi|varrho|varsigma|vartheta|Gamma|Delta|Theta|Lambda|Xi|Pi|Sigma|Upsilon|Phi|Psi|Omega)\$").unwrap().find_iter(s).count()
        };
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

fn task_state(root: &Path, path: &str) -> Option<String> {
    let p = Path::new(path);
    let slug = p
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let letter = p
        .parent()
        .and_then(|x| x.file_name())
        .map(|x| x.to_string_lossy().to_string())
        .unwrap_or_default();
    let cand = root
        .join("tasks")
        .join(&letter)
        .join(format!("{slug}.json"));
    let text = fs::read_to_string(cand).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let state = v.get("state").and_then(|x| x.as_str())?.to_string();
    // 旧状态名归一（ADR-0080）：读 naming.state_aliases
    if let Ok(reg) = fs::read_to_string(root.join("rules").join("naming.json")) {
        if let Ok(reg) = serde_json::from_str::<Value>(&reg) {
            if let Some(alias) = reg
                .get("state_aliases")
                .and_then(|x| x.get(&state))
                .and_then(|x| x.as_str())
            {
                return Some(alias.to_string());
            }
        }
    }
    Some(state)
}

fn check_file(
    root: &Path,
    path: &str,
    errata_map: &HashMap<String, Vec<(String, String)>>,
) -> Vec<Issue> {
    let mut issues = Vec::new();
    let text = read_text(&root.join(path));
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
        Some(read_text(&en_p))
    } else {
        None
    };
    let yw_p = root.join("en").join(&letter).join(format!("{slug}.md"));
    let yw_text = if yw_p.exists() {
        Some(read_text(&yw_p))
    } else {
        None
    };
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
    let bib_head =
        Regex::new(r"(?m)^#{1,6}\s*(?:参考文献|Bibliography|References（引用注释）)\s*$").unwrap();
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
            check_authoryear(
                path,
                lineno + 1,
                line,
                &mut issues,
                &defs,
                en_text.as_deref(),
            );
        }
    }
    check_counts(root, path, &slug, &text, &mut issues);
    if !slug.contains('.') && text.contains("## ") {
        check_tail_order(path, &text, &mut issues);
        check_heading_number(root, path, &text, &mut issues);
        check_h1_form(path, &text, &mut issues, yw_text.as_deref());
        check_errata(path, &slug, &text, errata_map, &mut issues);
        check_note_anchor(path, &text, &mut issues);
    }
    issues
}

pub fn run(root: &Path, all: bool, gate: bool, args: &[String]) -> Envelope {
    let paths: Vec<String> = if all {
        let mut out = Vec::new();
        if let Ok(entries) = fs::read_dir(root.join("zh")) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.len() == 1
                    && name
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                    && e.path().is_dir()
                {
                    if let Ok(files) = fs::read_dir(e.path()) {
                        for f in files.flatten() {
                            let n = f.file_name().to_string_lossy().to_string();
                            if n.ends_with(".md") {
                                out.push(format!("zh/{name}/{n}"));
                            }
                        }
                    }
                }
            }
        }
        out.sort();
        out
    } else {
        args.to_vec()
    };
    if paths.is_empty() {
        return Envelope::new("check.pairs", 2)
            .with_errors(vec![Diagnostic::error("E_INPUT", "无路径")]);
    }
    let errata_map = errata(root);
    let mut issues = Vec::new();
    for p in &paths {
        issues.extend(check_file(root, p, &errata_map));
    }
    let gate_info = if gate {
        let hard: Vec<&Issue> = issues
            .iter()
            .filter(|i| HARD_RULES.contains(&i.rule))
            .collect();
        let mut in_scope = 0;
        let mut out_scope = 0;
        for i in hard {
            if task_state(root, &i.path).is_some_and(|s| GATE_STATES.contains(&s.as_str())) {
                in_scope += 1;
            } else {
                out_scope += 1;
            }
        }
        Some(Gate {
            hard_in_scope: in_scope,
            out_of_scope_warn: out_scope,
            scope_states: GATE_STATES.to_vec(),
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
    let mut envelope = Envelope::new("check.pairs", exit)
        .with_data(serde_json::to_value(&report).unwrap_or(json!({})));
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
}
