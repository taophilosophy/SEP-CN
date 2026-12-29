//! E5 W5 池写入复核（只读）：`status=new` 候选 layer／triage 全覆盖、分层闭合。
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("sep-core 的父目录是仓库根")
        .to_path_buf()
}

#[test]
fn pool_new_candidates_have_layer_and_triage() {
    let text = fs::read_to_string(repo_root().join("tasks/term-pool.json")).expect("读 term-pool.json 失败");
    let pool: serde_json::Value = serde_json::from_str(&text).expect("term-pool.json 非合法 JSON");
    let candidates = pool
        .get("candidates")
        .and_then(|v| v.as_array())
        .expect("缺少 candidates 数组");
    let mut layers: BTreeMap<String, usize> = BTreeMap::new();
    let mut triage: BTreeMap<String, usize> = BTreeMap::new();
    let mut missing = 0usize;
    let mut new_count = 0usize;
    for c in candidates {
        if c.get("status").and_then(|v| v.as_str()) != Some("new") {
            continue;
        }
        new_count += 1;
        let layer = c.get("layer").and_then(|v| v.as_str()).unwrap_or("");
        let tri = c.get("triage").and_then(|v| v.as_str()).unwrap_or("");
        if layer.is_empty() || tri.is_empty() {
            missing += 1;
        }
        *layers.entry(layer.to_string()).or_insert(0) += 1;
        *triage.entry(tri.to_string()).or_insert(0) += 1;
    }
    // 数值断言改为结构判据（2026-12-29 A 案轨道三）。
    //
    // 理由：new 候选数与各层／各 triage 分项随 I 组每次写库（含未来池回写）漂移，
    // 精确硬编码等于要求「池不得变动」，每次写库后必然失配。
    //
    // 保留的判据是结构性的、数据驱动：
    //   ① 每个 new 候选都须有 layer 与 triage（上面逐条校验 missing==0）
    //   ② 层集合恰为 L1–L5，各层均须有候选
    //   ③ triage 集合恰为六类，各类均须有候选
    //   ④ 层合计与 triage 合计均须等于 new 总数（同一集合的两种划分，须严格闭合）
    assert_eq!(missing, 0, "new 候选缺 layer／triage");
    assert!(new_count > 0, "new 候选不应为空");
    assert_eq!(layers.len(), 5, "层集合应恰为 5 层");
    for key in ["L1", "L2", "L3", "L4", "L5"] {
        assert!(layers.get(key).copied().unwrap_or(0) > 0, "层 {key} 应有候选");
    }
    assert_eq!(layers.values().sum::<usize>(), new_count, "层合计须等于 new 总数");
    assert_eq!(triage.len(), 6, "triage 集合应恰为 6 类");
    for key in ["deferred", "done", "person_line", "q_layer", "registered", "work_line"] {
        assert!(triage.get(key).copied().unwrap_or(0) > 0, "triage {key} 应有候选");
    }
    assert_eq!(triage.values().sum::<usize>(), new_count, "triage 合计须等于 new 总数");
}
