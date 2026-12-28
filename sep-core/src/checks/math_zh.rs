//! 译文侧数学公式门禁（064 T091；`tools/check_math_zh.py` 移植）。
//! C1–C10 十类；C1–C6/C8 为硬错误，--strict 加 C7/C9，C10 恒告警。

use crate::axis;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static TEXTCMD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\(?:text|textrm|mbox|textnormal|textbf|textit|textsf|texttt|textup|hbox|operatorname\*?)\s*\{")
        .unwrap()
});
static CJK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u3400-\u4dbf\u4e00-\u9fff\uf900-\ufaff]").unwrap());
// 零宽/控制字符用 alternation 表达（Sonar S5868 不接受字符类中的这些码点）；
// 每条分支均为单码点，与字符类等价。
static INVIS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:\u200b|\u200c|\u200d|\u2060|\ufeff|\x01|\x02|\x03|\x00)").unwrap());
static MACRO_USE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\([A-Za-z]+)").unwrap());
static ENGLISH_TEXT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\\(?:text|textrm|mbox|textnormal|textbf|textit|textsf|texttt|textup|hbox)\s*\{\s*(if and only if|iff|and|then|for all|for every|where|such that|if|or|not|is true|holds)\s*\}",
    )
    .unwrap()
});

const GREEK_CMDS: [&str; 36] = [
    "alpha",
    "beta",
    "gamma",
    "delta",
    "epsilon",
    "varepsilon",
    "zeta",
    "eta",
    "theta",
    "iota",
    "kappa",
    "lambda",
    "mu",
    "nu",
    "xi",
    "pi",
    "rho",
    "sigma",
    "tau",
    "upsilon",
    "phi",
    "varphi",
    "chi",
    "psi",
    "omega",
    "varpi",
    "varrho",
    "varsigma",
    "vartheta",
    "Gamma",
    "Delta",
    "Theta",
    "Lambda",
    "Xi",
    "Pi",
    "Sigma",
];
// 注：上面 36 项覆盖小写与常见大写；Upsilon/Phi/Psi/Omega 在语料中若出现，
// 由大写字表补齐（与 Python GREEK_CMDS 完全一致见 tests）。

fn greek_cmds() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = GREEK_CMDS.to_vec();
    v.extend(["Upsilon", "Phi", "Psi", "Omega"]);
    v
}

#[derive(Debug, Clone, Serialize)]
struct Issue {
    path: String,
    line: usize,
    code: &'static str,
    message: String,
}

#[derive(Debug, Serialize)]
struct Report {
    files: usize,
    total: usize,
    fails: usize,
    issues: Vec<Issue>,
}

struct Data {
    macro_names: serde_json::Value,
    needs: HashSet<String>,
}

fn load_json_file(path: &Path, label: &str) -> Result<Value, String> {
    let text = axis::read_doc(path).ok_or_else(|| format!("读 {label} 失败：{}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{label} 非法 JSON（{}）: {e}", path.display()))
}

fn load_data(root: &Path) -> Result<Data, String> {
    let names_path = root.join("tools").join("data").join("sep-macro-names.json");
    let macro_names = load_json_file(&names_path, "sep-macro-names.json")?;
    if !macro_names.is_object() {
        return Err(format!("{} 顶层应为对象", names_path.display()));
    }
    let v3_path = root.join("tools").join("data").join("mathjax3-macros.json");
    let v3 = load_json_file(&v3_path, "mathjax3-macros.json")?;
    let needs = v3
        .get("needs_expansion")
        .and_then(|x| x.as_array())
        .ok_or_else(|| format!("{} 缺 needs_expansion 数组", v3_path.display()))?
        .iter()
        .filter_map(|x| x.as_str().map(|s| s.to_string()))
        .collect();
    Ok(Data { macro_names, needs })
}

fn splitlines_with_pos(text: &str) -> Vec<(usize, String)> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '\n' {
            out.push((start, chars[start..i].iter().collect()));
            start = i + 1;
        }
        i += 1;
    }
    if start <= chars.len() {
        out.push((start, chars[start..].iter().collect()));
    }
    out
}

fn fence_ranges(text: &str) -> Vec<(usize, usize)> {
    let lines = splitlines_with_pos(text);
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let trimmed = lines[i].1.trim_start();
        let marker = if trimmed.starts_with("```") {
            Some("```")
        } else if trimmed.starts_with("~~~") {
            Some("~~~")
        } else {
            None
        };
        if let Some(marker) = marker {
            let start = lines[i].0;
            let mut j = i + 1;
            let mut end = None;
            while j < lines.len() {
                if lines[j].1.trim_start().starts_with(marker) {
                    end = Some(lines[j].0 + lines[j].1.chars().count());
                    break;
                }
                j += 1;
            }
            let stop = end.unwrap_or(text.chars().count());
            out.push((start, stop));
            i = if end.is_some() { j + 1 } else { lines.len() };
            continue;
        }
        i += 1;
    }
    out
}

