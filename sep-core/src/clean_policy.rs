//! 缓存／产物／垃圾清理策略的单一机器事实源加载器（ADR-0147）。
//!
//! `rules/clean-policy.json` 在编译期以 `include_str!` 嵌入，运行期解析为只读策略表；
//! `checks::clean` 与 `checks::junk` 共用同一份分类、预算、保留期与保护名单，避免
//! ADR-0111 表 1、任务书、代码常量、`layout.json` 四处各说各话。单测校验嵌入副本与
//! 磁盘文件逐字节一致（防止“编译进去的是旧版”）。

use serde::Deserialize;
use std::sync::OnceLock;

/// 与仓库根 `rules/clean-policy.json` 同字节的编译期副本。
pub(crate) const POLICY_JSON: &str = include_str!("../../rules/clean-policy.json");

#[derive(Debug, Deserialize)]
#[allow(dead_code)] // adr/updated/units 等为策略文档元数据，由单测校验
pub(crate) struct Policy {
    pub schema: String,
    pub adr: String,
    pub updated: String,
    pub units: String,
    pub protected_root_dirs: Vec<String>,
    pub protected_paths: Vec<String>,
    pub never_delete: Vec<String>,
    pub skip_dirs: Vec<String>,
    pub junk: JunkPolicy,
    pub classes: Vec<ClassPolicy>,
    pub outside: Vec<OutsidePolicy>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct JunkPolicy {
    pub dirs: Vec<String>,
    pub files: Vec<String>,
    pub suffixes: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
#[allow(dead_code)] // owner/default_action/invalidation 为策略文档元数据，由单测校验
pub(crate) struct ClassPolicy {
    pub kind: String,
    pub paths: Vec<String>,
    pub budget_mib: u64,
    pub retention_days: u32,
    /// `dir`＝整目录；`rust-target`＝仅 debug／incremental 子树；`per-file`＝按 mtime 逐文件。
    pub mode: String,
    /// 空串＝无需开关；否则为 `include-target`／`include-mimosa`／`include-state`／`include-script`／`include-site`。
    pub flag: String,
    pub owner: String,
    pub default_action: String,
    pub invalidation: String,
}

#[derive(Debug, Deserialize, Clone)]
pub(crate) struct OutsidePolicy {
    pub name: String,
    pub home_subpath: String,
    pub budget_mib: u64,
    pub note: String,
}

impl ClassPolicy {
    pub(crate) fn budget_bytes(&self) -> u64 {
        self.budget_mib.saturating_mul(1024 * 1024)
    }
}

fn parse(text: &str) -> Policy {
    serde_json::from_str(text).expect("rules/clean-policy.json 必须是合法策略 JSON（编译期嵌入）")
}

/// 全局只读策略（首次调用时解析）。
pub(crate) fn policy() -> &'static Policy {
    static POLICY: OnceLock<Policy> = OnceLock::new();
    POLICY.get_or_init(|| {
        let p = parse(POLICY_JSON);
        assert_eq!(p.schema, "sep-cn-clean-policy/1", "clean-policy schema 版本不符");
        p
    })
}

/// 按 kind 取类（089 SEP-058：不再为未知 kind 提供 1 MiB／7 天静默兜底；
/// 调用方直接持有 `ClassPolicy`，拼错类名在编译期／策略单测即暴露）。
pub(crate) fn class(kind: &str) -> Option<&'static ClassPolicy> {
    policy().classes.iter().find(|c| c.kind == kind)
}

/// 策略内必备类（合成候选如 `.vitepress/dist-*` 的类由策略保证存在，缺类即数据错误）。
pub(crate) fn require_class(kind: &str) -> &'static ClassPolicy {
    class(kind).unwrap_or_else(|| panic!("rules/clean-policy.json 缺少 class：{kind}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_policy_matches_repo_file() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("父目录为仓库根");
        let on_disk =
            std::fs::read_to_string(root.join("rules/clean-policy.json")).expect("读 rules/clean-policy.json");
        assert_eq!(
            on_disk.as_str(),
            POLICY_JSON,
            "嵌入副本与磁盘 rules/clean-policy.json 不一致：改策略后须重新构建"
        );
    }

    #[test]
    fn policy_is_well_formed() {
        let p = policy();
        assert!(p.adr.contains("ADR-0147"));
        assert!(!p.classes.is_empty());
        assert!(!p.protected_paths.is_empty());
        assert!(!p.never_delete.is_empty());
        for c in &p.classes {
            assert!(
                matches!(c.mode.as_str(), "dir" | "rust-target" | "per-file"),
                "未知 mode：{}",
                c.mode
            );
            assert!(c.budget_mib > 0, "{} 预算须为正", c.kind);
            assert!(c.retention_days > 0, "{} 保留期须为正", c.kind);
            assert!(
                matches!(
                    c.flag.as_str(),
                    "" | "include-target" | "include-mimosa" | "include-state" | "include-script" | "include-site"
                ),
                "未知 flag：{}",
                c.flag
            );
            for path in &c.paths {
                assert!(!path.ends_with('/'), "路径不带尾斜杠：{path}");
                assert!(!path.contains(".."), "策略路径不得含 ..：{path}");
            }
        }
        let mut seen = std::collections::HashSet::new();
        for c in &p.classes {
            for path in &c.paths {
                assert!(seen.insert(path.clone()), "策略路径重复登记：{path}");
            }
        }
    }

    #[test]
    fn budgets_match_adr_0111() {
        assert_eq!(require_class("rust-build").budget_bytes(), 4 * 1024 * 1024 * 1024);
        assert_eq!(require_class("build-accel").budget_bytes(), 2 * 1024 * 1024 * 1024);
        assert_eq!(require_class("tool-cache").budget_bytes(), 1024 * 1024 * 1024);
        assert_eq!(require_class("python-cache").budget_bytes(), 100 * 1024 * 1024);
        assert_eq!(require_class("run-report").retention_days, 30);
        assert_eq!(require_class("session-draft").retention_days, 7);
        assert!(class("no-such-kind").is_none(), "未知 kind 不得被静默兜底");
    }
}
