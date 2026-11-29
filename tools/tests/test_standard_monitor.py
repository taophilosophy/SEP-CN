# -*- coding: utf-8 -*-
"""标准状态监测表校验单测（064 T176）。"""
import copy
import json
import os
import sys
import tempfile
import unittest

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, REPO)

from tools import check_standard_monitor as csm  # noqa: E402


class StandardMonitorTest(unittest.TestCase):

    def test_live_table_is_complete(self):
        self.assertEqual(csm.check(), [])

    def test_missing_trigger_is_red(self):
        with open(csm.PATH, encoding="utf-8") as f:
            data = json.load(f)
        bad = copy.deepcopy(data)
        bad["items"][0]["trigger"] = ""
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False, encoding="utf-8") as f:
            json.dump(bad, f, ensure_ascii=False)
            path = f.name
        try:
            issues = csm.check(path)
            self.assertTrue(any("缺 trigger" in i for i in issues), issues)
        finally:
            os.unlink(path)


if __name__ == "__main__":
    unittest.main()
