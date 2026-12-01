//! 1.2 转换器链：`html/` → `en/` 镜像（自 `tools/yuanwen.py` 迁移，分阶段）。
//!
//! 本阶段先迁块切分与跨块公式保护；行内转换、渲染、脚注、书目与写回随后。
//! 判据：与 Python 版 `extract_blocks_raw` 的块序列（type/attrs/inner）逐字段一致。

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub mod citations;
pub mod inline;
pub mod list;
pub mod notes;
pub mod patches;
pub mod render;
pub mod table;

static BLOCK_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)<(?P<tag>h1|h2|h3|h4|h5|h6|p|blockquote|table|ul|ol|dl|pre|div)\b(?P<attrs>[^>]*)>",
    )
    .unwrap()
});
static IMPLIED_END_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)</p\s*>|</li\s*>|</blockquote\s*>|<(?:p|div|ul|ol|dl|table|blockquote|pre|h[1-6])\b",
    )
    .unwrap()
});
static CROSS_MATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)(\\\[.*?\\\]|\\\(.*?\\\))").unwrap());
static CROSS_BLOCK_TAG_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)</?(?:p|div|table|ul|ol|blockquote|h[1-6]|dl|pre)\b").unwrap()
});
static CROSS_HEADING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<h[1-6]\b").unwrap());
static CROSS_BLOCK_COUNT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<(?:p|div|ul|ol|li|table|blockquote|dl|pre)\b").unwrap());
static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static SKIP_DIV_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\btoc\b").unwrap());
static ENV_SPAN_RE: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(
        r"\\begin\{(align\*?|aligned|gather\*?|gathered|multline\*?|equation\*?|eqnarray\*?|displaymath)\}[\s\S]*?\\end\{\1\}",
    )
    .unwrap()
});
static WS_RUN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[ \t\r\n\f\v]+").unwrap());
static DIV_CLOSE_TAIL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)</div>\s*$").unwrap());
static TITLE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<meta name="citation_title" content="([^"]*)""#).unwrap());
static AUTHOR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<meta name="citation_author" content="([^"]*)""#).unwrap());
static BLANK3_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n{3,}").unwrap());

#[derive(Debug, Clone, PartialEq)]
pub struct RawBlock {
    pub ty: String,
    pub attrs: String,
    pub inner: String,
}

impl RawBlock {
    pub fn to_json(&self) -> Value {
        json!({"type": self.ty, "attrs": self.attrs, "inner": self.inner})
    }
}

/// 裸排显示环境包 `$$`（ADR-0049 决策 6）：只包数学之外的裸环境。
#[allow(dead_code)]
pub fn wrap_naked_envs(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut display = false;
    let mut inline = false;
    let mut pos = 0usize;
    while pos < s.len() {
        let rest = &s[pos..];
        let ch = rest.chars().next().unwrap();
        if ch == '\n' {
            display = false;
            inline = false;
            out.push(ch);
            pos += ch.len_utf8();
            continue;
        }
        if rest.starts_with("$$") {
            display = !display;
            out.push_str("$$");
            pos += 2;
            continue;
        }
        if ch == '$' {
            inline = !inline;
            out.push('$');
            pos += 1;
            continue;
        }
        match ENV_SPAN_RE.find(rest) {
            Ok(Some(m)) if m.start() == 0 => {
                let span = m.as_str();
                if display || inline {
                    out.push_str(span);
                } else {
                    out.push_str("$$");
                    out.push_str(span);
                    out.push_str("$$");
                }
                pos += m.end();
                continue;
            }
            _ => {}
        }
        out.push(ch);
        pos += ch.len_utf8();
    }
    out
}

pub fn strip_closed_comments(region: &str) -> String {
    COMMENT_RE.replace_all(region, "").to_string()
}

