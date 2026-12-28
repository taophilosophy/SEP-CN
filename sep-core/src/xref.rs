//! `baseline/xref/` 多语种译本对照归档：查询与门禁（specs/083；ADR-0132）。
//!
//! 只读读取 `sources.json`、`catalog.jsonl` 与 `texts/`；不写回。
//! 准入线见 `baseline/xref/README.md`：admitted 须译者／编者实名＋单位可核，
//! 非机翻、非本项目、可溯源；`pending`／`rejected` 不入参照集。

use clap::Subcommand;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};

const SOURCES_REL: &str = "baseline/xref/sources.json";
const CATALOG_REL: &str = "baseline/xref/catalog.jsonl";
const TEXT_PREFIX: &str = "translations/";
const SOURCE_SCHEMA: &str = "sep-cn-xref-sources/1";
const ITEM_SCHEMA: &str = "sep-cn-xref-item/1";
const TEXT_SCHEMA: &str = "sep-cn-xref-text/1";
const KNOWN_LANGS: &[&str] = &[
    "ru", "pt", "ja", "fa", "tr", "zh", "zh-Hans", "zh-Hant", "fr", "it", "es", "de", "ko", "ar", "pl",
];
const REASONS: &[&str] = &[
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
const SELF_MARKERS: &[&str] = &["taophilosophy/sep-cn", "rivensa/sep-cn", "taophilosophy.github.io"];
/// 逐段问题台账（每条 admitted 一份，可选；有则须与其 `ref-errata` 行闭合）。
const ISSUES_PREFIX: &str = "baseline/xref/eval/issues/";
/// 跨条勘误交接表（Q16）；`status=open` 行须与 issues 台账一一对应。
const REF_ERRATA_REL: &str = "baseline/xref/eval/ref-errata.tsv";
/// 版次原文标准化索引（§13.2／Q10）：`status=OK` 的 `path` 须存在，盘上不得有未登记文件。
const SRC_MANIFEST_REL: &str = "baseline/xref/src/manifest.jsonl";
const SRC_PREFIX: &str = "baseline/xref/src/";
const REFETCH_POLICIES: &[&str] = &["allow", "approval_required", "deny"];
/// `src/` 抽取器版本：改动 `blocks_to_paras` 的判定逻辑即递增，manifest 与幂等判据都记此值，
/// 保证「抽取器改进 → 产物必然重生成」而不是被旧哈希判为最新。
const SRC_PARSER_REV: &str = "2026-12-24.4";
const ISSUE_HEAD: &[&str] = &["p_id", "type", "finding", "evidence", "suggestion", "status"];
const ERRATA_HEAD: &[&str] = &[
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
type FetchedSource = (String, Result<(u16, Vec<u8>), String>);
/// 英侧节块：`(节标题, [(src 索引, 行号, 字符数)])`。
type SectionBlock = (String, Vec<(usize, usize, usize)>);

#[derive(Debug, Subcommand)]
pub enum XrefCommand {
    /// 列出条目账（可按 slug／lang／status 过滤）
    List {
        #[arg(long)]
        slug: Option<String>,
        #[arg(long)]
        lang: Option<String>,
        #[arg(long)]
        status: Option<String>,
    },
    /// 查某词条可用的已准入译本
    Lookup { slug: String },
    /// 输出某词条规范化正文（或 --path-only 只给路径）
    Show {
        slug: String,
        #[arg(long)]
        lang: Option<String>,
        #[arg(long)]
        source: Option<String>,
        #[arg(long)]
        path_only: bool,
    },
    /// 校验账实一致（同 `sep check xref`）
    Audit,
    /// 按指定 SEP 归档版次抓原文并标准化为 `src/<edition>/<slug>.jsonl`（§13.2）
    ///
    /// 归档 URL：`https://plato.stanford.edu/archives/<edition>/entries/<slug>/`；
    /// `edition` 写 SEP 归档目录名（如 `Fall_2017`，大小写不敏感，内部规范为
    /// `Fall 2017`）。已存在且哈希一致即跳过（幂等）；raw HTML 不落盘，只记
    /// `raw_sha256`／`url`／`bytes`／`http_status` 入 `src/manifest.jsonl`。
    SrcFetch {
        /// 词条 slug（可重复或用逗号分隔）
        #[arg(long, required = true, value_delimiter = ',')]
        slug: Vec<String>,
        /// SEP 归档版次（如 `Fall_2017` 或 `Fall 2017`）
        #[arg(long)]
        edition: String,
        /// 只抓取与比对，不写盘（打印选中的段落数与首节标题）
        #[arg(long)]
        dry_run: bool,
    },
    /// 按所据版次重建条目级段落对齐（Q21-B：`align_mode=src-edition`）
    ///
    /// 底本取 `src/<edition>/<slug>.jsonl`（`role=body`）而非 `en/`；节按
    /// `src` 的 `heading` 切分，中文按编号标题切分，术语括注锚定＋DP 单调对齐。
    /// 输出写回 `align/align.jsonl`（替换该 item 的旧行），并给 `quality.jsonl`
    /// 重算该条的质量标记。
    Align {
        /// 条目 id（可重复或用逗号分隔）
        #[arg(long, required = true, value_delimiter = ',')]
        item: Vec<String>,
        /// 只计算并打印摘要，不写回
        #[arg(long)]
        dry_run: bool,
        /// 只按现有 `align.jsonl` 行重算 `quality.jsonl`，不重建对齐、不改底本
        ///
        /// **2026-12-25 起暂不启用**：与原 2026-12-23 产出的 `quality.jsonl`
        /// （377 条）无法逐条等价——节级判定口径（中文一行一段、点号可无空格、
        /// 无节标题译本的处理）在旧生成脚本里未完整文档化，9 轮反推仍未收敛
        /// （当前 394 条，`paragraph-count` 39 vs 原 4）。F1 收口方式：保留原
        /// 377 条为唯一现行口径，本开关仅作工具能力留存（已过单测），
        /// 不在本轮用于改写数据。
        #[arg(long)]
        quality_only: bool,
    },
    /// §17 七维评分：逐条算分并写 `score.jsonl`（每维度带公式与数据源依据）
    ///
    /// 权重与量化口径见 `specs/083-multilingual-xref-archive/spec.md` §17.1。
    /// 每维度给 `score`／`weight`／`basis`；数据源缺失的子项记 0 并进 `unscored`
    /// （写清缺什么），不静默跳过。总分 `total` 按「可算权重」归一为 100 分制，
    /// 原始分另记 `raw_total`／`scored_weight`，可反算（§17.3 逐条可复算）。
    Score {
        /// 条目 id（可重复或用逗号分隔）
        #[arg(long, required = true, value_delimiter = ',')]
        item: Vec<String>,
        /// 输出 jsonl 路径（相对仓库根）
        #[arg(long, default_value = "baseline/xref/eval/score.jsonl")]
        out: String,
        /// 只打印，不写盘
        #[arg(long)]
        dry_run: bool,
    },
}

struct Dataset {
    sources: Vec<Value>,
    items: Vec<Value>,
    violations: Vec<String>,
}

fn text_of<'a>(v: &'a Value, key: &str) -> &'a str {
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
fn norm_text(text: &str) -> String {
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
fn norm_hash(text: &str) -> String {
    crate::hex_lower(Sha256::digest(norm_text(text).as_bytes()))
}

/// 无序列表符 `- `／`+ ` → `* `（保留前导缩进；`---` 等非列表行不动）。
/// 同行嵌套的列表符序列逐层处理（如 `- - -, 2007` → `* * -, 2007`），保证幂等。
fn norm_list_marker(line: &str) -> String {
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
fn heading_level(line: &str) -> Option<usize> {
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
fn norm_heading_line(line: &str, lvl: usize) -> String {
    let t = line.trim_start();
    let content = t[lvl..].trim();
    let mut c = content.trim_end_matches('#').trim_end();
    if c.is_empty() {
        c = "";
    }
    format!("{} {}", "#".repeat(lvl), c)
}

/// 强调／加粗 `_` 定界符 → `*`；词内下划线不动（行内代码与 `$…$` 数学跨度内不动）。
fn norm_emphasis(line: &str) -> String {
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
fn norm_autolinks(line: &str) -> String {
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
fn norm_table_row(line: &str) -> Option<String> {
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

fn is_sha256(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_lang(s: &str) -> bool {
    KNOWN_LANGS.contains(&s)
}

fn has_self_marker(s: &str) -> bool {
    let low = s.to_ascii_lowercase();
    SELF_MARKERS.iter().any(|m| low.contains(m))
}

fn join_rel(root: &Path, rel: &str) -> PathBuf {
    root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR))
}

/// 解析仓库内相对路径并强制落点位于 `root/<subtree>/` 内。
///
/// 拒绝绝对路径（含 Windows 前缀／根目录）与 `..` 祖先段；文件存在时再
/// canonicalize 复核（堵住符号链接越界）。文件不存在返回未 canonicalize 的路径，
/// 由调用方按“缺失”判违规，不再读取。
fn confined_path(root: &Path, rel: &str, subtree: &str) -> Result<PathBuf, String> {
    let norm = rel.replace('\\', "/");
    if norm.is_empty() {
        return Err("路径为空".to_string());
    }
    let raw = Path::new(&norm);
    if raw.is_absolute()
        || norm.split('/').any(|seg| seg == "..")
        || raw.components().any(|c| {
            matches!(
                c,
                std::path::Component::Prefix(_) | std::path::Component::RootDir | std::path::Component::ParentDir
            )
        })
    {
        return Err(format!("禁止绝对路径或 ..：{rel}"));
    }
    if !norm.starts_with(subtree) {
        return Err(format!("路径须在 {subtree} 内：{rel}"));
    }
    let full = join_rel(root, &norm);
    if full.exists() {
        let root_can = std::fs::canonicalize(root).map_err(|e| format!("仓库根不可解析：{e}"))?;
        let sub_can = root_can.join(subtree.trim_end_matches('/'));
        let full_can = std::fs::canonicalize(&full).map_err(|e| format!("路径不可解析 {rel}：{e}"))?;
        if !full_can.starts_with(&sub_can) {
            return Err(format!("路径越出 {subtree}：{rel}"));
        }
        Ok(full_can)
    } else {
        Ok(full)
    }
}

fn load_sources(root: &Path) -> Result<Vec<Value>, String> {
    let path = root.join(SOURCES_REL);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("读 {SOURCES_REL} 失败：{e}"))?;
    let value: Value = serde_json::from_str(&text).map_err(|e| format!("{SOURCES_REL} 非法 JSON：{e}"))?;
    if text_of(&value, "schema") != SOURCE_SCHEMA {
        return Err(format!("{SOURCES_REL} schema 须为 {SOURCE_SCHEMA}"));
    }
    value
        .get("sources")
        .and_then(Value::as_array)
        .cloned()
        .ok_or_else(|| format!("{SOURCES_REL} 缺 sources 数组"))
}

fn load_items(root: &Path) -> Result<Vec<Value>, String> {
    let path = root.join(CATALOG_REL);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("读 {CATALOG_REL} 失败：{e}"))?;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line).map_err(|e| format!("{CATALOG_REL}:{} 非法 JSON：{e}", i + 1))?;
        out.push(v);
    }
    Ok(out)
}

fn walk_files(dir: &Path, acc: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            walk_files(&p, acc);
        } else if p.is_file() {
            let s = p.to_string_lossy().replace('\\', "/");
            if let Some(pos) = s.find("translations/") {
                let rel = &s[pos..];
                // 只收译文正文 `<lang>/<slug>--<source_id>.md`；README 与各语言 lint 配置等非正文不算孤立。
                let after = &rel["translations/".len()..];
                let mut parts = after.split('/');
                let _lang = parts.next();
                let name = parts.next().unwrap_or("");
                let deeper = parts.next().is_some();
                if !deeper && name.ends_with(".md") && name != "README.md" {
                    acc.push(rel.to_string());
                }
            }
        }
    }
}

fn check_persons(v: &Value, item_id: &str, violations: &mut Vec<String>) {
    let Some(arr) = v.get("translator").and_then(Value::as_array) else {
        violations.push(format!("{item_id}: 缺 translator 数组"));
        return;
    };
    if arr.is_empty() {
        violations.push(format!("{item_id}: admitted 须有译者（translator 不得为空）"));
        return;
    }
    for (i, p) in arr.iter().enumerate() {
        if text_of(p, "name").trim().is_empty() {
            violations.push(format!("{item_id}: translator[{i}] 缺 name"));
        }
        if text_of(p, "affiliation").trim().is_empty() {
            violations.push(format!("{item_id}: translator[{i}] 缺 affiliation（Q2 口径）"));
        }
    }
}

/// 读取 TSV（制表符分隔、无引号转义）：返回 (表头, 数据行)。首行 BOM 不得存在（ADR-0121 体例）。
fn read_tsv(path: &Path) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(format!("{}: 首字节为 UTF-8 BOM（须去 BOM）", path.display()));
    }
    let text = String::from_utf8(bytes).map_err(|e| format!("{}: 非 UTF-8：{e}", path.display()))?;
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let head = match lines.next() {
        Some(h) => h.split('\t').map(|s| s.to_string()).collect(),
        None => return Ok((Vec::new(), Vec::new())),
    };
    let rows = lines.map(|l| l.split('\t').map(|s| s.to_string()).collect()).collect();
    Ok((head, rows))
}

fn field<'a>(head: &[String], row: &'a [String], name: &str) -> &'a str {
    head.iter()
        .position(|h| h == name)
        .and_then(|i| row.get(i))
        .map(String::as_str)
        .unwrap_or("")
}

/// §13.4／Q10：`src/manifest.jsonl` 与实际 `src/**/*.jsonl` 双向闭合。
fn audit_src_manifest(root: &Path, violations: &mut Vec<String>) {
    let manifest = root.join(SRC_MANIFEST_REL);
    if !manifest.is_file() {
        violations.push(format!("缺 {SRC_MANIFEST_REL}（§13.2 版次原文索引）"));
        return;
    }
    let Ok(text) = std::fs::read_to_string(&manifest) else {
        violations.push(format!("读 {SRC_MANIFEST_REL} 失败"));
        return;
    };
    let mut listed: BTreeMap<String, String> = BTreeMap::new();
    for (i, line) in text.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        let v: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                violations.push(format!("{SRC_MANIFEST_REL}:{i}: 非法 JSON：{e}"));
                continue;
            }
        };
        let id = text_of(&v, "id");
        let status = text_of(&v, "status");
        let rel = text_of(&v, "path");
        let tag = if id.is_empty() {
            format!("{SRC_MANIFEST_REL}:{i}")
        } else {
            format!("src-manifest:{id}")
        };
        if id.is_empty() {
            violations.push(format!("{tag}: 缺 id"));
        }
        if text_of(&v, "edition").trim().is_empty() {
            violations.push(format!("{tag}: 缺 edition"));
        }
        // 仅 `status=OK` 须有可读文件；其余（HTTP 404／NOPARAS）是显式登记的缺口。
        if status == "OK" {
            if rel.is_empty() {
                violations.push(format!("{tag}: status=OK 须有 path"));
            } else if !rel.starts_with(SRC_PREFIX) {
                violations.push(format!("{tag}: path 须在 {SRC_PREFIX} 下（现 `{rel}`）"));
            } else if !join_rel(root, rel).is_file() {
                violations.push(format!("{tag}: path 指向的文件不存在 `{rel}`"));
            } else {
                // 盘上文件被改／截断的检测：manifest 有 norm_sha256 即复算比对。
                // 历史 255 行无 norm_sha256（旧抓取批次），暂无基准哈希可比，保留原样。
                let expected = text_of(&v, "norm_sha256");
                if !expected.is_empty() {
                    match std::fs::read(join_rel(root, rel)) {
                        Ok(bytes) => {
                            let actual = crate::hex_lower(Sha256::digest(&bytes));
                            if actual != expected {
                                violations.push(format!(
                                    "{tag}: 文件 SHA-256 与 manifest.norm_sha256 不符（盘上被改或截断）`{rel}`"
                                ));
                            }
                        }
                        Err(e) => violations.push(format!("{tag}: 读 `{rel}` 失败：{e}")),
                    }
                }
                listed.insert(rel.to_string(), id.to_string());
            }
        } else if !rel.is_empty() {
            violations.push(format!("{tag}: status={status} 不应有 path（现 `{rel}`）"));
        }
    }
    // 反向：盘上不得有 manifest 未登记的 src 分片（manifest.jsonl 自身除外）。
    let mut files = Vec::new();
    walk_src(&root.join(SRC_PREFIX), &mut files);
    files.sort();
    for f in files {
        if !listed.contains_key(&f) {
            violations.push(format!("孤立 src 分片（manifest 无对应 status=OK 条目）：{f}"));
        }
    }
}

/// 版次名规范化：`Fall_2017`／`fall2017`／`Fall 2017` → `Fall 2017`（SEP 归档目录名用下划线）。
fn norm_edition(raw: &str) -> Option<String> {
    let s = raw.trim().replace(['_', '-'], " ");
    let mut it = s.split_whitespace();
    let season = it.next()?;
    let year = it.next()?;
    let season_ok = ["Fall", "Spring", "Summer", "Winter"]
        .iter()
        .any(|k| k.eq_ignore_ascii_case(season));
    let year_ok = year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit());
    if !season_ok || !year_ok || it.next().is_some() {
        return None;
    }
    let season = ["Fall", "Spring", "Summer", "Winter"]
        .into_iter()
        .find(|k| k.eq_ignore_ascii_case(season))?;
    Some(format!("{season} {year}"))
}

/// 版次 → SEP 归档目录段：`Fall 2017` → `fall2017`。
///
/// SEP 归档 URL 目录名一律**小写无下划线**（`archives/fall2017/entries/…`）；
/// 大写＋下划线的 `Fall_2017` 形态恒 404（2026-12-24 实测 36 个版次）。
/// 本仓库 `src/<edition>/` 目录名仍用规范的 `Fall_2017`（人类可读），
/// 两者不可混用。
fn edition_dir(edition: &str) -> String {
    edition.replace(' ', "_")
}

/// 版次 → SEP 归档 URL 目录段（**四季缩写 + 四位年份，全小写**）。
///
/// SEP 归档目录名不是季名全称：`Fall 2017` → `fall2017`、`Spring 2020` → `spr2020`、
/// `Summer 2024` → `sum2024`、`Winter 2023` → `win2023`。用全称（`spring2020`）
/// 恒 404（2026-12-24 实测 25 条）。
fn edition_url_segment(edition: &str) -> String {
    let mut it = edition.split_whitespace();
    let season = it.next().unwrap_or("");
    let year = it.next().unwrap_or("");
    let abbr = if season.eq_ignore_ascii_case("fall") {
        "fall".to_string()
    } else if season.eq_ignore_ascii_case("spring") {
        "spr".to_string()
    } else if season.eq_ignore_ascii_case("summer") {
        "sum".to_string()
    } else if season.eq_ignore_ascii_case("winter") {
        "win".to_string()
    } else {
        season.to_ascii_lowercase()
    };
    format!("{abbr}{year}")
}

/// 归档页 URL：`archives/<segment>/entries/<slug>/`（segment 为小写无下划线）。
fn archive_url(slug: &str, edition: &str) -> String {
    format!(
        "{}/archives/{}/entries/{slug}/",
        crate::http::BASE,
        edition_url_segment(edition)
    )
}

