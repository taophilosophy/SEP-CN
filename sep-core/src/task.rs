//! 1.3 阶段：任务状态机与建账交割（1.3.1 变更建账／1.3.2 置空）。
//!
//! 迁移自 `tools/task_ops.py` 的 show／clear／reopen 与 `tools/baseline_audit.py`
//! 的 gate。判据是与 Python 版**输出字节一致**（JSON indent=2、键序保序、
//! 时间戳 `%Y-%m-%dT%H:%M:%SZ`）。
//!
//! 硬约束：零 unsafe（crate 级 `forbid(unsafe_code)`）；写入走
//! 「序列化→临时文件→读回比对→原子替换→再读回比对」，不留半截文件。

use crate::journal::{self, Registry};
use crate::{EXIT_OK, checks};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// 任务命令错误分类（073-A2.5）：与 Python `task_ops.py` 退出码对齐。
///
/// Python 映射：`TaskNotFound`→1、`UsageError`→2、`PreconditionError`→3；
/// IO／序列化等内部错误归 `Internal`（3，与 Python 未捕获异常同档）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskErrorKind {
    NotFound,
    Usage,
    Precondition,
    Internal,
}

#[derive(Debug)]
pub struct TaskError {
    pub kind: TaskErrorKind,
    pub message: String,
}

impl TaskError {
    pub fn new(kind: TaskErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(TaskErrorKind::NotFound, message)
    }

    pub fn usage(message: impl Into<String>) -> Self {
        Self::new(TaskErrorKind::Usage, message)
    }

    pub fn precondition(message: impl Into<String>) -> Self {
        Self::new(TaskErrorKind::Precondition, message)
    }

    /// 与 Python main 的 `except` 分支同值。
    pub fn exit_code(&self) -> i32 {
        match self.kind {
            TaskErrorKind::NotFound => 1,
            TaskErrorKind::Usage => 2,
            TaskErrorKind::Precondition | TaskErrorKind::Internal => 3,
        }
    }
}

impl std::fmt::Display for TaskError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for TaskError {}

impl From<String> for TaskError {
    fn from(message: String) -> Self {
        Self::new(TaskErrorKind::Internal, message)
    }
}

impl From<&str> for TaskError {
    fn from(message: &str) -> Self {
        Self::new(TaskErrorKind::Internal, message)
    }
}

