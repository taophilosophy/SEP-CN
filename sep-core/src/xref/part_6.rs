//! `xref.rs` 子模块 part_6（ADR-0147 拆分；行为不变）。
use super::*;

/// 维度五：结构可对齐性（10）——`confidence=high` 占比×6 ＋ `anchor` 占比×4。
pub(crate) fn dim_structure(align_rows: &[Value], has_align: bool) -> DimScore {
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
pub(crate) fn dim_scholarly_note(text: &str, lang: &str, has_text: bool) -> DimScore {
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
pub(crate) fn count_term_glosses(text: &str, lang: &str) -> usize {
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
pub(crate) fn dim_edition_traceability(it: &Value, root: &Path) -> DimScore {
    let weight = 10.0_f64;
    let mut score = 0.0_f64;
    let mut parts: Vec<String> = Vec::new();
    let mut missing: Vec<String> = Vec::new();

    let edition = text_of(it, "sep_edition");
    let dir = edition_dir_of(edition);
    let edition_known = dir.is_some() && !edition.is_empty() && edition != "edition_unknown";
    let mut has_source = false;
    if edition_known {
        score += 5.0;
        has_source = true;
        parts.push(format!("版次 `{edition}` 明确（5）"));
    } else if edition.is_empty() || edition == "edition_unknown" {
        parts.push(format!("sep_edition={edition:?}（0/5）"));
        missing.push("sep_edition 未定（edition_unknown），版次不可核".into());
    } else {
        parts.push(format!("版次 `{edition}` 不可解析（0/5）"));
        missing.push(format!(
            "sep_edition `{edition}` 非合法 SEP 季年版次（如 Fall 2017），版次不可核"
        ));
    }

    let slug = text_of(it, "slug");
    let src_rel = dir.map(|d| format!("{SRC_PREFIX}{d}/{slug}.jsonl"));
    match src_rel {
        Some(rel) if root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR)).exists() => {
            score += 5.0;
            has_source = true;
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

    let basis = format!(
        "来源：catalog sep_edition ＋ src/manifest 落盘文件；{}",
        parts.join("；")
    );
    if !has_source {
        return DimScore::absent(
            "edition_traceability",
            weight,
            basis,
            "版次无效且 src 底本不可核，整维无数据源",
        );
    }
    DimScore {
        name: "edition_traceability",
        score: score.min(weight),
        weight,
        basis,
        missing,
        computable: true,
    }
}

/// §17 单条评分：七维算分 → `total`（按可算权重归一到 100 分制）＋`tier`＋`unscored`。
pub(crate) fn score_item_with_corpus(
    root: &Path,
    it: &Value,
    sources: &[Value],
    ratio_bands: &Value,
    corpus: &ScoreCorpus,
) -> Result<Value, String> {
    let id = text_of(it, "id").to_string();
    let slug = text_of(it, "slug").to_string();
    let lang = text_of(it, "lang").to_string();

    let align_rows = ScoreCorpus::rows(&corpus.align, &id);
    let lex_rows = ScoreCorpus::rows(&corpus.lex, &id);
    let quality_rows = ScoreCorpus::rows(&corpus.quality, &id);
    let para_rows = ScoreCorpus::rows(&corpus.para, &id);

    let src_rows: Vec<Value> = match edition_dir_of(text_of(it, "sep_edition")) {
        Some(d) => {
            let p = root.join(format!("{SRC_PREFIX}{d}/{slug}.jsonl").replace('/', std::path::MAIN_SEPARATOR_STR));
            read_jsonl(&p)?
        }
        None => Vec::new(),
    };

    let archive_rel = text_of(it, "archive_path");
    let archive_path = root.join(archive_rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    let archive_text = match std::fs::read_to_string(&archive_path) {
        Ok(t) => Some(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("读归档正文 {} 失败：{e}", archive_path.display())),
    };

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

    Ok(json!({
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
    }))
}

/// `sep xref score`：逐条算七维分并写 jsonl（§17）。
pub(crate) fn score_items(root: &Path, items: &[String], out_rel: &str, dry_run: bool) -> Envelope {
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
    let corpus = match ScoreCorpus::load(root) {
        Ok(c) => c,
        Err(e) => {
            return Envelope::new("xref.score", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_XREF_IO",
                format!("读评分输入 jsonl 失败：{e}"),
            )]);
        }
    };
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
        match score_item_with_corpus(root, it, &ds.sources, &ratio_bands, &corpus) {
            Ok(row) => rows.push(row),
            Err(e) => failed.push(json!({"item": item_id, "error": e})),
        }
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
        if let Err(e) = crate::atomic_file::write_atomic_str(&path, &body) {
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
pub(crate) fn audit_errata_pairing(root: &Path, violations: &mut Vec<String>) {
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
