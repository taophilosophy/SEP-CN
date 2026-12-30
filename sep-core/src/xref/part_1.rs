//! `xref.rs` 子模块 part_1（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) const SOURCES_REL: &str = "baseline/xref/sources.json";

pub(crate) const CATALOG_REL: &str = "baseline/xref/catalog.jsonl";

pub(crate) const TEXT_PREFIX: &str = "translations/";

pub(crate) const SOURCE_SCHEMA: &str = "sep-cn-xref-sources/1";

pub(crate) const ITEM_SCHEMA: &str = "sep-cn-xref-item/1";

pub(crate) const TEXT_SCHEMA: &str = "sep-cn-xref-text/1";

pub(crate) const KNOWN_LANGS: &[&str] = &[
    "ru", "pt", "ja", "fa", "tr", "zh", "zh-Hans", "zh-Hant", "fr", "it", "es", "de", "ko", "ar", "pl",
];

pub(crate) const REASONS: &[&str] = &[
    "self_project",
    "machine_translation",
    "ai_translation",
    "no_author",
    "no_affiliation",
    "anonymous",
    "nonacademic",
    "unreachable",
    "copyright",
    "duplicate",
    "outdated_only",
    "other",
];

pub(crate) const SELF_MARKERS: &[&str] = &["taophilosophy/sep-cn", "rivensa/sep-cn", "taophilosophy.github.io"];

/// 逐段问题台账（每条 admitted 一份，可选；有则须与其 `ref-errata` 行闭合）。
pub(crate) const ISSUES_PREFIX: &str = "baseline/xref/eval/issues/";

/// 跨条勘误交接表（Q16）；`status=open` 行须与 issues 台账一一对应。
pub(crate) const REF_ERRATA_REL: &str = "baseline/xref/eval/ref-errata.tsv";

/// 版次原文标准化索引（§13.2／Q10）：`status=OK` 的 `path` 须存在，盘上不得有未登记文件。
pub(crate) const SRC_MANIFEST_REL: &str = "baseline/xref/src/manifest.jsonl";

pub(crate) const SRC_PREFIX: &str = "baseline/xref/src/";

pub(crate) const REFETCH_POLICIES: &[&str] = &["allow", "approval_required", "deny"];

/// `src/` 抽取器版本：改动 `blocks_to_paras` 的判定逻辑即递增，manifest 与幂等判据都记此值，
/// 保证「抽取器改进 → 产物必然重生成」而不是被旧哈希判为最新。
pub(crate) const SRC_PARSER_REV: &str = "2026-12-24.4";

pub(crate) const ISSUE_HEAD: &[&str] = &["p_id", "type", "finding", "evidence", "suggestion", "status"];

pub(crate) const ERRATA_HEAD: &[&str] = &[
    "item_id",
    "slug",
    "lang",
    "p_id",
    "type",
    "defect",
    "basis",
    "handling",
    "disposition",
    "handoff",
    "status",
    "date",
];

/// `src-fetch` 单件抓取结果：`(slug, (HTTP 状态, 原始字节) 或错误详情)`。
pub(crate) type FetchedSource = (String, Result<(u16, Vec<u8>), String>);

/// 英侧节块：`(节标题, [(src 索引, 行号, 字符数)])`。
pub(crate) type SectionBlock = (String, Vec<(usize, usize, usize)>);

pub(crate) struct Dataset {
    pub(crate) sources: Vec<Value>,
    pub(crate) items: Vec<Value>,
    pub(crate) violations: Vec<String>,
}

pub(crate) fn text_of<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