fn in_ranges(pos: usize, ranges: &[(usize, usize)]) -> bool {
    ranges.iter().any(|(a, b)| *a <= pos && pos < *b)
}

fn math_spans(text: &str, fence: &[(usize, usize)]) -> Vec<(usize, usize, bool)> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut i = 0usize;
    let mut out = Vec::new();
    while i < n {
        if chars[i] == '\\' {
            i += 2;
            continue;
        }
        if chars[i] != '$' || in_ranges(i, fence) {
            i += 1;
            continue;
        }
        if i + 1 < n && chars[i + 1] == '$' {
            let mut close = None;
            let mut k = i + 2;
            while k + 1 < n {
                if chars[k] == '$' && chars[k + 1] == '$' {
                    close = Some(k);
                    break;
                }
                k += 1;
            }
            if let Some(close) = close {
                out.push((i, close + 2, true));
                i = close + 2;
            } else {
                i += 2;
            }
            continue;
        }
        let mut j = i + 1;
        while j < n {
            let cj = chars[j];
            if cj == '\\' {
                j += 2;
                continue;
            }
            if cj == '$' {
                break;
            }
            if cj == '\n' && j + 2 < n && chars[j + 1] == '\n' && chars[j + 2] == '\n' {
                break;
            }
            j += 1;
        }
        if j < n && chars[j] == '$' && j > i + 1 {
            out.push((i, j + 1, false));
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

fn text_ranges(span: &[char]) -> Vec<(usize, usize)> {
    let s: String = span.iter().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    while let Some(m) = TEXTCMD_RE.find_at(&s, i) {
        let start = s[..m.end()].chars().count() - 1;
        let mut depth = 0i32;
        let mut j = start;
        while j < span.len() {
            if span[j] == '\\' {
                j += 2;
                continue;
            }
            if span[j] == '{' {
                depth += 1;
            } else if span[j] == '}' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            j += 1;
        }
        out.push((start + 1, j));
        i = m.end();
    }
    out
}

fn mask_text_cmds(span: &[char]) -> Vec<char> {
    let mut chars = span.to_vec();
    for (a, b) in text_ranges(span) {
        for k in a..b.min(chars.len()) {
            chars[k] = '\x00';
        }
    }
    chars
}

fn check_file(root: &Path, path: &Path, rel: &str, data: &Data) -> Result<Vec<(usize, &'static str, String)>, String> {
    let text = axis::read_doc(path).ok_or_else(|| format!("读 {rel} 失败：{}", path.display()))?;
    let slug = path
        .file_stem()
        .map(|x| x.to_string_lossy().to_string())
        .unwrap_or_default()
        .split('.')
        .next()
        .unwrap_or("")
        .to_string();
    let _ = root;
    let sep_macros: HashSet<String> = data
        .macro_names
        .get(&slug)
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default();
    let fence = fence_ranges(&text);
    let chars: Vec<char> = text.chars().collect();
    let mut issues = Vec::new();
    for (start, end, disp) in math_spans(&text, &fence) {
        let body: Vec<char> = chars[start..end].to_vec();
        let inner: Vec<char> = if disp {
            if body.len() >= 4 {
                body[2..body.len() - 2].to_vec()
            } else {
                Vec::new()
            }
        } else if body.len() >= 2 {
            body[1..body.len() - 1].to_vec()
        } else {
            Vec::new()
        };
        let inner_s: String = inner.iter().collect();
        for c in MACRO_USE_RE.captures_iter(&inner_s) {
            let name = c.get(1).map(|x| x.as_str()).unwrap_or("");
            if sep_macros.contains(name) && data.needs.contains(name) {
                issues.push((start, "C1", format!("SEP 宏未展开：\\{name}")));
            }
        }
        if !disp {
            let head_space = inner.first().is_some_and(|c| c.is_whitespace());
            let tail_space = inner.last().is_some_and(|c| c.is_whitespace());
            if head_space || tail_space {
                let stripped_lead: String = inner_s.trim_start().to_string();
                let head_ok = stripped_lead.starts_with('\\') && inner.len() > 2;
                let r = inner_s.trim_end();
                let tail_ok = tail_space && r.ends_with('\\') && r.chars().count() > 1;
                if !(head_ok || tail_ok) {
                    let snippet: String = body.iter().take(40).collect();
                    issues.push((start, "C2", format!("行内定界符内侧空白：{snippet}")));
                }
            }
        }
        if INVIS_RE.is_match(&inner_s) {
            issues.push((start, "C3", "公式含不可见字符".to_string()));
        }
        let has_unescaped = |ch: char| -> bool {
            let mut prev = '\0';
            for c in inner.iter() {
                if c == &ch && prev != '\\' {
                    return true;
                }
                prev = *c;
            }
            false
        };
        if has_unescaped('%') {
            issues.push((start, "C4", "公式内未转义 %".to_string()));
        }
        if has_unescaped('#') {
            issues.push((start, "C4", "公式内未转义 #".to_string()));
        }
        let masked: String = mask_text_cmds(&inner).into_iter().collect();
        if CJK_RE.is_match(&masked) {
            let snippet: String = inner.iter().take(40).collect();
            issues.push((start, "C5", format!("公式文本命令外出现汉字：{snippet}")));
        }
        for m in ENGLISH_TEXT_RE.find_iter(&inner_s) {
            issues.push((
                start,
                "C8",
                format!("公式内英文连接语：{}", m.as_str().chars().take(40).collect::<String>()),
            ));
        }
        if !disp {
            let cmds = greek_cmds();
            let lone = cmds.iter().any(|c| inner_s == format!("\\{c}"));
            if lone {
                issues.push((start, "C10", "孤立希腊字母公式（ADR-0049：应转文字）".to_string()));
            }
        }
    }
    let covered: Vec<(usize, usize)> = math_spans(&text, &fence).into_iter().map(|(a, b, _)| (a, b)).collect();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '\\' {
            if i + 1 < chars.len() && chars[i + 1] == '(' && !in_ranges(i, &covered) && !in_ranges(i, &fence) {
                issues.push((i, "C9", "散文中的 \\(…\\)（应改 $…$）".to_string()));
            }
            i += 1;
            continue;
        }
        if chars[i] == '$' && !in_ranges(i, &covered) && !in_ranges(i, &fence) {
            let prev = if i > 0 { chars[i - 1] } else { '\0' };
            if prev != '\\' {
                issues.push((i, "C6", "正文裸 $（未配对）".to_string()));
            }
        }
        i += 1;
    }
    let mut k = 0usize;
    while k < chars.len() {
        if chars[k] == '$' {
            let prev = if k > 0 { chars[k - 1] } else { '\0' };
            let next = chars.get(k + 1).copied();
            if prev != '\\'
                && prev != '$'
                && next.is_some_and(|c| c.is_ascii_digit())
                && !in_ranges(k, &covered)
                && !in_ranges(k, &fence)
            {
                issues.push((k, "C7", "未转义货币 $（应写 \\$）".to_string()));
            }
        }
        k += 1;
    }
    let issues = issues
        .into_iter()
        .map(|(pos, code, msg)| {
            let line = chars[..pos.min(chars.len())].iter().filter(|c| **c == '\n').count() + 1;
            (line, code, msg)
        })
        .collect();
    Ok(issues)
}

fn read_dir_paths(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("读目录 {} 失败：{e}", dir.display()))? {
        names.push(entry.map_err(|e| format!("读目录 {} 失败：{e}", dir.display()))?.path());
    }
    names.sort();
    Ok(names)
}

