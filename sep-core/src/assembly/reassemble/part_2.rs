//! `assembly/reassemble.rs` 子模块 part_2（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn char_vec(s: &str) -> Vec<char> {
    s.chars().collect()
}

pub(crate) fn chars_to_string(v: &[char]) -> String {
    v.iter().collect()
}

// ------------------------------------------------------------ 扫描基础 ----

/// 去 md 记号后的可见串 + 位置映射（`reassemble.py::_stripped_map`）。
pub(crate) fn stripped_map(s: &str) -> (Vec<char>, Vec<usize>) {
    let chars = char_vec(s);
    let n = chars.len();
    let mut out: Vec<char> = Vec::new();
    let mut pos: Vec<usize> = Vec::new();
    let mut stack = 0usize;
    let mut i = 0usize;
    while i < n {
        if i + 1 < n && chars[i] == '[' && chars[i + 1] == '^' {
            let mut j = i + 2;
            while j < n && chars[j] != ']' {
                j += 1;
            }
            if j < n && !chars[i + 2..j].iter().any(|c| py_isspace(*c)) {
                i = j + 1;
                continue;
            }
        }
        if i + 1 < n && (chars[i] == '_' || chars[i] == '^') && chars[i + 1] == '{' {
            stack += 1;
            i += 2;
            continue;
        }
        let c = chars[i];
        if c == '}' && stack > 0 {
            stack -= 1;
            i += 1;
            continue;
        }
        if c == '*' || c == '\\' {
            i += 1;
            continue;
        }
        out.push(c);
        pos.push(i);
        i += 1;
    }
    (out, pos)
}

/// 词界出现位置（ASCII 字母数字为界，`_occ_positions` 同式）。
pub(crate) fn occ_positions(flat: &[char], t: &[char]) -> Vec<usize> {
    let mut out = Vec::new();
    if t.is_empty() || t.len() > flat.len() {
        return out;
    }
    for p in 0..=flat.len() - t.len() {
        if flat[p..p + t.len()] != *t {
            continue;
        }
        if p > 0 && flat[p - 1].is_ascii_alphanumeric() {
            continue;
        }
        if p + t.len() < flat.len() && flat[p + t.len()].is_ascii_alphanumeric() {
            continue;
        }
        out.push(p);
    }
    out
}

/// 锚文左侧最后两个词（小写；`_lead_ctx` 同式）。
pub(crate) fn lead_ctx(flat: &[char], i: usize) -> String {
    let pre: String = flat[..i].iter().collect();
    let pre = CITE_ANY_RE.replace_all(&pre, "");
    let pre = VIS_NUM_RE.replace_all(&pre, "");
    let pre = DOLLAR_SPAN_RE.replace_all(&pre, "");
    let pre = WS_RE.replace_all(&pre, " ").trim().to_lowercase();
    let pre = LEAD_BQ_RE.replace_all(&pre, "").to_string();
    let pre = LEAD_MARK_RE.replace_all(&pre, "").trim().to_string();
    let mut parts: Vec<&str> = if pre.is_empty() {
        Vec::new()
    } else {
        pre.split(' ').collect()
    };
    parts.retain(|w| w.chars().any(|c| c.is_ascii_alphabetic()));
    let tail: Vec<&str> = if parts.len() > 2 {
        parts[parts.len() - 2..].to_vec()
    } else {
        parts
    };
    tail.join(" ")
}

pub(crate) fn inline_end(chars: &[char], i: usize) -> Option<usize> {
    let n = chars.len();
    let mut j = i;
    while j < n {
        if chars[j] == '\\' {
            j += 2;
            continue;
        }
        if chars[j] == '$' {
            return Some(j);
        }
        j += 1;
    }
    None
}

pub(crate) fn display_end(chars: &[char], i: usize) -> Option<usize> {
    let n = chars.len();
    let mut j = i;
    while j < n {
        if chars[j] == '\\' {
            j += 2;
            continue;
        }
        if j + 1 < n && chars[j] == '$' && chars[j + 1] == '$' {
            return Some(j);
        }
        if chars[j] == '$' {
            let k = inline_end(chars, j + 1)?;
            if k + 1 < n && chars[k] == '$' && chars[k + 1] == '$' {
                return None;
            }
            j = k + 1;
            continue;
        }
        j += 1;
    }
    None
}

/// 行内数学区间（字符下标；`_math_spans` 同判据、不占有）。
pub(crate) fn math_spans(s: &str) -> Vec<(usize, usize)> {
    let chars = char_vec(s);
    let n = chars.len();
    let mut spans = Vec::new();
    let mut i = 0usize;
    while i < n {
        let c = chars[i];
        if c == '\\' && i + 1 < n {
            i += 2;
            continue;
        }
        if c != '$' {
            i += 1;
            continue;
        }
        if i + 1 < n && chars[i + 1] == '$' {
            if let Some(j) = display_end(&chars, i + 2) {
                spans.push((i, j + 2));
                i = j + 2;
                continue;
            }
        } else if let Some(j) = inline_end(&chars, i + 1) {
            spans.push((i, j + 1));
            i = j + 1;
            continue;
        }
        i += 1;
    }
    spans
}