pub type TaskResult<T> = Result<T, TaskError>;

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

    /// 任务 slug 的字符白名单：统一由 [`crate::slug::is_valid`] 单点定义。
    fn is_safe_slug(slug: &str) -> bool {
        crate::slug::is_valid(slug)
    }

    /// `tasks/<首字符>/<slug>.json`（与 task_ops._os_path 同构）。
    fn task_path(&self, slug: &str) -> PathBuf {
        let letter = slug.chars().next().map(|c| c.to_string()).unwrap_or_else(|| "0".into());
        self.p(&format!("tasks/{letter}/{slug}.json"))
    }

    fn load_task(&self, slug: &str) -> Result<Option<Value>, String> {
        if !Self::is_safe_slug(slug) {
            return Err(format!("非法任务 slug: {slug:?}"));
        }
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
        if !Self::is_safe_slug(slug) {
            return Err(format!("非法任务 slug: {slug:?}"));
        }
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

    fn registry(&self) -> Result<Registry, String> {
        Registry::load(&self.root)
    }

    fn pipeline(&self) -> Result<Value, String> {
        let path = self.p("rules/pipeline.json");
        let text = fs::read_to_string(&path).map_err(|e| format!("读 pipeline.json 失败: {e}"))?;
        serde_json::from_str(&text).map_err(|e| format!("解析 pipeline.json 失败: {e}"))
    }

    /// ORDER：边界（pending／cleared／done）＋ pipeline 节点链中有状态映射的节点。
    fn order(&self) -> Result<Vec<String>, String> {
        let reg = self.registry()?;
        let pipe = self.pipeline()?;
        let nodes: Vec<&Value> = pipe["nodes"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
        let mut chain = Vec::new();
        let mut cur = nodes
            .iter()
            .find(|n| n["prev"].as_str().is_none())
            .and_then(|n| n["id"].as_str());
        while let Some(c) = cur {
            chain.push(c.to_string());
            let next: Vec<&str> = nodes
                .iter()
                .filter(|n| n["prev"].as_str() == Some(c))
                .filter_map(|n| n["id"].as_str())
                .collect();
            cur = if next.len() == 1 { Some(next[0]) } else { None };
        }
        let mut order = vec!["pending".to_string(), "cleared".to_string()];
        for n in &chain {
            if let Some(st) = reg.node_to_state.get(n) {
                order.push(st.clone());
            }
        }
        order.push("done".to_string());
        Ok(order)
    }

    /// STEPS：全部 aliases／name／identifier → 状态名，另加 done。
    fn steps(&self) -> Result<HashMap<String, String>, String> {
        let reg = self.registry()?;
        let mut out: HashMap<String, String> = reg
            .by_alias
            .iter()
            .filter_map(|(alias, id)| reg.node_to_state.get(id).map(|st| (alias.clone(), st.clone())))
            .collect();
        out.insert("done".to_string(), "done".to_string());
        Ok(out)
    }
}

/// Python `json.dumps(obj, ensure_ascii=False, indent=2)` 的等价序列化（无末换行）。
pub fn to_pretty(v: &Value) -> Result<Vec<u8>, String> {
    Ok(serde_json::to_string_pretty(v)
        .map_err(|e| format!("序列化失败: {e}"))?
        .into_bytes())
}

/// UTC 时间戳 `%Y-%m-%dT%H:%M:%SZ`（与 common.utcnow_iso 同格式）。
pub fn now_iso() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        y,
        m,
        d,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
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

// 基线 gate：该词条已登记且全部文件哈希复算通过（ADR-0045 双账语义）。
// 073-A3.1：测试专用门禁旁路（对齐 Python 测试的 monkeypatch；每测试线程独立）。
#[cfg(test)]
thread_local! {
    static TEST_GATE_BYPASS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static TEST_GATE_CALLS: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
    static TEST_GATE_FAIL: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
    static TEST_GATE_REAL: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
fn gates_bypassed() -> bool {
    TEST_GATE_BYPASS.with(|b| b.get())
}

#[cfg(test)]
fn set_gate_bypass(on: bool) {
    TEST_GATE_BYPASS.with(|b| b.set(on));
}

#[cfg(test)]
fn gate_is_real(name: &str) -> bool {
    TEST_GATE_REAL.with(|g| g.get()) == Some(name)
}

#[cfg(test)]
fn bypass_hit(name: &'static str) -> Result<(), String> {
    TEST_GATE_CALLS.with(|c| c.borrow_mut().push(name));
    if TEST_GATE_FAIL.with(|f| f.get()) == Some(name) {
        return Err(format!("{name} gate 未通过"));
    }
    Ok(())
}

pub fn gate_passes(ctx: &Ctx, slug: &str) -> Result<(bool, Value), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("clear") {
        return Ok((true, json!({"bypass": true})));
    }

    let path = ctx.p("baseline/entries.json");
    if !path.exists() {
        return Ok((false, json!({"audited": 0, "error": "baseline/entries.json 不存在"})));
    }
    let bytes = fs::read(&path).map_err(|e| format!("读 entries.json 失败: {e}"))?;
    let base: Value = serde_json::from_slice(&bytes).map_err(|e| format!("解析 entries.json 失败: {e}"))?;
    let recs: Vec<&Value> = base
        .get("entries")
        .and_then(|e| e.as_array())
        .map(|a| {
            a.iter()
                .filter(|r| r.get("slug").and_then(|s| s.as_str()) == Some(slug))
                .collect()
        })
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
    v.get("hash_fail")
        .and_then(|x| x.as_array())
        .map(|a| a.is_empty())
        .unwrap_or(false)
}

fn missing_is_empty(v: &Value) -> bool {
    v.get("missing_files")
        .and_then(|x| x.as_array())
        .map(|a| a.is_empty())
        .unwrap_or(false)
}

fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut f = fs::File::open(path).map_err(|e| format!("打开失败 {}: {e}", path.display()))?;
    let mut h = Sha256::new();
    let mut buf = [0u8; 1 << 16];
    loop {
        let n = f
            .read(&mut buf)
            .map_err(|e| format!("读失败 {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(crate::hex_lower(h.finalize()))
}

/// 准备同目录临时文件（写满＋fsync＋读回比对），尚未替换目标。
fn prepare_atomic_write(path: &Path, text: &str) -> Result<PathBuf, String> {
    let dir = path
        .parent()
        .ok_or_else(|| format!("路径无父目录: {}", path.display()))?;
    let name = path
        .file_name()
        .map(|x| x.to_string_lossy().to_string())
        .unwrap_or_default();
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let written = (|| -> Result<(), String> {
        let mut f = fs::File::create(&tmp).map_err(|e| format!("建临时文件失败 {}: {e}", tmp.display()))?;
        f.write_all(text.as_bytes())
            .map_err(|e| format!("写临时文件失败 {}: {e}", tmp.display()))?;
        f.sync_all().map_err(|e| format!("fsync 失败 {}: {e}", tmp.display()))?;
        Ok(())
    })();
    if let Err(e) = written {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    let back = fs::read(&tmp).map_err(|e| format!("读回临时文件失败 {}: {e}", tmp.display()))?;
    if back != text.as_bytes() {
        let _ = fs::remove_file(&tmp);
        return Err("写入自校验失败：临时文件内容不符".into());
    }
    Ok(tmp)
}

fn commit_atomic_write(tmp: &Path, path: &Path) -> Result<(), String> {
    fs::rename(tmp, path).map_err(|e| {
        let _ = fs::remove_file(tmp);
        format!("原子替换失败 {}: {e}", path.display())
    })
}

/// 中文文档原子写：临时文件→fsync→读回→rename→读回。
fn write_text_atomic(path: &Path, text: &str) -> Result<(), String> {
    let tmp = prepare_atomic_write(path, text)?;
    commit_atomic_write(&tmp, path)?;
    let back = fs::read(path).map_err(|e| format!("替换后读回失败 {}: {e}", path.display()))?;
    if back != text.as_bytes() {
        return Err("替换后自校验失败：文件内容不符".into());
    }
    Ok(())
}

// ---------- 命令 ----------

pub fn show(ctx: &Ctx, slug: &str) -> TaskResult<Value> {
    ctx.load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))
}

/// 1.3.2 置空：仅留 H1，state → cleared。
pub fn clear(ctx: &Ctx, slug: &str) -> TaskResult<Value> {
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    if task.get("kind").and_then(|k| k.as_str()) != Some("retranslate") {
        return Err(TaskError::precondition("clear 仅适用于 retranslate 任务"));
    }
    if task.get("state").and_then(|s| s.as_str()) != Some("pending") {
        return Err(TaskError::precondition(format!(
            "clear 要求状态 pending，当前 {}",
            task.get("state").and_then(|s| s.as_str()).unwrap_or("?")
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
    let (pass, report) = gate_passes(ctx, slug)?;
    if !pass {
        return Err(TaskError::precondition(format!("基线 gate 未通过: {report}")));
    }
    let zh = zh_doc(&task).ok_or_else(|| TaskError::precondition("中文文档未指定"))?;
    let full = if Path::new(&zh).is_absolute() {
        PathBuf::from(&zh)
    } else {
        ctx.p(&zh)
    };
    if !full.exists() || !full.is_file() {
        return Err(TaskError::precondition(format!("中文文档缺失: {zh:?}")));
    }
    // 包含性校验（078 审计 RS-ZH-ABS-WRITE）：任务 JSON 的 zh_docs 不可信——绝对路径、
    // `..` 与符号链接都不许把 clear 的写盘带出仓库根。
    let root_canon = fs::canonicalize(&ctx.root).map_err(|e| format!("解析仓库根失败: {e}"))?;
    let full_canon = fs::canonicalize(&full).map_err(|e| format!("解析中文文档路径失败: {e}"))?;
    if !full_canon.starts_with(&root_canon) {
        return Err(TaskError::precondition(format!("中文文档越出仓库根，拒绝清空: {zh:?}")));
    }
    let text = fs::read_to_string(&full).map_err(|e| format!("读中文文档失败: {e}"))?;
    let first = text.split('\n').next().unwrap_or("");
    if !first.starts_with("# ") {
        return Err(TaskError::precondition(format!(
            "首行不是 H1，拒绝清空: {}",
            full.display()
        )));
    }
    let new_text = format!("{}\n", first.trim_end());
    let previous = task.clone();
    let tmp = prepare_atomic_write(&full, &new_text)?;

    set_state(&mut task, "cleared");
    push_step(
        &mut task,
        json!({"step": "clear", "status": "ok", "actor": "task_ops",
        "at": now_iso(), "evidence": "baseline gate: hash_ok"}),
    );
    if let Err(e) = ctx.save_task(&task) {
        let _ = fs::remove_file(&tmp);
        return Err(e.into());
    }
    if let Err(e) = commit_atomic_write(&tmp, &full) {
        let _ = ctx.save_task(&previous);
        return Err(e.into());
    }
    let back = fs::read(&full).map_err(|e| format!("替换后读回失败: {e}"))?;
    if back != new_text.as_bytes() {
        let _ = ctx.save_task(&previous);
        let _ = write_text_atomic(&full, &text);
        return Err("替换后自校验失败：中文文档内容不符".into());
    }
    Ok(task)
}

/// 1.3.1 打回 pending：质量返工或上游同步（ADR-0033/0050/0051）。
pub fn reopen(ctx: &Ctx, slug: &str, reason: &str, actor: &str, upstream_sync: bool) -> TaskResult<Value> {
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

// ---------- task_ops 状态机扩展（advance／block／revert-state／source-audit／competence） ----------

fn gate_ok(env: crate::Envelope, label: &str) -> Result<(), String> {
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

fn history_steps(task: &Value, reg: &Registry) -> HashSet<String> {
    let mut out = HashSet::new();
    for s in task["steps"].as_array().into_iter().flatten() {
        let v = s["step"].as_str().unwrap_or("");
        out.insert(reg.try_identifier(v).unwrap_or_else(|| v.to_string()));
    }
    out
}

fn expected_prev(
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

fn axis_gate(ctx: &Ctx, step: &str, zh: &str) -> Result<(), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("axis") {
        return bypass_hit("axis");
    }
    let paths = vec![zh.to_string()];
    let env = match step {
        "rv-03" => checks::cite::run(&ctx.root, Some(&paths), false, true, false, None),
        "rv-04" => checks::logic::run(&ctx.root, Some(&paths), false, true, 0, None),
        "rv-05" => checks::grammar::run(&ctx.root, Some(&paths), false, true, None),
        "rv-06" => checks::register::run(&ctx.root, Some(&paths), false, true, None),
        "rv-07" => checks::measure::run(&ctx.root, Some(&paths), false, true, None),
        "rv-08" => checks::punct::run(&ctx.root, Some(&paths), false, true, None),
        _ => return Ok(()),
    };
    gate_ok(env, step)
}

fn term_gate(ctx: &Ctx, zh: &str) -> Result<(), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("term") {
        return bypass_hit("term");
    }
    // `check terms --docs` 定点核销（与 Python `_term_gate` 同参），不再全库跑。
    let docs = vec![zh.to_string()];
    gate_ok(
        checks::terms::run(&ctx.root, None, None, &docs, None),
        "术语一致性（s2.4 校次）",
    )
}

fn style_gate(ctx: &Ctx, zh: &str) -> Result<(), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("style") {
        return bypass_hit("style");
    }
    let paths = vec![zh.to_string()];
    gate_ok(checks::pairs::run(&ctx.root, false, true, &paths), "体例轴结构/勘误")?;
    gate_ok(checks::style::run(&ctx.root, &paths, false), "正文体例")
}

fn audit_gate(ctx: &Ctx, zh: &str) -> Result<(), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("audit") {
        return bypass_hit("audit");
    }
    let paths = vec![zh.to_string()];
    gate_ok(checks::math_zh::run(&ctx.root, &paths, false), "公式体例")?;
    gate_ok(checks::style::run(&ctx.root, &paths, false), "体例预检")
}

fn academic_gate(ctx: &Ctx, zh: &str, step: &str) -> Result<(), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("academic") {
        return bypass_hit("academic");
    }
    let paths = vec![zh.to_string()];
    gate_ok(checks::academic::run(&ctx.root, Some(&paths), true), "学术规范")?;
    gate_ok(
        checks::math_zh::run(&ctx.root, &paths, true),
        &format!("公式体例（{step} 校次）"),
    )
}

fn source_gate(ctx: &Ctx, slug: &str) -> Result<(), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("source") {
        return bypass_hit("source");
    }
    let slugs = vec![slug.to_string()];
    gate_ok(checks::en_integrity::run(&ctx.root, false, &slugs), "en 包完整性")?;
    gate_ok(
        checks::en_source::run(&ctx.root, false, false, false, &slugs),
        "HTML 本体审计",
    )
}

const PROJECT_SPEC_FIELDS: [&str; 16] = [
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
const RISK_LEVELS: [&str; 3] = ["A 高", "B 中", "C 低／内部"];
const PE_LEVELS: [&str; 3] = ["full", "light", "n/a（人工翻译）"];

fn project_spec_gate(task: &Value) -> Result<(), String> {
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

fn pe_gate(task: &Value, evidence: &str) -> Result<(), String> {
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

fn competence_gate(task: &Value, actor: &str) -> Result<(), String> {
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

fn journal_append(ctx: &Ctx, task: &Value, step: &str, evidence: &str, actor: &str) -> Result<(), String> {
    let reg = ctx.registry()?;
    let Some(ev) = journal::step_to_event(&reg, step, evidence, &now_iso(), actor, "main") else {
        return Ok(());
    };
    let slug = task["slug"].as_str().ok_or("任务缺 slug")?;
    journal::append_event(&ctx.root, slug, ev)?;
    Ok(())
}

/// 预检 journal 事件可构造且目标文件可追加，避免任务状态已落盘而事件写不进去。
fn journal_preflight(ctx: &Ctx, task: &Value, step: &str, evidence: &str, actor: &str) -> Result<(), String> {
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
fn commit_task_with_journal(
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
        let _ = ctx.save_task(previous);
        return Err(e);
    }
    Ok(())
}

/// 状态推进（step 门禁＋tasks 写回＋journal 只追加）。
pub fn advance(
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

/// 调度侧阻塞登记。
pub fn block(ctx: &Ctx, slug: &str, reason: &str) -> TaskResult<Value> {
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
pub fn revert_state(ctx: &Ctx, slug: &str, to_state: &str, reason: &str, actor: &str) -> TaskResult<Value> {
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
pub fn source_audit(ctx: &Ctx, slug: &str, actor: &str, evidence: &str) -> TaskResult<Value> {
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

/// task_plan 只读决策面：ORDER／STEPS／expected_prev（T034 验收对拍用）。
pub fn plan(ctx: &Ctx) -> TaskResult<Value> {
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
pub fn competence(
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

fn build_project_spec(pe_level: &str, overrides: &Map<String, Value>) -> Value {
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

fn version_pin(ctx: &Ctx, slug: &str) -> Result<Value, String> {
    #[cfg(test)]
    if gates_bypassed() {
        return Ok(json!({
            "pubinfo_date": "Aug 9, 2026",
            "archive_edition": "Fall 2026",
            "sha256": "0".repeat(64),
        }));
    }
    let path = ctx.p("baseline/entries.json");
    let text = fs::read_to_string(&path).map_err(|_| "baseline/entries.json 不存在，先建立基线".to_string())?;
    let base: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let rec = base["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|e| e["slug"].as_str() == Some(slug))
        .ok_or_else(|| format!("词条 {slug} 不在基线中（先 fetch_entry）"))?;
    let date = rec["pubinfo"]["substantive_revision"]
        .as_str()
        .or_else(|| rec["pubinfo"]["first_published"].as_str());
    let sha = rec["files"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|f| f["kind"].as_str() == Some("main"))
        .and_then(|f| f["sha256"].as_str());
    Ok(json!({
        "pubinfo_date": date,
        "archive_edition": rec["archive_edition"],
        "sha256": sha,
    }))
}

/// SUMMARY → zh 相对路径；一、二级匹配（三级英文标题匹配见 T034 余项）。
fn find_zh_doc(ctx: &Ctx, slug: &str, title_en: Option<&str>) -> Option<String> {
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

/// 从基线取英文标题（Python `_baseline_title` 同源）。
fn baseline_title(ctx: &Ctx, slug: &str) -> Option<String> {
    let text = fs::read_to_string(ctx.p("baseline/entries.json")).ok()?;
    let base: Value = serde_json::from_str(&text).ok()?;
    base["entries"]
        .as_array()?
        .iter()
        .find(|e| e["slug"].as_str() == Some(slug))
        .and_then(|e| e["title"].as_str())
        .map(str::to_string)
}

/// 由 catalog bundle 的包内文件清单推导原子内 en 清单（主文在首，其余按路径排序）。
fn scope_from_bundle(slug: &str, files: &[Value]) -> Vec<String> {
    let letter = slug.chars().next().map(|c| c.to_string()).unwrap_or_else(|| "1".into());
    let main = format!("en/{letter}/{slug}.md");
    let mut set = std::collections::BTreeSet::new();
    for item in files {
        let Some(name) = item.get("file").and_then(Value::as_str) else {
            continue;
        };
        if !name.ends_with(".html") {
            continue;
        }
        let base = &name[..name.len() - 5];
        // notes.html 是脚注承载，en 转换并入主文（073-G1 判例），不是独立原子。
        if base == "notes" {
            continue;
        }
        set.insert(if base == "index" {
            main.clone()
        } else {
            format!("en/{letter}/{slug}.{base}.md")
        });
    }
    let mut out: Vec<String> = set.into_iter().collect();
    out.sort_by_key(|p| (*p != main, p.clone()));
    out
}

fn load_bundle_map(root: &Path) -> Result<HashMap<String, Vec<Value>>, String> {
    let path = root.join("baseline/bundles.json");
    let text = fs::read_to_string(&path).map_err(|e| format!("读 {} 失败: {e}", path.display()))?;
    let doc: Value = serde_json::from_str(&text).map_err(|e| format!("解析 bundles.json 失败: {e}"))?;
    let mut out = HashMap::new();
    if let Some(obj) = doc.get("bundles").and_then(Value::as_object) {
        for (slug, files) in obj {
            out.insert(slug.clone(), files.as_array().cloned().unwrap_or_default());
        }
    }
    Ok(out)
}

fn task_scope_files(root: &Path, slug: &str) -> Vec<String> {
    let Ok(map) = load_bundle_map(root) else {
        return Vec::new();
    };
    map.get(slug)
        .map(|files| scope_from_bundle(slug, files))
        .unwrap_or_default()
}

/// 073-A5.6 字段回填与旧字段清理（`zh_docs`／`scope_files`；`--drop-legacy` 移除 `zh_doc`）。
///
/// 默认干跑，`go=true` 才写回；写回走 `Ctx::save_task` 原子替换。对每个
/// `tasks/*/*.json`（排除 `manifests/`）的 `retranslate` 任务：
/// - `zh_docs` 取已有 `zh_docs` 或旧 `zh_doc` 单值转列表（若两者皆空则保持空）；
/// - `scope_files` 由 `baseline/bundles.json` 投影推导并核对盘面存在；
/// - 只有字段变化或需要移除 `zh_doc` 时才写，保证幂等。
pub fn backfill_fields(root: &Path, go: bool, drop_legacy: bool) -> TaskResult<Value> {
    let bundles = load_bundle_map(root).map_err(TaskError::from)?;
    let ctx = Ctx::new(root);
    let tasks_dir = root.join("tasks");
    let mut paths: Vec<PathBuf> = Vec::new();
    let dirs = fs::read_dir(&tasks_dir).map_err(|e| format!("读 tasks/ 失败: {e}"))?;
    for d in dirs.flatten() {
        let p = d.path();
        if !p.is_dir() || d.file_name().to_string_lossy() == "manifests" {
            continue;
        }
        let files = fs::read_dir(&p).map_err(|e| format!("读 {} 失败: {e}", p.display()))?;
        for f in files.flatten() {
            let fp = f.path();
            if fp.extension().and_then(|x| x.to_str()) == Some("json") && fp.is_file() {
                paths.push(fp);
            }
        }
    }
    paths.sort();
    let mut tasks = 0usize;
    let mut skipped = 0usize;
    let mut changed = 0usize;
    let mut written = 0usize;
    let mut missing: Vec<Value> = Vec::new();
    let mut no_bundle: Vec<String> = Vec::new();
    let mut pending: Vec<Value> = Vec::new();
    for path in paths {
        let bytes = fs::read(&path).map_err(|e| format!("读 {} 失败: {e}", path.display()))?;
        let mut task: Value =
            serde_json::from_slice(&bytes).map_err(|e| format!("解析 {} 失败: {e}", path.display()))?;
        let Some(slug) = task.get("slug").and_then(Value::as_str).map(str::to_string) else {
            continue;
        };
        if task.get("kind").and_then(Value::as_str) != Some("retranslate") {
            continue;
        }
        tasks += 1;
        let old_zh_docs = task.get("zh_docs").cloned();
        let old_scope = task.get("scope_files").cloned();
        let has_legacy = task.get("zh_doc").is_some();
        let zh = old_zh_docs
            .as_ref()
            .and_then(Value::as_array)
            .and_then(|a| a.first())
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
            .or_else(|| {
                task.get("zh_doc")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .map(str::to_string)
            });
        let new_zh_docs = match zh {
            Some(z) => json!([z]),
            None => old_zh_docs.clone().unwrap_or_else(|| json!([])),
        };
        let files = bundles.get(&slug);
        if files.is_none() {
            no_bundle.push(slug.clone());
        }
        let scope = scope_from_bundle(&slug, files.map(Vec::as_slice).unwrap_or(&[]));
        let missing_paths: Vec<String> = scope.iter().filter(|p| !root.join(p).is_file()).cloned().collect();
        if !missing_paths.is_empty() {
            missing.push(json!({"slug": slug, "paths": missing_paths}));
        }
        let new_scope = json!(scope);
        let mut changed_this = old_zh_docs.as_ref() != Some(&new_zh_docs) || old_scope.as_ref() != Some(&new_scope);
        if drop_legacy && has_legacy {
            changed_this = true;
        }
        if !changed_this {
            skipped += 1;
            continue;
        }
        changed += 1;
        if go {
            // 保持既有键序：仅移除 zh_doc、原位更新 zh_docs／scope_files，缺失时追加到末尾。
            let old = std::mem::take(&mut task);
            let mut obj = Map::new();
            if let Value::Object(old_obj) = old {
                for (k, v) in old_obj {
                    if k == "zh_doc" && drop_legacy {
                        continue;
                    }
                    if k == "zh_docs" {
                        obj.insert(k, new_zh_docs.clone());
                        continue;
                    }
                    if k == "scope_files" {
                        obj.insert(k, new_scope.clone());
                        continue;
                    }
                    obj.insert(k, v);
                }
                if !obj.contains_key("zh_docs") {
                    obj.insert("zh_docs".to_string(), new_zh_docs);
                }
                if !obj.contains_key("scope_files") {
                    obj.insert("scope_files".to_string(), new_scope);
                }
                task = Value::Object(obj);
            }
            pending.push(task);
        }
    }
    if !missing.is_empty() || !no_bundle.is_empty() {
        return Err(TaskError::precondition(format!(
            "字段回填未闭合：missing={} no_bundle={}（样本：{}）",
            missing.len(),
            no_bundle.len(),
            no_bundle
                .first()
                .cloned()
                .or_else(|| missing.first().map(|v| v.to_string()))
                .unwrap_or_default()
        )));
    }
    if go {
        for task in &pending {
            ctx.save_task(task).map_err(TaskError::from)?;
            written += 1;
        }
    }
    Ok(json!({
        "go": go,
        "drop_legacy": drop_legacy,
        "tasks": tasks,
        "skipped": skipped,
        "changed": changed,
        "written": written,
    }))
}

/// 建账（1.3.1）。kind 仅 retranslate（ADR-0068 W5）。
pub fn create(
    ctx: &Ctx,
    slug: &str,
    kind: &str,
    zh_doc: Option<&str>,
    translation_mode: &str,
    pe_level: &str,
    pe_system: &str,
    pe_disclosure: &str,
    spec_overrides: &Map<String, Value>,
    ledger_required: bool,
) -> TaskResult<Value> {
    if kind != "retranslate" {
        return Err(TaskError::usage(
            "kind 仅支持 retranslate（update 死序列已删，ADR-0068 W5；上游修订走 reopen --upstream-sync，ADR-0051）",
        ));
    }
    if !matches!(translation_mode, "human" | "llm-pe") {
        return Err(TaskError::usage(
            "translation_mode 仅支持 human／llm-pe（ADR-0084 D2=B）",
        ));
    }
    if translation_mode == "llm-pe" && pe_system.trim().is_empty() {
        return Err(TaskError::usage(
            "llm-pe 任务须给 --pe-system（引擎与版本，ADR-0084 D2=B）",
        ));
    }
    if ctx.load_task(slug)?.is_some() {
        return Err(TaskError::precondition(format!("任务已存在: {slug}")));
    }
    let want_pe = if translation_mode == "llm-pe" {
        pe_level
    } else {
        "n/a（人工翻译）"
    };
    if let Some(v) = spec_overrides.get("pe_level").and_then(|v| v.as_str())
        && !v.trim().is_empty()
        && v != want_pe
    {
        return Err(TaskError::usage(
            "project_spec.pe_level 须与 --pe-level／translation_mode 一致（ADR-0093）",
        ));
    }
    for (key, value) in spec_overrides {
        if !PROJECT_SPEC_FIELDS.contains(&key.as_str()) {
            return Err(TaskError::usage(format!("未知 project_spec 字段: {key}")));
        }
        if value.as_str().map(str::trim).unwrap_or("").is_empty() {
            return Err(TaskError::usage(format!("project_spec.{key} 不得为空")));
        }
    }
    let spec = build_project_spec(want_pe, spec_overrides);
    let mut task = json!({
        "slug": slug,
        "kind": kind,
        "state": "pending",
        "translation_mode": translation_mode,
        "ledger_required": ledger_required,
        "project_spec": spec,
        "steps": [],
        "blockers": [],
        "created_at": now_iso(),
    });
    if translation_mode == "llm-pe" {
        task["pe"] = json!({
            "level": pe_level,
            "system": pe_system,
            "disclosure": if pe_disclosure.trim().is_empty() { "tr-02 evidence" } else { pe_disclosure },
        });
    }
    task["version_pin"] = version_pin(ctx, slug).map_err(TaskError::precondition)?;
    let resolved_zh = match zh_doc {
        Some(z) => Some(z.to_string()),
        None => find_zh_doc(ctx, slug, baseline_title(ctx, slug).as_deref()).map(|z| format!("zh/{z}")),
    };
    // 073-A5.6：`zh_docs` 为唯一中文文档字段（主文在首）；`scope_files` 为原子内 en 清单。
    task["zh_docs"] = match resolved_zh.as_deref() {
        Some(z) if !z.trim().is_empty() => json!([z]),
        _ => json!([]),
    };
    task["scope_files"] = json!(task_scope_files(ctx.root.as_path(), slug));
    ctx.save_task(&task)?;
    Ok(task)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-task-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("rules")).unwrap();
        fs::create_dir_all(root.join("tasks").join("a")).unwrap();
        fs::create_dir_all(root.join("zh").join("a")).unwrap();
        fs::create_dir_all(root.join("journal").join("a")).unwrap();
        fs::write(root.join("zh").join("a").join("a.md"), "# A\n").unwrap();
        let naming = json!({
            "nodes": [
                {"identifier": "x1", "name": "step.one", "aliases": ["s1"], "state": "x1_checked"}
            ],
            "state_aliases": {"old": "x1_checked"},
            "revert_checkpoints": ["x1"]
        });
        let pipe = json!({"nodes": [{"id": "x1", "prev": null}]});
        fs::write(
            root.join("rules").join("naming.json"),
            serde_json::to_string(&naming).unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("rules").join("pipeline.json"),
            serde_json::to_string(&pipe).unwrap(),
        )
        .unwrap();
        let task = json!({
            "slug": "a",
            "kind": "retranslate",
            "zh_docs": ["zh/a/a.md"],
            "state": "cleared",
            "translation_mode": "human",
            "steps": [],
            "blockers": [],
            "created_at": "2026-01-01T00:00:00Z"
        });
        fs::write(
            root.join("tasks").join("a").join("a.json"),
            serde_json::to_string_pretty(&task).unwrap() + "\n",
        )
        .unwrap();
        root
    }

    struct Bypass;

    impl Bypass {
        fn new() -> Self {
            set_gate_bypass(true);
            TEST_GATE_CALLS.with(|c| c.borrow_mut().clear());
            TEST_GATE_FAIL.with(|f| f.set(None));
            TEST_GATE_REAL.with(|g| g.set(None));
            Self
        }
    }

    impl Drop for Bypass {
        fn drop(&mut self) {
            set_gate_bypass(false);
            TEST_GATE_FAIL.with(|f| f.set(None));
            TEST_GATE_REAL.with(|g| g.set(None));
        }
    }

    const MANDATE: &str = "用户 2026-11-15 指定本会话终审（ADR-0054）";

    fn take_calls() -> Vec<&'static str> {
        TEST_GATE_CALLS.with(|c| std::mem::take(&mut *c.borrow_mut()))
    }

    fn fail_gate(name: &'static str) {
        TEST_GATE_FAIL.with(|f| f.set(Some(name)));
    }

    fn real_gate(name: &'static str) {
        TEST_GATE_REAL.with(|g| g.set(Some(name)));
    }

    fn go(ctx: &Ctx, slug: &str, steps: &[&str], actor: &str) {
        for st in steps {
            advance(ctx, slug, st, actor, "e", false, "").unwrap();
        }
    }

    fn qchain(ctx: &Ctx, slug: &str, actor: &str) {
        for st in ["q1", "q2", "q3", "q4", "q5", "q6"] {
            advance(ctx, slug, st, actor, "六轴凭证", false, "").unwrap();
        }
    }

    fn competence_all(ctx: &Ctx, slug: &str, actors: &[&str]) {
        for a in actors {
            competence(ctx, slug, a, "测试资格", "测试经验", "测试哲学", "测试培训").unwrap();
        }
    }

    fn review(ctx: &Ctx, slug: &str, translator: &str, first: &str, second: &str) {
        let _ = translator;
        competence_all(ctx, slug, &[first, second, "rev3"]);
        advance(ctx, slug, "r1", first, "e", false, "").unwrap();
        advance(ctx, slug, "r2", second, "e", false, "").unwrap();
    }

    fn to_s3(ctx: &Ctx, slug: &str, actor: &str) {
        clear(ctx, slug).unwrap();
        go(ctx, slug, &["s0", "draft", "s1", "s2", "s24"], actor);
        advance(ctx, slug, "audit", actor, "三向比对记录；冷置回读＋密度统计", false, "").unwrap();
        qchain(ctx, slug, actor);
        advance(ctx, slug, "s3", actor, "e", false, "").unwrap();
    }

    fn to_s24(ctx: &Ctx, slug: &str) {
        clear(ctx, slug).unwrap();
        go(ctx, slug, &["s0", "draft", "s1", "s2", "s24"], "t");
    }

    fn journal_passes(root: &Path, slug: &str) -> Vec<String> {
        let mut out = Vec::new();
        if let Ok(dirs) = fs::read_dir(root.join("journal")) {
            for d in dirs.flatten() {
                let f = d.path().join(format!("{slug}.ndjson"));
                if let Ok(text) = fs::read_to_string(&f) {
                    for line in text.lines() {
                        if let Ok(v) = serde_json::from_str::<Value>(line)
                            && v["type"] == "pass"
                            && let Some(n) = v["node"].as_str()
                        {
                            out.push(n.to_string());
                        }
                    }
                }
            }
        }
        out
    }

    #[test]
    fn s3_requires_s0_history() {
        let _b = Bypass::new();
        let root = setup_full("s0history");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "s0b", "zh/a/a.md");
        let mut task = ctx.load_task("s0b").unwrap().unwrap();
        task["state"] = json!("rv-02_checked");
        task["steps"] = json!(["clear", "draft", "s1", "s2", "s24", "s25"]
            .iter()
            .map(|st| json!({"step": st, "status": "ok", "actor": "t", "at": "2026-11-01T00:00:00Z", "evidence": "e"}))
            .collect::<Vec<_>>());
        ctx.save_task(&task).unwrap();
        assert!(advance(&ctx, "s0b", "s3", "t", "e", false, "").is_err());
        let t = source_audit(&ctx, "s0b", "t", "specs/036 补课凭证").unwrap();
        assert_eq!(t["state"], "rv-02_checked");
        let n = t["steps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| ["s0", "ex-04"].contains(&s["step"].as_str().unwrap()))
            .count();
        assert_eq!(n, 1);
        qchain(&ctx, "s0b", "t");
        assert_eq!(
            advance(&ctx, "s0b", "s3", "t", "e", false, "").unwrap()["state"],
            "rv-09_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn reopen_then_clear_full_flow() {
        let _b = Bypass::new();
        let root = setup_full("reopen");
        let ctx = Ctx::new(&root);
        fs::write(root.join("zh/a/r.md"), "# 测试标题\n\n旧译文。\n").unwrap();
        new_task(&ctx, &root, "r", "zh/a/r.md");
        to_s3(&ctx, "r", "t");
        review(&ctx, "r", "t", "rev1", "rev2");
        advance(&ctx, "r", "r3", "rev3", "冷置重读", false, MANDATE).unwrap();
        advance(&ctx, "r", "done", "t", "e", false, "").unwrap();
        assert!(reopen(&ctx, "r", "", "t", false).is_err());
        let t = reopen(&ctx, "r", "语体不合规：正文文言", "t", false).unwrap();
        assert_eq!(t["state"], "pending");
        assert_eq!(t["steps"].as_array().unwrap().last().unwrap()["step"], "reopen");
        assert_eq!(
            t["steps"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|s| s["step"] == "done")
                .count(),
            1
        );
        let t = clear(&ctx, "r").unwrap();
        assert_eq!(t["state"], "cleared");
        assert_eq!(fs::read_to_string(root.join("zh/a/r.md")).unwrap(), "# 测试标题\n");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn journal_double_write_consistency() {
        let _b = Bypass::new();
        let root = setup_full("journal");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "jw", "zh/a/a.md");
        to_s3(&ctx, "jw", "t");
        review(&ctx, "jw", "t", "rev1", "rev2");
        assert_eq!(
            journal_passes(&root, "jw"),
            [
                "ex-04", "tr-02", "tr-03", "tr-04", "rv-01", "rv-02", "rv-03", "rv-04", "rv-05", "rv-06", "rv-07",
                "rv-08", "rv-09", "sg-01", "sg-02"
            ]
        );
        assert_eq!(show(&ctx, "jw").unwrap()["state"], "sg-02_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn done_requires_r3() {
        let _b = Bypass::new();
        let root = setup_full("done");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "e", "zh/a/a.md");
        to_s3(&ctx, "e", "t");
        assert!(advance(&ctx, "e", "done", "t", "跳步收口", false, "").is_err());
        competence_all(&ctx, "e", &["rev1", "rev2", "rev3"]);
        advance(&ctx, "e", "r1", "rev1", "e", false, "").unwrap();
        advance(&ctx, "e", "r2", "rev2", "e", false, "").unwrap();
        advance(&ctx, "e", "r3", "rev3", "冷置重读", false, MANDATE).unwrap();
        assert_eq!(
            advance(&ctx, "e", "done", "t", "e", false, "").unwrap()["state"],
            "done"
        );
        assert!(advance(&ctx, "e", "done", "t", "重复收口", false, "").is_err());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn r3_requires_user_mandate() {
        let _b = Bypass::new();
        let root = setup_full("mandate");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "m", "zh/a/a.md");
        to_s3(&ctx, "m", "t");
        review(&ctx, "m", "t", "rev1", "rev2");
        assert!(advance(&ctx, "m", "r3", "rev3", "自作主张终审", false, "").is_err());
        assert_eq!(show(&ctx, "m").unwrap()["state"], "sg-02_checked");
        let t = advance(&ctx, "m", "r3", "rev3", "冷置重读", false, MANDATE).unwrap();
        assert_eq!(t["state"], "sg-03_checked");
        assert_eq!(t["steps"].as_array().unwrap().last().unwrap()["mandate"], MANDATE);
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn r3_same_actor_allowed_after_exemption() {
        let _b = Bypass::new();
        let root = setup_full("sameactor");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "i1", "zh/a/a.md");
        to_s3(&ctx, "i1", "t");
        review(&ctx, "i1", "t", "rev1", "rev2");
        competence_all(&ctx, "i1", &["t"]);
        let t = advance(
            &ctx,
            "i1",
            "r3",
            "t",
            "单审：初译兼终审，方法为全量回读，局限为同源盲区",
            false,
            MANDATE,
        )
        .unwrap();
        assert_eq!(t["state"], "sg-03_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn r3_same_as_first_review_allowed() {
        let _b = Bypass::new();
        let root = setup_full("firstreview");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "i3", "zh/a/a.md");
        to_s3(&ctx, "i3", "w");
        review(&ctx, "i3", "w", "rev1", "rev2");
        let t = advance(&ctx, "i3", "r3", "rev1", "单审：初审兼终审", false, MANDATE).unwrap();
        assert_eq!(t["state"], "sg-03_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn audit_step_required_before_s3() {
        let _b = Bypass::new();
        let root = setup_full("auditstep");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "a1", "zh/a/a.md");
        clear(&ctx, "a1").unwrap();
        go(&ctx, "a1", &["s0", "draft", "s1", "s2", "s24"], "t");
        assert!(advance(&ctx, "a1", "s3", "t", "跳过审计", false, "").is_err());
        assert_eq!(
            advance(&ctx, "a1", "audit", "t", "三向比对记录；冷置回读＋密度统计", false, "").unwrap()["state"],
            "rv-02_checked"
        );
        qchain(&ctx, "a1", "t");
        assert_eq!(
            advance(&ctx, "a1", "s3", "t", "e", false, "").unwrap()["state"],
            "rv-09_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn audit_same_actor_allowed_without_compensation() {
        let _b = Bypass::new();
        let root = setup_full("auditsame");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "n1", "zh/a/a.md");
        to_s24(&ctx, "n1");
        let t = advance(
            &ctx,
            "n1",
            "audit",
            "t",
            "三向比对记录；单审，局限为同源盲区",
            false,
            "",
        )
        .unwrap();
        assert_eq!(t["state"], "rv-02_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn r3_independence_cross_actor() {
        let _b = Bypass::new();
        let root = setup_full("indep");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "i2", "zh/a/a.md");
        to_s3(&ctx, "i2", "w");
        review(&ctx, "i2", "w", "rev1", "rev2");
        let t = advance(&ctx, "i2", "r3", "rev3", "e", false, MANDATE).unwrap();
        assert_eq!(t["state"], "sg-03_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn reopen_upstream_sync_from_s25() {
        let _b = Bypass::new();
        let root = setup_full("upstream");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "u2", "zh/a/a.md");
        to_s24(&ctx, "u2");
        assert_eq!(
            advance(&ctx, "u2", "audit", "rev", "e", false, "").unwrap()["state"],
            "rv-02_checked"
        );
        assert!(reopen(&ctx, "u2", "上游修订", "t", false).is_err());
        let t = reopen(&ctx, "u2", "上游实质修订，compare/u.json 在案", "t", true).unwrap();
        assert_eq!(t["state"], "pending");
        assert!(t["steps"].as_array().unwrap().iter().any(|s| {
            s.get("bypass")
                .and_then(|b| b.as_str())
                .is_some_and(|b| b.starts_with("upstream-sync"))
        }));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn reopen_upstream_sync_rejects_done_and_blocked() {
        let _b = Bypass::new();
        let root = setup_full("upstream2");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "u3", "zh/a/a.md");
        clear(&ctx, "u3").unwrap();
        go(&ctx, "u3", &["s0", "draft"], "t");
        block(&ctx, "u3", "挂起核查").unwrap();
        assert!(reopen(&ctx, "u3", "上游修订", "t", true).is_err());
        new_task(&ctx, &root, "u4", "zh/a/a.md");
        to_s3(&ctx, "u4", "t");
        review(&ctx, "u4", "t", "rev1", "rev2");
        advance(&ctx, "u4", "r3", "rev3", "e", false, MANDATE).unwrap();
        advance(&ctx, "u4", "done", "t", "e", false, "").unwrap();
        assert!(reopen(&ctx, "u4", "上游修订", "t", true).is_err());
        assert_eq!(
            reopen(&ctx, "u4", "上游实质修订", "t", false).unwrap()["state"],
            "pending"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn competence_required_for_reviews() {
        let _b = Bypass::new();
        let root = setup_full("competence");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "c1", "zh/a/a.md");
        to_s3(&ctx, "c1", "t");
        assert!(advance(&ctx, "c1", "r1", "rev1", "e", false, "").is_err());
        competence_all(&ctx, "c1", &["rev1"]);
        advance(&ctx, "c1", "r1", "rev1", "e", false, "").unwrap();
        assert!(advance(&ctx, "c1", "r2", "rev2", "e", false, "").is_err());
        competence_all(&ctx, "c1", &["rev2"]);
        advance(&ctx, "c1", "r2", "rev2", "e", false, "").unwrap();
        assert!(advance(&ctx, "c1", "r3", "rev3", "e", false, "").is_err());
        competence_all(&ctx, "c1", &["rev3"]);
        assert_eq!(
            advance(&ctx, "c1", "r3", "rev3", "e", false, MANDATE).unwrap()["state"],
            "sg-03_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn review_same_actor_allowed_after_exemption() {
        let _b = Bypass::new();
        let root = setup_full("same-review");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "c2", "zh/a/a.md");
        to_s3(&ctx, "c2", "t");
        competence_all(&ctx, "c2", &["t", "rev1", "rev2", "rev3"]);
        advance(&ctx, "c2", "r1", "t", "单审：初译兼初审", false, "").unwrap();
        advance(&ctx, "c2", "r2", "rev1", "e", false, "").unwrap();
        assert_eq!(
            advance(&ctx, "c2", "r3", "rev1", "单审：初审兼终审", false, MANDATE).unwrap()["state"],
            "sg-03_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn review_allows_redo_actor() {
        let _b = Bypass::new();
        let root = setup_full("redo");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "i4", "zh/a/a.md");
        to_s3(&ctx, "i4", "t");
        competence_all(&ctx, "i4", &["rev1", "rev2", "rev3"]);
        advance(&ctx, "i4", "r1", "rev1", "旧初审", false, "").unwrap();
        let mut t = ctx.load_task("i4").unwrap().unwrap();
        t["steps"].as_array_mut().unwrap().push(json!({
            "step": "sg-01", "status": "ok", "actor": "rev2",
            "at": "2026-11-29T00:00:00Z", "evidence": "全量重审（取代旧步）"
        }));
        ctx.save_task(&t).unwrap();
        assert_eq!(
            advance(&ctx, "i4", "r2", "rev2", "单审：重审者兼复审", false, "").unwrap()["state"],
            "sg-02_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn s25_refires_three_axes_and_style_failure() {
        let _b = Bypass::new();
        let root = setup_full("s25");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "s25a", "zh/a/a.md");
        to_s24(&ctx, "s25a");
        take_calls();
        assert_eq!(
            advance(&ctx, "s25a", "s25", "t", "两轴比对记录", false, "").unwrap()["state"],
            "rv-02_checked"
        );
        let mut calls = take_calls();
        calls.sort_unstable();
        assert_eq!(calls, ["audit", "axis", "style", "term"]);
        new_task(&ctx, &root, "s25b", "zh/a/a.md");
        to_s24(&ctx, "s25b");
        advance(&ctx, "s25b", "s25", "t", "e", false, "").unwrap();
        let t = revert_state(
            &ctx,
            "s25b",
            "s2.4_termchecked",
            "体例归一全量回退（specs/039 P8）",
            "t",
        )
        .unwrap();
        assert_eq!(t["state"], "rv-01_checked");
        take_calls();
        assert_eq!(
            advance(&ctx, "s25b", "s25", "t", "体例轴增项并入 s25", false, "").unwrap()["state"],
            "rv-02_checked"
        );
        let mut calls = take_calls();
        calls.sort_unstable();
        assert_eq!(calls, ["audit", "axis", "style", "term"]);
        new_task(&ctx, &root, "s25c", "zh/a/a.md");
        to_s24(&ctx, "s25c");
        fail_gate("style");
        assert!(advance(&ctx, "s25c", "s25", "t", "e", false, "").is_err());
        assert_eq!(show(&ctx, "s25c").unwrap()["state"], "rv-01_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn clear_gate_rejected_without_baseline() {
        let _b = Bypass::new();
        real_gate("clear");
        let root = setup_full("cleargate");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "no-baseline-xyz", "zh/a/a.md");
        assert!(clear(&ctx, "no-baseline-xyz").is_err());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn audit_gate_blocks_bare_dollar() {
        let _b = Bypass::new();
        real_gate("audit");
        let root = setup_full("dollar");
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        fs::create_dir_all(root.join("tools/data")).unwrap();
        for name in ["sep-macro-names.json", "mathjax3-macros.json"] {
            fs::copy(repo.join("tools/data").join(name), root.join("tools/data").join(name)).unwrap();
        }
        let ctx = Ctx::new(&root);
        fs::write(root.join("zh/a/g.md"), "# 测试标题\n\n值 $x 未配对。\n").unwrap();
        new_task(&ctx, &root, "g1", "zh/a/g.md");
        clear(&ctx, "g1").unwrap();
        fs::write(root.join("zh/a/g.md"), "# 测试标题\n\n值 $x 未配对。\n").unwrap();
        go(&ctx, "g1", &["s0", "draft", "s1", "s2", "s24"], "t");
        assert!(advance(&ctx, "g1", "audit", "t", "三向比对记录", false, "").is_err());
        fs::write(root.join("zh/a/g2.md"), "# 测试标题\n\n值 $x$ 配对完好。\n").unwrap();
        new_task(&ctx, &root, "g2", "zh/a/g2.md");
        clear(&ctx, "g2").unwrap();
        fs::write(root.join("zh/a/g2.md"), "# 测试标题\n\n值 $x$ 配对完好。\n").unwrap();
        go(&ctx, "g2", &["s0", "draft", "s1", "s2", "s24"], "t");
        assert_eq!(
            advance(&ctx, "g2", "audit", "t", "三向比对记录；冷置回读＋密度统计", false, "").unwrap()["state"],
            "rv-02_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn llm_pe_draft_requires_pe_evidence() {
        let _b = Bypass::new();
        let root = setup_full("pe");
        let ctx = Ctx::new(&root);
        create(
            &ctx,
            "pe",
            "retranslate",
            Some("zh/a/a.md"),
            "llm-pe",
            "full",
            "test-engine 1.0",
            "",
            &Map::new(),
            false,
        )
        .unwrap();
        clear(&ctx, "pe").unwrap();
        advance(&ctx, "pe", "s0", "t", "e", false, "").unwrap();
        assert!(advance(&ctx, "pe", "draft", "t", "直接成稿", false, "").is_err());
        let t = advance(
            &ctx,
            "pe",
            "draft",
            "t",
            "译后编辑：全文 PE 复核；引擎 test-engine 1.0",
            false,
            "",
        )
        .unwrap();
        assert_eq!(t["state"], "tr-02_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn llm_pe_light_requires_basis() {
        let _b = Bypass::new();
        let root = setup_full("pelight");
        let ctx = Ctx::new(&root);
        create(
            &ctx,
            "pe2",
            "retranslate",
            Some("zh/a/a.md"),
            "llm-pe",
            "light",
            "test-engine 1.0",
            "",
            &Map::new(),
            false,
        )
        .unwrap();
        clear(&ctx, "pe2").unwrap();
        advance(&ctx, "pe2", "s0", "t", "e", false, "").unwrap();
        assert!(advance(&ctx, "pe2", "draft", "t", "PE 轻编辑", false, "").is_err());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn project_spec_enum_and_pe_conflict() {
        let _b = Bypass::new();
        let root = setup_full("specenum");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "ps8", "zh/a/a.md");
        let mut t = ctx.load_task("ps8").unwrap().unwrap();
        t["project_spec"]["risk_level"] = json!("X");
        ctx.save_task(&t).unwrap();
        clear(&ctx, "ps8").unwrap();
        advance(&ctx, "ps8", "s0", "t", "e", false, "").unwrap();
        assert!(advance(&ctx, "ps8", "draft", "t", "e", false, "").is_err());
        let mut ov = Map::new();
        ov.insert("pe_level".to_string(), json!("light"));
        assert!(
            create(
                &ctx,
                "ps9",
                "retranslate",
                Some("zh/a/a.md"),
                "llm-pe",
                "full",
                "test 1.0",
                "",
                &ov,
                false,
            )
            .is_err()
        );
        fs::remove_dir_all(&root).ok();
    }

    /// 全量 naming／pipeline（模拟生产步骤面），门禁由 Bypass 关闭。
    fn setup_full(tag: &str) -> PathBuf {
        let root = setup(tag);
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        fs::copy(repo.join("rules/naming.json"), root.join("rules/naming.json")).unwrap();
        fs::copy(repo.join("rules/pipeline.json"), root.join("rules/pipeline.json")).unwrap();
        root
    }

    fn new_task(ctx: &Ctx, root: &Path, slug: &str, zh: &str) -> Value {
        let _ = fs::remove_dir_all(root.join("tasks").join(slug));
        create(
            ctx,
            slug,
            "retranslate",
            Some(zh),
            "human",
            "full",
            "",
            "",
            &Map::new(),
            false,
        )
        .unwrap()
    }

    #[test]
    fn draft_requires_s0() {
        let _b = Bypass::new();
        let root = setup_full("s0");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "b", "zh/a/a.md");
        clear(&ctx, "b").unwrap();
        assert!(advance(&ctx, "b", "draft", "t", "e", false, "").is_err());
        let out = advance(&ctx, "b", "s0", "t", "源审计记录", false, "").unwrap();
        assert_eq!(out["state"], "ex-04_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn advance_happy_path_states() {
        let _b = Bypass::new();
        let root = setup_full("happy");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "b2", "zh/a/a.md");
        clear(&ctx, "b2").unwrap();
        assert_eq!(
            advance(&ctx, "b2", "s0", "t", "源审计记录", false, "").unwrap()["state"],
            "ex-04_checked"
        );
        advance(&ctx, "b2", "draft", "t", "e", false, "").unwrap();
        assert_eq!(
            advance(&ctx, "b2", "s1", "t", "对照记录", false, "").unwrap()["state"],
            "tr-03_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn create_rejects_update_kind() {
        let _b = Bypass::new();
        let root = setup_full("update");
        let ctx = Ctx::new(&root);
        let err = create(
            &ctx,
            "u",
            "update",
            Some("zh/a/a.md"),
            "human",
            "full",
            "",
            "",
            &Map::new(),
            false,
        )
        .unwrap_err();
        assert!(err.message.contains("retranslate"), "{err}");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn advance_requires_actor_and_evidence() {
        let _b = Bypass::new();
        let root = setup_full("actor");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "f", "zh/a/a.md");
        clear(&ctx, "f").unwrap();
        assert!(advance(&ctx, "f", "draft", "", "e", false, "").is_err());
        assert!(advance(&ctx, "f", "draft", "t", "", false, "").is_err());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn block_unblock_and_clear_rejection() {
        let _b = Bypass::new();
        let root = setup_full("block");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "d", "zh/a/a.md");
        block(&ctx, "d", "等待术语裁定").unwrap();
        assert!(clear(&ctx, "d").is_err());
        let out = advance(&ctx, "d", "", "t", "裁定完成", true, "").unwrap();
        assert_eq!(out["blockers"].as_array().map(|a| a.len()), Some(0));
        clear(&ctx, "d").unwrap();
        advance(&ctx, "d", "s0", "t", "e", false, "").unwrap();
        assert_eq!(
            advance(&ctx, "d", "draft", "t", "e", false, "").unwrap()["state"],
            "tr-02_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn clear_keeps_h1_only() {
        let _b = Bypass::new();
        let root = setup_full("clearh1");
        let ctx = Ctx::new(&root);
        fs::write(root.join("zh/a/c.md"), "# 测试标题\n\n旧正文。\n").unwrap();
        new_task(&ctx, &root, "c", "zh/a/c.md");
        clear(&ctx, "c").unwrap();
        assert_eq!(fs::read_to_string(root.join("zh/a/c.md")).unwrap(), "# 测试标题\n");
        assert_eq!(show(&ctx, "c").unwrap()["state"], "cleared");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn clear_keeps_zh_intact_when_task_save_fails() {
        let _b = Bypass::new();
        let root = setup_full("clear-atomic");
        let ctx = Ctx::new(&root);
        fs::write(root.join("zh/a/c.md"), "# 测试标题\n\n旧正文不可丢。\n").unwrap();
        new_task(&ctx, &root, "c", "zh/a/c.md");
        // 把任务 JSON 的 slug 改成非法值，使 save_task 在校验时失败。
        let mut task = ctx.load_task("c").unwrap().unwrap();
        task["slug"] = json!("../bad");
        fs::write(
            root.join("tasks/c/c.json"),
            serde_json::to_string_pretty(&task).unwrap() + "\n",
        )
        .unwrap();
        assert!(clear(&ctx, "c").is_err(), "任务写盘失败应报错");
        assert_eq!(
            fs::read_to_string(root.join("zh/a/c.md")).unwrap(),
            "# 测试标题\n\n旧正文不可丢。\n",
            "任务写盘失败时中文正文不得被截断"
        );
        let leftovers: Vec<_> = fs::read_dir(root.join("zh/a"))
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "失败后不得残留临时文件: {leftovers:?}");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn journal_failure_leaves_task_state_unchanged() {
        let _b = Bypass::new();
        let root = setup_full("journal-fail");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "jf", "zh/a/a.md");
        clear(&ctx, "jf").unwrap();
        // 把 journal 目标堵成目录，使其不可追加。
        fs::create_dir_all(root.join("journal/j/jf.ndjson")).unwrap();

        let before = ctx.load_task("jf").unwrap().unwrap();
        assert!(advance(&ctx, "jf", "s0", "t", "源审计记录", false, "").is_err());
        let after = ctx.load_task("jf").unwrap().unwrap();
        assert_eq!(after["state"], before["state"], "advance 失败不得改状态");
        assert_eq!(after["steps"], before["steps"], "advance 失败不得追加 steps");

        let mut t = after.clone();
        t["state"] = json!("rv-02_checked");
        t["steps"] = json!([]);
        ctx.save_task(&t).unwrap();
        assert!(source_audit(&ctx, "jf", "t", "补课凭证").is_err());
        let after = ctx.load_task("jf").unwrap().unwrap();
        assert_eq!(after["state"], "rv-02_checked");
        assert!(after["steps"].as_array().is_some_and(|a| a.is_empty()));

        let mut t = after.clone();
        t["state"] = json!("done");
        t["steps"] = json!([{"step":"done","status":"ok","actor":"t","at":"2026-01-01T00:00:00Z","evidence":"e"}]);
        ctx.save_task(&t).unwrap();
        assert!(reopen(&ctx, "jf", "返工", "t", false).is_err());
        let after = ctx.load_task("jf").unwrap().unwrap();
        assert_eq!(after["state"], "done");
        assert_eq!(after["steps"].as_array().map(Vec::len), Some(1));

        let mut t = after.clone();
        t["state"] = json!("sg-02_checked");
        t["steps"] = json!([
            {"step":"tr-04","status":"ok","actor":"t","at":"2026-01-01T00:00:00Z","evidence":"e"},
            {"step":"sg-02","status":"ok","actor":"t","at":"2026-01-01T00:00:00Z","evidence":"e"}
        ]);
        ctx.save_task(&t).unwrap();
        assert!(revert_state(&ctx, "jf", "rv-01_checked", "回退依据", "t").is_err());
        let after = ctx.load_task("jf").unwrap().unwrap();
        assert_eq!(after["state"], "sg-02_checked");
        assert_eq!(after["steps"].as_array().map(Vec::len), Some(2));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn source_audit_makeup_rules() {
        let _b = Bypass::new();
        let root = setup_full("makeup");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "c2", "zh/a/a.md");
        assert!(source_audit(&ctx, "c2", "t", "e").is_err());
        clear(&ctx, "c2").unwrap();
        assert!(source_audit(&ctx, "c2", "t", "e").is_err());
        advance(&ctx, "c2", "s0", "t", "源审计记录", false, "").unwrap();
        advance(&ctx, "c2", "draft", "t", "e", false, "").unwrap();
        assert!(source_audit(&ctx, "c2", "t", "e").is_err());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn project_spec_defaults_and_overrides() {
        let _b = Bypass::new();
        let root = setup_full("spec");
        let ctx = Ctx::new(&root);
        let t = new_task(&ctx, &root, "p1", "zh/a/a.md");
        for k in PROJECT_SPEC_FIELDS {
            assert!(!t["project_spec"][k].as_str().unwrap_or("").trim().is_empty(), "{k}");
        }
        let mut ov = Map::new();
        ov.insert("audience".to_string(), json!("测试受众"));
        let t = create(
            &ctx,
            "p2",
            "retranslate",
            Some("zh/a/a.md"),
            "human",
            "full",
            "",
            "",
            &ov,
            false,
        )
        .unwrap();
        assert_eq!(t["project_spec"]["audience"], "测试受众");
        let mut bad = Map::new();
        bad.insert("bogus".to_string(), json!("x"));
        assert!(
            create(
                &ctx,
                "p3",
                "retranslate",
                Some("zh/a/a.md"),
                "human",
                "full",
                "",
                "",
                &bad,
                false,
            )
            .is_err()
        );
        let mut blank = Map::new();
        blank.insert("purpose".to_string(), json!("  "));
        assert!(
            create(
                &ctx,
                "p4",
                "retranslate",
                Some("zh/a/a.md"),
                "human",
                "full",
                "",
                "",
                &blank,
                false,
            )
            .is_err()
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn expected_prev_q_chain() {
        let _b = Bypass::new();
        let root = setup_full("prev");
        let ctx = Ctx::new(&root);
        let order = ctx.order().unwrap();
        let steps = ctx.steps().unwrap();
        assert_eq!(
            expected_prev(&order, &steps, "retranslate", "rv-05")
                .unwrap()
                .as_deref(),
            Some("rv-04_checked")
        );
        assert_eq!(
            expected_prev(&order, &steps, "retranslate", "rv-09")
                .unwrap()
                .as_deref(),
            Some("rv-08_checked")
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn order_and_steps_derive_from_pipeline_and_naming() {
        let root = setup("order");
        let ctx = Ctx::new(&root);
        assert_eq!(ctx.order().unwrap(), vec!["pending", "cleared", "x1_checked", "done"]);
        let steps = ctx.steps().unwrap();
        assert_eq!(steps.get("s1").map(String::as_str), Some("x1_checked"));
        assert_eq!(steps.get("x1").map(String::as_str), Some("x1_checked"));
        assert_eq!(steps.get("done").map(String::as_str), Some("done"));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn advance_rejects_skip_and_accepts_cleared() {
        let root = setup("advance");
        let ctx = Ctx::new(&root);
        let mut task: Value = serde_json::from_str(&fs::read_to_string(root.join("tasks/a/a.json")).unwrap()).unwrap();
        task["state"] = json!("pending");
        ctx.save_task(&task).unwrap();
        let err = advance(&ctx, "a", "s1", "tester", "evidence", false, "").unwrap_err();
        assert!(err.message.contains("要求状态 cleared"), "{err}");
        task["state"] = json!("cleared");
        ctx.save_task(&task).unwrap();
        let out = advance(&ctx, "a", "s1", "tester", "evidence", false, "").unwrap();
        assert_eq!(out["state"], "x1_checked");
        assert_eq!(out["steps"][0]["step"], "x1");
        let journal = fs::read_to_string(root.join("journal/a/a.ndjson")).unwrap();
        assert!(journal.contains("\"type\":\"pass\""));
        assert!(journal.contains("\"node\":\"x1\""));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn block_and_competence_roundtrip() {
        let root = setup("misc");
        let ctx = Ctx::new(&root);
        let out = block(&ctx, "a", "waiting").unwrap();
        assert_eq!(out["blockers"][0], "waiting");
        let out = competence(&ctx, "a", "tester", "q", "e", "d", "t").unwrap();
        assert_eq!(out["competences"]["tester"]["qualification"], "q");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn source_audit_requires_non_entry_state() {
        let root = setup("source");
        let ctx = Ctx::new(&root);
        let err = source_audit(&ctx, "a", "tester", "evidence").unwrap_err();
        assert!(
            err.message.contains("pending/cleared") || err.message.contains("状态 cleared"),
            "{err}"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn to_pretty_matches_python_indent2_without_trailing_newline() {
        let v = json!({"a": 1, "b": ["x"]});
        let got = String::from_utf8(to_pretty(&v).unwrap()).unwrap();
        assert_eq!(got, "{\n  \"a\": 1,\n  \"b\": [\n    \"x\"\n  ]\n}");
        assert!(!got.ends_with('\n'));
    }

    #[test]
    fn create_builds_spec_and_version_pin() {
        let root = setup("create");
        fs::remove_file(root.join("tasks/a/a.json")).unwrap();
        fs::write(root.join("zh/SUMMARY.md"), "* [A](a/a.md)\n").unwrap();
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::write(
            root.join("baseline/entries.json"),
            serde_json::to_string(&json!({"entries": [{
                "slug": "a",
                "pubinfo": {"substantive_revision": "2024-01-01", "first_published": "2023-01-01"},
                "archive_edition": "e1",
                "files": [{"kind": "main", "sha256": "abc"}]
            }]}))
            .unwrap(),
        )
        .unwrap();
        let ctx = Ctx::new(&root);
        let empty = Map::new();
        let out = create(&ctx, "a", "retranslate", None, "human", "full", "", "", &empty, false).unwrap();
        assert_eq!(out["state"], "pending");
        assert_eq!(out["zh_docs"][0], "zh/a/a.md");
        assert!(out.get("zh_doc").is_none());
        assert_eq!(out["project_spec"]["pe_level"], "n/a（人工翻译）");
        assert_eq!(out["version_pin"]["sha256"], "abc");
        assert_eq!(out["version_pin"]["archive_edition"], "e1");
        let err = create(&ctx, "a", "retranslate", None, "human", "full", "", "", &empty, false).unwrap_err();
        assert!(err.message.contains("任务已存在"), "{err}");
        fs::remove_dir_all(&root).ok();
    }

    // 073-A3.1：对齐 `test_task_ops.py` 的门禁函数组。

    fn spec_task(pe_level: &str) -> Value {
        json!({
            "slug": "a",
            "translation_mode": "human",
            "project_spec": {
                "language_pair": "en → zh-Hans", "content_type": "x", "audience": "a",
                "purpose": "p", "subject_field": "s", "terminology_basis": "t",
                "register": "r", "workflow": "w", "pe_level": pe_level, "qa_level": "q",
                "pre_edit": "e", "risk_level": "B 中", "confidentiality": "c",
                "delivery": "d", "communication": "m", "qualifications": "q"
            }
        })
    }

    #[test]
    fn project_spec_gate_blocks_missing_field() {
        let mut task = spec_task("n/a（人工翻译）");
        task["project_spec"]["audience"] = json!("");
        let err = project_spec_gate(&task).unwrap_err();
        assert!(err.contains("缺项 audience"), "{err}");
    }

    #[test]
    fn project_spec_gate_rejects_bad_risk_level() {
        let mut task = spec_task("n/a（人工翻译）");
        task["project_spec"]["risk_level"] = json!("X 未知");
        let err = project_spec_gate(&task).unwrap_err();
        assert!(err.contains("risk_level"), "{err}");
    }

    #[test]
    fn pe_gate_requires_system_and_evidence_keyword() {
        let mut task = json!({
            "slug": "a",
            "translation_mode": "llm-pe",
            "pe": {"level": "full", "system": "", "disclosure": "tr-02"}
        });
        let err = pe_gate(&task, "evidence").unwrap_err();
        assert!(err.contains("engine") || err.contains("引擎"), "{err}");
        task["pe"]["system"] = json!("model-x");
        let err = pe_gate(&task, "evidence").unwrap_err();
        assert!(err.contains("译后编辑") || err.contains("PE"), "{err}");
        assert!(pe_gate(&task, "译后编辑 evidence").is_ok());
    }

    #[test]
    fn pe_gate_light_requires_basis() {
        let task = json!({
            "slug": "a",
            "translation_mode": "llm-pe",
            "pe": {"level": "light", "system": "m", "disclosure": "d"}
        });
        let err = pe_gate(&task, "PE evidence").unwrap_err();
        assert!(err.contains("light_basis"), "{err}");
    }

    #[test]
    fn competence_gate_requires_four_fields() {
        let task = json!({
            "slug": "a",
            "competences": {"tester": {"qualification": "q", "experience": "", "domain": "d", "training": "t"}}
        });
        let err = competence_gate(&task, "tester").unwrap_err();
        assert!(err.contains("experience"), "{err}");
        let ok = json!({
            "slug": "a",
            "competences": {"tester": {"qualification": "q", "experience": "e", "domain": "d", "training": "t"}}
        });
        assert!(competence_gate(&ok, "tester").is_ok());
    }

    #[test]
    fn backfill_fields_populates_scope_and_drops_legacy() {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-task-fields-{}-{n}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tasks/a")).unwrap();
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::create_dir_all(root.join("en/a")).unwrap();
        fs::create_dir_all(root.join("zh/a")).unwrap();
        fs::write(root.join("zh/a/a.md"), "# A\n").unwrap();
        fs::write(root.join("en/a/a.md"), "# A\n").unwrap();
        fs::write(root.join("en/a/a.sup.md"), "# A sup\n").unwrap();
        fs::write(
            root.join("baseline/bundles.json"),
            r#"{"bundles":{"a":[{"file":"index.html"},{"file":"notes.html"},{"file":"sup.html"}]}}"#,
        )
        .unwrap();
        let legacy = json!({
            "slug": "a",
            "kind": "retranslate",
            "zh_doc": "zh/a/a.md",
            "state": "cleared",
            "steps": [],
            "blockers": [],
        });
        fs::write(
            root.join("tasks/a/a.json"),
            serde_json::to_string_pretty(&legacy).unwrap(),
        )
        .unwrap();

        let dry = backfill_fields(&root, false, false).unwrap();
        assert_eq!(dry["tasks"], 1);
        assert_eq!(dry["changed"], 1);
        assert_eq!(dry["written"], 0);
        let still_legacy: Value =
            serde_json::from_str(&fs::read_to_string(root.join("tasks/a/a.json")).unwrap()).unwrap();
        assert!(still_legacy.get("zh_doc").is_some());

        let go = backfill_fields(&root, true, true).unwrap();
        assert_eq!(go["written"], 1);
        let task: Value = serde_json::from_str(&fs::read_to_string(root.join("tasks/a/a.json")).unwrap()).unwrap();
        assert!(task.get("zh_doc").is_none());
        assert_eq!(task["zh_docs"], json!(["zh/a/a.md"]));
        assert_eq!(task["scope_files"], json!(["en/a/a.md", "en/a/a.sup.md"]));

        let again = backfill_fields(&root, false, true).unwrap();
        assert_eq!(again["skipped"], 1);
        assert_eq!(again["changed"], 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn backfill_fields_validates_all_before_writing() {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-task-fields-pre-{}-{n}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tasks/a")).unwrap();
        fs::create_dir_all(root.join("tasks/b")).unwrap();
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::create_dir_all(root.join("en/a")).unwrap();
        fs::create_dir_all(root.join("zh/a")).unwrap();
        fs::write(root.join("zh/a/a.md"), "# A\n").unwrap();
        fs::write(root.join("en/a/a.md"), "# A\n").unwrap();
        fs::write(
            root.join("baseline/bundles.json"),
            r#"{"bundles":{"a":[{"file":"index.html"}],"b":[{"file":"index.html"}]}}"#,
        )
        .unwrap();
        let legacy = |slug: &str, zh: &str| {
            json!({
                "slug": slug,
                "kind": "retranslate",
                "zh_doc": zh,
                "state": "cleared",
                "steps": [],
                "blockers": [],
            })
        };
        fs::write(
            root.join("tasks/a/a.json"),
            serde_json::to_string_pretty(&legacy("a", "zh/a/a.md")).unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("tasks/b/b.json"),
            serde_json::to_string_pretty(&legacy("b", "zh/b/b.md")).unwrap(),
        )
        .unwrap();
        let err = backfill_fields(&root, true, true).unwrap_err();
        assert_eq!(err.kind, TaskErrorKind::Precondition, "{err:?}");
        assert!(err.message.contains("missing=1"), "{err}");
        let after_a: Value = serde_json::from_str(&fs::read_to_string(root.join("tasks/a/a.json")).unwrap()).unwrap();
        assert!(after_a.get("zh_doc").is_some(), "写盘失败前不得改写其他任务");
        assert!(after_a.get("zh_docs").is_none(), "{after_a}");
        assert!(
            fs::read_dir(root.join("tasks/a"))
                .unwrap()
                .filter_map(Result::ok)
                .all(|e| !e.file_name().to_string_lossy().contains(".tmp")),
            "残留临时文件"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn slug_whitelist_rejects_path_characters() {
        assert!(Ctx::is_safe_slug("abduction"));
        assert!(Ctx::is_safe_slug("18thGerman-preKant"));
        assert!(Ctx::is_safe_slug("a_b-2"));
        assert!(!Ctx::is_safe_slug(""));
        assert!(!Ctx::is_safe_slug("../x"));
        assert!(!Ctx::is_safe_slug("a/b"));
        assert!(!Ctx::is_safe_slug("a\\b"));
        assert!(!Ctx::is_safe_slug("a.b"));
        assert!(!Ctx::is_safe_slug("-lead"));
        assert!(!Ctx::is_safe_slug("a b"));
    }
}
