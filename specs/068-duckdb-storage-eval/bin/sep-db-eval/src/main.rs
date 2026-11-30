#![forbid(unsafe_code)]

//! SEP-CN DuckDB 2.0.1 存储评估试点。
//!
//! 设计边界：
//! - 只读项目事实源，只写 `state/duckdb-eval/`（数据库、Parquet 导出）与
//!   `specs/068-duckdb-storage-eval/results/`（试点摘要）。
//! - 所有外部数据值经 Appender 或预处理语句写入，不做 SQL 字符串拼接。
//! - 本 crate 禁止 unsafe；DuckDB C++ 引擎经 duckdb-rs 的安全 API 调用。

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use duckdb::{params, Connection};
use serde_json::{json, Map, Value};

type AnyResult<T> = Result<T, Box<dyn Error>>;

fn main() -> AnyResult<()> {
    let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = crate_dir
        .ancestors()
        .nth(4)
        .ok_or("cannot locate repository root")?
        .to_path_buf();
    let state_dir = root.join("state").join("duckdb-eval");
    let results_dir = root
        .join("specs")
        .join("068-duckdb-storage-eval")
        .join("results");
    fs::create_dir_all(&state_dir)?;
    fs::create_dir_all(&results_dir)?;

    let db_path = state_dir.join("sep_cn_eval.duckdb");
    if db_path.exists() {
        fs::remove_file(&db_path)?;
    }
    let conn = Connection::open(&db_path)?;

    let mut stats = Map::new();
    let total_start = Instant::now();

    let t = Instant::now();
    create_schema(&conn)?;
    stats.insert("schema_ms".into(), json!(t.elapsed().as_millis()));

    let t = Instant::now();
    load_entries(&conn, &root)?;
    stats.insert("entries_ms".into(), json!(t.elapsed().as_millis()));

    let t = Instant::now();
    load_catalog(&conn, &root)?;
    stats.insert("catalog_ms".into(), json!(t.elapsed().as_millis()));

    let t = Instant::now();
    load_tasks(&conn, &root)?;
    stats.insert("tasks_ms".into(), json!(t.elapsed().as_millis()));

    let t = Instant::now();
    load_journal(&conn, &root)?;
    stats.insert("journal_ms".into(), json!(t.elapsed().as_millis()));

    let t = Instant::now();
    load_registers(&conn, &root)?;
    stats.insert("registers_ms".into(), json!(t.elapsed().as_millis()));

    let t = Instant::now();
    load_article_ledger(&conn, &root)?;
    stats.insert("article_ledger_ms".into(), json!(t.elapsed().as_millis()));

    let t = Instant::now();
    load_assembly_patches(&conn, &root)?;
    stats.insert("assembly_patches_ms".into(), json!(t.elapsed().as_millis()));

    let t = Instant::now();
    load_term_queries(&conn, &root)?;
    stats.insert("term_queries_ms".into(), json!(t.elapsed().as_millis()));

    let t = Instant::now();
    load_divergences(&conn, &root)?;
    stats.insert("divergences_ms".into(), json!(t.elapsed().as_millis()));

    let t = Instant::now();
    load_rules(&conn, &root)?;
    stats.insert("rules_ms".into(), json!(t.elapsed().as_millis()));

    let checks = run_checks(&conn)?;

    let t = Instant::now();
    let export = export_database(&conn, &state_dir)?;
    stats.insert("export_ms".into(), json!(t.elapsed().as_millis()));

    let db_bytes = fs::metadata(&db_path)?.len();
    let generated_at: String =
        conn.query_row("SELECT strftime(now(), '%Y-%m-%dT%H:%M:%SZ')", [], |r| r.get(0))?;
    let version: String = conn.query_row("SELECT version()", [], |r| r.get(0))?;
    let storage = database_tags(&conn)?;

    let summary = json!({
        "schema": "sep-cn-duckdb-eval/1",
        "generated_at": generated_at,
        "root": root.to_string_lossy().replace('\\', "/"),
        "duckdb_version": version,
        "storage_tags": storage,
        "db_bytes": db_bytes,
        "db_human": human_bytes(db_bytes),
        "total_ms": total_start.elapsed().as_millis(),
        "phase_ms": Value::Object(stats),
        "checks": checks,
        "export": export,
    });

    let out_path = results_dir.join("pilot-summary.json");
    fs::write(&out_path, serde_json::to_string_pretty(&summary)? + "\n")?;
    println!("{}", serde_json::to_string_pretty(&summary)?);
    eprintln!("[sep-db-eval] summary written to {}", out_path.display());
    Ok(())
}