#[derive(Clone)]
pub(crate) struct LinkRec {
    pub(crate) text: String,
    pub(crate) href: String,
    pub(crate) lead: String,
}

pub(crate) fn parse_links(v: Option<&Value>) -> Vec<LinkRec> {
    let mut out = Vec::new();
    for x in v.and_then(|v| v.as_array()).into_iter().flatten() {
        out.push(LinkRec {
            text: x.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            href: x.get("href").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            lead: x.get("lead").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        });
    }
    out
}

pub(crate) fn parse_note_forms(v: Option<&Value>) -> Option<Vec<(String, Option<String>)>> {
    let arr = v?.as_array()?;
    Some(
        arr.iter()
            .map(|x| {
                (
                    x.get("n").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    x.get("form").and_then(|v| v.as_str()).map(String::from),
                )
            })
            .collect(),
    )
}

pub(crate) fn parse_char_list_map(v: Option<&Value>) -> Option<HashMap<char, Vec<String>>> {
    let obj = v?.as_object()?;
    let mut m = HashMap::new();
    for (k, val) in obj {
        if let Some(c) = k.chars().next() {
            let list: Vec<String> = val
                .as_array()
                .map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect())
                .unwrap_or_default();
            m.insert(c, list);
        }
    }
    Some(m)
}

pub(crate) fn parse_char_str_map(v: Option<&Value>) -> Option<HashMap<char, String>> {
    let obj = v?.as_object()?;
    let mut m = HashMap::new();
    for (k, val) in obj {
        if let Some(c) = k.chars().next() {
            m.insert(c, val.as_str().unwrap_or("").to_string());
        }
    }
    Some(m)
}

pub(crate) fn parse_math_dollars(v: Option<&Value>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for x in v.and_then(|v| v.as_array()).into_iter().flatten() {
        if let Some(a) = x.as_array()
            && a.len() >= 2
        {
            out.push((
                a[0].as_str().unwrap_or("").to_string(),
                a[1].as_str().unwrap_or("").to_string(),
            ));
        }
    }
    out
}

// ------------------------------------------------------------ 段落装配 ----

/// 行内公式体内指纹（`_blank_dollars` 同式）。
pub(crate) fn blank_dollars(body: &str) -> String {
    let body = WS_RE.replace_all(body, "").to_string();
    let body = body.replace("\\$", "\x00").replace('$', "\x00");
    sha1_16(&body)
}

pub(crate) fn strip_sup_wrap(f: &str) -> String {
    STRIP_SUP_RE
        .captures(f)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
        .unwrap_or_else(|| f.to_string())
}

pub(crate) fn supsub_inner(x: &str, mp: Option<&HashMap<char, char>>) -> String {
    if !x.chars().any(|c| SUPSUB_ENT.contains_key(&c)) {
        if let Some(m) = mp
            && !x.is_empty()
            && x.chars().all(|c| m.contains_key(&c))
        {
            return x.chars().map(|c| format!("&#{};", c as u32)).collect();
        }
        return x.to_string();
    }
    x.chars()
        .map(|c| {
            SUPSUB_ENT
                .get(&c)
                .map(|s| s.to_string())
                .unwrap_or_else(|| c.to_string())
        })
        .collect()
}

/// `_{…}`/`^{…}` → 标签（平衡花括号，内层优先）。
pub(crate) fn replace_supsub(s: &str, lead: char, tag: &str, mp: &HashMap<char, char>) -> String {
    let chars = char_vec(s);
    let n = chars.len();
    let mut res = String::new();
    let mut i = 0usize;
    loop {
        let mut found = None;
        let mut k = i;
        while k + 1 < n {
            if chars[k] == lead && chars[k + 1] == '{' {
                found = Some(k);
                break;
            }
            k += 1;
        }
        let Some(j) = found else {
            res.push_str(&chars_to_string(&chars[i..]));
            break;
        };
        let mut p = j;
        while p > 0 && chars[p - 1].is_ascii_alphabetic() {
            p -= 1;
        }
        if p > 0 && chars[p - 1] == '\x12' && p < j {
            res.push_str(&chars_to_string(&chars[i..j + 2]));
            i = j + 2;
            continue;
        }
        let mut depth = 1i32;
        let mut k2 = j + 2;
        while k2 < n && depth > 0 {
            if chars[k2] == '{' {
                depth += 1;
            } else if chars[k2] == '}' {
                depth -= 1;
            }
            k2 += 1;
        }
        if depth > 0 {
            res.push_str(&chars_to_string(&chars[i..]));
            break;
        }
        let inner = chars_to_string(&chars[j + 2..k2 - 1]);
        res.push_str(&chars_to_string(&chars[i..j]));
        let inner2 = replace_supsub(&inner, lead, tag, mp);
        res.push_str(&format!("<{tag}>{}</{tag}>", supsub_inner(&inner2, Some(mp))));
        i = k2;
    }
    res
}

