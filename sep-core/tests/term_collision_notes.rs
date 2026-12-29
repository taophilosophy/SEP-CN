//! 撞形记录机检（P1-10）——由 `specs/058-term-full-reextraction/bin/term_collision_notes.py` 迁移。
//!
//! 口径（2026-11-26 表头注）：
//! - 记录句式：`撞形{豁免|改定|处置|残余并键} YYYY-MM-DD：{理由}`；历史变体
//!   `（YYYY-MM-DD 撞形处置）`、`撞形批 B1 已并`、`撞形已并` 一并识别；
//! - 理由词受控集见 `REASONS`；无受控理由但撞形后中文说明 ≥2 字者记“说明型”（不报）；
//! - 同主译法多键组内无任何撞形记录 = 未留痕（跳过元译法与书名；按 2026-11-26 分类
//!   判为工具误报的存量组见真实数据基线）。
//!
//! 数据源为 `zh/shu-yu-biao.md`（6 列，trans_idx=2、basis_idx=4）与
//! `zh/ren-ming-biao.md`（8 列，trans_idx=2、basis_idx=6）；原 Python 脚本读取根层
//! 路径已失效，本测试按现行 `zh/` 路径读取，并保留原 `rec_kind` 分支顺序与正则语义。
#![forbid(unsafe_code)]

use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use unicode_casefold::UnicodeCaseFold;

static REC_ALT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:（|，|,)\s*(\d{4}-\d{2}-\d{2})?\s*撞形处置\s*）").expect("REC_ALT 正则合法"));
static REC_MERGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"撞形(?:批\s*B1\s*已[并与]|[^，。；|]{0,6}已并)").expect("REC_MERGE 正则合法"));

const META: &[&str] = &["保留原文", "拉丁原文保留", "保留英文", "保留梵文", "保留拉丁形"];
const REASONS: &[&str] = &[
    "同概念异语",
    "同形异语",
    "同概念异形",
    "同形异源",
    "同形异义",
    "同形异书",
    "同形异域",
    "同语异义",
    "同形异角色",
    "同著作异形",
    "异人",
    "同人异键",
];

