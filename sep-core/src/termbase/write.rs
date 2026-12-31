//! `sep termbase` 写回、查询与校验（069 WP-02）。
//!
//! 写库流程：加载 → 变更 → `validate` → 重算计数 → 序列化 → 持锁原子写。
//! `render`（TBX→MD）属 WP-03，本模块写后只自动跑 `check`。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};

use super::tbx::{self, Kind, ParsedTbx, Record};

#[allow(
    clippy::result_large_err,
    reason = "CLI 错误路径统一返回 Envelope（与顶层命令契约一致）；非热路径"
)]
fn resolve_kind(name: &str) -> Result<Kind, Envelope> {
    match name {
        "terms" => Ok(Kind::Terms),
        "persons" => Ok(Kind::Persons),
        "quotations" => Ok(Kind::Quotations),
        other => Err(
            Envelope::new("termbase", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_KIND",
                format!("--kind 只接受 terms／persons／quotations，收到 {other}"),
            )]),
        ),
    }
}

fn file_of(root: &Path, kind: Kind) -> PathBuf {
    root.join("baseline/termbase").join(kind.file_name())
}

#[allow(
    clippy::result_large_err,
    reason = "CLI 错误路径统一返回 Envelope（与顶层命令契约一致）；非热路径"
)]
fn load(root: &Path, kind: Kind) -> Result<ParsedTbx, Envelope> {
    let path = file_of(root, kind);
    if !path.exists() && kind == Kind::Quotations {
        // quotations.tbx 首次 add 时由空表创建（两表仍要求先 extract）。
        return Ok(ParsedTbx {
            kind,
            version: kind.profile_version().to_string(),
            header: tbx::HeaderCounts::default(),
            records: Vec::new(),
            raw: String::new(),
        });
    }
    if !path.exists() {
        return Err(
            Envelope::new("termbase", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_INPUT_MISSING",
                format!("输入缺失: {}", path.display()),
            )]),
        );
    }
    tbx::parse(&path)
        .map_err(|e| Envelope::new("termbase", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_PARSE", e)]))
}

/// 单写者锁租约（秒）：锁文件记录 `pid` 与 `started`（Unix 秒）；
/// 持有进程已退出或超过租约即视为残留锁回收。
const LOCK_LEASE_SECS: u64 = 300;

fn lock_field(content: &str, key: &str) -> Option<String> {
    content.lines().find_map(|ln| {
        let (k, v) = ln.split_once('=')?;
        if k.trim() == key {
            Some(v.trim().to_string())
        } else {
            None
        }
    })
}

fn file_mtime_secs(path: &Path) -> Option<u64> {
    let modified = fs::metadata(path).ok()?.modified().ok()?;
    modified.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs())
}

#[cfg(unix)]
fn pid_alive(pid: u32) -> Option<bool> {
    if Path::new("/proc").is_dir() {
        return Some(Path::new("/proc").join(pid.to_string()).exists());
    }
    let out = std::process::Command::new("kill")
        .args(["-0", &pid.to_string()])
        .output()
        .ok()?;
    Some(out.status.success())
}

#[cfg(windows)]
fn pid_alive(pid: u32) -> Option<bool> {
    // 不引入 unsafe WinAPI：用 tasklist 过滤 PID；输出无匹配行即进程已退出。
    let out = std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let want = pid.to_string();
    Some(text.lines().any(|line| {
        line.split(',')
            .nth(1)
            .is_some_and(|col| col.trim().trim_matches('"') == want.as_str())
    }))
}

#[cfg(not(any(unix, windows)))]
fn pid_alive(_pid: u32) -> Option<bool> {
    None
}

/// 单写者锁：`<file>.lock` 以 create_new 建立；退出时删除。
struct Lock {
    path: PathBuf,
}

impl Lock {
    #[allow(
        clippy::result_large_err,
        reason = "CLI 错误路径统一返回 Envelope（与顶层命令契约一致）；非热路径"
    )]
    fn acquire(root: &Path, kind: Kind) -> Result<Self, Envelope> {
        let path = file_of(root, kind).with_extension(format!("{}.lock", kind.file_name()));
        for attempt in 0..2 {
            match fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut f) => {
                    use std::io::Write;
                    let body = format!("pid={}\nstarted={}\n", std::process::id(), now_unix());
                    if let Err(e) = f.write_all(body.as_bytes()).and_then(|()| f.sync_all()) {
                        drop(f);
                        let _ = fs::remove_file(&path);
                        return Err(
                            Envelope::new("termbase", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                                "E_LOCK",
                                format!("写锁失败 {}: {e}", path.display()),
                            )]),
                        );
                    }
                    return Ok(Self { path });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let content = fs::read_to_string(&path).unwrap_or_default();
                    let holder = content.trim().to_string();
                    let holder_pid = lock_field(&content, "pid").and_then(|v| v.parse::<u32>().ok());
                    let started = lock_field(&content, "started")
                        .and_then(|v| v.parse::<u64>().ok())
                        .or_else(|| file_mtime_secs(&path));
                    let age = started.map(|s| now_unix().saturating_sub(s)).unwrap_or(0);
                    let dead = holder_pid.and_then(pid_alive) == Some(false);
                    let expired = started.is_some_and(|s| now_unix().saturating_sub(s) >= LOCK_LEASE_SECS);
                    if attempt == 0 && (dead || expired) {
                        // 回收崩溃／超时残留锁，随后重试一次 create_new（并发回收仅一方成功）。
                        let _ = fs::remove_file(&path);
                        continue;
                    }
                    return Err(
                        Envelope::new("termbase", EXIT_VIOLATION).with_errors(vec![Diagnostic::error(
                            "E_LOCKED",
                            format!(
                                "写库锁已被占用（{}；已持有 {} 秒，租约 {} 秒）：{}；若确认无进程持有，可待租约过期后重试或手动删除锁文件",
                                if holder.is_empty() { "无内容" } else { holder.as_str() },
                                age,
                                LOCK_LEASE_SECS,
                                path.display()
                            ),
                        )]),
                    );
                }
                Err(e) => {
                    return Err(
                        Envelope::new("termbase", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                            "E_LOCK",
                            format!("建锁失败 {}: {e}", path.display()),
                        )]),
                    );
                }
            }
        }
        Err(
            Envelope::new("termbase", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_LOCK",
                format!("建锁重试失败 {}", path.display()),
            )]),
        )
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[allow(
    clippy::result_large_err,
    reason = "CLI 错误路径统一返回 Envelope（与顶层命令契约一致）；非热路径"
)]
fn save(root: &Path, kind: Kind, records: &mut [Record], snapshot_raw: &str) -> Result<ParsedTbx, Envelope> {
    let path = file_of(root, kind);
    // 快照校验：持锁期间文件也不得与载入时不同（防旁路写／失效锁下的丢更新）。
    match fs::read_to_string(&path) {
        Ok(cur) if cur == snapshot_raw => {}
        Ok(_) => {
            return Err(
                Envelope::new("termbase", EXIT_VIOLATION).with_errors(vec![Diagnostic::error(
                    "E_STALE",
                    format!("{} 在载入后被改动（文件快照不符），拒绝覆盖；请重试", path.display()),
                )]),
            );
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && snapshot_raw.is_empty() => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(
                Envelope::new("termbase", EXIT_VIOLATION).with_errors(vec![Diagnostic::error(
                    "E_STALE",
                    format!("{} 在载入后被删除，拒绝写回", path.display()),
                )]),
            );
        }
        Err(e) => {
            return Err(Envelope::new("termbase", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_READ", format!("{}: {e}", path.display()))]));
        }
    }
    // 重算 order（缺省 0 时按现有次第补）与计数。
    records.sort_by(|a, b| {
        a.section
            .as_bytes()
            .cmp(b.section.as_bytes())
            .then(a.order.cmp(&b.order))
            .then(a.id.cmp(&b.id))
    });
    let errors = tbx::validate(records, kind);
    if !errors.is_empty() {
        return Err(Envelope::new("termbase", EXIT_VIOLATION).with_errors(
            errors
                .iter()
                .map(|e| Diagnostic::error("E_VALIDATE", e.clone()))
                .collect(),
        ));
    }
    let counts = tbx::counts(records);
    let text = tbx::serialize(kind, records, &counts);
    // 写盘前先做 XML 良构预检：序列化结果不可解析时立即报错，事实源保持原样。
    if let Err(e) = roxmltree::Document::parse(&text) {
        return Err(
            Envelope::new("termbase", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_XML",
                format!("序列化结果不是良构 XML，拒绝写入 {}：{e}", path.display()),
            )]),
        );
    }
    tbx::write_atomic(&path, &text).map_err(|e| {
        Envelope::new("termbase", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_WRITE", format!("{}: {e}", path.display()))])
    })?;
    let raw = fs::read_to_string(&path).map_err(|e| {
        Envelope::new("termbase", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_READ", format!("{}: {e}", path.display()))])
    })?;
    Ok(ParsedTbx {
        kind,
        version: kind.profile_version().to_string(),
        header: counts,
        records: records.to_vec(),
        raw,
    })
}

fn date_ok(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[..4].iter().all(|c| c.is_ascii_digit())
        && b[5..7].iter().all(|c| c.is_ascii_digit())
        && b[8..].iter().all(|c| c.is_ascii_digit())
}

fn section_ok(s: &str) -> bool {
    s == "#" || (s.len() == 1 && s.as_bytes()[0].is_ascii_uppercase())
}

fn find_index(records: &[Record], key: &str) -> Option<usize> {
    records.iter().position(|r| r.key == key)
}

fn missing(fields: &[(&str, bool)]) -> Vec<String> {
    fields
        .iter()
        .filter(|(_, ok)| !ok)
        .map(|(name, _)| format!("缺字段 {name}"))
        .collect()
}

fn reject(name: &str, errors: Vec<String>) -> Envelope {
    Envelope::new(name, EXIT_INPUT_MISSING)
        .with_errors(errors.iter().map(|e| Diagnostic::error("E_FIELD", e.clone())).collect())
}

fn ok(name: &str, data: Value) -> Envelope {
    Envelope::new(name, EXIT_OK).with_data(data)
}

/// 写后校验复用独立 `termbase check`（extract::run_check）：五项计数摘要、
/// kind/profileVersion 与字段校验同一实现，避免写后门与独立门判据漂移。
#[allow(
    clippy::result_large_err,
    reason = "CLI 错误路径统一返回 Envelope（与顶层命令契约一致）；非热路径"
)]
fn check_after(root: &Path, kind: Kind) -> Result<Value, Envelope> {
    let kind_name = match kind {
        Kind::Terms => "terms",
        Kind::Persons => "persons",
        Kind::Quotations => "quotations",
    };
    let env = super::extract::run_check(root, kind_name, false);
    if env.exit_code != EXIT_OK {
        let code = env.exit_code;
        return Err(Envelope::new("termbase check", code).with_errors(
            env.errors
                .into_iter()
                .map(|d| Diagnostic::error("E_CHECK", d.message))
                .collect(),
        ));
    }
    Ok(json!({"entries": env.data["entries"].clone(), "counts_match": true}))
}

