//! A3.7 历史 `specs/**/*.py` 冻结清单生成与校验（自 `specs/073-residual-consolidation/bin/a3_7_manifest.py` 迁 Rust）。
//!
//! 口径（与 2026-12-17 A3.7 清单逐字节兼容）：
//! - 路径域：`git ls-files -z -- specs/**/*.py` 全量（生成器已迁 Rust 并删除，无自指排除）；
//! - 列：path / sha256（工作树字节）/ spec（路径第二段）/ purpose（模块 docstring 首非空行，
//!   压缩空白、直引号归一、200 字符截断）/ last_ref_date（`git log -1 --format=%as` 聚合）/
//!   category（`exempt-pdf` 仅 035 entry_pdf；其余 `history`）。
//!
//! 命令：`sep audit py-manifest`（默认只校验，`--write` 写回，`--out` 指定输出路径）。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const MANIFEST_REL: &str = "specs/073-residual-consolidation/results/py-history-manifest.tsv";
const EXEMPT_PDF: &str = "specs/035-entry-pdf/bin/entry_pdf.py";
const HEADER: [&str; 6] = ["path", "sha256", "spec", "purpose", "last_ref_date", "category"];
const MAX_PURPOSE: usize = 200;

fn git_output(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git 不可用：{e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git 失败（退出码 {:?}）：git {}\n{}",
            out.status.code(),
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out.stdout)
}

fn list_specs_py(root: &Path) -> Result<Vec<String>, String> {
    let raw = git_output(root, &["ls-files", "-z", "--", "specs/**/*.py"])?;
    let mut paths = Vec::new();
    for item in raw.split(|b| *b == 0) {
        if item.is_empty() {
            continue;
        }
        paths.push(String::from_utf8_lossy(item).to_string());
    }
    paths.sort();
    if paths.len() != paths.iter().collect::<BTreeSet<_>>().len() {
        return Err("git ls-files 返回重复路径".to_string());
    }
    Ok(paths)
}

fn is_date(line: &str) -> bool {
    let b = line.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..10].iter().all(u8::is_ascii_digit)
}

fn last_change_dates(root: &Path) -> Result<HashMap<String, String>, String> {
    // `-z` 关闭路径引号转义（core.quotepath）并按 NUL 分隔，非 ASCII 路径不再被转义。
    let raw = git_output(
        root,
        &[
            "log",
            "-z",
            "--format=%as",
            "--name-only",
            "--no-renames",
            "--",
            "specs/**/*.py",
        ],
    )?;
    let mut dates: HashMap<String, String> = HashMap::new();
    let mut current = String::new();
    for token in raw.split(|b| *b == 0) {
        if token.is_empty() {
            continue;
        }
        let text = String::from_utf8_lossy(token);
        // 每条提交的日期后跟 LF，再跟首条路径；后续路径无前导换行。
        let line = text.trim_start_matches(['\r', '\n']);
        if is_date(line) {
            current = line.to_string();
        } else if line.ends_with(".py") && !current.is_empty() {
            dates.entry(line.to_string()).or_insert_with(|| current.clone());
        }
    }
    Ok(dates)
}

fn expandtabs(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut col = 0usize;
    for c in s.chars() {
        match c {
            '\t' => {
                let n = 8 - (col % 8);
                out.extend(std::iter::repeat_n(' ', n));
                col += n;
            }
            '\n' | '\r' => {
                out.push(c);
                col = 0;
            }
            _ => {
                out.push(c);
                col += 1;
            }
        }
    }
    out
}

