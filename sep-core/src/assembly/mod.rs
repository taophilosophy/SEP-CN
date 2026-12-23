//! B3 装配链（T056）：页面版式、补丁池、正文装配与 R(md) 逆向装配。
//!
//! 迁移纪律：逐模块对照 `specs/053-en-template-audit/bin/*.py`，先模块后 CLI；
//! 试金石 `leucippus`／`david`／`evolution`／`incommensurability`（补丁件）。

pub mod article;
pub mod article_ledger_extract;
pub mod cli;
pub mod codec;
pub mod difflib;
pub mod layout_extract;
pub mod ledger;
pub mod page;
pub mod page_layout;
pub mod pool;
pub mod reassemble;
pub mod strutil;

#[cfg(test)]
mod parity_tests {
    use super::page_layout::{parse_copyright, read, render_copyright, render_meta_block, split_page};
    use super::pool::DICT_FILE;
    use std::path::PathBuf;

    const TRIAL: [&str; 4] = ["leucippus", "david", "evolution", "incommensurability"];
    const AB_EXTRA: [&str; 4] = ["feminist-science", "friedrich-lange", "plato-ethics", "realism"];

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("仓库根")
            .to_path_buf()
    }

    #[test]
    fn real_pages_split_meta_and_copyright() {
        let root = repo_root();
        for slug in TRIAL {
            let p = root.join("html").join(slug).join("index.html");
            let raw = read(&p).expect("读 H0");
            let sp = split_page(&raw).expect("切分");
            let first = |name: &str| -> String {
                sp.metas
                    .iter()
                    .find(|(k, _)| k == name)
                    .map(|(_, v)| v.clone())
                    .unwrap_or_default()
            };
            let authors: Vec<String> = sp
                .metas
                .iter()
                .filter(|(k, _)| k == "citation_author")
                .map(|(_, v)| v.clone())
                .collect();
            let rendered = render_meta_block(
                &first("citation_title"),
                &authors,
                &first("citation_publication_date"),
                &first("DCTERMS.issued"),
                &first("DCTERMS.modified"),
            );
            assert_eq!(rendered, sp.meta_block, "{slug} meta 块");
            if let Some((year, cauth)) = parse_copyright(&sp.post) {
                assert!(sp.post.contains(&render_copyright(&year, &cauth)), "{slug} 版权块可逆");
            }
        }
    }

    #[test]
    fn real_dict_loads_and_verifies() {
        let root = repo_root();
        let entries = super::codec::load_dict(&root.join(DICT_FILE)).expect("字典自校验");
        assert!(!entries.is_empty());
    }

    #[test]
    fn article_build_matches_python_fixtures() {
        let dir = repo_root().join("state").join("t056-ab-fixtures");
        if !dir.exists() {
            eprintln!("跳过：无 state/t056-ab-fixtures（本地生成，不入库）");
            return;
        }
        for slug in TRIAL.into_iter().chain(AB_EXTRA) {
            let flat = std::fs::read_to_string(dir.join(format!("{slug}.flat.html"))).expect("flat");
            let ledger: serde_json::Value = serde_json::from_str(
                &std::fs::read_to_string(dir.join(format!("{slug}.ledger.json"))).expect("ledger"),
            )
            .expect("ledger json");
            let expected = std::fs::read_to_string(dir.join(format!("{slug}.expected.html"))).expect("expected");
            let got = super::article::build(&flat, &ledger).expect("build");
            if got != expected {
                let a: Vec<char> = got.chars().collect();
                let b: Vec<char> = expected.chars().collect();
                let mut i = 0;
                while i < a.len() && i < b.len() && a[i] == b[i] {
                    i += 1;
                }
                let ctx = |v: &[char]| -> String {
                    let s = i.saturating_sub(40);
                    let e = (i + 80).min(v.len());
                    v[s..e].iter().collect()
                };
                panic!(
                    "{slug} 正文装配不等：len {} vs {}，首差 @{i}\nrust: {:?}\npython: {:?}",
                    a.len(),
                    b.len(),
                    ctx(&a),
                    ctx(&b)
                );
            }
        }
    }
}
