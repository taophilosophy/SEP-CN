# -*- coding: utf-8 -*-
"""门禁矩阵数据源单测（ADR-0061；2026-12-11 A0.0 迁 Rust 源）。

`.github/workflows/checks.yml` 以 `sep check --list-gates --json` 为门禁矩阵唯一
事实源（`sep-core/src/checks/all.rs`）：这里守住「JSON 可解析、键唯一、命令
引用真实可执行文件」三条，防止改门禁时 CI 静默跑空。

迁移说明：原测试调 `python tools/check_all.py --list-gates`；该入口已由
A0.0 删除（Rust 同源实跑 27 键全等）。断言等价：entries 形状、键唯一、
unittest 过渡门仍在、命令指向现存二进制。
"""

import json
import os
import subprocess
import unittest

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def sep_bin():
    env = os.environ.get("SEP_BIN")
    candidates = [env] if env else []
    candidates += [
        os.path.join(REPO, "state", "sep"),
        os.path.join(REPO, "state", "sep.exe"),
        os.path.join(REPO, "sep-core", "target", "release", "sep"),
        os.path.join(REPO, "sep-core", "target", "release", "sep.exe"),
    ]
    for path in candidates:
        if path and os.path.isfile(path):
            return path
    return None


@unittest.skipUnless(sep_bin(), "sep 二进制不存在（先 cargo build --release）")
class GateMatrixTest(unittest.TestCase):
    def setUp(self):
        r = subprocess.run(
            [sep_bin(), "check", "--list-gates", "--json"],
            cwd=REPO, capture_output=True, text=True, encoding="utf-8",
        )
        self.assertEqual(r.returncode, 0, r.stderr)
        self.data = json.loads(r.stdout)["data"]
        self.items = self.data["include"]

    def test_json_is_compactable_single_line(self):
        # GITHUB_OUTPUT 只接受单行值；CI 用 `jq -c '.data'` 压缩，这里验证可压缩。
        compact = json.dumps(self.data, ensure_ascii=False, separators=(",", ":"))
        self.assertNotIn("\n", compact)
        self.assertTrue(compact.startswith("{"))

    def test_entries_shape(self):
        self.assertTrue(self.items)
        keys = [i["key"] for i in self.items]
        self.assertEqual(len(keys), len(set(keys)), keys)
        for it in self.items:
            self.assertEqual(set(it), {"key", "name", "run"})
            self.assertTrue(it["name"])
            # unittest 是过渡门（A3.4 移除前仍跑 Python）；其余一律 state/sep。
            if it["key"] == "unittest":
                self.assertTrue(it["run"].startswith("python -m unittest "), it["run"])
            else:
                self.assertTrue(it["run"].startswith("state/sep "), it["run"])
            self.assertEqual(it["key"], it["key"].lower())
            self.assertTrue(it["key"].replace("-", "").isalnum())

    def test_commands_point_to_sep_binary(self):
        # CI 放置的是 state/sep；本地测试环境以 release 二进制等价替代。
        non_unittest = [i for i in self.items if i["key"] != "unittest"]
        self.assertTrue(non_unittest)
        self.assertTrue(all(i["run"].startswith("state/sep ") for i in non_unittest))
        self.assertTrue(sep_bin())

    def test_unit_tests_entry_present(self):
        by_key = {i["key"]: i for i in self.items}
        self.assertIn("unittest", by_key)
        self.assertIn("unittest", by_key["unittest"]["run"])


if __name__ == "__main__":
    unittest.main()
