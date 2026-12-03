//! 装配补丁池列式编解码（`specs/053-en-template-audit/bin/patch_codec.py` 移植）。
//!
//! 存储形态 `sep-cn-assembly-patch-col/1`：u 补丁的 mk 字符串走全局字典，
//! tx 走起点增量对，items 交替形态用 `alt`，非严格交替用 base64 `seq` 位图。

use base64::Engine;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::Path;

pub const SCHEMA_V4: &str = "sep-cn-assembly-patch/4";
pub const SCHEMA_COL: &str = "sep-cn-assembly-patch-col/1";
pub const SCHEMA_DICT: &str = "sep-cn-assembly-dict/1";

fn dump(obj: &Value) -> Vec<u8> {
    serde_json::to_vec(obj).unwrap_or_default()
}

fn bitmap(kinds: &[bool]) -> String {
    let mut buf = vec![0u8; kinds.len().div_ceil(8)];
    for (i, &k) in kinds.iter().enumerate() {
        if k {
            buf[i >> 3] |= 1 << (i & 7);
        }
    }
    base64::engine::general_purpose::STANDARD.encode(buf)
}

fn unbitmap(seq: &str, n: usize) -> Result<Vec<bool>, String> {
    let raw = base64::engine::general_purpose::STANDARD
        .decode(seq.as_bytes())
        .map_err(|e| format!("seq 位图解码失败：{e}"))?;
    if raw.len() * 8 < n {
        return Err(format!("seq 位图长度不足：{} 位 < {n}", raw.len() * 8));
    }
    Ok((0..n).map(|i| (raw[i >> 3] >> (i & 7)) & 1 == 1).collect())
}

pub fn dict_entries(pools: &[Value]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for p in pools {
        for x in p.get("patches").and_then(|v| v.as_array()).into_iter().flatten() {
            if x.get("u").is_some() {
                for it in x.get("items").and_then(|v| v.as_array()).into_iter().flatten() {
                    if it.get(0).and_then(|v| v.as_str()) == Some("mk")
                        && let Some(s) = it.get(1).and_then(|v| v.as_str())
                        && !seen.iter().any(|e| e == s)
                    {
                        seen.push(s.to_string());
                    }
                }
            }
        }
    }
    seen.sort();
    seen
}

pub fn dict_sha256(entries: &[String]) -> String {
    let v = Value::Array(entries.iter().map(|s| json!(s)).collect());
    let mut h = Sha256::new();
    h.update(dump(&v));
    format!("{:x}", h.finalize())
}

fn item_kind(it: &Value) -> Option<&str> {
    it.get(0).and_then(|v| v.as_str())
}

pub fn pack_u(x: &Value, index: &HashMap<String, usize>) -> Result<Value, String> {
    let items = x.get("items").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let kinds: Vec<bool> = items.iter().map(|it| item_kind(it) == Some("mk")).collect();
    let strict = kinds.windows(2).all(|w| w[0] != w[1]);
    let mut mk: Vec<Value> = Vec::new();
    let mut tx: Vec<Value> = Vec::new();
    let mut prev = 0i64;
    for it in &items {
        match item_kind(it) {
            Some("mk") => {
                let s = it.get(1).and_then(|v| v.as_str()).unwrap_or("");
                let idx = index.get(s).ok_or_else(|| format!("mk 不在字典中：{s:?}"))?;
                mk.push(json!(idx));
            }
            _ => {
                let start = it.get(1).and_then(|v| v.as_i64()).unwrap_or(0);
                let len = it.get(2).and_then(|v| v.as_i64()).unwrap_or(0);
                tx.push(json!(start - prev));
                tx.push(json!(len));
                prev = start;
            }
        }
    }
    let mut out = serde_json::Map::new();
    out.insert("u".into(), x.get("u").cloned().unwrap_or(Value::Null));
    out.insert("len".into(), x.get("len").cloned().unwrap_or(Value::Null));
    out.insert("sha".into(), x.get("sha").cloned().unwrap_or(Value::Null));
    out.insert("mk".into(), Value::Array(mk));
    out.insert("tx".into(), Value::Array(tx));
    if !items.is_empty() {
        if strict {
            out.insert("alt".into(), json!(if kinds[0] { 0 } else { 1 }));
        } else {
            out.insert("seq".into(), json!(bitmap(&kinds)));
        }
    }
    Ok(Value::Object(out))
}

pub fn unpack_u(x: &Value, entries: &[String]) -> Result<Vec<Value>, String> {
    let mk = x.get("mk").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let tx = x.get("tx").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let total = mk.len() + tx.len() / 2;
    if total == 0 {
        return Ok(Vec::new());
    }
    if let Some(alt) = x.get("alt").and_then(|v| v.as_i64()) {
        return finish_unpack(&mk, &tx, entries, None, alt == 0, total);
    }
    if let Some(seq) = x.get("seq").and_then(|v| v.as_str()) {
        let k = unbitmap(seq, total)?;
        let cur = k[0];
        return finish_unpack(&mk, &tx, entries, Some(&k), cur, total);
    }
    Err(format!("u 补丁缺少 alt/seq：u={:?}", x.get("u")))
}

