//! 装配补丁池列式编解码（`specs/053-en-template-audit/bin/patch_codec.py` 移植）。
//!
//! 存储形态 `sep-cn-assembly-patch-col/1`：u 补丁的 mk 字符串走全局字典，
//! tx 走起点增量对，items 交替形态用 `alt`，非严格交替用 base64 `seq` 位图。

use base64::Engine;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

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
    let mut seen: HashSet<String> = HashSet::new();
    for p in pools {
        for x in p.get("patches").and_then(|v| v.as_array()).into_iter().flatten() {
            if x.get("u").is_some() {
                for it in x.get("items").and_then(|v| v.as_array()).into_iter().flatten() {
                    if it.get(0).and_then(|v| v.as_str()) == Some("mk")
                        && let Some(s) = it.get(1).and_then(|v| v.as_str())
                    {
                        seen.insert(s.to_string());
                    }
                }
            }
        }
    }
    let mut out: Vec<String> = seen.into_iter().collect();
    // Rust String 序即 UTF-8 字节序，与 Python `sorted(key=lambda s: s.encode("utf-8"))` 同。
    out.sort();
    out
}

struct ShaWriter(Sha256);

impl std::io::Write for ShaWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.update(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub fn dict_sha256(entries: &[String]) -> String {
    let mut sink = ShaWriter(Sha256::new());
    if serde_json::to_writer(&mut sink, entries).is_ok() {
        return crate::hex_lower(sink.0.finalize());
    }
    let v = Value::Array(entries.iter().map(|s| json!(s)).collect());
    let mut h = Sha256::new();
    h.update(dump(&v));
    crate::hex_lower(h.finalize())
}

struct DictShaCache {
    entries: Vec<String>,
    sha: String,
}

static DICT_SHA_CACHE: Mutex<Option<DictShaCache>> = Mutex::new(None);

/// 加载/重打包会反复核对同一份字典指纹；按内容全等复核后复用缓存，
/// 避免每个池都重算一次全字典 SHA-256（内容不等时立即重算）。
fn dict_sha256_cached(entries: &[String]) -> String {
    if let Ok(mut guard) = DICT_SHA_CACHE.lock() {
        if let Some(cache) = guard.as_ref()
            && cache.entries.as_slice() == entries
        {
            return cache.sha.clone();
        }
        let sha = dict_sha256(entries);
        *guard = Some(DictShaCache {
            entries: entries.to_vec(),
            sha: sha.clone(),
        });
        return sha;
    }
    dict_sha256(entries)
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
    let want = payload
        .get("dict_sha256")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "列式池缺 dict_sha256".to_string())?;
    if want.is_empty() {
        return Err("列式池 dict_sha256 为空".to_string());
    }
    let got = dict_sha256_cached(entries);
    if got != want {
        return Err(format!("池 dict_sha256 与字典不符：池 {want} ≠ 字典 {got}"));
    }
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

fn parse_dict_text(text: &str) -> Result<Vec<String>, String> {
    let obj: Value = serde_json::from_str(text).map_err(|e| format!("字典 JSON 非法：{e}"))?;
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
        && dict_sha256_cached(&entries) != want
    {
        return Err("字典自校验失败（sha256 不符）".to_string());
    }
    Ok(entries)
}

pub fn load_dict(path: &Path) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("字典不可读：{e}"))?;
    parse_dict_text(&text)
}

pub fn dict_index(entries: &[String]) -> HashMap<String, usize> {
    entries.iter().enumerate().map(|(i, s)| (s.clone(), i)).collect()
}

static TMP_SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn sibling_temp(path: &Path, tag: &str) -> Result<PathBuf, String> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("路径缺文件名：{}", path.display()))?;
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    Ok(path.with_file_name(format!(".{name}.{tag}-{}-{seq}", std::process::id())))
}

fn ensure_parent(path: &Path) -> Result<(), String> {
    if let Some(dir) = path.parent()
        && !dir.as_os_str().is_empty()
    {
        std::fs::create_dir_all(dir).map_err(|e| format!("建目录失败：{e}"))?;
    }
    Ok(())
}

fn write_temp_synced(tmp: &Path, text: &str) -> Result<(), String> {
    let mut f = std::fs::File::create(tmp).map_err(|e| format!("建临时文件 {} 失败：{e}", tmp.display()))?;
    f.write_all(text.as_bytes())
        .map_err(|e| format!("写临时文件 {} 失败：{e}", tmp.display()))?;
    f.sync_all().map_err(|e| format!("sync {} 失败：{e}", tmp.display()))?;
    drop(f);
    let back = std::fs::read_to_string(tmp).map_err(|e| format!("回读 {} 失败：{e}", tmp.display()))?;
    if back != text {
        return Err(format!("临时文件 {} 回读内容不一致", tmp.display()));
    }
    Ok(())
}

