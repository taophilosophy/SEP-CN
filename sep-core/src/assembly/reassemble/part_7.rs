//! `assembly/reassemble.rs` 子模块 part_7（ADR-0147 拆分；行为不变）。
use super::*;

/// md 全文 → 正文 HTML（`assemble` 的 `ra.reassemble_article` 入口）。
pub(crate) fn reassemble_article(md: &str, authors: &[String], led: Option<&Value>) -> String {
    reassemble_with_misses(md, authors, led).0
}

/// 同 [`reassemble_article`]，并返回未消费的内部链接账条目（`link_misses`）。
pub(crate) fn reassemble_with_misses(
    md: &str,
    authors: &[String],
    led: Option<&Value>,
) -> (String, Vec<(String, String)>) {
    let mut ra = Reassembler::new();
    let html = ra.run(md, authors, led);
    let misses = ra.link_misses();
    (html, misses)
}

/// 同源求值：复刻 `convert_entry` 主链（`convert_from_parts` 同式）。
pub(crate) fn convert_from_parts(
    slug: &str,
    title: &str,
    authors: &[String],
    article_html: &str,
    notes_html: Option<&str>,
) -> String {
    let authors: Vec<&String> = authors.iter().filter(|a| !a.trim().is_empty()).collect();
    let article = yuanwen::strip_closed_comments(article_html);
    let (article, stash) = yuanwen::protect_cross_block_math(&article);
    let mut ctx = yuanwen::render::Ctx::new(slug);
    yuanwen::render::render_blocks(&yuanwen::extract_blocks_raw(&article), &mut ctx, false);
    let mut md = ctx.out.join("\n").trim().to_string();
    if !md.starts_with("# ") {
        md = format!("# {title}\n\n{md}");
    }
    md = yuanwen::drop_duplicate_h1(&md);
    if !authors.is_empty()
        && let Some(pos) = md.find("\n\n")
    {
        let joined: Vec<&str> = authors.iter().map(|s| s.as_str()).collect();
        md = format!("{}\n\n*{}*\n\n{}", &md[..pos], joined.join(", "), &md[pos + 2..]);
    }
    if let Some(nh) = notes_html {
        let note_defs = yuanwen::notes::convert_notes(nh, slug);
        if !note_defs.is_empty() {
            md.push_str("\n\n## Notes（原文脚注）\n\n");
            md.push_str(&note_defs.join("\n\n"));
        }
    }
    let keys = yuanwen::citations::build_cite_keys(&ctx.bib_entries, Some(slug), true);
    if !keys.is_empty() {
        let (linked, _markers, _used) = yuanwen::citations::link_citations(&md, &keys);
        md = linked;
        md.push_str("\n\n");
        md.push_str(
            &keys
                .iter()
                .map(|k| format!("[^{}]: {}", k.key, k.text))
                .collect::<Vec<_>>()
                .join("\n\n"),
        );
    }
    yuanwen::restore_cross_block_math(&md, &stash)
}

/// 文本层非 ASCII 按件实体策略回写；数学段与占位公式原样（`encode_outside_math`）。
pub(crate) fn encode_outside_math(s: &str, policy: Option<&HashMap<char, String>>) -> String {
    let Some(policy) = policy else {
        return s.to_string();
    };
    if policy.is_empty() {
        return s.to_string();
    }
    let chars = char_vec(s);
    let n = chars.len();
    let mut keep: Vec<String> = Vec::new();
    let mut out = String::new();
    let mut i = 0usize;
    while i < n {
        if chars[i] == '\\' && i + 1 < n && (chars[i + 1] == '(' || chars[i + 1] == '[') {
            let close = if chars[i + 1] == '(' { ')' } else { ']' };
            let mut k = i + 2;
            let mut end = None;
            while k < n {
                if chars[k] == close {
                    if k > i + 2 && chars[k - 1] == '\\' {
                        end = Some(k + 1);
                    }
                    break;
                }
                k += 1;
            }
            if let Some(e) = end {
                keep.push(chars_to_string(&chars[i..e]));
                out.push('\x04');
                out.push_str(&(keep.len() - 1).to_string());
                out.push('\x04');
                i = e;
                continue;
            }
        }
        if chars[i] == '\x02' {
            let mut k = i + 1;
            while k < n && chars[k].is_ascii_digit() {
                k += 1;
            }
            if k > i + 1 && k < n && chars[k] == '\x02' {
                keep.push(chars_to_string(&chars[i..=k]));
                out.push('\x04');
                out.push_str(&(keep.len() - 1).to_string());
                out.push('\x04');
                i = k + 1;
                continue;
            }
        }
        match policy.get(&chars[i]) {
            Some(v) => out.push_str(v),
            None => out.push(chars[i]),
        }
        i += 1;
    }
    for (i, v) in keep.iter().enumerate() {
        out = out.replace(&format!("\x04{i}\x04"), v);
    }
    out
}

