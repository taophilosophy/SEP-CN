//! 1.2 转换器链：`html/` → `en/` 镜像（自 `tools/yuanwen.py` 迁移，分阶段）。
//!
//! 本阶段先迁块切分与跨块公式保护；行内转换、渲染、脚注、书目与写回随后。
//! 判据：与 Python 版 `extract_blocks_raw` 的块序列（type/attrs/inner）逐字段一致。

use fancy_regex::Regex as FancyRegex;
use rayon::prelude::*;
use regex::Regex;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::LazyLock;

pub mod citations;
pub mod inline;
pub mod list;
pub mod macros;
pub mod normalize;
pub mod notes;
pub mod patches;
pub mod pycompat;
pub mod render;
pub mod table;

static BLOCK_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)<(?P<tag>h1|h2|h3|h4|h5|h6|p|blockquote|table|ul|ol|dl|pre|div)\b(?P<attrs>[^>]*)>").unwrap()
});
static IMPLIED_END_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)</p\s*>|</li\s*>|</blockquote\s*>|<(?:p|div|ul|ol|dl|table|blockquote|pre|h[1-6])\b").unwrap()
});
static CROSS_BLOCK_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)</?(?:p|div|table|ul|ol|blockquote|h[1-6]|dl|pre)\b").unwrap());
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
static DIV_CLOSE_TAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)</div>\s*$").unwrap());
static TITLE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<meta name="citation_title" content="([^"]*)""#).unwrap());
static AUTHOR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<meta name="citation_author" content="([^"]*)""#).unwrap());
static BLANK3_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n{3,}").unwrap());
static SUPP_REF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\^(note-[^\]\s]+)\]").unwrap());
static DEF_KEY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\^(note-[^\]]+)\]:").unwrap());
static LOCAL_ENTRY_LINK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\]\(\.\./([a-z0-9])/([A-Za-z0-9_-]+)\.md\)").unwrap());

/// Related Entries 等交叉引用先生成本地 `../<letter>/<slug>.md`；
/// 本地目标不存在的只登记缺失（不回退外链、不静默），供报告与阶段门禁。
fn missing_entry_links(md: &str, root: &std::path::Path) -> Vec<String> {
    let mut out = Vec::new();
    for caps in LOCAL_ENTRY_LINK_RE.captures_iter(md) {
        let letter = caps.get(1).map_or("", |m| m.as_str());
        let slug = caps.get(2).map_or("", |m| m.as_str());
        let target = root.join("en").join(letter).join(format!("{slug}.md"));
        if !target.is_file() {
            out.push(format!("{letter}/{slug}"));
        }
    }
    out.sort();
    out.dedup();
    out
}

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
        if rest.starts_with("\\begin{")
            && let Ok(Some(m)) = ENV_SPAN_RE.find(rest)
            && m.start() == 0
        {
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
    for (start, end) in macros::math_spans(region, false) {
        let inner = &region[start..end];
        out.push_str(&region[last..start]);
        let protect = CROSS_BLOCK_TAG_RE.is_match(inner)
            && !CROSS_HEADING_RE.is_match(inner)
            && CROSS_BLOCK_COUNT_RE.find_iter(inner).count() <= 2
            && inner.len() <= 4000;
        if protect {
            let key = format!("\x00M{}\x00", stash.len());
            stash.push((key.clone(), inner.to_string()));
            out.push_str(&key);
        } else {
            out.push_str(inner);
        }
        last = end;
    }
    out.push_str(&region[last..]);
    (out, stash)
}

pub fn restore_cross_block_math(text: &str, stash: &[(String, String)]) -> String {
    let mut out = text.to_string();
    for (key, inner) in stash {
        let mut v = WS_RUN_RE
            .replace_all(&crate::html_entities::unescape(inner), " ")
            .trim()
            .to_string();
        if v.starts_with("\\(") && v.ends_with("\\)") {
            let expanded = macros::expand_active(&v[2..v.len() - 2]);
            v = format!("${}$", inline::trim_math_boundary_ws(&expanded));
        } else if v.starts_with("\\[") && v.ends_with("\\]") {
            v = format!("$${}$$", macros::expand_active(&v[2..v.len() - 2]));
        }
        out = out.replace(key, &v);
    }
    macros::normalize_prooftree(&out)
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
        return IMPLIED_END_RE.find_at(html, start).map_or(html.len(), |m| m.start());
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
        blocks.push(RawBlock { ty: tag, attrs, inner });
        i = end2;
    }
    blocks
}

fn patched_index(root: &std::path::Path, slug: &str) -> Result<String, String> {
    let path = root.join("html").join(slug).join("index.html");
    let html = std::fs::read_to_string(&path).map_err(|e| format!("读 {} 失败: {e}", path.display()))?;
    let patches = patches::load(root)?;
    patches::apply(&patches, slug, html, "index.html")
}

fn article_from_html(html: &str) -> Result<(String, Vec<(String, String)>), String> {
    let head = Regex::new(r"(?i)<!--\s*BEGIN ARTICLE HTML\s*-->").unwrap();
    let tail = Regex::new(r"(?i)<!--\s*END ARTICLE HTML\s*-->").unwrap();
    let m = head
        .find(html)
        .ok_or_else(|| "HTML 缺 <!-- BEGIN ARTICLE HTML --> 标记".to_string())?;
    let e = tail
        .find(html)
        .ok_or_else(|| "HTML 缺 <!-- END ARTICLE HTML --> 标记".to_string())?;
    if m.end() > e.start() {
        return Err("HTML 的 BEGIN/END ARTICLE HTML 标记顺序逆序".to_string());
    }
    let article = strip_closed_comments(&html[m.end()..e.start()]);
    Ok(protect_cross_block_math(&article))
}

fn article_and_stash(root: &std::path::Path, slug: &str) -> Result<(String, Vec<(String, String)>), String> {
    // 上游 local.js 宏表按词条生效（生产入口与调试入口共用；补充材料沿用主 slug）。
    macros::set_active(macros::load(root, slug));
    let html = patched_index(root, slug)?;
    article_from_html(&html)
}

fn article_of(root: &std::path::Path, slug: &str) -> Result<String, String> {
    article_and_stash(root, slug).map(|(a, _)| a)
}

/// 调试／对照入口：输出某词条的原始块序列（不写盘）。
fn invalid_slug_envelope(command: &str, slug: &str) -> crate::Envelope {
    crate::Envelope::new(command, crate::EXIT_INPUT_MISSING).with_errors(vec![crate::Diagnostic::error(
        "E_SLUG",
        format!("非法 slug: {slug:?}（仅 ASCII 字母数字、-、_，非空且不以 - 开头）"),
    )])
}

