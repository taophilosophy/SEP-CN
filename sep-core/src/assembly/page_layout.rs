//! B3.2 页面版式账运行时（`specs/053-en-template-audit/bin/page_layout.py` 移植）。
//!
//! 只迁装配所需的可逆面：split／slotify／版权块／meta 块；版式账的**生产**
//! （extract）留在 Python 侧人工复核，待 T056 收口时另行裁定。

use crate::assembly::strutil::{clen, cslice};
use regex::Regex;
use sha1::{Digest, Sha1};
use std::sync::LazyLock;

pub const B1: &str = "<!-- BEGIN ARTICLE HTML -->";
pub const E1: &str = "<!-- END ARTICLE HTML -->";
pub const OBFUSC_PREFIX: &str = "m&#97;ilto:";

static META_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<meta name="([^"]*)" content="([^"]*)""#).unwrap());
static TITLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<title>\n(.*?)\n</title>\n").unwrap());
static COPYRIGHT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?s)<div id="article-copyright">\n    <p>\n <a href="\.\./\.\./info\.html#c">Copyright &copy; (\d{4})</a> by\n\n<br />\n(.*?)\n    </p>\n  </div>\n"#,
    )
    .unwrap()
});
static EMAIL_LINK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"&lt;<a href="m&#97;ilto:([^"]*)"><em>(.*?)</em></a>&gt;"#).unwrap());
static AUTHOR_URL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^<a href="([^"]*)" target="other">([^<]*)</a>$"#).unwrap());

#[derive(Debug, Clone)]
pub struct SplitPage {
    pub head_a: String,
    pub title: String,
    pub title_text: String,
    pub headmid: String,
    pub meta_block: String,
    pub metas: Vec<(String, String)>,
    pub headrest: String,
    pub pre: String,
    pub article: String,
    pub post: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CopyrightAuthor {
    pub display: String,
    pub url: Option<String>,
    pub email: Option<String>,
}

pub fn read(path: &std::path::Path) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}

pub fn slotify(text: &str, slug: &str) -> String {
    if slug.is_empty() {
        return text.to_string();
    }
    let mut out = text.replace(&format!("friends/preview/{slug}/"), "friends/preview/@S@/");
    out = out.replace(&format!("archinfo.cgi?entry={slug}"), "archinfo.cgi?entry=@S@");
    if out.contains(slug) {
        out.replace(slug, "@S@")
    } else {
        out
    }
}

pub fn deslotify(text: &str, slug: &str) -> String {
    text.replace("@S@", slug)
}

pub fn split_page(t: &str) -> Result<SplitPage, String> {
    let i1 = t.find(B1).ok_or("缺 BEGIN ARTICLE 标记")?;
    let i2 = t.find(E1).ok_or("缺 END ARTICLE 标记")?;
    if i2 < i1 {
        return Err("END ARTICLE 标记位于 BEGIN ARTICLE 之前".into());
    }
    let pre_all = &t[..i1];
    let h = pre_all.find("</head>").ok_or("缺 </head>")? + "</head>".len();
    let head = &pre_all[..h];
    let bodypre = &pre_all[h..];

    let tm = TITLE_RE.find(head).ok_or("缺 <title> 块")?;
    let title_text = TITLE_RE
        .captures(head)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();
    let metas: Vec<(String, String)> = META_RE
        .captures_iter(head)
        .map(|c| {
            (
                c.get(1).map(|m| m.as_str().to_string()).unwrap_or_default(),
                c.get(2).map(|m| m.as_str().to_string()).unwrap_or_default(),
            )
        })
        .collect();
    let first = META_RE
        .captures_iter(head)
        .filter(|c| {
            let name = c.get(1).map(|m| m.as_str()).unwrap_or("");
            matches!(name, "citation_title" | "citation_author" | "DC.title")
        })
        .map(|c| c.get(0).unwrap().start())
        .min()
        .ok_or("缺 citation_title／citation_author／DC.title")?;
    let last = META_RE
        .captures_iter(head)
        .filter(|c| c.get(1).map(|m| m.as_str().starts_with("DCTERMS")).unwrap_or(false))
        .map(|c| c.get(0).unwrap().end())
        .max()
        .ok_or("缺 DCTERMS meta")?;
    let line_end = head[last..].find('\n').ok_or("meta 块无行尾")? + last;
    if first < tm.end() {
        return Err("citation meta 位于 <title> 之前".into());
    }
    if last < first {
        return Err("DCTERMS meta 位于 citation meta 之前".into());
    }
    if line_end < first {
        return Err("meta 块行尾位于 citation meta 之前".into());
    }
    Ok(SplitPage {
        head_a: head[..tm.start()].to_string(),
        title: head[tm.start()..tm.end()].to_string(),
        title_text,
        headmid: head[tm.end()..first].to_string(),
        meta_block: head[first..line_end + 1].to_string(),
        metas,
        headrest: head[line_end + 1..].to_string(),
        pre: bodypre.to_string(),
        article: t[i1..i2 + E1.len()].to_string(),
        post: t[i2 + E1.len()..].to_string(),
    })
}

