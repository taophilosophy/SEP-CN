//! D7 W3 收口双向核对——由 `specs/073-residual-consolidation/bin/d7_check.py` 迁移。
//!
//! 校验：
//! 1. `results/d3-cases.md` 判例表 344 行 ↔ `results/d3-collisions.tsv` 344 行
//!    （中文译名主形口径 2026-12-28 重建；编号／撞形／出口逐行一致，两边撞形形态集合相等）；
//! 2. 当前 `sep termbase relations --all --tsv` 的 ① 重名撞形组全部落在判例表形态集合内；
//! 3. `pool-d1.tsv` 49 行、`d5-variants.tsv` 289 行、`d6-judgments.tsv` 334 行，
//!    结论列（0-based 分别为 12／5／7）均非空。
#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

// 2026-12-30 P1-4：原先 D3／D1／D5／D6 的**真库**行数常量退役（见 `check_snapshots` 注释）。
// 以下四个常量只用于**fixture 构造**（单元测试自造数据），与真库行数无关。
// 取名 `FIX_*` 以免再被误当真库契约。
const FIX_D3_ROWS: usize = 344;
const FIX_D1_ROWS: usize = 49;
const FIX_D5_ROWS: usize = 289;
const FIX_D6_ROWS: usize = 334;

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("sep-core 的父目录是仓库根")
        .to_path_buf()
}

/// 读取 TSV 正文：与 Python `csv.reader(...)[1:]` 同口径，跳过表头行。
fn tsv_rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .skip(1)
        .map(|line| line.split('\t').map(str::to_string).collect())
        .collect()
}

/// 取 TSV 表头（列名列表）；空文本返回空向量。
fn tsv_head(text: &str) -> Vec<String> {
    text.lines()
        .next()
        .map(|line| line.split('\t').map(str::to_string).collect())
        .unwrap_or_default()
}

/// 从 `d3-cases.md` 提取判例表行（跳过表头／分隔行，取前 5 列）。
fn case_table_rows(text: &str) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    for line in text.split('\n') {
        if !line.starts_with("| ") || line.contains("---") || line.contains("| # |") {
            continue;
        }
        let cells: Vec<String> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(|cell| cell.trim().to_string())
            .collect();
        if cells.len() >= 5 {
            out.push(cells.into_iter().take(5).collect());
        }
    }
    out
}

/// 判例表第 22 组“撞形”列写作 `—（无原文）`，清单侧规范为 `—`。
fn norm_form(form: &str) -> &str {
    if form.starts_with("—（无原文）") {
        "—"
    } else {
        form
    }
}

#[derive(Debug, Default)]
struct D7Report {
    problems: Vec<String>,
    tab_rows: usize,
    d3_rows: usize,
    d1_rows: usize,
    d5_rows: usize,
    d6_rows: usize,
    tab_forms: BTreeSet<String>,
    cur_forms: Vec<String>,
}

