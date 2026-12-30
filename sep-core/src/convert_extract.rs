//! 1.2 转换器链：原始 HTML → 带节号块序列文本（自 `tools/extract_text.py` 迁移）。
//!
//! 判据：块渲染文本与 Python 版逐字节一致；输出 JSON 字段同构。

use crate::parser;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn now_iso() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("读文件失败: {e}"))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(crate::hex_lower(hasher.finalize()))
}

fn render_blocks(entry: &Value) -> String {
    let mut lines = Vec::new();
    let blocks = entry
        .get("blocks")
        .and_then(|b| b.as_array())
        .cloned()
        .unwrap_or_default();
    for b in blocks {
        let ty = b.get("type").and_then(|v| v.as_str()).unwrap_or("");
        let text = b.get("text").and_then(|v| v.as_str()).unwrap_or("");
        let line = match ty {
            "pubinfo" => format!(
                "[PUBINFO] First published {}; substantive revision {}",
                b.get("first_published").and_then(|v| v.as_str()).unwrap_or(""),
                b.get("substantive_revision")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .unwrap_or("(same)"),
            ),
            "h2" | "h3" | "h4" => {
                let sec = b.get("section").and_then(|v| v.as_str()).unwrap_or("");
                let mut text = text.to_string();
                if !sec.is_empty()
                    && let Some(rest) = text.strip_prefix(sec)
                    && let Some(rest) = rest.strip_prefix('.')
                {
                    text = rest.trim().to_string();
                }
                let mut line = if sec.is_empty() {
                    format!("[{}] {text}", ty.to_uppercase())
                } else {
                    format!("[{}] {sec} {text}", ty.to_uppercase())
                };
                if let Some(anchor) = b.get("anchor").and_then(|v| v.as_str())
                    && !anchor.is_empty()
                {
                    line.push_str(&format!(" <#{anchor}>"));
                }
                line
            }
            "img" => format!(
                "[FIGURE] {} | src={} | alt={}",
                b.get("figlabel").and_then(|v| v.as_str()).unwrap_or("(unlabelled)"),
                b.get("src").and_then(|v| v.as_str()).unwrap_or(""),
                b.get("alt").and_then(|v| v.as_str()).unwrap_or(""),
            ),
            "li" | "dt" | "dd" => format!("[{}] {text}", ty.to_uppercase()),
            other => format!("[{}] {text}", other.to_uppercase()),
        };
        lines.push(line);
    }
    format!("{}\n", lines.join("\n\n"))
}

fn abs(root: &Path, rel: &str) -> PathBuf {
    fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()).join(rel)
}

/// 输出路径必须落在仓库根内；不存在的结果文件按最近的已存在祖先 canonicalize 后判定。
fn confine_output(root_canon: &Path, path: &Path) -> Result<PathBuf, String> {
    if path.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
        return Err(format!("输出路径越界（不得含 ..）：{}", path.display()));
    }
    let mut probe = path.to_path_buf();
    let mut suffix: Vec<std::ffi::OsString> = Vec::new();
    loop {
        if probe.exists() {
            let canon = probe
                .canonicalize()
                .map_err(|e| format!("输出路径不可解析：{}（{e}）", path.display()))?;
            if !canon.starts_with(root_canon) {
                return Err(format!("输出路径越界（须在仓库根内）：{}", path.display()));
            }
            let mut out = canon;
            for part in suffix.iter().rev() {
                out.push(part);
            }
            return Ok(out);
        }
        match (probe.file_name(), probe.parent()) {
            (Some(name), Some(parent)) => {
                suffix.push(name.to_os_string());
                probe = parent.to_path_buf();
            }
            _ => return Err(format!("输出路径不可解析：{}", path.display())),
        }
    }
}