pub struct AddArgs<'a> {
    pub kind: &'a str,
    pub key: &'a str,
    pub source: &'a str,
    pub target: &'a str,
    pub source_ref: &'a str,
    pub date: &'a str,
    pub owner: &'a str,
    pub section: Option<&'a str>,
    pub first: Option<&'a str>,
    pub definition: Option<&'a str>,
    pub field: Option<&'a str>,
    pub relation: Option<&'a str>,
    pub alias: Option<&'a str>,
    pub nationality: Option<&'a str>,
    pub life: Option<&'a str>,
    /// Q-T 条目的原句全文与出处（硬约束 3）。
    pub context: Option<&'a str>,
    /// 源语言标签（Q-T 拉丁语键为 la；缺省按字符判定）。
    pub source_lang: Option<&'a str>,
}

/// T011 `sep termbase add`：六项必填，缺则字段级拒绝。
pub fn add(root: &Path, a: &AddArgs<'_>) -> Envelope {
    let kind = match resolve_kind(a.kind) {
        Ok(k) => k,
        Err(e) => return e,
    };
    let mut errs = missing(&[
        ("key", !a.key.trim().is_empty()),
        ("source", !a.source.trim().is_empty()),
        ("target", !a.target.trim().is_empty()),
        ("source_ref", !a.source_ref.trim().is_empty()),
        ("date", date_ok(a.date)),
        ("owner", !a.owner.trim().is_empty()),
    ]);
    if !a.date.is_empty() && !date_ok(a.date) {
        errs.push(format!("date 须 YYYY-MM-DD：{}", a.date));
    }
    if a.kind == "quotations" {
        if a.definition.unwrap_or("").trim().is_empty() {
            errs.push("quotations 必填 definition".to_string());
        }
        if a.field.unwrap_or("").trim().is_empty() {
            errs.push("quotations 必填 subject-field".to_string());
        }
        if a.context.unwrap_or("").trim().is_empty() {
            errs.push("quotations 必填 context".to_string());
        }
    }
    let section = a.section.unwrap_or("");
    if !section.is_empty() && !section_ok(section) {
        errs.push(format!("section 非法（A-Z 或 #）：{section}"));
    }
    if !errs.is_empty() {
        return reject("termbase add", errs);
    }
    let _lock = match Lock::acquire(root, kind) {
        Ok(l) => l,
        Err(e) => return e,
    };
    let mut parsed = match load(root, kind) {
        Ok(p) => p,
        Err(e) => return e,
    };
    if find_index(&parsed.records, a.key).is_some() {
        return reject("termbase add", vec![format!("重复 key：{}", a.key)]);
    }
    let mut rec = Record::base(kind, a.key, a.source, a.target);
    rec.source_ref = a.source_ref.to_string();
    rec.date = a.date.to_string();
    rec.owner = a.owner.to_string();
    rec.section = if section.is_empty() {
        infer_section(a.key)
    } else {
        section.to_string()
    };
    rec.order = parsed.records.iter().map(|r| r.order).max().unwrap_or(0) + 1;
    rec.first = a.first.unwrap_or("").to_string();
    // source_lang 依赖 first（japanese-aesthetics／kokugaku-school 汉字源判 ja），
    // Record::base 用空 first 预置后须在 first 赋值后重算。
    rec.source_lang = tbx::source_lang(&rec.source, &rec.first);
    rec.definition = a.definition.unwrap_or("").to_string();
    rec.field = a.field.unwrap_or("").to_string();
    rec.relation = a.relation.unwrap_or("").to_string();
    rec.context = a.context.unwrap_or("").to_string();
    rec.alias = a.alias.unwrap_or("").to_string();
    rec.nationality = a.nationality.unwrap_or("").to_string();
    rec.life = a.life.unwrap_or("").to_string();
    if kind == Kind::Quotations {
        rec.status = "candidate".to_string();
    }
    if let Some(lang) = a.source_lang.filter(|l| !l.is_empty()) {
        rec.source_lang = lang.to_string();
    }
    parsed.records.push(rec);
    let snapshot = parsed.raw.clone();
    match save(root, kind, &mut parsed.records, &snapshot) {
        Ok(_) => match check_after(root, kind) {
            Ok(chk) => ok(
                "termbase add",
                json!({"kind": a.kind, "key": a.key, "id": tbx::id_for(kind, a.key), "check": chk}),
            ),
            Err(e) => e,
        },
        Err(e) => e,
    }
}