/// `inspect.cleandoc` 等价：展开制表符、按后续行最小字符缩进去除边距、去首尾空行。
fn cleandoc(doc: &str) -> String {
    let expanded = expandtabs(doc);
    let mut lines: Vec<String> = expanded.split('\n').map(ToString::to_string).collect();
    if lines.is_empty() {
        return String::new();
    }
    let mut margin = usize::MAX;
    for line in lines.iter().skip(1) {
        let trimmed = line.trim_start();
        if !trimmed.is_empty() {
            margin = margin.min(line.chars().count() - trimmed.chars().count());
        }
    }
    lines[0] = lines[0].trim_start().to_string();
    if margin < usize::MAX {
        for line in lines.iter_mut().skip(1) {
            *line = line.chars().skip(margin).collect();
        }
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    while lines.first().is_some_and(|l| l.is_empty()) {
        lines.remove(0);
    }
    lines.join("\n")
}

fn normalize_purpose(text: &str) -> String {
    let stripped = text.trim();
    if stripped.is_empty() {
        return String::new();
    }
    let first = stripped.lines().next().unwrap_or("").trim();
    let first = first.split_whitespace().collect::<Vec<_>>().join(" ");
    let first = first
        .replace('\u{300c}', "\u{201c}")
        .replace('\u{300d}', "\u{201d}")
        .replace('\u{300e}', "\u{2018}")
        .replace('\u{300f}', "\u{2019}");
    if first.chars().count() > MAX_PURPOSE {
        first.chars().take(MAX_PURPOSE).collect()
    } else {
        first
    }
}

fn decode_escape(cs: &[char], j: &mut usize, out: &mut String) {
    let n = cs.len();
    // cs[*j] == '\\'
    *j += 1;
    if *j >= n {
        out.push('\\');
        return;
    }
    let c = cs[*j];
    match c {
        '\n' => {
            *j += 1;
        }
        '\r' => {
            *j += 1;
            if *j < n && cs[*j] == '\n' {
                *j += 1;
            }
        }
        'n' => {
            out.push('\n');
            *j += 1;
        }
        'r' => {
            out.push('\r');
            *j += 1;
        }
        't' => {
            out.push('\t');
            *j += 1;
        }
        'b' => {
            out.push('\u{08}');
            *j += 1;
        }
        'f' => {
            out.push('\u{0c}');
            *j += 1;
        }
        'v' => {
            out.push('\u{0b}');
            *j += 1;
        }
        'a' => {
            out.push('\u{07}');
            *j += 1;
        }
        '\\' | '\'' | '"' => {
            out.push(c);
            *j += 1;
        }
        'x' | 'u' | 'U' => {
            let width = match c {
                'x' => 2,
                'u' => 4,
                _ => 8,
            };
            let start = *j + 1;
            if start + width <= n && cs[start..start + width].iter().all(|x| x.is_ascii_hexdigit()) {
                let hex: String = cs[start..start + width].iter().collect();
                if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    out.push(ch);
                }
                *j = start + width;
            } else {
                out.push('\\');
                out.push(c);
                *j += 1;
            }
        }
        '0'..='7' => {
            let mut v = 0u32;
            let mut start = *j;
            let mut k = 0;
            while k < 3 && start < n && cs[start].is_ascii_digit() && cs[start] <= '7' {
                v = v * 8 + cs[start].to_digit(8).unwrap_or(0);
                start += 1;
                k += 1;
            }
            if let Some(ch) = char::from_u32(v) {
                out.push(ch);
            }
            *j = start;
        }
        _ => {
            out.push('\\');
            out.push(c);
            *j += 1;
        }
    }
}

/// 解析首个表达式语句为三引号／单行字符串时的模块 docstring 原文（未 cleandoc）。
fn first_string_literal(text: &str) -> Option<String> {
    let cs: Vec<char> = text.strip_prefix('\u{feff}').unwrap_or(text).chars().collect();
    let n = cs.len();
    let mut i = 0usize;
    loop {
        while i < n && cs[i].is_whitespace() {
            i += 1;
        }
        if i < n && cs[i] == '#' {
            while i < n && cs[i] != '\n' {
                i += 1;
            }
            continue;
        }
        break;
    }
    let prefix_start = i;
    while i < n && cs[i].is_ascii_alphabetic() && i - prefix_start < 2 {
        i += 1;
    }
    let prefix: String = cs[prefix_start..i].iter().collect();
    if i >= n || (cs[i] != '"' && cs[i] != '\'') {
        return None;
    }
    if !prefix
        .chars()
        .all(|c| matches!(c.to_ascii_lowercase(), 'r' | 'u' | 'b' | 'f'))
    {
        return None;
    }
    let raw = prefix.chars().any(|c| c == 'r' || c == 'R');
    let q = cs[i];
    let triple = i + 2 < n && cs[i + 1] == q && cs[i + 2] == q;
    let mut j = i + if triple { 3 } else { 1 };
    let mut content = String::new();
    while j < n {
        let c = cs[j];
        if c == '\\' {
            if raw {
                content.push('\\');
                if j + 1 < n {
                    content.push(cs[j + 1]);
                    j += 2;
                } else {
                    j += 1;
                }
            } else {
                decode_escape(&cs, &mut j, &mut content);
            }
            continue;
        }
        if triple {
            if c == q && j + 2 < n && cs[j + 1] == q && cs[j + 2] == q {
                break;
            }
        } else if c == q {
            break;
        } else if c == '\n' {
            return None;
        }
        content.push(c);
        j += 1;
    }
    Some(content)
}

