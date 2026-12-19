//! en 侧跨页锚点解析（073-A2.3b；ADR-0121／0122）。
//!
//! 上游 SEP 页面的标题锚点有两种写法：新式 `<h3 id="KolmCompRand">`、旧式
//! `<h2><a name="2">`。en 镜像里的跨页链接（`](../c/chance-randomness.md#KolmCompRand)`）
//! 按这些 id 写死，与按标题文字生成的 slug 无一相同；按 slug 判会把活链接全数误报成断锚。
//! 本模块与壳仓 builder（`taophilosophy.github.io/builder/src/main.rs` 的 `anchor_key`、
//! `upstream_anchors`）同口径抽出上游锚点键序列，供 `en_lint` 门解析跨页锚点。
//!
//! `notes.html#note-N` 不是标题锚点（`note-N` 是 `<div id>`）：折叠后目标落在主词条
//! Notes 节的 `[^note-N]:` 定义，走 [`notes_anchor_defined`]。
//!
//! 只读：不写盘。路径段先过字符白名单，拼出的路径必在 `root` 内（无分隔符、无 `..`、
//! 无盘符）；校验不过、上游件缺失或不可读一律 `Unverified`／`false`，不 panic、不猜。
#![allow(dead_code)] // 073-A2.3b：接入 en_lint 之前仅测试使用，接入后删除此行

use std::path::Path;

/// 标题文字键：剥 HTML 标签与实体、只留 ASCII 字母数字、小写。
///
/// 上下游两侧同口径，容忍 en 侧的 `*斜体*`、`[^注]`、`\(x\)` 等 Markdown 标记；
/// 实体整体丢弃（`&rsquo;` 与 md 侧 `'` 都归一为无字符）。与壳仓 builder 的
/// `anchor_key` 逐行等价，改其一须同改其二。
pub fn anchor_key(heading_html: &str) -> String {
    let mut out = String::with_capacity(heading_html.len());
    let chars: Vec<char> = heading_html.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '<' => {
                while i < chars.len() && chars[i] != '>' {
                    i += 1;
                }
                i += 1;
            }
            '&' => {
                // 实体整体丢弃（`&rsquo;` 与 md 侧 `'` 都归一为无字符）；
                // 12 字符内没有分号就只跳过 `&` 本身。
                let mut j = i + 1;
                let mut n = 0;
                while j < chars.len() && chars[j] != ';' && n < 12 {
                    j += 1;
                    n += 1;
                }
                i = if j < chars.len() && chars[j] == ';' {
                    j + 1
                } else {
                    i + 1
                };
            }
            c if c.is_ascii_alphanumeric() => {
                out.push(c.to_ascii_lowercase());
                i += 1;
            }
            _ => i += 1,
        }
    }
    out
}

/// 一页上游 HTML 的标题锚点键序列（按文档顺序，保留重复）。
///
/// 每个标题取一个键：`<hN id="…">` 优先，标题内的 `<a name="…">`／`<a id="…">`／
/// `<span id="…">` 次之，都没有才退回标题文字的 [`anchor_key`]。前两档正是壳仓
/// builder 会继承到 en 侧同名标题上的上游 id。
pub fn upstream_heading_keys(html: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for chunk in html.split("<h").skip(1) {
        // chunk 以 `N…` 开头（N 为 1–6）；`<html>`／`<head>`／`<header>` 在此排除。
        if !matches!(chunk.as_bytes().first(), Some(b'1'..=b'6')) {
            continue;
        }
        let Some(gt) = chunk.find('>') else { continue };
        let (attrs, rest) = (&chunk[..gt], &chunk[gt + 1..]);
        let Some(end) = rest.find("</h") else { continue };
        let inner = &rest[..end];
        let key = attr_value(attrs, "id")
            .or_else(|| inline_anchor_id(inner))
            .unwrap_or_else(|| anchor_key(inner));
        if !key.is_empty() {
            keys.push(key);
        }
    }
    keys
}

