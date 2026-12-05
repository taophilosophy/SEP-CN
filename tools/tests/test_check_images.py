# -*- coding: utf-8 -*-
"""check_images 单测：悬空、大小写、外链口径、代码块豁免、镜像缺位跳过、镜像资产对账、中文基座。"""

import hashlib
import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from tools import check_images


class ScanTest(unittest.TestCase):
    def setUp(self):
        # S8707 sanitizer 以常量仓库根为基准；临时根须落在仓内 state/（已忽略）。
        state = os.path.join(check_images.ROOT, "state")
        os.makedirs(state, exist_ok=True)
        self._tmp = tempfile.TemporaryDirectory(dir=state)
        self.root = self._tmp.name

    def tearDown(self):
        self._tmp.cleanup()

    def write(self, rel, text):
        full = os.path.join(self.root, rel)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf-8", newline="") as f:
            f.write(text)

    def scan(self):
        buf = io.StringIO()
        with redirect_stdout(buf):
            code = check_images.main(["--root", self.root, "--out", os.path.join(self.root, "state", "r.md")])
        self.assertEqual(code, 0)
        return check_images.scan(self.root)

    def test_dangling_and_resolved(self):
        self.write("a/x.md", "![ok](../assets/x/ok.png)\n\n![bad](../assets/x/no.png)\n")
        self.write("assets/x/ok.png", "x")
        res = self.scan()
        self.assertEqual([r for _, r in res["dangling"]], ["../assets/x/no.png"])
        self.assertEqual(res["case"], [])

    def test_case_mismatch(self):
        self.write("a/x.md", "![f](../assets/x/Fig.PNG)\n")
        self.write("assets/x/fig.png", "x")
        res = self.scan()
        self.assertEqual(res["dangling"], [])
        self.assertEqual(res["case"][0][2], "assets/x/fig.png")

    def test_code_fence_and_inline_code_ignored(self):
        self.write("a/x.md", '`<img src="imageN.jpg">` 示例\n\n```\n![](../assets/x/imageN.jpg)\n```\n')
        res = self.scan()
        self.assertEqual(res["dangling"], [])

    def test_absolute_site_path_warn_only(self):
        """站点绝对路径（/...）单列告警，不计悬空、不拦门禁（2026-11-19 上游数据假阳性）。"""
        self.write(
            "specs/x/audit.md",
            "| 术语 | 依据 |\n| --- | --- |\n| x | termonline:<img src='/root/syzx/static/spz/a.png'/> |\n",
        )
        buf = io.StringIO()
        with redirect_stdout(buf):
            code = check_images.main(["--root", self.root, "--gate", "--out", os.path.join(self.root, "state", "r.md")])
        self.assertEqual(code, 0)
        res = check_images.scan(self.root)
        self.assertEqual(res["dangling"], [])
        self.assertEqual([r for _, r in res["absolute"]], ["/root/syzx/static/spz/a.png"])

    def test_external_image_reported_external_link_not(self):
        self.write("a/x.md", "![](https://example.org/a.png)\n\n[外部图片](https://example.org/b.jpg)\n")
        res = self.scan()
        self.assertEqual([r for _, r in res["remote"]], ["https://example.org/a.png"])

    def test_yuanwen_ref_skipped_when_mirror_absent(self):
        self.write("a/x.md", "![m](../en/assets/x/fig.png)\n")
        res = self.scan()
        self.assertEqual(res["dangling"], [])

    def test_yuanwen_ref_skipped_when_only_mirror_shell_present(self):
        # CI 检出含 yuanwen 的少量跟踪文件（目录在、assets 不在）——仍应跳过镜像引用
        self.write("a/x.md", "![m](../en/assets/x/fig.png)\n")
        self.write("en/README.md", "# 镜像\n")
        res = self.scan()
        self.assertEqual(res["dangling"], [])

    def test_mirror_asset_orphan(self):
        """en/assets 有而 html 无对应 → asset_orphan（ADR-0115）。"""
        self.write("en/assets/x/ok.png", "x")
        self.write("en/assets/x/extra.png", "x")
        self.write("html/x/ok.png", "x")
        res = self.scan()
        self.assertEqual([r for r, _ in res["asset_orphan"]], ["x/extra.png"])

    def test_mirror_asset_mismatch(self):
        """同名文件字节不一致 → asset_mismatch（ADR-0115）。"""
        self.write("en/assets/x/a.svg", "<svg/>\n")
        self.write("html/x/a.svg", "<svg> </svg>\n")
        res = self.scan()
        self.assertEqual([r for r, _ in res["asset_mismatch"]], ["x/a.svg"])

    def test_zh_base_bad(self):
        """中文图片引用旧基座 ../../assets/ → zh_base_bad（ADR-0115）。"""
        self.write("zh/a/x.md", "![图](../../assets/x/p.png)\n")
        self.write("en/assets/x/p.png", "x")
        self.write("html/x/p.png", "x")
        res = self.scan()
        self.assertEqual([r for _, r in res["zh_base_bad"]], ["../../assets/x/p.png"])

    def test_sha256_rejects_outside_root(self):
        """S8707：sha256 只接受仓库根常量内路径，仓外即拒绝（fail closed）。"""
        self.write("a.png", "x")
        inside = os.path.join(self.root, "a.png")
        self.assertEqual(check_images.sha256(inside, self.root), hashlib.sha256(b"x").hexdigest())
        outside = os.path.join(os.path.dirname(check_images.ROOT), "outside.png")
        with self.assertRaises(ValueError):
            check_images.sha256(outside, self.root)

    def test_out_rejects_outside_root(self):
        """S8707：--out 也钳制在仓库根常量内，仓外拒绝。"""
        outside = os.path.join(os.path.dirname(check_images.ROOT), "outside-report.md")
        with redirect_stdout(io.StringIO()):
            code = check_images.main(["--root", self.root, "--out", outside])
        self.assertEqual(code, 2)

    def test_image_as_link_target_resolves(self):
        """图片作链接目标（放大图）仍按引用解析，不报悬空。"""
        self.write("zh/a/x.md", "[![small](../../en/assets/x/small.gif)](../../en/assets/x/large.gif)\n")
        self.write("en/assets/x/small.gif", "x")
        self.write("en/assets/x/large.gif", "x")
        self.write("html/x/small.gif", "x")
        self.write("html/x/large.gif", "x")
        res = self.scan()
        self.assertEqual(res["dangling"], [])
        self.assertEqual(res["zh_base_bad"], [])


