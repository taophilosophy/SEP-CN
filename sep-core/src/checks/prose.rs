//! 反欧化语言质量预检（064 T090 依赖；`tools/check_prose.py` 移植）。
//! 供 q3 语法审计复用；规则与阈值逐条照搬，只读。

use crate::rule_registry::{REGISTRY_REL, RuleRegistry};
use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const HAN: &str = r"\u4e00-\u9fff\u3400-\u4dbf";

static BIB_HEADING_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^#{1,6}\s*(?:参考文献|Bibliography|References（引用注释）)\s*$").unwrap());
static MATH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\$.+?\$\$|\$[^$]+\$").unwrap());
static CODE_SPAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").unwrap());
static WEAK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?:进行|作出|加以|予以)了?(?:进一步|初步)?[{HAN}]{{2}}")).unwrap());
static MEN_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:作者|科学家|哲学家|读者|批评者|辩护者|支持者|反对者|回应者|论者|逻辑学家|认识论者|参与者|使用者|观察者|行动者)们",
    )
    .unwrap()
});
static AS_ONE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"作为一个").unwrap());
static EXISTS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"存在着").unwrap());
static DANG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"当[^。；！？\n]{1,20}的时候").unwrap());
static DE_CHAIN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"[{HAN}]的[^。；！？\n]{{0,12}}的[^。；！？\n]{{0,12}}的")).unwrap());
static HAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!("[{HAN}]")).unwrap());
static TENSE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"曾于|已于").unwrap());
static CONJ_HE_VERB_RE: LazyLock<Regex> = LazyLock::new(|| {
    let verbs = "帮助|支持|讨论|研究|分析|处理|审查|评估|评价|比较|考察|制定|制订|建立|发展|维护|保护|改进|改善|提高|加强|推广|应用|实施|执行|使用|利用|探索|检验|验证|构造|证明|论证|反驳|批判|批评|阐述|描述|刻画|界定|区分|辨析|推翻|放弃|接受|采纳|拒绝|促成|阻止|避免|消除|解决|通过|批准";
    Regex::new(&format!(r"(?:{verbs})的?(?:和|与|及)(?:{verbs})")).unwrap()
});
static CONJ_HE_CLAUSE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"，和").unwrap());
static CHENGGONG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"成功地").unwrap());
static SENT_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[。；！？]").unwrap());

const DEFAULT_LONG_SENTENCE: usize = 70;
const LONG_SENTENCE_RULE: &str = "lang.sentence-length";

/// 本地 prose 规则名 → 规则登记册 ID 的跨表（v3.4.0 起 11/11 全部映射）；新增本地规则无专条对应时须留空，避免假对应。
pub const REGISTRY_CROSSWALK: [(&str, Option<&str>); 11] = [
    ("long-sentence", Some(LONG_SENTENCE_RULE)),
    ("passive-bei", Some("deeuro.d-2")),
    ("weak-verb", Some("lang.weak-verb")),
    ("de-chain", Some("lang.de-chain")),
    ("plural-men", Some("lang.plural-men")),
    ("as-one", Some("deeuro.d-7")),
    ("exists-there", Some("lang.existential-sentence")),
    ("dang-shihou", Some("deeuro.d-5")),
    ("tense-adverb", Some("deeuro.d-9")),
    ("conj-he-verb", Some("deeuro.d-8")),
    ("chenggong-de", Some("lang.successfully-adverb")),
];

fn registry_rule_for(rule: &str) -> Option<&'static str> {
    REGISTRY_CROSSWALK
        .iter()
        .find(|(name, _)| *name == rule)
        .and_then(|(_, id)| *id)
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Issue {
    pub path: String,
    pub line: usize,
    pub rule: &'static str,
    pub detail: String,
}

fn splitlines(text: &str) -> Vec<&str> {
    text.lines().collect()
}

