//! `checks/stages.rs` 子模块 part_2（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn evaluate_registry(root: &Path, pipe: &Value, reg: &Value, hits: &mut Vec<Hit>) {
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

pub(crate) fn finish(hits: Vec<Hit>, node_count: usize) -> Envelope {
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

pub(crate) fn validate_naming(reg: &Value) -> Vec<String> {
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
