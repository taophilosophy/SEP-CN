use crate::checks::standards::{std_base, std_tokens};
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Clone)]
struct Hit {
    code: String,
    name: String,
    ok: bool,
    detail: String,
}

#[derive(Debug, Serialize)]
struct Report {
    nodes: usize,
    total: usize,
    passed: usize,
    failed: usize,
    results: Vec<Hit>,
}

const TYPES: [&str; 4] = ["pipe", "stage", "review", "format"];
const SIGNOFF: [&str; 3] = ["sg-01", "sg-02", "sg-03"];
const STAGE_STATUS: [&str; 5] = ["accepted", "registered", "active", "reserved", "retired"];
const CAMPAIGN_STATUS: [&str; 3] = ["registered", "active", "retired"];
const MARK_STATUS: [&str; 2] = ["live", "retired"];

#[derive(Debug, PartialEq, Eq)]
struct StageCounts {
    stages: usize,
    active: usize,
    reserved: usize,
    campaigns: usize,
    marks: usize,
    smap: usize,
}

/// 从登记册 `revision` 自描述文本解析阶段轨基数（单一事实源，不另手抄阈值）。
fn self_described_counts(reg: &Value) -> Result<StageCounts, String> {
    let rev = s(reg, "revision");
    let stage_re =
        Regex::new(r"stages\s+([0-9]+)\s*[（(]\s*([0-9]+)\s*实项\s*[＋+]\s*([0-9]+)\s*预留\s*[）)]").unwrap();
    let cap = stage_re
        .captures(&rev)
        .ok_or_else(|| format!("登记册 revision 缺自描述阶段轨基数：{rev}"))?;
    let num = |idx: usize| -> Result<usize, String> {
        cap.get(idx)
            .and_then(|m| m.as_str().parse::<usize>().ok())
            .ok_or_else(|| format!("登记册 revision 自描述基数非法：{rev}"))
    };
    let stages = num(1)?;
    let active = num(2)?;
    let reserved = num(3)?;
    let count = |name: &str| -> Result<usize, String> {
        let re = Regex::new(&format!(r"\b{}\s+([0-9]+)", regex::escape(name))).unwrap();
        re.captures(&rev)
            .and_then(|c| c.get(1))
            .and_then(|m| m.as_str().parse::<usize>().ok())
            .ok_or_else(|| format!("登记册 revision 缺 {name} 自描述基数：{rev}"))
    };
    Ok(StageCounts {
        stages,
        active,
        reserved,
        campaigns: count("campaigns")?,
        marks: count("marks")?,
        smap: count("state_stage_map")?,
    })
}

/// 阶段轨基数与登记册自描述是否一致；返回问题列表（空＝一致）。
fn cardinality_problems(reg: &Value) -> Vec<String> {
    let stages = arr(reg, "stages");
    let campaigns = arr(reg, "campaigns");
    let marks = arr(reg, "marks");
    let smap = obj(reg, "state_stage_map");
    let reserved = stages.iter().filter(|x| s(x, "status") == "reserved").count();
    let active = stages.len().saturating_sub(reserved);
    match self_described_counts(reg) {
        Ok(d) => {
            if stages.len() != d.stages
                || active != d.active
                || reserved != d.reserved
                || campaigns.len() != d.campaigns
                || marks.len() != d.marks
                || smap.len() != d.smap
            {
                vec![format!(
                    "阶段轨基数与自描述不符：实际 {}/{}/{}/{}（实项 {}/预留 {}），自描述 {}/{}/{}/{}（实项 {}/预留 {}）",
                    stages.len(),
                    campaigns.len(),
                    marks.len(),
                    smap.len(),
                    active,
                    reserved,
                    d.stages,
                    d.campaigns,
                    d.marks,
                    d.smap,
                    d.active,
                    d.reserved
                )]
            } else {
                Vec::new()
            }
        }
        Err(e) => vec![e],
    }
}

/// 从 segments 的预留号段与现行顶层阶段号派生预留阶段号集合。
fn expected_reserved_stage_ids(reg: &Value) -> Result<HashSet<String>, String> {
    let stages = arr(reg, "stages");
    let range_re = Regex::new(r"^(?:ex|tr|rv|sg)-([0-9]+)\s*至\s*(?:ex|tr|rv|sg)-([0-9]+)$").unwrap();
    let mut out = HashSet::new();
    for (idx, seg) in arr(reg, "segments").iter().enumerate() {
        let major = idx + 1;
        let reserved = s(seg, "reserved");
        let cap = range_re
            .captures(&reserved)
            .ok_or_else(|| format!("segment {} 预留号段不可解析：{reserved}", s(seg, "abbr")))?;
        let end: usize = cap[2]
            .parse()
            .map_err(|e| format!("segment {} 预留号段终点非法：{e}", s(seg, "abbr")))?;
        let prefix = format!("{major}.");
        let mut max_active = 0usize;
        for st in stages {
            if s(st, "status") == "reserved" {
                continue;
            }
            let id = s(st, "id");
            let Some(rest) = id.strip_prefix(&prefix) else {
                continue;
            };
            if rest.contains('.') {
                continue;
            }
            if let Ok(k) = rest.parse::<usize>()
                && k > max_active
            {
                max_active = k;
            }
        }
        for k in (max_active + 1)..=end {
            out.insert(format!("{major}.{k}"));
        }
    }
    Ok(out)
}

/// ex 节点寄居：阶段名与节点名同源（登记册单一事实源），核对逐条在对应阶段且不误入他阶段。
fn ex_lodging_bad(reg: &Value) -> Vec<String> {
    let stages = arr(reg, "stages");
    let mut bad = Vec::new();
    for n in arr(reg, "nodes") {
        let nid = s(n, "identifier");
        if !nid.starts_with("ex-") {
            continue;
        }
        let nname = s(n, "name");
        let targets: Vec<&Value> = stages.iter().filter(|st| s(st, "name") == nname).collect();
        if targets.is_empty() {
            bad.push(format!("{nid} 无同名阶段（{nname}）"));
            continue;
        }
        for st in targets {
            if !arr(st, "nodes").iter().any(|x| x.as_str() == Some(nid.as_str())) {
                bad.push(format!("{nid} 不在 {}", s(st, "id")));
            }
        }
        for st in stages {
            if s(st, "name") != nname && arr(st, "nodes").iter().any(|x| x.as_str() == Some(nid.as_str())) {
                bad.push(format!("{nid} 误入 {}", s(st, "id")));
            }
        }
    }
    bad
}

fn load_json(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{} 不可读：{e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} 解析失败：{e}", path.display()))
}

fn s(v: &Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or_default().to_string()
}

fn arr<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key)
        .and_then(|x| x.as_array())
        .map(|a| a.as_slice())
        .unwrap_or(&[])
}

fn obj<'a>(v: &'a Value, key: &str) -> &'a serde_json::Map<String, Value> {
    v.get(key).and_then(|x| x.as_object()).unwrap_or_else(|| {
        static EMPTY: std::sync::OnceLock<serde_json::Map<String, Value>> = std::sync::OnceLock::new();
        EMPTY.get_or_init(serde_json::Map::new)
    })
}

fn spec_dir_exists(root: &Path, id: &str) -> bool {
    if !id.starts_with("specs/") {
        return false;
    }
    let m = Regex::new(r"^specs/([0-9]{3})$").unwrap();
    if let Some(c) = m.captures(id) {
        let prefix = c.get(1).unwrap().as_str();
        let Ok(entries) = fs::read_dir(root.join("specs")) else {
            return false;
        };
        return entries.flatten().any(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.starts_with(&format!("{prefix}-")) && e.path().is_dir()
        });
    }
    root.join(id).is_dir()
}

fn carrier_ok(root: &Path, pipe: &Value, name: &str) -> (bool, String) {
    let carriers = obj(pipe, "criteria_carrier");
    if let Some(c) = carriers.get(name) {
        let kind = s(c, "kind");
        match kind.as_str() {
            "axis" => {
                let host = s(c, "of");
                let path = root.join("tools").join(format!("{host}.py"));
                if !path.exists() {
                    return (false, format!("轴宿主 tools/{host}.py 不存在"));
                }
                let src = fs::read_to_string(&path).unwrap_or_default();
                let rule = s(c, "rule");
                let ok = !rule.is_empty() && src.contains(&rule);
                (ok, format!("{host}#{rule}"))
            }
            "external" => {
                let cfg = s(c, "config");
                let wf = s(c, "workflow");
                let mut miss = Vec::new();
                for x in [cfg.as_str(), wf.as_str()] {
                    if !x.is_empty() && !root.join(x).exists() {
                        miss.push(x.to_string());
                    }
                }
                (miss.is_empty(), format!("external:{cfg}{wf}"))
            }
            "manual" => (true, "manual".to_string()),
            "aggregate" => {
                let host = s(c, "of");
                // 显式 carrier（Rust 聚合门等）；ADR-0126 后不再回退 tools/<host>.py。
                let carrier = s(c, "carrier");
                if carrier.is_empty() {
                    return (false, format!("aggregate:{host} 缺 carrier"));
                }
                if carrier.split(['/', '\\']).any(|p| p == "..") {
                    return (false, format!("aggregate:{host}（carrier 越界）"));
                }
                (root.join(&carrier).exists(), format!("aggregate:{host}"))
            }
            // Rust 承载体（073-A3.1）：Python 对件删除后，判据由 sep-core 源码承接；
            // 路径须在仓内且存在（命令面由 check --list-gates 另校验）。
            "rust" => {
                let rel = s(c, "path");
                if rel.is_empty() || rel.split(['/', '\\']).any(|p| p == "..") {
                    return (false, "rust:path 缺失或越界".to_string());
                }
                (root.join(&rel).is_file(), format!("rust:{rel}"))
            }
            _ => (false, format!("未知 carrier kind={kind}")),
        }
    } else {
        (false, format!("{name} 未在 criteria_carrier 登记承载体"))
    }
}

