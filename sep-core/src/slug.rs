//! 词条／任务 slug 字符白名单（唯一单点）。
//!
//! 约束：非空、不以 `-` 开头，仅 ASCII 字母数字、`-`、`_`。拒绝 `/`、`\`、`.`、空白与
//! 控制字符，防止 slug 拼入 `tasks/`、`html/`、`en/`、`journal/` 等路径时越出仓库根。

/// slug 是否通过字符白名单。
pub fn is_valid(slug: &str) -> bool {
    !slug.is_empty()
        && !slug.starts_with('-')
        && slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

#[cfg(test)]
mod tests {
    use super::is_valid;

    #[test]
    fn accepts_real_world_slugs() {
        assert!(is_valid("abduction"));
        assert!(is_valid("18thGerman-preKant"));
        assert!(is_valid("a_b-2"));
    }

    #[test]
    fn rejects_path_characters_and_empty() {
        for bad in ["", "../x", "a/b", "a\\b", "a.b", "-lead", "a b", "a\0b", "a%20b"] {
            assert!(!is_valid(bad), "{bad:?} 应被拒绝");
        }
    }
}
