//! en 侧 lint 门（073-A2.2b／A2.3b 共用；ADR-0121／0122）。
//!
//! 判据：MD004（无序列表星号）、MD022（标题前后空行）、MD049（强调星号）、
//! HTML 纯度（表格外裸尖括号，白名单 sub/sup/br/wbr/span/img）、
//! Related Entries 本地链接缺失（相对 `](../L/slug.md)` 与 HTML `href` 两种形态）。
//! 只读：不写盘；是否致红由调用方（`--strict`／命令内联）决定。
//! 跨页锚点须命中上游标题／块级 id（与壳仓 builder 同口径），已解析缺失项
//! `anchors_missing` 直接判红；上游页缺失等无法判定的 `anchors_unverified` 仅计数。

use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde::Serialize;
use serde_json::json;
use std::path::Path;
use std::sync::LazyLock;

static MD004_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*[-+]\s+").unwrap());
static HEADING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^#{1,6}\s").unwrap());
static EMPH_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?<![A-Za-z0-9])_[^_\s][^_]*_(?![A-Za-z0-9])").unwrap());
static CODE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`+[^`]*`+").unwrap());
static URL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"https?://[^\s)"]+"#).unwrap());
static LINK_DEST_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\]\([^)]*\)").unwrap());
static MATH_RE: LazyLock<Regex> = LazyLock::new(|| {
    // `$…$`／`$$…$$` 与 `\(…\)`／`\[…\]`（en 行内数学两种定界并存）
    Regex::new(r"\$\$[\s\S]*?\$\$|\$[^$\n]+\$|\\\([\s\S]*?\\\)|\\\[[\s\S]*?\\\]").unwrap()
});
/// 反斜杠转义序列（`\_`、`\*`、`\<` 等）：被转义的字符是字面，不参与强调/纯度判据
static ESCAPED_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\.").unwrap());
/// 裸上下标记法（`2^{ℵ_{α}}`、`ℵ_{δ}`）：数学下标不是强调
static SUPSUB_BRACE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\^\{[^}]*\}|_\{[^}]*\}").unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| {
    // CommonMark 标签语法：标签名＋属性名（字母/下划线/冒号起头）＋可选引号值；
    // `<this very thought won’t …>` 等不合法形态按字面文本，不判纯度。
    Regex::new(
        r#"</?([A-Za-z][A-Za-z0-9-]*)(?:\s+[A-Za-z_:][A-Za-z0-9_.:-]*(?:\s*=\s*(?:[^"'<>`\s]+|'[^']*'|"[^"]*"))?)*\s*/?>"#,
    )
    .unwrap()
});
static LINK_MD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\]\(\.\./([a-z0-9])/([A-Za-z0-9._-]+)\.md(#[^)]*)?\)").unwrap());
static LINK_HREF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"href="\.\./([a-z0-9])/([A-Za-z0-9._-]+)\.md(#[^"]*)?""#).unwrap());
static NOTES_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:notes\.html)?#(note-[A-Za-z0-9_-]+)").unwrap());
/// 绝对 URL 的 notes 链接：归属 URL 里的条目 slug（不是所在文件）。
/// `https://plato.stanford.edu/entries/<slug>/notes.html#note-N` 与归档版同形。
static NOTES_ABS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"https?://plato\.stanford\.edu/(?:archives/[A-Za-z0-9]+/)?entries/([A-Za-z0-9][A-Za-z0-9_-]*)/(?:notes\.html)?#(note-[A-Za-z0-9_-]+)",
    )
    .unwrap()
});
/// 上游自身死锚（壳仓 `linkcheck-ignore.txt` 已豁免；A0.0b/073 复核登记）。
const KNOWN_DEAD_ANCHORS: [(&str, &str); 28] = [
    ("recursive-functions", "1.6"),
    ("logic-classical", "2"),
    ("logic-classical", "Sema"),
    ("buridan", "3"),
    ("cosmological-argument", "KalaCosmArgu"),
    ("aristotle-psychology", "6"),
    ("counterfactuals", "BayeNetwStruEquaCausMode"),
    ("grice", "Mea"),
    ("reference", "HybThe"),
    ("science-theory-observation", "HowObsEviMigTheLad"),
    ("logic-probability", "ExpProProWitLinCom"),
    ("respect", "KanAccResForPer"),
    ("experimental-philosophy", "DefePrivIntuRathThanThosOrdiExpePart"),
    ("feminist-sex-markets", "ShouSomeSexMarkProh"),
    ("olivi", "SouBod"),
    ("arabic-islamic-natural", "CriAtoMinNat"),
    ("arabic-islamic-natural", "InfCon"),
    ("imagination", "ImagSupp"),
    ("criminal-law", "CriPubWro"),
    ("identity", "8"),
    ("essential-accidental", "SuspAbouModeEsse"),
    ("fictionalism", "OldProNewBot"),
    ("david-lewis", "5"),
    ("logic-classical", "4"),
    ("properties-emergent", "OntEme"),
    ("biology-developmental", "NorStaPhePla"),
    ("scientific-reduction", "ModSciRedMin"),
    ("experimental-philosophy", "ArguDive"),
];
const INLINE_OK: [&str; 8] = ["sub", "sup", "br", "wbr", "span", "img", "strong", "em"];

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub path: String,
    pub line: usize,
    pub rule: String,
    pub detail: String,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct MissingLink {
    pub source: String,
    pub target: String,
    pub link: String,
}

