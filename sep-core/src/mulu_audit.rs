//! mu-lu-s 全量评估工具（specs/091）：队列生成、切片校验、合并。
//!
//! 子命令（`sep catalog mulu-audit <queue|verify|merge>`）：
//! - `queue`：解析 `zh/mu-lu-s.md` → 逐条队列 TSV（分批）＋机械扫描 TSV；
//! - `verify`：校验子代理切片产出（表头、枚举、seq 闭合、manifest）；
//! - `merge`：合并全部切片 → 全量台账 TSV 与变动清单 TSV。
//!
//! 判官只读；只有 `queue`／`merge` 写盘（默认 `state/` 与显式 `--out`）。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

static HEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{1,6})\s+(.+?)\s*$").unwrap());
static LINK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\*\s+\[(.+)\]\(([^)]+)\)\s*$").unwrap());
static EN_AUTH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\*(.+)\*\s*$").unwrap());

/// 队列 TSV 列头（子代理输入）。
pub const QUEUE_HEAD: [&str; 13] = [
    "seq",
    "slug",
    "path",
    "zh_title",
    "en_title",
    "authors",
    "section",
    "pp_major",
    "pp_minor",
    "excerpt",
    "related",
    "authors_catalog",
    "authors_en",
];

/// 切片产出 TSV 列头（子代理输出）。
pub const AUDIT_HEAD: [&str; 15] = [
    "seq",
    "slug",
    "cls",
    "cls_target",
    "cls_basis",
    "title",
    "title_new",
    "title_basis",
    "en",
    "en_new",
    "en_basis",
    "auth",
    "auth_new",
    "auth_basis",
    "evidence",
];

const CLS_VERDICTS: [&str; 3] = ["KEEP", "MOVE", "HOLD"];
const TITLE_VERDICTS: [&str; 3] = ["KEEP", "CHANGE", "HOLD"];
const EN_VERDICTS: [&str; 2] = ["KEEP", "CHANGE"];
const AUTH_VERDICTS: [&str; 2] = ["KEEP", "CHANGE"];
const EVIDENCE_TOKENS: [&str; 5] = ["题名自释", "本地摘要", "相关条目", "PP映射", "联网查证"];

#[derive(Debug, Clone)]
struct Entry {
    seq: usize,
    slug: String,
    path: String,
    text: String,
    zh: String,
    en: String,
    authors: String,
    section: String,
}

fn fail(command: &str, code: i32, msg: impl Into<String>) -> Envelope {
    Envelope::new(command, code).with_errors(vec![Diagnostic::error("E_MULU_AUDIT", msg)])
}

fn read_to_string(path: &Path, what: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{what} 不可读（{}）：{e}", path.display()))
}

/// 解析 `zh/mu-lu-s.md` → 逐条链接行（节路径＝上方标题栈）。
fn parse_mulu(text: &str) -> Vec<Entry> {
    let mut stack: Vec<(usize, String)> = Vec::new();
    let mut out = Vec::new();
    let mut seq = 0usize;
    for ln in text.split('\n') {
        if let Some(c) = HEAD_RE.captures(ln) {
            let lvl = c[1].len();
            let title = c[2].trim().to_string();
            while let Some((l, _)) = stack.last() {
                if *l >= lvl {
                    stack.pop();
                } else {
                    break;
                }
            }
            stack.push((lvl, title));
            continue;
        }
        if let Some(c) = LINK_RE.captures(ln) {
            seq += 1;
            let raw = c[1].to_string();
            let path = c[2].to_string();
            let slug = path
                .rsplit('/')
                .next()
                .unwrap_or("")
                .trim_end_matches(".md")
                .to_string();
            let section = stack.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(" > ");
            out.push(Entry {
                seq,
                slug,
                path,
                text: raw,
                zh: String::new(),
                en: String::new(),
                authors: String::new(),
                section,
            });
        }
    }
    out
}

fn norm_ch(c: char) -> char {
    match c {
        '’' | '‘' => '\'',
        '–' | '—' => '-',
        c if c.is_whitespace() => ' ',
        c => c.to_ascii_lowercase(),
    }
}

