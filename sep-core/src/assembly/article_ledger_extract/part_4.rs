//! `assembly/article_ledger_extract.rs` 子模块 part_4（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn rel_push(items: &mut Vec<Value>, mut item: Value, first: &mut bool, cur_sep: bool) {
    if cur_sep
        && *first
        && !items.is_empty()
        && let Some(o) = item.as_object_mut()
    {
        o.insert("sep".to_string(), json!(true));
    }
    if *first {
        *first = false;
    }
    items.push(item);
}

pub(crate) fn rel_push_text(items: &mut Vec<Value>, seg: &str, first: &mut bool, cur_sep: bool) {
    let seg = seg.trim();
    if !seg.is_empty() {
        rel_push(
            items,
            json!({"kind": "text", "text": html_unescape(&strip_tags(seg))}),
            first,
            cur_sep,
        );
    }
}

// ------------------------------------------------------------------ 总装

pub(crate) static MACRO_TOK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\([A-Za-z]+)").unwrap());

pub(crate) static SKIP_CODE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<(?:pre|code)\b[^>]*>.*?</(?:pre|code)>").unwrap());

/// html 侧数学体里实际用到的宏名（文档序）。R 按此账收拢已展开的宏，避免把
/// 字面 `\mathbf{P}` 误收成 `\P`（artificial-intelligence 判例）；跳过 `<pre>`／
/// `<code>` 内的区段（C 不转换其中数学）。
pub(crate) fn extract_macro_uses(art_inner: &str, macros: &crate::yuanwen::macros::MacroTable) -> Vec<String> {
    if macros.is_empty() {
        return Vec::new();
    }
    let skip: Vec<(usize, usize)> = SKIP_CODE_RE
        .find_iter(art_inner)
        .map(|m| (m.start(), m.end()))
        .collect();
    let mut out: Vec<String> = Vec::new();
    for (s, e) in crate::yuanwen::macros::math_spans(art_inner, false) {
        if skip.iter().any(|&(a, b)| s < b && e > a) {
            continue;
        }
        for m in MACRO_TOK_RE.captures_iter(&art_inner[s..e]) {
            let name = m.get(1).map_or("", |x| x.as_str());
            if macros.contains_key(name) {
                out.push(name.to_string());
            }
        }
    }
    out
}