#[derive(Serialize, Debug, Clone)]
pub struct Report {
    pub files: usize,
    pub issues: Vec<Issue>,
    pub missing: Vec<MissingLink>,
    /// 已登记的既有缺口（`results/a2-5b-known-missing.tsv`），默认只报告。
    pub known_missing: Vec<MissingLink>,
    /// 新增缺失；`--strict` 下判红。
    pub new_missing: Vec<MissingLink>,
    pub anchors_unverified: usize,
    /// 解析后确认缺失的锚点（跨页或 notes）；只报告不判红。
    pub anchors_missing: Vec<String>,
    pub pass: bool,
}

/// 已知缺失基线（三元组 target/source/link）；缺文件视为空集。
fn known_missing_set(root: &Path) -> std::collections::HashSet<(String, String, String)> {
    let path = root
        .join("specs")
        .join("073-residual-consolidation")
        .join("results")
        .join("a2-5b-known-missing.tsv");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return std::collections::HashSet::new();
    };
    text.lines()
        .skip(1)
        .filter_map(|l| {
            let mut it = l.split('\t');
            let target = it.next()?.to_string();
            let source = it.next()?.to_string();
            let link = it.next()?.to_string();
            Some((target, source, link))
        })
        .collect()
}

fn split_known(
    missing: Vec<MissingLink>,
    known: &std::collections::HashSet<(String, String, String)>,
) -> (Vec<MissingLink>, Vec<MissingLink>) {
    let mut k = Vec::new();
    let mut n = Vec::new();
    for m in missing {
        if known.contains(&(m.target.clone(), m.source.clone(), m.link.clone())) {
            k.push(m);
        } else {
            n.push(m);
        }
    }
    (k, n)
}

/// 文本中“字面标签形态”的区间：匹配 CommonMark 标签语法且非白名单。
/// 转换器（`yuanwen::inline`）与判据（`check_text`）共用，保证同源——
/// 转换器所修的正是此处会判红的对象。
pub(crate) fn literal_tag_spans(s: &str) -> Vec<std::ops::Range<usize>> {
    TAG_RE
        .captures_iter(s)
        .filter_map(|c| {
            let name = c.get(1)?.as_str().to_ascii_lowercase();
            if INLINE_OK.contains(&name.as_str()) {
                return None;
            }
            Some(c.get(0)?.range())
        })
        .collect()
}

fn mask_inline(line: &str) -> String {
    // 代码、数学、URL、链接目标都不属文本层（MD049 不判 URL 下划线）；
    // 最后剥反斜杠转义序列（`\_` 是字面下划线，不构成强调；`\<` 已转义不判纯度）。
    let line = CODE_RE.replace_all(line, " ");
    let line = URL_RE.replace_all(&line, " ");
    let line = LINK_DEST_RE.replace_all(&line, "]");
    let line = MATH_RE.replace_all(&line, " ");
    let line = SUPSUB_BRACE_RE.replace_all(&line, " ");
    ESCAPED_RE.replace_all(&line, " ").to_string()
}

