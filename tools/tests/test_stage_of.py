# -*- coding: utf-8 -*-
"""stage_of 派生视图单测（064 R0／063 D6 T102）。"""
import io
import os
import sys
import unittest
from contextlib import redirect_stderr, redirect_stdout
from unittest.mock import patch

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, REPO)

from tools import stage_of  # noqa: E402

REG = {
    "stages": [
        {"id": "1.1", "name": "源", "label": "source", "nodes": ["ex-04"]},
        {"id": "1.2", "name": "译", "label": "translate", "nodes": ["tr-02"]},
        {"id": "1.3.1", "name": "校", "label": "check", "nodes": ["tr-03"]},
        {"id": "9.9", "name": "预留", "label": "reserved", "status": "reserved", "nodes": ["zz"]},
    ],
    "state_stage_map": {"pending": "1.1", "tr-02_checked": "1.2"},
    "nodes": [{"identifier": "ex-04", "state": "pending"}, {"identifier": "tr-02"}],
}
PIPE = {"nodes": [
    {"id": "ex-04", "prev": None},
    {"id": "tr-02", "prev": "ex-04"},
    {"id": "tr-03", "prev": "tr-02"},
]}


class TestHelpers(unittest.TestCase):
    def test_stages_excludes_reserved(self):
        self.assertEqual([s["id"] for s in stage_of._stages(REG)], ["1.1", "1.2", "1.3.1"])

    def test_next_stage(self):
        self.assertEqual(stage_of._next_stage(REG, None), "1.3.1")
        self.assertEqual(stage_of._next_stage(REG, "1.1"), "1.2")
        self.assertEqual(stage_of._next_stage(REG, "1.3.1"), None)
        self.assertIsNone(stage_of._next_stage(REG, "9.9"))

    def test_stage_of_state(self):
        self.assertEqual(stage_of._stage_of_state(REG, "pending"), ("1.1", "state=pending"))
        self.assertEqual(stage_of._stage_of_state(REG, "unknown"), (None, "state=unknown"))

    def test_node_stage(self):
        self.assertEqual(stage_of._node_stage(REG, "tr-02")["id"], "1.2")
        self.assertEqual(stage_of._node_stage(REG, "zz")["id"], "9.9")
        self.assertIsNone(stage_of._node_stage(REG, "nope"))

    def test_nearest_predecessor_state(self):
        pred, state = stage_of._nearest_predecessor_state(REG, PIPE, "tr-03")
        self.assertEqual((pred, state), ("ex-04", "pending"))
        self.assertEqual(stage_of._nearest_predecessor_state(REG, PIPE, "ex-04"), (None, None))


class TestShow(unittest.TestCase):
    def test_show_slug_unknown(self):
        err = io.StringIO()
        with redirect_stderr(err):
            rc = stage_of.show_slug(REG, {}, "nope")
        self.assertEqual(rc, 2)
        self.assertIn("未知 slug", err.getvalue())

    def test_show_slug_known(self):
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = stage_of.show_slug(REG, {"x": {"state": "tr-02_checked"}}, "x")
        out = buf.getvalue()
        self.assertEqual(rc, 0)
        self.assertIn("stage: 1.2", out)
        self.assertIn("next: 1.3.1", out)

    def test_show_node_reserved(self):
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = stage_of.show_node(REG, "zz")
        self.assertEqual(rc, 0)
        self.assertIn("预留", buf.getvalue())

    def test_show_node_unknown(self):
        with redirect_stderr(io.StringIO()):
            self.assertEqual(stage_of.show_node(REG, "nope"), 2)

    def test_show_node_with_state(self):
        buf = io.StringIO()
        with patch.object(stage_of, "_load_pipe", return_value=PIPE), redirect_stdout(buf):
            rc = stage_of.show_node(REG, "ex-04")
        self.assertEqual(rc, 0)
        self.assertIn("derived_from: state=pending", buf.getvalue())

    def test_show_node_nearest_predecessor(self):
        buf = io.StringIO()
        with patch.object(stage_of, "_load_pipe", return_value=PIPE), redirect_stdout(buf):
            rc = stage_of.show_node(REG, "tr-03")
        self.assertEqual(rc, 0)
        self.assertIn("最近前驱 ex-04", buf.getvalue())

    def test_show_all_json(self):
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = stage_of.show_all(REG, {"a": {"state": "pending"}, "b": {"state": "x"}}, True)
        self.assertEqual(rc, 0)
        self.assertIn('"unmapped"', buf.getvalue())
        self.assertIn('"pending"', buf.getvalue())

    def test_main_help(self):
        with redirect_stdout(io.StringIO()):
            self.assertEqual(stage_of.main([]), 2)

    def test_main_node_real(self):
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = stage_of.main(["--node", "ex-04"])
        self.assertEqual(rc, 0)
        self.assertIn("stage:", buf.getvalue())

    def test_main_all_json_real(self):
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = stage_of.main(["--all", "--json"])
        self.assertEqual(rc, 0)
        self.assertIn('"total"', buf.getvalue())


if __name__ == "__main__":
    unittest.main()
