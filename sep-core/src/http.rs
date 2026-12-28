//! 抓取传输层（064 R5；`tools/fetch.py` 移植）：URL 白名单、重定向复核、
//! 退避重试、逐请求留痕、显式失败。禁静默跳过（宪法 V）。

use crate::checks::en_source::utc_now_iso;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;

pub const BASE: &str = "https://plato.stanford.edu";
pub const UA: &str =
    "SEP-CN-translation-pipeline/0.1 (GitBook community project; contact via github.com/taophilosophy/SEP-CN)";
pub const BACKOFF_S: u64 = 1;
/// 响应体上限（显式设置；ureq `BodyWithConfig` 不设则无上限）。
/// 上游 SEP 单页 HTML 远小于此值；超限显式失败并写 http-log，避免内存耗尽。
pub const MAX_BODY_BYTES: u64 = 64 * 1024 * 1024;

const ALLOWED_HOSTS: [&str; 2] = ["plato.stanford.edu", "www.plato.stanford.edu"];

static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(60)))
        .build();
    config.new_agent()
});

#[derive(Debug)]
pub struct FetchError {
    pub url: String,
    pub status: Option<u16>,
    pub detail: String,
}

impl std::fmt::Display for FetchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "fetch failed: {} (status={:?}): {}",
            self.url, self.status, self.detail
        )
    }
}

fn validate_url(url: &str) -> Result<(), FetchError> {
    let Some((scheme, rest)) = url.split_once("://") else {
        return Err(FetchError {
            url: url.to_string(),
            status: None,
            detail: "URL 不在抓取白名单（仅 https + plato.stanford.edu）".to_string(),
        });
    };
    if scheme != "https" {
        return Err(FetchError {
            url: url.to_string(),
            status: None,
            detail: "URL 不在抓取白名单（仅 https + plato.stanford.edu）".to_string(),
        });
    }
    let authority = rest.split('/').next().unwrap_or("");
    if authority.contains('@') {
        return Err(FetchError {
            url: url.to_string(),
            status: None,
            detail: "URL 端口或用户信息不在抓取白名单".to_string(),
        });
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (authority, None),
    };
    let host = host.to_lowercase();
    if !ALLOWED_HOSTS.contains(&host.as_str()) {
        return Err(FetchError {
            url: url.to_string(),
            status: None,
            detail: "URL 不在抓取白名单（仅 https + plato.stanford.edu）".to_string(),
        });
    }
    if let Some(p) = port
        && p != "443"
    {
        return Err(FetchError {
            url: url.to_string(),
            status: None,
            detail: "URL 端口或用户信息不在抓取白名单".to_string(),
        });
    }
    Ok(())
}

/// RFC 3986 路径点段归一（仅用于相对重定向解析，保留尾斜杠）。
fn normalize_path(path: &str) -> String {
    let trailing = path.ends_with('/') || path.ends_with("/.") || path.ends_with("/..");
    let mut out: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            s => out.push(s),
        }
    }
    let mut res = String::from("/");
    res.push_str(&out.join("/"));
    if trailing && !res.ends_with('/') {
        res.push('/');
    }
    res
}

pub(crate) fn resolve_redirect(base: &str, loc: &str) -> String {
    // 带 scheme 的绝对 URI 原样返回：http/https 由调用方白名单校验，其它 scheme
    // （file:/ftp: 等）也原样交给 validate_url／validate_public_url 显式拒绝。
    if loc.contains("://") {
        return loc.to_string();
    }
    let (scheme, rest) = base.split_once("://").unwrap_or(("https", base));
    if let Some(proto_rel) = loc.strip_prefix("//") {
        return format!("{scheme}://{proto_rel}");
    }
    let (authority, path_and_query) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    if loc.is_empty() {
        return format!("{scheme}://{authority}{path_and_query}");
    }
    let base_path = path_and_query.split('?').next().unwrap_or(path_and_query);
    if loc.starts_with('?') {
        return format!("{scheme}://{authority}{base_path}{loc}");
    }
    let (loc_path, loc_tail) = match loc.find(['?', '#']) {
        Some(i) => (&loc[..i], &loc[i..]),
        None => (loc, ""),
    };
    let merged = if loc_path.starts_with('/') {
        loc_path.to_string()
    } else {
        let dir_end = base_path.rfind('/').map_or(0, |i| i + 1);
        format!("{}{}", &base_path[..dir_end], loc_path)
    };
    format!("{scheme}://{authority}{}{loc_tail}", normalize_path(&merged))
}