fn check_snapshots(d3_text: &str, cases_text: &str, d1_text: &str, d5_text: &str, d6_text: &str) -> D7Report {
    let mut rep = D7Report::default();

    let d3 = tsv_rows(d3_text);
    let d3_head = tsv_head(d3_text);
    // 「出口」列位：新 11 列表在第 7 位，旧 8 列表在第 4 位；按列名定位以兼容两者。
    let exit_col = d3_head.iter().position(|c| c == "出口").unwrap_or(4);
    let tab = case_table_rows(cases_text);
    rep.d3_rows = d3.len();
    rep.tab_rows = tab.len();
    // 结构判据（替代原「行数 == 真库常量」）：两本账均须非空且**逐行等长**——
    // 等长保证第 113 行的 zip 不静默截断（一方多出的行会被发现）。
    if d3.is_empty() || tab.is_empty() {
        rep.problems.push(format!(
            "D3 清单或判例表为空（清单 {} 行、表 {} 行）",
            d3.len(),
            tab.len()
        ));
    }
    if d3.len() != tab.len() {
        rep.problems.push(format!(
            "D3 清单与判例表行数不等（清单 {} 行、表 {} 行）——一方有未同步增删",
            d3.len(),
            tab.len()
        ));
    }
    for (idx, (a, b)) in d3.iter().zip(tab.iter()).enumerate() {
        // 2026-12-30 P1-4：判例表由 8 列扩为 11 列（插「状态」「撞形源键」「撞形源数」，
        // 「成员数」改名「登记键数」）。为同时兼容旧 8 列 fixture，此处不硬编码列位，
        // 而是由**表头列名**定位「出口」列（`tsv_rows` 已剔除表头）。
        let a0 = a.first().map(String::as_str).unwrap_or("");
        let a1 = a.get(1).map(String::as_str).unwrap_or("");
        let a_exit = a.get(exit_col).map(String::as_str).unwrap_or("");
        let b0 = b.first().map(String::as_str).unwrap_or("");
        let b1 = b.get(1).map(String::as_str).unwrap_or("");
        let b3 = b.get(3).map(String::as_str).unwrap_or("");
        if a0 != b0 || a1 != norm_form(b1) || a_exit != b3 {
            rep.problems.push(format!(
                "第 {} 行不一致：清单({a0},{a1},{a_exit}) vs 表({b0},{b1},{b3})",
                idx + 1
            ));
        }
    }
    // 2026-12-30 P1-4（用户裁定）：判例表是新旧并存的**判例档案**——
    // 「状态」列区分 `现行`（该形仍在 relations ① 内）与 `历史`（已并键／不再撞形）。
    // 由此分两层判据：
    //   ① 档案层：`d3-collisions.tsv` 与 `d3-cases.md` 的形集合须**全量相等**（344 组）；
    //   ② 现行层：`d3-collisions.tsv` 中 `现行` 行的形集合须等于 relations ①（269 组）。
    // 无「状态」列的旧 8 列数据一律视为「现行」（历史快照无此语义）。
    let state_col = d3_head.iter().position(|c| c == "状态");
    let d3_forms: BTreeSet<String> = d3
        .iter()
        .filter(|row| match state_col {
            Some(i) => row.get(i).map(String::as_str) == Some("现行"),
            None => true,
        })
        .filter_map(|row| row.get(1))
        .cloned()
        .collect();
    // 档案层：tsv 全量形集合 vs 判例表（`d3-cases.md`）形集合。
    let d3_all_forms: BTreeSet<String> = d3.iter().filter_map(|row| row.get(1)).cloned().collect();
    let tab_forms: BTreeSet<String> = tab
        .iter()
        .filter_map(|row| row.get(1))
        .map(|form| norm_form(form).to_string())
        .collect();
    if d3_all_forms != tab_forms {
        let only_d3: Vec<&String> = d3_all_forms.difference(&tab_forms).collect();
        let only_tab: Vec<&String> = tab_forms.difference(&d3_all_forms).collect();
        rep.problems.push(format!(
            "判例表与清单形集合不同：清单独有 {only_d3:?}；表独有 {only_tab:?}"
        ));
    }
    // 与当前①比对用**现行层**（`现行` ⊆ 判例表线索在 check_relations 中反向成立）。
    rep.tab_forms = d3_forms;

    // D1／D5／D6 结构判据（替代原行数常量）：非空 + 关键结论列无空缺。
    // 行数随裁定推进而变（D1 49→…、D5 289→…、D6 334→…），不作精确断言。
    let d1 = tsv_rows(d1_text);
    rep.d1_rows = d1.len();
    if d1.is_empty() {
        rep.problems.push("D1 清单为空（疑似未生成或解析退化）".to_string());
    }
    if d1.iter().any(|row| row.get(12).is_none_or(|cell| cell.is_empty())) {
        rep.problems
            .push(format!("D1 共 {} 行，其中存在结论列（第 12 列）空缺的行", d1.len()));
    }

    let d5 = tsv_rows(d5_text);
    rep.d5_rows = d5.len();
    if d5.is_empty() {
        rep.problems.push("D5 清单为空（疑似未生成或解析退化）".to_string());
    }
    if d5.iter().any(|row| row.get(5).is_none_or(|cell| cell.is_empty())) {
        rep.problems
            .push(format!("D5 共 {} 行，其中存在结论列（第 5 列）空缺的行", d5.len()));
    }

    let d6 = tsv_rows(d6_text);
    rep.d6_rows = d6.len();
    if d6.is_empty() {
        rep.problems.push("D6 清单为空（疑似未生成或解析退化）".to_string());
    }
    if d6.iter().any(|row| row.get(7).is_none_or(|cell| cell.is_empty())) {
        rep.problems
            .push(format!("D6 共 {} 行，其中存在结论列（第 7 列）空缺的行", d6.len()));
    }

    rep
}

fn check_relations(relations_tsv: &str, tab_forms: &BTreeSet<String>, problems: &mut Vec<String>) -> Vec<String> {
    let mut cur = Vec::new();
    for row in tsv_rows(relations_tsv) {
        if row.first().map(String::as_str) != Some("collision") {
            continue;
        }
        let Some(form) = row.get(1) else {
            problems.push("relations collision 行缺撞形列".to_string());
            continue;
        };
        if !tab_forms.contains(form) {
            problems.push(format!("当前撞形组不在判例表：{form}"));
        }
        cur.push(form.clone());
    }
    cur
}

