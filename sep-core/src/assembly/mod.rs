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

    /// B3.2 页面级判定（ADR-0077／ADR-0127 生产同视图）：直接调用
    /// `assemble page` 只读判官，读 git 跟踪的版式账、骨架、结构账与 `en/`／`html/`
    /// 受控语料，结果只落临时目录；断言受控试金石 slug 的页面状态为
    /// `rule`（装配即等）或 `pool`（补集池后逐字节等），不依赖不入库的
    /// `state/t056-ab-fixtures`，也不存在缺失即静默 return 的假绿路径。
    #[test]
    fn page_assembly_status_is_rule_or_pool_on_curated_slugs() {
        let root = repo_root();
        let guard = TempDirGuard(temp_root("b32"));
        let out = guard.0.join("page.json");
        let slugs: Vec<String> = TRIAL.into_iter().map(str::to_string).collect();
        let env = super::cli::page(&root, &slugs, false, false, false, Some(&out));
        assert_eq!(env.exit_code, crate::EXIT_OK, "B3.2 判官异常：{:?}", env.errors);
        assert_eq!(env.data["total"], serde_json::json!(slugs.len()));
        let payload: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&out).expect("读页面判定结果")).expect("结果 JSON 非法");
        for entry in payload["entries"].as_array().expect("entries 数组") {
            let status = entry["status"].as_str().unwrap_or("");
            assert!(
                matches!(status, "rule" | "pool"),
                "slug={} 状态 {status}：页面装配退化（非规则/池等值），{}",
                entry["slug"],
                entry
            );
        }
    }

    /// 独立临时目录（测试专用）：pid＋原子序号＋纳秒命名，`Drop` 时整目录清理。
    fn temp_root(label: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sep-{label}-{}-{seq}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("建临时目录");
        dir
    }

    struct TempDirGuard(PathBuf);

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}
