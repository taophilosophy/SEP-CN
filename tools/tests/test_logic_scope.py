# -*- coding: utf-8 -*-
"""067 T002：q2 辖域初筛回归。

S 层（结构）是本规则论域：否定与量词相对顺序不一致即出候选。
T/M/E/F 层是已知盲区，由 check_terms／check_style／审校清单负责，
此处以负例留档，证明 scope 规则不越界（不设“应检出”断言）。
"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))

from tools import logic_audit as la  # noqa: E402


class TestScopePattern(unittest.TestCase):
    def test_en_neg_first(self):
        p = la.scope_pattern("Not all A are B", la.EN_NEG, la.EN_QUANT)
        self.assertIsNotNone(p)
        self.assertTrue(p[0])
        self.assertFalse(p[1])

    def test_en_quant_first(self):
        p = la.scope_pattern("All A are not B", la.EN_NEG, la.EN_QUANT)
        self.assertFalse(p[0])
        self.assertTrue(p[1])

    def test_zh_neg_first(self):
        p = la.scope_pattern("并非所有 A 都是 B", la.ZH_NEG, la.ZH_QUANT)
        self.assertTrue(p[0])

    def test_zh_quant_first(self):
        p = la.scope_pattern("所有 A 都不是 B", la.ZH_NEG, la.ZH_QUANT)
        self.assertFalse(p[0])
        self.assertTrue(p[1])

    def test_zh_non_all_is_neg_first(self):
        p = la.scope_pattern("非所有 A 都是 B", la.ZH_NEG, la.ZH_QUANT)
        self.assertTrue(p[0])
        self.assertFalse(p[1])

    def test_not_both_present(self):
        self.assertIsNone(la.scope_pattern("A 是 B", la.ZH_NEG, la.ZH_QUANT))
        self.assertIsNone(la.scope_pattern("Some A are B", la.EN_NEG, la.EN_QUANT))


class TestScopeCandidates(unittest.TestCase):
    def test_order_mismatch_flagged(self):
        c = la.scope_candidates("## s", "L1", "Not all A are B", "L1", "所有 A 都不是 B")
        self.assertEqual(len(c), 1)
        self.assertEqual(c[0]["rule"], "L-3/4 scope")
        self.assertEqual(c[0]["signal"], "strong")
        self.assertEqual(c[0]["en_pattern"], "neg_first")
        self.assertEqual(c[0]["zh_pattern"], "quant_first")

    def test_order_match_silent(self):
        c = la.scope_candidates("## s", "L1", "All A are not B", "L1", "所有 A 都不是 B")
        self.assertEqual(c, [])

    def test_non_all_order_mismatch_flagged(self):
        c = la.scope_candidates("## s", "L1", "All A are not B", "L1",
                                "非所有 A 都是 B")
        self.assertEqual(len(c), 1)
        self.assertEqual(c[0]["signal"], "strong")

    def test_quantifier_variant_flagged(self):
        c = la.scope_candidates("## s", "L1", "Not every A is B", "L1", "每个 A 都不是 B")
        self.assertEqual(len(c), 1)
        self.assertEqual(c[0]["signal"], "strong")

    def test_partial_signal(self):
        """两侧模式集合相交但不相等：弱信号，防句对齐噪声。"""
        c = la.scope_candidates(
            "## s", "L1", "Not all A are B. All C are not D.", "L1", "所有 A 都不是 B。所有 C 都是 D。"
        )
        self.assertEqual(len(c), 1)
        self.assertEqual(c[0]["signal"], "partial")

    def test_count_mismatch_left_to_operator_pairing(self):
        """No A is B ↔ 所有 A 都是 B 是计数差，由既有算子配对出候选。"""
        c = la.scope_candidates("## s", "L1", "No A is B", "L1", "所有 A 都是 B")
        self.assertEqual(c, [])

    def test_no_neg_silent(self):
        c = la.scope_candidates("## s", "L1", "All A are B", "L1", "所有 A 都是 B")
        self.assertEqual(c, [])


class TestKnownBlindSpots(unittest.TestCase):
    """留档：T/M 层不在 scope 规则论域，规则保持沉默是预期行为。"""

    def test_term_and_modality_silent(self):
        cases = [
            ("All ravens are black", "所有渡鸦都是黑色的"),
            ("It would seem to follow that P", "由此可以推出 P"),
        ]
        for en, zh in cases:
            self.assertEqual(la.scope_candidates("## s", "L1", en, "L1", zh), [], (en, zh))


if __name__ == "__main__":
    unittest.main()
