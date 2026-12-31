//! 1.3 阶段：任务状态机与建账交割（1.3.1 变更建账／1.3.2 置空）。
//!
//! 迁移自 `tools/task_ops.py` 的 show／clear／reopen 与 `tools/baseline_audit.py`
//! 的 gate。判据是与 Python 版**输出字节一致**（JSON indent=2、键序保序、
//! 时间戳 `%Y-%m-%dT%H:%M:%SZ`）。
//!
//! 硬约束：零 unsafe（crate 级 `forbid(unsafe_code)`）；写入走
//! 「序列化→临时文件→读回比对→原子替换→再读回比对」，不留半截文件。

// 由原单文件按 ADR-0147（>2000 行模块拆分）拆分为子模块；行为与 crate 内路径不变。
use crate::journal::{self, Registry};
use crate::{EXIT_OK, checks};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

mod part_1;
mod part_2;
mod part_3;
mod part_4;
pub(crate) use part_1::*;
pub(crate) use part_2::*;
pub(crate) use part_3::*;
pub(crate) use part_4::*;

// 基线 gate：该词条已登记且全部文件哈希复算通过（ADR-0045 双账语义）。
// 073-A3.1：测试专用门禁旁路（对齐 Python 测试的 monkeypatch；每测试线程独立）。
#[cfg(test)]
thread_local! {
    static TEST_GATE_BYPASS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static TEST_GATE_CALLS: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
    static TEST_GATE_FAIL: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
    static TEST_GATE_REAL: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
fn gates_bypassed() -> bool {
    TEST_GATE_BYPASS.with(|b| b.get())
}

#[cfg(test)]
fn set_gate_bypass(on: bool) {
    TEST_GATE_BYPASS.with(|b| b.set(on));
}

#[cfg(test)]
fn gate_is_real(name: &str) -> bool {
    TEST_GATE_REAL.with(|g| g.get()) == Some(name)
}

#[cfg(test)]
fn bypass_hit(name: &'static str) -> Result<(), String> {
    TEST_GATE_CALLS.with(|c| c.borrow_mut().push(name));
    if TEST_GATE_FAIL.with(|f| f.get()) == Some(name) {
        return Err(format!("{name} gate 未通过"));
    }
    Ok(())
}

pub fn gate_passes(ctx: &Ctx, slug: &str) -> Result<(bool, Value), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("clear") {
        return Ok((true, json!({"bypass": true})));
    }

    let path = ctx.p("baseline/entries.json");
    if !path.exists() {
        return Ok((false, json!({"audited": 0, "error": "baseline/entries.json 不存在"})));
    }
    let bytes = fs::read(&path).map_err(|e| format!("读 entries.json 失败: {e}"))?;
    let base: Value = serde_json::from_slice(&bytes).map_err(|e| format!("解析 entries.json 失败: {e}"))?;
    let recs: Vec<&Value> = base
        .get("entries")
        .and_then(|e| e.as_array())
        .map(|a| {
            a.iter()
                .filter(|r| r.get("slug").and_then(|s| s.as_str()) == Some(slug))
                .collect()
        })
        .unwrap_or_default();

    // 分歧账：path → 记录
    let mut div: Map<String, Value> = Map::new();
    let dp = ctx.p("baseline/en-errata/divergences.json");
    if dp.exists()
        && let Ok(b) = fs::read(&dp)
        && let Ok(v) = serde_json::from_slice::<Value>(&b)
        && let Some(arr) = v.get("divergences").and_then(|x| x.as_array())
    {
        for d in arr {
            if let Some(p) = d.get("path").and_then(|x| x.as_str()) {
                div.insert(p.to_string(), d.clone());
            }
        }
    }

    let mut ok = 0u32;
    let mut divergent = 0u32;
    let mut hash_fail: Vec<Value> = Vec::new();
    let mut missing: Vec<Value> = Vec::new();

    for r in &recs {
        let files = r.get("files").and_then(|f| f.as_array()).cloned().unwrap_or_default();
        for f in files {
            let rel = f.get("path").and_then(|p| p.as_str()).unwrap_or("");
            let want = f.get("sha256").and_then(|s| s.as_str()).unwrap_or("");
            let full = ctx.p(rel);
            if !full.exists() {
                missing.push(json!({"slug": slug, "path": rel}));
                continue;
            }
            let actual = sha256_file(&full)?;
            if actual == want {
                ok += 1;
            } else if let Some(d) = div.get(rel) {
                let l = d.get("local_sha256").and_then(|x| x.as_str()).unwrap_or("");
                let u = d.get("upstream_sha256").and_then(|x| x.as_str()).unwrap_or("");
                if l == actual && u == want {
                    divergent += 1;
                } else {
                    hash_fail.push(json!({"slug": slug, "path": rel, "recorded": want,
                        "actual": actual, "note": "已登记分歧但账目不符（须修账/搬运）"}));
                }
            } else {
                hash_fail.push(json!({"slug": slug, "path": rel, "recorded": want,
                    "actual": actual, "note": "与原始钉不符且未登记分歧（ADR-0045）"}));
            }
        }
    }

    let out = json!({
        "audited": recs.len(),
        "hash_ok": ok,
        "divergent_registered": divergent,
        "hash_fail": hash_fail,
        "missing_files": missing,
        "at": now_iso(),
    });
    let pass = !recs.is_empty() && hash_fail_is_empty(&out) && missing_is_empty(&out);
    Ok((pass, out))
}

fn axis_gate(ctx: &Ctx, step: &str, zh: &str) -> Result<(), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("axis") {
        return bypass_hit("axis");
    }
    let paths = vec![zh.to_string()];
    let env = match step {
        "rv-03" => checks::cite::run(&ctx.root, Some(&paths), false, true, false, None),
        "rv-04" => checks::logic::run(&ctx.root, Some(&paths), false, true, 0, None),
        "rv-05" => checks::grammar::run(&ctx.root, Some(&paths), false, true, None),
        "rv-06" => checks::register::run(&ctx.root, Some(&paths), false, true, None),
        "rv-07" => checks::measure::run(&ctx.root, Some(&paths), false, true, None),
        "rv-08" => checks::punct::run(&ctx.root, Some(&paths), false, true, None),
        _ => return Ok(()),
    };
    gate_ok(env, step)
}

fn term_gate(ctx: &Ctx, zh: &str) -> Result<(), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("term") {
        return bypass_hit("term");
    }
    // `check terms --docs` 定点核销（与 Python `_term_gate` 同参），不再全库跑。
    let docs = vec![zh.to_string()];
    gate_ok(
        checks::terms::run(&ctx.root, None, None, &docs, None),
        "术语一致性（s2.4 校次）",
    )
}

fn style_gate(ctx: &Ctx, zh: &str) -> Result<(), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("style") {
        return bypass_hit("style");
    }
    let paths = vec![zh.to_string()];
    gate_ok(checks::pairs::run(&ctx.root, false, true, &paths), "体例轴结构/勘误")?;
    gate_ok(checks::style::run(&ctx.root, &paths, false), "正文体例")
}

