//! 登记册 A–Z 分节重排（自 `tools/registry_azsort.py` 迁移，T068／specs/008）。
//!
//! 纪律：行内容零改写（只重排行序、插入字母节标题）；守恒门=数据行多重集相等，
//! 残余≠0 拒绝写回；幂等（`<!-- az-sort:v1 -->` 标记）；默认干跑，`--apply` 才写；
//! 默认要求文件与 git HEAD 一致，`--allow-dirty` 放行。

use crate::termbase::fold::{bucket_of, fold_nfd};
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use unicode_casefold::UnicodeCaseFold;

const MARKER: &str = "<!-- az-sort:v1 -->";
const TERM_FILE: &str = "zh/shu-yu-biao.md";
const PERSON_FILE: &str = "zh/ren-ming-biao.md";

static DATE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap());
static LETTER_HEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^## ([A-Z#])$").unwrap());

const PERSON_DOC_PREFIXES: [&str; 3] = ["## 伊斯兰阿拉伯人物", "## 登记格式说明", "## 待裁定"];

const TERM_HEADER: [&str; 2] = [
    "| 键 | 原文 | 译法 | 首现（slug 或书目） | 依据 | 裁定日期 |",
    "| --- | --- | --- | --- | --- | --- |",
];
const PERSON_HEADER: [&str; 2] = [
    "| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现（slug 或书目） | 依据 | 裁定日期 |",
    "| --- | --- | --- | --- | --- | --- | --- | --- |",
];

const TERM_LEGEND: [&str; 8] = [
    "# 译者说明：术语对照表",
    "",
    "> 本文件为 SEP-CN 全库**术语**译名登记的单一事实源（宪法 III）。规则：新术语先登记、后使用；三校步骤校验正文用词与本表一致。",
    ">",
    "> **排序体例**：全表按词条首字母 A–Z 分节；分节键=首列键剥离前置装饰符（《》、引号、括号、ʿ/ʾ 等）与变音符后的首个拉丁字母，非拉丁字母（希腊/阿拉伯/汉字）或数字起首归末节 `#`；节内按折叠键排序，同键行保持原相对次序。",
    ">",
    "> **列序**：键 ｜ 原文 ｜ 译法 ｜ 首现（slug 或书目）｜ 依据 ｜ 裁定日期。依据档位见 ADR-0012（知网系权威源 → 权威译本 → 学界惯例；禁维基）。",
    MARKER,
];

const PERSON_ORDER_NOTE: &str = "> **排序体例**：全表按人名首字母 A–Z 分节；分节键=首列键剥离前置装饰符与变音符后的首个拉丁字母，非拉丁字母或数字起首归末节 `#`；节内按折叠键排序，同键行保持原相对次序。ADR-0013 伊斯兰阿拉伯人名体例不变，其词条已并入同一 A–Z 索引（体例注见文末）。";

const HEADER_WORDS: [&str; 17] = [
    "原文",
    "译法",
    "首现",
    "依据",
    "裁定日期",
    "人名",
    "文献",
    "条目",
    "term",
    "原文形态",
    "通行中文",
    "键",
    "出处",
    "日期",
    "英语",
    "中文",
    "术语",
];

fn split_row(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|c| c.trim().to_string())
        .collect()
}

fn is_data_row(cells: &[String]) -> bool {
    let Some(first) = cells.first() else {
        return false;
    };
    cells.len() >= 2
        && !first.is_empty()
        && !HEADER_WORDS.iter().any(|w| w.case_fold().eq(first.case_fold()))
        && !first.chars().all(|c| matches!(c, ':' | '-' | '—' | ' '))
}

fn is_registration(cells: &[String]) -> bool {
    if is_data_row(cells) {
        return true;
    }
    cells.len() >= 4 && cells.last().is_some_and(|last| DATE_RE.is_match(last))
}

fn is_dropped_header(line: &str) -> bool {
    let cells = split_row(line);
    if cells.is_empty() {
        return false;
    }
    let nonempty: Vec<&String> = cells.iter().filter(|c| !c.is_empty()).collect();
    if nonempty
        .iter()
        .all(|c| c.chars().all(|x| matches!(x, ':' | '-' | '—' | ' ')))
    {
        return true;
    }
    let first_fold: String = cells[0].case_fold().collect();
    HEADER_WORDS.iter().any(|w| w.case_fold().eq(first_fold.chars()))
        && !cells.last().is_some_and(|last| DATE_RE.is_match(last))
}

