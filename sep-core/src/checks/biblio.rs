//! 参考文献结构盘点与中文文献定位（自 `tools/biblio_audit.py` 迁移，T068）。
//!
//! 对 `html/<slug>/index.html` 的文献节（Bibliography 及变体标题）做三类盘点：
//! 标题变体与条目量、链接域分布、疑似中国文献三探针（汉字／典籍专名／作者位拼音姓氏）。
//! 纯分析工具，不做门禁；输出 JSON。

use crate::html_entities::unescape;
use crate::{EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

static H2_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<h2[^>]*>(.*?)</h2>").unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static LI_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<li[\s>]").unwrap());
static A_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)<a[^>]+href="(https?://[^"]+)""#).unwrap());
static CJK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u3400-\u9fff]").unwrap());
static KANA_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u3040-\u30ff]").unwrap());
static CLASSIC_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(Analects|Lun\s?yu|Mencius|Mengzi|Mozi|Zhuangzi|Laozi|Lao\s?Tzu|Daodejing|Tao\s?Te\s?Ching|Xunzi|Han\s?Feizi|Yijing|I\s?Ching|Huainanzi|Shiji|Liezi|Guanzi|Chunqiu|Gongsun\s?Long|Wang\s?Yangming|Zhu\s?Xi|Xiong\s?Shili|Feng\s?Youlan|Hu\s?Shih|Liang\s?Shuming|Zhang\s?Dongsun|Nishida|Dogen)\b",
    )
    .unwrap()
});
static AUTHORPOS_RE: LazyLock<Regex> = LazyLock::new(|| {
    let surname = "Cai|Cao|Chang|Chao|Chen|Cheng|Cheung|Chiang|Chong|Chu|Chuan|Chung|Dong|Feng|Gao|Gong|Guo|Han|Hong|Hsieh|Hsiao|Hsu|Hu|Hua|Huang|Hui|Hung|Ji|Jia|Jiang|Jin|Kong|Kung|Kwong|Lao|Lei|Li|Liang|Liao|Lin|Ling|Liu|Lo|Long|Lu|Luo|Mei|Meng|Mi|Miao|Mo|Mou|Ni|Nie|Niu|Ou|Pan|Pang|Peng|Pi|Qi|Qian|Qin|Qiu|Qu|Ren|Ruan|Shang|Shao|Shen|Sheng|Shi|Shou|Shu|Si|Song|Su|Sui|Sun|Tai|Tan|Tang|Tao|Teng|Tian|Ting|Tong|Tu|Wan|Wang|Wei|Wen|Wong|Wu|Xi|Xia|Xiang|Xiao|Xie|Xin|Xing|Xiong|Xu|Xue|Yan|Yang|Yao|Ye|Yi|Yin|Ying|Yong|You|Yu|Yuan|Yue|Yun|Zeng|Zha|Zhai|Zhang|Zhao|Zhen|Zheng|Zhong|Zhou|Zhu|Zhuang|Zou";
    Regex::new(&format!(r"\b(?:{surname}),\s*[A-Z]\.")).unwrap()
});

/// 文献节标题正典（键匹配用 lower，值与 Python 版顺序一致）。
const HEADING_CANON: [(&str, &str); 7] = [
    ("bibliography", "Bibliography"),
    ("secondary literature", "Secondary Literature"),
    ("primary literature", "Primary Literature"),
    ("references", "References"),
    ("further reading", "Further Reading"),
    ("recommended reading", "Recommended Reading"),
    ("selected bibliography", "Selected Bibliography"),
];

fn netloc(url: &str) -> String {
    let Some((_, rest)) = url.split_once("://") else {
        return String::new();
    };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    rest[..end].to_string()
}

fn probe_text(text: &str) -> Value {
    let classics: std::collections::BTreeSet<&str> = CLASSIC_RE.find_iter(text).map(|m| m.as_str()).collect();
    json!({
        "cjk": CJK_RE.is_match(text),
        "kana": KANA_RE.is_match(text),
        "classic_hits": classics.into_iter().collect::<Vec<_>>(),
        "authorpos_hits": AUTHORPOS_RE.find_iter(text).count(),
    })
}