fn create_schema(conn: &Connection) -> AnyResult<()> {
    conn.execute_batch(
        r#"
CREATE TABLE entry(
    slug VARCHAR PRIMARY KEY,
    title VARCHAR,
    source_url VARCHAR,
    fetched_at VARCHAR,
    zh_doc VARCHAR,
    archive_edition VARCHAR,
    in_article_markers BOOLEAN,
    first_published VARCHAR,
    substantive_revision VARCHAR,
    latest_edition VARCHAR,
    latest_change_type VARCHAR,
    pending_change_type VARCHAR,
    missing_json VARCHAR
);
CREATE TABLE entry_author(
    slug VARCHAR,
    ord INTEGER,
    author_name VARCHAR,
    PRIMARY KEY(slug, ord)
);
CREATE TABLE archive_event(
    slug VARCHAR,
    ord INTEGER,
    edition VARCHAR,
    change_type VARCHAR,
    PRIMARY KEY(slug, ord)
);
CREATE TABLE entry_file(
    slug VARCHAR,
    ord INTEGER,
    record_path VARCHAR,
    sha256 VARCHAR,
    bytes BIGINT,
    kind VARCHAR,
    PRIMARY KEY(slug, ord)
);
CREATE TABLE yuanwen(
    slug VARCHAR PRIMARY KEY,
    md VARCHAR,
    sha256 VARCHAR,
    source_sha256 VARCHAR,
    cite_markers INTEGER,
    cite_defs INTEGER,
    notes INTEGER,
    supplements_json VARCHAR,
    images_json VARCHAR,
    converted_at VARCHAR
);
CREATE TABLE catalog_item(
    slug VARCHAR PRIMARY KEY,
    title VARCHAR,
    authors VARCHAR,
    alias_of VARCHAR,
    item_level INTEGER,
    doc_order INTEGER,
    has_children BOOLEAN
);
CREATE TABLE catalog_alias(
    alias_ord INTEGER PRIMARY KEY,
    slug VARCHAR,
    label VARCHAR,
    href_text VARCHAR,
    item_level INTEGER,
    doc_order INTEGER
);
CREATE TABLE catalog_cluster(
    cluster_ord INTEGER PRIMARY KEY,
    label VARCHAR,
    item_level INTEGER,
    doc_order INTEGER
);
CREATE TABLE mulu_row(
    row_ord INTEGER PRIMARY KEY,
    kind VARCHAR,
    record_path VARCHAR,
    row_text VARCHAR,
    indent INTEGER
);
CREATE TABLE task(
    slug VARCHAR PRIMARY KEY,
    kind VARCHAR,
    zh_doc VARCHAR,
    state VARCHAR,
    created_at VARCHAR,
    archived_at VARCHAR,
    notes_json VARCHAR,
    version_pin_json VARCHAR,
    project_spec_json VARCHAR,
    competences_json VARCHAR,
    translation_mode VARCHAR,
    pe_json VARCHAR,
    state_migrated_json VARCHAR,
    source_path VARCHAR
);
CREATE TABLE task_step(
    slug VARCHAR,
    ord INTEGER,
    step VARCHAR,
    step_status VARCHAR,
    actor VARCHAR,
    step_at VARCHAR,
    evidence VARCHAR,
    mandate VARCHAR,
    extras_json VARCHAR,
    PRIMARY KEY(slug, ord)
);
CREATE TABLE task_todo(
    slug VARCHAR,
    ord INTEGER,
    item VARCHAR,
    todo_status VARCHAR,
    superseded_at VARCHAR,
    superseded_reason VARCHAR,
    superseded_by VARCHAR,
    evidence VARCHAR,
    extras_json VARCHAR,
    PRIMARY KEY(slug, ord)
);
CREATE TABLE task_blocker(
    slug VARCHAR,
    ord INTEGER,
    blocker_json VARCHAR,
    PRIMARY KEY(slug, ord)
);
CREATE TABLE journal_event(
    source_path VARCHAR,
    entry_slug VARCHAR,
    line_no INTEGER,
    seq INTEGER,
    event_at VARCHAR,
    actor VARCHAR,
    event_type VARCHAR,
    event_node VARCHAR,
    event_attempt VARCHAR,
    event_gate_json VARCHAR,
    event_reason VARCHAR,
    event_sha256 VARCHAR,
    event_witness VARCHAR,
    event_note VARCHAR,
    raw_json VARCHAR,
    PRIMARY KEY(source_path, line_no)
);
CREATE TABLE term(
    line_no INTEGER PRIMARY KEY,
    section VARCHAR,
    term_key VARCHAR,
    source_text VARCHAR,
    translation VARCHAR,
    first_seen VARCHAR,
    basis VARCHAR,
    decision_date VARCHAR,
    raw_json VARCHAR
);
CREATE TABLE person(
    line_no INTEGER PRIMARY KEY,
    section VARCHAR,
    source_text VARCHAR,
    alias_text VARCHAR,
    translation VARCHAR,
    nationality VARCHAR,
    lifespan VARCHAR,
    first_seen VARCHAR,
    basis VARCHAR,
    decision_date VARCHAR,
    raw_json VARCHAR
);
CREATE TABLE article_entry(
    slug VARCHAR PRIMARY KEY,
    n_hids INTEGER,
    n_links INTEGER,
    n_tables INTEGER,
    n_bib_sections INTEGER,
    wrap_width INTEGER,
    toc_block_json VARCHAR
);
CREATE TABLE article_section(
    slug VARCHAR,
    ord INTEGER,
    section_level INTEGER,
    section_text VARCHAR,
    section_id VARCHAR,
    PRIMARY KEY(slug, ord)
);
CREATE TABLE article_link(
    slug VARCHAR,
    ord INTEGER,
    link_text VARCHAR,
    link_href VARCHAR,
    link_nth INTEGER,
    link_lead VARCHAR,
    PRIMARY KEY(slug, ord)
);
CREATE TABLE assembly_summary(
    source_path VARCHAR PRIMARY KEY,
    slug VARCHAR,
    schema_name VARCHAR,
    page_bytes BIGINT,
    pool_bytes BIGINT,
    n_patches_declared INTEGER,
    n_patches_actual INTEGER
);
CREATE TABLE assembly_patch(
    source_path VARCHAR,
    slug VARCHAR,
    patch_ord INTEGER,
    r BIGINT,
    len BIGINT,
    sha VARCHAR,
    after_text VARCHAR,
    raw_json VARCHAR,
    PRIMARY KEY(source_path, patch_ord)
);
CREATE TABLE term_query(
    query_id VARCHAR PRIMARY KEY,
    source_path VARCHAR,
    query_key VARCHAR,
    query_term VARCHAR,
    provider VARCHAR,
    queried_at VARCHAR,
    query_status VARCHAR,
    query_note VARCHAR,
    query_error VARCHAR
);
CREATE TABLE term_hit(
    query_id VARCHAR,
    ord INTEGER,
    hit_cn VARCHAR,
    hit_en VARCHAR,
    hit_code VARCHAR,
    hit_standard VARCHAR,
    hit_subject VARCHAR,
    raw_json VARCHAR,
    PRIMARY KEY(query_id, ord)
);
CREATE TABLE divergence(
    slug VARCHAR PRIMARY KEY,
    record_path VARCHAR,
    upstream_sha256 VARCHAR,
    local_sha256 VARCHAR,
    upstream_bytes BIGINT,
    local_bytes BIGINT,
    commit_id VARCHAR,
    subject VARCHAR,
    base_commit VARCHAR,
    reason VARCHAR,
    registered_at VARCHAR,
    unregistered_at VARCHAR,
    unregister_reason VARCHAR,
    raw_json VARCHAR
);
CREATE TABLE divergence_tombstone(
    slug VARCHAR,
    record_path VARCHAR,
    upstream_sha256 VARCHAR,
    local_sha256 VARCHAR,
    reason VARCHAR,
    registered_at VARCHAR,
    raw_json VARCHAR
);
CREATE TABLE rule_doc(
    rule_name VARCHAR PRIMARY KEY,
    raw_json VARCHAR
);
CREATE TABLE pipeline_node(
    node_id VARCHAR PRIMARY KEY,
    seg VARCHAR,
    node_type VARCHAR,
    gate_owner BOOLEAN,
    mandatory BOOLEAN,
    products_json VARCHAR,
    criteria_json VARCHAR,
    does_json VARCHAR,
    object_class_json VARCHAR,
    prev_json VARCHAR,
    replay_on_change VARCHAR
);
CREATE TABLE standard_cited(
    std_id VARCHAR PRIMARY KEY,
    std VARCHAR,
    title VARCHAR,
    std_status VARCHAR,
    domain VARCHAR,
    owner VARCHAR,
    source_ref VARCHAR,
    checked_at VARCHAR
);
CREATE TABLE standard_adopted(
    adopted_ord INTEGER PRIMARY KEY,
    std_id VARCHAR,
    std VARCHAR,
    clause VARCHAR,
    owner VARCHAR,
    tool VARCHAR,
    adopted_status VARCHAR
);
CREATE TABLE eval_anomaly(
    kind VARCHAR,
    record_path VARCHAR,
    line_no INTEGER,
    detail VARCHAR
);
"#,
    )?;
    Ok(())
}

