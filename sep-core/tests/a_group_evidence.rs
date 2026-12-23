//! A 组复核整改的证据防回归测试（2026-12-18）。
//!
//! 覆盖：
//! - A5.1：`supplement-ledger-gap.tsv` 的 77 行定性分布 72／5 与 entries 补登／orphan 一致；
//! - A5.2：`catalog.json` 每项含 `bundle`，且与 `bundles.json` 投影 slug 集合一致；
//! - A5.6：任务账全量仅有 `zh_docs`／`scope_files`，无旧 `zh_doc`；
//! - A1.5／A1.6：锚点与域聚类证据快照行数与分类计数保持恢复后的基线。
#![forbid(unsafe_code)]

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("sep-core 的父目录是仓库根")
        .to_path_buf()
}

fn read_json(path: &Path) -> Value {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("读 {} 失败: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("解析 {} 失败: {e}", path.display()))
}

#[test]
fn a5_1_gap_tsv_verdicts_and_entries_consistent() {
    let root = repo_root();
    let gap_path = root.join("specs/073-residual-consolidation/results/supplement-ledger-gap.tsv");
    let text = fs::read_to_string(&gap_path).expect("读 supplement-ledger-gap.tsv");
    let mut rows: Vec<Vec<&str>> = text
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split('\t').collect())
        .collect();
    assert_eq!(rows.len(), 77, "gap TSV 应为 77 数据行");
    let mut verdicts = BTreeMap::new();
    for row in rows.drain(..) {
        assert_eq!(row.len(), 9, "gap TSV 应为 9 列");
        *verdicts.entry(row[4]).or_insert(0usize) += 1;
    }
    assert_eq!(verdicts.get("闭包补抓"), Some(&72));
    assert_eq!(verdicts.get("上游残留"), Some(&5));
    assert_eq!(verdicts.get("误判"), None);

    let entries = read_json(&root.join("baseline/entries.json"));
    let mut files = BTreeSet::new();
    let mut orphans = BTreeSet::new();
    for e in entries["entries"].as_array().into_iter().flatten() {
        for f in e["files"].as_array().into_iter().flatten() {
            if let Some(p) = f["path"].as_str() {
                files.insert(p.to_string());
                if f["orphan_retained"].as_bool() == Some(true) {
                    orphans.insert(p.to_string());
                }
            }
        }
    }
    let gap_paths: BTreeSet<String> = text
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| l.split('\t').next().map(str::to_string))
        .collect();
    for p in &gap_paths {
        assert!(files.contains(p), "gap 路径未入 files[]: {p}");
    }
    assert_eq!(orphans.len(), 5, "orphan_retained 应为 5");
    for p in &orphans {
        assert!(gap_paths.contains(p), "orphan_retained 不在 gap 清单: {p}");
    }
}

#[test]
fn a5_2_catalog_bundle_complete_and_projection_consistent() {
    let root = repo_root();
    let catalog = read_json(&root.join("baseline/catalog.json"));
    let items = catalog["items"].as_array().expect("catalog.items 数组");
    let bundles = read_json(&root.join("baseline/bundles.json"));
    let bundles_map = bundles["bundles"].as_object().expect("bundles.bundles 对象");
    assert_eq!(items.len(), bundles_map.len(), "catalog 项数与 bundles 投影数应一致");
    for item in items {
        let slug = item["slug"].as_str().expect("item.slug");
        let b = item.get("bundle").and_then(Value::as_array);
        assert!(b.is_some(), "catalog 项缺 bundle: {slug}");
        let proj = bundles_map.get(slug).and_then(Value::as_array);
        assert!(proj.is_some(), "bundles.json 缺 slug: {slug}");
        assert_eq!(b.unwrap().len(), proj.unwrap().len(), "bundle 投影长度不一致: {slug}");
    }
}

#[test]
fn a5_6_tasks_have_new_fields_and_no_legacy_zh_doc() {
    let root = repo_root();
    let mut count = 0usize;
    let dirs = fs::read_dir(root.join("tasks")).expect("tasks/");
    for d in dirs.flatten() {
        if !d.path().is_dir() || d.file_name().to_string_lossy() == "manifests" {
            continue;
        }
        for f in fs::read_dir(d.path()).expect("tasks/<letter>/").flatten() {
            let p = f.path();
            if p.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            let task = read_json(&p);
            let slug = task["slug"]
                .as_str()
                .unwrap_or_else(|| panic!("缺 slug: {}", p.display()));
            assert!(task.get("zh_doc").is_none(), "任务仍含旧 zh_doc: {slug}");
            assert!(
                task.get("zh_docs").is_some_and(Value::is_array),
                "任务缺 zh_docs 数组: {slug}"
            );
            assert!(
                task.get("scope_files").is_some_and(Value::is_array),
                "任务缺 scope_files 数组: {slug}"
            );
            count += 1;
        }
    }
    assert!(count >= 1873, "任务数异常: {count}");
}

#[test]
fn a1_5_a1_6_anchor_evidence_snapshot_consistent() {
    let root = repo_root();
    let base = root.join("specs/073-residual-consolidation/results");
    let anchor = fs::read_to_string(base.join("anchor-map.tsv")).expect("anchor-map.tsv");
    let mut class: BTreeMap<String, usize> = BTreeMap::new();
    let mut rows = 0usize;
    for line in anchor.lines().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        if cells.is_empty() {
            continue;
        }
        rows += 1;
        *class.entry(cells[3].to_string()).or_insert(0) += 1;
    }
    assert_eq!(rows, 9168, "anchor-map 数据行");
    assert_eq!(class.get("valid"), Some(&3747));
    assert_eq!(class.get("parsed"), Some(&1828));
    assert_eq!(class.get("rebuild"), Some(&3593));
    let none = fs::read_to_string(base.join("anchor-none.tsv")).expect("anchor-none.tsv");
    assert_eq!(none.lines().skip(1).filter(|l| !l.trim().is_empty()).count(), 76);
    let domain = fs::read_to_string(base.join("domain-draft.tsv")).expect("domain-draft.tsv");
    let mut n = 0usize;
    let mut undetermined = 0usize;
    for line in domain.lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        n += 1;
        let cells: Vec<&str> = line.split('\t').collect();
        if cells.get(4).is_some_and(|s| s.trim().is_empty() || *s == "未定") {
            undetermined += 1;
        }
    }
    assert_eq!(n, 9244, "domain-draft 数据行");
    assert_eq!(undetermined, 304, "domain-draft 未定数");
}