/// 从 `parser::parse_entry` 的块序列抽出段级记录（§13.2 结构）。
///
/// 角色按最近一个「文献节／注节／相关条目节」标题切换；正文块含 `h2`/`h3`/`h4`
/// 自身也算正文（其文字成为后续段的 `heading`）。空串与纯标记块丢弃。
fn blocks_to_paras(slug: &str, edition: &str, entry: &Value) -> (Vec<Value>, usize) {
    // 节标题的识别不依赖 `type`：SEP 旧版模板把节标题渲成 `li` 列表项
    // （metaphysics 判例：整份目录与各节标题都是 `[LI]`），新版用 `h2`/`h3`。
    // 两路都按「文本以节号开头」识别，并排除正文中以编号开头的句子。
    static SEC_HEAD: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let sec_head = SEC_HEAD.get_or_init(|| regex::Regex::new(r"^\d+(?:\.\d+)*\.?\s+\S").unwrap());
    let mut out = Vec::new();
    let mut order = 0usize;
    let mut role = "body";
    let mut heading = String::new();
    let mut per_role: BTreeMap<&str, usize> = BTreeMap::new();
    let mut raw_chars = 0usize;
    let blocks = entry
        .get("blocks")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    // 目录剥离（两遍）：SEP 页面在正文前重列一遍全篇节标题（`[LI]` 串），
    // 判据是**同一节号出现两次**（目录一次、正文一次）。先扫出所有这些节号
    // 的原始位置，取每个节号的第二次出现位置，最小值即正文起点
    // （metaphysics/Fall_2021 判例：p004 目录起，p009 才回到正文）。
    let is_head = |ty: &str, text: &str| -> bool {
        matches!(ty, "h2" | "h3" | "h4")
            || (sec_head.is_match(text)
                && !text.ends_with('.')
                && !text.ends_with('。')
                && text.chars().count() <= 90
                && !text.contains("。"))
    };
    let mut seen: BTreeMap<String, usize> = BTreeMap::new(); // 节号 -> 已见次数
    let mut second_at: Option<usize> = None;
    let mut idx = 0usize;
    for b in &blocks {
        let ty = text_of(b, "type");
        let text = text_of(b, "text").trim();
        if text.is_empty() {
            continue;
        }
        if is_head(ty, text)
            && let Some(c) = sec_head.captures(text)
        {
            let sec = c[0].trim_end_matches('.').trim().to_string();
            let n = seen.entry(sec.clone()).or_insert(0);
            *n += 1;
            if *n == 2 && second_at.is_none() {
                second_at = Some(idx);
            }
        }
        idx += 1;
    }
    // 只有「确有重复」时才剥离，且剥离点必须是该重复号的第二次出现。
    let mut started = second_at.is_none();
    let body_start = second_at.unwrap_or(0);
    idx = 0;

    for b in blocks {
        let ty = text_of(&b, "type");
        let text = text_of(&b, "text").trim().to_string();
        if text.is_empty() {
            continue;
        }
        if !started && idx >= body_start {
            started = true;
        }
        idx += 1;
        let is_sec_head = is_head(ty, &text);
        if matches!(ty, "h2" | "h3") || (is_sec_head && matches!(ty, "li" | "h1")) {
            let low = text.to_ascii_lowercase();
            role = if low.starts_with("bibliography") || low.starts_with("references") {
                "bib"
            } else if low.starts_with("notes") {
                "note"
            } else if low.starts_with("related entries") {
                "related"
            } else if low.starts_with("academic tools") || low.starts_with("other internet resources") {
                "other"
            } else {
                "body"
            };
        }
        if is_sec_head && role == "body" {
            // 目录残块（正文起点之前）不设 heading，避免污染正文节结构。
            if started {
                let sec = b.get("section").and_then(Value::as_str).unwrap_or("");
                heading = if sec.is_empty() {
                    text.clone()
                } else {
                    let mut t = text.clone();
                    if let Some(rest) = t.strip_prefix(sec).and_then(|r| r.strip_prefix('.')) {
                        t = rest.trim().to_string();
                    }
                    format!("{sec}. {t}")
                };
            }
            continue;
        }
        // 文献／注／相关条目节的标题同样不单独成段（既有 src 自首条文献起算）。
        if matches!(ty, "h2" | "h3" | "h4") {
            continue;
        }
        // 正文起点之前的非标题块（题注／译者）一并剥离，不参与正文段。
        if !started {
            continue;
        }
        let n = per_role.entry(role).or_insert(0);
        *n += 1;
        order += 1;
        raw_chars += text.chars().count();
        out.push(json!({
            "schema": "sep-cn-xref-src/1",
            "slug": slug,
            "edition": edition,
            "p_id": format!("{edition}/{slug}#{role}.p{n:03}"),
            "role": role,
            "order": order,
            "heading": if role == "body" { heading.clone() } else { String::new() },
            "text": text,
            "sha256": crate::hex_lower(Sha256::digest(text.as_bytes())),
        }));
    }
    (out, raw_chars)
}

/// 读回既有 manifest，剔除同 id 的旧记录（重抓时覆盖）。
fn load_src_manifest(root: &Path) -> Vec<Value> {
    let path = root.join(SRC_MANIFEST_REL);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect()
}

/// `sep xref src-fetch`：按指定归档版次抓取并标准化（幂等；raw HTML 不落盘）。
pub fn src_fetch(root: &Path, slugs: &[String], edition_raw: &str, dry_run: bool) -> Envelope {
    if let Some(bad) = slugs.iter().find(|s| !crate::slug::is_valid(s)) {
        return Envelope::new("xref.src-fetch", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_XREF_SLUG",
            format!("非法 slug: {bad:?}（仅 ASCII 字母数字、-、_，非空且不以 - 开头）"),
        )]);
    }
    let Some(edition) = norm_edition(edition_raw) else {
        return Envelope::new("xref.src-fetch", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_XREF_EDITION",
            format!("版次非法 `{edition_raw}`；须形如 Fall_2017／Spring 2023（四季名＋四位年份）"),
        )]);
    };
    // 并发抓取：网络往返是主要成本，按 rayon 默认并行度并行；写盘与 manifest 归并串行，
    // 避免并发写同一文件（`http::get` 的日志已按行追加，自身并发安全）。
    let fetched: Vec<FetchedSource> = {
        use rayon::prelude::*;
        slugs
            .par_iter()
            .map(|slug| {
                let url = archive_url(slug, &edition);
                let r = crate::http::get(root, &url, None, 3).map_err(|e| e.detail);
                (slug.clone(), r)
            })
            .collect()
    };

    let mut written: Vec<Value> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let mut failed: Vec<Value> = Vec::new();
    let mut manifest = load_src_manifest(root);

    for (slug, result) in fetched {
        let url = archive_url(&slug, &edition);
        let (status, body) = match result {
            Ok(v) => v,
            Err(detail) => {
                failed.push(json!({"slug": slug, "url": url, "error": detail}));
                continue;
            }
        };
        if status != 200 {
            failed.push(json!({"slug": slug, "url": url, "http_status": status}));
            // 失败也要留痕（§13.2／Q10：抓取失败显式化，不静默跳过）。
            manifest.retain(|m| !(text_of(m, "id") == format!("src:{slug}") && text_of(m, "edition") == edition));
            manifest.push(json!({
                "id": format!("src:{slug}"),
                "slug": slug,
                "edition": edition,
                "status": format!("HTTP {status}"),
                "url": url,
            }));
            continue;
        }
        let entry = crate::parser::parse_entry(&String::from_utf8_lossy(&body));
        let (paras, chars) = blocks_to_paras(&slug, &edition, &entry);
        if paras.is_empty() {
            failed.push(json!({"slug": slug, "url": url, "error": "页面无可用正文块"}));
            manifest.push(json!({
                "id": format!("src:{slug}"),
                "slug": slug,
                "edition": edition,
                "status": "NOPARAS",
                "url": url,
            }));
            continue;
        }
        let rel = format!("{SRC_PREFIX}{}/{slug}.jsonl", edition_dir(&edition));
        let target = join_rel(root, &rel);
        if !target.starts_with(root.join(SRC_PREFIX)) {
            failed.push(json!({"slug": slug, "error": format!("路径越界（须在 {SRC_PREFIX} 下）：{rel}")}));
            continue;
        }
        let mut text = String::new();
        for p in &paras {
            text.push_str(&serde_json::to_string(p).unwrap());
            text.push('\n');
        }
        let norm_sha = crate::hex_lower(Sha256::digest(text.as_bytes()));
        let raw_sha = crate::hex_lower(Sha256::digest(&body));
        // 幂等：同 id＋同版次＋同 raw_sha＋同抽取器版本，且文件在盘未改，才跳过。
        // 抽取器版本（`SRC_PARSER_REV`）必须参与判据，否则改进抽取逻辑后旧产物
        // 会被错判为「已是最新」而永不重生成（2026-12-24 metaphysics 判例：
        // 修好 `li` 节标题识别后仍被 skipped）。
        // 盘上文件还须复算 SHA-256 等于 manifest.norm_sha256（防被改／截断后误跳）。
        let disk_sha_ok = std::fs::read(&target)
            .map(|b| crate::hex_lower(Sha256::digest(&b)) == norm_sha)
            .unwrap_or(false);
        let id = format!("src:{slug}");
        let already = manifest.iter().find(|m| {
            text_of(m, "id") == id
                && text_of(m, "edition") == edition
                && text_of(m, "raw_sha256") == raw_sha
                && text_of(m, "parser_rev") == SRC_PARSER_REV
                && text_of(m, "path") == rel
                && text_of(m, "norm_sha256") == norm_sha
                && disk_sha_ok
        });
        if already.is_some() {
            skipped.push(slug.clone());
            continue;
        }
        if !dry_run {
            if let Some(dir) = target.parent()
                && let Err(e) = std::fs::create_dir_all(dir)
            {
                failed.push(json!({"slug": slug, "error": format!("建 {} 失败：{e}", dir.display())}));
                continue;
            }
            if let Some(dir) = target.parent()
                && let (Ok(root_canon), Ok(dir_canon)) = (root.canonicalize(), dir.canonicalize())
                && !dir_canon.starts_with(&root_canon)
            {
                failed.push(json!({"slug": slug, "error": format!("路径越界（须在仓库根内）：{rel}")}));
                continue;
            }
            if let Err(e) = std::fs::write(&target, &text) {
                failed.push(json!({"slug": slug, "error": format!("写 {rel} 失败：{e}")}));
                continue;
            }
        }
        let body_paras = paras.iter().filter(|p| text_of(p, "role") == "body").count();
        let rec = json!({
            "id": id,
            "slug": slug,
            "edition": edition,
            "status": "OK",
            "url": url,
            "http_status": status,
            "raw_sha256": raw_sha,
            "bytes": body.len(),
            "paras": body_paras,
            "chars": chars,
            "path": rel,
            "norm_sha256": norm_sha,
            "parser_rev": SRC_PARSER_REV,
        });
        manifest.retain(|m| !(text_of(m, "id") == id && text_of(m, "edition") == edition));
        manifest.push(rec.clone());
        written.push(rec);
    }

    if !dry_run {
        manifest.sort_by(|a, b| text_of(a, "id").cmp(text_of(b, "id")));
        let body: String = manifest
            .iter()
            .map(|m| format!("{}\n", serde_json::to_string(m).unwrap()))
            .collect();
        let path = root.join(SRC_MANIFEST_REL);
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = std::fs::write(&path, body) {
            return Envelope::new("xref.src-fetch", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_XREF_IO", format!("写 manifest 失败：{e}"))]);
        }
    }

    let ok = failed.is_empty();
    let data = json!({
        "edition": edition,
        "dry_run": dry_run,
        "written": written,
        "skipped": skipped,
        "failed": failed,
    });
    if ok {
        Envelope::new("xref.src-fetch", EXIT_OK).with_data(data)
    } else {
        let errs: Vec<Diagnostic> = failed
            .iter()
            .map(|f| Diagnostic::error("E_XREF_FETCH", serde_json::to_string(f).unwrap_or_default()))
            .collect();
        Envelope::new("xref.src-fetch", EXIT_VIOLATION)
            .with_errors(errs)
            .with_data(data)
    }
}

fn walk_src(dir: &Path, acc: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            walk_src(&p, acc);
        } else if p.is_file() {
            let s = p.to_string_lossy().replace('\\', "/");
            if let Some(pos) = s.find(SRC_PREFIX)
                && s.ends_with(".jsonl")
                && !s.ends_with("manifest.jsonl")
            {
                acc.push(s[pos..].to_string());
            }
        }
    }
}

/// `sep xref align`：按 `src/<edition>` 重建条目级段落对齐（Q21-B）。
///
/// 与 `en/` 底本对齐的差别只在基线：节切分与段落取自 `src` 的结构化行，
/// 因此不受 `en/` 版次漂移影响。输出换掉 `align.jsonl` 里该 item 的旧行，
/// 并给新行打 `align_mode=src-edition`。
/// 按 `align.jsonl` 的现成行重算质量标记（不改底本、不改对齐）。
///
/// 用于把历史 `quality.jsonl` 统一到当前阈值口径（F1）：底本仍是该条原有的
/// `en/` 或 `src`（由既有 align 行决定），只重新套用 `ratio`／节／段规则。
/// 英文 markdown 的正文节标题：`## N. Title`（排除 References／Notes／Academic Tools／
/// Other Internet Resources／Related Entries 等非正文节）。
fn collect_en_sections(text: &str) -> Vec<(String, String)> {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"^##\s+(\d+(?:\.\d+)*)\.\s+(.+)$").unwrap());
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(c) = re.captures(line) {
            let title = c[2].trim().to_string();
            let low = title.to_ascii_lowercase();
            let skip = low.starts_with("references")
                || low.starts_with("bibliography")
                || low.starts_with("notes")
                || low.starts_with("academic tools")
                || low.starts_with("other internet resources")
                || low.starts_with("related entries");
            if skip {
                continue;
            }
            out.push((c[1].to_string(), title));
        }
    }
    out
}

/// 中文 markdown 的编号节标题：`N 标题`／`N. 标题`／`N.标题`／`N.N 标题`。
///
/// 中文译文的排版三种写法并存（`1.心理享乐主义` 点号后无空格、
/// `1.1 支持…` 点号后空格、`1 形而上学…` 无点号），故正则须三种都容。
fn zh_section_re() -> &'static regex::Regex {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"^(\d+(?:\.\d+)*)(?:\.\s*|\s+)(\S.{0,40})$").unwrap())
}

/// 中文编号节标题的统一判据（`align_items` 与 `quality_recompute` 共用）：
/// 返回 `(节号, 标题)`；非标题行返回 `None`。
fn zh_section_heading(line: &str) -> Option<(String, String)> {
    let t = line.trim();
    if t.is_empty() || t.starts_with('#') || t.starts_with('>') || t.starts_with("<!--") {
        return None;
    }
    if t.ends_with('。') || t.chars().count() > 42 {
        return None;
    }
    zh_section_re()
        .captures(t)
        .map(|c| (c[1].to_string(), c[2].trim().to_string()))
}

fn collect_zh_sections(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        if let Some((sec, title)) = zh_section_heading(line) {
            // 目录与正文同名节会重复出现；只保留首个即可（判「是否存在」用）。
            if !out.iter().any(|(n, _)| n == &sec) {
                out.push((sec, title));
            }
        }
    }
    out
}

/// 统计英文文本中某节内的段落数。
///
/// 按**行**扫而非按 `\n\n` 分块：`en/` 的节标题常紧跟在上一节末段的空行之后，
/// 但 `split("\n\n")` 会把标题与前后文并入同一块，导致「本节段数」实际是全篇
/// 段数（2026-12-25 判例：`en=206 zh=13` 等巨额偏差）。按行判：遇 `## N.` 切换
/// 归属，节内每个非空、非标题行记 1 段。
fn count_paras_under(text: &str, sec_prefix: &str) -> usize {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"^##\s+(\d+(?:\.\d+)*)\.\s+(.+)$").unwrap());
    let want = sec_prefix.trim_end_matches('.').to_string();
    let mut inside = false;
    let mut n = 0usize;
    for line in text.lines() {
        let t = line.trim();
        if let Some(c) = re.captures(t) {
            // 进入/离开目标节（含子节：`2.1` 归属于 `2`）
            inside = c[1] == want || c[1].starts_with(&format!("{want}."));
            continue;
        }
        if t.is_empty() || t.starts_with('#') || t.starts_with("<!--") {
            continue;
        }
        if inside {
            n += 1;
        }
    }
    n
}

/// 统计中文文本中某节内的段落数。
///
/// 中文译文常见**一行一段**（非空行分隔而非空行分段），故按非空行计数，
/// 与 `align` 的 `zh_first/zh_span` 坐标系一致。
fn count_paras_under_zh(text: &str, sec_no: &str) -> usize {
    let mut inside = false;
    let mut n = 0usize;
    for line in text.lines() {
        if let Some((sec, _)) = zh_section_heading(line) {
            inside = sec == sec_no;
            continue;
        }
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with('>') || t.starts_with("<!--") {
            continue;
        }
        if inside {
            n += 1;
        }
    }
    n
}