pub fn blocks(root: &std::path::Path, slug: &str) -> crate::Envelope {
    if !crate::slug::is_valid(slug) {
        return invalid_slug_envelope("convert.blocks", slug);
    }
    let article = match article_of(root, slug) {
        Ok(a) => a,
        Err(err) => {
            return crate::Envelope::new("convert.blocks", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_BLOCKS", err)]);
        }
    };
    let blocks: Vec<Value> = extract_blocks_raw(&article).iter().map(RawBlock::to_json).collect();
    crate::Envelope::new("convert.blocks", crate::EXIT_OK).with_data(json!({"slug": slug, "blocks": blocks}))
}

/// 调试／对照入口：对某词条第 N 块执行行内转换。
pub fn inline_block(root: &std::path::Path, slug: &str, index: usize) -> crate::Envelope {
    if !crate::slug::is_valid(slug) {
        return invalid_slug_envelope("convert.inline", slug);
    }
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
            crate::Diagnostic::error("E_INLINE", format!("块序号 {index} 越界（共 {} 块）", blocks.len())),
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
    if !crate::slug::is_valid(slug) {
        return invalid_slug_envelope("convert.inline-all", slug);
    }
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
    crate::Envelope::new("convert.inline-all", crate::EXIT_OK).with_data(json!({"slug": slug, "blocks": out}))
}

/// 调试／对照入口：块渲染为 Markdown（不写盘）。
pub fn render_slug(root: &std::path::Path, slug: &str) -> crate::Envelope {
    if !crate::slug::is_valid(slug) {
        return invalid_slug_envelope("convert.render", slug);
    }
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
    crate::Envelope::new("convert.render", crate::EXIT_OK).with_data(json!({"slug": slug, "markdown": md}))
}

/// 调试／对照入口：notes.html → 脚注定义列表（不写盘）。
pub fn notes_slug(root: &std::path::Path, slug: &str) -> crate::Envelope {
    if !crate::slug::is_valid(slug) {
        return invalid_slug_envelope("convert.notes", slug);
    }
    let path = root.join("html").join(slug).join("notes.html");
    let html = match std::fs::read_to_string(&path) {
        Ok(h) => h,
        Err(err) => {
            return crate::Envelope::new("convert.notes", crate::EXIT_INPUT_MISSING).with_errors(vec![
                crate::Diagnostic::error("E_NOTES", format!("读 {} 失败: {err}", path.display())),
            ]);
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
    crate::Envelope::new("convert.notes", crate::EXIT_OK).with_data(json!({"slug": slug, "defs": defs}))
}

/// 调试／对照入口：正文引用建键与链接（不写盘）。
pub fn citations_slug(root: &std::path::Path, slug: &str) -> crate::Envelope {
    if !crate::slug::is_valid(slug) {
        return invalid_slug_envelope("convert.citations", slug);
    }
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
    let key_rows: Vec<Value> = keys.iter().map(|k| json!({"key": k.key, "text": k.text})).collect();
    crate::Envelope::new("convert.citations", crate::EXIT_OK).with_data(json!({
        "slug": slug,
        "markdown": linked,
        "cite_markers": markers,
        "cite_defs": keys.len(),
        "keys": key_rows,
    }))
}

/// 补充材料 HTML → Markdown（`convert_supplement`）。
pub fn convert_supplement(html: &str, slug: &str, base: &str) -> Result<String, String> {
    // 补充件容差（2026-12-31）：部分上游补充材料（vita.html 等）整页无 ARTICLE 标记，
    // 整页即正文（与 fidelity 的 `supplement_html_text` 同口径：缺标记时取全文）。
    // 只有两标记全无才走容差；有 BEGIN 缺 END、逆序等坏标记仍按标记非法硬错。
    let (article, stash) = match article_from_html(html) {
        Ok(x) => x,
        Err(err) => {
            let head = Regex::new(r"(?i)<!--\s*BEGIN ARTICLE HTML\s*-->").unwrap();
            let tail = Regex::new(r"(?i)<!--\s*END ARTICLE HTML\s*-->").unwrap();
            if head.is_match(html) || tail.is_match(html) {
                return Err(err);
            }
            if html.trim().is_empty() {
                return Err("补充件为空且缺 <!-- BEGIN ARTICLE HTML --> 标记".to_string());
            }
            protect_cross_block_math(&strip_closed_comments(html))
        }
    };
    let mut ctx = render::Ctx::new(slug);
    render::render_blocks(&extract_blocks_raw(&article), &mut ctx, false);
    let text = restore_cross_block_math(&format!("{}\n", ctx.out.join("\n").trim()), &stash);
    Ok(format!(
        "# {slug} — {base}（supplement）\n\n> （《{slug}》词条补充材料，源：plato.stanford.edu/entries/{slug}/{base}.html）\n\n{text}"
    ))
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// `prepare_baseline_update`：嵌套记录免抖动（仅 `converted_at` 变化视为未变），
/// 返回需原子替换的新文本；不改盘。
fn prepare_baseline_update(root: &std::path::Path, slug: &str, patch: &Value) -> Result<Option<String>, String> {
    let path = root.join("baseline").join("entries.json");
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut base: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let Some(entries) = base.get_mut("entries").and_then(|x| x.as_array_mut()) else {
        return Err("entries.json 缺 entries".to_string());
    };
    let Some(rec) = entries
        .iter_mut()
        .find(|r| r.get("slug").and_then(|x| x.as_str()) == Some(slug))
    else {
        return Err(format!("entries.json 无 {slug}"));
    };
    let mut changed = false;
    if let Some(obj) = patch.as_object() {
        for (k, v) in obj {
            if let (Some(old), Some(new)) = (rec.get(k).and_then(|x| x.as_object()), v.as_object()) {
                let mut old_wo = old.clone();
                let mut new_wo = new.clone();
                old_wo.remove("converted_at");
                new_wo.remove("converted_at");
                if old_wo != new_wo {
                    rec[k] = v.clone();
                    changed = true;
                }
            } else if rec.get(k) != Some(v) {
                rec[k] = v.clone();
                changed = true;
            }
        }
    }
    if changed {
        base["updated_at"] = json!(crate::summary_sync::utcnow_iso());
        let data = serde_json::to_string_pretty(&base).map_err(|e| e.to_string())?;
        return Ok(Some(data));
    }
    Ok(None)
}

enum NewContent {
    Bytes(Vec<u8>),
    CopyFrom(PathBuf),
}

struct FilePlan {
    target: PathBuf,
    content: NewContent,
}

fn tmp_sibling(path: &std::path::Path, suffix: &str, seq: u64) -> PathBuf {
    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("file");
    let dir = path.parent().unwrap_or_else(|| std::path::Path::new("."));
    dir.join(format!(".{name}.{}.{seq}.{suffix}", std::process::id()))
}

/// 事务式落盘：先写全部临时文件，再备份既有目标，最后统一 rename 提交；
/// 任一步失败回滚到调用前状态并清理临时文件。删件以“先备份、成功后弃备份”实现。
fn commit_files(plans: &[FilePlan], removals: &[PathBuf]) -> Result<(), String> {
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let next = || SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut staged: Vec<(PathBuf, PathBuf)> = Vec::new();
    let cleanup_staged = |staged: &[(PathBuf, PathBuf)]| {
        for (tmp, _) in staged {
            let _ = std::fs::remove_file(tmp);
        }
    };
    let restore_backups = |backups: &[(PathBuf, PathBuf)]| {
        for (orig, bak) in backups.iter().rev() {
            let _ = std::fs::rename(bak, orig);
        }
    };

    for plan in plans {
        if let Some(parent) = plan.target.parent()
            && let Err(e) = std::fs::create_dir_all(parent)
        {
            cleanup_staged(&staged);
            return Err(format!("建 {} 失败：{e}", parent.display()));
        }
        let tmp = tmp_sibling(&plan.target, "tmp", next());
        let res = match &plan.content {
            NewContent::Bytes(bytes) => std::fs::write(&tmp, bytes),
            NewContent::CopyFrom(src) => std::fs::copy(src, &tmp).map(|_| ()),
        };
        if let Err(e) = res {
            let _ = std::fs::remove_file(&tmp);
            cleanup_staged(&staged);
            return Err(format!("写临时文件 {} 失败：{e}", tmp.display()));
        }
        staged.push((tmp, plan.target.clone()));
    }

    let mut targets: Vec<PathBuf> = plans.iter().map(|p| p.target.clone()).collect();
    targets.extend(removals.iter().cloned());
    targets.sort();
    targets.dedup();
    for target in &targets {
        if target.exists() && !target.is_file() {
            cleanup_staged(&staged);
            return Err(format!("目标不是普通文件，拒绝替换：{}", target.display()));
        }
    }
    let mut backups: Vec<(PathBuf, PathBuf)> = Vec::new();
    for target in &targets {
        if target.exists() {
            let bak = tmp_sibling(target, "bak", next());
            if let Err(e) = std::fs::rename(target, &bak) {
                restore_backups(&backups);
                cleanup_staged(&staged);
                return Err(format!("备份 {} 失败：{e}", target.display()));
            }
            backups.push((target.clone(), bak));
        }
    }

    let mut placed: Vec<PathBuf> = Vec::new();
    for (tmp, target) in &staged {
        if let Err(e) = std::fs::rename(tmp, target) {
            for p in &placed {
                let _ = std::fs::remove_file(p);
            }
            restore_backups(&backups);
            cleanup_staged(&staged);
            return Err(format!("替换 {} 失败：{e}", target.display()));
        }
        placed.push(target.clone());
    }
    for (_, bak) in &backups {
        let _ = std::fs::remove_file(bak);
    }
    Ok(())
}

pub(crate) fn drop_duplicate_h1(md: &str) -> String {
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
pub fn entry_slug(root: &std::path::Path, slug: &str, write: bool, normalize_md: bool) -> crate::Envelope {
    if !crate::slug::is_valid(slug) {
        return invalid_slug_envelope("convert.entry", slug);
    }
    let _local_scope = inline::enter_local_entries(root);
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
    let patches = match patches::load(root) {
        Ok(p) => p,
        Err(err) => {
            return crate::Envelope::new("convert.entry", crate::EXIT_DATA_ERROR)
                .with_errors(vec![crate::Diagnostic::error("E_ENTRY", err)]);
        }
    };
    let mut ctx = render::Ctx::new(slug);
    if normalize_md {
        table::set_special_tables_html(true);
        inline::set_supsub_html(true);
    }
    render::render_blocks(&blocks, &mut ctx, false);
    if normalize_md {
        table::set_special_tables_html(false);
        inline::set_supsub_html(false);
    }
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
        md = format!("{}\n\n*{}*\n\n{}", &md[..pos], authors.join(", "), &md[pos + 2..]);
    }
    let notes_path = root.join("html").join(slug).join("notes.html");
    let mut note_defs: Vec<String> = Vec::new();
    let mut note_anchor_map: HashMap<String, u32> = HashMap::new();
    if notes_path.exists() {
        let notes_html = match std::fs::read_to_string(&notes_path) {
            Ok(h) => h,
            Err(err) => {
                return crate::Envelope::new("convert.entry", crate::EXIT_INPUT_MISSING).with_errors(vec![
                    crate::Diagnostic::error("E_ENTRY", format!("读 {} 失败: {err}", notes_path.display())),
                ]);
            }
        };
        let notes_html = match patches::apply(&patches, slug, notes_html, "notes.html") {
            Ok(h) => h,
            Err(err) => {
                return crate::Envelope::new("convert.entry", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![crate::Diagnostic::error("E_ENTRY", err)]);
            }
        };
        if normalize_md {
            table::set_special_tables_html(true);
            inline::set_supsub_html(true);
        }
        note_anchor_map = notes::anchor_footnote_map(&notes_html);
        note_defs = notes::convert_notes(&notes_html, slug);
        if normalize_md {
            table::set_special_tables_html(false);
            inline::set_supsub_html(false);
        }
        if !note_defs.is_empty() {
            md.push_str("\n\n## Notes（原文脚注）\n\n");
            md.push_str(&note_defs.join("\n\n"));
        }
    }
    let letter = slug.chars().next().map_or("1".to_string(), |c| {
        if c.is_ascii_alphabetic() {
            slug[..1].to_string()
        } else {
            "1".to_string()
        }
    });
    let mut supplements: Vec<Value> = Vec::new();
    let mut supp_files: Vec<String> = Vec::new();
    let mut supp_writes: Vec<(String, String)> = Vec::new();
    let mut missing_links: Vec<String> = Vec::new();
    let src_dir = root.join("html").join(slug);
    if let Ok(rd) = std::fs::read_dir(&src_dir) {
        let mut files: Vec<String> = rd
            .filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|f| f.ends_with(".html") && f != "index.html" && f != "notes.html")
            .collect();
        files.sort();
        for fname in files {
            let base = &fname[..fname.len() - 5];
            let shtml = match std::fs::read_to_string(src_dir.join(&fname)) {
                Ok(h) => h,
                Err(err) => {
                    return crate::Envelope::new("convert.entry", crate::EXIT_INPUT_MISSING).with_errors(vec![
                        crate::Diagnostic::error(
                            "E_ENTRY",
                            format!("读 {} 失败: {err}", src_dir.join(&fname).display()),
                        ),
                    ]);
                }
            };
            let shtml = match patches::apply(&patches, slug, shtml, &fname) {
                Ok(h) => h,
                Err(err) => {
                    return crate::Envelope::new("convert.entry", crate::EXIT_DATA_ERROR)
                        .with_errors(vec![crate::Diagnostic::error("E_ENTRY", err)]);
                }
            };
            let supp_res = if normalize_md {
                // 补充分节同样保留特殊表格 HTML / sub-sup HTML；此处只影响本次调用线程。
                table::set_special_tables_html(true);
                inline::set_supsub_html(true);
                let out = convert_supplement(&shtml, slug, base);
                table::set_special_tables_html(false);
                inline::set_supsub_html(false);
                out
            } else {
                convert_supplement(&shtml, slug, base)
            };
            let mut sp = match supp_res {
                Ok(v) => v,
                Err(err) => {
                    return crate::Envelope::new("convert.entry", crate::EXIT_INPUT_MISSING).with_errors(vec![
                        crate::Diagnostic::error("E_ENTRY", format!("补充件 {fname} 标记非法：{err}")),
                    ]);
                }
            };
            // 补充件本无主件脚注定义：notes 链接按跨页指向主件锚点
            // （`../<letter>/<slug>.md#note-N`；本件自带定义时仍转同页脚注引用）
            sp = inline::fix_crossrefs_with_anchors(&sp, Some(slug), &note_anchor_map);
            if !note_defs.is_empty() && sp.contains("[^note-") {
                let mut need: Vec<String> = Vec::new();
                let mut seen: HashSet<String> = HashSet::new();
                for c in SUPP_REF_RE.captures_iter(&sp) {
                    let m = c.get(0).unwrap();
                    // 只跳过行首的定义 `[^key]:`；正文里的 `[^key]:`（冒号紧跟引用）
                    // 不是定义，否则会漏掉该引用对应的主文脚注定义（heidegger 判例）。
                    let line_start = sp[..m.start()]
                        .rfind('\n')
                        .is_none_or(|p| sp[p + 1..m.start()].trim().is_empty());
                    if line_start && sp[m.end()..].starts_with(':') {
                        continue;
                    }
                    let key = c.get(1).map_or("", |x| x.as_str()).to_string();
                    if seen.insert(key.clone()) {
                        need.push(key);
                    }
                }
                let mut defmap: HashMap<String, String> = HashMap::new();
                for d in &note_defs {
                    if let Some(c) = DEF_KEY_RE.captures(d)
                        && let Some(k) = c.get(1)
                    {
                        defmap.entry(k.as_str().to_string()).or_insert_with(|| d.clone());
                    }
                }
                let extra: Vec<String> = need.iter().filter_map(|n| defmap.get(n).cloned()).collect();
                if !extra.is_empty() {
                    sp.push_str("\n\n## Notes（原文脚注，引自主文）\n\n");
                    sp.push_str(&extra.join("\n\n"));
                }
            }
            if normalize_md {
                sp = normalize::normalize_markdown(&sp);
                sp.push('\n');
            }
            missing_links.extend(missing_entry_links(&sp, root));
            supp_writes.push((format!("{slug}.{base}.md"), sp.clone()));
            let supp_lint = crate::checks::en_lint::lint_md(&sp, &format!("en/{letter}/{slug}.{base}.md"), root, false);
            supplements.push(json!({"base": base, "markdown": sp, "en_lint": supp_lint}));
            supp_files.push(format!("{slug}.{base}.md"));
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
    if normalize_md {
        md = normalize::normalize_markdown(&md);
    }
    // normalize 保留的 HTML 表格不经过行内链接分支；统一兜底修正。
    md = inline::fix_crossrefs_with_anchors(&md, None, &note_anchor_map);
    missing_links.extend(missing_entry_links(&md, root));
    missing_links.sort();
    missing_links.dedup();
    let leak_chars = ['\x00', '\x07', '\x14', '\x15', '\x16', '\x17', '\x18', '\x19', '\x1b'];
    let find_leak = |text: &str| -> Vec<char> { leak_chars.iter().copied().filter(|c| text.contains(*c)).collect() };
    let leak = find_leak(&md);
    if !leak.is_empty() {
        return crate::Envelope::new("convert.entry", crate::EXIT_DATA_ERROR).with_errors(vec![
            crate::Diagnostic::error("E_ENTRY", format!("md 哨兵泄漏 {leak:?}（内部占位未还原，禁写盘）")),
        ]);
    }
    for (fname, text) in &supp_writes {
        let leak = find_leak(text);
        if !leak.is_empty() {
            return crate::Envelope::new("convert.entry", crate::EXIT_DATA_ERROR).with_errors(vec![
                crate::Diagnostic::error(
                    "E_ENTRY",
                    format!("{fname} md 哨兵泄漏 {leak:?}（内部占位未还原，禁写盘）"),
                ),
            ]);
        }
    }
    let mut written = false;
    let mut images: Vec<String> = Vec::new();
    if write {
        let dir = root.join("en").join(&letter);
        let body = format!("{md}\n");
        let mut plans: Vec<FilePlan> = Vec::new();
        plans.push(FilePlan {
            target: dir.join(format!("{slug}.md")),
            content: NewContent::Bytes(body.as_bytes().to_vec()),
        });
        for (fname, text) in &supp_writes {
            plans.push(FilePlan {
                target: dir.join(fname),
                content: NewContent::Bytes(text.as_bytes().to_vec()),
            });
        }
        // 图片资产复制到 en/assets/<slug>/；非图片旧残留清除。
        let assets_dir = root.join("en").join("assets").join(slug);
        let mut asset_removals: Vec<PathBuf> = Vec::new();
        let rd = match std::fs::read_dir(&src_dir) {
            Ok(v) => v,
            Err(err) => {
                return crate::Envelope::new("convert.entry", crate::EXIT_DATA_ERROR).with_errors(vec![
                    crate::Diagnostic::error("E_ENTRY", format!("读 {} 失败: {err}", src_dir.display())),
                ]);
            }
        };
        for f in rd.filter_map(|e| e.ok()) {
            let fname = f.file_name().to_string_lossy().to_string();
            let fpath = f.path();
            if fname.ends_with(".html") || fpath.is_dir() {
                continue;
            }
            let ext = fpath
                .extension()
                .map_or(String::new(), |x| x.to_string_lossy().to_lowercase());
            let dst = assets_dir.join(&fname);
            if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" | "pdf") {
                plans.push(FilePlan {
                    target: dst,
                    content: NewContent::CopyFrom(fpath),
                });
                images.push(format!("en/assets/{slug}/{fname}"));
            } else if dst.exists() {
                asset_removals.push(dst);
            }
        }
        let source_path = src_dir.join("index.html");
        let source_sha = match std::fs::read(&source_path) {
            Ok(b) => sha256_hex(&b),
            Err(err) => {
                return crate::Envelope::new("convert.entry", crate::EXIT_INPUT_MISSING).with_errors(vec![
                    crate::Diagnostic::error("E_ENTRY", format!("读 {} 失败: {err}", source_path.display())),
                ]);
            }
        };
        let patch = json!({"yuanwen": {
            "md": format!("en/{letter}/{slug}.md"),
            "sha256": sha256_hex(body.as_bytes()),
            "source_sha256": source_sha,
            "converted_at": crate::summary_sync::utcnow_iso(),
            "cite_markers": cite_markers,
            "cite_defs": keys.len(),
            "supplements": supp_files,
            "images": images,
            "notes": note_defs.len(),
        }});
        let baseline_text = match prepare_baseline_update(root, slug, &patch) {
            Ok(v) => v,
            Err(err) => {
                return crate::Envelope::new("convert.entry", crate::EXIT_DATA_ERROR).with_errors(vec![
                    crate::Diagnostic::error("E_ENTRY", format!("baseline 更新失败: {err}")),
                ]);
            }
        };
        // baseline 放在全部内容件之后提交（事务内统一 rename，失败回滚）。
        if let Some(text) = baseline_text {
            plans.push(FilePlan {
                target: root.join("baseline").join("entries.json"),
                content: NewContent::Bytes(text.into_bytes()),
            });
        }
        if let Err(err) = commit_files(&plans, &asset_removals) {
            return crate::Envelope::new("convert.entry", crate::EXIT_DATA_ERROR).with_errors(vec![
                crate::Diagnostic::error("E_ENTRY", format!("写入失败（未提交或已回滚）: {err}")),
            ]);
        }
        written = true;
    }
    let lint_main = crate::checks::en_lint::lint_md(&md, &format!("en/{letter}/{slug}.md"), root, false);
    crate::Envelope::new("convert.entry", crate::EXIT_OK).with_data(json!({
        "slug": slug,
        "markdown": md,
        "en_lint": lint_main,
        "cite_markers": cite_markers,
        "cite_defs": keys.len(),
        "notes": note_defs.len(),
        "supplements": supplements,
        "images": images,
        "missing_entry_links": missing_links,
        "written": written,
    }))
}

/// 全库转换：单进程串行，保证 baseline/entries.json 单写者；
/// 默认 dry-run，`write=true` 才写 en/ 与 baseline。
pub fn convert_all(root: &std::path::Path, write: bool, normalize: bool, from: Option<&str>) -> crate::Envelope {
    let path = root.join("baseline").join("entries.json");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(err) => {
            return crate::Envelope::new("convert.all", crate::EXIT_INPUT_MISSING).with_errors(vec![
                crate::Diagnostic::error("E_ALL", format!("读 {} 失败: {err}", path.display())),
            ]);
        }
    };
    let base: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(err) => {
            return crate::Envelope::new("convert.all", crate::EXIT_DATA_ERROR).with_errors(vec![
                crate::Diagnostic::error("E_ALL", format!("解析 baseline 失败: {err}")),
            ]);
        }
    };
    let slugs: Vec<String> = base
        .get("entries")
        .and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|e| e.get("slug").and_then(|s| s.as_str()).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let start = match from {
        Some(slug) => match slugs.iter().position(|s| s == slug) {
            Some(i) => i,
            None => {
                return crate::Envelope::new("convert.all", crate::EXIT_INPUT_MISSING).with_errors(vec![
                    crate::Diagnostic::error("E_ALL", format!("baseline 无起始 slug: {slug}")),
                ]);
            }
        },
        None => 0,
    };
    let total = slugs.len().saturating_sub(start);
    let mut ok = 0usize;
    let mut failed: Vec<Value> = Vec::new();
    for (done, slug) in slugs.iter().enumerate().skip(start).map(|(i, s)| (i + 1 - start, s)) {
        let env = entry_slug(root, slug, write, normalize);
        if env.is_ok() {
            ok += 1;
        } else {
            eprintln!(
                "convert.all FAIL {} exit={} errors={:?}",
                slug, env.exit_code, env.errors
            );
            failed.push(json!({
                "slug": slug,
                "exit_code": env.exit_code,
                "errors": env.errors,
            }));
        }
        if done % 50 == 0 || done == total {
            eprintln!("convert.all {}/{} ok={} failed={}", done, total, ok, failed.len());
        }
    }
    let code = if failed.is_empty() {
        crate::EXIT_OK
    } else {
        crate::EXIT_VIOLATION
    };
    crate::Envelope::new("convert.all", code).with_data(json!({
        "total": total,
        "start": start,
        "ok": ok,
        "failed": failed,
        "write": write,
        "normalize": normalize,
    }))
}

/// 全库重放：逐件转换并与 `en/` 现有镜像比对（主 md＋补充材料）。
#[cfg(test)]
pub fn check_all(root: &std::path::Path, normalize_md: bool) -> crate::Envelope {
    check_all_with(root, normalize_md, false)
}

/// 全库重放（可显式允许 tasks/ 无任务；CLI `--allow-empty` 用）。
pub fn check_all_with(root: &std::path::Path, normalize_md: bool, allow_empty: bool) -> crate::Envelope {
    let tasks = root.join("tasks");
    let rel_str =
        |p: &std::path::Path| -> String { p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/") };
    let read_dir_sorted = |dir: &std::path::Path| -> Result<Vec<std::fs::DirEntry>, String> {
        let mut entries = Vec::new();
        for entry in std::fs::read_dir(dir).map_err(|e| format!("读目录 {} 失败：{e}", dir.display()))? {
            entries.push(entry.map_err(|e| format!("读目录 {} 失败：{e}", dir.display()))?);
        }
        entries.sort_by_key(|e| e.file_name());
        Ok(entries)
    };
    let mut slugs: Vec<String> = Vec::new();
    let mut skipped: Vec<Value> = Vec::new();
    let task_entries = match read_dir_sorted(&tasks) {
        Ok(v) => v,
        Err(err) => {
            return crate::Envelope::new("convert.check-all", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_TASKS", err)]);
        }
    };
    for d in task_entries {
        let name = d.file_name().to_string_lossy().to_string();
        let path = d.path();
        if name == "manifests" {
            skipped.push(json!({
                "path": rel_str(&path),
                "reason": "manifests 为批次清单，非词条目录",
            }));
            continue;
        }
        if !path.is_dir() {
            skipped.push(json!({"path": rel_str(&path), "reason": "非目录任务条目"}));
            continue;
        }
        let files = match read_dir_sorted(&path) {
            Ok(v) => v,
            Err(err) => {
                return crate::Envelope::new("convert.check-all", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![crate::Diagnostic::error("E_TASKS", err)]);
            }
        };
        let mut found = 0usize;
        for f in files {
            if let Some(n) = f.file_name().to_str()
                && n.ends_with(".json")
            {
                slugs.push(n[..n.len() - 5].to_string());
                found += 1;
            }
        }
        if found == 0 {
            skipped.push(json!({
                "path": rel_str(&path),
                "reason": "目录内无 *.json 任务文件",
            }));
        }
    }
    slugs.sort();
    if slugs.is_empty() {
        let data = json!({
            "entries": 0,
            "md_ok": 0,
            "md_diff": 0,
            "md_missing": 0,
            "supp_ok": 0,
            "supp_diff": 0,
            "supp_missing": 0,
            "supp_extra": 0,
            "errors": 0,
            "issues": [],
            "skipped": skipped,
        });
        if allow_empty {
            return crate::Envelope::new("convert.check-all", crate::EXIT_OK).with_data(data);
        }
        return crate::Envelope::new("convert.check-all", crate::EXIT_VIOLATION)
            .with_errors(vec![crate::Diagnostic::error(
                "E_TASKS",
                format!("{} 下无任务，拒绝零检查通过", tasks.display()),
            )])
            .with_data(data);
    }
    let (mut md_ok, mut md_diff, mut md_missing) = (0usize, 0usize, 0usize);
    let (mut supp_ok, mut supp_diff, mut supp_missing, mut supp_extra) = (0usize, 0usize, 0usize, 0usize);
    let mut errors = 0usize;
    let mut issues: Vec<Value> = Vec::new();
    let done = std::sync::atomic::AtomicUsize::new(0);
    type Snapshot = (String, Vec<(String, String)>);
    type SnapshotResult = Result<Snapshot, String>;
    for chunk in slugs.chunks(48) {
        let results: Vec<(String, SnapshotResult)> = chunk
            .par_iter()
            .map(|slug| {
                let env = entry_slug(root, slug, false, normalize_md);
                let n = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                if n.is_multiple_of(50) || n == slugs.len() {
                    eprintln!("[check-all] {n}/{} last={slug}", slugs.len());
                }
                if !env.ok {
                    return (
                        slug.clone(),
                        Err(env.errors.first().map(|e| e.message.clone()).unwrap_or_default()),
                    );
                }
                let md = env.data["markdown"].as_str().unwrap_or("").to_string();
                let mut supps = Vec::new();
                if let Some(arr) = env.data["supplements"].as_array() {
                    for s in arr {
                        supps.push((
                            s["base"].as_str().unwrap_or("").to_string(),
                            s["markdown"].as_str().unwrap_or("").to_string(),
                        ));
                    }
                }
                (slug.clone(), Ok((md, supps)))
            })
            .collect();
        for (slug, res) in results {
            let (md, supps) = match res {
                Ok(v) => v,
                Err(err) => {
                    errors += 1;
                    if issues.len() < 500 {
                        issues.push(json!({"slug": slug, "kind": "convert_error", "error": err}));
                    }
                    continue;
                }
            };
            let letter = slug.chars().next().map_or("1".to_string(), |c| {
                if c.is_ascii_alphabetic() {
                    slug[..1].to_string()
                } else {
                    "1".to_string()
                }
            });
            let en_dir = root.join("en").join(&letter);
            let md_path = en_dir.join(format!("{slug}.md"));
            match std::fs::read_to_string(&md_path) {
                Ok(expected) => {
                    if expected == format!("{md}\n") {
                        md_ok += 1;
                    } else {
                        md_diff += 1;
                        if issues.len() < 500 {
                            issues.push(json!({"slug": slug, "kind": "md_diff"}));
                        }
                    }
                }
                Err(_) => {
                    md_missing += 1;
                    if issues.len() < 500 {
                        issues.push(json!({"slug": slug, "kind": "md_missing"}));
                    }
                }
            }
            let mut expected_bases: HashSet<String> = HashSet::new();
            for (base, sp) in &supps {
                expected_bases.insert(base.clone());
                let path = en_dir.join(format!("{slug}.{base}.md"));
                match std::fs::read_to_string(&path) {
                    Ok(expected) => {
                        if expected == *sp {
                            supp_ok += 1;
                        } else {
                            supp_diff += 1;
                            if issues.len() < 500 {
                                issues.push(json!({"slug": slug, "kind": "supp_diff", "base": base}));
                            }
                        }
                    }
                    Err(_) => {
                        supp_missing += 1;
                        if issues.len() < 500 {
                            issues.push(json!({"slug": slug, "kind": "supp_missing", "base": base}));
                        }
                    }
                }
            }
            match std::fs::read_dir(&en_dir) {
                Ok(files) => {
                    for f in files {
                        let f = match f {
                            Ok(f) => f,
                            Err(e) => {
                                errors += 1;
                                if issues.len() < 500 {
                                    issues.push(json!({
                                        "slug": slug,
                                        "kind": "en_dir_read_error",
                                        "error": e.to_string(),
                                    }));
                                }
                                continue;
                            }
                        };
                        let n = f.file_name().to_string_lossy().to_string();
                        let prefix = format!("{slug}.");
                        if n.starts_with(&prefix) && n.ends_with(".md") && n != format!("{slug}.md") {
                            let base = &n[prefix.len()..n.len() - 3];
                            if !expected_bases.contains(base) {
                                supp_extra += 1;
                                if issues.len() < 500 {
                                    issues.push(json!({"slug": slug, "kind": "supp_extra", "base": base}));
                                }
                            }
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    errors += 1;
                    if issues.len() < 500 {
                        issues.push(json!({
                            "slug": slug,
                            "kind": "en_dir_read_error",
                            "error": format!("读 {} 失败：{e}", en_dir.display()),
                        }));
                    }
                }
            }
        }
    }
    let ok = errors == 0 && md_diff == 0 && md_missing == 0 && supp_diff == 0 && supp_missing == 0 && supp_extra == 0;
    let code = if errors > 0 {
        crate::EXIT_DATA_ERROR
    } else if ok {
        crate::EXIT_OK
    } else {
        crate::EXIT_VIOLATION
    };
    crate::Envelope::new("convert.check-all", code).with_data(json!({
        "entries": slugs.len(),
        "md_ok": md_ok,
        "md_diff": md_diff,
        "md_missing": md_missing,
        "supp_ok": supp_ok,
        "supp_diff": supp_diff,
        "supp_missing": supp_missing,
        "supp_extra": supp_extra,
        "errors": errors,
        "issues": issues,
        "skipped": skipped,
    }))
}

/// `zh/SUMMARY.md` → `en/SUMMARY.md` 镜像（导航行改写为 `../zh/` 或 `../`）。
pub fn write_summary(root: &std::path::Path, write: bool) -> crate::Envelope {
    let src_path = root.join("zh").join("SUMMARY.md");
    let src = match std::fs::read_to_string(&src_path) {
        Ok(s) => s,
        Err(err) => {
            return crate::Envelope::new("convert.summary", crate::EXIT_INPUT_MISSING).with_errors(vec![
                crate::Diagnostic::error("E_SUMMARY", format!("读 {} 失败: {err}", src_path.display())),
            ]);
        }
    };
    let link_re = Regex::new(r"\]\(([^)#\s]+)(#[^)]*)?\)").unwrap();
    let mut out: Vec<String> = Vec::new();
    for line in src.split('\n') {
        if line.contains("](../") {
            out.push(line.to_string());
            continue;
        }
        let rewritten = link_re
            .replace_all(line, |caps: &regex::Captures| {
                let target = caps.get(1).map_or("", |m| m.as_str());
                let frag = caps.get(2).map_or("", |m| m.as_str());
                if target.starts_with("http:") || target.starts_with("https:") || target.starts_with("mailto:") {
                    return caps.get(0).unwrap().as_str().to_string();
                }
                if root.join("en").join(target).exists() {
                    return caps.get(0).unwrap().as_str().to_string();
                }
                if root.join("zh").join(target).exists() {
                    return format!("](../zh/{target}{frag})");
                }
                if root.join(target).exists() {
                    return format!("](../{target}{frag})");
                }
                caps.get(0).unwrap().as_str().to_string()
            })
            .to_string();
        out.push(rewritten);
    }
    let generated = out.join("\n");
    let dest = root.join("en").join("SUMMARY.md");
    let matches = std::fs::read_to_string(&dest).map(|s| s == generated).unwrap_or(false);
    let mut written = false;
    if write && !matches {
        if let Err(err) = std::fs::write(&dest, &generated) {
            return crate::Envelope::new("convert.summary", crate::EXIT_DATA_ERROR).with_errors(vec![
                crate::Diagnostic::error("E_SUMMARY", format!("写 {} 失败: {err}", dest.display())),
            ]);
        }
        written = true;
    }
    crate::Envelope::new("convert.summary", crate::EXIT_OK).with_data(json!({
        "matches": matches,
        "written": written,
        "markdown": generated,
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

    #[test]
    fn cross_block_nested_inline_math_restored() {
        // 对齐 Python test_cross_block_nested_inline_math
        let (region, stash) = protect_cross_block_math(r"<p>\(a \(b\) <p>c\)</p>");
        assert_eq!(stash.len(), 1);
        let text = restore_cross_block_math(&region, &stash);
        assert!(text.contains(r"$a \(b\) <p>c$"), "{text}");
    }

    #[test]
    fn cross_block_display_math_restored() {
        // 对齐 Python test_cross_block_display_math
        let (region, stash) = protect_cross_block_math(r"<p>\[a <p>b\]</p>");
        assert_eq!(stash.len(), 1);
        let blocks = extract_blocks_raw(&region);
        let mut ctx = render::Ctx::new("t");
        render::render_blocks(&blocks, &mut ctx, false);
        let text = restore_cross_block_math(&ctx.out.join("\n"), &stash);
        let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(collapsed.contains("$$a <p>b$$"), "{collapsed}");
    }

    #[test]
    fn extract_keeps_tagless_content() {
        // 对齐 Python test_extract_keeps_tagless_content
        let blocks = extract_blocks_raw("plain quote with \\(m = 0\\) math");
        let text = blocks
            .iter()
            .map(|b| inline::inline_to_md(&b.inner, Some("t")))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("m = 0"), "{text}");
    }

    #[test]
    fn same_text_body_h1_dropped() {
        // 对齐 Python test_same_text_body_h1_dropped
        let md = "# T\n\n*Author*\n\n![img]\n\n*cap*\n\n# T\n\n**First published**";
        assert_eq!(
            drop_duplicate_h1(md),
            "# T\n\n*Author*\n\n![img]\n\n*cap*\n\n**First published**"
        );
    }

    #[test]
    fn different_text_h1_untouched() {
        // 对齐 Python test_different_text_h1_untouched
        let md = "# T\n\nbody\n\n# Other";
        assert_eq!(drop_duplicate_h1(md), md);
    }

    #[test]
    fn single_h1_untouched() {
        // 对齐 Python test_single_h1_untouched
        let md = "# T\n\nbody";
        assert_eq!(drop_duplicate_h1(md), md);
    }

    #[test]
    fn fence_hash_not_counted() {
        // 对齐 Python test_fence_hash_not_counted
        let md = "# T\n\n```sh\n# not a heading\n```\n\n# T\n\ntail";
        let out = drop_duplicate_h1(md);
        assert_eq!(out.matches("# T").count(), 1);
        assert!(out.contains("# not a heading"));
    }

    #[test]
    fn naked_env_delimited_with_space_untouched() {
        // 对齐 Python TestNakedEnvGuard.test_already_delimited_with_space_untouched
        let s = "$$ \\begin{align} a &= b \\end{align} $$";
        assert_eq!(wrap_naked_envs(s), s);
    }

    #[test]
    fn naked_env_gather_no_double_dollar() {
        // 对齐 Python TestNakedEnvGuard.test_no_double_dollar_created
        let s = "$$ \\begin{gather} x \\end{gather} $$";
        assert_eq!(wrap_naked_envs(s).matches("$$").count(), 2);
    }

    #[test]
    fn naked_env_inside_display_untouched() {
        // 对齐 Python TestNakedEnvGuard.test_env_inside_display_untouched
        let s = "$$ \\frac{\\begin{gathered} x \\\\ y \\end{gathered}}{\\neg Rc} $$";
        assert_eq!(wrap_naked_envs(s), s);
    }

    #[test]
    fn naked_env_inside_inline_dollar_untouched() {
        // 对齐 Python TestNakedEnvGuard.test_env_inside_inline_dollar_untouched
        let s = "$\\begin{align*} A \\vdash B \\end{align*}$";
        assert_eq!(wrap_naked_envs(s), s);
    }

    #[test]
    fn naked_env_after_closed_display_wrapped() {
        // 对齐 Python TestNakedEnvGuard.test_bare_env_after_closed_display_wrapped
        let s = "$$ a $$\n\n\\begin{align} b \\end{align}";
        assert_eq!(wrap_naked_envs(s), "$$ a $$\n\n$$\\begin{align} b \\end{align}$$");
    }

    // ---- 080 补遗：转换入口与调试通道 ----

    const ARTICLE_HTML: &str = r#"<!DOCTYPE html><html><head>
<meta name="citation_title" content="Alpha">
<meta name="citation_author" content="A. Author">
</head><body>
<!-- BEGIN ARTICLE HTML -->
<h1>Alpha</h1><div id="pubinfo"><em>First published Mon Jan 1, 2024</em></div>
<p>Body text.</p>
<!-- END ARTICLE HTML -->
</body></html>"#;

    fn yuanwen_root(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-yuanwen-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("html/alpha")).unwrap();
        std::fs::create_dir_all(root.join("baseline/en-patches")).unwrap();
        std::fs::write(root.join("baseline/en-patches/INDEX.json"), "{}").unwrap();
        std::fs::write(root.join("html/alpha/index.html"), ARTICLE_HTML).unwrap();
        root
    }

    #[test]
    fn div_kind_classification() {
        assert_eq!(div_kind(r#" id="pubinfo""#), "pubinfo");
        assert_eq!(div_kind(r#" class="preamble""#), "preamble");
        assert_eq!(div_kind(r#" id="bibliography""#), "bib-container");
        assert_eq!(div_kind(r#" class="figure""#), "figure");
        assert_eq!(div_kind(r#" id="toc""#), "skip");
        assert_eq!(div_kind(""), "wrapper");
        assert_eq!(div_kind(r#" class="other""#), "wrapper");
    }

    #[test]
    fn find_close_nesting_and_implied_p_end() {
        let html = "<div>a<div>b</div>c</div>tail";
        let end = find_close(html, "div", 5);
        assert_eq!(&html[..end], "<div>a<div>b</div>c</div>");
        let html = "<p>one<p>two";
        let end = find_close(html, "p", 3);
        assert_eq!(&html[..end], "<p>one");
        // 无闭标签 → 到文末
        let html = "<div>open";
        assert_eq!(find_close(html, "div", 5), html.len());
    }

    #[test]
    fn missing_entry_links_only_reports_absent_targets() {
        let root = yuanwen_root("missing-links");
        std::fs::create_dir_all(root.join("en/a")).unwrap();
        std::fs::write(root.join("en/a/alpha.md"), "# Alpha\n").unwrap();
        let md = "see [ok](../a/alpha.md) and [bad](../g/ghost.md)\n[bad2](../g/ghost.md)";
        assert_eq!(missing_entry_links(md, &root), vec!["g/ghost".to_string()]);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn sha256_hex_matches_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn debug_entry_points_on_synthetic_package() {
        let root = yuanwen_root("debug");
        let env = blocks(&root, "alpha");
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        let arr = env.data["blocks"].as_array().expect("blocks");
        assert!(arr.len() >= 3, "{arr:?}");
        assert_eq!(arr[0]["type"], "h1");
        let env = inline_block(&root, "alpha", 0);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert!(env.data["text"].as_str().unwrap_or("").contains("Alpha"));
        let env = inline_block(&root, "alpha", 99);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR);
        assert!(
            env.errors.iter().any(|e| e.message.contains("越界")),
            "{:?}",
            env.errors
        );
        let env = render_slug(&root, "alpha");
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        let md = env.data["markdown"].as_str().unwrap_or("");
        assert!(md.starts_with("# Alpha"), "{md}");
        // 无 notes.html → 输入缺失；引用建键无书目 → 0 键
        let env = notes_slug(&root, "alpha");
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        let env = citations_slug(&root, "alpha");
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["cite_defs"], 0);
        // 无包
        let env = blocks(&root, "ghost");
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        assert!(env.errors.iter().any(|e| e.code == "E_BLOCKS"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn entry_slug_dry_run_and_write() {
        let root = yuanwen_root("entry");
        std::fs::write(
            root.join("baseline/entries.json"),
            json!({"entries": [{"slug": "alpha", "title": "Alpha"}]}).to_string(),
        )
        .unwrap();
        let env = entry_slug(&root, "alpha", false, false);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["written"], false);
        let md = env.data["markdown"].as_str().expect("markdown");
        assert!(md.starts_with("# Alpha"), "{md}");
        assert!(md.contains("Body text."), "{md}");
        assert!(!root.join("en/a/alpha.md").exists());
        // 写盘：en 件与 baseline 登记同步
        let env = entry_slug(&root, "alpha", true, false);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["written"], true);
        let out = std::fs::read_to_string(root.join("en/a/alpha.md")).expect("en md");
        assert!(out.ends_with('\n'));
        let base: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("baseline/entries.json")).unwrap()).unwrap();
        assert_eq!(base["entries"][0]["yuanwen"]["md"], "en/a/alpha.md");
        assert_eq!(env.data["images"].as_array().map(|a| a.len()), Some(0));
        // 缺包
        let env = entry_slug(&root, "ghost", false, false);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn convert_all_dry_run_counts_and_from_start() {
        let root = yuanwen_root("all");
        std::fs::write(
            root.join("baseline/entries.json"),
            json!({"entries": [{"slug": "alpha"}, {"slug": "ghost"}]}).to_string(),
        )
        .unwrap();
        let env = convert_all(&root, false, false, None);
        assert_eq!(env.exit_code, crate::EXIT_VIOLATION);
        assert_eq!(env.data["total"], 2);
        assert_eq!(env.data["ok"], 1);
        assert_eq!(env.data["failed"].as_array().map(|a| a.len()), Some(1));
        assert_eq!(env.data["write"], false);
        let env = convert_all(&root, false, false, Some("ghost"));
        assert_eq!(env.data["start"], 1);
        assert_eq!(env.data["total"], 1);
        assert_eq!(env.data["ok"], 0);
        let env = convert_all(&root, false, false, Some("nope"));
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        // 无 baseline
        let bare = yuanwen_root("all-bare");
        let env = convert_all(&bare, false, false, None);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_dir_all(&bare).ok();
    }

    #[test]
    fn write_summary_rewrites_links_and_is_idempotent() {
        let root = yuanwen_root("summary");
        std::fs::create_dir_all(root.join("zh/b")).unwrap();
        std::fs::create_dir_all(root.join("en/a")).unwrap();
        std::fs::write(root.join("zh/b/beta.md"), "# Beta\n").unwrap();
        std::fs::write(root.join("en/a/alpha.md"), "# Alpha\n").unwrap();
        std::fs::write(root.join("README.md"), "root").unwrap();
        // 缺 zh/SUMMARY.md
        let env = write_summary(&root, false);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        std::fs::create_dir_all(root.join("zh")).unwrap();
        std::fs::write(
            root.join("zh/SUMMARY.md"),
            "# Summary\n\n- [zh 件](b/beta.md)\n- [en 件](a/alpha.md)\n- [根文件](README.md)\n\
             - [外链](https://example.org)\n- [已有](../en/a/alpha.md)\n",
        )
        .unwrap();
        let env = write_summary(&root, false);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["written"], false);
        let md = env.data["markdown"].as_str().expect("summary");
        assert!(md.contains("](../zh/b/beta.md)"), "{md}");
        assert!(md.contains("](a/alpha.md)"), "{md}");
        assert!(md.contains("](../README.md)"), "{md}");
        assert!(md.contains("https://example.org"), "{md}");
        assert!(md.contains("](../en/a/alpha.md)"), "{md}");
        // 写盘后再跑：matches 且不再写
        let env = write_summary(&root, true);
        assert_eq!(env.data["written"], true);
        assert_eq!(std::fs::read_to_string(root.join("en/SUMMARY.md")).unwrap(), md);
        let env = write_summary(&root, true);
        assert_eq!(env.data["matches"], true);
        assert_eq!(env.data["written"], false);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn invalid_slug_rejected_before_path_use() {
        for bad in ["../x", "a/b", "-lead", "", "a.b"] {
            for env in [
                entry_slug(std::path::Path::new("."), bad, true, false),
                blocks(std::path::Path::new("."), bad),
                inline_block(std::path::Path::new("."), bad, 0),
                render_slug(std::path::Path::new("."), bad),
                notes_slug(std::path::Path::new("."), bad),
                citations_slug(std::path::Path::new("."), bad),
            ] {
                assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING, "slug {bad:?}");
                assert_eq!(env.errors[0].code, "E_SLUG", "slug {bad:?}");
            }
        }
    }

    #[test]
    fn article_markers_must_exist_and_be_ordered() {
        let good = "<!-- BEGIN ARTICLE HTML --><p>x</p><!-- END ARTICLE HTML -->";
        assert!(article_from_html(good).is_ok());
        for bad in [
            "<p>x</p>",
            "<!-- BEGIN ARTICLE HTML --><p>x</p>",
            "<p>x</p><!-- END ARTICLE HTML -->",
            "<!-- END ARTICLE HTML --><p>x</p><!-- BEGIN ARTICLE HTML -->",
        ] {
            assert!(article_from_html(bad).is_err(), "坏标记应报错：{bad}");
        }
        // 2026-12-31：补充件两标记全无时整页即正文（vita.html 判例）；有 BEGIN 缺 END 仍硬错
        let ok = convert_supplement("<p>no markers</p>", "alpha", "extra").expect("无标记补充件走容差");
        assert!(ok.contains("no markers"), "{ok}");
        assert!(convert_supplement("<!-- BEGIN ARTICLE HTML --><p>x</p>", "alpha", "extra").is_err());
    }

    #[test]
    fn malformed_supplement_markers_abort_before_any_write() {
        let root = yuanwen_root("bad-supp");
        std::fs::write(
            root.join("baseline/entries.json"),
            json!({"entries": [{"slug": "alpha"}]}).to_string(),
        )
        .unwrap();
        std::fs::write(
            root.join("html/alpha/extra.html"),
            "<!-- BEGIN ARTICLE HTML --><p>x</p>",
        )
        .unwrap();
        let env = entry_slug(&root, "alpha", true, false);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(
            env.errors.iter().any(|e| e.message.contains("标记")),
            "{:?}",
            env.errors
        );
        assert!(!root.join("en/a/alpha.md").exists(), "失败不得落主件");
        assert!(!root.join("en/a/alpha.extra.md").exists(), "失败不得落补充件");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn entry_slug_baseline_failure_leaves_no_en_files() {
        let root = yuanwen_root("txn-baseline");
        std::fs::write(
            root.join("baseline/entries.json"),
            json!({"entries": [{"slug": "other"}]}).to_string(),
        )
        .unwrap();
        std::fs::write(
            root.join("html/alpha/extra.html"),
            "<!-- BEGIN ARTICLE HTML --><p>Extra text.</p><!-- END ARTICLE HTML -->",
        )
        .unwrap();
        let before = std::fs::read_to_string(root.join("baseline/entries.json")).unwrap();
        let env = entry_slug(&root, "alpha", true, false);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(
            env.errors.iter().any(|e| e.message.contains("baseline")),
            "{:?}",
            env.errors
        );
        assert!(!root.join("en/a/alpha.md").exists(), "baseline 失败不得留下主件");
        assert!(
            !root.join("en/a/alpha.extra.md").exists(),
            "baseline 失败不得留下补充件"
        );
        assert_eq!(
            std::fs::read_to_string(root.join("baseline/entries.json")).unwrap(),
            before
        );
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn commit_files_rolls_back_on_replace_failure() {
        let root = yuanwen_root("commit-rollback");
        let ok = root.join("en/a/ok.md");
        let blocker = root.join("blocker");
        std::fs::create_dir_all(&blocker).unwrap();
        std::fs::write(blocker.join("keep.txt"), "keep").unwrap();
        let plans = vec![
            FilePlan {
                target: ok.clone(),
                content: NewContent::Bytes(b"new".to_vec()),
            },
            FilePlan {
                target: blocker.clone(),
                content: NewContent::Bytes(b"bad".to_vec()),
            },
        ];
        let err = commit_files(&plans, &[]).expect_err("目录目标必须拒绝");
        assert!(err.contains("不是普通文件"), "{err}");
        assert!(!ok.exists(), "失败不得留下已放置文件");
        assert!(blocker.join("keep.txt").is_file(), "既有目录须保持完好");
        for dir in [root.clone(), root.join("en/a")] {
            let leftovers: Vec<_> = std::fs::read_dir(&dir)
                .unwrap()
                .filter_map(|e| e.ok())
                .filter(|e| {
                    let n = e.file_name().to_string_lossy().to_string();
                    n.ends_with(".tmp") || n.ends_with(".bak")
                })
                .collect();
            assert!(leftovers.is_empty(), "不得残留临时文件：{leftovers:?}");
        }
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn check_all_requires_tasks_dir_and_nonempty() {
        let root = yuanwen_root("checkall-missing");
        let env = check_all(&root, false);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_TASKS"), "{:?}", env.errors);

        std::fs::create_dir_all(root.join("tasks/manifests")).unwrap();
        std::fs::write(root.join("tasks/manifests/batch.json"), "{}").unwrap();
        std::fs::write(root.join("tasks/notes.json"), "{}").unwrap();
        let env = check_all(&root, false);
        assert_eq!(env.exit_code, crate::EXIT_VIOLATION, "零任务不得空集假绿");
        assert!(env.errors.iter().any(|e| e.code == "E_TASKS"), "{:?}", env.errors);
        let skipped = env.data["skipped"].as_array().expect("skipped");
        assert!(skipped.iter().any(|s| s["path"] == "tasks/manifests"), "{skipped:?}");
        assert!(skipped.iter().any(|s| s["path"] == "tasks/notes.json"), "{skipped:?}");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn check_all_with_explicit_allow_empty_returns_ok() {
        let root = yuanwen_root("checkall-allow-empty");
        std::fs::create_dir_all(root.join("tasks/manifests")).unwrap();
        let env = check_all_with(&root, false, true);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["entries"], 0);
        assert!(env.data["skipped"].as_array().is_some());
        std::fs::remove_dir_all(&root).ok();
    }
}
