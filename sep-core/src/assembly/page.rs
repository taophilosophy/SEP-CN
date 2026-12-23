//! B3.2 页面级逆向装配（`specs/053-en-template-audit/bin/page_assemble.py` 移植）。
//!
//! 装配链：骨架模板(head/pre/post) ＋ 版式账 ⊕ 正文段（R(md)＋结构账）。
//! 验收：`sha256(page ⊕ 补集池) == sha256(html/<slug>/index.html)`。
//! 状态：rule（规则装配即等）／pool（加补集池后等）／gap（仍有文字层差）。

use crate::assembly::{article, page_layout as pl, pool, reassemble};
use crate::html_entities::unescape;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const LAYOUT_PATH: &str = "baseline/en-template/page-layout.json";
const SKEL_DIR: &str = "baseline/en-template/skeleton";
const LEDGER_PATH: &str = "baseline/en-template/article-ledger.json";

pub struct Library {
    root: PathBuf,
    pub recs: HashMap<String, Value>,
    led: HashMap<String, Value>,
    base: HashMap<String, Value>,
    skel: HashMap<(String, String), String>,
    store: pool::PoolStore,
}

fn load_json(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} JSON 非法：{e}", path.display()))
}

fn array_entries(v: &Value, key: &str) -> Vec<Value> {
    v.get(key).and_then(|x| x.as_array()).cloned().unwrap_or_default()
}

fn preload_skeletons(root: &Path) -> Result<HashMap<(String, String), String>, String> {
    let dir = root.join(SKEL_DIR);
    let rd = std::fs::read_dir(&dir).map_err(|e| format!("读 {} 失败：{e}", dir.display()))?;
    let mut out = HashMap::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Some(stem) = name.strip_suffix(".html") else {
            continue;
        };
        let Some((kind, eid)) = stem.split_once('-') else {
            continue;
        };
        let text = std::fs::read_to_string(e.path()).map_err(|err| format!("读 {} 失败：{err}", e.path().display()))?;
        out.insert((kind.to_string(), eid.to_string()), text);
    }
    Ok(out)
}

impl Library {
    pub fn new(root: &Path) -> Result<Self, String> {
        let layout = load_json(&root.join(LAYOUT_PATH))?;
        let mut recs = HashMap::new();
        for r in array_entries(&layout, "entries") {
            if let Some(slug) = r.get("slug").and_then(|v| v.as_str()) {
                recs.insert(slug.to_string(), r);
            }
        }
        let ledger = load_json(&root.join(LEDGER_PATH))?;
        let mut led = HashMap::new();
        if let Some(obj) = ledger.get("entries").and_then(|v| v.as_object()) {
            for (k, v) in obj {
                led.insert(k.clone(), v.clone());
            }
        }
        let base_json = load_json(&root.join("baseline").join("entries.json"))?;
        let mut base = HashMap::new();
        for r in array_entries(&base_json, "entries") {
            if let Some(slug) = r.get("slug").and_then(|v| v.as_str()) {
                base.insert(slug.to_string(), r);
            }
        }
        Ok(Self {
            root: root.to_path_buf(),
            recs,
            led,
            base,
            skel: preload_skeletons(root)?,
            store: pool::PoolStore::new(root),
        })
    }

    fn s(&self, kind: &str, eid: &str) -> Result<&str, String> {
        self.skel
            .get(&(kind.to_string(), eid.to_string()))
            .map(|v| v.as_str())
            .ok_or_else(|| format!("缺骨架 {kind}-{eid}.html"))
    }

    fn raw_authors(rec: &Value) -> Vec<String> {
        rec.get("meta_authors")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
            .unwrap_or_default()
    }

