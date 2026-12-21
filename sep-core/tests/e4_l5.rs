//! E4 L5 原文层验收复核（只读）：5,294 条 0 未分；新登记有 owner/date；100 条 und 复核可复核。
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
fn l5_pool_all_decided_and_und_review_complete() {
    let base = repo_root().join("specs/073-residual-consolidation/results");
    let pool = fs::read_to_string(base.join("pool-l5.tsv")).expect("读 pool-l5.tsv 失败");
    let pool = rows(&pool);
    assert_eq!(pool.len(), 5_294);
    let (mut new_candidate, mut pool_n, mut person_like, mut work_like, mut registered, mut registered_by_text) =
        (0, 0, 0, 0, 0, 0);
    for r in &pool {
        assert_eq!(r.len(), 12, "L5 列数");
        assert!(!r[0].is_empty() && !r[1].is_empty() && !r[8].is_empty());
        match r[8] {
            "new_candidate" => {
                new_candidate += 1;
                assert!(
                    !r[10].is_empty() && !r[11].is_empty(),
                    "new_candidate 缺 owner/date：{}",
                    r[0]
                );
            }
            "pool" => pool_n += 1,
            "person_like" => person_like += 1,
            "work_like" => work_like += 1,
            "registered" => {
                registered += 1;
                if r[5].is_empty() {
                    assert!(r[9].contains("中文译名"), "registered 缺 TBX 溯源：{}", r[0]);
                    registered_by_text += 1;
                } else {
                    assert!(!r[6].is_empty(), "registered 缺 tbx_key：{}", r[0]);
                }
            }
            other => panic!("未知 decision：{other}"),
        }
    }
    assert_eq!(
        (
            new_candidate,
            pool_n,
            person_like,
            work_like,
            registered,
            registered_by_text
        ),
        (2_768, 1_970, 228, 164, 164, 22)
    );

    let review = fs::read_to_string(base.join("l5-und-review.tsv")).expect("读 l5-und-review.tsv 失败");
    let review = rows(&review);
    assert_eq!(review.len(), 100);
    let (mut add_original, mut keep_dash) = (0, 0);
    let mut ids = BTreeSet::new();
    for r in &review {
        assert_eq!(r.len(), 8, "und 复核列数");
        assert!(!r[0].is_empty() && !r[1].is_empty() && !r[7].is_empty());
        assert!(ids.insert(r[0]), "und 复核 id 重复");
        match r[6] {
            "add_original" => {
                add_original += 1;
                assert!(!r[4].is_empty() && !r[5].is_empty(), "补列缺 lang/term");
            }
            "keep_dash" => keep_dash += 1,
            other => panic!("未知 und decision：{other}"),
        }
    }
    assert_eq!((add_original, keep_dash), (68, 32));
}

#[test]
fn e4_add_original_rows_written_to_tbx() {
    let root = repo_root();
    let review = fs::read_to_string(root.join("specs/073-residual-consolidation/results/l5-und-review.tsv"))
        .expect("读 l5-und-review.tsv 失败");
    let parsed =
        sep_core::termbase::tbx::parse(&root.join("baseline/termbase/terms.tbx")).expect("解析 terms.tbx 失败");
    let mut checked = 0usize;
    for r in rows(&review) {
        assert_eq!(r.len(), 8, "und 复核列数");
        if r[6] != "add_original" {
            continue;
        }
        let rec = parsed
            .records
            .iter()
            .find(|x| x.key == r[1])
            .unwrap_or_else(|| panic!("TBX 缺键：{}", r[1]));
        assert_eq!(rec.source, r[5], "原文列未落库：{}", r[1]);
        assert_eq!(rec.source_lang, r[4], "源语未落库：{}", r[1]);
        checked += 1;
    }
    assert_eq!(checked, 68);
}