pub fn run(root: &Path) -> Envelope {
    let pipe_path = root.join("rules").join("pipeline.json");
    let pipe = match load_json(&pipe_path) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.stages", 2).with_errors(vec![Diagnostic::error("E_INPUT", e)]);
        }
    };
    let hits = evaluate(root, &pipe);
    finish(hits, arr(&pipe, "nodes").len())
}

/// S1–S7＋阶段轨；拆出以便反例测试注入改动后的 pipeline／naming。
fn evaluate(root: &Path, pipe: &Value) -> Vec<Hit> {
    let mut hits = evaluate_structure(root, pipe);
    match load_json(&root.join("rules").join("naming.json")) {
        Ok(reg) => evaluate_registry(root, pipe, &reg, &mut hits),
        Err(e) => hits.push(Hit {
            code: "S7".into(),
            name: "登记表自洽".into(),
            ok: false,
            detail: e,
        }),
    }
    hits
}

fn evaluate_structure(root: &Path, pipe: &Value) -> Vec<Hit> {
    let mut hits: Vec<Hit> = Vec::new();
    let mut rec = |code: &str, name: &str, ok: bool, detail: String| {
        hits.push(Hit {
            code: code.into(),
            name: name.into(),
            ok,
            detail,
        });
    };

    let nodes = arr(pipe, "nodes");
    let by: HashMap<String, &Value> = nodes.iter().map(|n| (s(n, "id"), n)).collect();
    let ids: HashSet<String> = by.keys().cloned().collect();
    let mand: HashSet<String> = arr(pipe.get("mandatory_minimum").unwrap_or(&Value::Null), "nodes")
        .iter()
        .map(|v| v.as_str().unwrap_or_default().to_string())
        .collect();
    let owner: HashMap<String, Vec<String>> = obj(pipe, "criteria_owner")
        .iter()
        .filter(|(k, _)| k.as_str() != "note")
        .map(|(k, v)| {
            (
                k.clone(),
                v.as_array()
                    .map(|a| a.iter().map(|x| x.as_str().unwrap_or_default().to_string()).collect())
                    .unwrap_or_default(),
            )
        })
        .collect();

    // S1
    let heads: Vec<String> = by
        .iter()
        .filter(|(_, n)| n.get("prev").is_none_or(|v| v.is_null()))
        .map(|(k, _)| k.clone())
        .collect();
    let prevs: HashSet<String> = nodes
        .iter()
        .filter_map(|n| n.get("prev").and_then(|v| v.as_str()).map(|x| x.to_string()))
        .collect();
    let tails: Vec<String> = by.keys().filter(|k| !prevs.contains(*k)).cloned().collect();
    rec("S1", "链首唯一", heads.len() == 1, format!("链首={heads:?}"));
    rec("S1", "链尾唯一", tails.len() == 1, format!("链尾={tails:?}"));
    let mut cyc = false;
    for start in by.keys() {
        let mut path = HashSet::new();
        let mut cur = Some(start.clone());
        while let Some(c) = cur {
            if !path.insert(c.clone()) {
                cyc = true;
                break;
            }
            cur = by
                .get(&c)
                .and_then(|n| n.get("prev"))
                .and_then(|v| v.as_str())
                .map(|x| x.to_string());
            if cur.as_ref().is_some_and(|x| !ids.contains(x)) {
                break;
            }
        }
    }
    rec("S1", "无环", !cyc, if cyc { "有环".into() } else { "无".into() });
    let dangling: Vec<String> = nodes
        .iter()
        .filter_map(|n| {
            let p = n.get("prev").and_then(|v| v.as_str());
            p.filter(|x| !ids.contains(*x))
                .map(|x| format!("{}->{}", s(n, "id"), x))
        })
        .collect();
    rec("S1", "prev 无悬挂", dangling.is_empty(), format!("悬挂={dangling:?}"));

    // S2
    let mut hard: HashMap<String, Vec<String>> = HashMap::new();
    for n in nodes {
        if n.get("gate_owner").and_then(|v| v.as_bool()).unwrap_or(false) {
            for c in arr(n, "criteria").iter().filter_map(|x| x.as_str()) {
                hard.entry(c.to_string()).or_default().push(s(n, "id"));
            }
        }
    }
    let multi: Vec<String> = hard
        .iter()
        .filter(|(_, v)| v.len() > 1)
        .map(|(k, v)| format!("{k}:{v:?}"))
        .collect();
    rec("S2", "判据硬拦唯一", multi.is_empty(), format!("多挂={multi:?}"));
    let mut unreg = Vec::new();
    let mut back = Vec::new();
    for n in nodes {
        if !n.get("gate_owner").and_then(|v| v.as_bool()).unwrap_or(false) {
            continue;
        }
        for c in arr(n, "criteria").iter().filter_map(|x| x.as_str()) {
            if !owner.get(c).is_some_and(|v| v.contains(&s(n, "id"))) {
                unreg.push(format!("{}:{}", s(n, "id"), c));
            }
        }
    }
    for (g, ns) in &owner {
        for nid in ns {
            if !by
                .get(nid)
                .is_some_and(|n| arr(n, "criteria").iter().any(|x| x.as_str() == Some(g)))
            {
                back.push(format!("{g}->{nid}"));
            }
        }
    }
    rec("S2", "硬拦判据已登记", unreg.is_empty(), format!("未登记={unreg:?}"));
    rec("S2", "登记表反向完备", back.is_empty(), format!("悬挂={back:?}"));

    // S3
    rec(
        "S3",
        "强制集是节点子集",
        mand.is_subset(&ids),
        format!("越界={:?}", mand.difference(&ids).collect::<Vec<_>>()),
    );
    let signoff: HashSet<String> = SIGNOFF.iter().map(|x| x.to_string()).collect();
    rec(
        "S3",
        "终审三节点在强制集内",
        signoff.is_subset(&mand),
        format!("差集={:?}", signoff.difference(&mand).collect::<Vec<_>>()),
    );

    // S4
    let badtype: Vec<String> = nodes
        .iter()
        .filter(|n| !TYPES.contains(&s(n, "type").as_str()))
        .map(|n| s(n, "id"))
        .collect();
    rec("S4", "type 值域合法", badtype.is_empty(), format!("非法={badtype:?}"));
    let lax: Vec<String> = nodes
        .iter()
        .filter(|n| s(n, "type") == "review" && !mand.contains(&s(n, "id")))
        .map(|n| s(n, "id"))
        .collect();
    rec("S4", "review 必属强制", lax.is_empty(), format!("非强制={lax:?}"));

    // S5
    let mut dangling_carrier = Vec::new();
    let mut owner_keys: Vec<String> = owner.keys().cloned().collect();
    owner_keys.sort();
    for g in &owner_keys {
        let (ok, detail) = carrier_ok(root, pipe, g);
        if !ok {
            dangling_carrier.push(format!("{g}->{detail}"));
        }
    }
    rec(
        "S5",
        "判据承载体可解析",
        dangling_carrier.is_empty(),
        format!("悬挂={dangling_carrier:?}"),
    );
    let mut level_bad = Vec::new();
    let hard_gates: HashSet<String> = nodes
        .iter()
        .filter(|n| n.get("gate_owner").and_then(|v| v.as_bool()).unwrap_or(false))
        .flat_map(|n| {
            arr(n, "criteria")
                .iter()
                .filter_map(|x| x.as_str())
                .map(|x| x.to_string())
        })
        .collect();
    for g in &hard_gates {
        let c = obj(pipe, "criteria_carrier").get(g);
        let lvl = c.map(|v| s(v, "level")).unwrap_or_else(|| "hard".to_string());
        if lvl != "hard" {
            level_bad.push(format!("{g}（level={lvl}）"));
        }
    }
    rec(
        "S5",
        "硬拦判据不由告警级承载",
        level_bad.is_empty(),
        format!("不符={level_bad:?}"),
    );

    // S6
    let domains = obj(pipe, "criteria_domain");
    // 判据键覆盖 owner 与 carrier：承载体登记的判据同样必须登记 domain（不得漏检）。
    let mut criteria_keys: Vec<String> = owner_keys.clone();
    criteria_keys.extend(
        obj(pipe, "criteria_carrier")
            .keys()
            .filter(|k| k.as_str() != "note")
            .cloned(),
    );
    criteria_keys.sort();
    criteria_keys.dedup();
    let undeclared: Vec<String> = criteria_keys
        .iter()
        .filter(|g| g.as_str() != "note" && !domains.contains_key(*g))
        .cloned()
        .collect();
    rec(
        "S6",
        "判据对象域已登记",
        undeclared.is_empty(),
        format!("未登记={undeclared:?}"),
    );
    let mut class_bad = Vec::new();
    for n in nodes {
        let crit: Vec<&str> = arr(n, "criteria")
            .iter()
            .filter_map(|x| x.as_str())
            .filter(|x| !x.is_empty())
            .collect();
        if crit.is_empty() {
            continue;
        }
        let oc = n.get("object_class");
        if crit.len() > 1 && oc.is_none() {
            class_bad.push(format!("{}：多判据未声明 object_class", s(n, "id")));
            continue;
        }
        let ocs: HashSet<String> = match oc {
            Some(Value::String(x)) => [x.clone()].into_iter().collect(),
            Some(Value::Array(a)) => a.iter().filter_map(|x| x.as_str()).map(|x| x.to_string()).collect(),
            _ => HashSet::new(),
        };
        for g in &crit {
            let dom = domains.get(*g).and_then(|v| v.as_str()).unwrap_or_default();
            if !ocs.contains(dom) {
                class_bad.push(format!("{}：{g} 的 domain 不在 object_class", s(n, "id")));
            }
        }
    }
    rec(
        "S6",
        "节点对象类覆盖判据域",
        class_bad.is_empty(),
        format!("不符={class_bad:?}"),
    );
    let mut overload: Vec<String> = Vec::new();
    for n in nodes {
        let count = match n.get("object_class") {
            Some(Value::String(x)) if !x.is_empty() => 1,
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(|x| x.as_str())
                .filter(|x| !x.is_empty())
                .collect::<HashSet<_>>()
                .len(),
            _ => 0,
        };
        if count > 3 {
            overload.push(format!("{}={count}", s(n, "id")));
        }
    }
    // 提示级：≤3 为期望，超限如实计数展示（不阻断，故 ok 恒真）。
    rec("S6", "节点对象类未过载（提示，≤3）", true, format!("过载={overload:?}"));

    hits
}