    /// → (page, info)。page 为 None 表示装配链断（缺账/缺 md）。
    pub fn assemble(&self, slug: &str) -> Result<(Option<String>, Value), String> {
        let Some(rec) = self.recs.get(slug) else {
            return Ok((None, json!({"skipped": "no layout"})));
        };
        let brec = self.base.get(slug);
        let md_rel = brec
            .and_then(|b| b.get("yuanwen"))
            .and_then(|y| y.get("md"))
            .and_then(|m| m.as_str())
            .unwrap_or("");
        if md_rel.is_empty() {
            return Ok((None, json!({"skipped": "no yuanwen md"})));
        }
        let md_path = self.root.join(md_rel);
        if !md_path.exists() {
            return Ok((None, json!({"skipped": "no yuanwen md"})));
        }
        let led = self.led.get(slug).cloned().unwrap_or_else(|| json!({}));
        let md0 = std::fs::read_to_string(&md_path).map_err(|e| format!("读 {} 失败：{e}", md_path.display()))?;
        let md0 = md0.trim_end_matches('\n');
        let authors: Vec<String> = Self::raw_authors(rec).iter().map(|a| unescape(a)).collect();
        // 与 B3.1 判官一致：按词条加载 local.js 宏表，供 R 收拢已展开的宏（B3.2）。
        crate::yuanwen::macros::set_active(crate::yuanwen::macros::load(&self.root, slug));
        let (flat, misses) = reassemble::reassemble_with_misses(md0, &authors, Some(&led));
        let Some(art) = article::build(&flat, &led) else {
            return Ok((None, json!({"skipped": "article build failed"})));
        };
        let page = self.render_chrome(rec, &art)?;
        let link_total = led
            .get("links")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        let mut info = json!({
            "article_len": art.chars().count(),
            "link_total": link_total,
            "link_miss": misses.len(),
        });
        if !misses.is_empty() {
            let sample: Vec<Value> = misses
                .iter()
                .take(3)
                .map(|(t, _)| json!(pl::text_prefix(t, 60)))
                .collect();
            info["miss_sample"] = Value::Array(sample);
        }
        Ok((Some(page), info))
    }

    fn render_chrome(&self, rec: &Value, article_seg: &str) -> Result<String, String> {
        let slug = rec.get("slug").and_then(|v| v.as_str()).unwrap_or("");
        let era = rec.get("era").ok_or("缺 era 账")?;
        let head = format!(
            "{}{}{}{}{}",
            self.s("headA", rec.get("headA_id").and_then(|v| v.as_str()).unwrap_or(""))?,
            rec.get("title_html").and_then(|v| v.as_str()).unwrap_or(""),
            self.s("headmid", era.get("headmid").and_then(|v| v.as_str()).unwrap_or(""))?,
            pl::render_meta_block(
                rec.get("title_meta").and_then(|v| v.as_str()).unwrap_or(""),
                &Self::raw_authors(rec),
                rec.get("pub_date").and_then(|v| v.as_str()).unwrap_or(""),
                rec.get("issued").and_then(|v| v.as_str()).unwrap_or(""),
                rec.get("modified").and_then(|v| v.as_str()).unwrap_or(""),
            ),
            self.s("headrest", era.get("headrest").and_then(|v| v.as_str()).unwrap_or(""))?,
        );
        let pre = pl::deslotify(
            self.s("pre", era.get("pre").and_then(|v| v.as_str()).unwrap_or(""))?,
            slug,
        );
        let mut post = pl::deslotify(
            self.s("postrest", era.get("postrest").and_then(|v| v.as_str()).unwrap_or(""))?,
            slug,
        );
        if post.contains("@CR@") {
            let year = rec.get("copyright_year").and_then(|v| v.as_str()).unwrap_or("");
            let cauth: Vec<pl::CopyrightAuthor> =
                serde_json::from_value(rec.get("copyright_authors").cloned().unwrap_or(Value::Null))
                    .map_err(|e| format!("版权作者账非法：{e}"))?;
            if cauth.is_empty() {
                return Err("版权作者账为空".to_string());
            }
            post = post.replace("@CR@", &pl::render_copyright(year, &cauth));
        }
        post = post.replace("@SY@", rec.get("site_year").and_then(|v| v.as_str()).unwrap_or(""));
        Ok(format!("{head}{pre}{}{article_seg}{}{post}", pl::B1, pl::E1))
    }