pub(crate) fn module_purpose(data: &[u8]) -> String {
    let text = String::from_utf8_lossy(data);
    let doc = first_string_literal(&text).map(|d| cleandoc(&d)).unwrap_or_default();
    normalize_purpose(&doc)
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn classify(path: &str) -> &'static str {
    if path == EXEMPT_PDF { "exempt-pdf" } else { "history" }
}

fn sanitize_cell(s: &str) -> String {
    s.replace(['\t', '\r', '\n'], " ")
}

fn render(rows: &[[String; 6]]) -> Vec<u8> {
    let mut lines = vec![HEADER.join("\t")];
    for row in rows {
        lines.push(row.iter().map(|c| sanitize_cell(c)).collect::<Vec<_>>().join("\t"));
    }
    (lines.join("\n") + "\n").into_bytes()
}

pub(crate) fn build_rows(root: &Path) -> Result<Vec<[String; 6]>, String> {
    let paths = list_specs_py(root)?;
    let dates = last_change_dates(root)?;
    let mut rows = Vec::with_capacity(paths.len());
    for rel in paths {
        let parts: Vec<&str> = rel.split('/').collect();
        if parts.len() != 4 || parts[0] != "specs" || parts[2] != "bin" {
            return Err(format!("非规格脚本形态：{rel}"));
        }
        let abs = root.join(&rel);
        let data = fs::read(&abs).map_err(|e| format!("跟踪文件不在工作树：{rel}（{e}）"))?;
        rows.push([
            rel.clone(),
            sha256_hex(&data),
            parts[1].to_string(),
            module_purpose(&data),
            dates.get(&rel).cloned().unwrap_or_default(),
            classify(&rel).to_string(),
        ]);
    }
    Ok(rows)
}

fn counts(rows: &[[String; 6]]) -> (usize, usize, usize) {
    let mut history = 0usize;
    let mut exempt_pdf = 0usize;
    let mut active = 0usize;
    for r in rows {
        match r[5].as_str() {
            "exempt-pdf" => exempt_pdf += 1,
            "active-a3-6" => active += 1,
            _ => history += 1,
        }
    }
    (history, active, exempt_pdf)
}

fn resolve_out(root: &Path, out: Option<&str>) -> PathBuf {
    match out {
        Some(p) => {
            let path = PathBuf::from(p);
            if path.is_absolute() { path } else { root.join(path) }
        }
        None => root.join(MANIFEST_REL),
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if path.is_dir() {
        return Err(format!("目标路径是目录，拒绝覆盖：{}", path.display()));
    }
    let dir = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    fs::create_dir_all(dir).map_err(|e| format!("建目录 {} 失败: {e}", dir.display()))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "py-manifest".to_string());
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = dir.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    let mut f = match fs::File::create(&tmp) {
        Ok(f) => f,
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            return Err(format!("写临时文件 {} 失败: {e}", tmp.display()));
        }
    };
    if let Err(e) = f.write_all(bytes).and_then(|()| f.sync_all()) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("写临时文件 {} 失败: {e}", tmp.display()));
    }
    drop(f);
    let back = match fs::read(&tmp) {
        Ok(b) => b,
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            return Err(format!("回读临时文件 {} 失败: {e}", tmp.display()));
        }
    };
    if back != bytes {
        let _ = fs::remove_file(&tmp);
        return Err(format!("临时文件回读不一致：{}", tmp.display()));
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("替换 {} 失败: {e}", path.display()));
    }
    Ok(())
}

