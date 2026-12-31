//! `sep termbase render`／`check-md`：TBX 只读渲染两 MD（069 WP-03）。
//!
//! 模板 `baseline/termbase/{terms,persons}.tpl.md` 冻结静态骨架，
//! 数据行位置以 `@@ROW:<id>@@` 标记，按记录 id 回填。render 不读其它数据来源。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};

use super::tbx::{self, Kind, ParsedTbx, Record};

pub fn header_of(kind: Kind) -> String {
    format!(
        "<!-- generated from baseline/termbase/{}; do not edit -->",
        kind.file_name()
    )
}

fn md_path(root: &Path, kind: Kind) -> PathBuf {
    match kind {
        Kind::Terms => root.join("zh/shu-yu-biao.md"),
        Kind::Persons => root.join("zh/ren-ming-biao.md"),
        // quotations 不入两 MD（resolve_kind 已拒绝该 kind）。
        Kind::Quotations => PathBuf::new(),
    }
}

fn tpl_path(root: &Path, kind: Kind) -> PathBuf {
    let name = match kind {
        Kind::Terms => "terms.tpl.md",
        Kind::Persons => "persons.tpl.md",
        // quotations 不入两 MD（resolve_kind 已拒绝该 kind）。
        Kind::Quotations => "",
    };
    root.join("baseline/termbase").join(name)
}

#[allow(
    clippy::result_large_err,
    reason = "CLI 错误路径统一返回 Envelope（与顶层命令契约一致）；非热路径"
)]
fn resolve_kind(name: &str) -> Result<Kind, Envelope> {
    match name {
        "terms" => Ok(Kind::Terms),
        "persons" => Ok(Kind::Persons),
        other => Err(
            Envelope::new("termbase", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_KIND",
                format!("--kind 只接受 terms／persons，收到 {other}"),
            )]),
        ),
    }
}

fn dash(v: &str) -> &str {
    if v.is_empty() { "—" } else { v }
}

/// 表格单元格转义：与 extract.rs 同口径，竖线转 `\|`、换行折为空格，避免破坏 Markdown 表格列。
fn cell(v: &str) -> String {
    dash(v).replace('|', "\\|").replace(['\r', '\n'], " ")
}

fn term_row(r: &Record) -> String {
    format!(
        "| {} | {} | {} | {} | {} | {} |",
        cell(&r.key),
        cell(&r.source),
        cell(&r.target),
        cell(&r.first),
        cell(&r.source_ref),
        cell(&r.date)
    )
}

fn person_row(r: &Record) -> String {
    format!(
        "| {} | {} | {} | {} | {} | {} | {} | {} |",
        cell(&r.key),
        cell(&r.alias),
        cell(&r.target),
        cell(&r.nationality),
        cell(&r.life),
        cell(&r.first),
        cell(&r.source_ref),
        cell(&r.date)
    )
}

fn row_of(kind: Kind, r: &Record) -> String {
    if kind == Kind::Terms {
        term_row(r)
    } else {
        person_row(r)
    }
}

fn flush_section(
    kind: Kind,
    records: &[Record],
    section: &str,
    used: &mut std::collections::HashSet<String>,
    out: &mut String,
) {
    let mut rest: Vec<&Record> = records
        .iter()
        .filter(|r| r.section == section && !used.contains(&r.id))
        .collect();
    rest.sort_by(|a, b| a.order.cmp(&b.order).then(a.id.cmp(&b.id)));
    if rest.is_empty() {
        return;
    }
    // 追加行必须落在表格内部：模板在节末尾的最后一个 `@@ROW` 之后常带一个空行
    // （紧接着就是下一个 `## X`）。若直接 push，追加行会落到空行之后，
    // Markdown 就把它们当成新段落而不是表格行——全表 25 处分节都这样断掉
    // （2026-12-28 用户报告「术语表表格渲染错误」）。
    // 做法：先把尾部空行暂存，追加完再补回去。
    let mut trailing: Vec<String> = Vec::new();
    loop {
        let cut = match out.strip_suffix('\n') {
            Some(head) => match head.rfind('\n') {
                Some(p) => Some(p + 1),
                None => Some(0),
            },
            None => None,
        };
        let Some(cut) = cut else { break };
        let tail = out[cut..].trim_end_matches('\n');
        if !tail.trim().is_empty() {
            break;
        }
        trailing.push(tail.to_string());
        out.truncate(cut);
    }
    for r in rest {
        out.push_str(&row_of(kind, r));
        out.push('\n');
        used.insert(r.id.clone());
    }
    for t in trailing.iter().rev() {
        out.push_str(t);
        out.push('\n');
    }
}