/// 在 body 中按规范化（弯引号、空白、大小写）定位 en_title 的起点，返回原串字节偏移。
fn find_en_boundary(body: &str, en_title: &str) -> Option<usize> {
    let chars: Vec<char> = body.chars().collect();
    let mut norm = Vec::with_capacity(chars.len());
    let mut map = Vec::with_capacity(chars.len());
    let mut prev_space = false;
    for (i, &c) in chars.iter().enumerate() {
        let nc = norm_ch(c);
        if nc == ' ' && prev_space {
            continue;
        }
        prev_space = nc == ' ';
        norm.push(nc);
        map.push(i);
    }
    let target: Vec<char> = en_title.chars().map(norm_ch).collect();
    if target.is_empty() || target.len() > norm.len() {
        return None;
    }
    let pos = (0..=norm.len() - target.len()).find(|&i| norm[i..i + target.len()] == target[..])?;
    let orig_idx = map[pos];
    let mut byte = 0usize;
    for &c in &chars[..orig_idx] {
        byte += c.len_utf8();
    }
    Some(byte)
}

fn unescape(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\'
            && let Some(&next) = chars.peek()
            && matches!(next, '*' | '[' | ']')
        {
            out.push(next);
            chars.next();
            continue;
        }
        out.push(c);
    }
    out
}

/// 拆 `中文题 英文原题 (作者栏)`。
fn split_text(text: &str, en_title: &str) -> (String, String, String) {
    let (body, authors) = if text.ends_with(')') {
        let chars: Vec<char> = text.chars().collect();
        let mut depth = 0i32;
        let mut idx = None;
        for i in (0..chars.len()).rev() {
            if chars[i] == ')' {
                depth += 1;
            } else if chars[i] == '(' {
                depth -= 1;
                if depth == 0 {
                    idx = Some(i);
                    break;
                }
            }
        }
        match idx {
            Some(i) => {
                let a: String = chars[i + 1..chars.len() - 1].iter().collect();
                let b: String = chars[..i].iter().collect();
                (b.trim_end().to_string(), a.trim().to_string())
            }
            None => (text.to_string(), String::new()),
        }
    } else {
        (text.to_string(), String::new())
    };
    let un = unescape(&body);
    if let Some(pos) = find_en_boundary(&un, en_title) {
        let zh = un[..pos].trim().to_string();
        let en = un[pos..].trim().to_string();
        (zh, en, authors)
    } else {
        // 回退：最后一个 CJK 字符之后的第一个空格
        let chars: Vec<char> = un.chars().collect();
        let last_cjk = chars.iter().rposition(|c| {
            let u = *c as u32;
            (0x4E00..=0x9FFF).contains(&u)
        });
        match last_cjk {
            Some(i) => {
                let mut j = i;
                while j < chars.len() && chars[j] != ' ' {
                    j += 1;
                }
                let zh: String = chars[..j].iter().collect();
                let en: String = chars[j..].iter().collect();
                (zh.trim().to_string(), en.trim().to_string(), authors)
            }
            None => (String::new(), un.trim().to_string(), authors),
        }
    }
}

/// 作者名规范化（小写、去空白、弯引号归一）。
fn norm_name(s: &str) -> String {
    s.replace(['’', '‘'], "'")
        .replace('–', "-")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn split_catalog_authors(s: &str) -> Vec<String> {
    // "A, B, and C" / "A and B" / "A, B, C"
    let joined = s.replace(", and ", " and ");
    let mut out = Vec::new();
    for seg in joined.split(" and ") {
        for p in seg.split(',') {
            let t = p.trim();
            if !t.is_empty() {
                out.push(t.to_string());
            }
        }
    }
    out
}

fn first_para(text: &str) -> String {
    let mut seen_author = false;
    let mut out = String::new();
    for ln in text.split('\n') {
        let t = ln.trim();
        if t.is_empty() {
            continue;
        }
        if t.starts_with("# ") || t.starts_with("**First published") {
            continue;
        }
        if !seen_author {
            if t.starts_with('*') && t.ends_with('*') && !t.starts_with("**") {
                seen_author = true;
                continue;
            }
            continue;
        }
        out = t.to_string();
        break;
    }
    out
}

fn related_entries(text: &str) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    for i in 0..lines.len() {
        if lines[i].trim() != "## Related Entries" {
            continue;
        }
        for l2 in &lines[i + 1..] {
            let t = l2.trim();
            if t.is_empty() {
                continue;
            }
            let mut items = Vec::new();
            for seg in t.split(" | ") {
                let seg = seg.trim();
                if let Some(close) = seg.find("](") {
                    let name = seg[..close].trim().trim_start_matches('[').trim_end_matches(']');
                    items.push(name.trim().to_string());
                } else {
                    items.push(seg.to_string());
                }
            }
            return items.join("; ");
        }
    }
    String::new()
}