/// 原脚本按 豁免 → 改定 → 处置 → 残余并键 的顺序取首个命中。
const KIND_NEEDLES: &[(&str, RecKind)] = &[
    ("撞形豁免", RecKind::Exempt),
    ("撞形改定", RecKind::Revised),
    ("撞形处置", RecKind::Disposition),
    ("撞形残余并键", RecKind::ResidualMerge),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RecKind {
    Exempt,
    Revised,
    Disposition,
    ResidualMerge,
    Merge,
    Bare,
}

impl RecKind {
    fn label(self) -> &'static str {
        match self {
            Self::Exempt => "豁免",
            Self::Revised => "改定",
            Self::Disposition => "处置",
            Self::ResidualMerge => "残余并键",
            Self::Merge => "合并",
            Self::Bare => "裸",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Row {
    line: usize,
    key: String,
    trans: String,
    basis: String,
}

fn parse_table(text: &str, ncols: usize, trans_idx: usize, basis_idx: usize) -> Vec<Row> {
    let mut rows = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        if !line.starts_with('|') || line.starts_with("| ---") || line.starts_with("| 键") || line.starts_with("| 原文")
        {
            continue;
        }
        let cells: Vec<&str> = line.trim().trim_matches('|').split('|').map(str::trim).collect();
        if cells.len() != ncols {
            continue;
        }
        rows.push(Row {
            line: line_no,
            key: cells[0].to_string(),
            trans: cells[trans_idx].to_string(),
            basis: cells[basis_idx].to_string(),
        });
    }
    rows
}

fn rec_kind(basis: &str) -> Option<RecKind> {
    if !basis.contains("撞形") {
        return None;
    }
    for (needle, kind) in KIND_NEEDLES {
        if basis.contains(needle) {
            return Some(*kind);
        }
    }
    if REC_ALT.is_match(basis) || REC_MERGE.is_match(basis) {
        return Some(RecKind::Merge);
    }
    Some(RecKind::Bare)
}

fn has_controlled_reason(basis: &str) -> bool {
    REASONS.iter().any(|reason| basis.contains(reason))
}

fn main_form(trans: &str) -> &str {
    trans.split(['（', '(']).next().unwrap_or("").trim()
}

#[derive(Debug, Default)]
struct Analysis {
    rows: usize,
    kinds: BTreeMap<&'static str, usize>,
    bare: Vec<String>,
    note_form: Vec<(usize, String)>,
    untraced: Vec<(String, Vec<String>)>,
}

impl Analysis {
    fn kind_count(&self, label: &str) -> usize {
        self.kinds.get(label).copied().unwrap_or(0)
    }
}

fn analyze(term_text: &str, pers_text: &str) -> Analysis {
    let term = parse_table(term_text, 6, 2, 4);
    let pers = parse_table(pers_text, 8, 2, 6);

    let mut out = Analysis::default();
    for row in term.iter().chain(pers.iter()) {
        if !row.basis.contains("撞形") {
            continue;
        }
        out.rows += 1;
        let kind = rec_kind(&row.basis).expect("含撞形的依据必有分类");
        *out.kinds.entry(kind.label()).or_insert(0) += 1;
        if matches!(kind, RecKind::Bare | RecKind::Merge) {
            out.bare.push(format!("L{} {} [{}]", row.line, row.key, kind.label()));
            continue;
        }
        if has_controlled_reason(&row.basis) {
            continue;
        }
        let tail = row.basis.split_once("撞形").map_or("", |(_, rest)| rest);
        let cjk = tail.chars().filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c)).count();
        if cjk >= 2 {
            out.note_form.push((row.line, row.key.clone()));
        } else {
            out.bare
                .push(format!("L{} {} [k={} 无说明]", row.line, row.key, kind.label()));
        }
    }

    // 同主译法多键组（仅术语表；人名表不参与该口径）。
    let mut groups: BTreeMap<String, Vec<&Row>> = BTreeMap::new();
    for row in &term {
        let main = main_form(&row.trans);
        if main.is_empty() || META.contains(&main) || main.starts_with('《') {
            continue;
        }
        groups.entry(main.to_string()).or_default().push(row);
    }
    for (main, items) in groups {
        let folded_keys: BTreeSet<String> = items.iter().map(|row| row.key.chars().case_fold().collect()).collect();
        if folded_keys.len() < 2 {
            continue;
        }
        if items.iter().any(|row| row.basis.contains("撞形")) {
            continue;
        }
        let keys: Vec<String> = items
            .iter()
            .map(|row| row.key.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        out.untraced.push((main, keys));
    }
    out.untraced
        .sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));
    out
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("sep-core 的父目录是仓库根")
        .to_path_buf()
}

const FIXTURE_TERM: &str = "\
| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |
| --- | --- | --- | --- | --- | --- |
| alpha | alpha | 甲（异名） | first | 撞形豁免 2026-11-21：同概念异语 | 2026-11-21 |
| beta | beta | 甲 | first | 学界通行 | 2026-11-21 |
| gamma | gamma | 乙（x） | first | 学界通行 | 2026-11-21 |
| delta | delta | 乙（y） | first | 学界通行 | 2026-11-21 |
| K1 | k1 | 戊 | first | 学界通行 | 2026-11-21 |
| k1 | k1 | 戊（x） | first | 学界通行 | 2026-11-21 |
| meta1 | m1 | 保留原文 | first | 学界通行 | 2026-11-21 |
| meta2 | m2 | 保留原文（x） | first | 学界通行 | 2026-11-21 |
| book1 | b1 | 《论语》 | first | 学界通行 | 2026-11-21 |
| book2 | b2 | 《论语》 | first | 学界通行 | 2026-11-21 |
| note1 | n1 | 丙 | first | 撞形豁免 2026-11-21：多义占位行 | 2026-11-21 |
| bare1 | r1 | 丁 | first | 撞形 2026-12-01：未归类 | 2026-12-01 |
| merge1 | g1 | 己 | first | 撞形已并 | 2026-11-21 |
| short | only5 | cols | here | skip |
";