fn infer_section(key: &str) -> String {
    for ch in key.chars() {
        let up = ch.to_ascii_uppercase();
        if up.is_ascii_uppercase() {
            return up.to_string();
        }
    }
    "#".to_string()
}

/// profile 迁移：按当前序列化重写（仅头部版本与确定性格式变化时使用）。
pub fn rewrite(root: &Path, kind_name: &str) -> Envelope {
    let kind = match resolve_kind(kind_name) {
        Ok(k) => k,
        Err(e) => return e,
    };
    let _lock = match Lock::acquire(root, kind) {
        Ok(l) => l,
        Err(e) => return e,
    };
    let mut parsed = match load(root, kind) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let snapshot = parsed.raw.clone();
    match save(root, kind, &mut parsed.records, &snapshot) {
        Ok(_) => match check_after(root, kind) {
            Ok(chk) => ok("termbase rewrite", json!({"kind": kind_name, "check": chk})),
            Err(e) => e,
        },
        Err(e) => e,
    }
}

pub struct SetArgs<'a> {
    pub kind: &'a str,
    pub key: &'a str,
    pub field: &'a str,
    pub value: &'a str,
    pub date: Option<&'a str>,
    pub reason: Option<&'a str>,
}

const SETTABLE: &[&str] = &[
    "source",
    "source_lang",
    "target",
    "source_ref",
    "date",
    "owner",
    "status",
    "section",
    "first",
    "definition",
    "field",
    "relation",
    "context",
    "grammar",
    "crossref",
    "alias",
    "nationality",
    "life",
];

/// T012 `sep termbase set`：字段白名单；改 status 须理由＋日期；写后自动 check。
pub fn set(root: &Path, a: &SetArgs<'_>) -> Envelope {
    let kind = match resolve_kind(a.kind) {
        Ok(k) => k,
        Err(e) => return e,
    };
    if !SETTABLE.contains(&a.field) {
        return reject("termbase set", vec![format!("不可写字段：{}", a.field)]);
    }
    if matches!(a.field, "date" | "status") && a.date.is_none() {
        return reject("termbase set", vec![format!("改 {} 须 --date YYYY-MM-DD", a.field)]);
    }
    if let Some(d) = a.date
        && !date_ok(d)
    {
        return reject("termbase set", vec![format!("date 须 YYYY-MM-DD：{d}")]);
    }
    let _lock = match Lock::acquire(root, kind) {
        Ok(l) => l,
        Err(e) => return e,
    };
    let mut parsed = match load(root, kind) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let Some(idx) = find_index(&parsed.records, a.key) else {
        return reject("termbase set", vec![format!("未找到 key：{}", a.key)]);
    };
    let rec = &mut parsed.records[idx];
    let was_status = rec.status.clone();
    match a.field {
        "source" => {
            rec.source = a.value.to_string();
            rec.source_lang = tbx::source_lang(&rec.source, &rec.first);
        }
        "source_lang" => rec.source_lang = a.value.to_string(),
        "target" => rec.target = a.value.to_string(),
        "source_ref" => rec.source_ref = a.value.to_string(),
        "date" => rec.date = a.value.to_string(),
        "owner" => rec.owner = a.value.to_string(),
        "status" => {
            // ADR-0144 决策 1：`isolate` 走本路径置位（不新增 `termbase isolate` 子命令），
            // 已有 `--reason`／`--date` 硬校验即审计落点。
            if !matches!(a.value, "candidate" | "current" | "isolate" | "deprecated") {
                return reject("termbase set", vec![format!("status 非法：{}", a.value)]);
            }
            if a.reason.is_none_or(|r| r.trim().is_empty()) {
                return reject("termbase set", vec!["改 status 须 --reason".to_string()]);
            }
            rec.status = a.value.to_string();
        }
        "section" => {
            if !section_ok(a.value) {
                return reject("termbase set", vec![format!("section 非法：{}", a.value)]);
            }
            rec.section = a.value.to_string();
        }
        "first" => {
            rec.first = a.value.to_string();
            rec.source_lang = tbx::source_lang(&rec.source, &rec.first);
        }
        "definition" => rec.definition = a.value.to_string(),
        "field" => rec.field = a.value.to_string(),
        "relation" => rec.relation = a.value.to_string(),
        "context" => rec.context = a.value.to_string(),
        "grammar" => rec.grammar = a.value.to_string(),
        "crossref" => rec.crossref = a.value.to_string(),
        "alias" => rec.alias = a.value.to_string(),
        "nationality" => rec.nationality = a.value.to_string(),
        "life" => rec.life = a.value.to_string(),
        _ => unreachable!("SETTABLE 已覆盖"),
    }
    if rec.status != was_status && a.date.is_some() {
        rec.date = a.date.unwrap_or(&rec.date).to_string();
    }
    let snapshot = parsed.raw.clone();
    match save(root, kind, &mut parsed.records, &snapshot) {
        Ok(_) => {
            // 改 status 属裁定动作：写审计日志（与 withdraw／merge 同构），失败显式报 E_AUDIT。
            if a.field == "status" {
                let entry = json!({
                    "at": now_unix(),
                    "action": "set",
                    "kind": a.kind,
                    "key": a.key,
                    "field": "status",
                    "from": was_status,
                    "status": a.value,
                    "date": a.date,
                    "reason": a.reason,
                    "actor": actor(),
                });
                if let Err(e) = audit_append(root, &entry) {
                    return audit_failure(
                        "termbase set",
                        &e,
                        json!({"kind": a.kind, "key": a.key, "field": a.field, "tbx_written": true}),
                    );
                }
            }
            match check_after(root, kind) {
                Ok(chk) => ok(
                    "termbase set",
                    json!({"kind": a.kind, "key": a.key, "field": a.field, "check": chk}),
                ),
                Err(e) => e,
            }
        }
        Err(e) => e,
    }
}

/// T013 `sep termbase deprecate`：置 deprecated，保留原行。
pub fn deprecate(root: &Path, kind_name: &str, key: &str, date: &str) -> Envelope {
    let kind = match resolve_kind(kind_name) {
        Ok(k) => k,
        Err(e) => return e,
    };
    if !date_ok(date) {
        return reject("termbase deprecate", vec![format!("date 须 YYYY-MM-DD：{date}")]);
    }
    let _lock = match Lock::acquire(root, kind) {
        Ok(l) => l,
        Err(e) => return e,
    };
    let mut parsed = match load(root, kind) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let Some(idx) = find_index(&parsed.records, key) else {
        return reject("termbase deprecate", vec![format!("未找到 key：{key}")]);
    };
    parsed.records[idx].status = "deprecated".to_string();
    parsed.records[idx].date = date.to_string();
    let snapshot = parsed.raw.clone();
    match save(root, kind, &mut parsed.records, &snapshot) {
        Ok(_) => {
            let entry = json!({
                "at": now_unix(),
                "action": "deprecate",
                "kind": kind_name,
                "key": key,
                "status": "deprecated",
                "date": date,
                "actor": actor(),
            });
            if let Err(e) = audit_append(root, &entry) {
                return audit_failure(
                    "termbase deprecate",
                    &e,
                    json!({"kind": kind_name, "key": key, "tbx_written": true}),
                );
            }
            match check_after(root, kind) {
                Ok(chk) => ok(
                    "termbase deprecate",
                    json!({"kind": kind_name, "key": key, "check": chk}),
                ),
                Err(e) => e,
            }
        }
        Err(e) => e,
    }
}

