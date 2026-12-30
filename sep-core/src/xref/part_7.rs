//! `xref.rs` 子模块 part_7（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn audit_dataset(root: &Path) -> Dataset {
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
        let slug_value = text_of(it, "slug");
        if slug_value.trim().is_empty() {
            violations.push(format!("{tag}: 缺 slug"));
        } else if !crate::slug::is_valid(slug_value.trim()) {
            violations.push(format!("{tag}: slug 非法 `{slug_value}`"));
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

pub(crate) fn run(root: &Path) -> Envelope {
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

pub(crate) fn load_or_error(root: &Path, command: &str) -> Result<Dataset, Box<Envelope>> {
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

pub(crate) fn item_summary(it: &Value) -> Value {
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

pub(crate) fn dispatch(command: &crate::Command, root: &Path) -> Envelope {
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
