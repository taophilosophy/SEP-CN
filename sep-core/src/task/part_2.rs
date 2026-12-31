//! `task.rs` 子模块 part_2（ADR-0147 拆分；行为不变）。
use super::*;

/// 1.3.1 打回 pending：质量返工或上游同步（ADR-0033/0050/0051）。
pub(crate) fn reopen(ctx: &Ctx, slug: &str, reason: &str, actor: &str, upstream_sync: bool) -> TaskResult<Value> {
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    if task.get("kind").and_then(|k| k.as_str()) != Some("retranslate") {
        return Err(TaskError::precondition("reopen 仅适用于 retranslate 任务"));
    }
    let state = task.get("state").and_then(|s| s.as_str()).unwrap_or("?").to_string();
    if reason.trim().is_empty() {
        return Err(TaskError::precondition("reopen 必须写明返工原因（--reason）"));
    }
    if upstream_sync {
        if matches!(state.as_str(), "pending" | "cleared" | "done") {
            return Err(TaskError::precondition(format!(
                "reopen --upstream-sync 适用于在途状态；当前 {state}"
            )));
        }
        if !is_known_state(ctx, &state)? {
            return Err(TaskError::precondition(format!(
                "未知状态 {state}（naming.json 未登记）"
            )));
        }
    } else if state != "done" {
        return Err(TaskError::precondition(format!(
            "reopen 要求状态 done，当前 {state}（在途件遇上游同步用 --upstream-sync，ADR-0051）"
        )));
    }
    if let Some(b) = task.get("blockers").and_then(|x| x.as_array())
        && !b.is_empty()
    {
        return Err(TaskError::precondition(format!(
            "任务被阻塞: {}；先 advance --unblock",
            Value::Array(b.clone())
        )));
    }
    let previous = task.clone();
    set_state(&mut task, "pending");
    let mut step = json!({"step": "reopen", "status": "ok", "actor": actor,
        "at": now_iso(), "evidence": reason});
    if upstream_sync {
        step["bypass"] = json!("upstream-sync（ADR-0051 R3：在途吸收上游同步）");
    }
    push_step(&mut task, step);
    commit_task_with_journal(ctx, &previous, &task, "reopen", reason, actor)?;
    Ok(task)
}

pub(crate) fn is_known_state(ctx: &Ctx, state: &str) -> Result<bool, String> {
    let m = ctx.node_states()?;
    Ok(m.values().any(|v| v.as_str() == Some(state)))
}

pub(crate) fn set_state(task: &mut Value, s: &str) {
    if let Some(o) = task.as_object_mut() {
        o.insert("state".into(), Value::String(s.into()));
    }
}

pub(crate) fn push_step(task: &mut Value, step: Value) {
    if let Some(o) = task.as_object_mut() {
        match o.get_mut("steps").and_then(|v| v.as_array_mut()) {
            Some(a) => a.push(step),
            None => {
                o.insert("steps".into(), Value::Array(vec![step]));
            }
        }
    }
}

// ---------- task_ops 状态机扩展（advance／block／revert-state／source-audit／competence） ----------

pub(crate) fn gate_ok(env: crate::Envelope, label: &str) -> Result<(), String> {
    if env.exit_code == EXIT_OK {
        return Ok(());
    }
    let msg = env
        .errors
        .iter()
        .map(|e| e.message.clone())
        .collect::<Vec<_>>()
        .join("；");
    Err(format!("{label}门禁未通过：{msg}"))
}

/// 中文文档路径（073-A5.6）：任务账唯一字段 `zh_docs[0]`（主文在首）。
pub(crate) fn zh_doc(task: &Value) -> Option<String> {
    task["zh_docs"]
        .as_array()
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .filter(|s| !s.trim().is_empty())
}

pub(crate) fn history_steps(task: &Value, reg: &Registry) -> HashSet<String> {
    let mut out = HashSet::new();
    for s in task["steps"].as_array().into_iter().flatten() {
        let v = s["step"].as_str().unwrap_or("");
        out.insert(reg.try_identifier(v).unwrap_or_else(|| v.to_string()));
    }
    out
}

