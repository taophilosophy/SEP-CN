#![allow(clippy::collapsible_if)]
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
            detail: "URL 不在抓取白名单（仅 http/https + plato.stanford.edu）".to_string(),
        });
    };
    if scheme != "http" && scheme != "https" {
        return Err(FetchError {
            url: url.to_string(),
            status: None,
            detail: "URL 不在抓取白名单（仅 http/https + plato.stanford.edu）".to_string(),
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
            detail: "URL 不在抓取白名单（仅 http/https + plato.stanford.edu）".to_string(),
        });
    }
    let expected = if scheme == "https" { "443" } else { "80" };
    if let Some(p) = port {
        if p != expected {
            return Err(FetchError {
                url: url.to_string(),
                status: None,
                detail: "URL 端口或用户信息不在抓取白名单".to_string(),
            });
        }
    }
    Ok(())
}

pub(crate) fn resolve_redirect(base: &str, loc: &str) -> String {
    if loc.starts_with("http://") || loc.starts_with("https://") {
        return loc.to_string();
    }
    let (scheme, rest) = base.split_once("://").unwrap_or(("https", base));
    let authority = rest.split('/').next().unwrap_or("");
    if let Some(proto_rel) = loc.strip_prefix("//") {
        return format!("{scheme}://{proto_rel}");
    }
    if loc.starts_with('/') {
        return format!("{scheme}://{authority}{loc}");
    }
    let path = rest.split('?').next().unwrap_or(rest);
    let base_dir = &path[..path.rfind('/').map(|i| i + 1).unwrap_or(0)];
    format!("{scheme}://{authority}{base_dir}{loc}")
}

fn log_record(root: &Path, record: &serde_json::Value) {
    let dir = root.join("script");
    let _ = fs::create_dir_all(&dir);
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("http-log.jsonl"))
    {
        let _ = writeln!(f, "{record}");
    }
}

fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    format!("{:x}", h.finalize())
}

/// GET 一个 URL；dest 给出时落盘原始字节。返回 (status, data)。
pub fn get(root: &Path, url: &str, dest: Option<&Path>, retries: usize) -> Result<(u16, Vec<u8>), FetchError> {
    if let Err(e) = validate_url(url) {
        log_record(
            root,
            &json!({"at": utc_now_iso(), "url": url, "status": null, "bytes": 0, "attempt": 0, "error": format!("url_rejected: {e}")}),
        );
        return Err(e);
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
                    if (300..400).contains(&status) {
                        if let Some(loc) = r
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
                                log_record(
                                    root,
                                    &json!({"at": utc_now_iso(), "url": next, "status": null, "bytes": 0, "attempt": attempt, "error": format!("url_rejected: {e}")}),
                                );
                                return Err(e);
                            }
                            redirects += 1;
                            current = next;
                            continue;
                        }
                    }
                    let body = r.body_mut().read_to_vec().unwrap_or_default();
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
            log_record(
                root,
                &json!({"at": utc_now_iso(), "url": final_url, "status": null, "attempt": attempt, "error": last_err.as_ref().map(|e| e.detail.clone()).unwrap_or_default()}),
            );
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
        log_record(
            root,
            &json!({"at": utc_now_iso(), "url": url, "status": status, "bytes": data.len(), "sha256": sha256_hex(&data), "attempt": attempt}),
        );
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
                let _ = fs::create_dir_all(parent);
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
            "http://www.plato.stanford.edu/contents.html",
            "https://plato.stanford.edu:443/contents.html",
            "http://plato.stanford.edu:80/contents.html",
        ] {
            assert!(validate_url(url).is_ok(), "{url}");
        }
    }

    #[test]
    fn rejects_other_schemes_and_hosts() {
        for url in [
            "file:///etc/passwd",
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
            "http://plato.stanford.edu:443/x",
            "https://user:pass@plato.stanford.edu/x",
        ] {
            assert!(validate_url(url).is_err(), "{url}");
        }
    }
}