/// 跨页锚点解析结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorStatus {
    /// 命中上游锚点键。
    Resolved,
    /// 上游页在而键不在：确为断锚。
    Missing,
    /// 无法判定：上游页缺失或不可读，或者 slug／base 未过白名单。
    Unverified,
}

/// 解析指向另一词条页的标题锚点。
///
/// `base = None` 读 `html/<slug>/index.html`，`Some(b)` 读 `html/<slug>/<b>.html`。
/// `anchor` 与任一 [`upstream_heading_keys`] 键相等即 [`AnchorStatus::Resolved`]（按 id
/// 精确匹配，区分大小写）；上游页缺失或不可读为 [`AnchorStatus::Unverified`]；否则
/// [`AnchorStatus::Missing`]。空片段指向文档顶端，不会断锚，按 `Resolved` 计。
/// slug／base 含白名单以外的字符时不读盘，直接 `Unverified`。
///
/// 不处理 `notes.html#note-N`（那不是标题锚点），此类链接走 [`notes_anchor_defined`]。
pub fn resolve_cross_page(root: &Path, slug: &str, base: Option<&str>, anchor: &str) -> AnchorStatus {
    let base = base.unwrap_or("index");
    if !safe_component(slug) || !safe_component(base) {
        return AnchorStatus::Unverified;
    }
    let path = root.join("html").join(slug).join(format!("{base}.html"));
    let Ok(text) = std::fs::read_to_string(&path) else {
        return AnchorStatus::Unverified;
    };
    if anchor.is_empty() {
        return AnchorStatus::Resolved;
    }
    let heading_hit = upstream_heading_keys(&text).iter().any(|key| key == anchor);
    let block_hit = upstream_block_ids(&text).iter().any(|id| id == anchor);
    if heading_hit || block_hit {
        AnchorStatus::Resolved
    } else {
        AnchorStatus::Missing
    }
}

/// 正文块级锚点 id（与壳仓 builder 的 `extract_block_anchors` 同口径）：
/// `<p id="…">` 以及 `class` 含 `indent`／`figures` 的 `<div id="…">`。
/// 这些 id 在站点构建时由 builder 注入为 `<a id="…"></a>`，故跨页引用应判已解析。
pub fn upstream_block_ids(html: &str) -> Vec<String> {
    let mut out = Vec::new();
    for open in ["<p", "<div"] {
        let mut pos = 0;
        while let Some(rel) = html[pos..].find(open) {
            let start = pos + rel;
            let after = start + open.len();
            let Some(next) = html.as_bytes().get(after).copied() else {
                break;
            };
            if !(next.is_ascii_whitespace() || next == b'>') {
                pos = after;
                continue;
            }
            let Some(close_rel) = html[after..].find('>') else {
                break;
            };
            let tag_end = after + close_rel;
            let attrs = &html[after..tag_end];
            let eligible = match open {
                "<p" => true,
                _ => attr_value(attrs, "class")
                    .is_some_and(|c| c.split_whitespace().any(|x| x == "indent" || x == "figures")),
            };
            if eligible && let Some(id) = attr_value(attrs, "id") {
                out.push(id);
            }
            pos = tag_end + 1;
        }
    }
    out
}