fn load_entries(conn: &Connection, root: &Path) -> AnyResult<()> {
    let path = root.join("baseline").join("entries.json");
    let data: Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    let entries = data
        .get("entries")
        .and_then(Value::as_array)
        .ok_or("entries.json: entries array missing")?;

    let mut app_entry = conn.appender("entry")?;
    let mut app_author = conn.appender("entry_author")?;
    let mut app_history = conn.appender("archive_event")?;
    let mut app_file = conn.appender("entry_file")?;
    let mut app_yuanwen = conn.appender("yuanwen")?;

    for e in entries {
        let slug = req_str(e, "slug");
        let pubinfo = e.get("pubinfo");
        let archinfo = e.get("archinfo");
        app_entry.append_row(params![
            slug,
            opt_str(e, "title"),
            opt_str(e, "source_url"),
            opt_str(e, "fetched_at"),
            opt_str(e, "zh_doc"),
            opt_str(e, "archive_edition"),
            opt_bool(e, "in_article_markers"),
            pubinfo.and_then(|p| opt_str(p, "first_published")),
            pubinfo.and_then(|p| opt_str(p, "substantive_revision")),
            archinfo.and_then(|a| opt_str(a, "latest_edition")),
            archinfo.and_then(|a| opt_str(a, "latest_change_type")),
            archinfo.and_then(|a| opt_str(a, "pending_change_type")),
            jtext(e.get("missing")),
        ])?;

        if let Some(authors) = e.get("authors").and_then(Value::as_array) {
            for (i, a) in authors.iter().enumerate() {
                if let Some(name) = a.as_str() {
                    app_author.append_row(params![slug, i as i64, name])?;
                }
            }
        }
        if let Some(history) = archinfo
            .and_then(|a| a.get("history"))
            .and_then(Value::as_array)
        {
            for (i, h) in history.iter().enumerate() {
                app_history.append_row(params![
                    slug,
                    i as i64,
                    opt_str(h, "edition"),
                    opt_str(h, "change_type")
                ])?;
            }
        }
        if let Some(files) = e.get("files").and_then(Value::as_array) {
            for (i, f) in files.iter().enumerate() {
                app_file.append_row(params![
                    slug,
                    i as i64,
                    opt_str(f, "path"),
                    opt_str(f, "sha256"),
                    opt_i64(f, "bytes"),
                    opt_str(f, "kind")
                ])?;
            }
        }
        if let Some(y) = e.get("yuanwen") {
            app_yuanwen.append_row(params![
                slug,
                opt_str(y, "md"),
                opt_str(y, "sha256"),
                opt_str(y, "source_sha256"),
                opt_i64(y, "cite_markers"),
                opt_i64(y, "cite_defs"),
                opt_i64(y, "notes"),
                jtext(y.get("supplements")),
                jtext(y.get("images")),
                opt_str(y, "converted_at")
            ])?;
        }
    }
    app_entry.flush()?;
    app_author.flush()?;
    app_history.flush()?;
    app_file.flush()?;
    app_yuanwen.flush()?;
    Ok(())
}