pub(crate) fn table_restore(
    tag: &str,
    table: Option<&crate::yuanwen::macros::MacroTable>,
    uses: &[String],
    use_idx: &mut usize,
) -> String {
    let tag = tag.replace("&#42;", "*");
    // `\\<` → `\<`（C 消毒逆序；正则 `\\\\(?=<)` 的 lookahead 手写）
    let chars = char_vec(&tag);
    let mut buf = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '\\' && i + 2 < chars.len() && chars[i + 1] == '\\' && chars[i + 2] == '<' {
            buf.push('\\');
            i += 2;
            continue;
        }
        buf.push(chars[i]);
        i += 1;
    }
    let tag = buf.replace("&#124;", "|");
    let tag = STRIP_IMG_SRC_RE.replace_all(&tag, "$1").to_string();
    // 原始 HTML 表格不走 inline_md_to_html，表内 `[^key]` 引注标记须在此剥除
    // （C 的 link_citations 会把标记插进表格单元格；note 标记保留待 note_ref 处理）。
    let tag = strip_cite_markers(&tag);
    unstash_math_tbl(&tag, table, uses, use_idx)
}

/// 表内 inline `$…$` 配对：遇 `<` 即停（不跨 `</td><td>` 配对）。
pub(crate) fn inline_end_tbl(chars: &[char], i: usize) -> Option<usize> {
    let n = chars.len();
    let mut j = i;
    while j < n {
        if chars[j] == '\\' {
            j += 2;
            continue;
        }
        if chars[j] == '<' {
            return None;
        }
        if chars[j] == '$' {
            return Some(j);
        }
        j += 1;
    }
    None
}

/// 片段内是否已含 TeX 数学定界符（`\(`／`\)`／`\[`／`\]`）。
pub(crate) fn has_tex_delim(chars: &[char]) -> bool {
    let s = chars_to_string(chars);
    s.contains("\\(") || s.contains("\\)") || s.contains("\\[") || s.contains("\\]")
}

pub(crate) fn unstash_math_tbl(
    t: &str,
    table: Option<&crate::yuanwen::macros::MacroTable>,
    uses: &[String],
    use_idx: &mut usize,
) -> String {
    let chars = char_vec(t);
    let n = chars.len();
    let mut out = String::new();
    let mut i = 0usize;
    while i < n {
        if chars[i] == '\\' && i + 1 < n {
            out.push(chars[i]);
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if i + 1 < n && chars[i] == '$' && chars[i + 1] == '$' {
            if let Some(j) = display_end(&chars, i + 2) {
                let body: String = chars[i + 2..j].iter().collect();
                let body = match table {
                    Some(tb) => collapse_body(&body, tb, uses, use_idx),
                    None => body,
                };
                out.push_str("\\[");
                out.push_str(&body);
                out.push_str("\\]");
                i = j + 2;
                continue;
            }
            // 未闭合的 `$$…$`（dutch-book `\($1\)`→`$$1$` 判例）：上游是
            // 「行内数学体以字面 `$` 开头」，还原为 `\(` + 字面 `$` + 体 + `\)`，
            // C 再输出同一 `$`+体+`$` 形态。
            if let Some(j) = inline_end_tbl(&chars, i + 2) {
                out.push_str("\\(");
                out.push_str(&chars_to_string(&chars[i + 1..j]));
                out.push_str("\\)");
                i = j + 1;
                continue;
            }
            // 连闭合 `$` 都没有：两个 `$` 都是字面，整体保留。
            out.push_str("$$");
            i += 2;
            continue;
        } else if chars[i] == '$'
            && let Some(j) = inline_end_tbl(&chars, i + 1)
        {
            if has_tex_delim(&chars[i + 1..j]) {
                // 内层已有 `\(…\)`（epistemology-bayesian 判例）：原样留给 C 的
                // `$…$` 分支，避免转成嵌套/错配的 `\( … \)30`。
                out.push_str(&chars_to_string(&chars[i..=j]));
                i = j + 1;
                continue;
            }
            let body: String = chars[i + 1..j].iter().collect();
            let body = match table {
                Some(tb) => collapse_body(&body, tb, uses, use_idx),
                None => body,
            };
            out.push_str("\\(");
            out.push_str(&body);
            out.push_str("\\)");
            i = j + 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}
