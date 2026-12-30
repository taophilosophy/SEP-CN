//! B3.1 逆向装配器 R（`specs/053-en-template-audit/bin/reassemble.py` 移植）。
//!
//! 收缩对 C∘R=id_md：R 只做 md→HTML 的右逆，求值交 `crate::yuanwen` 生产函数。
//! 与 Python 版逐字节对齐；歧义处按正文账（article-ledger）定位。
//!
//! 模块级可变状态在 Python 里是全局量，这里收进 [`Reassembler`]；入口
//! [`reassemble_article`] 每次新建实例，等价于 Python 的入口重置。

// 由原单文件按 ADR-0147（>2000 行模块拆分）拆分为子模块；行为与 crate 内路径不变。
use crate::assembly::ledger::table_spans;
use crate::assembly::strutil::py_isspace;
use crate::yuanwen;
use regex::Regex;
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

mod part_1;
mod part_2;
mod part_3;
mod part_4;
mod part_5;
mod part_6;
mod part_7;
pub(crate) use part_1::*;
pub(crate) use part_2::*;
pub(crate) use part_3::*;
pub(crate) use part_4::*;
pub(crate) use part_5::*;
pub(crate) use part_6::*;
pub(crate) use part_7::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("仓库根")
            .to_path_buf()
    }

    /// 独立临时目录（测试专用）：pid＋原子序号＋纳秒命名，`Drop` 时整目录清理。
    fn temp_root(label: &str) -> std::path::PathBuf {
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

    struct TempDirGuard(std::path::PathBuf);

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn escaped_literal_angles_roundtrip() {
        let md = "# T\n\npast \\<propositions\\> cannot change\n";
        let html = reassemble_article(md, &[], None);
        assert!(html.contains("past &lt;propositions&gt; cannot"), "html={html}");
        let md2 = convert_from_parts("t", "T", &[], &html, None);
        assert_eq!(md2.trim_end(), md.trim_end(), "md2={md2}");
    }

    #[test]
    fn quote_leading_blank_and_container_roundtrip() {
        // qualia-inverted 判例：引块前导空行紧贴列表时，不得把 `<br />` 与容器
        // 边界各发一个 `>`；单/双空行在列表前都应保持原运行长。
        for md in ["# T\n\n> intro\n>\n> * x\n", "# T\n\n>\n> intro\n>\n> * x\n"] {
            let html = reassemble_article(md, &[], None);
            let md2 = convert_from_parts("t", "T", &[], &html, None);
            let md2 = crate::yuanwen::normalize::normalize_markdown(&md2);
            assert_eq!(md2.trim_end(), md.trim_end(), "md={md:?}\nhtml={html:?}");
        }
    }

    #[test]
    fn lone_marker_lines_roundtrip() {
        // 孤立行尾标记＝空列表项（en 盘面 `*`／`5.` 即此形）：R 认列表项，
        // C 回写标记，normalize 归一到 `*`／`1.`（dharmakiirti、continuum 判例）。
        for (md, want) in [
            ("# T\n\na\n", "# T\n\na\n"),
            ("# T\n\na\n\n*\n\nb\n", "# T\n\na\n\n*\n\nb\n"),
            ("# T\n\na\n\n1.\n\nb\n", "# T\n\na\n\n1.\n\nb\n"),
            // 引块内空行：单空行紧邻列表是规范形（双空行已在语料规范化中重转为单）。
            ("# T\n\n> a\n>\n> 1. b\n", "# T\n\n> a\n>\n> 1. b\n"),
            ("# T\n\n> a\n>\n> b\n", "# T\n\n> a\n>\n> b\n"),
        ] {
            let html = reassemble_article(md, &[], None);
            let md2 = convert_from_parts("t", "T", &[], &html, None);
            let md2 = crate::yuanwen::normalize::normalize_markdown(&md2);
            assert_eq!(md2.trim_end(), want.trim_end(), "md={md:?}\nhtml={html:?}\nmd2={md2:?}");
        }
        let md = "# T\n\na\n\n\\*\n\nb\n\n5\\.\n\nc\n";
        let html = reassemble_article(md, &[], None);
        let md2 = convert_from_parts("t", "T", &[], &html, None);
        assert_eq!(md2.trim_end(), md.trim_end(), "html={html}\nmd2={md2}");
    }

    #[test]
    fn math_ampersand_roundtrip() {
        let md = "# T\n\nSo we know $R^{+}(a,d)\\mathbin{\\&} Rdb$. Now since $R$ is 1-1.\n";
        let html = reassemble_article(md, &[], None);
        let md2 = convert_from_parts("t", "T", &[], &html, None);
        assert_eq!(md2.trim_end(), md.trim_end(), "md2={md2}");
        // 同段两处 `\&`（一处带方括号）是 frege-theorem 的失败形态。
        let md = "# T\n\nfrom $R^{*}(a,b)$ that $\\exists z[R^{+}(a,z)\\mathbin{\\&} Rzb]$. So call it ‘$d$’. So we know $R^{+}(a,d)\\mathbin{\\&} Rdb$. Done.\n";
        let html = reassemble_article(md, &[], None);
        let md2 = convert_from_parts("t", "T", &[], &html, None);
        assert_eq!(md2.trim_end(), md.trim_end(), "md2={md2}");
    }

    #[test]
    fn escaped_brackets_in_link_label_stay_literal() {
        let md = "# Alpha\n\n[Galen](../g/galen.md) | [Ibn Sina \\[Avicenna\\]](../i/ibn-sina.md)\n";
        let html = reassemble_article(md, &[], None);
        assert!(html.contains("Ibn Sina [Avicenna]"), "html={html}");
        assert!(!html.contains("$$Avicenna$$"), "html={html}");
    }

    #[test]
    fn escaped_punct_is_tight_for_emphasis() {
        // femapproach-prag-cont 判例：`*\_Meets_OncoMouse*` 的星号紧贴 `\_` 占位符。
        for md in [
            "# T\n\nx *\\_Meets_OncoMouse* y\n",
            "# T\n\nx *\\_A* y\n",
            "# T\n\nx *A* y\n",
            "# T\n\nx \\_A y\n",
        ] {
            let html = reassemble_article(md, &[], None);
            println!("MD {:?} -> {:?}", md, html);
        }
        let md = "# T\n\nx *\\_Meets_OncoMouse* y\n";
        let html = reassemble_article(md, &[], None);
        assert!(html.contains("<em>_Meets_OncoMouse</em>"), "html={html}");
    }

    #[test]
    fn table_literal_dollars_roundtrip() {
        // dutch-book 的 `$\$0$`（行内数学体内字面美元）与 epistemology-bayesian
        // 表内嵌套 `\(…\)` 的 `$…$`。
        for md in [
            "# T\n\n<table class=\"x\"> <tr> <td colspan=\"2\">$\\$0$</td> </tr> </table>\n",
            "# T\n\n<table class=\"x\"> <tr> <td></td> <th>buy “win $100 if \\(\\neg A\\) is true” at $30</th> </tr> </table>\n",
        ] {
            let html = reassemble_article(md, &[], None);
            crate::yuanwen::table::set_special_tables_html(true);
            let md2 = convert_from_parts("t", "T", &[], &html, None);
            crate::yuanwen::table::set_special_tables_html(false);
            let md2 = crate::yuanwen::normalize::normalize_markdown(&md2);
            assert_eq!(md2.trim_end(), md.trim_end(), "md={md:?}\nhtml={html:?}\nmd2={md2:?}");
        }
    }

    #[test]
    fn issue69_roundtrip_families() {
        // issue #69（2026-12-24）：自动链接还原文字 URL、实体不预解码、单希腊命令补边界
        // 空白、上下标内 ASCII 字符实体化；与全库 B3.1 1877/0 同型的最小回归。
        for md in [
            "# T\n\nsee <https://example.org/a> and <www.example.org>.\n",
            "# T\n\nURL = <https&#58;//example.org/x>.\n",
            "# T\n\nif a conclusion $\\phi$ follows.\n",
            "# T\n\nabout 10<sup>9</sup> bits and *x*<sup>−1</sup> = 0.\n",
            "# T\n\ncofinality <sup>cf(δ)</sup> is fixed.\n",
        ] {
            let html = reassemble_article(md, &[], None);
            crate::yuanwen::table::set_special_tables_html(true);
            crate::yuanwen::inline::set_supsub_html(true);
            let md2 = convert_from_parts("t", "T", &[], &html, None);
            crate::yuanwen::table::set_special_tables_html(false);
            crate::yuanwen::inline::set_supsub_html(false);
            let md2 = crate::yuanwen::normalize::normalize_markdown(&md2);
            assert_eq!(md2.trim_end(), md.trim_end(), "md={md:?}\nhtml={html:?}\nmd2={md2:?}");
        }
    }

    #[test]
    fn raw_special_table_keeps_attributes() {
        let md = "# Alpha\n\nCaption paragraph.\n\n<table class=\"smaller\"> <thead> <tr> <td></td> <th>H</th> </tr> </thead> <tbody> <tr> <td>a</td> <td>b</td> </tr> </tbody> </table>\n";
        let html = reassemble_article(md, &[], None);
        assert!(html.contains("<table class=\"smaller\">"), "html={html}");
        crate::yuanwen::table::set_special_tables_html(true);
        let md2 = convert_from_parts("alpha", "Alpha", &[], &html, None);
        crate::yuanwen::table::set_special_tables_html(false);
        assert!(md2.contains("<table class=\"smaller\">"), "md2={md2}");
    }

    /// B3.1 往返不动点（ADR-0062／0063／0127 生产同视图）：直接调用
    /// `assemble roundtrip` 生产判官，读 git 跟踪的 `en/`＋`html/` 受控语料，
    /// 结果只落临时目录。unversioned 的 `state/t056-ra-fixtures` 及测试内
    /// 遮差补丁（链接目标、字面尖括号、数学边界空白归一）一并退役：缺失即失败，
    /// 不再静默 return 假装通过。
    #[test]
    fn en_corpus_roundtrip_is_fixpoint_via_production_judge() {
        let root = repo_root();
        let guard = TempDirGuard(temp_root("b31"));
        let out = guard.0.join("roundtrip.json");
        let slugs: Vec<String> = ["leucippus", "david", "evolution", "incommensurability", "action"]
            .into_iter()
            .map(str::to_string)
            .collect();
        let env = crate::assembly::cli::roundtrip(&root, &slugs, false, false, Some(&out));
        assert_eq!(env.exit_code, crate::EXIT_OK, "B3.1 判官异常：{:?}", env.errors);
        assert_eq!(env.data["total"], serde_json::json!(slugs.len()));
        assert_eq!(env.data["fail"], serde_json::json!(0), "B3.1 往返不等：{}", env.data);
        assert_eq!(
            env.data["skipped"],
            serde_json::json!(0),
            "B3.1 有件被跳过：{}",
            env.data
        );
        let payload: Value =
            serde_json::from_str(&std::fs::read_to_string(&out).expect("读往返结果")).expect("结果 JSON 非法");
        for entry in payload["entries"].as_array().expect("entries 数组") {
            assert_eq!(entry["ok"], serde_json::json!(true), "slug={}：{entry}", entry["slug"]);
            assert!(entry["skipped"].is_null(), "slug={} 被静默跳过：{entry}", entry["slug"]);
        }
    }
}
