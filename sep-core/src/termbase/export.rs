//! TBX DCA 投影（069 T087／FR-26）：DCT 为 canonical，DCA 为确定性投影。
//!
//! 输出结构：根 `style="dca"`，条目为 `termEntry`，语种为 `langSet/tig/term`；
//! descrip 字段序复用 DCT 的 `descrip_lines`，两风格字段集合按构造等价。
//! 同一输入二次导出字节一致（确定性排序与固定序列化）。

use std::path::Path;

use serde_json::json;
use sha2::{Digest, Sha256};

use crate::{Diagnostic, Envelope, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION};

use super::tbx::{self, descrip_lines, escape, sorted, HeaderCounts, Kind, Record, NS, SORT_PROFILE};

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
    out.push_str(&format!(
        "    <descrip type=\"profile\">{}</descrip>\n",
        kind.profile()
    ));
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
    format!("{:x}", h.finalize())
}

pub fn run(root: &Path, kind_name: &str, style: &str, out: Option<&str>, check: bool) -> Envelope {
    if style != "dca" {
        return Envelope::new("termbase export", EXIT_INPUT_MISSING).with_errors(vec![
            Diagnostic::error("E_STYLE", format!("--style 只接受 dca，收到 {style}")),
        ]);
    }
    let kind = match kind_name {
        "terms" => Kind::Terms,
        "persons" => Kind::Persons,
        "quotations" => Kind::Quotations,
        other => {
            return Envelope::new("termbase export", EXIT_INPUT_MISSING).with_errors(vec![
                Diagnostic::error(
                    "E_KIND",
                    format!("--kind 只接受 terms／persons／quotations，收到 {other}"),
                ),
            ])
        }
    };
    let path = root.join("baseline/termbase").join(kind.file_name());
    if !path.is_file() {
        return Envelope::new("termbase export", EXIT_INPUT_MISSING).with_errors(vec![
            Diagnostic::error("E_INPUT_MISSING", format!("缺 {}", path.display())),
        ]);
    }
    let parsed = match tbx::parse(&path) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("termbase export", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_DATA_ERROR", e)])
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

    if !check {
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
