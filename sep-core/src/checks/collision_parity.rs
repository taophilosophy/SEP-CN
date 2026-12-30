//! `collision-parity` 门禁：撞形留痕两套事实源一致性（ADR-0144 决策 2 配套，P0-2）。
//!
//! 两套事实源：
//!   ① 登记册 basis 列（TBX `source_ref`，渲染进 `zh/shu-yu-biao.md`／`zh/ren-ming-biao.md`），
//!      由 `sep check terms` 与写库预检 `i_c_writeplan.js` 的 H2 读取；
//!   ② 判例表 `results/d3-collisions.tsv`，由 `d7_closure` 读取。
//!
//! 两源长期不一致（2026-12-30 实测 344 组中仅 88 组全成员带留痕）。用户当日裁定
//! 「先补齐存量再开门禁」，`bin/p02_apply_blank.js` 已补齐 180 个真无痕宿主；本门禁
//! 是补齐的终验，也是今后新增撞形组的防漏检查。
//!
//! 判据（结构，不绑数值）：
//!   1. 判例表每组每个成员键（剥离 `[术语 Lxxxx]`／`[人名 Lxxxx]` 标注）须在 terms.tbx
//!      或 persons.tbx 定位到宿主（键本身或别名）；
//!   2. 该宿主 `source_ref` 须含撞形表达：新规范句式／旧变体句式／语义等效描述，
//!      三者任一；别名以宿主留痕为准（用户裁定「宿主键带即算」）。
//!
//! 判例表缺失或为空即硬错误（不以“没看见”代“合规”）——它是本门禁的唯一组清单来源。
//! 只读：不改 TBX、不写判例表。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

/// 判例表位置（073 任务期路径；收口后如需迁移，与 `d7_closure` 同批改）。
const D3_PATH: &str = "specs/073-residual-consolidation/results/d3-collisions.tsv";

static REC_NEW: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"撞形(?:豁免|改定|处置|残余并键)").expect("REC_NEW 正则合法"));
static REC_OLD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:（|，|,)\s*\d{4}-\d{2}-\d{2}\)?\s*撞形处置|撞形(?:批\s*B\d\s*已[并与]|[^，。；|]{0,6}已并)")
        .expect("REC_OLD 正则合法")
});
static SEM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        "同形异|同名异|同概念异|同语异|异人|同人异键|同人异|同著作异|见同键行|按条目语境|不合并|\
         保留原文|保留英文|保留拉丁|保留梵文|保留希伯来|异书|异域|异角色|异源",
    )
    .expect("SEM 正则合法")
});
static LREF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\s*(?:术语|人名)\s*L\d+\s*\]").expect("LREF 正则合法"));

fn fail(msg: String) -> Envelope {
    Envelope::new("check.collision-parity", EXIT_DATA_ERROR)
        .with_errors(vec![Diagnostic::error("collision-parity", msg)])
}

/// 键(lower) → (宿主键, source_ref)；别名归宿主。同名跨表时 terms 优先。
fn collect_hosts(text: &str, out: &mut BTreeMap<String, (String, String)>, is_persons: bool) {
    for chunk in text.split("<conceptEntry").skip(1) {
        let key = match chunk
            .split("<descrip type=\"key\">")
            .nth(1)
            .and_then(|r| r.split("</descrip>").next())
        {
            Some(k) => k.trim().to_string(),
            None => continue,
        };
        let src = chunk
            .split("<descrip type=\"source\">")
            .nth(1)
            .and_then(|r| r.split("</descrip>").next())
            .unwrap_or("")
            .to_string();
        let lower = key.to_lowercase();
        if is_persons && out.contains_key(&lower) {
            // terms 优先：人名表同名不覆盖
        } else {
            out.entry(lower.clone()).or_insert_with(|| (key.clone(), src.clone()));
        }
        let mut rest = chunk;
        while let Some(at) = rest.find("<descrip type=\"alias\">") {
            let tail = &rest[at + "<descrip type=\"alias\">".len()..];
            let Some(close) = tail.find("</descrip>") else { break };
            for one in tail[..close].split('；').map(str::trim) {
                if one.is_empty() {
                    continue;
                }
                let al = one.to_lowercase();
                if out.contains_key(&al) {
                    continue;
                }
                out.insert(al, (key.clone(), src.clone()));
            }
            rest = &tail[close..];
        }
    }
}

fn expressed(src: &str) -> bool {
    REC_NEW.is_match(src) || REC_OLD.is_match(src) || SEM.is_match(src)
}