fn evaluate_registry(root: &Path, pipe: &Value, reg: &Value, hits: &mut Vec<Hit>) {
    let mut rec = |code: &str, name: &str, ok: bool, detail: String| {
        hits.push(Hit {
            code: code.into(),
            name: name.into(),
            ok,
            detail,
        });
    };
    let nodes = arr(pipe, "nodes");
    let ids: HashSet<String> = nodes.iter().map(|n| s(n, "id")).collect();
    // 管线节点 id 必须唯一：HashMap 静默覆盖会掩盖重复节点（B-45）。
    let mut id_counts: HashMap<String, usize> = HashMap::new();
    for n in nodes {
        *id_counts.entry(s(n, "id")).or_default() += 1;
    }
    let mut dup_ids: Vec<String> = id_counts
        .into_iter()
        .filter(|(_, c)| *c > 1)
        .map(|(id, _)| id)
        .collect();
    dup_ids.sort();
    // S7：登记表自洽＋与管线一致
    let mut reg_errs = validate_naming(reg);
    let reg_ids: HashSet<String> = arr(reg, "nodes").iter().map(|n| s(n, "identifier")).collect();
    if reg_ids != ids {
        let missing: Vec<_> = ids.difference(&reg_ids).cloned().collect();
        let extra: Vec<_> = reg_ids.difference(&ids).cloned().collect();
        if !missing.is_empty() || !extra.is_empty() {
            reg_errs.push(format!("未登记={missing:?}；无对应={extra:?}"));
        }
    }
    rec(
        "S7",
        "登记表自洽",
        reg_errs.is_empty(),
        format!("违例={:?}", &reg_errs[..reg_errs.len().min(4)]),
    );
    rec(
        "S7",
        "登记表与管线一一对应",
        reg_ids == ids && dup_ids.is_empty(),
        if dup_ids.is_empty() {
            format!("登记 {} / 管线 {}", reg_ids.len(), ids.len())
        } else {
            format!("登记 {} / 管线 {}；管线重复={dup_ids:?}", reg_ids.len(), ids.len())
        },
    );
    let seg_prefix: HashMap<&str, Vec<&str>> = [("seg1", vec!["ex"]), ("seg2", vec!["tr"]), ("seg3", vec!["rv", "sg"])]
        .into_iter()
        .collect();
    let mut seg_bad = Vec::new();
    for n in nodes {
        let nid = s(n, "id");
        let prefix = nid.split('-').next().unwrap_or_default();
        let seg = s(n, "seg");
        if let Some(allow) = seg_prefix.get(seg.as_str())
            && !allow.contains(&prefix)
        {
            seg_bad.push(format!("{nid} 与 {seg} 不符"));
        }
    }
    rec(
        "S7",
        "号段与管线段一致",
        seg_bad.is_empty(),
        format!("不符={seg_bad:?}"),
    );
    let dup: Vec<String> = nodes
        .iter()
        .filter(|n| n.get("label").is_some() || n.get("name").is_some())
        .map(|n| s(n, "id"))
        .collect();
    rec("S7", "命名属性不在管线重复", dup.is_empty(), format!("重复={dup:?}"));
    // 历史节点名与任务状态
    let mut aliases: HashMap<String, String> = HashMap::new();
    for n in arr(reg, "nodes") {
        let ident = s(n, "identifier");
        aliases.insert(ident.clone(), ident.clone());
        aliases.insert(s(n, "name"), ident.clone());
        for a in arr(n, "aliases").iter().filter_map(|x| x.as_str()) {
            aliases.insert(a.to_string(), ident.clone());
        }
    }
    let mut unresolved = Vec::new();
    for v in journal_nodes(root) {
        if !aliases.contains_key(&v) {
            unresolved.push(v);
        }
    }
    rec(
        "S7",
        "历史节点名可归一",
        unresolved.is_empty(),
        format!("解析失败={unresolved:?}"),
    );
    let mut known_states: HashSet<String> = arr(reg, "non_node_states")
        .iter()
        .filter_map(|x| x.as_str())
        .map(|x| x.to_string())
        .collect();
    for n in arr(reg, "nodes") {
        if let Some(st) = n.get("state").and_then(|v| v.as_str()) {
            known_states.insert(st.to_string());
        }
    }
    for k in obj(reg, "state_aliases").keys() {
        known_states.insert(k.clone());
    }
    let stray: Vec<String> = task_states(root)
        .into_iter()
        .filter(|x| !known_states.contains(x))
        .collect();
    rec("S7", "任务状态名在词表内", stray.is_empty(), format!("游离={stray:?}"));

    stage_track(root, pipe, reg, hits);
}

