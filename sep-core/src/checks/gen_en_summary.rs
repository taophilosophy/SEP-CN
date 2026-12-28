//! 生成 `en/SUMMARY-en.md`（自 `tools/gen_en_summary.py` 迁移，ADR-0056/0057）。
//!
//! 只保留 en/ 内存在的条目；标题取汉字之后的英文部分；母词条占位行输出无链接分组行。

use regex::Regex;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static CJK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u{3400}-\u{4dbf}\u{4e00}-\u{9fff}]").unwrap());
static ENTRY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\s*)\* \[(.*?)\]\((.*?)\)\s*$").unwrap());
static SECTION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^##\s+(.*)$").unwrap());
static MARK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\*|\\\*)").unwrap());
static BARE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\s*)\* (.+?)\s*$").unwrap());

const TRIM: &str = " \t\u{3000}（）《》〈〉「」『』【】，．。、：；！？…·‧—–－";

fn english_title(title: &str) -> Option<String> {
    let prefix = MARK
        .captures(title)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
        .unwrap_or_default();
    let body = &title[prefix.len()..];
    let last = CJK.find_iter(body).last();
    if let Some(m) = last {
        let mut tail = body[m.end()..].trim().to_string();
        while let Some(ch) = tail.chars().next()
            && TRIM.contains(ch)
        {
            tail = tail[ch.len_utf8()..].trim_start().to_string();
        }
        if !tail.is_empty() {
            return Some(format!("{prefix}{}", tail.replace('、', ", ").replace("  ", " ")));
        }
    }
    let head = CJK
        .split(body)
        .next()
        .unwrap_or("")
        .trim()
        .trim_end_matches(['：', ':', '—', '–', '-', '，', ',', ' '])
        .to_string();
    let mut head = head;
    while let Some(ch) = head.chars().last()
        && TRIM.contains(ch)
    {
        head.pop();
        head = head.trim_end().to_string();
    }
    if head.chars().filter(|c| c.is_ascii_alphabetic()).count() >= 2 {
        return Some(format!("{prefix}{}", head.replace('、', ", ")));
    }
    None
}

struct Gen {
    text: String,
    emitted: usize,
    group: usize,
    skipped: Vec<(String, String, String)>,
}

fn build(summary_path: &Path, base: &Path, groups: bool) -> Result<Gen, String> {
    let src = std::fs::read_to_string(summary_path).map_err(|e| e.to_string())?;
    let mut out: Vec<String> = vec!["# Table of contents".to_string(), String::new()];
    let mut emitted = 0usize;
    let mut group = 0usize;
    let mut skipped: Vec<(String, String, String)> = Vec::new();
    for line in src.split('\n') {
        if let Some(sec) = SECTION.captures(line) {
            out.push(format!("## {}", sec.get(1).map_or("", |m| m.as_str()).trim()));
            out.push(String::new());
            continue;
        }
        if let Some(m) = ENTRY.captures(line) {
            let indent = m.get(1).map_or("", |x| x.as_str());
            let title = m.get(2).map_or("", |x| x.as_str());
            let href = m.get(3).map_or("", |x| x.as_str());
            if href == "README.md" && MARK.is_match(title) {
                let en = english_title(title);
                let label = en.map(|e| MARK.replace(&e, "").to_string());
                if let Some(l) = label.filter(|l| !l.is_empty()) {
                    if groups {
                        out.push(format!("{indent}* {l}"));
                        group += 1;
                    }
                } else {
                    skipped.push((href.to_string(), title.to_string(), "占位行标题无英文部分".to_string()));
                }
                continue;
            }
            if href.starts_with("../") || href.starts_with('/') {
                skipped.push((href.to_string(), title.to_string(), "目标不在 en/ 内".to_string()));
                continue;
            }
            if !base.join(href).exists() {
                skipped.push((href.to_string(), title.to_string(), "en/ 中无此文件".to_string()));
                continue;
            }
            let Some(en) = english_title(title) else {
                skipped.push((href.to_string(), title.to_string(), "标题无英文部分".to_string()));
                continue;
            };
            if CJK.is_match(&en) {
                skipped.push((href.to_string(), title.to_string(), "英文部分仍含汉字".to_string()));
                continue;
            }
            out.push(format!("{indent}* [{en}]({href})"));
            emitted += 1;
            continue;
        }
        if let Some(m) = BARE.captures(line) {
            let indent = m.get(1).map_or("", |x| x.as_str());
            let title = m.get(2).map_or("", |x| x.as_str());
            if MARK.is_match(title) {
                let en = english_title(title);
                let label = en.map(|e| MARK.replace(&e, "").to_string());
                if let Some(l) = label.filter(|l| !l.is_empty()) {
                    if groups {
                        out.push(format!("{indent}* {l}"));
                        group += 1;
                    }
                } else {
                    skipped.push(("-".to_string(), title.to_string(), "分组行标题无英文部分".to_string()));
                }
            } else {
                skipped.push(("-".to_string(), title.to_string(), "无法解析的列表行".to_string()));
            }
        }
    }
    while out.last().is_some_and(|s| s.is_empty()) {
        out.pop();
    }
    Ok(Gen {
        text: format!("{}\n", out.join("\n")),
        emitted,
        group,
        skipped,
    })
}