pub fn era_id(text: &str) -> String {
    let mut h = Sha1::new();
    h.update(text.as_bytes());
    crate::hex_lower(h.finalize())[..8].to_string()
}

pub fn render_email(addr: &str) -> String {
    let href = format!(
        "{}{}",
        OBFUSC_PREFIX,
        addr.replace('@', "&#37;40").replace('.', "&#37;2e")
    );
    let vis = format!(
        "<em>{}</em>",
        addr.replace('@', "<abbr title=\" at \">&#64;</abbr>")
            .replace('.', "<abbr title=\" dot \">&#46;</abbr>")
    );
    format!("&lt;<a href=\"{href}\">{vis}</a>&gt;")
}

pub fn parse_copyright(block: &str) -> Option<(String, Vec<CopyrightAuthor>)> {
    let cap = COPYRIGHT_RE.captures(block)?;
    let year = cap.get(1)?.as_str().to_string();
    let body = cap.get(2)?.as_str();
    let mut authors = Vec::new();
    for raw in body.split("<br />") {
        let ch = raw.trim_matches('\n');
        if ch.is_empty() {
            return None;
        }
        let mut ch = ch.to_string();
        let mut email = None;
        if let Some(om) = EMAIL_LINK_RE.find(&ch) {
            let text = om.as_str().to_string();
            let encoded = EMAIL_LINK_RE
                .captures(&ch)
                .and_then(|c| c.get(1))
                .map(|m| m.as_str().to_string())
                .unwrap_or_default();
            ch = format!("{}{}", &ch[..om.start()], &ch[om.end()..]);
            let decoded = encoded.replace("&#37;40", "@").replace("&#37;2e", ".");
            if render_email(&decoded) != text {
                return None;
            }
            email = Some(decoded);
        }
        let ch = ch.trim().to_string();
        let (display, url) = if let Some(um) = AUTHOR_URL_RE.captures(&ch) {
            (
                um.get(2).map(|m| m.as_str().to_string()).unwrap_or_default(),
                Some(um.get(1).map(|m| m.as_str().to_string()).unwrap_or_default()),
            )
        } else {
            if ch.contains('<') || ch.contains('>') {
                return None;
            }
            (ch.clone(), None)
        };
        authors.push(CopyrightAuthor { display, url, email });
    }
    Some((year, authors))
}

pub fn render_copyright(year: &str, authors: &[CopyrightAuthor]) -> String {
    let mut chunks: Vec<String> = Vec::new();
    for a in authors {
        let disp = match &a.url {
            Some(url) => format!("<a href=\"{url}\" target=\"other\">{}</a>", a.display),
            None => a.display.clone(),
        };
        let s = match &a.email {
            Some(email) => format!("{disp}\n{}<br />", render_email(email)),
            None => format!("{disp}\n<br />"),
        };
        chunks.push(s);
    }
    let body = chunks.join("\n");
    let last = authors.last().expect("render_copyright 需至少一位作者");
    let tail_keep = if last.email.is_none() { "\n<br />" } else { "<br />" };
    let mut body = if let Some(stripped) = body.strip_suffix(&format!("\n{tail_keep}")) {
        stripped.to_string()
    } else if let Some(stripped) = body.strip_suffix(tail_keep) {
        stripped.to_string()
    } else {
        body
    };
    let tail = if last.email.is_none() { "\n" } else { "" };
    body.push_str(tail);
    format!(
        "<div id=\"article-copyright\">\n    <p>\n <a href=\"../../info.html#c\">Copyright &copy; {year}</a> by\n\n<br />\n{body}\n    </p>\n  </div>\n"
    )
}

pub fn render_meta_block(
    title_meta: &str,
    meta_authors: &[String],
    pub_date: &str,
    issued: &str,
    modified: &str,
) -> String {
    let mut out = vec![format!("<meta name=\"citation_title\" content=\"{title_meta}\" />")];
    for a in meta_authors {
        out.push(format!("<meta name=\"citation_author\" content=\"{a}\" />"));
    }
    out.push(format!(
        "<meta name=\"citation_publication_date\" content=\"{pub_date}\" />"
    ));
    out.push(format!("<meta name=\"DC.title\" content=\"{title_meta}\" />"));
    for a in meta_authors {
        out.push(format!("<meta name=\"DC.creator\" content=\"{a}\" />"));
    }
    out.push(format!("<meta name=\"DCTERMS.issued\" content=\"{issued}\" />"));
    out.push(format!("<meta name=\"DCTERMS.modified\" content=\"{modified}\" />"));
    out.join("\n") + "\n"
}

