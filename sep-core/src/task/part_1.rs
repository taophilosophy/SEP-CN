//! `task.rs` 子模块 part_1（ADR-0147 拆分；行为不变）。
use super::*;

/// 任务命令错误分类（073-A2.5）：与 Python `task_ops.py` 退出码对齐。
///
/// Python 映射：`TaskNotFound`→1、`UsageError`→2、`PreconditionError`→3；
/// IO／序列化等内部错误归 `Internal`（3，与 Python 未捕获异常同档）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TaskErrorKind {
    NotFound,
    Usage,
    Precondition,
    Internal,
}

#[derive(Debug)]
pub(crate) struct TaskError {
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

pub(crate) type TaskResult<T> = Result<T, TaskError>;

pub(crate) struct Ctx {
    pub root: PathBuf,
}

impl Ctx {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub(crate) fn p(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    /// 任务 slug 的字符白名单：统一由 [`crate::slug::is_valid`] 单点定义。
    pub(crate) fn is_safe_slug(slug: &str) -> bool {
        crate::slug::is_valid(slug)
    }

    /// `tasks/<首字符>/<slug>.json`（与 task_ops._os_path 同构）。
    pub(crate) fn task_path(&self, slug: &str) -> PathBuf {
        let letter = slug.chars().next().map(|c| c.to_string()).unwrap_or_else(|| "0".into());
        self.p(&format!("tasks/{letter}/{slug}.json"))
    }

    pub(crate) fn load_task(&self, slug: &str) -> Result<Option<Value>, String> {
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
    pub(crate) fn save_task(&self, task: &Value) -> Result<(), String> {
        let slug = task.get("slug").and_then(|v| v.as_str()).ok_or("任务缺 slug")?;
        if !Self::is_safe_slug(slug) {
            return Err(format!("非法任务 slug: {slug:?}"));
        }
        let path = self.task_path(slug);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("建目录失败 {}: {e}", dir.display()))?;
        }
        let data = to_pretty(task)?;
        crate::atomic_file::write_atomic(&path, &data).map_err(|e| format!("原子替换失败 {}: {e}", path.display()))?;
        let back = fs::read(&path).map_err(|e| format!("替换后读回失败: {e}"))?;
        if back != data {
            return Err("替换后自校验失败：文件内容不符".into());
        }
        Ok(())
    }

    /// `rules/naming.json` 的 identifier → state 映射（状态机唯一事实源）。
    pub(crate) fn node_states(&self) -> Result<Map<String, Value>, String> {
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

    pub(crate) fn registry(&self) -> Result<Registry, String> {
        Registry::load(&self.root)
    }

    pub(crate) fn pipeline(&self) -> Result<Value, String> {
        let path = self.p("rules/pipeline.json");
        let text = fs::read_to_string(&path).map_err(|e| format!("读 pipeline.json 失败: {e}"))?;
        serde_json::from_str(&text).map_err(|e| format!("解析 pipeline.json 失败: {e}"))
    }

    /// ORDER：边界（pending／cleared／done）＋ pipeline 节点链中有状态映射的节点。
    pub(crate) fn order(&self) -> Result<Vec<String>, String> {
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
    pub(crate) fn steps(&self) -> Result<HashMap<String, String>, String> {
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
pub(crate) fn to_pretty(v: &Value) -> Result<Vec<u8>, String> {
    Ok(serde_json::to_string_pretty(v)
        .map_err(|e| format!("序列化失败: {e}"))?
        .into_bytes())
}

/// UTC 时间戳 `%Y-%m-%dT%H:%M:%SZ`（与 common.utcnow_iso 同格式）。
pub(crate) fn now_iso() -> String {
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
pub(crate) fn civil_from_days(z: i64) -> (i64, u32, u32) {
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

pub(crate) fn hash_fail_is_empty(v: &Value) -> bool {
    v.get("hash_fail")
        .and_then(|x| x.as_array())
        .map(|a| a.is_empty())
        .unwrap_or(false)
}

pub(crate) fn missing_is_empty(v: &Value) -> bool {
    v.get("missing_files")
        .and_then(|x| x.as_array())
        .map(|a| a.is_empty())
        .unwrap_or(false)
}

pub(crate) fn sha256_file(path: &Path) -> Result<String, String> {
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
pub(crate) fn prepare_atomic_write(path: &Path, text: &str) -> Result<PathBuf, String> {
    let tmp =
        crate::atomic_file::unique_temp_path(path).map_err(|e| format!("建临时路径失败 {}: {e}", path.display()))?;
    let written = (|| -> Result<(), String> {
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| format!("建临时文件失败 {}: {e}", tmp.display()))?;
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

pub(crate) fn commit_atomic_write(tmp: &Path, path: &Path) -> Result<(), String> {
    fs::rename(tmp, path).map_err(|e| {
        let _ = fs::remove_file(tmp);
        format!("原子替换失败 {}: {e}", path.display())
    })
}

/// 中文文档原子写：临时文件→fsync→读回→rename→读回。
pub(crate) fn write_text_atomic(path: &Path, text: &str) -> Result<(), String> {
    let tmp = prepare_atomic_write(path, text)?;
    commit_atomic_write(&tmp, path)?;
    let back = fs::read(path).map_err(|e| format!("替换后读回失败 {}: {e}", path.display()))?;
    if back != text.as_bytes() {
        return Err("替换后自校验失败：文件内容不符".into());
    }
    Ok(())
}

// ---------- 命令 ----------

pub(crate) fn show(ctx: &Ctx, slug: &str) -> TaskResult<Value> {
    ctx.load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))
}

/// 1.3.2 置空：仅留 H1，state → cleared。
pub(crate) fn clear(ctx: &Ctx, slug: &str) -> TaskResult<Value> {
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
    let zh_root = fs::canonicalize(ctx.root.join("zh")).unwrap_or_else(|_| root_canon.join("zh"));
    if !full_canon.starts_with(&root_canon) || !full_canon.starts_with(&zh_root) {
        return Err(TaskError::precondition(format!(
            "中文文档越出 zh/ 目录，拒绝清空: {zh:?}"
        )));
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
        let mut msg = e;
        if let Err(re) = ctx.save_task(&previous) {
            msg = format!("{msg}；回滚任务失败：{re}");
        }
        return Err(msg.into());
    }
    let back = fs::read(&full).map_err(|e| format!("替换后读回失败: {e}"))?;
    if back != new_text.as_bytes() {
        let mut msg = "替换后自校验失败：中文文档内容不符".to_string();
        if let Err(re) = ctx.save_task(&previous) {
            msg = format!("{msg}；回滚任务失败：{re}");
        }
        if let Err(re) = write_text_atomic(&full, &text) {
            msg = format!("{msg}；回滚中文文档失败：{re}");
        }
        return Err(msg.into());
    }
    Ok(task)
}