pub fn run(root: &Path) -> Envelope {
    let mut hosts = BTreeMap::new();
    for (file, is_persons) in [
        ("baseline/termbase/terms.tbx", false),
        ("baseline/termbase/persons.tbx", true),
    ] {
        let text = match fs::read_to_string(root.join(file)) {
            Ok(t) => t,
            Err(e) => return fail(format!("读 {file} 失败：{e}")),
        };
        collect_hosts(&text, &mut hosts, is_persons);
    }
    if hosts.is_empty() {
        return fail("两表合并后无一键，拒绝空集假绿".to_string());
    }

    let text = match fs::read_to_string(root.join(D3_PATH)) {
        Ok(t) => t,
        Err(e) => return fail(format!("判例表缺失（本门禁的唯一组清单来源）：{D3_PATH}: {e}")),
    };
    let mut lines = text.lines();
    let cols: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    let (Some(i_g), Some(i_m)) = (
        cols.iter().position(|c| *c == "组"),
        cols.iter().position(|c| *c == "成员键"),
    ) else {
        return fail(format!("判例表缺「组」或「成员键」列：{}", cols.join("|")));
    };

    let mut groups = 0usize;
    let mut members = 0usize;
    let mut absent: Vec<String> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    let mut malformed: Vec<String> = Vec::new();
    for (line_no, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let cells: Vec<&str> = line.split('\t').collect();
        if cells.len() <= i_g.max(i_m) {
            malformed.push(format!("第 {} 行列数不足", line_no + 1));
            continue;
        }
        groups += 1;
        let group = cells[i_g].trim();
        let mut seen = std::collections::BTreeSet::new();
        for member in cells[i_m].split(['；', ';']).map(str::trim).filter(|x| !x.is_empty()) {
            let clean = LREF.replace_all(member, "").trim().to_lowercase();
            let Some((host, src)) = hosts.get(&clean) else {
                absent.push(format!("组 {group}：{member}"));
                continue;
            };
            if !seen.insert(host.clone()) {
                continue;
            }
            members += 1;
            if !expressed(src) {
                missing.push(format!("组 {group}：{host}"));
            }
        }
    }
    if !malformed.is_empty() {
        return fail(format!("判例表存在截断／错位行：{}", malformed.join("；")));
    }
    if groups == 0 {
        return fail("判例表无数据行".to_string());
    }

    let mut errors = Vec::new();
    if !absent.is_empty() {
        errors.extend(absent.iter().map(|a| {
            Diagnostic::error(
                "E_PARITY_MEMBER_ABSENT",
                format!("判例表成员键在两表均不可定位（键或别名皆无）：{a}"),
            )
        }));
    }
    if !missing.is_empty() {
        errors.extend(missing.iter().map(|m| {
            Diagnostic::error(
                "E_PARITY_NOTE_MISSING",
                format!("判例表所列组的宿主 basis 缺撞形表达（两源不一致）：{m}"),
            )
        }));
    }

    let code = if errors.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("check.collision-parity", code)
        .with_errors(errors)
        .with_data(json!({
            "groups": groups,
            "host_keys": members,
            "absent": absent.len(),
            "note_missing": missing.len(),
            "source": D3_PATH,
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expressed_accepts_three_sentence_families() {
        // 新规范句式
        assert!(expressed("撞形豁免 2026-12-28：同概念异语，不合并"));
        assert!(expressed("撞形处置 2026-12-28：同形异义"));
        assert!(expressed("撞形改定 2026-12-28：改定"));
        assert!(expressed("撞形残余并键 2026-12-28：残余"));

        // 旧变体句式
        assert!(expressed("（2026-11-21 撞形处置）"));
        assert!(expressed("撞形批 B1 已并"));
        assert!(expressed("撞形已并至既有键"));

        // 语义等效描述（未用规范句式）
        assert!(expressed("同名异人，保留英文原名"));
        assert!(expressed("同形异书：龙树《中论》与徐干《中论》"));
        assert!(expressed("与龙树《中论》同译名异书，见同键行"));
        assert!(expressed("按条目语境区分，不合并"));

        // 纯译名依据：不算已表达
        assert!(!expressed("学界通行（心灵哲学）；Tavily 核证 2026-12-10"));
        assert!(!expressed("权威译本（商务印书馆，2007）"));
        assert!(!expressed(""));
    }

    #[test]
    fn lref_stripped_before_lookup() {
        let clean = LREF.replace_all("relationalism[术语 L8723]", "").trim().to_lowercase();
        assert_eq!(clean, "relationalism");
        let clean2 = LREF.replace_all("Wilkinson[人名 L900]", "").trim().to_lowercase();
        assert_eq!(clean2, "wilkinson");
    }

    #[test]
    fn collect_hosts_maps_alias_to_host() {
        let text = "<conceptEntry id=\"x\">\
            <descrip type=\"key\">sensory experience</descrip>\
            <descrip type=\"alias\">sense experience；sensory experiences</descrip>\
            <descrip type=\"source\">撞形豁免 2026-12-28：同概念异语，不合并</descrip>\
            </conceptEntry>";
        let mut out = BTreeMap::new();
        collect_hosts(text, &mut out, false);
        for k in ["sensory experience", "sense experience", "sensory experiences"] {
            let (host, src) = out.get(k).unwrap_or_else(|| panic!("缺 {k}"));
            assert_eq!(host, "sensory experience");
            assert!(src.contains("撞形豁免"));
        }
    }

    #[test]
    fn missing_case_table_is_hard_error() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-parity-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("baseline/termbase")).expect("建目录");
        fs::write(
            root.join("baseline/termbase/terms.tbx"),
            "<conceptEntry id=\"a\"><descrip type=\"key\">k</descrip></conceptEntry>",
        )
        .expect("写 terms");
        fs::write(root.join("baseline/termbase/persons.tbx"), "").expect("写 persons");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "判例表缺失须硬错误：{env:?}");
    }
}