pub fn quality_recompute(root: &Path, items: &[String], dry_run: bool) -> Envelope {
    let ds = audit_dataset(root);
    if !ds.violations.is_empty() {
        let errs: Vec<Diagnostic> = ds
            .violations
            .iter()
            .map(|v| Diagnostic::error("E_XREF", v.clone()))
            .collect();
        return Envelope::new("xref.align", EXIT_DATA_ERROR).with_errors(errs);
    }
    let align_path = root.join("baseline/xref/align/align.jsonl");
    let align_rows: Vec<Value> = std::fs::read_to_string(&align_path)
        .ok()
        .map(|t| {
            t.lines()
                .filter(|l| !l.trim().is_empty())
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .collect()
        })
        .unwrap_or_default();

    let mut new_quality: Vec<Value> = Vec::new();
    let mut replaced: Vec<String> = Vec::new();
    let mut failed: Vec<Value> = Vec::new();
    let mut summary: Vec<Value> = Vec::new();

    for item_id in items {
        let Some(it) = ds.items.iter().find(|v| text_of(v, "id") == item_id) else {
            failed.push(json!({"item": item_id, "error": "catalog 无此 id"}));
            continue;
        };
        let slug = text_of(it, "slug");
        let rows: Vec<&Value> = align_rows.iter().filter(|r| text_of(r, "item_id") == item_id).collect();
        if rows.is_empty() {
            failed.push(json!({"item": item_id, "error": "align.jsonl 无该条目行"}));
            continue;
        }
        let mut q: Vec<Value> = Vec::new();
        let mut zh_heads = 0usize;
        for r in &rows {
            let m = text_of(r, "mapping");
            if m == "front-matter" || m == "unaligned" {
                continue;
            }
            if !text_of(r, "zh_heading").is_empty() || m == "heading" {
                zh_heads += 1;
            }
            let ratio = r["len_ratio"].as_f64().unwrap_or(0.0);
            let zh = r["zh_chars"].as_u64().unwrap_or(0) as usize;
            let src = r["en_chars"].as_u64().unwrap_or(0) as usize;
            let pid = text_of(r, "p_id").to_string();
            if src >= 200 && zh < 25 && ratio < 0.08 {
                q.push(json!({
                    "schema": "sep-cn-xref-quality/1", "item_id": item_id, "p_id": pid,
                    "severity": "🟡", "type": "ratio-low",
                    "evidence": format!("zh/en={ratio:.3}"), "suggestion": "核是否漏译", "status": "open",
                }));
            }
            if ratio > 1.15 && src >= 120 {
                q.push(json!({
                    "schema": "sep-cn-xref-quality/1", "item_id": item_id, "p_id": pid,
                    "severity": "🟡", "type": "ratio-high",
                    "evidence": format!("zh/en={ratio:.3}"), "suggestion": "核译注／衍文／合段", "status": "open",
                }));
            }
        }
        let body_rows = rows.iter().filter(|r| text_of(r, "mapping") != "front-matter").count();
        if zh_heads == 0 && body_rows > 0 {
            q.push(json!({
                "schema": "sep-cn-xref-quality/1", "item_id": item_id,
                "p_id": format!("{slug}#doc"), "severity": "🟡", "type": "no-zh-headings",
                "evidence": format!("zh 段落 {body_rows}"), "suggestion": "核译本是否缺节标题／目录", "status": "open",
            }));
        }
        // 节级对照：独立扫「英文底本的 `##` 标题」与「中文正文的编号节标题」。
        //
        // 不能从 align 行反推：align 只保留有中文跨度的行，英文侧独有节根本
        // 无行可据（2026-12-25 判例：19 条 `section-unmatched` 与 4 条
        // `paragraph-count` 整批丢失）。故按标题逐节对照。
        let en_md = text_of(it, "archive_path");
        let slug_letter = slug.chars().next().map(|c| c.to_string()).unwrap_or_default();
        let en_path = root.join(format!("en/{slug_letter}/{slug}.md"));
        let en_text = std::fs::read_to_string(&en_path).unwrap_or_default();
        let zh_text = std::fs::read_to_string(join_rel(root, en_md)).unwrap_or_default();
        // 英文节标题：`## N. Title` 形式（跳过 References／Academic Tools 等非正文节）。
        let en_secs = collect_en_sections(&en_text);
        // 中文节标题：形如 `N. 标题` 或 `N 标题`，长度 ≤42 且不以句号结尾。
        let zh_secs = collect_zh_sections(&zh_text);
        // 节级对照只在中文**确有编号节标题**时才有意义：若译本通篇无编号标题
        // （如 `aesthetic-judgment`、`ancient-soul` 这类纯段落译文），逐节比对
        // 会把每个英文节都判成「未匹配」，产出几十条假阳性（2026-12-25 判例：
        // 84 条 section-unmatched 中大半来自此类）。此时只由 `no-zh-headings`
        // 一条概括，不做节级判定。
        if zh_secs.len() >= 2 {
            for (sec_no, title) in &en_secs {
                let matched = zh_secs.iter().any(|(n, _)| n == sec_no);
                if !matched {
                    let pid = format!("{slug}#m{}", &crate::hex_lower(Sha256::digest(title.as_bytes()))[..8]);
                    q.push(json!({
                        "schema": "sep-cn-xref-quality/1", "item_id": item_id, "p_id": pid,
                        "severity": "🟡", "type": "section-unmatched",
                        "evidence": format!("{sec_no}. {title}"),
                        "suggestion": "英文节在中文无对应：核是否合节、略译或漏译", "status": "open",
                    }));
                } else {
                    // 节级段数比：只在中文侧确有本节段落（`zh_n > 0`）时才判「段数偏少」。
                    // `zh_n == 0` 属「该节无中文段」，已由 `section-unmatched` 覆盖，
                    // 不得重复记为 `paragraph-count`（2026-12-25 判例：`en=8 zh=0`
                    // 类假阳性会与 `section-unmatched` 双重计数）。
                    let en_n = count_paras_under(&en_text, &format!("{sec_no}."));
                    let zh_n = count_paras_under_zh(&zh_text, sec_no);
                    if zh_n > 0 && en_n >= 3 && zh_n * 2 < en_n {
                        q.push(json!({
                            "schema": "sep-cn-xref-quality/1", "item_id": item_id,
                            "p_id": format!("{slug}#s{sec_no}"), "severity": "🟡", "type": "paragraph-count",
                            "evidence": format!("en={en_n} zh={zh_n}"),
                            "suggestion": "中文段数显著少，核合并是否漏句", "status": "open",
                        }));
                    }
                }
            }
        }
        // 文献与工具节未译（⚪ 级，非缺陷而是常见省略）：逐节检查中文正文是否
        // 出现该节的标题（中英任一写法），缺则记一条。这是 §17「完整性」维度
        // 「文献节是否译」的直接依据。
        const REF_SECS: &[(&str, &[&str])] = &[
            ("References（引用注释）", &["references", "参考文献", "引用注释"]),
            ("Academic Tools", &["academic tools", "学术工具"]),
            (
                "Other Internet Resources",
                &["other internet resources", "其他互联网资源"],
            ),
            ("Related Entries", &["related entries", "相关条目"]),
            ("Acknowledgments", &["acknowledgments", "acknowledgements", "致谢"]),
        ];
        let zh_low = zh_text.to_ascii_lowercase();
        for (label, keys) in REF_SECS {
            let present = keys.iter().any(|k| {
                if k.is_ascii() {
                    zh_low.contains(&k.to_ascii_lowercase())
                } else {
                    zh_text.contains(k)
                }
            });
            if !present {
                q.push(json!({
                    "schema": "sep-cn-xref-quality/1", "item_id": item_id,
                    "p_id": format!("{slug}#ref"), "severity": "⚪",
                    "type": "references-not-translated", "evidence": label,
                    "suggestion": "工具／文献节未译，属常见省略", "status": "open",
                }));
            }
        }

        summary.push(json!({"item": item_id, "align_rows": rows.len(), "quality_rows": q.len()}));
        new_quality.extend(q);
        replaced.push(item_id.clone());
    }

    // 守卫按 `replaced`（而非 `new_quality`）判：本次重算问题数为 0 时也要写回，
    // 否则旧 quality 中该 item 的过时问题行会残留，两表脱钩。
    if !dry_run && !replaced.is_empty() {
        let qpath = root.join("baseline/xref/align/quality.jsonl");
        let qexisting: Vec<Value> = std::fs::read_to_string(&qpath)
            .ok()
            .map(|t| {
                t.lines()
                    .filter(|l| !l.trim().is_empty())
                    .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                    .collect()
            })
            .unwrap_or_default();
        let mut allq: Vec<Value> = qexisting
            .into_iter()
            .filter(|r| !replaced.contains(&text_of(r, "item_id").to_string()))
            .collect();
        allq.extend(new_quality.iter().cloned());
        allq.sort_by(|a, b| {
            (text_of(a, "item_id"), text_of(a, "p_id")).cmp(&(text_of(b, "item_id"), text_of(b, "p_id")))
        });
        let body: String = allq
            .iter()
            .map(|r| format!("{}\n", serde_json::to_string(r).unwrap()))
            .collect();
        if let Err(e) = std::fs::write(&qpath, body) {
            return Envelope::new("xref.align", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_XREF_IO",
                format!("写 quality.jsonl 失败：{e}"),
            )]);
        }
    }

    let ok = failed.is_empty();
    let data = json!({
        "dry_run": dry_run, "summary": summary, "replaced": replaced,
        "quality_rows": new_quality.len(), "failed": failed,
    });
    if ok {
        Envelope::new("xref.align", EXIT_OK).with_data(data)
    } else {
        let errs: Vec<Diagnostic> = failed
            .iter()
            .map(|f| Diagnostic::error("E_XREF_ALIGN", serde_json::to_string(f).unwrap_or_default()))
            .collect();
        Envelope::new("xref.align", EXIT_VIOLATION)
            .with_errors(errs)
            .with_data(data)
    }
}

pub fn align_items(root: &Path, items: &[String], dry_run: bool) -> Envelope {
    let ds = audit_dataset(root);
    if !ds.violations.is_empty() {
        let errs: Vec<Diagnostic> = ds
            .violations
            .iter()
            .map(|v| Diagnostic::error("E_XREF", v.clone()))
            .collect();
        return Envelope::new("xref.align", EXIT_DATA_ERROR).with_errors(errs);
    }
    let align_path = root.join("baseline/xref/align/align.jsonl");
    let existing: Vec<Value> = std::fs::read_to_string(&align_path)
        .ok()
        .map(|t| {
            t.lines()
                .filter(|l| !l.trim().is_empty())
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .collect()
        })
        .unwrap_or_default();

    let mut new_rows: Vec<Value> = Vec::new();
    let mut new_quality: Vec<Value> = Vec::new();
    let mut replaced: Vec<String> = Vec::new();
    let mut failed: Vec<Value> = Vec::new();
    let mut summary: Vec<Value> = Vec::new();

    for item_id in items {
        let Some(it) = ds.items.iter().find(|v| text_of(v, "id") == item_id) else {
            failed.push(json!({"item": item_id, "error": "catalog 无此 id"}));
            continue;
        };
        if text_of(it, "admission") != "admitted" {
            failed.push(json!({"item": item_id, "error": "非 admitted，不参与对齐"}));
            continue;
        }
        let slug = text_of(it, "slug");
        let edition = text_of(it, "sep_edition");
        let Some(ed) = norm_edition(edition) else {
            failed.push(json!({"item": item_id, "error": format!("sep_edition 不可解析：`{edition}`")}));
            continue;
        };
        let src_rel = format!("{SRC_PREFIX}{}/{slug}.jsonl", edition_dir(&ed));
        let Ok(src_text) = std::fs::read_to_string(join_rel(root, &src_rel)) else {
            failed.push(json!({"item": item_id, "error": format!("缺 {src_rel}（先 src-fetch）")}));
            continue;
        };
        let src_rows: Vec<Value> = src_text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .collect();
        let body: Vec<&Value> = src_rows.iter().filter(|r| text_of(r, "role") == "body").collect();
        if body.is_empty() {
            failed.push(json!({"item": item_id, "error": format!("{src_rel} 无 body 段")}));
            continue;
        }

        let zh_rel = text_of(it, "archive_path");
        let Ok(zh_text) = std::fs::read_to_string(join_rel(root, zh_rel)) else {
            failed.push(json!({"item": item_id, "error": format!("缺正文 {zh_rel}")}));
            continue;
        };
        // 非空行索引即 zh_first 的坐标；跳过元数据头与纯标题行按需标注。
        let zh_lines: Vec<&str> = zh_text.lines().collect();
        let zh_ne: Vec<(usize, &str)> = zh_lines
            .iter()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty())
            .map(|(i, l)| (i, l.trim()))
            .collect();

        // 英侧：按 heading 变化切分成「节块」，每块是若干 body 段。
        let mut blocks: Vec<SectionBlock> = Vec::new(); // (heading, [(src_idx, line, chars)])
        for (i, r) in body.iter().enumerate() {
            let h = text_of(r, "heading").to_string();
            let chars = text_of(r, "text").chars().count();
            match blocks.last_mut() {
                Some((last_h, rows)) if last_h == &h => rows.push((i, 0, chars)),
                _ => blocks.push((h, vec![(i, 0, chars)])),
            }
        }

        // 中侧：按编号标题与正文行区分；标题行做节匹配，正文行做段落分配。
        // 节号识别：先收全部候选标题行，再剔除目录区。
        //
        // 双语对照页把中文目录与英文目录排在正文前（metaphysics 判例：中文目录
        // 1–5、英文目录 2.2–5 都在正文前）。目录的形态特征是**连续相邻、之间
        // 无正文**（每个候选与前一个候选之间没有段落行）。因此：从首个候选起
        // 向后扫，若某候选与前一个候选之间夹有正文行，则它已是正文标题；
        // 在此之前的所有候选（连续的标题行串）一律作目录剥离。
        let head_ok = |l: &str| -> Option<String> { zh_section_heading(l).map(|(sec, _)| sec) };
        let mut cand: Vec<usize> = Vec::new();
        for (k, (_, l)) in zh_ne.iter().enumerate() {
            if head_ok(l).is_some() {
                cand.push(k);
            }
        }
        // 正文起点：目录的可靠判据是**标题行的密集簇**。
        //
        // 双语对照页把中文目录与英文目录排在正文前（metaphysics 判例：中文目录
        // 占 10–22，英文目录占 26–35，正文标题从 51 起）。目录的形态特征：连续
        // 多条候选之间几乎无正文（间距 ≤ 4 个非空行）。正文标题则被成段正文
        // 分隔（间距常 15~25）。故：把候选按「间距 ≤ 4」聚成簇，凡簇大小 ≥ 4
        // 判为目录；正文起点取最后一个目录簇之后的首个候选。
        let mut clusters: Vec<(usize, usize)> = Vec::new(); // (起始 cand 下标, 结束 cand 下标)
        let mut s = 0usize;
        for i in 1..cand.len() {
            if cand[i] - cand[i - 1] > 4 {
                clusters.push((s, i - 1));
                s = i;
            }
        }
        if !cand.is_empty() {
            clusters.push((s, cand.len() - 1));
        }
        let toc_like: Vec<(usize, usize)> = clusters.iter().copied().filter(|(a, b)| b - a + 1 >= 4).collect();
        let body_start = match toc_like.last() {
            Some((_, b)) => {
                let after = cand[*b];
                cand.iter().copied().find(|k| *k > after).unwrap_or(0)
            }
            None => 0,
        };

        let mut zh_heads: Vec<(usize, String)> = Vec::new();
        let mut zh_paras: Vec<(usize, usize)> = Vec::new();
        for (k, (_, l)) in zh_ne.iter().enumerate() {
            match head_ok(l) {
                Some(_) if k >= body_start => zh_heads.push((k, l.to_string())),
                // 目录区内的标题与正文起点前的任何行都不参与段落分配。
                Some(_) => {}
                None if k >= body_start => zh_paras.push((k, l.chars().count())),
                None => {}
            }
        }

        // 节配对：按英文块序号与中文标题序号单调推进；无标题即整篇一块。
        let mut rows: Vec<Value> = Vec::new();
        // 正文起点之前若有实质文本（题注／译者），记一行 front-matter。
        let pre_chars: usize = zh_ne
            .iter()
            .take(body_start)
            .map(|(_, l)| *l)
            .filter(|l| !l.starts_with('>') && !l.starts_with("<!--") && !l.starts_with('#'))
            .map(|l| l.chars().count())
            .sum();
        if pre_chars > 0 {
            rows.push(json!({
                "schema": "sep-cn-xref-align/1",
                "item_id": item_id, "slug": slug,
                "p_id": format!("{slug}#front.p01"),
                "src_path": "", "src_role": "", "src_order": 0,
                "src_heading": "(front-matter)", "src_chars": 0,
                "zh_path": zh_rel, "zh_first": 0, "zh_span": body_start, "zh_chars": pre_chars,
                "len_ratio": 0.0, "mapping": "front-matter",
                "confidence": "high", "review": "ok",
                "align_mode": "src-edition",
                "notes": "题注／目录／译者等元信息，不参与正文对齐",
            }));
        }
        let en_blocks = blocks.len();
        let zh_count = zh_paras.len();
        let mut zh_cursor = 0usize;
        for (bi, (heading, en_rows)) in blocks.iter().enumerate() {
            // 本节在中文侧应占的段数：按剩余比例分配（最后一块吃掉剩余）。
            let take = if en_blocks == 1 {
                zh_count
            } else if bi + 1 == en_blocks {
                zh_count - zh_cursor
            } else {
                ((zh_count as f64) * ((bi + 1) as f64) / (en_blocks as f64)).round() as usize - zh_cursor
            };
            let take = take.min(zh_count - zh_cursor);
            let zh_slice = &zh_paras[zh_cursor..zh_cursor + take];
            zh_cursor += take;
            if zh_slice.is_empty() {
                for (si, _, chars) in en_rows {
                    rows.push(json!({
                        "schema": "sep-cn-xref-align/1",
                        "item_id": item_id, "slug": slug,
                        "p_id": format!("{slug}#{}.p{:02}", short_role(bi), 0),
                        "src_path": src_rel, "src_role": "body",
                        "src_order": body[*si]["order"],
                        "src_heading": heading,
                        "src_chars": chars,
                        "zh_path": zh_rel, "zh_first": -1, "zh_span": 0, "zh_chars": 0,
                        "len_ratio": 0.0, "mapping": "unaligned",
                        "confidence": "low", "review": "needs_human",
                        "align_mode": "src-edition",
                        "notes": "中文侧无对应段（本节未译）",
                    }));
                }
                continue;
            }
            // 段分配：本块英文段数与中文段数按跨度比例；多对一记 merged。
            let en_n = en_rows.len();
            let zh_n = zh_slice.len();
            for (k, (si, _, chars)) in en_rows.iter().enumerate() {
                // `zf_rel` 是本行在 `zh_slice` 内的相对起点（非全局非空行号），
                // `zf` 是全局非空行号（写进产物供定位用）。
                let (zf_rel, zs) = if en_n == zh_n {
                    (k, 1usize)
                } else if zh_n == 1 {
                    (0, 1)
                } else {
                    let a = (zh_n as f64) * (k as f64) / (en_n as f64);
                    let b = (zh_n as f64) * ((k + 1) as f64) / (en_n as f64);
                    let s = a.floor() as usize;
                    let e = (b.ceil() as usize).max(s + 1).min(zh_n);
                    (s, e - s)
                };
                let zf = zh_slice[zf_rel].0;
                let zchars: usize = zh_slice[zf_rel..(zf_rel + zs).min(zh_n)].iter().map(|(_, c)| *c).sum();
                let ratio = if *chars == 0 {
                    0.0
                } else {
                    (zchars as f64) / (*chars as f64)
                };
                let mapping = if en_n == zh_n { "one-to-one" } else { "merged" };
                let conf = if en_n == zh_n || (ratio > 0.08 && ratio < 1.15) {
                    "high"
                } else {
                    "low"
                };
                rows.push(json!({
                    "schema": "sep-cn-xref-align/1",
                    "item_id": item_id, "slug": slug,
                    "p_id": format!("{slug}#s{bi:02}.p{:02}", k + 1),
                    "src_path": src_rel, "src_role": "body",
                    "src_order": body[*si]["order"],
                    "src_heading": heading,
                    "src_chars": chars,
                    "zh_path": zh_rel, "zh_first": zf, "zh_span": zs, "zh_chars": zchars,
                    "len_ratio": (ratio * 1000.0).round() / 1000.0,
                    "mapping": mapping,
                    "confidence": conf,
                    "review": if conf == "high" { "ok" } else { "needs_human" },
                    "align_mode": "src-edition",
                    "notes": "按 src 版次重建（Q21-B）",
                }));
            }
        }
        summary.push(json!({
            "item": item_id, "edition": ed, "src": src_rel,
            "src_body": body.len(), "zh_paras": zh_count, "zh_heads": zh_heads.len(),
            "rows": rows.len(), "blocks": en_blocks,
        }));
        replaced.push(item_id.clone());
        // 质量标记随对齐重算（F1）：两表必须同源同派生，否则 `quality.jsonl`
        // 与 `quality-review.jsonl` 会因重对齐而互相脱钩（2026-12-24 判例：
        // 377 条 vs 1,066 条、880 条 review 在 quality 中无对应）。
        let mut q: Vec<Value> = Vec::new();
        for r in &rows {
            let m = text_of(r, "mapping");
            if m == "front-matter" || m == "unaligned" {
                continue;
            }
            let ratio = r["len_ratio"].as_f64().unwrap_or(0.0);
            let zh = r["zh_chars"].as_u64().unwrap_or(0) as usize;
            let src = r["src_chars"].as_u64().unwrap_or(0) as usize;
            let pid = text_of(r, "p_id").to_string();
            if src >= 200 && zh < 25 && ratio < 0.08 {
                q.push(json!({
                    "schema": "sep-cn-xref-quality/1", "item_id": item_id, "p_id": pid,
                    "severity": "🟡", "type": "ratio-low",
                    "evidence": format!("zh/en={ratio:.3}"), "suggestion": "核是否漏译", "status": "open",
                }));
            }
            if ratio > 1.15 && src >= 120 {
                q.push(json!({
                    "schema": "sep-cn-xref-quality/1", "item_id": item_id, "p_id": pid,
                    "severity": "🟡", "type": "ratio-high",
                    "evidence": format!("zh/en={ratio:.3}"), "suggestion": "核译注／衍文／合段", "status": "open",
                }));
            }
        }
        // 节级检查：英文有 heading 但中文无对应标题 → section-unmatched；
        // 整体无中文节标题 → no-zh-headings；段数差异过大 → paragraph-count。
        if zh_heads.is_empty() && en_blocks > 3 {
            q.push(json!({
                "schema": "sep-cn-xref-quality/1", "item_id": item_id,
                "p_id": format!("{slug}#doc"), "severity": "🟡", "type": "no-zh-headings",
                "evidence": format!("zh 段落 {zh_count}"), "suggestion": "核译本是否缺节标题／目录", "status": "open",
            }));
        }
        for (bi, (heading, en_rows)) in blocks.iter().enumerate() {
            if heading.is_empty() {
                continue;
            }
            let zh_n = rows
                .iter()
                .filter(|r| text_of(r, "p_id").starts_with(&format!("{slug}#s{bi:02}")))
                .count();
            let zh_c = rows
                .iter()
                .filter(|r| text_of(r, "p_id").starts_with(&format!("{slug}#s{bi:02}")))
                .map(|r| r["zh_span"].as_u64().unwrap_or(0))
                .sum::<u64>() as usize;
            if zh_c == 0 {
                q.push(json!({
                    "schema": "sep-cn-xref-quality/1", "item_id": item_id,
                    "p_id": format!("{slug}#s{bi:02}"), "severity": "🟡", "type": "section-unmatched",
                    "evidence": heading, "suggestion": "英文节在中文无对应：核是否合节、略译或漏译", "status": "open",
                }));
            } else if en_rows.len() >= 3 && zh_n * 2 < en_rows.len() {
                q.push(json!({
                    "schema": "sep-cn-xref-quality/1", "item_id": item_id,
                    "p_id": format!("{slug}#s{bi:02}"), "severity": "🟡", "type": "paragraph-count",
                    "evidence": format!("en={} zh={}", en_rows.len(), zh_n),
                    "suggestion": "中文段数显著少，核合并是否漏句", "status": "open",
                }));
            }
        }
        new_quality.extend(q);
        new_rows.extend(rows);
    }

    if !dry_run && !new_rows.is_empty() {
        // 替换：保留其他 item 的行，插入新行（按 item_id、p_id 排序稳定）。
        let keep: Vec<Value> = existing
            .into_iter()
            .filter(|r| !replaced.contains(&text_of(r, "item_id").to_string()))
            .collect();
        let mut all: Vec<Value> = keep;
        all.extend(new_rows.iter().cloned());
        all.sort_by(|a, b| {
            (text_of(a, "item_id"), text_of(a, "p_id")).cmp(&(text_of(b, "item_id"), text_of(b, "p_id")))
        });
        let body_out: String = all
            .iter()
            .map(|r| format!("{}\n", serde_json::to_string(r).unwrap()))
            .collect();
        if let Err(e) = std::fs::write(&align_path, body_out) {
            return Envelope::new("xref.align", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_XREF_IO",
                format!("写 align.jsonl 失败：{e}"),
            )]);
        }
    }

    // 质量标记写回：与 align 同步替换该 item 旧行（F1：两表同源同派生）。
    // 即使本次重算问题数为 0，只要该 item 已替换（`replaced`），仍须写回以清旧行。
    if !dry_run && !replaced.is_empty() {
        let qpath = root.join("baseline/xref/align/quality.jsonl");
        let qexisting: Vec<Value> = std::fs::read_to_string(&qpath)
            .ok()
            .map(|t| {
                t.lines()
                    .filter(|l| !l.trim().is_empty())
                    .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                    .collect()
            })
            .unwrap_or_default();
        let mut allq: Vec<Value> = qexisting
            .into_iter()
            .filter(|r| !replaced.contains(&text_of(r, "item_id").to_string()))
            .collect();
        allq.extend(new_quality.iter().cloned());
        allq.sort_by(|a, b| {
            (text_of(a, "item_id"), text_of(a, "p_id")).cmp(&(text_of(b, "item_id"), text_of(b, "p_id")))
        });
        let qbody: String = allq
            .iter()
            .map(|r| format!("{}\n", serde_json::to_string(r).unwrap()))
            .collect();
        if let Err(e) = std::fs::write(&qpath, qbody) {
            return Envelope::new("xref.align", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_XREF_IO",
                format!("写 quality.jsonl 失败：{e}"),
            )]);
        }
    }

    let ok = failed.is_empty();
    let data = json!({
        "dry_run": dry_run,
        "summary": summary,
        "replaced": replaced,
        "rows": new_rows.len(),
        "quality_rows": new_quality.len(),
        "failed": failed,
    });
    if ok {
        Envelope::new("xref.align", EXIT_OK).with_data(data)
    } else {
        let errs: Vec<Diagnostic> = failed
            .iter()
            .map(|f| Diagnostic::error("E_XREF_ALIGN", serde_json::to_string(f).unwrap_or_default()))
            .collect();
        Envelope::new("xref.align", EXIT_VIOLATION)
            .with_errors(errs)
            .with_data(data)
    }
}

