//! 1.2 转换器链：原始 HTML → 带节号块序列文本（自 `tools/extract_text.py` 迁移）。
//!
//! 判据：块渲染文本与 Python 版逐字节一致；输出 JSON 字段同构。

use crate::parser;
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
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

pub fn extract(root: &Path, slugs: &[String], to: Option<&str>) -> Envelope {
    let mut results = Vec::new();
    let mut failed = false;
    for slug in slugs {
        let src = root.join("html").join(slug).join("index.html");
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
        let out = match to {
            Some(p) => PathBuf::from(p),
            None => root.join("html").join(format!("{slug}.txt")),
        };
        if let Err(err) = fs::write(&out, &text) {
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
}