/// `clen` re-export 便于调用方按码点计长度（版式账的 page_bytes）。
pub fn text_len(s: &str) -> usize {
    clen(s)
}

/// 按码点切片（页面判定的 sample 截断用）。
pub fn text_prefix(s: &str, n: usize) -> String {
    cslice(s, 0, n).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_roundtrip() {
        let t = "x/friends/preview/leucippus/ and archinfo.cgi?entry=leucippus and leucippus";
        let s = slotify(t, "leucippus");
        assert_eq!(s, "x/friends/preview/@S@/ and archinfo.cgi?entry=@S@ and @S@");
        assert_eq!(deslotify(&s, "leucippus"), t);
    }

    #[test]
    fn email_render_and_parse() {
        let rendered = render_email("a.b@example.com");
        assert_eq!(
            rendered,
            "&lt;<a href=\"m&#97;ilto:a&#37;2eb&#37;40example&#37;2ecom\"><em>a<abbr title=\" dot \">&#46;</abbr>b<abbr title=\" at \">&#64;</abbr>example<abbr title=\" dot \">&#46;</abbr>com</em></a>&gt;"
        );
        let authors = vec![CopyrightAuthor {
            display: "Jane Doe".into(),
            url: None,
            email: Some("a.b@example.com".into()),
        }];
        let block = render_copyright("2020", &authors);
        let (year, parsed) = parse_copyright(&block).expect("应解析");
        assert_eq!(year, "2020");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].display, "Jane Doe");
        assert_eq!(parsed[0].email.as_deref(), Some("a.b@example.com"));
        assert_eq!(render_copyright(&year, &parsed), block);
    }

    #[test]
    fn split_page_roundtrip_shape() {
        let t = concat!(
            "<html><head>\n<title>\nT &amp; X\n</title>\n",
            "<meta name=\"citation_title\" content=\"T &amp; X\" />\n",
            "<meta name=\"citation_author\" content=\"A\" />\n",
            "<meta name=\"citation_publication_date\" content=\"2020\" />\n",
            "<meta name=\"DC.title\" content=\"T &amp; X\" />\n",
            "<meta name=\"DC.creator\" content=\"A\" />\n",
            "<meta name=\"DCTERMS.issued\" content=\"2020\" />\n",
            "<meta name=\"DCTERMS.modified\" content=\"2021\" />\n",
            "</head><body>PRE<!-- BEGIN ARTICLE HTML -->ART<!-- END ARTICLE HTML -->POST"
        );
        let sp = split_page(t).expect("应切分");
        assert_eq!(sp.title_text, "T &amp; X");
        assert_eq!(sp.article, "<!-- BEGIN ARTICLE HTML -->ART<!-- END ARTICLE HTML -->");
        assert_eq!(sp.pre, "<body>PRE");
        assert_eq!(sp.post, "POST");
        assert_eq!(
            render_meta_block("T &amp; X", &["A".into()], "2020", "2020", "2021"),
            sp.meta_block
        );
        assert_eq!(sp.head_a, "<html><head>\n");
    }

    fn head_with(head_inner: &str) -> String {
        format!("<html><head>\n{head_inner}</head><body>PRE<!-- BEGIN ARTICLE HTML -->ART<!-- END ARTICLE HTML -->POST")
    }

    #[test]
    fn split_page_rejects_end_marker_before_begin() {
        let t = format!(
            "<!-- END ARTICLE HTML -->{}<!-- BEGIN ARTICLE HTML -->ART<!-- END ARTICLE HTML -->",
            head_with(
                "<title>\nT\n</title>\n<meta name=\"citation_title\" content=\"T\" />\n<meta name=\"DCTERMS.issued\" content=\"2020\" />\n"
            )
        );
        let err = split_page(&t).expect_err("END 在 BEGIN 之前应报错");
        assert!(err.contains("END ARTICLE"), "{err}");
    }

    #[test]
    fn split_page_rejects_citation_meta_before_title() {
        let t = head_with(
            "<meta name=\"citation_title\" content=\"T\" />\n<title>\nT\n</title>\n<meta name=\"DCTERMS.issued\" content=\"2020\" />\n",
        );
        let err = split_page(&t).expect_err("citation meta 在 title 之前应报错");
        assert!(err.contains("title"), "{err}");
    }

    #[test]
    fn split_page_rejects_dcterms_before_citation() {
        let t = head_with(
            "<title>\nT\n</title>\n<meta name=\"DCTERMS.issued\" content=\"2020\" />\n<meta name=\"citation_title\" content=\"T\" />\n",
        );
        let err = split_page(&t).expect_err("DCTERMS 在 citation meta 之前应报错");
        assert!(err.contains("DCTERMS"), "{err}");
    }
}
