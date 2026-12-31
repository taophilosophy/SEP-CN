#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""check_output.py 回归测试（标准库 unittest）。"""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import check_output  # noqa: E402


def w(path, text):
    path.write_bytes(text.encode("utf-8"))
    return path


class CheckOutputTest(unittest.TestCase):
    def run_cli(self, *args):
        import io
        from contextlib import redirect_stdout
        buf = io.StringIO()
        with redirect_stdout(buf):
            code = check_output.main(list(args))
        return code, buf.getvalue()

    def test_valid_fixture(self):
        code, out = self.run_cli("--strict", str(ROOT / "tests" / "fixtures" / "valid-output.md"))
        self.assertEqual(code, 0, out)

    def test_bom_crlf_final_newline(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "a.md"
            p.write_bytes(b"\xef\xbb\xbf# T\r\n\r\ntext")
            code, out = self.run_cli(str(p))
            self.assertEqual(code, 1)
            self.assertIn("E_BOM", out)
            self.assertIn("E_CRLF", out)
            self.assertIn("E_FINAL_NEWLINE", out)

    def test_right_angle_and_straight_quotes(self):
        with tempfile.TemporaryDirectory() as d:
            p = w(Path(d) / "a.md", "# T\n\n「直角」和 \"直引号\"。\n")
            code, out = self.run_cli(str(p))
            self.assertEqual(code, 1)
            self.assertIn("E_RIGHT_ANGLE_QUOTE", out)
            self.assertIn("E_STRAIGHT_QUOTE", out)

    def test_table_column_mismatch(self):
        with tempfile.TemporaryDirectory() as d:
            p = w(Path(d) / "a.md", "# T\n\n| a | b |\n| --- | --- |\n| 1 | 2 | 3 |\n")
            code, out = self.run_cli(str(p))
            self.assertEqual(code, 1)
            self.assertIn("E_TABLE_COLS", out)

    def test_footnote_missing_and_duplicate(self):
        with tempfile.TemporaryDirectory() as d:
            p = w(Path(d) / "a.md", "# T\n\n正文[^a]与[^b]。\n\n[^a]: 定义一\n[^a]: 定义二\n")
            code, out = self.run_cli(str(p))
            self.assertEqual(code, 1)
            self.assertIn("E_FOOTNOTE_MISSING_DEF", out)
            self.assertIn("E_FOOTNOTE_DUP_DEF", out)

    def test_unclosed_fence_and_missing_lang(self):
        with tempfile.TemporaryDirectory() as d:
            p = w(Path(d) / "a.md", "# T\n\n```\ncode\n")
            code, out = self.run_cli(str(p))
            self.assertEqual(code, 1)
            self.assertIn("E_FENCE_UNCLOSED", out)
            self.assertIn("W_FENCE_LANG", out)

    def test_heading_skip_and_duplicate(self):
        with tempfile.TemporaryDirectory() as d:
            p = w(Path(d) / "a.md", "# T\n\n### 跳级\n\n## 重复\n\n## 重复\n")
            code, out = self.run_cli(str(p))
            self.assertEqual(code, 1)
            self.assertIn("E_HEADING_SKIP", out)
            self.assertIn("W_DUPLICATE_HEADING", out)

    def test_broken_link_and_anchor(self):
        with tempfile.TemporaryDirectory() as d:
            p = w(Path(d) / "a.md", "# T\n\n[坏](missing.md) [锚](#不存在)\n")
            code, out = self.run_cli(str(p))
            self.assertEqual(code, 1)
            self.assertIn("E_LINK_BROKEN", out)
            self.assertIn("W_LINK_ANCHOR", out)

    def test_strict_promotes_warning(self):
        with tempfile.TemporaryDirectory() as d:
            p = w(Path(d) / "a.md", "# T\n\n行尾空格 \n")
            code, out = self.run_cli("--strict", str(p))
            self.assertEqual(code, 1)
            self.assertIn("WARN-W_TRAILING_SPACE", out)

    def test_dir_missing_returns_2(self):
        code, _ = self.run_cli("--dir", "no-such-dir-xyz")
        self.assertEqual(code, 2)


if __name__ == "__main__":
    unittest.main()