/// 单文件判据（纯函数；不读盘、不查链接目标）。
pub fn check_text(md: &str, path: &str) -> Vec<Issue> {
    // 与 `.markdownlint-cli2.jsonc` 的 ignores 同口径：转换侧生成索引不判结构规则。
    if matches!(path.rsplit('/').next().unwrap_or(path), "SUMMARY.md" | "SUMMARY-en.md") {
        return Vec::new();
    }
    let lines: Vec<&str> = md.split('\n').collect();
    let mut issues = Vec::new();
    let mut in_fence = false;
    let mut fence_char = ' ';
    let mut in_table = false;

    for (idx, line) in lines.iter().enumerate() {
        let no = idx + 1;
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let ch = trimmed.chars().next().unwrap_or('`');
            if !in_fence {
                in_fence = true;
                fence_char = ch;
            } else if ch == fence_char {
                in_fence = false;
            }
            continue;
        }
        if in_fence {
            continue;
        }
        if trimmed.contains("<table") {
            in_table = true;
        }
        if MD004_RE.is_match(line) {
            issues.push(Issue {
                path: path.to_string(),
                line: no,
                rule: "MD004".to_string(),
                detail: "无序列表应用星号 `*`".to_string(),
            });
        }
        if HEADING_RE.is_match(line) {
            if idx > 0 && !lines[idx - 1].trim().is_empty() {
                issues.push(Issue {
                    path: path.to_string(),
                    line: no,
                    rule: "MD022".to_string(),
                    detail: "标题上方缺空行".to_string(),
                });
            }
            if idx + 1 < lines.len() && !lines[idx + 1].trim().is_empty() {
                issues.push(Issue {
                    path: path.to_string(),
                    line: no,
                    rule: "MD022".to_string(),
                    detail: "标题下方缺空行".to_string(),
                });
            }
        }
        let masked = mask_inline(line);
        // Markdown 管道表格行内的 `_` 是字面（markdownlint 同判，073-A2.3b 判例）
        let bare = trimmed.trim_start_matches('>').trim_start();
        let pipe_row = bare.starts_with('|');
        if !in_table
            && !pipe_row
            && let Ok(Some(_)) = EMPH_RE.find(&masked)
        {
            issues.push(Issue {
                path: path.to_string(),
                line: no,
                rule: "MD049".to_string(),
                detail: "强调应用星号 `*` 而非下划线".to_string(),
            });
        }
        if !in_table && !literal_tag_spans(&masked).is_empty() {
            // 判整行所有 CommonMark 标签形态（与转换器共用 literal_tag_spans）；
            // `<[…]…>` 等字面尖括号按文本渲染，不属纯度违规。
            issues.push(Issue {
                path: path.to_string(),
                line: no,
                rule: "html-purity".to_string(),
                detail: "表格外非白名单 HTML 标签".to_string(),
            });
        }
        if trimmed.contains("</table>") {
            in_table = false;
        }
    }
    issues.extend(check_md060(&lines, path));
    issues
}

/// 显示宽度：CJK 记 2、零宽记 0、其余 1（与 `yuanwen/normalize.rs` 同口径）。
fn display_width(s: &str) -> usize {
    s.chars()
        .map(|c| {
            let o = c as u32;
            let zero = o == 0x00AD
                || (0x0300..=0x036F).contains(&o)
                || (0x200B..=0x200F).contains(&o)
                || (0xFE00..=0xFE0F).contains(&o);
            if zero {
                return 0;
            }
            let wide = (0x1100..=0x115F).contains(&o)
                || (0x2E80..=0xA4CF).contains(&o)
                || (0xAC00..=0xD7A3).contains(&o)
                || (0xF900..=0xFAFF).contains(&o)
                || (0xFE10..=0xFE19).contains(&o)
                || (0xFE30..=0xFE6F).contains(&o)
                || (0xFF00..=0xFF60).contains(&o)
                || (0xFFE0..=0xFFE6).contains(&o);
            if wide { 2 } else { 1 }
        })
        .sum()
}

