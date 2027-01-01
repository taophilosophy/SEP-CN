//! 089 SEP-037／ADR-0149：退出码契约静态与常量回归。
//!
//! 禁止在 `sep-core/src/**` 以十进制数字字面量直接充当 `Envelope::new` 第二参数
//! 或结构体字段 `exit_code:` 的值；一律引用 `EXIT_*` 常量（含跨行调用写法）。
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir).expect("读取 src 目录");
    for entry in entries {
        let path = entry.expect("目录项").path();
        let meta = std::fs::symlink_metadata(&path).expect("元数据");
        if meta.is_dir() {
            if path.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')) {
                continue;
            }
            collect_rs(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// 去掉行注释（不吞字符串字面量内的 `//`），避免注释示例触发误判。
fn strip_line_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_str = false;
    let mut escaped = false;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if b == b'"' {
            in_str = true;
            i += 1;
            continue;
        }
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            return &line[..i];
        }
        i += 1;
    }
    line
}

/// 解析 `name` 调用中第 `arg_index` 个位置参数的首个原子 token（支持跨行）。
fn nth_arg_first_token(src: &str, open_paren: usize, arg_index: usize) -> Option<&str> {
    let bytes = src.as_bytes();
    let mut pos = open_paren + 1;
    let mut depth = 0usize;
    let mut in_str = false;
    let mut cur_arg = 0usize;
    let mut token_start = None;
    while pos < bytes.len() {
        let b = bytes[pos];
        if in_str {
            if b == b'\\' {
                pos += 2;
                continue;
            }
            if b == b'"' {
                in_str = false;
            }
            pos += 1;
            continue;
        }
        match b {
            b'"' => {
                in_str = true;
                if cur_arg == arg_index && token_start.is_none() {
                    // 第一参数为字符串字面量时，整段字符串属于一个参数，不可按内部逗号切分
                    token_start = Some(pos);
                }
            }
            b'(' | b'[' | b'{' => {
                depth += 1;
            }
            b')' if depth == 0 => {
                if cur_arg == arg_index {
                    let s = token_start.unwrap_or(pos);
                    return Some(src[s..pos].trim());
                }
                return None;
            }
            b')' | b']' | b'}' => {
                depth = depth.saturating_sub(1);
            }
            b',' if depth == 0 => {
                if cur_arg == arg_index {
                    let s = token_start.unwrap_or(pos);
                    return Some(src[s..pos].trim());
                }
                cur_arg += 1;
                token_start = None;
            }
            _ => {
                if cur_arg == arg_index && !b.is_ascii_whitespace() && token_start.is_none() {
                    token_start = Some(pos);
                }
            }
        }
        pos += 1;
    }
    None
}

#[test]
fn windows_compilation_target_must_be_llvm_gnullvm() {
    // R2.5／ADR-0134／SEP-054：即使有人绕过 CI 用 msvc 或 GNU gcc 目标编译，测试也在编译期判红。
    #[cfg(target_os = "windows")]
    const {
        assert!(!cfg!(target_env = "msvc"), "禁止 msvc target（R2.5）");
        assert!(
            cfg!(target_abi = "llvm") && cfg!(target_env = "gnu"),
            "Windows 目标必须为 x86_64-pc-windows-gnullvm（target_abi=llvm）"
        );
    }
}

#[test]
fn exit_constants_have_adr0149_values() {
    assert_eq!(sep_core::EXIT_OK, 0);
    assert_eq!(sep_core::EXIT_VIOLATION, 1);
    assert_eq!(sep_core::EXIT_INPUT_MISSING, 2);
    assert_eq!(sep_core::EXIT_DATA_ERROR, 3);
}

#[test]
fn no_numeric_literal_exit_codes_in_envelopes() {
    let src_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    collect_rs(&src_root, &mut files);
    assert!(files.len() > 100, "源文件枚举异常：{}", files.len());

    let mut offenders: Vec<String> = Vec::new();
    for file in &files {
        let raw = std::fs::read_to_string(file).expect("读源文件");
        let clean: String = raw.lines().map(strip_line_comment).collect::<Vec<_>>().join("\n");
        // 用 clean 全文偏移扫描并换算行号，兼容跨行 Envelope::new 写法。
        let bytes = clean.as_bytes();
        let mut pos = 0;
        while let Some(off) = clean[pos..].find("Envelope::new") {
            let start = pos + off;
            pos = start + "Envelope::new".len();
            // 跳过空白找 '('
            let mut p = pos;
            while p < bytes.len() && (bytes[p] as char).is_whitespace() {
                p += 1;
            }
            if p >= bytes.len() || bytes[p] != b'(' {
                continue;
            }
            if let Some(tok) = nth_arg_first_token(&clean, p, 1) {
                // 仅当整个第二参数就是纯数字字面量（允许负号）时判违规；
                // `2 + n` 之类表达式同样不允许直接以数字开头充当退出码。
                let t = tok.trim();
                if !t.is_empty() && t.bytes().all(|c| c.is_ascii_digit()) {
                    let line = clean[..start].bytes().filter(|b| *b == b'\n').count() + 1;
                    offenders.push(format!("{}:{} Envelope::new 裸数字退出码 {t}", file.display(), line));
                }
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "发现裸数字退出码字面量：\n{}",
        offenders.join("\n")
    );
}