fn load_catalog(conn: &Connection, root: &Path) -> AnyResult<()> {
    let data: Value = serde_json::from_str(&fs::read_to_string(
        root.join("baseline").join("catalog.json"),
    )?)?;
    let mut app_item = conn.appender("catalog_item")?;
    let mut app_alias = conn.appender("catalog_alias")?;
    let mut app_cluster = conn.appender("catalog_cluster")?;

    if let Some(items) = data.get("items").and_then(Value::as_array) {
        for it in items {
            app_item.append_row(params![
                req_str(it, "slug"),
                opt_str(it, "title"),
                opt_str(it, "authors"),
                opt_str(it, "alias_of"),
                opt_i64(it, "level"),
                opt_i64(it, "doc_order"),
                opt_bool(it, "has_children")
            ])?;
        }
    }
    if let Some(rows) = data.get("alias_rows").and_then(Value::as_array) {
        for (i, r) in rows.iter().enumerate() {
            app_alias.append_row(params![
                i as i64,
                opt_str(r, "slug"),
                opt_str(r, "label"),
                opt_str(r, "href_text"),
                opt_i64(r, "level"),
                opt_i64(r, "doc_order")
            ])?;
        }
    }
    if let Some(rows) = data.get("cluster_mothers").and_then(Value::as_array) {
        for (i, r) in rows.iter().enumerate() {
            app_cluster.append_row(params![
                i as i64,
                opt_str(r, "label"),
                opt_i64(r, "level"),
                opt_i64(r, "doc_order")
            ])?;
        }
    }
    app_item.flush()?;
    app_alias.flush()?;
    app_cluster.flush()?;

    let mulu: Value = serde_json::from_str(&fs::read_to_string(
        root.join("baseline").join("mulu-map.json"),
    )?)?;
    let mut app_mulu = conn.appender("mulu_row")?;
    if let Some(rows) = mulu.get("rows").and_then(Value::as_array) {
        for (i, r) in rows.iter().enumerate() {
            app_mulu.append_row(params![
                i as i64,
                opt_str(r, "kind"),
                opt_str(r, "path"),
                opt_str(r, "text"),
                opt_i64(r, "indent")
            ])?;
        }
    }
    app_mulu.flush()?;
    Ok(())
}

fn load_tasks(conn: &Connection, root: &Path) -> AnyResult<()> {
    let files = find_files(&root.join("tasks"), "json");
    let mut app_task = conn.appender("task")?;
    let mut app_step = conn.appender("task_step")?;
    let mut app_todo = conn.appender("task_todo")?;
    let mut app_blocker = conn.appender("task_blocker")?;

    for path in files {
        let raw = fs::read_to_string(&path)?;
        let v: Value = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(e) => {
                record_anomaly(conn, "task_parse", &path, 0, &e.to_string())?;
                continue;
            }
        };
        let slug = match opt_str(&v, "slug") {
            Some(s) if v.get("state").is_some() => s,
            _ => continue,
        };
        app_task.append_row(params![
            slug,
            opt_str(&v, "kind"),
            opt_str(&v, "zh_doc"),
            opt_str(&v, "state"),
            opt_str(&v, "created_at"),
            opt_str(&v, "archived_at"),
            jtext(v.get("notes")),
            jtext(v.get("version_pin")),
            jtext(v.get("project_spec")),
            jtext(v.get("competences")),
            opt_str(&v, "translation_mode"),
            jtext(v.get("pe")),
            jtext(v.get("state_migrated")),
            relative(root, &path)
        ])?;

        if let Some(steps) = v.get("steps").and_then(Value::as_array) {
            for (i, s) in steps.iter().enumerate() {
                app_step.append_row(params![
                    slug,
                    i as i64,
                    opt_str(s, "step"),
                    opt_str(s, "status"),
                    opt_str(s, "actor"),
                    opt_str(s, "at"),
                    opt_str(s, "evidence"),
                    opt_str(s, "mandate"),
                    jtext(Some(s))
                ])?;
            }
        }
        if let Some(todo) = v.get("todo").and_then(Value::as_array) {
            for (i, t) in todo.iter().enumerate() {
                app_todo.append_row(params![
                    slug,
                    i as i64,
                    opt_str(t, "item"),
                    opt_str(t, "status"),
                    opt_str(t, "superseded_at"),
                    opt_str(t, "superseded_reason"),
                    opt_str(t, "superseded_by"),
                    opt_str(t, "evidence"),
                    jtext(Some(t))
                ])?;
            }
        }
        if let Some(blockers) = v.get("blockers").and_then(Value::as_array) {
            for (i, b) in blockers.iter().enumerate() {
                app_blocker.append_row(params![slug, i as i64, b.to_string()])?;
            }
        }
    }
    app_task.flush()?;
    app_step.flush()?;
    app_todo.flush()?;
    app_blocker.flush()?;
    Ok(())
}

fn load_journal(conn: &Connection, root: &Path) -> AnyResult<()> {
    let files = find_files(&root.join("journal"), "ndjson");
    let mut app = conn.appender("journal_event")?;
    for path in files {
        let slug = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let rel = relative(root, &path);
        let content = fs::read_to_string(&path)?;
        for (i, line) in content.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let v: Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(e) => {
                    record_anomaly(conn, "journal_parse", &path, i as i64 + 1, &e.to_string())?;
                    continue;
                }
            };
            app.append_row(params![
                rel,
                slug,
                i as i64 + 1,
                opt_i64(&v, "seq"),
                opt_str(&v, "at"),
                opt_str(&v, "actor"),
                opt_str(&v, "type"),
                opt_str(&v, "node"),
                opt_str(&v, "attempt"),
                jtext(v.get("gate")),
                opt_str(&v, "reason"),
                opt_str(&v, "sha256"),
                opt_str(&v, "witness"),
                opt_str(&v, "note"),
                line
            ])?;
        }
    }
    app.flush()?;
    Ok(())
}

