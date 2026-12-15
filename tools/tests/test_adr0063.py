# -*- coding: utf-8 -*-
"""ADR-0063 工具单测：补丁准入谓词。

体例轴四则（尾序／编号／H1／勘误）与译者注释锚点已迁 Rust
（`sep-core/src/checks/pairs.rs`，2026-12-15 A3.1 第 14 批）。
"""

import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, ROOT)
sys.path.insert(0, os.path.join(ROOT, "tools"))

from tools.en_patch_lib import admission  # noqa: E402


class TestPatchAdmission(unittest.TestCase):
    """C2 准入谓词（ADR-0063 决策 6）：空白差/标记差可入池，词符差禁入。"""

    def test_blank_diff_allowed(self):
        self.assertEqual(admission("Einstein1949b", "Einstein 1949b"), "blank")

    def test_tag_diff_allowed(self):
        self.assertEqual(admission('<div class="x">a', '</div>\n<div class="x">a'), "tag")

    def test_text_layer_rejected(self):
        self.assertIsNone(admission("Renthe-Fink", "von Renthe-Fink"))
        self.assertIsNone(admission("Teubener", "Teubner"))

    def test_real_pool_patches_pass(self):
        # 池已目录化（baseline/en-patches/*.patch，ADR-0063 2026-11-16 裁定）；
        # 解析唯一实现在 tools/en_patch_lib.py。
        from tools import en_patch_lib

        patches = en_patch_lib.load_patches()
        self.assertTrue(patches, "补丁目录应有正本")
        for slug, items in patches.items():
            for p in items:
                self.assertIsNotNone(admission(p["find"], p["replace"]), "池内补丁 %s 应过准入谓词" % p["id"])


if __name__ == "__main__":
    unittest.main()
