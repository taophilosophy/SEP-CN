//! `task.rs` 子模块 part_3（ADR-0147 拆分；行为不变）。
use super::*;

/// 调度侧阻塞登记。
pub(crate) fn block(ctx: &Ctx, slug: &str, reason: &str) -> TaskResult<Value> {
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    if !task["blockers"].is_array() {
        task["blockers"] = json!([]);
    }
    if let Some(a) = task["blockers"].as_array_mut() {
        a.push(json!(reason));
    }
    push_step(
        &mut task,
        json!({"step": "block", "status": "ok", "actor": "task_ops", "at": now_iso(), "evidence": reason}),
    );
    ctx.save_task(&task)?;
    Ok(task)
}

/// 受控状态回退（ADR-0043／0063）。
pub(crate) fn revert_state(ctx: &Ctx, slug: &str, to_state: &str, reason: &str, actor: &str) -> TaskResult<Value> {
    let reg = ctx.registry()?;
    let to_state = reg.normalize_state(to_state);
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    let naming: Value =
        serde_json::from_str(&fs::read_to_string(ctx.p("rules/naming.json")).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let targets: Vec<String> = naming["revert_checkpoints"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c.as_str())
        .filter_map(|c| reg.node_to_state.get(c).cloned())
        .collect();
    if !targets.contains(&to_state) {
        return Err(TaskError::precondition(format!(
            "revert-state 仅支持 --to {}（由 pipeline checkpoint 推导，ADR-0068 W5；旧状态名亦作别名接受）",
            targets.join(" 或 ")
        )));
    }
    if task["kind"].as_str() != Some("retranslate") {
        return Err(TaskError::precondition("revert-state 不适用于非词条任务"));
    }
    if reason.trim().is_empty() {
        return Err(TaskError::usage("revert-state 必须写明回退依据（--reason）"));
    }
    if actor.trim().is_empty() {
        return Err(TaskError::usage("actor 必填（写入路径追责字段）"));
    }
    if task["blockers"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err(TaskError::precondition("任务被阻塞；先 advance --unblock"));
    }
    let cur = task["state"].as_str().unwrap_or("");
    if !matches!(
        cur,
        "rv-02_checked" | "rv-09_checked" | "sg-01_checked" | "sg-02_checked" | "sg-03_checked" | "done"
    ) {
        return Err(TaskError::precondition(format!(
            "revert-state 要求状态 rv-02/rv-09/sg-01/sg-02/sg-03/done，当前 {cur}（更早的任务未经回退点，按新状态机自然推进）"
        )));
    }
    let hist = history_steps(&task, &reg);
    if to_state == "rv-01_checked" && !hist.contains("tr-04") && !hist.contains("rv-01") {
        return Err(TaskError::precondition(
            "该任务历史无 tr-04/rv-01 记录（原 s2/s24），无法定位 rv-01 回退点（先补链，禁跳步）",
        ));
    }
    let evidence = format!("回退到 {to_state}；依据：{reason}");
    let previous = task.clone();
    push_step(
        &mut task,
        json!({"step": "revert-state", "status": "ok", "actor": actor, "at": now_iso(), "evidence": evidence}),
    );
    set_state(&mut task, &to_state);
    commit_task_with_journal(ctx, &previous, &task, "revert-state", &evidence, actor)?;
    Ok(task)
}

/// 存量源审计补课（ADR-0052 决策 5）。
pub(crate) fn source_audit(ctx: &Ctx, slug: &str, actor: &str, evidence: &str) -> TaskResult<Value> {
    let reg = ctx.registry()?;
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    if task["kind"].as_str() != Some("retranslate") {
        return Err(TaskError::precondition("source-audit 不适用于非词条任务"));
    }
    if actor.trim().is_empty() {
        return Err(TaskError::usage("actor 必填（写入路径追责字段）"));
    }
    if evidence.trim().is_empty() {
        return Err(TaskError::usage("evidence 必填（FR-017）"));
    }
    if task["blockers"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err(TaskError::precondition("任务被阻塞；先 advance --unblock"));
    }
    let state = task["state"].as_str().unwrap_or("");
    if matches!(state, "pending" | "cleared") {
        return Err(TaskError::precondition(format!(
            "状态 {state} 用 advance --step ex-04（旧名 s0）正常推进，source-audit 仅补在途/done 存量"
        )));
    }
    if history_steps(&task, &reg).contains("ex-04") {
        return Err(TaskError::precondition(
            "任务历史已有源审计记录（ex-04，原 s0），勿重复补课",
        ));
    }
    source_gate(ctx, slug)?;
    let previous = task.clone();
    push_step(
        &mut task,
        json!({"step": "ex-04", "status": "ok", "actor": actor, "at": now_iso(), "evidence": format!("补课（ADR-0052，状态不迁移）：{evidence}")}),
    );
    let journal_evidence = format!("补课（ADR-0052）：{evidence}");
    commit_task_with_journal(ctx, &previous, &task, "ex-04", &journal_evidence, actor)?;
    Ok(task)
}

/// 局部修订登记（ADR-0151 T3／T4／T5：轻量 revise 事件；状态不变）。
///
/// 记录 `task.revisions[]`（tier／scope／reason／evidence／actor／at）并向 journal
/// 追加 `{"type":"revise",…}` 事件；不改 state、不重走 r 链（区别于 reopen/clear）。
pub(crate) fn revise(
    ctx: &Ctx,
    slug: &str,
    tier: &str,
    scope: &str,
    reason: &str,
    actor: &str,
    evidence: &str,
) -> TaskResult<Value> {
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    if task["kind"].as_str() != Some("retranslate") {
        return Err(TaskError::precondition("revise 仅适用于 retranslate 任务"));
    }
    let state = task["state"].as_str().unwrap_or("?").to_string();
    if matches!(state.as_str(), "pending" | "cleared") {
        return Err(TaskError::precondition(format!(
            "状态 {state} 无正文，不适用局部修订（cleared/pending 直接同步新源）"
        )));
    }
    let tier = tier.trim().to_ascii_uppercase();
    if !matches!(tier.as_str(), "T3" | "T4" | "T5") {
        return Err(TaskError::usage("tier 须为 T3／T4／T5（ADR-0151 局部修订档）"));
    }
    if scope.trim().is_empty() {
        return Err(TaskError::usage("scope 必填（受影响的节锚／段 id／链接行）"));
    }
    if reason.trim().is_empty() {
        return Err(TaskError::usage("reason 必填（上游变更依据）"));
    }
    if evidence.trim().is_empty() {
        return Err(TaskError::usage("evidence 必填（FR-017：哈希/diff/对照记录/检查输出）"));
    }
    if actor.trim().is_empty() {
        return Err(TaskError::usage("actor 必填（写入路径追责字段）"));
    }
    if task["blockers"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err(TaskError::precondition("任务被阻塞；先 advance --unblock"));
    }
    let at = now_iso();
    let previous = task.clone();
    let rec = json!({
        "tier": tier,
        "scope": scope.trim(),
        "reason": reason.trim(),
        "evidence": evidence.trim(),
        "actor": actor,
        "at": at,
    });
    let mut revisions = task
        .get("revisions")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    revisions.push(rec);
    task["revisions"] = json!(revisions);
    let ev = json!({
        "type": "revise",
        "tier": tier,
        "scope": scope.trim(),
        "reason": reason.trim(),
        "evidence": evidence.trim(),
        "at": at,
        "actor": actor,
    });
    ctx.save_task(&task)?;
    if let Err(e) = journal::append_event(&ctx.root, slug, ev) {
        let msg = match ctx.save_task(&previous) {
            Ok(()) => format!("journal 追加失败，已回滚任务：{e}"),
            Err(re) => format!("journal 追加失败（{e}），且回滚任务失败：{re}"),
        };
        return Err(TaskError::precondition(msg));
    }
    Ok(task)
}

/// task_plan 只读决策面：ORDER／STEPS／expected_prev（T034 验收对拍用）。
pub(crate) fn plan(ctx: &Ctx) -> TaskResult<Value> {
    let order = ctx.order()?;
    let steps = ctx.steps()?;
    let mut keys: Vec<&String> = steps.keys().collect();
    keys.sort();
    let mut steps_obj = Map::new();
    let mut prev_obj = Map::new();
    for k in keys {
        steps_obj.insert(k.clone(), json!(steps[k]));
        prev_obj.insert(k.clone(), json!(expected_prev(&order, &steps, "retranslate", k)?));
    }
    Ok(json!({
        "order": order,
        "steps": steps_obj,
        "expected_prev": prev_obj,
    }))
}

/// 审校能力记录（ISO 17100 3.1.3–3.1.7）。
pub(crate) fn competence(
    ctx: &Ctx,
    slug: &str,
    actor: &str,
    qualification: &str,
    experience: &str,
    domain: &str,
    training: &str,
) -> TaskResult<Value> {
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    if actor.trim().is_empty() {
        return Err(TaskError::usage("competence 须给 --actor"));
    }
    let rec = json!({
        "qualification": qualification.trim(),
        "experience": experience.trim(),
        "domain": domain.trim(),
        "training": training.trim(),
    });
    let miss: Vec<&str> = ["qualification", "experience", "domain", "training"]
        .iter()
        .copied()
        .filter(|k| rec[*k].as_str().unwrap_or("").is_empty())
        .collect();
    if !miss.is_empty() {
        return Err(TaskError::precondition(format!(
            "competence 缺项 {}（ISO 17100 3.1.3–3.1.7）",
            miss.join("/")
        )));
    }
    if !task["competences"].is_object() {
        task["competences"] = json!({});
    }
    task["competences"][actor] = rec;
    ctx.save_task(&task)?;
    Ok(task)
}

pub(crate) fn build_project_spec(pe_level: &str, overrides: &Map<String, Value>) -> Value {
    let mut spec = json!({
        "language_pair": "en → zh-Hans",
        "content_type": "学术百科词条（SEP）",
        "audience": "中文哲学读者（研究者与研究生为主）",
        "purpose": "学术阅读与引用（SEP 词条简体中文译本）",
        "subject_field": "哲学（按词条分支）",
        "terminology_basis": "shu-yu-biao.md／ren-ming-biao.md／baseline/term-concepts.md",
        "register": "现代汉语学术书面语",
        "workflow": "retranslate 22 节点（rules/04）",
        "pe_level": pe_level,
        "qa_level": "CY/T 266＋ISO 5060（六轴机检＋人工复核）",
        "pre_edit": "源审计后按 tr-01 术语摘录与提示词准备",
        "risk_level": "B 中",
        "confidentiality": "公开源；未公开草稿与审稿意见不入模型",
        "delivery": "GitBook Markdown＋VitePress 双语站",
        "communication": "任务 evidence＋journal",
        "qualifications": "见 task.competences（ISO 17100 3.1.3–3.1.7）",
    });
    // `--spec-*` 覆盖：非空才覆盖默认（与 Python `_build_project_spec` 同判）。
    for (key, value) in overrides {
        if let Some(text) = value.as_str()
            && !text.trim().is_empty()
        {
            spec[key.as_str()] = json!(text);
        }
    }
    // pe_level 由 translation_mode 决定，覆盖后强制回填（Python 同序）。
    spec["pe_level"] = json!(pe_level);
    spec
}

/// SUMMARY → zh 相对路径；一、二级匹配（三级英文标题匹配见 T034 余项）。
pub(crate) fn find_zh_doc(ctx: &Ctx, slug: &str, title_en: Option<&str>) -> Option<String> {
    let text = fs::read_to_string(ctx.p("zh/SUMMARY.md")).ok()?;
    let esc = regex::escape(slug);
    let re = regex::Regex::new(&format!(r"\]\(([a-z0-9]/{esc}\.md)\)")).ok()?;
    if let Some(c) = re.captures(&text) {
        let p = c[1].to_string();
        if !p.to_lowercase().contains("-see-") {
            return Some(p);
        }
    }
    let basename = format!("{}.md", slug.to_lowercase());
    let link_re = regex::Regex::new(r"\]\(([^)]+)\)").ok()?;
    let mut cands: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some(m) = link_re.captures(line) else {
            continue;
        };
        let path = &m[1];
        let link_text = &line[..m.get(0).map_or(0, |x| x.start())];
        if path.to_lowercase().contains("-see-") || link_text.to_lowercase().contains("-see-") {
            continue;
        }
        let base = path.rsplit('/').next().unwrap_or(path).to_lowercase();
        if base == basename {
            cands.push(path.to_string());
        }
    }
    cands.sort_by_key(String::len);
    if let Some(hit) = cands.into_iter().next() {
        return Some(hit);
    }
    // 三级：英文标题整短语、词边界、全 SUMMARY 唯一命中（Python `common.find_zh_doc` 同判）。
    // 单词标题不参与；多命中视为歧义返回 None。
    let words: Vec<String> = regex::Regex::new(r"[A-Za-z]+")
        .ok()?
        .find_iter(title_en?)
        .map(|m| m.as_str().to_lowercase())
        .filter(|w| w.len() > 1)
        .collect();
    if words.len() < 2 {
        return None;
    }
    let pattern = format!(
        r"\b{}\b",
        words.iter().map(|w| regex::escape(w)).collect::<Vec<_>>().join(r"\s+")
    );
    let phrase = regex::Regex::new(&pattern).ok()?;
    let mut hits: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some(m) = link_re.captures(line) else {
            continue;
        };
        let path = &m[1];
        let link_text = &line[..m.get(0).map_or(0, |x| x.start())];
        if path.to_lowercase().contains("-see-") || link_text.to_lowercase().contains("-see-") {
            continue;
        }
        let hay = format!("{} {}", link_text, path.replace('/', " ")).to_lowercase();
        if phrase.is_match(&hay) {
            hits.push(path.to_string());
        }
    }
    hits.sort();
    hits.dedup();
    if hits.len() == 1 { hits.pop() } else { None }
}