fn load_registers(conn: &Connection, root: &Path) -> AnyResult<()> {
    let term_path = root.join("zh").join("shu-yu-biao.md");
    let person_path = root.join("zh").join("ren-ming-biao.md");
    parse_markdown_register(conn, &term_path, "term", 6)?;
    parse_markdown_register(conn, &person_path, "person", 8)?;
    Ok(())
}

fn parse_markdown_register(
    conn: &Connection,
    path: &Path,
    table: &str,
    expected: usize,
) -> AnyResult<()> {
    let content = fs::read_to_string(path)?;
    let mut section = String::new();
    let mut app = conn.appender(table)?;
    for (i, line) in content.lines().enumerate() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("## ") {
            section = rest.trim().to_string();
            continue;
        }
        if !trimmed.starts_with('|') {
            continue;
        }
        let cells = split_md_row(trimmed);
        if cells.is_empty() {
            continue;
        }
        let first = cells[0].trim();
        if first == "键" || first == "原文" {
            continue;
        }
        if cells
            .iter()
            .all(|c| c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' '))
        {
            continue;
        }
        let mut cells = cells;
        let mut anomaly = None;
        if cells.len() < expected {
            anomaly = Some(format!("columns {} < {}", cells.len(), expected));
            cells.resize(expected, String::new());
        } else if cells.len() > expected {
            anomaly = Some(format!("columns {} > {}", cells.len(), expected));
            let tail = cells.split_off(expected - 2).join(" | ");
            cells.pop();
            cells.push(tail);
        }
        if let Some(detail) = anomaly {
            record_anomaly(conn, "register_shape", path, i as i64 + 1, &detail)?;
        }
        let raw = serde_json::to_string(&cells)?;
        if table == "term" {
            app.append_row(params![
                i as i64 + 1,
                section,
                cells[0].trim(),
                cells[1].trim(),
                cells[2].trim(),
                cells[3].trim(),
                cells[4].trim(),
                cells[5].trim(),
                raw
            ])?;
        } else {
            app.append_row(params![
                i as i64 + 1,
                section,
                cells[0].trim(),
                cells[1].trim(),
                cells[2].trim(),
                cells[3].trim(),
                cells[4].trim(),
                cells[5].trim(),
                cells[6].trim(),
                cells[7].trim(),
                raw
            ])?;
        }
    }
    app.flush()?;
    Ok(())
}

fn load_article_ledger(conn: &Connection, root: &Path) -> AnyResult<()> {
    let path = root
        .join("baseline")
        .join("en-template")
        .join("article-ledger.json");
    let data: Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    let entries = data
        .get("entries")
        .and_then(Value::as_object)
        .ok_or("article-ledger.json: entries object missing")?;
    let mut app_entry = conn.appender("article_entry")?;
    let mut app_section = conn.appender("article_section")?;
    let mut app_link = conn.appender("article_link")?;

    for (slug, v) in entries {
        let hids = v.get("hids").and_then(Value::as_array);
        let links = v.get("links").and_then(Value::as_array);
        let tables = v.get("tables").and_then(Value::as_array);
        let bib_sections = v.get("bib_sections").and_then(Value::as_array);
        app_entry.append_row(params![
            slug,
            hids.map(|x| x.len() as i64).unwrap_or(0),
            links.map(|x| x.len() as i64).unwrap_or(0),
            tables.map(|x| x.len() as i64).unwrap_or(0),
            bib_sections.map(|x| x.len() as i64).unwrap_or(0),
            opt_i64(v, "wrap_width"),
            jtext(v.get("toc_block"))
        ])?;
        if let Some(hids) = hids {
            for (i, h) in hids.iter().enumerate() {
                app_section.append_row(params![
                    slug,
                    i as i64,
                    opt_i64(h, "level"),
                    opt_str(h, "text"),
                    opt_str(h, "id")
                ])?;
            }
        }
        if let Some(links) = links {
            for (i, l) in links.iter().enumerate() {
                app_link.append_row(params![
                    slug,
                    i as i64,
                    opt_str(l, "text"),
                    opt_str(l, "href"),
                    opt_i64(l, "nth"),
                    opt_str(l, "lead")
                ])?;
            }
        }
    }
    app_entry.flush()?;
    app_section.flush()?;
    app_link.flush()?;
    Ok(())
}

fn load_assembly_patches(conn: &Connection, root: &Path) -> AnyResult<()> {
    let dir = root
        .join("baseline")
        .join("en-template")
        .join("assembly-patches");
    let files = find_files(&dir, "json");
    let mut app_sum = conn.appender("assembly_summary")?;
    let mut app_patch = conn.appender("assembly_patch")?;
    let mut patch_rows = 0usize;

    for path in files {
        let rel = relative(root, &path);
        let raw = fs::read_to_string(&path)?;
        let v: Value = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(e) => {
                record_anomaly(conn, "assembly_parse", &path, 0, &e.to_string())?;
                continue;
            }
        };
        let slug = opt_str(&v, "slug").unwrap_or_else(|| {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string()
        });
        let stats = v.get("stats");
        let patches = v.get("patches").and_then(Value::as_array);
        app_sum.append_row(params![
            rel,
            slug,
            opt_str(&v, "schema"),
            stats.and_then(|s| opt_i64(s, "page_bytes")),
            stats.and_then(|s| opt_i64(s, "pool_bytes")),
            stats.and_then(|s| opt_i64(s, "n_patches")),
            patches.map(|x| x.len() as i64).unwrap_or(0)
        ])?;
        if let Some(patches) = patches {
            for (i, p) in patches.iter().enumerate() {
                app_patch.append_row(params![
                    rel,
                    slug,
                    i as i64,
                    opt_i64(p, "r"),
                    opt_i64(p, "len"),
                    opt_str(p, "sha"),
                    opt_str(p, "after"),
                    p.to_string()
                ])?;
                patch_rows += 1;
                if patch_rows % 20_000 == 0 {
                    app_patch.flush()?;
                }
            }
        }
    }
    app_sum.flush()?;
    app_patch.flush()?;
    Ok(())
}