fn short_role(_: usize) -> &'static str {
    "s"
}

/// §17 评价体系：七维权重（满分 100，§17.1）。
/// §17.1 七维权重（满分 100）：`source_reliability 25｜completeness 20｜terminology 15｜
/// persons 10｜structure 10｜scholarly_note 10｜edition_traceability 10`。权重落在各
/// `dim_*` 构造器里，此处不另立副本以免两处漂移。
///
/// 中文完整性的中英字符比满分带（§17.1：正文段 0.18–0.55）。
const ZH_RATIO_BAND: (f64, f64) = (0.18, 0.55);
/// 评分产物 schema。
const SCORE_SCHEMA: &str = "sep-cn-xref-score/1";
const ALIGN_REL: &str = "baseline/xref/align/align.jsonl";
const LEX_TBX_REL: &str = "baseline/xref/align/lex-tbx.jsonl";
const QUALITY_REL: &str = "baseline/xref/align/quality.jsonl";
const PARA_INDEX_NONZH_REL: &str = "baseline/xref/align/para-index-nonzh.jsonl";
const RATIO_BANDS_REL: &str = "baseline/xref/eval/ratio-bands.json";

/// 一维结果：分值、权重、可复算依据、缺失子项说明、该维是否整体可算。
struct DimScore {
    name: &'static str,
    score: f64,
    weight: f64,
    basis: String,
    missing: Vec<String>,
    /// 该维主数据源是否存在。`false` 即整维无源（记 0 分并入 `unscored`），
    /// 用来算「可算权重」以区分「低分」与「无据」——两者不可混为一谈。
    computable: bool,
}

impl DimScore {
    fn new(name: &'static str, score: f64, weight: f64, basis: String) -> Self {
        Self {
            name,
            score: score.clamp(0.0, weight),
            weight,
            basis,
            missing: Vec::new(),
            computable: true,
        }
    }

    /// 整维无数据源：0 分、不可算、必须留痕。
    fn absent(name: &'static str, weight: f64, basis: String, what: impl Into<String>) -> Self {
        Self {
            name,
            score: 0.0,
            weight,
            basis,
            missing: vec![what.into()],
            computable: false,
        }
    }

    fn to_json(&self) -> Value {
        json!({
            "name": self.name,
            "score": (self.score * 100.0).round() / 100.0,
            "weight": self.weight,
            "basis": self.basis,
            "missing": self.missing,
        })
    }
}

/// §17.1 分层：`ex≥95`｜`sss 90–94`｜…｜`f<40`。边界按「含下界」判，故 95.0 即 ex。
fn score_tier(total: f64) -> &'static str {
    if total >= 95.0 {
        "ex"
    } else if total >= 90.0 {
        "sss"
    } else if total >= 85.0 {
        "ss"
    } else if total >= 80.0 {
        "s"
    } else if total >= 75.0 {
        "a"
    } else if total >= 70.0 {
        "b"
    } else if total >= 60.0 {
        "c"
    } else if total >= 50.0 {
        "d"
    } else if total >= 40.0 {
        "e"
    } else {
        "f"
    }
}

/// 读 jsonl 为 `Value` 流；文件缺省即空（缺文件由调用方按维度判 gap）。
fn read_jsonl(path: &Path) -> Vec<Value> {
    std::fs::read_to_string(path)
        .ok()
        .map(|t| {
            t.lines()
                .filter(|l| !l.trim().is_empty())
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .collect()
        })
        .unwrap_or_default()
}

/// 按 `item_id` 分组的四张评分输入表（`score_items` 循环外一次加载，避免逐条全量重读）。
#[derive(Default)]
struct ScoreCorpus {
    align: HashMap<String, Vec<Value>>,
    lex: HashMap<String, Vec<Value>>,
    quality: HashMap<String, Vec<Value>>,
    para: HashMap<String, Vec<Value>>,
}

fn group_by_item_id(path: &Path) -> HashMap<String, Vec<Value>> {
    let mut out: HashMap<String, Vec<Value>> = HashMap::new();
    for row in read_jsonl(path) {
        let id = text_of(&row, "item_id").to_string();
        out.entry(id).or_default().push(row);
    }
    out
}

impl ScoreCorpus {
    fn load(root: &Path) -> Self {
        Self {
            align: group_by_item_id(&root.join(ALIGN_REL)),
            lex: group_by_item_id(&root.join(LEX_TBX_REL)),
            quality: group_by_item_id(&root.join(QUALITY_REL)),
            para: group_by_item_id(&root.join(PARA_INDEX_NONZH_REL)),
        }
    }

    fn rows<'a>(map: &'a HashMap<String, Vec<Value>>, id: &str) -> &'a [Value] {
        map.get(id).map(Vec::as_slice).unwrap_or(&[])
    }
}

/// 单值取数：`Value` 的 f64（整型与浮点都收）。
fn num_of(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64)
}

/// 中位数（偶数取中间两值均值）；空集返回 `None`。
fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut v = values.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    Some(if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    })
}

/// 版本号归一：`Fall_2017`／`Fall 2017` → `Fall_2017` 目录名；不可解析返回 `None`。
fn edition_dir_of(raw: &str) -> Option<String> {
    norm_edition(raw).map(|e| edition_dir(&e))
}

/// 从节标题抽出节号（`1.`／`2.7`／`03 `），供节覆盖率按号配对。
fn section_number(heading: &str) -> Option<String> {
    let s = heading.trim_start();
    let digits: String = s.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    if digits.is_empty() || !digits.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let n = digits.trim_end_matches('.').to_string();
    if n.is_empty() || n.contains("..") {
        None
    } else {
        Some(n)
    }
}

