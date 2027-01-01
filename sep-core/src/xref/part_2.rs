//! `xref.rs` 子模块 part_2（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn is_sha256(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub(crate) fn is_lang(s: &str) -> bool {
    KNOWN_LANGS.contains(&s)
}

pub(crate) fn has_self_marker(s: &str) -> bool {
    let low = s.to_ascii_lowercase();
    SELF_MARKERS.iter().any(|m| low.contains(m))
}

pub(crate) fn join_rel(root: &Path, rel: &str) -> PathBuf {
    root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR))
}

/// 解析仓库内相对路径并强制落点位于 `root/<subtree>/` 内。
///
/// 拒绝绝对路径（含 Windows 前缀／根目录）与 `..` 祖先段；文件存在时再
/// canonicalize 复核（堵住符号链接越界）。文件不存在返回未 canonicalize 的路径，
/// 由调用方按“缺失”判违规，不再读取。
pub(crate) fn confined_path(root: &Path, rel: &str, subtree: &str) -> Result<PathBuf, String> {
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

pub(crate) fn load_sources(root: &Path) -> Result<Vec<Value>, String> {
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

pub(crate) fn load_items(root: &Path) -> Result<Vec<Value>, String> {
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

pub(crate) fn walk_files(dir: &Path, acc: &mut Vec<String>) {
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

pub(crate) fn check_persons(v: &Value, item_id: &str, violations: &mut Vec<String>) {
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
pub(crate) fn read_tsv(path: &Path) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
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

pub(crate) fn field<'a>(head: &[String], row: &'a [String], name: &str) -> &'a str {
    head.iter()
        .position(|h| h == name)
        .and_then(|i| row.get(i))
        .map(String::as_str)
        .unwrap_or("")
}

/// §13.4／Q10：`src/manifest.jsonl` 与实际 `src/**/*.jsonl` 双向闭合。
pub(crate) fn audit_src_manifest(root: &Path, violations: &mut Vec<String>) {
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
            } else if let Err(err) = confined_path(root, rel, SRC_PREFIX) {
                violations.push(format!("{tag}: {err}"));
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
pub(crate) fn norm_edition(raw: &str) -> Option<String> {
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
pub(crate) fn edition_dir(edition: &str) -> String {
    edition.replace(' ', "_")
}

/// 版次 → SEP 归档 URL 目录段（**四季缩写 + 四位年份，全小写**）。
///
/// SEP 归档目录名不是季名全称：`Fall 2017` → `fall2017`、`Spring 2020` → `spr2020`、
/// `Summer 2024` → `sum2024`、`Winter 2023` → `win2023`。用全称（`spring2020`）
/// 恒 404（2026-12-24 实测 25 条）。
pub(crate) fn edition_url_segment(edition: &str) -> String {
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
pub(crate) fn archive_url(slug: &str, edition: &str) -> String {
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
pub(crate) fn blocks_to_paras(slug: &str, edition: &str, entry: &Value) -> (Vec<Value>, usize) {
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
/// 坏行不得静默丢弃（否则写回时永久消失），一律返回错误。
pub(crate) fn load_src_manifest(root: &Path) -> Result<Vec<Value>, String> {
    Ok(read_jsonl_strict(&root.join(SRC_MANIFEST_REL), true)?.unwrap_or_default())
}

/// `sep xref src-fetch`：按指定归档版次抓取并标准化（幂等；raw HTML 不落盘）。
pub(crate) fn src_fetch(root: &Path, slugs: &[String], edition_raw: &str, dry_run: bool) -> Envelope {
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
    let mut manifest = match load_src_manifest(root) {
        Ok(m) => m,
        Err(e) => {
            return Envelope::new("xref.src-fetch", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_XREF_IO", format!("读 manifest 失败：{e}"))]);
        }
    };
    // manifest 写失败时回滚本轮新写／覆盖的分片（恢复原内容或删除）。
    let mut written_backups: Vec<(PathBuf, Option<Vec<u8>>)> = Vec::new();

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
            manifest.retain(|m| !(text_of(m, "id") == format!("src:{slug}") && text_of(m, "edition") == edition));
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
            let old = match std::fs::read(&target) {
                Ok(b) => Some(b),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(e) => {
                    failed.push(json!({"slug": slug, "error": format!("读旧 {rel} 失败：{e}")}));
                    continue;
                }
            };
            if let Err(e) = crate::atomic_file::write_atomic_str(&target, &text) {
                failed.push(json!({"slug": slug, "error": format!("写 {rel} 失败：{e}")}));
                continue;
            }
            written_backups.push((target.clone(), old));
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
        if let Err(e) = crate::atomic_file::write_atomic_str(&path, &body) {
            let mut rollback_errs: Vec<String> = Vec::new();
            for (target, old) in written_backups.iter().rev() {
                let res = match old {
                    Some(bytes) => crate::atomic_file::write_atomic(target, bytes),
                    None => std::fs::remove_file(target),
                };
                if let Err(re) = res {
                    rollback_errs.push(format!("{}：{re}", target.display()));
                }
            }
            let mut msg = format!("写 manifest 失败：{e}");
            if !rollback_errs.is_empty() {
                msg.push_str(&format!("；回滚分片失败：{}", rollback_errs.join("；")));
            }
            return Envelope::new("xref.src-fetch", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_XREF_IO", msg)]);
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
