//! E2 L3 书名／刊名分层验收复核（只读）：20,140 条皆有 decision；入册候选有正文用例。
#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("sep-core 的父目录是仓库根")
        .to_path_buf()
}

#[test]
fn l3_pool_decisions_and_catalog_evidence() {
    let path = repo_root().join("specs/073-residual-consolidation/results/pool-l3.tsv");
    let text = fs::read_to_string(path).expect("读 pool-l3.tsv 失败");
    let rows: Vec<Vec<&str>> = text.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    assert_eq!(rows.len(), 20_140);
    let (mut in_catalog, mut deferred, mut registered) = (0, 0, 0);
    for r in &rows {
        assert_eq!(r.len(), 10, "L3 列数");
        assert!(!r[0].is_empty() && !r[4].is_empty() && !r[5].is_empty());
        match r[5] {
            "in_catalog" => {
                in_catalog += 1;
                assert!(!r[7].is_empty(), "in_catalog 缺正文用例来源：{}", r[0]);
                assert!(!r[8].is_empty() && !r[9].is_empty(), "in_catalog 缺 owner/date");
                assert!(
                    r[3].parse::<u32>().is_ok_and(|w| w > 0 && w <= 4),
                    "疑似整句/长题：{}",
                    r[0]
                );
                assert!(!r[6].is_empty());
            }
            "deferred" => {
                deferred += 1;
                assert!(!r[6].is_empty(), "deferred 缺判据说明：{}", r[0]);
            }
            "registered" => registered += 1,
            other => panic!("未知 decision：{other}"),
        }
    }
    assert_eq!((in_catalog, deferred, registered), (1_165, 18_926, 49));
}
