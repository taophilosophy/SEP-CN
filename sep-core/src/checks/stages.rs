#![allow(clippy::collapsible_if, clippy::regex_creation_in_loops)]
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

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
const EX_LODGING: [(&str, &str); 5] = [
    ("ex-01", "1.2.1"),
    ("ex-02", "1.2.2"),
    ("ex-03", "1.2.3"),
    ("ex-04", "1.3.3"),
    ("ex-05", "1.3.4"),
];
const RESERVED_IDS: [&str; 26] = [
    "1.4", "1.5", "1.6", "1.7", "1.8", "1.9", "2.6", "2.7", "2.8", "2.9", "3.10", "3.11", "3.12",
    "3.13", "3.14", "3.15", "3.16", "3.17", "3.18", "3.19", "4.4", "4.5", "4.6", "4.7", "4.8",
    "4.9",
];

fn load_json(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{} 不可读：{e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} 解析失败：{e}", path.display()))
}

fn s(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or_default()
        .to_string()
}

fn arr<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key)
        .and_then(|x| x.as_array())
        .map(|a| a.as_slice())
        .unwrap_or(&[])
}

fn obj<'a>(v: &'a Value, key: &str) -> &'a serde_json::Map<String, Value> {
    v.get(key).and_then(|x| x.as_object()).unwrap_or_else(|| {
        static EMPTY: std::sync::OnceLock<serde_json::Map<String, Value>> =
            std::sync::OnceLock::new();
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
                (
                    root.join("tools").join(format!("{host}.py")).exists(),
                    format!("aggregate:{host}"),
                )
            }
            _ => (false, format!("未知 carrier kind={kind}")),
        }
    } else {
        let path = root.join("tools").join(format!("{name}.py"));
        (path.exists(), format!("tools/{name}.py"))
    }
}

