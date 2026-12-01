//! 格式层补丁池（自 `tools/en_patch_lib.py` 的解析与 `apply_en_patches` 迁移）。
//!
//! 目录正本 `baseline/en-patches/*.patch`；行锚定，命中数必须等于 expect，
//! 失配即该件转换硬失败（ADR-0062/0063）。

use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Patch {
    pub id: String,
    pub slug: String,
    pub file: String,
    pub expect: usize,
    pub find: String,
    pub replace: String,
    pub context: Vec<String>,
    pub patch_file: String,
}

fn parse_patch(text: &str, patch_file: &str) -> Result<Patch, String> {
    let mut meta: HashMap<String, String> = HashMap::new();
    let mut minus: Vec<String> = Vec::new();
    let mut plus: Vec<String> = Vec::new();
    let mut context: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if let Some(rest) = line.strip_prefix("# ")
            && let Some((k, v)) = rest.split_once(": ")
        {
            meta.insert(k.trim().to_string(), v.trim().to_string());
        }
        if line.starts_with("--- ") || line.starts_with("+++ ") || line.starts_with("@@") {
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix('-') {
            minus.push(rest.to_string());
        } else if let Some(rest) = line.strip_prefix('+') {
            plus.push(rest.to_string());
        } else if let Some(rest) = line.strip_prefix(' ') {
            context.push(rest.to_string());
        }
    }
    if minus.len() != 1 || plus.len() != 1 {
        return Err(format!(
            "{patch_file}: 补丁须恰含 1 减行与 1 加行（实为 {}/{}）",
            minus.len(),
            plus.len()
        ));
    }
    let expect = meta
        .get("expect")
        .and_then(|s| s.parse::<usize>().ok())
        .ok_or_else(|| format!("{patch_file}: expect 非数字"))?;
    for key in ["id", "slug", "file", "category", "source", "origin"] {
        if meta.get(key).is_none_or(|v| v.trim().is_empty()) {
            return Err(format!("{patch_file}: 字段缺失 {key}"));
        }
    }
    let origin = meta.get("origin").map_or("", |s| s.as_str());
    if origin != "upstream-typo" && origin != "converter-gap" {
        return Err(format!("{patch_file}: origin 非法 {origin}"));
    }
    Ok(Patch {
        id: meta.get("id").cloned().unwrap_or_default(),
        slug: meta.get("slug").cloned().unwrap_or_default(),
        file: meta.get("file").cloned().unwrap_or_default(),
        expect,
        find: minus[0].clone(),
        replace: plus[0].clone(),
        context,
        patch_file: patch_file.to_string(),
    })
}

/// 读目录正本 → {slug: [patch]}（按文件名排序）。
pub fn load(root: &Path) -> Result<HashMap<String, Vec<Patch>>, String> {
    let base = root.join("baseline").join("en-patches");
    if !base.is_dir() {
        return Err(format!("补丁池目录缺失：{}", base.display()));
    }
    let mut files: Vec<_> = fs::read_dir(&base)
        .map_err(|e| format!("读 {} 失败: {e}", base.display()))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "patch"))
        .collect();
    files.sort();
    let index_present = base.join("INDEX.json").exists();
    if files.is_empty() && !index_present {
        return Err(format!("补丁池目录为空（无 *.patch 且无 INDEX.json）：{}", base.display()));
    }
    let mut out: HashMap<String, Vec<Patch>> = HashMap::new();
    for path in files {
        let name = path.file_name().map_or("", |x| x.to_str().unwrap_or(""));
        let text = fs::read_to_string(&path).map_err(|e| format!("读 {} 失败: {e}", path.display()))?;
        let p = parse_patch(&text, &format!("baseline/en-patches/{name}"))?;
        out.entry(p.slug.clone()).or_default().push(p);
    }
    Ok(out)
}

fn basename(path: &str) -> String {
    path.replace('\\', "/")
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string()
}

/// 对单件应用补丁；filename 限定作用文件（index.html／notes.html／supp）。
pub fn apply(
    patches: &HashMap<String, Vec<Patch>>,
    slug: &str,
    mut html: String,
    filename: &str,
) -> Result<String, String> {
    let Some(items) = patches.get(slug) else {
        return Ok(html);
    };
    for p in items {
        let target = basename(&p.file);
        if !target.is_empty() && target != filename {
            continue;
        }
        let n = html.matches(&p.find).count();
        if n != p.expect {
            return Err(format!(
                "{slug} 补丁 {} 命中 {n} 次，expect {}（上游漂移？先核对 html/ 与 {}）",
                p.id, p.expect, p.patch_file
            ));
        }
        for ctx in &p.context {
            if !ctx.is_empty() && !html.contains(ctx) {
                return Err(format!(
                    "{slug} 补丁 {} 上下文失配（{}；上游漂移？先核对 html/ 与 {}）",
                    p.id,
                    &ctx[..ctx.len().min(40)],
                    p.patch_file
                ));
            }
        }
        html = html.replace(&p.find, &p.replace);
    }
    Ok(html)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_minimal_patch() {
        let t = "# id: P-1\n# slug: x\n# file: html/x/index.html\n# expect: 1\n# category: c\n# source: s\n# origin: upstream-typo\n--- a\n+++ b\n@@ -1 +1 @@\n-old\n+new\n";
        let p = parse_patch(t, "p.patch").unwrap();
        assert_eq!(p.find, "old");
        assert_eq!(p.replace, "new");
        assert_eq!(p.expect, 1);
    }

    #[test]
    fn apply_counts_and_context() {
        let mut map = HashMap::new();
        map.insert(
            "x".to_string(),
            vec![Patch {
                id: "P-1".into(),
                slug: "x".into(),
                file: "html/x/index.html".into(),
                expect: 1,
                find: "old".into(),
                replace: "new".into(),
                context: vec!["ctx".into()],
                patch_file: "p.patch".into(),
            }],
        );
        assert_eq!(apply(&map, "x", "ctx old".into(), "index.html").unwrap(), "ctx new");
        assert!(apply(&map, "x", "ctx old old".into(), "index.html").is_err());
        assert!(apply(&map, "x", "old".into(), "index.html").is_err());
    }
}