fn en_authors(text: &str) -> String {
    for ln in text.split('\n').take(12) {
        let t = ln.trim();
        if t.starts_with("**First published") || t.starts_with("# ") {
            continue;
        }
        if let Some(c) = EN_AUTH_RE.captures(t) {
            let a = c[1].trim();
            if !a.starts_with('*') {
                return a.to_string();
            }
        }
    }
    String::new()
}

fn load_entries(root: &Path) -> Result<HashMap<String, Value>, String> {
    let p = root.join("baseline").join("entries.json");
    let s = read_to_string(&p, "baseline/entries.json")?;
    let v: Value = serde_json::from_str(&s).map_err(|e| format!("entries.json 解析失败：{e}"))?;
    let mut out = HashMap::new();
    if let Some(arr) = v.get("entries").and_then(|x| x.as_array()) {
        for e in arr {
            if let Some(slug) = e.get("slug").and_then(|x| x.as_str()) {
                out.insert(slug.to_string(), e.clone());
            }
        }
    }
    Ok(out)
}

fn load_catalog(root: &Path) -> Result<HashMap<String, Value>, String> {
    let p = root.join("baseline").join("catalog.json");
    let s = read_to_string(&p, "baseline/catalog.json")?;
    let v: Value = serde_json::from_str(&s).map_err(|e| format!("catalog.json 解析失败：{e}"))?;
    let mut out = HashMap::new();
    if let Some(arr) = v.get("items").and_then(|x| x.as_array()) {
        for e in arr {
            if let Some(slug) = e.get("slug").and_then(|x| x.as_str()) {
                out.insert(slug.to_string(), e.clone());
            }
        }
    }
    Ok(out)
}

fn load_pp(root: &Path) -> HashMap<String, (String, String)> {
    let p = root
        .join("specs")
        .join("010-mulu-recategorize")
        .join("results")
        .join("philpapers-mapping.tsv");
    let mut out = HashMap::new();
    if let Ok(s) = fs::read_to_string(&p) {
        for (i, ln) in s.lines().enumerate() {
            if i == 0 {
                continue;
            }
            let c: Vec<&str> = ln.split('\t').collect();
            if c.len() >= 5 {
                out.insert(c[0].to_string(), (c[3].to_string(), c[4].to_string()));
            }
        }
    }
    out
}

fn pp_h1_major(major: &str) -> Option<&'static str> {
    match major {
        "History of Western Philosophy" => Some("西方哲学史"),
        "Philosophical Traditions" => Some("哲学传统"),
        "Metaphysics and Epistemology" => Some("形而上学与认识论"),
        "Value Theory" => Some("价值理论"),
        "Science, Logic, and Mathematics" => Some("科学、逻辑与数学"),
        _ => None,
    }
}

