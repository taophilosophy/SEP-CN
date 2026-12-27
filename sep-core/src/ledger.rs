//! LLM 初译账本（ADR-0140）：JSONL 分治、双侧 SHA-256、写回单入口。
//!
//! 账本路径 `tasks/<首字母>/<slug>.ledger.jsonl`；一行一段。`init` 从 `en/`
//! 生成骨架，`check` 校验守恒与身份，`compose` 是唯一 `zh/` 写回入口，`verify`
//! 复核账本与成稿一致；`migrate` 把旧 YAML 账本一次性转为 JSONL（保留旧文件）。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use clap::Subcommand;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

const KINDS: [&str; 8] = ["heading", "body", "quote", "bib", "formula", "code", "oit", "note"];
const MECHANICAL: [&str; 5] = ["heading", "bib", "formula", "code", "oit"];
const VERDICTS: [&str; 5] = ["pass", "fixed", "waived", "false-positive", "not-applicable"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceEn {
    pub path: String,
    pub lines: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    pub verdict: String,
    #[serde(default)]
    pub reviewer: String,
    #[serde(default)]
    pub evidence: String,
    #[serde(default)]
    pub text_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Segment {
    pub id: u32,
    pub kind: String,
    #[serde(default)]
    pub mechanical: bool,
    pub source_en: SourceEn,
    #[serde(default)]
    pub step1: String,
    #[serde(default)]
    pub step2: String,
    #[serde(default)]
    pub review: Option<Review>,
    #[serde(default)]
    pub prompt_sha256: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub terms_sha256: String,
}

#[derive(Debug, Subcommand, Clone)]
pub enum LedgerCommand {
    /// 从 en/ 生成账本骨架（已存在时需 --force）
    Init {
        slug: String,
        #[arg(long)]
        actor: Option<String>,
        #[arg(long)]
        force: bool,
    },
    /// 守恒与身份校验
    Check {
        slug: String,
        /// 同时要求正文段已有 review（tr-04 之后用）
        #[arg(long)]
        strict: bool,
    },
    /// 账本 → zh/（唯一写回入口，幂等）
    Compose {
        slug: String,
        #[arg(long)]
        actor: String,
    },
    /// 账本 ↔ 正文一致与 review text_sha256
    Verify { slug: String },
    /// 旧 YAML 账本一次性迁移（保留原文件）
    Migrate { slug: String },
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest.iter() {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn ledger_path(root: &Path, slug: &str) -> PathBuf {
    let first = slug.chars().next().map(|c| c.to_string()).unwrap_or_default();
    root.join("tasks").join(first).join(format!("{slug}.ledger.jsonl"))
}

fn task_path(root: &Path, slug: &str) -> PathBuf {
    let first = slug.chars().next().map(|c| c.to_string()).unwrap_or_default();
    root.join("tasks").join(first).join(format!("{slug}.json"))
}

fn zh_path(root: &Path, slug: &str) -> PathBuf {
    if let Ok(text) = fs::read_to_string(task_path(root, slug))
        && let Ok(v) = serde_json::from_str::<Value>(&text)
        && let Some(p) = v.get("zh_doc").and_then(|x| x.as_str())
        && !p.trim().is_empty()
    {
        return root.join("zh").join(p);
    }
    let first = slug.chars().next().map(|c| c.to_string()).unwrap_or_default();
    root.join("zh").join(first).join(format!("{slug}.md"))
}

fn en_path(root: &Path, slug: &str) -> PathBuf {
    let first = slug.chars().next().map(|c| c.to_string()).unwrap_or_default();
    root.join("en").join(first).join(format!("{slug}.md"))
}

fn load(root: &Path, slug: &str) -> Result<Vec<Segment>, String> {
    let path = ledger_path(root, slug);
    let text = fs::read_to_string(&path).map_err(|e| format!("账本不可读 {}：{e}", path.display()))?;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let seg: Segment = serde_json::from_str(line).map_err(|e| format!("账本第 {} 行 JSON 非法：{e}", i + 1))?;
        out.push(seg);
    }
    Ok(out)
}

fn parse_lines(range: &str) -> Option<(usize, usize)> {
    let s = range.trim();
    if let Some((a, b)) = s.split_once('-') {
        let a = a.trim().parse::<usize>().ok()?;
        let b = b.trim().parse::<usize>().ok()?;
        if a == 0 || b < a {
            return None;
        }
        Some((a, b))
    } else {
        let a = s.parse::<usize>().ok()?;
        Some((a, a))
    }
}

fn source_slice(root: &Path, seg: &Segment) -> Result<String, String> {
    let p = root.join(&seg.source_en.path);
    let text = fs::read_to_string(&p).map_err(|e| format!("源文件不可读 {}：{e}", p.display()))?;
    let lines: Vec<&str> = text.lines().collect();
    let (a, b) = parse_lines(&seg.source_en.lines)
        .ok_or_else(|| format!("段 {} source_en.lines 非法：{}", seg.id, seg.source_en.lines))?;
    if b > lines.len() {
        return Err(format!("段 {} 行区间越过源文件末行（{} > {}）", seg.id, b, lines.len()));
    }
    Ok(lines[a - 1..b].join("\n"))
}

fn normalized(s: &str) -> String {
    s.chars()
        .filter(|c| {
            !c.is_whitespace()
                && !matches!(
                    c,
                    '，' | '。'
                        | '；'
                        | '：'
                        | '、'
                        | '！'
                        | '？'
                        | '“'
                        | '”'
                        | '‘'
                        | '’'
                        | ','
                        | '.'
                        | ';'
                        | ':'
                        | '!'
                        | '?'
                        | '"'
                        | '\''
                )
        })
        .collect()
}

fn placeholder_tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'[' && bytes[i + 1] == b'[' {
            if let Some(end) = s[i..].find("]]") {
                out.push(s[i..i + end + 2].to_string());
                i += end + 2;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn is_mechanical(kind: &str) -> bool {
    MECHANICAL.contains(&kind)
}

fn check_problems(segs: &[Segment], root: &Path, strict: bool) -> Vec<String> {
    let mut probs = Vec::new();
    if segs.is_empty() {
        probs.push("账本为空".to_string());
        return probs;
    }
    for (idx, seg) in segs.iter().enumerate() {
        let expect = idx as u32 + 1;
        if seg.id != expect {
            probs.push(format!("段 id 不连续：期望 {expect}，实际 {}", seg.id));
        }
        if !KINDS.contains(&seg.kind.as_str()) {
            probs.push(format!("段 {} kind 非法：{}", seg.id, seg.kind));
        }
        if is_mechanical(&seg.kind) && !seg.mechanical {
            probs.push(format!("段 {}（{}）应标 mechanical=true", seg.id, seg.kind));
        }
        if !is_mechanical(&seg.kind) && seg.mechanical {
            probs.push(format!("段 {}（{}）不得标 mechanical=true", seg.id, seg.kind));
        }
        if seg.kind != "heading" && !seg.source_en.path.starts_with("en/") {
            probs.push(format!("段 {} source_en.path 须在 en/ 下", seg.id));
        }
        match source_slice(root, seg) {
            Ok(text) => {
                let actual = sha256_hex(text.as_bytes());
                if seg.source_en.sha256 != actual {
                    probs.push(format!("段 {} source_en.sha256 与源文不符", seg.id));
                }
            }
            Err(e) => probs.push(e),
        }
        if seg.step1.trim().is_empty() || seg.step2.trim().is_empty() {
            probs.push(format!("段 {} step1／step2 为空", seg.id));
        }
        if !is_mechanical(&seg.kind) && normalized(&seg.step1) == normalized(&seg.step2) {
            probs.push(format!("段 {} 正文段 step1 与 step2 无实质差异", seg.id));
        }
        let p1 = placeholder_tokens(&seg.step1);
        let p2 = placeholder_tokens(&seg.step2);
        if p1 != p2 {
            probs.push(format!(
                "段 {} 占位符集合不守恒（step1 {} 个／step2 {} 个）",
                seg.id,
                p1.len(),
                p2.len()
            ));
        }
        if let Some(r) = &seg.review {
            if !VERDICTS.contains(&r.verdict.as_str()) {
                probs.push(format!("段 {} review.verdict 非法：{}", seg.id, r.verdict));
            } else if matches!(r.verdict.as_str(), "fixed" | "waived" | "false-positive")
                && (r.reviewer.trim().is_empty() || r.evidence.trim().is_empty())
            {
                probs.push(format!("段 {} review 缺 reviewer／evidence", seg.id));
            }
        } else if strict && !is_mechanical(&seg.kind) {
            probs.push(format!("段 {} 缺 review（strict）", seg.id));
        }
        for (name, val) in [
            ("prompt_sha256", &seg.prompt_sha256),
            ("terms_sha256", &seg.terms_sha256),
        ] {
            if !val.is_empty() && (val.len() != 64 || !val.chars().all(|c| c.is_ascii_hexdigit())) {
                probs.push(format!("段 {} {name} 须为 64 位十六进制", seg.id));
            }
        }
    }
    probs
}

fn render(segs: &[Segment]) -> String {
    let mut out = String::new();
    for (i, seg) in segs.iter().enumerate() {
        if i > 0 {
            if seg.kind == "note" && segs[i - 1].kind == "note" {
                out.push('\n');
            } else {
                out.push_str("\n\n");
            }
        }
        out.push_str(seg.step2.trim_end());
    }
    out.push('\n');
    out
}

struct YamlSeg {
    seg: Segment,
    source: String,
}

fn parse_simple_yaml(text: &str) -> Vec<YamlSeg> {
    let mut segs = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim_start();
        if let Some(rest) = t.strip_prefix("- id:") {
            let id = rest.trim().parse::<u32>().unwrap_or(0);
            let mut kind = "body".to_string();
            let mut source = String::new();
            let mut step1 = String::new();
            let mut step2 = String::new();
            i += 1;
            while i < lines.len() && !lines[i].trim_start().starts_with("- id:") {
                let cur = lines[i];
                let trimmed = cur.trim_start();
                let indent = cur.len() - trimmed.len();
                let key = ["kind:", "source:", "step1:", "step2:"]
                    .iter()
                    .copied()
                    .find(|k| trimmed.starts_with(*k));
                if let Some(k) = key {
                    let val = trimmed[k.len()..].trim();
                    if val == "|-" || val == "|" || val == ">" || val.is_empty() {
                        let mut body = String::new();
                        let mut j = i + 1;
                        let mut min_indent = usize::MAX;
                        while j < lines.len() {
                            let l = lines[j];
                            if l.trim().is_empty() {
                                body.push('\n');
                                j += 1;
                                continue;
                            }
                            let ind = l.len() - l.trim_start().len();
                            if ind <= indent {
                                break;
                            }
                            min_indent = min_indent.min(ind);
                            body.push_str(l);
                            body.push('\n');
                            j += 1;
                        }
                        let cut = if min_indent == usize::MAX {
                            indent + 2
                        } else {
                            min_indent
                        };
                        let cleaned = body
                            .lines()
                            .map(|l| if l.len() >= cut { &l[cut..] } else { l.trim_start() })
                            .collect::<Vec<_>>()
                            .join("\n");
                        let cleaned = if val == ">" {
                            cleaned.replace('\n', " ")
                        } else {
                            cleaned
                        };
                        match k {
                            "kind:" => kind = val.to_string(),
                            "source:" => source = cleaned,
                            "step1:" => step1 = cleaned,
                            "step2:" => step2 = cleaned,
                            _ => {}
                        }
                        i = j;
                        continue;
                    }
                    match k {
                        "kind:" => kind = val.trim_matches('"').to_string(),
                        "source:" => source = val.trim_matches('"').to_string(),
                        "step1:" => step1 = val.trim_matches('"').to_string(),
                        "step2:" => step2 = val.trim_matches('"').to_string(),
                        _ => {}
                    }
                }
                i += 1;
            }
            let mechanical = is_mechanical(&kind);
            let seg = Segment {
                id,
                kind,
                mechanical,
                source_en: SourceEn {
                    path: String::new(),
                    lines: String::new(),
                    sha256: sha256_hex(source.as_bytes()),
                },
                step1,
                step2,
                review: None,
                prompt_sha256: String::new(),
                model: String::new(),
                terms_sha256: String::new(),
            };
            segs.push(YamlSeg { seg, source });
        } else {
            i += 1;
        }
    }
    segs
}

fn init(root: &Path, slug: &str, force: bool) -> Result<PathBuf, String> {
    let en = en_path(root, slug);
    let text = fs::read_to_string(&en).map_err(|e| format!("源文不可读 {}：{e}", en.display()))?;
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks: Vec<(usize, usize, String)> = Vec::new();
    let mut i = 0;
    let mut in_fence = false;
    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() && !in_fence {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut end = i + 1;
        let mut content = String::new();
        if line.trim_start().starts_with("```") {
            in_fence = true;
            content.push_str(line);
            i += 1;
            while i < lines.len() {
                content.push('\n');
                content.push_str(lines[i]);
                end = i + 1;
                if lines[i].trim_start().starts_with("```") {
                    i += 1;
                    in_fence = false;
                    break;
                }
                i += 1;
            }
        } else if line.trim_start().starts_with("$$") {
            content.push_str(line);
            i += 1;
            while i < lines.len() {
                content.push('\n');
                content.push_str(lines[i]);
                end = i + 1;
                let close = lines[i].trim_end().ends_with("$$") && !lines[i].trim_start().starts_with("$$")
                    || lines[i].trim().ends_with("$$");
                if close {
                    i += 1;
                    break;
                }
                i += 1;
            }
        } else {
            content.push_str(line);
            i += 1;
            while i < lines.len() && !lines[i].trim().is_empty() {
                content.push('\n');
                content.push_str(lines[i]);
                end = i + 1;
                i += 1;
            }
        }
        blocks.push((start, end.max(start), content));
    }
    let mut segs = Vec::new();
    let mut in_bib = false;
    for (n, (a, b, content)) in blocks.into_iter().enumerate() {
        let trimmed = content.trim_start();
        let is_heading = trimmed.starts_with('#');
        let is_bib_heading = trimmed.starts_with("## 参考文献")
            || trimmed.starts_with("## Bibliography")
            || trimmed.starts_with("## References（引用注释）");
        if is_heading {
            in_bib = is_bib_heading;
        }
        let kind = if is_heading {
            "heading"
        } else if in_bib {
            "bib"
        } else if trimmed.starts_with("```") {
            "code"
        } else if trimmed.starts_with("$$") {
            "formula"
        } else if trimmed.starts_with('>') {
            "quote"
        } else if trimmed.starts_with("[^") {
            "note"
        } else {
            "body"
        };
        segs.push(Segment {
            id: n as u32 + 1,
            kind: kind.to_string(),
            mechanical: is_mechanical(kind),
            source_en: SourceEn {
                path: format!("en/{first}/{slug}.md", first = slug.chars().next().unwrap_or('a')),
                lines: if a == b { format!("{a}") } else { format!("{a}-{b}") },
                sha256: sha256_hex(content.as_bytes()),
            },
            step1: String::new(),
            step2: String::new(),
            review: None,
            prompt_sha256: String::new(),
            model: String::new(),
            terms_sha256: String::new(),
        });
    }
    let path = ledger_path(root, slug);
    if path.exists() && !force {
        return Err(format!("账本已存在：{}（需 --force 覆盖）", path.display()));
    }
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let mut out = String::new();
    for seg in &segs {
        out.push_str(&serde_json::to_string(seg).map_err(|e| e.to_string())?);
        out.push('\n');
    }
    fs::write(&path, out).map_err(|e| e.to_string())?;
    Ok(path)
}

fn run_command(root: &Path, command: LedgerCommand) -> Envelope {
    match command {
        LedgerCommand::Init { slug, actor, force } => match init(root, &slug, force) {
            Ok(path) => Envelope::new("ledger.init", EXIT_OK).with_data(json!({"path": path, "actor": actor})),
            Err(e) => Envelope::new("ledger.init", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_LEDGER_INIT", e)]),
        },
        LedgerCommand::Check { slug, strict } => match load(root, &slug) {
            Err(e) => Envelope::new("ledger.check", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_LEDGER_MISSING", e)]),
            Ok(segs) => {
                let probs = check_problems(&segs, root, strict);
                let exit = if probs.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
                Envelope::new("ledger.check", exit).with_data(json!({"segments": segs.len(), "problems": probs}))
            }
        },
        LedgerCommand::Compose { slug, actor } => match load(root, &slug) {
            Err(e) => Envelope::new("ledger.compose", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_LEDGER_MISSING", e)]),
            Ok(segs) => {
                let probs = check_problems(&segs, root, false);
                if !probs.is_empty() {
                    return Envelope::new("ledger.compose", EXIT_VIOLATION).with_data(json!({"problems": probs}));
                }
                let text = render(&segs);
                let path = zh_path(root, &slug);
                if let Some(dir) = path.parent() {
                    let _ = fs::create_dir_all(dir);
                }
                match fs::write(&path, &text) {
                    Ok(()) => Envelope::new("ledger.compose", EXIT_OK).with_data(json!({
                        "path": path,
                        "bytes": text.len(),
                        "sha256": sha256_hex(text.as_bytes()),
                        "actor": actor
                    })),
                    Err(e) => Envelope::new("ledger.compose", EXIT_DATA_ERROR)
                        .with_errors(vec![Diagnostic::error("E_LEDGER_WRITE", e.to_string())]),
                }
            }
        },
        LedgerCommand::Verify { slug } => match load(root, &slug) {
            Err(e) => Envelope::new("ledger.verify", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_LEDGER_MISSING", e)]),
            Ok(segs) => {
                let mut probs = check_problems(&segs, root, false);
                let text = render(&segs);
                let path = zh_path(root, &slug);
                match fs::read_to_string(&path) {
                    Ok(actual) if actual == text => {}
                    Ok(_) => probs.push(format!("正文与账本渲染不一致：{}", path.display())),
                    Err(e) => probs.push(format!("正文不可读 {}：{e}", path.display())),
                }
                let hash = sha256_hex(text.as_bytes());
                for seg in &segs {
                    if let Some(r) = &seg.review
                        && !r.text_sha256.is_empty()
                        && r.text_sha256 != hash
                    {
                        probs.push(format!("段 {} review.text_sha256 与当前账本不一致", seg.id));
                    }
                }
                let exit = if probs.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
                Envelope::new("ledger.verify", exit).with_data(json!({"sha256": hash, "problems": probs}))
            }
        },
        LedgerCommand::Migrate { slug } => {
            let yaml = ledger_path(root, &slug).with_extension("yaml");
            let text = match fs::read_to_string(&yaml) {
                Ok(t) => t,
                Err(e) => {
                    return Envelope::new("ledger.migrate", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                        "E_LEDGER_YAML",
                        format!("旧 YAML 账本不可读 {}：{e}", yaml.display()),
                    )]);
                }
            };
            let en_text = fs::read_to_string(en_path(root, &slug)).unwrap_or_default();
            let mut yamlsegs = parse_simple_yaml(&text);
            for ys in &mut yamlsegs {
                ys.seg.source_en.path = format!("en/{first}/{slug}.md", first = slug.chars().next().unwrap_or('a'));
                let needle = ys.source.clone();
                if let Some(pos) = en_text.find(&needle) {
                    let start = en_text[..pos].lines().count() + 1;
                    let end = start + needle.lines().count().saturating_sub(1);
                    ys.seg.source_en.lines = if start == end {
                        format!("{start}")
                    } else {
                        format!("{start}-{end}")
                    };
                    ys.seg.source_en.sha256 = sha256_hex(needle.as_bytes());
                }
            }
            let segs: Vec<Segment> = yamlsegs.into_iter().map(|ys| ys.seg).collect();
            let path = ledger_path(root, &slug);
            let mut out = String::new();
            for seg in &segs {
                out.push_str(&serde_json::to_string(seg).unwrap_or_default());
                out.push('\n');
            }
            match fs::write(&path, out) {
                Ok(()) => {
                    Envelope::new("ledger.migrate", EXIT_OK).with_data(json!({"path": path, "segments": segs.len()}))
                }
                Err(e) => Envelope::new("ledger.migrate", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_LEDGER_WRITE", e.to_string())]),
            }
        }
    }
}

pub fn run(root: &Path, command: LedgerCommand) -> Envelope {
    run_command(root, command)
}

/// `tr-02` 门禁：仅对显式声明 `ledger_required=true` 的任务强制（历史任务免追溯）。
pub fn gate_task(root: &Path, task: &Value) -> Result<(), String> {
    let required = task.get("ledger_required").and_then(|v| v.as_bool()).unwrap_or(false);
    if !required {
        return Ok(());
    }
    let slug = task.get("slug").and_then(|v| v.as_str()).ok_or("任务缺 slug")?;
    let segs = load(root, slug)?;
    let probs = check_problems(&segs, root, false);
    if !probs.is_empty() {
        return Err(format!("ledger check 未过：{}", probs.join("；")));
    }
    let text = render(&segs);
    let path = zh_path(root, slug);
    let actual = fs::read_to_string(&path).map_err(|e| format!("正文不可读 {}：{e}", path.display()))?;
    if actual != text {
        return Err(format!("正文与账本渲染不一致：{}", path.display()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-ledger-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("en/t")).unwrap();
        fs::create_dir_all(root.join("zh/t")).unwrap();
        fs::create_dir_all(root.join("tasks/t")).unwrap();
        root
    }

    fn write_en(root: &Path, slug: &str, body: &str) {
        fs::write(en_path(root, slug), body).unwrap();
    }

    fn write_ledger(root: &Path, slug: &str, segs: &[Segment]) {
        let mut out = String::new();
        for s in segs {
            out.push_str(&serde_json::to_string(s).unwrap());
            out.push('\n');
        }
        fs::write(ledger_path(root, slug), out).unwrap();
    }

    fn sample_segments(root: &Path, slug: &str) -> Vec<Segment> {
        init(root, slug, true).unwrap();
        let mut segs = load(root, slug).unwrap();
        for s in &mut segs {
            if s.kind == "body" {
                s.step1 = "活动与被动之间存在重要区别，火在烧木头时对木头而言是主动的。".into();
                s.step2 = "活动与被动有重要区别：火在烧木头时对木头是主动的。".into();
            } else {
                let src = source_slice(root, s).unwrap_or_default();
                s.step1 = src.clone();
                s.step2 = src;
            }
            s.mechanical = is_mechanical(&s.kind);
        }
        write_ledger(root, slug, &segs);
        segs
    }

    #[test]
    fn init_check_compose_verify_roundtrip() {
        let root = tmp("roundtrip");
        write_en(&root, "t", "# T\n\n活动与被动之间存在重要区别。\n");
        let segs = sample_segments(&root, "t");
        assert!(check_problems(&segs, &root, false).is_empty());
        assert_eq!(
            run_command(
                &root,
                LedgerCommand::Compose {
                    slug: "t".into(),
                    actor: "x".into()
                }
            )
            .exit_code,
            EXIT_OK
        );
        assert_eq!(
            run_command(&root, LedgerCommand::Verify { slug: "t".into() }).exit_code,
            EXIT_OK
        );
        let text = fs::read_to_string(zh_path(&root, "t")).unwrap();
        assert!(text.starts_with("# T"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_rejects_identical_body_and_bad_hash() {
        let root = tmp("bad");
        write_en(&root, "t", "# T\n\n活动与被动之间存在重要区别。\n");
        let mut segs = sample_segments(&root, "t");
        if let Some(s) = segs.iter_mut().find(|s| s.kind == "body") {
            s.step2 = s.step1.clone();
        }
        write_ledger(&root, "t", &segs);
        let probs = check_problems(&load(&root, "t").unwrap(), &root, false);
        assert!(probs.iter().any(|p| p.contains("无实质差异")), "{probs:?}");
        let mut segs = sample_segments(&root, "t");
        segs[0].source_en.sha256 = "deadbeef".into();
        write_ledger(&root, "t", &segs);
        let probs = check_problems(&load(&root, "t").unwrap(), &root, false);
        assert!(probs.iter().any(|p| p.contains("sha256")), "{probs:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn compose_is_idempotent() {
        let root = tmp("idem");
        write_en(&root, "t", "# T\n\n活动与被动之间存在重要区别。\n");
        let _ = sample_segments(&root, "t");
        assert_eq!(
            run_command(
                &root,
                LedgerCommand::Compose {
                    slug: "t".into(),
                    actor: "x".into()
                }
            )
            .exit_code,
            EXIT_OK
        );
        let first = fs::read(zh_path(&root, "t")).unwrap();
        assert_eq!(
            run_command(
                &root,
                LedgerCommand::Compose {
                    slug: "t".into(),
                    actor: "x".into()
                }
            )
            .exit_code,
            EXIT_OK
        );
        let second = fs::read(zh_path(&root, "t")).unwrap();
        assert_eq!(first, second);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn gate_task_only_for_required() {
        let root = tmp("gate-task");
        write_en(&root, "t", "# T\n\n活动与被动之间存在重要区别。\n");
        let _ = sample_segments(&root, "t");
        assert!(gate_task(&root, &json!({"slug":"t"})).is_ok());
        let _ = run_command(
            &root,
            LedgerCommand::Compose {
                slug: "t".into(),
                actor: "x".into(),
            },
        );
        assert!(gate_task(&root, &json!({"slug":"t","ledger_required":true})).is_ok());
        let _ = fs::remove_dir_all(&root);
    }
}
