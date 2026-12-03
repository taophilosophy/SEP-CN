//! 字符偏移助手：Python 的 `len`／切片按 Unicode 码点计，Rust `&str` 按字节。
//! 装配链的补丁偏移、`plain` 坐标一律是码点偏移，必须经此换算。

pub fn clen(s: &str) -> usize {
    s.chars().count()
}

/// 第 `cidx` 个码点的字节位置；越界返回 `s.len()`。
pub fn cbyte(s: &str, cidx: usize) -> usize {
    if cidx == 0 {
        return 0;
    }
    s.char_indices().nth(cidx).map(|(b, _)| b).unwrap_or(s.len())
}

/// 码点区间切片（Python `s[a:b]`）。
pub fn cslice(s: &str, start: usize, end: usize) -> &str {
    let a = cbyte(s, start);
    let b = cbyte(s, end.max(start));
    &s[a..b]
}

/// 码点区间替换（Python `s[:a] + repl + s[b:]`）。
pub fn csplice(s: &str, start: usize, end: usize, repl: &str) -> String {
    let a = cbyte(s, start);
    let b = cbyte(s, end.max(start));
    let mut out = String::with_capacity(s.len() + repl.len());
    out.push_str(&s[..a]);
    out.push_str(repl);
    out.push_str(&s[b..]);
    out
}

/// Python `str.isspace`：含 `\x1c-\x1f` 与 `\x85`（`char::is_whitespace` 不含前四个）。
pub fn py_isspace(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{1c}'..='\u{1f}')
}