fn likely_chinese(probe: &Value) -> bool {
    probe["cjk"].as_bool().unwrap_or(false)
        || probe["classic_hits"].as_array().is_some_and(|a| !a.is_empty())
        || probe["authorpos_hits"].as_u64().unwrap_or(0) >= 2
}

/// 按首次出现顺序计数的 top-N（对齐 Python Counter.most_common 的稳定排序）。
fn top_domains(seg: &str, n: usize) -> (usize, Vec<(String, usize)>) {
    let mut order: Vec<String> = Vec::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for cap in A_RE.captures_iter(seg) {
        let host = netloc(&cap[1]);
        if !counts.contains_key(&host) {
            order.push(host.clone());
        }
        *counts.entry(host).or_insert(0) += 1;
    }
    let total: usize = counts.values().sum();
    let mut items: Vec<(String, usize)> = order
        .into_iter()
        .map(|h| {
            let c = counts[&h];
            (h, c)
        })
        .collect();
    items.sort_by_key(|x| std::cmp::Reverse(x.1));
    items.truncate(n);
    (total, items)
}

fn canon_heading(text: &str) -> Option<&'static str> {
    let low = text.to_lowercase();
    HEADING_CANON
        .iter()
        .find(|(k, _)| low == *k || low.starts_with(k))
        .map(|(_, v)| *v)
}

fn analyze_slug(root: &Path, slug: &str) -> Option<Value> {
    let p = root.join("html").join(slug).join("index.html");
    let raw = std::fs::read_to_string(p).ok()?;
    let html = unescape(&raw);
    let heads: Vec<(usize, String)> = H2_RE
        .captures_iter(&html)
        .map(|cap| {
            let whole = cap.get(0).map_or(0, |m| m.start());
            let text = TAG_RE.replace_all(&cap[1], "").trim().to_string();
            (whole, text)
        })
        .collect();
    let mut sections = Vec::new();
    for (i, (pos, text)) in heads.iter().enumerate() {
        let Some(canon) = canon_heading(text) else {
            continue;
        };
        let end = heads.get(i + 1).map_or(html.len(), |(p, _)| *p);
        let seg = &html[*pos..end];
        let plain = TAG_RE.replace_all(seg, "").to_string();
        let probe = probe_text(&plain);
        let (links, tops) = top_domains(seg, 4);
        let top_map: serde_json::Map<String, Value> = tops.into_iter().map(|(k, v)| (k, json!(v))).collect();
        sections.push(json!({
            "heading": canon,
            "items": LI_RE.find_iter(seg).count(),
            "links": links,
            "top_domains": Value::Object(top_map),
            "probe": probe,
            "likely_chinese": likely_chinese(&probe),
        }));
    }
    if sections.is_empty() {
        return None;
    }
    Some(json!({"slug": slug, "sections": sections}))
}