fn check_line(path: &str, lineno: usize, line: &str, long_sentence_threshold: usize, issues: &mut Vec<Issue>) {
    let text = MATH_RE.replace_all(line, "\x00").to_string();
    let text = CODE_SPAN_RE.replace_all(&text, "\x00").to_string();
    if text.trim_start().starts_with("[^") {
        return;
    }
    if text.matches('|').count() >= 2 {
        return;
    }
    let han = HAN_RE.find_iter(&text).count();
    let body: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if han < 8 || han * 2 < body.chars().count() {
        return;
    }
    for sent in SENT_SPLIT_RE.split(&text) {
        let s_han = HAN_RE.find_iter(sent).count();
        if s_han < 8 {
            continue;
        }
        let excerpt: String = sent.trim().replace('\x00', "").chars().take(40).collect();
        if s_han >= long_sentence_threshold {
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "long-sentence",
                detail: format!("单句 {s_han} 汉字（阈值 {long_sentence_threshold}）：{excerpt}"),
            });
        }
        if sent.matches('被').count() >= 2 {
            let masked = sent.replace("被动", "\x00\x00").replace("被试", "\x00\x00");
            if masked.matches('被').count() >= 2 {
                issues.push(Issue {
                    path: path.to_string(),
                    line: lineno,
                    rule: "passive-bei",
                    detail: format!("单句 {} 个“被”：{excerpt}", sent.matches('被').count()),
                });
            }
        }
        let de_text = sent
            .replace("目的论", "\x00\x00\x00")
            .replace("目的", "\x00\x00")
            .replace("有的", "\x00\x00");
        if DE_CHAIN_RE.is_match(&de_text) || de_text.matches('的').count() >= 6 {
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "de-chain",
                detail: format!("“的”连用或密度过高：{excerpt}"),
            });
        }
        let weak_text = sent
            .replace("进行中", "\x00\x00\x00")
            .replace("进行得", "\x00\x00\x00")
            .replace("创作出", "\x00\x00\x00");
        if WEAK_RE.is_match(&weak_text) {
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "weak-verb",
                detail: format!("弱动词（进行/作出/加以/予以+名词）：{excerpt}"),
            });
        }
        if MEN_RE.is_match(sent) {
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "plural-men",
                detail: format!("类名词+“们”：{excerpt}"),
            });
        }
        if AS_ONE_RE.is_match(sent) {
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "as-one",
                detail: format!("“作为一个”冠词直译：{excerpt}"),
            });
        }
        if EXISTS_RE.is_match(sent) {
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "exists-there",
                detail: format!("“存在着”存在句直译：{excerpt}"),
            });
        }
        if DANG_RE.is_match(sent) {
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "dang-shihou",
                detail: format!("“当……的时候”直译框架：{excerpt}"),
            });
        }
        if TENSE_RE.is_match(sent) {
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "tense-adverb",
                detail: format!("时态词冗余（曾于/已于，时间靠语境）：{excerpt}"),
            });
        }
        let conj_text = sent.replace("和歌", "\x00\x00");
        if CONJ_HE_VERB_RE.is_match(&conj_text) || CONJ_HE_CLAUSE_RE.is_match(&conj_text) {
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "conj-he-verb",
                detail: format!("“和/与”连接动词或分句（改并/且或顿号）：{excerpt}"),
            });
        }
        if CHENGGONG_RE.is_match(sent) {
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "chenggong-de",
                detail: format!("“成功地”既成即冗余：{excerpt}"),
            });
        }
    }
}

/// CLI 入口：逐文件预检，输出 `{files, issues}`；默认退出码 0（告警级），
/// `--strict` 有 issue 时退出 1；路径不可读显式 exit 2（不静默跳过）。
pub fn run(root: &Path, paths: &[String], strict: bool) -> Envelope {
    let (registry_found, long_sentence_threshold) = match RuleRegistry::load(root, None) {
        Ok(registry) => {
            let threshold = registry
                .threshold_default(LONG_SENTENCE_RULE)
                .map_or(DEFAULT_LONG_SENTENCE, |value| {
                    if value.is_finite() && value >= 1.0 {
                        value.round() as usize
                    } else {
                        DEFAULT_LONG_SENTENCE
                    }
                });
            (registry.find(LONG_SENTENCE_RULE).is_some(), threshold)
        }
        Err(_) => (false, DEFAULT_LONG_SENTENCE),
    };
    let mut issues = Vec::new();
    let mut missing = Vec::new();
    let mut read_errors = Vec::new();
    for p in paths {
        let abs = if Path::new(p).is_absolute() {
            PathBuf::from(p)
        } else {
            root.join(p)
        };
        if !abs.is_file() {
            missing.push(p.clone());
            continue;
        }
        let file_issues = check_file_with(&abs, p, long_sentence_threshold);
        if let Some(bad) = file_issues.iter().find(|it| it.rule == "read-error") {
            read_errors.push(bad.detail.clone());
        }
        issues.extend(file_issues);
    }
    let code = if !missing.is_empty() || !read_errors.is_empty() {
        EXIT_INPUT_MISSING
    } else if strict && !issues.is_empty() {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    let mut errors: Vec<Diagnostic> = missing
        .iter()
        .map(|p| Diagnostic::error("E_INPUT_MISSING", format!("找不到文件：{p}")))
        .collect();
    errors.extend(read_errors.into_iter().map(|m| Diagnostic::error("E_INPUT_MISSING", m)));
    let issue_values: Vec<serde_json::Value> = issues
        .iter()
        .map(|it| {
            let mut value = serde_json::to_value(it).unwrap_or_else(|_| json!({}));
            if let Some(id) = registry_rule_for(it.rule) {
                value["registry_rule"] = json!(id);
            }
            value
        })
        .collect();
    Envelope::new("check.prose", code).with_errors(errors).with_data(json!({
        "files": paths.len(),
        "issues": issue_values,
        "registry": {
            "path": REGISTRY_REL,
            "found": registry_found,
            "long_sentence_threshold": long_sentence_threshold,
        },
    }))
}

pub fn check_file(path: &Path, rel: &str) -> Vec<Issue> {
    check_file_with(path, rel, DEFAULT_LONG_SENTENCE)
}

pub fn check_file_with(path: &Path, rel: &str, long_sentence_threshold: usize) -> Vec<Issue> {
    let Some(text) = crate::axis::read_doc(path) else {
        return vec![Issue {
            path: rel.to_string(),
            line: 0,
            rule: "read-error",
            detail: format!("读文件失败：{}", path.display()),
        }];
    };
    let mut issues = Vec::new();
    let mut in_biblio = false;
    let mut in_fence = false;
    for (lineno, line) in splitlines(&text).into_iter().enumerate() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if line.starts_with('#') {
            in_biblio = BIB_HEADING_RE.is_match(line);
            continue;
        }
        if in_biblio {
            continue;
        }
        if line.starts_with('|') {
            if is_table_separator(line) {
                continue;
            }
            for cell in table_cells(line) {
                if !cell.trim().is_empty() {
                    check_line(rel, lineno + 1, cell, long_sentence_threshold, &mut issues);
                }
            }
            continue;
        }
        if let Some(body) = footnote_body(line) {
            if !body.is_empty() {
                check_line(rel, lineno + 1, body, long_sentence_threshold, &mut issues);
            }
            continue;
        }
        check_line(rel, lineno + 1, line, long_sentence_threshold, &mut issues);
    }
    issues
}

