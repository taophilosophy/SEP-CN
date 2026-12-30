//! `xref.rs` 子模块 part_5（ADR-0147 拆分；行为不变）。
use super::*;

impl DimScore {
    pub(crate) fn new(name: &'static str, score: f64, weight: f64, basis: String) -> Self {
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
    pub(crate) fn absent(name: &'static str, weight: f64, basis: String, what: impl Into<String>) -> Self {
        Self {
            name,
            score: 0.0,
            weight,
            basis,
            missing: vec![what.into()],
            computable: false,
        }
    }

    pub(crate) fn to_json(&self) -> Value {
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
pub(crate) fn score_tier(total: f64) -> &'static str {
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
pub(crate) fn read_jsonl(path: &Path) -> Vec<Value> {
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
pub(crate) struct ScoreCorpus {
    pub(crate) align: HashMap<String, Vec<Value>>,
    pub(crate) lex: HashMap<String, Vec<Value>>,
    pub(crate) quality: HashMap<String, Vec<Value>>,
    pub(crate) para: HashMap<String, Vec<Value>>,
}

pub(crate) fn group_by_item_id(path: &Path) -> HashMap<String, Vec<Value>> {
    let mut out: HashMap<String, Vec<Value>> = HashMap::new();
    for row in read_jsonl(path) {
        let id = text_of(&row, "item_id").to_string();
        out.entry(id).or_default().push(row);
    }
    out
}

impl ScoreCorpus {
    pub(crate) fn load(root: &Path) -> Self {
        Self {
            align: group_by_item_id(&root.join(ALIGN_REL)),
            lex: group_by_item_id(&root.join(LEX_TBX_REL)),
            quality: group_by_item_id(&root.join(QUALITY_REL)),
            para: group_by_item_id(&root.join(PARA_INDEX_NONZH_REL)),
        }
    }

    pub(crate) fn rows<'a>(map: &'a HashMap<String, Vec<Value>>, id: &str) -> &'a [Value] {
        map.get(id).map(Vec::as_slice).unwrap_or(&[])
    }
}

/// 单值取数：`Value` 的 f64（整型与浮点都收）。
pub(crate) fn num_of(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64)
}

/// 中位数（偶数取中间两值均值）；空集返回 `None`。
pub(crate) fn median(values: &[f64]) -> Option<f64> {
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
pub(crate) fn edition_dir_of(raw: &str) -> Option<String> {
    norm_edition(raw).map(|e| edition_dir(&e))
}

/// 从节标题抽出节号（`1.`／`2.7`／`03 `），供节覆盖率按号配对。
pub(crate) fn section_number(heading: &str) -> Option<String> {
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
pub(crate) fn dim_source_reliability(it: &Value, sources: &[Value]) -> DimScore {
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
pub(crate) fn dim_completeness(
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
pub(crate) fn dim_tbx(name: &'static str, kind: &str, weight: f64, per: f64, lex_rows: &[Value]) -> DimScore {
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