/// 校验已入库冻结清单与当前重算结果逐字节一致（供 `python-zero` 门内容防漂移复用）。
pub(crate) fn verify_manifest(root: &Path) -> Result<(), String> {
    let rows = build_rows(root)?;
    let payload = render(&rows);
    let path = root.join(MANIFEST_REL);
    let current = fs::read(&path).map_err(|e| format!("读冻结清单失败 {}: {e}", path.display()))?;
    if current == payload {
        Ok(())
    } else {
        Err(format!(
            "冻结清单与当前内容不一致（现有 {} 字节，重算 {} 字节）：运行 `sep audit py-manifest --write` 重生成",
            current.len(),
            payload.len()
        ))
    }
}

pub fn run(root: &Path, write: bool, out: Option<&str>) -> Envelope {
    let rows = match build_rows(root) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("audit.py-manifest", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_PY_MANIFEST", err)]);
        }
    };
    let payload = render(&rows);
    let path = resolve_out(root, out);
    let (history, active, exempt) = counts(&rows);
    let data_summary = |written: bool, identical: bool| {
        json!({
            "path": path.to_string_lossy().replace('\\', "/"),
            "rows": rows.len(),
            "history": history,
            "active_a3_6": active,
            "exempt_pdf": exempt,
            "bytes": payload.len(),
            "written": written,
            "identical": identical,
        })
    };
    if write {
        let previous = fs::read(&path).ok();
        if let Err(err) = write_atomic(&path, &payload) {
            return Envelope::new("audit.py-manifest", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_WRITE", format!("写清单失败: {err}"))]);
        }
        let identical = previous.as_deref() == Some(payload.as_slice());
        return Envelope::new("audit.py-manifest", EXIT_OK).with_data(data_summary(true, identical));
    }
    let current = match fs::read(&path) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("audit.py-manifest", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_MISSING",
                format!("清单不存在: {}（{err}）", path.display()),
            )]);
        }
    };
    if current == payload {
        Envelope::new("audit.py-manifest", EXIT_OK).with_data(data_summary(false, true))
    } else {
        let mut env = Envelope::new("audit.py-manifest", EXIT_VIOLATION).with_data(json!({
            "path": path.to_string_lossy().replace('\\', "/"),
            "rows": rows.len(),
            "current_bytes": current.len(),
            "computed_bytes": payload.len(),
            "identical": false,
        }));
        env = env.with_errors(vec![Diagnostic::error(
            "E_MANIFEST_DIFF",
            format!("清单不一致：现有 {} 字节，重算 {} 字节", current.len(), payload.len()),
        )]);
        env
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docstring_first_line_cleandoc_and_quotes() {
        let src = "#!/usr/bin/env python3\n# -*- coding: utf-8 -*-\n\"\"\"\n    首行「标题」。\n\n    第二行。\n\"\"\"\nprint(1)\n";
        assert_eq!(module_purpose(src.as_bytes()), "首行“标题”。");
        let src = "u'''Single line purpose.'''\n";
        assert_eq!(module_purpose(src.as_bytes()), "Single line purpose.");
        let src = "def f():\n    pass\n";
        assert_eq!(module_purpose(src.as_bytes()), "");
    }

    #[test]
    fn purpose_collapses_whitespace_and_truncates_chars() {
        let s = "  a   b\tc  ";
        assert_eq!(normalize_purpose(s), "a b c");
        let long = "字".repeat(205);
        assert_eq!(normalize_purpose(&long).chars().count(), 200);
    }

    #[test]
    fn render_sanitizes_cells_and_ends_lf() {
        let rows = vec![[
            "specs/x/bin/a.py".into(),
            "abc".into(),
            "x".into(),
            "a\tb\nc".into(),
            "2026-01-01".into(),
            "history".into(),
        ]];
        let out = String::from_utf8(render(&rows)).unwrap();
        assert!(out.ends_with('\n'));
        assert!(!out.contains('\r'));
        assert!(out.lines().nth(1).unwrap().contains("a b c"));
    }

    #[test]
    fn escape_decoding_common_forms() {
        let src = "\"\"\"a\\tb\\u4e2d\\x41\"\"\"\n";
        assert_eq!(module_purpose(src.as_bytes()), "a b中A");
    }

    #[test]
    fn cleandoc_margin_is_character_based_with_fullwidth_indent() {
        // 全角空格占 3 字节 1 字符；最小缩进与切片按字符计，避免落在 UTF-8 内部。
        assert_eq!(cleandoc("\n x\n\u{3000}y\n"), "x\ny");
        assert_eq!(cleandoc("\n  a\n\u{3000}b\n"), " a\nb");
    }

    #[test]
    fn last_change_dates_handles_non_ascii_paths() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-py-dates-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("specs/x/bin")).unwrap();
        fs::write(root.join("specs/x/bin/中文.py"), "pass\n").unwrap();
        let git = |args: &[&str]| {
            let out = Command::new("git").args(args).current_dir(&root).output().unwrap();
            assert!(
                out.status.success(),
                "git {:?}: {}",
                args,
                String::from_utf8_lossy(&out.stderr)
            );
        };
        git(&["init", "-q"]);
        git(&["config", "core.quotepath", "true"]);
        git(&["add", "."]);
        git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "init",
        ]);
        let dates = last_change_dates(&root).unwrap();
        let date = dates.get("specs/x/bin/中文.py").expect("非 ASCII 路径应命中日期");
        assert!(is_date(date), "{date}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn verify_manifest_detects_drift_after_frozen_script_edit() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-py-manifest-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("specs/x/bin")).unwrap();
        let script = root.join("specs/x/bin/a.py");
        fs::write(&script, "pass\n").unwrap();
        let git = |args: &[&str]| {
            let out = Command::new("git").args(args).current_dir(&root).output().unwrap();
            assert!(
                out.status.success(),
                "git {:?}: {}",
                args,
                String::from_utf8_lossy(&out.stderr)
            );
        };
        git(&["init", "-q"]);
        git(&["add", "."]);
        git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "init",
        ]);
        let env = run(&root, true, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert!(verify_manifest(&root).is_ok());
        fs::write(&script, "pass  # changed\n").unwrap();
        let err = verify_manifest(&root).unwrap_err();
        assert!(err.contains("冻结清单"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }

    /// B-27：--write 写回必须经同目录临时文件＋rename，不得原地覆盖旧 inode。
    #[test]
    fn write_is_atomic_and_leaves_no_tmp() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-py-atomic-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("specs/x/bin")).unwrap();
        let script = root.join("specs/x/bin/a.py");
        fs::write(&script, "pass\n").unwrap();
        let git = |args: &[&str]| {
            let out = Command::new("git").args(args).current_dir(&root).output().unwrap();
            assert!(
                out.status.success(),
                "git {:?}: {}",
                args,
                String::from_utf8_lossy(&out.stderr)
            );
        };
        git(&["init", "-q"]);
        git(&["add", "."]);
        git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "init",
        ]);
        let env = run(&root, true, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let manifest = root.join(MANIFEST_REL);
        let old = fs::read(&manifest).unwrap();
        let link = manifest.parent().unwrap().join("manifest.link.tsv");
        fs::hard_link(&manifest, &link).unwrap();
        fs::write(&script, "print(2)\n").unwrap();
        let env = run(&root, true, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let new = fs::read(&manifest).unwrap();
        assert_ne!(new, old, "脚本变更后清单应重算变化");
        assert_eq!(fs::read(&link).unwrap(), old, "原子替换不得原地改旧 inode");
        let leftovers: Vec<String> = fs::read_dir(manifest.parent().unwrap())
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "不得残留临时文件：{leftovers:?}");
        let _ = fs::remove_dir_all(&root);
    }
}
