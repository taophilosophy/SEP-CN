//! 全量回源 sha 核对（自 `tools/drift_scan.py` 迁移，ADR-0045 跟进项）。
//!
//! 对 `baseline/entries.json` 全部词条抓 live index.html，与原始网页钉只读比对；
//! 不写 en/、不动台账、不登记分歧。撤稿/归档版词条跳过；retired 照抓，软 404 如实分类。

use crate::http::{BASE, get};
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::LazyLock;

static SOFT404_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<title>\s*(?:Document Not Found|Update Your Link)").unwrap());

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn is_soft404(head: &str) -> bool {
    SOFT404_RE.is_match(head)
}

fn classify(slug: &str, pin: &str, status: u16, data: &[u8]) -> (&'static str, Option<Value>) {
    match status {
        200 => {
            let head = String::from_utf8_lossy(&data[..data.len().min(4096)]).to_string();
            if is_soft404(&head) {
                return ("soft404", Some(json!({"slug": slug, "note": "软 404（SEP 错误页）"})));
            }
            let live = sha256_hex(data);
            if live == pin {
                ("unchanged", None)
            } else {
                (
                    "changed",
                    Some(json!({"slug": slug, "pin_sha256": pin, "live_sha256": live})),
                )
            }
        }
        404 => ("http_404", Some(json!({"slug": slug, "http_status": 404}))),
        _ => ("http_error", Some(json!({"slug": slug, "http_status": status}))),
    }
}

/// 退出码：空范围显式错误；任一抓取 failure 即非零。
fn scan_exit(total: usize, failure: usize) -> i32 {
    if total == 0 {
        EXIT_INPUT_MISSING
    } else if failure > 0 {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    }
}

fn scan_one(root: &Path, slug: &str, pin: &str) -> (String, &'static str, Option<Value>) {
    let url = format!("{BASE}/entries/{slug}/");
    match get(root, &url, None, 2) {
        Ok((status, data)) => {
            let (kind, detail) = classify(slug, pin, status, &data);
            (slug.to_string(), kind, detail)
        }
        Err(e) => (
            slug.to_string(),
            "failure",
            Some(json!({"slug": slug, "error": e.to_string()})),
        ),
    }
}

