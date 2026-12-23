//! B3.2 装配补集池（`specs/053-en-template-audit/bin/assembly_pool.py` 移植）。
//!
//! 分段对齐＋文字单元布局账：m=标记段、u=单元布局、r=纯布局区段。
//! 所有偏移均为 Unicode 码点偏移（与 Python 一致）。

use crate::assembly::codec;
use crate::assembly::difflib::{Tag, matching_blocks, opcodes};
use crate::assembly::strutil::{clen, cslice, csplice, py_isspace};
use crate::html_entities::unescape;
use regex::Regex;
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, OnceLock};

pub const POOL_DIR: &str = "baseline/en-template/assembly-patches";
pub const DICT_FILE: &str = "baseline/en-template/assembly-dict.json";
pub const SCHEMA: &str = "sep-cn-assembly-patch/4";

static TOKEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->|<[^>]*>|[^<]+").unwrap());
static BLK_RE: LazyLock<Regex> = LazyLock::new(|| {
    let tags = "h1|h2|h3|h4|h5|h6|p|ul|ol|li|div|blockquote|table|tr|td|th|caption|pre|figure|dl|dt|dd";
    Regex::new(&format!(r"^(?:</?(?:{tags})\b[^>]*>)$")).unwrap()
});
static WS_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+|[^\s]+").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static CMT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
static ENT_TOK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"&[A-Za-z#0-9]+;|[\s\S]").unwrap());

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchMiss(pub String);

impl std::fmt::Display for PatchMiss {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for PatchMiss {}

#[derive(Debug, Clone, PartialEq)]
pub enum LayoutItem {
    Mk(String),
    Tx { start: usize, len: usize },
}

impl LayoutItem {
    pub fn to_json(&self) -> Value {
        match self {
            LayoutItem::Mk(s) => json!(["mk", s]),
            LayoutItem::Tx { start, len } => json!(["tx", start, len]),
        }
    }