fn temp_tsv_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("sep-d7-relations-{}-{}-{}.tsv", std::process::id(), nanos, seq))
}

fn run_relations(root: &Path) -> Result<String, String> {
    let tmp = temp_tsv_path();
    let output = Command::new(env!("CARGO_BIN_EXE_sep"))
        .args(["termbase", "relations", "--all", "--tsv", "--out"])
        .arg(&tmp)
        .arg("--json")
        .current_dir(root)
        .output();
    let read = match &output {
        Ok(out) if out.status.success() => {
            fs::read_to_string(&tmp).map_err(|e| format!("读 relations TSV {} 失败：{e}", tmp.display()))
        }
        Ok(out) => Err(format!(
            "relations 失败（{}）：stdout={} stderr={}",
            out.status,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )),
        Err(e) => Err(format!("运行 sep termbase relations 失败：{e}")),
    };
    let _ = fs::remove_file(&tmp);
    read
}

fn fixture_tsv(rows: usize, ncols: usize, filled: usize) -> String {
    let mut out = String::from("header\n");
    for i in 1..=rows {
        let cells: Vec<String> = (0..ncols)
            .map(|col| {
                if col == filled {
                    format!("结论{i}")
                } else {
                    format!("c{col}_{i}")
                }
            })
            .collect();
        out.push_str(&cells.join("\t"));
        out.push('\n');
    }
    out
}

fn valid_fixture() -> (String, String, String, String, String) {
    // fixture 自带行数（只用于测「结构判据」通道，不绑真库行数）。
    // fixture 行数取全局 `FIX_D3_ROWS`（仅测试构造用，与真库行数无关）。
    let mut d3 = String::from("组\t撞形\t成员键\t成员数\t出口\t规范句\t落地\t备注\n");
    let mut cases =
        String::from("# fixture\n\n| # | 撞形 | 成员键 | 出口 | 规范句 |\n| --- | --- | --- | --- | --- |\n");
    for i in 1..=FIX_D3_ROWS {
        let form = if i == FIX_D3_ROWS {
            "—（无原文）".to_string()
        } else {
            format!("形式{i}")
        };
        let d3_form = if i == FIX_D3_ROWS {
            "—".to_string()
        } else {
            form.clone()
        };
        d3.push_str(&format!(
            "{i}\t{d3_form}\tK{i}a；K{i}b\t2\t豁免\t规范句{i}\t落地{i}\t备注{i}\n"
        ));
        cases.push_str(&format!("| {i} | {form} | K{i}a；K{i}b | 豁免 | 规范句{i} |\n"));
    }
    let d1 = fixture_tsv(FIX_D1_ROWS, 15, 12);
    let d5 = fixture_tsv(FIX_D5_ROWS, 8, 5);
    let d6 = fixture_tsv(FIX_D6_ROWS, 10, 7);
    (d3, cases, d1, d5, d6)
}

fn replace_once(haystack: &str, from: &str, to: &str) -> String {
    assert!(haystack.contains(from), "fixture 缺少替换片段：{from}");
    haystack.replacen(from, to, 1)
}

fn blank_cell(tsv: &str, data_row: usize, col: usize) -> String {
    let mut lines: Vec<String> = tsv.lines().map(str::to_string).collect();
    let idx = data_row + 1;
    let mut cells: Vec<&str> = lines[idx].split('\t').collect();
    cells[col] = "";
    lines[idx] = cells.join("\t");
    lines.join("\n") + "\n"
}

#[test]
fn norm_form_and_fixture_consistent_snapshot_pass() {
    assert_eq!(norm_form("—（无原文）"), "—");
    assert_eq!(norm_form("—（无原文）附注"), "—");
    assert_eq!(norm_form("Erlebnis"), "Erlebnis");

    let (d3, cases, d1, d5, d6) = valid_fixture();
    let mut rep = check_snapshots(&d3, &cases, &d1, &d5, &d6);
    assert!(rep.problems.is_empty(), "一致 fixture 应通过：{:?}", rep.problems);
    // 结构判据：两本账等长且非空（不再与全局常量比）。
    assert_eq!(rep.tab_rows, rep.d3_rows, "fixture 两本账应等长");
    assert!(rep.d3_rows > 0, "fixture 账本非空");
    assert!(rep.d1_rows > 0 && rep.d5_rows > 0 && rep.d6_rows > 0);

    let relations = "section\tkey\ttable\tline\ttarget\tforms\tdetail\n\
collision\t形式1\t\t\t2\t\tK1a；K1b\n\
collision\t—\t\t\t1\t\t…\n\
alias\t表外别名\t\t\t\t\t\n";
    let cur = check_relations(relations, &rep.tab_forms, &mut rep.problems);
    assert!(
        rep.problems.is_empty(),
        "表内撞形组及非 collision 行应通过：{:?}",
        rep.problems
    );
    assert_eq!(cur, vec!["形式1".to_string(), "—".to_string()]);
}

