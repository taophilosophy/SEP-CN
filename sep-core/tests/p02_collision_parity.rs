//! P0-2 两套撞形事实源 parity（ADR-0144 决策 2 的配套机检，2026-12-30 用户裁定）。
//!
//! 背景：撞形留痕有两个事实源——
//!   ① 登记册 basis 列（`zh/shu-yu-biao.md`／`zh/ren-ming-biao.md`，由 TBX `source_ref` 渲染），
//!      由 `tests/term_collision_notes.rs` 与 `i_c_writeplan.js` 的 H2 读取；
//!   ② 判例表 `specs/073-residual-consolidation/results/d3-collisions.tsv`，
//!      由 `tests/d7_closure.rs` 读取。
//! 两边曾长期不一致（2026-12-30 实测：344 组中仅 88 组全成员带同组规范句，256 组欠账、
//! 其中 37 个成员键在旧口径下被判「不在库」而实为人名表条目）。当日本体已按用户裁定
//! 「先补齐存量再开门禁」把 180 个真无痕宿主 basis 补齐（`bin/p02_apply_blank.js`），
//! 本测试是该补齐的**终验**，也是今后新增撞形组的防漏门禁。
//!
//! 判据（结构，不绑数值）：
//!   1. 判例表每组的**每个成员键**（剥离 `[术语 Lxxxx]`／`[人名 Lxxxx]` 行号标注后），
//!      都能在 terms.tbx 或 persons.tbx 定位到宿主记录（键本身或别名）；
//!   2. 该宿主记录的 `source_ref` 含撞形表达——新规范句式（`撞形{豁免|改定|处置|残余并键}`）、
//!      旧变体句式（`(YYYY-MM-DD 撞形处置)`／`撞形批 Bx 已并`）或语义等效描述
//!      （「同形异…」「同名异…」「见同键行」「不合并」等）三者任一；
//!   3. 别名成员以其宿主键的留痕为准（用户 2026-12-30 裁定「宿主键带即算」）。
//!
//! 只读：不改 TBX、不写判例表。失败即报告组号与缺失成员，交人工判（不自动补）。
#![forbid(unsafe_code)]

use regex::Regex;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::LazyLock;

/// 新规范句式（判例表口径，`i_c_writeplan.js` H2 与 `term_collision_notes` 同源）。
static REC_NEW: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"撞形(?:豁免|改定|处置|残余并键)").expect("REC_NEW 正则合法"));
/// 旧变体句式（`（YYYY-MM-DD 撞形处置）`、`撞形批 B1 已并`、`撞形已并`）。
static REC_OLD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:（|，|,)\s*\d{4}-\d{2}-\d{2}\)?\s*撞形处置|撞形(?:批\s*B\d\s*已[并与]|[^，。；|]{0,6}已并)")
        .expect("REC_OLD 正则合法")
});
/// 语义等效描述：即使没采用规范句式，只要写清了撞形事实与处置即算已表达。
static SEM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        "同形异|同名异|同概念异|同语异|异人|同人异键|同人异|同著作异|见同键行|按条目语境|不合并|\
         保留原文|保留英文|保留拉丁|保留梵文|保留希伯来|异书|异域|异角色|异源",
    )
    .expect("SEM 正则合法")
});
/// 判例表成员键的行号标注（`relationalism[术语 L8723]`），比对前须剥离。
static LREF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\s*(?:术语|人名)\s*L\d+\s*\]").expect("LREF 正则合法"));

fn repo_root() -> PathBuf {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.pop();
    p
}