fn atomic_write_once(path: &Path, text: &str) -> Result<(), String> {
    ensure_parent(path)?;
    let tmp = sibling_temp(path, "tmp")?;
    let res = write_temp_synced(&tmp, text)
        .and_then(|()| std::fs::rename(&tmp, path).map_err(|e| format!("rename {} 失败：{e}", tmp.display())));
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res
}

/// 写文件带退避重试：先写同目录临时文件并 fsync，再原子 rename 覆盖目标
/// （Windows 上新写文件常被索引／杀毒瞬时占用，短暂等待后重试即可）。
fn write_retry(path: &Path, text: &str, what: &str) -> Result<(), String> {
    let mut last = String::new();
    for attempt in 0..6u64 {
        match atomic_write_once(path, text) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last = format!("{what}：{e}");
                if attempt < 5 {
                    std::thread::sleep(std::time::Duration::from_millis(100 * (attempt + 1)));
                }
            }
        }
    }
    Err(last)
}

fn rename_retry(from: &Path, to: &Path, what: &str) -> Result<(), String> {
    let mut last = String::new();
    for attempt in 0..6u64 {
        match std::fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last = format!("{what}：{e}");
                if attempt < 5 {
                    std::thread::sleep(std::time::Duration::from_millis(100 * (attempt + 1)));
                }
            }
        }
    }
    Err(last)
}

fn dump_pool_text(payload: &Value, compact: bool) -> Result<String, String> {
    let text = if compact {
        serde_json::to_string(payload).map_err(|e| e.to_string())?
    } else {
        let mut buf = Vec::new();
        let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
        let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
        serde::Serialize::serialize(payload, &mut ser).map_err(|e| e.to_string())?;
        String::from_utf8(buf).map_err(|e| e.to_string())?
    };
    Ok(format!("{text}\n"))
}

/// 写池：`compact=true` 紧凑；否则 indent=1 的 v4 形态（与 Python 逐字节同形）。
pub fn dump_pool(payload: &Value, path: &Path, compact: bool) -> Result<(), String> {
    let text = dump_pool_text(payload, compact)?;
    write_retry(path, &text, "写池失败")
}

fn dict_json_text(entries: &[String]) -> Result<String, String> {
    let obj = json!({
        "schema": SCHEMA_DICT,
        "generated_by": "sep assembly pool",
        "count": entries.len(),
        "sha256": dict_sha256(entries),
        "entries": entries,
    });
    let text = serde_json::to_string(&obj).map_err(|e| e.to_string())?;
    Ok(format!("{text}\n"))
}

/// 写字典文件（紧凑 JSON，与 Python `patch_codec.save_dict` 同式）。
pub fn save_dict(entries: &[String], path: &Path) -> Result<(), String> {
    let text = dict_json_text(entries)?;
    write_retry(path, &text, "写字典失败")
}

fn stage_temp(target: &Path, text: &str) -> Result<PathBuf, String> {
    ensure_parent(target)?;
    let tmp = sibling_temp(target, "tmp")?;
    if let Err(e) = write_temp_synced(&tmp, text) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(tmp)
}

/// 备份旧文件：同文件系统硬链接优先（零拷贝），失败退回复制。
fn backup_file(target: &Path, backup: &Path) -> Result<(), String> {
    if std::fs::hard_link(target, backup).is_ok() {
        return Ok(());
    }
    std::fs::copy(target, backup).map_err(|e| format!("备份旧文件 {} 失败：{e}", target.display()))?;
    if let Ok(f) = std::fs::File::open(backup) {
        let _ = f.sync_all();
    }
    Ok(())
}

