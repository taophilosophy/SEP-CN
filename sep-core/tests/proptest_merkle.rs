//! 069 T103：Merkle 规则性质测试（排序／配对／奇节点），各 ≥10k 例。
#![forbid(unsafe_code)]

use proptest::prelude::*;
use sha2::{Digest, Sha256};

use sep_core::merkle::{sorted_rows, tree_root};

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 10_000,
        ..ProptestConfig::default()
    }
}

fn arb_hex() -> impl Strategy<Value = String> {
    proptest::collection::vec(any::<u8>(), 32).prop_map(|b| b.iter().map(|x| format!("{x:02x}")).collect())
}

fn sha_hex(parts: &[&[u8]]) -> String {
    let mut h = Sha256::new();
    for p in parts {
        h.update(p);
    }
    sep_core::hex_lower(h.finalize())
}

fn decode(hex: &str) -> Vec<u8> {
    (0..hex.len() / 2)
        .map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap_or(0))
        .collect()
}

proptest! {
    #![proptest_config(config())]

    /// 排序：输入顺序变化不影响排序后的行序与根（路径唯一，符合文件系统实际）。
    #[test]
    fn order_insensitive(hashes in proptest::collection::vec(arb_hex(), 1..16)) {
        let rows: Vec<(String, String, u64)> = hashes
            .iter()
            .enumerate()
            .map(|(i, h)| (format!("p{i:04}"), h.clone(), 3))
            .collect();
        let mut shuffled = rows.clone();
        shuffled.reverse();
        let a = sorted_rows(rows);
        let b = sorted_rows(shuffled);
        prop_assert_eq!(&a, &b);
        let ha: Vec<String> = a.iter().map(|(_, h, _)| h.clone()).collect();
        let hb: Vec<String> = b.iter().map(|(_, h, _)| h.clone()).collect();
        prop_assert_eq!(tree_root(&ha), tree_root(&hb));
    }

    /// 配对：两叶根＝sha256(左‖右)（定长 32 字节直接拼接）。
    #[test]
    fn pair_hash(left in arb_hex(), right in arb_hex()) {
        let (root, promoted) = tree_root(&[left.clone(), right.clone()]);
        let want = sha_hex(&[&decode(&left), &decode(&right)]);
        prop_assert_eq!(root, want);
        prop_assert!(promoted.is_empty());
    }

    /// 奇节点：三叶时最低层奇节点直接提升，不复制；根＝sha256(sha256(l‖r)‖third)。
    #[test]
    fn odd_node_promoted(a in arb_hex(), b in arb_hex(), c in arb_hex()) {
        let (root, promoted) = tree_root(&[a.clone(), b.clone(), c.clone()]);
        prop_assert_eq!(promoted, vec![c.clone()]);
        let pair = decode(&sha_hex(&[&decode(&a), &decode(&b)]));
        let want = sha_hex(&[&pair, &decode(&c)]);
        prop_assert_eq!(root, want);
    }
}