fn marker_id(line: &str) -> Option<&str> {
    line.strip_prefix("@@ROW:")?.strip_suffix("@@")
}

/// 以冻结模板＋TBX 记录生成完整 MD 文本。
///
/// 模板逐行冻结：数据行位置写作 `@@ROW:<id>@@`，按记录 id 回填；
/// 模板未覆盖的新记录（新增／改名后新 id）按节追加到该节末尾。
/// 模板没有任何对应 `## <节名>` 的记录不得静默丢弃：返回错误供调用方报告。
pub fn render_text(kind: Kind, records: &[Record], template: &str) -> Result<String, String> {
    use std::collections::{BTreeMap, HashMap, HashSet};

    // 2026-12-30 P0-3：`deprecated` 条目**不进渲染表**。
    //
    // 语义依据：`termbase withdraw` 的注释即写明「未用撤回：置 deprecated 并保留原行」——
    // 「保留原行」指保留在 TBX 以备追溯，不是继续出现在供译审使用的登记册里。
    // b7 cap 复核撤回的 8 条（`welfare state`、`legal norms` 等）曾被渲染进
    // `zh/shu-yu-biao.md` 并参与 `check terms`，等于撤回没有生效。
    //
    // 2026-12-30 ADR-0144：过滤条件**只排 `deprecated`**，`isolate` 照常渲染。
    // `isolate`＝已裁定、译法已定、暂不启用；其译法与 `current` 同等可用，
    // 从登记册撤掉会让译审查不到该词，危害大于「出现一条未启用的登记」。
    //
    // 实现：构造 live 的 owned 副本，渲染与 `missing` 检查都只看它，
    // 否则被跳过的 deprecated 会被判成「模板未覆盖」而假红。
    let live: Vec<Record> = records.iter().filter(|r| r.status != "deprecated").cloned().collect();
    let by_id: HashMap<&str, &Record> = live.iter().map(|r| (r.id.as_str(), r)).collect();
    let mut used: HashSet<String> = HashSet::new();
    let mut out = String::new();
    let mut section = String::new();
    for line in template.split_inclusive('\n') {
        let s = line.trim_end_matches(['\n', '\r']).trim();
        if let Some(rest) = s.strip_prefix("## ") {
            if !section.is_empty() {
                flush_section(kind, &live, &section, &mut used, &mut out);
            }
            section = rest.trim().to_string();
            out.push_str(line);
            continue;
        }
        if let Some(id) = marker_id(s) {
            if let Some(r) = by_id.get(id) {
                out.push_str(&row_of(kind, r));
                out.push('\n');
                used.insert(id.to_string());
            }
            continue;
        }
        out.push_str(line);
    }
    if !section.is_empty() {
        flush_section(kind, &live, &section, &mut used, &mut out);
    }
    let mut missing: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for r in &live {
        if !used.contains(&r.id) {
            missing.entry(r.section.clone()).or_default().push(r.id.clone());
        }
    }
    if !missing.is_empty() {
        let detail = missing
            .iter()
            .map(|(sec, ids)| {
                let sample: Vec<&str> = ids.iter().take(3).map(String::as_str).collect();
                format!("## {sec}（{} 条，如 {}）", ids.len(), sample.join("、"))
            })
            .collect::<Vec<_>>()
            .join("；");
        return Err(format!("模板未覆盖以下节，拒绝静默丢弃记录：{detail}"));
    }
    Ok(out)
}

