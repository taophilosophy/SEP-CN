//! 规则登记册共享加载器（translation-methodology v3.2.x `rule-registry.json`）。
//!
//! 供宿主检查器读取规则 ID 与阈值（ADR-0158；specs/094）。登记册本体只读，
//! 缺文件或 JSON 非法时返回错误由调用方决定回退或失败。

use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// 登记册在仓库内的默认相对路径（宿主参考副本）。
pub const REGISTRY_REL: &str = "rules/reference/translation-methodology/assets/rules/rule-registry.json";

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub(crate) struct RuleMeta {
    pub id: String,
    pub family: String,
    pub title: String,
    pub mode: String,
    pub level: String,
    pub metric: Option<String>,
    pub threshold_default: Option<f64>,
    pub codes: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct RuleRegistry {
    #[allow(dead_code)]
    pub path: PathBuf,
    rules: Vec<RuleMeta>,
    by_id: BTreeMap<String, usize>,
}

impl RuleRegistry {
    /// 从仓库根读取登记册；`rel` 为 `None` 时使用 [`REGISTRY_REL`]。
    pub(crate) fn load(root: &Path, rel: Option<&str>) -> Result<Self, String> {
        let path = match rel {
            Some(raw) => {
                let given = PathBuf::from(raw);
                if given.is_absolute() { given } else { root.join(given) }
            }
            None => root.join(REGISTRY_REL),
        };
        Self::load_path(&path)
    }

    /// 从指定路径读取并解析登记册。
    pub(crate) fn load_path(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("无法读取规则登记册 {}：{e}", path.display()))?;
        let value: Value = serde_json::from_str(&text).map_err(|e| format!("规则登记册 JSON 解析失败：{e}"))?;
        let items = value
            .get("rules")
            .and_then(Value::as_array)
            .ok_or_else(|| "规则登记册缺少 rules 数组".to_string())?;
        let mut rules = Vec::with_capacity(items.len());
        let mut by_id = BTreeMap::new();
        for (index, item) in items.iter().enumerate() {
            let Some(obj) = item.as_object() else {
                return Err(format!("规则登记册 rules[{index}] 非对象"));
            };
            let Some(id) = obj.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) else {
                return Err(format!("规则登记册 rules[{index}] 缺 id"));
            };
            let meta = RuleMeta {
                id: id.to_string(),
                family: obj.get("family").and_then(Value::as_str).unwrap_or("").to_string(),
                title: obj.get("title").and_then(Value::as_str).unwrap_or("").to_string(),
                mode: obj.get("mode").and_then(Value::as_str).unwrap_or("").to_string(),
                level: obj.get("level").and_then(Value::as_str).unwrap_or("").to_string(),
                metric: obj.get("metric").and_then(Value::as_str).map(str::to_string),
                threshold_default: obj
                    .get("threshold")
                    .and_then(|t| t.get("default"))
                    .and_then(Value::as_f64),
                codes: obj
                    .get("codes")
                    .and_then(Value::as_array)
                    .map(|codes| codes.iter().filter_map(Value::as_str).map(str::to_string).collect())
                    .unwrap_or_default(),
            };
            if by_id.insert(id.to_string(), rules.len()).is_some() {
                return Err(format!("规则登记册 id 重复：{id}"));
            }
            rules.push(meta);
        }
        Ok(Self {
            path: path.to_path_buf(),
            rules,
            by_id,
        })
    }

    /// 按规则 ID 取元数据。
    pub(crate) fn find(&self, id: &str) -> Option<&RuleMeta> {
        self.by_id.get(id).and_then(|index| self.rules.get(*index))
    }

    /// 按规则 ID 取默认阈值（登记册 `threshold.default`，单位由 `threshold.unit` 声明）。
    pub(crate) fn threshold_default(&self, id: &str) -> Option<f64> {
        self.find(id).and_then(|rule| rule.threshold_default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."))
    }

    #[test]
    fn loads_repo_registry_and_reads_language_threshold() {
        let root = repo_root();
        let registry = RuleRegistry::load(&root, None).expect("读取仓库规则登记册失败");
        assert!(registry.path.ends_with("rule-registry.json"));
        assert_eq!(registry.threshold_default("lang.sentence-length"), Some(70.0));
        assert_eq!(registry.threshold_default("punct.dash.density"), Some(6.0));
        let rule = registry.find("lang.sentence-length").expect("缺 lang.sentence-length");
        assert_eq!(rule.family, "language");
        assert_eq!(rule.codes, vec!["I_LONG_SENTENCE".to_string()]);
        assert!(registry.find("no.such.rule").is_none());
    }

    #[test]
    fn rejects_missing_file_malformed_json_and_duplicate_ids() {
        let root = repo_root();
        let err = RuleRegistry::load(&root, Some("rules/no-such-registry.json")).expect_err("应报错");
        assert!(err.contains("无法读取规则登记册"), "{err}");

        let dir = std::env::temp_dir().join(format!("sep-rule-registry-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("建临时目录失败");
        let bad_json = dir.join("bad.json");
        fs::write(&bad_json, "{not json").expect("写坏 JSON 失败");
        let err = RuleRegistry::load_path(&bad_json).expect_err("应报 JSON 错");
        assert!(err.contains("JSON 解析失败"), "{err}");

        let dup = dir.join("dup.json");
        fs::write(
            &dup,
            r#"{"rules":[{"id":"a.b","threshold":{"default":1.5}},{"id":"a.b"}]}"#,
        )
        .expect("写重复 id 失败");
        let err = RuleRegistry::load_path(&dup).expect_err("应报重复 id");
        assert!(err.contains("id 重复"), "{err}");

        let missing_rules = dir.join("missing-rules.json");
        fs::write(&missing_rules, r#"{"version":"3.2.1"}"#).expect("写缺 rules 失败");
        let err = RuleRegistry::load_path(&missing_rules).expect_err("应报缺 rules");
        assert!(err.contains("缺少 rules 数组"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }
}
