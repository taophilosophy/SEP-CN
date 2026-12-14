# -*- coding: utf-8 -*-
"""T275–T280（G4）：六轴补正反例、边界与 Unicode。"""

import os
import sys
import tempfile
import unittest
from pathlib import Path

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, REPO)

from tools import axis_lib as ax  # noqa: E402
from tools import grammar_audit, logic_audit  # noqa: E402


def write(text, name="sample.md"):
    d = tempfile.mkdtemp()
    p = os.path.join(d, name)
    with Path(p).open("w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    return p


class LogicGapTest(unittest.TestCase):
    def test_operator_sentence(self):
        p = write("# 样本\n\n所有天鹅都是白的，但有些鸟不是。\n")
        rows = logic_audit.skeleton("logic", ax.read_doc(p))
        self.assertTrue(any(r["verdict"] == "pending" for r in rows))

    def test_trivial_sentence(self):
        p = write("# 样本\n\n他昨天去了图书馆。\n")
        rows = logic_audit.skeleton("triv", ax.read_doc(p))
        self.assertTrue(any(r["verdict"] == "trivial" for r in rows))

    def test_unicode_text(self):
        p = write("# 样本\n\n如果\u00a0下雨，那么地面会湿。\n")
        rows = logic_audit.skeleton("uni", ax.read_doc(p))
        self.assertTrue(rows)


class GrammarGapTest(unittest.TestCase):
    def test_mismatched_conjunction(self):
        p = write("# 样本\n\n无论天气如何，他也坚持出门。\n")
        _slug, issues = grammar_audit.scan(p)
        self.assertTrue(any(i["rule"] == "G-7" for i in issues))

    def test_clean_sentence(self):
        p = write("# 样本\n\n无论天气如何，他都坚持出门。\n")
        _slug, issues = grammar_audit.scan(p)
        self.assertFalse(any(i["rule"] == "G-7" for i in issues))

    def test_unicode_sentence(self):
        p = write("# 样本\n\n这次学习使我明白了“道理”二字。\n")
        _slug, issues = grammar_audit.scan(p)
        self.assertIsInstance(issues, list)


if __name__ == "__main__":
    unittest.main()