fn pp_h2_minor(minor: &str) -> Option<&'static str> {
    match minor {
        "Epistemology" => Some("认识论"),
        "Metaphysics" => Some("形而上学"),
        "Philosophy of Action" => Some("行动哲学"),
        "Philosophy of Language" => Some("语言哲学"),
        "Philosophy of Mind" => Some("心灵哲学"),
        "Philosophy of Religion" => Some("宗教哲学"),
        "Aesthetics" => Some("美学"),
        "Applied Ethics" => Some("应用伦理学"),
        "Meta-Ethics" => Some("元伦理学"),
        "Normative Ethics" => Some("规范伦理学"),
        "Philosophy of Gender, Race, and Sexuality" => Some("性别、种族与性哲学"),
        "Philosophy of Law" => Some("法哲学"),
        "Social and Political Philosophy" => Some("政治与社会哲学"),
        "Logic and Philosophy of Logic" => Some("逻辑学与逻辑哲学"),
        "Philosophy of Biology" => Some("生物哲学"),
        "Philosophy of Cognitive Science" => Some("认知科学哲学"),
        "Philosophy of Computing and Information" => Some("计算与信息哲学"),
        "Philosophy of Mathematics" => Some("数学哲学"),
        "Philosophy of Physical Science" => Some("物理科学哲学"),
        "Philosophy of Social Science" => Some("社会科学哲学"),
        "General Philosophy of Science" => Some("一般科学哲学"),
        "Ancient Greek and Roman Philosophy" => Some("古代哲学"),
        "20th Century Philosophy" => Some("现代哲学"),
        "African/Africana Philosophy" => Some("非洲与非裔哲学"),
        "Philosophy of the Americas" => Some("拉丁美洲哲学"),
        _ => None,
    }
}

