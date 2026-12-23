//! E1 L1 终表复核（只读）：B_check 清零、A 译法非空、批次 20–38 已入表。
#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("sep-core 的父目录是仓库根")
        .to_path_buf()
}

fn rows(text: &str) -> Vec<Vec<&str>> {
    text.lines().skip(1).map(|l| l.split('\t').collect()).collect()
}

#[test]
fn l1_final_bcheck_resolved_and_batches_present() {
    let base = repo_root().join("specs/073-residual-consolidation/results");
    let final_text = fs::read_to_string(base.join("pool-l1-final.tsv")).expect("读 pool-l1-final.tsv 失败");
    let final_rows = rows(&final_text);
    assert_eq!(final_rows.len(), 4_637);
    let mut counts = std::collections::BTreeMap::new();
    let mut keys = BTreeSet::new();
    for r in &final_rows {
        assert_eq!(r.len(), 3);
        assert!(!r[0].is_empty());
        assert!(keys.insert(r[0]), "重复键：{}", r[0]);
        *counts.entry(r[1]).or_insert(0usize) += 1;
        if r[1] == "A_direct" {
            assert!(!r[2].is_empty(), "A_direct 缺译法：{}", r[0]);
        }
    }
    assert_eq!(counts.get("B_check"), None, "B_check 应清零");
    assert_eq!(counts.get("A_direct"), Some(&1_784));
    assert_eq!(counts.get("C_deferred"), Some(&2_516));
    assert_eq!(counts.get("I_person"), Some(&100));
    assert_eq!(counts.get("W_work"), Some(&111));
    assert_eq!(counts.get("R_registered"), Some(&126));

    let mut batch_keys = 0usize;
    for (file, allowed) in [
        ("pool-l1-batch20.tsv", &["A_direct", "C_deferred"][..]),
        ("pool-l1-batch21.tsv", &["A_direct", "C_deferred"][..]),
        (
            "pool-l1-batch22.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch23.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch24.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch25.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch26.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch27.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch28.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch29.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch30.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch31.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch32.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch33.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch34.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch35.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch36.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch37.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
        (
            "pool-l1-batch38.tsv",
            &["A_direct", "C_deferred", "I_person", "W_work", "R_registered"][..],
        ),
    ] {
        let batch_text = fs::read_to_string(base.join(file)).expect("读 batch 失败");
        let b = rows(&batch_text);
        batch_keys += b.len();
        for r in &b {
            assert_eq!(r.len(), 9);
            assert!(keys.contains(r[0]), "{file} 键不在 final：{}", r[0]);
            assert!(allowed.contains(&r[7]), "{file} 非法终态：{}", r[7]);
            if r[7] == "A_direct" {
                assert!(!r[8].is_empty(), "A_direct 缺译法：{}", r[0]);
            }
        }
    }
    assert_eq!(batch_keys, 2_123);
}