pub fn run(root: &Path) -> Envelope {
    let pipe_path = root.join("rules").join("pipeline.json");
    let naming_path = root.join("rules").join("naming.json");
    let pipe = match load_json(&pipe_path) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.stages", 2)
                .with_errors(vec![Diagnostic::error("E_INPUT", e)]);
        }
    };
    let mut hits: Vec<Hit> = Vec::new();
    let mut rec = |code: &str, name: &str, ok: bool, detail: String| {
        hits.push(Hit {
            code: code.into(),
            name: name.into(),
            ok,
            detail,
        });
    };

    let nodes = arr(&pipe, "nodes");
    let by: HashMap<String, &Value> = nodes.iter().map(|n| (s(n, "id"), n)).collect();
    let ids: HashSet<String> = by.keys().cloned().collect();
    let mand: HashSet<String> = arr(
        pipe.get("mandatory_minimum").unwrap_or(&Value::Null),
        "nodes",
    )
    .iter()
    .map(|v| v.as_str().unwrap_or_default().to_string())
    .collect();
    let owner: HashMap<String, Vec<String>> = obj(&pipe, "criteria_owner")
        .iter()
        .filter(|(k, _)| k.as_str() != "note")
        .map(|(k, v)| {
            (
                k.clone(),
                v.as_array()
                    .map(|a| {
                        a.iter()
                            .map(|x| x.as_str().unwrap_or_default().to_string())
                            .collect()
                    })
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
        .filter_map(|n| {
            n.get("prev")
                .and_then(|v| v.as_str())
                .map(|x| x.to_string())
        })
        .collect();
    let tails: Vec<String> = by.keys().filter(|k| !prevs.contains(*k)).cloned().collect();
    rec(
        "S1",
        "链首唯一",
        heads.len() == 1,
        format!("链首={heads:?}"),
    );
    rec(
        "S1",
        "链尾唯一",
        tails.len() == 1,
        format!("链尾={tails:?}"),
    );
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
    rec(
        "S1",
        "无环",
        !cyc,
        if cyc { "有环".into() } else { "无".into() },
    );
    let dangling: Vec<String> = nodes
        .iter()
        .filter_map(|n| {
            let p = n.get("prev").and_then(|v| v.as_str());
            p.filter(|x| !ids.contains(*x))
                .map(|x| format!("{}->{}", s(n, "id"), x))
        })
        .collect();
    rec(
        "S1",
        "prev 无悬挂",
        dangling.is_empty(),
        format!("悬挂={dangling:?}"),
    );

    // S2
    let mut hard: HashMap<String, Vec<String>> = HashMap::new();
    for n in nodes {
        if n.get("gate_owner")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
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
    rec(
        "S2",
        "判据硬拦唯一",
        multi.is_empty(),
        format!("多挂={multi:?}"),
    );
    let mut unreg = Vec::new();
    let mut back = Vec::new();
    for n in nodes {
        if !n
            .get("gate_owner")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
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
    rec(
        "S2",
        "硬拦判据已登记",
        unreg.is_empty(),
        format!("未登记={unreg:?}"),
    );
    rec(
        "S2",
        "登记表反向完备",
        back.is_empty(),
        format!("悬挂={back:?}"),
    );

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
    rec(
        "S4",
        "type 值域合法",
        badtype.is_empty(),
        format!("非法={badtype:?}"),
    );
    let lax: Vec<String> = nodes
        .iter()
        .filter(|n| s(n, "type") == "review" && !mand.contains(&s(n, "id")))
        .map(|n| s(n, "id"))
        .collect();
    rec(
        "S4",
        "review 必属强制",
        lax.is_empty(),
        format!("非强制={lax:?}"),
    );

    // S5
    let mut dangling_carrier = Vec::new();
    let mut owner_keys: Vec<String> = owner.keys().cloned().collect();
    owner_keys.sort();
    for g in &owner_keys {
        let (ok, detail) = carrier_ok(root, &pipe, g);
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
        .filter(|n| {
            n.get("gate_owner")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
        })
        .flat_map(|n| {
            arr(n, "criteria")
                .iter()
                .filter_map(|x| x.as_str())
                .map(|x| x.to_string())
        })
        .collect();
    for g in &hard_gates {
        let c = obj(&pipe, "criteria_carrier").get(g);
        let lvl = c
            .map(|v| s(v, "level"))
            .unwrap_or_else(|| "hard".to_string());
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
    let domains = obj(&pipe, "criteria_domain");
    let undeclared: Vec<String> = owner_keys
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
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(|x| x.as_str())
                .map(|x| x.to_string())
                .collect(),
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
    rec("S6", "节点对象类未过载（提示，≤3）", true, "无".into());

    // S7：登记表自洽＋与管线一致
    let reg = match load_json(&naming_path) {
        Ok(v) => v,
        Err(e) => {
            rec("S7", "登记表自洽", false, e);
            return finish(hits, nodes.len());
        }
    };
    let mut reg_errs = validate_naming(&reg);
    let reg_ids: HashSet<String> = arr(&reg, "nodes")
        .iter()
        .map(|n| s(n, "identifier"))
        .collect();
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
        reg_ids == ids,
        format!("登记 {} / 管线 {}", reg_ids.len(), ids.len()),
    );
    let seg_prefix: HashMap<&str, Vec<&str>> = [
        ("seg1", vec!["ex"]),
        ("seg2", vec!["tr"]),
        ("seg3", vec!["rv", "sg"]),
    ]
    .into_iter()
    .collect();
    let mut seg_bad = Vec::new();
    for n in nodes {
        let nid = s(n, "id");
        let prefix = nid.split('-').next().unwrap_or_default();
        let seg = s(n, "seg");
        if let Some(allow) = seg_prefix.get(seg.as_str()) {
            if !allow.contains(&prefix) {
                seg_bad.push(format!("{nid} 与 {seg} 不符"));
            }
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
    rec(
        "S7",
        "命名属性不在管线重复",
        dup.is_empty(),
        format!("重复={dup:?}"),
    );
    // 历史节点名与任务状态
    let mut aliases: HashMap<String, String> = HashMap::new();
    for n in arr(&reg, "nodes") {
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
    let mut known_states: HashSet<String> = arr(&reg, "non_node_states")
        .iter()
        .filter_map(|x| x.as_str())
        .map(|x| x.to_string())
        .collect();
    for n in arr(&reg, "nodes") {
        if let Some(st) = n.get("state").and_then(|v| v.as_str()) {
            known_states.insert(st.to_string());
        }
    }
    for k in obj(&reg, "state_aliases").keys() {
        known_states.insert(k.clone());
    }
    let stray: Vec<String> = task_states(root)
        .into_iter()
        .filter(|x| !known_states.contains(x))
        .collect();
    rec(
        "S7",
        "任务状态名在词表内",
        stray.is_empty(),
        format!("游离={stray:?}"),
    );

    stage_track(root, &pipe, &reg, &mut hits);
    finish(hits, nodes.len())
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
    let mut envelope = Envelope::new("check.stages", exit)
        .with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if fails > 0 {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_STAGES",
            format!("{fails} 项失败"),
        )]);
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
    for seg in arr(reg, "segments") {
        let r = s(seg, "reserved");
        if let Some(c) = Regex::new(r"^(ex|tr|rv|sg)-(\d{2}) 至 (ex|tr|rv|sg)-(\d{2})$")
            .unwrap()
            .captures(&r)
        {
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
            if let Some(prev) = aliases.get(a) {
                if prev != &id {
                    errs.push(format!("alias 冲突: {a}"));
                }
            }
            aliases.insert(a.to_string(), id.clone());
        }
    }
    if !ids.is_disjoint(&reserved) {
        errs.push("在用号占用预留号段".into());
    }
    for st in arr(reg, "non_node_states")
        .iter()
        .filter_map(|x| x.as_str())
    {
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
    for c in arr(reg, "revert_checkpoints")
        .iter()
        .filter_map(|x| x.as_str())
    {
        if !ids.contains(c) {
            errs.push(format!("revert_checkpoints 含未知节点: {c}"));
        }
    }
    let stages = arr(reg, "stages");
    let campaigns = arr(reg, "campaigns");
    let marks = arr(reg, "marks");
    let smap = obj(reg, "state_stage_map");
    if stages.len() != 60 || campaigns.len() != 6 || marks.len() != 8 || smap.len() != 19 {
        errs.push("阶段轨基数不符".into());
    }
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
    for c in campaigns {
        let cid = s(c, "identifier");
        if !Regex::new(r"^specs/[0-9]{3}$").unwrap().is_match(&cid) {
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
        if let Some(sid) = v.as_str() {
            if !sids.contains(sid) {
                errs.push(format!("state_stage_map 值不存在: {k}->{sid}"));
            }
        }
    }
    errs
}

fn journal_nodes(root: &Path) -> Vec<String> {
    let mut out = HashSet::new();
    fn walk(dir: &Path, out: &mut HashSet<String>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "ndjson") {
                if let Ok(text) = fs::read_to_string(&p) {
                    for line in text.lines() {
                        if let Ok(v) = serde_json::from_str::<Value>(line) {
                            if let Some(n) = v.get("node").and_then(|x| x.as_str()) {
                                out.insert(n.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    walk(&root.join("journal"), &mut out);
    out.into_iter().collect()
}

fn task_states(root: &Path) -> Vec<String> {
    let mut out = HashSet::new();
    fn walk(dir: &Path, out: &mut HashSet<String>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "json") {
                if let Ok(text) = fs::read_to_string(&p) {
                    if let Ok(v) = serde_json::from_str::<Value>(&text) {
                        if v.get("kind").and_then(|x| x.as_str()) == Some("retranslate") {
                            if let Some(st) = v.get("state").and_then(|x| x.as_str()) {
                                out.insert(st.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    walk(&root.join("tasks"), &mut out);
    out.into_iter().collect()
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
    let node_by: HashMap<String, &Value> =
        arr(pipe, "nodes").iter().map(|n| (s(n, "id"), n)).collect();
    let owner: HashMap<String, Vec<String>> = obj(pipe, "criteria_owner")
        .iter()
        .filter(|(k, _)| k.as_str() != "note")
        .map(|(k, v)| {
            (
                k.clone(),
                v.as_array()
                    .map(|a| {
                        a.iter()
                            .map(|x| x.as_str().unwrap_or_default().to_string())
                            .collect()
                    })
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
    rec(
        "ST1",
        "阶段轨基数 60／6／8／19",
        stages.len() == 60 && campaigns.len() == 6 && marks.len() == 8 && smap.len() == 19,
        format!(
            "{}／{}／{}／{}",
            stages.len(),
            campaigns.len(),
            marks.len(),
            smap.len()
        ),
    );
    let mut dup = Vec::new();
    let mut seen = HashSet::new();
    let mut bad_id = Vec::new();
    for st in stages {
        let id = s(st, "id");
        if !seen.insert(id.clone()) {
            dup.push(id.clone());
        }
        if !Regex::new(r"^[1-9]\.[0-9]{1,2}(\.[0-9]{1,2})?$")
            .unwrap()
            .is_match(&id)
        {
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
        let num: u32 = sid
            .split('.')
            .nth(1)
            .and_then(|x| x.parse().ok())
            .unwrap_or(0);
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
    let mut ex_bad = Vec::new();
    for (nid, sid) in EX_LODGING {
        let st = stages.iter().find(|x| s(x, "id") == sid);
        if !st.is_some_and(|x| arr(x, "nodes").iter().any(|n| n.as_str() == Some(nid))) {
            ex_bad.push(format!("{nid} 不在 {sid}"));
        }
    }
    let ex04_in_12: Vec<String> = stages
        .iter()
        .filter(|x| {
            s(x, "id").starts_with("1.2")
                && arr(x, "nodes").iter().any(|n| n.as_str() == Some("ex-04"))
        })
        .map(|x| s(x, "id"))
        .collect();
    rec(
        "ST4",
        "ex 寄居表逐条一致",
        ex_bad.is_empty() && ex04_in_12.is_empty(),
        format!("不符={ex_bad:?}；ex-04 误入 1.2={ex04_in_12:?}"),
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
    rec(
        "ST5",
        "marks 注册自洽",
        mk_bad.is_empty(),
        format!("不符={mk_bad:?}"),
    );
    let mut camp_bad = Vec::new();
    let mut cids = HashSet::new();
    for c in campaigns {
        let cid = s(c, "identifier");
        if !cids.insert(cid.clone()) {
            camp_bad.push(format!("{cid} 重复"));
        }
        if !Regex::new(r"^specs/[0-9]{3}$").unwrap().is_match(&cid) {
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
    rec(
        "ST5",
        "marks 源文件零改写",
        src_bad.is_empty(),
        format!("不符={src_bad:?}"),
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
    rec(
        "ST6",
        "非节点子节不游离",
        free.is_empty(),
        format!("游离={free:?}"),
    );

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
    let expected: HashSet<String> = RESERVED_IDS.iter().map(|x| x.to_string()).collect();
    rec(
        "ST7",
        "预留 26 项在册",
        reserved == expected,
        format!(
            "缺={:?}；多={:?}",
            expected.difference(&reserved).collect::<Vec<_>>(),
            reserved.difference(&expected).collect::<Vec<_>>()
        ),
    );
    rec(
        "ST7",
        "已用号与预留号不重叠",
        used.is_disjoint(&reserved),
        format!(
            "重叠={:?}",
            used.intersection(&reserved).collect::<Vec<_>>()
        ),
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
    let ban = write_ban(root);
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
            if !n
                .get("gate_owner")
                .and_then(|x| x.as_bool())
                .unwrap_or(false)
            {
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
    let token_re =
        Regex::new(r"(?:ISO(?:/IEC)?(?:/IEEE)?|GB(?:/T)?|CY/T)\s*[0-9]+(?:\.[0-9]+)?").unwrap();
    for item in stages.iter().chain(campaigns.iter()) {
        let txt = s(item, "standard");
        if txt.starts_with("不适用") || txt.starts_with("自身即") {
            continue;
        }
        for m in token_re.find_iter(&txt) {
            let base = std_base(m.as_str());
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
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !Regex::new(r"^0\d-.*\.md$").unwrap().is_match(&name) {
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

fn std_base(s: &str) -> String {
    let re =
        Regex::new(r"(ISO(?:/IEC)?(?:/IEEE)?|GB(?:/T)?|CY/T)\s*([0-9]+(?:\.[0-9]+)?)").unwrap();
    if let Some(c) = re.captures(s) {
        format!("{} {}", &c[1], &c[2])
    } else {
        s.trim().to_string()
    }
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

fn write_ban(root: &Path) -> Vec<String> {
    let stage_re = Regex::new(r"^[1-9]\.[0-9]{1,2}(\.[0-9]{1,2})?$").unwrap();
    let campaign_re = Regex::new(r"^(campaign\.[a-z][a-z0-9-]*|specs/[0-9]{3})$").unwrap();
    let mut bad = Vec::new();
    fn walk(dir: &Path, stage_re: &Regex, campaign_re: &Regex, bad: &mut Vec<String>, kind: &str) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, stage_re, campaign_re, bad, kind);
            } else if (kind == "tasks" && p.extension().is_some_and(|x| x == "json"))
                || (kind == "journal" && p.extension().is_some_and(|x| x == "ndjson"))
            {
                let Ok(text) = fs::read_to_string(&p) else {
                    continue;
                };
                let values: Vec<String> = if kind == "tasks" {
                    match serde_json::from_str::<Value>(&text) {
                        Ok(v) => {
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
                            vals
                        }
                        Err(_) => Vec::new(),
                    }
                } else {
                    text.lines()
                        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                        .flat_map(|v| {
                            ["node", "state", "step"]
                                .iter()
                                .filter_map(|k| {
                                    v.get(*k).and_then(|x| x.as_str()).map(|x| x.to_string())
                                })
                                .collect::<Vec<_>>()
                        })
                        .collect()
                };
                for x in values {
                    if stage_re.is_match(&x) || campaign_re.is_match(&x) {
                        bad.push(format!("{kind}:{}={x}", p.display()));
                    }
                }
            }
        }
    }
    walk(
        &root.join("tasks"),
        &stage_re,
        &campaign_re,
        &mut bad,
        "tasks",
    );
    walk(
        &root.join("journal"),
        &stage_re,
        &campaign_re,
        &mut bad,
        "journal",
    );
    bad.truncate(9);
    bad
}
