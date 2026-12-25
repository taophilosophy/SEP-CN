//! 外部链接公网护栏（自 `tools/net_guard.py` 迁移；2026-11-28 安全审计）。
//!
//! 只允许 http/https，且 DNS 解析结果全为公网地址；`fetch_public` 手动跟随重定向，
//! 每个 `Location` 目标在发起下一跳请求前重复校验。DNS 重绑定窗口不承诺对抗。

use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde_json::{Value, json};
use std::net::ToSocketAddrs;
use std::path::Path;
use std::time::Duration;

const MAX_REDIRECTS: usize = 10;
const UA: &str = "SEP-CN-audit/1.0";

pub fn validate_public_url(url: &str) -> Result<(), String> {
    let uri: ureq::http::Uri = url.parse().map_err(|_| format!("URL 非法：{url}"))?;
    let scheme = uri.scheme_str().ok_or_else(|| format!("URL 缺少 scheme：{url}"))?;
    if scheme != "http" && scheme != "https" {
        return Err(format!("只允许 http/https：{url}"));
    }
    let host = uri
        .host()
        .ok_or_else(|| format!("URL 缺少主机：{url}"))?
        .trim_start_matches('[')
        .trim_end_matches(']');
    if host.is_empty() {
        return Err(format!("URL 缺少主机：{url}"));
    }
    let port = uri.port_u16().unwrap_or(if scheme == "https" { 443 } else { 80 });
    let addrs = (host, port)
        .to_socket_addrs()
        .map_err(|e| format!("主机无法解析：{host}（{e}）"))?;
    let mut count = 0usize;
    for addr in addrs {
        count += 1;
        let ip = addr.ip();
        let parsed = pyipaddress_rs::ip_address(&ip.to_string()).map_err(|e| format!("无法识别的地址：{ip}（{e}）"))?;
        let global = match parsed {
            pyipaddress_rs::IpAddr::V4(v4) => v4.is_global(),
            pyipaddress_rs::IpAddr::V6(v6) => v6.is_global(),
        };
        if !global {
            return Err(format!("非公网地址：{ip}（{host}）"));
        }
    }
    if count == 0 {
        return Err(format!("主机无地址：{host}"));
    }
    Ok(())
}

/// 重定向目标先解析为绝对地址，再过公网护栏；不发起请求。
fn next_hop(current: &str, location: &str) -> Result<String, FetchError> {
    let next = crate::http::resolve_redirect(current, location);
    validate_public_url(&next).map_err(FetchError::Blocked)?;
    Ok(next)
}

#[derive(Debug)]
pub enum FetchError {
    /// 公网护栏拒绝（初始 URL 或重定向目标）
    Blocked(String),
    /// 传输层失败（解析、连接、超时、重定向超限）
    Network(String),
}

#[derive(Debug)]
pub struct PublicFetch {
    pub status: u16,
    pub hops: usize,
}

/// 按公网护栏发起请求并逐跳复核重定向。`method` 取 HEAD 或 GET。
pub fn fetch_public(url: &str, method: &str, timeout_secs: u64) -> Result<PublicFetch, FetchError> {
    validate_public_url(url).map_err(FetchError::Blocked)?;
    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(timeout_secs)))
        .build()
        .new_agent();
    let mut current = url.to_string();
    for hop in 0..=MAX_REDIRECTS {
        let req = if method.eq_ignore_ascii_case("HEAD") {
            agent.head(&current)
        } else {
            agent.get(&current)
        };
        let resp = req
            .header("User-Agent", UA)
            .call()
            .map_err(|e| FetchError::Network(format!("{current}：{e}")))?;
        let status = resp.status().as_u16();
        if (300..400).contains(&status)
            && let Some(loc) = resp.headers().get("location").and_then(|v| v.to_str().ok())
        {
            if hop == MAX_REDIRECTS {
                return Err(FetchError::Network(format!("重定向超过 {MAX_REDIRECTS} 跳：{url}")));
            }
            current = next_hop(&current, loc)?;
            continue;
        }
        drop(resp);
        return Ok(PublicFetch { status, hops: hop });
    }
    Err(FetchError::Network(format!("重定向超过 {MAX_REDIRECTS} 跳：{url}")))
}

