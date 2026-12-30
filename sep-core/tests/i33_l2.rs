//! I33 L2 人名差集复核（只读）：`results/pool-l2.tsv` 与当前池／persons.tbx 折叠键一致。
#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};

use sep_core::termbase::fold::norm_key;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("sep-core 的父目录是仓库根")
        .to_path_buf()
}

fn xml_unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn person_keys(text: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let needle = "<descrip type=\"key\">";
    let mut rest = text;
    while let Some(start) = rest.find(needle) {
        let after = &rest[start + needle.len()..];
        let Some(end) = after.find("</descrip>") else {
            break;
        };
        keys.push(norm_key(&xml_unescape(&after[..end])));
        rest = &after[end + "</descrip>".len()..];
    }
    keys
}

#[test]
fn pool_l2_recomputes_from_current_pool_and_persons() {
    // 2026-12-30 用户裁定：本测试由「精确快照断言」改为「结构判据」。
    //
    // 原断言把池 `new` + `person` 的 8,325 行录为契约，任何合法数据变动即红
    // （P0-4 池回写 614 条入册后降为 8,248，含 77 条 person 型）。要检的是
    // 「pool-l2.tsv 与当前池／persons.tbx 逐行一致（派生视图未陈旧）」，
    // 不是「池没变过」。故：
    //   - 不再断言具体行数与 persons 键数（漂移值）；
    //   - 仍逐行比对（行序、freq、first_source、recorded 全部按当前池重算）；
    //   - 另加结构断言：行数>0、recorded=yes 与重算一致、必有表头。
    let root = repo_root();
    let path = root.join("specs/073-residual-consolidation/results/pool-l2.tsv");
    let actual = fs::read_to_string(&path).expect("读 pool-l2.tsv 失败");
    let lines: Vec<&str> = actual.lines().collect();
    assert_eq!(lines.first(), Some(&"key\tfreq\tfirst_source\trecorded"));

    let persons = fs::read_to_string(root.join("baseline/termbase/persons.tbx")).expect("读 persons.tbx 失败");
    let pkeys: std::collections::BTreeSet<String> = person_keys(&persons).into_iter().collect();
    // persons 键为非空即可；具体条数随人名线推进而变，不作精确断言。
    assert!(!pkeys.is_empty(), "persons.tbx 折叠键集合为空，疑似解析退化");

    let pool: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("tasks/term-pool.json")).expect("读 term-pool.json 失败"))
            .expect("解析 term-pool.json 失败");
    let mut rows: Vec<(&str, u64, &str)> = pool["candidates"]
        .as_array()
        .expect("candidates 数组")
        .iter()
        .filter(|c| c["status"].as_str() == Some("new") && c["type"].as_str() == Some("person"))
        .map(|c| {
            (
                c["en"].as_str().unwrap_or(""),
                c["freq"].as_u64().unwrap_or(0),
                c["sources"]
                    .as_array()
                    .and_then(|a| a.first())
                    .and_then(|s| s.as_str())
                    .unwrap_or(""),
            )
        })
        .collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    // 结构断言：非空（行数随池合法变动而变，不再精确断言 8,325）。
    assert!(
        !rows.is_empty(),
        "池中 new+person 候选为空，疑似 status 判据或池解析退化"
    );
    // 派生视图须与重算集合同长（逐行比对前先对齐长度，避免越界 panic 掩盖真实差异）。
    assert_eq!(
        lines.len(),
        1 + rows.len(),
        "pool-l2.tsv 行数与当前池重算不一致（派生视图陈旧，须重跑 i33_l2_regen.js）"
    );

    let mut recorded = 0usize;
    for (i, (key, freq, first)) in rows.iter().enumerate() {
        let yes = pkeys.contains(&norm_key(key));
        if yes {
            recorded += 1;
        }
        let expected = format!("{key}\t{freq}\t{first}\t{}", if yes { "yes" } else { "no" });
        assert_eq!(lines[i + 1], expected, "第 {} 行不一致", i + 2);
    }
    // 结构断言：命中数由重算得出，与文件里 yes 的行数一致（即派生视图未脱钩）。
    let file_yes = lines.iter().filter(|l| l.ends_with("\tyes")).count();
    assert_eq!(recorded, file_yes, "重算命中数与文件 yes 行数不一致");
    assert!(recorded > 0, "差集命中为 0，疑似折叠键口径退化");
    // 关键词锚点：Henry VIII 为人名线已知在册条目，用作折叠命中链路的固定探针。
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("Henry VIII\t") && l.ends_with("\tyes")),
        "Henry VIII 应标已收录"
    );
}
