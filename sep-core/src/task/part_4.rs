//! `task.rs` 子模块 part_4（ADR-0147 拆分；行为不变）。
use super::*;

/// 从基线取英文标题（Python `_baseline_title` 同源）。
pub(crate) fn baseline_title(ctx: &Ctx, slug: &str) -> Option<String> {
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
pub(crate) fn scope_from_bundle(slug: &str, files: &[Value]) -> Vec<String> {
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

pub(crate) fn load_bundle_map(root: &Path) -> Result<HashMap<String, Vec<Value>>, String> {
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

pub(crate) fn task_scope_files(root: &Path, slug: &str) -> Vec<String> {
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
pub(crate) fn backfill_fields(root: &Path, go: bool, drop_legacy: bool) -> TaskResult<Value> {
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
pub(crate) fn create(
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
    if translation_mode == "llm-pe" && !matches!(pe_level, "full" | "light") {
        return Err(TaskError::usage(
            "llm-pe 任务的 --pe-level 仅支持 full／light（ADR-0093）",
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
        Some(z) => Some(z.trim().replace('\\', "/")),
        None => find_zh_doc(ctx, slug, baseline_title(ctx, slug).as_deref()).map(|z| format!("zh/{z}")),
    };
    let Some(z) = resolved_zh.filter(|z| !z.is_empty()) else {
        return Err(TaskError::precondition(format!(
            "无法定位中文文档（{slug}）：请用 --zh-doc 指定 zh/<letter>/<slug>.md"
        )));
    };
    if !z.starts_with("zh/") || z.split('/').any(|c| c == ".." || c.is_empty()) || !z.ends_with(".md") {
        return Err(TaskError::usage(format!(
            "--zh-doc 必须形如 zh/<letter>/<slug>.md（实际：{z}）"
        )));
    }
    // 073-A5.6：`zh_docs` 为唯一中文文档字段（主文在首）；`scope_files` 为原子内 en 清单。
    task["zh_docs"] = json!([z]);
    task["scope_files"] = json!(task_scope_files(ctx.root.as_path(), slug));
    ctx.save_task(&task)?;
    Ok(task)
}