    pub fn from_json(v: &Value) -> Option<Self> {
        match v.get(0).and_then(|x| x.as_str())? {
            "mk" => Some(LayoutItem::Mk(v.get(1)?.as_str()?.to_string())),
            "tx" => Some(LayoutItem::Tx {
                start: v.get(1)?.as_u64()? as usize,
                len: v.get(2)?.as_u64()? as usize,
            }),
            _ => None,
        }
    }
}

fn strip_cmt(s: &str) -> String {
    CMT_RE.replace_all(s, "").to_string()
}

pub fn segments(s: &str) -> Vec<(char, String)> {
    let mut out: Vec<(char, String)> = Vec::new();
    let mut cur = String::new();
    let mut kind = 'm';
    let flush = |out: &mut Vec<(char, String)>, cur: &mut String, kind: char| {
        if !cur.is_empty() {
            out.push((kind, std::mem::take(cur)));
        }
    };
    for m in TOKEN_RE.find_iter(s) {
        let tk = m.as_str();
        if tk.starts_with('<') {
            if tk.starts_with("<!--") || BLK_RE.is_match(tk) {
                flush(&mut out, &mut cur, kind);
                cur.push_str(tk);
                kind = 'm';
                continue;
            }
            if kind != 'u' {
                flush(&mut out, &mut cur, kind);
                cur.clear();
                kind = 'u';
            }
            cur.push_str(tk);
            continue;
        }
        if tk.chars().all(py_isspace) {
            cur.push_str(tk);
            continue;
        }
        if kind != 'u' {
            flush(&mut out, &mut cur, kind);
            cur.clear();
            kind = 'u';
        }
        cur.push_str(tk);
    }
    flush(&mut out, &mut cur, kind);
    out
}

/// 文字段的无空白字符流（去注释、去标签、去空白，实体保留原形）。
pub fn plain(text: &str) -> String {
    let no_cmt = strip_cmt(text);
    let no_tag = TAG_RE.replace_all(&no_cmt, "");
    WS_RE.replace_all(&no_tag, "").to_string()
}

/// 对齐键：去注释、去标签、解实体、去空白。
pub fn ukey(text: &str) -> String {
    let no_cmt = strip_cmt(text);
    let no_tag = TAG_RE.replace_all(&no_cmt, "").to_string();
    WS_RE.replace_all(&unescape(&no_tag), "").to_string()
}

fn ws_decoded(s: &str) -> String {
    let no_cmt = strip_cmt(s);
    WS_RE.replace_all(&unescape(&no_cmt), "").to_string()
}

pub fn seg_sha(s: &str) -> String {
    let mut h = Sha1::new();
    h.update(s.as_bytes());
    crate::hex_lower(h.finalize())[..16].to_string()
}

fn tok_spans(s: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let mut cpos = 0usize;
    for m in ENT_TOK_RE.find_iter(s) {
        let text = m.as_str();
        let len = clen(text);
        out.push((cpos, cpos + len, text.to_string()));
        cpos += len;
    }
    out
}

#[derive(Debug, Clone)]
pub struct EntSpan {
    pub b_pos: usize,
    pub before: String,
    pub after: String,
    pub a_pos: usize,
}

/// 两段原文的实体形态差；解码后不等（真实文字差）返回 None。
pub fn ent_spans(raw_a: &str, raw_b: &str) -> Option<Vec<EntSpan>> {
    if raw_a == raw_b {
        return Some(Vec::new());
    }
    if ws_decoded(raw_a) != ws_decoded(raw_b) {
        return None;
    }
    let ta = tok_spans(raw_a);
    let tb = tok_spans(raw_b);
    let ka: Vec<&str> = ta.iter().map(|x| x.2.as_str()).collect();
    let kb: Vec<&str> = tb.iter().map(|x| x.2.as_str()).collect();
    let mut out = Vec::new();
    for op in opcodes(&matching_blocks(&ka, &kb, false)) {
        if op.tag == Tag::Equal {
            continue;
        }
        let b_pos = tb.get(op.j1).map(|x| x.0).unwrap_or_else(|| clen(raw_b));
        let a_pos = ta.get(op.i1).map(|x| x.0).unwrap_or_else(|| clen(raw_a));
        let before = if op.i2 > op.i1 {
            cslice(raw_a, ta[op.i1].0, ta[op.i2 - 1].1).to_string()
        } else {
            String::new()
        };
        let after = if op.j2 > op.j1 {
            cslice(raw_b, tb[op.j1].0, tb[op.j2 - 1].1).to_string()
        } else {
            String::new()
        };
        if ws_decoded(&before) != ws_decoded(&after) {
            return None;
        }
        out.push(EntSpan {
            b_pos,
            before,
            after,
            a_pos,
        });
    }
    Some(out)
}

#[derive(Debug, Clone)]
struct Mark {
    b_start: usize,
    b_end: usize,
    a_pos: usize,
    len_before: usize,
}

fn ent_marks(es: &[EntSpan]) -> Vec<Mark> {
    let mut sorted: Vec<&EntSpan> = es.iter().collect();
    sorted.sort_by_key(|e| e.b_pos);
    sorted
        .into_iter()
        .map(|e| Mark {
            b_start: e.b_pos,
            b_end: e.b_pos + clen(&e.after),
            a_pos: e.a_pos,
            len_before: clen(&e.before),
        })
        .collect()
}

fn b_to_a(y: usize, marks: &[Mark]) -> usize {
    let mut x = y as i64;
    for m in marks {
        if (y as i64) < m.b_start as i64 {
            break;
        }
        if (y as i64) < m.b_end as i64 {
            return m.a_pos;
        }
        x -= (m.b_end as i64 - m.b_start as i64) - m.len_before as i64;
    }
    x.max(0) as usize
}

/// 文字段布局：mk 标记/空白/实体差片段，tx 引装配侧 plain 流切片。
pub fn layout_items(text: &str, es: &[EntSpan]) -> Vec<LayoutItem> {
    let marks = ent_marks(es);
    let mut items = Vec::new();
    let mut pos = 0usize;
    for m in TOKEN_RE.find_iter(text) {
        let tk = m.as_str();
        if tk.starts_with('<') {
            items.push(LayoutItem::Mk(tk.to_string()));
            continue;
        }
        for sm in WS_SPLIT_RE.find_iter(tk) {
            let piece = sm.as_str();
            if piece.chars().all(py_isspace) {
                items.push(LayoutItem::Mk(piece.to_string()));
                continue;
            }
            let y0 = pos;
            let y1 = pos + clen(piece);
            let mut y = y0;
            for mark in &marks {
                if mark.b_end <= y {
                    continue;
                }
                if mark.b_start >= y1 {
                    break;
                }
                let seg_end = y.max(mark.b_start.min(y1));
                if seg_end > y {
                    let a0 = b_to_a(y, &marks);
                    let a1 = b_to_a(seg_end, &marks);
                    if a1 > a0 {
                        items.push(LayoutItem::Tx {
                            start: a0,
                            len: a1 - a0,
                        });
                    }
                    y = seg_end;
                }
                let cut = mark.b_end.min(y1);
                if cut > y {
                    items.push(LayoutItem::Mk(cslice(piece, y - y0, cut - y0).to_string()));
                    y = cut;
                }
            }
            if y < y1 {
                let a0 = b_to_a(y, &marks);
                let a1 = b_to_a(y1, &marks);
                if a1 > a0 {
                    items.push(LayoutItem::Tx {
                        start: a0,
                        len: a1 - a0,
                    });
                }
            }
            pos = y1;
        }
    }
    items
}

fn items_json(items: &[LayoutItem]) -> Value {
    Value::Array(items.iter().map(LayoutItem::to_json).collect())
}

fn sub_diff(
    a: &[(char, String)],
    b: &[(char, String)],
    off_a: &[usize],
    a_lo: usize,
    a_hi: usize,
    b_lo: usize,
    b_hi: usize,
    patches: &mut Vec<Value>,
) -> bool {
    let ka: Vec<(&char, &String)> = a[a_lo..a_hi].iter().map(|(k, t)| (k, t)).collect();
    let kb: Vec<(&char, &String)> = b[b_lo..b_hi].iter().map(|(k, t)| (k, t)).collect();
    let ops = opcodes(&matching_blocks(&ka, &kb, ka.len() > 4000));
    let mut i = 0usize;
    while i < ops.len() {
        if ops[i].tag == Tag::Equal {
            i += 1;
            continue;
        }
        let ai1 = a_lo + ops[i].i1;
        let mut ai2 = a_lo + ops[i].i2;
        let bj1 = b_lo + ops[i].j1;
        let mut bj2 = b_lo + ops[i].j2;
        let ua: String;
        loop {
            let ua_i: String = a[ai1..ai2]
                .iter()
                .filter(|(k, _)| *k == 'u')
                .map(|(_, t)| ukey(t))
                .collect();
            let ub_i: String = b[bj1..bj2]
                .iter()
                .filter(|(k, _)| *k == 'u')
                .map(|(_, t)| ukey(t))
                .collect();
            if ua_i == ub_i {
                ua = ua_i;
                break;
            }
            i += 1;
            if i >= ops.len() {
                return false;
            }
            ai2 = a_lo + ops[i].i2;
            bj2 = b_lo + ops[i].j2;
        }
        let a_txt: String = a[ai1..ai2].iter().map(|(_, t)| t.as_str()).collect();
        let b_txt: String = b[bj1..bj2].iter().map(|(_, t)| t.as_str()).collect();
        i += 1;
        if a_txt == b_txt {
            continue;
        }
        let start = off_a
            .get(ai1)
            .copied()
            .unwrap_or_else(|| off_a.last().copied().unwrap_or(0) + a.last().map(|x| clen(&x.1)).unwrap_or(0));
        if ua.is_empty() {
            patches.push(json!({
                "r": start, "len": clen(&a_txt), "sha": seg_sha(&a_txt), "after": b_txt
            }));
            continue;
        }
        let es = match ent_spans(&plain(&a_txt), &plain(&b_txt)) {
            Some(es) => es,
            None => return false,
        };
        let items = layout_items(&b_txt, &es);
        patches.push(json!({
            "u": start, "len": clen(&a_txt), "sha": seg_sha(&a_txt), "items": items_json(&items)
        }));
    }
    true
}

/// → (patches, gap)；gap 非空即文字层差异（不可入池）。
pub fn diff_page(assembled: &str, target: &str) -> (Vec<Value>, Option<Value>) {
    let a = segments(assembled);
    let b = segments(target);
    let mut off_a = Vec::with_capacity(a.len());
    let mut acc = 0usize;
    for (_, t) in &a {
        off_a.push(acc);
        acc += clen(t);
    }
    let mut patches: Vec<Value> = Vec::new();
    if a.len() == b.len() {
        let mut ok = true;
        for i in 0..a.len() {
            let (ka, ta) = (&a[i].0, &a[i].1);
            let (kb, tb) = (&b[i].0, &b[i].1);
            if ta == tb {
                continue;
            }
            if *ka == 'm' && *kb == 'm' {
                patches.push(json!({
                    "m": off_a[i], "len": clen(ta), "sha": seg_sha(ta), "after": tb
                }));
                continue;
            }
            if *ka != 'u' || *kb != 'u' || ukey(ta) != ukey(tb) {
                ok = false;
                break;
            }
            let es = match ent_spans(&plain(ta), &plain(tb)) {
                Some(es) => es,
                None => {
                    ok = false;
                    break;
                }
            };
            let items = layout_items(tb, &es);
            patches.push(json!({
                "u": off_a[i], "len": clen(ta), "sha": seg_sha(ta), "items": items_json(&items)
            }));
        }
        if ok {
            return (patches, None);
        }
        patches.clear();
    }
    if sub_diff(&a, &b, &off_a, 0, a.len(), 0, b.len(), &mut patches) {
        return (patches, None);
    }
    (
        Vec::new(),
        Some(json!({
            "why": "unaligned text units",
            "asm": cslice(assembled, 0, 220),
            "tgt": cslice(target, 0, 220),
        })),
    )
}

fn rebuild(items: &[LayoutItem], base: &str) -> Result<String, PatchMiss> {
    let base_len = clen(base);
    let mut out = String::new();
    for it in items {
        match it {
            LayoutItem::Mk(s) => out.push_str(s),
            LayoutItem::Tx { start, len } => {
                if *start + *len > base_len {
                    return Err(PatchMiss("tx out of range".to_string()));
                }
                out.push_str(cslice(base, *start, *start + *len));
            }
        }
    }
    Ok(out)
}

/// 按码点偏移降序应用补丁；每步校验原形哈希。
pub fn apply_patches(text: &str, patches: &[Value]) -> Result<String, PatchMiss> {
    let mut ops: Vec<(usize, char, &Value)> = Vec::with_capacity(patches.len());
    for p in patches {
        let (key, ch) = if p.get("u").is_some() {
            ("u", 'u')
        } else if p.get("r").is_some() {
            ("r", 'r')
        } else {
            ("m", 'm')
        };
        let start = p.get(key).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        ops.push((start, ch, p));
    }
    ops.sort_by_key(|(s, _, _)| std::cmp::Reverse(*s));
    let mut out = text.to_string();
    for (start, key, p) in ops {
        let ln = p.get("len").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let total = clen(&out);
        if start + ln > total {
            return Err(PatchMiss(format!("{key} out of range at {start}")));
        }
        let seg = cslice(&out, start, start + ln).to_string();
        let want = p.get("sha").and_then(|v| v.as_str()).unwrap_or("");
        if seg_sha(&seg) != want {
            return Err(PatchMiss(format!("{key} segment hash mismatch at {start}")));
        }
        let new = if key == 'u' {
            let items: Vec<LayoutItem> = p
                .get("items")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(LayoutItem::from_json).collect())
                .unwrap_or_default();
            rebuild(&items, &plain(&seg))?
        } else {
            p.get("after").and_then(|v| v.as_str()).unwrap_or("").to_string()
        };
        out = csplice(&out, start, start + ln, &new);
    }
    Ok(out)
}