fn iter_targets(root: &Path, paths: &[String], out: &mut Vec<PathBuf>) -> Result<(), String> {
    let explicit: Vec<&String> = paths.iter().filter(|p| !p.starts_with('-')).collect();
    if !explicit.is_empty() {
        for p in explicit {
            let path = Path::new(p);
            let full = if path.is_absolute() {
                path.to_path_buf()
            } else {
                root.join(path)
            };
            if !full.exists() {
                return Err(format!("目标路径不存在：{p}"));
            }
            if full.is_dir() {
                for n in read_dir_paths(&full)? {
                    if n.is_file() && n.extension().is_some_and(|x| x == "md") {
                        out.push(n);
                    }
                }
            } else if full.extension().is_some_and(|x| x == "md") {
                out.push(full);
            }
        }
        return Ok(());
    }
    let zh = root.join("zh");
    let entries = read_dir_paths(&zh)?;
    let mut letters: Vec<PathBuf> = entries
        .into_iter()
        .filter(|p| {
            p.is_dir()
                && p.file_name().is_some_and(|n| {
                    let s = n.to_string_lossy();
                    s.chars().count() == 1 && s.chars().all(|c| c.is_alphanumeric())
                })
        })
        .collect();
    letters.sort();
    for d in letters {
        for n in read_dir_paths(&d)? {
            if n.is_file() && n.extension().is_some_and(|x| x == "md") {
                out.push(n);
            }
        }
    }
    Ok(())
}