/// 从 TBX 文本抽 `键(lower) → (宿主键, source_ref)`，别名归宿主。
fn hosts(text: &str, out: &mut std::collections::BTreeMap<String, (String, String)>) {
    for chunk in text.split("<conceptEntry").skip(1) {
        let key = match chunk.split("<descrip type=\"key\">").nth(1) {
            Some(rest) => match rest.split("</descrip>").next() {
                Some(k) => k.trim(),
                None => continue,
            },
            None => continue,
        };
        let src = chunk
            .split("<descrip type=\"source\">")
            .nth(1)
            .and_then(|rest| rest.split("</descrip>").next())
            .unwrap_or("")
            .to_string();
        let lower = key.to_lowercase();
        out.entry(lower).or_insert_with(|| (key.to_string(), src.clone()));
        // 别名（`；` 分隔）也指向同一宿主
        let mut rest = chunk;
        while let Some(at) = rest.find("<descrip type=\"alias\">") {
            let tail = &rest[at + "<descrip type=\"alias\">".len()..];
            let Some(close) = tail.find("</descrip>") else { break };
            for one in tail[..close].split('；').map(str::trim) {
                if !one.is_empty() {
                    out.entry(one.to_lowercase())
                        .or_insert_with(|| (key.to_string(), src.clone()));
                }
            }
            rest = &tail[close..];
        }
    }
}

fn expressed(src: &str) -> bool {
    REC_NEW.is_match(src) || REC_OLD.is_match(src) || SEM.is_match(src)
}

#[test]
fn collision_notes_and_case_table_are_consistent() {
    let root = repo_root();
    let mut host_map = std::collections::BTreeMap::new();
    for f in ["baseline/termbase/terms.tbx", "baseline/termbase/persons.tbx"] {
        let text = fs::read_to_string(root.join(f)).unwrap_or_else(|e| panic!("读 {f} 失败：{e}"));
        hosts(&text, &mut host_map);
    }
    assert!(!host_map.is_empty(), "两表合并后无一键，疑似 TBX 解析退化");

    let d3 = fs::read_to_string(root.join("specs/073-residual-consolidation/results/d3-collisions.tsv"))
        .expect("读 d3-collisions.tsv 失败");
    let mut lines = d3.lines();
    let head = lines.next().unwrap_or("");
    let cols: Vec<&str> = head.split('\t').collect();
    let (i_g, i_m) = (
        cols.iter().position(|c| *c == "组").expect("判例表缺「组」列"),
        cols.iter().position(|c| *c == "成员键").expect("判例表缺「成员键」列"),
    );
    assert!(cols.len() >= 4, "判例表列数异常：{}", cols.len());

    let mut groups = 0usize;
    let mut members = 0usize;
    let mut missing: Vec<String> = Vec::new();
    let mut absent: Vec<String> = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let cells: Vec<&str> = line.split('\t').collect();
        if cells.len() <= i_g.max(i_m) {
            continue;
        }
        groups += 1;
        let group = cells[i_g].trim();
        let mut seen_hosts = BTreeSet::new();
        for member in cells[i_m].split(['；', ';']).map(str::trim).filter(|x| !x.is_empty()) {
            let clean = LREF.replace_all(member, "").trim().to_lowercase();
            let Some((host_key, src)) = host_map.get(&clean) else {
                absent.push(format!("组 {group}：{member}"));
                continue;
            };
            if !seen_hosts.insert(host_key.clone()) {
                continue; // 同组多别名归同一宿主，只算一次
            }
            members += 1;
            if !expressed(src) {
                missing.push(format!("组 {group}：{host_key}"));
            }
        }
    }
    assert!(groups > 0, "判例表无数据行");

    // 成员键必须在库（两表合并口径，别名归宿主）
    assert!(
        absent.is_empty(),
        "判例表 {} 个成员键在两表均不可定位（键或别名皆无）：\n{}",
        absent.len(),
        absent.join("\n")
    );
    // 双源 parity：每个宿主的 basis 须有撞形表达
    assert!(
        missing.is_empty(),
        "判例表 {} 组的宿主 basis 缺撞形表达（basis 留痕与判例表两源不一致）：\n{}",
        missing.len(),
        missing.join("\n")
    );
    assert!(members > 0, "无可定位的成员键");
}
