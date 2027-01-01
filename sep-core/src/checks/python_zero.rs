//! 零 Python 防复发门（073-A3.8；ADR-0126 Python 面清零）。
//!
//! 四条判据：
//! 1. `tools/**/*.py` 不得存在（Tier A＋B 已全迁 Rust）；
//! 2. `specs/**/*.py` 必须 ⊆ 冻结清单 `specs/073-residual-consolidation/results/py-history-manifest.tsv`
//!    （清单生成／校验已迁 Rust：`sep audit py-manifest`；历史脚本冻结、不迁 Rust、不进删除面）；
//! 3. 冻结清单内容必须与当前重算结果逐字节一致（防止改了冻结脚本不重生成清单）；
//! 4. 活跃文档不得出现 Python 调用命令（`python … .py`／`python -m …`／`uv run … python`）。
//!
//! 白名单：`rules/adr/**`（ADR 历史豁免）、`rules/reference/**`（第三方参考副本，含上游技能文档与脚本，
//! 不改写、不属项目工具链）、历史 results／results-full／execution-log、
//! `specs/035-entry-pdf` PDF 链与 `.github/workflows/create-pdf.yml`（ADR-0107 §5）。判官只读。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;

const MANIFEST: &str = "specs/073-residual-consolidation/results/py-history-manifest.tsv";
/// 089 SEP-062：非 Rust 脚本防复发扩展到 JS／MJS／CJS（Tier A/B 禁新增；历史件冻结含 sha256）。
const JS_MANIFEST: &str = "specs/090-comprehensive-audit-and-engineering/results/js-history-manifest.tsv";
/// 历史规格根文档（spec/plan/tasks）中保留的旧 Python 命令冻结清单（`specs/README.md` 历史档案口径）。
const LEGACY_SPECS_MANIFEST: &str = "specs/090-comprehensive-audit-and-engineering/results/legacy-spec-python-docs.tsv";

static PY_INVOKE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)\bpython[0-9.]*\s+(?:-[A-Za-z]+\s+)*(?:[^\s`'"]*\.py\b|-m\s+[A-Za-z0-9_.]+|-c\s+\S)"#).unwrap()
});
/// Windows `py` 启动器：`py -3 tools/x.py`、`py -m mod`、`py -c "…"`。
static PY_LAUNCHER_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)\bpy(?:\.exe)?\s+(?:-[0-9.]+\s+)?(?:-[A-Za-z]+\s+)*(?:[^\s`'"]*\.py\b|-m\s+[A-Za-z0-9_.]+|-c\s+\S)"#,
    )
    .unwrap()
});
static UV_RUN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\b(?:uv\s+run)\b[^\n`]*\bpython[0-9.]*\b"#).unwrap());
static JS_INVOKE_RE: LazyLock<Regex> = LazyLock::new(|| {
    // 仅匹配 Node／Bun 直接跑 JS 文件；`bunx markdownlint-cli2` 这类工具链调用不命中。
    Regex::new(r#"(?i)\b(?:node|bun)\s+(?:run\s+)?[^\s`'"]*\.(?:js|mjs|cjs)\b"#).unwrap()
});

fn is_js_script(path: &str) -> bool {
    path.ends_with(".js") || path.ends_with(".mjs") || path.ends_with(".cjs")
}
// 根级治理文档清单（`sep-core/DEPENDENCIES.md` 按 ADR-0110／ADR-0161 落 `sep-core/` 后仍在此显式纳入活跃扫描）。
static ROOT_DOCS: [&str; 7] = [
    "AGENTS.md",
    "README.md",
    "CONTRIBUTING.md",
    "GOVERNANCE.md",
    "CHANGELOG.md",
    "CODE_OF_CONDUCT.md",
    "sep-core/DEPENDENCIES.md",
];

fn git_tracked(root: &Path) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .args(["ls-files", "-z", "--cached", "--others", "--exclude-standard"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git 不可用：{e}"))?;
    if !out.status.success() {
        return Err("git ls-files 失败".to_string());
    }
    Ok(out
        .stdout
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).to_string())
        .collect())
}

fn load_manifest(root: &Path) -> Result<BTreeSet<String>, String> {
    let path = root.join(MANIFEST);
    let text = fs::read_to_string(&path).map_err(|e| format!("读冻结清单失败 {}: {e}", path.display()))?;
    let mut out = BTreeSet::new();
    for (i, line) in text.lines().enumerate() {
        if i == 0 || line.trim().is_empty() {
            continue;
        }
        if let Some(first) = line.split('\t').next()
            && !first.is_empty()
        {
            out.insert(first.to_string());
        }
    }
    Ok(out)
}

