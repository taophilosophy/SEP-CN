//! B3 装配链（T056）：页面版式、补丁池、正文装配与 R(md) 逆向装配。
//!
//! 迁移纪律：逐模块对照 `specs/053-en-template-audit/bin/*.py`，先模块后 CLI；
//! 试金石 `leucippus`／`david`／`evolution`／`incommensurability`（补丁件）。

pub mod codec;
pub mod difflib;
pub mod page_layout;
pub mod pool;
pub mod strutil;

#[cfg(test)]
mod parity_tests {
    use super::page_layout::{parse_copyright, read, render_copyright, render_meta_block, split_page};
    use super::pool::DICT_FILE;
    use std::path::PathBuf;

    const TRIAL: [&str; 4] = ["leucippus", "david", "evolution", "incommensurability"];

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
}