#[allow(clippy::too_many_lines)]
pub(crate) fn extract(
    art_inner: &str,
    md: Option<&str>,
    macros: &crate::yuanwen::macros::MacroTable,
) -> Map<String, Value> {
    let mut led = Map::new();
    let mut heads: Vec<Value> = Vec::new();
    for m in HEAD_RE.captures_iter(art_inner).flatten() {
        let lv: u64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(2);
        let attrs = m.get(2).map_or("", |x| x.as_str());
        let inner = m.get(3).map_or("", |x| x.as_str());
        let txt = html_unescape(&strip_tags(inner)).trim().to_string();
        let id = if let Some(c) = HID_ID_RE.captures(attrs) {
            c.get(1).map_or("", |x| x.as_str()).to_string()
        } else if let Some(c) = HID_NAME_RE.captures(inner) {
            format!("name:{}", c.get(1).map_or("", |x| x.as_str()))
        } else if let Some(c) = HID_AID_RE.captures(inner) {
            format!("aid:{}", c.get(1).map_or("", |x| x.as_str()))
        } else {
            String::new()
        };
        heads.push(json!({"level": lv, "text": txt, "id": id}));
    }
    led.insert("hids".to_string(), json!(heads));
    let region = bib_region(art_inner);
    let mut bib_heads_val: Vec<Value> = Vec::new();
    if let Some(reg) = &region {
        bib_heads_val = extract_bib_heads(reg);
        let sections = extract_bib_sections(reg);
        let mut groups: Vec<usize> = Vec::new();
        for s in &sections {
            if let Some(a) = s.as_array()
                && let Some(n) = a.get(1).and_then(|v| v.as_u64())
            {
                groups.push(n as usize);
            }
        }
        led.insert("bib_heads".to_string(), json!(bib_heads_val));
        led.insert("bib_sections".to_string(), json!(sections));
        led.insert("bib_groups".to_string(), json!(groups));
        if let Some(md) = md {
            let defs = md_defs(md);
            let defs_plain: Vec<String> = defs.iter().map(|t| norm_md(t)).collect();
            let (idx, ids) = extract_bib_indices(reg, &defs_plain);
            led.insert("bib_indices".to_string(), json!(idx));
            if !ids.is_empty() {
                let mut m = Map::new();
                let mut keys: Vec<usize> = ids.keys().copied().collect();
                keys.sort();
                for k in keys {
                    m.insert(k.to_string(), json!(ids[&k]));
                }
                led.insert("bib_ids".to_string(), Value::Object(m));
            }
            let (seq, dls) = extract_bib_seq_full(reg, md, &bib_heads_val);
            if let Some(seq) = seq {
                led.insert("bib_seq".to_string(), json!(seq));
            }
            if !dls.is_empty() {
                led.insert("bib_dl".to_string(), json!(dls));
            }
            if let Some(tree) = extract_bib_tree(reg, &defs) {
                led.insert("bib_tree".to_string(), json!(tree));
            }
        }
    }
    if let Some(rel) = REL_RE.captures(art_inner) {
        let rel_inner = rel.get(1).map_or("", |x| x.as_str());
        let mut items: Vec<Value> = Vec::new();
        for part_raw in REL_SPLIT_RE.split(rel_inner) {
            let part = part_raw.trim();
            if part.is_empty() {
                continue;
            }
            let mut first = true;
            let cur_sep = !items.is_empty();
            let mut pos = 0usize;
            for m in REL_ITEM_RE.captures_iter(part) {
                let ms = m.get(0).map_or(0, |x| x.start());
                let me = m.get(0).map_or(0, |x| x.end());
                rel_push_text(&mut items, &part[pos..ms], &mut first, cur_sep);
                if let (Some(href), Some(txt)) = (m.get(1), m.get(2)) {
                    rel_push(
                        &mut items,
                        json!({
                            "kind": "dead",
                            "href": href.as_str(),
                            "text": html_unescape(&strip_tags(txt.as_str())),
                        }),
                        &mut first,
                        cur_sep,
                    );
                } else if let (Some(href), Some(txt)) = (m.get(3), m.get(4)) {
                    rel_push(
                        &mut items,
                        json!({
                            "kind": "a",
                            "href": href.as_str(),
                            "text": html_unescape(&strip_tags(txt.as_str())),
                        }),
                        &mut first,
                        cur_sep,
                    );
                }
                pos = me;
            }
            rel_push_text(&mut items, &part[pos..], &mut first, cur_sep);
        }
        led.insert("rel_items".to_string(), json!(items));
        led.insert("rel_trailing".to_string(), json!(REL_TRAIL_RE.is_match(rel_inner)));
        if REL_LEAD_RE.is_match(rel_inner) {
            led.insert("rel_lead".to_string(), json!(1));
        }
    }
    if ACK_DIV_RE.is_match(art_inner) {
        led.insert("ack_div".to_string(), json!(1));
    } else if ACK_H_RE.is_match(art_inner) {
        led.insert("ack_div".to_string(), json!(0));
    }
    if let Some(icons) = extract_acad_icons(art_inner) {
        led.insert("acad_icons".to_string(), json!(icons));
    }
    let tb = extract_tables(art_inner);
    if !tb.is_empty() {
        led.insert("tables".to_string(), json!(tb));
    }
    let gk = extract_greek(art_inner);
    let gk_opt = if gk.is_empty() { None } else { Some(gk) };
    if let Some(g) = &gk_opt {
        led.insert("greek".to_string(), Value::Object(g.clone()));
    }
    if let Some(g) = &gk_opt
        && let Some(gi) = extract_greek_ital(art_inner, md, g)
    {
        led.insert("greek_ital".to_string(), Value::Object(gi));
    }
    led.insert("entities".to_string(), Value::Object(extract_entities(art_inner)));
    let tails: Vec<String> = bib_heads_val
        .iter()
        .filter_map(|h| h.as_array())
        .filter(|a| a.len() > 3)
        .filter_map(|a| a[3].as_str().map(String::from))
        .collect();
    led.insert("links".to_string(), json!(extract_links(art_inner, &tails)));
    if let Some(it) = extract_italics(art_inner) {
        led.insert("italics".to_string(), json!(it));
    }
    if let Some(gf) = extract_greek_form(art_inner) {
        led.insert("greek_form".to_string(), json!(gf));
    }
    let nf = extract_note_forms(art_inner);
    if !nf.is_empty() {
        led.insert("note_forms".to_string(), json!(nf));
    }
    let sp = extract_sup_pos(art_inner);
    if !sp.is_empty() {
        led.insert("sup_pos".to_string(), Value::Object(sp));
    }
    if let Some(bq) = extract_bq(art_inner) {
        led.insert("bq".to_string(), json!(bq));
    }
    if let Some(pp) = extract_photo_pre_h1(art_inner) {
        led.insert("photo_pre_h1".to_string(), pp);
    }
    let mf = extract_math_forms(art_inner);
    if !mf.is_empty() {
        led.insert("math_forms".to_string(), json!(mf));
    }
    let mdol = extract_math_dollars(art_inner);
    if !mdol.is_empty() {
        led.insert("math_dollars".to_string(), json!(mdol));
    }
    if let Some(toc) = extract_toc(art_inner) {
        led.insert("toc_block".to_string(), json!(toc));
    }
    if let Some(w) = wrap_width(art_inner) {
        led.insert("wrap_width".to_string(), json!(w));
    }
    let mu = extract_macro_uses(art_inner, macros);
    if !mu.is_empty() {
        led.insert("macro_uses".to_string(), json!(mu));
    }
    led
}