fn finish_unpack(
    mk: &[Value],
    tx: &[Value],
    entries: &[String],
    kinds: Option<&[bool]>,
    mut cur: bool,
    total: usize,
) -> Result<Vec<Value>, String> {
    let mut items = Vec::with_capacity(total);
    let (mut mi, mut ti) = (0usize, 0usize);
    let mut prev = 0i64;
    for i in 0..total {
        if let Some(k) = kinds {
            cur = k[i];
        }
        if cur {
            let idx = mk.get(mi).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let s = entries.get(idx).ok_or_else(|| format!("字典索引越界：{idx}"))?;
            items.push(json!(["mk", s]));
            mi += 1;
        } else {
            prev += tx.get(ti).and_then(|v| v.as_i64()).unwrap_or(0);
            let len = tx.get(ti + 1).and_then(|v| v.as_i64()).unwrap_or(0);
            items.push(json!(["tx", prev, len]));
            ti += 2;
        }
        cur = !cur;
    }
    Ok(items)
}

pub fn pack_pool(payload: &Value, index: &HashMap<String, usize>, dsha: &str) -> Result<Value, String> {
    let mut out = serde_json::Map::new();
    for k in ["schema", "slug", "generated_by", "note", "stats"] {
        if let Some(v) = payload.get(k) {
            out.insert(k.to_string(), v.clone());
        }
    }
    out.insert("schema".into(), json!(SCHEMA_COL));
    out.insert("dict_sha256".into(), json!(dsha));
    let mut ps = Vec::new();
    for x in payload.get("patches").and_then(|v| v.as_array()).into_iter().flatten() {
        if x.get("u").is_some() {
            ps.push(pack_u(x, index)?);
        } else {
            ps.push(x.clone());
        }
    }
    out.insert("patches".into(), Value::Array(ps));
    Ok(Value::Object(out))
}

pub fn unpack_pool(payload: &Value, entries: &[String]) -> Result<Value, String> {
    let mut out = serde_json::Map::new();
    for k in ["schema", "slug", "generated_by", "note", "stats"] {
        if let Some(v) = payload.get(k) {
            out.insert(k.to_string(), v.clone());
        }
    }
    out.insert("schema".into(), json!(SCHEMA_V4));
    let mut ps = Vec::new();
    for x in payload.get("patches").and_then(|v| v.as_array()).into_iter().flatten() {
        if x.get("mk").is_some() {
            ps.push(json!({
                "u": x.get("u").cloned().unwrap_or(Value::Null),
                "len": x.get("len").cloned().unwrap_or(Value::Null),
                "sha": x.get("sha").cloned().unwrap_or(Value::Null),
                "items": unpack_u(x, entries)?,
            }));
        } else {
            ps.push(x.clone());
        }
    }
    out.insert("patches".into(), Value::Array(ps));
    Ok(Value::Object(out))
}

pub fn load_dict(path: &Path) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("字典不可读：{e}"))?;
    let obj: Value = serde_json::from_str(&text).map_err(|e| format!("字典 JSON 非法：{e}"))?;
    if obj.get("schema").and_then(|v| v.as_str()) != Some(SCHEMA_DICT) {
        return Err(format!("字典 schema 不符：{:?}", obj.get("schema")));
    }
    let entries: Vec<String> = obj
        .get("entries")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default();
    if let Some(want) = obj.get("sha256").and_then(|v| v.as_str())
        && !want.is_empty()
        && dict_sha256(&entries) != want
    {
        return Err("字典自校验失败（sha256 不符）".to_string());
    }
    Ok(entries)
}

pub fn dict_index(entries: &[String]) -> HashMap<String, usize> {
    entries.iter().enumerate().map(|(i, s)| (s.clone(), i)).collect()
}

/// 写池：`compact=true` 紧凑；否则 indent=1 的 v4 形态（与 Python 逐字节同形）。
pub fn dump_pool(payload: &Value, path: &Path, compact: bool) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("建目录失败：{e}"))?;
    }
    let text = if compact {
        serde_json::to_string(payload).map_err(|e| e.to_string())?
    } else {
        let mut buf = Vec::new();
        let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
        let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
        serde::Serialize::serialize(payload, &mut ser).map_err(|e| e.to_string())?;
        String::from_utf8(buf).map_err(|e| e.to_string())?
    };
    std::fs::write(path, format!("{text}\n")).map_err(|e| format!("写池失败：{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u_roundtrip_alt_and_seq() {
        let entries = vec!["<p>".to_string(), "\n".to_string(), "</p>".to_string()];
        let idx = dict_index(&entries);
        for items in [
            json!([["mk", "<p>"], ["tx", 0, 3], ["mk", "</p>"]]),
            json!([["mk", "<p>"], ["mk", "\n"], ["tx", 1, 2], ["tx", 2, 1]]),
            json!([]),
        ] {
            let x = json!({"u": 5, "len": 9, "sha": "abc", "items": items});
            let packed = pack_u(&x, &idx).expect("pack");
            let out = unpack_u(&packed, &entries).expect("unpack");
            assert_eq!(Value::Array(out), x["items"]);
        }
    }

    #[test]
    fn bitmap_roundtrip() {
        let kinds = vec![true, false, false, true, true, false, true, false, true];
        let seq = bitmap(&kinds);
        assert_eq!(unbitmap(&seq, kinds.len()).unwrap(), kinds);
    }
}