/// 表格行的 `(管道显示列, 单元格原文)`；单元格为相邻管道之间的原文（未 trim）。
/// 转义 `\|` 不作管道；无首尾管道返回 None。管道列＝其前文本的显示宽度。
fn row_cells(line: &str) -> Option<(Vec<usize>, Vec<String>)> {
    let trimmed = line.trim_end();
    let bytes = trimmed.as_bytes();
    let mut idx = 0usize;
    loop {
        while idx < bytes.len() && (bytes[idx] == b' ' || bytes[idx] == b'\t') {
            idx += 1;
        }
        if idx < bytes.len() && bytes[idx] == b'>' {
            idx += 1;
            continue;
        }
        break;
    }
    let prefix = &trimmed[..idx];
    let rest = &trimmed[idx..];
    if !rest.starts_with('|') || !rest.ends_with('|') || rest.len() < 2 {
        return None;
    }
    let body = &rest[1..rest.len() - 1];
    let mut pipes = vec![display_width(prefix)];
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut width = display_width(prefix) + 1;
    let mut chars = body.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            // 反斜杠自身也占显示宽度（源文本宽度与转义语义无关；
            // 漏计会让含 LaTeX `\alpha` 的表头整体低估，073-A2.3c 判例）
            cur.push(ch);
            width += display_width(&ch.to_string());
            if let Some(n) = chars.next() {
                cur.push(n);
                width += display_width(&n.to_string());
            }
            continue;
        }
        if ch == '|' {
            pipes.push(width);
            cells.push(std::mem::take(&mut cur));
            width += 1;
            continue;
        }
        cur.push(ch);
        width += display_width(&ch.to_string());
    }
    pipes.push(width);
    Some((pipes, cells))
}

fn is_delimiter(cells: &[String]) -> bool {
    !cells.is_empty()
        && cells.iter().all(|c| {
            let t = c.trim();
            !t.is_empty() && t.chars().all(|ch| ch == '-' || ch == ':') && t.contains('-')
        })
}

/// compact：管道两侧恰一个空格；`|  |` 的空单元格即一个空格。
fn compact_error(cell: &str) -> Option<&'static str> {
    if cell.is_empty() {
        return Some("管道两侧缺空格");
    }
    let left = cell.len() - cell.trim_start_matches([' ', '\t']).len();
    let right = cell.len() - cell.trim_end_matches([' ', '\t']).len();
    if left == 0 {
        Some("管道左侧缺空格")
    } else if left > 1 {
        Some("管道左侧多余空格")
    } else if right == 0 {
        Some("管道右侧缺空格")
    } else if right > 1 {
        Some("管道右侧多余空格")
    } else {
        None
    }
}

/// MD060：表格 compact（管道两侧恰一个空格）＋分隔行管道列与表头对齐
/// （`aligned_delimiter`，按显示宽度，CJK 记 2）。
fn check_md060(lines: &[&str], path: &str) -> Vec<Issue> {
    let mut issues = Vec::new();
    let mut fences = vec![false; lines.len()];
    let mut in_fence = false;
    let mut fence_char = ' ';
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            let ch = t.chars().next().unwrap_or('`');
            if !in_fence {
                in_fence = true;
                fence_char = ch;
            } else if ch == fence_char {
                in_fence = false;
            }
            fences[i] = true;
            continue;
        }
        fences[i] = in_fence;
    }
    let mut i = 0usize;
    while i + 1 < lines.len() {
        if fences[i] || fences[i + 1] {
            i += 1;
            continue;
        }
        let (hp, hc) = match row_cells(lines[i]) {
            Some(v) => v,
            None => {
                i += 1;
                continue;
            }
        };
        let (dp, dc) = match row_cells(lines[i + 1]) {
            Some(v) => v,
            None => {
                i += 1;
                continue;
            }
        };
        if hc.len() != dc.len() || hp.first() != dp.first() || !is_delimiter(&dc) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < lines.len() && !fences[j] {
            match row_cells(lines[j]) {
                Some((p, _)) if p.first() == hp.first() => j += 1,
                _ => break,
            }
        }
        // 特殊表格（含 HTML 标签）留给转换器 HTML 分支，不判。
        if lines[i..j].iter().any(|l| TAG_RE.is_match(l)) {
            i = j;
            continue;
        }
        for (k, line) in lines.iter().enumerate().take(j).skip(i) {
            let Some((_, cells)) = row_cells(line) else {
                continue;
            };
            for cell in &cells {
                if let Some(detail) = compact_error(cell) {
                    issues.push(Issue {
                        path: path.to_string(),
                        line: k + 1,
                        rule: "MD060".to_string(),
                        detail: detail.to_string(),
                    });
                    break;
                }
            }
        }
        // 与 markdownlint `aligned_delimiter` 同口径：只比**列间**管道的有效位置，
        // 首尾管道不计（md060.mjs 的 tableCellDivider 不含首尾；尾管道恒等于行宽，
        // 计入必误报，073-A2.3c 判例）。
        let hp_mid = &hp[1..hp.len().saturating_sub(1)];
        let dp_mid = &dp[1..dp.len().saturating_sub(1)];
        if hp_mid != dp_mid {
            issues.push(Issue {
                path: path.to_string(),
                line: i + 2,
                rule: "MD060".to_string(),
                detail: "分隔行管道未与表头对齐".to_string(),
            });
        }
        i = j;
    }
    issues
}