fn is_results_history(path: &str) -> bool {
    path.contains("/results/")
        || path.contains("/results-full/")
        || path.contains("/execution-log/")
        || path.ends_with("/execution-log.md")
}

fn is_spec_root_doc(path: &str) -> bool {
    let mut parts = path.split('/');
    matches!(
        (parts.next(), parts.next(), parts.next(), parts.next()),
        (Some("specs"), Some(_), Some("spec.md" | "plan.md" | "tasks.md"), None)
    )
}

fn load_legacy_spec_docs(root: &Path) -> BTreeSet<String> {
    let Ok(text) = fs::read_to_string(root.join(LEGACY_SPECS_MANIFEST)) else {
        return BTreeSet::new();
    };
    text.lines()
        .enumerate()
        .filter(|(i, line)| *i > 0 && !line.trim().is_empty())
        .filter_map(|(_, line)| line.split('\t').next().filter(|s| !s.is_empty()).map(str::to_string))
        .collect()
}

/// 活跃文档面：规范、根文档、README、baseline 文本、.github、001 契约与规格根文档（spec/plan/tasks）。
/// ADR／历史 results／PDF 工作流另有白名单。
fn is_active_doc(path: &str) -> bool {
    if path.starts_with("rules/adr/") || path.starts_with("rules/reference/") || is_results_history(path) {
        return false;
    }
    if path == ".github/workflows/create-pdf.yml" {
        return false;
    }
    let ext_ok = path.ends_with(".md") || path.ends_with(".yml") || path.ends_with(".yaml");
    if !ext_ok {
        return false;
    }
    if ROOT_DOCS.contains(&path) {
        return true;
    }
    path.starts_with("rules/")
        || path == "tasks/README.md"
        || path.starts_with("tools/")
        || path == "journal/README.md"
        || path.starts_with("baseline/")
        || path.starts_with(".github/")
        || path.starts_with("specs/001-sep-sync-pipeline/contracts/")
        || is_spec_root_doc(path)
}

fn load_js_manifest(root: &Path) -> Result<std::collections::BTreeMap<String, String>, String> {
    let path = root.join(JS_MANIFEST);
    let text = fs::read_to_string(&path).map_err(|e| format!("读 JS 冻结清单失败 {}: {e}", path.display()))?;
    let mut out = std::collections::BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        if i == 0 || line.trim().is_empty() {
            continue;
        }
        let mut cols = line.split('\t');
        let rel = cols.next().unwrap_or("").to_string();
        let sha = cols.next().unwrap_or("").to_string();
        if !rel.is_empty() && !sha.is_empty() {
            out.insert(rel, sha);
        }
    }
    Ok(out)
}

fn sha256_hex(path: &Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let data = fs::read(path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    Ok(Sha256::digest(&data).iter().map(|b| format!("{b:02x}")).collect())
}

fn scan_text_hits(text: &str) -> Vec<String> {
    let mut hits = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if PY_INVOKE_RE.is_match(line)
            || PY_LAUNCHER_RE.is_match(line)
            || UV_RUN_RE.is_match(line)
            || JS_INVOKE_RE.is_match(line)
        {
            hits.push(format!("L{}: {}", i + 1, line.trim()));
        }
    }
    hits
}

#[derive(Debug)]
struct Report {
    tracked: usize,
    tools_py: Vec<String>,
    specs_py: usize,
    specs_py_outside_frozen: Vec<String>,
    frozen: usize,
    tools_js: Vec<String>,
    specs_js: usize,
    specs_js_outside_frozen: Vec<String>,
    js_sha_mismatch: Vec<String>,
    js_frozen: usize,
    active_ref_hits: Vec<Value>,
    ok: bool,
}

