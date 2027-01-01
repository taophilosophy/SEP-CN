//! `baseline/xref/` 多语种译本对照归档：查询与门禁（specs/083；ADR-0132）。
//!
//! 只读读取 `sources.json`、`catalog.jsonl` 与 `texts/`；不写回。
//! 准入线见 `baseline/xref/README.md`：admitted 须译者／编者实名＋单位可核，
//! 非机翻、非本项目、可溯源；`pending`／`rejected` 不入参照集。

// 由原单文件按 ADR-0147（>2000 行模块拆分）拆分为子模块；行为与 crate 内路径不变。
use clap::Subcommand;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};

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

mod part_1;
mod part_2;
mod part_3;
mod part_4;
mod part_5;
mod part_6;
mod part_7;
pub(crate) use part_1::*;
pub(crate) use part_2::*;
pub(crate) use part_3::*;
pub(crate) use part_4::*;
pub(crate) use part_5::*;
pub(crate) use part_6::*;
pub(crate) use part_7::*;

/// 严格解析 JSONL 文本：空行跳过，任一坏行或非对象行即报错（带行号）。
pub(crate) fn parse_jsonl_label(label: &str, text: &str) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line).map_err(|e| format!("{label}:{} 非法 JSON：{e}", i + 1))?;
        if !v.is_object() {
            return Err(format!("{label}:{} 非 JSON 对象行", i + 1));
        }
        out.push(v);
    }
    Ok(out)
}

/// 严格读取 JSONL 文件：`allow_missing=true` 时缺失文件返回 `Ok(None)`，
/// 其它 IO 失败与坏行均返回 `Err`，不得静默丢行。
pub(crate) fn read_jsonl_strict(path: &Path, allow_missing: bool) -> Result<Option<Vec<Value>>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse_jsonl_label(&path.display().to_string(), &text).map(Some),
        Err(e) if allow_missing && e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("读 {} 失败：{e}", path.display())),
    }
}

/// 单条直调入口（保留旧签名，仅供同文件测试）：按需加载一次语料。
#[cfg(test)]
fn score_item(root: &Path, it: &Value, sources: &[Value], ratio_bands: &Value) -> Value {
    let corpus = ScoreCorpus::load(root).expect("load score corpus");
    score_item_with_corpus(root, it, sources, ratio_bands, &corpus).expect("score item")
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
        std::fs::create_dir_all(root.join("en/c")).unwrap();
        std::fs::write(
            root.join("en/c/consciousness.md"),
            "# Consciousness\n\n## 1. Introduction\n\nSome text.\n",
        )
        .unwrap();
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
    fn k3_edition_traceability_invalid_edition_and_no_source_absent() {
        let root = temp_root("edition-trace");
        let bad = dim_edition_traceability(&json!({"slug": "x", "sep_edition": "garbage"}), &root);
        assert_eq!(bad.score, 0.0, "{}", bad.basis);
        assert!(!bad.computable, "非法版次且无 src 应整维不可算：{}", bad.basis);
        let valid = dim_edition_traceability(&json!({"slug": "x", "sep_edition": "Fall 2017"}), &root);
        assert_eq!(valid.score, 5.0, "{}", valid.basis);
        assert!(valid.computable, "版次可核但缺 src 仍可算（5/10）");
        std::fs::create_dir_all(root.join("baseline/xref/src/Fall_2017")).unwrap();
        std::fs::write(root.join("baseline/xref/src/Fall_2017/x.jsonl"), "{}\n").unwrap();
        let full = dim_edition_traceability(&json!({"slug": "x", "sep_edition": "Fall 2017"}), &root);
        assert_eq!(full.score, 10.0, "{}", full.basis);
        assert!(full.computable);
        let unknown = dim_edition_traceability(&json!({"slug": "x", "sep_edition": "edition_unknown"}), &root);
        assert!(!unknown.computable);
        let _ = std::fs::remove_dir_all(&root);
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
        // 写盘路径须把 zh_heading 落进 align 行，且不再误报 no-zh-headings。
        let env2 = align_items(&root, &[id.to_string()], false);
        assert_eq!(env2.exit_code, EXIT_OK, "{:?} data={}", env2.errors, env2.data);
        let align = std::fs::read_to_string(root.join("baseline/xref/align/align.jsonl")).unwrap();
        let headings: Vec<String> = align
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .map(|r| r["zh_heading"].as_str().unwrap_or("").to_string())
            .collect();
        assert!(headings.iter().any(|h| h.contains("导言")), "{headings:?}");
        assert!(headings.iter().any(|h| h.contains("立场")), "{headings:?}");
        let quality = std::fs::read_to_string(root.join("baseline/xref/align/quality.jsonl")).unwrap_or_default();
        assert!(
            !quality.contains("no-zh-headings"),
            "对齐重建后不得再报 no-zh-headings：{quality}"
        );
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
        let corpus = ScoreCorpus::load(&root).expect("load score corpus");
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

    #[test]
    fn k3_bad_jsonl_lines_are_rejected_not_dropped() {
        let root = temp_root("badj");
        std::fs::create_dir_all(root.join("baseline/xref/align")).unwrap();
        std::fs::write(root.join(ALIGN_REL), "{\"item_id\":\"a\"}\nnot-json\n").unwrap();
        let env = align_items(&root, &["pt-demo__consciousness".to_string()], true);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        let env = quality_recompute(&root, &["pt-demo__consciousness".to_string()], true);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        std::fs::write(root.join(SRC_MANIFEST_REL), "{bad manifest line\n").unwrap();
        let err = load_src_manifest(&root).expect_err("坏 manifest 行须报错");
        assert!(err.contains("非法 JSON"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn k3_quality_recompute_reports_unreadable_zh_text() {
        let root = temp_root("badzh");
        std::fs::create_dir_all(root.join("baseline/xref/align")).unwrap();
        std::fs::write(
            root.join(ALIGN_REL),
            format!(
                "{}\n",
                serde_json::to_string(&json!({
                    "item_id": "pt-demo__consciousness",
                    "p_id": "p1",
                    "mapping": "heading",
                    "zh_heading": "1. 导言"
                }))
                .unwrap()
            ),
        )
        .unwrap();
        // temp_root 只建了翻译正文，没有 en 底本：读失败须显式入 failed，不得静默当空白。
        let env = quality_recompute(&root, &["pt-demo__consciousness".to_string()], true);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.errors);
        let failed = env.data["failed"].as_array().expect("failed");
        assert!(
            failed
                .iter()
                .any(|f| f["error"].as_str().is_some_and(|e| e.contains("读 en 底本失败"))),
            "{failed:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