class GateTest(unittest.TestCase):
    """--gate 门禁模式：硬项（含镜像对账、中文基座）>0 退出 1。"""

    def setUp(self):
        state = os.path.join(check_images.ROOT, "state")
        os.makedirs(state, exist_ok=True)
        self._tmp = tempfile.TemporaryDirectory(dir=state)
        self.root = self._tmp.name

    def tearDown(self):
        self._tmp.cleanup()

    def write(self, rel, text):
        full = os.path.join(self.root, rel)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf-8", newline="") as f:
            f.write(text)

    def run_gate(self):
        out = os.path.join(self.root, "report.md")
        with redirect_stdout(io.StringIO()):
            return check_images.main(["--root", self.root, "--gate", "--out", out])

    def test_gate_fails_on_dangling(self):
        self.write("a/x.md", "![m](../assets/x/missing.png)\n")
        self.assertEqual(self.run_gate(), 1)

    def test_gate_passes_on_clean(self):
        self.write("a/x.md", "![m](../assets/x/ok.png)\n")
        self.write("assets/x/ok.png", "x")
        self.assertEqual(self.run_gate(), 0)

    def test_gate_fails_on_asset_orphan(self):
        self.write("en/assets/x/ok.png", "x")
        self.write("en/assets/x/extra.png", "x")
        self.write("html/x/ok.png", "x")
        self.assertEqual(self.run_gate(), 1)


if __name__ == "__main__":
    unittest.main()
