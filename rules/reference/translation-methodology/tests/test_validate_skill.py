#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""validate_skill.py 回归测试（标准库 unittest）。"""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import validate_skill  # noqa: E402


def w(path, text):
    path.write_bytes(text.encode("utf-8"))
    return path


def make_skill(base):
    base = Path(base) / "demo-skill"
    (base / "references").mkdir(parents=True)
    (base / "assets" / "templates").mkdir(parents=True)
    (base / "scripts").mkdir()
    w(base / "SKILL.md",
      "---\n"
      "name: demo-skill\n"
      "description: \"demo\"\n"
      "license: BSD-2-Clause\n"
      "metadata:\n"
      "  version: \"1.0.0\"\n"
      "  updated: \"2026-01-01\"\n"
      "---\n\n"
      "# Demo\n\n"
      "[ref](references/README.md) [a](references/a.md) [tpl](assets/templates/t.md)\n")
    w(base / "README.md", "# Demo\n\n版本：1.0.0\n")
    w(base / "CHANGELOG.md", "# 变更\n\n## 1.0.0 - 2026-01-01\n\n* 初始\n")
    w(base / "references" / "README.md", "# 总览\n\n**版本**：1.0.0\n\n[ref](a.md)\n")
    w(base / "references" / "a.md", "# A\n")
    w(base / "assets" / "templates" / "t.md", "# T\n")
    w(base / "scripts" / "ok.py", "import argparse\n")
    return base


class ValidateSkillTest(unittest.TestCase):
    def run_cli(self, *args):
        import io
        from contextlib import redirect_stdout
        buf = io.StringIO()
        with redirect_stdout(buf):
            code = validate_skill.main(list(args))
        return code, buf.getvalue()

    def test_valid_fixture(self):
        with tempfile.TemporaryDirectory() as d:
            base = make_skill(d)
            code, out = self.run_cli("--root", str(base), "--strict")
            self.assertEqual(code, 0, out)

    def test_broken_link(self):
        with tempfile.TemporaryDirectory() as d:
            base = make_skill(d)
            w(base / "references" / "a.md", "# A\n\n[坏](missing.md)\n")
            code, out = self.run_cli("--root", str(base))
            self.assertEqual(code, 1)
            self.assertIn("E_LINK_BROKEN", out)

    def test_version_mismatch(self):
        with tempfile.TemporaryDirectory() as d:
            base = make_skill(d)
            w(base / "README.md", "# Demo\n\n版本：2.0.0\n")
            code, out = self.run_cli("--root", str(base))
            self.assertEqual(code, 1)
            self.assertIn("E_VERSION_MISMATCH", out)

    def test_hygiene_detects_work_dir(self):
        with tempfile.TemporaryDirectory() as d:
            base = make_skill(d)
            (base / ".work").mkdir()
            w(base / ".work" / "x.txt", "x")
            code, out = self.run_cli("--root", str(base))
            self.assertEqual(code, 1)
            self.assertIn("E_HYGIENE_DIR", out)

    def test_right_angle_quote(self):
        with tempfile.TemporaryDirectory() as d:
            base = make_skill(d)
            w(base / "references" / "a.md", "# A\n\n「直角」\n")
            code, out = self.run_cli("--root", str(base))
            self.assertEqual(code, 1)
            self.assertIn("E_RIGHT_ANGLE_QUOTE", out)

    def test_script_write_mode_rejected(self):
        with tempfile.TemporaryDirectory() as d:
            base = make_skill(d)
            call = "op" + "en('x', 'w')" + chr(10)
            w(base / "scripts" / "bad.py", call)
            code, out = self.run_cli("--root", str(base))
            self.assertEqual(code, 1)
            self.assertIn("E_SCRIPT_WRITE", out)

    def test_script_forbidden_import(self):
        with tempfile.TemporaryDirectory() as d:
            base = make_skill(d)
            mod = "sub" + "process"
            w(base / "scripts" / "bad.py", "import " + mod + chr(10))
            code, out = self.run_cli("--root", str(base))
            self.assertEqual(code, 1)
            self.assertIn("E_SCRIPT_IMPORT", out)

    def test_orphan_detected(self):
        with tempfile.TemporaryDirectory() as d:
            base = make_skill(d)
            w(base / "references" / "orphan.md", "# O\n")
            code, out = self.run_cli("--root", str(base))
            self.assertEqual(code, 1)
            self.assertIn("E_ORPHAN", out)

    def test_strict_promotes_warning(self):
        with tempfile.TemporaryDirectory() as d:
            base = make_skill(d)
            w(base / "references" / "a.md", "# A\n\n行尾空格 \n")
            code, out = self.run_cli("--root", str(base), "--strict")
            self.assertEqual(code, 1)
            self.assertIn("WARN-W_MD_TRAILING_SPACE", out)


if __name__ == "__main__":
    unittest.main()
