# -*- coding: utf-8 -*-
"""term_prescreen 单元测试（specs/050 治标+口径；check_term_pool 已随 073-A3.1 删除，契约转 golden check_term_pool）。"""

import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from tools import term_prescreen


class PrescreenClassifyTests(unittest.TestCase):
    def test_reject_deterministic_residue(self):
        # 数学/LaTeX、子句、连字符、单字泛词、书目、cjk 虚词
        self.assertEqual(term_prescreen.classify("mid cdot", "phrase")[0], "残渣:latex")
        self.assertEqual(term_prescreen.classify("am in pain", "quoted")[0], "泛词:子句片段")
        self.assertEqual(term_prescreen.classify("Kant argues", "phrase")[0], "泛词:子句片段")
        self.assertEqual(term_prescreen.classify("suárez- suárez-", "foreign")[0], "残渣:连字符")
        self.assertEqual(term_prescreen.classify("good", "quoted")[0], "泛词:单字")
        self.assertEqual(term_prescreen.classify("Thābit b. For", "arabic")[0], "残渣:书目")  # "b." 书目缩写残片
        self.assertEqual(term_prescreen.classify("之乎者也矣焉哉", "cjk")[0], "残渣:cjk虚词")

    def test_keep_real_terms(self):
        # 真术语不得误杀
        for term, typ in [
            ("natural kind", "phrase"),
            ("ontological commitment", "phrase"),
            ("problem of evil", "topic"),
            ("identity of indiscernibles", "topic"),
            ("true belief", "phrase"),
            ("florbian transfer", "quoted"),
        ]:
            self.assertIsNone(term_prescreen.classify(term, typ)[0], "真术语被误杀: %s" % term)

    def test_foreign_fragment_rejected(self):
        # 英语普通词 + 原文混排 → 外语残片
        self.assertEqual(term_prescreen.classify("Gödel published", "foreign")[0], "残渣:外语残片")
        self.assertEqual(term_prescreen.classify("Künne chap", "foreign")[0], "残渣:外语残片")
        # 纯原文术语保留
        self.assertIsNone(term_prescreen.classify("Wirklichkeit", "foreign")[0])


if __name__ == "__main__":
    unittest.main()
