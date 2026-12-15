# -*- coding: utf-8 -*-
"""六轴质量工序（ADR-0079）：共享库谓词与语法器机检子集的单元测试。"""

import os
import sys
import tempfile
import unittest

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, REPO)

from tools import axis_lib as ax  # noqa: E402
from tools import grammar_audit  # noqa: E402
from tools.tests.contained_io import write_text  # noqa: E402


class TestAxisLib(unittest.TestCase):
    def test_protect_masks_code_math_url(self):
        text = "正文$公式$。`code`\n\n```\nblock\n```\n\nhttps://x.y 收尾。"
        masked = ax.protect(text)
        self.assertNotIn("公式", masked)
        self.assertNotIn("code", masked)
        self.assertNotIn("block", masked)
        self.assertNotIn("https", masked)
        self.assertEqual(len(masked), len(text))  # 等长掩码，索引对齐

    def test_lang_of(self):
        self.assertEqual(ax.lang_of("the spirit of the age"), "none")
        self.assertEqual(ax.lang_of("der Geist der Zeit"), "german")
        self.assertEqual(ax.lang_of("ἡ ψυχὴ ἀθάνατος"), "greek")
        # 转写术语（IAST）不误判为某一自然语言；归 unclassified，由人审或术语轴处理
        self.assertIn(ax.bcp47(ax.lang_of("dharma svabhāva")), ("en", "unclassified"))


class TestSixInstruments(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()

    def tearDown(self):
        self.tmp.cleanup()

    def test_grammar_false_positive_whitelist(self):
        p = os.path.join(self.tmp.name, "fp.md")
        write_text(p, "# 样本\n\n正如他所说的一样，彻底根治并非易事。\n", self.tmp.name, newline="\n")
        slug, issues = grammar_audit.scan(p)
        self.assertFalse(any(i["rule"] == "G-5" for i in issues))


if __name__ == "__main__":
    unittest.main()
