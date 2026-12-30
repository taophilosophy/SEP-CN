//! Merkle manifest（069 T099／T102／FR-34、FR-35）：判据的定位层，不是判据本身。
//!
//! 固定规则：路径仓库相对、`/` 分隔、按 UTF-8 字节序排序；叶子＝sha256(文件字节)；
//! 父节点＝sha256(左哈希‖右哈希)（定长 32 字节直接拼接）；奇节点不下沉不复制、直接提升并记
//! `promoted`；流式 64 KiB 读取；按文件并行、结果按路径归并；不依赖任何数据库。

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};

pub const SCHEMA: &str = "sep-cn-merkle/1";

#[derive(Debug, clap::Subcommand)]
pub enum MerkleCommand {
    /// 生成 Merkle manifest（tree／flat／set）
    Build {
        /// 相对仓库根的目录（可多次）
        #[arg(long)]
        dir: Vec<String>,
        /// tree（完整树）／flat（扁平清单根）／set（集合摘要）
        #[arg(long, default_value = "tree")]
        form: String,
        /// 输出 manifest（相对仓库根；缺省只输出摘要）
        #[arg(long)]
        out: Option<String>,
    },
    /// 依 manifest 复算并定位首个分歧
    Verify {
        /// manifest 路径（相对仓库根）
        #[arg(long)]
        manifest: String,
    },
}

pub fn sha256_file(path: &Path) -> std::io::Result<(String, u64)> {
    let mut f = fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        total += n as u64;
    }
    Ok((crate::hex_lower(h.finalize()), total))
}

fn collect(root: &Path, dirs: &[String]) -> Result<Vec<(String, PathBuf)>, String> {
    let mut files = Vec::new();
    for d in dirs {
        if d.contains("..") {
            return Err(format!("--dir 不得含 ..：{d}"));
        }
        let base = root.join(d);
        if !base.is_dir() {
            return Err(format!("缺目录：{}", base.display()));
        }
        walk(&base, root, &mut files)?;
    }
    files.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    Ok(files)
}

fn walk(dir: &Path, root: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<(), String> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .flatten()
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let p = e.path();
        let ft = e.file_type().map_err(|x| x.to_string())?;
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            walk(&p, root, out)?;
        } else if ft.is_file() {
            let rel = p
                .strip_prefix(root)
                .map_err(|x| x.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, p));
        }
    }
    Ok(())
}

fn hex32(s: &str) -> Vec<u8> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    while i + 1 < bytes.len() {
        let part = std::str::from_utf8(&bytes[i..i + 2]).unwrap_or("00");
        out.push(u8::from_str_radix(part, 16).unwrap_or(0));
        i += 2;
    }
    out
}

/// 路径按 UTF-8 字节序排序（T102 固定规则 1；供 build 与测试共用）。
pub fn sorted_rows(mut rows: Vec<(String, String, u64)>) -> Vec<(String, String, u64)> {
    rows.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    rows
}

/// 树根：输入为已按路径排序的叶子哈希；返回 (root, promoted)。
pub fn tree_root(hashes: &[String]) -> (String, Vec<String>) {
    let mut promoted = Vec::new();
    if hashes.is_empty() {
        return (crate::hex_lower(Sha256::digest(b"")), promoted);
    }
    let mut level: Vec<String> = hashes.to_vec();
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        let mut i = 0;
        while i < level.len() {
            if i + 1 < level.len() {
                let mut h = Sha256::new();
                h.update(hex32(&level[i]));
                h.update(hex32(&level[i + 1]));
                next.push(crate::hex_lower(h.finalize()));
                i += 2;
            } else {
                promoted.push(level[i].clone());
                next.push(level[i].clone());
                i += 1;
            }
        }
        level = next;
    }
    (level[0].clone(), promoted)
}

fn flat_root(rows: &[(String, String, u64)]) -> String {
    let mut h = Sha256::new();
    for (path, sha, bytes) in rows {
        h.update(format!("{path}\t{sha}\t{bytes}\n").as_bytes());
    }
    crate::hex_lower(h.finalize())
}

fn set_root(rows: &[(String, String, u64)]) -> String {
    let mut h = Sha256::new();
    for (path, sha, _bytes) in rows {
        h.update(format!("{path}\t{sha}\n").as_bytes());
    }
    crate::hex_lower(h.finalize())
}