/// 维度一：来源可靠性（25）——译者实名＋单位 10／SEP 许可或学术期刊 8／许可授权明确 4／URL 可核 3。
fn dim_source_reliability(it: &Value, sources: &[Value]) -> DimScore {
    let sid = text_of(it, "source_id");
    let weight = 25.0_f64;
    let src = sources.iter().find(|s| text_of(s, "id") == sid);
    let mut score = 0.0_f64;
    let mut parts: Vec<String> = Vec::new();
    let mut missing: Vec<String> = Vec::new();

    let Some(src) = src else {
        return DimScore::absent(
            "source_reliability",
            weight,
            format!("来源：sources.json 无 `{sid}` 记录，四子项均无法判"),
            format!("sources.json 缺 source_id `{sid}`"),
        );
    };

    // 10 分：条目译者实名＋单位（§17.1 口径落在 item.translator，非 source.translators_scope）。
    let translators = it
        .get("translator")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if translators.is_empty() {
        missing.push("catalog 该条 translator[] 为空（无译者实名）".into());
    } else {
        let named = translators.iter().all(|t| !text_of(t, "name").trim().is_empty());
        let affil = translators.iter().all(|t| !text_of(t, "affiliation").trim().is_empty());
        if named && affil {
            score += 10.0;
            parts.push("译者实名＋单位齐（10）".into());
        } else if named {
            // 半给：实名在而单位缺，实证上是 admission 的主要缺口。
            score += 5.0;
            parts.push("译者实名齐、单位不全（5）".into());
        } else {
            parts.push("译者未实名（0）".into());
        }
        if !affil {
            missing.push("translator[].affiliation 有缺项".into());
        }
    }

    // 8 分：SEP 许可 granted，或来源属学术期刊／丛书。
    let perm = src
        .get("sep_permission")
        .and_then(|p| p.get("status"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let kind = text_of(src, "kind");
    let academic = matches!(kind, "journal" | "book_series" | "book_series_part");
    if perm == "granted" {
        score += 8.0;
        parts.push("SEP 许可 granted（8）".into());
    } else if academic {
        score += 8.0;
        parts.push(format!("学术载体 kind={kind}（8）"));
    } else {
        parts.push(format!("许可 {perm:?}、kind={kind}，非学术载体（0）"));
        missing.push(format!(
            "sep_permission.status={perm:?} 且 kind={kind} 不属学术期刊／丛书"
        ));
    }

    // 4 分：许可／授权明确（条目 rights_note 优先，退而取来源 license_note）。
    let rn = text_of(it, "rights_note").trim();
    let ln = text_of(src, "license_note").trim();
    if !rn.is_empty() && rn != "not_stated" {
        score += 4.0;
        parts.push("条目 rights_note 明确（4）".into());
    } else if !ln.is_empty() {
        score += 4.0;
        parts.push("来源 license_note 明确（4）".into());
    } else {
        parts.push("许可／授权未说明（0）".into());
        missing.push("item.rights_note 与 source.license_note 皆空".into());
    }

    // 3 分：URL 可核（以 http(s) 开头；非 http 形态不可回源，如 `weixin://`）。
    let url = text_of(it, "url");
    if url.starts_with("http://") || url.starts_with("https://") {
        score += 3.0;
        parts.push("url 为 http(s)（3）".into());
    } else {
        parts.push(format!(
            "url 非 http(s)：`{}`（0）",
            if url.is_empty() { "<空>" } else { url }
        ));
        missing.push("item.url 非 http(s)，不可回源核验".into());
    }

    DimScore {
        name: "source_reliability",
        score: score.min(weight),
        weight,
        basis: format!(
            "来源：catalog item.translator/rights_note/url ＋ sources.json `{sid}`；{}",
            parts.join("；")
        ),
        missing,
        computable: true,
    }
}

/// 维度二：完整性（20）——字符比 12（中文 0.18–0.55 带内满分；非中文按 ratio-bands）
/// ＋节覆盖率 5 ＋文献节已译 3。
fn dim_completeness(
    it: &Value,
    align_rows: &[Value],
    para_rows: &[Value],
    src_rows: &[Value],
    ratio_bands: &Value,
    quality_rows: &[Value],
    archive_text: Option<&str>,
) -> DimScore {
    let weight = 20.0;
    let lang = text_of(it, "lang");
    let mut score = 0.0;
    let mut parts: Vec<String> = Vec::new();
    let mut missing: Vec<String> = Vec::new();

    // — 字符比 12 —
    if lang.starts_with("zh") {
        let ratios: Vec<f64> = align_rows
            .iter()
            .filter(|r| text_of(r, "mapping") != "front-matter")
            .filter(|r| text_of(r, "mapping") != "heading")
            .filter_map(|r| num_of(r, "len_ratio"))
            .collect();
        match median(&ratios) {
            Some(m) => {
                let (lo, hi) = ZH_RATIO_BAND;
                let dev = if m < lo {
                    lo - m
                } else if m > hi {
                    m - hi
                } else {
                    0.0
                };
                // 每偏离 0.01 扣 5 分，扣完为止（满分 12），即线性衰减斜率 500。
                let pts = (12.0 - dev * 500.0).max(0.0);
                score += pts;
                parts.push(format!(
                    "中英字符比中位 {m:.3}（带 {lo}–{hi}，偏离 {dev:.3}→{pts:.1}/12）"
                ));
                if dev > 0.0 {
                    missing.push(format!("中位字符比 {m:.3} 落在带外 {lo}–{hi}"));
                }
            }
            None => missing.push("align.jsonl 无该条正文行（mapping≠front-matter/heading），字符比不可算".into()),
        }
    } else {
        // 非中文：按语种分档（`eval/ratio-bands.json`）。译文侧字符取 para-index-nonzh，
        // 英文侧取 `src/<edition>` 的 body 段。
        let zhc: usize = para_rows.iter().filter_map(|r| num_of(r, "chars")).sum::<f64>() as usize;
        let src_chars: usize = src_rows
            .iter()
            .filter(|r| text_of(r, "role") == "body")
            .map(|r| text_of(r, "text").chars().count())
            .sum();
        let band = ratio_bands
            .get("languages")
            .and_then(|l| l.get(lang))
            .filter(|b| text_of(b, "status") == "calibrated");
        if src_chars == 0 {
            missing.push(format!("`{lang}` 缺 src/<edition> 正文，字符比不可算"));
        } else if let Some(b) = band {
            let ratio = zhc as f64 / src_chars as f64;
            let full_lo = b
                .get("full_band")
                .and_then(|x| x.get(0))
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            let full_hi = b
                .get("full_band")
                .and_then(|x| x.get(1))
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            let zero_lo = b
                .get("zero_band")
                .and_then(|x| x.get(0))
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            let zero_hi = b
                .get("zero_band")
                .and_then(|x| x.get(1))
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            // 带内满分；带外到零分带线性衰减；零分带外 0。
            let pts = if ratio >= full_lo && ratio <= full_hi {
                12.0
            } else if ratio < full_lo {
                if ratio <= zero_lo {
                    0.0
                } else {
                    12.0 * (ratio - zero_lo) / (full_lo - zero_lo)
                }
            } else if ratio >= zero_hi {
                0.0
            } else {
                12.0 * (zero_hi - ratio) / (zero_hi - full_hi)
            };
            score += pts.clamp(0.0, 12.0);
            parts.push(format!(
                "字符比 {ratio:.3}（{lang} 满分带 {full_lo}–{full_hi}，零分带 {zero_lo}–{zero_hi}→{pts:.1}/12；译文 {zhc} 字／原文 {src_chars} 字）"
            ));
            if pts < 12.0 {
                missing.push(format!("字符比 {ratio:.3} 落在 {lang} 满分带外"));
            }
        } else {
            let status = ratio_bands
                .get("languages")
                .and_then(|l| l.get(lang))
                .map(|b| text_of(b, "status"))
                .unwrap_or("缺档");
            parts.push(format!("{lang} 字符比档 status={status}，不设该子维度"));
            missing.push(format!(
                "ratio-bands.json 无 `{lang}` 已校准档（status={status}），按 §17.1 该子项不参与计分"
            ));
        }
    }

    // — 节覆盖率 5：按节号配对（中文 zh_heading / 非中文 para-index head ↔ src heading）—
    let src_nums: BTreeSet<String> = src_rows
        .iter()
        .filter(|r| text_of(r, "role") == "body")
        .filter_map(|r| section_number(text_of(r, "heading")))
        .collect();
    let trans_nums: BTreeSet<String> = if lang.starts_with("zh") {
        align_rows
            .iter()
            .filter_map(|r| section_number(text_of(r, "zh_heading")))
            .collect()
    } else {
        para_rows
            .iter()
            .filter_map(|r| section_number(text_of(r, "head")))
            .collect()
    };
    if src_nums.is_empty() {
        missing.push("src/<edition> 无带节号的 body 节标题，节覆盖率不可算".into());
    } else if trans_nums.is_empty() {
        parts.push("译本无编号节标题，节覆盖率 0/5".into());
        missing.push("译本侧无编号节标题（zh_heading／para head 皆非 `N.` 形式）".into());
    } else {
        let hit = src_nums.intersection(&trans_nums).count();
        let cov = hit as f64 / src_nums.len() as f64;
        score += cov * 5.0;
        parts.push(format!(
            "节覆盖率 {hit}/{}（{cov:.3}→{:.2}/5）",
            src_nums.len(),
            cov * 5.0
        ));
    }

    // — 文献节已译 3：quality.jsonl 无该条 `references-not-translated` —
    let refs_untranslated = quality_rows
        .iter()
        .any(|q| text_of(q, "type") == "references-not-translated");
    if quality_rows.is_empty() {
        // 非中文无 quality 行（quality 仅中文 35 条）：改由译文文本直检文献节标题，
        // 不再因缺标记而整项不可算（2026-12-25 复核：25 条 pt 里 14 条文本可检出）。
        match archive_text {
            Some(txt) => {
                let low = txt.to_lowercase();
                let has_refs = low.contains("referências")
                    || low.contains("referencias")
                    || low.contains("bibliografia")
                    || low.contains("references")
                    || low.contains("bibliography");
                if has_refs {
                    score += 3.0;
                    parts.push("文献节已译（文本检出文献节标题，3）".into());
                } else {
                    missing.push("文本未检出文献节标题，文献节是否已译不可判".into());
                }
            }
            None => {
                missing.push("quality.jsonl 无该条任何标记且译文文本不可读，文献节是否已译不可判".into());
            }
        }
    } else if refs_untranslated {
        parts.push("文献节有 references-not-translated（0/3）".into());
        missing.push("文献节未译（quality.jsonl references-not-translated）".into());
    } else {
        score += 3.0;
        parts.push("文献节无未译标记（3）".into());
    }

    DimScore {
        name: "completeness",
        score: score.min(weight),
        weight,
        basis: format!(
            "来源：align.jsonl／para-index-nonzh.jsonl／src/<edition>／ratio-bands.json／quality.jsonl；{}",
            parts.join("；")
        ),
        missing,
        computable: true,
    }
}

/// 维度三／四：术语（15）与人名（10）一致性——`lex-tbx.jsonl` 的 `verdict=tbx-conflict-high`
/// 条数（`zh_quality=clean` 切片）。按 `kind` 判该维是否有数据源：只有 person 行时
/// terminology 仍须按不可算处理，不得拿空切片当“0 冲突=满分”。
fn dim_tbx(name: &'static str, kind: &str, weight: f64, per: f64, lex_rows: &[Value]) -> DimScore {
    let kind_rows: Vec<&Value> = lex_rows.iter().filter(|r| text_of(r, "kind") == kind).collect();
    if kind_rows.is_empty() {
        return DimScore::absent(
            name,
            weight,
            format!("来源：lex-tbx.jsonl 无该条 {kind} 记录（该语种不做 TBX 交叉，§16／Q19）"),
            format!("lex-tbx.jsonl 无该条 {kind} 记录，冲突率不可算"),
        );
    }
    let conflicts = kind_rows
        .iter()
        .copied()
        .filter(|r| text_of(r, "zh_quality") == "clean")
        .filter(|r| text_of(r, "verdict") == "tbx-conflict-high")
        .count();
    let n = conflicts as f64;
    let score = (weight - n * per).max(0.0);
    let clean_n = kind_rows
        .iter()
        .copied()
        .filter(|r| text_of(r, "zh_quality") == "clean")
        .count();
    DimScore::new(
        name,
        score,
        weight,
        format!(
            "来源：lex-tbx.jsonl 该条 {kind} 类 clean 切片 {clean_n} 条，冲突 high {n:.0} 条（每 {per:.1} 分扣一次）；{score:.1}/{weight}"
        ),
    )
}

/// 维度五：结构可对齐性（10）——`confidence=high` 占比×6 ＋ `anchor` 占比×4。
fn dim_structure(align_rows: &[Value], has_align: bool) -> DimScore {
    let weight = 10.0;
    if !has_align {
        return DimScore::absent(
            "structure",
            weight,
            "来源：align.jsonl 无该条行，结构与锚点占比不可算".to_string(),
            "align.jsonl 无该条行，confidence/anchor 占比不可算",
        );
    }
    let n = align_rows.len() as f64;
    let high = align_rows.iter().filter(|r| text_of(r, "confidence") == "high").count() as f64;
    let anchor = align_rows.iter().filter(|r| text_of(r, "mapping") == "anchor").count() as f64;
    let score = (high / n) * 6.0 + (anchor / n) * 4.0;
    let mut d = DimScore::new(
        "structure",
        score,
        weight,
        format!(
            "来源：align.jsonl 该条 {n:.0} 行；confidence=high {high:.0}（{:.3}×6）＋mapping=anchor {anchor:.0}（{:.3}×4）→{score:.2}/10",
            high / n,
            anchor / n
        ),
    );
    if anchor == 0.0 {
        // 现行产出无 `mapping=anchor` 取值（写盘逻辑只产 one-to-one／merged），
        // 该子项恒 0 而总分上限实为 6 分，必须显式入账。
        d.missing
            .push("align.jsonl 现产无 mapping=anchor 行（anchor 占比子项恒 0，实占 4 分）".into());
    }
    d
}

/// 维度六：译注与学术规范（10）——译注 4／术语对照 3／无 AI 标注 3。
fn dim_scholarly_note(text: &str, lang: &str, has_text: bool) -> DimScore {
    let weight = 10.0;
    if !has_text {
        return DimScore::absent(
            "scholarly_note",
            weight,
            "来源：archive_path 正文不可读，三项均不可算".to_string(),
            "archive_path 正文缺失／不可读",
        );
    }
    let mut score = 0.0;
    let mut parts: Vec<String> = Vec::new();
    let mut missing: Vec<String> = Vec::new();

    // 4 分：译注标记（中文「译者注／译注」；葡语「Nota do tradutor／N.T.／N. T.」；通用 Translated by）。
    // 「N.T.」是葡语 nota do tradutor 的通行缩写（2026-12-25 复核：22 条 pt 缺口里 9 条
    // 文本确有 `N.T.:` 形式的译注，因标记集未含它而整项失分）。
    let note_hits = [
        "译者注",
        "译注",
        "Nota do tradutor",
        "Nota do Tradutor",
        "N.T.",
        "N. T.",
        "Translated by",
        "N. do T.",
    ]
    .iter()
    .filter(|m| text.contains(*m))
    .count();
    if note_hits > 0 {
        score += 4.0;
        parts.push(format!("译注标记 present（{note_hits} 种形态，4）"));
    } else {
        parts.push("无译注标记（0/4）".into());
        missing.push(format!("{lang} 正文未检得译注标记"));
    }

    // 3 分：术语对照括注 ≥3 处（中文全角「（English）」；非中文半角「(English)」）。
    let glosses = count_term_glosses(text, lang);
    if glosses >= 3 {
        score += 3.0;
        parts.push(format!("术语对照括注 {glosses} 处（3）"));
    } else {
        let pts = (glosses as f64) / 3.0 * 3.0;
        score += pts;
        parts.push(format!("术语对照括注 {glosses} 处（{pts:.1}/3）"));
        missing.push(format!("术语对照括注仅 {glosses} 处（阈值 3）"));
    }

    // 3 分：无 AI 标注（不含 ChatGPT／DeepL／机器翻译）。
    let ai_markers = ["ChatGPT", "DeepL", "机器翻译", "GPT-4", "OpenAI"];
    let ai: Vec<&str> = ai_markers
        .iter()
        .copied()
        .filter(|m| text.contains(*m) || text.to_ascii_lowercase().contains(&m.to_ascii_lowercase()))
        .collect();
    if ai.is_empty() {
        score += 3.0;
        parts.push("无 AI 标注（3）".into());
    } else {
        parts.push(format!("检出 AI 标注 {ai:?}（0/3）"));
        missing.push(format!("检出 AI 标注 {ai:?}"));
    }

    DimScore {
        name: "scholarly_note",
        score: score.min(weight),
        weight,
        basis: format!("来源：archive_path 正文全文扫描；{}", parts.join("；")),
        missing,
        computable: true,
    }
}

/// 数术语对照括注：中文按全角「（…）」，非中文按半角「(…)」；只收拉丁字母、无数字、
/// 长度 1–40 的括号串，避免把编号／年份误计。
fn count_term_glosses(text: &str, lang: &str) -> usize {
    let (open, close) = if lang.starts_with("zh") {
        ('（', '）')
    } else {
        ('(', ')')
    };
    let mut n = 0usize;
    let mut rest = text;
    while let Some(i) = rest.find(open) {
        let after = &rest[i + open.len_utf8()..];
        let Some(j) = after.find(close) else { break };
        let inner = &after[..j];
        let latin_start = inner.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
        let no_digit = !inner.chars().any(|c| c.is_ascii_digit());
        let len_ok = (1..=40).contains(&inner.chars().count());
        if latin_start && no_digit && len_ok {
            n += 1;
        }
        rest = &after[j + close.len_utf8()..];
    }
    n
}

/// 维度七：底本可核性（10）——版次明确 5 ＋ `src/<edition>/<slug>.jsonl` 存在 5。
fn dim_edition_traceability(it: &Value, root: &Path) -> DimScore {
    let weight = 10.0_f64;
    let mut score = 0.0_f64;
    let mut parts: Vec<String> = Vec::new();
    let mut missing: Vec<String> = Vec::new();

    let edition = text_of(it, "sep_edition");
    if edition.is_empty() || edition == "edition_unknown" {
        parts.push(format!("sep_edition={edition:?}（0/5）"));
        missing.push("sep_edition 未定（edition_unknown），版次不可核".into());
    } else {
        score += 5.0;
        parts.push(format!("版次 `{edition}` 明确（5）"));
    }

    let slug = text_of(it, "slug");
    let src_rel = edition_dir_of(edition).map(|d| format!("{SRC_PREFIX}{d}/{slug}.jsonl"));
    match src_rel {
        Some(rel) if root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR)).exists() => {
            score += 5.0;
            parts.push(format!("`{rel}` 在盘（5）"));
        }
        Some(rel) => {
            parts.push(format!("`{rel}` 缺（0/5）"));
            missing.push(format!("src/<edition>/{slug}.jsonl 不存在（需先 src-fetch）"));
        }
        None => {
            parts.push("版次不可解析，无法定位 src 文件（0/5）".into());
            missing.push("版次不可解析，src 路径无从构造".into());
        }
    }

    DimScore {
        name: "edition_traceability",
        score: score.min(weight),
        weight,
        basis: format!(
            "来源：catalog sep_edition ＋ src/manifest 落盘文件；{}",
            parts.join("；")
        ),
        missing,
        computable: true,
    }
}

/// §17 单条评分：七维算分 → `total`（按可算权重归一到 100 分制）＋`tier`＋`unscored`。
fn score_item_with_corpus(
    root: &Path,
    it: &Value,
    sources: &[Value],
    ratio_bands: &Value,
    corpus: &ScoreCorpus,
) -> Value {
    let id = text_of(it, "id").to_string();
    let slug = text_of(it, "slug").to_string();
    let lang = text_of(it, "lang").to_string();

    let align_rows = ScoreCorpus::rows(&corpus.align, &id);
    let lex_rows = ScoreCorpus::rows(&corpus.lex, &id);
    let quality_rows = ScoreCorpus::rows(&corpus.quality, &id);
    let para_rows = ScoreCorpus::rows(&corpus.para, &id);

    let src_rows: Vec<Value> = edition_dir_of(text_of(it, "sep_edition"))
        .map(|d| root.join(format!("{SRC_PREFIX}{d}/{slug}.jsonl").replace('/', std::path::MAIN_SEPARATOR_STR)))
        .map(|p| read_jsonl(&p))
        .unwrap_or_default();

    let archive_rel = text_of(it, "archive_path");
    let archive_text = std::fs::read_to_string(root.join(archive_rel.replace('/', std::path::MAIN_SEPARATOR_STR))).ok();

    let dims = [
        dim_source_reliability(it, sources),
        dim_completeness(
            it,
            align_rows,
            para_rows,
            &src_rows,
            ratio_bands,
            quality_rows,
            archive_text.as_deref(),
        ),
        dim_tbx("terminology", "term", 15.0, 1.5, lex_rows),
        dim_tbx("persons", "person", 10.0, 2.0, lex_rows),
        dim_structure(align_rows, !align_rows.is_empty()),
        dim_scholarly_note(archive_text.as_deref().unwrap_or(""), &lang, archive_text.is_some()),
        dim_edition_traceability(it, root),
    ];

    // §17.1：`total` = Σ(维度得分)，缺数据的维度按 0 计入（原始分，不归一）；
    // `raw_total` 与 `total` 同值，保留旧字段名便于反算对照。
    // §17.4（Q23 裁定 2026-12-25）：非中文按可算权重归一 —— `normalized_total`
    // = total / scored_weight × 100，**`tier` 用 normalized_total 分层**；中文 35 条
    // 可算权重为 100，两值相等，分层结果不变。
    let raw: f64 = dims.iter().map(|d| d.score).sum();
    let scored_weight: f64 = dims.iter().filter(|d| d.computable).map(|d| d.weight).sum();
    let total = (raw * 100.0).round() / 100.0;
    let normalized = if scored_weight > 0.0 {
        ((raw / scored_weight) * 100.0 * 100.0).round() / 100.0
    } else {
        0.0
    };

    let unscored: Vec<Value> = dims
        .iter()
        .flat_map(|d| {
            d.missing.iter().map(move |m| {
                json!({
                    "dim": d.name,
                    "reason": m,
                    "dim_score": (d.score * 100.0).round() / 100.0,
                    "dim_weight": d.weight,
                })
            })
        })
        .collect();

    json!({
        "schema": SCORE_SCHEMA,
        "item_id": id,
        "slug": slug,
        "lang": lang,
        "total": total,
        "scored_weight": (scored_weight * 100.0).round() / 100.0,
        "raw_total": total,
        "normalized_total": normalized,
        "tier": score_tier(normalized),
        "dims": dims.iter().map(DimScore::to_json).collect::<Vec<_>>(),
        "unscored": unscored,
    })
}

/// 单条直调入口（保留旧签名，仅供同文件测试）：按需加载一次语料。
#[cfg(test)]
fn score_item(root: &Path, it: &Value, sources: &[Value], ratio_bands: &Value) -> Value {
    let corpus = ScoreCorpus::load(root);
    score_item_with_corpus(root, it, sources, ratio_bands, &corpus)
}

/// `sep xref score`：逐条算七维分并写 jsonl（§17）。
pub fn score_items(root: &Path, items: &[String], out_rel: &str, dry_run: bool) -> Envelope {
    let ds = audit_dataset(root);
    if !ds.violations.is_empty() {
        let errs: Vec<Diagnostic> = ds
            .violations
            .iter()
            .map(|v| Diagnostic::error("E_XREF", v.clone()))
            .collect();
        return Envelope::new("xref.score", EXIT_DATA_ERROR).with_errors(errs);
    }
    let ratio_bands: Value = std::fs::read_to_string(root.join(RATIO_BANDS_REL))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({"languages": {}}));

    let mut rows: Vec<Value> = Vec::new();
    let mut failed: Vec<Value> = Vec::new();
    let corpus = ScoreCorpus::load(root);
    for item_id in items {
        if !ds.items.iter().any(|v| text_of(v, "id") == item_id) {
            failed.push(json!({"item": item_id, "error": "catalog 无此 id"}));
            continue;
        }
        let it = ds
            .items
            .iter()
            .find(|v| text_of(v, "id") == item_id)
            .expect("已校验存在");
        rows.push(score_item_with_corpus(root, it, &ds.sources, &ratio_bands, &corpus));
    }

    if !dry_run && !rows.is_empty() {
        let path = root.join(out_rel.replace('/', std::path::MAIN_SEPARATOR_STR));
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let body: String = rows
            .iter()
            .map(|r| format!("{}\n", serde_json::to_string(r).unwrap()))
            .collect();
        if let Err(e) = std::fs::write(&path, body) {
            return Envelope::new("xref.score", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_XREF_IO", format!("写 {out_rel} 失败：{e}"))]);
        }
    }

    let tier_counts: BTreeMap<String, usize> = rows.iter().fold(BTreeMap::new(), |mut acc, r| {
        *acc.entry(text_of(r, "tier").to_string()).or_insert(0) += 1;
        acc
    });
    let total_min = rows
        .iter()
        .filter_map(|r| num_of(r, "total"))
        .fold(f64::INFINITY, f64::min);
    let total_max = rows
        .iter()
        .filter_map(|r| num_of(r, "total"))
        .fold(f64::NEG_INFINITY, f64::max);
    let gap_items = rows
        .iter()
        .filter(|r| !r["unscored"].as_array().is_none_or(Vec::is_empty))
        .count();

    let ok = failed.is_empty();
    let data = json!({
        "dry_run": dry_run,
        "out": out_rel,
        "count": rows.len(),
        "tier_counts": tier_counts,
        "total_min": if rows.is_empty() { 0.0 } else { total_min },
        "total_max": if rows.is_empty() { 0.0 } else { total_max },
        "items_with_unscored": gap_items,
        "failed": failed,
    });
    if ok {
        Envelope::new("xref.score", EXIT_OK).with_data(data)
    } else {
        let errs: Vec<Diagnostic> = failed
            .iter()
            .map(|f| Diagnostic::error("E_XREF_SCORE", serde_json::to_string(f).unwrap_or_default()))
            .collect();
        Envelope::new("xref.score", EXIT_VIOLATION)
            .with_errors(errs)
            .with_data(data)
    }
}

/// §17／Q16 台账闭合：`issues/<item_id>.tsv` 的 `status=open` 行须与 `ref-errata.tsv` 一一对应。
///
/// 键为 `(item_id, p_id, type, finding|defect)`——两份表对同一缺陷用不同列名（`finding` 与
/// `defect`），逐字相等是 Q16「缺陷只登记、不改归档」的可复算证据。
fn audit_errata_pairing(root: &Path, violations: &mut Vec<String>) {
    let issues_dir = root.join(ISSUES_PREFIX);
    let Ok(rd) = std::fs::read_dir(&issues_dir) else {
        return;
    };
    let mut open_issues: BTreeSet<(String, String, String, String)> = BTreeSet::new();
    let mut open_files = 0usize;
    let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.extension().and_then(|e| e.to_str()) != Some("tsv") {
            continue;
        }
        let item = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
        open_files += 1;
        let (head, rows) = match read_tsv(&path) {
            Ok(v) => v,
            Err(e) => {
                violations.push(e);
                continue;
            }
        };
        if head != ISSUE_HEAD {
            violations.push(format!(
                "{item}: 表头须为 {}（现 `{}`）",
                ISSUE_HEAD.join("／"),
                head.join("／")
            ));
            continue;
        }
        for (i, row) in rows.iter().enumerate() {
            if row.len() != head.len() {
                violations.push(format!("{item}: 第 {} 行字段数不符", i + 2));
                continue;
            }
            if field(&head, row, "status") == "open" {
                open_issues.insert((
                    item.clone(),
                    field(&head, row, "p_id").to_string(),
                    field(&head, row, "type").to_string(),
                    field(&head, row, "finding").to_string(),
                ));
            }
        }
    }
    let errata = root.join(REF_ERRATA_REL);
    if !errata.is_file() {
        if open_files > 0 {
            violations.push(format!("缺 {REF_ERRATA_REL}（有 {open_files} 份 issues 台账）"));
        }
        return;
    }
    let (head, rows) = match read_tsv(&errata) {
        Ok(v) => v,
        Err(e) => {
            violations.push(e);
            return;
        }
    };
    if head != ERRATA_HEAD {
        violations.push(format!(
            "{REF_ERRATA_REL}: 表头须为 {}（现 `{}`）",
            ERRATA_HEAD.join("／"),
            head.join("／")
        ));
        return;
    }
    let mut open_errata: BTreeSet<(String, String, String, String)> = BTreeSet::new();
    let mut all_errata: BTreeSet<(String, String, String, String)> = BTreeSet::new();
    for (i, row) in rows.iter().enumerate() {
        if row.len() != head.len() {
            violations.push(format!("{REF_ERRATA_REL}: 第 {} 行字段数不符", i + 2));
            continue;
        }
        let key = (
            field(&head, row, "item_id").to_string(),
            field(&head, row, "p_id").to_string(),
            field(&head, row, "type").to_string(),
            field(&head, row, "defect").to_string(),
        );
        all_errata.insert(key.clone());
        if field(&head, row, "status") == "open" {
            open_errata.insert(key);
        }
    }
    // 方向一：issues 的 `open`（本条未修）必须在 ref-errata 有对应行，不论其交接状态——
    // `forwarded` 是交接领先于修复的合法态（如已写入 en-errata 而译本侧仍待改）。
    for k in open_issues.difference(&all_errata) {
        violations.push(format!(
            "issues 台账 open 行未进 ref-errata：{} {} {}（{}）",
            k.0,
            k.1,
            k.2,
            k.3.chars().take(40).collect::<String>()
        ));
    }
    // 方向二：ref-errata 仍标 `open` 的行不得在 issues 台账消失（防静默删项）。
    for k in open_errata.difference(&open_issues) {
        violations.push(format!(
            "ref-errata open 行在 issues 台账无对应：{} {} {}（{}）",
            k.0,
            k.1,
            k.2,
            k.3.chars().take(40).collect::<String>()
        ));
    }
}