pub(crate) fn expected_prev(
    order: &[String],
    steps: &HashMap<String, String>,
    kind: &str,
    step: &str,
) -> Result<Option<String>, String> {
    if kind != "retranslate" {
        return Err(format!("非法任务类型 {kind}（状态机仅 retranslate）"));
    }
    let Some(tgt) = steps.get(step) else {
        let mut keys: Vec<&str> = steps.keys().map(String::as_str).collect();
        keys.sort();
        return Err(format!("step 必须是 {}", keys.join("/")));
    };
    let Some(pos) = order.iter().position(|s| s == tgt) else {
        return Err(format!(
            "step {step} 的目标态 {tgt} 不属于 {kind} 状态序列（禁止跨 kind 推进，specs/040 F-01）"
        ));
    };
    Ok(if pos == 0 { None } else { Some(order[pos - 1].clone()) })
}

pub(crate) const PROJECT_SPEC_FIELDS: [&str; 16] = [
    "language_pair",
    "content_type",
    "audience",
    "purpose",
    "subject_field",
    "terminology_basis",
    "register",
    "workflow",
    "pe_level",
    "qa_level",
    "pre_edit",
    "risk_level",
    "confidentiality",
    "delivery",
    "communication",
    "qualifications",
];

pub(crate) const RISK_LEVELS: [&str; 3] = ["A 高", "B 中", "C 低／内部"];

pub(crate) const PE_LEVELS: [&str; 3] = ["full", "light", "n/a（人工翻译）"];

pub(crate) fn project_spec_gate(task: &Value) -> Result<(), String> {
    let spec = &task["project_spec"];
    let miss: Vec<&str> = PROJECT_SPEC_FIELDS
        .iter()
        .copied()
        .filter(|k| spec[*k].as_str().unwrap_or("").trim().is_empty())
        .collect();
    if !miss.is_empty() {
        return Err(format!(
            "project_spec 缺项 {}（ISO 11669:2024 项目规格，ADR-0093）：补齐后再进 tr-02",
            miss.join("/")
        ));
    }
    let risk = spec["risk_level"].as_str().unwrap_or("");
    if !RISK_LEVELS.contains(&risk) {
        return Err(format!(
            "project_spec.risk_level 须为 {}（ADR-0093）",
            RISK_LEVELS.join("／")
        ));
    }
    let pe_level = spec["pe_level"].as_str().unwrap_or("");
    if !PE_LEVELS.contains(&pe_level) {
        return Err(format!(
            "project_spec.pe_level 须为 {}（ADR-0093）",
            PE_LEVELS.join("／")
        ));
    }
    if task["translation_mode"].as_str() == Some("llm-pe") {
        if pe_level != task["pe"]["level"].as_str().unwrap_or("") {
            return Err("project_spec.pe_level 与 task.pe.level 不一致（ADR-0093）".into());
        }
    } else if pe_level != "n/a（人工翻译）" {
        return Err("human 任务的 project_spec.pe_level 须为 n/a（人工翻译）（ADR-0093）".into());
    }
    Ok(())
}

pub(crate) fn pe_gate(task: &Value, evidence: &str) -> Result<(), String> {
    if task["translation_mode"].as_str() != Some("llm-pe") {
        return Ok(());
    }
    let pe = &task["pe"];
    let level = pe["level"].as_str().unwrap_or("");
    if !matches!(level, "full" | "light") {
        return Err("llm-pe 任务须有 pe.level=full／light（ADR-0084 D2=B）".into());
    }
    if level == "light" && pe["light_basis"].as_str().unwrap_or("").trim().is_empty() {
        return Err("轻译后编辑须有用户逐件裁定记录（pe.light_basis）".into());
    }
    for (key, label) in [("system", "引擎与版本"), ("disclosure", "披露位置")] {
        if pe[key].as_str().unwrap_or("").trim().is_empty() {
            return Err(format!("llm-pe 任务缺 pe.{key}（{label}）"));
        }
    }
    if !evidence.contains("译后编辑") && !evidence.contains("PE") {
        return Err(
            "llm-pe 任务 tr-02 evidence 须写明译后编辑（含“译后编辑”或“PE”），以对应 ISO 18587／GB/T 40036 的过程留痕（ADR-0084 D2=B）"
                .into(),
        );
    }
    Ok(())
}