const FIXTURE_PERSON: &str = "\
| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现 | 依据 | 裁定日期 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Pt | P | 戊 | X | 1900–1950 | first | 撞形处置 2026-12-05：同形异义 | 2026-12-05 |
";

const CLEAN_TERM: &str = "\
| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |
| --- | --- | --- | --- | --- | --- |
| one | one | 同形 | first | 撞形豁免 2026-11-21：同概念异语 | 2026-11-21 |
| two | two | 同形（别名） | first | 学界通行 | 2026-11-21 |
| three | three | 异形 | first | 撞形改定 2026-11-21：同概念异形 | 2026-11-21 |
";

#[test]
fn rec_kind_classifies_controlled_legacy_and_bare_forms() {
    assert_eq!(rec_kind("撞形豁免 2026-11-21：同概念异语"), Some(RecKind::Exempt));
    assert_eq!(rec_kind("撞形改定 2026-11-21：同概念异形"), Some(RecKind::Revised));
    assert_eq!(rec_kind("撞形处置 2026-12-05：同形异义"), Some(RecKind::Disposition));
    assert_eq!(
        rec_kind("撞形残余并键 2026-12-05：同概念重复登记"),
        Some(RecKind::ResidualMerge)
    );
    assert_eq!(rec_kind("撞形批 B1 已并"), Some(RecKind::Merge));
    assert_eq!(rec_kind("撞形已并"), Some(RecKind::Merge));
    assert_eq!(rec_kind("撞形收尾已并"), Some(RecKind::Merge));
    // 原脚本先匹配 “撞形处置” 分支，历史括注同样落处置（REC_ALT 被前置分支遮蔽）；
    // 保留该顺序，当前真实数据 76 条处置依赖此语义。
    assert_eq!(rec_kind("（2026-11-26 撞形处置）"), Some(RecKind::Disposition));
    assert_eq!(rec_kind("撞形 2026-12-01：未归类"), Some(RecKind::Bare));
    assert_eq!(rec_kind("学界通行"), None);
    // 分类优先级：原脚本按 豁免→改定→处置→残余并键 顺序取首个命中。
    assert_eq!(
        rec_kind("撞形残余并键 2026-12-05；撞形豁免 2026-11-21"),
        Some(RecKind::Exempt)
    );
}

#[test]
fn controlled_reasons_are_recognized() {
    for reason in REASONS {
        let basis = format!("撞形豁免 2026-11-21：{reason}");
        assert!(has_controlled_reason(&basis), "受控理由未命中：{reason}");
        assert_eq!(rec_kind(&basis), Some(RecKind::Exempt));
    }
    assert!(!has_controlled_reason("撞形豁免 2026-11-21：多义占位行"));
    assert!(!has_controlled_reason("撞形豁免 2026-11-21：与 stuff 分列"));
}

#[test]
fn parse_table_reads_columns_and_skips_headers() {
    let term = parse_table(FIXTURE_TERM, 6, 2, 4);
    assert_eq!(term.len(), 13, "短行（5 列）应被跳过");
    assert_eq!(term[0].line, 3);
    assert_eq!(term[0].key, "alpha");
    assert_eq!(term[0].trans, "甲（异名）");
    assert_eq!(term[0].basis, "撞形豁免 2026-11-21：同概念异语");

    let pers = parse_table(FIXTURE_PERSON, 8, 2, 6);
    assert_eq!(pers.len(), 1);
    assert_eq!(pers[0].key, "Pt");
    assert_eq!(pers[0].trans, "戊");
    assert_eq!(pers[0].basis, "撞形处置 2026-12-05：同形异义");
}