fn evaluate(
    root: &Path,
    tracked: &[String],
    frozen: &BTreeSet<String>,
    js_frozen: &std::collections::BTreeMap<String, String>,
) -> Result<Report, String> {
    let tools_py: Vec<String> = tracked
        .iter()
        .filter(|p| p.starts_with("tools/") && p.ends_with(".py"))
        .cloned()
        .collect();
    let specs_py_paths: Vec<&String> = tracked
        .iter()
        .filter(|p| p.starts_with("specs/") && p.ends_with(".py"))
        .collect();
    let allowed = frozen;
    let mut outside: Vec<String> = specs_py_paths
        .iter()
        .filter(|p| !allowed.contains(p.as_str()))
        .map(|p| (*p).clone())
        .collect();
    outside.sort();
    // JS：tools/ 不得有；specs/ 必须 ⊆ 冻结清单且 sha256 一致（089 SEP-062）。
    let tools_js: Vec<String> = tracked
        .iter()
        .filter(|p| p.starts_with("tools/") && is_js_script(p))
        .cloned()
        .collect();
    let specs_js_paths: Vec<&String> = tracked
        .iter()
        .filter(|p| p.starts_with("specs/") && is_js_script(p))
        .collect();
    let mut specs_js_outside: Vec<String> = specs_js_paths
        .iter()
        .filter(|p| !js_frozen.contains_key(p.as_str()))
        .map(|p| (*p).clone())
        .collect();
    specs_js_outside.sort();
    let mut js_sha_mismatch = Vec::new();
    for p in &specs_js_paths {
        if let Some(want) = js_frozen.get(p.as_str()) {
            let got = sha256_hex(&root.join(p))?;
            if got != *want {
                js_sha_mismatch.push((*p).clone());
            }
        }
    }
    let legacy_spec_docs = load_legacy_spec_docs(root);
    let mut hits: Vec<Value> = Vec::new();
    for p in tracked {
        if !is_active_doc(p) || legacy_spec_docs.contains(p) {
            continue;
        }
        let text = fs::read_to_string(root.join(p)).map_err(|e| format!("读取活跃文档失败：{p}（{e}）"))?;
        for h in scan_text_hits(&text) {
            hits.push(json!({"path": p, "hit": h}));
        }
    }
    let ok = tools_py.is_empty()
        && outside.is_empty()
        && tools_js.is_empty()
        && specs_js_outside.is_empty()
        && js_sha_mismatch.is_empty()
        && hits.is_empty();
    Ok(Report {
        tracked: tracked.len(),
        tools_py,
        specs_py: specs_py_paths.len(),
        specs_py_outside_frozen: outside,
        frozen: frozen.len(),
        tools_js,
        specs_js: specs_js_paths.len(),
        specs_js_outside_frozen: specs_js_outside,
        js_sha_mismatch,
        js_frozen: js_frozen.len(),
        active_ref_hits: hits,
        ok,
    })
}