pub fn run(root: &Path, paths: &[String], strict: bool) -> Envelope {
    // 显式路径先于数据文件校验：路径不存在即输入错误。
    if let Some(p) = paths.iter().filter(|p| !p.starts_with('-')).find(|p| {
        let path = Path::new(p.as_str());
        let full = if path.is_absolute() {
            path.to_path_buf()
        } else {
            root.join(path)
        };
        !full.exists()
    }) {
        return Envelope::new("check.math-zh", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", format!("目标路径不存在：{p}"))]);
    }
    let data = match load_data(root) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.math-zh", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_DATA", err)]);
        }
    };
    let mut targets = Vec::new();
    if let Err(err) = iter_targets(root, paths, &mut targets) {
        return Envelope::new("check.math-zh", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error("E_INPUT", err)]);
    }
    if targets.is_empty() {
        return Envelope::new("check.math-zh", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "没有可检查的 Markdown 目标")]);
    }
    let mut hard: HashSet<&str> = ["C1", "C2", "C3", "C4", "C5", "C6", "C8"].into_iter().collect();
    if strict {
        hard.extend(["C7", "C9"]);
    }
    type FileScan = (String, Vec<(usize, &'static str, String)>);
    let mut chars_cache: Vec<FileScan> = Vec::new();
    let mut read_errors: Vec<String> = Vec::new();
    for p in &targets {
        let rel = p
            .strip_prefix(root)
            .map(|x| x.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| p.to_string_lossy().replace('\\', "/"));
        match check_file(root, p, &rel, &data) {
            Ok(issues) => chars_cache.push((rel, issues)),
            Err(err) => read_errors.push(err),
        }
    }
    if !read_errors.is_empty() {
        return Envelope::new("check.math-zh", EXIT_DATA_ERROR).with_errors(
            read_errors
                .into_iter()
                .map(|m| Diagnostic::error("E_READ", m))
                .collect(),
        );
    }
    let mut issues = Vec::new();
    let mut total = 0usize;
    let mut fails = 0usize;
    let mut files = 0usize;
    for (rel, file_issues) in chars_cache {
        if file_issues.is_empty() {
            continue;
        }
        files += 1;
        total += file_issues.len();
        fails += file_issues.iter().filter(|(_, code, _)| hard.contains(code)).count();
        for (line, code, msg) in file_issues {
            issues.push(Issue {
                path: rel.clone(),
                line,
                code,
                message: msg,
            });
        }
    }
    let report = Report {
        files,
        total,
        fails,
        issues,
    };
    let exit = if fails > 0 { EXIT_VIOLATION } else { EXIT_OK };
    let mut envelope =
        Envelope::new("check.math-zh", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_MATH_ZH", format!("{fails} 条公式硬错误"))]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// 073-A3.1：对齐 `test_check_math_zh.py` 的 C1–C10 规则码。
    fn codes(tag: &str, text: &str) -> Vec<&'static str> {
        let root = std::env::temp_dir().join(format!("sep-mathzh-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tools/data")).unwrap();
        // C1 需要 SEP 宏表：从仓库复制（Python 测试同样用真实 tools/data）。
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap_or(Path::new("."));
        for name in ["sep-macro-names.json", "mathjax3-macros.json"] {
            let src = repo.join("tools/data").join(name);
            if src.is_file() {
                let _ = fs::copy(&src, root.join("tools/data").join(name));
            }
        }
        // C1 的 SEP 宏表按词条 slug 取（`sep-macro-names.json` 的 `action` 键含 amp）。
        fs::write(root.join("action.md"), text).unwrap();
        let data = load_data(&root).expect("data");
        let out = check_file(&root, &root.join("action.md"), "action.md", &data)
            .expect("check")
            .into_iter()
            .map(|(_, rule, _)| rule)
            .collect();
        let _ = fs::remove_dir_all(&root);
        out
    }

    fn data_root(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-mathzh-data-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tools/data")).unwrap();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap_or(Path::new("."));
        for name in ["sep-macro-names.json", "mathjax3-macros.json"] {
            fs::copy(repo.join("tools/data").join(name), root.join("tools/data").join(name)).unwrap();
        }
        root
    }

    #[test]
    fn clean_ok() {
        assert!(codes("clean", "正文 $x+y$ 与 $$a=b$$ 均正常。\n").is_empty());
    }

    #[test]
    fn c1_sep_macro() {
        assert!(codes("c1", "公式 $\\amp$。\n").contains(&"C1"));
    }

    #[test]
    fn c4_percent_and_hash() {
        assert!(codes("c4p", "公式 $a % b$。\n").contains(&"C4"));
        assert!(codes("c4h", "公式 $a # b$。\n").contains(&"C4"));
    }

    #[test]
    fn c8_english_connector() {
        assert!(codes("c8", "公式 $\\text{and}$。\n").contains(&"C8"));
    }

    #[test]
    fn c9_prose_paren_math() {
        assert!(codes("c9", "正文 \\(x+y\\) 旧记法。\n").contains(&"C9"));
    }

    #[test]
    fn c10_isolated_greek() {
        assert!(codes("c10", "符号 $\\omega$。\n").contains(&"C10"));
    }

    #[test]
    fn c10_primed_composite_subscripted_upright_exempt() {
        assert!(!codes("c10p", "则 $\\omega'$ 取距 *ω* 最近的那个。\n").contains(&"C10"));
        assert!(!codes("c10c", "即若 $\\varphi \\in A$，则 $\\neg\\varphi$ 亦在。\n").contains(&"C10"));
        assert!(!codes("c10s", "第一条把 $\\alpha_1$ 换成 $\\mathsf{skip}$。\n").contains(&"C10"));
        assert!(!codes("c10u", "Δ 是 *IC* 融合算子。\n").contains(&"C10"));
    }

    #[test]
    fn c10_is_warn_level() {
        let root = std::env::temp_dir().join(format!("sep-mathzh-warn-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tools/data")).unwrap();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap_or(Path::new("."));
        for name in ["sep-macro-names.json", "mathjax3-macros.json"] {
            let src = repo.join("tools/data").join(name);
            if src.is_file() {
                let _ = fs::copy(&src, root.join("tools/data").join(name));
            }
        }
        fs::write(root.join("action.md"), "解释 $\\omega$ 与 *K* 之间。\n").unwrap();
        let env = run(&root, &["action.md".to_string()], false);
        assert_eq!(env.exit_code, EXIT_OK, "C10 是告警级，不得影响退出码");
        let issues = env.data["issues"].as_array().cloned().unwrap_or_default();
        assert!(issues.iter().any(|i| i["code"] == "C10"), "{issues:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn c2_inner_space() {
        assert!(codes("c2", "公式 $ x $。\n").contains(&"C2"));
    }

    #[test]
    fn c3_zero_width() {
        assert!(codes("c3", "公式 $a\u{200b}b$。\n").contains(&"C3"));
    }

    #[test]
    fn c5_chinese_in_math() {
        assert!(codes("c5", "公式 $中文$。\n").contains(&"C5"));
    }

    #[test]
    fn c6_unmatched_dollar() {
        assert!(codes("c6", "正文 $ 未配对。\n").contains(&"C6"));
    }

    #[test]
    fn c7_currency() {
        assert!(codes("c7", "价格 $150,000。\n").contains(&"C7"));
    }

    #[test]
    fn fenced_code_exempt() {
        assert!(codes("fence", "```\n$ x $\n```\n").is_empty());
    }

    #[test]
    fn missing_explicit_target_is_input_missing() {
        let root = data_root("missing-target");
        let env = run(&root, &["no-such.md".to_string()], false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_INPUT"), "{:?}", env.errors);
        let env = run(&root, &[], false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "无 zh 目录不得空集假绿");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_or_corrupt_data_is_data_error() {
        let root = std::env::temp_dir().join(format!("sep-mathzh-nodata-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let env = run(&root, &[], false);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_DATA"), "{:?}", env.errors);
        fs::create_dir_all(root.join("tools/data")).unwrap();
        fs::write(root.join("tools/data/sep-macro-names.json"), "{broken").unwrap();
        fs::write(root.join("tools/data/mathjax3-macros.json"), "{}").unwrap();
        let env = run(&root, &[], false);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        fs::write(root.join("tools/data/sep-macro-names.json"), "{}").unwrap();
        let env = run(&root, &[], false);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "缺 needs_expansion 不得静默关闭 C1");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn unreadable_doc_is_explicit_error() {
        let root = data_root("unreadable");
        let data = load_data(&root).expect("data");
        let res = check_file(&root, &root.join("gone.md"), "gone.md", &data);
        assert!(res.is_err(), "读失败必须显式报错：{res:?}");
        let _ = fs::remove_dir_all(&root);
    }
}
