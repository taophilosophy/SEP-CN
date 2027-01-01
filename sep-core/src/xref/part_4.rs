//! `xref.rs` 子模块 part_4（ADR-0147 拆分；行为不变）。
use super::*;

/// 从节标题提取前导节号（`1. Introduction`／`2.1 Being As Such`）。
fn leading_section_no(heading: &str) -> Option<String> {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"^\s*(\d+(?:\.\d+)*)(?:\.\s*|\s+)\S").unwrap());
    re.captures(heading).map(|c| c[1].to_string())
}

pub(crate) fn align_items(root: &Path, items: &[String], dry_run: bool) -> Envelope {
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
    let existing: Vec<Value> = match read_jsonl_strict(&align_path, true) {
        Ok(Some(v)) => v,
        Ok(None) => Vec::new(),
        Err(e) => {
            return Envelope::new("xref.align", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_XREF_IO",
                format!("读 align.jsonl 失败：{e}"),
            )]);
        }
    };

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
        let src_rows: Vec<Value> = match parse_jsonl_label(&src_rel, &src_text) {
            Ok(v) => v,
            Err(e) => {
                failed.push(json!({"item": item_id, "error": e}));
                continue;
            }
        };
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
        let zh_head_by_no: HashMap<String, String> = zh_heads
            .iter()
            .filter_map(|(_, l)| zh_section_heading(l).map(|(sec, _)| (sec, l.trim().to_string())))
            .collect();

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
        let mut block_zh_paras: Vec<usize> = Vec::with_capacity(en_blocks);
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
            block_zh_paras.push(zh_slice.len());
            let zh_heading = leading_section_no(heading)
                .and_then(|n| zh_head_by_no.get(&n).cloned())
                .unwrap_or_default();
            if zh_slice.is_empty() {
                for (si, _, chars) in en_rows {
                    rows.push(json!({
                        "schema": "sep-cn-xref-align/1",
                        "item_id": item_id, "slug": slug,
                        "p_id": format!("{slug}#{}.p{:02}", short_role(bi), 0),
                        "src_path": src_rel, "src_role": "body",
                        "src_order": body[*si]["order"],
                        "src_heading": heading,
                        "zh_heading": zh_heading,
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
                    "zh_heading": zh_heading,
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
            let zh_para_n = block_zh_paras.get(bi).copied().unwrap_or(0);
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
            } else if en_rows.len() >= 3 && zh_para_n * 2 < en_rows.len() {
                q.push(json!({
                    "schema": "sep-cn-xref-quality/1", "item_id": item_id,
                    "p_id": format!("{slug}#s{bi:02}"), "severity": "🟡", "type": "paragraph-count",
                    "evidence": format!("en={} zh={}", en_rows.len(), zh_para_n),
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
        if let Err(e) = crate::atomic_file::write_atomic_str(&align_path, &body_out) {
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
        let qbody: String = allq
            .iter()
            .map(|r| format!("{}\n", serde_json::to_string(r).unwrap()))
            .collect();
        if let Err(e) = crate::atomic_file::write_atomic_str(&qpath, &qbody) {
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

pub(crate) fn short_role(_: usize) -> &'static str {
    "s"
}

/// §17 评价体系：七维权重（满分 100，§17.1）。
/// §17.1 七维权重（满分 100）：`source_reliability 25｜completeness 20｜terminology 15｜
/// persons 10｜structure 10｜scholarly_note 10｜edition_traceability 10`。权重落在各
/// `dim_*` 构造器里，此处不另立副本以免两处漂移。
///
/// 中文完整性的中英字符比满分带（§17.1：正文段 0.18–0.55）。
pub(crate) const ZH_RATIO_BAND: (f64, f64) = (0.18, 0.55);

/// 评分产物 schema。
pub(crate) const SCORE_SCHEMA: &str = "sep-cn-xref-score/1";

pub(crate) const ALIGN_REL: &str = "baseline/xref/align/align.jsonl";

pub(crate) const LEX_TBX_REL: &str = "baseline/xref/align/lex-tbx.jsonl";

pub(crate) const QUALITY_REL: &str = "baseline/xref/align/quality.jsonl";

pub(crate) const PARA_INDEX_NONZH_REL: &str = "baseline/xref/align/para-index-nonzh.jsonl";

pub(crate) const RATIO_BANDS_REL: &str = "baseline/xref/eval/ratio-bands.json";

/// 一维结果：分值、权重、可复算依据、缺失子项说明、该维是否整体可算。
pub(crate) struct DimScore {
    pub(crate) name: &'static str,
    pub(crate) score: f64,
    pub(crate) weight: f64,
    pub(crate) basis: String,
    pub(crate) missing: Vec<String>,
    /// 该维主数据源是否存在。`false` 即整维无源（记 0 分并入 `unscored`），
    /// 用来算「可算权重」以区分「低分」与「无据」——两者不可混为一谈。
    pub(crate) computable: bool,
}