/// 语义归一（ADR-0133 §2.3c 宽组）：把译文正文的**格式层**差异归到规范形，
/// 使 markdownlint 合法化（MD003／MD004／MD009／MD012／MD022／MD034／MD047／MD049／MD050／MD060）
/// 不改变 `norm_sha256`；文字层面的改动仍会改变哈希。
///
/// 归一链（顺序固定，反复调用结果不变）：
/// 1. 换行 CRLF／CR → LF，Unicode NFC；
/// 2. 每行去行尾空白（MD009）；
/// 3. 围栏代码块（``` ／ ~~~）内只做第 2 步，其余规则不动；
/// 4. 无序列表符 `- `／`+ ` → `* `（MD004）；
/// 5. 强调／加粗的 `_` 定界 → `*`（MD049／MD050；词内下划线不动，求成对）；
/// 6. 自动链接 `<https://…>` → `https://…`（MD034 的归一方向）；
/// 7. 表格行管道空白与分隔行归一（MD060）；
/// 8. ATX 标题去闭尾 `#`（MD003 atx）并在前后补空行（MD022）；
/// 9. 连续空行折为 1（MD012）；文末恰一个换行（MD047）。
pub(crate) fn norm_text(text: &str) -> String {
    use unicode_normalization::UnicodeNormalization;

    let lf = text.replace("\r\n", "\n").replace('\r', "\n");
    let nfc: String = lf.nfc().collect();

    // (行文本, 是否围栏内, 是否标题)
    let mut lines: Vec<(String, bool, bool)> = Vec::new();
    let mut in_fence = false;
    for raw in nfc.split('\n') {
        let tr = raw.trim_end();
        let t = tr.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            in_fence = !in_fence;
            lines.push((tr.to_string(), true, false));
            continue;
        }
        if in_fence {
            lines.push((tr.to_string(), true, false));
            continue;
        }
        let mut s = norm_list_marker(tr);
        let mut heading = false;
        if let Some(lvl) = heading_level(&s) {
            s = norm_heading_line(&s, lvl);
            heading = true;
        }
        s = norm_emphasis(&s);
        s = norm_autolinks(&s);
        if let Some(tbl) = norm_table_row(&s) {
            s = tbl;
        }
        lines.push((s, false, heading));
    }

    // 标题前后补空行（MD022）、连续空行折一（MD012）。
    let mut out: Vec<String> = Vec::new();
    for i in 0..lines.len() {
        let (s, _fence, heading) = &lines[i];
        if s.is_empty() {
            if out.is_empty() || out.last().map(|x| x.is_empty()).unwrap_or(false) {
                continue;
            }
            out.push(String::new());
            continue;
        }
        if *heading {
            if !out.is_empty() && !out.last().unwrap().is_empty() {
                out.push(String::new());
            }
            out.push(s.clone());
            if i + 1 < lines.len() && !lines[i + 1].0.is_empty() {
                out.push(String::new());
            }
            continue;
        }
        out.push(s.clone());
    }
    while out.last().map(|x| x.is_empty()).unwrap_or(false) {
        out.pop();
    }
    let mut res = out.join("\n");
    res.push('\n');
    res
}

/// 归一文本的 SHA-256，写 `catalog.jsonl` 的 `norm_sha256`。
pub(crate) fn norm_hash(text: &str) -> String {
    crate::hex_lower(Sha256::digest(norm_text(text).as_bytes()))
}

/// 无序列表符 `- `／`+ ` → `* `（保留前导缩进；`---` 等非列表行不动）。
/// 同行嵌套的列表符序列逐层处理（如 `- - -, 2007` → `* * -, 2007`），保证幂等。
pub(crate) fn norm_list_marker(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    loop {
        let indent_len = rest.len() - rest.trim_start().len();
        let body = &rest[indent_len..];
        let mut chars = body.chars();
        let Some(c) = chars.next() else { break };
        if c != '-' && c != '+' {
            break;
        }
        let after = chars.as_str();
        if !(after.starts_with(' ') || after.starts_with('\t')) {
            break;
        }
        out.push_str(&rest[..indent_len]);
        out.push_str("* ");
        rest = after.trim_start();
    }
    out.push_str(rest);
    out
}

/// ATX 标题级别（1–6）；允许 ≤3 空格前导（CommonMark）。
pub(crate) fn heading_level(line: &str) -> Option<usize> {
    let t = line.trim_start();
    let n = t.chars().take_while(|c| *c == '#').count();
    if (1..=6).contains(&n) {
        let rest = &t[n..];
        if rest.starts_with(' ') || rest.starts_with('\t') {
            return Some(n);
        }
    }
    None
}

/// 标题行规范化：`#  标题 ##` → `# 标题`（去闭尾 `#`、折叠标记后空白）。
pub(crate) fn norm_heading_line(line: &str, lvl: usize) -> String {
    let t = line.trim_start();
    let content = t[lvl..].trim();
    let mut c = content.trim_end_matches('#').trim_end();
    if c.is_empty() {
        c = "";
    }
    format!("{} {}", "#".repeat(lvl), c)
}