/// T014 `sep termbase rename`：改键同步改 @id，旧 id 入 formerId；撞形不合并。
pub fn rename(root: &Path, kind_name: &str, old_key: &str, new_key: &str, date: &str) -> Envelope {
    let kind = match resolve_kind(kind_name) {
        Ok(k) => k,
        Err(e) => return e,
    };
    if new_key.trim().is_empty() {
        return reject("termbase rename", vec!["新键为空".to_string()]);
    }
    if !date_ok(date) {
        return reject("termbase rename", vec![format!("date 须 YYYY-MM-DD：{date}")]);
    }
    let _lock = match Lock::acquire(root, kind) {
        Ok(l) => l,
        Err(e) => return e,
    };
    let mut parsed = match load(root, kind) {
        Ok(p) => p,
        Err(e) => return e,
    };
    if find_index(&parsed.records, new_key).is_some() {
        return reject(
            "termbase rename",
            vec![format!("新键已被占用（撞形不合并）：{new_key}")],
        );
    }
    let Some(idx) = find_index(&parsed.records, old_key) else {
        return reject("termbase rename", vec![format!("未找到 key：{old_key}")]);
    };
    let old_id = parsed.records[idx].id.clone();
    parsed.records[idx].former_id = if parsed.records[idx].former_id.is_empty() {
        old_id.clone()
    } else {
        format!("{},{}", parsed.records[idx].former_id, old_id)
    };
    parsed.records[idx].key = new_key.to_string();
    parsed.records[idx].id = tbx::id_for(kind, new_key);
    parsed.records[idx].date = date.to_string();
    let snapshot = parsed.raw.clone();
    match save(root, kind, &mut parsed.records, &snapshot) {
        Ok(_) => {
            let entry = json!({
                "at": now_unix(),
                "action": "rename",
                "kind": kind_name,
                "old": old_key,
                "new": new_key,
                "old_id": old_id,
                "date": date,
                "actor": actor(),
            });
            if let Err(e) = audit_append(root, &entry) {
                return audit_failure(
                    "termbase rename",
                    &e,
                    json!({"kind": kind_name, "old": old_key, "new": new_key, "tbx_written": true}),
                );
            }
            match check_after(root, kind) {
                Ok(chk) => ok(
                    "termbase rename",
                    json!({"kind": kind_name, "old": old_key, "new": new_key, "old_id": old_id, "check": chk}),
                ),
                Err(e) => e,
            }
        }
        Err(e) => e,
    }
}

/// 生命周期审计日志：与 TBX 同目录、逐行 JSON、只追加。
fn audit_path(root: &Path) -> PathBuf {
    root.join("baseline/termbase/audit.jsonl")
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn actor() -> String {
    std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "unknown".to_string())
}

fn audit_append(root: &Path, entry: &Value) -> Result<(), String> {
    use std::io::Write;
    let path = audit_path(root);
    let line = serde_json::to_string(entry).map_err(|e| e.to_string())?;
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    writeln!(f, "{line}").map_err(|e| format!("{}: {e}", path.display()))
}

/// 审计失败不得静默成功：返回非 ok 错误信封，说明 TBX 已落盘并保留原始错误。
fn audit_failure(command: &str, error: &str, data: Value) -> Envelope {
    Envelope::new(command, EXIT_DATA_ERROR)
        .with_errors(vec![Diagnostic::error(
            "E_AUDIT",
            format!("审计日志写入失败（TBX 已落盘，需修复审计）：{error}"),
        )])
        .with_data(data)
}

/// T018 `sep termbase withdraw`：未用撤回，置 deprecated 并保留原行；逐键写审计日志。
///
/// **适用边界（ADR-0145 决策 2）**：本命令只用于「旧译名弃用」。I 组 cap 溢出
/// （每轮每件 registered 超 4 条）**不得**走此路径——超限者台账记 `deferred` 顺延
/// 下一批，已误入库者按 ADR-0144 恢复为 `isolate`。`deprecated` 的语义是
/// 「曾经使用、现已弃用」（`rules/03-terminology.md`），对从未进入译文的条目
/// 使用本命令会造成不可追溯的语义错置。
pub fn withdraw(root: &Path, kind_name: &str, keys: &[String], date: &str, reason: &str, dry_run: bool) -> Envelope {
    let kind = match resolve_kind(kind_name) {
        Ok(k) => k,
        Err(e) => return e,
    };
    if keys.is_empty() {
        return reject("termbase withdraw", vec!["至少给一个 --key".to_string()]);
    }
    if !date_ok(date) {
        return reject("termbase withdraw", vec![format!("date 须 YYYY-MM-DD：{date}")]);
    }
    if reason.trim().is_empty() {
        return reject("termbase withdraw", vec!["撤回须 --reason".to_string()]);
    }
    let _lock = match Lock::acquire(root, kind) {
        Ok(l) => l,
        Err(e) => return e,
    };
    let mut parsed = match load(root, kind) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let mut missing_keys = Vec::new();
    for key in keys {
        if find_index(&parsed.records, key).is_none() {
            missing_keys.push(key.clone());
        }
    }
    if !missing_keys.is_empty() {
        return reject(
            "termbase withdraw",
            vec![format!("未找到 key（全部拒绝，未写盘）：{}", missing_keys.join("、"))],
        );
    }
    let mut changed = Vec::new();
    let mut skipped = Vec::new();
    for key in keys {
        let idx = find_index(&parsed.records, key).expect("已校验存在");
        if parsed.records[idx].status == "deprecated" {
            skipped.push(key.clone());
            continue;
        }
        if !dry_run {
            parsed.records[idx].status = "deprecated".to_string();
            parsed.records[idx].date = date.to_string();
        }
        changed.push(key.clone());
    }
    if dry_run {
        return ok(
            "termbase withdraw",
            json!({"kind": kind_name, "dry_run": true, "changed": changed, "skipped": skipped, "message": "干跑，未写 TBX 与审计"}),
        );
    }
    let snapshot = parsed.raw.clone();
    match save(root, kind, &mut parsed.records, &snapshot) {
        Ok(_) => match check_after(root, kind) {
            Ok(chk) => {
                let mut audit_errors = Vec::new();
                for key in &changed {
                    let entry = json!({
                        "at": now_unix(),
                        "action": "withdraw",
                        "kind": kind_name,
                        "key": key,
                        "status": "deprecated",
                        "date": date,
                        "reason": reason,
                        "actor": actor(),
                    });
                    if let Err(e) = audit_append(root, &entry) {
                        audit_errors.push(e);
                    }
                }
                if !audit_errors.is_empty() {
                    return audit_failure(
                        "termbase withdraw",
                        &audit_errors.join("; "),
                        json!({"kind": kind_name, "changed": changed, "skipped": skipped,
                               "check": chk, "audit": rel_audit(root), "tbx_written": true,
                               "audit_errors": &audit_errors}),
                    );
                }
                ok(
                    "termbase withdraw",
                    json!({"kind": kind_name, "changed": changed, "skipped": skipped, "check": chk,
                           "audit": rel_audit(root), "audit_errors": audit_errors}),
                )
            }
            Err(e) => e,
        },
        Err(e) => e,
    }
}

