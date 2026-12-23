#![forbid(unsafe_code)]

//! 对 `sep_cn_eval.duckdb` 的只读分析查询（Rust 访问层）。
//! 不写数据库；结果打印到 stdout。

use std::error::Error;
use std::path::PathBuf;

use duckdb::Connection;
use serde_json::{json, Value};

type AnyResult<T> = Result<T, Box<dyn Error>>;

fn main() -> AnyResult<()> {
    let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = crate_dir
        .ancestors()
        .nth(4)
        .ok_or("cannot locate repository root")?;
    let db = root.join("state").join("duckdb-eval").join("sep_cn_eval.duckdb");
    let conn = Connection::open(&db)?;

    let mut out = serde_json::Map::new();
    out.insert(
        "entries_with_all_mandatory".into(),
        json!(count(
            &conn,
            r#"
WITH mandatory(node_id) AS (
    VALUES ('ex-04'), ('rv-01'), ('rv-02'), ('rv-03'), ('rv-04'),
           ('rv-05'), ('rv-06'), ('rv-07'), ('rv-08'),
           ('sg-01'), ('sg-02'), ('sg-03')
), passed AS (
    SELECT DISTINCT entry_slug, event_node
    FROM journal_event
    WHERE event_type = 'pass'
)
SELECT count(*) FROM (
    SELECT entry_slug
    FROM passed
    JOIN mandatory ON passed.event_node = mandatory.node_id
    GROUP BY entry_slug
    HAVING count(DISTINCT event_node) = 12
)
"#
        )?),
    );
    out.insert(
        "done_tasks".into(),
        json!(count(&conn, "SELECT count(*) FROM task WHERE state='done'")?),
    );
    out.insert(
        "done_tasks_with_journal".into(),
        json!(count(
            &conn,
            "SELECT count(*) FROM task t WHERE state='done' AND EXISTS (SELECT 1 FROM journal_event j WHERE j.entry_slug=t.slug)"
        )?),
    );
    out.insert(
        "journal_top_entries".into(),
        pairs(
            &conn,
            "SELECT entry_slug, count(*) FROM journal_event GROUP BY 1 ORDER BY 2 DESC LIMIT 10",
        )?,
    );
    out.insert(
        "assembly_top_patches".into(),
        pairs(
            &conn,
            "SELECT slug, n_patches_actual FROM assembly_summary ORDER BY n_patches_actual DESC LIMIT 10",
        )?,
    );
    out.insert(
        "article_top_sections".into(),
        triples(
            &conn,
            "SELECT slug, n_hids, n_links FROM article_entry ORDER BY n_hids DESC LIMIT 10",
        )?,
    );
    out.insert(
        "term_query_top_hits".into(),
        triples_str(
            &conn,
            "SELECT q.query_term, q.provider, count(*) c FROM term_query q JOIN term_hit h ON q.query_id=h.query_id GROUP BY 1,2 ORDER BY 3 DESC LIMIT 10",
        )?,
    );
    out.insert(
        "term_query_empty_by_provider".into(),
        pairs(
            &conn,
            "SELECT provider, count(*) FILTER (WHERE query_status='empty') FROM term_query GROUP BY 1 ORDER BY 2 DESC",
        )?,
    );
    out.insert(
        "catalog_alias_items".into(),
        json!(count(
            &conn,
            "SELECT count(*) FROM catalog_item WHERE alias_of IS NOT NULL"
        )?),
    );
    out.insert(
        "catalog_items_with_children".into(),
        json!(count(
            &conn,
            "SELECT count(*) FROM catalog_item WHERE has_children"
        )?),
    );

    println!("{}", serde_json::to_string_pretty(&Value::Object(out))?);
    Ok(())
}

fn count(conn: &Connection, sql: &str) -> AnyResult<i64> {
    Ok(conn.query_row(sql, [], |r| r.get(0))?)
}

fn pairs(conn: &Connection, sql: &str) -> AnyResult<Value> {
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map([], |r| {
        Ok(json!({
            "key": r.get::<_, Option<String>>(0)?,
            "count": r.get::<_, i64>(1)?
        }))
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(Value::Array(out))
}

fn triples(conn: &Connection, sql: &str) -> AnyResult<Value> {
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map([], |r| {
        Ok(json!({
            "key": r.get::<_, Option<String>>(0)?,
            "a": r.get::<_, Option<i64>>(1)?,
            "b": r.get::<_, Option<i64>>(2)?
        }))
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(Value::Array(out))
}

fn triples_str(conn: &Connection, sql: &str) -> AnyResult<Value> {
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map([], |r| {
        Ok(json!({
            "key": r.get::<_, Option<String>>(0)?,
            "sub": r.get::<_, Option<String>>(1)?,
            "count": r.get::<_, i64>(2)?
        }))
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(Value::Array(out))
}