/// 写队列 TSV（按批）＋机械扫描 TSV。
pub fn queue(root: &Path, out: Option<&str>, batch_size: usize) -> Envelope {
    let cmd = "catalog.mulu-audit.queue";
    let text = match read_to_string(&root.join("zh").join("mu-lu-s.md"), "zh/mu-lu-s.md") {
        Ok(t) => t,
        Err(e) => return fail(cmd, EXIT_INPUT_MISSING, e),
    };
    let base = match load_entries(root) {
        Ok(b) => b,
        Err(e) => return fail(cmd, EXIT_DATA_ERROR, e),
    };
    let cat = match load_catalog(root) {
        Ok(c) => c,
        Err(e) => return fail(cmd, EXIT_DATA_ERROR, e),
    };
    let pp = load_pp(root);
    let mut entries = parse_mulu(&text);
    let out_dir = root.join(out.unwrap_or("state/091"));
    if let Err(e) = fs::create_dir_all(&out_dir) {
        return fail(cmd, EXIT_DATA_ERROR, format!("无法创建输出目录：{e}"));
    }

    let mut mech: Vec<String> = Vec::new();
    mech.push("seq\tslug\tcheck\tcurrent\texpected\tnote".to_string());

    for e in entries.iter_mut() {
        let (bt, _ba) = match base.get(&e.slug) {
            Some(v) => (
                v.get("title").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                v.get("authors")
                    .and_then(|x| x.as_array())
                    .map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join("、"))
                    .unwrap_or_default(),
            ),
            None => (String::new(), String::new()),
        };
        let (zh, en, authors) = split_text(&e.text, &bt);
        e.zh = zh;
        e.en = en;
        e.authors = authors;

        let (pp_major, pp_minor) = pp.get(&e.slug).cloned().unwrap_or_default();
        let en_path = match base.get(&e.slug).and_then(|v| v.get("zh_doc")).and_then(|x| x.as_str()) {
            Some(z) => root.join(z.replace("zh/", "en/")),
            None => root.join("en").join(&e.path),
        };
        let en_text = fs::read_to_string(&en_path).unwrap_or_default();
        let _excerpt = first_para(&en_text);
        let authors_catalog = cat
            .get(&e.slug)
            .and_then(|v| v.get("authors"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();

        // 机械扫描
        if !bt.is_empty() && norm_name(&e.en) != norm_name(&bt) {
            mech.push(format!("{}\t{}\ttitle\t{}\t{}\t", e.seq, e.slug, e.en, bt));
        }
        let mu: Vec<String> = e.authors.split('、').map(norm_name).filter(|x| !x.is_empty()).collect();
        let ca: Vec<String> = split_catalog_authors(&authors_catalog)
            .iter()
            .map(|x| norm_name(x.as_str()))
            .collect();
        if ca != mu {
            mech.push(format!(
                "{}\t{}\tauthors_catalog\t{}\t{}\t",
                e.seq, e.slug, e.authors, authors_catalog
            ));
        }
        if pp_major.is_empty() && pp_minor.is_empty() {
            mech.push(format!("{}\t{}\tpp_missing\t\t\t", e.seq, e.slug));
        } else if let Some(exp) = pp_h1_major(&pp_major) {
            let h1 = e.section.split(" > ").next().unwrap_or("");
            if h1 != exp {
                mech.push(format!(
                    "{}\t{}\tpp_major_h1\t{}\t{}\tPP {}",
                    e.seq, e.slug, h1, exp, pp_major
                ));
            }
        } else if let Some(exp) = pp_h2_minor(&pp_minor) {
            let parts: Vec<&str> = e.section.split(" > ").collect();
            let h2 = parts.get(1).copied().unwrap_or("");
            if h2 != exp {
                mech.push(format!(
                    "{}\t{}\tpp_minor_h2\t{}\t{}\tPP {}",
                    e.seq, e.slug, h2, exp, pp_minor
                ));
            }
        }
    }

    let bs = if batch_size == 0 { 100 } else { batch_size };
    let mut batch = 0usize;
    let mut i = 0usize;
    let mut files = Vec::new();
    while i < entries.len() {
        batch += 1;
        let end = (i + bs).min(entries.len());
        let mut buf = String::new();
        buf.push_str(&QUEUE_HEAD.join("\t"));
        buf.push('\n');
        for e in &entries[i..end] {
            let pp = pp.get(&e.slug).cloned().unwrap_or_default();
            let (pp_major, pp_minor) = pp;
            let en_path = match base.get(&e.slug).and_then(|v| v.get("zh_doc")).and_then(|x| x.as_str()) {
                Some(z) => root.join(z.replace("zh/", "en/")),
                None => root.join("en").join(&e.path),
            };
            let en_text = fs::read_to_string(&en_path).unwrap_or_default();
            let excerpt = first_para(&en_text);
            let related = related_entries(&en_text);
            let authors_en = en_authors(&en_text);
            let authors_catalog = cat
                .get(&e.slug)
                .and_then(|v| v.get("authors"))
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let row = vec![
                e.seq.to_string(),
                e.slug.clone(),
                e.path.clone(),
                e.zh.clone(),
                e.en.clone(),
                e.authors.clone(),
                e.section.clone(),
                pp_major,
                pp_minor,
                excerpt.replace('\t', " "),
                related.replace('\t', " "),
                authors_catalog,
                authors_en,
            ];
            buf.push_str(&row.join("\t"));
            buf.push('\n');
        }
        let fname = format!("queue-b{:02}.tsv", batch);
        let fp = out_dir.join(&fname);
        if let Err(e) = fs::write(&fp, buf.as_bytes()) {
            return fail(cmd, EXIT_DATA_ERROR, format!("写 {fname} 失败：{e}"));
        }
        files.push(fname);
        i = end;
    }
    let mech_path = out_dir.join("mech.tsv");
    if let Err(e) = fs::write(&mech_path, mech.join("\n").as_bytes()) {
        return fail(cmd, EXIT_DATA_ERROR, format!("写 mech.tsv 失败：{e}"));
    }
    Envelope::new(cmd, EXIT_OK).with_data(serde_json::json!({
        "entries": entries.len(),
        "batches": files,
        "mech_rows": mech.len().saturating_sub(1),
        "out": out_dir.display().to_string(),
    }))
}

fn read_audit(dir: &Path) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let rd = fs::read_dir(dir).map_err(|e| format!("目录不可读（{}）：{e}", dir.display()))?;
    let mut file = None;
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        if name.starts_with("audit-") && name.ends_with(".tsv") {
            file = Some(ent.path());
            break;
        }
    }
    let fp = file.ok_or_else(|| format!("{} 内无 audit-*.tsv", dir.display()))?;
    let s = fs::read_to_string(&fp).map_err(|e| format!("{} 不可读：{e}", fp.display()))?;
    let mut lines = s.lines();
    let head: Vec<String> = lines
        .next()
        .ok_or_else(|| "空文件".to_string())?
        .split('\t')
        .map(|x| x.to_string())
        .collect();
    let mut rows = Vec::new();
    for ln in lines {
        if ln.trim().is_empty() {
            continue;
        }
        rows.push(ln.split('\t').map(|x| x.to_string()).collect());
    }
    Ok((head, rows))
}