/// 同目录临时文件＋重命名，避免写回中途失败留下截断的已跟踪生成物。
fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| format!("无父目录：{}", path.display()))?;
    std::fs::create_dir_all(dir).map_err(|e| format!("建目录失败 {}：{e}", dir.display()))?;
    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("SUMMARY-en.md");
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    if let Err(e) = std::fs::write(&tmp, text) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("写临时文件失败 {}：{e}", tmp.display()));
    }
    let res = match std::fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(_) if path.exists() => std::fs::remove_file(path)
            .map_err(|e| format!("替换前删除旧文件失败 {}：{e}", path.display()))
            .and_then(|()| std::fs::rename(&tmp, path).map_err(|e| format!("替换失败 {}：{e}", path.display()))),
        Err(e) => Err(format!("替换失败 {}：{e}", path.display())),
    };
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res
}

/// `gen-en-summary`：默认写回；`check` 只校验。
pub fn run(
    root: &Path,
    summary: Option<&str>,
    out_path: Option<&str>,
    check: bool,
    verbose: bool,
    no_groups: bool,
) -> crate::Envelope {
    let resolve = |p: &str| {
        let pb = PathBuf::from(p);
        if pb.is_absolute() { pb } else { root.join(pb) }
    };
    let summary_path = summary.map_or_else(|| root.join("zh").join("SUMMARY.md"), resolve);
    let target = out_path.map_or_else(|| root.join("en").join("SUMMARY-en.md"), resolve);
    let built = match build(&summary_path, &root.join("en"), !no_groups) {
        Ok(g) => g,
        Err(err) => {
            return crate::Envelope::new("check.gen-en-summary", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_SUMMARY", err)]);
        }
    };
    if verbose {
        for (href, title, why) in &built.skipped {
            eprintln!("SKIP {href:<40} {why} | {}", title.chars().take(60).collect::<String>());
        }
    }
    if built.emitted == 0 {
        return crate::Envelope::new("check.gen-en-summary", crate::EXIT_VIOLATION).with_errors(vec![
            crate::Diagnostic::error("E_SUMMARY", "没有任何可生成条目，拒绝写回"),
        ]);
    }
    let old = std::fs::read_to_string(&target).ok();
    let same = old.as_deref() == Some(built.text.as_str());
    if check {
        let code = if same { crate::EXIT_OK } else { crate::EXIT_VIOLATION };
        return crate::Envelope::new("check.gen-en-summary", code).with_data(json!({
            "emitted": built.emitted,
            "groups": built.group,
            "skipped": built.skipped.len(),
            "up_to_date": same,
        }));
    }
    if !same && let Err(err) = write_atomic(&target, &built.text) {
        return crate::Envelope::new("check.gen-en-summary", crate::EXIT_DATA_ERROR)
            .with_errors(vec![crate::Diagnostic::error("E_SUMMARY", err)]);
    }
    let data: Value = json!({
        "emitted": built.emitted,
        "groups": built.group,
        "skipped": built.skipped.len(),
        "written": !same,
        "path": target.strip_prefix(root).unwrap_or(&target).to_string_lossy().replace('\\', "/"),
    });
    crate::Envelope::new("check.gen-en-summary", crate::EXIT_OK).with_data(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn english_title_tail_and_head() {
        assert_eq!(
            english_title("\\*Confucianism 儒学").as_deref(),
            Some("\\*Confucianism")
        );
        assert_eq!(english_title("美学 aesthetics").as_deref(), Some("aesthetics"));
    }

    #[test]
    fn english_title_rejects_pure_cjk_and_handles_commas() {
        assert_eq!(english_title("纯汉字标题"), None);
        assert_eq!(
            english_title("哲学 philosophy、ethics").as_deref(),
            Some("philosophy, ethics")
        );
    }

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-en-sum-{}-{tag}-{nanos}", std::process::id()));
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
    fn build_filters_translates_and_emits_groups() {
        let root = unique("build");
        write(&root, "en/a/alpha.md", "# Alpha\n");
        write(&root, "en/b/beta.md", "# Beta\n");
        write(
            &root,
            "zh/SUMMARY.md",
            "# Table of contents\n\n## A\n\n* [Alpha 阿尔法](a/alpha.md)\n* [别名](a/alias.md) — see b/beta.md\n* \\*分组 Group\n* [Beta 贝塔](../b/beta.md)\n* [Missing 缺](m/missing.md)\n",
        );
        let g = build(&root.join("zh/SUMMARY.md"), &root.join("en"), true).expect("build");
        assert_eq!(g.emitted, 1, "{}", g.text);
        assert_eq!(g.group, 1);
        assert!(g.text.contains("* [Alpha](a/alpha.md)"));
        assert!(g.text.contains("* Group"));
        assert!(!g.text.contains("alias.md"));
        assert_eq!(g.skipped.len(), 3, "{:?}", g.skipped);
        // no_groups：分组行不输出
        let g2 = build(&root.join("zh/SUMMARY.md"), &root.join("en"), false).expect("build");
        assert_eq!(g2.group, 0);
        assert!(!g2.text.contains("Group"));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_check_and_write_roundtrip() {
        let root = unique("run");
        write(&root, "en/a/alpha.md", "# Alpha\n");
        write(&root, "zh/SUMMARY.md", "* [Alpha 阿尔法](a/alpha.md)\n");
        let check = run(&root, None, None, true, false, false);
        assert_eq!(check.exit_code, crate::EXIT_VIOLATION, "目标缺失应红");
        assert_eq!(check.data["emitted"], 1);
        let written = run(&root, None, None, false, false, false);
        assert_eq!(written.exit_code, crate::EXIT_OK);
        assert_eq!(written.data["written"], true);
        let check = run(&root, None, None, true, false, false);
        assert_eq!(check.exit_code, crate::EXIT_OK);
        assert_eq!(check.data["up_to_date"], true);
        // 无可生成条目 → 拒绝
        write(&root, "zh/SUMMARY.md", "* [纯汉字](a/alpha.md)\n");
        let env = run(&root, None, None, false, false, false);
        assert_eq!(env.exit_code, crate::EXIT_VIOLATION);
        // 摘要缺失 → 输入缺失
        fs::remove_file(root.join("zh/SUMMARY.md")).expect("rm");
        let env = run(&root, None, None, true, false, false);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_write_is_atomic_and_mkdir_failure_is_explicit() {
        let root = unique("atomic");
        write(&root, "en/a/alpha.md", "# Alpha\n");
        write(&root, "zh/SUMMARY.md", "* [Alpha 阿尔法](a/alpha.md)\n");
        // 目标父路径被普通文件占据：建目录失败必须显式报错，不得被 create_dir_all 吞掉。
        let blocked = root.join("blocked");
        fs::write(&blocked, "x").expect("write blocker");
        let target = blocked.join("SUMMARY-en.md");
        let target_s = target.to_string_lossy().to_string();
        let env = run(&root, None, Some(target_s.as_str()), false, false, false);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR);
        let msg = env
            .errors
            .iter()
            .map(|e| e.message.as_str())
            .collect::<Vec<_>>()
            .join("；");
        assert!(msg.contains("建目录失败"), "{msg}");
        // 成功写回：内容完整且同目录不残留临时件。
        let ok = run(&root, None, None, false, false, false);
        assert_eq!(ok.exit_code, crate::EXIT_OK, "{:?}", ok.errors);
        let summary = fs::read_to_string(root.join("en/SUMMARY-en.md")).expect("读回");
        assert!(summary.contains("* [Alpha](a/alpha.md)"), "{summary}");
        let leftover: Vec<String> = fs::read_dir(root.join("en"))
            .expect("read dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.contains(".tmp"))
            .collect();
        assert!(leftover.is_empty(), "不得残留临时件：{leftover:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn write_atomic_cleans_tmp_on_replace_failure() {
        let root = unique("atomic-fail");
        fs::create_dir_all(&root).expect("mkdir");
        let target = root.join("SUMMARY-en.md");
        fs::create_dir_all(&target).expect("先占目录使替换失败");
        let err = write_atomic(&target, "x").unwrap_err();
        assert!(err.contains("替换"), "{err}");
        let leftover: Vec<String> = fs::read_dir(&root)
            .expect("read dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.contains(".tmp"))
            .collect();
        assert!(leftover.is_empty(), "失败须清理临时文件：{leftover:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
