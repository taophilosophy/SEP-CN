//! 术语性守卫（自 `tools/term_harvest.py` 的 `termhood_ok` 及其词表迁移，T068／specs/050）。
//!
//! 只拦确定性/高置信非术语（单字泛词、通用搭配、结构标题、书目残片、句子级串、
//! 古汉语虚词），语义待定者一律放行留给人审（机检为筛、人审为判，ADR-0070）。

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use unicode_casefold::UnicodeCaseFold;

pub(crate) static WORD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"[A-Z\u{00c0}-\u{024f}\u{1e00}-\u{1eff}\u{02be}\u{02bf}a-z\u{00df}-\u{024f}\u{1e00}-\u{1eff}\u{02be}\u{02bf}][A-Z\u{00c0}-\u{024f}\u{1e00}-\u{1eff}\u{02be}\u{02bf}a-z\u{00df}-\u{024f}\u{1e00}-\u{1eff}\u{02be}\u{02bf}\u{2018}\u{2019}'\-]+",
    )
    .unwrap()
});
static PHRASE_TAIL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(Instead|Like|Also|Moreover|However|Thus|Therefore|Rather|According)\b").unwrap());
static SUPPLEMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bsupplement\b").unwrap());
static AND_OR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(and|or)\b").unwrap());
pub(crate) static TERM_SUFFIX_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(ism|isms|ology|ologies|tion|sion|ity|ities|ness|ship|hood|ment|ence|ance|graphy|cracy|nomy|metry|geny|morphism|logy|ist)s?$",
    )
    .unwrap()
});
static STRUCT_HEAD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(introduction|chapter|appendix|supplement|notes?|references?|bibliograph|further reading|related entries|academic tools|other internet|acknowledg|summary|conclusion|see also|primary literat|secondary literat|glossary|historical dictionary|figure|table|preface|foreword|afterword)\b",
    )
    .unwrap()
});
static BIB_RE: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r"(?i)(?<![A-Za-z])(b|p|pp|ed|eds|vol|vols|no|nos|trans|n\.d|s\.v|cf|et al|ibid|op\. ?cit|repr)\.")
        .unwrap()
});
pub(crate) static NONASCII_LATIN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\u{00c0}-\u{024f}\u{1e00}-\u{1eff}]").unwrap());
pub(crate) static GERMAN_SUFFIX_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(heit|keit|ung|schaft|tät|isch|lichkeit|smus)$").unwrap());

pub(crate) static FOREIGN_LEXICON: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    "dasein
lebenswelt
weltanschauung
aufhebung
aufheben
bildung
geist
wissenschaft
urteil
erlebnis
einfuhlung
einfühlung
geltung
anschauung
begriff
vorstellung
ding an sich
polis
logos
nous
pathos
ethos
doxa
paideia
phronesis
eudaimonia
aretê
arete
techne
episteme
dharma
karma
nirvana
dao
qi
ren
xiao
tian
wu-wei
atman
ātman
sunyata"
        .lines()
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .collect()
});
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

fn set(words: &'static str) -> HashSet<&'static str> {
    words.split_whitespace().collect()
}

pub(crate) static COMMON_SINGLE: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    set("good true false yes no real natural possible impossible
proof theorem rule definition element system person proposition formal internal
external absolute relative religion god optimism pessimism knowledge belief truth
reality existence world object thing kind sort way case part point fact idea concept
view theory sense reason language meaning value action right law state property
quality relation mind body soul spirit life death experience perception thought
argument conclusion premise statement sentence term word name being entity cause
effect function structure process event phenomenon content form matter substance
essence accident category universal particular individual whole unity plurality
necessity possibility contingency actuality potentiality freedom liberty justice
equality duty obligation virtue vice happiness pleasure pain evil wrong moral
aesthetic logic metaphysics epistemology ontology ethics political social science
philosophy nature artificial normative descriptive analytic synthetic necessary
sufficient contingent actual ideal material abstract concrete general singular
diverse same similar identical distinct one two three first second third
important central crucial basic several various different recent widely generally
usually often sometimes always never already still yet also just even only very
quite rather somewhat particularly especially specifically actually really simply
merely mainly mostly largely partly fully completely entirely almost nearly
approximately roughly today now here there")
});