/// 把全部暂存文件 rename 到位；先备份旧文件，任一步失败即回滚，
/// 进程中断时备份仍在（隐藏文件、非 .json 后缀，不进入池扫描）。
fn commit_temps(tmps: &[(PathBuf, PathBuf)]) -> Result<(), String> {
    let mut backups: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut placed: Vec<PathBuf> = Vec::new();
    let mut failure: Option<String> = None;
    for (tmp, target) in tmps {
        if target.exists() {
            let backup = match sibling_temp(target, "bak") {
                Ok(b) => b,
                Err(e) => {
                    failure = Some(e);
                    break;
                }
            };
            if let Err(e) = backup_file(target, &backup) {
                failure = Some(e);
                break;
            }
            backups.push((backup, target.clone()));
        }
        if let Err(e) = rename_retry(tmp, target, "替换文件失败") {
            failure = Some(e);
            break;
        }
        placed.push(target.clone());
    }
    if let Some(err) = failure {
        for target in placed.iter().rev() {
            let _ = std::fs::remove_file(target);
        }
        for (backup, target) in backups.iter().rev() {
            let _ = rename_retry(backup, target, "回滚旧文件失败");
        }
        for (tmp, _) in tmps {
            let _ = std::fs::remove_file(tmp);
        }
        return Err(err);
    }
    for (backup, _) in &backups {
        let _ = std::fs::remove_file(backup);
    }
    Ok(())
}

