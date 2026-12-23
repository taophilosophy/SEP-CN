//! E3 L4 引文层分流复核（只读）：7,619 条 0 未分，22 条转 Q 与清单一致。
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
fn l4_pool_all_classified_and_q_list_matches() {
    let root = repo_root();
    let base = root.join("specs/073-residual-consolidation/results");
    let pool = fs::read_to_string(base.join("pool-l4.tsv")).expect("读 pool-l4.tsv 失败");
    let q = fs::read_to_string(base.join("pool-l4-q.tsv")).expect("读 pool-l4-q.tsv 失败");
    let manual = fs::read_to_string(base.join("pool-l4-manual.tsv")).expect("读 pool-l4-manual.tsv 失败");

    let pool = rows(&pool);
    assert_eq!(pool.len(), 7_619, "L4 应为 7,619 行");
    let q = rows(&q);
    assert_eq!(q.len(), 22, "转 Q 清单应为 22 行");
    let manual = rows(&manual);
    assert_eq!(manual.len(), 22, "人工复核表应为 22 行");

    let mut q_keys = BTreeSet::new();
    for r in &q {
        assert_eq!(r.len(), 6, "Q 清单列数");
        assert!(!r[0].is_empty() && !r[4].is_empty());
        assert!(q_keys.insert(r[0]), "Q 清单键重复：{}", r[0]);
    }
    let mut pool_q = BTreeSet::new();
    let mut pool_count = 0usize;
    for r in &pool {
        assert_eq!(r.len(), 8, "L4 列数");
        assert!(!r[0].is_empty());
        assert!(r[5] == "pool" || r[5] == "q_layer", "未分去向：{}", r[0]);
        assert!(
            r[4] == "pure_fragment" || r[4] == "sentence_like" || r[4] == "verb_review",
            "未知判据：{}",
            r[4]
        );
        if r[5] == "q_layer" {
            pool_q.insert(r[0]);
        } else {
            pool_count += 1;
        }
    }
    assert_eq!(pool_count, 7_597);
    assert_eq!(pool_q, q_keys, "Q 清单与 L4 去向不一致");

    let mut manual_q = BTreeSet::new();
    for r in &manual {
        assert_eq!(r.len(), 3, "人工复核表列数");
        assert_eq!(r[1], "q_layer", "人工裁定应为 q_layer：{}", r[0]);
        assert!(!r[2].is_empty(), "人工复核应有备注：{}", r[0]);
        assert!(manual_q.insert(r[0]));
    }
    assert_eq!(manual_q, q_keys, "人工复核表与 Q 清单不一致");
}