pub(crate) fn to_indent1(value: &Value) -> Result<String, String> {
    let pretty = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let body = pretty
        .lines()
        .map(|line| {
            let spaces = line.len() - line.trim_start_matches(' ').len();
            format!("{}{}", " ".repeat(spaces / 2), line.trim_start())
        })
        .collect::<Vec<_>>()
        .join("\n");
    Ok(body + "\n")
}

pub(crate) fn canonical_root(root: &Path) -> Result<PathBuf, String> {
    root.canonicalize()
        .map_err(|e| format!("仓库根不可解析：{}（{e}）", root.display()))
}

/// 路径 canonicalize 后必须落在仓库根内（防 `..`／绝对路径／符号链接越界）。
pub(crate) fn ensure_within(root_canon: &Path, path: &Path) -> Result<PathBuf, String> {
    let canon = path
        .canonicalize()
        .map_err(|e| format!("路径不可解析：{}（{e}）", path.display()))?;
    if !canon.starts_with(root_canon) {
        return Err(format!("路径越界（须在仓库根内）：{}", path.display()));
    }
    Ok(canon)
}

/// 全量（或增量）抽结构账并写 `baseline/en-template/article-ledger.json`。
/// 返回（处理件数，总条目数）。
///
/// 非法 slug、落点越界、请求词条缺 html／缺 B1E1 标记／yuanwen.md 不可读时一律
/// 返回错误（不静默跳过、不以空结果覆写旧账）。
pub(crate) fn build(root: &Path, slugs: &[String], drop_slugs: &[String]) -> Result<(usize, usize), String> {
    if let Some(bad) = slugs
        .iter()
        .chain(drop_slugs.iter())
        .find(|s| !crate::slug::is_valid(s))
    {
        return Err(format!("非法 slug: {bad:?}"));
    }
    let root_canon = canonical_root(root)?;
    let entries_path = root.join("baseline").join("entries.json");
    let text =
        std::fs::read_to_string(&entries_path).map_err(|e| format!("读 {} 失败：{e}", entries_path.display()))?;
    let base: Value = serde_json::from_str(&text).map_err(|e| format!("baseline/entries.json 非法：{e}"))?;
    let mut md_by_slug: HashMap<String, String> = HashMap::new();
    let mut all_slugs: Vec<String> = Vec::new();
    for r in base.get("entries").and_then(|x| x.as_array()).into_iter().flatten() {
        let Some(slug) = r.get("slug").and_then(|x| x.as_str()) else {
            continue;
        };
        all_slugs.push(slug.to_string());
        if let Some(md) = r.get("yuanwen").and_then(|y| y.get("md")).and_then(|m| m.as_str()) {
            md_by_slug.insert(slug.to_string(), md.to_string());
        }
    }
    all_slugs.sort();
    let patches = crate::yuanwen::patches::load(root)?;
    let list: Vec<String> = if slugs.is_empty() {
        all_slugs
    } else {
        let mut v = slugs.to_vec();
        v.sort();
        v
    };
    let mut entries: Map<String, Value> = Map::new();
    let mut skipped: Vec<Value> = Vec::new();
    let mut processed = 0usize;
    for slug in &list {
        let html_path = root.join("html").join(slug).join("index.html");
        if !html_path.exists() {
            skipped.push(json!({"slug": slug, "reason": "html/<slug>/index.html 不存在"}));
            continue;
        }
        let html_canon = ensure_within(&root_canon, &html_path)?;
        let html0 =
            std::fs::read_to_string(&html_canon).map_err(|e| format!("读 {} 失败：{e}", html_path.display()))?;
        let html = crate::yuanwen::patches::apply(&patches, slug, html0, "index.html")
            .map_err(|e| format!("{slug}: 补丁应用失败：{e}"))?;
        if !html.contains(B1) || !html.contains(E1) {
            skipped.push(json!({"slug": slug, "reason": "html 缺正文标记 B1/E1"}));
            continue;
        }
        let Some(inner) = inner_article(&html) else {
            skipped.push(json!({"slug": slug, "reason": "正文标记区间非法（E1 在 B1 之前）"}));
            continue;
        };
        let Some(rel) = md_by_slug.get(slug) else {
            skipped.push(json!({"slug": slug, "reason": "baseline 无 yuanwen.md"}));
            continue;
        };
        let rel_path = Path::new(rel.as_str());
        if rel_path.is_absolute()
            || rel_path
                .components()
                .any(|c| matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_)))
        {
            return Err(format!("baseline yuanwen.md 路径越界：{rel}"));
        }
        let md_full = root.join(rel_path);
        if !md_full.exists() {
            skipped.push(json!({"slug": slug, "reason": format!("yuanwen.md 不存在：{rel}")}));
            continue;
        }
        let md_canon = ensure_within(&root_canon, &md_full)?;
        let md_text = match std::fs::read_to_string(&md_canon) {
            Ok(t) => t,
            Err(e) => {
                skipped.push(json!({"slug": slug, "reason": format!("yuanwen.md 不可读：{rel}（{e}）")}));
                continue;
            }
        };
        let macros = crate::yuanwen::macros::load(root, slug);
        let led = extract(&inner, Some(&md_text), &macros);
        entries.insert(slug.clone(), Value::Object(led));
        processed += 1;
    }
    if !skipped.is_empty() {
        let n = skipped.len();
        let detail = serde_json::to_string(&Value::Array(skipped)).unwrap_or_default();
        return Err(format!("结构账抽取有 {n} 件跳过（skipped，未写回）：{detail}"));
    }
    if slugs.is_empty() && entries.is_empty() {
        return Err("全量结构账抽取结果为 0 条，拒绝以空结果覆写既有结构账".to_string());
    }
    if !slugs.is_empty() {
        let existing_path = root.join(LEDGER_PATH);
        if existing_path.exists() {
            let existing_canon = ensure_within(&root_canon, &existing_path)?;
            let old_text = std::fs::read_to_string(&existing_canon).map_err(|e| e.to_string())?;
            let old: Value = serde_json::from_str(&old_text).map_err(|e| format!("读旧结构账失败：{e}"))?;
            let mut merged: Map<String, Value> = old
                .get("entries")
                .and_then(|x| x.as_object())
                .cloned()
                .unwrap_or_default();
            for s in drop_slugs {
                merged.remove(s);
            }
            for (k, v) in entries {
                merged.insert(k, v);
            }
            entries = merged;
        }
    }
    let payload = json!({
        "schema": "sep-cn-article-ledger/1",
        "generated_by": "sep assemble ledger（specs/053 bin/article_ledger.py 迁 Rust）",
        "note": "正文段结构补集：只承载结构（标题 id 形态/文献切分/链接目标/图标），禁含散文",
        "entries": Value::Object(entries),
    });
    let total = payload["entries"].as_object().map_or(0, |m| m.len());
    let out = root.join(LEDGER_PATH);
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        ensure_within(&root_canon, parent)?;
    }
    let out_target = if out.exists() {
        ensure_within(&root_canon, &out)?
    } else {
        out.clone()
    };
    let body = to_indent1(&payload)?;
    crate::atomic_file::write_atomic(&out_target, body.as_bytes())
        .map_err(|e| format!("写 {} 失败：{e}", out.display()))?;
    Ok((processed, total))
}