/// 强调／加粗 `_` 定界符 → `*`；词内下划线不动（行内代码与 `$…$` 数学跨度内不动）。
pub(crate) fn norm_emphasis(line: &str) -> String {
    let cs: Vec<char> = line.chars().collect();
    let n = cs.len();
    let mut protected = vec![false; n];

    // 行内代码跨度：成对反引号（跑长相等）。
    let mut i = 0usize;
    while i < n {
        if cs[i] == '`' {
            let mut j = i;
            while j < n && cs[j] == '`' {
                j += 1;
            }
            let k = j - i;
            let mut m = j;
            let mut close: Option<usize> = None;
            while m < n {
                if cs[m] == '`' {
                    let mut e = m;
                    while e < n && cs[e] == '`' {
                        e += 1;
                    }
                    if e - m == k {
                        close = Some(e);
                        break;
                    }
                    m = e;
                } else {
                    m += 1;
                }
            }
            if let Some(e) = close {
                for p in &mut protected[i..e] {
                    *p = true;
                }
                i = e;
            } else {
                i = j;
            }
        } else {
            i += 1;
        }
    }
    // 数学跨度 $…$（同行成对）。
    let mut i = 0usize;
    while i < n {
        if cs[i] == '$' && !protected[i] {
            let mut m = i + 1;
            let mut close: Option<usize> = None;
            while m < n {
                if cs[m] == '$' && !protected[m] {
                    close = Some(m);
                    break;
                }
                m += 1;
            }
            if let Some(e) = close {
                for p in &mut protected[i..=e] {
                    *p = true;
                }
                i = e + 1;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }

    let mut out = cs.clone();
    let mut i = 0usize;
    while i < n {
        if cs[i] != '_' || protected[i] {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n && cs[j] == '_' && !protected[j] {
            j += 1;
        }
        let run = j - i;
        if run > 3 {
            i = j;
            continue;
        }
        let prev = if i > 0 { Some(cs[i - 1]) } else { None };
        let next = if j < n { Some(cs[j]) } else { None };
        let prev_ws = prev.map(|c| c.is_whitespace()).unwrap_or(true);
        let next_ws = next.map(|c| c.is_whitespace()).unwrap_or(true);
        let prev_al = prev.map(|c| c.is_alphanumeric()).unwrap_or(false);
        let next_al = next.map(|c| c.is_alphanumeric()).unwrap_or(false);
        let intraword = prev_al && next_al;
        let can_open = !next_ws && !intraword;
        let can_close = !prev_ws && !intraword;

        if can_open || can_close {
            // 找同跑长的成对定界。
            let mut k = j;
            let mut found: Option<usize> = None;
            while k < n {
                if cs[k] == '_' && !protected[k] {
                    let mut e = k;
                    while e < n && cs[e] == '_' && !protected[e] {
                        e += 1;
                    }
                    let rlen = e - k;
                    if rlen == run {
                        let p = cs[k - 1];
                        let nx = if e < n { Some(cs[e]) } else { None };
                        let p_ws = p.is_whitespace();
                        let p_al = p.is_alphanumeric();
                        let nx_al = nx.map(|c| c.is_alphanumeric()).unwrap_or(false);
                        let close_ok = !p_ws && !(p_al && nx_al);
                        // 和前一个跑合起来看：仅当这段能作 close 且前文有可开。
                        if close_ok && k > i {
                            found = Some(e);
                            break;
                        }
                    }
                    k = e;
                } else {
                    k += 1;
                }
            }
            if let Some(e) = found {
                for c in &mut out[i..j] {
                    *c = '*';
                }
                let k = e - run;
                for c in &mut out[k..e] {
                    *c = '*';
                }
                i = e;
                continue;
            }
        }
        i = j;
    }
    out.into_iter().collect()
}

/// 自动链接 `<scheme:…>` → `scheme:…`（MD034 的归一方向；非 URL 的 `<…>` 不动）。
pub(crate) fn norm_autolinks(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(p) = rest.find('<') {
        out.push_str(&rest[..p]);
        let after = &rest[p + 1..];
        if let Some(q) = after.find('>') {
            let inner = &after[..q];
            let has_ws = inner.chars().any(|c| c.is_whitespace());
            let has_lt = inner.contains('<');
            // 与 MD034 的裸 URL／email 识别对齐：scheme、`www.` 开头、或含 `@` 的 email；
            // 其余 `<…>`（如 `<que>`、`<M>`）不动。
            let scheme_ok = inner.contains("://")
                || inner.starts_with("mailto:")
                || inner.starts_with("www.")
                || (inner.contains('@') && inner.contains('.'));
            if !inner.is_empty() && !has_ws && !has_lt && scheme_ok {
                out.push_str(inner);
                rest = &after[q + 1..];
                continue;
            }
        }
        out.push('<');
        rest = &rest[p + 1..];
    }
    out.push_str(rest);
    out
}

/// 表格行归一（MD060）：`| a | b |` → `|a|b|`；分隔行 → `:-`／`-:`／`:-:`／`-`。
/// 仅当整行以 `|` 开头且以 `|` 结尾时处理（其余行返回 None）。
pub(crate) fn norm_table_row(line: &str) -> Option<String> {
    let t = line.trim();
    if !t.starts_with('|') || !t.ends_with('|') || t.len() < 2 {
        return None;
    }
    let inner = &t[1..t.len() - 1];
    // 按未转义 `|` 分格（保留 `\|`、反斜杠）。
    let mut cells: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut esc = false;
    for c in inner.chars() {
        if esc {
            cur.push(c);
            esc = false;
        } else if c == '\\' {
            cur.push(c);
            esc = true;
        } else if c == '|' {
            cells.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    cells.push(cur);

    let all_delim = cells.iter().all(|c| {
        let s = c.trim();
        !s.is_empty() && s.chars().all(|ch| ch == '-' || ch == ':') && s.contains('-')
    });
    let mut parts: Vec<String> = Vec::new();
    if all_delim {
        for c in &cells {
            let s = c.trim();
            let left = s.starts_with(':');
            let right = s.ends_with(':');
            parts.push(match (left, right) {
                (true, true) => ":-:".to_string(),
                (true, false) => ":-".to_string(),
                (false, true) => "-:".to_string(),
                (false, false) => "-".to_string(),
            });
        }
    } else {
        for c in &cells {
            parts.push(c.trim().to_string());
        }
    }
    Some(format!("|{}|", parts.join("|")))
}