fn audit_gate(ctx: &Ctx, zh: &str) -> Result<(), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("audit") {
        return bypass_hit("audit");
    }
    let paths = vec![zh.to_string()];
    gate_ok(checks::math_zh::run(&ctx.root, &paths, false), "公式体例")?;
    gate_ok(checks::style::run(&ctx.root, &paths, false), "体例预检")
}

fn academic_gate(ctx: &Ctx, zh: &str, step: &str) -> Result<(), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("academic") {
        return bypass_hit("academic");
    }
    let paths = vec![zh.to_string()];
    gate_ok(checks::academic::run(&ctx.root, Some(&paths), true), "学术规范")?;
    gate_ok(
        checks::math_zh::run(&ctx.root, &paths, true),
        &format!("公式体例（{step} 校次）"),
    )
}

fn source_gate(ctx: &Ctx, slug: &str) -> Result<(), String> {
    #[cfg(test)]
    if gates_bypassed() && !gate_is_real("source") {
        return bypass_hit("source");
    }
    let slugs = vec![slug.to_string()];
    gate_ok(checks::en_integrity::run(&ctx.root, false, &slugs), "en 包完整性")?;
    gate_ok(
        checks::en_source::run(&ctx.root, false, false, false, &slugs),
        "HTML 本体审计",
    )
}