static PHRASE_BAD: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    set("take takes took taken taking make makes made making give gives
gave given giving get gets got getting go goes went gone going come comes came coming
put puts putting say says said saying see sees saw seen call calls called find finds
found show shows shown happen happens happened occur occurs occurred remain remains
seem seems seemed appear appears become becomes became play plays played want wants
wanted try tries tried look looks looked feel feels felt too much many later earlier
ago already still yet also just even only very quite rather somewhat actually really
simply merely mostly largely partly fully completely entirely almost nearly
approximately roughly")
});

static CJK_FUNC: LazyLock<HashSet<char>> = LazyLock::new(|| {
    "之乎者也矣焉哉而則乃然若如其此彼所以為於于與及皆亦又且夫蓋故可非有能得欲見聞知行成同明利虛則是一二三四五六七八九十"
        .chars()
        .collect()
});

static EN_SENT_STOP: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    set("the for in of and but this that a an to as at by on or
with from is are was were be been being if then than so such not no nor")
});

static PUB_BAD: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    set(
        "press university publishing publisher edition editions volume volumes translated
translation library bombay leiden leipzig dordrecht kluwer springer routledge blackwell
clarendon hackett kegan wiley elsevier brill tuebingen muenchen milano firenze louwain
leuven",
    )
});

static MATH_TOKENS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    set(
        "cdot rightarrow leftarrow uparrow downarrow langle rangle frac sqrt varnothing
mathbb vdash forall exists mapsto subseteq supseteq infty neg land lor leq geq equiv
iff lim sum prod int partial nabla otimes oplus ast circ simeq approx cong neq pm mp
dagger bot top notin subset supset cap cup emptyset mathcal textbf textsf mathrm
texttt emph operatorname mathrel mathbin bigcup bigcap dots quad qquad varepsilon
imath ket bra vec bar amp colon",
    )
});

static CLAUSE_TOKENS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    set(
        "is are am was were be been has have had do does did would can could may might must
shall should said says wrote writes argues argued cannot isn't aren't wasn't weren't
doesn't don't didn't won't shouldn't couldn't wouldn't mightn't mustn't can't",
    )
});

static CLOSING_WORDS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    set(
        "chap chapter vol volume ed edition trans translator pp himself herself itself
themselves works term person care disciple perspective structures section ibid",
    )
});

static TERM_KEEP: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    "natural kind
natural kinds
natural law
natural right
natural rights
natural language
natural selection
natural theology
true belief
good will
common good
common sense
public reason
public interest
public good
civil society
social contract
general will
basic structure
original position
veil of ignorance
moral luck
moral sense
moral law
free will
private property
social justice
distributive justice
corrective justice
common law
good faith
perfect duty
imperfect duty
general term
singular term"
        .lines()
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .collect()
});

