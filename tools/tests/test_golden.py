# -*- coding: utf-8 -*-
"""黄金测试框架单测（064 T001–T004）：正反例、键序、动态字段、容差、artifacts。"""

import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, REPO)

from tools.golden import run_golden as rg  # noqa: E402


class GoldenTest(unittest.TestCase):
    def _meta(self, **kw):
        m = {"compare_mode": "canonical-json", "dynamic_fields": [], "float_tolerance": 0}
        m.update(kw)
        return m

    def test_canonical_key_order_not_red(self):
        meta = self._meta()
        expected = {"exit_code": 0, "stdout_json": {"a": 1, "b": 2}}
        rc, out = 0, json.dumps({"b": 2, "a": 1}).encode()
        self.assertEqual(rg.compare(meta, expected, rc, out, b""), [])

    def test_dynamic_timestamp_not_red(self):
        meta = self._meta(dynamic_fields=["ts"])
        expected = {"exit_code": 0, "stdout_json": {"ts": 1, "a": 2}}
        rc, out = 0, json.dumps({"ts": 999, "a": 2}).encode()
        self.assertEqual(rg.compare(meta, expected, rc, out, b""), [])

    def test_dynamic_timestamp_red_without_declaration(self):
        meta = self._meta()
        expected = {"exit_code": 0, "stdout_json": {"ts": 1, "a": 2}}
        rc, out = 0, json.dumps({"ts": 999, "a": 2}).encode()
        self.assertTrue(rg.compare(meta, expected, rc, out, b""))

    def test_float_tolerance(self):
        expected = {"exit_code": 0, "stdout_json": {"x": 2.5}}
        out = json.dumps({"x": 2.55}).encode()
        self.assertEqual(rg.compare(self._meta(float_tolerance=0.1), expected, 0, out, b""), [])
        self.assertTrue(rg.compare(self._meta(), expected, 0, out, b""))

    def test_byte_mode_detects_change(self):
        meta = {"compare_mode": "byte"}
        expected = {"exit_code": 0, "stdout": {"text": "a\n"}, "stderr": {"text": ""}}
        self.assertTrue(rg.compare(meta, expected, 0, b"b\n", b""))
        self.assertEqual(rg.compare(meta, expected, 0, b"a\n", b""), [])

    def test_exit_code_mismatch(self):
        expected = {"exit_code": 0, "stdout_json": {}}
        self.assertTrue(rg.compare(self._meta(), expected, 1, b"{}", b""))

    def test_record_replay_fake_tool(self):
        with tempfile.TemporaryDirectory() as td:
            old = rg.CASES
            rg.CASES = Path(td)
            try:
                case = Path(td) / "fake"
                case.mkdir()
                meta = {
                    "name": "fake",
                    "command": ["python", str(rg.ROOT / "tools" / "golden" / "fixtures" / "fake_tool.py")],
                    "compare_mode": "canonical-json",
                    "dynamic_fields": ["ts"],
                }
                (case / "meta.json").write_text(json.dumps(meta), encoding="utf-8")
                self.assertEqual(rg.record("fake"), 0)
                self.assertEqual(rg.replay("fake"), 0)
                exp_path = case / "expected.json"
                exp = json.loads(exp_path.read_text(encoding="utf-8"))
                exp["stdout_json"]["a"] = 999
                exp_path.write_text(json.dumps(exp), encoding="utf-8")
                self.assertEqual(rg.replay("fake"), 1)
            finally:
                rg.CASES = old

    def test_artifacts_mode(self):
        with tempfile.TemporaryDirectory() as td:
            old = rg.CASES
            rg.CASES = Path(td)
            try:
                case = Path(td) / "art"
                case.mkdir()
                meta = {
                    "name": "art",
                    "command": ["python", str(rg.ROOT / "tools" / "golden" / "fixtures" / "fake_tool.py")],
                    "compare_mode": "artifacts",
                    "artifacts": ["tools/golden/README.md"],
                }
                (case / "meta.json").write_text(json.dumps(meta), encoding="utf-8")
                self.assertEqual(rg.record("art"), 0)
                self.assertEqual(rg.replay("art"), 0)
                exp_path = case / "expected.json"
                exp = json.loads(exp_path.read_text(encoding="utf-8"))
                exp["artifacts"]["tools/golden/README.md"] = "0" * 64
                exp_path.write_text(json.dumps(exp), encoding="utf-8")
                self.assertEqual(rg.replay("art"), 1)
            finally:
                rg.CASES = old

    def test_paths_outside_cases_rejected(self):
        with self.assertRaises(SystemExit):
            rg._case_dir("../x")
        with self.assertRaises(SystemExit):
            rg._repo_file("../x")

    def test_check_stages_case_replays(self):
        # check_stages.py 已删（073-A3.1 第 17 批）；改取 Python 侧仍在的案例验证回放器。
        self.assertEqual(rg.replay("fetch_entry_parse"), 0)


if __name__ == "__main__":
    unittest.main()