fn version_pin(ctx: &Ctx, slug: &str) -> Result<Value, String> {
    #[cfg(test)]
    if gates_bypassed() {
        return Ok(json!({
            "pubinfo_date": "Aug 9, 2026",
            "archive_edition": "Fall 2026",
            "sha256": "0".repeat(64),
        }));
    }
    let path = ctx.p("baseline/entries.json");
    let text = fs::read_to_string(&path).map_err(|_| "baseline/entries.json 不存在，先建立基线".to_string())?;
    let base: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let rec = base["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|e| e["slug"].as_str() == Some(slug))
        .ok_or_else(|| format!("词条 {slug} 不在基线中（先 fetch_entry）"))?;
    let date = rec["pubinfo"]["substantive_revision"]
        .as_str()
        .or_else(|| rec["pubinfo"]["first_published"].as_str());
    let sha = rec["files"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|f| f["kind"].as_str() == Some("main"))
        .and_then(|f| f["sha256"].as_str());
    Ok(json!({
        "pubinfo_date": date,
        "archive_edition": rec["archive_edition"],
        "sha256": sha,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-task-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("rules")).unwrap();
        fs::create_dir_all(root.join("tasks").join("a")).unwrap();
        fs::create_dir_all(root.join("zh").join("a")).unwrap();
        fs::create_dir_all(root.join("journal").join("a")).unwrap();
        fs::write(root.join("zh").join("a").join("a.md"), "# A\n").unwrap();
        let naming = json!({
            "nodes": [
                {"identifier": "x1", "name": "step.one", "aliases": ["s1"], "state": "x1_checked"}
            ],
            "state_aliases": {"old": "x1_checked"},
            "revert_checkpoints": ["x1"]
        });
        let pipe = json!({"nodes": [{"id": "x1", "prev": null}]});
        fs::write(
            root.join("rules").join("naming.json"),
            serde_json::to_string(&naming).unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("rules").join("pipeline.json"),
            serde_json::to_string(&pipe).unwrap(),
        )
        .unwrap();
        let task = json!({
            "slug": "a",
            "kind": "retranslate",
            "zh_docs": ["zh/a/a.md"],
            "state": "cleared",
            "translation_mode": "human",
            "steps": [],
            "blockers": [],
            "created_at": "2026-01-01T00:00:00Z"
        });
        fs::write(
            root.join("tasks").join("a").join("a.json"),
            serde_json::to_string_pretty(&task).unwrap() + "\n",
        )
        .unwrap();
        root
    }

    struct Bypass;

    impl Bypass {
        fn new() -> Self {
            set_gate_bypass(true);
            TEST_GATE_CALLS.with(|c| c.borrow_mut().clear());
            TEST_GATE_FAIL.with(|f| f.set(None));
            TEST_GATE_REAL.with(|g| g.set(None));
            Self
        }
    }

    impl Drop for Bypass {
        fn drop(&mut self) {
            set_gate_bypass(false);
            TEST_GATE_FAIL.with(|f| f.set(None));
            TEST_GATE_REAL.with(|g| g.set(None));
        }
    }

    const MANDATE: &str = "用户 2026-11-15 指定本会话终审（ADR-0054）";

    fn take_calls() -> Vec<&'static str> {
        TEST_GATE_CALLS.with(|c| std::mem::take(&mut *c.borrow_mut()))
    }

    fn fail_gate(name: &'static str) {
        TEST_GATE_FAIL.with(|f| f.set(Some(name)));
    }

    fn real_gate(name: &'static str) {
        TEST_GATE_REAL.with(|g| g.set(Some(name)));
    }

    fn go(ctx: &Ctx, slug: &str, steps: &[&str], actor: &str) {
        for st in steps {
            advance(ctx, slug, st, actor, "e", false, "").unwrap();
        }
    }

    fn qchain(ctx: &Ctx, slug: &str, actor: &str) {
        for st in ["q1", "q2", "q3", "q4", "q5", "q6"] {
            advance(ctx, slug, st, actor, "六轴凭证", false, "").unwrap();
        }
    }

    fn competence_all(ctx: &Ctx, slug: &str, actors: &[&str]) {
        for a in actors {
            competence(ctx, slug, a, "测试资格", "测试经验", "测试哲学", "测试培训").unwrap();
        }
    }

    fn review(ctx: &Ctx, slug: &str, translator: &str, first: &str, second: &str) {
        let _ = translator;
        competence_all(ctx, slug, &[first, second, "rev3"]);
        advance(ctx, slug, "r1", first, "e", false, "").unwrap();
        advance(ctx, slug, "r2", second, "e", false, "").unwrap();
    }

    fn to_s3(ctx: &Ctx, slug: &str, actor: &str) {
        clear(ctx, slug).unwrap();
        go(ctx, slug, &["s0", "draft", "s1", "s2", "s24"], actor);
        advance(ctx, slug, "audit", actor, "三向比对记录；冷置回读＋密度统计", false, "").unwrap();
        qchain(ctx, slug, actor);
        advance(ctx, slug, "s3", actor, "e", false, "").unwrap();
    }

    fn to_s24(ctx: &Ctx, slug: &str) {
        clear(ctx, slug).unwrap();
        go(ctx, slug, &["s0", "draft", "s1", "s2", "s24"], "t");
    }

    fn journal_passes(root: &Path, slug: &str) -> Vec<String> {
        let mut out = Vec::new();
        if let Ok(dirs) = fs::read_dir(root.join("journal")) {
            for d in dirs.flatten() {
                let f = d.path().join(format!("{slug}.ndjson"));
                if let Ok(text) = fs::read_to_string(&f) {
                    for line in text.lines() {
                        if let Ok(v) = serde_json::from_str::<Value>(line)
                            && v["type"] == "pass"
                            && let Some(n) = v["node"].as_str()
                        {
                            out.push(n.to_string());
                        }
                    }
                }
            }
        }
        out
    }

    #[test]
    fn s3_requires_s0_history() {
        let _b = Bypass::new();
        let root = setup_full("s0history");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "s0b", "zh/a/a.md");
        let mut task = ctx.load_task("s0b").unwrap().unwrap();
        task["state"] = json!("rv-02_checked");
        task["steps"] = json!(["clear", "draft", "s1", "s2", "s24", "s25"]
            .iter()
            .map(|st| json!({"step": st, "status": "ok", "actor": "t", "at": "2026-11-01T00:00:00Z", "evidence": "e"}))
            .collect::<Vec<_>>());
        ctx.save_task(&task).unwrap();
        assert!(advance(&ctx, "s0b", "s3", "t", "e", false, "").is_err());
        let t = source_audit(&ctx, "s0b", "t", "specs/036 补课凭证").unwrap();
        assert_eq!(t["state"], "rv-02_checked");
        let n = t["steps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| ["s0", "ex-04"].contains(&s["step"].as_str().unwrap()))
            .count();
        assert_eq!(n, 1);
        qchain(&ctx, "s0b", "t");
        assert_eq!(
            advance(&ctx, "s0b", "s3", "t", "e", false, "").unwrap()["state"],
            "rv-09_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn reopen_then_clear_full_flow() {
        let _b = Bypass::new();
        let root = setup_full("reopen");
        let ctx = Ctx::new(&root);
        fs::write(root.join("zh/a/r.md"), "# 测试标题\n\n旧译文。\n").unwrap();
        new_task(&ctx, &root, "r", "zh/a/r.md");
        to_s3(&ctx, "r", "t");
        review(&ctx, "r", "t", "rev1", "rev2");
        advance(&ctx, "r", "r3", "rev3", "冷置重读", false, MANDATE).unwrap();
        advance(&ctx, "r", "done", "t", "e", false, "").unwrap();
        assert!(reopen(&ctx, "r", "", "t", false).is_err());
        let t = reopen(&ctx, "r", "语体不合规：正文文言", "t", false).unwrap();
        assert_eq!(t["state"], "pending");
        assert_eq!(t["steps"].as_array().unwrap().last().unwrap()["step"], "reopen");
        assert_eq!(
            t["steps"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|s| s["step"] == "done")
                .count(),
            1
        );
        let t = clear(&ctx, "r").unwrap();
        assert_eq!(t["state"], "cleared");
        assert_eq!(fs::read_to_string(root.join("zh/a/r.md")).unwrap(), "# 测试标题\n");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn revise_records_revisions_and_journal_without_state_change() {
        let _b = Bypass::new();
        let root = setup_full("revise");
        let ctx = Ctx::new(&root);
        fs::write(root.join("zh/a/rv.md"), "# 测试标题\n\n旧译文。\n").unwrap();
        new_task(&ctx, &root, "rv", "zh/a/rv.md");
        // pending 无正文 → 拒
        let err = revise(&ctx, "rv", "T4", "s1", "上游 typo", "t", "e").unwrap_err();
        assert!(err.message.contains("无正文"), "{}", err.message);
        to_s3(&ctx, "rv", "t");
        review(&ctx, "rv", "t", "rev1", "rev2");
        advance(&ctx, "rv", "r3", "rev3", "冷置重读", false, MANDATE).unwrap();
        advance(&ctx, "rv", "done", "t", "e", false, "").unwrap();
        // 非法 tier
        assert!(revise(&ctx, "rv", "T6", "s1", "x", "t", "e").is_err());
        let t = revise(
            &ctx,
            "rv",
            "T4",
            "s1",
            "上游 typo：though→through",
            "t",
            "compare/rv.json",
        )
        .unwrap();
        assert_eq!(t["state"], "done");
        let revs = t["revisions"].as_array().unwrap();
        assert_eq!(revs.len(), 1);
        assert_eq!(revs[0]["tier"], "T4");
        assert_eq!(revs[0]["scope"], "s1");
        let evs = crate::journal::read_events(&root, "rv").unwrap();
        let last = evs.last().unwrap();
        assert_eq!(last["type"], "revise");
        assert_eq!(last["tier"], "T4");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn journal_double_write_consistency() {
        let _b = Bypass::new();
        let root = setup_full("journal");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "jw", "zh/a/a.md");
        to_s3(&ctx, "jw", "t");
        review(&ctx, "jw", "t", "rev1", "rev2");
        assert_eq!(
            journal_passes(&root, "jw"),
            [
                "ex-04", "tr-02", "tr-03", "tr-04", "rv-01", "rv-02", "rv-03", "rv-04", "rv-05", "rv-06", "rv-07",
                "rv-08", "rv-09", "sg-01", "sg-02"
            ]
        );
        assert_eq!(show(&ctx, "jw").unwrap()["state"], "sg-02_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn done_requires_r3() {
        let _b = Bypass::new();
        let root = setup_full("done");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "e", "zh/a/a.md");
        to_s3(&ctx, "e", "t");
        assert!(advance(&ctx, "e", "done", "t", "跳步收口", false, "").is_err());
        competence_all(&ctx, "e", &["rev1", "rev2", "rev3"]);
        advance(&ctx, "e", "r1", "rev1", "e", false, "").unwrap();
        advance(&ctx, "e", "r2", "rev2", "e", false, "").unwrap();
        advance(&ctx, "e", "r3", "rev3", "冷置重读", false, MANDATE).unwrap();
        assert_eq!(
            advance(&ctx, "e", "done", "t", "e", false, "").unwrap()["state"],
            "done"
        );
        assert!(advance(&ctx, "e", "done", "t", "重复收口", false, "").is_err());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn r3_requires_user_mandate() {
        let _b = Bypass::new();
        let root = setup_full("mandate");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "m", "zh/a/a.md");
        to_s3(&ctx, "m", "t");
        review(&ctx, "m", "t", "rev1", "rev2");
        assert!(advance(&ctx, "m", "r3", "rev3", "自作主张终审", false, "").is_err());
        assert_eq!(show(&ctx, "m").unwrap()["state"], "sg-02_checked");
        let t = advance(&ctx, "m", "r3", "rev3", "冷置重读", false, MANDATE).unwrap();
        assert_eq!(t["state"], "sg-03_checked");
        assert_eq!(t["steps"].as_array().unwrap().last().unwrap()["mandate"], MANDATE);
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn r3_same_actor_allowed_after_exemption() {
        let _b = Bypass::new();
        let root = setup_full("sameactor");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "i1", "zh/a/a.md");
        to_s3(&ctx, "i1", "t");
        review(&ctx, "i1", "t", "rev1", "rev2");
        competence_all(&ctx, "i1", &["t"]);
        let t = advance(
            &ctx,
            "i1",
            "r3",
            "t",
            "单审：初译兼终审，方法为全量回读，局限为同源盲区",
            false,
            MANDATE,
        )
        .unwrap();
        assert_eq!(t["state"], "sg-03_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn r3_same_as_first_review_allowed() {
        let _b = Bypass::new();
        let root = setup_full("firstreview");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "i3", "zh/a/a.md");
        to_s3(&ctx, "i3", "w");
        review(&ctx, "i3", "w", "rev1", "rev2");
        let t = advance(&ctx, "i3", "r3", "rev1", "单审：初审兼终审", false, MANDATE).unwrap();
        assert_eq!(t["state"], "sg-03_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn audit_step_required_before_s3() {
        let _b = Bypass::new();
        let root = setup_full("auditstep");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "a1", "zh/a/a.md");
        clear(&ctx, "a1").unwrap();
        go(&ctx, "a1", &["s0", "draft", "s1", "s2", "s24"], "t");
        assert!(advance(&ctx, "a1", "s3", "t", "跳过审计", false, "").is_err());
        assert_eq!(
            advance(&ctx, "a1", "audit", "t", "三向比对记录；冷置回读＋密度统计", false, "").unwrap()["state"],
            "rv-02_checked"
        );
        qchain(&ctx, "a1", "t");
        assert_eq!(
            advance(&ctx, "a1", "s3", "t", "e", false, "").unwrap()["state"],
            "rv-09_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn audit_same_actor_allowed_without_compensation() {
        let _b = Bypass::new();
        let root = setup_full("auditsame");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "n1", "zh/a/a.md");
        to_s24(&ctx, "n1");
        let t = advance(
            &ctx,
            "n1",
            "audit",
            "t",
            "三向比对记录；单审，局限为同源盲区",
            false,
            "",
        )
        .unwrap();
        assert_eq!(t["state"], "rv-02_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn r3_independence_cross_actor() {
        let _b = Bypass::new();
        let root = setup_full("indep");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "i2", "zh/a/a.md");
        to_s3(&ctx, "i2", "w");
        review(&ctx, "i2", "w", "rev1", "rev2");
        let t = advance(&ctx, "i2", "r3", "rev3", "e", false, MANDATE).unwrap();
        assert_eq!(t["state"], "sg-03_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn reopen_upstream_sync_from_s25() {
        let _b = Bypass::new();
        let root = setup_full("upstream");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "u2", "zh/a/a.md");
        to_s24(&ctx, "u2");
        assert_eq!(
            advance(&ctx, "u2", "audit", "rev", "e", false, "").unwrap()["state"],
            "rv-02_checked"
        );
        assert!(reopen(&ctx, "u2", "上游修订", "t", false).is_err());
        let t = reopen(&ctx, "u2", "上游实质修订，compare/u.json 在案", "t", true).unwrap();
        assert_eq!(t["state"], "pending");
        assert!(t["steps"].as_array().unwrap().iter().any(|s| {
            s.get("bypass")
                .and_then(|b| b.as_str())
                .is_some_and(|b| b.starts_with("upstream-sync"))
        }));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn reopen_upstream_sync_rejects_done_and_blocked() {
        let _b = Bypass::new();
        let root = setup_full("upstream2");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "u3", "zh/a/a.md");
        clear(&ctx, "u3").unwrap();
        go(&ctx, "u3", &["s0", "draft"], "t");
        block(&ctx, "u3", "挂起核查").unwrap();
        assert!(reopen(&ctx, "u3", "上游修订", "t", true).is_err());
        new_task(&ctx, &root, "u4", "zh/a/a.md");
        to_s3(&ctx, "u4", "t");
        review(&ctx, "u4", "t", "rev1", "rev2");
        advance(&ctx, "u4", "r3", "rev3", "e", false, MANDATE).unwrap();
        advance(&ctx, "u4", "done", "t", "e", false, "").unwrap();
        assert!(reopen(&ctx, "u4", "上游修订", "t", true).is_err());
        assert_eq!(
            reopen(&ctx, "u4", "上游实质修订", "t", false).unwrap()["state"],
            "pending"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn competence_required_for_reviews() {
        let _b = Bypass::new();
        let root = setup_full("competence");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "c1", "zh/a/a.md");
        to_s3(&ctx, "c1", "t");
        assert!(advance(&ctx, "c1", "r1", "rev1", "e", false, "").is_err());
        competence_all(&ctx, "c1", &["rev1"]);
        advance(&ctx, "c1", "r1", "rev1", "e", false, "").unwrap();
        assert!(advance(&ctx, "c1", "r2", "rev2", "e", false, "").is_err());
        competence_all(&ctx, "c1", &["rev2"]);
        advance(&ctx, "c1", "r2", "rev2", "e", false, "").unwrap();
        assert!(advance(&ctx, "c1", "r3", "rev3", "e", false, "").is_err());
        competence_all(&ctx, "c1", &["rev3"]);
        assert_eq!(
            advance(&ctx, "c1", "r3", "rev3", "e", false, MANDATE).unwrap()["state"],
            "sg-03_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn review_same_actor_allowed_after_exemption() {
        let _b = Bypass::new();
        let root = setup_full("same-review");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "c2", "zh/a/a.md");
        to_s3(&ctx, "c2", "t");
        competence_all(&ctx, "c2", &["t", "rev1", "rev2", "rev3"]);
        advance(&ctx, "c2", "r1", "t", "单审：初译兼初审", false, "").unwrap();
        advance(&ctx, "c2", "r2", "rev1", "e", false, "").unwrap();
        assert_eq!(
            advance(&ctx, "c2", "r3", "rev1", "单审：初审兼终审", false, MANDATE).unwrap()["state"],
            "sg-03_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn review_allows_redo_actor() {
        let _b = Bypass::new();
        let root = setup_full("redo");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "i4", "zh/a/a.md");
        to_s3(&ctx, "i4", "t");
        competence_all(&ctx, "i4", &["rev1", "rev2", "rev3"]);
        advance(&ctx, "i4", "r1", "rev1", "旧初审", false, "").unwrap();
        let mut t = ctx.load_task("i4").unwrap().unwrap();
        t["steps"].as_array_mut().unwrap().push(json!({
            "step": "sg-01", "status": "ok", "actor": "rev2",
            "at": "2026-11-29T00:00:00Z", "evidence": "全量重审（取代旧步）"
        }));
        ctx.save_task(&t).unwrap();
        assert_eq!(
            advance(&ctx, "i4", "r2", "rev2", "单审：重审者兼复审", false, "").unwrap()["state"],
            "sg-02_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn s25_refires_three_axes_and_style_failure() {
        let _b = Bypass::new();
        let root = setup_full("s25");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "s25a", "zh/a/a.md");
        to_s24(&ctx, "s25a");
        take_calls();
        assert_eq!(
            advance(&ctx, "s25a", "s25", "t", "两轴比对记录", false, "").unwrap()["state"],
            "rv-02_checked"
        );
        let mut calls = take_calls();
        calls.sort_unstable();
        assert_eq!(calls, ["audit", "axis", "style", "term"]);
        new_task(&ctx, &root, "s25b", "zh/a/a.md");
        to_s24(&ctx, "s25b");
        advance(&ctx, "s25b", "s25", "t", "e", false, "").unwrap();
        let t = revert_state(
            &ctx,
            "s25b",
            "s2.4_termchecked",
            "体例归一全量回退（specs/039 P8）",
            "t",
        )
        .unwrap();
        assert_eq!(t["state"], "rv-01_checked");
        take_calls();
        assert_eq!(
            advance(&ctx, "s25b", "s25", "t", "体例轴增项并入 s25", false, "").unwrap()["state"],
            "rv-02_checked"
        );
        let mut calls = take_calls();
        calls.sort_unstable();
        assert_eq!(calls, ["audit", "axis", "style", "term"]);
        new_task(&ctx, &root, "s25c", "zh/a/a.md");
        to_s24(&ctx, "s25c");
        fail_gate("style");
        assert!(advance(&ctx, "s25c", "s25", "t", "e", false, "").is_err());
        assert_eq!(show(&ctx, "s25c").unwrap()["state"], "rv-01_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn clear_gate_rejected_without_baseline() {
        let _b = Bypass::new();
        real_gate("clear");
        let root = setup_full("cleargate");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "no-baseline-xyz", "zh/a/a.md");
        assert!(clear(&ctx, "no-baseline-xyz").is_err());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn audit_gate_blocks_bare_dollar() {
        let _b = Bypass::new();
        real_gate("audit");
        let root = setup_full("dollar");
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        fs::create_dir_all(root.join("tools/data")).unwrap();
        for name in ["sep-macro-names.json", "mathjax3-macros.json"] {
            fs::copy(repo.join("tools/data").join(name), root.join("tools/data").join(name)).unwrap();
        }
        let ctx = Ctx::new(&root);
        fs::write(root.join("zh/a/g.md"), "# 测试标题\n\n值 $x 未配对。\n").unwrap();
        new_task(&ctx, &root, "g1", "zh/a/g.md");
        clear(&ctx, "g1").unwrap();
        fs::write(root.join("zh/a/g.md"), "# 测试标题\n\n值 $x 未配对。\n").unwrap();
        go(&ctx, "g1", &["s0", "draft", "s1", "s2", "s24"], "t");
        assert!(advance(&ctx, "g1", "audit", "t", "三向比对记录", false, "").is_err());
        fs::write(root.join("zh/a/g2.md"), "# 测试标题\n\n值 $x$ 配对完好。\n").unwrap();
        new_task(&ctx, &root, "g2", "zh/a/g2.md");
        clear(&ctx, "g2").unwrap();
        fs::write(root.join("zh/a/g2.md"), "# 测试标题\n\n值 $x$ 配对完好。\n").unwrap();
        go(&ctx, "g2", &["s0", "draft", "s1", "s2", "s24"], "t");
        assert_eq!(
            advance(&ctx, "g2", "audit", "t", "三向比对记录；冷置回读＋密度统计", false, "").unwrap()["state"],
            "rv-02_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn llm_pe_draft_requires_pe_evidence() {
        let _b = Bypass::new();
        let root = setup_full("pe");
        let ctx = Ctx::new(&root);
        create(
            &ctx,
            "pe",
            "retranslate",
            Some("zh/a/a.md"),
            "llm-pe",
            "full",
            "test-engine 1.0",
            "",
            &Map::new(),
            false,
        )
        .unwrap();
        clear(&ctx, "pe").unwrap();
        advance(&ctx, "pe", "s0", "t", "e", false, "").unwrap();
        assert!(advance(&ctx, "pe", "draft", "t", "直接成稿", false, "").is_err());
        let t = advance(
            &ctx,
            "pe",
            "draft",
            "t",
            "译后编辑：全文 PE 复核；引擎 test-engine 1.0",
            false,
            "",
        )
        .unwrap();
        assert_eq!(t["state"], "tr-02_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn llm_pe_light_requires_basis() {
        let _b = Bypass::new();
        let root = setup_full("pelight");
        let ctx = Ctx::new(&root);
        create(
            &ctx,
            "pe2",
            "retranslate",
            Some("zh/a/a.md"),
            "llm-pe",
            "light",
            "test-engine 1.0",
            "",
            &Map::new(),
            false,
        )
        .unwrap();
        clear(&ctx, "pe2").unwrap();
        advance(&ctx, "pe2", "s0", "t", "e", false, "").unwrap();
        assert!(advance(&ctx, "pe2", "draft", "t", "PE 轻编辑", false, "").is_err());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn project_spec_enum_and_pe_conflict() {
        let _b = Bypass::new();
        let root = setup_full("specenum");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "ps8", "zh/a/a.md");
        let mut t = ctx.load_task("ps8").unwrap().unwrap();
        t["project_spec"]["risk_level"] = json!("X");
        ctx.save_task(&t).unwrap();
        clear(&ctx, "ps8").unwrap();
        advance(&ctx, "ps8", "s0", "t", "e", false, "").unwrap();
        assert!(advance(&ctx, "ps8", "draft", "t", "e", false, "").is_err());
        let mut ov = Map::new();
        ov.insert("pe_level".to_string(), json!("light"));
        assert!(
            create(
                &ctx,
                "ps9",
                "retranslate",
                Some("zh/a/a.md"),
                "llm-pe",
                "full",
                "test 1.0",
                "",
                &ov,
                false,
            )
            .is_err()
        );
        fs::remove_dir_all(&root).ok();
    }

    /// 全量 naming／pipeline（模拟生产步骤面），门禁由 Bypass 关闭。
    fn setup_full(tag: &str) -> PathBuf {
        let root = setup(tag);
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        fs::copy(repo.join("rules/naming.json"), root.join("rules/naming.json")).unwrap();
        fs::copy(repo.join("rules/pipeline.json"), root.join("rules/pipeline.json")).unwrap();
        root
    }

    fn new_task(ctx: &Ctx, root: &Path, slug: &str, zh: &str) -> Value {
        let _ = fs::remove_dir_all(root.join("tasks").join(slug));
        create(
            ctx,
            slug,
            "retranslate",
            Some(zh),
            "human",
            "full",
            "",
            "",
            &Map::new(),
            false,
        )
        .unwrap()
    }

    #[test]
    fn draft_requires_s0() {
        let _b = Bypass::new();
        let root = setup_full("s0");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "b", "zh/a/a.md");
        clear(&ctx, "b").unwrap();
        assert!(advance(&ctx, "b", "draft", "t", "e", false, "").is_err());
        let out = advance(&ctx, "b", "s0", "t", "源审计记录", false, "").unwrap();
        assert_eq!(out["state"], "ex-04_checked");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn advance_happy_path_states() {
        let _b = Bypass::new();
        let root = setup_full("happy");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "b2", "zh/a/a.md");
        clear(&ctx, "b2").unwrap();
        assert_eq!(
            advance(&ctx, "b2", "s0", "t", "源审计记录", false, "").unwrap()["state"],
            "ex-04_checked"
        );
        advance(&ctx, "b2", "draft", "t", "e", false, "").unwrap();
        assert_eq!(
            advance(&ctx, "b2", "s1", "t", "对照记录", false, "").unwrap()["state"],
            "tr-03_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn create_rejects_update_kind() {
        let _b = Bypass::new();
        let root = setup_full("update");
        let ctx = Ctx::new(&root);
        let err = create(
            &ctx,
            "u",
            "update",
            Some("zh/a/a.md"),
            "human",
            "full",
            "",
            "",
            &Map::new(),
            false,
        )
        .unwrap_err();
        assert!(err.message.contains("retranslate"), "{err}");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn advance_requires_actor_and_evidence() {
        let _b = Bypass::new();
        let root = setup_full("actor");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "f", "zh/a/a.md");
        clear(&ctx, "f").unwrap();
        assert!(advance(&ctx, "f", "draft", "", "e", false, "").is_err());
        assert!(advance(&ctx, "f", "draft", "t", "", false, "").is_err());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn block_unblock_and_clear_rejection() {
        let _b = Bypass::new();
        let root = setup_full("block");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "d", "zh/a/a.md");
        block(&ctx, "d", "等待术语裁定").unwrap();
        assert!(clear(&ctx, "d").is_err());
        let out = advance(&ctx, "d", "", "t", "裁定完成", true, "").unwrap();
        assert_eq!(out["blockers"].as_array().map(|a| a.len()), Some(0));
        clear(&ctx, "d").unwrap();
        advance(&ctx, "d", "s0", "t", "e", false, "").unwrap();
        assert_eq!(
            advance(&ctx, "d", "draft", "t", "e", false, "").unwrap()["state"],
            "tr-02_checked"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn clear_keeps_h1_only() {
        let _b = Bypass::new();
        let root = setup_full("clearh1");
        let ctx = Ctx::new(&root);
        fs::write(root.join("zh/a/c.md"), "# 测试标题\n\n旧正文。\n").unwrap();
        new_task(&ctx, &root, "c", "zh/a/c.md");
        clear(&ctx, "c").unwrap();
        assert_eq!(fs::read_to_string(root.join("zh/a/c.md")).unwrap(), "# 测试标题\n");
        assert_eq!(show(&ctx, "c").unwrap()["state"], "cleared");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn clear_keeps_zh_intact_when_task_save_fails() {
        let _b = Bypass::new();
        let root = setup_full("clear-atomic");
        let ctx = Ctx::new(&root);
        fs::write(root.join("zh/a/c.md"), "# 测试标题\n\n旧正文不可丢。\n").unwrap();
        new_task(&ctx, &root, "c", "zh/a/c.md");
        // 把任务 JSON 的 slug 改成非法值，使 save_task 在校验时失败。
        let mut task = ctx.load_task("c").unwrap().unwrap();
        task["slug"] = json!("../bad");
        fs::write(
            root.join("tasks/c/c.json"),
            serde_json::to_string_pretty(&task).unwrap() + "\n",
        )
        .unwrap();
        assert!(clear(&ctx, "c").is_err(), "任务写盘失败应报错");
        assert_eq!(
            fs::read_to_string(root.join("zh/a/c.md")).unwrap(),
            "# 测试标题\n\n旧正文不可丢。\n",
            "任务写盘失败时中文正文不得被截断"
        );
        let leftovers: Vec<_> = fs::read_dir(root.join("zh/a"))
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "失败后不得残留临时文件: {leftovers:?}");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn journal_failure_leaves_task_state_unchanged() {
        let _b = Bypass::new();
        let root = setup_full("journal-fail");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "jf", "zh/a/a.md");
        clear(&ctx, "jf").unwrap();
        // 把 journal 目标堵成目录，使其不可追加。
        fs::create_dir_all(root.join("journal/j/jf.ndjson")).unwrap();

        let before = ctx.load_task("jf").unwrap().unwrap();
        assert!(advance(&ctx, "jf", "s0", "t", "源审计记录", false, "").is_err());
        let after = ctx.load_task("jf").unwrap().unwrap();
        assert_eq!(after["state"], before["state"], "advance 失败不得改状态");
        assert_eq!(after["steps"], before["steps"], "advance 失败不得追加 steps");

        let mut t = after.clone();
        t["state"] = json!("rv-02_checked");
        t["steps"] = json!([]);
        ctx.save_task(&t).unwrap();
        assert!(source_audit(&ctx, "jf", "t", "补课凭证").is_err());
        let after = ctx.load_task("jf").unwrap().unwrap();
        assert_eq!(after["state"], "rv-02_checked");
        assert!(after["steps"].as_array().is_some_and(|a| a.is_empty()));

        let mut t = after.clone();
        t["state"] = json!("done");
        t["steps"] = json!([{"step":"done","status":"ok","actor":"t","at":"2026-01-01T00:00:00Z","evidence":"e"}]);
        ctx.save_task(&t).unwrap();
        assert!(reopen(&ctx, "jf", "返工", "t", false).is_err());
        let after = ctx.load_task("jf").unwrap().unwrap();
        assert_eq!(after["state"], "done");
        assert_eq!(after["steps"].as_array().map(Vec::len), Some(1));

        let mut t = after.clone();
        t["state"] = json!("sg-02_checked");
        t["steps"] = json!([
            {"step":"tr-04","status":"ok","actor":"t","at":"2026-01-01T00:00:00Z","evidence":"e"},
            {"step":"sg-02","status":"ok","actor":"t","at":"2026-01-01T00:00:00Z","evidence":"e"}
        ]);
        ctx.save_task(&t).unwrap();
        assert!(revert_state(&ctx, "jf", "rv-01_checked", "回退依据", "t").is_err());
        let after = ctx.load_task("jf").unwrap().unwrap();
        assert_eq!(after["state"], "sg-02_checked");
        assert_eq!(after["steps"].as_array().map(Vec::len), Some(2));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn source_audit_makeup_rules() {
        let _b = Bypass::new();
        let root = setup_full("makeup");
        let ctx = Ctx::new(&root);
        new_task(&ctx, &root, "c2", "zh/a/a.md");
        assert!(source_audit(&ctx, "c2", "t", "e").is_err());
        clear(&ctx, "c2").unwrap();
        assert!(source_audit(&ctx, "c2", "t", "e").is_err());
        advance(&ctx, "c2", "s0", "t", "源审计记录", false, "").unwrap();
        advance(&ctx, "c2", "draft", "t", "e", false, "").unwrap();
        assert!(source_audit(&ctx, "c2", "t", "e").is_err());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn project_spec_defaults_and_overrides() {
        let _b = Bypass::new();
        let root = setup_full("spec");
        let ctx = Ctx::new(&root);
        let t = new_task(&ctx, &root, "p1", "zh/a/a.md");
        for k in PROJECT_SPEC_FIELDS {
            assert!(!t["project_spec"][k].as_str().unwrap_or("").trim().is_empty(), "{k}");
        }
        let mut ov = Map::new();
        ov.insert("audience".to_string(), json!("测试受众"));
        let t = create(
            &ctx,
            "p2",
            "retranslate",
            Some("zh/a/a.md"),
            "human",
            "full",
            "",
            "",
            &ov,
            false,
        )
        .unwrap();
        assert_eq!(t["project_spec"]["audience"], "测试受众");
        let mut bad = Map::new();
        bad.insert("bogus".to_string(), json!("x"));
        assert!(
            create(
                &ctx,
                "p3",
                "retranslate",
                Some("zh/a/a.md"),
                "human",
                "full",
                "",
                "",
                &bad,
                false,
            )
            .is_err()
        );
        let mut blank = Map::new();
        blank.insert("purpose".to_string(), json!("  "));
        assert!(
            create(
                &ctx,
                "p4",
                "retranslate",
                Some("zh/a/a.md"),
                "human",
                "full",
                "",
                "",
                &blank,
                false,
            )
            .is_err()
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn expected_prev_q_chain() {
        let _b = Bypass::new();
        let root = setup_full("prev");
        let ctx = Ctx::new(&root);
        let order = ctx.order().unwrap();
        let steps = ctx.steps().unwrap();
        assert_eq!(
            expected_prev(&order, &steps, "retranslate", "rv-05")
                .unwrap()
                .as_deref(),
            Some("rv-04_checked")
        );
        assert_eq!(
            expected_prev(&order, &steps, "retranslate", "rv-09")
                .unwrap()
                .as_deref(),
            Some("rv-08_checked")
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn order_and_steps_derive_from_pipeline_and_naming() {
        let root = setup("order");
        let ctx = Ctx::new(&root);
        assert_eq!(ctx.order().unwrap(), vec!["pending", "cleared", "x1_checked", "done"]);
        let steps = ctx.steps().unwrap();
        assert_eq!(steps.get("s1").map(String::as_str), Some("x1_checked"));
        assert_eq!(steps.get("x1").map(String::as_str), Some("x1_checked"));
        assert_eq!(steps.get("done").map(String::as_str), Some("done"));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn advance_rejects_skip_and_accepts_cleared() {
        let root = setup("advance");
        let ctx = Ctx::new(&root);
        let mut task: Value = serde_json::from_str(&fs::read_to_string(root.join("tasks/a/a.json")).unwrap()).unwrap();
        task["state"] = json!("pending");
        ctx.save_task(&task).unwrap();
        let err = advance(&ctx, "a", "s1", "tester", "evidence", false, "").unwrap_err();
        assert!(err.message.contains("要求状态 cleared"), "{err}");
        task["state"] = json!("cleared");
        ctx.save_task(&task).unwrap();
        let out = advance(&ctx, "a", "s1", "tester", "evidence", false, "").unwrap();
        assert_eq!(out["state"], "x1_checked");
        assert_eq!(out["steps"][0]["step"], "x1");
        let journal = fs::read_to_string(root.join("journal/a/a.ndjson")).unwrap();
        assert!(journal.contains("\"type\":\"pass\""));
        assert!(journal.contains("\"node\":\"x1\""));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn block_and_competence_roundtrip() {
        let root = setup("misc");
        let ctx = Ctx::new(&root);
        let out = block(&ctx, "a", "waiting").unwrap();
        assert_eq!(out["blockers"][0], "waiting");
        let out = competence(&ctx, "a", "tester", "q", "e", "d", "t").unwrap();
        assert_eq!(out["competences"]["tester"]["qualification"], "q");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn source_audit_requires_non_entry_state() {
        let root = setup("source");
        let ctx = Ctx::new(&root);
        let err = source_audit(&ctx, "a", "tester", "evidence").unwrap_err();
        assert!(
            err.message.contains("pending/cleared") || err.message.contains("状态 cleared"),
            "{err}"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn to_pretty_matches_python_indent2_without_trailing_newline() {
        let v = json!({"a": 1, "b": ["x"]});
        let got = String::from_utf8(to_pretty(&v).unwrap()).unwrap();
        assert_eq!(got, "{\n  \"a\": 1,\n  \"b\": [\n    \"x\"\n  ]\n}");
        assert!(!got.ends_with('\n'));
    }

    #[test]
    fn create_builds_spec_and_version_pin() {
        let root = setup("create");
        fs::remove_file(root.join("tasks/a/a.json")).unwrap();
        fs::write(root.join("zh/SUMMARY.md"), "* [A](a/a.md)\n").unwrap();
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::write(
            root.join("baseline/entries.json"),
            serde_json::to_string(&json!({"entries": [{
                "slug": "a",
                "pubinfo": {"substantive_revision": "2024-01-01", "first_published": "2023-01-01"},
                "archive_edition": "e1",
                "files": [{"kind": "main", "sha256": "abc"}]
            }]}))
            .unwrap(),
        )
        .unwrap();
        let ctx = Ctx::new(&root);
        let empty = Map::new();
        let out = create(&ctx, "a", "retranslate", None, "human", "full", "", "", &empty, false).unwrap();
        assert_eq!(out["state"], "pending");
        assert_eq!(out["zh_docs"][0], "zh/a/a.md");
        assert!(out.get("zh_doc").is_none());
        assert_eq!(out["project_spec"]["pe_level"], "n/a（人工翻译）");
        assert_eq!(out["version_pin"]["sha256"], "abc");
        assert_eq!(out["version_pin"]["archive_edition"], "e1");
        let err = create(&ctx, "a", "retranslate", None, "human", "full", "", "", &empty, false).unwrap_err();
        assert!(err.message.contains("任务已存在"), "{err}");
        fs::remove_dir_all(&root).ok();
    }

    // 073-A3.1：对齐 `test_task_ops.py` 的门禁函数组。

    fn spec_task(pe_level: &str) -> Value {
        json!({
            "slug": "a",
            "translation_mode": "human",
            "project_spec": {
                "language_pair": "en → zh-Hans", "content_type": "x", "audience": "a",
                "purpose": "p", "subject_field": "s", "terminology_basis": "t",
                "register": "r", "workflow": "w", "pe_level": pe_level, "qa_level": "q",
                "pre_edit": "e", "risk_level": "B 中", "confidentiality": "c",
                "delivery": "d", "communication": "m", "qualifications": "q"
            }
        })
    }

    #[test]
    fn project_spec_gate_blocks_missing_field() {
        let mut task = spec_task("n/a（人工翻译）");
        task["project_spec"]["audience"] = json!("");
        let err = project_spec_gate(&task).unwrap_err();
        assert!(err.contains("缺项 audience"), "{err}");
    }

    #[test]
    fn project_spec_gate_rejects_bad_risk_level() {
        let mut task = spec_task("n/a（人工翻译）");
        task["project_spec"]["risk_level"] = json!("X 未知");
        let err = project_spec_gate(&task).unwrap_err();
        assert!(err.contains("risk_level"), "{err}");
    }

    #[test]
    fn pe_gate_requires_system_and_evidence_keyword() {
        let mut task = json!({
            "slug": "a",
            "translation_mode": "llm-pe",
            "pe": {"level": "full", "system": "", "disclosure": "tr-02"}
        });
        let err = pe_gate(&task, "evidence").unwrap_err();
        assert!(err.contains("engine") || err.contains("引擎"), "{err}");
        task["pe"]["system"] = json!("model-x");
        let err = pe_gate(&task, "evidence").unwrap_err();
        assert!(err.contains("译后编辑") || err.contains("PE"), "{err}");
        assert!(pe_gate(&task, "译后编辑 evidence").is_ok());
    }

    #[test]
    fn pe_gate_light_requires_basis() {
        let task = json!({
            "slug": "a",
            "translation_mode": "llm-pe",
            "pe": {"level": "light", "system": "m", "disclosure": "d"}
        });
        let err = pe_gate(&task, "PE evidence").unwrap_err();
        assert!(err.contains("light_basis"), "{err}");
    }

    #[test]
    fn competence_gate_requires_four_fields() {
        let task = json!({
            "slug": "a",
            "competences": {"tester": {"qualification": "q", "experience": "", "domain": "d", "training": "t"}}
        });
        let err = competence_gate(&task, "tester").unwrap_err();
        assert!(err.contains("experience"), "{err}");
        let ok = json!({
            "slug": "a",
            "competences": {"tester": {"qualification": "q", "experience": "e", "domain": "d", "training": "t"}}
        });
        assert!(competence_gate(&ok, "tester").is_ok());
    }

    #[test]
    fn backfill_fields_populates_scope_and_drops_legacy() {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-task-fields-{}-{n}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tasks/a")).unwrap();
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::create_dir_all(root.join("en/a")).unwrap();
        fs::create_dir_all(root.join("zh/a")).unwrap();
        fs::write(root.join("zh/a/a.md"), "# A\n").unwrap();
        fs::write(root.join("en/a/a.md"), "# A\n").unwrap();
        fs::write(root.join("en/a/a.sup.md"), "# A sup\n").unwrap();
        fs::write(
            root.join("baseline/bundles.json"),
            r#"{"bundles":{"a":[{"file":"index.html"},{"file":"notes.html"},{"file":"sup.html"}]}}"#,
        )
        .unwrap();
        let legacy = json!({
            "slug": "a",
            "kind": "retranslate",
            "zh_doc": "zh/a/a.md",
            "state": "cleared",
            "steps": [],
            "blockers": [],
        });
        fs::write(
            root.join("tasks/a/a.json"),
            serde_json::to_string_pretty(&legacy).unwrap(),
        )
        .unwrap();

        let dry = backfill_fields(&root, false, false).unwrap();
        assert_eq!(dry["tasks"], 1);
        assert_eq!(dry["changed"], 1);
        assert_eq!(dry["written"], 0);
        let still_legacy: Value =
            serde_json::from_str(&fs::read_to_string(root.join("tasks/a/a.json")).unwrap()).unwrap();
        assert!(still_legacy.get("zh_doc").is_some());

        let go = backfill_fields(&root, true, true).unwrap();
        assert_eq!(go["written"], 1);
        let task: Value = serde_json::from_str(&fs::read_to_string(root.join("tasks/a/a.json")).unwrap()).unwrap();
        assert!(task.get("zh_doc").is_none());
        assert_eq!(task["zh_docs"], json!(["zh/a/a.md"]));
        assert_eq!(task["scope_files"], json!(["en/a/a.md", "en/a/a.sup.md"]));

        let again = backfill_fields(&root, false, true).unwrap();
        assert_eq!(again["skipped"], 1);
        assert_eq!(again["changed"], 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn backfill_fields_validates_all_before_writing() {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-task-fields-pre-{}-{n}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tasks/a")).unwrap();
        fs::create_dir_all(root.join("tasks/b")).unwrap();
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::create_dir_all(root.join("en/a")).unwrap();
        fs::create_dir_all(root.join("zh/a")).unwrap();
        fs::write(root.join("zh/a/a.md"), "# A\n").unwrap();
        fs::write(root.join("en/a/a.md"), "# A\n").unwrap();
        fs::write(
            root.join("baseline/bundles.json"),
            r#"{"bundles":{"a":[{"file":"index.html"}],"b":[{"file":"index.html"}]}}"#,
        )
        .unwrap();
        let legacy = |slug: &str, zh: &str| {
            json!({
                "slug": slug,
                "kind": "retranslate",
                "zh_doc": zh,
                "state": "cleared",
                "steps": [],
                "blockers": [],
            })
        };
        fs::write(
            root.join("tasks/a/a.json"),
            serde_json::to_string_pretty(&legacy("a", "zh/a/a.md")).unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("tasks/b/b.json"),
            serde_json::to_string_pretty(&legacy("b", "zh/b/b.md")).unwrap(),
        )
        .unwrap();
        let err = backfill_fields(&root, true, true).unwrap_err();
        assert_eq!(err.kind, TaskErrorKind::Precondition, "{err:?}");
        assert!(err.message.contains("missing=1"), "{err}");
        let after_a: Value = serde_json::from_str(&fs::read_to_string(root.join("tasks/a/a.json")).unwrap()).unwrap();
        assert!(after_a.get("zh_doc").is_some(), "写盘失败前不得改写其他任务");
        assert!(after_a.get("zh_docs").is_none(), "{after_a}");
        assert!(
            fs::read_dir(root.join("tasks/a"))
                .unwrap()
                .filter_map(Result::ok)
                .all(|e| !e.file_name().to_string_lossy().contains(".tmp")),
            "残留临时文件"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn slug_whitelist_rejects_path_characters() {
        assert!(Ctx::is_safe_slug("abduction"));
        assert!(Ctx::is_safe_slug("18thGerman-preKant"));
        assert!(Ctx::is_safe_slug("a_b-2"));
        assert!(!Ctx::is_safe_slug(""));
        assert!(!Ctx::is_safe_slug("../x"));
        assert!(!Ctx::is_safe_slug("a/b"));
        assert!(!Ctx::is_safe_slug("a\\b"));
        assert!(!Ctx::is_safe_slug("a.b"));
        assert!(!Ctx::is_safe_slug("-lead"));
        assert!(!Ctx::is_safe_slug("a b"));
    }
}
