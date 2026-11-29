# -*- coding: utf-8 -*-
"""TBX 数据质量校验单测（064 T177）。"""
import os
import sys
import unittest
from unittest.mock import patch

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, REPO)

from tools import check_tbx_quality as cq  # noqa: E402
from tools import term_tbx  # noqa: E402


class TbxQualityTest(unittest.TestCase):

    def test_live_sample_is_clean(self):
        result = cq.check(os.path.join(REPO, "baseline", "termbase-sample.tbx"))
        self.assertIsNotNone(result)
        self.assertTrue(result["ok"], result)
        self.assertEqual(result["errors"], [])

    def test_missing_id_and_term_are_errors(self):
        bad = [{"id": "", "target": "", "status": "current", "source_ref": "", "date": "", "owner": ""}]
        with patch.object(term_tbx, "parse_tbx", return_value=bad), \
                patch("tools.check_tbx_quality.os.path.exists", return_value=True):
            result = cq.check("dummy.tbx")
        self.assertFalse(result["ok"])
        dims = {e["dimension"] for e in result["errors"]}
        self.assertIn("completeness", dims)

    def test_bad_status_and_date_are_errors(self):
        bad = [{"id": "x", "target": "甲", "status": "live", "source_ref": "s", "date": "2026/01/01", "owner": "o"}]
        with patch.object(term_tbx, "parse_tbx", return_value=bad), \
                patch("tools.check_tbx_quality.os.path.exists", return_value=True):
            result = cq.check("dummy.tbx")
        self.assertFalse(result["ok"])
        self.assertEqual({e["dimension"] for e in result["errors"]}, {"consistency"})


if __name__ == "__main__":
    unittest.main()