/// 区域级跨块公式保护：含块级标签的公式整体换占位标记。
pub fn protect_cross_block_math(region: &str) -> (String, Vec<(String, String)>) {
    let mut stash: Vec<(String, String)> = Vec::new();
    let mut out = String::with_capacity(region.len());
    let mut last = 0usize;
    for cap in CROSS_MATH_RE.captures_iter(region) {
        let Some(m) = cap.get(0) else { continue };
        let inner = cap.get(1).map_or("", |x| x.as_str());
        let protect = CROSS_BLOCK_TAG_RE.is_match(inner)
            && !CROSS_HEADING_RE.is_match(inner)
            && CROSS_BLOCK_COUNT_RE.find_iter(inner).count() <= 2
            && inner.len() <= 4000;
        out.push_str(&region[last..m.start()]);
        if protect {
            let key = format!("\x00M{}\x00", stash.len());
            stash.push((key.clone(), inner.to_string()));
            out.push_str(&key);
        } else {
            out.push_str(m.as_str());
        }
        last = m.end();
    }
    out.push_str(&region[last..]);
    (out, stash)
}

#[allow(dead_code)]
pub fn restore_cross_block_math(text: &str, stash: &[(String, String)]) -> String {
    let mut out = text.to_string();
    for (key, inner) in stash {
        let mut v = WS_RUN_RE
            .replace_all(&crate::html_entities::unescape(inner), " ")
            .trim()
            .to_string();
        if v.starts_with("\\(") && v.ends_with("\\)") {
            v = format!("${}$", &v[2..v.len() - 2]);
        } else if v.starts_with("\\[") && v.ends_with("\\]") {
            v = format!("$${}$$", &v[2..v.len() - 2]);
        }
        out = out.replace(key, &v);
    }
    out
}