fn finish(hits: Vec<Hit>, node_count: usize) -> Envelope {
    let fails = hits.iter().filter(|h| !h.ok).count();
    let report = Report {
        nodes: node_count,
        total: hits.len(),
        passed: hits.len() - fails,
        failed: fails,
        results: hits,
    };
    let exit = if fails == 0 { EXIT_OK } else { EXIT_VIOLATION };
    let mut envelope =
        Envelope::new("check.stages", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if fails > 0 {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_STAGES", format!("{fails} 项失败"))]);
    }
    envelope
}

fn validate_naming(reg: &Value) -> Vec<String> {
    let mut errs = Vec::new();
    if s(reg, "schema") != "sep-naming/v2" {
        errs.push("schema 非 v2".into());
    }
    let pat_id = Regex::new(r"^(ex|tr|rv|sg)-(0[1-9]|1[0-9])$").unwrap();
    let pat_name = Regex::new(r"^(extract|translate|review|signoff)\.[a-z][a-z0-9-]*$").unwrap();
    let pat_state = Regex::new(r"^(ex|tr|rv|sg)-(0[1-9]|1[0-9])_checked$").unwrap();
    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    let mut states = HashSet::new();
    let mut aliases: HashMap<String, String> = HashMap::new();
    let mut reserved = HashSet::new();
    let range_re = Regex::new(r"^(ex|tr|rv|sg)-(\d{2}) 至 (ex|tr|rv|sg)-(\d{2})$").unwrap();
    for seg in arr(reg, "segments") {
        let r = s(seg, "reserved");
        if let Some(c) = range_re.captures(&r) {
            let a: u32 = c.get(2).unwrap().as_str().parse().unwrap_or(0);
            let b: u32 = c.get(4).unwrap().as_str().parse().unwrap_or(0);
            for i in a..=b {
                reserved.insert(format!("{}-{:02}", &c[1], i));
            }
        } else {
            errs.push(format!("预留号段格式不可解析: {r}"));
        }
    }
    for n in arr(reg, "nodes") {
        let id = s(n, "identifier");
        if !pat_id.is_match(&id) {
            errs.push(format!("identifier 不合规: {id}"));
        }
        if !ids.insert(id.clone()) {
            errs.push(format!("identifier 重复: {id}"));
        }
        let name = s(n, "name");
        if !pat_name.is_match(&name) {
            errs.push(format!("name 不合规: {name}"));
        }
        if !names.insert(name.clone()) {
            errs.push(format!("name 重复: {name}"));
        }
        if s(n, "name_version").trim().is_empty() {
            errs.push(format!("name_version 为空: {id}"));
        }
        if s(n, "label").trim().is_empty() {
            errs.push(format!("label 为空: {id}"));
        }
        if let Some(st) = n.get("state").and_then(|v| v.as_str()) {
            if !pat_state.is_match(st) {
                errs.push(format!("state 不合规: {st}"));
            }
            if st != format!("{id}_checked") {
                errs.push(format!("state 与 id 不对应: {id} -> {st}"));
            }
            if !states.insert(st.to_string()) {
                errs.push(format!("state 重复: {st}"));
            }
        }
        for a in arr(n, "aliases").iter().filter_map(|x| x.as_str()) {
            if let Some(prev) = aliases.get(a)
                && prev != &id
            {
                errs.push(format!("alias 冲突: {a}"));
            }
            aliases.insert(a.to_string(), id.clone());
        }
    }
    if !ids.is_disjoint(&reserved) {
        errs.push("在用号占用预留号段".into());
    }
    for st in arr(reg, "non_node_states").iter().filter_map(|x| x.as_str()) {
        if states.contains(st) {
            errs.push(format!("非节点状态与节点状态重名: {st}"));
        }
    }
    for (old, target) in obj(reg, "state_aliases") {
        let t = target.as_str().unwrap_or_default();
        if !states.contains(t) {
            errs.push(format!("state_aliases 目标不存在: {old} → {t}"));
        }
        if states.contains(old) {
            errs.push(format!("state_aliases 旧名与现行状态重名: {old}"));
        }
    }
    for c in arr(reg, "revert_checkpoints").iter().filter_map(|x| x.as_str()) {
        if !ids.contains(c) {
            errs.push(format!("revert_checkpoints 含未知节点: {c}"));
        }
    }
    let stages = arr(reg, "stages");
    let campaigns = arr(reg, "campaigns");
    let marks = arr(reg, "marks");
    let smap = obj(reg, "state_stage_map");
    errs.extend(cardinality_problems(reg));
    let pat_stage = Regex::new(r"^[1-9]\.[0-9]{1,2}(\.[0-9]{1,2})?$").unwrap();
    let mut sids = HashSet::new();
    for st in stages {
        let sid = s(st, "id");
        if !pat_stage.is_match(&sid) {
            errs.push(format!("stage id 不合规: {sid}"));
        }
        if !sids.insert(sid.clone()) {
            errs.push(format!("stage id 重复: {sid}"));
        }
        if !STAGE_STATUS.contains(&s(st, "status").as_str()) {
            errs.push(format!("stage status 越界: {sid}"));
        }
    }
    let spec_id_re = Regex::new(r"^specs/[0-9]{3}$").unwrap();
    for c in campaigns {
        let cid = s(c, "identifier");
        if !spec_id_re.is_match(&cid) {
            errs.push(format!("campaign id 不合规: {cid}"));
        }
        if !CAMPAIGN_STATUS.contains(&s(c, "status").as_str()) {
            errs.push(format!("campaign status 越界: {cid}"));
        }
    }
    let mut prefixes = HashSet::new();
    for m in marks {
        let p = s(m, "prefix");
        if !prefixes.insert(p.clone()) {
            errs.push(format!("mark prefix 重复: {p}"));
        }
        if !MARK_STATUS.contains(&s(m, "status").as_str()) {
            errs.push(format!("mark status 越界: {p}"));
        }
    }
    let known: HashSet<String> = states
        .iter()
        .cloned()
        .chain(
            arr(reg, "non_node_states")
                .iter()
                .filter_map(|x| x.as_str())
                .map(|x| x.to_string()),
        )
        .collect();
    for (k, v) in smap {
        if !known.contains(k) {
            errs.push(format!("state_stage_map 键未知: {k}"));
        }
        if let Some(sid) = v.as_str()
            && !sids.contains(sid)
        {
            errs.push(format!("state_stage_map 值不存在: {k}->{sid}"));
        }
    }
    errs
}

fn walk_ext(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk_ext(&p, ext, out);
        } else if p.extension().is_some_and(|x| x == ext) {
            out.push(p);
        }
    }
}

fn journal_nodes(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    walk_ext(&root.join("journal"), "ndjson", &mut files);
    // 每个事件文件独立解析；集合语义与串行一致。
    let out: HashSet<String> = files
        .par_iter()
        .filter_map(|p| fs::read_to_string(p).ok())
        .flat_map_iter(|text| {
            text.lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .filter_map(|v| v.get("node").and_then(|x| x.as_str()).map(|n| n.to_string()))
                .collect::<Vec<_>>()
        })
        .collect();
    out.into_iter().collect()
}

fn task_states(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    walk_ext(&root.join("tasks"), "json", &mut files);
    let out: HashSet<String> = files
        .par_iter()
        .filter_map(|p| fs::read_to_string(p).ok())
        .filter_map(|text| serde_json::from_str::<Value>(&text).ok())
        .filter(|v| v.get("kind").and_then(|x| x.as_str()) == Some("retranslate"))
        .filter_map(|v| v.get("state").and_then(|x| x.as_str()).map(|s| s.to_string()))
        .collect();
    out.into_iter().collect()
}

/// ST5：marks 源文件零改写（工作树脏改即红；无 .git 时跳过）。
fn mark_git_bad(root: &Path, marks: &[Value]) -> Vec<String> {
    let mut bad = Vec::new();
    // worktree／submodule 的 .git 是文件而非目录；只看是否存在，交给 git 判定。
    if !root.join(".git").exists() {
        return bad;
    }
    for m in marks {
        let sources: Vec<String> = arr(m, "sources")
            .iter()
            .filter_map(|x| x.as_str())
            .filter(|sp| root.join(sp).exists())
            .map(|x| x.to_string())
            .collect();
        if sources.is_empty() {
            continue;
        }
        let out = match std::process::Command::new("git")
            .args(["status", "--porcelain", "--"])
            .args(&sources)
            .current_dir(root)
            .output()
        {
            Ok(o) => o,
            Err(e) => {
                bad.push(format!("{} 源文件状态无法检查（git 启动失败：{e}）", s(m, "prefix")));
                continue;
            }
        };
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let reason = if stderr.trim().is_empty() {
                out.status.to_string()
            } else {
                format!("{}：{}", out.status, stderr.trim())
            };
            bad.push(format!("{} 源文件状态检查失败（git {reason}）", s(m, "prefix")));
            continue;
        }
        if !String::from_utf8_lossy(&out.stdout).trim().is_empty() {
            bad.push(format!("{} 源文件有未提交改动", s(m, "prefix")));
        }
    }
    bad
}

