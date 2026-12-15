# -*- coding: utf-8 -*-
"""2026-11-28 安全审计回归：抓取白名单、包内路径包含、凭证脱敏。"""

import os
import sys
import tempfile
import unittest

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, REPO)

from tools.cnki_query import redact_secrets  # noqa: E402
from tools.common import contained_path  # noqa: E402

# 完全合成的测试 JWT：用户名与到期时间均与任何真实凭证无关。
JWT = (
    "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9."
    "eyJzdWIiOiJmaXh0dXJlLXVzZXIiLCJleHAiOjE2MDAwMDAwMDB9."
    "Zml4dHVyZS1zaWduYXR1cmUtbm90LXNlY3JldA"
)


class TestContainedPath(unittest.TestCase):
    def test_accepts_relative_inside(self):
        with tempfile.TemporaryDirectory() as d:
            p = contained_path(d, "images", "figure1.jpg")
            self.assertEqual(os.path.realpath(p), os.path.realpath(os.path.join(d, "images", "figure1.jpg")))

    def test_rejects_parent_escape(self):
        with tempfile.TemporaryDirectory() as d:
            for rel in ("../x", "a/../../x", os.path.join(d, "..", "x")):
                with self.assertRaises(ValueError):
                    contained_path(d, rel)

    def test_rejects_base_outside_root(self):
        with tempfile.TemporaryDirectory() as root, tempfile.TemporaryDirectory() as outside:
            with self.assertRaises(ValueError):
                contained_path(outside, "x", root=root)
            self.assertTrue(contained_path(os.path.join(root, "sub"), "x", root=root))


class TestRedactSecrets(unittest.TestCase):
    def test_redacts_bare_jwt(self):
        out = redact_secrets("操作失败：%s 非法" % JWT)
        self.assertNotIn(JWT, out)
        self.assertIn("[REDACTED-JWT]", out)

    def test_redacts_token_query(self):
        out = redact_secrets("...?token=opaque-not-a-jwt-123&x=1")
        self.assertNotIn("opaque-not-a-jwt-123", out)
        self.assertIn("[REDACTED]", out)

    def test_keeps_plain_text(self):
        text = "belief 在术语在线审定库有 3 条命中"
        self.assertEqual(redact_secrets(text), text)


if __name__ == "__main__":
    unittest.main()