    /// 只读判官（`page_assemble.judge` 同式）。
    pub fn judge(&self, slug: &str) -> Value {
        let p = self.root.join("html").join(slug).join("index.html");
        if !p.exists() {
            return json!({"slug": slug, "status": "gap", "skipped": "no en"});
        }
        let h0 = match pl::read(&p) {
            Ok(v) => v,
            Err(e) => return json!({"slug": slug, "status": "gap", "why": format!("error: {e}")}),
        };
        let (page, info) = match self.assemble(slug) {
            Ok(v) => v,
            Err(e) => return json!({"slug": slug, "status": "gap", "why": format!("error: {e}")}),
        };
        let mut out = Map::new();
        out.insert("slug".into(), json!(slug));
        out.insert("page_len".into(), json!(h0.chars().count()));
        if let Some(lm) = info.get("link_miss").and_then(|v| v.as_u64())
            && lm > 0
        {
            out.insert("link_miss".into(), json!(lm));
            if let Some(s) = info.get("miss_sample") {
                out.insert("miss_sample".into(), s.clone());
            }
        }
        let Some(page) = page else {
            out.insert("status".into(), json!("gap"));
            out.insert("why".into(), info.get("skipped").cloned().unwrap_or(Value::Null));
            return Value::Object(out);
        };
        if page == h0 {
            out.insert("status".into(), json!("rule"));
            return Value::Object(out);
        }
        let store = &self.store;
        let patches = match store.load(slug) {
            Ok(v) => v,
            Err(e) => {
                out.insert("status".into(), json!("gap"));
                out.insert("why".into(), json!(format!("error: {e}")));
                return Value::Object(out);
            }
        };
        if !patches.is_empty() {
            match pool::apply_patches(&page, &patches) {
                Err(e) => {
                    out.insert("status".into(), json!("stale"));
                    out.insert("why".into(), json!(e.0));
                    return Value::Object(out);
                }
                Ok(pooled) => {
                    if pooled == h0 {
                        out.insert("status".into(), json!("pool"));
                        out.insert("n_patches".into(), json!(patches.len()));
                        out.insert("pool_bytes".into(), json!(pool::pool_bytes(&patches)));
                        return Value::Object(out);
                    }
                }
            }
            out.insert("why".into(), json!("pool applied but not byte-equal"));
        }
        let (good, gap) = pool::diff_page(&page, &h0);
        out.insert("status".into(), json!("gap"));
        match gap {
            Some(g) => {
                out.insert("why".into(), g.get("why").cloned().unwrap_or(Value::Null));
                out.insert(
                    "sample".into(),
                    json!({
                        "asm": g.get("asm").and_then(|v| v.as_str()).map(|s| pl::text_prefix(s, 240)).unwrap_or_default(),
                        "tgt": g.get("tgt").and_then(|v| v.as_str()).map(|s| pl::text_prefix(s, 240)).unwrap_or_default(),
                    }),
                );
            }
            None => {
                out.insert("rule_patches".into(), json!(good.len()));
            }
        }
        Value::Object(out)
    }