/// 文档序预排斜体希腊宏名（`_plan_ital_greek` 同式）。
pub(crate) fn plan_ital_greek(
    md: &str,
    greek: Option<&HashMap<char, Vec<String>>>,
    greek_ital: Option<&HashMap<char, Vec<String>>>,
) -> (String, Vec<(char, String)>) {
    if greek.is_none() && greek_ital.is_none() {
        return (md.to_string(), Vec::new());
    }
    let chars = char_vec(md);
    let n = chars.len();
    let mut cnt: HashMap<char, usize> = HashMap::new();
    let mut ital_used: HashMap<char, usize> = HashMap::new();
    let mut names: Vec<(char, String)> = Vec::new();
    let mut out = String::new();
    let mut i = 0usize;
    while i < n {
        let c = chars[i];
        if i + 2 < n && chars[i] == '`' && chars[i + 1] == '`' && chars[i + 2] == '`' {
            let mut j = i + 3;
            let mut end = n;
            while j + 2 < n {
                if chars[j] == '`' && chars[j + 1] == '`' && chars[j + 2] == '`' {
                    end = j + 3;
                    break;
                }
                j += 1;
            }
            out.push_str(&chars_to_string(&chars[i..end]));
            i = end;
            continue;
        }
        if c == '`' {
            let mut k = i;
            while k < n && chars[k] == '`' {
                k += 1;
            }
            let run: String = chars[i..k].iter().collect();
            let run_len = k - i;
            let mut j = k;
            let mut end = n;
            while j + run_len <= n {
                if chars_to_string(&chars[j..j + run_len]) == run {
                    end = j + run_len;
                    break;
                }
                j += 1;
            }
            out.push_str(&chars_to_string(&chars[i..end]));
            i = end;
            continue;
        }
        if c == '\\' && i + 1 < n {
            out.push(chars[i]);
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if c == '$' {
            if i + 1 < n && chars[i + 1] == '$' {
                if let Some(j) = display_end(&chars, i + 2) {
                    let seg: String = chars[i + 2..j].iter().collect();
                    for m in MATH_GREEK_RE.find_iter(&seg) {
                        let tok = m.as_str().replace('\\', "");
                        if let Some(cp) = Reassembler::greek_cp(&tok) {
                            let k = *cnt.get(&cp).unwrap_or(&0);
                            cnt.insert(cp, k + 1);
                        }
                    }
                    out.push_str(&chars_to_string(&chars[i..j + 2]));
                    i = j + 2;
                    continue;
                }
            } else if let Some(j) = inline_end(&chars, i + 1) {
                let seg: String = chars[i + 1..j].iter().collect();
                for m in MATH_GREEK_RE.find_iter(&seg) {
                    let tok = m.as_str().replace('\\', "");
                    if let Some(cp) = Reassembler::greek_cp(&tok) {
                        let k = *cnt.get(&cp).unwrap_or(&0);
                        cnt.insert(cp, k + 1);
                    }
                }
                out.push_str(&chars_to_string(&chars[i..j + 1]));
                i = j + 1;
                continue;
            }
            out.push(c);
            i += 1;
            continue;
        }
        if c == '*' {
            let rest = chars_to_string(&chars[i..]);
            let mut matched = false;
            for re in [&*STAR3_PREFIX_RE, &*STAR2_PREFIX_RE] {
                if let Some(m) = re.find(&rest)
                    && m.start() == 0
                {
                    out.push_str(m.as_str());
                    i += m.as_str().chars().count();
                    matched = true;
                    break;
                }
            }
            if matched {
                continue;
            }
            if let Some(m) = STAR1_PREFIX_RE.captures(&rest)
                && m.get(0).is_some_and(|g| g.start() == 0)
            {
                let inner = m.get(1).map(|g| g.as_str().trim().to_string()).unwrap_or_default();
                let inner_chars: Vec<char> = inner.chars().collect();
                if inner_chars.len() == 1
                    && GREEK_REV.contains_key(&inner_chars[0])
                    && !GREEK_C_DEFER.contains(&inner.as_str())
                {
                    let cp = inner_chars[0];
                    let seq = greek.and_then(|g| g.get(&cp));
                    let k = *cnt.get(&cp).unwrap_or(&0);
                    cnt.insert(cp, k + 1);
                    let ilist = greek_ital.and_then(|g| g.get(&cp));
                    let k2 = *ital_used.get(&cp).unwrap_or(&0);
                    ital_used.insert(cp, k2 + 1);
                    let mut nm = ilist.and_then(|v| v.get(k2)).filter(|s| !s.is_empty()).cloned();
                    if nm.is_none() {
                        nm = seq
                            .and_then(|v| v.get(k))
                            .filter(|s| !s.is_empty())
                            .cloned()
                            .or_else(|| GREEK_REV.get(&cp).map(|s| s.to_string()));
                    }
                    if let Some(nm) = nm {
                        names.push((cp, nm));
                        out.push_str(&format!("*\x15{}\x15*", names.len() - 1));
                        i += m.get(0).map(|g| g.as_str().chars().count()).unwrap_or(0);
                        continue;
                    }
                }
                out.push_str(m.get(0).map(|g| g.as_str()).unwrap_or(""));
                i += m.get(0).map(|g| g.as_str().chars().count()).unwrap_or(0);
                continue;
            }
            out.push(c);
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    (out, names)
}