fn load_term_queries(conn: &Connection, root: &Path) -> AnyResult<()> {
    let dir = root
        .join("specs")
        .join("008-terminology-campaign")
        .join("results")
        .join("queries");
    let files = find_files(&dir, "json");
    let mut app_q = conn.appender("term_query")?;
    let mut app_hit = conn.appender("term_hit")?;
    let mut n = 0usize;

    for path in files {
        let rel = relative(root, &path);
        let raw = fs::read_to_string(&path)?;
        let v: Value = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(e) => {
                record_anomaly(conn, "term_query_parse", &path, 0, &e.to_string())?;
                continue;
            }
        };
        app_q.append_row(params![
            rel,
            rel,
            opt_str(&v, "key"),
            opt_str(&v, "term"),
            opt_str(&v, "provider"),
            opt_str(&v, "queried_at"),
            opt_str(&v, "status"),
            opt_str(&v, "note"),
            opt_str(&v, "error")
        ])?;
        if let Some(hits) = v.get("hits").and_then(Value::as_array) {
            for (i, h) in hits.iter().enumerate() {
                app_hit.append_row(params![
                    rel,
                    i as i64,
                    opt_str(h, "cn"),
                    opt_str(h, "en"),
                    opt_str(h, "code"),
                    opt_str(h, "standard"),
                    opt_str(h, "subject"),
                    h.to_string()
                ])?;
            }
        }
        n += 1;
        if n % 5_000 == 0 {
            app_q.flush()?;
            app_hit.flush()?;
            eprintln!("[sep-db-eval] term queries loaded: {n}");
        }
    }
    app_q.flush()?;
    app_hit.flush()?;
    Ok(())
}

fn load_divergences(conn: &Connection, root: &Path) -> AnyResult<()> {
    let path = root
        .join("baseline")
        .join("en-errata")
        .join("divergences.json");
    let data: Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    let mut app = conn.appender("divergence")?;
    let mut app_tomb = conn.appender("divergence_tombstone")?;

    if let Some(div) = data.get("divergences") {
        let items: Vec<(Option<String>, &Value)> = match div {
            Value::Array(a) => a.iter().map(|v| (None, v)).collect(),
            Value::Object(o) => o.iter().map(|(k, v)| (Some(k.clone()), v)).collect(),
            _ => Vec::new(),
        };
        for (key, d) in items {
            let slug = opt_str(d, "slug").or(key).unwrap_or_default();
            app.append_row(params![
                slug,
                opt_str(d, "path"),
                opt_str(d, "upstream_sha256"),
                opt_str(d, "local_sha256"),
                d.get("bytes").and_then(|b| opt_i64(b, "upstream")),
                d.get("bytes").and_then(|b| opt_i64(b, "local")),
                opt_str(d, "commit"),
                opt_str(d, "subject"),
                opt_str(d, "base_commit"),
                opt_str(d, "reason"),
                opt_str(d, "registered_at"),
                opt_str(d, "unregistered_at"),
                opt_str(d, "unregister_reason"),
                d.to_string()
            ])?;
        }
    }
    if let Some(tombs) = data.get("tombstones") {
        let items: Vec<(Option<String>, &Value)> = match tombs {
            Value::Array(a) => a.iter().map(|v| (None, v)).collect(),
            Value::Object(o) => o.iter().map(|(k, v)| (Some(k.clone()), v)).collect(),
            _ => Vec::new(),
        };
        for (key, d) in items {
            let slug = opt_str(d, "slug").or(key).unwrap_or_default();
            app_tomb.append_row(params![
                slug,
                opt_str(d, "path"),
                opt_str(d, "upstream_sha256"),
                opt_str(d, "local_sha256"),
                opt_str(d, "reason"),
                opt_str(d, "registered_at"),
                d.to_string()
            ])?;
        }
    }
    app.flush()?;
    app_tomb.flush()?;
    Ok(())
}

fn load_rules(conn: &Connection, root: &Path) -> AnyResult<()> {
    let dir = root.join("rules");
    let files = find_files(&dir, "json");
    let mut app_doc = conn.appender("rule_doc")?;
    for path in &files {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let raw = fs::read_to_string(path)?;
        app_doc.append_row(params![name, raw])?;
    }
    app_doc.flush()?;

    let pipeline: Value = serde_json::from_str(&fs::read_to_string(dir.join("pipeline.json"))?)?;
    let mut app_node = conn.appender("pipeline_node")?;
    if let Some(nodes) = pipeline.get("nodes").and_then(Value::as_array) {
        for n in nodes {
            app_node.append_row(params![
                req_str(n, "id"),
                opt_str(n, "seg"),
                opt_str(n, "type"),
                opt_bool(n, "gate_owner"),
                opt_bool(n, "mandatory"),
                jtext(n.get("products")),
                jtext(n.get("criteria")),
                jtext(n.get("does")),
                jtext(n.get("object_class")),
                jtext(n.get("prev")),
                opt_str(n, "replay_on_change")
            ])?;
        }
    }
    app_node.flush()?;

    let standards: Value =
        serde_json::from_str(&fs::read_to_string(dir.join("standards.json"))?)?;
    let mut app_cited = conn.appender("standard_cited")?;
    if let Some(cited) = standards.get("cited").and_then(Value::as_array) {
        for s in cited {
            app_cited.append_row(params![
                req_str(s, "id"),
                opt_str(s, "std"),
                opt_str(s, "title"),
                opt_str(s, "status"),
                opt_str(s, "domain"),
                opt_str(s, "owner"),
                opt_str(s, "source"),
                opt_str(s, "checked")
            ])?;
        }
    }
    app_cited.flush()?;

    let mut app_adopted = conn.appender("standard_adopted")?;
    if let Some(adopted) = standards.get("adopted").and_then(Value::as_array) {
        for (i, s) in adopted.iter().enumerate() {
            app_adopted.append_row(params![
                i as i64,
                opt_str(s, "id"),
                opt_str(s, "std"),
                opt_str(s, "clause"),
                opt_str(s, "owner"),
                opt_str(s, "tool"),
                opt_str(s, "status")
            ])?;
        }
    }
    app_adopted.flush()?;
    Ok(())
}