pub(crate) fn competence_gate(task: &Value, actor: &str) -> Result<(), String> {
    let rec = &task["competences"][actor];
    let miss: Vec<&str> = ["qualification", "experience", "domain", "training"]
        .iter()
        .copied()
        .filter(|k| rec[*k].as_str().unwrap_or("").trim().is_empty())
        .collect();
    if !miss.is_empty() {
        return Err(format!(
            "审校 actor {actor:?} 缺 competence 记录 {}（ISO 17100 3.1.3–3.1.7）：先 sep task competence {} --actor {actor:?} ...",
            miss.join("/"),
            task["slug"].as_str().unwrap_or("")
        ));
    }
    Ok(())
}

pub(crate) fn journal_append(ctx: &Ctx, task: &Value, step: &str, evidence: &str, actor: &str) -> Result<(), String> {
    let reg = ctx.registry()?;
    let Some(ev) = journal::step_to_event(&reg, step, evidence, &now_iso(), actor, "main") else {
        return Ok(());
    };
    let slug = task["slug"].as_str().ok_or("任务缺 slug")?;
    journal::append_event(&ctx.root, slug, ev)?;
    Ok(())
}

/// 预检 journal 事件可构造且目标文件可追加，避免任务状态已落盘而事件写不进去。
pub(crate) fn journal_preflight(
    ctx: &Ctx,
    task: &Value,
    step: &str,
    evidence: &str,
    actor: &str,
) -> Result<(), String> {
    let reg = ctx.registry()?;
    if journal::step_to_event(&reg, step, evidence, &now_iso(), actor, "main").is_none() {
        return Ok(());
    }
    let slug = task["slug"].as_str().ok_or("任务缺 slug")?;
    if !Ctx::is_safe_slug(slug) {
        return Err(format!("非法任务 slug: {slug:?}"));
    }
    let path = journal::journal_path(&ctx.root, slug);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("建 journal 目录失败 {}: {e}", parent.display()))?;
    }
    let f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("journal 不可写 {}: {e}", path.display()))?;
    drop(f);
    Ok(())
}

/// 两阶段提交：先预检 journal 可写，再落任务；journal 追加失败时回滚任务快照。
pub(crate) fn commit_task_with_journal(
    ctx: &Ctx,
    previous: &Value,
    task: &Value,
    step: &str,
    evidence: &str,
    actor: &str,
) -> Result<(), String> {
    journal_preflight(ctx, task, step, evidence, actor)?;
    ctx.save_task(task)?;
    if let Err(e) = journal_append(ctx, task, step, evidence, actor) {
        return Err(match ctx.save_task(previous) {
            Ok(()) => e,
            Err(re) => format!("{e}；回滚任务失败：{re}"),
        });
    }
    Ok(())
}

