//! `checks/stages.rs` 子模块 part_3（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn walk_ext(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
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

pub(crate) fn journal_nodes(root: &Path) -> Vec<String> {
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

pub(crate) fn task_states(root: &Path) -> Vec<String> {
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
pub(crate) fn mark_git_bad(root: &Path, marks: &[Value]) -> Vec<String> {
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

pub(crate) fn stage_track(root: &Path, pipe: &Value, reg: &Value, hits: &mut Vec<Hit>) {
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
