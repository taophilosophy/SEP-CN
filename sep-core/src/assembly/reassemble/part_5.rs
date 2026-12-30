//! `assembly/reassemble.rs` 子模块 part_5（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) static PIPE_SEP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\s:|-]+$").unwrap());