struct Row {
    line: String,
    key: String,
    idx: usize,
}

struct Doc {
    lines: Vec<String>,
}

struct Scan {
    header: Vec<String>,
    rows: Vec<Row>,
    docs: Vec<Doc>,
}

fn scan(lines: &[String]) -> Result<Scan, String> {
    let mut header = Vec::new();
    let mut rows: Vec<Row> = Vec::new();
    let mut docs: Vec<Doc> = Vec::new();
    let mut fence = false;
    let mut doc: Option<Doc> = None;
    for (idx, line) in lines.iter().enumerate() {
        let s = line.trim_end_matches('\n');
        if s.trim_start().starts_with("```") {
            if doc.is_none() && !rows.is_empty() {
                return Err(format!(
                    "未识别的代码围栏（表格区后无法定位）：{}",
                    s.chars().take(80).collect::<String>()
                ));
            }
            fence = !fence;
            if let Some(d) = doc.as_mut() {
                d.lines.push(line.clone());
            } else if rows.is_empty() {
                header.push(line.clone());
            }
            continue;
        }
        if fence {
            if let Some(d) = doc.as_mut() {
                d.lines.push(line.clone());
            } else if rows.is_empty() {
                header.push(line.clone());
            } else {
                return Err(format!(
                    "未识别的代码围栏内容（表格区后无法定位）：{}",
                    s.chars().take(80).collect::<String>()
                ));
            }
            continue;
        }
        if doc.is_some() {
            let ends_doc = s.starts_with("## ") && !PERSON_DOC_PREFIXES.iter().any(|p| s.starts_with(p));
            if ends_doc {
                docs.push(doc.take().expect("doc"));
            } else if s.starts_with('|') && is_registration(&split_row(s)) {
                rows.push(Row {
                    line: line.clone(),
                    key: split_row(s)[0].clone(),
                    idx,
                });
                continue;
            } else if s.starts_with('|') && is_dropped_header(s) {
                continue;
            } else {
                doc.as_mut().expect("doc").lines.push(line.clone());
                continue;
            }
        }
        if s.starts_with("## ") && PERSON_DOC_PREFIXES.iter().any(|p| s.starts_with(p)) {
            doc = Some(Doc {
                lines: vec![line.clone()],
            });
            continue;
        }
        if TERM_HEADER.contains(&s.trim()) || PERSON_HEADER.contains(&s.trim()) {
            continue;
        }
        if s.starts_with('|') {
            let cells = split_row(s);
            if is_registration(&cells) {
                rows.push(Row {
                    line: line.clone(),
                    key: cells[0].clone(),
                    idx,
                });
            } else if !is_dropped_header(s) {
                return Err(format!(
                    "未识别的表格行（既不属数据也不属历史表头）：{}",
                    s.chars().take(80).collect::<String>()
                ));
            }
        } else if LETTER_HEAD_RE.is_match(s) {
            // 旧字母节标题一律丢弃，由 render 统一重生成。
        } else if rows.is_empty() {
            header.push(line.clone());
        } else if s.trim().is_empty() {
            // 版式空行由 render 统一重排。
        } else {
            return Err(format!(
                "未识别的正文行（位于表格区后，拒绝静默丢弃）：{}",
                s.chars().take(80).collect::<String>()
            ));
        }
    }
    if let Some(d) = doc {
        docs.push(d);
    }
    Ok(Scan { header, rows, docs })
}

