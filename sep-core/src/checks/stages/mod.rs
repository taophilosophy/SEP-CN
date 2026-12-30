// 由原单文件按 ADR-0147（>2000 行模块拆分）拆分为子模块；行为与 crate 内路径不变。
use crate::checks::standards::{std_base, std_tokens};
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

mod part_1;
mod part_2;
mod part_3;
mod part_4;
pub(crate) use part_1::*;
pub(crate) use part_2::*;
pub(crate) use part_3::*;
pub(crate) use part_4::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    // 073-A3.1：对齐 `test_check_stages.py` 的 pipeline／naming 组。

    fn repo_root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap_or(Path::new("."))
            .to_path_buf()
    }

    fn real_registry() -> Value {
        let text = fs::read_to_string(repo_root().join("rules/naming.json")).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn repo_registry_validates_empty() {
        assert!(
            validate_naming(&real_registry()).is_empty(),
            "{:?}",
            validate_naming(&real_registry())
        );
    }

    #[test]
    fn bad_identifier_rejected() {
        let mut reg = real_registry();
        reg["nodes"][0]["identifier"] = serde_json::json!("bad-id");
        let errs = validate_naming(&reg);
        assert!(errs.iter().any(|e| e.contains("identifier 不合规")), "{errs:?}");
    }

    #[test]
    fn repo_pipeline_is_green() {
        let root = repo_root();
        // 本地工作树可能带未提交改动（ST5 会如实红）；CI/收工时须全绿。
        let dirty = std::process::Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(&root)
            .output()
            .map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
            .unwrap_or(false);
        let env = run(&root);
        assert!(env.data["total"].as_u64().unwrap_or(0) > 0);
        let fails: Vec<&Value> = env.data["results"]
            .as_array()
            .map(|a| a.iter().filter(|r| r["ok"] == false).collect())
            .unwrap_or_default();
        if dirty {
            assert!(
                fails
                    .iter()
                    .all(|r| r["code"] == "ST5" && r["name"] == "marks 源文件零改写"),
                "脏工作树下只允许 ST5 源文件项红：{fails:?}"
            );
        } else {
            assert!(fails.is_empty(), "{fails:?}");
            assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        }
    }

    // ---- S1/S2/S5/S6/S7 与 ST3/ST4/ST8 反例（自 test_check_stages.py／test_naming.py 移植）----

    fn repo_pipeline() -> Value {
        let text = fs::read_to_string(repo_root().join("rules/pipeline.json")).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sep-stages-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn node_mut<'a>(pipe: &'a mut Value, id: &str) -> &'a mut Value {
        pipe["nodes"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|n| n["id"].as_str() == Some(id))
            .unwrap()
    }

    fn has_fail(hits: &[Hit], code: &str, name: &str) -> bool {
        hits.iter().any(|h| h.code == code && h.name == name && !h.ok)
    }

    #[test]
    fn carrier_errata_is_rust_and_resolves() {
        let pipe = repo_pipeline();
        let c = &pipe["criteria_carrier"]["errata_check"];
        assert_eq!(c["kind"], "rust", "{c}");
        let rel = c["path"].as_str().unwrap();
        assert!(repo_root().join(rel).is_file(), "{rel}");
    }

    #[test]
    fn s2_dual_gate_red() {
        let mut pipe = repo_pipeline();
        node_mut(&mut pipe, "tr-03")["criteria"] = json!(["check_pairs", "check_style"]);
        let hits = evaluate_structure(&repo_root(), &pipe);
        assert!(has_fail(&hits, "S2", "判据硬拦唯一"), "{hits:?}");
    }

    #[test]
    fn s1_break_chain_red() {
        let mut pipe = repo_pipeline();
        node_mut(&mut pipe, "ex-03")["prev"] = Value::Null;
        let hits = evaluate_structure(&repo_root(), &pipe);
        assert!(has_fail(&hits, "S1", "链首唯一"), "{hits:?}");
    }

    #[test]
    fn s5_dangling_carrier_red() {
        let mut pipe = repo_pipeline();
        node_mut(&mut pipe, "tr-03")["criteria"] = json!(["nonexistent_tool"]);
        pipe["criteria_owner"]["nonexistent_tool"] = json!(["tr-03"]);
        let hits = evaluate_structure(&repo_root(), &pipe);
        assert!(has_fail(&hits, "S5", "判据承载体可解析"), "{hits:?}");
    }

    #[test]
    fn s5_warn_carrier_on_hard_gate_red() {
        let mut pipe = repo_pipeline();
        pipe["criteria_carrier"]["check_style"] =
            json!({"kind": "external", "config": ".nonexistent.jsonc", "level": "warn"});
        let hits = evaluate_structure(&repo_root(), &pipe);
        assert!(has_fail(&hits, "S5", "硬拦判据不由告警级承载"), "{hits:?}");
    }

    #[test]
    fn s6_multi_criteria_declares_object_class() {
        let pipe = repo_pipeline();
        for n in arr(&pipe, "nodes") {
            let crit = arr(n, "criteria").iter().filter(|x| !x.is_null()).count();
            if crit > 1 {
                assert!(!n.get("object_class").is_none_or(|v| v.is_null()), "{}", s(n, "id"));
            }
        }
    }

    #[test]
    fn s6_merge_detected() {
        let mut pipe = repo_pipeline();
        let crit = node_mut(&mut pipe, "rv-09")["criteria"].clone();
        let mut merged: Vec<Value> = crit.as_array().cloned().unwrap_or_default();
        merged.push(json!("cite_audit"));
        merged.push(json!("logic_audit"));
        node_mut(&mut pipe, "rv-09")["criteria"] = Value::Array(merged);
        let hits = evaluate_structure(&repo_root(), &pipe);
        assert!(
            hits.iter().any(|h| h.code == "S6" && !h.ok),
            "静默归并应被 S6 拦截：{hits:?}"
        );
    }

    #[test]
    fn st4_ex04_lodged_in_12_is_red() {
        let pipe = repo_pipeline();
        let mut reg = real_registry();
        for st in reg["stages"].as_array_mut().unwrap() {
            if st["id"] == "1.3.3" {
                st["nodes"] = json!([]);
            } else if st["id"] == "1.2.4" {
                st["nodes"] = json!(["ex-04"]);
            }
        }
        let mut hits = Vec::new();
        stage_track(&repo_root(), &pipe, &reg, &mut hits);
        assert!(has_fail(&hits, "ST4", "ex 寄居表逐条一致"), "{hits:?}");
    }

    #[test]
    fn st3_tr03_in_24_is_red() {
        let pipe = repo_pipeline();
        let mut reg = real_registry();
        for st in reg["stages"].as_array_mut().unwrap() {
            if st["id"] == "2.3" {
                st["nodes"] = json!([]);
            } else if st["id"] == "2.4" {
                st["nodes"] = json!(["tr-04", "tr-03"]);
            }
        }
        let mut hits = Vec::new();
        stage_track(&repo_root(), &pipe, &reg, &mut hits);
        assert!(hits.iter().any(|h| h.code == "ST3" && !h.ok), "{hits:?}");
    }

    #[test]
    fn st8_stage_token_in_tasks_is_red() {
        let d = tmp("stage-write");
        fs::create_dir_all(d.join("tasks")).unwrap();
        fs::write(d.join("tasks/t.json"), r#"{"kind":"retranslate","state":"1.2.3"}"#).unwrap();
        assert!(!write_ban(&d).expect("write_ban").is_empty(), "阶段号写入应被拦截");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn s7_new_node_without_registry_entry_is_red() {
        let mut pipe = repo_pipeline();
        pipe["nodes"].as_array_mut().unwrap().push(json!({
            "id": "rv-20", "prev": "sg-03", "type": "stage", "seg": "seg3",
            "criteria": [], "mandatory": false
        }));
        let hits = evaluate(&repo_root(), &pipe);
        assert!(has_fail(&hits, "S7", "登记表与管线一一对应"), "{hits:?}");
    }

    #[test]
    fn s7_unresolved_historical_node_is_red() {
        let d = tmp("journal");
        fs::create_dir_all(d.join("rules")).unwrap();
        fs::create_dir_all(d.join("journal")).unwrap();
        fs::copy(repo_root().join("rules/naming.json"), d.join("rules/naming.json")).unwrap();
        fs::write(d.join("journal/events.ndjson"), "{\"node\":\"phantom-node\"}\n").unwrap();
        let hits = evaluate(&d, &repo_pipeline());
        assert!(has_fail(&hits, "S7", "历史节点名可归一"), "{hits:?}");
    }

    #[test]
    fn s7_stray_task_state_is_red() {
        let d = tmp("task-state");
        fs::create_dir_all(d.join("rules")).unwrap();
        fs::create_dir_all(d.join("tasks")).unwrap();
        fs::copy(repo_root().join("rules/naming.json"), d.join("rules/naming.json")).unwrap();
        fs::write(d.join("tasks/t.json"), r#"{"kind":"retranslate","state":"halfway"}"#).unwrap();
        let hits = evaluate(&d, &repo_pipeline());
        assert!(has_fail(&hits, "S7", "任务状态名在词表内"), "{hits:?}");
    }

    #[test]
    fn st5_dirty_mark_source_is_red() {
        let d = tmp("mark-dirty");
        fs::create_dir_all(d.join("rules")).unwrap();
        fs::write(d.join("rules/pipe.json"), "a").unwrap();
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .args(args)
                .current_dir(&d)
                .output()
                .unwrap()
        };
        git(&["init", "-q"]);
        git(&["-c", "user.name=t", "-c", "user.email=t@example.com", "add", "."]);
        git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-qm",
            "x",
        ]);
        fs::write(d.join("rules/pipe.json"), "b").unwrap();
        let marks = vec![json!({"prefix": "P", "sources": ["rules/pipe.json"]})];
        assert_eq!(mark_git_bad(&d, &marks), vec!["P 源文件有未提交改动".to_string()]);
        let clean = tmp("mark-clean");
        assert!(mark_git_bad(&clean, &marks).is_empty(), "无 .git 时跳过");
    }

    #[test]
    fn s7_registry_reusing_reserved_number_is_red() {
        let mut reg = real_registry();
        reg["nodes"][0]["identifier"] = json!("ex-07");
        reg["nodes"][0]["state"] = Value::Null;
        let errs = validate_naming(&reg);
        assert!(
            errs.iter().any(|e| e.contains("预留") || e.contains("一一对应")),
            "{errs:?}"
        );
    }

    #[test]
    fn s6_overload_count_is_computed() {
        let pipe = repo_pipeline();
        let hits = evaluate_structure(&repo_root(), &pipe);
        let hit = hits
            .iter()
            .find(|h| h.code == "S6" && h.name == "节点对象类未过载（提示，≤3）")
            .expect("S6 过载项");
        assert_eq!(hit.detail, "过载=[\"rv-02=4\"]", "{hit:?}");
        assert!(hit.ok, "提示级检查不阻断：{hit:?}");
    }

    #[test]
    fn st1_cardinality_follows_registry_self_description() {
        let mut reg = real_registry();
        reg["revision"] = json!(
            reg["revision"]
                .as_str()
                .unwrap_or_default()
                .replace("stages 60", "stages 59")
        );
        let pipe = repo_pipeline();
        let mut hits = Vec::new();
        stage_track(&repo_root(), &pipe, &reg, &mut hits);
        assert!(has_fail(&hits, "ST1", "阶段轨基数 60／6／8／19"), "{hits:?}");
        let errs = validate_naming(&reg);
        assert!(errs.iter().any(|e| e.contains("阶段轨基数")), "{errs:?}");
    }

    #[test]
    fn st4_lodging_derived_from_stage_and_node_names() {
        let pipe = repo_pipeline();
        let mut reg = real_registry();
        for st in reg["stages"].as_array_mut().unwrap() {
            if st["id"] == "1.3.3" {
                st["name"] = json!("extract.renamed");
            }
        }
        let mut hits = Vec::new();
        stage_track(&repo_root(), &pipe, &reg, &mut hits);
        assert!(has_fail(&hits, "ST4", "ex 寄居表逐条一致"), "{hits:?}");
    }

    #[test]
    fn st7_reserved_set_derived_from_segments_and_active_stages() {
        let mut reg = real_registry();
        // 段登记把预留终点扩到 ex-10，而阶段表没有 1.10：派生集合须据此检出缺失。
        reg["segments"][0]["reserved"] = json!("ex-06 至 ex-10");
        let pipe = repo_pipeline();
        let mut hits = Vec::new();
        stage_track(&repo_root(), &pipe, &reg, &mut hits);
        assert!(
            hits.iter()
                .any(|h| h.code == "ST7" && h.name.contains("项在册") && !h.ok),
            "预留集合应由登记册派生并检出缺失：{hits:?}"
        );
    }

    #[test]
    fn st5_git_failure_in_dotgit_file_is_red_not_skipped() {
        let d = tmp("git-file");
        fs::create_dir_all(d.join("rules")).unwrap();
        fs::write(d.join("rules/pipe.json"), "a").unwrap();
        // worktree 的 .git 是文件；内容非法时 git 失败必须显式报错而非跳过。
        fs::write(d.join(".git"), "gitdir: /nonexistent/definitely-not-a-repo\n").unwrap();
        let marks = vec![json!({"prefix": "P", "sources": ["rules/pipe.json"]})];
        let bad = mark_git_bad(&d, &marks);
        assert!(!bad.is_empty(), "git 失败不得静默判绿");
        assert!(
            bad[0].contains("状态检查失败") || bad[0].contains("git 启动失败"),
            "{bad:?}"
        );
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn s6_carrier_key_without_domain_is_red() {
        let mut pipe = repo_pipeline();
        pipe["criteria_carrier"]["ghost_gate"] = json!({"kind": "manual"});
        let hits = evaluate_structure(&repo_root(), &pipe);
        assert!(
            has_fail(&hits, "S6", "判据对象域已登记"),
            "承载体漏登记 domain 应被 S6 拦截：{hits:?}"
        );
    }

    #[test]
    fn sg03_points_to_list_gates_without_hardcoded_count() {
        let pipe = repo_pipeline();
        let node = arr(&pipe, "nodes")
            .iter()
            .find(|n| s(n, "id") == "sg-03")
            .expect("sg-03 节点");
        let line = arr(node, "does")
            .iter()
            .filter_map(|v| v.as_str())
            .find(|x| x.starts_with("CI 全绿"))
            .expect("sg-03 CI 全绿条目");
        assert!(line.contains("--list-gates"), "{line}");
        assert!(!line.contains("项门禁"), "不得硬编码门禁项数：{line}");
    }

    #[test]
    fn check_junk_lives_in_infrastructure_gates() {
        let pipe = repo_pipeline();
        assert!(
            pipe["criteria_carrier"].get("check_junk").is_none(),
            "check_junk 非节点判据，不得留在 criteria_carrier"
        );
        let gate = &pipe["infrastructure_gates"]["check_junk"];
        assert_eq!(gate["kind"], "rust", "{gate}");
        let rel = gate["path"].as_str().expect("path");
        assert!(repo_root().join(rel).is_file(), "{rel}");
    }

    #[test]
    fn s7_duplicate_node_id_is_red() {
        let mut pipe = repo_pipeline();
        let first = pipe["nodes"].as_array().expect("nodes")[0].clone();
        pipe["nodes"].as_array_mut().expect("nodes").push(first);
        let hits = evaluate(&repo_root(), &pipe);
        let hit = hits
            .iter()
            .find(|h| h.code == "S7" && h.name == "登记表与管线一一对应")
            .expect("S7 一一对应项");
        assert!(!hit.ok, "重复节点 id 应被拦截：{hit:?}");
        assert!(hit.detail.contains("ex-01"), "{hit:?}");
    }

    #[test]
    fn st13_covers_da_t_astm_sae() {
        let d = tmp("st13");
        fs::create_dir_all(d.join("rules")).unwrap();
        fs::write(
            d.join("rules/standards.json"),
            r#"{"cited":[{"std_key":["DA/T 22"],"std":"DA/T 22-2015"}]}"#,
        )
        .unwrap();
        let mut reg = real_registry();
        for st in reg["stages"].as_array_mut().unwrap() {
            match st["id"].as_str() {
                Some("1.1.1") => st["standard"] = json!("DA/T 22-2015；DA/T 9999-2025"),
                Some("1.2") => st["standard"] = json!("ASTM F9999-25"),
                Some("1.3") => st["standard"] = json!("SAE J9999_209901"),
                _ => {}
            }
        }
        let pipe = repo_pipeline();
        let mut hits = Vec::new();
        stage_track(&d, &pipe, &reg, &mut hits);
        let hit = hits
            .iter()
            .find(|h| h.code == "ST13" && h.name == "标准身份指向 standards.json")
            .expect("ST13 项");
        assert!(!hit.ok, "未登记的 DA/T／ASTM／SAE 标准号应被检出：{hit:?}");
        assert!(hit.detail.contains("1.1.1:DA/T 9999"), "{:?}", hit.detail);
        assert!(hit.detail.contains("1.2:ASTM F9999"), "{:?}", hit.detail);
        assert!(hit.detail.contains("1.3:SAE J9999"), "{:?}", hit.detail);
        assert!(
            !hit.detail.contains("DA/T 22"),
            "已登记 DA/T 22 不应报未登记：{:?}",
            hit.detail
        );
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn st8_invalid_task_json_is_explicit_error() {
        let d = tmp("bad-task-json");
        fs::create_dir_all(d.join("tasks")).unwrap();
        fs::write(d.join("tasks/broken.json"), "{ not json").unwrap();
        let err = write_ban(&d).expect_err("非法 task JSON 必须显式报错");
        assert!(err.contains("broken.json"), "{err}");
        assert!(err.contains("非法 JSON"), "{err}");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn st8_invalid_journal_line_is_explicit_error() {
        let d = tmp("bad-journal-json");
        fs::create_dir_all(d.join("journal")).unwrap();
        fs::write(d.join("journal/events.ndjson"), "{\"node\":\"tr-03\"}\nnot json\n").unwrap();
        let err = write_ban(&d).expect_err("非法 journal 行必须显式报错");
        assert!(err.contains("events.ndjson"), "{err}");
        assert!(err.contains("第 2 行"), "{err}");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn st8_bad_task_json_marks_stage_track_red() {
        let d = tmp("st8-bad-task");
        fs::create_dir_all(d.join("rules")).unwrap();
        fs::create_dir_all(d.join("tasks")).unwrap();
        fs::copy(repo_root().join("rules/naming.json"), d.join("rules/naming.json")).unwrap();
        fs::write(d.join("tasks/broken.json"), "{ not json").unwrap();
        let hits = evaluate(&d, &repo_pipeline());
        let hit = hits
            .iter()
            .find(|h| h.code == "ST8" && h.name == "tasks／journal 无阶段号写入")
            .expect("ST8 项");
        assert!(!hit.ok, "{hit:?}");
        assert!(hit.detail.contains("broken.json"), "{hit:?}");
        let _ = fs::remove_dir_all(&d);
    }
}
