//! 069 T090：折叠、序列化、往返三类性质测试（NFR-17）。
//! 输入生成排除控制字符（换行/制表）与 XML 1.0 禁用的非字符（U+FFFE／U+FFFF），
//! 避免把不现实的输入当作往返缺陷。
#![forbid(unsafe_code)]

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use proptest::prelude::*;

use sep_core::termbase::fold::{fold_nfd, norm_key, norm_key_quote};
use sep_core::termbase::tbx::{self, Kind, Record, counts};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 10_000,
        ..ProptestConfig::default()
    }
}

fn arb_text() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        any::<char>().prop_map(|c| {
            // XML 1.0 Char 产生式不含控制字符与 U+FFFE／U+FFFF；roxmltree 按规范拒绝它们。
            if c.is_control() || c == '\u{fffe}' || c == '\u{ffff}' {
                ' '
            } else {
                c
            }
        }),
        0..32,
    )
    .prop_map(|v| v.into_iter().collect())
}

fn arb_record() -> impl Strategy<Value = Record> {
    (arb_text(), arb_text(), arb_text(), arb_text(), any::<u16>()).prop_map(|(key, source, target, basis, order)| {
        let mut r = Record::base(Kind::Terms, &key, &source, &target);
        r.source_ref = basis;
        r.status = "current".into();
        r.date = "2026-12-05".into();
        r.owner = "术语员".into();
        r.view = "shu-yu".into();
        r.section = "A".into();
        r.order = order as usize;
        r
    })
}

fn digest(text: &str) -> u64 {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

/// 口径边界回归（与 Python `tools/register_lib.py::norm_key_quote` 一致）：
/// `ẚ`（U+1E9A）NFD 分解为 `a`＋U+02BE，首轮不折叠（组合类 0 的修饰符保留），
/// 次轮引号折叠把 U+02BE 归为 `'`。故折叠不是一步幂等，而是两轮收敛。
#[test]
fn known_non_idempotent_quote_case_converges() {
    assert_eq!(norm_key_quote("ẚ"), "aʾ");
    assert_eq!(norm_key_quote("aʾ"), "a'");
    assert_eq!(norm_key_quote("a'"), "a'");
    assert_eq!(norm_key("ẚ"), "aʾ");
    assert_eq!(norm_key("aʾ"), "aʾ");
}

proptest! {
    #![proptest_config(config())]

    /// 折叠两轮收敛：第三轮等于第二轮（已知 U+02BE 类边界见上）。
    #[test]
    fn fold_converges(s in arb_text()) {
        for f in [norm_key_quote as fn(&str) -> String, norm_key, fold_nfd] {
            let y = f(&s);
            let z = f(&y);
            prop_assert_eq!(f(&z), z, "折叠两轮后仍不稳定：{:?}", s);
        }
    }

    /// 同输入两次序列化字节一致。
    #[test]
    fn serialization_deterministic(recs in proptest::collection::vec(arb_record(), 1..6)) {
        let c = counts(&recs);
        let a = tbx::serialize(Kind::Terms, &recs, &c);
        let b = tbx::serialize(Kind::Terms, &recs, &c);
        prop_assert_eq!(a, b);
    }

    /// 序列化→解析→再序列化，字节一致（XML 转义与排序往返）。
    #[test]
    fn serialize_parse_roundtrip(fields in proptest::collection::vec(arb_text(), 3)) {
        let mut recs = Vec::new();
        for (i, f) in fields.iter().enumerate() {
            let mut r = Record::base(Kind::Terms, &format!("key-{i}"), f, f);
            r.source_ref = f.clone();
            r.status = "current".into();
            r.date = "2026-12-05".into();
            r.owner = "术语员".into();
            r.view = "shu-yu".into();
            r.section = "A".into();
            r.order = i;
            recs.push(r);
        }
        let text = tbx::serialize(Kind::Terms, &recs, &counts(&recs));
        let path = std::env::temp_dir().join(format!(
            "sep-proptest-{}-{:x}.tbx",
            std::process::id(),
            digest(&text)
        ));
        std::fs::write(&path, &text).unwrap();
        let parsed = match tbx::parse(&path) {
            Ok(v) => v,
            Err(e) => {
                let _ = std::fs::remove_file(&path);
                prop_assert!(false, "解析失败：{}", e);
                unreachable!()
            }
        };
        let _ = std::fs::remove_file(&path);
        let text2 = tbx::serialize(Kind::Terms, &parsed.records, &counts(&parsed.records));
        prop_assert_eq!(text, text2);
    }
}