fn run_checks(conn: &Connection) -> AnyResult<Value> {
    let mut counts = Map::new();
    for (name, sql) in [
        ("entry", "SELECT count(*) FROM entry"),
        ("entry_author", "SELECT count(*) FROM entry_author"),
        ("archive_event", "SELECT count(*) FROM archive_event"),
        ("entry_file", "SELECT count(*) FROM entry_file"),
        ("yuanwen", "SELECT count(*) FROM yuanwen"),
        ("catalog_item", "SELECT count(*) FROM catalog_item"),
        ("catalog_alias", "SELECT count(*) FROM catalog_alias"),
        ("catalog_cluster", "SELECT count(*) FROM catalog_cluster"),
        ("mulu_row", "SELECT count(*) FROM mulu_row"),
        ("task", "SELECT count(*) FROM task"),
        ("task_translation", "SELECT count(*) FROM task WHERE kind IN ('retranslate','update')"),
        ("task_step", "SELECT count(*) FROM task_step"),
        ("task_todo", "SELECT count(*) FROM task_todo"),
        ("task_blocker", "SELECT count(*) FROM task_blocker"),
        ("journal_event", "SELECT count(*) FROM journal_event"),
        (
            "journal_entries_nonempty",
            "SELECT count(DISTINCT entry_slug) FROM journal_event",
        ),
        ("term", "SELECT count(*) FROM term"),
        ("person", "SELECT count(*) FROM person"),
        ("article_entry", "SELECT count(*) FROM article_entry"),
        ("article_section", "SELECT count(*) FROM article_section"),
        ("article_link", "SELECT count(*) FROM article_link"),
        ("assembly_summary", "SELECT count(*) FROM assembly_summary"),
        ("assembly_patch", "SELECT count(*) FROM assembly_patch"),
        ("term_query", "SELECT count(*) FROM term_query"),
        ("term_hit", "SELECT count(*) FROM term_hit"),
        ("divergence", "SELECT count(*) FROM divergence"),
        ("divergence_tombstone", "SELECT count(*) FROM divergence_tombstone"),
        ("rule_doc", "SELECT count(*) FROM rule_doc"),
        ("pipeline_node", "SELECT count(*) FROM pipeline_node"),
        ("standard_cited", "SELECT count(*) FROM standard_cited"),
        ("standard_adopted", "SELECT count(*) FROM standard_adopted"),
        ("eval_anomaly", "SELECT count(*) FROM eval_anomaly"),
    ] {
        let n: i64 = conn.query_row(sql, [], |r| r.get(0))?;
        counts.insert(name.into(), json!(n));
    }

    let task_states = grouped(conn, "SELECT state, count(*) FROM task GROUP BY 1 ORDER BY 2 DESC")?;
    let journal_types = grouped(
        conn,
        "SELECT event_type, count(*) FROM journal_event GROUP BY 1 ORDER BY 2 DESC",
    )?;
    let query_providers = grouped(
        conn,
        "SELECT provider, count(*) FROM term_query GROUP BY 1 ORDER BY 2 DESC",
    )?;
    let query_status = grouped(
        conn,
        "SELECT query_status, count(*) FROM term_query GROUP BY 1 ORDER BY 2 DESC",
    )?;
    let term_duplicates = grouped(
        conn,
        "SELECT term_key, count(*) c FROM term GROUP BY 1 HAVING c > 1 ORDER BY c DESC LIMIT 10",
    )?;
    let person_duplicates = grouped(
        conn,
        "SELECT source_text, count(*) c FROM person GROUP BY 1 HAVING c > 1 ORDER BY c DESC LIMIT 10",
    )?;

    let entry_without_task: i64 = conn.query_row(
        "SELECT count(*) FROM entry e LEFT JOIN task t ON e.slug=t.slug WHERE t.slug IS NULL",
        [],
        |r| r.get(0),
    )?;
    let task_without_entry: i64 = conn.query_row(
        "SELECT count(*) FROM task t LEFT JOIN entry e ON e.slug=t.slug WHERE e.slug IS NULL AND t.kind IN ('retranslate','update')",
        [],
        |r| r.get(0),
    )?;
    let journal_without_entry: i64 = conn.query_row(
        "SELECT count(*) FROM (SELECT DISTINCT entry_slug FROM journal_event) j LEFT JOIN entry e ON e.slug=j.entry_slug WHERE e.slug IS NULL",
        [],
        |r| r.get(0),
    )?;
    let term_missing_basis: i64 = conn.query_row(
        "SELECT count(*) FROM term WHERE basis IS NULL OR basis='' OR decision_date IS NULL OR decision_date=''",
        [],
        |r| r.get(0),
    )?;
    let person_missing_basis: i64 = conn.query_row(
        "SELECT count(*) FROM person WHERE basis IS NULL OR basis='' OR decision_date IS NULL OR decision_date=''",
        [],
        |r| r.get(0),
    )?;
    let assembly_declared: i64 = conn.query_row(
        "SELECT coalesce(sum(n_patches_declared),0) FROM assembly_summary",
        [],
        |r| r.get(0),
    )?;
    let assembly_actual: i64 =
        conn.query_row("SELECT count(*) FROM assembly_patch", [], |r| r.get(0))?;

    let habermas_passes = {
        let mut stmt = conn.prepare(
            "SELECT event_node, min(seq) AS first_seq FROM journal_event WHERE entry_slug=? AND event_type='pass' GROUP BY 1 ORDER BY first_seq",
        )?;
        let rows = stmt.query_map(params!["habermas"], |r| {
            Ok(json!({
                "node": r.get::<_, String>(0)?,
                "first_seq": r.get::<_, i64>(1)?
            }))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Value::Array(out)
    };

    Ok(json!({
        "counts": Value::Object(counts),
        "grouped": {
            "task_states": task_states,
            "journal_types": journal_types,
            "term_query_providers": query_providers,
            "term_query_status": query_status,
            "term_duplicate_keys": term_duplicates,
            "person_duplicate_sources": person_duplicates,
        },
        "integrity": {
            "entry_without_task": entry_without_task,
            "task_without_entry": task_without_entry,
            "journal_entry_without_entry": journal_without_entry,
            "term_missing_basis_or_date": term_missing_basis,
            "person_missing_basis_or_date": person_missing_basis,
            "assembly_patches_declared": assembly_declared,
            "assembly_patches_actual": assembly_actual,
            "assembly_declared_equals_actual": assembly_declared == assembly_actual,
        },
        "sample_replay_habermas": habermas_passes,
    }))
}

fn grouped(conn: &Connection, sql: &str) -> AnyResult<Value> {
    let mut stmt = conn.prepare(sql)?;
    let mut rows = stmt.query([])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        let key: Option<String> = row.get(0)?;
        let n: i64 = row.get(1)?;
        out.push(json!({"key": key, "count": n}));
    }
    Ok(Value::Array(out))
}

fn export_database(conn: &Connection, state_dir: &Path) -> AnyResult<Value> {
    let export_dir = state_dir.join("export");
    if export_dir.exists() {
        fs::remove_dir_all(&export_dir)?;
    }
    let path = export_dir.to_string_lossy().replace('\\', "/");
    if path.contains('\'') {
        return Err("export path contains a single quote".into());
    }
    conn.execute_batch(&format!("EXPORT DATABASE '{path}' (FORMAT parquet)"))?;
    let (files, bytes) = dir_stats(&export_dir)?;
    Ok(json!({
        "dir": path,
        "files": files,
        "bytes": bytes,
        "human": human_bytes(bytes)
    }))
}

fn database_tags(conn: &Connection) -> AnyResult<Value> {
    let mut stmt =
        conn.prepare("SELECT database_name, CAST(tags AS VARCHAR) FROM duckdb_databases()")?;
    let mut rows = stmt.query([])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        let name: String = row.get(0)?;
        let tags: Option<String> = row.get(1)?;
        out.push(json!({"database": name, "tags": tags}));
    }
    Ok(Value::Array(out))
}