fn stage_track(root: &Path, pipe: &Value, reg: &Value, hits: &mut Vec<Hit>) {
    let mut rec = |code: &str, name: &str, ok: bool, detail: String| {
        hits.push(Hit {
            code: code.into(),
            name: name.into(),
            ok,
            detail,
        });
    };
    let stages = arr(reg, "stages");
    let campaigns = arr(reg, "campaigns");
    let marks = arr(reg, "marks");
    let smap = obj(reg, "state_stage_map");
    let stage_set: HashSet<String> = stages.iter().map(|x| s(x, "id")).collect();
    let node_by: HashMap<String, &Value> = arr(pipe, "nodes").iter().map(|n| (s(n, "id"), n)).collect();
    let owner: HashMap<String, Vec<String>> = obj(pipe, "criteria_owner")
        .iter()
        .filter(|(k, _)| k.as_str() != "note")
        .map(|(k, v)| {
            (
                k.clone(),
                v.as_array()
                    .map(|a| a.iter().map(|x| x.as_str().unwrap_or_default().to_string()).collect())
                    .unwrap_or_default(),
            )
        })
        .collect();

    // ST1
    rec(
        "ST1",
        "schema 为 sep-naming/v2",
        s(reg, "schema") == "sep-naming/v2",
        s(reg, "schema"),
    );
    let card_problems = cardinality_problems(reg);
    rec(
        "ST1",
        "阶段轨基数 60／6／8／19",
        card_problems.is_empty(),
        if card_problems.is_empty() {
            format!("{}／{}／{}／{}", stages.len(), campaigns.len(), marks.len(), smap.len())
        } else {
            format!(
                "{}／{}／{}／{}；{}",
                stages.len(),
                campaigns.len(),
                marks.len(),
                smap.len(),
                card_problems.join("；")
            )
        },
    );
    let mut dup = Vec::new();
    let mut seen = HashSet::new();
    let mut bad_id = Vec::new();
    let stage_id_re = Regex::new(r"^[1-9]\.[0-9]{1,2}(\.[0-9]{1,2})?$").unwrap();
    for st in stages {
        let id = s(st, "id");
        if !seen.insert(id.clone()) {
            dup.push(id.clone());
        }
        if !stage_id_re.is_match(&id) {
            bad_id.push(id);
        }
    }
    rec(
        "ST1",
        "阶段号唯一且合正则",
        dup.is_empty() && bad_id.is_empty(),
        format!("重复={dup:?}；非法={bad_id:?}"),
    );
    let bad_status: Vec<String> = stages
        .iter()
        .filter(|x| !STAGE_STATUS.contains(&s(x, "status").as_str()))
        .map(|x| s(x, "id"))
        .collect();
    rec(
        "ST1",
        "阶段 status 在值域",
        bad_status.is_empty(),
        format!("越界={bad_status:?}"),
    );
    let bad_specs: Vec<String> = stages
        .iter()
        .filter(|x| {
            let sp = s(x, "specs");
            !sp.is_empty() && !spec_dir_exists(root, &sp)
        })
        .map(|x| s(x, "id"))
        .collect();
    rec(
        "ST1",
        "specs 落点存在",
        bad_specs.is_empty(),
        format!("缺={bad_specs:?}"),
    );
    let bad_parent: Vec<String> = stages
        .iter()
        .filter(|x| {
            let p = s(x, "parent");
            !p.is_empty() && !stage_set.contains(&p)
        })
        .map(|x| s(x, "id"))
        .collect();
    rec(
        "ST1",
        "parent 指向存在",
        bad_parent.is_empty(),
        format!("悬挂={bad_parent:?}"),
    );

    // ST2
    let mut seen_nodes: HashMap<String, usize> = HashMap::new();
    let mut bad_nodes = Vec::new();
    for st in stages {
        for nid in arr(st, "nodes").iter().filter_map(|x| x.as_str()) {
            if !node_by.contains_key(nid) {
                bad_nodes.push(format!("{}->{nid}", s(st, "id")));
            }
            *seen_nodes.entry(nid.to_string()).or_insert(0) += 1;
        }
    }
    let miss: Vec<String> = node_by
        .keys()
        .filter(|n| seen_nodes.get(*n).copied().unwrap_or(0) == 0)
        .cloned()
        .collect();
    let multi: Vec<String> = seen_nodes
        .iter()
        .filter(|(_, c)| **c > 1)
        .map(|(n, c)| format!("{n}:{c}"))
        .collect();
    rec(
        "ST2",
        "每节点恰属一个阶段",
        miss.is_empty() && multi.is_empty(),
        format!("未归属={miss:?}；多归属={multi:?}"),
    );
    rec(
        "ST2",
        "阶段引用节点存在",
        bad_nodes.is_empty(),
        format!("悬挂={bad_nodes:?}"),
    );

    // ST3
    let mut seg_bad = Vec::new();
    for st in stages {
        let sid = s(st, "id");
        if !sid.starts_with("2.") && !sid.starts_with("3.") && !sid.starts_with("4.") {
            continue;
        }
        let nodes = arr(st, "nodes");
        if s(st, "status") == "reserved" {
            if !nodes.is_empty() {
                seg_bad.push(format!("{sid}：预留却有节点"));
            }
            continue;
        }
        if nodes.len() != 1 {
            seg_bad.push(format!("{sid}：非预留须恰一节点"));
            continue;
        }
        let num: u32 = sid.split('.').nth(1).and_then(|x| x.parse().ok()).unwrap_or(0);
        let nnum: u32 = nodes[0]
            .as_str()
            .unwrap_or_default()
            .split('-')
            .nth(1)
            .and_then(|x| x.parse().ok())
            .unwrap_or(0);
        if num != nnum {
            seg_bad.push(format!("{sid}≠{}", nodes[0].as_str().unwrap_or_default()));
        }
    }
    rec(
        "ST3",
        "大段 2–4 子节号＝节点号",
        seg_bad.is_empty(),
        format!("不符={seg_bad:?}"),
    );

    // ST4
    let ex_bad = ex_lodging_bad(reg);
    rec(
        "ST4",
        "ex 寄居表逐条一致",
        ex_bad.is_empty(),
        format!("不符={ex_bad:?}"),
    );

    // ST5
    let mut mk_bad = Vec::new();
    let mut prefixes = HashSet::new();
    let campaign_ids: HashSet<String> = campaigns.iter().map(|x| s(x, "identifier")).collect();
    for m in marks {
        let p = s(m, "prefix");
        if !prefixes.insert(p.clone()) {
            mk_bad.push(format!("{p} 重复"));
        }
        if !MARK_STATUS.contains(&s(m, "status").as_str()) {
            mk_bad.push(format!("{p} status 越界"));
        }
        for a in arr(m, "attach").iter().filter_map(|x| x.as_str()) {
            if a == "*" || stage_set.contains(a) || campaign_ids.contains(a) {
                continue;
            }
            mk_bad.push(format!("{p} attach={a} 悬空"));
        }
        for (q, nid) in obj(m, "equivalent") {
            if !node_by.contains_key(nid.as_str().unwrap_or_default()) {
                mk_bad.push(format!("{p} equivalent {q} 悬空"));
            }
        }
    }
    rec("ST5", "marks 注册自洽", mk_bad.is_empty(), format!("不符={mk_bad:?}"));
    let mut camp_bad = Vec::new();
    let mut cids = HashSet::new();
    let camp_spec_re = Regex::new(r"^specs/[0-9]{3}$").unwrap();
    for c in campaigns {
        let cid = s(c, "identifier");
        if !cids.insert(cid.clone()) {
            camp_bad.push(format!("{cid} 重复"));
        }
        if !camp_spec_re.is_match(&cid) {
            camp_bad.push(format!("{cid} 形态非法"));
        } else if !spec_dir_exists(root, &cid) {
            camp_bad.push(format!("{cid} 目录不存在"));
        }
        if !CAMPAIGN_STATUS.contains(&s(c, "status").as_str()) {
            camp_bad.push(format!("{cid} status 越界"));
        }
        for sp in arr(c, "scope").iter().filter_map(|x| x.as_str()) {
            if !spec_dir_exists(root, sp) {
                camp_bad.push(format!("{cid} scope={sp} 悬空"));
            }
        }
    }
    rec(
        "ST5",
        "campaigns 注册自洽",
        camp_bad.is_empty(),
        format!("不符={camp_bad:?}"),
    );
    let mut src_bad = Vec::new();
    for m in marks {
        for sp in arr(m, "sources").iter().filter_map(|x| x.as_str()) {
            if !spec_dir_exists(root, sp) && !root.join(sp).exists() {
                src_bad.push(format!("{} source={sp}", s(m, "prefix")));
            }
        }
    }
    let git_bad = mark_git_bad(root, marks);
    let mark_ok = src_bad.is_empty() && git_bad.is_empty();
    rec(
        "ST5",
        "marks 源文件零改写",
        mark_ok,
        format!("不符={:?}", [src_bad, git_bad].concat()),
    );

    // ST6
    let mut free = Vec::new();
    for st in stages {
        if s(st, "status") == "reserved" || !arr(st, "nodes").is_empty() {
            continue;
        }
        let parent = s(st, "parent");
        let specs = s(st, "specs");
        if parent.is_empty() && (specs.is_empty() || !spec_dir_exists(root, &specs)) {
            free.push(s(st, "id"));
        }
    }
    rec("ST6", "非节点子节不游离", free.is_empty(), format!("游离={free:?}"));

    // ST7
    let reserved: HashSet<String> = stages
        .iter()
        .filter(|x| s(x, "status") == "reserved")
        .map(|x| s(x, "id"))
        .collect();
    let used: HashSet<String> = stages
        .iter()
        .filter(|x| s(x, "status") != "reserved")
        .map(|x| s(x, "id"))
        .collect();
    let expected_res = expected_reserved_stage_ids(reg);
    let expected: HashSet<String> = expected_res.clone().unwrap_or_default();
    let (reserved_ok, reserved_detail) = match &expected_res {
        Ok(_) => (
            reserved == expected,
            format!(
                "缺={:?}；多={:?}",
                expected.difference(&reserved).collect::<Vec<_>>(),
                reserved.difference(&expected).collect::<Vec<_>>()
            ),
        ),
        Err(e) => (false, e.clone()),
    };
    rec(
        "ST7",
        &format!("预留 {} 项在册", expected.len()),
        reserved_ok,
        reserved_detail,
    );
    rec(
        "ST7",
        "已用号与预留号不重叠",
        used.is_disjoint(&reserved),
        format!("重叠={:?}", used.intersection(&reserved).collect::<Vec<_>>()),
    );
    let retired: HashSet<String> = stages
        .iter()
        .filter(|x| s(x, "status") == "retired")
        .map(|x| s(x, "id"))
        .collect();
    rec(
        "ST7",
        "retired 号未复用",
        retired.is_disjoint(&used),
        format!("复用={:?}", retired.intersection(&used).collect::<Vec<_>>()),
    );

    // ST8
    let mut node_states = HashSet::new();
    for n in arr(reg, "nodes") {
        if let Some(st) = n.get("state").and_then(|x| x.as_str()) {
            node_states.insert(st.to_string());
        }
    }
    let expected_keys: HashSet<String> = node_states
        .into_iter()
        .chain(
            arr(reg, "non_node_states")
                .iter()
                .filter_map(|x| x.as_str())
                .map(|x| x.to_string()),
        )
        .collect();
    let mut map_bad = Vec::new();
    let keys: HashSet<String> = smap.keys().cloned().collect();
    if keys != expected_keys {
        map_bad.push("键集不符".to_string());
    }
    for (k, v) in smap {
        if let Some(sid) = v.as_str() {
            if !stage_set.contains(sid) {
                map_bad.push(format!("{k}->{sid} 阶段不存在"));
            }
        } else if k != "pending" {
            map_bad.push(format!("{k} 无阶段但非 pending"));
        }
    }
    rec(
        "ST8",
        "state→stage 映射完整",
        map_bad.is_empty(),
        format!("不符={map_bad:?}"),
    );
    let ban = match write_ban(root) {
        Ok(b) => b,
        Err(e) => vec![format!("错误：{e}")],
    };
    rec(
        "ST8",
        "tasks／journal 无阶段号写入",
        ban.is_empty(),
        format!("命中={ban:?}"),
    );

    // ST9
    let mut st_bad = Vec::new();
    for (c, owners) in &owner {
        let found: Vec<&Value> = stages
            .iter()
            .filter(|x| arr(x, "criteria").iter().any(|y| y.as_str() == Some(c)))
            .collect();
        if found.len() != 1 {
            st_bad.push(format!("{c} 出现 {} 次", found.len()));
            continue;
        }
        if !owners
            .iter()
            .any(|n| arr(found[0], "nodes").iter().any(|x| x.as_str() == Some(n)))
        {
            st_bad.push(format!("{c} 未落在 owner 节点阶段"));
        }
    }
    let extra: Vec<String> = stages
        .iter()
        .flat_map(|x| {
            arr(x, "criteria")
                .iter()
                .filter_map(|y| y.as_str())
                .map(|y| y.to_string())
        })
        .filter(|c| !owner.contains_key(c))
        .collect();
    rec(
        "ST9",
        "判据恰属一个阶段且与 owner 一致",
        st_bad.is_empty() && extra.is_empty(),
        format!("不符={st_bad:?}；未知={extra:?}"),
    );

    // ST10
    let retired_nodes: HashSet<String> = arr(reg, "nodes")
        .iter()
        .filter(|n| s(n, "status") == "retired")
        .map(|n| s(n, "identifier"))
        .collect();
    let mut ret_bad = Vec::new();
    for nid in &retired_nodes {
        if stages
            .iter()
            .any(|x| arr(x, "nodes").iter().any(|n| n.as_str() == Some(nid)))
        {
            ret_bad.push(format!("{nid} 仍归属阶段"));
        }
    }
    rec(
        "ST10",
        "退役节点与阶段号保留不复用",
        ret_bad.is_empty(),
        format!("不符={ret_bad:?}"),
    );

    // ST11
    let mut car_bad = Vec::new();
    for st in stages {
        for nid in arr(st, "nodes").iter().filter_map(|x| x.as_str()) {
            let Some(n) = node_by.get(nid) else { continue };
            if !n.get("gate_owner").and_then(|x| x.as_bool()).unwrap_or(false) {
                continue;
            }
            let owned: Vec<String> = owner
                .iter()
                .filter(|(_, ns)| ns.iter().any(|x| x == nid))
                .map(|(k, _)| k.clone())
                .collect();
            for c in &owned {
                if !arr(st, "criteria").iter().any(|x| x.as_str() == Some(c)) {
                    car_bad.push(format!("{} 缺判据 {c}", s(st, "id")));
                }
                let (ok, detail) = carrier_ok(root, pipe, c);
                if !ok {
                    car_bad.push(format!("{c}->{detail}"));
                }
            }
        }
    }
    rec(
        "ST11",
        "gate_owner 判据有可解析承载体",
        car_bad.is_empty(),
        format!("不符={car_bad:?}"),
    );

    // ST12
    let mut doc_bad = Vec::new();
    for st in stages {
        if s(st, "status") == "retired" {
            continue;
        }
        for f in ["id", "name", "label", "standard", "status"] {
            if s(st, f).trim().is_empty() {
                doc_bad.push(format!("{} 缺列 {f}", s(st, "id")));
            }
        }
        let std = s(st, "standard");
        if std.starts_with("不适用") {
            let inner = std.find('（').and_then(|a| std.rfind('）').map(|b| (a, b)));
            if inner.is_none_or(|(a, b)| b <= a + '（'.len_utf8()) {
                doc_bad.push(format!("{} 不适用缺理由", s(st, "id")));
            }
        }
    }
    rec(
        "ST12",
        "阶段六列有值或 N/A 附理由",
        doc_bad.is_empty(),
        format!("不符={doc_bad:?}"),
    );

    // ST13
    let std_keys = standard_keys(root);
    let mut std_bad = Vec::new();
    for item in stages.iter().chain(campaigns.iter()) {
        let txt = s(item, "standard");
        if txt.starts_with("不适用") || txt.starts_with("自身即") {
            continue;
        }
        for tok in std_tokens(&txt) {
            let base = std_base(&tok);
            if !std_keys.contains(&base) {
                std_bad.push(format!("{}:{base}", s(item, "id")));
            }
        }
    }
    rec(
        "ST13",
        "标准身份指向 standards.json",
        std_bad.is_empty(),
        format!("未登记={std_bad:?}"),
    );
    rec(
        "ST13",
        "条款落点 rules/10 在位",
        root.join("rules").join("10-standards-clauses.md").exists(),
        "rules/10".into(),
    );

    // ST14
    let mut scope_bad = Vec::new();
    if let Ok(entries) = fs::read_dir(root.join("rules")) {
        let hand = Regex::new(r"(?mi)^\s*applies_to\s*:").unwrap();
        let scope_file_re = Regex::new(r"^0\d-.*\.md$").unwrap();
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !scope_file_re.is_match(&name) {
                continue;
            }
            let text = fs::read_to_string(e.path()).unwrap_or_default();
            let head: String = text.lines().take(20).collect::<Vec<_>>().join("\n");
            if hand.is_match(&head) {
                scope_bad.push(format!("{name} 手写 applies_to"));
            }
        }
    }
    rec(
        "ST14",
        "作用域由 pipeline.json 派生",
        scope_bad.is_empty(),
        format!("不符={scope_bad:?}"),
    );
}