fn render(header: &[String], rows: &[Row], docs: &[Doc], person: bool) -> (String, Vec<(char, usize)>) {
    let mut buckets: HashMap<char, Vec<&Row>> = HashMap::new();
    for r in rows {
        buckets.entry(bucket_of(&r.key)).or_default().push(r);
    }
    for v in buckets.values_mut() {
        v.sort_by_key(|r| (fold_nfd(&r.key), r.idx));
    }
    let mut out: Vec<String> = header.to_vec();
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    out.push(String::new());
    let mut order: Vec<char> = ('A'..='Z').collect();
    order.push('#');
    let mut hist = Vec::new();
    for b in order {
        let Some(rows) = buckets.get(&b) else {
            continue;
        };
        hist.push((b, rows.len()));
        out.push(format!("## {b}"));
        out.push(String::new());
        let hdr = if person {
            PERSON_HEADER.as_slice()
        } else {
            TERM_HEADER.as_slice()
        };
        out.extend(hdr.iter().map(|s| s.to_string()));
        out.extend(rows.iter().map(|r| r.line.clone()));
        out.push(String::new());
    }
    for d in docs {
        out.extend(d.lines.iter().cloned());
        while out.last().is_some_and(|l| l.trim().is_empty()) {
            out.pop();
        }
        out.push(String::new());
    }
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    let body = out
        .iter()
        .map(|x| x.trim_end_matches('\n').to_string())
        .collect::<Vec<_>>()
        .join("\n");
    (format!("{body}\n"), hist)
}

fn git_clean(root: &Path, rel: &str) -> bool {
    std::process::Command::new("git")
        .arg("diff")
        .arg("--quiet")
        .arg("HEAD")
        .arg("--")
        .arg(rel)
        .current_dir(root)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn rel_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| path.to_string_lossy().to_string())
}

#[derive(Debug)]
struct Processed {
    path: String,
    rows_before: usize,
    rows_after: usize,
    residual: usize,
    buckets: Value,
    status: &'static str,
}

fn process(root: &Path, path: &Path, allow_dirty: bool, apply: bool) -> Result<Processed, String> {
    let text_before = std::fs::read_to_string(path).map_err(|e| format!("读 {} 失败: {e}", path.display()))?;
    let lines: Vec<String> = text_before.split_inclusive('\n').map(str::to_string).collect();
    let mut scanned = scan(&lines)?;
    let is_person = path
        .file_name()
        .is_some_and(|n| n.to_string_lossy() == "ren-ming-biao.md");
    if is_person {
        if !text_before.contains(MARKER)
            && !scanned.header.iter().any(|l| l.contains("排序体例"))
            && let Some(pos) = scanned.header.iter().rposition(|l| l.starts_with('>'))
        {
            scanned.header.insert(pos + 1, ">".to_string());
            scanned.header.insert(pos + 2, format!("{PERSON_ORDER_NOTE}\n"));
        }
        if !scanned.header.join("").contains(MARKER) {
            scanned.header.push(format!("{MARKER}\n"));
        }
    } else if !text_before.contains(MARKER) {
        scanned.header = TERM_LEGEND.iter().map(|l| format!("{l}\n")).collect();
    }
    let (content, hist) = render(&scanned.header, &scanned.rows, &scanned.docs, is_person);
    let new_lines: Vec<String> = content.split_inclusive('\n').map(str::to_string).collect();
    let rescanned = scan(&new_lines)?;
    let mut before: HashMap<&str, i64> = HashMap::new();
    for r in &scanned.rows {
        *before.entry(r.line.as_str()).or_insert(0) += 1;
    }
    let mut after: HashMap<&str, i64> = HashMap::new();
    for r in &rescanned.rows {
        *after.entry(r.line.as_str()).or_insert(0) += 1;
    }
    let mut residual = 0i64;
    for (line, n) in &before {
        let d = n - after.get(line).copied().unwrap_or(0);
        if d > 0 {
            residual += d;
        }
    }
    for (line, n) in &after {
        let d = n - before.get(line).copied().unwrap_or(0);
        if d > 0 {
            residual += d;
        }
    }
    let rel = rel_path(root, path);
    let buckets: Value = hist
        .iter()
        .map(|(b, n)| (b.to_string(), json!(n)))
        .collect::<serde_json::Map<String, Value>>()
        .into();
    let status = if residual != 0 {
        "refused-residual"
    } else if !allow_dirty && !git_clean(root, &rel) {
        "refused-dirty"
    } else if !apply {
        "dry-run"
    } else if content == text_before {
        "idempotent"
    } else if rel == TERM_FILE || rel == PERSON_FILE {
        return Err(format!(
            "登记册视图 {rel} 由 baseline/termbase/*.tbx 渲染，禁止旧路径直写；请改 TBX 后运行 sep termbase render"
        ));
    } else {
        crate::atomic_file::write_atomic_str(path, &content).map_err(|e| format!("写 {} 失败: {e}", path.display()))?;
        "applied"
    };
    Ok(Processed {
        path: rel,
        rows_before: scanned.rows.len(),
        rows_after: rescanned.rows.len(),
        residual: residual as usize,
        buckets,
        status,
    })
}