pub fn build(root: &Path, dirs: &[String], form: &str, out: Option<&str>) -> Envelope {
    if !matches!(form, "tree" | "flat" | "set") {
        return Envelope::new("merkle build", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_FORM",
            format!("--form 只接受 tree／flat／set，收到 {form}"),
        )]);
    }
    let files = match collect(root, dirs) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("merkle build", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_INPUT_MISSING", e)]);
        }
    };
    let rows: Vec<(String, String, u64)> = files
        .par_iter()
        .map(|(rel, p)| match sha256_file(p) {
            Ok((sha, bytes)) => (rel.clone(), sha, bytes),
            Err(e) => (rel.clone(), format!("ERR:{e}"), 0),
        })
        .collect();
    if rows.iter().any(|(_, sha, _)| sha.starts_with("ERR:")) {
        let bad: Vec<String> = rows
            .iter()
            .filter(|(_, sha, _)| sha.starts_with("ERR:"))
            .map(|(p, _, _)| p.clone())
            .collect();
        return Envelope::new("merkle build", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_READ", format!("读取失败：{bad:?}"))]);
    }
    let hashes: Vec<String> = rows.iter().map(|(_, sha, _)| sha.clone()).collect();
    let (root_hash, promoted) = match form {
        "tree" => {
            let (r, p) = tree_root(&hashes);
            (r, p)
        }
        "flat" => (flat_root(&rows), Vec::new()),
        _ => (set_root(&rows), Vec::new()),
    };
    let manifest = json!({
        "schema": SCHEMA,
        "form": form,
        "root": root_hash,
        "count": rows.len(),
        "promoted": promoted,
        "files": rows.iter().map(|(p, sha, bytes)| json!({
            "path": p, "sha256": sha, "bytes": bytes
        })).collect::<Vec<_>>(),
    });
    let mut written = String::new();
    if let Some(o) = out {
        if o.contains("..") {
            return Envelope::new("merkle build", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_PATH", "--out 不得含 ..")]);
        }
        let dest = root.join(o);
        if !dest.starts_with(root) {
            return Envelope::new("merkle build", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_PATH", "--out 越出仓库根")]);
        }
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let text = serde_json::to_string_pretty(&manifest).unwrap_or_default() + "\n";
        if let Err(e) = fs::write(&dest, text) {
            return Envelope::new("merkle build", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_WRITE",
                format!("写入 {} 失败：{e}", dest.display()),
            )]);
        }
        written = o.to_string();
    }
    let mut env = Envelope::new("merkle build", EXIT_OK).with_data(json!({
        "form": form,
        "root": root_hash,
        "count": rows.len(),
        "promoted": manifest["promoted"],
        "written": written,
    }));
    env.data["files"] = manifest["files"].clone();
    env
}

fn is_safe_manifest_path(p: &str) -> bool {
    if p.is_empty() || p.contains('\\') {
        return false;
    }
    let path = Path::new(p);
    !path.is_absolute() && path.components().all(|c| matches!(c, std::path::Component::Normal(_)))
}

