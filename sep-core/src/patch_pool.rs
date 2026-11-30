//! 格式层补丁池读取（064 T092；`tools/en_patch_lib.py` 移植，只读消费面）。
//! 一补丁一文件；头部注释承载登记字段，正文恰含 1 减行与 1 加行。

use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Patch {
    pub id: String,
    pub slug: String,
    pub file: String,
    pub find: String,
    pub replace: String,
    pub expect: usize,
}

#[derive(Debug, Default)]
pub struct PatchPool {
    pub by_slug: HashMap<String, Vec<Patch>>,
}

fn parse_patch(text: &str) -> Result<Patch, String> {
    let mut meta: HashMap<String, String> = HashMap::new();
    for line in text.split('\n') {
        if let Some(rest) = line.strip_prefix("# ") {
            if let Some((k, v)) = rest.split_once(": ") {
                meta.insert(k.trim().to_string(), v.trim().to_string());
            }
        } else if line.starts_with("--- ") {
            break;
        }
    }
    let mut minus = Vec::new();
    let mut plus = Vec::new();
    let mut context = Vec::new();
    for line in text.split('\n') {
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
            "补丁须恰含 1 减行与 1 加行（实为 {}/{}）",
            minus.len(),
            plus.len()
        ));
    }
    let id = meta.get("id").cloned().unwrap_or_default();
    let slug = meta.get("slug").cloned().unwrap_or_default();
    let file = meta.get("file").cloned().unwrap_or_default();
    let expect_raw = meta.get("expect").cloned().unwrap_or_default();
    let expect = expect_raw
        .parse::<usize>()
        .map_err(|_| format!("补丁 {id} 的 expect 不可解析：{expect_raw}"))?;
    let _ = &context;
    Ok(Patch {
        id,
        slug,
        file,
        find: minus.remove(0),
        replace: plus.remove(0),
        expect,
    })
}

pub fn load(root: &Path) -> PatchPool {
    let dir = root.join("baseline").join("en-patches");
    let mut pool = PatchPool::default();
    let Ok(entries) = fs::read_dir(&dir) else {
        return pool;
    };
    let mut files: Vec<_> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "patch"))
        .collect();
    files.sort();
    for path in files {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        if let Ok(p) = parse_patch(&text) {
            pool.by_slug.entry(p.slug.clone()).or_default().push(p);
        }
    }
    pool
}

/// 消费视图：对指定文件应用该 slug 的补丁；返回 (文本, 失配列表)。
pub fn apply(
    pool: &PatchPool,
    slug: &str,
    fname: &str,
    text: &str,
) -> (String, Vec<(String, usize, usize)>) {
    let mut out = text.to_string();
    let mut mismatches = Vec::new();
    if let Some(patches) = pool.by_slug.get(slug) {
        for p in patches {
            let target = {
                let base = p.file.replace('\\', "/");
                let last = base.rsplit('/').next().unwrap_or("");
                if last.is_empty() {
                    "index.html".to_string()
                } else {
                    last.to_string()
                }
            };
            if target != fname {
                continue;
            }
            let n = out.matches(&p.find).count();
            if n != p.expect {
                mismatches.push((p.id.clone(), n, p.expect));
                continue;
            }
            out = out.replace(&p.find, &p.replace);
        }
    }
    (out, mismatches)
}