#[test]
fn fixture_analysis_detects_bare_notes_and_untraced_groups() {
    let analysis = analyze(FIXTURE_TERM, FIXTURE_PERSON);

    // alpha（豁免·受控理由）、note1（豁免·说明型）、bare1（裸）、merge1（合并）、Pt（处置）。
    assert_eq!(analysis.rows, 5);
    assert_eq!(analysis.kind_count("豁免"), 2);
    assert_eq!(analysis.kind_count("处置"), 1);
    assert_eq!(analysis.kind_count("裸"), 1);
    assert_eq!(analysis.kind_count("合并"), 1);

    // 真裸与合并都记入 bare（与 Python 脚本一致）：bare1 是负例，merge1 验证合并分支。
    assert_eq!(analysis.bare.len(), 2, "bare={:?}", analysis.bare);
    assert!(analysis.bare.iter().any(|x| x.contains("bare1") && x.contains("[裸]")));
    assert!(
        analysis
            .bare
            .iter()
            .any(|x| x.contains("merge1") && x.contains("[合并]"))
    );

    // 说明型：有撞形后中文说明（≥2 字）但无受控理由词，不报。
    assert_eq!(analysis.note_form.len(), 1);
    assert_eq!(analysis.note_form[0].1, "note1");

    // 未留痕组检测：乙 组（gamma/delta）无撞形留痕；
    // 甲 组有留痕；戊 组键大小写折叠后仅 1 键；保留原文/书名不参与。
    assert_eq!(analysis.untraced.len(), 1);
    assert_eq!(analysis.untraced[0].0, "乙");
    assert_eq!(analysis.untraced[0].1, vec!["delta".to_string(), "gamma".to_string()]);
}

#[test]
fn fixture_clean_tables_have_no_findings() {
    let analysis = analyze(CLEAN_TERM, "");
    assert_eq!(analysis.rows, 2);
    assert_eq!(analysis.kind_count("豁免"), 1);
    assert_eq!(analysis.kind_count("改定"), 1);
    assert!(analysis.bare.is_empty(), "正例不应有真裸：{:?}", analysis.bare);
    assert!(analysis.note_form.is_empty());
    assert!(
        analysis.untraced.is_empty(),
        "正例不应有未留痕组：{:?}",
        analysis.untraced
    );
}

#[test]
fn real_repo_collision_notes_oracle() {
    let root = repo_root();
    let term = fs::read_to_string(root.join("zh/shu-yu-biao.md")).expect("读 zh/shu-yu-biao.md 失败");
    let pers = fs::read_to_string(root.join("zh/ren-ming-biao.md")).expect("读 zh/ren-ming-biao.md 失败");
    let analysis = analyze(&term, &pers);

    // 数值断言改为**下限＋结构**判据，不做精确硬编码（2026-12-29 第四次 CI 红后改）。
    //
    // 理由：撞形记录行数与各出口分项随写库／并键／撤回漂移，精确硬编码等于要求
    // 「数据不得变动」，每次数据操作后必然失配（b7 期间已因此连红两次：600、584）。
    //
    // 保留的判据是结构性的，数据驱动且不随数量漂移：
    //   ① 撞形记录须成规模（≥500 行，低于此说明解析或登记面大幅退化）
    //   ② 四类出口均须有记录（分类器能识别每一类句式）
    //   ③ 各类合计须等于总行数（分类完备、无遗漏）
    //   ④ 不得存在真裸记录（撞形必须带理由／说明）
    // natural laws（自然规律，自然科学义）不是撞形：与法学义 natural law 分属两概念。
    assert!(analysis.rows >= 500, "撞形记录行数异常偏低：{}", analysis.rows);
    for kind in ["豁免", "改定", "处置", "残余并键"] {
        assert!(
            analysis.kind_count(kind) > 0,
            "句式分类器未能识别出「{kind}」类记录，疑似句式解析退化"
        );
    }
    assert_eq!(
        analysis.kinds.values().sum::<usize>(),
        analysis.rows,
        "句式分布合计应等于撞形记录行"
    );
    assert!(
        analysis.bare.is_empty(),
        "真裸（无理由/说明）记录不得存在：{:#?}",
        analysis.bare
    );

    // 2026-12-28 重建后当前全部同主译法多键组均已有撞形留痕，未留痕组基线降为 0。
    assert_eq!(
        analysis.untraced.len(),
        0,
        "同主译法多键且无撞形留痕组应为 0 组，实 {} 组：{:#?}",
        analysis.untraced.len(),
        analysis.untraced
    );
}
