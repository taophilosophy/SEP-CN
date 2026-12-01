//! 1.1 目录链：`specs/README.md` 索引生成（自 `tools/spec_index.py` 迁移）。
//!
//! 判据：与 Python 版生成文本一致（同样的标题/状态提取、排序、表格与页脚）；
//! `--check` 只读，不写盘；写入后读回比对，失败即非零退出。

use crate::{Diagnostic, Envelope, EXIT_OK, EXIT_VIOLATION};
use regex::Regex;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const HEADER: &str = "# 规格目录索引\n\n\
<!-- 本文件由 `tools/spec_index.py` 生成，不手改；门禁 check_layout 的 L3 以此文件为 specs 的索引。 -->\n\n\
容器 schema 见 `rules/layout.json` 的 `specs_container`：必需 `spec.md`；\
禁止 `tmp/`、`__pycache__/`；规格根不得放 JSON（`results/` 承载）；\
`execution-log.md` 与 `execution-log/` 二选一。\n\n\
| 编号 | 标题 | 状态 | bin | results | 执行记录 |\n\
| --- | --- | --- | --- | --- | --- |\n";

static TITLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^#\s+(.+?)\s*$").unwrap());
static TITLE_PREFIX_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^specs/\d{3}[^：:]*[：:]\s*").unwrap());
static STATE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*\*状态\*\*\s*[：:]\s*([^｜|\n]+)").unwrap());
static STATE_ROW_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\|\s*状态\s*\|\s*([^|]+)\|").unwrap());
static DIR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{3}-").unwrap());

fn head_lines(path: &Path, n: usize) -> Vec<String> {
    let Ok(file) = fs::File::open(path) else {
        return Vec::new();
    };
    BufReader::new(file)
        .lines()
        .take(n)
        .map_while(Result::ok)
        .collect()
}

fn title_of(spec_md: &Path) -> String {
    for line in head_lines(spec_md, 60) {
        if let Some(caps) = TITLE_RE.captures(&line) {
            let t = TITLE_PREFIX_RE.replace(caps.get(1).map_or("", |m| m.as_str()), "");
            return t.replace('|', "／").trim().to_string();
        }
    }
    "—".to_string()
}

fn state_of(spec_md: &Path) -> String {
    for line in head_lines(spec_md, 60) {
        if let Some(caps) = STATE_RE.captures(&line) {
            return caps
                .get(1)
                .map_or("", |m| m.as_str())
                .replace('|', "／")
                .trim()
                .to_string();
        }
        if let Some(caps) = STATE_ROW_RE.captures(&line) {
            return caps
                .get(1)
                .map_or("", |m| m.as_str())
                .trim()
                .to_string();
        }
    }
    "—".to_string()
}

fn children(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

fn build(root: &Path) -> (String, usize) {
    let specs = root.join("specs");
    let mut dirs: Vec<String> = fs::read_dir(&specs)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|name| DIR_RE.is_match(name))
                .collect()
        })
        .unwrap_or_default();
    dirs.sort();
    let mut rows = Vec::with_capacity(dirs.len());
    for name in &dirs {
        let full = specs.join(name);
        let kids = children(&full);
        let has_spec = kids.iter().any(|k| k == "spec.md");
        let spec_md = full.join("spec.md");
        let title = if has_spec {
            title_of(&spec_md)
        } else {
            "（缺 spec.md）".to_string()
        };
        let state = if has_spec {
            state_of(&spec_md)
        } else {
            "—".to_string()
        };
        let bin_mark = if kids.iter().any(|k| k == "bin") { "✓" } else { "—" };
        let res_mark = if kids.iter().any(|k| k == "results") { "✓" } else { "—" };
        let log_mark = if kids.iter().any(|k| k == "execution-log") {
            "目录"
        } else if kids.iter().any(|k| k == "execution-log.md") {
            "单文件"
        } else {
            "—"
        };
        rows.push(format!(
            "| [{name}]({name}/spec.md) | {title} | {state} | {bin_mark} | {res_mark} | {log_mark} |"
        ));
    }
    let total = rows.len();
    let text = format!("{HEADER}{}\n\n共 {total} 个规格目录。\n", rows.join("\n"));
    (text, total)
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or_else(|| "索引路径无父目录".to_string())?;
    let tmp: PathBuf = dir.join(".README.md.tmp");
    fs::write(&tmp, text).map_err(|e| format!("写临时文件失败: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("替换索引失败: {e}"))?;
    let readback = fs::read_to_string(path).map_err(|e| format!("读回索引失败: {e}"))?;
    if readback.trim() != text.trim() {
        return Err("写入后读回不一致（A14 可追溯写失败）".to_string());
    }
    Ok(())
}

pub fn index(root: &Path, check: bool) -> Envelope {
    let (text, total) = build(root);
    let path = root.join("specs/README.md");
    if check {
        let cur = fs::read_to_string(&path).unwrap_or_default();
        if cur.trim() != text.trim() {
            return Envelope::new("specs.index", EXIT_VIOLATION).with_errors(vec![
                Diagnostic::error(
                    "E_SPEC_INDEX",
                    "specs/README.md 与目录不一致（运行 sep specs index 重生成）",
                ),
            ]);
        }
        return Envelope::new("specs.index", EXIT_OK).with_data(serde_json::json!({
            "path": "specs/README.md",
            "total": total,
            "check": true,
            "changed": false,
        }));
    }
    if let Err(err) = write_atomic(&path, &text) {
        return Envelope::new("specs.index", EXIT_VIOLATION)
            .with_errors(vec![Diagnostic::error("E_SPEC_INDEX", err)]);
    }
    Envelope::new("specs.index", EXIT_OK).with_data(serde_json::json!({
        "path": "specs/README.md",
        "total": total,
        "check": false,
        "changed": true,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "sep-spec-index-{}-{tag}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(root.join("specs/001-alpha")).expect("fixture alpha");
        fs::create_dir_all(root.join("specs/002-beta")).expect("fixture beta");
        fs::write(
            root.join("specs/001-alpha/spec.md"),
            "# specs/001-alpha：阿尔法工程\n\n**状态**：accepted（测试）\n",
        )
        .expect("spec alpha");
        fs::create_dir_all(root.join("specs/001-alpha/results")).expect("results");
        fs::write(root.join("specs/README.md"), "").expect("index");
        root
    }

    #[test]
    fn index_rows_match_python_shape() {
        let root = temp_root("rows");
        let env = index(&root, false);
        assert_eq!(env.exit_code, EXIT_OK);
        let text = fs::read_to_string(root.join("specs/README.md")).expect("read");
        assert!(text.contains("| [001-alpha](001-alpha/spec.md) | 阿尔法工程 | accepted（测试） | — | ✓ | — |"));
        assert!(text.contains("| [002-beta](002-beta/spec.md) | （缺 spec.md） | — | — | — | — |"));
        assert!(text.ends_with("共 2 个规格目录。\n"));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn index_check_detects_drift() {
        let root = temp_root("drift");
        let env = index(&root, true);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let env = index(&root, false);
        assert_eq!(env.exit_code, EXIT_OK);
        let env = index(&root, true);
        assert_eq!(env.exit_code, EXIT_OK);
        fs::remove_dir_all(root).expect("cleanup");
    }
}