/// `notes.html#<note_ref>` 折叠后的目标是否落在主词条的 Notes 节里。
///
/// `note_ref` 形如 `note-12`；具名注释 `note-<名字>` 与旧式页面的纯数字 `12`（即
/// `note-12`）同样接受。主词条 `en/<letter>/<slug>.md` 的 Notes 节内须有对应的
/// `[^note-12]:` 定义行才算已定义；Notes 节从 `Notes`／`Notes（原文脚注…）` 标题起，
/// 到下一个同级或更高级的非 Notes 标题止（`Notes to …` 小节含在内）。
/// 主词条缺失、`slug`／`note_ref` 形状不对都返回 `false`。
pub fn notes_anchor_defined(root: &Path, slug: &str, note_ref: &str) -> bool {
    if !safe_component(slug) {
        return false;
    }
    let Some(note) = note_label(note_ref) else {
        return false;
    };
    // 字母目录以实际落盘为准，不按 slug 首字符猜（`18thGerman-preKant` 落在 `en/1/`）。
    let Ok(entries) = std::fs::read_dir(root.join("en")) else {
        return false;
    };
    let label = format!("[^{note}]:");
    entries.flatten().filter(|entry| entry.path().is_dir()).any(|entry| {
        let path = entry.path().join(format!("{slug}.md"));
        std::fs::read_to_string(path).is_ok_and(|text| notes_section_defines(&text, &label))
    })
}

/// 从属性串取 `name="value"`（空值视为无）。
fn attr_value(attrs: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let start = attrs.find(&needle)? + needle.len();
    let end = attrs[start..].find('"')?;
    let v = &attrs[start..start + end];
    (!v.is_empty()).then(|| v.to_string())
}

/// 标题内包裹的 `<a name="X">`／`<a id="X">`／`<span id="X">`。
fn inline_anchor_id(inner: &str) -> Option<String> {
    let open = inner.find("<a ").or_else(|| inner.find("<span "))?;
    let close = inner[open..].find('>')?;
    let attrs = &inner[open..open + close];
    attr_value(attrs, "id").or_else(|| attr_value(attrs, "name"))
}

/// ATX 标题行：至多 3 空格缩进、1–6 个 `#` 后接空白（或行尾）。返回 (级别, 标题文字)。
fn atx_heading(line: &str) -> Option<(usize, &str)> {
    let body = line.trim_start_matches(' ');
    let hashes = body.bytes().take_while(|b| *b == b'#').count();
    let rest = &body[hashes..];
    let text = if rest.is_empty() {
        rest
    } else {
        rest.strip_prefix([' ', '\t'])?
    };
    let ok = line.len() - body.len() <= 3 && (1..=6).contains(&hashes);
    ok.then_some((hashes, text.trim_matches([' ', '\t'])))
}

/// Notes 节标题：`Notes`、带转换器注记的 `Notes（原文脚注…）`，或其下的 `Notes to …`。
/// `Notes on …` 是正文小节，不算。
fn is_notes_heading(text: &str) -> bool {
    text == "Notes" || text.starts_with("Notes（") || text.starts_with("Notes to ")
}

/// 围栏行（CommonMark）：至多 3 空格缩进后接 3 个以上同种围栏字符。返回 (围栏字符, 个数)。
fn fence_mark(line: &str) -> Option<(char, usize)> {
    let body = line.trim_start_matches(' ');
    let ch = body.chars().next()?;
    let n = body.chars().take_while(|c| *c == ch).count();
    ((ch == '`' || ch == '~') && n >= 3 && line.len() - body.len() <= 3).then_some((ch, n))
}

fn closes_fence(line: &str, open: (char, usize)) -> bool {
    fence_mark(line).is_some_and(|(ch, n)| ch == open.0 && n >= open.1 && line.trim_matches([' ', '\t', ch]).is_empty())
}

/// 脚注定义行：至多 3 空格缩进的 `label`（形如 `[^note-12]:`），冒号后为行尾或空白。
fn is_footnote_definition(line: &str, label: &str) -> bool {
    let body = line.trim_start_matches(' ');
    line.len() - body.len() <= 3
        && body
            .strip_prefix(label)
            .is_some_and(|tail| tail.is_empty() || tail.starts_with([' ', '\t']))
}