/// 校验切片产出。
pub fn verify(root: &Path, dir: &str, input: Option<&str>) -> Envelope {
    let cmd = "catalog.mulu-audit.verify";
    let slice = root.join(dir);
    let (head, rows) = match read_audit(&slice) {
        Ok(x) => x,
        Err(e) => return fail(cmd, EXIT_INPUT_MISSING, e),
    };
    let mut errors: Vec<String> = Vec::new();
    if head != AUDIT_HEAD {
        errors.push(format!("表头不符：{:?}", head));
    }
    let mut seen = BTreeSet::new();
    let mut bad = 0usize;
    for (i, r) in rows.iter().enumerate() {
        if r.len() != AUDIT_HEAD.len() {
            errors.push(format!("第 {} 行列数 {} ≠ {}", i + 2, r.len(), AUDIT_HEAD.len()));
            bad += 1;
            continue;
        }
        let get = |k: usize| r[k].trim();
        let seq = get(0);
        if !seq.parse::<usize>().is_ok() {
            errors.push(format!("第 {} 行 seq 非数字：{seq}", i + 2));
            bad += 1;
        }
        if !seen.insert(seq.to_string()) {
            errors.push(format!("seq 重复：{seq}"));
            bad += 1;
        }
        if get(1).is_empty() {
            errors.push(format!("第 {} 行 slug 为空", i + 2));
            bad += 1;
        }
        let cls = get(2);
        if !CLS_VERDICTS.contains(&cls) {
            errors.push(format!("第 {} 行 cls 非法：{cls}", i + 2));
            bad += 1;
        }
        if cls == "MOVE" && (get(3).is_empty() || get(4).is_empty()) {
            errors.push(format!("第 {} 行 cls=MOVE 须给 cls_target 与 cls_basis", i + 2));
            bad += 1;
        }
        if cls != "MOVE" && !get(3).is_empty() {
            errors.push(format!("第 {} 行 cls≠MOVE 却给 cls_target", i + 2));
            bad += 1;
        }
        let title = get(5);
        if !TITLE_VERDICTS.contains(&title) {
            errors.push(format!("第 {} 行 title 非法：{title}", i + 2));
            bad += 1;
        }
        if title == "CHANGE" && get(6).is_empty() {
            errors.push(format!("第 {} 行 title=CHANGE 缺 title_new", i + 2));
            bad += 1;
        }
        if title != "CHANGE" && !get(6).is_empty() {
            errors.push(format!("第 {} 行 title≠CHANGE 却给 title_new", i + 2));
            bad += 1;
        }
        if title != "KEEP" && get(7).is_empty() {
            errors.push(format!("第 {} 行 title={title} 缺 title_basis", i + 2));
            bad += 1;
        }
        let en = get(8);
        if !EN_VERDICTS.contains(&en) {
            errors.push(format!("第 {} 行 en 非法：{en}", i + 2));
            bad += 1;
        }
        if en == "CHANGE" && get(9).is_empty() {
            errors.push(format!("第 {} 行 en=CHANGE 缺 en_new", i + 2));
            bad += 1;
        }
        if en != "CHANGE" && !get(9).is_empty() {
            errors.push(format!("第 {} 行 en≠CHANGE 却给 en_new", i + 2));
            bad += 1;
        }
        if en != "KEEP" && get(10).is_empty() {
            errors.push(format!("第 {} 行 en={en} 缺 en_basis", i + 2));
            bad += 1;
        }
        let auth = get(11);
        if !AUTH_VERDICTS.contains(&auth) {
            errors.push(format!("第 {} 行 auth 非法：{auth}", i + 2));
            bad += 1;
        }
        if auth == "CHANGE" && get(12).is_empty() {
            errors.push(format!("第 {} 行 auth=CHANGE 缺 auth_new", i + 2));
            bad += 1;
        }
        if auth != "CHANGE" && !get(12).is_empty() {
            errors.push(format!("第 {} 行 auth≠CHANGE 却给 auth_new", i + 2));
            bad += 1;
        }
        if auth != "KEEP" && get(13).is_empty() {
            errors.push(format!("第 {} 行 auth={auth} 缺 auth_basis", i + 2));
            bad += 1;
        }
        let ev = get(14);
        if ev.is_empty() {
            errors.push(format!("第 {} 行 evidence 为空", i + 2));
            bad += 1;
        } else {
            for tok in ev.split('+') {
                if !EVIDENCE_TOKENS.contains(&tok.trim()) {
                    errors.push(format!("第 {} 行 evidence 令牌非法：{tok}", i + 2));
                    bad += 1;
                }
            }
        }
    }
    // manifest
    let manifest_path = fs::read_dir(&slice).ok().and_then(|rd| {
        rd.flatten().map(|e| e.path()).find(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().starts_with("manifest-"))
                .unwrap_or(false)
        })
    });
    if let Some(mp) = manifest_path
        && let Ok(s) = fs::read_to_string(&mp)
        && let Ok(v) = serde_json::from_str::<Value>(&s)
    {
        let rows_n = v.get("rows").and_then(|x| x.as_u64()).unwrap_or(u64::MAX);
        if rows_n != rows.len() as u64 {
            errors.push(format!("manifest rows={rows_n} ≠ 实际 {}", rows.len()));
        }
        if let Some(seqs) = v.get("seqs").and_then(|x| x.as_array()) {
            let want: BTreeSet<String> = seqs.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect();
            let got: BTreeSet<String> = rows
                .iter()
                .filter(|r| !r.is_empty())
                .map(|r| r[0].trim().to_string())
                .collect();
            if want != got {
                errors.push("manifest seqs 与数据行 seq 集合不一致".to_string());
            }
        }
    }
    if let Some(inp) = input {
        let ip = root.join(inp);
        if let Ok(s) = fs::read_to_string(&ip) {
            let mut want = BTreeSet::new();
            for (i, ln) in s.lines().enumerate() {
                if i == 0 {
                    continue;
                }
                if let Some(seq) = ln.split('\t').next() {
                    want.insert(seq.trim().to_string());
                }
            }
            let got: BTreeSet<String> = rows
                .iter()
                .filter(|r| !r.is_empty())
                .map(|r| r[0].trim().to_string())
                .collect();
            if want != got {
                errors.push(format!(
                    "队列 seq 集合（{}）≠ 切片 seq 集合（{}）",
                    want.len(),
                    got.len()
                ));
            }
        } else {
            errors.push(format!("输入队列不可读：{}", ip.display()));
        }
    }
    let code = if errors.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new(cmd, code)
        .with_errors(errors.iter().map(|e| Diagnostic::error("E_SLICE", e.clone())).collect())
        .with_data(serde_json::json!({
            "rows": rows.len(),
            "bad_rows": bad,
            "dir": slice.display().to_string(),
        }))
}

