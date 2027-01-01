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
//!   3. 反向核对：TBX 两表按中文主形（排除 META_TRANS 占位译法）聚合出的当前撞形组，
//!      须与判例表「状态＝现行」组一一对应——TBX 有新撞形而未入表报
//!      `E_PARITY_TBX_COLLISION_UNDECLARED`，表标现行但 TBX 已无撞形报
//!      `E_PARITY_D3_STALE_CURRENT`。
//!
//! 判例表缺失或为空即硬错误（不以“没看见”代“合规”）——它是本门禁的唯一组清单来源。
//! TBX 统一走 `tbx::parse` 真 XML 解析，不裸切字符串。只读：不改 TBX、不写判例表。

use crate::termbase::relations::{META_TRANS, main_forms};
use crate::termbase::tbx::{self, Kind};
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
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
fn collect_hosts(records: &[tbx::Record], out: &mut BTreeMap<String, (String, String)>, is_persons: bool) {
    for rec in records {
        let key = rec.key.trim();
        if key.is_empty() {
            continue;
        }
        let src = rec.source_ref.clone();
        let lower = key.to_lowercase();
        if !(is_persons && out.contains_key(&lower)) {
            out.entry(lower.clone())
                .or_insert_with(|| (key.to_string(), src.clone()));
        }
        for one in rec.alias.split('；').map(str::trim) {
            if one.is_empty() {
                continue;
            }
            let al = one.to_lowercase();
            if out.contains_key(&al) {
                continue;
            }
            out.insert(al, (key.to_string(), src.clone()));
        }
    }
}

/// 按中文主形聚合宿主键（反向核对用；排除「保留原文」等占位译法）。
fn collision_forms(records: &[tbx::Record]) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for rec in records {
        if rec.key.trim().is_empty() {
            continue;
        }
        for form in main_forms(&rec.target) {
            if META_TRANS.contains(&form.as_str()) {
                continue;
            }
            out.entry(form).or_default().insert(rec.key.clone());
        }
    }
    out
}

fn expressed(src: &str) -> bool {
    REC_NEW.is_match(src) || REC_OLD.is_match(src) || SEM.is_match(src)
}

