//! `baseline/xref/` 多语种译本对照归档：查询与门禁（specs/083；ADR-0132）。
//!
//! 只读读取 `sources.json`、`catalog.jsonl` 与 `texts/`；不写回。
//! 准入线见 `baseline/xref/README.md`：admitted 须译者／编者实名＋单位可核，
//! 非机翻、非本项目、可溯源；`pending`／`rejected` 不入参照集。

use clap::Subcommand;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};

const SOURCES_REL: &str = "baseline/xref/sources.json";
const CATALOG_REL: &str = "baseline/xref/catalog.jsonl";
const TEXT_PREFIX: &str = "baseline/xref/texts/";
const SOURCE_SCHEMA: &str = "sep-cn-xref-sources/1";
const ITEM_SCHEMA: &str = "sep-cn-xref-item/1";
const TEXT_SCHEMA: &str = "sep-cn-xref-text/1";
const KNOWN_LANGS: &[&str] = &[
    "ru", "pt", "ja", "fa", "tr", "zh-Hans", "zh-Hant", "fr", "it", "es", "de", "ko", "ar", "pl",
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
}

struct Dataset {
    sources: Vec<Value>,
    items: Vec<Value>,
    violations: Vec<String>,
}

fn text_of<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    Ok(crate::hex_lower(Sha256::digest(&bytes)))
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
            if let Some(pos) = s.find("baseline/xref/texts/") {
                acc.push(s[pos..].to_string());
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
        let id = format!("src:{slug}");
        let already = manifest.iter().find(|m| {
            text_of(m, "id") == id
                && text_of(m, "edition") == edition
                && text_of(m, "raw_sha256") == raw_sha
                && text_of(m, "parser_rev") == SRC_PARSER_REV
                && text_of(m, "path") == rel
                && join_rel(root, &rel).is_file()
        });
        if already.is_some() {
            skipped.push(slug.clone());
            continue;
        }
        if !dry_run {
            if let Some(dir) = root.join(&rel).parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Err(e) = std::fs::write(join_rel(root, &rel), &text) {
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
fn collect_zh_sections(text: &str) -> Vec<(String, String)> {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"^(\d+(?:\.\d+)*)(?:\.\s*|\s+)(\S.{0,40})$").unwrap());
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with('>') || t.starts_with("<!--") {
            continue;
        }
        if t.ends_with('。') || t.chars().count() > 42 {
            continue;
        }
        if let Some(c) = re.captures(t) {
            let sec = c[1].to_string();
            // 目录与正文同名节会重复出现；只保留首个即可（判「是否存在」用）。
            if !out.iter().any(|(n, _)| n == &sec) {
                out.push((sec, c[2].trim().to_string()));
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
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"^(\d+(?:\.\d+)*)(?:\.\s*|\s+)").unwrap());
    let mut inside = false;
    let mut n = 0usize;
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with('>') || t.starts_with("<!--") {
            continue;
        }
        if let Some(c) = re.captures(t)
            && !t.ends_with('。')
            && t.chars().count() <= 42
        {
            inside = &c[1] == sec_no;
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
            ("Other Internet Resources", &["other internet resources", "其他互联网资源"]),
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

    if !dry_run && !new_quality.is_empty() {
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
        Envelope::new("xref.align", EXIT_VIOLATION).with_errors(errs).with_data(data)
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
        let zh_head_re = {
            static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
            R.get_or_init(|| regex::Regex::new(r"^(\d+(?:\.\d+)*)\s+(\S.{0,40})$").unwrap())
        };
        // 节号识别：先收全部候选标题行，再剔除目录区。
        //
        // 双语对照页把中文目录与英文目录排在正文前（metaphysics 判例：中文目录
        // 1–5、英文目录 2.2–5 都在正文前）。目录的形态特征是**连续相邻、之间
        // 无正文**（每个候选与前一个候选之间没有段落行）。因此：从首个候选起
        // 向后扫，若某候选与前一个候选之间夹有正文行，则它已是正文标题；
        // 在此之前的所有候选（连续的标题行串）一律作目录剥离。
        let head_ok = |l: &str| -> Option<String> {
            if l.starts_with('>') || l.starts_with("<!--") || l.starts_with('#') {
                return None;
            }
            if l.ends_with('。') || l.chars().count() > 42 {
                return None;
            }
            zh_head_re.captures(l).map(|c| c[1].to_string())
        };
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
            let zh_n = rows.iter().filter(|r| text_of(r, "p_id").starts_with(&format!("{slug}#s{bi:02}"))).count();
            let zh_c = rows.iter().filter(|r| text_of(r, "p_id").starts_with(&format!("{slug}#s{bi:02}"))).map(|r| r["zh_span"].as_u64().unwrap_or(0)).sum::<u64>() as usize;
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
    if !dry_run && !new_quality.is_empty() {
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
            if field(&head, row, "status") == "open" {
                open_issues.insert((
                    item.clone(),
                    field(&head, row, "p_id").to_string(),
                    field(&head, row, "type").to_string(),
                    field(&head, row, "finding").to_string(),
                ));
            } else if row.len() != head.len() {
                violations.push(format!("{item}: 第 {} 行字段数不符", i + 2));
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
                    if rel.is_empty() || !join_rel(root, rel).is_file() {
                        violations.push(format!("{tag}: evidence[{j}] 不存在 `{rel}`"));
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
            } else if let Some(prev) = admitted_paths.insert(rel.to_string(), id.to_string()) {
                violations.push(format!("{tag}: archive_path 与 {prev} 重复 `{rel}`"));
            } else {
                let abs = join_rel(root, rel);
                if !abs.is_file() {
                    violations.push(format!("{tag}: 正文文件不存在 `{rel}`"));
                } else {
                    match sha256_file(&abs) {
                        Ok(sha) if sha == text_of(it, "norm_sha256") => {}
                        Ok(sha) => violations.push(format!(
                            "{tag}: norm_sha256 不符（catalog {} / file {}）",
                            text_of(it, "norm_sha256"),
                            sha
                        )),
                        Err(e) => violations.push(format!("{tag}: 读正文失败：{e}")),
                    }
                    if let Ok(text) = std::fs::read_to_string(&abs) {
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
        std::fs::create_dir_all(dir.join("baseline/xref/texts/pt")).unwrap();
        std::fs::create_dir_all(dir.join("baseline/xref/evidence/pt-demo")).unwrap();
        std::fs::write(dir.join("baseline/xref/evidence/pt-demo/credit.md"), "evidence\n").unwrap();
        let text_rel = "baseline/xref/texts/pt/consciousness--pt-demo.md";
        let body = "<!-- sep-xref: {\"schema\":\"sep-cn-xref-text/1\",\"id\":\"pt-demo__consciousness\"} -->\n\n# Consciência\n";
        std::fs::write(dir.join(text_rel), body).unwrap();
        let norm = crate::hex_lower(Sha256::digest(body.as_bytes()));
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
        let text_rel = "baseline/xref/texts/pt/consciousness--pt-demo-2.md";
        let body = "<!-- sep-xref: {\"schema\":\"sep-cn-xref-text/1\",\"id\":\"pt-demo__consciousness-2\"} -->\n\n# Consciência\n";
        std::fs::write(root.join(text_rel), body).unwrap();
        second["archive_path"] = json!(text_rel);
        second["norm_sha256"] = json!(crate::hex_lower(Sha256::digest(body.as_bytes())));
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
}