pub fn extract(root: &Path, slugs: &[String], to: Option<&str>) -> Envelope {
    if let Some(bad) = slugs.iter().find(|s| !crate::slug::is_valid(s)) {
        return Envelope::new("convert.extract", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_SLUG",
            format!("非法 slug: {bad:?}（仅 ASCII 字母数字、-、_，非空且不以 - 开头）"),
        )]);
    }
    let root_canon = match fs::canonicalize(root) {
        Ok(p) => p,
        Err(e) => {
            return Envelope::new("convert.extract", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_EXTRACT",
                format!("仓库根不可解析：{}（{e}）", root.display()),
            )]);
        }
    };
    let out_to: Option<PathBuf> = match to {
        Some(p) => {
            let raw = Path::new(p);
            let candidate = if raw.is_absolute() {
                raw.to_path_buf()
            } else {
                root.join(raw)
            };
            match confine_output(&root_canon, &candidate) {
                Ok(v) => Some(v),
                Err(err) => {
                    return Envelope::new("convert.extract", EXIT_DATA_ERROR)
                        .with_errors(vec![Diagnostic::error("E_EXTRACT", err)]);
                }
            }
        }
        None => None,
    };
    let mut results = Vec::new();
    let mut failed = false;
    for slug in slugs {
        let src = root.join("html").join(slug).join("index.html");
        if let Ok(canon) = src.canonicalize()
            && !canon.starts_with(&root_canon)
        {
            failed = true;
            results.push(json!({
                "slug": slug,
                "error": format!("source 越界（须在仓库根内）: {}", src.display()),
            }));
            continue;
        }
        let html = match fs::read_to_string(&src) {
            Ok(h) => h,
            Err(_) => {
                failed = true;
                results.push(json!({
                    "slug": slug,
                    "error": format!(
                        "source not found: {}（先运行 sep fetch entry）",
                        abs(root, &format!("html/{slug}/index.html")).display()
                    ),
                }));
                continue;
            }
        };
        let sha_in = match sha256_file(&src) {
            Ok(h) => h,
            Err(err) => {
                failed = true;
                results.push(json!({"slug": slug, "error": err}));
                continue;
            }
        };
        let entry = parser::parse_entry(&html);
        let text = render_blocks(&entry);
        let out = match &out_to {
            Some(p) => p.clone(),
            None => root.join("html").join(format!("{slug}.txt")),
        };
        if let Err(err) = crate::atomic_file::write_atomic_str(&out, &text) {
            failed = true;
            results.push(json!({"slug": slug, "error": format!("写输出失败: {err}")}));
            continue;
        }
        let sha_out = match sha256_file(&out) {
            Ok(h) => h,
            Err(err) => {
                failed = true;
                results.push(json!({"slug": slug, "error": err}));
                continue;
            }
        };
        let blocks = entry.get("blocks").and_then(|b| b.as_array()).map_or(0, |a| a.len());
        results.push(json!({
            "slug": slug,
            "source": format!("html/{slug}/index.html"),
            "sha256_in": sha_in,
            "sha256_out": sha_out,
            "blocks": blocks,
            "out": out.display().to_string(),
            "at": now_iso(),
        }));
    }
    let exit = if failed { EXIT_VIOLATION } else { EXIT_OK };
    let mut env = Envelope::new("convert.extract", exit).with_data(json!({"results": results}));
    if failed {
        env = env.with_errors(vec![Diagnostic::error("E_EXTRACT", "部分词条提取失败")]);
    }
    env
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_render_with_section_and_anchor() {
        let entry = json!({"blocks": [
            {"type": "pubinfo", "first_published": "Jan 1, 2020", "substantive_revision": null},
            {"type": "h2", "text": "1. Introduction", "section": "1", "anchor": "intro"},
            {"type": "img", "src": "figure1.jpg", "alt": "图"},
            {"type": "li", "text": "条目"},
        ]});
        let text = render_blocks(&entry);
        assert_eq!(
            text,
            "[PUBINFO] First published Jan 1, 2020; substantive revision (same)\n\n\
[H2] 1 Introduction <#intro>\n\n\
[FIGURE] (unlabelled) | src=figure1.jpg | alt=图\n\n\
[LI] 条目\n"
        );
    }

    // 073-A3.1 第 19 批：对齐 `test_common.py` 的 TestExtract（`extract_text.render_blocks`）。

    fn fixture(name: &str) -> String {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("sep-core 应有仓库父目录")
            .to_path_buf();
        std::fs::read_to_string(root.join("tools/tests/fixtures").join(name)).expect("读 fixture")
    }

    #[test]
    fn render_blocks_is_deterministic() {
        let html = fixture("entry-quine.html");
        let e1 = crate::parser::parse_entry(&html);
        let e2 = crate::parser::parse_entry(&html);
        assert_eq!(render_blocks(&e1), render_blocks(&e2));
    }

    #[test]
    fn render_blocks_decodes_entities_and_keeps_math() {
        let html = fixture("entry-set-theory.html");
        let entry = crate::parser::parse_entry(&html);
        let out = render_blocks(&entry);
        assert!(!out.contains("&mdash;"), "实体未解码");
        assert!(out.contains("\\("), "数学定界符丢失");
    }

    fn extract_root(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-extract-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("html/alpha")).expect("mkdir");
        fs::write(root.join("html/alpha/index.html"), fixture("entry-quine.html")).expect("write");
        root
    }

    #[test]
    fn extract_rejects_invalid_slug_before_path_use() {
        let root = extract_root("badslug");
        for bad in ["../x", "a/b", "a\\b", "-lead", "", "a.b", "/tmp/x"] {
            let env = extract(&root, &[bad.to_string()], None);
            assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "slug {bad:?}");
            assert_eq!(env.errors[0].code, "E_SLUG", "slug {bad:?}");
        }
        assert!(!root.join("html/x.txt").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn extract_confines_output_paths_to_root() {
        let root = extract_root("confine");
        // 默认输出固定在 html/<slug>.txt
        let env = extract(&root, &["alpha".to_string()], None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert!(root.join("html/alpha.txt").is_file());
        // 相对 --to 以仓库根为基座
        let env = extract(&root, &["alpha".to_string()], Some("out-alpha.txt"));
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert!(root.join("out-alpha.txt").is_file());
        // 越界（..、绝对路径指向仓库外）一律拒绝且不落盘
        let outside = std::env::temp_dir().join(format!("sep-extract-outside-{}.txt", std::process::id()));
        let _ = fs::remove_file(&outside);
        let env = extract(&root, &["alpha".to_string()], Some(outside.to_str().expect("utf8")));
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        assert!(env.errors[0].message.contains("越界"), "{:?}", env.errors);
        assert!(!outside.exists());
        let env = extract(&root, &["alpha".to_string()], Some("../escape.txt"));
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        assert!(env.errors[0].message.contains("越界"), "{:?}", env.errors);
        assert!(!root.join("escape.txt").exists());
        let _ = fs::remove_dir_all(&root);
    }
}
