//! TBX DCA 投影（069 T087／FR-26）：DCT 为 canonical，DCA 为确定性投影。
//!
//! 输出结构：根 `style="dca"`，条目为 `termEntry`，语种为 `langSet/tig/term`；
//! descrip 字段序复用 DCT 的 `descrip_lines`，两风格字段集合按构造等价。
//! 同一输入二次导出字节一致（确定性排序与固定序列化）。

use std::path::Path;

use serde_json::json;
use sha2::{Digest, Sha256};

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};

use super::tbx::{self, HeaderCounts, Kind, NS, Record, SORT_PROFILE, descrip_lines, escape, sorted};

fn dca_text(kind: Kind, records: &[Record], counts: &HeaderCounts) -> String {
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str(&format!(
        "<tbx xmlns=\"{}\" style=\"dca\" type=\"TBX-Core\" xml:lang=\"en\">\n",
        NS
    ));
    out.push_str("  <tbxHeader>\n");
    out.push_str(&format!(
        "    <fileDesc><sourceDesc><p>{}</p></sourceDesc></fileDesc>\n",
        escape(kind.source_desc())
    ));
    out.push_str(&format!(
        "    <encodingDesc><p>{}</p></encodingDesc>\n",
        escape(&counts.line())
    ));
    out.push_str(&format!("    <descrip type=\"profile\">{}</descrip>\n", kind.profile()));
    out.push_str(&format!(
        "    <descrip type=\"profileVersion\">{}</descrip>\n",
        kind.profile_version()
    ));
    out.push_str(&format!(
        "    <descrip type=\"sortProfile\">{}</descrip>\n",
        SORT_PROFILE
    ));
    out.push_str("  </tbxHeader>\n");
    out.push_str("  <text>\n    <body>\n");
    for rec in sorted(records) {
        out.push_str(&format!("      <termEntry id=\"{}\">\n", rec.id));
        for (typ, value) in descrip_lines(rec) {
            out.push_str(&format!(
                "        <descrip type=\"{}\">{}</descrip>\n",
                typ,
                escape(&value)
            ));
        }
        if !rec.source.is_empty() {
            let lang = if rec.source_lang.is_empty() {
                tbx::source_lang(&rec.source, &rec.first)
            } else {
                rec.source_lang.clone()
            };
            out.push_str(&format!(
                "        <langSet xml:lang=\"{}\"><tig><term>{}</term></tig></langSet>\n",
                lang,
                escape(&rec.source)
            ));
        }
        if !rec.target.is_empty() {
            out.push_str(&format!(
                "        <langSet xml:lang=\"zh-Hans\"><tig><term>{}</term></tig></langSet>\n",
                escape(&rec.target)
            ));
        }
        out.push_str("      </termEntry>\n");
    }
    out.push_str("    </body>\n  </text>\n</tbx>\n");
    out
}

fn sha256_hex(text: &str) -> String {
    let mut h = Sha256::new();
    h.update(text.as_bytes());
    crate::hex_lower(h.finalize())
}