/// 合并全部切片 → 台账 TSV ＋ 变动清单 TSV。
pub fn merge(root: &Path, slices: &str, out: &str) -> Envelope {
    let cmd = "catalog.mulu-audit.merge";
    let sdir = root.join(slices);
    let rd = match fs::read_dir(&sdir) {
        Ok(x) => x,
        Err(e) => return fail(cmd, EXIT_INPUT_MISSING, format!("切片目录不可读：{e}")),
    };
    let mut all: Vec<Vec<String>> = Vec::new();
    let mut dirs = 0usize;
    for ent in rd.flatten() {
        if !ent.path().is_dir() {
            continue;
        }
        match read_audit(&ent.path()) {
            Ok((head, rows)) => {
                if head != AUDIT_HEAD {
                    return fail(cmd, EXIT_DATA_ERROR, format!("{} 表头不符", ent.path().display()));
                }
                all.extend(rows);
                dirs += 1;
            }
            Err(_) => continue,
        }
    }
    if dirs == 0 {
        return fail(cmd, EXIT_INPUT_MISSING, "未找到任何切片");
    }
    all.sort_by_key(|r| r[0].trim().parse::<usize>().unwrap_or(usize::MAX));
    let mut buf = String::new();
    buf.push_str(&AUDIT_HEAD.join("\t"));
    buf.push('\n');
    for r in &all {
        buf.push_str(&r.join("\t"));
        buf.push('\n');
    }
    let op = root.join(out);
    if let Some(p) = op.parent() {
        let _ = fs::create_dir_all(p);
    }
    if let Err(e) = fs::write(&op, buf.as_bytes()) {
        return fail(cmd, EXIT_DATA_ERROR, format!("写 {} 失败：{e}", op.display()));
    }
    // 变动清单
    let mut ch = String::new();
    ch.push_str("seq\tslug\tdim\tverdict\tnew\tbasis\tevidence\n");
    let mut changes = 0usize;
    for r in &all {
        if r.len() != AUDIT_HEAD.len() {
            continue;
        }
        let g = |k: usize| r[k].trim().to_string();
        if g(2) != "KEEP" {
            ch.push_str(&format!(
                "{}\t{}\tcls\t{}\t{}\t{}\t{}\n",
                g(0),
                g(1),
                g(2),
                g(3),
                g(4),
                g(14)
            ));
            changes += 1;
        }
        if g(5) != "KEEP" {
            ch.push_str(&format!(
                "{}\t{}\ttitle\t{}\t{}\t{}\t{}\n",
                g(0),
                g(1),
                g(5),
                g(6),
                g(7),
                g(14)
            ));
            changes += 1;
        }
        if g(8) != "KEEP" {
            ch.push_str(&format!(
                "{}\t{}\ten\t{}\t{}\t{}\t{}\n",
                g(0),
                g(1),
                g(8),
                g(9),
                g(10),
                g(14)
            ));
            changes += 1;
        }
        if g(11) != "KEEP" {
            ch.push_str(&format!(
                "{}\t{}\tauth\t{}\t{}\t{}\t{}\n",
                g(0),
                g(1),
                g(11),
                g(12),
                g(13),
                g(14)
            ));
            changes += 1;
        }
    }
    let chp = op.with_file_name("changes.tsv");
    if let Err(e) = fs::write(&chp, ch.as_bytes()) {
        return fail(cmd, EXIT_DATA_ERROR, format!("写 {} 失败：{e}", chp.display()));
    }
    Envelope::new(cmd, EXIT_OK).with_data(serde_json::json!({
        "slices": dirs,
        "rows": all.len(),
        "changes": changes,
        "ledger": op.display().to_string(),
        "changes_tsv": chp.display().to_string(),
    }))
}

