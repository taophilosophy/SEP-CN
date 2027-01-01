//! `checks/stages.rs` 子模块 part_1（ADR-0147 拆分；行为不变）。
use super::*;

#[derive(Debug, Serialize, Clone)]
pub(crate) struct Hit {
    pub(crate) code: String,
    pub(crate) name: String,
    pub(crate) ok: bool,
    pub(crate) detail: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct Report {
    pub(crate) nodes: usize,
    pub(crate) total: usize,
    pub(crate) passed: usize,
    pub(crate) failed: usize,
    pub(crate) results: Vec<Hit>,
}

pub(crate) const TYPES: [&str; 4] = ["pipe", "stage", "review", "format"];

pub(crate) const SIGNOFF: [&str; 3] = ["sg-01", "sg-02", "sg-03"];

pub(crate) const STAGE_STATUS: [&str; 5] = ["accepted", "registered", "active", "reserved", "retired"];

pub(crate) const CAMPAIGN_STATUS: [&str; 3] = ["registered", "active", "retired"];

pub(crate) const MARK_STATUS: [&str; 2] = ["live", "retired"];

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct StageCounts {
    pub(crate) stages: usize,
    pub(crate) active: usize,
    pub(crate) reserved: usize,
    pub(crate) campaigns: usize,
    pub(crate) marks: usize,
    pub(crate) smap: usize,
}

/// 从登记册 `revision` 自描述文本解析阶段轨基数（单一事实源，不另手抄阈值）。
pub(crate) fn self_described_counts(reg: &Value) -> Result<StageCounts, String> {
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
pub(crate) fn cardinality_problems(reg: &Value) -> Vec<String> {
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
pub(crate) fn expected_reserved_stage_ids(reg: &Value) -> Result<HashSet<String>, String> {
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
pub(crate) fn ex_lodging_bad(reg: &Value) -> Vec<String> {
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

pub(crate) fn load_json(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{} 不可读：{e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} 解析失败：{e}", path.display()))
}

pub(crate) fn s(v: &Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or_default().to_string()
}

pub(crate) fn arr<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key)
        .and_then(|x| x.as_array())
        .map(|a| a.as_slice())
        .unwrap_or(&[])
}

pub(crate) fn obj<'a>(v: &'a Value, key: &str) -> &'a serde_json::Map<String, Value> {
    v.get(key).and_then(|x| x.as_object()).unwrap_or_else(|| {
        static EMPTY: std::sync::OnceLock<serde_json::Map<String, Value>> = std::sync::OnceLock::new();
        EMPTY.get_or_init(serde_json::Map::new)
    })
}

pub(crate) fn spec_dir_exists(root: &Path, id: &str) -> bool {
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

pub(crate) fn carrier_ok(root: &Path, pipe: &Value, name: &str) -> (bool, String) {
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

pub(crate) fn run(root: &Path) -> Envelope {
    let pipe_path = root.join("rules").join("pipeline.json");
    let pipe = match load_json(&pipe_path) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.stages", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_INPUT", e)]);
        }
    };
    let hits = evaluate(root, &pipe);
    finish(hits, arr(&pipe, "nodes").len())
}

/// S1–S7＋阶段轨；拆出以便反例测试注入改动后的 pipeline／naming。
pub(crate) fn evaluate(root: &Path, pipe: &Value) -> Vec<Hit> {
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

pub(crate) fn evaluate_structure(root: &Path, pipe: &Value) -> Vec<Hit> {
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