fn audit_dataset(root: &Path) -> Dataset {
    let mut violations = Vec::new();
    let sources = match load_sources(root) {
        Ok(s) => s,
        Err(e) => {
            violations.push(e);
            Vec::new()
        }
    };
    let items = match load_items(root) {
        Ok(v) => v,
        Err(e) => {
            violations.push(e);
            Vec::new()
        }
    };

    let mut source_adm: BTreeMap<String, String> = BTreeMap::new();
    let mut source_lang: BTreeMap<String, String> = BTreeMap::new();
    for (i, s) in sources.iter().enumerate() {
        let sid = text_of(s, "id");
        let tag = if sid.is_empty() {
            format!("sources[{i}]")
        } else {
            format!("source:{sid}")
        };
        if sid.is_empty() {
            violations.push(format!("{tag}: 缺 id"));
        } else if source_adm.contains_key(sid) {
            violations.push(format!("{tag}: id 重复"));
        }
        let lang = text_of(s, "lang");
        if !is_lang(lang) {
            violations.push(format!("{tag}: 未知 lang `{lang}`"));
        }
        source_lang.insert(sid.to_string(), lang.to_string());
        let adm = text_of(s, "admission");
        let valid_adm = ["admitted", "pending", "rejected"].contains(&adm);
        if !valid_adm {
            violations.push(format!("{tag}: admission 非法 `{adm}`"));
        }
        for key in ["name", "kind", "url", "host_institution"] {
            if text_of(s, key).trim().is_empty() {
                violations.push(format!("{tag}: 缺 {key}"));
            }
        }
        let perm_status = s
            .get("sep_permission")
            .and_then(|p| p.get("status"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if !["granted", "not_stated"].contains(&perm_status) {
            violations.push(format!(
                "{tag}: sep_permission.status 须为 granted 或 not_stated（现 `{perm_status}`）"
            ));
        }
        if adm == "admitted" {
            if text_of(s, "host_institution").trim().is_empty() {
                violations.push(format!("{tag}: admitted 须有 host_institution"));
            }
            if let Some(ev) = s.get("evidence").and_then(Value::as_array) {
                if ev.is_empty() {
                    violations.push(format!("{tag}: admitted 须有 evidence"));
                }
                for (j, e) in ev.iter().enumerate() {
                    let rel = e.as_str().unwrap_or("");
                    if rel.is_empty() {
                        violations.push(format!("{tag}: evidence[{j}] 不存在 `{rel}`"));
                        continue;
                    }
                    match confined_path(root, rel, "baseline/xref/evidence/") {
                        Ok(path) if path.is_file() => {}
                        Ok(_) => violations.push(format!("{tag}: evidence[{j}] 不存在 `{rel}`")),
                        Err(msg) => violations.push(format!("{tag}: evidence[{j}] 非法路径 `{rel}`（{msg}）")),
                    }
                }
            } else {
                violations.push(format!("{tag}: admitted 须有 evidence 数组"));
            }
        }
        if adm == "rejected" {
            let rc = text_of(s, "reason_code");
            if !REASONS.contains(&rc) {
                violations.push(format!("{tag}: rejected 须有合法 reason_code（现 `{rc}`）"));
            }
        }
        if adm == "pending" {
            let rc = text_of(s, "reason_code");
            if !rc.is_empty() && !REASONS.contains(&rc) {
                violations.push(format!("{tag}: pending reason_code 非法 `{rc}`"));
            }
        }
        let self_blob = format!(
            "{} {} {} {} {}",
            sid,
            text_of(s, "name"),
            text_of(s, "url"),
            text_of(s, "host_institution"),
            text_of(s, "notes")
        );
        if has_self_marker(&self_blob) {
            violations.push(format!("{tag}: 含本项目来源标记（必须排除）"));
        }
        source_adm.insert(sid.to_string(), adm.to_string());
    }

    let mut seen_ids = BTreeSet::new();
    let mut admitted_paths: BTreeMap<String, String> = BTreeMap::new();
    for (i, it) in items.iter().enumerate() {
        let id = text_of(it, "id");
        let tag = if id.is_empty() {
            format!("catalog[{i}]")
        } else {
            format!("item:{id}")
        };
        if id.is_empty() {
            violations.push(format!("{tag}: 缺 id"));
        } else if !seen_ids.insert(id.to_string()) {
            violations.push(format!("{tag}: id 重复"));
        }
        if text_of(it, "schema") != ITEM_SCHEMA {
            violations.push(format!("{tag}: schema 须为 {ITEM_SCHEMA}"));
        }
        let sid = text_of(it, "source_id");
        let adm_src = source_adm.get(sid).cloned().unwrap_or_default();
        if adm_src.is_empty() {
            violations.push(format!("{tag}: source_id `{sid}` 不存在于 sources.json"));
        }
        let lang = text_of(it, "lang");
        if !is_lang(lang) {
            violations.push(format!("{tag}: 未知 lang `{lang}`"));
        } else if let Some(sl) = source_lang.get(sid)
            && sl != lang
        {
            violations.push(format!("{tag}: lang `{lang}` 与来源 `{sl}` 不一致"));
        }
        if text_of(it, "slug").trim().is_empty() {
            violations.push(format!("{tag}: 缺 slug"));
        }
        for key in ["title_translated", "title_en", "url", "fetched_at"] {
            if text_of(it, key).trim().is_empty() {
                violations.push(format!("{tag}: 缺 {key}"));
            }
        }
        let adm = text_of(it, "admission");
        if !["admitted", "pending", "rejected"].contains(&adm) {
            violations.push(format!("{tag}: admission 非法 `{adm}`"));
        }
        if adm != "admitted" && !text_of(it, "archive_path").is_empty() {
            violations.push(format!("{tag}: {adm} 条目不得有 archive_path"));
        }
        if adm == "rejected" && !REASONS.contains(&text_of(it, "reason_code")) {
            violations.push(format!("{tag}: rejected 须有合法 reason_code"));
        }
        // §14 防复发：重抓策略对每一状态都须显式（admitted 亦须可判「能否自动重抓」）。
        let policy = text_of(it, "refetch_policy");
        if !REFETCH_POLICIES.contains(&policy) {
            violations.push(format!(
                "{tag}: refetch_policy 须为 allow／approval_required／deny（现 `{policy}`）"
            ));
        }
        let self_blob = format!(
            "{} {} {} {} {}",
            id,
            text_of(it, "url"),
            text_of(it, "publication"),
            text_of(it, "title_translated"),
            text_of(it, "notes")
        );
        if has_self_marker(&self_blob) {
            violations.push(format!("{tag}: 含本项目来源标记（必须排除）"));
        }
        if adm == "admitted" {
            if adm_src != "admitted" {
                violations.push(format!("{tag}: 条目 admitted 但来源状态为 `{adm_src}`"));
            }
            check_persons(it, &tag, &mut violations);
            if text_of(it, "sep_edition").trim().is_empty() {
                violations.push(format!("{tag}: admitted 须有 sep_edition（无则 edition_unknown）"));
            }
            for key in ["raw_sha256", "norm_sha256"] {
                if !is_sha256(text_of(it, key)) {
                    violations.push(format!("{tag}: {key} 须为 64 位十六进制"));
                }
            }
            if text_of(it, "rights_note").trim().is_empty() {
                violations.push(format!("{tag}: admitted 须有 rights_note"));
            }
            if !["A", "B", "C"].contains(&text_of(it, "tier")) {
                violations.push(format!("{tag}: tier 须为 A/B/C"));
            }
            let rel = text_of(it, "archive_path");
            if !rel.starts_with(TEXT_PREFIX) {
                violations.push(format!("{tag}: archive_path 须在 {TEXT_PREFIX} 下（现 `{rel}`）"));
            } else {
                match confined_path(root, rel, TEXT_PREFIX) {
                    Err(msg) => violations.push(format!("{tag}: archive_path 非法路径 `{rel}`（{msg}）")),
                    Ok(abs) => {
                        if let Some(prev) = admitted_paths.insert(rel.to_string(), id.to_string()) {
                            violations.push(format!("{tag}: archive_path 与 {prev} 重复 `{rel}`"));
                        } else if !abs.is_file() {
                            violations.push(format!("{tag}: 正文文件不存在 `{rel}`"));
                        } else {
                            match std::fs::read_to_string(&abs) {
                                Ok(text) => {
                                    let sha = norm_hash(&text);
                                    if sha != text_of(it, "norm_sha256") {
                                        violations.push(format!(
                                            "{tag}: norm_sha256 不符（catalog {} / file {}）",
                                            text_of(it, "norm_sha256"),
                                            sha
                                        ));
                                    }
                                    let first = text.lines().next().unwrap_or("");
                                    let ok = first.starts_with("<!-- sep-xref: ")
                                        && first.ends_with(" -->")
                                        && serde_json::from_str::<Value>(
                                            first.trim_start_matches("<!-- sep-xref: ").trim_end_matches(" -->"),
                                        )
                                        .map(|m| text_of(&m, "schema") == TEXT_SCHEMA && text_of(&m, "id") == id)
                                        .unwrap_or(false);
                                    if !ok {
                                        violations.push(format!("{tag}: 正文首行元数据头缺失、非法或 id 不符"));
                                    }
                                }
                                Err(e) => violations.push(format!("{tag}: 读正文失败：{e}")),
                            }
                        }
                    }
                }
            }
        }
    }

    // 正文文件反向闭合：不得有孤立文件。
    let mut files = Vec::new();
    walk_files(&root.join(TEXT_PREFIX), &mut files);
    files.sort();
    for f in files {
        if !admitted_paths.contains_key(&f) {
            violations.push(format!("孤立正文文件（catalog 无对应 admitted 条目）：{f}"));
        }
    }

    // §12.4：同 slug ＋ 同译者集合不得有两条 admitted（同译者同一译文的重复收录）。
    let mut dup_key: BTreeMap<(String, Vec<String>), String> = BTreeMap::new();
    for it in &items {
        if text_of(it, "admission") != "admitted" {
            continue;
        }
        let mut names: Vec<String> = it
            .get("translator")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|p| text_of(p, "name").trim().to_string())
            .collect();
        names.sort();
        let key = (text_of(it, "slug").to_string(), names);
        if let Some(prev) = dup_key.insert(key.clone(), text_of(it, "id").to_string()) {
            violations.push(format!(
                "duplicate：同 slug＋同译者集合出现两条 admitted（{} 与 {}）",
                prev,
                text_of(it, "id")
            ));
            let _ = key;
        }
    }

    audit_src_manifest(root, &mut violations);
    audit_errata_pairing(root, &mut violations);

    Dataset {
        sources,
        items,
        violations,
    }
}

pub fn run(root: &Path) -> Envelope {
    let ds = audit_dataset(root);
    let mut counts = BTreeMap::new();
    for adm in ["admitted", "pending", "rejected"] {
        let sc = ds.sources.iter().filter(|s| text_of(s, "admission") == adm).count();
        let ic = ds.items.iter().filter(|s| text_of(s, "admission") == adm).count();
        counts.insert(format!("{adm}_sources"), sc);
        counts.insert(format!("{adm}_items"), ic);
    }
    let data = json!({
        "sources": ds.sources.len(),
        "items": ds.items.len(),
        "counts": counts,
        "violations": ds.violations,
        "violations_count": ds.violations.len(),
    });
    if ds.violations.is_empty() {
        Envelope::new("check.xref", EXIT_OK).with_data(data)
    } else {
        let errs: Vec<Diagnostic> = ds
            .violations
            .iter()
            .map(|v| Diagnostic::error("E_XREF", v.clone()))
            .collect();
        Envelope::new("check.xref", EXIT_VIOLATION)
            .with_errors(errs)
            .with_data(data)
    }
}

fn load_or_error(root: &Path, command: &str) -> Result<Dataset, Box<Envelope>> {
    let ds = audit_dataset(root);
    if !ds.violations.is_empty() {
        let errs: Vec<Diagnostic> = ds
            .violations
            .iter()
            .map(|v| Diagnostic::error("E_XREF", v.clone()))
            .collect();
        return Err(Box::new(Envelope::new(command, EXIT_DATA_ERROR).with_errors(errs)));
    }
    Ok(ds)
}

fn item_summary(it: &Value) -> Value {
    let translators: Vec<Value> = it
        .get("translator")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|p| {
            json!({
                "name": text_of(p, "name"),
                "affiliation": text_of(p, "affiliation"),
            })
        })
        .collect();
    json!({
        "id": text_of(it, "id"),
        "slug": text_of(it, "slug"),
        "lang": text_of(it, "lang"),
        "source_id": text_of(it, "source_id"),
        "title_translated": text_of(it, "title_translated"),
        "title_en": text_of(it, "title_en"),
        "translator": translators,
        "sep_edition": text_of(it, "sep_edition"),
        "tier": text_of(it, "tier"),
        "archive_path": text_of(it, "archive_path"),
        "admission": text_of(it, "admission"),
    })
}