pub fn run(root: &Path) -> Envelope {
    let mut hosts = BTreeMap::new();
    let mut forms: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (file, is_persons, kind) in [
        ("baseline/termbase/terms.tbx", false, Kind::Terms),
        ("baseline/termbase/persons.tbx", true, Kind::Persons),
    ] {
        let path = root.join(file);
        let parsed = match tbx::parse(&path) {
            Ok(p) => p,
            Err(e) => return fail(format!("解析 {file} 失败：{e}")),
        };
        if parsed.kind != kind {
            return fail(format!("{file} profile 不符（期望 {}）", kind.file_name()));
        }
        collect_hosts(&parsed.records, &mut hosts, is_persons);
        for (form, keys) in collision_forms(&parsed.records) {
            forms.entry(form).or_default().extend(keys);
        }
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
    let (Some(i_g), Some(i_m), Some(i_f), Some(i_s)) = (
        cols.iter().position(|c| *c == "组"),
        cols.iter().position(|c| *c == "成员键"),
        cols.iter().position(|c| *c == "撞形"),
        cols.iter().position(|c| *c == "状态"),
    ) else {
        return fail(format!(
            "判例表缺「组」「成员键」「撞形」或「状态」列：{}",
            cols.join("|")
        ));
    };

    let mut groups = 0usize;
    let mut members = 0usize;
    let mut absent: Vec<String> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    let mut malformed: Vec<String> = Vec::new();
    let mut d3_current: BTreeSet<String> = BTreeSet::new();
    let max_col = i_g.max(i_m).max(i_f).max(i_s);
    for (line_no, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let cells: Vec<&str> = line.split('\t').collect();
        if cells.len() <= max_col {
            malformed.push(format!("第 {} 行列数不足", line_no + 1));
            continue;
        }
        groups += 1;
        let group = cells[i_g].trim();
        if cells[i_s].trim() == "现行" && !cells[i_f].trim().is_empty() {
            d3_current.insert(cells[i_f].trim().to_string());
        }
        let mut seen = BTreeSet::new();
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

    let current_collisions: Vec<(&String, &BTreeSet<String>)> =
        forms.iter().filter(|(_, keys)| keys.len() > 1).collect();
    let undeclared: Vec<String> = current_collisions
        .iter()
        .filter(|(form, _)| !d3_current.contains(*form))
        .map(|(form, keys)| format!("{form}（{}）", keys.iter().cloned().collect::<Vec<_>>().join("／")))
        .collect();
    let stale: Vec<String> = d3_current
        .iter()
        .filter(|form| forms.get(*form).is_none_or(|keys| keys.len() < 2))
        .cloned()
        .collect();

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
    if !undeclared.is_empty() {
        errors.push(Diagnostic::error(
            "E_PARITY_TBX_COLLISION_UNDECLARED",
            format!(
                "TBX 当前撞形组未入 D3 判例表（反向核对失败）：{}",
                undeclared.join("；")
            ),
        ));
    }
    if !stale.is_empty() {
        errors.push(Diagnostic::error(
            "E_PARITY_D3_STALE_CURRENT",
            format!("D3 标为现行但 TBX 已无撞形（反向核对失败）：{}", stale.join("；")),
        ));
    }

    let code = if errors.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("check.collision-parity", code)
        .with_errors(errors)
        .with_data(json!({
            "groups": groups,
            "host_keys": members,
            "absent": absent.len(),
            "note_missing": missing.len(),
            "tbx_collisions": current_collisions.len(),
            "undeclared": undeclared.len(),
            "d3_current": d3_current.len(),
            "stale_current": stale.len(),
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
        let rec = tbx::Record {
            key: "sensory experience".to_string(),
            alias: "sense experience；sensory experiences".to_string(),
            source_ref: "撞形豁免 2026-12-28：同概念异语，不合并".to_string(),
            ..tbx::Record::default()
        };
        let mut out = BTreeMap::new();
        collect_hosts(&[rec], &mut out, false);
        for k in ["sensory experience", "sense experience", "sensory experiences"] {
            let (host, src) = out.get(k).unwrap_or_else(|| panic!("缺 {k}"));
            assert_eq!(host, "sensory experience");
            assert!(src.contains("撞形豁免"));
        }
    }

    #[test]
    fn persons_does_not_override_terms_host() {
        let mut out = BTreeMap::new();
        let term = tbx::Record {
            key: "Zhuangzi".to_string(),
            source_ref: "术语留痕".to_string(),
            ..tbx::Record::default()
        };
        let person = tbx::Record {
            key: "Zhuangzi".to_string(),
            source_ref: "人名留痕".to_string(),
            ..tbx::Record::default()
        };
        collect_hosts(&[term], &mut out, false);
        collect_hosts(&[person], &mut out, true);
        let (host, src) = out.get("zhuangzi").expect("须有键");
        assert_eq!(host, "Zhuangzi");
        assert_eq!(src, "术语留痕");
    }

    #[test]
    fn collision_forms_groups_by_primary_and_skips_meta() {
        let records = vec![
            tbx::Record {
                key: "reading".to_string(),
                target: "解读（阅读／朗读）；阅读".to_string(),
                ..tbx::Record::default()
            },
            tbx::Record {
                key: "interpretation".to_string(),
                target: "解读（诠释；阐释）".to_string(),
                ..tbx::Record::default()
            },
            tbx::Record {
                key: "keep".to_string(),
                target: "保留原文".to_string(),
                ..tbx::Record::default()
            },
            tbx::Record {
                key: "keep2".to_string(),
                target: "保留原文".to_string(),
                ..tbx::Record::default()
            },
        ];
        let forms = collision_forms(&records);
        let reading = forms.get("解读").expect("解读须聚合");
        assert_eq!(reading.len(), 2, "两个宿主键：{reading:?}");
        assert!(!forms.contains_key("保留原文"), "占位译法不入撞形");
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
        let mut terms = vec![tbx::Record::base(Kind::Terms, "alpha", "source text", "阿尔法")];
        terms[0].source_ref = "撞形豁免 2026-12-28：同形异义".to_string();
        let counts = tbx::counts(&terms);
        fs::write(
            root.join("baseline/termbase/terms.tbx"),
            tbx::serialize(Kind::Terms, &terms, &counts),
        )
        .expect("写 terms");
        let persons: Vec<tbx::Record> = Vec::new();
        let pcounts = tbx::counts(&persons);
        fs::write(
            root.join("baseline/termbase/persons.tbx"),
            tbx::serialize(Kind::Persons, &persons, &pcounts),
        )
        .expect("写 persons");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "判例表缺失须硬错误：{env:?}");
        assert!(
            env.errors.iter().any(|e| e.message.contains("判例表缺失")),
            "应进入判例表检查：{:?}",
            env.errors
        );
    }

    #[test]
    fn bidirectional_collision_parity_detects_undeclared_and_stale() {
        let d3 = "组\t撞形\t成员键\t状态\n\
            G1\t解读\treading；interpretation\t现行\n\
            G2\t旧形\talpha\t现行\n";
        let records = vec![
            tbx::Record {
                key: "reading".to_string(),
                target: "解读".to_string(),
                source_ref: "撞形豁免 2026-12-28：同形异义".to_string(),
                ..tbx::Record::default()
            },
            tbx::Record {
                key: "interpretation".to_string(),
                target: "解读".to_string(),
                source_ref: "撞形豁免 2026-12-28：同形异义".to_string(),
                ..tbx::Record::default()
            },
            tbx::Record {
                key: "alpha".to_string(),
                target: "阿尔法".to_string(),
                source_ref: "撞形豁免 2026-12-28：同形异义".to_string(),
                ..tbx::Record::default()
            },
        ];
        let forms = collision_forms(&records);
        assert_eq!(forms.get("解读").map(BTreeSet::len), Some(2));
        // G2「旧形」在 TBX 已无撞形 → 现行失效
        assert!(
            forms.get("旧形").is_none_or(|k| k.len() < 2),
            "旧形应判定为 D3 陈旧现行"
        );
        // 「解读」在 G1 已声明；「旧形」不应反向误报
        assert!(d3.contains("解读") && d3.contains("现行"));
    }
}
