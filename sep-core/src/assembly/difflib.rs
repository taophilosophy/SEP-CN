//! `difflib.SequenceMatcher` 的等价移植（autojunk 语义一致）。
//!
//! 只覆盖装配链用到的路径：`matching_blocks`／`get_opcodes`，`isjunk=None`。
//! autojunk 与 CPython 相同：`len(b) >= 200` 时，b 中出现次数超过
//! `len(b)//100 + 1` 的元素不参与匹配（除 popular 集外；本模块无 junk 集）。

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Match {
    pub a: usize,
    pub b: usize,
    pub size: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    Replace,
    Delete,
    Insert,
    Equal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opcode {
    pub tag: Tag,
    pub i1: usize,
    pub i2: usize,
    pub j1: usize,
    pub j2: usize,
}

fn build_b2j<T: Eq + Hash>(b: &[T], autojunk: bool) -> HashMap<&T, Vec<usize>> {
    let mut b2j: HashMap<&T, Vec<usize>> = HashMap::new();
    for (i, elt) in b.iter().enumerate() {
        b2j.entry(elt).or_default().push(i);
    }
    if autojunk && b.len() >= 200 {
        let ntest = b.len() / 100 + 1;
        let popular: HashSet<&T> = b2j
            .iter()
            .filter(|(_, idxs)| idxs.len() > ntest)
            .map(|(elt, _)| *elt)
            .collect();
        for elt in popular {
            b2j.remove(elt);
        }
    }
    b2j
}

fn find_longest_match<T: Eq + Hash>(
    a: &[T],
    _b: &[T],
    b2j: &HashMap<&T, Vec<usize>>,
    alo: usize,
    ahi: usize,
    blo: usize,
    bhi: usize,
) -> Match {
    let mut besti = alo;
    let mut bestj = blo;
    let mut bestsize = 0usize;
    let mut j2len: HashMap<usize, usize> = HashMap::new();
    for (i, ai) in a.iter().enumerate().take(ahi).skip(alo) {
        let mut newj2len: HashMap<usize, usize> = HashMap::new();
        if let Some(js) = b2j.get(ai) {
            for &j in js {
                if j < blo {
                    continue;
                }
                if j >= bhi {
                    break;
                }
                let prev = if j == 0 {
                    0
                } else {
                    j2len.get(&(j - 1)).copied().unwrap_or(0)
                };
                let k = prev + 1;
                newj2len.insert(j, k);
                if k > bestsize {
                    besti = i + 1 - k;
                    bestj = j + 1 - k;
                    bestsize = k;
                }
            }
        }
        j2len = newj2len;
    }
    Match {
        a: besti,
        b: bestj,
        size: bestsize,
    }
}

pub fn matching_blocks<T: Eq + Hash>(a: &[T], b: &[T], autojunk: bool) -> Vec<Match> {
    let b2j = build_b2j(b, autojunk);
    let mut queue = vec![(0usize, a.len(), 0usize, b.len())];
    let mut blocks: Vec<Match> = Vec::new();
    while let Some((alo, ahi, blo, bhi)) = queue.pop() {
        let m = find_longest_match(a, b, &b2j, alo, ahi, blo, bhi);
        if m.size > 0 {
            blocks.push(m);
            if alo < m.a && blo < m.b {
                queue.push((alo, m.a, blo, m.b));
            }
            if m.a + m.size < ahi && m.b + m.size < bhi {
                queue.push((m.a + m.size, ahi, m.b + m.size, bhi));
            }
        }
    }
    blocks.sort_by_key(|m| (m.a, m.b, m.size));
    let mut out: Vec<Match> = Vec::with_capacity(blocks.len() + 1);
    for m in blocks {
        if let Some(last) = out.last_mut()
            && last.a + last.size == m.a
            && last.b + last.size == m.b
        {
            last.size += m.size;
            continue;
        }
        out.push(m);
    }
    out.push(Match {
        a: a.len(),
        b: b.len(),
        size: 0,
    });
    out
}

pub fn opcodes(blocks: &[Match]) -> Vec<Opcode> {
    let mut ops = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    for m in blocks {
        let tag = if i < m.a && j < m.b {
            Some(Tag::Replace)
        } else if i < m.a {
            Some(Tag::Delete)
        } else if j < m.b {
            Some(Tag::Insert)
        } else {
            None
        };
        if let Some(tag) = tag {
            ops.push(Opcode {
                tag,
                i1: i,
                i2: m.a,
                j1: j,
                j2: m.b,
            });
        }
        i = m.a + m.size;
        j = m.b + m.size;
        if m.size > 0 {
            ops.push(Opcode {
                tag: Tag::Equal,
                i1: m.a,
                i2: i,
                j1: m.b,
                j2: j,
            });
        }
    }
    ops
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_replace() {
        let a = ["a", "b", "c"];
        let b = ["a", "x", "c"];
        let ops = opcodes(&matching_blocks(&a, &b, false));
        assert_eq!(
            ops,
            vec![
                Opcode {
                    tag: Tag::Equal,
                    i1: 0,
                    i2: 1,
                    j1: 0,
                    j2: 1
                },
                Opcode {
                    tag: Tag::Replace,
                    i1: 1,
                    i2: 2,
                    j1: 1,
                    j2: 2
                },
                Opcode {
                    tag: Tag::Equal,
                    i1: 2,
                    i2: 3,
                    j1: 2,
                    j2: 3
                },
            ]
        );
    }

    #[test]
    fn insert_and_delete() {
        let a = ["a", "c"];
        let b = ["a", "b", "c"];
        let ops = opcodes(&matching_blocks(&a, &b, false));
        assert!(ops.iter().any(|o| o.tag == Tag::Insert && o.j1 == 1 && o.j2 == 2));
        let ops2 = opcodes(&matching_blocks(&b, &a, false));
        assert!(ops2.iter().any(|o| o.tag == Tag::Delete && o.i1 == 1 && o.i2 == 2));
    }

    #[test]
    fn autojunk_drops_popular() {
        // b 长 200，元素 "x" 出现 199 次（> 3），按 autojunk 不参与匹配。
        let mut b: Vec<&str> = vec!["x"; 199];
        b.push("tail");
        let mut a: Vec<&str> = vec!["x"; 10];
        a.push("tail");
        let blocks = matching_blocks(&a, &b, true);
        // 只剩尾部 "tail" 的匹配
        assert!(blocks.iter().any(|m| m.size == 1 && m.a == 10 && m.b == 199));
        assert!(!blocks.iter().any(|m| m.size > 1));
    }
}