fn standard_keys(root: &Path) -> HashSet<String> {
    let mut keys = HashSet::new();
    if let Ok(v) = load_json(&root.join("rules").join("standards.json")) {
        for c in arr(&v, "cited") {
            for k in arr(c, "std_key").iter().filter_map(|x| x.as_str()) {
                keys.insert(std_base(k));
            }
            keys.insert(std_base(&s(c, "std")));
        }
    }
    keys
}

fn write_ban(root: &Path) -> Result<Vec<String>, String> {
    let stage_re = Regex::new(r"^[1-9]\.[0-9]{1,2}(\.[0-9]{1,2})?$").unwrap();
    let campaign_re = Regex::new(r"^(campaign\.[a-z][a-z0-9-]*|specs/[0-9]{3})$").unwrap();
    let mut task_files = Vec::new();
    walk_ext(&root.join("tasks"), "json", &mut task_files);
    let mut journal_files = Vec::new();
    walk_ext(&root.join("journal"), "ndjson", &mut journal_files);
    // 逐文件解析独立；按 walk 原序收集以保证 truncate(9) 与报告文本一致。
    // 不可读／非法 JSON 必须显式报错，不得静默当空而漏检阶段号写入（B-43）。
    let task_results: Vec<Result<Vec<String>, String>> = task_files
        .par_iter()
        .map(|p| {
            let text = fs::read_to_string(p).map_err(|e| format!("{} 不可读：{e}", p.display()))?;
            let v: Value = serde_json::from_str(&text).map_err(|e| format!("{} 非法 JSON：{e}", p.display()))?;
            let mut vals = Vec::new();
            if let Some(x) = v.get("state").and_then(|x| x.as_str()) {
                vals.push(x.to_string());
            }
            for st in arr(&v, "steps") {
                for key in ["step", "node", "state"] {
                    if let Some(x) = st.get(key).and_then(|x| x.as_str()) {
                        vals.push(x.to_string());
                    }
                }
            }
            Ok(vals)
        })
        .collect();
    let task_vals: Vec<Vec<String>> = task_results.into_iter().collect::<Result<_, _>>()?;
    let journal_results: Vec<Result<Vec<String>, String>> = journal_files
        .par_iter()
        .map(|p| {
            let text = fs::read_to_string(p).map_err(|e| format!("{} 不可读：{e}", p.display()))?;
            let mut vals = Vec::new();
            for (idx, line) in text.lines().enumerate() {
                if line.trim().is_empty() {
                    continue;
                }
                let v: Value = serde_json::from_str(line)
                    .map_err(|e| format!("{} 第 {} 行非法 JSON：{e}", p.display(), idx + 1))?;
                for key in ["node", "state", "step"] {
                    if let Some(x) = v.get(key).and_then(|x| x.as_str()) {
                        vals.push(x.to_string());
                    }
                }
            }
            Ok(vals)
        })
        .collect();
    let journal_vals: Vec<Vec<String>> = journal_results.into_iter().collect::<Result<_, _>>()?;
    let mut bad = Vec::new();
    for (kind, files, vals) in [
        ("tasks", &task_files, task_vals),
        ("journal", &journal_files, journal_vals),
    ] {
        for (p, values) in files.iter().zip(vals) {
            for x in values {
                if stage_re.is_match(&x) || campaign_re.is_match(&x) {
                    bad.push(format!("{kind}:{}={x}", p.display()));
                }
            }
        }
    }
    bad.truncate(9);
    Ok(bad)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    // 073-A3.1：对齐 `test_check_stages.py` 的 pipeline／naming 组。

    fn repo_root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap_or(Path::new("."))
            .to_path_buf()
    }

    fn real_registry() -> Value {
        let text = fs::read_to_string(repo_root().join("rules/naming.json")).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn repo_registry_validates_empty() {
        assert!(
            validate_naming(&real_registry()).is_empty(),
            "{:?}",
            validate_naming(&real_registry())
        );
    }

    #[test]
    fn bad_identifier_rejected() {
        let mut reg = real_registry();
        reg["nodes"][0]["identifier"] = serde_json::json!("bad-id");
        let errs = validate_naming(&reg);
        assert!(errs.iter().any(|e| e.contains("identifier 不合规")), "{errs:?}");
    }

    #[test]
    fn repo_pipeline_is_green() {
        let root = repo_root();
        // 本地工作树可能带未提交改动（ST5 会如实红）；CI/收工时须全绿。
        let dirty = std::process::Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(&root)
            .output()
            .map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
            .unwrap_or(false);
        let env = run(&root);
        assert!(env.data["total"].as_u64().unwrap_or(0) > 0);
        let fails: Vec<&Value> = env.data["results"]
            .as_array()
            .map(|a| a.iter().filter(|r| r["ok"] == false).collect())
            .unwrap_or_default();
        if dirty {
            assert!(
                fails
                    .iter()
                    .all(|r| r["code"] == "ST5" && r["name"] == "marks 源文件零改写"),
                "脏工作树下只允许 ST5 源文件项红：{fails:?}"
            );
        } else {
            assert!(fails.is_empty(), "{fails:?}");
            assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        }
    }

    // ---- S1/S2/S5/S6/S7 与 ST3/ST4/ST8 反例（自 test_check_stages.py／test_naming.py 移植）----

    fn repo_pipeline() -> Value {
        let text = fs::read_to_string(repo_root().join("rules/pipeline.json")).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sep-stages-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn node_mut<'a>(pipe: &'a mut Value, id: &str) -> &'a mut Value {
        pipe["nodes"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|n| n["id"].as_str() == Some(id))
            .unwrap()
    }

    fn has_fail(hits: &[Hit], code: &str, name: &str) -> bool {
        hits.iter().any(|h| h.code == code && h.name == name && !h.ok)
    }

    #[test]
    fn carrier_errata_is_rust_and_resolves() {
        let pipe = repo_pipeline();
        let c = &pipe["criteria_carrier"]["errata_check"];
        assert_eq!(c["kind"], "rust", "{c}");
        let rel = c["path"].as_str().unwrap();
        assert!(repo_root().join(rel).is_file(), "{rel}");
    }

    #[test]
    fn s2_dual_gate_red() {
        let mut pipe = repo_pipeline();
        node_mut(&mut pipe, "tr-03")["criteria"] = json!(["check_pairs", "check_style"]);
        let hits = evaluate_structure(&repo_root(), &pipe);
        assert!(has_fail(&hits, "S2", "判据硬拦唯一"), "{hits:?}");
    }

    #[test]
    fn s1_break_chain_red() {
        let mut pipe = repo_pipeline();
        node_mut(&mut pipe, "ex-03")["prev"] = Value::Null;
        let hits = evaluate_structure(&repo_root(), &pipe);
        assert!(has_fail(&hits, "S1", "链首唯一"), "{hits:?}");
    }

    #[test]
    fn s5_dangling_carrier_red() {
        let mut pipe = repo_pipeline();
        node_mut(&mut pipe, "tr-03")["criteria"] = json!(["nonexistent_tool"]);
        pipe["criteria_owner"]["nonexistent_tool"] = json!(["tr-03"]);
        let hits = evaluate_structure(&repo_root(), &pipe);
        assert!(has_fail(&hits, "S5", "判据承载体可解析"), "{hits:?}");
    }

    #[test]
    fn s5_warn_carrier_on_hard_gate_red() {
        let mut pipe = repo_pipeline();
        pipe["criteria_carrier"]["check_style"] =
            json!({"kind": "external", "config": ".nonexistent.jsonc", "level": "warn"});
        let hits = evaluate_structure(&repo_root(), &pipe);
        assert!(has_fail(&hits, "S5", "硬拦判据不由告警级承载"), "{hits:?}");
    }

    #[test]
    fn s6_multi_criteria_declares_object_class() {
        let pipe = repo_pipeline();
        for n in arr(&pipe, "nodes") {
            let crit = arr(n, "criteria").iter().filter(|x| !x.is_null()).count();
            if crit > 1 {
                assert!(!n.get("object_class").is_none_or(|v| v.is_null()), "{}", s(n, "id"));
            }
        }
    }

    #[test]
    fn s6_merge_detected() {
        let mut pipe = repo_pipeline();
        let crit = node_mut(&mut pipe, "rv-09")["criteria"].clone();
        let mut merged: Vec<Value> = crit.as_array().cloned().unwrap_or_default();
        merged.push(json!("cite_audit"));
        merged.push(json!("logic_audit"));
        node_mut(&mut pipe, "rv-09")["criteria"] = Value::Array(merged);
        let hits = evaluate_structure(&repo_root(), &pipe);
        assert!(
            hits.iter().any(|h| h.code == "S6" && !h.ok),
            "静默归并应被 S6 拦截：{hits:?}"
        );
    }

    #[test]
    fn st4_ex04_lodged_in_12_is_red() {
        let pipe = repo_pipeline();
        let mut reg = real_registry();
        for st in reg["stages"].as_array_mut().unwrap() {
            if st["id"] == "1.3.3" {
                st["nodes"] = json!([]);
            } else if st["id"] == "1.2.4" {
                st["nodes"] = json!(["ex-04"]);
            }
        }
        let mut hits = Vec::new();
        stage_track(&repo_root(), &pipe, &reg, &mut hits);
        assert!(has_fail(&hits, "ST4", "ex 寄居表逐条一致"), "{hits:?}");
    }

    #[test]
    fn st3_tr03_in_24_is_red() {
        let pipe = repo_pipeline();
        let mut reg = real_registry();
        for st in reg["stages"].as_array_mut().unwrap() {
            if st["id"] == "2.3" {
                st["nodes"] = json!([]);
            } else if st["id"] == "2.4" {
                st["nodes"] = json!(["tr-04", "tr-03"]);
            }
        }
        let mut hits = Vec::new();
        stage_track(&repo_root(), &pipe, &reg, &mut hits);
        assert!(hits.iter().any(|h| h.code == "ST3" && !h.ok), "{hits:?}");
    }

    #[test]
    fn st8_stage_token_in_tasks_is_red() {
        let d = tmp("stage-write");
        fs::create_dir_all(d.join("tasks")).unwrap();
        fs::write(d.join("tasks/t.json"), r#"{"kind":"retranslate","state":"1.2.3"}"#).unwrap();
        assert!(!write_ban(&d).expect("write_ban").is_empty(), "阶段号写入应被拦截");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn s7_new_node_without_registry_entry_is_red() {
        let mut pipe = repo_pipeline();
        pipe["nodes"].as_array_mut().unwrap().push(json!({
            "id": "rv-20", "prev": "sg-03", "type": "stage", "seg": "seg3",
            "criteria": [], "mandatory": false
        }));
        let hits = evaluate(&repo_root(), &pipe);
        assert!(has_fail(&hits, "S7", "登记表与管线一一对应"), "{hits:?}");
    }

    #[test]
    fn s7_unresolved_historical_node_is_red() {
        let d = tmp("journal");
        fs::create_dir_all(d.join("rules")).unwrap();
        fs::create_dir_all(d.join("journal")).unwrap();
        fs::copy(repo_root().join("rules/naming.json"), d.join("rules/naming.json")).unwrap();
        fs::write(d.join("journal/events.ndjson"), "{\"node\":\"phantom-node\"}\n").unwrap();
        let hits = evaluate(&d, &repo_pipeline());
        assert!(has_fail(&hits, "S7", "历史节点名可归一"), "{hits:?}");
    }

    #[test]
    fn s7_stray_task_state_is_red() {
        let d = tmp("task-state");
        fs::create_dir_all(d.join("rules")).unwrap();
        fs::create_dir_all(d.join("tasks")).unwrap();
        fs::copy(repo_root().join("rules/naming.json"), d.join("rules/naming.json")).unwrap();
        fs::write(d.join("tasks/t.json"), r#"{"kind":"retranslate","state":"halfway"}"#).unwrap();
        let hits = evaluate(&d, &repo_pipeline());
        assert!(has_fail(&hits, "S7", "任务状态名在词表内"), "{hits:?}");
    }

    #[test]
    fn st5_dirty_mark_source_is_red() {
        let d = tmp("mark-dirty");
        fs::create_dir_all(d.join("rules")).unwrap();
        fs::write(d.join("rules/pipe.json"), "a").unwrap();
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .args(args)
                .current_dir(&d)
                .output()
                .unwrap()
        };
        git(&["init", "-q"]);
        git(&["-c", "user.name=t", "-c", "user.email=t@example.com", "add", "."]);
        git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-qm",
            "x",
        ]);
        fs::write(d.join("rules/pipe.json"), "b").unwrap();
        let marks = vec![json!({"prefix": "P", "sources": ["rules/pipe.json"]})];
        assert_eq!(mark_git_bad(&d, &marks), vec!["P 源文件有未提交改动".to_string()]);
        let clean = tmp("mark-clean");
        assert!(mark_git_bad(&clean, &marks).is_empty(), "无 .git 时跳过");
    }

    #[test]
    fn s7_registry_reusing_reserved_number_is_red() {
        let mut reg = real_registry();
        reg["nodes"][0]["identifier"] = json!("ex-07");
        reg["nodes"][0]["state"] = Value::Null;
        let errs = validate_naming(&reg);
        assert!(
            errs.iter().any(|e| e.contains("预留") || e.contains("一一对应")),
            "{errs:?}"
        );
    }

    #[test]
    fn s6_overload_count_is_computed() {
        let pipe = repo_pipeline();
        let hits = evaluate_structure(&repo_root(), &pipe);
        let hit = hits
            .iter()
            .find(|h| h.code == "S6" && h.name == "节点对象类未过载（提示，≤3）")
            .expect("S6 过载项");
        assert_eq!(hit.detail, "过载=[\"rv-02=4\"]", "{hit:?}");
        assert!(hit.ok, "提示级检查不阻断：{hit:?}");
    }

    #[test]
    fn st1_cardinality_follows_registry_self_description() {
        let mut reg = real_registry();
        reg["revision"] = json!(
            reg["revision"]
                .as_str()
                .unwrap_or_default()
                .replace("stages 60", "stages 59")
        );
        let pipe = repo_pipeline();
        let mut hits = Vec::new();
        stage_track(&repo_root(), &pipe, &reg, &mut hits);
        assert!(has_fail(&hits, "ST1", "阶段轨基数 60／6／8／19"), "{hits:?}");
        let errs = validate_naming(&reg);
        assert!(errs.iter().any(|e| e.contains("阶段轨基数")), "{errs:?}");
    }

    #[test]
    fn st4_lodging_derived_from_stage_and_node_names() {
        let pipe = repo_pipeline();
        let mut reg = real_registry();
        for st in reg["stages"].as_array_mut().unwrap() {
            if st["id"] == "1.3.3" {
                st["name"] = json!("extract.renamed");
            }
        }
        let mut hits = Vec::new();
        stage_track(&repo_root(), &pipe, &reg, &mut hits);
        assert!(has_fail(&hits, "ST4", "ex 寄居表逐条一致"), "{hits:?}");
    }

    #[test]
    fn st7_reserved_set_derived_from_segments_and_active_stages() {
        let mut reg = real_registry();
        // 段登记把预留终点扩到 ex-10，而阶段表没有 1.10：派生集合须据此检出缺失。
        reg["segments"][0]["reserved"] = json!("ex-06 至 ex-10");
        let pipe = repo_pipeline();
        let mut hits = Vec::new();
        stage_track(&repo_root(), &pipe, &reg, &mut hits);
        assert!(
            hits.iter()
                .any(|h| h.code == "ST7" && h.name.contains("项在册") && !h.ok),
            "预留集合应由登记册派生并检出缺失：{hits:?}"
        );
    }

    #[test]
    fn st5_git_failure_in_dotgit_file_is_red_not_skipped() {
        let d = tmp("git-file");
        fs::create_dir_all(d.join("rules")).unwrap();
        fs::write(d.join("rules/pipe.json"), "a").unwrap();
        // worktree 的 .git 是文件；内容非法时 git 失败必须显式报错而非跳过。
        fs::write(d.join(".git"), "gitdir: /nonexistent/definitely-not-a-repo\n").unwrap();
        let marks = vec![json!({"prefix": "P", "sources": ["rules/pipe.json"]})];
        let bad = mark_git_bad(&d, &marks);
        assert!(!bad.is_empty(), "git 失败不得静默判绿");
        assert!(
            bad[0].contains("状态检查失败") || bad[0].contains("git 启动失败"),
            "{bad:?}"
        );
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn s6_carrier_key_without_domain_is_red() {
        let mut pipe = repo_pipeline();
        pipe["criteria_carrier"]["ghost_gate"] = json!({"kind": "manual"});
        let hits = evaluate_structure(&repo_root(), &pipe);
        assert!(
            has_fail(&hits, "S6", "判据对象域已登记"),
            "承载体漏登记 domain 应被 S6 拦截：{hits:?}"
        );
    }

    #[test]
    fn sg03_points_to_list_gates_without_hardcoded_count() {
        let pipe = repo_pipeline();
        let node = arr(&pipe, "nodes")
            .iter()
            .find(|n| s(n, "id") == "sg-03")
            .expect("sg-03 节点");
        let line = arr(node, "does")
            .iter()
            .filter_map(|v| v.as_str())
            .find(|x| x.starts_with("CI 全绿"))
            .expect("sg-03 CI 全绿条目");
        assert!(line.contains("--list-gates"), "{line}");
        assert!(!line.contains("项门禁"), "不得硬编码门禁项数：{line}");
    }

    #[test]
    fn check_junk_lives_in_infrastructure_gates() {
        let pipe = repo_pipeline();
        assert!(
            pipe["criteria_carrier"].get("check_junk").is_none(),
            "check_junk 非节点判据，不得留在 criteria_carrier"
        );
        let gate = &pipe["infrastructure_gates"]["check_junk"];
        assert_eq!(gate["kind"], "rust", "{gate}");
        let rel = gate["path"].as_str().expect("path");
        assert!(repo_root().join(rel).is_file(), "{rel}");
    }

    #[test]
    fn s7_duplicate_node_id_is_red() {
        let mut pipe = repo_pipeline();
        let first = pipe["nodes"].as_array().expect("nodes")[0].clone();
        pipe["nodes"].as_array_mut().expect("nodes").push(first);
        let hits = evaluate(&repo_root(), &pipe);
        let hit = hits
            .iter()
            .find(|h| h.code == "S7" && h.name == "登记表与管线一一对应")
            .expect("S7 一一对应项");
        assert!(!hit.ok, "重复节点 id 应被拦截：{hit:?}");
        assert!(hit.detail.contains("ex-01"), "{hit:?}");
    }

    #[test]
    fn st13_covers_da_t_astm_sae() {
        let d = tmp("st13");
        fs::create_dir_all(d.join("rules")).unwrap();
        fs::write(
            d.join("rules/standards.json"),
            r#"{"cited":[{"std_key":["DA/T 22"],"std":"DA/T 22-2015"}]}"#,
        )
        .unwrap();
        let mut reg = real_registry();
        for st in reg["stages"].as_array_mut().unwrap() {
            match st["id"].as_str() {
                Some("1.1.1") => st["standard"] = json!("DA/T 22-2015；DA/T 9999-2025"),
                Some("1.2") => st["standard"] = json!("ASTM F9999-25"),
                Some("1.3") => st["standard"] = json!("SAE J9999_209901"),
                _ => {}
            }
        }
        let pipe = repo_pipeline();
        let mut hits = Vec::new();
        stage_track(&d, &pipe, &reg, &mut hits);
        let hit = hits
            .iter()
            .find(|h| h.code == "ST13" && h.name == "标准身份指向 standards.json")
            .expect("ST13 项");
        assert!(!hit.ok, "未登记的 DA/T／ASTM／SAE 标准号应被检出：{hit:?}");
        assert!(hit.detail.contains("1.1.1:DA/T 9999"), "{:?}", hit.detail);
        assert!(hit.detail.contains("1.2:ASTM F9999"), "{:?}", hit.detail);
        assert!(hit.detail.contains("1.3:SAE J9999"), "{:?}", hit.detail);
        assert!(
            !hit.detail.contains("DA/T 22"),
            "已登记 DA/T 22 不应报未登记：{:?}",
            hit.detail
        );
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn st8_invalid_task_json_is_explicit_error() {
        let d = tmp("bad-task-json");
        fs::create_dir_all(d.join("tasks")).unwrap();
        fs::write(d.join("tasks/broken.json"), "{ not json").unwrap();
        let err = write_ban(&d).expect_err("非法 task JSON 必须显式报错");
        assert!(err.contains("broken.json"), "{err}");
        assert!(err.contains("非法 JSON"), "{err}");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn st8_invalid_journal_line_is_explicit_error() {
        let d = tmp("bad-journal-json");
        fs::create_dir_all(d.join("journal")).unwrap();
        fs::write(d.join("journal/events.ndjson"), "{\"node\":\"tr-03\"}\nnot json\n").unwrap();
        let err = write_ban(&d).expect_err("非法 journal 行必须显式报错");
        assert!(err.contains("events.ndjson"), "{err}");
        assert!(err.contains("第 2 行"), "{err}");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn st8_bad_task_json_marks_stage_track_red() {
        let d = tmp("st8-bad-task");
        fs::create_dir_all(d.join("rules")).unwrap();
        fs::create_dir_all(d.join("tasks")).unwrap();
        fs::copy(repo_root().join("rules/naming.json"), d.join("rules/naming.json")).unwrap();
        fs::write(d.join("tasks/broken.json"), "{ not json").unwrap();
        let hits = evaluate(&d, &repo_pipeline());
        let hit = hits
            .iter()
            .find(|h| h.code == "ST8" && h.name == "tasks／journal 无阶段号写入")
            .expect("ST8 项");
        assert!(!hit.ok, "{hit:?}");
        assert!(hit.detail.contains("broken.json"), "{hit:?}");
        let _ = fs::remove_dir_all(&d);
    }
}