pub fn pool_bytes(patches: &[Value]) -> usize {
    let mut n = 0usize;
    for p in patches {
        if p.get("m").is_some() || p.get("r").is_some() {
            n += p.get("after").and_then(|v| v.as_str()).map(clen).unwrap_or(0);
        } else {
            for it in p.get("items").and_then(|v| v.as_array()).into_iter().flatten() {
                if it.get(0).and_then(|v| v.as_str()) == Some("mk") {
                    n += it.get(1).and_then(|v| v.as_str()).map(clen).unwrap_or(0);
                } else {
                    n += 6;
                }
            }
        }
    }
    n
}

pub struct PoolStore {
    root: PathBuf,
    dict: OnceLock<Result<Vec<String>, String>>,
}

impl PoolStore {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            dict: OnceLock::new(),
        }
    }

    fn dict(&self) -> Result<&Vec<String>, String> {
        let slot = self.dict.get_or_init(|| codec::load_dict(&self.root.join(DICT_FILE)));
        match slot {
            Ok(v) => Ok(v),
            Err(e) => Err(e.clone()),
        }
    }

    pub fn path(&self, slug: &str) -> PathBuf {
        self.root.join(POOL_DIR).join(format!("{slug}.json"))
    }

    pub fn load(&self, slug: &str) -> Result<Vec<Value>, String> {
        let p = self.path(slug);
        if !p.exists() {
            return Ok(Vec::new());
        }
        let text = std::fs::read_to_string(&p).map_err(|e| format!("池不可读：{e}"))?;
        let payload: Value = serde_json::from_str(&text).map_err(|e| format!("池 JSON 非法：{e}"))?;
        if payload.get("schema").and_then(|v| v.as_str()) == Some(codec::SCHEMA_COL) {
            let unpacked = codec::unpack_pool(&payload, self.dict()?)?;
            return Ok(unpacked
                .get("patches")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default());
        }
        Ok(payload
            .get("patches")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default())
    }

    pub fn write(&self, slug: &str, patches: &[Value], stats: &Value) -> Result<(), String> {
        let dir = self.root.join(POOL_DIR);
        std::fs::create_dir_all(&dir).map_err(|e| format!("建池目录失败：{e}"))?;
        let payload = json!({
            "schema": SCHEMA,
            "slug": slug,
            "generated_by": "sep assembly pool",
            "note": "格式层残差补丁：m=标记段、u=单元布局、r=纯布局区段；禁含散文",
            "stats": stats,
            "patches": patches,
        });
        // 逐件阶段先写紧凑 v4 暂存；全部件完成后由 codec::repack_pools 统一重建字典
        // 并打包为 col/1（新 mk 字符串要先汇总才能进字典）。
        codec::dump_pool(&payload, &dir.join(format!("{slug}.json")), true)
    }

    pub fn remove(&self, slug: &str) {
        let p = self.path(slug);
        if p.exists() {
            let _ = std::fs::remove_file(p);
        }
    }

    /// 供测试与诊断：显式加载字典条目。
    pub fn entries(&self) -> Result<&Vec<String>, String> {
        self.dict()
    }
}

