//! 1.3 阶段：任务状态机与建账交割（1.3.1 变更建账／1.3.2 置空）。
//!
//! 迁移自 `tools/task_ops.py` 的 show／clear／reopen 与 `tools/baseline_audit.py`
//! 的 gate。判据是与 Python 版**输出字节一致**（JSON indent=2、键序保序、
//! 时间戳 `%Y-%m-%dT%H:%M:%SZ`）。
//!
//! 硬约束：零 unsafe（crate 级 `forbid(unsafe_code)`）；写入走
//! 「序列化→临时文件→读回比对→原子替换→再读回比对」，不留半截文件。


use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Ctx {
    pub root: PathBuf,
}

impl Ctx {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn p(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    /// `tasks/<首字符>/<slug>.json`（与 task_ops._os_path 同构）。
    fn task_path(&self, slug: &str) -> PathBuf {
        let letter = slug.chars().next().map(|c| c.to_string()).unwrap_or_else(|| "0".into());
        self.p(&format!("tasks/{letter}/{slug}.json"))
    }

    fn load_task(&self, slug: &str) -> Result<Option<Value>, String> {
        let path = self.task_path(slug);
        if !path.exists() {
            return Ok(None);
        }
        let bytes = fs::read(&path).map_err(|e| format!("读任务失败 {}: {e}", path.display()))?;
        let v = serde_json::from_slice(&bytes).map_err(|e| format!("解析任务失败 {}: {e}", path.display()))?;
        Ok(Some(v))
    }

    /// 写 JSON 并自校验：临时文件→读回比对→原子替换→再读回比对。
    fn save_task(&self, task: &Value) -> Result<(), String> {
        let slug = task.get("slug").and_then(|v| v.as_str()).ok_or("任务缺 slug")?;
        let path = self.task_path(slug);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("建目录失败 {}: {e}", dir.display()))?;
        }
        let data = to_pretty(task)?;
        let tmp = path.with_extension("json.tmp");
        {
            let mut f = fs::File::create(&tmp).map_err(|e| format!("建临时文件失败: {e}"))?;
            f.write_all(&data).map_err(|e| format!("写临时文件失败: {e}"))?;
            f.sync_all().map_err(|e| format!("fsync 失败: {e}"))?;
        }
        let back = fs::read(&tmp).map_err(|e| format!("读回临时文件失败: {e}"))?;
        if back != data {
            let _ = fs::remove_file(&tmp);
            return Err("写入自校验失败：临时文件内容不符".into());
        }
        fs::rename(&tmp, &path).map_err(|e| format!("原子替换失败 {}: {e}", path.display()))?;
        let back = fs::read(&path).map_err(|e| format!("替换后读回失败: {e}"))?;
        if back != data {
            return Err("替换后自校验失败：文件内容不符".into());
        }
        Ok(())
    }

    /// `rules/naming.json` 的 identifier → state 映射（状态机唯一事实源）。
    fn node_states(&self) -> Result<Map<String, Value>, String> {
        let path = self.p("rules/naming.json");
        let bytes = fs::read(&path).map_err(|e| format!("读 naming.json 失败: {e}"))?;
        let v: Value = serde_json::from_slice(&bytes).map_err(|e| format!("解析 naming.json 失败: {e}"))?;
        let mut out = Map::new();
        if let Some(nodes) = v.get("nodes").and_then(|n| n.as_array()) {
            for n in nodes {
                if let (Some(id), Some(st)) = (
                    n.get("identifier").and_then(|x| x.as_str()),
                    n.get("state").and_then(|x| x.as_str()),
                ) {
                    out.insert(id.to_string(), Value::String(st.to_string()));
                }
            }
        }
        Ok(out)
    }
}

/// Python `json.dumps(obj, ensure_ascii=False, indent=2)` 的等价序列化。
pub fn to_pretty(v: &Value) -> Result<Vec<u8>, String> {
    let mut s = serde_json::to_string_pretty(v).map_err(|e| format!("序列化失败: {e}"))?;
    s.push('\n');
    Ok(s.into_bytes())
}

/// UTC 时间戳 `%Y-%m-%dT%H:%M:%SZ`（与 common.utcnow_iso 同格式）。
pub fn now_iso() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, rem / 3600, (rem % 3600) / 60, rem % 60)
}

