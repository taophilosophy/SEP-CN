# -*- coding: utf-8 -*-
"""patch_codec 列式编解码往返测试。"""
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "specs", "053-en-template-audit", "bin"))

import patch_codec as C  # noqa: E402


def _payload(patches):
    return {"slug": "t", "generated_by": "test", "note": "n",
            "stats": {"n_patches": len(patches)}, "patches": patches}


class TestPatchCodec(unittest.TestCase):
    def setUp(self):
        self.entries = [" ", "\n", "<em>"]
        self.index = {s: i for i, s in enumerate(self.entries)}
        self.dsha = C.dict_sha256(self.entries)

    def _round(self, patches):
        packed = C.pack_pool(_payload(patches), self.index, self.dsha)
        return C.unpack_pool(packed, self.entries)["patches"]

    def test_alt_strict_alternation(self):
        p = {"u": 0, "len": 6, "sha": "a" * 16,
             "items": [["mk", " "], ["tx", 0, 2], ["mk", "\n"], ["tx", 2, 3]]}
        self.assertEqual(self._round([p])[0]["items"], p["items"])
        self.assertIn("alt", C.pack_pool(_payload([p]), self.index, self.dsha)["patches"][0])

    def test_seq_consecutive_mk(self):
        p = {"u": 10, "len": 6, "sha": "b" * 16,
             "items": [["mk", " "], ["mk", "\n"], ["tx", 0, 2], ["tx", 3, 1]]}
        out = C.pack_pool(_payload([p]), self.index, self.dsha)["patches"][0]
        self.assertIn("seq", out)
        self.assertEqual(C.unpack_u(out, self.entries), p["items"])

    def test_empty_items(self):
        p = {"u": 0, "len": 0, "sha": "c" * 16, "items": []}
        self.assertEqual(self._round([p])[0]["items"], [])

    def test_mr_passthrough(self):
        ps = [{"m": 5, "len": 2, "sha": "d" * 16, "after": "<p>\n"},
              {"r": 9, "len": 4, "sha": "e" * 16, "after": " x "}]
        self.assertEqual(self._round(ps), ps)

    def test_delta_across_gaps(self):
        p = {"u": 0, "len": 9, "sha": "f" * 16,
             "items": [["tx", 4, 2], ["mk", " "], ["tx", 40, 1], ["mk", " "], ["tx", 41, 3]]}
        self.assertEqual(self._round([p])[0]["items"], p["items"])

    def test_unknown_mk_raises(self):
        p = {"u": 0, "len": 1, "sha": "0" * 16, "items": [["mk", "not-in-dict"]]}
        with self.assertRaises(KeyError):
            C.pack_pool(_payload([p]), self.index, self.dsha)


if __name__ == "__main__":
    unittest.main()