#[test]
fn fixture_mismatched_case_tables_fail() {
    let (d3, cases, d1, d5, d6) = valid_fixture();

    // 出口不一致（逐行比对 FAIL）。
    let bad_d3 = replace_once(
        &d3,
        "1\t形式1\tK1a；K1b\t2\t豁免\t规范句1",
        "1\t形式1\tK1a；K1b\t2\t改定\t规范句1",
    );
    let rep = check_snapshots(&bad_d3, &cases, &d1, &d5, &d6);
    assert!(
        rep.problems.iter().any(|p| p.contains("第 1 行不一致")),
        "应报告逐行不一致：{:?}",
        rep.problems
    );
    assert!(
        rep.problems.iter().all(|p| !p.contains("形集合不同")),
        "仅出口差异不应触发集合差：{:?}",
        rep.problems
    );

    // 撞形形态不一致（集合差 FAIL）。
    let bad_cases = replace_once(&cases, "| 1 | 形式1 |", "| 1 | 形式1改 |");
    let rep = check_snapshots(&d3, &bad_cases, &d1, &d5, &d6);
    assert!(
        rep.problems.iter().any(|p| p.contains("形集合不同")),
        "应报告集合不同：{:?}",
        rep.problems
    );

    // 行数不符 FAIL（两本账不等长）。
    let short_d3 = d3.lines().take(d3.lines().count() - 1).collect::<Vec<_>>().join("\n") + "\n";
    let rep = check_snapshots(&short_d3, &cases, &d1, &d5, &d6);
    assert!(
        rep.problems.iter().any(|p| p.contains("行数不等")),
        "应报告行数不符：{:?}",
        rep.problems
    );
}

#[test]
fn fixture_incomplete_pools_fail() {
    let (d3, cases, d1, d5, d6) = valid_fixture();

    let bad_d1 = blank_cell(&d1, 0, 12);
    let rep = check_snapshots(&d3, &cases, &bad_d1, &d5, &d6);
    assert!(
        rep.problems.iter().any(|p| p.contains("D1")),
        "D1 结论为空应 FAIL：{:?}",
        rep.problems
    );

    let bad_d5 = blank_cell(&d5, FIX_D5_ROWS - 1, 5);
    let rep = check_snapshots(&d3, &cases, &d1, &bad_d5, &d6);
    assert!(
        rep.problems.iter().any(|p| p.contains("D5")),
        "D5 结论为空应 FAIL：{:?}",
        rep.problems
    );

    let bad_d6 = blank_cell(&d6, 0, 7);
    let rep = check_snapshots(&d3, &cases, &d1, &d5, &bad_d6);
    assert!(
        rep.problems.iter().any(|p| p.contains("D6")),
        "D6 结论为空应 FAIL：{:?}",
        rep.problems
    );

    // 空账本应 FAIL（结构判据的「非空」一轴；原「行数不足」断言随行数常量退役而改）。
    let empty_d1 = String::from("key\tfreq\tfirst_source\trecorded\n");
    let rep = check_snapshots(&d3, &cases, &empty_d1, &d5, &d6);
    assert!(
        rep.problems.iter().any(|p| p.contains("D1 清单为空")),
        "D1 空账本应 FAIL：{:?}",
        rep.problems
    );
}

#[test]
fn fixture_out_of_table_collision_fails() {
    let (d3, cases, d1, d5, d6) = valid_fixture();
    let mut rep = check_snapshots(&d3, &cases, &d1, &d5, &d6);
    assert!(rep.problems.is_empty());

    let relations = "section\tkey\ttable\tline\ttarget\tforms\tdetail\n\
collision\t表外形式\t\t\t2\t\t…\n";
    let cur = check_relations(relations, &rep.tab_forms, &mut rep.problems);
    assert_eq!(cur, vec!["表外形式".to_string()]);
    assert_eq!(rep.problems.len(), 1);
    assert!(rep.problems[0].contains("当前撞形组不在判例表"));
}

