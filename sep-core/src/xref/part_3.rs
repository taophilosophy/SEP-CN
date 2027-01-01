//! `xref.rs` 子模块 part_3（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn walk_src(dir: &Path, acc: &mut Vec<String>) {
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
pub(crate) fn collect_en_sections(text: &str) -> Vec<(String, String)> {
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
pub(crate) fn zh_section_re() -> &'static regex::Regex {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"^(\d+(?:\.\d+)*)(?:\.\s*|\s+)(\S.{0,40})$").unwrap())
}

/// 中文编号节标题的统一判据（`align_items` 与 `quality_recompute` 共用）：
/// 返回 `(节号, 标题)`；非标题行返回 `None`。
pub(crate) fn zh_section_heading(line: &str) -> Option<(String, String)> {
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

pub(crate) fn collect_zh_sections(text: &str) -> Vec<(String, String)> {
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
pub(crate) fn count_paras_under(text: &str, sec_prefix: &str) -> usize {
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
pub(crate) fn count_paras_under_zh(text: &str, sec_no: &str) -> usize {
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

pub(crate) fn quality_recompute(root: &Path, items: &[String], dry_run: bool) -> Envelope {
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
    let align_rows: Vec<Value> = match read_jsonl_strict(&align_path, false) {
        Ok(Some(v)) => v,
        Ok(None) => Vec::new(),
        Err(e) => {
            return Envelope::new("xref.align", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_XREF_IO",
                format!("读 align.jsonl 失败：{e}"),
            )]);
        }
    };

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
        let en_text = match std::fs::read_to_string(&en_path) {
            Ok(t) => t,
            Err(e) => {
                failed.push(json!({"item": item_id, "error": format!("读 en 底本失败 {}：{e}", en_path.display())}));
                continue;
            }
        };
        let zh_text = match std::fs::read_to_string(join_rel(root, en_md)) {
            Ok(t) => t,
            Err(e) => {
                failed.push(json!({"item": item_id, "error": format!("读中文正文 {en_md} 失败：{e}")}));
                continue;
            }
        };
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
        let qexisting: Vec<Value> = match read_jsonl_strict(&qpath, true) {
            Ok(Some(v)) => v,
            Ok(None) => Vec::new(),
            Err(e) => {
                return Envelope::new("xref.align", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                    "E_XREF_IO",
                    format!("读 quality.jsonl 失败：{e}"),
                )]);
            }
        };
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
        if let Err(e) = crate::atomic_file::write_atomic_str(&qpath, &body) {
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