fn log_record(root: &Path, record: &serde_json::Value) -> Result<(), String> {
    let dir = root.join("script");
    fs::create_dir_all(&dir).map_err(|e| format!("建目录 {} 失败: {e}", dir.display()))?;
    let path = dir.join("http-log.jsonl");
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("打开 {} 失败: {e}", path.display()))?;
    writeln!(f, "{record}").map_err(|e| format!("写 {} 失败: {e}", path.display()))?;
    f.flush().map_err(|e| format!("刷新 {} 失败: {e}", path.display()))?;
    Ok(())
}

fn log_checked(root: &Path, record: &serde_json::Value, url: &str, status: Option<u16>) -> Result<(), FetchError> {
    log_record(root, record).map_err(|e| FetchError {
        url: url.to_string(),
        status,
        detail: format!("抓取留痕写入失败（http-log.jsonl）: {e}"),
    })
}

fn combine_log_error(mut err: FetchError, logged: Result<(), FetchError>) -> FetchError {
    if let Err(log_err) = logged {
        err.detail = format!("{}；{}", err.detail, log_err.detail);
    }
    err
}

fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    crate::hex_lower(h.finalize())
}

/// GET 一个 URL；dest 给出时落盘原始字节。返回 (status, data)。
pub fn get(root: &Path, url: &str, dest: Option<&Path>, retries: usize) -> Result<(u16, Vec<u8>), FetchError> {
    if let Err(e) = validate_url(url) {
        let logged = log_checked(
            root,
            &json!({"at": utc_now_iso(), "url": url, "status": null, "bytes": 0, "attempt": 0, "error": format!("url_rejected: {e}")}),
            url,
            None,
        );
        return Err(combine_log_error(e, logged));
    }
    let mut last_err: Option<FetchError> = None;
    for attempt in 0..=retries {
        // 手动跟随重定向（每一跳都过白名单）
        let mut current = url.to_string();
        let mut redirects = 0usize;
        let (status, data, final_url) = loop {
            let resp = AGENT.get(&current).header("User-Agent", UA).call();
            match resp {
                Ok(mut r) => {
                    let status = r.status().as_u16();
                    if (300..400).contains(&status)
                        && let Some(loc) = r
                            .headers()
                            .get("location")
                            .and_then(|v| v.to_str().ok())
                            .map(|s| s.to_string())
                    {
                        if redirects >= 10 {
                            return Err(FetchError {
                                url: url.to_string(),
                                status: Some(status),
                                detail: "重定向过多".to_string(),
                            });
                        }
                        let next = resolve_redirect(&current, &loc);
                        if let Err(e) = validate_url(&next) {
                            let logged = log_checked(
                                root,
                                &json!({"at": utc_now_iso(), "url": next, "status": null, "bytes": 0, "attempt": attempt, "error": format!("url_rejected: {e}")}),
                                &next,
                                None,
                            );
                            return Err(combine_log_error(e, logged));
                        }
                        redirects += 1;
                        current = next;
                        continue;
                    }
                    let body = match r.body_mut().with_config().limit(MAX_BODY_BYTES).read_to_vec() {
                        Ok(b) => b,
                        Err(err) => {
                            let logged = log_checked(
                                root,
                                &json!({"at": utc_now_iso(), "url": current, "status": status, "bytes": 0, "attempt": attempt, "error": format!("body_read_failed: {err}")}),
                                &current,
                                Some(status),
                            );
                            let fetch_err = FetchError {
                                url: url.to_string(),
                                status: Some(status),
                                detail: format!("读取响应体失败（或超过 {MAX_BODY_BYTES} 字节上限）: {err}"),
                            };
                            return Err(combine_log_error(fetch_err, logged));
                        }
                    };
                    break (status, body, current.clone());
                }
                Err(err) => {
                    last_err = Some(FetchError {
                        url: current.clone(),
                        status: None,
                        detail: err.to_string(),
                    });
                    break (0u16, Vec::new(), current.clone());
                }
            }
        };
        if status == 0 {
            let logged = log_checked(
                root,
                &json!({"at": utc_now_iso(), "url": final_url, "status": null, "attempt": attempt, "error": last_err.as_ref().map(|e| e.detail.clone()).unwrap_or_default()}),
                &final_url,
                None,
            );
            if let Err(log_err) = logged {
                let err = last_err.take().unwrap_or(FetchError {
                    url: url.to_string(),
                    status: None,
                    detail: "network error".to_string(),
                });
                return Err(combine_log_error(err, Err(log_err)));
            }
            if attempt < retries {
                std::thread::sleep(Duration::from_secs(BACKOFF_S * (1 << attempt)));
                continue;
            }
            return Err(last_err.unwrap_or(FetchError {
                url: url.to_string(),
                status: None,
                detail: "network error".to_string(),
            }));
        }
        log_checked(
            root,
            &json!({"at": utc_now_iso(), "url": url, "status": status, "bytes": data.len(), "sha256": sha256_hex(&data), "attempt": attempt}),
            url,
            Some(status),
        )?;
        if (429 == status || (500..=504).contains(&status)) && attempt < retries {
            std::thread::sleep(Duration::from_secs(BACKOFF_S * (1 << attempt)));
            continue;
        }
        if (400..500).contains(&status) {
            // 4xx（含 404 缺省件）不重试，直接返回让调用方登记
            return Ok((status, b"".to_vec()));
        }
        if (500..=599).contains(&status) {
            return Err(FetchError {
                url: url.to_string(),
                status: Some(status),
                detail: format!("HTTP {status}"),
            });
        }
        if let Some(dest) = dest {
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent).map_err(|err| FetchError {
                    url: url.to_string(),
                    status: Some(status),
                    detail: format!("建目录 {} 失败: {err}", parent.display()),
                })?;
            }
            if let Err(err) = fs::write(dest, &data) {
                return Err(FetchError {
                    url: url.to_string(),
                    status: Some(status),
                    detail: err.to_string(),
                });
            }
        }
        return Ok((status, data));
    }
    Err(last_err.unwrap_or(FetchError {
        url: url.to_string(),
        status: None,
        detail: "retry exhausted".to_string(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_sep_hosts() {
        for url in [
            "https://plato.stanford.edu/entries/abduction/",
            "https://www.plato.stanford.edu/contents.html",
            "https://plato.stanford.edu:443/contents.html",
        ] {
            assert!(validate_url(url).is_ok(), "{url}");
        }
    }

    #[test]
    fn rejects_other_schemes_and_hosts() {
        for url in [
            "file:///etc/passwd",
            "http://plato.stanford.edu/entries/abduction/",
            "http://www.plato.stanford.edu/contents.html",
            "http://127.0.0.1/x",
            "https://evil.example/x",
            "ftp://plato.stanford.edu/x",
        ] {
            assert!(validate_url(url).is_err(), "{url}");
        }
    }

    #[test]
    fn rejects_nonstandard_port_and_userinfo() {
        for url in [
            "https://plato.stanford.edu:8443/x",
            "https://plato.stanford.edu:80/x",
            "https://user:pass@plato.stanford.edu/x",
        ] {
            assert!(validate_url(url).is_err(), "{url}");
        }
    }

    #[test]
    fn resolves_redirects_rfc3986() {
        let base = "https://plato.stanford.edu/entries/abduction/notes.html?x=1";
        assert_eq!(
            resolve_redirect(base, "https://plato.stanford.edu/entries/b/"),
            "https://plato.stanford.edu/entries/b/"
        );
        assert_eq!(resolve_redirect(base, "file:///etc/passwd"), "file:///etc/passwd");
        assert_eq!(
            resolve_redirect(base, "//plato.stanford.edu/entries/c/"),
            "https://plato.stanford.edu/entries/c/"
        );
        assert_eq!(
            resolve_redirect(base, "/contents.html"),
            "https://plato.stanford.edu/contents.html"
        );
        assert_eq!(
            resolve_redirect(base, "?y=2"),
            "https://plato.stanford.edu/entries/abduction/notes.html?y=2"
        );
        assert_eq!(
            resolve_redirect(base, "../b/index.html#frag"),
            "https://plato.stanford.edu/entries/b/index.html#frag"
        );
        assert_eq!(
            resolve_redirect(base, "./same.html"),
            "https://plato.stanford.edu/entries/abduction/same.html"
        );
        assert_eq!(
            resolve_redirect(base, ""),
            "https://plato.stanford.edu/entries/abduction/notes.html?x=1"
        );
        assert_eq!(normalize_path("/a/b/../c/./d/"), "/a/c/d/");
        assert_eq!(normalize_path("/../../x"), "/x");
    }

    fn unique_root(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-http-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("mkdir");
        root
    }

    #[test]
    fn log_record_reports_write_failures() {
        let root = unique_root("logfail");
        // script 是普通文件而非目录，日志目录不可建。
        fs::write(root.join("script"), "not a dir").expect("write");
        let err = log_record(&root, &json!({"url": "https://plato.stanford.edu/x"})).expect_err("日志写失败须报错");
        assert!(err.contains("建目录"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn get_surfaces_log_failure_on_rejected_url() {
        let root = unique_root("getlog");
        fs::write(root.join("script"), "not a dir").expect("write");
        let err = get(&root, "https://evil.example/x", None, 0).expect_err("拒绝且日志失败须返回错误");
        assert!(err.detail.contains("抓取留痕写入失败"), "{}", err.detail);
        assert!(
            err.detail.contains("URL 不在抓取白名单"),
            "保留原拒绝原因：{}",
            err.detail
        );
        let _ = fs::remove_dir_all(&root);
    }
}
