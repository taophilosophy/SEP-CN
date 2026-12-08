# -*- coding: utf-8 -*-
"""check_summary.py 三分账口径单测（specs/055 追加节，2026-12-04）。

锁定三件事：
  1. 条目行 = 目录主件 + 前件页（路径首段非 a–z／0–9 者为前件页）；
  2. 导航行 = 别名行 + 占位母行；
  3. 列表行 = 条目行 + 导航行，且打印「list rows」行（词条数不得取行数）。
"""

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SCRIPT = os.path.join(REPO, "tools", "check_summary.py")


class CountsTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = self._tmp.name
        os.makedirs(os.path.join(self.root, "tools"))
        shutil.copy(SCRIPT, os.path.join(self.root, "tools", "check_summary.py"))
        self.write("README.md", "# 首页\n")
        self.write("zh/a/a.md", "# 词条 A\n")
        self.write("zh/a/b.md", "# 词条 B\n")
        self.write("zh/guan-yu/guan-yu-sep.md", "# 关于 SEP\n")
        self.write(
            "zh/SUMMARY.md",
            "\n".join(
                [
                    "* [首页](../README.md)",
                    "",
                    "* \\*分组标签",
                    "  * [词条 A](a/a.md)",
                    "  * [词条 B](a/b.md)",
                    "",
                    "* \\*偶然属性——见本质属性与偶然属性 accidental properties — see essential vs. accidental properties",
                    "",
                    "* [关于 SEP](guan-yu/guan-yu-sep.md)",
                    "",
                ]
            ),
        )

    def tearDown(self):
        self._tmp.cleanup()

    def write(self, rel, text):
        full = os.path.join(self.root, rel)
        os.makedirs(os.path.dirname(full) or self.root, exist_ok=True)
        with Path(full).open("w", encoding="utf-8", newline="") as f:
            f.write(text)

    def test_three_way_account(self):
        r = subprocess.run(
            [sys.executable, os.path.join(self.root, "tools", "check_summary.py")],
            capture_output=True,
            text=True,
            encoding="utf-8",
        )
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("linked entries: 4（目录主件 2 ＋ 前件页 2）", r.stdout)
        self.assertIn("nav rows (linkless, ADR-0057): 2（别名 1 ＋ 占位母行 1）", r.stdout)
        self.assertIn("list rows: 6", r.stdout)


if __name__ == "__main__":
    unittest.main()