/// Howard Hinnant 的 civil_from_days（无外部依赖，避免引入 chrono）。
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// 基线 gate：该词条已登记且全部文件哈希复算通过（ADR-0045 双账语义）。
pub fn gate_passes(ctx: &Ctx, slug: &str) -> Result<(bool, Value), String> {
    let path = ctx.p("baseline/entries.json");
    if !path.exists() {
        return Ok((false, json!({"audited": 0, "error": "baseline/entries.json 不存在"})));
    }
    let bytes = fs::read(&path).map_err(|e| format!("读 entries.json 失败: {e}"))?;
    let base: Value = serde_json::from_slice(&bytes).map_err(|e| format!("解析 entries.json 失败: {e}"))?;
    let recs: Vec<&Value> = base
        .get("entries")
        .and_then(|e| e.as_array())
        .map(|a| a.iter().filter(|r| r.get("slug").and_then(|s| s.as_str()) == Some(slug)).collect())
        .unwrap_or_default();

    // 分歧账：path → 记录
    let mut div: Map<String, Value> = Map::new();
    let dp = ctx.p("baseline/en-errata/divergences.json");
    if dp.exists()
        && let Ok(b) = fs::read(&dp)
        && let Ok(v) = serde_json::from_slice::<Value>(&b)
        && let Some(arr) = v.get("divergences").and_then(|x| x.as_array())
    {
        for d in arr {
            if let Some(p) = d.get("path").and_then(|x| x.as_str()) {
                div.insert(p.to_string(), d.clone());
            }
        }
    }

    let mut ok = 0u32;
    let mut divergent = 0u32;
    let mut hash_fail: Vec<Value> = Vec::new();
    let mut missing: Vec<Value> = Vec::new();

    for r in &recs {
        let files = r.get("files").and_then(|f| f.as_array()).cloned().unwrap_or_default();
        for f in files {
            let rel = f.get("path").and_then(|p| p.as_str()).unwrap_or("");
            let want = f.get("sha256").and_then(|s| s.as_str()).unwrap_or("");
            let full = ctx.p(rel);
            if !full.exists() {
                missing.push(json!({"slug": slug, "path": rel}));
                continue;
            }
            let actual = sha256_file(&full)?;
            if actual == want {
                ok += 1;
            } else if let Some(d) = div.get(rel) {
                let l = d.get("local_sha256").and_then(|x| x.as_str()).unwrap_or("");
                let u = d.get("upstream_sha256").and_then(|x| x.as_str()).unwrap_or("");
                if l == actual && u == want {
                    divergent += 1;
                } else {
                    hash_fail.push(json!({"slug": slug, "path": rel, "recorded": want,
                        "actual": actual, "note": "已登记分歧但账目不符（须修账/搬运）"}));
                }
            } else {
                hash_fail.push(json!({"slug": slug, "path": rel, "recorded": want,
                    "actual": actual, "note": "与原始钉不符且未登记分歧（ADR-0045）"}));
            }
        }
    }

    let out = json!({
        "audited": recs.len(),
        "hash_ok": ok,
        "divergent_registered": divergent,
        "hash_fail": hash_fail,
        "missing_files": missing,
        "at": now_iso(),
    });
    let pass = !recs.is_empty() && hash_fail_is_empty(&out) && missing_is_empty(&out);
    Ok((pass, out))
}

fn hash_fail_is_empty(v: &Value) -> bool {
    v.get("hash_fail").and_then(|x| x.as_array()).map(|a| a.is_empty()).unwrap_or(false)
}

fn missing_is_empty(v: &Value) -> bool {
    v.get("missing_files").and_then(|x| x.as_array()).map(|a| a.is_empty()).unwrap_or(false)
}

fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut f = fs::File::open(path).map_err(|e| format!("打开失败 {}: {e}", path.display()))?;
    let mut h = Sha256::new();
    let mut buf = [0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf).map_err(|e| format!("读失败 {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}

// ---------- 命令 ----------

pub fn show(ctx: &Ctx, slug: &str) -> Result<Value, String> {
    ctx.load_task(slug)?.ok_or_else(|| format!("任务不存在: {slug}"))
}

/// 1.3.2 置空：仅留 H1，state → cleared。
pub fn clear(ctx: &Ctx, slug: &str) -> Result<Value, String> {
    let mut task = ctx.load_task(slug)?.ok_or_else(|| format!("任务不存在: {slug}"))?;
    if task.get("kind").and_then(|k| k.as_str()) != Some("retranslate") {
        return Err("clear 仅适用于 retranslate 任务".into());
    }
    if task.get("state").and_then(|s| s.as_str()) != Some("pending") {
        return Err(format!(
            "clear 要求状态 pending，当前 {}",
            task.get("state").and_then(|s| s.as_str()).unwrap_or("?")
        ));
    }
    if let Some(b) = task.get("blockers").and_then(|x| x.as_array())
        && !b.is_empty()
    {
        return Err(format!("任务被阻塞: {}；先 advance --unblock", Value::Array(b.clone())));
    }
    let (pass, report) = gate_passes(ctx, slug)?;
    if !pass {
        return Err(format!("基线 gate 未通过: {report}"));
    }
    let zh = task
        .get("zh_doc")
        .and_then(|z| z.as_str())
        .ok_or("中文文档未指定")?
        .to_string();
    let full = if Path::new(&zh).is_absolute() { PathBuf::from(&zh) } else { ctx.p(&zh) };
    if !full.exists() {
        return Err(format!("中文文档缺失: {zh:?}"));
    }
    let text = fs::read_to_string(&full).map_err(|e| format!("读中文文档失败: {e}"))?;
    let first = text.split('\n').next().unwrap_or("");
    if !first.starts_with("# ") {
        return Err(format!("首行不是 H1，拒绝清空: {}", full.display()));
    }
    let new_text = format!("{}\n", first.trim_end());
    fs::write(&full, new_text).map_err(|e| format!("写中文文档失败: {e}"))?;

    set_state(&mut task, "cleared");
    push_step(&mut task, json!({"step": "clear", "status": "ok", "actor": "task_ops",
        "at": now_iso(), "evidence": "baseline gate: hash_ok"}));
    ctx.save_task(&task)?;
    Ok(task)
}

/// 1.3.1 打回 pending：质量返工或上游同步（ADR-0033/0050/0051）。
pub fn reopen(
    ctx: &Ctx,
    slug: &str,
    reason: &str,
    actor: &str,
    upstream_sync: bool,
) -> Result<Value, String> {
    let mut task = ctx.load_task(slug)?.ok_or_else(|| format!("任务不存在: {slug}"))?;
    if task.get("kind").and_then(|k| k.as_str()) != Some("retranslate") {
        return Err("reopen 仅适用于 retranslate 任务".into());
    }
    let state = task.get("state").and_then(|s| s.as_str()).unwrap_or("?").to_string();
    if reason.trim().is_empty() {
        return Err("reopen 必须写明返工原因（--reason）".into());
    }
    if upstream_sync {
        if matches!(state.as_str(), "pending" | "cleared" | "done") {
            return Err(format!(
                "reopen --upstream-sync 适用于在途状态；当前 {state}"
            ));
        }
        if !is_known_state(ctx, &state)? {
            return Err(format!("未知状态 {state}（naming.json 未登记）"));
        }
    } else if state != "done" {
        return Err(format!("reopen 要求状态 done，当前 {state}（在途件遇上游同步用 --upstream-sync，ADR-0051）"));
    }
    if let Some(b) = task.get("blockers").and_then(|x| x.as_array())
        && !b.is_empty()
    {
        return Err(format!("任务被阻塞: {}；先 advance --unblock", Value::Array(b.clone())));
    }
    set_state(&mut task, "pending");
    let mut step = json!({"step": "reopen", "status": "ok", "actor": actor,
        "at": now_iso(), "evidence": reason});
    if upstream_sync {
        step["bypass"] = json!("upstream-sync（ADR-0051 R3：在途吸收上游同步）");
    }
    push_step(&mut task, step);
    ctx.save_task(&task)?;
    Ok(task)
}

fn is_known_state(ctx: &Ctx, state: &str) -> Result<bool, String> {
    let m = ctx.node_states()?;
    Ok(m.values().any(|v| v.as_str() == Some(state)))
}

fn set_state(task: &mut Value, s: &str) {
    if let Some(o) = task.as_object_mut() {
        o.insert("state".into(), Value::String(s.into()));
    }
}

fn push_step(task: &mut Value, step: Value) {
    if let Some(o) = task.as_object_mut() {
        match o.get_mut("steps").and_then(|v| v.as_array_mut()) {
            Some(a) => a.push(step),
            None => {
                o.insert("steps".into(), Value::Array(vec![step]));
            }
        }
    }
}