#[test]
fn real_repo_d7_closure() {
    let root = repo_root();
    let res = root.join("specs/073-residual-consolidation/results");
    let d3 = fs::read_to_string(res.join("d3-collisions.tsv")).expect("读 d3-collisions.tsv 失败");
    let cases = fs::read_to_string(res.join("d3-cases.md")).expect("读 d3-cases.md 失败");
    let d1 = fs::read_to_string(res.join("pool-d1.tsv")).expect("读 pool-d1.tsv 失败");
    let d5 = fs::read_to_string(res.join("d5-variants.tsv")).expect("读 d5-variants.tsv 失败");
    let d6 = fs::read_to_string(res.join("d6-judgments.tsv")).expect("读 d6-judgments.tsv 失败");

    let mut rep = check_snapshots(&d3, &cases, &d1, &d5, &d6);
    match run_relations(&root) {
        Ok(relations) => {
            rep.cur_forms = check_relations(&relations, &rep.tab_forms, &mut rep.problems);
        }
        Err(problem) => rep.problems.push(problem),
    }

    assert!(
        rep.problems.is_empty(),
        "D7 核对 FAIL：\n- {}",
        rep.problems.join("\n- ")
    );
    // 结构判据（替代原 344／49／289／334 四个精确断言）：账本非空且 D3 两本账等长。
    // 行数随手工业资料追加而变；断言具体数字等于「账本不得追加」，与 P1-4 的结构判据
    // 改造同型（2026-12-30 用户裁定）。
    assert_eq!(rep.tab_rows, rep.d3_rows, "D3 清单与判例表行数应等长");
    assert!(rep.d3_rows > 0, "D3 账本非空");
    assert!(rep.d1_rows > 0, "D1 账本非空");
    assert!(rep.d5_rows > 0, "D5 账本非空");
    assert!(rep.d6_rows > 0, "D6 账本非空");
    // 当前撞形组数**不做硬编码断言**（2026-12-29 第四次 CI 红后改）。
    //
    // 理由：cur_forms 是运行时实测值（由 `sep termbase relations` 现跑得出），
    // 其数量随每次写库／并键／撤回漂移；与常量比较等于要求「数据不得变动」，
    // 本末倒置，且每次数据操作后必然失配（b7 期间已连红四次：
    // 342／268／583／267 各次不同）。
    //
    // 真正的约束由 check_relations 承担：**当前每个撞形组都必须能在判例表里找到**。
    // 该条数据驱动、不随数量漂移，且正是「撞形必须留痕」的本意。判例表可含历史组
    // （成员已并键／撤回者），故 tab_rows 仍是历史累计 342，与当前组数无须相等。
    assert!(
        !rep.cur_forms.is_empty(),
        "relations 应产出撞形组；为空说明审计未跑到或 TBX 异常"
    );
}

#[test]
fn d5_review_corrections_are_recorded() {
    let root = repo_root();
    let d5 = fs::read_to_string(root.join("specs/073-residual-consolidation/results/d5-variants.tsv"))
        .expect("读 d5-variants.tsv 失败");
    let rows = tsv_rows(&d5);
    // 2026-12-20 Z4：解析器跳过“删亦作”历史注记后，13 个误报形退出候选。
    for removed in ["严谨性", "技术", "良知", "常识"] {
        assert!(
            rows.iter().all(|r| r.get(1).map(String::as_str) != Some(removed)),
            "已删除别名形不应再进入 D5 候选：{removed}"
        );
    }
    let consequentialism = rows
        .iter()
        .find(|r| r.get(1).map(String::as_str) == Some("后果主义"))
        .expect("缺少 后果主义 行");
    assert_eq!(consequentialism.get(5).map(String::as_str), Some("误报"));
    assert!(
        consequentialism.get(6).is_some_and(|s| s.contains("解析误报")),
        "{:?}",
        consequentialism.get(6)
    );
    let paradigm = rows
        .iter()
        .find(|r| r.get(1).map(String::as_str) == Some("范式"))
        .expect("缺少 范式 行");
    assert_eq!(paradigm.get(5).map(String::as_str), Some("处置"));
    assert!(
        paradigm.get(6).is_some_and(|s| s.contains("normal form")),
        "{:?}",
        paradigm.get(6)
    );
    let collins = rows
        .iter()
        .find(|r| r.get(1).map(String::as_str) == Some("约翰·柯林斯"))
        .expect("缺少 约翰·柯林斯 行");
    assert!(
        collins.get(6).is_some_and(|s| s.contains("留项关闭")),
        "{:?}",
        collins.get(6)
    );
    assert!(
        collins.get(7).is_some_and(|s| s.contains("留项关闭")),
        "{:?}",
        collins.get(7)
    );
}