fn record_anomaly(
    conn: &Connection,
    kind: &str,
    path: &Path,
    line_no: i64,
    detail: &str,
) -> AnyResult<()> {
    conn.execute(
        "INSERT INTO eval_anomaly(kind, record_path, line_no, detail) VALUES (?, ?, ?, ?)",
        params![kind, path.to_string_lossy().replace('\\', "/"), line_no, detail],
    )?;
    Ok(())
}

fn find_files(dir: &Path, ext: &str) -> Vec<PathBuf> {
    fn walk(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
        let Ok(rd) = fs::read_dir(dir) else {
            return;
        };
        for entry in rd.flatten() {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            let path = entry.path();
            if ft.is_dir() {
                walk(&path, ext, out);
            } else if path.extension().and_then(|s| s.to_str()) == Some(ext) {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, ext, &mut out);
    out.sort();
    out
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn req_str(v: &Value, key: &str) -> String {
    opt_str(v, key).unwrap_or_default()
}

fn opt_str(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(|x| match x {
        Value::String(s) => Some(s.clone()),
        Value::Null => None,
        _ => Some(x.to_string()),
    })
}

fn opt_i64(v: &Value, key: &str) -> Option<i64> {
    v.get(key).and_then(|x| {
        x.as_i64()
            .or_else(|| x.as_str().and_then(|s| s.parse::<i64>().ok()))
    })
}

fn opt_bool(v: &Value, key: &str) -> Option<bool> {
    v.get(key).and_then(|x| match x {
        Value::Bool(b) => Some(*b),
        Value::String(s) => match s.as_str() {
            "true" | "1" => Some(true),
            "false" | "0" => Some(false),
            _ => None,
        },
        _ => None,
    })
}

fn jtext(v: Option<&Value>) -> Option<String> {
    v.map(|x| match x {
        Value::String(s) => s.clone(),
        _ => x.to_string(),
    })
}

fn split_md_row(line: &str) -> Vec<String> {
    let mut s = line.trim();
    if let Some(rest) = s.strip_prefix('|') {
        s = rest;
    }
    if let Some(rest) = s.strip_suffix('|') {
        s = rest;
    }
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut escaped = false;
    for ch in s.chars() {
        if escaped {
            cur.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '|' {
            cells.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    cells.push(cur.trim().to_string());
    cells
}

fn dir_stats(dir: &Path) -> AnyResult<(usize, u64)> {
    let mut files = 0usize;
    let mut bytes = 0u64;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else {
            continue;
        };
        for entry in rd.flatten() {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            let p = entry.path();
            if ft.is_dir() {
                stack.push(p);
            } else if ft.is_file() {
                files += 1;
                bytes += entry.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    Ok((files, bytes))
}

fn human_bytes(n: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = n as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}