/// 主词条 Markdown 的 Notes 节内（围栏代码块外）是否有 `label` 定义行。
fn notes_section_defines(md: &str, label: &str) -> bool {
    let mut level = 0usize; // 0＝不在 Notes 节内
    let mut fence: Option<(char, usize)> = None;
    for line in md.lines() {
        if let Some(open) = fence {
            if closes_fence(line, open) {
                fence = None;
            }
            continue;
        }
        if let Some(mark) = fence_mark(line) {
            fence = Some(mark);
            continue;
        }
        if let Some((h, text)) = atx_heading(line) {
            if level == 0 {
                if is_notes_heading(text) {
                    level = h;
                }
            } else if h <= level && !is_notes_heading(text) {
                level = 0;
            }
        } else if level != 0 && is_footnote_definition(line, label) {
            return true;
        }
    }
    false
}

/// 把 `notes.html#` 后的片段规范成 en 侧脚注标签：`note-12` 与具名注释 `note-<名字>`
/// 原样，旧式页面的纯数字 `12` 即 `note-12`。名字只许 ASCII 字母数字与 `-`／`_`，
/// 免得拼出带 `]` 或空白的伪标签。
fn note_label(note_ref: &str) -> Option<String> {
    if !note_ref.is_empty() && note_ref.bytes().all(|b| b.is_ascii_digit()) {
        return Some(format!("note-{note_ref}"));
    }
    let name = note_ref.strip_prefix("note-")?;
    (!name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')))
    .then(|| note_ref.to_string())
}

/// 路径段白名单：非空，仅 ASCII 字母数字与 `-`／`_`，且不是 Windows 保留设备名。
/// 不含分隔符与 `.`，拼出的路径因此离不开 `root`。
fn safe_component(s: &str) -> bool {
    !s.is_empty()
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        && !is_windows_device_name(s)
}

/// Windows 保留设备名：`CON`／`PRN`／`AUX`／`NUL`／`COM1`–`COM9`／`LPT1`–`LPT9`，不分大小写；
/// 后接扩展名仍等价于设备（`NUL.txt` 即 `NUL`），读它读到的不是文件。
/// 依据 Microsoft “Naming Files, Paths, and Namespaces”。
fn is_windows_device_name(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    match lower.as_str() {
        "con" | "prn" | "aux" | "nul" => true,
        other => ["com", "lpt"].iter().any(|prefix| {
            other
                .strip_prefix(prefix)
                .is_some_and(|tail| tail.len() == 1 && matches!(tail.as_bytes()[0], b'1'..=b'9'))
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 本测试独占的临时目录（同进程并行测试以 tag 区分；先清掉上次残留）。
    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("sep-en-lint-anchor-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    // 壳仓 `upstream_anchor_tests` 用的那页上游 HTML，另加无 id 标题、`<span id>` 与非标题的 `<h…`。
    const PAGE: &str = r#"<html><head><title>t</title></head><body>
<h1>Chance versus Randomness</h1>
<h2 id="Rand">2. Randomness</h2>
<h3 id="ProdRand">2.2. Products of Random Sequences</h3>
<h4 id="KolmCompRand">2.2.1 Kolmogorov Complexity &amp; Randomness</h4>
<h2><a name="2">2. The Finitary Point of View</a></h2>
<h3><span id="SpanId">Products of Random Sequences</span></h3>
<h3>Acknowledgments</h3>
<h7>not a heading</h7>
<header>not a heading either</header>
</body></html>"#;

    // en 主词条：正文里有一个定义，Notes 节内有数字与具名注释的定义、空定义、小节与围栏代码块。
    const ENTRY: &str = "# Chance versus Randomness\n\
\n\
Text with a note.[^note-12]\n\
\n\
[^note-99]: defined in the body, before the Notes section\n\
\n\
## Notes（原文脚注）\n\
\n\
[^note-12]: By the theorem of total probability.\n\
[^note-14]:\n\
\n\
### Notes to Supplement A. Basic Principles About Chance\n\
\n\
[^note-13]: A supplement note.\n\
[^note-rs-2]: A note to the supplementary document.\n\
\n\
```\n\
[^note-15]: fenced, not a definition\n\
## Academic Tools\n\
```\n\
\n\
[^note-17]:text without a space after the colon\n";

    #[test]
    fn anchor_key_strips_markup_and_entities() {
        // 壳仓向量：en 侧的 Markdown 标记与上游 HTML 实体落到同一个键。
        assert_eq!(
            anchor_key("2.2.1 Kolmogorov Complexity &amp; Randomness"),
            anchor_key("2.2.1 *Kolmogorov Complexity* &amp; Randomness")
        );
        assert_eq!(
            anchor_key("2.2.1 Kolmogorov Complexity &amp; Randomness"),
            "221kolmogorovcomplexityrandomness"
        );
        assert_eq!(anchor_key(r"\(x\) Theory"), "xtheory");
        assert_eq!(anchor_key("<i>Foo</i> &amp; <b>Bar</b>"), "foobar");
        // 实体整体丢弃；12 字符内没有分号时只跳过 `&` 本身。
        assert_eq!(anchor_key("Martin-L&ouml;f-Randomness"), "martinlfrandomness");
        assert_eq!(anchor_key("&abcdefghijkl;"), "");
        assert_eq!(anchor_key("&abcdefghijklm;"), "abcdefghijklm");
        assert_eq!(anchor_key("a & b"), "ab");
        // 标签吞到 `>`；没有 `>` 就吞到结尾。
        assert_eq!(anchor_key("Foo <i>bar"), "foobar");
        assert_eq!(anchor_key("Foo <i bar"), "foo");
        // 只留 ASCII 字母数字：连字符、标点、非 ASCII 一律丢弃；大写转小写；跨行不影响。
        assert_eq!(anchor_key("Martin-Löf–Randomness"), "martinlfrandomness");
        assert_eq!(anchor_key("ABC"), "abc");
        assert_eq!(
            anchor_key("Collections of essays and journals\nreferred to below"),
            "collectionsofessaysandjournalsreferredtobelow"
        );
        assert_eq!(anchor_key(""), "");
    }

    #[test]
    fn upstream_heading_keys_follow_builder_precedence() {
        // 顺序＝文档顺序；`id=` 优先，标题内 `<a name>`／`<span id>` 次之，否则文字键。
        assert_eq!(
            upstream_heading_keys(PAGE),
            [
                "chanceversusrandomness",
                "Rand",
                "ProdRand",
                "KolmCompRand",
                "2",
                "SpanId",
                "acknowledgments",
            ]
        );
        // 属性顺序不限；`<h7>` 与 `<head>`／`<html>`／`<header>` 不是标题。
        assert_eq!(
            upstream_heading_keys(r#"<h5 class="p" id="binary-machines">Binary machines</h5>"#),
            ["binary-machines"]
        );
        assert!(upstream_heading_keys("<html><body><p>no headings</p></body></html>").is_empty());
        assert!(upstream_heading_keys("").is_empty());
    }

    #[test]
    fn resolve_cross_page_uses_upstream_ids_not_heading_slugs() {
        let root = scratch("resolve");
        write(&root.join("html/chance-randomness/index.html"), PAGE);
        write(
            &root.join("html/chance-randomness/proofs.html"),
            r#"<h2 id="ProoRand">Proofs</h2>"#,
        );
        let resolve = |base: Option<&str>, anchor: &str| resolve_cross_page(&root, "chance-randomness", base, anchor);
        // 新式 `id="KolmCompRand"` 与旧式 `<a name="2">` 都按上游 id 解析。
        assert_eq!(resolve(None, "KolmCompRand"), AnchorStatus::Resolved);
        assert_eq!(resolve(None, "2"), AnchorStatus::Resolved);
        // 无 id 的标题退回文字键。
        assert_eq!(resolve(None, "acknowledgments"), AnchorStatus::Resolved);
        // 按 id 精确匹配：标题文字 slug、大小写不同、不存在的键都是 Missing。
        assert_eq!(
            resolve(None, "22-kolmogorov-complexity-and-randomness"),
            AnchorStatus::Missing
        );
        assert_eq!(resolve(None, "kolmcompRAND"), AnchorStatus::Missing);
        assert_eq!(resolve(None, "Nope"), AnchorStatus::Missing);
        // 空片段指向文档顶端，不会断锚。
        assert_eq!(resolve(None, ""), AnchorStatus::Resolved);
        // Some(b) 读该补充页，各页各算。
        assert_eq!(resolve(Some("proofs"), "ProoRand"), AnchorStatus::Resolved);
        assert_eq!(resolve(Some("proofs"), "Rand"), AnchorStatus::Missing);
        assert_eq!(resolve(None, "ProoRand"), AnchorStatus::Missing);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_upstream_file_is_unverified() {
        let root = scratch("unverified");
        write(&root.join("html/chance-randomness/index.html"), PAGE);
        // 词条目录在而该页不在。
        assert_eq!(
            resolve_cross_page(&root, "chance-randomness", Some("supplement"), "X"),
            AnchorStatus::Unverified
        );
        // 词条目录不在。
        assert_eq!(
            resolve_cross_page(&root, "no-such-entry", None, "X"),
            AnchorStatus::Unverified
        );
        // 仓库根自身不在（quality 工作流不检出内容仓）：降级，不 panic。
        let nowhere = root.join("definitely-not-here");
        assert_eq!(
            resolve_cross_page(&nowhere, "chance-randomness", None, "X"),
            AnchorStatus::Unverified
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_unsafe_slug_or_base_without_reading() {
        let top = scratch("traversal");
        let root = top.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        // 仓库外放一个带锚点的页：越界时读到的会是它。
        write(&top.join("decoy/index.html"), r#"<h2 id="Decoy">Decoy</h2>"#);
        assert_eq!(
            resolve_cross_page(&root, "../decoy", None, "Decoy"),
            AnchorStatus::Unverified
        );
        // 仓库内放一个带锚点的页：借它拼出的任何越界或怪异路径都不得读成 Resolved。
        write(&root.join("html/real/index.html"), r#"<h2 id="Real">Real</h2>"#);
        for slug in [
            "..",
            "../real",
            "real/../real",
            "html\\real",
            "/real",
            "C:",
            "",
            ".",
            "con",
            "r eal",
        ] {
            assert_eq!(
                resolve_cross_page(&root, slug, None, "Real"),
                AnchorStatus::Unverified,
                "slug {slug:?}"
            );
        }
        for base in ["../real/index", "real\\index", "", ".", "..", "nul", "index.html"] {
            assert_eq!(
                resolve_cross_page(&root, "real", Some(base), "Real"),
                AnchorStatus::Unverified,
                "base {base:?}"
            );
        }
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn notes_anchor_needs_definition_in_main_entry_notes_section() {
        let root = scratch("notes");
        write(&root.join("en/c/chance-randomness.md"), ENTRY);
        let defined = |note_ref: &str| notes_anchor_defined(&root, "chance-randomness", note_ref);
        assert!(defined("note-12"));
        // `### Notes to …` 小节仍在 Notes 节内；正文另起一行的空定义也算定义。
        assert!(defined("note-13"));
        assert!(defined("note-14"));
        // 围栏代码块里的不算；Notes 节之外（正文里）的定义不算；没有定义自然 false。
        assert!(!defined("note-15"));
        assert!(!defined("note-99"));
        assert!(!defined("note-18"));
        // 旧式页面按纯数字寻址（`notes.html#12`）：即 `note-12`。
        assert!(defined("12"));
        assert!(defined("13"));
        assert!(!defined("18"));
        // 具名注释（附录、补充材料的注释）按名字找定义；注释内部的子锚点没有定义行，false。
        assert!(defined("note-rs-2"));
        assert!(!defined("note-note24figa"));
        // 换行是 CRLF 时结论不变。
        write(&root.join("en/c/crlf.md"), &ENTRY.replace('\n', "\r\n"));
        assert!(notes_anchor_defined(&root, "crlf", "note-12"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn note_definition_line_shape() {
        let root = scratch("notes-shape");
        write(
            &root.join("en/c/x.md"),
            "## Notes（原文脚注）\n\
\n\
   [^note-1]: 3 空格缩进仍是定义\n\
[^note-2]:text 冒号后没有空白\n\
[^note-3]x\n\
ref[^note-4]\n\
[^note-5]:x\n",
        );
        let defined = |note_ref: &str| notes_anchor_defined(&root, "x", note_ref);
        assert!(defined("note-1"));
        assert!(!defined("note-2"));
        assert!(!defined("note-3"));
        assert!(!defined("note-4"));
        assert!(!defined("note-5"));
        // note_ref 是脚注标签（`note-<名字>` 或纯数字）：带括号、分隔符、空白的形状一律 false。
        for bad in [
            "",
            "note-",
            "note-12]",
            "[^note-12]",
            "../note-12",
            "note-12 ",
            "note-a.b",
            "12a",
            "rs-2",
        ] {
            assert!(!defined(bad), "{bad:?}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn notes_section_ends_at_next_same_level_heading() {
        let root = scratch("notes-end");
        write(
            &root.join("en/c/x.md"),
            "# X\n\
\n\
## Notes（原文脚注）\n\
\n\
[^note-1]: a\n\
\n\
## Academic Tools\n\
\n\
[^note-2]: b\n\
\n\
## Notes to [Supplement](x.supplement.md)\n\
\n\
[^note-3]: c\n",
        );
        let defined = |note_ref: &str| notes_anchor_defined(&root, "x", note_ref);
        assert!(defined("note-1"));
        // 下一个同级或更高级的非 Notes 标题结束本节，其后的定义不算。
        assert!(!defined("note-2"));
        // 同级的 `Notes to …` 接续 Notes 节。
        assert!(defined("note-3"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn fenced_code_does_not_open_or_close_the_notes_section() {
        let root = scratch("notes-fence");
        write(
            &root.join("en/c/x.md"),
            "# X\n\
\n\
```md\n\
## Notes（原文脚注）\n\
```\n\
\n\
[^note-1]: a\n\
\n\
## Notes（原文脚注）\n\
\n\
~~~sh\n\
## not a heading\n\
~~~~\n\
\n\
[^note-2]: b\n",
        );
        let defined = |note_ref: &str| notes_anchor_defined(&root, "x", note_ref);
        // 围栏里的 Notes 标题不开节：其后的定义不算。
        assert!(!defined("note-1"));
        // 围栏里的同级标题不关节（结束围栏可以更长）：其后的定义算。
        assert!(defined("note-2"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn notes_anchor_only_consults_the_main_entry() {
        let root = scratch("notes-main");
        // 补充页自己的 Notes 节里有定义，主词条没有：不算。
        write(
            &root.join("en/c/chance-randomness.proofs.md"),
            "## Notes（原文脚注，引自主文）\n\n[^note-7]: x\n",
        );
        assert!(!notes_anchor_defined(&root, "chance-randomness", "note-7"));
        // 字母目录以实际落盘为准，不按 slug 首字符猜。
        write(
            &root.join("en/1/18thGerman-preKant.md"),
            "## Notes（原文脚注）\n\n[^note-3]: x\n",
        );
        assert!(notes_anchor_defined(&root, "18thGerman-preKant", "note-3"));
        write(&root.join("en/c/y.md"), "## Notes（原文脚注）\n\n[^note-3]: x\n");
        // 主词条缺失、slug 越界或形状不对：false，且不借 `..` 读到别的词条。
        assert!(!notes_anchor_defined(&root, "no-such-entry", "note-3"));
        assert!(!notes_anchor_defined(&root, "../c/y", "note-3"));
        assert!(!notes_anchor_defined(&root, "c\\y", "note-3"));
        assert!(!notes_anchor_defined(&root, "", "note-3"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