pub fn run(root: &Path, slugs: &[String], all: bool) -> Envelope {
    let entries_text = std::fs::read_to_string(root.join("baseline/entries.json"));
    let base_slugs: Vec<String> = entries_text
        .as_deref()
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(t).ok())
        .and_then(|v| {
            let arr = v.get("entries")?.as_array()?;
            Some(
                arr.iter()
                    .filter_map(|r| r.get("slug").and_then(|s| s.as_str()).map(str::to_string))
                    .collect::<Vec<String>>(),
            )
        })
        .unwrap_or_default();
    let targets: Vec<String> = if !slugs.is_empty() {
        slugs.to_vec()
    } else if all {
        base_slugs
    } else {
        return Envelope::new("audit.biblio", EXIT_INPUT_MISSING).with_errors(vec![crate::Diagnostic::error(
            "E_INPUT_MISSING",
            "用法：sep audit biblio <slug>... | --all",
        )]);
    };
    let mut flagged = Vec::new();
    let errors: Vec<Value> = Vec::new();
    let mut total_items = 0usize;
    let mut domain_order: Vec<String> = Vec::new();
    let mut domain_counts: HashMap<String, usize> = HashMap::new();
    for slug in &targets {
        let Some(r) = analyze_slug(root, slug) else {
            continue;
        };
        let Some(sections) = r.get("sections").and_then(|v| v.as_array()) else {
            continue;
        };
        let mut any_flagged = false;
        for sec in sections {
            total_items += sec["items"].as_u64().unwrap_or(0) as usize;
            if let Some(tops) = sec["top_domains"].as_object() {
                for (dom, n) in tops {
                    let n = n.as_u64().unwrap_or(0) as usize;
                    if !domain_counts.contains_key(dom) {
                        domain_order.push(dom.clone());
                    }
                    *domain_counts.entry(dom.clone()).or_insert(0) += n;
                }
            }
            if sec["likely_chinese"].as_bool().unwrap_or(false) {
                any_flagged = true;
            }
        }
        if any_flagged {
            flagged.push(r);
        }
    }
    let mut domain_items: Vec<(String, usize)> = domain_order
        .into_iter()
        .map(|d| {
            let c = domain_counts[&d];
            (d, c)
        })
        .collect();
    domain_items.sort_by_key(|x| std::cmp::Reverse(x.1));
    domain_items.truncate(12);
    let top: serde_json::Map<String, Value> = domain_items.into_iter().map(|(k, v)| (k, json!(v))).collect();
    Envelope::new("audit.biblio", EXIT_OK).with_data(json!({
        "ran_at": crate::checks::en_source::utc_now_iso(),
        "audited": targets.len(),
        "total_items": total_items,
        "flagged_entries": flagged.len(),
        "top_link_domains": Value::Object(top),
        "flagged": flagged,
        "errors": errors,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn netloc_parsing() {
        assert_eq!(netloc("https://doi.org/10.1000/x"), "doi.org");
        assert_eq!(netloc("http://ctext.org/analects?x=1"), "ctext.org");
        assert_eq!(netloc("not a url"), "");
    }

    #[test]
    fn probe_detects_classics() {
        let p = probe_text("See the Analects and Mencius, Wang Yangming.");
        assert!(p["classic_hits"].as_array().is_some_and(|a| a.len() >= 3));
        assert!(likely_chinese(&p));
        let q = probe_text("Chen, J. (2001). 中国哲学.");
        assert!(likely_chinese(&q));
        let plain = probe_text("Smith, J. (2001). A plain English article.");
        assert!(!likely_chinese(&plain));
    }

    #[test]
    fn top_domains_stable_ties() {
        let seg = r#"<a href="https://b.org/x">1</a><a href="https://a.org/y">2</a><a href="https://b.org/z">3</a>"#;
        let (total, tops) = top_domains(seg, 4);
        assert_eq!(total, 3);
        assert_eq!(tops[0], ("b.org".to_string(), 2));
        assert_eq!(tops[1], ("a.org".to_string(), 1));
    }

    // 073-A3.1：对齐 `test_biblio_audit.py` 的探针口径。

    #[test]
    fn probe_cjk_and_kana() {
        let p = probe_text("Yan Buke 阎步克, 2001, 《乐师与史官》");
        assert_eq!(p["cjk"], true);
        assert_eq!(p["kana"], false);
        assert!(likely_chinese(&p));
        assert_eq!(probe_text("Kasulis 2002, ほとけ")["kana"], true);
    }

    #[test]
    fn probe_classic_terms() {
        let p = probe_text("Analects 2.3; Zhuangzi, ch. 2; Daodejing");
        let hits = p["classic_hits"].as_array().cloned().unwrap_or_default();
        let joined = hits.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join("|");
        assert!(joined.contains("Analects"), "{joined}");
        assert!(joined.contains("Zhuangzi"), "{joined}");
        assert!(likely_chinese(&p));
    }

    #[test]
    fn probe_authorpos_threshold() {
        let one = probe_text("Long, A. A., 1986, ...");
        assert_eq!(one["authorpos_hits"], 1);
        assert!(!likely_chinese(&one), "单个作者位姓氏不判中");
        let two = probe_text("Long, A. A., 1986. Wang, K., 1999.");
        assert!(two["authorpos_hits"].as_u64().unwrap_or(0) >= 2);
        assert!(likely_chinese(&two));
    }

    #[test]
    fn probe_english_biblio_clean() {
        let p = probe_text("Achinstein, P., 2001. The Book of Evidence, Oxford.");
        assert!(!likely_chinese(&p));
    }

    // ---- 080 补遗：标题归一、单件分析与 run 汇总 ----

    #[test]
    fn canon_heading_variants() {
        assert_eq!(canon_heading("Bibliography"), Some("Bibliography"));
        assert_eq!(canon_heading("bibliography of works"), Some("Bibliography"));
        assert_eq!(canon_heading("Secondary Literature"), Some("Secondary Literature"));
        assert_eq!(canon_heading("Other Sections"), None);
    }

    #[test]
    fn analyze_slug_sections_links_and_probe() {
        let root = std::env::temp_dir().join(format!(
            "sep-biblio-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let dir = root.join("html/alpha");
        std::fs::create_dir_all(&dir).unwrap();
        let html = "\
<html><body>
<h2 id=\"Bib\">Bibliography</h2>
<ul>
<li><a href=\"https://doi.org/10.1000/x\">doi</a></li>
<li><a href=\"https://ctext.org/analects\">Analects</a> 中国哲学 阎步克</li>
</ul>
<h2>Secondary Literature</h2>
<p><a href=\"https://doi.org/10.1000/y\">More</a></p>
<h2>Other</h2>
<p>ignored</p>
</body></html>";
        std::fs::write(dir.join("index.html"), html).unwrap();
        let r = analyze_slug(&root, "alpha").expect("analysis");
        let secs = r["sections"].as_array().unwrap();
        assert_eq!(secs.len(), 2);
        assert_eq!(secs[0]["heading"], "Bibliography");
        assert_eq!(secs[0]["items"], 2);
        assert_eq!(secs[0]["links"], 2);
        assert_eq!(secs[0]["top_domains"]["doi.org"], 1);
        assert_eq!(secs[0]["top_domains"]["ctext.org"], 1);
        assert_eq!(secs[0]["likely_chinese"], true);
        assert_eq!(secs[1]["heading"], "Secondary Literature");
        assert_eq!(secs[1]["likely_chinese"], false);
        // 缺文件 / 无正典标题
        assert!(analyze_slug(&root, "ghost").is_none());
        std::fs::create_dir_all(root.join("html/empty")).unwrap();
        std::fs::write(root.join("html/empty/index.html"), "<h2>Intro</h2>").unwrap();
        assert!(analyze_slug(&root, "empty").is_none());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn run_aggregates_slugs_and_flags() {
        let root = std::env::temp_dir().join(format!(
            "sep-biblio-run-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        for (slug, body) in [
            ("alpha", "<h2>Bibliography</h2><ul><li>阎步克 中国哲学</li></ul>"),
            (
                "beta",
                "<h2>References</h2><ul><li><a href=\"https://doi.org/1\">x</a></li><li><a href=\"https://doi.org/2\">y</a></li></ul>",
            ),
        ] {
            let d = root.join("html").join(slug);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("index.html"), body).unwrap();
        }
        std::fs::create_dir_all(root.join("baseline")).unwrap();
        std::fs::write(
            root.join("baseline/entries.json"),
            json!({"entries": [{"slug": "alpha"}, {"slug": "beta"}]}).to_string(),
        )
        .unwrap();
        let env = run(
            &root,
            &["alpha".to_string(), "beta".to_string(), "ghost".to_string()],
            false,
        );
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let data = &env.data;
        assert_eq!(data["audited"], 3);
        assert_eq!(data["total_items"], 3);
        assert_eq!(data["flagged_entries"], 1);
        assert_eq!(data["top_link_domains"]["doi.org"], 2);
        assert_eq!(data["flagged"][0]["slug"], "alpha");
        // --all 走 baseline 清单
        let env = run(&root, &[], true);
        assert_eq!(env.data["audited"], 2);
        assert_eq!(env.data["flagged_entries"], 1);
        // 无 slug 且非 all → 用法错误
        let env = run(&root, &[], false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        std::fs::remove_dir_all(&root).ok();
    }
}