#[allow(
    clippy::result_large_err,
    reason = "CLI 错误路径统一返回 Envelope（与顶层命令契约一致）；非热路径"
)]
fn load(root: &Path, kind_name: &str) -> Result<(Kind, ParsedTbx), Envelope> {
    let kind = resolve_kind(kind_name)?;
    let path = root.join("baseline/termbase").join(kind.file_name());
    if !path.exists() {
        return Err(
            Envelope::new("termbase render", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_INPUT_MISSING",
                format!("输入缺失: {}", path.display()),
            )]),
        );
    }
    let parsed = tbx::parse(&path).map_err(|e| {
        Envelope::new("termbase render", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_PARSE", e)])
    })?;
    Ok((kind, parsed))
}

fn first_diff(a: &str, b: &str) -> usize {
    a.bytes()
        .zip(b.bytes())
        .position(|(x, y)| x != y)
        .unwrap_or_else(|| a.len().min(b.len()))
}

/// 以 UTF-8 字符边界安全截取 [start, end) 区间。
fn safe_slice(s: &str, start: usize, end: usize) -> &str {
    let mut a = start.min(s.len());
    while a > 0 && !s.is_char_boundary(a) {
        a -= 1;
    }
    let mut b = end.min(s.len());
    while b < s.len() && !s.is_char_boundary(b) {
        b += 1;
    }
    &s[a..b]
}

fn render_or_check(root: &Path, kind_name: &str, check: bool) -> Envelope {
    let (kind, parsed) = match load(root, kind_name) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let tpl = tpl_path(root, kind);
    let template = match fs::read_to_string(&tpl) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("termbase render", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_TPL",
                format!("模板缺失 {}: {e}", tpl.display()),
            )]);
        }
    };
    let text = match render_text(kind, &parsed.records, &template) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("termbase render", EXIT_VIOLATION)
                .with_errors(vec![Diagnostic::error("E_TPL_COVERAGE", e)]);
        }
    };
    let target = md_path(root, kind);
    let current = fs::read_to_string(&target).unwrap_or_default();
    if check {
        if text == current {
            return Envelope::new("termbase render", EXIT_OK).with_data(json!({
                "kind": kind_name,
                "target": target.display().to_string(),
                "up_to_date": true,
                "entries": parsed.records.len(),
            }));
        }
        let pos = first_diff(&text, &current);
        let start = pos.saturating_sub(40);
        let end = pos + 40;
        let a = safe_slice(&text, start, end);
        let b = safe_slice(&current, start, end);
        return Envelope::new("termbase render", EXIT_VIOLATION).with_errors(vec![Diagnostic::error(
            "E_NOT_UP_TO_DATE",
            format!("渲染结果与 {target:?} 不一致 @{pos} render={a:?} current={b:?}"),
        )]);
    }
    if let Err(e) = tbx::write_atomic(&target, &text) {
        return Envelope::new("termbase render", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_WRITE", format!("{}: {e}", target.display()))]);
    }
    Envelope::new("termbase render", EXIT_OK).with_data(json!({
        "kind": kind_name,
        "target": target.display().to_string(),
        "written": true,
        "entries": parsed.records.len(),
    }))
}

/// T023 `sep termbase render`：只读 TBX → 两 MD；`--check` 只比对不写。
pub fn run(root: &Path, kind_name: &str, check: bool) -> Envelope {
    render_or_check(root, kind_name, check)
}