    /// 抽取/更新补集池（`page_assemble.build_pool` 同式；H0 取 `html/`）。
    pub fn build_pool(&self, slug: &str, dry: bool) -> Result<Value, String> {
        let p = self.root.join("html").join(slug).join("index.html");
        if !p.exists() {
            return Ok(json!({"slug": slug, "status": "gap", "why": "no en"}));
        }
        let h0 = pl::read(&p).map_err(|e| format!("读 {} 失败：{e}", p.display()))?;
        let page_len = h0.chars().count();
        let (page, info) = self.assemble(slug)?;
        let Some(page) = page else {
            return Ok(json!({
                "slug": slug, "status": "gap",
                "why": info.get("skipped").cloned().unwrap_or(Value::Null),
            }));
        };
        let store = &self.store;
        if page == h0 {
            if !dry {
                store.remove(slug);
            }
            return Ok(json!({"slug": slug, "status": "rule", "n_patches": 0, "page_len": page_len}));
        }
        let (good, gap) = pool::diff_page(&page, &h0);
        if let Some(g) = gap {
            if !dry {
                store.remove(slug);
            }
            return Ok(json!({
                "slug": slug, "status": "gap",
                "why": g.get("why").cloned().unwrap_or(Value::Null),
                "page_len": page_len,
                "sample": {
                    "asm": g.get("asm").and_then(|v| v.as_str()).map(|s| pl::text_prefix(s, 240)).unwrap_or_default(),
                    "tgt": g.get("tgt").and_then(|v| v.as_str()).map(|s| pl::text_prefix(s, 240)).unwrap_or_default(),
                },
            }));
        }
        let pb = pool::pool_bytes(&good);
        match pool::apply_patches(&page, &good) {
            Err(e) => {
                return Ok(json!({
                    "slug": slug, "status": "gap",
                    "why": format!("patch miss: {}", e.0), "page_len": page_len,
                }));
            }
            Ok(v) => {
                if v != h0 {
                    return Ok(json!({
                        "slug": slug, "status": "gap", "why": "apply verify failed",
                        "page_len": page_len,
                        "sample": {"asm": pl::text_prefix(&page, 240), "tgt": pl::text_prefix(&h0, 240)},
                    }));
                }
            }
        }
        if !dry {
            store.write(
                slug,
                &good,
                &json!({"page_bytes": page.chars().count(), "pool_bytes": pb, "n_patches": good.len()}),
            )?;
        }
        Ok(json!({
            "slug": slug, "status": "pool", "n_patches": good.len(),
            "page_len": page_len, "pool_bytes": pb,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-pg-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        fs::write(p, content).expect("write");
    }

    #[test]
    fn load_json_reports_missing_and_invalid() {
        let root = unique("load");
        assert!(load_json(&root.join("nope.json")).is_err());
        write(&root, "bad.json", "not json");
        let err = load_json(&root.join("bad.json")).expect_err("invalid");
        assert!(err.contains("JSON 非法"), "{err}");
        write(&root, "ok.json", &json!({"a": [1]}).to_string());
        let v = load_json(&root.join("ok.json")).expect("ok");
        assert_eq!(v["a"][0], 1);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn array_entries_returns_empty_for_missing_or_non_array() {
        let v = json!({"entries": [{"a": 1}]});
        assert_eq!(array_entries(&v, "entries").len(), 1);
        assert!(array_entries(&v, "none").is_empty());
        assert!(array_entries(&json!({"entries": "x"}), "entries").is_empty());
    }

    #[test]
    fn preload_skeletons_keys_by_kind_and_id() {
        let root = unique("skel");
        write(&root, "baseline/en-template/skeleton/headA-e1.html", "<head>");
        write(&root, "baseline/en-template/skeleton/pre-e1.html", "<pre>");
        write(&root, "baseline/en-template/skeleton/ignored.txt", "x");
        write(&root, "baseline/en-template/skeleton/nodash.html", "x");
        let skel = preload_skeletons(&root).expect("skel");
        assert_eq!(skel.len(), 2);
        assert_eq!(skel[&("headA".to_string(), "e1".to_string())], "<head>");
        let missing = preload_skeletons(&unique("noskel")).expect_err("missing dir");
        assert!(missing.contains("读"), "{missing}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn library_new_reads_layout_ledger_and_baseline() {
        let root = unique("lib");
        write(
            &root,
            "baseline/en-template/page-layout.json",
            &json!({"entries": [{"slug": "demo", "era": {}, "title_html": "<title>x</title>"}]}).to_string(),
        );
        write(
            &root,
            "baseline/en-template/article-ledger.json",
            &json!({"entries": {"demo": {"links": []}}}).to_string(),
        );
        write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [{"slug": "demo", "yuanwen": {"md": "yuanwen/demo.md"}}]}).to_string(),
        );
        write(&root, "baseline/en-template/skeleton/headA-e1.html", "");
        let lib = Library::new(&root).expect("lib");
        assert!(lib.recs.contains_key("demo"));
        assert!(lib.led.contains_key("demo"));
        assert!(lib.base.contains_key("demo"));
        let (page, info) = lib.assemble("demo").expect("assemble");
        assert!(page.is_none());
        assert_eq!(info["skipped"], "no yuanwen md");
        let (page, info) = lib.assemble("nope").expect("assemble");
        assert!(page.is_none());
        assert_eq!(info["skipped"], "no layout");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn judge_reports_gap_for_missing_en_package() {
        let root = unique("judge");
        write(
            &root,
            "baseline/en-template/page-layout.json",
            &json!({"entries": []}).to_string(),
        );
        write(
            &root,
            "baseline/en-template/article-ledger.json",
            &json!({"entries": {}}).to_string(),
        );
        write(&root, "baseline/entries.json", &json!({"entries": []}).to_string());
        fs::create_dir_all(root.join("baseline/en-template/skeleton")).expect("skeleton dir");
        let lib = Library::new(&root).expect("lib");
        let v = lib.judge("ghost");
        assert_eq!(v["status"], "gap");
        assert_eq!(v["skipped"], "no en");
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