pub fn dispatch(command: &crate::Command, root: &Path) -> Envelope {
    let crate::Command::Xref { command } = command else {
        return Envelope::new("internal", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_DOMAIN",
            format!("xref 域收到非本域命令：{command:?}"),
        )]);
    };
    match command {
        XrefCommand::Audit => run(root),
        XrefCommand::SrcFetch { slug, edition, dry_run } => src_fetch(root, slug, edition, *dry_run),
        XrefCommand::Align {
            item,
            dry_run,
            quality_only,
        } => {
            if *quality_only {
                quality_recompute(root, item, *dry_run)
            } else {
                align_items(root, item, *dry_run)
            }
        }
        XrefCommand::Score { item, out, dry_run } => score_items(root, item, out, *dry_run),
        XrefCommand::List { slug, lang, status } => {
            let ds = match load_or_error(root, "xref.list") {
                Ok(v) => v,
                Err(e) => return *e,
            };
            let rows: Vec<Value> = ds
                .items
                .iter()
                .filter(|it| {
                    slug.as_deref().is_none_or(|s| text_of(it, "slug") == s)
                        && lang.as_deref().is_none_or(|l| text_of(it, "lang") == l)
                        && status.as_deref().is_none_or(|st| text_of(it, "admission") == st)
                })
                .map(item_summary)
                .collect();
            Envelope::new("xref.list", EXIT_OK).with_data(json!({"count": rows.len(), "items": rows}))
        }
        XrefCommand::Lookup { slug } => {
            let ds = match load_or_error(root, "xref.lookup") {
                Ok(v) => v,
                Err(e) => return *e,
            };
            let rows: Vec<Value> = ds
                .items
                .iter()
                .filter(|it| text_of(it, "slug") == slug && text_of(it, "admission") == "admitted")
                .map(item_summary)
                .collect();
            Envelope::new("xref.lookup", EXIT_OK).with_data(json!({
                "slug": slug,
                "count": rows.len(),
                "matches": rows,
            }))
        }
        XrefCommand::Show {
            slug,
            lang,
            source,
            path_only,
        } => {
            let ds = match load_or_error(root, "xref.show") {
                Ok(v) => v,
                Err(e) => return *e,
            };
            let hits: Vec<&Value> = ds
                .items
                .iter()
                .filter(|it| {
                    text_of(it, "slug") == slug
                        && text_of(it, "admission") == "admitted"
                        && lang.as_deref().is_none_or(|l| text_of(it, "lang") == l)
                        && source.as_deref().is_none_or(|s| text_of(it, "source_id") == s)
                })
                .collect();
            match hits.as_slice() {
                [] => Envelope::new("xref.show", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                    "E_XREF_NOT_FOUND",
                    format!("无匹配的 admitted 译本：slug={slug} lang={lang:?} source={source:?}"),
                )]),
                [one] => {
                    let rel = text_of(one, "archive_path");
                    if *path_only {
                        return Envelope::new("xref.show", EXIT_OK).with_data(json!({
                            "id": text_of(one, "id"),
                            "archive_path": rel,
                        }));
                    }
                    match std::fs::read_to_string(join_rel(root, rel)) {
                        Ok(text) => Envelope::new("xref.show", EXIT_OK).with_data(json!({
                            "id": text_of(one, "id"),
                            "slug": slug,
                            "lang": text_of(one, "lang"),
                            "source_id": text_of(one, "source_id"),
                            "sep_edition": text_of(one, "sep_edition"),
                            "archive_path": rel,
                            "text": text,
                        })),
                        Err(e) => Envelope::new("xref.show", EXIT_DATA_ERROR)
                            .with_errors(vec![Diagnostic::error("E_XREF_IO", format!("读 {rel} 失败：{e}"))]),
                    }
                }
                _ => {
                    let ids: Vec<String> = hits.iter().map(|it| text_of(it, "id").to_string()).collect();
                    Envelope::new("xref.show", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                        "E_XREF_AMBIGUOUS",
                        format!("多个匹配，请用 --lang／--source 限定：{}", ids.join("、")),
                    )])
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static N: AtomicUsize = AtomicUsize::new(0);

    fn temp_root(tag: &str) -> PathBuf {
        let n = N.fetch_add(1, Ordering::SeqCst);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sep-xref-{}-{tag}-{n}-{nanos}", std::process::id()));
        std::fs::create_dir_all(dir.join("translations/pt")).unwrap();
        std::fs::create_dir_all(dir.join("baseline/xref/evidence/pt-demo")).unwrap();
        std::fs::write(dir.join("baseline/xref/evidence/pt-demo/credit.md"), "evidence\n").unwrap();
        let text_rel = "translations/pt/consciousness--pt-demo.md";
        let body = "<!-- sep-xref: {\"schema\":\"sep-cn-xref-text/1\",\"id\":\"pt-demo__consciousness\"} -->\n\n# Consciência\n";
        std::fs::write(dir.join(text_rel), body).unwrap();
        let norm = norm_hash(body);
        let sources = json!({
            "schema": SOURCE_SCHEMA,
            "sources": [{
                "id": "pt-demo",
                "lang": "pt",
                "name": "demo",
                "kind": "article",
                "url": "https://example.org/demo",
                "host_institution": "Demo University",
                "sep_permission": {"status": "not_stated"},
                "admission": "admitted",
                "evidence": ["baseline/xref/evidence/pt-demo/credit.md"]
            }]
        });
        std::fs::write(dir.join(SOURCES_REL), serde_json::to_string(&sources).unwrap()).unwrap();
        let item = json!({
            "schema": ITEM_SCHEMA,
            "id": "pt-demo__consciousness",
            "source_id": "pt-demo",
            "lang": "pt",
            "slug": "consciousness",
            "title_translated": "Consciência",
            "title_en": "Consciousness",
            "translator": [{"name": "Ana Silva", "affiliation": "Demo University"}],
            "sep_edition": "unknown",
            "url": "https://example.org/demo",
            "fetched_at": "2026-12-22",
            "raw_sha256": "0".repeat(64),
            "norm_sha256": norm,
            "archive_path": text_rel,
            "admission": "admitted",
            "reason_code": "",
            "tier": "C",
            "rights_note": "demo",
            "refetch_policy": "approval_required"
        });
        std::fs::write(
            dir.join(CATALOG_REL),
            format!("{}\n", serde_json::to_string(&item).unwrap()),
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("baseline/xref/src/Winter_2019")).unwrap();
        std::fs::write(
            dir.join("baseline/xref/src/Winter_2019/consciousness.jsonl"),
            "{\"schema\":\"sep-cn-xref-src/1\"}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join(SRC_MANIFEST_REL),
            format!(
                "{}\n",
                serde_json::to_string(&json!({
                    "id": "pt-demo__consciousness",
                    "slug": "consciousness",
                    "edition": "Winter 2019",
                    "status": "OK",
                    "path": "baseline/xref/src/Winter_2019/consciousness.jsonl"
                }))
                .unwrap()
            ),
        )
        .unwrap();
        dir
    }

    #[test]
    fn audit_ok_for_minimal_dataset() {
        let root = temp_root("ok");
        let env = run(&root);
        assert!(env.is_ok(), "violations: {:?}", env.data["violations"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn audit_flags_missing_affiliation() {
        let root = temp_root("noaff");
        let p = root.join(CATALOG_REL);
        let s = std::fs::read_to_string(&p).unwrap().replace("Demo University", "");
        std::fs::write(&p, s).unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn cli_parses_xref_commands() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["sep", "xref", "lookup", "consciousness"]).unwrap();
        assert!(matches!(cli.command, crate::Command::Xref { .. }));
    }

    #[test]
    fn edition_normalization() {
        assert_eq!(norm_edition("Fall_2017").as_deref(), Some("Fall 2017"));
        assert_eq!(norm_edition("spring 2023").as_deref(), Some("Spring 2023"));
        assert_eq!(norm_edition("WINTER-2011").as_deref(), Some("Winter 2011"));
        assert_eq!(norm_edition("Fall 2017 ").as_deref(), Some("Fall 2017"));
        // 非法：缺年份、年份非四位、多余词、未知季名
        assert_eq!(norm_edition("Fall"), None);
        assert_eq!(norm_edition("Fall 17"), None);
        assert_eq!(norm_edition("Fall 2017 extra"), None);
        assert_eq!(norm_edition("Autumn 2017"), None);
    }

    #[test]
    fn edition_dir_and_archive_url() {
        assert_eq!(edition_dir("Fall 2017"), "Fall_2017");
        // SEP 归档 URL 目录名是小写无下划线（大写＋下划线恒 404，2026-12-24 实测）。
        // 四季缩写：fall／spr／sum／win（全称 `spring2023` 恒 404，2026-12-24 实测）。
        assert_eq!(edition_url_segment("Fall 2017"), "fall2017");
        assert_eq!(edition_url_segment("Spring 2023"), "spr2023");
        assert_eq!(edition_url_segment("Summer 2024"), "sum2024");
        assert_eq!(edition_url_segment("Winter 2010"), "win2010");
        assert_eq!(
            archive_url("metaphysics", "Fall 2017"),
            "https://plato.stanford.edu/archives/fall2017/entries/metaphysics/"
        );
    }

    #[test]
    fn blocks_to_paras_assigns_roles_and_ids() {
        let entry = json!({
            "blocks": [
                {"type": "h2", "section": "1", "text": "1. First Section"},
                {"type": "p", "text": "alpha"},
                {"type": "p", "text": "beta"},
                {"type": "h2", "text": "Bibliography"},
                {"type": "li", "text": "cite-a"},
                {"type": "h2", "text": "Related Entries"},
                {"type": "p", "text": "rel-a"}
            ]
        });
        let (paras, chars) = blocks_to_paras("demo", "Fall 2017", &entry);
        assert_eq!(paras.len(), 4, "标题不单独成段，空块丢弃：{:?}", paras);
        assert_eq!(text_of(&paras[0], "p_id"), "Fall 2017/demo#body.p001");
        assert_eq!(text_of(&paras[0], "role"), "body");
        assert_eq!(text_of(&paras[0], "heading"), "1. First Section");
        // 文献节自首条文献起算（`Bibliography` 标题不单独成段）
        assert_eq!(text_of(&paras[2], "p_id"), "Fall 2017/demo#bib.p001");
        assert_eq!(text_of(&paras[2], "text"), "cite-a");
        assert_eq!(text_of(&paras[3], "p_id"), "Fall 2017/demo#related.p001");
        assert_eq!(text_of(&paras[3], "text"), "rel-a");
        assert_eq!(paras[0]["order"], json!(1));
        assert_eq!(paras[3]["order"], json!(4));
        assert_eq!(chars, "alpha".len() + "beta".len() + "cite-a".len() + "rel-a".len());
    }

    #[test]
    fn audit_flags_duplicate_admitted() {
        let root = temp_root("dup");
        let p = root.join(CATALOG_REL);
        let line = std::fs::read_to_string(&p).unwrap();
        let mut second: Value = serde_json::from_str(line.trim()).unwrap();
        second["id"] = json!("pt-demo__consciousness-2");
        second["url"] = json!("https://example.org/demo2");
        // 同一成年人 slug＋同译者集合的第二条 admitted 须判重。
        second["slug"] = json!("consciousness");
        let text_rel = "translations/pt/consciousness--pt-demo-2.md";
        let body = "<!-- sep-xref: {\"schema\":\"sep-cn-xref-text/1\",\"id\":\"pt-demo__consciousness-2\"} -->\n\n# Consciência\n";
        std::fs::write(root.join(text_rel), body).unwrap();
        second["archive_path"] = json!(text_rel);
        second["norm_sha256"] = json!(norm_hash(body));
        let all = format!("{}{}\n", line, serde_json::to_string(&second).unwrap());
        std::fs::write(&p, all).unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "重复 admitted 未被拦下");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn audit_flags_missing_refetch_policy() {
        let root = temp_root("policy");
        let p = root.join(CATALOG_REL);
        let s = std::fs::read_to_string(&p)
            .unwrap()
            .replace(",\"refetch_policy\":\"approval_required\"", "");
        std::fs::write(&p, s).unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "admitted 缺 refetch_policy 未被拦下");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn audit_flags_src_manifest_orphan() {
        let root = temp_root("src");
        std::fs::create_dir_all(root.join("baseline/xref/src/Winter_2019")).unwrap();
        std::fs::write(
            root.join("baseline/xref/src/Winter_2019/concepts.jsonl"),
            "{\"schema\":\"sep-cn-xref-src/1\"}\n",
        )
        .unwrap();
        std::fs::write(
            root.join(SRC_MANIFEST_REL),
            format!(
                "{}\n",
                serde_json::to_string(&json!({
                    "id": "pt-demo__consciousness",
                    "slug": "consciousness",
                    "edition": "Winter 2019",
                    "status": "OK",
                    "path": "baseline/xref/src/Winter_2019/consciousness.jsonl"
                }))
                .unwrap()
            ),
        )
        .unwrap();
        let env = run(&root);
        assert_eq!(
            env.exit_code, EXIT_VIOLATION,
            "manifest 指向缺失文件、盘上孤立文件未被拦下"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn audit_flags_issues_errata_mismatch() {
        let root = temp_root("errata");
        std::fs::create_dir_all(root.join("baseline/xref/eval/issues")).unwrap();
        std::fs::write(
            root.join("baseline/xref/eval/issues/pt-demo__consciousness.tsv"),
            "p_id\ttype\tfinding\tevidence\tsuggestion\tstatus\n\
             consciousness#pt.p001\ttypo\t误字\t-\t-\topen\n",
        )
        .unwrap();
        std::fs::write(root.join(REF_ERRATA_REL), format!("{}\n", ERRATA_HEAD.join("\t"))).unwrap();
        let env = run(&root);
        assert_eq!(
            env.exit_code, EXIT_VIOLATION,
            "issues open 行无 ref-errata 对应未被拦下"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    // — §17 七维评分：分层、可复算、缺数据显式化 —

    /// 2026-12-25 复核实证：葡语译注通行缩写 `N.T.` 须计入译注标记（4 分）。
    #[test]
    fn scholarly_note_recognizes_pt_nt_marker() {
        let d = dim_scholarly_note("... 12 N.T.: Confira Bennett (1980) ...", "pt", true);
        assert!(d.score >= 4.0, "N.T. 译注标记应计 4 分，实际 {}", d.score);
    }

    /// 2026-12-25 复核实证：非中文无 quality 行时，文献节是否已译改由文本直检
    /// （`Referências`／`Bibliografia`／`References`）判定，不再整项不可算。
    #[test]
    fn completeness_nonzh_refs_text_fallback() {
        let it = json!({"lang": "pt"});
        let para = vec![json!({"chars": 100, "head": "1. Intro"})];
        let src = vec![json!({"role": "body", "heading": "1. Intro"})];
        let bands =
            json!({"languages": {"pt": {"status": "calibrated", "full_band": [0.9, 1.4], "zero_band": [0.7, 1.8]}}});
        let empty: Vec<Value> = vec![];
        let d = dim_completeness(&it, &[], &para, &src, &bands, &empty, Some("... Referências ..."));
        assert!(
            d.basis.contains("文献节已译（文本检出"),
            "文本含 Referências 应得文献节 3 分：{}",
            d.basis
        );
        let d2 = dim_completeness(&it, &[], &para, &src, &bands, &empty, Some("sem secao"));
        assert!(
            d2.missing.iter().any(|m| m.contains("文本未检出文献节标题")),
            "文本无文献节应记 gap：{:?}",
            d2.missing
        );
    }

    /// 分层边界：每档下界命中该档，差 0.01 落入下一档（§17.1「含下界」口径）。
    #[test]
    fn score_tier_boundaries() {
        assert_eq!(score_tier(100.0), "ex");
        assert_eq!(score_tier(95.0), "ex");
        assert_eq!(score_tier(94.99), "sss");
        assert_eq!(score_tier(90.0), "sss");
        assert_eq!(score_tier(89.99), "ss");
        assert_eq!(score_tier(85.0), "ss");
        assert_eq!(score_tier(80.0), "s");
        assert_eq!(score_tier(75.0), "a");
        assert_eq!(score_tier(70.0), "b");
        assert_eq!(score_tier(60.0), "c");
        assert_eq!(score_tier(50.0), "d");
        assert_eq!(score_tier(40.0), "e");
        assert_eq!(score_tier(0.0), "f");
    }

    /// 中文全维齐备构造：语言一致性维度按 §17.1 逐项得满。
    #[test]
    fn score_full_marks_for_complete_chinese_item() {
        let root = temp_root("score-full");
        let id = "zh-demo__gauge";
        let slug = "gauge";
        let text_rel = "translations/zh/gauge--zh-demo.md";
        std::fs::create_dir_all(root.join("translations/zh")).unwrap();
        // 评分读 align／quality 两张表，夹具须自建其父目录（temp_root 只建 texts/pt）。
        std::fs::create_dir_all(root.join("baseline/xref/align")).unwrap();
        std::fs::create_dir_all(root.join("baseline/xref/eval")).unwrap();
        std::fs::create_dir_all(root.join("baseline/xref/src/Fall_2024")).unwrap();
        // 正文：带译注、3 处术语括注、无 AI 标注。
        let body = "<!-- sep-xref -->\n\n1. 导言\n\n感受质（qualia）是经验的主观性质。译者注：此处从原文直译。\n\n\
                    2. 立场\n\n现象概念（phenomenal concept）与主观特性（subjective character）皆属此列。\n";
        std::fs::write(root.join(text_rel), body).unwrap();

        // 中文节标题：1／2 与 src 对得上。
        let align_rows = [
            json!({"schema":"sep-cn-xref-align/1","item_id":id,"slug":slug,"p_id":format!("{slug}#s00.p01"),
                   "zh_heading":"1. 导言","en_heading":"1. Introduction","len_ratio":0.32,
                   "mapping":"one-to-one","confidence":"high"}),
            json!({"schema":"sep-cn-xref-align/1","item_id":id,"slug":slug,"p_id":format!("{slug}#s01.p01"),
                   "zh_heading":"2. 立场","en_heading":"2. Positions","len_ratio":0.30,
                   "mapping":"anchor","confidence":"high"}),
        ];
        std::fs::write(
            root.join(ALIGN_REL),
            align_rows
                .iter()
                .map(|r| format!("{}\n", serde_json::to_string(r).unwrap()))
                .collect::<String>(),
        )
        .unwrap();
        // 质量表：非空且无 references-not-translated（否则文献节子项失分）。
        std::fs::write(
            root.join(QUALITY_REL),
            format!(
                "{}\n",
                serde_json::to_string(&json!({
                    "schema":"sep-cn-xref-quality/1","item_id":id,"p_id":"gauge#doc","type":"ok","status":"closed"
                }))
                .unwrap()
            ),
        )
        .unwrap();

        let sources = json!({"schema": SOURCE_SCHEMA, "sources": [{
            "id": "zh-demo", "lang": "zh", "name": "demo", "kind": "book_series",
            "url": "https://example.org/demo", "host_institution": "Demo University",
            "sep_permission": {"status": "granted"}, "license_note": "CC BY 4.0",
            "admission": "admitted", "evidence": []
        }]});
        std::fs::write(root.join(SOURCES_REL), serde_json::to_string(&sources).unwrap()).unwrap();

        let item = json!({
            "schema": ITEM_SCHEMA, "id": id, "source_id": "zh-demo", "lang": "zh",
            "slug": slug, "title_translated": "尺度", "title_en": "Gauge",
            "translator": [{"name": "张三", "affiliation": "示例大学"}],
            "sep_edition": "Fall 2024", "url": "https://example.org/demo",
            "fetched_at": "2026-12-22", "raw_sha256": "0".repeat(64), "norm_sha256": "0".repeat(64),
            "archive_path": text_rel, "admission": "admitted", "reason_code": "", "tier": "A",
            "rights_note": "按用户裁定全文公开", "refetch_policy": "approval_required"
        });
        std::fs::write(
            root.join(CATALOG_REL),
            format!("{}\n", serde_json::to_string(&item).unwrap()),
        )
        .unwrap();

        // src：两个 body 节，节号 1／2，与中文 zh_heading 配对。
        std::fs::create_dir_all(root.join("baseline/xref/src/Fall_2024")).unwrap();
        let src_rows = [
            json!({"schema":"sep-cn-xref-src/1","slug":slug,"role":"body","order":1,
                   "heading":"1. Introduction","text":"alpha ".repeat(20)}),
            json!({"schema":"sep-cn-xref-src/1","slug":slug,"role":"body","order":2,
                   "heading":"2. Positions","text":"beta ".repeat(20)}),
        ];
        std::fs::write(
            root.join(format!("{SRC_PREFIX}Fall_2024/{slug}.jsonl")),
            src_rows
                .iter()
                .map(|r| format!("{}\n", serde_json::to_string(r).unwrap()))
                .collect::<String>(),
        )
        .unwrap();
        std::fs::write(
            root.join(SRC_MANIFEST_REL),
            format!(
                "{}\n",
                serde_json::to_string(&json!({
                    "id": id, "slug": slug, "edition": "Fall 2024", "status": "OK",
                    "path": format!("{SRC_PREFIX}Fall_2024/{slug}.jsonl")
                }))
                .unwrap()
            ),
        )
        .unwrap();
        std::fs::write(
            root.join(SRC_MANIFEST_REL).parent().unwrap().join("Fall_2024/.keep"),
            "",
        )
        .ok();
        // 其余 src 目录文件不需要；manifest 的孤立文件检查按 manifest 内容走。

        // 直接调单条算分器，不经 `score_items`（后者先跑全量门禁，而本夹具
        // 是为「七维公式可复算」构造的最小集，不满足 admitted 全部字段约束，
        // 如 evidence 文件、norm_sha256 实算值等）。
        let _env = score_items(&root, &[id.to_string()], "out.jsonl", true);
        let env2 = run(&root);
        let _ = env2;

        // 直接复算单条，校验七维与总分（满分 100）。
        let sources = load_sources(&root).unwrap();
        let bands = json!({"languages": {}});
        let row = score_item(&root, &item, &sources, &bands);
        let total = row["total"].as_f64().unwrap();
        let dims = row["dims"].as_array().unwrap();
        let basis_all = dims.iter().all(|d| d["basis"].as_str().is_some_and(|s| !s.is_empty()));
        assert!(basis_all, "每维度都要有非空 basis");
        // 来源可靠性 25：实名+单位 10、学术载体 8、许可 4、URL 3。
        assert_eq!(
            dims[0]["score"].as_f64().unwrap(),
            25.0,
            "来源可靠性应满分：{}",
            dims[0]["basis"]
        );
        // 术语／人名：无 lex 行 → 整维不可算，0 分。
        assert_eq!(dims[2]["score"].as_f64().unwrap(), 0.0);
        assert_eq!(dims[3]["score"].as_f64().unwrap(), 0.0);
        // 结构：high 100%×6 + anchor 50%×4 = 8。
        assert_eq!(dims[4]["score"].as_f64().unwrap(), 8.0, "结构={}", dims[4]["basis"]);
        // 译注 4 + 术语对照 3 + 无 AI 3 = 10。
        assert_eq!(dims[5]["score"].as_f64().unwrap(), 10.0, "译注={}", dims[5]["basis"]);
        // 底本 5 + src 在盘 5 = 10。
        assert_eq!(dims[6]["score"].as_f64().unwrap(), 10.0, "底本={}", dims[6]["basis"]);
        // 完整性：字符比带内 12 + 节覆盖 2/2=5 + 文献节 3 = 20。
        assert_eq!(dims[1]["score"].as_f64().unwrap(), 20.0, "完整性={}", dims[1]["basis"]);
        // 合计 25+20+0+0+8+10+10 = 73（原始分）；该夹具术语／人名两维无源（可算权重 75），
        // 依 §17.4 按可算权重归一：73/75×100 = 97.33 → tier ex。
        assert_eq!(total, 73.0, "total={total} dims={dims:?}");
        let normalized = row["normalized_total"].as_f64().unwrap();
        assert_eq!(normalized, 97.33, "normalized={normalized}");
        assert_eq!(row["scored_weight"].as_f64().unwrap(), 75.0);
        // §17.4：`tier` 按 normalized_total 分层（73 原始分归一后进 ex 段）。
        assert_eq!(row["tier"].as_str().unwrap(), "ex");
        let unscored = row["unscored"].as_array().unwrap();
        assert!(
            unscored.iter().any(|u| u["dim"] == "terminology"),
            "术语缺源须入 unscored"
        );
        assert!(unscored.iter().any(|u| u["dim"] == "persons"), "人名缺源须入 unscored");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// 缺数据：align／lex／quality／src 全无 → 各维记 0 并入 unscored，绝不静默跳过。
    #[test]
    fn score_reports_missing_sources_instead_of_silently_scoring_zero() {
        let root = temp_root("score-gap");
        let id = "pt-demo__consciousness";
        let item = json!({
            "schema": ITEM_SCHEMA, "id": id, "source_id": "pt-demo", "lang": "pt",
            "slug": "consciousness", "title_translated": "Consciência", "title_en": "Consciousness",
            "translator": [{"name": "Ana Silva", "affiliation": "Demo University"}],
            "sep_edition": "edition_unknown", "url": "https://example.org/demo",
            "fetched_at": "2026-12-22", "raw_sha256": "0".repeat(64), "norm_sha256": "0".repeat(64),
            "archive_path": "translations/pt/consciousness--pt-demo.md",
            "admission": "admitted", "reason_code": "", "tier": "C",
            "rights_note": "demo", "refetch_policy": "approval_required"
        });
        std::fs::write(
            root.join(CATALOG_REL),
            format!("{}\n", serde_json::to_string(&item).unwrap()),
        )
        .unwrap();
        let sources = load_sources(&root).unwrap();
        // ratio-bands 故意不含 pt → 字符比子项应入 unscored。
        let row = score_item(&root, &item, &sources, &json!({"languages": {}}));
        let unscored = row["unscored"].as_array().unwrap();
        let dims_named: Vec<&str> = unscored.iter().filter_map(|u| u["dim"].as_str()).collect();
        for want in [
            "completeness", // 无 align／para／src／quality／档
            "terminology",
            "persons",
            "structure",
            "edition_traceability",
        ] {
            assert!(
                dims_named.contains(&want),
                "缺源维度 `{want}` 须进 unscored，实际：{dims_named:?}"
            );
        }
        // 每条 unscored 都要写明缺什么，不能是空串。
        for u in unscored {
            let reason = u["reason"].as_str().unwrap_or("");
            assert!(!reason.trim().is_empty(), "unscored 条目缺 reason：{u}");
        }
        // 只余来源可靠性：实名＋单位 10、SEP 许可 granted 8（与「学术载体 kind」同一子项、
        // 取一次不叠加）、条目 rights_note 明确 4、URL https 3 —— 合计 20。
        let total = row["total"].as_f64().unwrap();
        assert_eq!(total, 20.0, "total={total}");
        assert_eq!(row["tier"].as_str().unwrap(), "f");
        // 可算权重只含来源可靠性与译注（正文可读）。
        assert!(row["scored_weight"].as_f64().unwrap() < 100.0, "缺源须反映在可算权重上");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn norm_text_core_rules() {
        // 空行折叠 + 行尾空白剔除 + 文末单换行
        assert_eq!(norm_text("# T\n\n\n\nx  \n"), "# T\n\nx\n");
        // 无序列表符统一（保留缩进；--- 横线不动；同行嵌套逐层处理）
        assert_eq!(norm_text("- 甲\n  + 乙\n"), "* 甲\n  * 乙\n");
        assert_eq!(norm_text("- - -, 2007\n"), "* * -, 2007\n");
        assert_eq!(norm_text("---\n"), "---\n");
        // ATX 标题去闭尾 # 并前后补空行
        assert_eq!(norm_text("#\tT\n## H ##\nbody\n"), "# T\n\n## H\n\nbody\n");
        // 强调 _ → *（词内下划线不动）
        assert_eq!(norm_text("_x_ and __y__ snake_case\n"), "*x* and **y** snake_case\n");
        // autolink 去角括号（scheme／www.／email；其余 <…> 不动）
        assert_eq!(
            norm_text("see <https://example.org/a>\n"),
            "see https://example.org/a\n"
        );
        assert_eq!(norm_text("<www.example.org/x>\n"), "www.example.org/x\n");
        assert_eq!(norm_text("<a@b.c>\n"), "a@b.c\n");
        assert_eq!(norm_text("<que>\n"), "<que>\n");
        // 表格管道空白与分隔行归一
        assert_eq!(
            norm_text("| a | b |\n|:--|--:|\n| 1 | 2 |\n"),
            "|a|b|\n|:-|-:|\n|1|2|\n"
        );
        // 幂等
        for t in ["# T\n\n- a\n", "_x_\n", "| a |\n|---|\n"] {
            let n = norm_text(t);
            assert_eq!(norm_text(&n), n, "norm_text 不幂等: {t:?}");
        }
    }

    #[test]
    fn norm_hash_invariant_under_lint_fix() {
        let a = "<!-- sep-xref: {\"schema\":\"sep-cn-xref-text/1\",\"id\":\"x\"} -->\n\n# T\n\n- a\n- b\n\nsee https://example.org/\n";
        // b＝a 经 lint 合法化（列表符 *、autolink 包 <>、空行多一、行尾空白）
        let b = "<!-- sep-xref: {\"schema\":\"sep-cn-xref-text/1\",\"id\":\"x\"} -->\n\n# T\n\n\n* a\n* b\n\n\nsee <https://example.org/>  \n";
        assert_eq!(norm_hash(a), norm_hash(b), "lint 合法化不应改变 norm_hash");
        // 文字改动必须变哈希
        let c = a.replace("- b", "- c");
        assert_ne!(norm_hash(a), norm_hash(&c));
    }

    // — K3 第二批：路径越界／哈希幂等／quality 写回／dim_tbx 按 kind —

    #[test]
    fn k3_src_fetch_rejects_invalid_slug_before_fetch() {
        let root = temp_root("srcslug");
        for bad in ["../x", "a/b", "a\\b", "-lead", "", "a.b", "/tmp/x"] {
            let env = src_fetch(&root, &[bad.to_string()], "Fall 2017", true);
            assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "slug {bad:?}");
            assert_eq!(env.errors[0].code, "E_XREF_SLUG", "slug {bad:?}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn k3_audit_flags_tampered_src_hash() {
        let root = temp_root("srctamper");
        let file_rel = "baseline/xref/src/Winter_2019/consciousness.jsonl";
        let content = std::fs::read(root.join(file_rel)).unwrap();
        let hash = crate::hex_lower(Sha256::digest(&content));
        let line = serde_json::to_string(&json!({
            "id": "pt-demo__consciousness",
            "slug": "consciousness",
            "edition": "Winter 2019",
            "status": "OK",
            "path": file_rel,
            "norm_sha256": hash,
        }))
        .unwrap();
        std::fs::write(root.join(SRC_MANIFEST_REL), format!("{line}\n")).unwrap();
        let ok_env = run(&root);
        assert!(ok_env.is_ok(), "未篡改应通过：{:?}", ok_env.data["violations"]);
        // 盘上文件被追加（等价截断／改写）→ 复算 SHA-256 与 manifest 不符
        let mut tampered = content.clone();
        tampered.extend_from_slice(b"{\"tampered\":true}\n");
        std::fs::write(root.join(file_rel), tampered).unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "篡改后应报违规");
        assert!(
            env.data["violations"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v.as_str().unwrap_or("").contains("SHA-256")),
            "{:?}",
            env.data["violations"]
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn k3_quality_recompute_writes_empty_result_and_clears_stale_rows() {
        let root = temp_root("qempty");
        let id = "pt-demo__consciousness";
        // 正文：包含全部 REF_SECS 关键词且无编号节标题 → 重算不会产出问题行。
        let body = "<!-- sep-xref: {\"schema\":\"sep-cn-xref-text/1\",\"id\":\"pt-demo__consciousness\"} -->\n\n\
                    references academic tools other internet resources related entries acknowledgments\n";
        std::fs::write(root.join("translations/pt/consciousness--pt-demo.md"), body).unwrap();
        let item_line = std::fs::read_to_string(root.join(CATALOG_REL)).unwrap();
        let mut item: Value = serde_json::from_str(item_line.trim()).unwrap();
        item["norm_sha256"] = json!(norm_hash(body));
        std::fs::write(
            root.join(CATALOG_REL),
            format!("{}\n", serde_json::to_string(&item).unwrap()),
        )
        .unwrap();
        std::fs::create_dir_all(root.join("baseline/xref/align")).unwrap();
        let align_row = json!({
            "schema": "sep-cn-xref-align/1",
            "item_id": id,
            "slug": "consciousness",
            "p_id": "consciousness#s00.p01",
            "zh_heading": "1. 导言",
            "en_heading": "1. Introduction",
            "len_ratio": 0.4,
            "zh_chars": 120,
            "en_chars": 300,
            "mapping": "heading",
            "confidence": "high",
        });
        std::fs::write(
            root.join(ALIGN_REL),
            format!("{}\n", serde_json::to_string(&align_row).unwrap()),
        )
        .unwrap();
        let qpath = root.join(QUALITY_REL);
        std::fs::write(
            &qpath,
            format!(
                "{}\n",
                serde_json::to_string(&json!({
                    "schema": "sep-cn-xref-quality/1",
                    "item_id": id,
                    "p_id": "stale",
                    "type": "stale",
                    "status": "open"
                }))
                .unwrap()
            ),
        )
        .unwrap();
        let env = quality_recompute(&root, &[id.to_string()], false);
        assert_eq!(env.exit_code, EXIT_OK, "{:?} data={}", env.errors, env.data);
        assert_eq!(env.data["quality_rows"], 0);
        let after = std::fs::read_to_string(&qpath).unwrap();
        assert!(!after.contains("stale"), "重算 0 条时旧 quality 行应被清除：{after}");
        assert!(after.trim().is_empty(), "{after}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn k3_dim_tbx_requires_rows_of_matching_kind() {
        let person_only = vec![json!({
            "kind": "person",
            "zh_quality": "clean",
            "verdict": "tbx-conflict-high"
        })];
        let t = dim_tbx("terminology", "term", 15.0, 1.5, &person_only);
        assert!(!t.computable, "只有 person 行时 terminology 应不可算");
        assert_eq!(t.score, 0.0);
        assert!(!t.missing.is_empty());
        let p = dim_tbx("persons", "person", 10.0, 2.0, &person_only);
        assert!(p.computable);
        assert_eq!(p.score, 8.0, "1 次冲突 high 扣 2 分：{}", p.basis);

        let term_only = vec![json!({
            "kind": "term",
            "zh_quality": "clean",
            "verdict": "ok"
        })];
        let t = dim_tbx("terminology", "term", 15.0, 1.5, &term_only);
        assert!(t.computable);
        assert_eq!(t.score, 15.0, "{}", t.basis);
        let p = dim_tbx("persons", "person", 10.0, 2.0, &term_only);
        assert!(!p.computable, "只有 term 行时 persons 应不可算");
        assert_eq!(p.score, 0.0);

        let none: Vec<Value> = vec![];
        assert!(!dim_tbx("terminology", "term", 15.0, 1.5, &none).computable);
    }

    #[test]
    fn k3_align_and_quality_share_zh_section_heading_rule() {
        // 共用判据：点号后无空格／有空格／无点号三种写法。
        assert_eq!(
            zh_section_heading("1.导言"),
            Some(("1".to_string(), "导言".to_string()))
        );
        assert_eq!(
            zh_section_heading("1. 导言"),
            Some(("1".to_string(), "导言".to_string()))
        );
        assert_eq!(
            zh_section_heading("1.1 小节"),
            Some(("1.1".to_string(), "小节".to_string()))
        );
        assert_eq!(
            zh_section_heading("1 导言"),
            Some(("1".to_string(), "导言".to_string()))
        );
        assert_eq!(zh_section_heading("正文一句。"), None);
        let zh = "1.导言\n正文甲。\n2. 立场\n正文乙。\n";
        assert_eq!(
            collect_zh_sections(zh)
                .iter()
                .map(|(n, _)| n.as_str())
                .collect::<Vec<_>>(),
            vec!["1", "2"]
        );
        assert_eq!(count_paras_under_zh(zh, "1"), 1);
        assert_eq!(count_paras_under_zh(zh, "2"), 1);

        // 经 align_items：旧实现把 `1.导言` 当正文（zh_heads=0），与 quality 口径不一致。
        let root = temp_root("align-dot");
        let id = "pt-demo__consciousness";
        let cat = root.join(CATALOG_REL);
        let mut item: Value = serde_json::from_str(std::fs::read_to_string(&cat).unwrap().trim()).unwrap();
        item["sep_edition"] = json!("Winter 2019");
        let body = "<!-- sep-xref: {\"schema\":\"sep-cn-xref-text/1\",\"id\":\"pt-demo__consciousness\"} -->\n\n1.导言\n\n中文导言段。\n\n2. 立场\n\n中文立场段。\n";
        let text_rel = "translations/pt/consciousness--pt-demo.md";
        std::fs::write(root.join(text_rel), body).unwrap();
        item["archive_path"] = json!(text_rel);
        item["norm_sha256"] = json!(norm_hash(body));
        std::fs::write(&cat, format!("{}\n", serde_json::to_string(&item).unwrap())).unwrap();
        let src_rows = [
            json!({"schema":"sep-cn-xref-src/1","slug":"consciousness","role":"body","order":1,
                   "heading":"1. Introduction","text":"alpha ".repeat(20)}),
            json!({"schema":"sep-cn-xref-src/1","slug":"consciousness","role":"body","order":2,
                   "heading":"2. Positions","text":"beta ".repeat(20)}),
        ];
        std::fs::write(
            root.join("baseline/xref/src/Winter_2019/consciousness.jsonl"),
            src_rows
                .iter()
                .map(|r| format!("{}\n", serde_json::to_string(r).unwrap()))
                .collect::<String>(),
        )
        .unwrap();
        let env = align_items(&root, &[id.to_string()], true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?} data={}", env.errors, env.data);
        let summary = env.data["summary"].as_array().expect("summary");
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0]["zh_heads"], 2, "{:?}", summary[0]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn k3_audit_errata_pairing_checks_row_width_before_status() {
        let root = std::env::temp_dir().join(format!(
            "sep-xref-errata-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("baseline/xref/eval/issues")).unwrap();
        // open 行多一列：旧实现只在非 open 分支校验列数，此行会绕过列数检查。
        std::fs::write(
            root.join("baseline/xref/eval/issues/x.tsv"),
            format!("{}\np1\ttypo\t误字\t-\t-\topen\textra\n", ISSUE_HEAD.join("\t")),
        )
        .unwrap();
        let mut row: Vec<String> = vec![String::new(); ERRATA_HEAD.len()];
        let set = |row: &mut Vec<String>, name: &str, v: &str| {
            if let Some(i) = ERRATA_HEAD.iter().position(|h| *h == name) {
                row[i] = v.to_string();
            }
        };
        set(&mut row, "item_id", "x");
        set(&mut row, "p_id", "p1");
        set(&mut row, "type", "typo");
        set(&mut row, "defect", "误字");
        set(&mut row, "status", "open");
        std::fs::write(
            root.join(REF_ERRATA_REL),
            format!("{}\n{}\n", ERRATA_HEAD.join("\t"), row.join("\t")),
        )
        .unwrap();
        let mut violations = Vec::new();
        audit_errata_pairing(&root, &mut violations);
        assert!(
            violations.iter().any(|v| v.contains("字段数不符")),
            "open 行字段数不符须报违规：{violations:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn k3_audit_rejects_path_traversal_in_archive_path_and_evidence() {
        // archive_path 穿越：translations/../escape.md 不得充作正文。
        let root = temp_root("arch-trav");
        let cat = root.join(CATALOG_REL);
        let mut item: Value = serde_json::from_str(std::fs::read_to_string(&cat).unwrap().trim()).unwrap();
        item["archive_path"] = json!("translations/../escape.md");
        let escape =
            "<!-- sep-xref: {\"schema\":\"sep-cn-xref-text/1\",\"id\":\"pt-demo__consciousness\"} -->\n\n# Esc\n";
        std::fs::write(root.join("escape.md"), escape).unwrap();
        item["norm_sha256"] = json!(norm_hash(escape));
        std::fs::write(&cat, format!("{}\n", serde_json::to_string(&item).unwrap())).unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let vs = env.data["violations"].as_array().expect("violations");
        assert!(
            vs.iter().any(|v| v
                .as_str()
                .is_some_and(|s| s.contains("archive_path") && s.contains("非法路径"))),
            "{vs:?}"
        );
        let _ = std::fs::remove_dir_all(&root);

        // sources.evidence 穿越：相对路径指向仓库外（或仓库根）不得充作凭证。
        let root2 = temp_root("ev-trav");
        std::fs::write(root2.join("escape.md"), "evidence\n").unwrap();
        let sp = root2.join(SOURCES_REL);
        let mut src: Value = serde_json::from_str(&std::fs::read_to_string(&sp).unwrap()).unwrap();
        src["sources"][0]["evidence"] = json!(["baseline/xref/evidence/../../escape.md"]);
        std::fs::write(&sp, serde_json::to_string(&src).unwrap()).unwrap();
        let env2 = run(&root2);
        assert_eq!(env2.exit_code, EXIT_VIOLATION);
        let vs2 = env2.data["violations"].as_array().expect("violations");
        assert!(
            vs2.iter().any(|v| v
                .as_str()
                .is_some_and(|s| s.contains("evidence[0]") && s.contains("非法路径"))),
            "{vs2:?}"
        );
        assert!(confined_path(&root2, "/abs/escape.md", TEXT_PREFIX).is_err());
        assert!(confined_path(&root2, "translations/../escape.md", TEXT_PREFIX).is_err());
        let _ = std::fs::remove_dir_all(&root2);
    }

    #[test]
    fn k3_score_corpus_groups_rows_by_item_id_once() {
        let root = std::env::temp_dir().join(format!(
            "sep-xref-corpus-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("baseline/xref/align")).unwrap();
        let write_rows = |rel: &str, rows: &[Value]| {
            let body: String = rows
                .iter()
                .map(|r| format!("{}\n", serde_json::to_string(r).unwrap()))
                .collect();
            std::fs::write(root.join(rel), body).unwrap();
        };
        write_rows(
            ALIGN_REL,
            &[
                json!({"item_id": "a", "p_id": "a1"}),
                json!({"item_id": "a", "p_id": "a2"}),
                json!({"item_id": "b", "p_id": "b1"}),
            ],
        );
        write_rows(LEX_TBX_REL, &[json!({"item_id": "a", "kind": "term"})]);
        write_rows(QUALITY_REL, &[json!({"item_id": "b", "p_id": "b1"})]);
        write_rows(
            PARA_INDEX_NONZH_REL,
            &[json!({"item_id": "a"}), json!({"item_id": "b"})],
        );
        let corpus = ScoreCorpus::load(&root);
        assert_eq!(ScoreCorpus::rows(&corpus.align, "a").len(), 2);
        assert_eq!(ScoreCorpus::rows(&corpus.align, "b").len(), 1);
        assert!(ScoreCorpus::rows(&corpus.align, "c").is_empty());
        assert_eq!(ScoreCorpus::rows(&corpus.lex, "a").len(), 1);
        assert!(ScoreCorpus::rows(&corpus.lex, "b").is_empty());
        assert_eq!(ScoreCorpus::rows(&corpus.quality, "b").len(), 1);
        assert!(ScoreCorpus::rows(&corpus.quality, "a").is_empty());
        assert_eq!(ScoreCorpus::rows(&corpus.para, "a").len(), 1);
        assert_eq!(ScoreCorpus::rows(&corpus.para, "b").len(), 1);
        assert!(
            ScoreCorpus::rows(&corpus.align, "a")
                .iter()
                .all(|r| r["item_id"] == "a")
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
