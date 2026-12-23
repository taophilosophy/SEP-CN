//! I31 别名归并复核（只读）：persons 多值 alias 与两表别名链交叉核。
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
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

fn field(block: &str, kind: &str) -> String {
    let needle = format!("<descrip type=\"{kind}\">");
    let Some(start) = block.find(&needle) else {
        return String::new();
    };
    let after = &block[start + needle.len()..];
    let Some(end) = after.find("</descrip>") else {
        return String::new();
    };
    xml_unescape(&after[..end])
}

fn entries(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for part in text.split("<conceptEntry").skip(1) {
        let Some(end) = part.find("</conceptEntry>") else {
            continue;
        };
        let block = &part[..end];
        out.push((field(block, "key"), field(block, "alias")));
    }
    out
}

fn aliases(alias: &str) -> Vec<&str> {
    alias.split('；').map(str::trim).filter(|s| !s.is_empty()).collect()
}

fn strip_note(alias: &str) -> &str {
    if alias.ends_with('）')
        && let Some(i) = alias.rfind('（')
    {
        return alias[..i].trim();
    }
    alias
}

#[test]
fn multi_value_person_aliases_have_no_cross_name_collision() {
    let root = repo_root();
    let terms = entries(&fs::read_to_string(root.join("baseline/termbase/terms.tbx")).expect("读 terms.tbx 失败"));
    let persons =
        entries(&fs::read_to_string(root.join("baseline/termbase/persons.tbx")).expect("读 persons.tbx 失败"));

    let mut all: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();
    for (table, rows) in [("term", &terms), ("person", &persons)] {
        for (key, alias) in rows {
            all.entry(norm_key(key))
                .or_default()
                .insert((table.to_string(), key.clone()));
            for a in aliases(alias) {
                all.entry(norm_key(a))
                    .or_default()
                    .insert((table.to_string(), key.clone()));
            }
        }
    }

    let multi: Vec<(String, String)> = persons
        .iter()
        .filter(|(_, alias)| alias.contains('；'))
        .cloned()
        .collect();
    assert_eq!(multi.len(), 5, "persons 多值 alias 应为 5 条");

    for (key, alias) in &multi {
        for a in aliases(alias) {
            for form in [a, strip_note(a)] {
                let Some(hits) = all.get(&norm_key(form)) else {
                    continue;
                };
                assert_eq!(hits.iter().filter(|(t, k)| *t == "person" && k == key).count(), 1);
                let others: Vec<_> = hits.iter().filter(|(t, k)| !(*t == "person" && k == key)).collect();
                assert!(others.is_empty(), "{key} 的别名 {a} 撞其他键：{others:?}");
            }
        }
    }
    assert!(
        multi
            .iter()
            .any(|(k, _)| k == "Cordemoy, Géraud de / Géraud de Cordemoy"),
        "应包含 Cordemoy 多值行"
    );
}