/// 校验改动写回前的守恒（队列 seq 集合 ≡ 台账 seq 集合）。
pub fn check_ledger(root: &Path, ledger: &str) -> Envelope {
    let cmd = "catalog.mulu-audit.check-ledger";
    let text = match read_to_string(&root.join("zh").join("mu-lu-s.md"), "zh/mu-lu-s.md") {
        Ok(t) => t,
        Err(e) => return fail(cmd, EXIT_INPUT_MISSING, e),
    };
    let entries = parse_mulu(&text);
    let want: BTreeSet<String> = entries.iter().map(|e| e.seq.to_string()).collect();
    let lp = root.join(ledger);
    let s = match fs::read_to_string(&lp) {
        Ok(s) => s,
        Err(e) => return fail(cmd, EXIT_INPUT_MISSING, format!("台账不可读：{e}")),
    };
    let mut got = BTreeSet::new();
    let mut rows = 0usize;
    for (i, ln) in s.lines().enumerate() {
        if i == 0 {
            continue;
        }
        rows += 1;
        if let Some(seq) = ln.split('\t').next() {
            got.insert(seq.trim().to_string());
        }
    }
    let ok = want == got && rows == entries.len();
    let code = if ok { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new(cmd, code).with_data(serde_json::json!({
        "entries": entries.len(),
        "ledger_rows": rows,
        "missing": want.difference(&got).count(),
        "extra": got.difference(&want).count(),
    }))
}