/// 状态推进（step 门禁＋tasks 写回＋journal 只追加）。
pub(crate) fn advance(
    ctx: &Ctx,
    slug: &str,
    step: &str,
    actor: &str,
    evidence: &str,
    unblock: bool,
    mandate: &str,
) -> TaskResult<Value> {
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    if actor.trim().is_empty() {
        return Err(TaskError::usage("actor 必填（写入路径追责字段）"));
    }
    if evidence.trim().is_empty() {
        return Err(TaskError::usage("evidence 必填（FR-017：哈希/diff/对照记录/检查输出）"));
    }
    if unblock {
        task["blockers"] = json!([]);
        push_step(
            &mut task,
            json!({"step": "unblock", "status": "ok", "actor": actor, "at": now_iso(), "evidence": evidence}),
        );
        ctx.save_task(&task)?;
        return Ok(task);
    }
    if task["blockers"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err(TaskError::precondition("任务被阻塞；先 advance --unblock"));
    }
    let reg = ctx.registry()?;
    let steps = ctx.steps()?;
    if !steps.contains_key(step) {
        let mut keys: Vec<&str> = steps.keys().map(String::as_str).collect();
        keys.sort();
        return Err(TaskError::usage(format!("step 必须是 {}", keys.join("/"))));
    }
    let step = reg.try_identifier(step).unwrap_or_else(|| step.to_string());
    let kind = task["kind"].as_str().unwrap_or("");
    let order = ctx.order()?;
    let cur = task["state"].as_str().unwrap_or("").to_string();
    let prev = expected_prev(&order, &steps, kind, &step).map_err(TaskError::precondition)?;
    if let Some(p) = prev
        && cur != p
    {
        return Err(TaskError::precondition(format!(
            "step {step} 要求状态 {p}，当前 {cur}（禁止跳步）"
        )));
    }
    if !order.contains(&cur) {
        return Err(TaskError::precondition(format!("非法状态 {cur}")));
    }
    let zh = zh_doc(&task);
    // 正文门禁 fail-closed：rv-*／sg-* 步骤缺 zh_docs 一律拒绝，不得以 if-let 静默跳过。
    if (step.starts_with("rv-") || step.starts_with("sg-")) && zh.is_none() {
        return Err(TaskError::precondition(format!(
            "step {step} 需要中文正文，但任务缺 zh_docs（拒绝跳过文本门禁）"
        )));
    }
    if matches!(step.as_str(), "sg-01" | "sg-02" | "sg-03") {
        if step == "sg-03" && mandate.trim().is_empty() {
            return Err(TaskError::precondition(
                "终审须用户显式指定会话（ADR-0054）：advance --step sg-03 --mandate \"<用户指定记录：何时/何范围>\"（旧短名 r3 仍可用）；未指定时不进行终审，条目停 sg-02_checked",
            ));
        }
        competence_gate(&task, actor)?;
    }
    if matches!(step.as_str(), "rv-09" | "sg-03")
        && let Some(z) = &zh
    {
        academic_gate(ctx, z, &step)?;
    }
    if step == "rv-01"
        && let Some(z) = &zh
    {
        term_gate(ctx, z)?;
        style_gate(ctx, z)?;
    }
    if step == "ex-04" {
        source_gate(ctx, slug)?;
    }
    if step == "rv-09" && !history_steps(&task, &reg).contains("ex-04") {
        return Err(TaskError::precondition(
            "进三校前必须已有源审计记录（ex-04，原 s0，ADR-0052）：在途件先跑 sep task source-audit 补课（specs/036），新件先 advance --step ex-04",
        ));
    }
    if let Some(z) = &zh {
        axis_gate(ctx, &step, z)?;
    }
    if step == "tr-02" {
        project_spec_gate(&task)?;
        pe_gate(&task, evidence)?;
        crate::ledger::gate_task(&ctx.root, &task)?;
    }
    if step == "rv-02"
        && let Some(z) = &zh
    {
        term_gate(ctx, z)?;
        style_gate(ctx, z)?;
        audit_gate(ctx, z)?;
    }
    let target = steps
        .get(&step)
        .cloned()
        .ok_or_else(|| TaskError::precondition(format!("step {step} 无目标状态")))?;
    let previous = task.clone();
    set_state(&mut task, &target);
    let mut rec = json!({"step": step, "status": "ok", "actor": actor, "at": now_iso(), "evidence": evidence});
    if step == "sg-03" {
        rec["mandate"] = json!(mandate);
    }
    push_step(&mut task, rec);
    commit_task_with_journal(ctx, &previous, &task, &step, evidence, actor)?;
    Ok(task)
}