/// 全池重打包：从池目录重建全局字典（`assembly-dict.json`），再把每件池写为紧凑
/// 列式 `col/1`。`build_pool` 逐件写出的是未打包 v4（新 mk 字符串尚未进字典），
/// 全部件写完后调用本函数统一收口；旧 `col/1` 件也能读入后一并重打包。
///
/// 先在内存生成并回验全部产物，再写同目录临时文件（fsync），最后统一 rename；
/// 任一步失败都不留下半更新的字典／池组合。
pub fn repack_pools(root: &Path) -> Result<usize, String> {
    let dir = root.join(crate::assembly::pool::POOL_DIR);
    let dict_path = root.join(crate::assembly::pool::DICT_FILE);
    let mut files: Vec<PathBuf> = Vec::new();
    if dir.exists() {
        for e in std::fs::read_dir(&dir)
            .map_err(|e| format!("读池目录失败：{e}"))?
            .flatten()
        {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) == Some("json") {
                files.push(p);
            }
        }
    }
    files.sort();
    let old_entries = if dict_path.exists() {
        Some(load_dict(&dict_path)?)
    } else {
        None
    };
    let mut payloads: Vec<(PathBuf, Value)> = Vec::new();
    let mut unpacked_list: Vec<Value> = Vec::new();
    for p in &files {
        let text = std::fs::read_to_string(p).map_err(|e| format!("读 {} 失败：{e}", p.display()))?;
        let v: Value = serde_json::from_str(&text).map_err(|e| format!("{} JSON 非法：{e}", p.display()))?;
        let payload = if v.get("schema").and_then(|x| x.as_str()) == Some(SCHEMA_COL) {
            let entries = old_entries
                .as_ref()
                .ok_or_else(|| format!("{} 是列式池但缺字典", p.display()))?;
            unpack_pool(&v, entries)?
        } else {
            v
        };
        unpacked_list.push(payload.clone());
        payloads.push((p.clone(), payload));
    }
    let entries = dict_entries(&unpacked_list);
    let dsha = dict_sha256(&entries);
    let index = dict_index(&entries);

    // 先在内存生成全部产物并逐个回验；任何失败都不触碰磁盘。
    let dict_text = dict_json_text(&entries)?;
    if parse_dict_text(&dict_text)? != entries {
        return Err("字典回验失败：条目不一致".to_string());
    }
    let mut outputs: Vec<(PathBuf, String)> = Vec::with_capacity(payloads.len() + 1);
    outputs.push((dict_path, dict_text));
    for (path, payload) in &payloads {
        let packed = pack_pool(payload, &index, &dsha)?;
        let text = dump_pool_text(&packed, true)?;
        let reparsed: Value = serde_json::from_str(&text).map_err(|e| format!("回验 {} 失败：{e}", path.display()))?;
        let roundtrip =
            unpack_pool(&reparsed, &entries).map_err(|e| format!("回验 {} 解包失败：{e}", path.display()))?;
        for key in ["slug", "generated_by", "note", "stats", "patches"] {
            if roundtrip.get(key) != payload.get(key) {
                return Err(format!("回验 {} 往返不一致（键 {key}）", path.display()));
            }
        }
        outputs.push((path.clone(), text));
    }

    // 全部写到同目录临时文件（fsync）；暂存任一失败即清理，旧文件不动。
    let mut tmps: Vec<(PathBuf, PathBuf)> = Vec::with_capacity(outputs.len());
    for (target, text) in &outputs {
        match stage_temp(target, text) {
            Ok(tmp) => tmps.push((tmp, target.clone())),
            Err(e) => {
                for (tmp, _) in &tmps {
                    let _ = std::fs::remove_file(tmp);
                }
                return Err(e);
            }
        }
    }
    commit_temps(&tmps)?;
    Ok(outputs.len() - 1)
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

    // ---- 073-A3.1：对齐 test_patch_codec.py 六例 ----

    fn codec_entries() -> Vec<String> {
        vec![" ".to_string(), "\n".to_string(), "<em>".to_string()]
    }

    fn codec_payload(patches: Value) -> Value {
        let n = patches.as_array().map_or(0, Vec::len);
        json!({
            "slug": "t",
            "generated_by": "test",
            "note": "n",
            "stats": {"n_patches": n},
            "patches": patches,
        })
    }

    fn codec_round(patches: Value) -> Value {
        let entries = codec_entries();
        let idx = dict_index(&entries);
        let dsha = dict_sha256(&entries);
        let packed = pack_pool(&codec_payload(patches), &idx, &dsha).expect("pack");
        let unpacked = unpack_pool(&packed, &entries).expect("unpack");
        unpacked["patches"].clone()
    }

    #[test]
    fn pool_alt_seq_empty_roundtrip() {
        let entries = codec_entries();
        let idx = dict_index(&entries);
        let dsha = dict_sha256(&entries);
        let p = json!({
            "u": 0, "len": 6, "sha": "a".repeat(16),
            "items": [["mk", " "], ["tx", 0, 2], ["mk", "\n"], ["tx", 2, 3]],
        });
        assert_eq!(codec_round(json!([p.clone()]))[0]["items"], p["items"]);
        let packed = pack_pool(&codec_payload(json!([p])), &idx, &dsha).expect("pack");
        assert!(packed["patches"][0].get("alt").is_some(), "{packed}");
        let p2 = json!({
            "u": 10, "len": 6, "sha": "b".repeat(16),
            "items": [["mk", " "], ["mk", "\n"], ["tx", 0, 2], ["tx", 3, 1]],
        });
        let packed2 = pack_pool(&codec_payload(json!([p2.clone()])), &idx, &dsha).expect("pack");
        let out = &packed2["patches"][0];
        assert!(out.get("seq").is_some(), "{out}");
        assert_eq!(Value::Array(unpack_u(out, &entries).expect("unpack")), p2["items"]);
        let p3 = json!({"u": 0, "len": 0, "sha": "c".repeat(16), "items": []});
        assert_eq!(codec_round(json!([p3]))[0]["items"], json!([]));
    }

    #[test]
    fn pool_mr_passthrough_and_delta_gaps() {
        let ps = json!([
            {"m": 5, "len": 2, "sha": "d".repeat(16), "after": "<p>\n"},
            {"r": 9, "len": 4, "sha": "e".repeat(16), "after": " x "},
        ]);
        assert_eq!(codec_round(ps.clone()), ps);
        let p = json!({
            "u": 0, "len": 9, "sha": "f".repeat(16),
            "items": [["tx", 4, 2], ["mk", " "], ["tx", 40, 1], ["mk", " "], ["tx", 41, 3]],
        });
        assert_eq!(codec_round(json!([p.clone()]))[0]["items"], p["items"]);
    }

    #[test]
    fn pack_unknown_mk_is_error() {
        let entries = codec_entries();
        let idx = dict_index(&entries);
        let dsha = dict_sha256(&entries);
        let p = json!({
            "u": 0, "len": 1, "sha": "0".repeat(16),
            "items": [["mk", "not-in-dict"]],
        });
        assert!(pack_pool(&codec_payload(json!([p])), &idx, &dsha).is_err());
    }

    #[test]
    fn dict_sha256_matches_legacy_value_serialization() {
        let entries = vec![" ".to_string(), "α\n\"x\"\\".to_string(), "<em>".to_string()];
        let v = Value::Array(entries.iter().map(|s| json!(s)).collect());
        let mut h = Sha256::new();
        h.update(dump(&v));
        assert_eq!(dict_sha256(&entries), crate::hex_lower(h.finalize()));
    }

    #[test]
    fn unpack_pool_rejects_dict_sha256_mismatch() {
        let entries = vec!["<p>".to_string()];
        let idx = dict_index(&entries);
        let dsha = dict_sha256(&entries);
        let payload = codec_payload(json!([{
            "u": 0, "len": 3, "sha": "a".repeat(16),
            "items": [["mk", "<p>"]],
        }]));
        let packed = pack_pool(&payload, &idx, &dsha).expect("pack");
        assert_eq!(
            unpack_pool(&packed, &entries).expect("same dict")["patches"],
            payload["patches"]
        );

        let mut other = entries.clone();
        other.push("</p>".to_string());
        let err = unpack_pool(&packed, &other).expect_err("异字典必须拒绝");
        assert!(err.contains("dict_sha256"), "{err}");

        let mut missing = packed.clone();
        let _ = missing.as_object_mut().expect("obj").remove("dict_sha256");
        let err = unpack_pool(&missing, &entries).expect_err("缺 dict_sha256 必须拒绝");
        assert!(err.contains("dict_sha256"), "{err}");
    }

    fn unique_root(tag: &str) -> PathBuf {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sep-codec-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn repack_pools_rejects_stale_pool_and_keeps_files_untouched() {
        let root = unique_root("repack-stale");
        let pool_dir = root.join(crate::assembly::pool::POOL_DIR);
        let dict_path = root.join(crate::assembly::pool::DICT_FILE);
        std::fs::create_dir_all(&pool_dir).unwrap();

        let old_entries = vec!["<p>".to_string()];
        save_dict(&old_entries, &dict_path).unwrap();
        let payload = json!({
            "schema": SCHEMA_V4,
            "slug": "alpha",
            "generated_by": "test",
            "note": "n",
            "stats": {"n_patches": 1},
            "patches": [{
                "u": 0, "len": 3, "sha": "a".repeat(16),
                "items": [["mk", "<p>"]],
            }],
        });
        let packed = pack_pool(&payload, &dict_index(&old_entries), &dict_sha256(&old_entries)).unwrap();
        let pool_path = pool_dir.join("alpha.json");
        dump_pool(&packed, &pool_path, true).unwrap();

        // 字典换成另一组自洽条目（已与池记录的 dict_sha256 不符）
        save_dict(&["</p>".to_string()], &dict_path).unwrap();
        let dict_before = std::fs::read(&dict_path).unwrap();
        let pool_before = std::fs::read(&pool_path).unwrap();

        let err = repack_pools(&root).expect_err("字典与池指纹不符必须拒绝");
        assert!(err.contains("dict_sha256"), "{err}");
        assert_eq!(std::fs::read(&dict_path).unwrap(), dict_before);
        assert_eq!(std::fs::read(&pool_path).unwrap(), pool_before);
        let mut names: Vec<String> = std::fs::read_dir(&pool_dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        assert_eq!(names, vec!["alpha.json".to_string()]);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn repack_pools_rewrites_consistent_dict_and_pools() {
        let root = unique_root("repack-ok");
        let pool_dir = root.join(crate::assembly::pool::POOL_DIR);
        std::fs::create_dir_all(&pool_dir).unwrap();
        let p1 = json!({
            "schema": SCHEMA_V4,
            "slug": "alpha",
            "generated_by": "test",
            "note": "n",
            "stats": {"n_patches": 1},
            "patches": [{
                "u": 0, "len": 3, "sha": "a".repeat(16),
                "items": [["mk", "<p>"], ["tx", 0, 2]],
            }],
        });
        let p2 = json!({
            "schema": SCHEMA_V4,
            "slug": "beta",
            "generated_by": "test",
            "note": "n",
            "stats": {"n_patches": 1},
            "patches": [{"m": 1, "len": 1, "sha": "b".repeat(16), "after": "x"}],
        });
        dump_pool(&p1, &pool_dir.join("alpha.json"), true).unwrap();
        dump_pool(&p2, &pool_dir.join("beta.json"), true).unwrap();

        assert_eq!(repack_pools(&root).expect("repack"), 2);
        let entries = load_dict(&root.join(crate::assembly::pool::DICT_FILE)).expect("dict");
        assert_eq!(entries, vec!["<p>".to_string()]);
        for (name, orig) in [("alpha.json", &p1), ("beta.json", &p2)] {
            let text = std::fs::read_to_string(pool_dir.join(name)).unwrap();
            let v: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(v["schema"], SCHEMA_COL);
            assert_eq!(v["dict_sha256"], dict_sha256(&entries));
            let back = unpack_pool(&v, &entries).expect("unpack");
            assert_eq!(back["patches"], orig["patches"]);
        }
        let mut names: Vec<String> = std::fs::read_dir(&pool_dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        assert_eq!(names, vec!["alpha.json".to_string(), "beta.json".to_string()]);
        let mut dict_dir: Vec<String> = std::fs::read_dir(root.join("baseline").join("en-template"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        dict_dir.sort();
        assert_eq!(
            dict_dir,
            vec!["assembly-dict.json".to_string(), "assembly-patches".to_string()]
        );
        std::fs::remove_dir_all(&root).ok();
    }
}