pub fn run(root: &Path) -> Envelope {
    let tracked = match git_tracked(root) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.python-zero", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_GIT", err)]);
        }
    };
    let frozen = match load_manifest(root) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.python-zero", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_MANIFEST", err)]);
        }
    };
    let js_frozen = match load_js_manifest(root) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.python-zero", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_JS_MANIFEST", err)]);
        }
    };
    let report = match evaluate(root, &tracked, &frozen, &js_frozen) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.python-zero", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_DATA", err)]);
        }
    };
    let manifest_error = crate::checks::py_manifest::verify_manifest(root).err();
    let manifest_ok = manifest_error.is_none();
    let ok = report.ok && manifest_ok;
    let code = if ok { EXIT_OK } else { EXIT_VIOLATION };
    let mut env = Envelope::new("check.python-zero", code).with_data(json!({
        "tracked": report.tracked,
        "tools_py": report.tools_py,
        "specs_py": report.specs_py,
        "specs_py_outside_frozen": report.specs_py_outside_frozen,
        "manifest_paths": report.frozen,
        "manifest_ok": manifest_ok,
        "manifest_error": manifest_error,
        "tools_js": report.tools_js,
        "specs_js": report.specs_js,
        "specs_js_outside_frozen": report.specs_js_outside_frozen,
        "js_sha_mismatch": report.js_sha_mismatch,
        "js_manifest_paths": report.js_frozen,
        "active_ref_hits": report.active_ref_hits,
        "whitelist": [
            "rules/adr/**",
            "**/results/**",
            "**/results-full/**",
            "**/execution-log/**",
            ".github/workflows/create-pdf.yml",
        ],
        "ok": ok,
    }));
    if !ok {
        let mut details = Vec::new();
        if !report.tools_py.is_empty() {
            details.push(format!("tools 下仍有 Python {} 件", report.tools_py.len()));
        }
        if !report.specs_py_outside_frozen.is_empty() {
            details.push(format!(
                "specs 下未冻结 Python {} 件",
                report.specs_py_outside_frozen.len()
            ));
        }
        if !report.tools_js.is_empty() {
            details.push(format!("tools 下出现 JS 脚本 {} 件", report.tools_js.len()));
        }
        if !report.specs_js_outside_frozen.is_empty() {
            details.push(format!("specs 下未冻结 JS {} 件", report.specs_js_outside_frozen.len()));
        }
        if !report.js_sha_mismatch.is_empty() {
            details.push(format!("冻结 JS 内容变化 {} 件", report.js_sha_mismatch.len()));
        }
        if !report.active_ref_hits.is_empty() {
            details.push(format!(
                "活跃文档仍有 Python／JS 调用 {} 处",
                report.active_ref_hits.len()
            ));
        }
        if let Some(err) = &manifest_error {
            details.push(err.clone());
        }
        env = env.with_errors(vec![Diagnostic::error("E_PYTHON_ZERO", details.join("；"))]);
    }
    env
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn tmp(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-python-zero-{}-{tag}-{n}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(p, text).unwrap();
    }

    #[test]
    fn clean_tree_passes() {
        let root = tmp("clean");
        write(&root, "rules/01.md", "运行 `sep check terms`。\n");
        write(&root, "specs/foo/bin/hist.py", "pass\n");
        let frozen: BTreeSet<String> = ["specs/foo/bin/hist.py".to_string()].into_iter().collect();
        let tracked = vec!["rules/01.md".to_string(), "specs/foo/bin/hist.py".to_string()];
        let rep = evaluate(&root, &tracked, &frozen, &Default::default()).unwrap();
        assert!(rep.ok, "{rep:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tools_py_counterexample_is_red() {
        let root = tmp("tools");
        write(&root, "tools/check_x.py", "print(1)\n");
        let frozen = BTreeSet::new();
        let tracked = vec!["tools/check_x.py".to_string()];
        let rep = evaluate(&root, &tracked, &frozen, &Default::default()).unwrap();
        assert!(!rep.ok);
        assert_eq!(rep.tools_py, vec!["tools/check_x.py".to_string()]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn unfrozen_spec_py_counterexample_is_red() {
        let root = tmp("specs");
        write(&root, "specs/999-new/bin/oneoff.py", "pass\n");
        let frozen = BTreeSet::new();
        let tracked = vec!["specs/999-new/bin/oneoff.py".to_string()];
        let rep = evaluate(&root, &tracked, &frozen, &Default::default()).unwrap();
        assert!(!rep.ok);
        assert_eq!(
            rep.specs_py_outside_frozen,
            vec!["specs/999-new/bin/oneoff.py".to_string()]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn active_doc_python_invocation_counterexample_is_red() {
        let root = tmp("docs");
        write(&root, "rules/05/tools.md", "运行 `python tools/old.py --check`\n");
        write(&root, "rules/adr/0001.md", "历史：`python tools/old.py`\n");
        write(&root, "specs/x/results/r.md", "`python tools/old.py`\n");
        write(&root, ".github/workflows/create-pdf.yml", "run: python mdconv.py\n");
        let frozen = BTreeSet::new();
        let tracked = vec![
            "rules/05/tools.md".to_string(),
            "rules/adr/0001.md".to_string(),
            "specs/x/results/r.md".to_string(),
            ".github/workflows/create-pdf.yml".to_string(),
        ];
        let rep = evaluate(&root, &tracked, &frozen, &Default::default()).unwrap();
        assert!(!rep.ok);
        assert_eq!(rep.active_ref_hits.len(), 1, "{:?}", rep.active_ref_hits);
        assert_eq!(rep.active_ref_hits[0]["path"], "rules/05/tools.md");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn python_dash_m_and_uv_run_detected() {
        assert!(!scan_text_hits("python -m unittest discover -s tools/tests").is_empty());
        assert!(!scan_text_hits("uv run --with typst python x.py").is_empty());
        assert!(!scan_text_hits("python -c \"import os; print(os.getcwd())\"").is_empty());
        assert!(!scan_text_hits("py -3 tools/old.py --check").is_empty());
        assert!(!scan_text_hits("py.exe -c \"print(1)\"").is_empty());
        assert!(scan_text_hits("sfp sep check terms").is_empty());
        assert!(scan_text_hits("历史 `tools/old.py` 已退役").is_empty());
        assert!(scan_text_hits("copy file to a tmp path").is_empty());
    }

    #[test]
    fn active_spec_root_docs_are_scanned_but_legacy_manifest_freezes_old_ones() {
        let root = tmp("spec-docs");
        write(&root, "specs/999-new/spec.md", "运行 `python tools/old.py`\n");
        write(&root, "specs/999-new/plan.md", "`python -c \"print(1)\"`\n");
        write(&root, "specs/999-new/results/r.md", "`python tools/hist.py`\n");
        write(&root, "specs/999-new/tasks.md", "`py -3 tools/old.py`\n");
        let tracked = vec![
            "specs/999-new/spec.md".to_string(),
            "specs/999-new/plan.md".to_string(),
            "specs/999-new/results/r.md".to_string(),
            "specs/999-new/tasks.md".to_string(),
        ];
        let rep = evaluate(&root, &tracked, &BTreeSet::new(), &Default::default()).unwrap();
        let paths: Vec<&str> = rep.active_ref_hits.iter().filter_map(|h| h["path"].as_str()).collect();
        assert_eq!(
            paths,
            vec![
                "specs/999-new/spec.md",
                "specs/999-new/plan.md",
                "specs/999-new/tasks.md"
            ]
        );
        // 历史冻结清单内的规格根文档免扫，未登记的仍扫。
        write(
            &root,
            LEGACY_SPECS_MANIFEST,
            "path\nspecs/999-new/spec.md\nspecs/999-new/plan.md\nspecs/999-new/tasks.md\n",
        );
        let rep = evaluate(&root, &tracked, &BTreeSet::new(), &Default::default()).unwrap();
        assert!(rep.active_ref_hits.is_empty(), "{:?}", rep.active_ref_hits);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn js_counterexamples_are_red() {
        let root = tmp("js");
        write(&root, "tools/evil.mjs", "console.log(1)\n");
        write(&root, "specs/999-new/bin/oneoff.js", "console.log(1)\n");
        write(
            &root,
            "specs/073-residual-consolidation/bin/frozen.js",
            "console.log(1)\n",
        );
        let tracked = vec![
            "tools/evil.mjs".to_string(),
            "specs/999-new/bin/oneoff.js".to_string(),
            "specs/073-residual-consolidation/bin/frozen.js".to_string(),
        ];
        let frozen = BTreeSet::new();
        let mut js_frozen = std::collections::BTreeMap::new();
        js_frozen.insert(
            "specs/073-residual-consolidation/bin/frozen.js".to_string(),
            "0".repeat(64),
        );
        let rep = evaluate(&root, &tracked, &frozen, &js_frozen).unwrap();
        assert!(!rep.ok);
        assert_eq!(rep.tools_js, vec!["tools/evil.mjs".to_string()]);
        assert_eq!(
            rep.specs_js_outside_frozen,
            vec!["specs/999-new/bin/oneoff.js".to_string()]
        );
        assert_eq!(
            rep.js_sha_mismatch,
            vec!["specs/073-residual-consolidation/bin/frozen.js".to_string()]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn js_invocation_in_active_doc_detected_but_bunx_allowed() {
        assert!(!scan_text_hits("node specs/073/bin/p13_classify_polysemy.js").is_empty());
        assert!(!scan_text_hits("bun run specs/x/bin/a.mjs").is_empty());
        assert!(scan_text_hits("bunx markdownlint-cli2 \"**/*.md\"").is_empty());
        assert!(scan_text_hits("sep check python-zero").is_empty());
    }

    #[test]
    fn unreadable_active_doc_is_error_not_skip() {
        let root = tmp("unreadable");
        let frozen = BTreeSet::new();
        let tracked = vec!["rules/missing.md".to_string()];
        let err =
            evaluate(&root, &tracked, &frozen, &Default::default()).expect_err("缺活跃文档应显式报错，不得静默跳过");
        assert!(err.contains("rules/missing.md"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reference_docs_are_exempt_but_project_rules_still_checked() {
        let root = tmp("reference-exempt");
        write(
            &root,
            "rules/reference/skill/README.md",
            "python scripts/validate.py --audit\n",
        );
        write(&root, "rules/05/tools.md", "python tools/old.py --check\n");
        let tracked = vec![
            "rules/reference/skill/README.md".to_string(),
            "rules/05/tools.md".to_string(),
        ];
        let rep = evaluate(&root, &tracked, &BTreeSet::new(), &Default::default()).expect("evaluate");
        let paths: Vec<&str> = rep.active_ref_hits.iter().filter_map(|h| h["path"].as_str()).collect();
        assert_eq!(paths, vec!["rules/05/tools.md"]);
        let _ = fs::remove_dir_all(&root);
    }
}
