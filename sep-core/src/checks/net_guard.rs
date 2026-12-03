//! 外部链接公网护栏（自 `tools/net_guard.py` 迁移；2026-11-28 安全审计）。
//!
//! 只允许 http/https，且 DNS 解析结果全为公网地址；重定向逐跳校验由调用方
//! 在每个 `Location` 上重复调用 `validate_public_url`。DNS 重绑定窗口不承诺对抗。

use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde_json::{Value, json};
use std::net::ToSocketAddrs;
use std::path::Path;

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

pub fn run(_root: &Path, urls: &[String]) -> Envelope {
    if urls.is_empty() {
        return Envelope::new("check.net-guard", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "用法：sep check net-guard <url>...")]);
    }
    let mut results: Vec<Value> = Vec::new();
    let mut failed = 0usize;
    for url in urls {
        match validate_public_url(url) {
            Ok(()) => results.push(json!({"url": url, "ok": true, "error": null})),
            Err(err) => {
                failed += 1;
                results.push(json!({"url": url, "ok": false, "error": err}));
            }
        }
    }
    let code = if failed == 0 { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("check.net-guard", code).with_data(json!({
        "checked": urls.len(),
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
}