pub fn run(root: &Path, kind_name: &str, style: &str, out: Option<&str>, check: bool) -> Envelope {
    if style != "dca" {
        return Envelope::new("termbase export", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_STYLE",
            format!("--style 只接受 dca，收到 {style}"),
        )]);
    }
    let kind = match kind_name {
        "terms" => Kind::Terms,
        "persons" => Kind::Persons,
        "quotations" => Kind::Quotations,
        other => {
            return Envelope::new("termbase export", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_KIND",
                format!("--kind 只接受 terms／persons／quotations，收到 {other}"),
            )]);
        }
    };
    let path = root.join("baseline/termbase").join(kind.file_name());
    if !path.is_file() {
        return Envelope::new("termbase export", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("缺 {}", path.display()),
        )]);
    }
    let parsed = match tbx::parse(&path) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("termbase export", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_DATA_ERROR", e)]);
        }
    };

    let text = dca_text(kind, &parsed.records, &parsed.header);
    let text2 = dca_text(kind, &parsed.records, &parsed.header);
    let deterministic = text == text2 && sha256_hex(&text) == sha256_hex(&text2);
    let expected_lang = parsed.records.iter().filter(|r| !r.source.is_empty()).count()
        + parsed.records.iter().filter(|r| !r.target.is_empty()).count();
    let actual_lang = text.matches("<langSet ").count();
    let field_equivalent = expected_lang == actual_lang;

    let mut errors = Vec::new();
    if !deterministic {
        errors.push(Diagnostic::error("E_NONDETERMINISTIC", "二次导出字节不一致"));
    }
    if !field_equivalent {
        errors.push(Diagnostic::error(
            "E_FIELD_MISMATCH",
            format!("langSet 数不符：期望 {expected_lang}，实际 {actual_lang}"),
        ));
    }

    let mut written = String::new();
    if check {
        let exit = if errors.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
        let mut env = Envelope::new("termbase export", exit).with_data(json!({
            "kind": kind_name,
            "style": "dca",
            "entries": parsed.records.len(),
            "sha256": sha256_hex(&text),
            "deterministic": deterministic,
            "field_equivalent": field_equivalent,
            "written": written,
            "check_only": true,
            "out": out.unwrap_or(""),
        }));
        if !errors.is_empty() {
            env = env.with_errors(errors);
        }
        return env;
    }

    if let Some(o) = out {
        if o.contains("..") {
            errors.push(Diagnostic::error("E_PATH", "--out 不得含 .."));
        } else {
            let dest = root.join(o);
            if !dest.starts_with(root) {
                errors.push(Diagnostic::error("E_PATH", "--out 越出仓库根"));
            } else {
                match std::fs::write(&dest, &text) {
                    Ok(()) => written = o.to_string(),
                    Err(e) => errors.push(Diagnostic::error(
                        "E_DATA_ERROR",
                        format!("写入 {} 失败：{e}", dest.display()),
                    )),
                }
            }
        }
    }

    let exit = if errors.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    let mut env = Envelope::new("termbase export", exit).with_data(json!({
        "kind": kind_name,
        "style": "dca",
        "entries": parsed.records.len(),
        "sha256": sha256_hex(&text),
        "deterministic": deterministic,
        "field_equivalent": field_equivalent,
        "written": written,
        "check_only": check,
    }));
    if !errors.is_empty() {
        env = env.with_errors(errors);
    }
    env
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-tbexp-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    fn fixture(tag: &str) -> std::path::PathBuf {
        let root = unique(tag);
        fs::create_dir_all(root.join("baseline/termbase")).expect("dir");
        let mut rec = Record::base(Kind::Terms, "此在", "Dasein", "此在");
        rec.definition = "定义".to_string();
        rec.date = "2026-12-01".to_string();
        let recs = vec![rec];
        let c = tbx::counts(&recs);
        let text = tbx::serialize(Kind::Terms, &recs, &c);
        fs::write(root.join("baseline/termbase/terms.tbx"), text).expect("write tbx");
        root
    }

    #[test]
    fn export_dca_check_is_deterministic_and_field_equivalent() {
        let root = fixture("ok");
        let env = run(&root, "terms", "dca", None, true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.data);
        assert_eq!(env.data["entries"], 1);
        assert_eq!(env.data["deterministic"], true);
        assert_eq!(env.data["field_equivalent"], true);
        assert_eq!(env.data["check_only"], true);
        let sha = env.data["sha256"].as_str().expect("sha");
        assert_eq!(sha.len(), 64);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn export_writes_out_and_rejects_path_escape() {
        let root = fixture("out");
        fs::create_dir_all(root.join("out")).expect("out dir");
        let env = run(&root, "terms", "dca", Some("out/dca.tbx"), false);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.data);
        assert_eq!(env.data["written"], "out/dca.tbx");
        let written = fs::read_to_string(root.join("out/dca.tbx")).expect("read");
        assert!(written.contains("style=\"dca\""));
        let bad = run(&root, "terms", "dca", Some("../escape.tbx"), false);
        assert_eq!(bad.exit_code, EXIT_VIOLATION);
        assert!(bad.errors.iter().any(|e| e.code == "E_PATH"));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn export_rejects_bad_style_kind_and_missing_file() {
        let root = fixture("bad");
        let env = run(&root, "terms", "dct", None, true);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        let env = run(&root, "nope", "dca", None, true);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        let env = run(&root, "persons", "dca", None, true);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