/// 本地链接目标缺失与锚点解析。
/// 返回 `(目标缺失, 锚点无法核验数, 锚点缺失清单)`；锚点缺失只报告不判红。
pub fn missing_links(md: &str, path: &str, root: &Path) -> (Vec<MissingLink>, usize, Vec<String>) {
    let mut out: Vec<MissingLink> = Vec::new();
    let mut anchors = 0usize;
    let mut anchors_missing: Vec<String> = Vec::new();
    let main_slug = Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .and_then(|s| s.split('.').next())
        .unwrap_or("")
        .to_string();
    let mut push = |letter: &str, slug: &str, link: String, anchors: &mut usize, anchors_missing: &mut Vec<String>| {
        let target = root.join("en").join(letter).join(format!("{slug}.md"));
        if !target.is_file() {
            out.push(MissingLink {
                source: path.to_string(),
                target: format!("{letter}/{slug}"),
                link,
            });
            return;
        }
        let Some(hash) = link.find('#') else {
            return;
        };
        let anchor = link[hash + 1..].trim_end_matches(')').trim_end_matches('"').to_string();
        if anchor.is_empty() {
            return;
        }
        if KNOWN_DEAD_ANCHORS.contains(&(slug, anchor.as_str())) {
            return;
        }
        match crate::checks::en_lint_anchor::resolve_cross_page(root, slug, None, &anchor) {
            crate::checks::en_lint_anchor::AnchorStatus::Resolved => {}
            crate::checks::en_lint_anchor::AnchorStatus::Missing => anchors_missing.push(format!("{slug}#{anchor}")),
            crate::checks::en_lint_anchor::AnchorStatus::Unverified => *anchors += 1,
        }
    };
    for caps in LINK_MD_RE.captures_iter(md) {
        let letter = caps.get(1).map_or("", |m| m.as_str());
        let slug = caps.get(2).map_or("", |m| m.as_str());
        let link = caps.get(0).map_or("", |m| m.as_str()).to_string();
        push(letter, slug, link, &mut anchors, &mut anchors_missing);
    }
    for caps in LINK_HREF_RE.captures_iter(md) {
        let letter = caps.get(1).map_or("", |m| m.as_str());
        let slug = caps.get(2).map_or("", |m| m.as_str());
        let link = caps.get(0).map_or("", |m| m.as_str()).to_string();
        push(letter, slug, link, &mut anchors, &mut anchors_missing);
    }
    // 绝对 URL 的 notes 链接先按 URL 里的条目 slug 归属；其 `#note-N` 不再算本件。
    let mut abs_spans: Vec<(usize, usize)> = Vec::new();
    for caps in NOTES_ABS_RE.captures_iter(md) {
        let Some(m) = caps.get(0) else { continue };
        abs_spans.push((m.start(), m.end()));
        let owner = caps.get(1).map_or("", |x| x.as_str());
        let r = caps.get(2).map_or("", |x| x.as_str());
        if !crate::checks::en_lint_anchor::notes_anchor_defined(root, owner, r) {
            anchors_missing.push(format!("{owner}#{r}"));
        }
    }
    for caps in NOTES_RE.captures_iter(md) {
        let Some(m) = caps.get(0) else { continue };
        if abs_spans.iter().any(|(s, e)| m.start() >= *s && m.end() <= *e) {
            continue;
        }
        let r = caps.get(1).map_or("", |x| x.as_str());
        if !crate::checks::en_lint_anchor::notes_anchor_defined(root, &main_slug, r) {
            anchors_missing.push(format!("{main_slug}#{r}"));
        }
    }
    out.sort_by(|a, b| (&a.target, &a.source, &a.link).cmp(&(&b.target, &b.source, &b.link)));
    out.dedup();
    anchors_missing.sort();
    anchors_missing.dedup();
    (out, anchors, anchors_missing)
}