pub fn run(_root: &Path, urls: &[String], fetch: bool) -> Envelope {
    if urls.is_empty() {
        return Envelope::new("check.net-guard", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "用法：sep check net-guard <url>...")]);
    }
    let mut results: Vec<Value> = Vec::new();
    let mut failed = 0usize;
    for url in urls {
        if fetch {
            let probed = match fetch_public(url, "HEAD", 30) {
                Ok(r) if r.status == 405 => fetch_public(url, "GET", 30),
                other => other,
            };
            match probed {
                Ok(r) => results.push(json!({
                    "url": url, "ok": true, "status": r.status, "hops": r.hops, "blocked": false, "error": null
                })),
                Err(FetchError::Blocked(err)) => {
                    failed += 1;
                    results.push(json!({"url": url, "ok": false, "status": null, "blocked": true, "error": err}));
                }
                Err(FetchError::Network(err)) => {
                    failed += 1;
                    results.push(json!({"url": url, "ok": false, "status": null, "blocked": false, "error": err}));
                }
            }
        } else {
            match validate_public_url(url) {
                Ok(()) => {
                    results.push(json!({"url": url, "ok": true, "status": null, "blocked": false, "error": null}))
                }
                Err(err) => {
                    failed += 1;
                    results.push(json!({"url": url, "ok": false, "status": null, "blocked": true, "error": err}));
                }
            }
        }
    }
    let code = if failed == 0 { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("check.net-guard", code).with_data(json!({
        "checked": urls.len(),
        "fetch": fetch,
        "ok": failed == 0,
        "results": results,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_and_metadata_are_rejected() {
        for url in [
            "http://127.0.0.1/",
            "http://10.0.0.1/",
            "http://172.16.0.1/",
            "http://192.168.1.1/",
            "http://169.254.169.254/latest/meta-data",
            "http://[::1]/",
            "http://0.0.0.0/",
        ] {
            assert!(validate_public_url(url).is_err(), "{url} 应被拒绝");
        }
    }

    #[test]
    fn non_http_scheme_rejected() {
        assert!(validate_public_url("ftp://example.com/").is_err());
        assert!(validate_public_url("file:///etc/passwd").is_err());
    }

    #[test]
    fn public_literal_passes() {
        assert!(validate_public_url("http://93.184.216.34/").is_ok());
        assert!(validate_public_url("https://93.184.216.34/").is_ok());
    }

    #[test]
    fn redirect_target_is_validated_before_following() {
        for loc in [
            "http://169.254.169.254/latest/meta-data",
            "http://127.0.0.1/admin",
            "http://192.168.0.1/",
            "file:///etc/passwd",
        ] {
            assert!(next_hop("https://example.com/", loc).is_err(), "{loc} 应被拒绝");
        }
        assert_eq!(
            next_hop("https://example.com/a/b", "/c").unwrap(),
            "https://example.com/c"
        );
    }

    #[test]
    fn fetch_blocks_private_before_request() {
        assert!(matches!(
            fetch_public("http://127.0.0.1/", "HEAD", 5),
            Err(FetchError::Blocked(_))
        ));
        assert!(matches!(
            fetch_public("http://169.254.169.254/latest/meta-data", "GET", 5),
            Err(FetchError::Blocked(_))
        ));
    }

    #[test]
    fn audit_nonstandard_ipv4_and_mapped_forms_blocked() {
        // 仅放 IP 字面量（to_socket_addrs 纯本地解析、不触发 DNS 外查）。
        // 十进制/十六进制/短写形式在 Windows 会落入 DNS 解析路径，本仓要求测试零外网交互，故只在报告登记核查结论。
        for url in [
            "http://127.0.1/",
            "http://0/",
            "http://0.0.0.0/",
            "http://[::]/",
            "http://[::ffff:127.0.0.1]/",
            "http://[::ffff:10.0.0.1]/",
            "http://[::ffff:192.168.1.1]/",
            "http://[::ffff:169.254.169.254]/",
            "http://100.64.0.1/",
            "http://100.127.255.254/",
            "http://198.18.0.1/",
            "http://192.0.0.1/",
        ] {
            assert!(validate_public_url(url).is_err(), "应拒绝非公网/回环变体：{url}");
        }
    }

    #[test]
    fn audit_scheme_userinfo_and_redirect_edges() {
        assert!(validate_public_url("HTTP://127.0.0.1/").is_err());
        assert!(validate_public_url("http://evil.example@127.0.0.1/").is_err());
        // RFC 3986 userinfo 不属于连接主机：`127.0.0.1@93.184.216.34` 实际连接公网 93.184.216.34
        assert!(validate_public_url("http://127.0.0.1@93.184.216.34/").is_ok());
        assert!(validate_public_url("gopher://127.0.0.1/").is_err());
        assert!(validate_public_url("http:///path-only").is_err());
        assert!(validate_public_url("http://[fe80::1%25lo0]/").is_err());
        // 公网映射地址在两类方案下均放行；IPv6 全球单播字面量可离线解析
        assert!(validate_public_url("http://93.184.216.34:80/a?b=c#d").is_ok());
        assert!(validate_public_url("https://[2001:4860:4860::8888]/").is_ok());
        // next_hop 解析 RFC 3986 相对与协议相对引用，并拒绝越界 scheme
        assert_eq!(
            next_hop("http://93.184.216.34/a/b?x=1", "?y=2").unwrap(),
            "http://93.184.216.34/a/b?y=2"
        );
        assert_eq!(
            next_hop("http://93.184.216.34/a/b", "//93.184.216.34/c").unwrap(),
            "http://93.184.216.34/c"
        );
        assert!(matches!(
            next_hop("https://93.184.216.34/", "gopher://93.184.216.34/"),
            Err(FetchError::Blocked(_))
        ));
    }

    #[test]
    fn audit_run_envelope_and_fetch_dispatch_offline() {
        let root = std::env::temp_dir();
        let empty = run(&root, &[], false);
        assert_eq!(empty.exit_code, EXIT_INPUT_MISSING);
        assert!(empty.errors.iter().any(|d| d.code == "E_INPUT"));

        let urls = vec![
            "http://127.0.0.1/".to_string(),
            "file:///etc/passwd".to_string(),
            "https://93.184.216.34/".to_string(),
        ];
        let env = run(&root, &urls, false);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["checked"], 3);
        assert_eq!(env.data["fetch"], false);
        assert_eq!(env.data["ok"], false);
        let results = env.data["results"].as_array().unwrap();
        assert_eq!(results.len(), 3);
        assert_eq!(results[0]["blocked"], true);
        assert_eq!(results[2]["ok"], true);
        assert_eq!(results[2]["status"], Value::Null);

        // fetch=true 对私网地址在发起 socket 连接前即被护栏拦截
        let fetch_env = run(&root, &["http://127.0.0.1:9/".to_string()], true);
        assert_eq!(fetch_env.exit_code, EXIT_VIOLATION);
        assert_eq!(fetch_env.data["results"][0]["blocked"], true);
        assert_eq!(fetch_env.data["results"][0]["ok"], false);
    }
}