/// CLI 入口：`sep drift-scan [--limit N] [--only slug...] [--channels 64] [--report]`。
pub fn run(root: &Path, limit: Option<usize>, only: Option<&[String]>, channels: usize, report: bool) -> Envelope {
    let Ok(text) = std::fs::read_to_string(root.join("baseline").join("entries.json")) else {
        return Envelope::new("drift-scan", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_BASELINE", "baseline/entries.json 缺失")]);
    };
    let Ok(base) = serde_json::from_str::<Value>(&text) else {
        return Envelope::new("drift-scan", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_BASELINE", "baseline/entries.json 不可解析")]);
    };
    let want: Option<std::collections::HashSet<&str>> = only.map(|v| v.iter().map(String::as_str).collect());
    let mut items: Vec<(String, String)> = Vec::new();
    for r in base["entries"].as_array().into_iter().flatten() {
        let slug = r["slug"].as_str().unwrap_or("");
        if want.as_ref().is_some_and(|w| !w.contains(slug)) {
            continue;
        }
        let Some(main) = r["files"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|f| f["kind"].as_str() == Some("main"))
        else {
            continue;
        };
        if r["source_url"].as_str().is_some_and(|u| u.contains("/archives/")) {
            continue;
        }
        if let Some(pin) = main["sha256"].as_str() {
            items.push((slug.to_string(), pin.to_string()));
        }
    }
    if let Some(n) = limit {
        items.truncate(n);
    }
    let total = items.len();
    if total == 0 {
        let msg = if only.is_some() {
            "指定 --only 范围内无可扫描词条（缺 main 文件钉或均已归档）".to_string()
        } else {
            "baseline/entries.json 无可扫描词条（缺 main 文件钉或均已归档）".to_string()
        };
        return Envelope::new("drift-scan", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT_MISSING", msg)]);
    }
    eprintln!("[drift_scan] {total} 词条，{channels} 路并发");

    let pool = rayon::ThreadPoolBuilder::new().num_threads(channels.max(1)).build();
    let results: Vec<(String, &'static str, Option<Value>)> = match pool {
        Ok(p) => p.install(|| items.par_iter().map(|(slug, pin)| scan_one(root, slug, pin)).collect()),
        Err(_) => items.iter().map(|(slug, pin)| scan_one(root, slug, pin)).collect(),
    };

    let mut unchanged = 0usize;
    let mut changed_n = 0usize;
    let mut soft_n = 0usize;
    let mut http404_n = 0usize;
    let mut http_err_n = 0usize;
    let mut failure_n = 0usize;
    let mut changed = Vec::new();
    let mut soft404 = Vec::new();
    let mut http_404 = Vec::new();
    let mut http_error = Vec::new();
    let mut failures = Vec::new();
    for (_, kind, detail) in results {
        match kind {
            "unchanged" => unchanged += 1,
            "changed" => {
                changed_n += 1;
                if let Some(d) = detail {
                    changed.push(d);
                }
            }
            "soft404" => {
                soft_n += 1;
                if let Some(d) = detail {
                    soft404.push(d);
                }
            }
            "http_404" => {
                http404_n += 1;
                if let Some(d) = detail {
                    http_404.push(d);
                }
            }
            "http_error" => {
                http_err_n += 1;
                if let Some(d) = detail {
                    http_error.push(d);
                }
            }
            _ => {
                failure_n += 1;
                if let Some(d) = detail {
                    failures.push(d);
                }
            }
        }
    }
    let by_slug = |a: &Value, b: &Value| a["slug"].as_str().unwrap_or("").cmp(b["slug"].as_str().unwrap_or(""));
    changed.sort_by(by_slug);
    soft404.sort_by(by_slug);
    http_404.sort_by(by_slug);
    http_error.sort_by(by_slug);
    failures.sort_by(by_slug);

    let at = crate::summary_sync::utcnow_iso();
    let ts: String = at.chars().filter(|c| !matches!(c, ':' | '-')).collect();
    // 键序与 Python 一致：counts 先展开，同名列表键覆盖值但保留位置。
    let mut out = json!({
        "at": at,
        "scope": "main index.html vs files[].sha256 原始钉",
        "channels": channels,
        "total": total,
        "unchanged": unchanged,
        "changed": changed_n,
        "soft404": soft_n,
        "http_404": http404_n,
        "http_error": http_err_n,
        "failure": failure_n,
        "failures": failures,
    });
    out["changed"] = json!(changed);
    out["soft404"] = json!(soft404);
    out["http_404"] = json!(http_404);
    out["http_error"] = json!(http_error);

    if report {
        let rp = root
            .join("specs")
            .join("001-sep-sync-pipeline")
            .join("results")
            .join(format!("drift-scan-{ts}.json"));
        if let Some(dir) = rp.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let body = serde_json::to_string_pretty(&out).unwrap_or_default();
        if let Err(e) = std::fs::write(&rp, body) {
            return Envelope::new("drift-scan", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_WRITE", e.to_string())]);
        }
        out["report"] = json!(
            rp.strip_prefix(root)
                .unwrap_or(&rp)
                .to_string_lossy()
                .replace('\\', "/")
        );
    }

    let code = scan_exit(total, failure_n);
    Envelope::new("drift-scan", code).with_data(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soft404_detects_error_titles() {
        assert!(is_soft404("<title>Document Not Found</title>"));
        assert!(is_soft404("<TITLE> Update Your Link </TITLE>"));
        assert!(!is_soft404("<title>Action</title>"));
    }

    #[test]
    fn classify_200_404_and_error() {
        let pin = sha256_hex(b"abc");
        let (k, d) = classify("x", &pin, 200, b"abc");
        assert_eq!(k, "unchanged");
        assert!(d.is_none());
        let (k, d) = classify("x", &pin, 200, b"def");
        assert_eq!(k, "changed");
        assert_eq!(d.unwrap()["slug"], "x");
        let (k, _) = classify("x", &pin, 404, b"");
        assert_eq!(k, "http_404");
        let (k, d) = classify("x", &pin, 500, b"");
        assert_eq!(k, "http_error");
        assert_eq!(d.unwrap()["http_status"], 500);
        let (k, _) = classify("x", &pin, 200, b"<title>Document Not Found</title>");
        assert_eq!(k, "soft404");
    }

    #[test]
    fn scan_exit_handles_failure_and_empty_scope() {
        assert_eq!(scan_exit(2, 0), EXIT_OK);
        assert_eq!(scan_exit(2, 1), EXIT_VIOLATION);
        assert_eq!(scan_exit(1, 1), EXIT_VIOLATION);
        assert_eq!(scan_exit(0, 0), EXIT_INPUT_MISSING);
    }

    #[test]
    fn zero_scope_is_explicit_error() {
        let root = std::env::temp_dir().join(format!("sep-drift-scan-{}-zero", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("baseline")).expect("mkdir");
        std::fs::write(
            root.join("baseline/entries.json"),
            json!({"entries": [{"slug": "x", "files": []}]}).to_string(),
        )
        .expect("write");
        let env = run(&root, None, None, 1, false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.data);
        assert!(
            env.errors.iter().any(|e| e.code == "E_INPUT_MISSING"),
            "{:?}",
            env.errors
        );
        let env = run(&root, None, Some(&["not-there".to_string()]), 1, false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.data);
        let _ = std::fs::remove_dir_all(&root);
    }
}
