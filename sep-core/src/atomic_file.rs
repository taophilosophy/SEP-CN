//! 同目录唯一临时文件 + fsync + 原子 rename 写文件工具。
//! 绝不先删除目标正本再 rename，拒绝跟随符号链接 / 重解析点写入。

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

static SEQ: AtomicU64 = AtomicU64::new(0);

/// 判断 metadata 是否为符号链接或 Windows 重解析点（如 junction）。
#[cfg(windows)]
pub fn is_link_or_reparse(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_type().is_symlink() || (meta.file_attributes() & 0x400) != 0
}

/// 判断 metadata 是否为符号链接（非 Windows 平台没有重解析点概念）。
#[cfg(not(windows))]
pub fn is_link_or_reparse(meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink()
}

struct TempGuard {
    path: PathBuf,
    committed: bool,
}

impl Drop for TempGuard {
    fn drop(&mut self) {
        if !self.committed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// 同目录唯一临时文件路径（不创建文件）。调用方须以 `create_new(true)` 打开。
pub fn unique_temp_path(path: &Path) -> io::Result<PathBuf> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "atomic".to_string());
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    Ok(parent.join(format!(".{name}.tmp-{}-{seq}-{nanos}", std::process::id())))
}

/// 拒绝写入符号链接或重解析点目标。
fn reject_link(path: &Path) -> io::Result<()> {
    if let Ok(md) = fs::symlink_metadata(path)
        && is_link_or_reparse(&md)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("拒绝写入符号链接或重解析点目标：{}", path.display()),
        ));
    }
    Ok(())
}

/// 暂存原子写入：拒绝链接目标，建同目录唯一临时文件（`create_new`），
/// 写入并 `sync_all` 后返回临时路径；尚未替换目标，调用方决定提交或清理。
pub fn stage_atomic(path: &Path, data: &[u8]) -> io::Result<PathBuf> {
    reject_link(path)?;
    let tmp = unique_temp_path(path)?;
    let result = (|| -> io::Result<()> {
        let mut file = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        Ok(())
    })();
    match result {
        Ok(()) => Ok(tmp),
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            Err(e)
        }
    }
}

/// 提交已暂存文件：再次拒绝链接目标后 `rename` 替换。
pub fn commit_staged(tmp: &Path, path: &Path) -> io::Result<()> {
    reject_link(path)?;
    fs::rename(tmp, path)
}

/// 原子写入字节到 `path`：先建父目录，同目录 `create_new` 唯一临时文件，
/// `write_all` → `sync_all` → 关闭句柄 → 直接 `fs::rename` 替换目标。
pub fn write_atomic(path: &Path, data: &[u8]) -> io::Result<()> {
    let tmp = stage_atomic(path, data)?;
    let mut guard = TempGuard {
        path: tmp.clone(),
        committed: false,
    };
    commit_staged(&tmp, path)?;
    guard.committed = true;
    Ok(())
}

/// 原子写入 UTF-8 文本到 `path`。
pub fn write_atomic_str(path: &Path, text: &str) -> io::Result<()> {
    write_atomic(path, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    struct TempDir(PathBuf);
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn temp_dir(tag: &str) -> TempDir {
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let p = std::env::temp_dir().join(format!("sep-atomic-{tag}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }

    #[test]
    fn atomic_overwrites_existing_without_trailing_bytes() {
        let d = temp_dir("overwrite");
        let p = d.0.join("a.json");
        write_atomic_str(&p, "old content that is much longer than new").unwrap();
        write_atomic_str(&p, "new").unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), "new");
    }

    #[test]
    fn atomic_creates_missing_parent_dirs() {
        let d = temp_dir("parents");
        let p = d.0.join("x/y/z/a.txt");
        write_atomic_str(&p, "ok").unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), "ok");
    }

    #[test]
    fn atomic_failed_write_keeps_original_intact() {
        let d = temp_dir("fail");
        let target = d.0.join("adir");
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("keep"), b"inside").unwrap();
        // 目标是已存在目录：rename 必失败，临时文件必须被清理且目录原样保留。
        let err = write_atomic_str(&target, "replacement").unwrap_err();
        assert_ne!(err.kind(), io::ErrorKind::InvalidInput);
        assert!(target.is_dir());
        assert_eq!(fs::read(target.join("keep")).unwrap(), b"inside");
        let entries: Vec<_> = fs::read_dir(&d.0).unwrap().flatten().collect();
        assert_eq!(entries.len(), 1, "失败后不得残留临时文件：{entries:?}");
    }

    #[cfg(unix)]
    #[test]
    fn atomic_rejects_symlink_target() {
        use std::os::unix::fs::symlink;
        let d = temp_dir("symlink");
        let victim = d.0.join("victim.txt");
        write_atomic_str(&victim, "safe").unwrap();
        let link = d.0.join("link.txt");
        symlink(&victim, &link).unwrap();
        let err = write_atomic_str(&link, "evil").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(fs::read_to_string(&victim).unwrap(), "safe");
    }

    #[cfg(windows)]
    #[test]
    fn atomic_rejects_symlink_target() {
        use std::os::windows::fs::symlink_file;
        let d = temp_dir("symlink");
        let victim = d.0.join("victim.txt");
        write_atomic_str(&victim, "safe").unwrap();
        let link = d.0.join("link.txt");
        if symlink_file(&victim, &link).is_ok() {
            let err = write_atomic_str(&link, "evil").unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
            assert_eq!(fs::read_to_string(&victim).unwrap(), "safe");
        }
    }

    #[test]
    fn atomic_concurrent_16_threads_no_mix() {
        let d = temp_dir("concurrent");
        let p = Arc::new(d.0.join("shared.bin"));
        let payloads: Vec<Arc<Vec<u8>>> = (0..16)
            .map(|i| {
                let mut v = Vec::with_capacity(4096);
                for _ in 0..64 {
                    v.extend_from_slice(format!("thread-{i:02}-payload-line;").as_bytes());
                }
                Arc::new(v)
            })
            .collect();
        let handles: Vec<_> = payloads
            .iter()
            .cloned()
            .map(|data| {
                let path = Arc::clone(&p);
                std::thread::spawn(move || write_atomic(&path, &data).unwrap())
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
        let final_bytes = fs::read(&*p).unwrap();
        assert!(
            payloads.iter().any(|v| v.as_slice() == final_bytes.as_slice()),
            "最终文件必须是某一次完整输入"
        );
    }
}