/// 内存 md 的整件报告（写盘前复用；`path` 仅用于定位）。
pub fn lint_md(md: &str, path: &str, root: &Path, strict: bool) -> Report {
    let issues = check_text(md, path);
    let (missing, anchors_unverified, anchors_missing) = missing_links(md, path, root);
    let known = known_missing_set(root);
    let (known_missing, new_missing) = split_known(missing, &known);
    let pass = issues.is_empty() && (!strict || new_missing.is_empty()) && anchors_missing.is_empty();
    Report {
        files: 1,
        issues,
        missing: {
            let mut all = known_missing.clone();
            all.extend(new_missing.iter().cloned());
            all
        },
        known_missing,
        new_missing,
        anchors_unverified,
        anchors_missing,
        pass,
    }
}

/// 按 slug 汇总受影响 en 件（主件＋补充件），供 1.3 门内联调用。
/// 无件时返回 `status: skipped`，避免把“没有可查对象”误报成绿。
pub fn lint_slugs(root: &Path, slugs: &[String], strict: bool) -> serde_json::Value {
    let mut paths: Vec<String> = Vec::new();
    // 字母目录以实际落盘为准（不按 slug 首字符猜，18thGerman-preKant 等判例）。
    let letters: Vec<String> = std::fs::read_dir(root.join("en"))
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    for slug in slugs {
        for letter in &letters {
            let dir = root.join("en").join(letter);
            if dir.join(format!("{slug}.md")).is_file() {
                paths.push(format!("en/{letter}/{slug}.md"));
            }
            let prefix = format!("{slug}.");
            if let Ok(rd) = std::fs::read_dir(&dir) {
                for e in rd.flatten() {
                    let n = e.file_name().to_string_lossy().to_string();
                    if n.starts_with(&prefix) && n.ends_with(".md") {
                        paths.push(format!("en/{letter}/{n}"));
                    }
                }
            }
        }
    }
    paths.sort();
    paths.dedup();
    if paths.is_empty() {
        return json!({"status": "skipped", "files": 0, "issues": [], "missing": [], "pass": true});
    }
    let env = run(root, &paths, strict);
    // 与 run() 同一 pass 判据：issue、strict 下新缺失、已解析断锚（anchors_missing）任一命中即红。
    let failed = env.exit_code != EXIT_OK;
    let mut data = env.data;
    if let Some(obj) = data.as_object_mut() {
        obj.insert("status".to_string(), json!(if failed { "fail" } else { "pass" }));
    }
    data
}

