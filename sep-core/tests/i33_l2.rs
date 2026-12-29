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
    let root = repo_root();
    let path = root.join("specs/073-residual-consolidation/results/pool-l2.tsv");
    let actual = fs::read_to_string(&path).expect("读 pool-l2.tsv 失败");
    let lines: Vec<&str> = actual.lines().collect();
    assert_eq!(lines.first(), Some(&"key\tfreq\tfirst_source\trecorded"));
    assert_eq!(lines.len(), 1 + 8_325, "L2 应有 8,325 数据行");

    let persons = fs::read_to_string(root.join("baseline/termbase/persons.tbx")).expect("读 persons.tbx 失败");
    let pkeys: std::collections::BTreeSet<String> = person_keys(&persons).into_iter().collect();
    // 2026-12-29：I-c b3 人名收口新增 17 位（persons 4,935 → 4,952），其中 11 位本在 L2 差集内；
    // 同日后段再入 8 位（4,952 → 4,960，Boden／Tuomela／Miller／Damon／Prah Ruger／Agnesina／
    // Talbot／Desmaizeaux），均不属 L2 差集，命中数不变。
    assert_eq!(pkeys.len(), 4_960);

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
    assert_eq!(rows.len(), 8_325);

    let mut recorded = 0usize;
    for (i, (key, freq, first)) in rows.iter().enumerate() {
        let yes = pkeys.contains(&norm_key(key));
        if yes {
            recorded += 1;
        }
        let expected = format!("{key}\t{freq}\t{first}\t{}", if yes { "yes" } else { "no" });
        assert_eq!(lines[i + 1], expected, "第 {} 行不一致", i + 2);
    }
    // 2026-12-29 I-c b3 新增 17 人后，差集命中由 1（Henry VIII）增至 12
    // （另 11 人：Bertrando Spaventa／Claudia Card／Peter Vanderschraaf／John Gray／
    // Rahel Jaeggi／Stephen Wolfram／Stevan Harnad／Grant Lamond／William Morris／
    // Silvio Spaventa／Stephen Langton）。
    assert_eq!(recorded, 12, "差集命中者应为 12（Henry VIII＋b3 新登 11 人）");
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("Henry VIII\t") && l.ends_with("\tyes")),
        "Henry VIII 应标已收录"
    );
}