pub fn run(root: &Path, paths: &[String], apply: bool, allow_dirty: bool) -> Envelope {
    let targets: Vec<PathBuf> = if paths.is_empty() {
        [TERM_FILE, PERSON_FILE]
            .iter()
            .map(|p| root.join(p))
            .filter(|p| p.is_file())
            .collect()
    } else {
        paths
            .iter()
            .map(|p| {
                let pb = PathBuf::from(p);
                if pb.is_absolute() { pb } else { root.join(pb) }
            })
            .collect()
    };
    let mut results = Vec::new();
    let mut failed = 0usize;
    for path in &targets {
        match process(root, path, allow_dirty, apply) {
            Ok(p) => {
                if p.status.starts_with("refused") {
                    failed += 1;
                }
                results.push(json!({
                    "path": p.path,
                    "rows_before": p.rows_before,
                    "rows_after": p.rows_after,
                    "residual": p.residual,
                    "buckets": p.buckets,
                    "status": p.status,
                }));
            }
            Err(err) => {
                failed += 1;
                results.push(json!({"path": rel_path(root, path), "error": err}));
            }
        }
    }
    let code = if failed > 0 { EXIT_VIOLATION } else { EXIT_OK };
    let mut env = Envelope::new("registry.azsort", code).with_data(json!({
        "apply": apply,
        "allow_dirty": allow_dirty,
        "files": results,
    }));
    if failed > 0 {
        env = env.with_errors(vec![Diagnostic::error(
            "E_AZSORT",
            format!("{failed} 个文件未写回（守恒或工作区前置门未过）"),
        )]);
    }
    env
}

#[cfg(test)]
mod tests {
    use super::*;

    const TITLE: &str = "# 译者说明：术语对照表\n";
    const ROWS_A: [&str; 2] = [
        "| Aardvark | — | 土豚 | entry-a | 说明；凭证 2026-11-01 | 2026-11-01 |\n",
        "| Abacus | — | 算盘 | entry-ab | 说明；凭证 2026-11-02 | 2026-11-02 |\n",
    ];
    const ROWS_B: [&str; 1] = ["| Bacon | — | 培根 | entry-b | 说明；凭证 2026-11-03 | 2026-11-03 |\n"];

    fn render_text(lines: &[String]) -> String {
        let scanned = scan(lines).unwrap();
        let (out, _) = render(&scanned.header, &scanned.rows, &scanned.docs, false);
        out
    }

    fn sample_lines(b_first: bool) -> Vec<String> {
        let mut out: Vec<String>;
        if b_first {
            out = vec![TITLE.into(), "\n".into(), "## B\n".into(), "\n".into()];
            out.extend(ROWS_B.iter().map(|s| s.to_string()));
            out.push("\n".into());
            out.push("## A\n".into());
            out.push("\n".into());
            out.extend(ROWS_A.iter().map(|s| s.to_string()));
        } else {
            out = vec![TITLE.into(), "\n".into(), "## A\n".into(), "\n".into()];
            out.extend(ROWS_A.iter().map(|s| s.to_string()));
            out.push("\n".into());
            out.push("## B\n".into());
            out.push("\n".into());
            out.extend(ROWS_B.iter().map(|s| s.to_string()));
        }
        out
    }

    #[test]
    fn split_row_trims_pipes() {
        assert_eq!(split_row("| a | b |"), vec!["a", "b"]);
    }

    #[test]
    fn header_and_separator_classification() {
        assert!(is_dropped_header("| --- | :---: |"));
        assert!(is_dropped_header("| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |"));
        assert!(!is_dropped_header("| 键 | 原文 | 译法 | 首现 | 依据 | 2026-01-01 |"));
        assert!(is_registration(&split_row(
            "| 键 | 原文 | 译法 | 首现 | 依据 | 2026-01-01 |"
        )));
    }