/// 术语性守卫：true＝可入池；false＝确定性/高置信非术语。
pub fn termhood_ok(raw: &str, typ: &str) -> bool {
    let toks: Vec<&str> = WORD_RE.find_iter(raw).map(|m| m.as_str()).collect();
    let low: Vec<String> = toks.iter().map(|w| w.case_fold().collect()).collect();
    if raw.contains('\\') || low.iter().any(|w| MATH_TOKENS.contains(w.as_str())) {
        return false;
    }
    for t in &toks {
        let b: String = t.case_fold().collect::<String>().replace(['\u{2019}', '\u{2018}'], "'");
        if CLAUSE_TOKENS.contains(b.as_str()) {
            return false;
        }
    }
    if toks
        .iter()
        .any(|t| t.ends_with('-') && t.trim_matches('-').chars().count() >= 3)
    {
        return false;
    }
    let mut stem: HashMap<String, usize> = HashMap::new();
    for t in &toks {
        let k: String = t.trim_matches('-').case_fold().collect();
        *stem.entry(k).or_insert(0) += 1;
    }
    if stem.iter().any(|(k, v)| *v >= 2 && k.chars().count() >= 3) {
        return false;
    }
    if typ == "phrase" && PHRASE_TAIL_RE.is_match(raw) {
        return false;
    }
    if ["quoted", "italic", "foreign"].contains(&typ) && toks.len() == 1 {
        let w = &low[0];
        if COMMON_SINGLE.contains(w.as_str()) && !TERM_SUFFIX_RE.is_match(w) && !NONASCII_LATIN_RE.is_match(raw) {
            return false;
        }
    }
    if typ == "phrase" {
        if low.iter().any(|w| PHRASE_BAD.contains(w.as_str())) {
            return false;
        }
        let all_common = low.len() >= 2 && low.iter().all(|w| COMMON_SINGLE.contains(w.as_str()));
        if all_common {
            let normalized: String = WS_RE
                .replace_all(&raw.trim().case_fold().collect::<String>(), " ")
                .to_string();
            if !TERM_KEEP.contains(normalized.as_str()) && !low.iter().any(|w| TERM_SUFFIX_RE.is_match(w)) {
                return false;
            }
        }
    }
    if typ == "arabic" && !toks.is_empty() && EN_SENT_STOP.contains(low.last().map(String::as_str).unwrap_or("")) {
        return false;
    }
    if typ == "arabic" && toks.len() >= 2 && low.iter().any(|w| PUB_BAD.contains(w.as_str())) {
        return false;
    }
    if typ == "topic" {
        if STRUCT_HEAD_RE.is_match(raw.trim()) {
            return false;
        }
        if SUPPLEMENT_RE.is_match(raw) {
            return false;
        }
        if toks.len() > 3 {
            return false;
        }
        if AND_OR_RE.is_match(raw) {
            return false;
        }
    }
    if typ == "cjk" {
        let s = raw.trim();
        if s.chars().count() == 1 && s.chars().next().is_some_and(|c| CJK_FUNC.contains(&c)) {
            return false;
        }
        let han: Vec<char> = s
            .chars()
            .filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c) || ('\u{3400}'..='\u{4dbf}').contains(c))
            .collect();
        if han.len() >= 2 && han.iter().all(|c| CJK_FUNC.contains(c)) {
            return false;
        }
        if s.chars().count() > 8 {
            return false;
        }
    }
    if ["foreign", "arabic"].contains(&typ)
        && (BIB_RE.is_match(raw).unwrap_or(false)
            || (toks.len() >= 2 && low.iter().any(|w| PUB_BAD.contains(w.as_str()))))
    {
        return false;
    }
    if typ == "foreign" {
        if low.iter().any(|w| CLOSING_WORDS.contains(w.as_str())) {
            return false;
        }
        let has_nonascii = raw.chars().any(|c| c as u32 > 127);
        let has_ascii_lower = toks.iter().any(|t| {
            let mut chars = t.chars();
            chars.next().is_some_and(|c| c.is_ascii_lowercase())
                && chars.all(|c| c.is_ascii_lowercase() || c == '\'' || c == '-')
        });
        if has_nonascii && has_ascii_lower {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn math_and_clause_fragments() {
        assert!(!termhood_ok(r"\langle x \rangle", "phrase"));
        assert!(!termhood_ok("the argument is valid", "phrase"));
        assert!(!termhood_ok("theory Instead", "phrase"));
    }

    #[test]
    fn single_generic_words() {
        assert!(!termhood_ok("good", "quoted"));
        assert!(termhood_ok("supervenience", "quoted"));
        assert!(termhood_ok("Ṣadrā", "quoted"));
    }

    #[test]
    fn phrase_guard_and_keep() {
        assert!(!termhood_ok("make a difference", "phrase"));
        assert!(!termhood_ok("good true", "phrase"));
        assert!(termhood_ok("natural kind", "phrase"));
        assert!(termhood_ok("veil of ignorance", "phrase"));
    }

    #[test]
    fn cjk_and_topic_rules() {
        assert!(!termhood_ok("之", "cjk"));
        assert!(!termhood_ok("之乎者也", "cjk"));
        assert!(termhood_ok("仁", "cjk"));
        assert!(!termhood_ok("Introduction", "topic"));
        assert!(!termhood_ok("Descartes and Ethics", "topic"));
    }

    #[test]
    fn fixture_matches_python() {
        let raw = include_str!("../tests/fixtures/termhood-cases.json");
        let data: serde_json::Value = serde_json::from_str(raw).expect("fixture json");
        let cases = data["cases"].as_array().expect("cases");
        assert!(cases.len() >= 200, "fixture too small: {}", cases.len());
        let mut bad = Vec::new();
        for c in cases {
            let en = c["en"].as_str().expect("en");
            let typ = c["type"].as_str().expect("type");
            let want = c["ok"].as_bool().expect("ok");
            if termhood_ok(en, typ) != want {
                bad.push(format!("{typ} {en:?}: want {want}"));
            }
        }
        assert!(
            bad.is_empty(),
            "termhood parity failures ({}):\n{}",
            bad.len(),
            bad.join("\n")
        );
    }
}