fn table_cells(line: &str) -> Vec<&str> {
    line.trim().trim_matches('|').split('|').map(str::trim).collect()
}

fn is_table_separator(line: &str) -> bool {
    let cells = table_cells(line);
    !cells.is_empty()
        && cells
            .iter()
            .all(|c| c.is_empty() || c.chars().all(|ch| ch == '-' || ch == ':' || ch.is_whitespace()))
        && cells.iter().any(|c| c.contains('-'))
}

fn footnote_body(line: &str) -> Option<&str> {
    let t = line.trim_start();
    if !t.starts_with("[^") {
        return None;
    }
    let idx = t.find("]:")?;
    Some(t[idx + 2..].trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(line: &str) -> Vec<&'static str> {
        let mut issues = Vec::new();
        check_line("t.md", 1, line, DEFAULT_LONG_SENTENCE, &mut issues);
        issues.iter().map(|i| i.rule).collect()
    }

    #[test]
    fn detects_weak_verb_and_masking() {
        assert!(rules("他们进行了讨论，这个问题的答案并不简单。").contains(&"weak-verb"));
        assert!(!rules("研究进行中得到足够多的支持，这个句子的意思很清楚。").contains(&"weak-verb"));
    }

    #[test]
    fn detects_as_one_and_exists() {
        assert!(rules("作为一个学者，他读过的书非常多，见识也很广。").contains(&"as-one"));
        assert!(rules("存在着一个长期争论的问题，学界至今没有定论。").contains(&"exists-there"));
    }

    #[test]
    fn passive_masks_terms() {
        assert!(rules("他被批评，又被误解，于是决定离开这个领域。").contains(&"passive-bei"));
        assert!(!rules("被动语态与被试设计在实验中出现，这个句子足够长。").contains(&"passive-bei"));
    }

    #[test]
    fn youde_not_counted_as_de_chain() {
        assert!(!rules("真心之中，有的聪慧，有的愚钝，有的善，有的恶，各自不同。").contains(&"de-chain"));
    }

    #[test]
    fn waka_masked_from_conj_he() {
        assert!(!rules("按传统，和歌被认为是神的发明，因而最终超出人的理解。").contains(&"conj-he-verb"));
    }

    #[test]
    fn missing_path_is_explicit() {
        let env = run(Path::new("."), &["definitely/not/here.md".to_string()], false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        assert!(!env.errors.is_empty());
    }

    fn file_rules(tag: &str, text: &str) -> Vec<&'static str> {
        let root = std::env::temp_dir().join(format!("sep-prose-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let p = root.join("sample.md");
        std::fs::write(&p, text).unwrap();
        let issues = check_file(&p, "sample.md");
        let _ = std::fs::remove_dir_all(&root);
        issues.into_iter().map(|i| i.rule).collect()
    }

    #[test]
    fn table_cell_is_scanned() {
        let mut row = String::from("| ");
        for _ in 0..10 {
            row.push_str("这是用于测试长句阈值的汉语片段");
        }
        row.push_str(" |");
        let found = file_rules("table-cell", &format!("# 样本\n\n{row}\n"));
        assert!(found.contains(&"long-sentence"), "{found:?}");
    }

    #[test]
    fn footnote_definition_is_scanned() {
        let found = file_rules("footnote", "# 样本\n\n[^note-1]: 存在着一个长期争论的问题。\n");
        assert!(found.contains(&"exists-there"), "{found:?}");
    }

    #[test]
    fn table_separator_is_not_scanned() {
        let found = file_rules("table-sep", "# 样本\n\n| 表头 | 表头 |\n| --- | :---: |\n");
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn unreadable_file_is_reported_not_silently_clean() {
        let missing = std::env::temp_dir().join(format!("sep-prose-missing-{}.md", std::process::id()));
        let issues = check_file(&missing, "missing.md");
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert_eq!(issues[0].rule, "read-error");
        assert_eq!(issues[0].path, "missing.md");
        assert!(issues[0].detail.contains("读文件失败"), "{issues:?}");
    }

    #[test]
    fn registry_crosswalk_targets_exist_in_repo_registry() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        let registry = RuleRegistry::load(&root, None).expect("读取仓库规则登记册失败");
        for (local, id) in REGISTRY_CROSSWALK {
            if let Some(id) = id {
                assert!(registry.find(id).is_some(), "跨表目标不在登记册：{local} -> {id}");
            }
        }
        assert_eq!(registry_rule_for("long-sentence"), Some("lang.sentence-length"));
        assert_eq!(registry_rule_for("as-one"), Some("deeuro.d-7"));
        assert_eq!(registry_rule_for("plural-men"), Some("lang.plural-men"));
        assert_eq!(registry_rule_for("exists-there"), Some("lang.existential-sentence"));
        assert_eq!(registry_rule_for("chenggong-de"), Some("lang.successfully-adverb"));
        assert_eq!(registry_rule_for("no-such-local-rule"), None);
        assert!(REGISTRY_CROSSWALK.iter().all(|(_, id)| id.is_some()));
    }

    #[test]
    fn registry_threshold_changes_long_sentence_detection() {
        let root = std::env::temp_dir().join(format!("sep-prose-registry-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("rules/reference/translation-methodology/assets/rules");
        std::fs::create_dir_all(&dir).expect("建登记册目录失败");
        let text = "# 样本\n\n这是用于测试登记册阈值覆盖的长句样本内容。\n";
        std::fs::write(root.join("sample.md"), text).expect("写样本失败");

        // 无登记册：回退 70，20 字句不触发
        let env = run(&root, &["sample.md".to_string()], false);
        assert_eq!(env.data["registry"]["found"], json!(false));
        assert_eq!(env.data["registry"]["long_sentence_threshold"], json!(70));
        assert!(env.data["issues"].as_array().is_some_and(Vec::is_empty));

        // 登记册阈值 10：同一句触发，并带登记册规则 ID
        std::fs::write(
            dir.join("rule-registry.json"),
            r#"{"rules":[{"id":"lang.sentence-length","family":"language","codes":["I_LONG_SENTENCE"],"threshold":{"default":10}}]}"#,
        )
        .expect("写登记册失败");
        let env = run(&root, &["sample.md".to_string()], false);
        assert_eq!(env.data["registry"]["found"], json!(true));
        assert_eq!(env.data["registry"]["long_sentence_threshold"], json!(10));
        let issues = env.data["issues"].as_array().expect("issues 应为数组");
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert_eq!(issues[0]["rule"], json!("long-sentence"));
        assert_eq!(issues[0]["registry_rule"], json!("lang.sentence-length"));
        assert!(issues[0]["detail"].as_str().unwrap_or("").contains("阈值 10"));

        // 批次 1 遗留的三条未映射规则已在 v3.4.0 补全跨表：plural-men 写出新 ID
        std::fs::write(root.join("sample.md"), "# 样本\n\n作者们认为这件事。\n").expect("写样本失败");
        let env = run(&root, &["sample.md".to_string()], false);
        let issues = env.data["issues"].as_array().expect("issues 应为数组");
        assert!(
            issues
                .iter()
                .any(|it| it["rule"] == json!("plural-men") && it["registry_rule"] == json!("lang.plural-men")),
            "{issues:?}"
        );

        let _ = std::fs::remove_dir_all(&root);
    }
}
