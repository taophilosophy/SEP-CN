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
    assert_eq!(missing, 0, "new 候选缺 layer／triage");
    assert_eq!(new_count, 57_099);
    for (key, count) in [
        ("L1", 15_721),
        ("L2", 8_325),
        ("L3", 20_140),
        ("L4", 7_619),
        ("L5", 5_294),
    ] {
        assert_eq!(layers.get(key), Some(&count), "层 {key} 计数不符");
    }
    assert_eq!(layers.len(), 5);
    assert_eq!(layers.values().sum::<usize>(), 57_099);
    for (key, count) in [
        ("deferred", 42_070),
        ("done", 1_784),
        ("person_line", 8_663),
        ("q_layer", 22),
        ("queued", 3_933),
        ("registered", 349),
        ("work_line", 278),
    ] {
        assert_eq!(triage.get(key), Some(&count), "triage {key} 计数不符");
    }
    assert_eq!(triage.len(), 7);
    assert_eq!(triage.values().sum::<usize>(), 57_099);
}