pub fn div_kind(attrs: &str) -> &'static str {
    let id = Regex::new(r#"id="([^"]*)""#).unwrap();
    let class = Regex::new(r#"class="([^"]*)""#).unwrap();
    let mut ident = String::new();
    if let Some(c) = id.captures(attrs)
        && let Some(m) = c.get(1)
    {
        ident.push_str(m.as_str());
    }
    ident.push(' ');
    if let Some(c) = class.captures(attrs)
        && let Some(m) = c.get(1)
    {
        ident.push_str(m.as_str());
    }
    if SKIP_DIV_RE.is_match(&ident) {
        return "skip";
    }
    let has = |pat: &str| Regex::new(pat).unwrap().is_match(&ident);
    if has(r"(?i)\bpubinfo\b") {
        return "pubinfo";
    }
    if has(r"(?i)\bpreamble\b") {
        return "preamble";
    }
    if has(r"(?i)\bbibliography\b") {
        return "bib-container";
    }
    if has(r"(?i)\bfigure\b") {
        return "figure";
    }
    "wrapper"
}

/// 与 `start` 处开标签配对的闭标签结束位置；找不到返回 `len(html)`。
pub fn find_close(html: &str, tag: &str, start: usize) -> usize {
    if tag.eq_ignore_ascii_case("p") {
        return IMPLIED_END_RE
            .find_at(html, start)
            .map_or(html.len(), |m| m.start());
    }
    let pat = format!(r"(?i)<(/?){}\b[^>]*>", regex::escape(tag));
    let re = Regex::new(&pat).unwrap();
    let mut depth = 1i32;
    for cap in re.captures_iter(&html[start..]) {
        let Some(m) = cap.get(0) else { continue };
        depth += if cap.get(1).is_some_and(|g| !g.as_str().is_empty()) {
            -1
        } else {
            1
        };
        if depth == 0 {
            return start + m.end();
        }
    }
    html.len()
}

/// 按块级标签切分 HTML → 原始块序列（inner 为未转换 HTML 片段）。
pub fn extract_blocks_raw(html: &str) -> Vec<RawBlock> {
    let mut blocks = Vec::new();
    let mut i = 0usize;
    let n = html.len();
    while i < n {
        let Some(m) = BLOCK_OPEN_RE.find_at(html, i) else {
            if !html[i..].trim().is_empty() {
                blocks.push(RawBlock {
                    ty: "p".into(),
                    attrs: String::new(),
                    inner: html[i..].to_string(),
                });
            }
            break;
        };
        let gap = &html[i..m.start()];
        if !gap.trim().is_empty() {
            blocks.push(RawBlock {
                ty: "p".into(),
                attrs: String::new(),
                inner: gap.to_string(),
            });
        }
        let caps = BLOCK_OPEN_RE.captures(&html[m.start()..]).unwrap();
        let tag = caps.name("tag").map_or("", |x| x.as_str()).to_lowercase();
        let attrs = caps.name("attrs").map_or("", |x| x.as_str()).to_string();
        if tag == "div" {
            let kind = div_kind(&attrs);
            if kind == "wrapper" {
                i = m.end();
                continue;
            }
            let end = find_close(html, "div", m.end());
            let inner = html[m.end()..end.min(n)].to_string();
            let inner = DIV_CLOSE_TAIL_RE.replace(&inner, "").to_string();
            if kind == "skip" {
                i = end;
                continue;
            }
            blocks.push(RawBlock {
                ty: kind.to_string(),
                attrs,
                inner,
            });
            i = end;
            continue;
        }
        let end = find_close(html, &tag, m.end());
        let mut end2 = end;
        let inner = html[m.end()..end.min(n)].to_string();
        let close_re = Regex::new(&format!(r"(?is)^</{}[^>]*>\s*", regex::escape(&tag))).unwrap();
        if let Some(cm) = close_re.find(&html[end..]) {
            end2 = end + cm.end();
        }
        let inner = Regex::new(&format!(r"(?is)</{}>\s*$", regex::escape(&tag)))
            .unwrap()
            .replace(&inner, "")
            .to_string();
        blocks.push(RawBlock {
            ty: tag,
            attrs,
            inner,
        });
        i = end2;
    }
    blocks
}

fn patched_index(root: &std::path::Path, slug: &str) -> Result<String, String> {
    let path = root.join("html").join(slug).join("index.html");
    let html =
        std::fs::read_to_string(&path).map_err(|e| format!("读 {} 失败: {e}", path.display()))?;
    let patches = patches::load(root)?;
    patches::apply(&patches, slug, html, "index.html")
}

fn article_and_stash(
    root: &std::path::Path,
    slug: &str,
) -> Result<(String, Vec<(String, String)>), String> {
    let html = patched_index(root, slug)?;
    let head = Regex::new(r"(?i)<!--\s*BEGIN ARTICLE HTML\s*-->").unwrap();
    let tail = Regex::new(r"(?i)<!--\s*END ARTICLE HTML\s*-->").unwrap();
    let article = match (head.find(&html), tail.find(&html)) {
        (Some(m), Some(e)) if m.end() <= e.start() => html[m.end()..e.start()].to_string(),
        _ => html.clone(),
    };
    let article = strip_closed_comments(&article);
    Ok(protect_cross_block_math(&article))
}

fn article_of(root: &std::path::Path, slug: &str) -> Result<String, String> {
    article_and_stash(root, slug).map(|(a, _)| a)
}

/// 调试／对照入口：输出某词条的原始块序列（不写盘）。
pub fn blocks(root: &std::path::Path, slug: &str) -> crate::Envelope {
    let article = match article_of(root, slug) {
        Ok(a) => a,
        Err(err) => {
            return crate::Envelope::new("convert.blocks", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_BLOCKS", err)]);
        }
    };
    let blocks: Vec<Value> = extract_blocks_raw(&article)
        .iter()
        .map(RawBlock::to_json)
        .collect();
    crate::Envelope::new("convert.blocks", crate::EXIT_OK)
        .with_data(json!({"slug": slug, "blocks": blocks}))
}

/// 调试／对照入口：对某词条第 N 块执行行内转换。
pub fn inline_block(root: &std::path::Path, slug: &str, index: usize) -> crate::Envelope {
    let article = match article_of(root, slug) {
        Ok(a) => a,
        Err(err) => {
            return crate::Envelope::new("convert.inline", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_INLINE", err)]);
        }
    };
    let blocks = extract_blocks_raw(&article);
    let Some(block) = blocks.get(index) else {
        return crate::Envelope::new("convert.inline", crate::EXIT_DATA_ERROR).with_errors(vec![
            crate::Diagnostic::error(
                "E_INLINE",
                format!("块序号 {index} 越界（共 {} 块）", blocks.len()),
            ),
        ]);
    };
    let text = inline::inline_to_md(&block.inner, Some(slug));
    crate::Envelope::new("convert.inline", crate::EXIT_OK).with_data(json!({
        "slug": slug,
        "index": index,
        "type": block.ty,
        "text": text,
    }))
}

/// 调试／对照入口：对全部块执行行内转换。
pub fn inline_all(root: &std::path::Path, slug: &str) -> crate::Envelope {
    let article = match article_of(root, slug) {
        Ok(a) => a,
        Err(err) => {
            return crate::Envelope::new("convert.inline-all", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_INLINE", err)]);
        }
    };
    let blocks = extract_blocks_raw(&article);
    let out: Vec<Value> = blocks
        .iter()
        .enumerate()
        .map(|(i, b)| {
            json!({
                "index": i,
                "type": b.ty,
                "text": inline::inline_to_md(&b.inner, Some(slug)),
            })
        })
        .collect();
    crate::Envelope::new("convert.inline-all", crate::EXIT_OK)
        .with_data(json!({"slug": slug, "blocks": out}))
}

/// 调试／对照入口：块渲染为 Markdown（不写盘）。
pub fn render_slug(root: &std::path::Path, slug: &str) -> crate::Envelope {
    let article = match article_of(root, slug) {
        Ok(a) => a,
        Err(err) => {
            return crate::Envelope::new("convert.render", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_RENDER", err)]);
        }
    };
    let blocks = extract_blocks_raw(&article);
    let mut ctx = render::Ctx::new(slug);
    render::render_blocks(&blocks, &mut ctx, false);
    let md = ctx.out.join("\n").trim().to_string();
    crate::Envelope::new("convert.render", crate::EXIT_OK)
        .with_data(json!({"slug": slug, "markdown": md}))
}

/// 调试／对照入口：notes.html → 脚注定义列表（不写盘）。
pub fn notes_slug(root: &std::path::Path, slug: &str) -> crate::Envelope {
    let path = root.join("html").join(slug).join("notes.html");
    let html = match std::fs::read_to_string(&path) {
        Ok(h) => h,
        Err(err) => {
            return crate::Envelope::new("convert.notes", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error(
                    "E_NOTES",
                    format!("读 {} 失败: {err}", path.display()),
                )]);
        }
    };
    let patches = match patches::load(root) {
        Ok(p) => p,
        Err(err) => {
            return crate::Envelope::new("convert.notes", crate::EXIT_DATA_ERROR)
                .with_errors(vec![crate::Diagnostic::error("E_NOTES", err)]);
        }
    };
    let html = match patches::apply(&patches, slug, html, "notes.html") {
        Ok(h) => h,
        Err(err) => {
            return crate::Envelope::new("convert.notes", crate::EXIT_DATA_ERROR)
                .with_errors(vec![crate::Diagnostic::error("E_NOTES", err)]);
        }
    };
    let defs = notes::convert_notes(&html, slug);
    crate::Envelope::new("convert.notes", crate::EXIT_OK)
        .with_data(json!({"slug": slug, "defs": defs}))
}

/// 调试／对照入口：正文引用建键与链接（不写盘）。
pub fn citations_slug(root: &std::path::Path, slug: &str) -> crate::Envelope {
    let article = match article_of(root, slug) {
        Ok(a) => a,
        Err(err) => {
            return crate::Envelope::new("convert.citations", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_CITE", err)]);
        }
    };
    let blocks = extract_blocks_raw(&article);
    let mut ctx = render::Ctx::new(slug);
    render::render_blocks(&blocks, &mut ctx, false);
    let md = ctx.out.join("\n").trim().to_string();
    let keys = citations::build_cite_keys(&ctx.bib_entries, Some(slug), true);
    let (linked, markers, _used) = citations::link_citations(&md, &keys);
    let key_rows: Vec<Value> = keys
        .iter()
        .map(|k| json!({"key": k.key, "text": k.text}))
        .collect();
    crate::Envelope::new("convert.citations", crate::EXIT_OK).with_data(json!({
        "slug": slug,
        "markdown": linked,
        "cite_markers": markers,
        "cite_defs": keys.len(),
        "keys": key_rows,
    }))
}

fn drop_duplicate_h1(md: &str) -> String {
    let lines: Vec<&str> = md.split('\n').collect();
    let mut fence = false;
    let mut idx: Vec<usize> = Vec::new();
    let mut texts: Vec<String> = Vec::new();
    for (i, ln) in lines.iter().enumerate() {
        if ln.trim_start().starts_with("```") {
            fence = !fence;
            continue;
        }
        if !fence && ln.starts_with("# ") {
            idx.push(i);
            texts.push(ln[2..].trim().to_string());
        }
    }
    if idx.len() > 1 && texts.iter().collect::<std::collections::HashSet<_>>().len() == 1 {
        let mut drop: std::collections::HashSet<usize> = idx[1..].iter().copied().collect();
        for &i in &idx[1..] {
            if i + 1 < lines.len() && lines[i + 1].is_empty() {
                drop.insert(i + 1);
            } else if i > 0 && lines[i - 1].is_empty() && !idx.contains(&(i - 1)) {
                drop.insert(i - 1);
            }
        }
        return lines
            .iter()
            .enumerate()
            .filter(|(i, _)| !drop.contains(i))
            .map(|(_, l)| *l)
            .collect::<Vec<_>>()
            .join("\n");
    }
    md.to_string()
}

/// 完整词条转换（dry-run 默认；`write=true` 写 `en/<letter>/<slug>.md`）。
pub fn entry_slug(root: &std::path::Path, slug: &str, write: bool) -> crate::Envelope {
    let (article, stash) = match article_and_stash(root, slug) {
        Ok(v) => v,
        Err(err) => {
            return crate::Envelope::new("convert.entry", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_ENTRY", err)]);
        }
    };
    let html = match patched_index(root, slug) {
        Ok(h) => h,
        Err(err) => {
            return crate::Envelope::new("convert.entry", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_ENTRY", err)]);
        }
    };
    let blocks = extract_blocks_raw(&article);
    let mut ctx = render::Ctx::new(slug);
    render::render_blocks(&blocks, &mut ctx, false);
    let mut md = ctx.out.join("\n").trim().to_string();
    if !md.starts_with("# ") {
        let title = TITLE_RE
            .captures(&html)
            .and_then(|c| c.get(1).map(|m| crate::html_entities::unescape(m.as_str())))
            .unwrap_or_else(|| slug.to_string());
        md = format!("# {title}\n\n{md}");
    }
    md = drop_duplicate_h1(&md);
    let authors: Vec<String> = AUTHOR_RE
        .captures_iter(&html)
        .filter_map(|c| c.get(1))
        .map(|m| crate::html_entities::unescape(m.as_str()))
        .filter(|a| !a.trim().is_empty())
        .collect();
    if !authors.is_empty()
        && let Some(pos) = md.find("\n\n")
    {
        md = format!(
            "{}\n\n*{}*\n\n{}",
            &md[..pos],
            authors.join(", "),
            &md[pos + 2..]
        );
    }
    let notes_path = root.join("html").join(slug).join("notes.html");
    let mut note_defs: Vec<String> = Vec::new();
    if notes_path.exists() {
        let notes_html = match std::fs::read_to_string(&notes_path) {
            Ok(h) => h,
            Err(err) => {
                return crate::Envelope::new("convert.entry", crate::EXIT_INPUT_MISSING)
                    .with_errors(vec![crate::Diagnostic::error(
                        "E_ENTRY",
                        format!("读 {} 失败: {err}", notes_path.display()),
                    )]);
            }
        };
        let patches = match patches::load(root) {
            Ok(p) => p,
            Err(err) => {
                return crate::Envelope::new("convert.entry", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![crate::Diagnostic::error("E_ENTRY", err)]);
            }
        };
        let notes_html = match patches::apply(&patches, slug, notes_html, "notes.html") {
            Ok(h) => h,
            Err(err) => {
                return crate::Envelope::new("convert.entry", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![crate::Diagnostic::error("E_ENTRY", err)]);
            }
        };
        note_defs = notes::convert_notes(&notes_html, slug);
        if !note_defs.is_empty() {
            md.push_str("\n\n## Notes（原文脚注）\n\n");
            md.push_str(&note_defs.join("\n\n"));
        }
    }
    let keys = citations::build_cite_keys(&ctx.bib_entries, Some(slug), true);
    let mut cite_markers = 0usize;
    if !keys.is_empty() {
        let (linked, markers, _used) = citations::link_citations(&md, &keys);
        md = linked;
        cite_markers = markers;
        md.push_str("\n\n");
        md.push_str(
            &keys
                .iter()
                .map(|k| format!("[^{}]: {}", k.key, k.text))
                .collect::<Vec<_>>()
                .join("\n\n"),
        );
    }
    md = restore_cross_block_math(&md, &stash);
    md = BLANK3_RE.replace_all(&md, "\n\n").to_string();
    let leak: Vec<char> = ['\x00', '\x07', '\x14', '\x15', '\x1b']
        .into_iter()
        .filter(|c| md.contains(*c))
        .collect();
    if !leak.is_empty() {
        return crate::Envelope::new("convert.entry", crate::EXIT_DATA_ERROR).with_errors(vec![
            crate::Diagnostic::error(
                "E_ENTRY",
                format!("md 哨兵泄漏 {leak:?}（内部占位未还原，禁写盘）"),
            ),
        ]);
    }
    let mut written = false;
    if write {
        let letter = slug.chars().next().map_or("1", |c| if c.is_ascii_alphabetic() { &slug[..1] } else { "1" });
        let dir = root.join("en").join(letter);
        if let Err(err) = std::fs::create_dir_all(&dir) {
            return crate::Envelope::new("convert.entry", crate::EXIT_DATA_ERROR).with_errors(vec![
                crate::Diagnostic::error("E_ENTRY", format!("建 {} 失败: {err}", dir.display())),
            ]);
        }
        let path = dir.join(format!("{slug}.md"));
        let body = format!("{md}\n");
        if let Err(err) = std::fs::write(&path, &body) {
            return crate::Envelope::new("convert.entry", crate::EXIT_DATA_ERROR).with_errors(vec![
                crate::Diagnostic::error("E_ENTRY", format!("写 {} 失败: {err}", path.display())),
            ]);
        }
        written = true;
    }
    crate::Envelope::new("convert.entry", crate::EXIT_OK).with_data(json!({
        "slug": slug,
        "markdown": md,
        "cite_markers": cite_markers,
        "cite_defs": keys.len(),
        "notes": note_defs.len(),
        "written": written,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn div_wrapper_is_transparent_and_skip_drops() {
        let html = r#"<div class="toc">skip</div><div><p>keep</p></div><p>tail"#;
        let blocks = extract_blocks_raw(html);
        assert_eq!(blocks.len(), 3, "{blocks:?}");
        assert_eq!(blocks[0].ty, "p");
        assert_eq!(blocks[0].inner, "keep");
        assert_eq!(blocks[1].inner, "</div>");
        assert_eq!(blocks[2].ty, "p");
        assert_eq!(blocks[2].inner, "tail");
    }

    #[test]
    fn p_implied_end_stops_before_next_block() {
        let html = "<p>one<p>two";
        let blocks = extract_blocks_raw(html);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].inner, "one");
        assert_eq!(blocks[1].inner, "two");
    }

    #[test]
    fn cross_block_math_is_stashed_and_restored() {
        let region = r"<p>before \(a <div>b</div> c\) after</p>";
        let (protected, stash) = protect_cross_block_math(region);
        assert_eq!(stash.len(), 1);
        assert!(protected.contains("\x00M0\x00"));
        let restored = restore_cross_block_math(&protected, &stash);
        assert!(restored.contains("$a <div>b</div> c$"));
    }

    #[test]
    fn naked_env_is_wrapped_only_outside_math() {
        let env = r"\begin{align}a\end{align}";
        assert_eq!(wrap_naked_envs(env), format!("$${env}$$"));
        assert_eq!(wrap_naked_envs(&format!("$${env}$$")), format!("$${env}$$"));
    }
}