/// T026 `sep termbase check-md`：缺头检测＋渲染是否与现文件一致。
pub fn check_md(root: &Path, kind_name: &str) -> Envelope {
    let kind = match resolve_kind(kind_name) {
        Ok(k) => k,
        Err(e) => return e,
    };
    let target = md_path(root, kind);
    let text = match fs::read_to_string(&target) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("termbase check-md", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_INPUT_MISSING",
                format!("{}: {e}", target.display()),
            )]);
        }
    };
    let want = header_of(kind);
    let mut errors = Vec::new();
    let head_has = text.lines().take(5).any(|l| l.trim() == want);
    if !head_has {
        errors.push(format!("缺生成头（前 5 行应含 {want:?}）"));
    }
    // 渲染一致性
    let (_, parsed) = match load(root, kind_name) {
        Ok(v) => v,
        Err(e) => return e,
    };
    let tpl = tpl_path(root, kind);
    if let Ok(template) = fs::read_to_string(&tpl) {
        match render_text(kind, &parsed.records, &template) {
            Ok(rendered) => {
                if rendered != text {
                    let pos = first_diff(&rendered, &text);
                    errors.push(format!("文件与 TBX 渲染不一致 @{pos}"));
                }
            }
            Err(e) => errors.push(e),
        }
    } else {
        errors.push(format!("模板缺失：{}", tpl.display()));
    }
    let code = if errors.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("termbase check-md", code)
        .with_errors(errors.iter().map(|e| Diagnostic::error("E_MD", e.clone())).collect())
        .with_data(json!({"kind": kind_name, "path": target.display().to_string()}))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(section: &str, order: usize, key: &str) -> Record {
        let mut r = Record::base(Kind::Terms, key, "", "译");
        r.section = section.to_string();
        r.order = order;
        r.date = "2026-12-01".to_string();
        r.source_ref = "ADR".to_string();
        r
    }

    #[test]
    fn renders_markers_by_id() {
        let a = rec("A", 1, "a");
        let b = rec("B", 2, "b");
        let tpl = format!("## A\n\n@@ROW:{}@@\n\n## B\n\n@@ROW:{}@@\n", a.id, b.id);
        let out = render_text(Kind::Terms, &[a.clone(), b.clone()], &tpl).expect("render");
        assert!(out.contains(&term_row(&a)));
        assert!(out.contains(&term_row(&b)));
        assert!(!out.contains("@@ROW:"));
    }

    #[test]
    fn appends_records_not_in_template_at_section_end() {
        let a = rec("A", 1, "a");
        let new = rec("A", 2, "z");
        let tpl = format!("## A\n\n@@ROW:{}@@\n\n## B\n", a.id);
        let out = render_text(Kind::Terms, &[a.clone(), new.clone()], &tpl).expect("render");
        let ia = out.find(&term_row(&a)).expect("a");
        let inew = out.find(&term_row(&new)).expect("new");
        let ib = out.find("## B").expect("b");
        assert!(ia < inew && inew < ib);
    }

    /// 回归（2026-12-28）：模板节末 `@@ROW` 之后带空行时，追加行不得落到空行之后，
    /// 否则 Markdown 表格断开、后续行退化为段落（术语表 25 处、人名表 4 处）。
    #[test]
    fn appended_rows_stay_inside_table() {
        let a = rec("A", 1, "a");
        let new = rec("A", 2, "z");
        let tpl = format!("## A\n\n@@ROW:{}@@\n\n## B\n", a.id);
        let out = render_text(Kind::Terms, &[a.clone(), new.clone()], &tpl).expect("render");
        let lines: Vec<&str> = out.lines().collect();
        let ia = lines.iter().position(|l| l.contains("| a |")).expect("a");
        assert_eq!(lines[ia + 1].trim(), term_row(&new), "{out}");
        // 追加行之后才允许空行（或直接进入下一节）
        assert!(
            lines[ia + 2].trim().is_empty() || lines[ia + 2].starts_with("## "),
            "{out}"
        );
        // 表内不出现「表格行、空行、表格行」的断表三行结构
        for w in lines.windows(3) {
            if w[0].starts_with('|') && w[1].trim().is_empty() {
                assert!(!w[2].starts_with('|'), "断表：{out}");
            }
        }
    }

    #[test]
    fn empty_cells_become_dash() {
        let r = rec("", 0, "k");
        let tpl = format!("@@ROW:{}@@\n", r.id);
        let out = render_text(Kind::Terms, &[r], &tpl).expect("render");
        assert_eq!(out, "| k | — | 译 | — | ADR | 2026-12-01 |\n");
    }

    /// P0-3 回归（2026-12-30）：`deprecated` 不进渲染表，且不被判成「模板未覆盖」。
    #[test]
    fn deprecated_rows_excluded_without_false_missing() {
        let a = rec("A", 1, "a");
        let mut dep = rec("A", 2, "old");
        dep.status = "deprecated".to_string();
        let tpl = format!("## A\n\n@@ROW:{}@@\n", a.id);
        let out = render_text(Kind::Terms, &[a.clone(), dep.clone()], &tpl).expect("render");
        assert!(out.contains(&term_row(&a)), "{out}");
        assert!(!out.contains(&term_row(&dep)), "deprecated 不应进渲染表：{out}");
        // deprecated 记录未被模板覆盖也不得报 missing
        assert!(!out.contains("@@ROW:"), "{out}");
    }

    /// ADR-0144 决策 1 回归（2026-12-30）：`isolate` 与 `current` 一样进渲染表。
    ///
    /// 理由：`isolate`＝已裁定、译法已定、暂不启用；译法与 `current` 同等可用，
    /// 从登记册撤掉会让译审查不到该词。只有 `deprecated`（旧译名弃用）才排除。
    #[test]
    fn isolate_rows_rendered_like_current() {
        let mut iso = rec("A", 1, "iso");
        iso.status = "isolate".to_string();
        let mut cur = rec("A", 2, "cur");
        cur.status = "current".to_string();
        let tpl = format!("## A\n\n@@ROW:{}@@\n\n@@ROW:{}@@\n", iso.id, cur.id);
        let out = render_text(Kind::Terms, &[iso.clone(), cur.clone()], &tpl).expect("render");
        assert!(out.contains(&term_row(&iso)), "isolate 须照常渲染：{out}");
        assert!(out.contains(&term_row(&cur)), "{out}");
    }

    // ---- K2 覆盖率补测（2026-12-27） ----

    fn k2_person(section: &str, order: usize, key: &str) -> Record {
        let mut r = Record::base(Kind::Persons, key, "", "译名");
        r.section = section.to_string();
        r.order = order;
        r.date = "2026-12-01".to_string();
        r.source_ref = "ADR".to_string();
        r.alias = "别名".to_string();
        r.nationality = "英".to_string();
        r.life = "1900-1980".to_string();
        r
    }

    #[test]
    fn k2_kind_helpers_and_misc() {
        assert!(header_of(Kind::Terms).contains("terms.tbx"));
        assert!(header_of(Kind::Persons).contains("persons.tbx"));
        assert!(matches!(resolve_kind("terms").unwrap(), Kind::Terms));
        assert!(matches!(resolve_kind("persons").unwrap(), Kind::Persons));
        assert!(resolve_kind("bogus").is_err());
        assert_eq!(dash(""), "—");
        assert_eq!(dash("x"), "x");
        assert_eq!(marker_id("@@ROW:abc@@"), Some("abc"));
        assert_eq!(marker_id("plain"), None);
        assert_eq!(first_diff("abc", "abd"), 2);
        assert_eq!(first_diff("ab", "abcd"), 2);
        assert_eq!(safe_slice("中文abc", 1, 4), "中文");
        assert_eq!(safe_slice("abc", 0, 99), "abc");
    }

    #[test]
    fn k2_render_text_persons_rows() {
        let p = k2_person("P", 1, "p1");
        let tpl = format!("## P\n\n@@ROW:{}@@\n", p.id);
        let out = render_text(Kind::Persons, &[p], &tpl).expect("render");
        assert!(
            out.contains("| p1 | 别名 | 译名 | 英 | 1900-1980 | — | ADR | 2026-12-01 |"),
            "{out}"
        );
    }

    #[test]
    fn k2_render_and_check_md_flow() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-render-k2-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("baseline/termbase")).unwrap();
        let recs = vec![rec("A", 1, "a"), rec("B", 2, "b")];
        let counts = tbx::counts(&recs);
        let tbx_text = tbx::serialize(Kind::Terms, &recs, &counts);
        fs::write(root.join("baseline/termbase/terms.tbx"), tbx_text).unwrap();
        let tpl = format!(
            "{}\n## A\n\n@@ROW:{}@@\n\n## B\n\n@@ROW:{}@@\n",
            header_of(Kind::Terms),
            recs[0].id,
            recs[1].id
        );
        fs::write(root.join("baseline/termbase/terms.tpl.md"), &tpl).unwrap();
        let env = run(&root, "terms", false);
        assert_eq!(env.exit_code, EXIT_OK, "{env:?}");
        assert_eq!(env.data["written"], json!(true));
        let env = run(&root, "terms", true);
        assert_eq!(env.exit_code, EXIT_OK, "{env:?}");
        assert_eq!(env.data["up_to_date"], json!(true));
        let env = check_md(&root, "terms");
        assert_eq!(env.exit_code, EXIT_OK, "{env:?}");
        let md = root.join("zh/shu-yu-biao.md");
        let mut cur = fs::read_to_string(&md).unwrap();
        cur.push_str("extra");
        fs::write(&md, &cur).unwrap();
        let env = run(&root, "terms", true);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert!(
            env.errors.iter().any(|e| e.code == "E_NOT_UP_TO_DATE"),
            "{:?}",
            env.errors
        );
        let env = check_md(&root, "terms");
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let nohead = cur.replacen(&header_of(Kind::Terms), "", 1);
        fs::write(&md, &nohead).unwrap();
        let env = check_md(&root, "terms");
        assert!(
            env.errors.iter().any(|e| e.message.contains("缺生成头")),
            "{:?}",
            env.errors
        );
        fs::remove_file(root.join("baseline/termbase/terms.tpl.md")).unwrap();
        let env = check_md(&root, "terms");
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let env = run(&root, "terms", false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        fs::remove_file(&md).unwrap();
        let env = check_md(&root, "terms");
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        let env = run(&root, "bogus", true);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn render_text_rejects_uncovered_section_instead_of_dropping() {
        let p = k2_person("#", 1, "z");
        let err = render_text(Kind::Persons, std::slice::from_ref(&p), "## A\n\n").expect_err("未覆盖节必须报错");
        assert!(
            err.contains("未覆盖") && err.contains('#') && err.contains(&p.id),
            "{err}"
        );
    }

    #[test]
    fn check_md_and_render_flag_uncovered_section() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-render-c24-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("baseline/termbase")).expect("termbase dir");
        let p = k2_person("#", 1, "z");
        let recs = vec![p];
        let counts = tbx::counts(&recs);
        fs::write(
            root.join("baseline/termbase/persons.tbx"),
            tbx::serialize(Kind::Persons, &recs, &counts),
        )
        .expect("write tbx");
        let tpl_text = format!("{}\n## A\n\n", header_of(Kind::Persons));
        fs::write(root.join("baseline/termbase/persons.tpl.md"), &tpl_text).expect("write tpl");
        fs::create_dir_all(root.join("zh")).expect("zh dir");
        // 目标文件恰为旧实现静默丢行后的渲染结果：旧 check-md 会假绿。
        fs::write(root.join("zh/ren-ming-biao.md"), &tpl_text).expect("write md");
        let env = check_md(&root, "persons");
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{env:?}");
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_MD" && e.message.contains("未覆盖")),
            "{:?}",
            env.errors
        );
        let env = run(&root, "persons", false);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{env:?}");
        assert!(
            env.errors.iter().any(|e| e.code == "E_TPL_COVERAGE"),
            "{:?}",
            env.errors
        );
        let _ = fs::remove_dir_all(&root);
    }
}