/// 只读子命令：`sep check en-lint <路径>... [--strict]`。
pub fn run(root: &Path, paths: &[String], strict: bool) -> Envelope {
    if paths.is_empty() {
        return Envelope::new("check.en-lint", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT",
            "用法：sep check en-lint <路径>... [--strict]",
        )]);
    }
    let mut files = 0usize;
    let mut issues = Vec::new();
    let mut missing = Vec::new();
    let mut anchors = 0usize;
    let mut anchors_missing: Vec<String> = Vec::new();
    for p in paths {
        let fp = if Path::new(p).is_absolute() {
            Path::new(p).to_path_buf()
        } else {
            root.join(p)
        };
        let text = match std::fs::read_to_string(&fp) {
            Ok(v) => v,
            Err(err) => {
                return Envelope::new("check.en-lint", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_READ", format!("读 {p} 失败：{err}"))]);
            }
        };
        files += 1;
        issues.extend(check_text(&text, p));
        let (m, a, am) = missing_links(&text, p, root);
        missing.extend(m);
        anchors += a;
        anchors_missing.extend(am);
    }
    let known = known_missing_set(root);
    let (known_missing, new_missing) = split_known(missing, &known);
    let mut missing_all = known_missing.clone();
    missing_all.extend(new_missing.iter().cloned());
    let pass = issues.is_empty() && (!strict || new_missing.is_empty()) && anchors_missing.is_empty();
    Envelope::new("check.en-lint", if pass { EXIT_OK } else { EXIT_VIOLATION }).with_data(json!({
        "files": files,
        "issues": issues,
        "missing": missing_all,
        "known_missing": known_missing,
        "new_missing": new_missing,
        "anchors_unverified": anchors,
        "anchors_missing": anchors_missing,
        "strict": strict,
        "pass": pass,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_text_passes() {
        assert!(check_text("# T\n\n正文。\n\n* a\n\n* b\n", "x.md").is_empty());
    }

    #[test]
    fn md004_dash_list() {
        let issues = check_text("# T\n\n- a\n", "x.md");
        assert!(issues.iter().any(|i| i.rule == "MD004"), "{issues:?}");
    }

    #[test]
    fn md022_heading_needs_blank_lines() {
        let issues = check_text("前文\n# 标题\n正文\n", "x.md");
        assert_eq!(issues.iter().filter(|i| i.rule == "MD022").count(), 2, "{issues:?}");
    }

    #[test]
    fn md049_underscore_emphasis() {
        let issues = check_text("# T\n\n_强调_\n", "x.md");
        assert!(issues.iter().any(|i| i.rule == "MD049"), "{issues:?}");
    }

    #[test]
    fn underscore_in_code_and_word_not_flagged() {
        assert!(
            !check_text("# T\n\n`a_b_c` 与 snake_case\n", "x.md")
                .iter()
                .any(|i| i.rule == "MD049")
        );
    }

    #[test]
    fn md049_ignores_url_and_link_destination() {
        let md = "# T\n\nhttp://x.org/a_4_b/ 与 [x](http://y.org/c_5_d/)\n";
        assert!(!check_text(md, "x.md").iter().any(|i| i.rule == "MD049"));
    }

    #[test]
    fn md049_ignores_escaped_underscores_math_and_pipe_tables() {
        // 转义下划线（书名占位）、`\(…\)` 数学下标、管道表格内 `_` 均非强调
        let md = "# T\n\n* \\_\\_\\_\\_, 1882\n\n\\(\\alpha_1\\) 与 `_x_`\n\n\
                  | a | b |\n| --- | --- |\n| x\\_\\_ | y |\n\n\
                  [^note-3]: 2^{ℵ_{α}} = ℵ_{α+1}\n";
        let issues = check_text(md, "x.md");
        assert!(!issues.iter().any(|i| i.rule == "MD049"), "{issues:?}");
        // 真下划线强调仍判
        assert!(check_text("# T\n\n_强调_\n", "x.md").iter().any(|i| i.rule == "MD049"));
    }

    #[test]
    fn html_purity_outside_table() {
        let issues = check_text("# T\n\n正文 <gold> 结束\n", "x.md");
        assert!(issues.iter().any(|i| i.rule == "html-purity"), "{issues:?}");
        let ok = check_text("# T\n\n<table><tr><td><gold></td></tr></table>\n", "x.md");
        assert!(!ok.iter().any(|i| i.rule == "html-purity"), "{ok:?}");
    }

    /// A-06 回归：同一行后面的非白名单标签不得因首标签是白名单或首 `<` 非标签而漏判。
    #[test]
    fn html_purity_checks_every_tag_on_line() {
        let issues = check_text("# T\n\n正文 <sup>1</sup> 与 <gold> 结束\n", "x.md");
        assert!(issues.iter().any(|i| i.rule == "html-purity"), "{issues:?}");
        let issues = check_text("# T\n\na < b 与 <gold>\n", "x.md");
        assert!(issues.iter().any(|i| i.rule == "html-purity"), "{issues:?}");
        let ok = check_text("# T\n\n正文 <sup>1</sup> 与 <span>注</span> 结束\n", "x.md");
        assert!(!ok.iter().any(|i| i.rule == "html-purity"), "{ok:?}");
    }

    #[test]
    fn missing_and_anchor_links() {
        let tmp = std::env::temp_dir().join(format!("sep-en-lint-{}", std::process::id()));
        let _ = std::fs::create_dir_all(tmp.join("en/b"));
        std::fs::write(tmp.join("en/b/yes.md"), "# yes\n").unwrap();
        let md = "[a](../b/nope.md) [b](../b/yes.md#sec) [c](../b/yes.md)\n";
        let (missing, anchors, anchors_missing) = missing_links(md, "src.md", &tmp);
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].target, "b/nope");
        assert_eq!(anchors, 1);
        assert!(anchors_missing.is_empty(), "{anchors_missing:?}");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn fence_contents_ignored() {
        let issues = check_text("# T\n\n```md\n- a\n# h\n```\n\n正文\n", "x.md");
        assert!(issues.is_empty(), "{issues:?}");
    }

    #[test]
    fn lint_slugs_covers_main_and_supplements() {
        let tmp = std::env::temp_dir().join(format!("sep-en-lint-slug-{}", std::process::id()));
        let dir = tmp.join("en/a");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("x.md"), "# x\n\n正文\n").unwrap();
        std::fs::write(dir.join("x.sup.md"), "# x\n\n- 列表\n").unwrap();
        let data = lint_slugs(&tmp, &["x".to_string()], false);
        assert_eq!(data["files"], 2, "{data}");
        assert_eq!(data["status"], "fail", "{data}");
        assert_eq!(data["issues"][0]["rule"], "MD004", "{data}");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// A-02 回归：已解析跨页断锚（anchors_missing）必须使 lint_slugs 判 fail，与 run()/lint_md() 同判据。
    #[test]
    fn lint_slugs_fails_on_missing_anchor() {
        let tmp = std::env::temp_dir().join(format!("sep-en-lint-anchor-gate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("en/a")).unwrap();
        std::fs::create_dir_all(tmp.join("en/b")).unwrap();
        std::fs::create_dir_all(tmp.join("html/x")).unwrap();
        std::fs::write(tmp.join("en/a/s.md"), "# S\n\n链接 [x](../b/x.md#bad-anchor)\n").unwrap();
        std::fs::write(tmp.join("en/b/x.md"), "# X\n").unwrap();
        std::fs::write(
            tmp.join("html/x/index.html"),
            "<!-- BEGIN ARTICLE HTML --><h2 id=\"other\">Other</h2><!-- END ARTICLE HTML -->",
        )
        .unwrap();
        let data = lint_slugs(&tmp, &["s".to_string()], false);
        assert_eq!(data["status"], "fail", "{data}");
        let anchors = data["anchors_missing"].as_array().expect("anchors_missing");
        assert!(!anchors.is_empty(), "{data}");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn lint_slugs_skips_when_no_files() {
        let tmp = std::env::temp_dir().join(format!("sep-en-lint-none-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        let data = lint_slugs(&tmp, &["zzz".to_string()], false);
        assert_eq!(data["status"], "skipped", "{data}");
        assert_eq!(data["files"], 0, "{data}");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn md060_compact_table_passes() {
        let md = "| a | b |\n| - | - |\n| c | d |\n";
        assert!(!check_text(md, "x.md").iter().any(|i| i.rule == "MD060"));
    }

    #[test]
    fn md060_misaligned_delimiter() {
        let md = "| a | bb |\n| --- | --- |\n| c | d |\n";
        let issues = check_text(md, "x.md");
        assert!(issues.iter().any(|i| i.rule == "MD060" && i.line == 2), "{issues:?}");
    }

    #[test]
    fn md060_cjk_width_counts_two() {
        // 中文宽 4；分隔行管道须与表头管道对齐（CJK 记 2）。
        let bad = "| 中文 | b |\n| --- | --- |\n| c | d |\n";
        assert!(check_text(bad, "x.md").iter().any(|i| i.rule == "MD060"));
        let ok = "| 中文 | b |\n| ---- | - |\n| c | d |\n";
        assert!(!check_text(ok, "x.md").iter().any(|i| i.rule == "MD060"));
    }

    #[test]
    fn summary_index_is_exempt() {
        assert!(check_text("# A\n## B\n正文\n", "en/SUMMARY-en.md").is_empty());
    }

    #[test]
    fn md060_extra_space_flagged() {
        let md = "|  a  | b |\n| - | - |\n";
        assert!(check_text(md, "x.md").iter().any(|i| i.rule == "MD060"));
    }
}