/// 便捷：无 state 的一次性加载（测试与单件诊断）。
pub fn load_pool_with(root: &Path, slug: &str) -> Result<Vec<Value>, String> {
    PoolStore::new(root).load(slug)
}

/// 列出字典索引（列式打包用）。
pub fn dict_map(entries: &[String]) -> HashMap<String, usize> {
    codec::dict_index(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_marks_and_text() {
        let s = "a<p>b</p> c";
        let segs = segments(s);
        let joined: String = segs.iter().map(|(_, t)| t.as_str()).collect();
        assert_eq!(joined, s);
        assert!(segs.iter().any(|(k, t)| *k == 'u' && t == "a"));
        assert!(segs.iter().any(|(k, t)| *k == 'm' && t == "<p>"));
    }

    #[test]
    fn diff_and_apply_simple_markup() {
        let asm = "<p>Hello <b>world</b> today.</p>\n";
        let tgt = "<p>Hello <strong>world</strong> today.</p>\n";
        let (patches, gap) = diff_page(asm, tgt);
        assert!(gap.is_none(), "gap={gap:?}");
        let out = apply_patches(asm, &patches).expect("apply");
        assert_eq!(out, tgt);
    }

    #[test]
    fn diff_rejects_text_change() {
        let (patches, gap) = diff_page("<p>Hello world.</p>", "<p>Hello there.</p>");
        assert!(patches.is_empty());
        assert!(gap.is_some());
    }

    #[test]
    fn layout_items_entity_width() {
        let es = ent_spans("&nbsp;", " ").expect("空白类实体差");
        let items = layout_items(" ", &es);
        assert_eq!(items, vec![LayoutItem::Mk(" ".to_string())]);
    }
}