    #[test]
    fn first_letter_header_before_rows_not_duplicated() {
        let out = render_text(&sample_lines(false));
        assert_eq!(out.matches("\n## A\n").count(), 1, "{out}");
        assert_eq!(out.matches("\n## B\n").count(), 1, "{out}");
    }

    #[test]
    fn letter_header_render_idempotent() {
        let once = render_text(&sample_lines(false));
        let twice_lines: Vec<String> = once.split_inclusive('\n').map(str::to_string).collect();
        let twice = render_text(&twice_lines);
        assert_eq!(once, twice);
    }

    #[test]
    fn rows_conserved_in_reorder() {
        let out = render_text(&sample_lines(true));
        for row in ROWS_A.iter().chain(ROWS_B.iter()) {
            assert!(out.contains(row), "缺行 {row}");
        }
        let data: Vec<&str> = out
            .split_inclusive('\n')
            .map(|l| l.trim_end_matches('\n'))
            .filter(|l| l.starts_with('|') && !TERM_HEADER.contains(l) && !PERSON_HEADER.contains(l))
            .collect();
        assert_eq!(data.len(), 3, "{out}");
        assert_eq!(out.matches(TERM_HEADER[0]).count(), 2, "{out}");
        assert_eq!(out.matches(TERM_HEADER[1]).count(), 2, "{out}");
    }

    #[test]
    fn canonical_registry_view_apply_is_refused() {
        let root = std::env::temp_dir().join(format!("azsort-refuse-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("zh")).unwrap();
        let path = root.join(TERM_FILE);
        let before: String = sample_lines(true).concat();
        std::fs::write(&path, &before).unwrap();
        let err = process(&root, &path, true, true).expect_err("canonical 视图须拒绝直写");
        assert!(err.contains("禁止旧路径直写"), "{err}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before, "拒绝后文件须保持原样");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn explicit_path_only_one_file() {
        let path = std::env::temp_dir().join(format!("azsort-explicit-{}.md", std::process::id()));
        let content = format!("{TITLE}\n## A\n\n{}", ROWS_A.concat());
        std::fs::write(&path, content).unwrap();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let env = run(repo, &[path.to_str().unwrap().to_string()], false, true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let files = env.data["files"].as_array().unwrap();
        assert_eq!(files.len(), 1);
        let out_path = files[0]["path"].as_str().unwrap();
        assert!(
            out_path.ends_with(path.file_name().unwrap().to_str().unwrap()),
            "{out_path}"
        );
        assert!(!out_path.contains(TERM_FILE), "{out_path}");
        assert!(!out_path.contains(PERSON_FILE), "{out_path}");
        assert_eq!(files[0]["status"], "dry-run");
        assert_eq!(files[0]["rows_before"], 2);
        assert_eq!(files[0]["rows_after"], 2);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn git_clean_spawn_failure_is_fail_closed() {
        let missing = std::env::temp_dir().join(format!("azsort-no-such-dir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&missing);
        assert!(
            !git_clean(&missing, "zh/shu-yu-biao.md"),
            "git 无法启动时必须 fail-closed，不得放行写回"
        );
    }

    #[test]
    fn unrecognized_line_after_rows_is_error_not_silently_dropped() {
        let mut lines: Vec<String> = vec![TITLE.into(), "## A\n".into(), "\n".into()];
        lines.extend(ROWS_A.iter().map(|s| s.to_string()));
        lines.push("这是一行既非表格也非字母节的正文，必须报错而不是被丢弃。\n".into());
        let err = scan(&lines).err().expect("未识别行应报错");
        assert!(err.contains("未识别"), "{err}");
    }

    #[test]
    fn fenced_block_after_rows_is_error_not_dropped() {
        let mut lines: Vec<String> = vec![TITLE.into(), "## A\n".into(), "\n".into()];
        lines.extend(ROWS_A.iter().map(|s| s.to_string()));
        lines.extend(["```\n".into(), "说明\n".into(), "```\n".into()]);
        let err = scan(&lines).err().expect("围栏内容应报错");
        assert!(err.contains("未识别"), "{err}");
    }
}