pub fn verify(root: &Path, manifest_path: &str) -> Envelope {
    if manifest_path.contains("..") {
        return Envelope::new("merkle verify", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_PATH", "--manifest 不得含 ..")]);
    }
    let path = root.join(manifest_path);
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("merkle verify", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_INPUT_MISSING",
                format!("读 {} 失败：{e}", path.display()),
            )]);
        }
    };
    let v: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("merkle verify", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_MANIFEST", format!("manifest 解析失败：{e}"))]);
        }
    };
    let form = match v["form"].as_str() {
        Some(f) if matches!(f, "tree" | "flat" | "set") => f,
        Some(f) => {
            return Envelope::new("merkle verify", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_FORM",
                format!("manifest form 只接受 tree／flat／set，收到 {f}"),
            )]);
        }
        None => {
            return Envelope::new("merkle verify", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_FORM", "manifest 缺少 form 字段")]);
        }
    };
    let mut files = v["files"].as_array().cloned().unwrap_or_default();
    // 与 build 同口径：按路径字节序排序后再算根，乱序 manifest 不得误报或漏报。
    files.sort_by_key(|f| f["path"].as_str().unwrap_or("").to_string());
    let count_ok = v["count"].as_u64().is_none_or(|c| c == files.len() as u64);
    let mut rows: Vec<(String, String, u64)> = Vec::new();
    let mut first_diff: Option<String> = None;
    for f in &files {
        let Some(p) = f["path"].as_str() else {
            return Envelope::new("merkle verify", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_MANIFEST", "manifest files[] 条目缺少 path")]);
        };
        if !is_safe_manifest_path(p) {
            return Envelope::new("merkle verify", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_PATH",
                format!("manifest 路径不得为绝对或含 ..：{p}"),
            )]);
        }
        let want = f["sha256"].as_str().unwrap_or("");
        let want_bytes = f["bytes"].as_u64().unwrap_or(0);
        let fp = root.join(p);
        match sha256_file(&fp) {
            Ok((sha, bytes)) => {
                if first_diff.is_none() && (sha != want || bytes != want_bytes) {
                    first_diff = Some(p.to_string());
                }
                rows.push((p.to_string(), sha, bytes));
            }
            Err(_) => {
                if first_diff.is_none() {
                    first_diff = Some(p.to_string());
                }
                rows.push((p.to_string(), String::new(), 0));
            }
        }
    }
    let hashes: Vec<String> = rows.iter().map(|(_, s, _)| s.clone()).collect();
    let (root_hash, _) = match form {
        "tree" => tree_root(&hashes),
        "flat" => (flat_root(&rows), Vec::new()),
        _ => (set_root(&rows), Vec::new()),
    };
    let root_ok = v["root"].as_str() == Some(root_hash.as_str());
    let ok = root_ok && count_ok && first_diff.is_none();
    let exit = if ok { EXIT_OK } else { EXIT_VIOLATION };
    let mut env = Envelope::new("merkle verify", exit).with_data(json!({
        "root_ok": root_ok,
        "first_diff": first_diff,
        "count": rows.len(),
        "root": root_hash,
        "expected_root": v["root"].clone(),
    }));
    if !ok {
        env = env.with_errors(vec![Diagnostic::error(
            "E_MERKLE",
            format!("首个分歧：{}", first_diff.unwrap_or_default()),
        )]);
    }
    env
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-merkle-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        fs::write(p, content).expect("write");
    }

    #[test]
    fn tree_root_single_pair_and_promotion() {
        // 空集合：sha256("") 固定值
        let (root, promoted) = tree_root(&[]);
        assert_eq!(root, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert!(promoted.is_empty());
        // 单叶：根＝叶
        let leaf = "aa".repeat(32);
        let (r, p) = tree_root(std::slice::from_ref(&leaf));
        assert_eq!(r, leaf);
        assert!(p.is_empty());
        // 双叶：父＝sha256(hex32(a)‖hex32(b))
        let leaves = [leaf.clone(), leaf.clone()];
        let (r2, p2) = tree_root(&leaves);
        let mut h = Sha256::new();
        h.update(hex32(&leaf));
        h.update(hex32(&leaf));
        assert_eq!(r2, crate::hex_lower(h.finalize()));
        assert!(p2.is_empty());
        // 三叶：奇节点提升记入 promoted
        let (_, p3) = tree_root(&[leaf.clone(), leaf.clone(), leaf.clone()]);
        assert_eq!(p3, vec![leaf]);
    }

    #[test]
    fn sorted_rows_are_byte_order_stable() {
        let rows = vec![
            ("b/z".to_string(), "x".to_string(), 1),
            ("a/b".to_string(), "y".to_string(), 2),
            ("a/a".to_string(), "z".to_string(), 3),
        ];
        let sorted = sorted_rows(rows);
        assert_eq!(
            sorted.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(),
            vec!["a/a", "a/b", "b/z"]
        );
    }

    #[test]
    fn build_and_verify_roundtrip_for_tree_form() {
        let root = unique("ok");
        write(&root, "data/a.txt", "alpha");
        write(&root, "data/sub/b.txt", "beta");
        let env = build(&root, &["data".to_string()], "tree", Some("out/manifest.json"));
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["count"], 2);
        assert!(root.join("out/manifest.json").is_file());
        let verified = verify(&root, "out/manifest.json");
        assert_eq!(verified.exit_code, EXIT_OK, "{:?}", verified.data);
        assert_eq!(verified.data["root_ok"], true);
        // 改内容 → 校验红且定位首个分歧
        write(&root, "data/a.txt", "ALPHA!");
        let verified = verify(&root, "out/manifest.json");
        assert_eq!(verified.exit_code, EXIT_VIOLATION);
        assert_eq!(verified.data["first_diff"], "data/a.txt");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn build_flat_and_set_forms_and_error_paths() {
        let root = unique("forms");
        write(&root, "d/x", "1");
        let flat = build(&root, &["d".to_string()], "flat", None);
        assert_eq!(flat.exit_code, EXIT_OK);
        let set = build(&root, &["d".to_string()], "set", None);
        assert_eq!(set.exit_code, EXIT_OK);
        assert_ne!(flat.data["root"], set.data["root"]);
        // 未知 form
        let env = build(&root, &["d".to_string()], "bogus", None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        // 缺目录
        let env = build(&root, &["nope".to_string()], "tree", None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        // --dir 含 ..
        let env = build(&root, &["../x".to_string()], "tree", None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        // --out 含 ..
        let env = build(&root, &["d".to_string()], "tree", Some("../m.json"));
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn verify_reports_missing_and_bad_manifest() {
        let root = unique("verify");
        let env = verify(&root, "../m.json");
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        let env = verify(&root, "no.json");
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        write(&root, "bad.json", "not json");
        let env = verify(&root, "bad.json");
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn verify_rejects_unknown_form_with_e_form() {
        let root = unique("bad-form");
        write(&root, "d/x", "1");
        let built = build(&root, &["d".to_string()], "set", Some("m.json"));
        assert_eq!(built.exit_code, EXIT_OK, "{:?}", built.errors);
        let mp = root.join("m.json");
        let mut v: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&mp).expect("read manifest")).expect("json");
        v["form"] = json!("bogus");
        fs::write(&mp, serde_json::to_string(&v).expect("serialize")).expect("write manifest");
        let env = verify(&root, "m.json");
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.data);
        assert_eq!(
            env.errors.first().map(|e| e.code.as_str()),
            Some("E_FORM"),
            "{:?}",
            env.errors
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn verify_rejects_escaping_paths() {
        let root = unique("escape");
        write(&root, "d/x", "1");
        let outside_name = format!("{}-outside.txt", root.file_name().expect("name").to_string_lossy());
        let outside = root.parent().expect("parent").join(&outside_name);
        fs::write(&outside, "secret").expect("write outside");
        let (sha, bytes) = sha256_file(&outside).expect("sha");
        let rel = format!("../{outside_name}");
        let rows = vec![(rel.clone(), sha.clone(), bytes)];
        let manifest = json!({
            "schema": SCHEMA,
            "form": "flat",
            "root": flat_root(&rows),
            "count": 1,
            "promoted": [],
            "files": [{"path": rel, "sha256": sha.clone(), "bytes": bytes}],
        });
        fs::write(
            root.join("m.json"),
            serde_json::to_string(&manifest).expect("serialize"),
        )
        .expect("write");
        let env = verify(&root, "m.json");
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.data);
        assert_eq!(
            env.errors.first().map(|e| e.code.as_str()),
            Some("E_PATH"),
            "{:?}",
            env.errors
        );
        // 绝对路径同样拒绝
        let abs = outside.to_string_lossy().to_string();
        let rows = vec![(abs.clone(), sha.clone(), bytes)];
        let manifest = json!({
            "schema": SCHEMA,
            "form": "flat",
            "root": flat_root(&rows),
            "count": 1,
            "promoted": [],
            "files": [{"path": abs, "sha256": sha, "bytes": bytes}],
        });
        fs::write(
            root.join("m.json"),
            serde_json::to_string(&manifest).expect("serialize"),
        )
        .expect("write");
        let env = verify(&root, "m.json");
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.data);
        assert_eq!(
            env.errors.first().map(|e| e.code.as_str()),
            Some("E_PATH"),
            "{:?}",
            env.errors
        );
        let _ = fs::remove_file(&outside);
        fs::remove_dir_all(&root).ok();
    }
}