fn rel_audit(root: &Path) -> String {
    let path = audit_path(root);
    path.strip_prefix(root)
        .unwrap_or(&path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// 拆分 `；` 连接的别名：去空白、去空项、去重（保留首次出现顺序）。
fn split_aliases(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in raw.split('；') {
        let item = part.trim();
        if item.is_empty() || out.iter().any(|x| x.as_str() == item) {
            continue;
        }
        out.push(item.to_string());
    }
    out
}

/// 合并候选别名：from 键本身在前，其后是 from.alias 按 `；` 拆分的项；去重保序。
fn merge_candidates(from: &str, from_alias: &str) -> Vec<String> {
    let mut out = vec![from.to_string()];
    for alias in split_aliases(from_alias) {
        if !out.contains(&alias) {
            out.push(alias);
        }
    }
    out
}

/// 对照 to.alias 现有别名，返回（实际新增，已存在跳过），均按候选顺序。
fn plan_aliases(to_alias: &str, candidates: &[String]) -> (Vec<String>, Vec<String>) {
    let existing = split_aliases(to_alias);
    let mut added = Vec::new();
    let mut skipped = Vec::new();
    for alias in candidates {
        if existing.contains(alias) {
            skipped.push(alias.clone());
        } else {
            added.push(alias.clone());
        }
    }
    (added, skipped)
}

/// 把新增别名以 `；` 追加到现有 alias（现有字符串原样保留）。
fn append_aliases(existing: &str, added: &[String]) -> String {
    let mut merged = existing.to_string();
    for alias in added {
        if !merged.is_empty() {
            merged.push('；');
        }
        merged.push_str(alias);
    }
    merged
}

/// T018 `sep termbase merge`：并键，from 行并入 to 行后删除；旧 id 入 to 的 formerId。
///
/// 别名合并：from 键本身与 from.alias 按 `；` 拆分的项共同作为候选（去重保序），
/// 只把 to.alias 中尚不存在的项以 `；` 追加；返回值与审计记录实际新增数组。
pub fn merge(root: &Path, kind_name: &str, from: &str, to: &str, date: &str, reason: &str, dry_run: bool) -> Envelope {
    let kind = match resolve_kind(kind_name) {
        Ok(k) => k,
        Err(e) => return e,
    };
    if from.trim().is_empty() || to.trim().is_empty() {
        return reject("termbase merge", vec!["--from 与 --to 均不可为空".to_string()]);
    }
    if from == to {
        return reject("termbase merge", vec!["--from 与 --to 相同，拒绝自并".to_string()]);
    }
    if !date_ok(date) {
        return reject("termbase merge", vec![format!("date 须 YYYY-MM-DD：{date}")]);
    }
    if reason.trim().is_empty() {
        return reject("termbase merge", vec!["并键须 --reason".to_string()]);
    }
    let _lock = match Lock::acquire(root, kind) {
        Ok(l) => l,
        Err(e) => return e,
    };
    let mut parsed = match load(root, kind) {
        Ok(p) => p,
        Err(e) => return e,
    };
    let Some(from_idx) = find_index(&parsed.records, from) else {
        return reject("termbase merge", vec![format!("未找到 from key：{from}")]);
    };
    let Some(to_idx) = find_index(&parsed.records, to) else {
        return reject("termbase merge", vec![format!("未找到 to key：{to}")]);
    };
    let from_id = parsed.records[from_idx].id.clone();
    let candidates = merge_candidates(from, &parsed.records[from_idx].alias);
    let (alias_added, skipped_aliases) = plan_aliases(&parsed.records[to_idx].alias, &candidates);
    let old_former = parsed.records[to_idx].former_id.clone();
    let new_former = if old_former.is_empty() {
        from_id.clone()
    } else if old_former.split(',').any(|x| x == from_id) {
        old_former.clone()
    } else {
        format!("{old_former},{from_id}")
    };
    if dry_run {
        return ok(
            "termbase merge",
            json!({"kind": kind_name, "dry_run": true, "from": from, "to": to,
                   "former_id": new_former, "alias_added": &alias_added,
                   "skipped_aliases": &skipped_aliases, "message": "干跑，未写 TBX 与审计"}),
        );
    }
    {
        let to_rec = &mut parsed.records[to_idx];
        to_rec.former_id = new_former.clone();
        let merged_alias = append_aliases(&to_rec.alias, &alias_added);
        to_rec.alias = merged_alias;
        to_rec.date = date.to_string();
        let remove_idx = find_index(&parsed.records, from).expect("from 仍在");
        parsed.records.remove(remove_idx);
    }
    let snapshot = parsed.raw.clone();
    match save(root, kind, &mut parsed.records, &snapshot) {
        Ok(_) => match check_after(root, kind) {
            Ok(chk) => {
                let entry = json!({
                    "at": now_unix(),
                    "action": "merge",
                    "kind": kind_name,
                    "from": from,
                    "to": to,
                    "formerId": new_former,
                    "aliasAdded": &alias_added,
                    "skippedAliases": &skipped_aliases,
                    "date": date,
                    "reason": reason,
                    "actor": actor(),
                });
                if let Err(e) = audit_append(root, &entry) {
                    return audit_failure(
                        "termbase merge",
                        &e,
                        json!({"kind": kind_name, "from": from, "to": to, "former_id": new_former,
                               "alias_added": &alias_added, "skipped_aliases": &skipped_aliases,
                               "check": chk, "audit": rel_audit(root), "tbx_written": true,
                               "audit_error": &e}),
                    );
                }
                ok(
                    "termbase merge",
                    json!({"kind": kind_name, "from": from, "to": to, "former_id": new_former,
                           "alias_added": &alias_added, "skipped_aliases": &skipped_aliases,
                           "check": chk, "audit": rel_audit(root), "audit_error": null}),
                )
            }
            Err(e) => e,
        },
        Err(e) => e,
    }
}

pub struct QueryArgs<'a> {
    pub kind: &'a str,
    pub key: Option<&'a str>,
    pub section: Option<&'a str>,
    pub status: Option<&'a str>,
    pub field: Option<&'a str>,
    pub value: Option<&'a str>,
    pub exists: Option<&'a str>,
}

fn record_json(rec: &Record) -> Value {
    json!({
        "id": rec.id,
        "key": rec.key,
        "source": rec.source,
        "target": rec.target,
        "source_lang": rec.source_lang,
        "status": rec.status,
        "section": rec.section,
        "date": rec.date,
        "owner": rec.owner,
        "source_ref": rec.source_ref,
        "first": rec.first,
        "alias": rec.alias,
        "nationality": rec.nationality,
        "life": rec.life,
        "definition": rec.definition,
        "field": rec.field,
        "relation": rec.relation,
    })
}

/// T016 `sep termbase query`：只读全文解析，不建索引。
pub fn query(root: &Path, a: &QueryArgs<'_>) -> Envelope {
    let kind = match resolve_kind(a.kind) {
        Ok(k) => k,
        Err(e) => return e,
    };
    if a.value.is_some() && a.field.is_none() {
        return reject("termbase query", vec!["--value 须与 --field 同用".to_string()]);
    }
    let parsed = match load(root, kind) {
        Ok(p) => p,
        Err(e) => return e,
    };
    if let Some(exists) = a.exists {
        let hit = find_index(&parsed.records, exists).is_some();
        let code = if hit { EXIT_OK } else { EXIT_VIOLATION };
        return Envelope::new("termbase query", code).with_data(json!({"kind": a.kind, "key": exists, "exists": hit}));
    }
    let mut hits: Vec<Value> = Vec::new();
    for rec in &parsed.records {
        if a.key.is_some_and(|k| rec.key != k) {
            continue;
        }
        if a.section.is_some_and(|s| rec.section != s) {
            continue;
        }
        if a.status.is_some_and(|s| rec.status != s) {
            continue;
        }
        if let Some(f) = a.field {
            let actual = match f {
                "key" => rec.key.clone(),
                "source" => rec.source.clone(),
                "target" => rec.target.clone(),
                "source_ref" => rec.source_ref.clone(),
                "section" => rec.section.clone(),
                "status" => rec.status.clone(),
                "first" => rec.first.clone(),
                "definition" => rec.definition.clone(),
                "alias" => rec.alias.clone(),
                "nationality" => rec.nationality.clone(),
                "life" => rec.life.clone(),
                other => {
                    return reject("termbase query", vec![format!("不可查询字段：{other}")]);
                }
            };
            if let Some(v) = a.value
                && actual != v
            {
                continue;
            }
        }
        hits.push(record_json(rec));
    }
    ok(
        "termbase query",
        json!({"kind": a.kind, "count": hits.len(), "records": hits}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-tb-w-{}-{}", std::process::id(), name));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("baseline/termbase")).expect("dir");
        let mut rec = Record::base(Kind::Terms, "此在", "Dasein", "此在");
        rec.section = "C".to_string();
        rec.order = 0;
        rec.date = "2026-12-01".to_string();
        rec.source_ref = "ADR".to_string();
        let recs = vec![rec];
        let counts = tbx::counts(&recs);
        fs::write(
            root.join("baseline/termbase/terms.tbx"),
            tbx::serialize(Kind::Terms, &recs, &counts),
        )
        .expect("seed");
        root
    }

    fn base_args<'a>(kind: &'a str, key: &'a str) -> AddArgs<'a> {
        AddArgs {
            kind,
            key,
            source: "Sein",
            target: "存在",
            source_ref: "ADR",
            date: "2026-12-02",
            owner: "术语员",
            section: None,
            first: None,
            definition: None,
            field: None,
            relation: None,
            alias: None,
            nationality: None,
            life: None,
            context: None,
            source_lang: None,
        }
    }

    fn failed(e: &Envelope) -> String {
        format!("{:?}", e.errors)
    }

    fn set_alias(root: &Path, key: &str, value: &str) -> Envelope {
        set(
            root,
            &SetArgs {
                kind: "terms",
                key,
                field: "alias",
                value,
                date: None,
                reason: None,
            },
        )
    }

    #[test]
    fn add_rejects_missing_required_fields() {
        let root = setup("add-missing");
        let mut a = base_args("terms", "存在");
        a.target = "";
        a.owner = "";
        let e = add(&root, &a);
        assert_ne!(e.exit_code, EXIT_OK);
        let msgs = failed(&e);
        assert!(msgs.contains("target"), "{msgs}");
        assert!(msgs.contains("owner"), "{msgs}");
    }

    #[test]
    fn add_inserts_and_infers_section() {
        let root = setup("add-ok");
        let e = add(&root, &base_args("terms", "存在"));
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        let want_id = tbx::id_for(Kind::Terms, "存在");
        assert_eq!(e.data["id"].as_str(), Some(want_id.as_str()));
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        assert_eq!(p.records.len(), 2);
        let added = p.records.iter().find(|r| r.key == "存在").expect("added");
        assert_eq!(added.section, "#");
    }

    #[test]
    fn add_rejects_duplicate_key() {
        let root = setup("add-dup");
        let e = add(&root, &base_args("terms", "此在"));
        assert_ne!(e.exit_code, EXIT_OK);
        assert!(failed(&e).contains("重复 key"));
    }

    #[test]
    fn set_rejects_non_whitelisted_field() {
        let root = setup("set-wl");
        let e = set(
            &root,
            &SetArgs {
                kind: "terms",
                key: "此在",
                field: "id",
                value: "x",
                date: None,
                reason: None,
            },
        );
        assert_ne!(e.exit_code, EXIT_OK);
        assert!(failed(&e).contains("不可写字段"));
    }

    #[test]
    fn set_source_lang_overrides_autodetect() {
        let root = setup("set-lang");
        let e = set(
            &root,
            &SetArgs {
                kind: "terms",
                key: "此在",
                field: "source_lang",
                value: "de",
                date: None,
                reason: None,
            },
        );
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        assert_eq!(p.records[0].source_lang, "de");
    }

    #[test]
    fn status_change_requires_reason_and_date() {
        let root = setup("set-status");
        let e = set(
            &root,
            &SetArgs {
                kind: "terms",
                key: "此在",
                field: "status",
                value: "deprecated",
                date: None,
                reason: Some("typo"),
            },
        );
        assert_ne!(e.exit_code, EXIT_OK);
        let e = set(
            &root,
            &SetArgs {
                kind: "terms",
                key: "此在",
                field: "status",
                value: "deprecated",
                date: Some("2026-12-02"),
                reason: None,
            },
        );
        assert_ne!(e.exit_code, EXIT_OK);
        let e = set(
            &root,
            &SetArgs {
                kind: "terms",
                key: "此在",
                field: "status",
                value: "deprecated",
                date: Some("2026-12-02"),
                reason: Some("superseded"),
            },
        );
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
    }

    #[test]
    fn deprecate_keeps_row() {
        let root = setup("dep");
        let e = deprecate(&root, "terms", "此在", "2026-12-02");
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        assert_eq!(p.records.len(), 1);
        assert_eq!(p.records[0].status, "deprecated");
    }

    #[test]
    fn rename_changes_id_and_records_former() {
        let root = setup("rename");
        let old_id = tbx::id_for(Kind::Terms, "此在");
        let e = rename(&root, "terms", "此在", "在此", "2026-12-02");
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        let r = &p.records[0];
        assert_eq!(r.key, "在此");
        assert_eq!(r.id, tbx::id_for(Kind::Terms, "在此"));
        assert_eq!(r.former_id, old_id);
    }

    #[test]
    fn rename_rejects_collision() {
        let root = setup("rename-dup");
        let _ = add(&root, &base_args("terms", "存在"));
        let e = rename(&root, "terms", "此在", "存在", "2026-12-02");
        assert_ne!(e.exit_code, EXIT_OK);
        assert!(failed(&e).contains("撞形不合并"));
    }

    #[test]
    fn withdraw_deprecates_and_audits() {
        let root = setup("withdraw");
        let keys = vec!["此在".to_string()];
        let e = withdraw(&root, "terms", &keys, "2026-12-05", "登记未用", false);
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        assert_eq!(p.records.len(), 1);
        assert_eq!(p.records[0].status, "deprecated");
        let audit = fs::read_to_string(root.join("baseline/termbase/audit.jsonl")).expect("audit");
        assert!(audit.contains("\"action\":\"withdraw\""), "{audit}");
        assert!(audit.contains("此在"), "{audit}");
    }

    #[test]
    fn withdraw_rejects_missing_key_without_writing() {
        let root = setup("withdraw-missing");
        let keys = vec!["此在".to_string(), "不存在".to_string()];
        let e = withdraw(&root, "terms", &keys, "2026-12-05", "登记未用", false);
        assert_ne!(e.exit_code, EXIT_OK);
        assert!(!root.join("baseline/termbase/audit.jsonl").exists());
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        assert_eq!(p.records[0].status, "current");
    }

    #[test]
    fn merge_moves_former_id_and_removes_row() {
        let root = setup("merge");
        let e = add(&root, &base_args("terms", "存在"));
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        let from_id = tbx::id_for(Kind::Terms, "此在");
        let e = merge(&root, "terms", "此在", "存在", "2026-12-05", "同概念异拼写", false);
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        assert_eq!(e.data["alias_added"], json!(["此在"]));
        assert_eq!(e.data["skipped_aliases"], json!([]));
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        assert_eq!(p.records.len(), 1);
        assert_eq!(p.records[0].key, "存在");
        assert_eq!(p.records[0].former_id, from_id);
        assert_eq!(p.records[0].alias, "此在");
        let audit = fs::read_to_string(root.join("baseline/termbase/audit.jsonl")).expect("audit");
        assert!(audit.contains("\"action\":\"merge\""), "{audit}");
        assert!(audit.contains("\"aliasAdded\":[\"此在\"]"), "{audit}");
    }

    #[test]
    fn merge_adds_from_key_to_alias_without_alias() {
        let root = setup("merge-key-alias");
        let e = add(&root, &base_args("terms", "存在"));
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        assert_eq!(set_alias(&root, "存在", "甲").exit_code, EXIT_OK);
        let e = merge(&root, "terms", "此在", "存在", "2026-12-05", "同概念异拼写", false);
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        assert_eq!(e.data["alias_added"], json!(["此在"]));
        assert_eq!(e.data["skipped_aliases"], json!([]));
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        assert_eq!(p.records.len(), 1);
        assert_eq!(p.records[0].alias, "甲；此在");
        let audit = fs::read_to_string(root.join("baseline/termbase/audit.jsonl")).expect("audit");
        assert!(audit.contains("\"aliasAdded\":[\"此在\"]"), "{audit}");
    }

    #[test]
    fn merge_dedupes_multi_alias() {
        let root = setup("merge-alias");
        let e = add(&root, &base_args("terms", "存在"));
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        assert_eq!(set_alias(&root, "此在", "甲；乙").exit_code, EXIT_OK);
        assert_eq!(set_alias(&root, "存在", "甲").exit_code, EXIT_OK);
        let e = merge(&root, "terms", "此在", "存在", "2026-12-05", "同概念异拼写", false);
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        assert_eq!(e.data["alias_added"], json!(["此在", "乙"]));
        assert_eq!(e.data["skipped_aliases"], json!(["甲"]));
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        assert_eq!(p.records.len(), 1);
        assert_eq!(p.records[0].alias, "甲；此在；乙");
        let audit = fs::read_to_string(root.join("baseline/termbase/audit.jsonl")).expect("audit");
        assert!(audit.contains("\"aliasAdded\":[\"此在\",\"乙\"]"), "{audit}");
        assert!(audit.contains("\"skippedAliases\":[\"甲\"]"), "{audit}");
    }

    #[test]
    fn merge_candidates_filter_empty_and_dedupe_in_order() {
        let candidates = merge_candidates("此在", "乙； ；甲；乙；此在；甲");
        assert_eq!(candidates, vec!["此在", "乙", "甲"]);
        let to_existing = vec!["此在".to_string(), "甲".to_string(), "乙".to_string()];
        let (added, skipped) = plan_aliases("甲", &to_existing);
        assert_eq!(added, vec!["此在", "乙"]);
        assert_eq!(skipped, vec!["甲"]);
        assert_eq!(append_aliases("甲", &added), "甲；此在；乙");
        assert_eq!(append_aliases("", &added), "此在；乙");
    }

    #[test]
    fn merge_rejects_self_merge() {
        let root = setup("merge-self");
        let e = merge(&root, "terms", "此在", "此在", "2026-12-05", "x", false);
        assert_ne!(e.exit_code, EXIT_OK);
    }

    #[test]
    fn merge_dry_run_leaves_tbx_and_audit_untouched() {
        let root = setup("merge-dry");
        let e = add(&root, &base_args("terms", "存在"));
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        assert_eq!(set_alias(&root, "此在", "甲；乙").exit_code, EXIT_OK);
        assert_eq!(set_alias(&root, "存在", "甲").exit_code, EXIT_OK);
        let before = fs::read_to_string(root.join("baseline/termbase/terms.tbx")).expect("read");
        let e = merge(&root, "terms", "此在", "存在", "2026-12-05", "x", true);
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        assert_eq!(e.data["alias_added"], json!(["此在", "乙"]));
        assert_eq!(e.data["skipped_aliases"], json!(["甲"]));
        let after = fs::read_to_string(root.join("baseline/termbase/terms.tbx")).expect("read");
        assert_eq!(before, after);
        assert!(!root.join("baseline/termbase/audit.jsonl").exists());
    }

    #[test]
    fn merge_audit_failure_returns_error_with_tbx_written() {
        let root = setup("merge-audit-fail");
        let e = add(&root, &base_args("terms", "存在"));
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        fs::create_dir_all(root.join("baseline/termbase/audit.jsonl")).expect("audit dir");
        let e = merge(&root, "terms", "此在", "存在", "2026-12-05", "同概念异拼写", false);
        assert_eq!(e.exit_code, EXIT_DATA_ERROR);
        let msgs = failed(&e);
        assert!(msgs.contains("E_AUDIT"), "{msgs}");
        assert!(msgs.contains("TBX 已落盘"), "{msgs}");
        assert_eq!(e.data["tbx_written"].as_bool(), Some(true));
        assert_eq!(e.data["alias_added"], json!(["此在"]));
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        assert_eq!(p.records.len(), 1);
        assert_eq!(p.records[0].key, "存在");
    }

    #[test]
    fn withdraw_audit_failure_returns_error_with_tbx_written() {
        let root = setup("withdraw-audit-fail");
        fs::create_dir_all(root.join("baseline/termbase/audit.jsonl")).expect("audit dir");
        let keys = vec!["此在".to_string()];
        let e = withdraw(&root, "terms", &keys, "2026-12-05", "登记未用", false);
        assert_eq!(e.exit_code, EXIT_DATA_ERROR);
        let msgs = failed(&e);
        assert!(msgs.contains("E_AUDIT"), "{msgs}");
        assert!(msgs.contains("TBX 已落盘"), "{msgs}");
        assert_eq!(e.data["tbx_written"].as_bool(), Some(true));
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        assert_eq!(p.records[0].status, "deprecated");
    }

    #[test]
    fn query_filters_and_exists() {
        let root = setup("query");
        let e = query(
            &root,
            &QueryArgs {
                kind: "terms",
                key: Some("此在"),
                section: None,
                status: None,
                field: None,
                value: None,
                exists: None,
            },
        );
        assert_eq!(e.exit_code, EXIT_OK);
        assert_eq!(e.data["count"].as_u64(), Some(1));
        let e = query(
            &root,
            &QueryArgs {
                kind: "terms",
                key: None,
                section: None,
                status: None,
                field: None,
                value: None,
                exists: Some("不存在"),
            },
        );
        assert_ne!(e.exit_code, EXIT_OK);
        assert_eq!(e.data["exists"].as_bool(), Some(false));
    }

    #[test]
    fn query_rejects_value_without_field() {
        let root = setup("query-value-no-field");
        // 仅给 --value 无 --field：不得静默忽略 value 返回全量记录。
        let e = query(
            &root,
            &QueryArgs {
                kind: "terms",
                key: None,
                section: None,
                status: None,
                field: None,
                value: Some("此在"),
                exists: None,
            },
        );
        assert_eq!(e.exit_code, EXIT_INPUT_MISSING, "{:?}", failed(&e));
        assert!(failed(&e).contains("E_FIELD"), "{}", failed(&e));
        assert!(failed(&e).contains("--field"), "{}", failed(&e));
        assert!(e.data.is_null());
        // --field 与 --value 同用仍按字段过滤。
        let ok = query(
            &root,
            &QueryArgs {
                kind: "terms",
                key: None,
                section: None,
                status: None,
                field: Some("key"),
                value: Some("此在"),
                exists: None,
            },
        );
        assert_eq!(ok.exit_code, EXIT_OK, "{:?}", failed(&ok));
        assert_eq!(ok.data["count"], 1);
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn lock_blocks_second_writer() {
        let root = setup("lock");
        fs::write(
            file_of(&root, Kind::Terms).with_extension("terms.tbx.lock"),
            format!("pid={}\nstarted={}\n", std::process::id(), now_unix()),
        )
        .expect("lock");
        let e = add(&root, &base_args("terms", "存在"));
        assert_ne!(e.exit_code, EXIT_OK);
        assert!(failed(&e).contains("E_LOCKED"));
    }

    #[test]
    fn add_acquires_lock_before_loading_input() {
        let root = std::env::temp_dir().join(format!("sep-tb-w-{}-lock-before-load", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("baseline/termbase")).unwrap();
        let lp = file_of(&root, Kind::Terms).with_extension("terms.tbx.lock");
        fs::write(&lp, format!("pid={}\nstarted={}\n", std::process::id(), now_unix())).unwrap();
        // terms.tbx 缺失：旧实现先 load 报 E_INPUT_MISSING；新实现入口持锁先报 E_LOCKED。
        let e = add(&root, &base_args("terms", "存在"));
        assert_eq!(e.exit_code, EXIT_VIOLATION, "{}", failed(&e));
        assert!(failed(&e).contains("E_LOCKED"), "{}", failed(&e));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn stale_lock_is_reclaimed() {
        let root = setup("lock-stale");
        let lp = file_of(&root, Kind::Terms).with_extension("terms.tbx.lock");
        fs::write(&lp, "pid=999999\nstarted=0\n").unwrap();
        let e = add(&root, &base_args("terms", "存在"));
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        assert!(!lp.exists(), "退出后应释放锁");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn dead_pid_lock_is_reclaimed_within_lease() {
        let root = setup("lock-dead");
        let lp = file_of(&root, Kind::Terms).with_extension("terms.tbx.lock");
        fs::write(&lp, format!("pid=999999\nstarted={}\n", now_unix())).unwrap();
        let e = add(&root, &base_args("terms", "存在"));
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn add_recomputes_source_lang_with_first() {
        let root = setup("add-lang-first");
        let mut a = base_args("terms", "和辻哲郎");
        a.source = "和辻哲郎";
        a.first = Some("japanese-aesthetics");
        let e = add(&root, &a);
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        let rec = p.records.iter().find(|r| r.key == "和辻哲郎").expect("added");
        assert_eq!(rec.source_lang, "ja");
        // 显式 --source-lang 仍覆盖自动判定。
        let mut b = base_args("terms", "西田幾多郎");
        b.source = "西田幾多郎";
        b.first = Some("japanese-aesthetics");
        b.source_lang = Some("zh-Hant");
        let e = add(&root, &b);
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        let rec = p.records.iter().find(|r| r.key == "西田幾多郎").expect("added2");
        assert_eq!(rec.source_lang, "zh-Hant");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn set_first_recomputes_source_lang() {
        let root = setup("set-first-lang");
        let e = set(
            &root,
            &SetArgs {
                kind: "terms",
                key: "此在",
                field: "source",
                value: "此在",
                date: None,
                reason: None,
            },
        );
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        let e = set(
            &root,
            &SetArgs {
                kind: "terms",
                key: "此在",
                field: "first",
                value: "kokugaku-school",
                date: None,
                reason: None,
            },
        );
        assert_eq!(e.exit_code, EXIT_OK, "{}", failed(&e));
        let p = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        assert_eq!(p.records[0].source_lang, "ja");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_after_detects_tampered_header_counts_and_kind() {
        let root = setup("check-counts");
        let parsed = tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("parse");
        let path = root.join("baseline/termbase/terms.tbx");
        for tamper in ["owner_missing", "basis_missing", "und_lang"] {
            let mut counts = tbx::counts(&parsed.records);
            match tamper {
                "owner_missing" => counts.owner_missing += 1,
                "basis_missing" => counts.basis_missing += 1,
                _ => counts.und_lang += 1,
            }
            fs::write(&path, tbx::serialize(Kind::Terms, &parsed.records, &counts)).unwrap();
            let err = check_after(&root, Kind::Terms).expect_err(tamper);
            assert!(failed(&err).contains("计数摘要"), "{}: {}", tamper, failed(&err));
        }
        // kind 与文件 profile 不符：旧 check_after 不比 parsed.kind。
        let root2 = setup("check-kind");
        let mut rec = Record::base(Kind::Persons, "B", "B", "乙");
        rec.section = "B".to_string();
        rec.order = 0;
        rec.date = "2026-12-01".to_string();
        rec.source_ref = "ADR".to_string();
        let recs = vec![rec];
        let counts = tbx::counts(&recs);
        fs::write(
            root2.join("baseline/termbase/persons.tbx"),
            tbx::serialize(Kind::Terms, &recs, &counts),
        )
        .unwrap();
        let err = check_after(&root2, Kind::Persons).expect_err("kind mismatch must fail");
        assert!(failed(&err).contains("profile"), "{}", failed(&err));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&root2);
    }

    #[test]
    fn save_rejects_stale_snapshot_instead_of_overwriting() {
        let root = setup("save-stale");
        let parsed = load(&root, Kind::Terms).expect("load");
        let snapshot = parsed.raw.clone();
        let mut records = parsed.records.clone();
        let mut rec = Record::base(Kind::Terms, "存在", "Sein", "存在");
        rec.section = "C".to_string();
        rec.order = 1;
        rec.date = "2026-12-02".to_string();
        rec.source_ref = "ADR".to_string();
        records.push(rec);
        // 模拟另一写者在载入后落盘（旁路写／失效锁）。
        let path = root.join("baseline/termbase/terms.tbx");
        let mut other = tbx::parse(&path).expect("parse");
        other.records[0].target = "在".to_string();
        let counts = tbx::counts(&other.records);
        fs::write(&path, tbx::serialize(Kind::Terms, &other.records, &counts)).unwrap();
        let foreign = fs::read_to_string(&path).unwrap();
        let _lock = Lock::acquire(&root, Kind::Terms).expect("lock");
        let err = save(&root, Kind::Terms, &mut records, &snapshot).expect_err("stale snapshot must fail");
        assert_eq!(err.exit_code, EXIT_VIOLATION);
        assert!(failed(&err).contains("E_STALE"), "{}", failed(&err));
        assert_eq!(fs::read_to_string(&path).unwrap(), foreign, "不得覆盖他人改动");
        let _ = fs::remove_dir_all(&root);
    }
}
