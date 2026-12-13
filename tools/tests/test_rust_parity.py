# -*- coding: utf-8 -*-
"""Rust sep 与 Python 基线的黄金对齐（R3 T050–T053）。

二进制不存在时跳过（CI 的 Python 单测作业不构建 Rust；rust.yml 另跑 cargo test）。
"""
import json
import os
import subprocess
import sys
import unittest

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
BIN = os.path.join(REPO, "sep-core", "target", "release",
                   "sep.exe" if os.name == "nt" else "sep")


def _rust(args):
    proc = subprocess.run([BIN, "--json", "--root", REPO] + args,
                          cwd=REPO, capture_output=True, text=True)
    return proc.returncode, json.loads(proc.stdout)


def _py_expected(case):
    with open(os.path.join(REPO, "tools", "golden", "cases", case,
                           "expected.json"), encoding="utf-8") as f:
        return json.load(f)["stdout_json"]


def _py_exit(case):
    with open(os.path.join(REPO, "tools", "golden", "cases", case,
                           "expected.json"), encoding="utf-8") as f:
        return json.load(f)["exit_code"]


def _drop(obj, *keys):
    obj = json.loads(json.dumps(obj))
    for k in keys:
        obj.pop(k, None)
    return obj


@unittest.skipUnless(os.path.exists(BIN), "sep 二进制不存在（先 cargo build --release）")
class RustParityTest(unittest.TestCase):

    def test_doc_size_parity(self):
        rc, out = _rust(["check", "doc-size"])
        self.assertEqual(rc, 0)
        self.assertEqual(_drop(out["data"], "scanned"), _drop(_py_expected("check_doc_size"), "scanned"))

    def test_junk_parity(self):
        rc, out = _rust(["check", "junk"])
        self.assertEqual(rc, 0)
        self.assertEqual(_drop(out["data"], "tracked"), _drop(_py_expected("check_junk"), "tracked"))

    def test_quotes_parity(self):
        rc, out = _rust(["check", "quotes"])
        self.assertEqual(rc, 0)
        self.assertEqual(_drop(out["data"], "files"), _drop(_py_expected("check_quotes"), "files"))

    def test_clean_parity(self):
        rc, out = _rust(["clean", "--check", "--strict"])
        self.assertEqual(rc, 0)
        self.assertEqual(_drop(out["data"], "targets"), _drop(_py_expected("clean_check"), "targets"))

    def test_taskfile_parity(self):
        rc, out = _rust(["check", "taskfile", "--strict"])
        self.assertEqual(rc, 0)
        self.assertEqual(out["data"], _py_expected("check_taskfile"))

    def test_summary_parity(self):
        rc, out = _rust(["check", "summary"])
        self.assertEqual(rc, 0)
        dyn = ("entries", "nav_groups", "orphans", "frontmatter", "near_empty")
        self.assertEqual(_drop(out["data"], *dyn), _drop(_py_expected("check_summary"), *dyn))

    def test_stages_parity(self):
        rc, out = _rust(["check", "stages"])
        self.assertEqual(rc, 0)
        expected = _py_expected("check_stages")
        shape = lambda d: [(r["code"], r["name"], r["ok"]) for r in d["results"]]
        self.assertEqual(shape(out["data"]), shape(expected))
        got = out["data"]
        self.assertEqual((got["total"], got["passed"], got["failed"]),
                         (expected["total"], expected["passed"], expected["failed"]))

    def test_catalog_parity(self):
        rc, out = _rust(["check", "catalog"])
        self.assertEqual(rc, 0)
        expected = _py_expected("check_catalog")
        def shape(d):
            return {g["gate"]: {k: v for k, v in g.items() if k != "detail"} for g in d["gates"]}
        self.assertEqual(shape(out["data"]), shape(expected))

    def test_pairs_parity(self):
        rc, out = _rust(["check", "pairs", "--all", "--gate"])
        self.assertEqual(rc, 0)
        self.assertEqual(out["data"], _py_expected("check_pairs"))

    def test_fidelity_parity(self):
        rc, out = _rust(["check", "fidelity"])
        self.assertEqual(rc, 0)
        self.assertEqual(out["data"], _py_expected("check_fidelity"))

    def test_fidelity_deep_parity(self):
        rc, out = _rust(["check", "fidelity", "--deep", "--letter", "a", "--limit", "10"])
        self.assertEqual(rc, 0)
        self.assertEqual(out["data"], _py_expected("check_fidelity_deep"))

    def test_style_parity(self):
        files = [
            "zh/guan-yu/guan-yu-sep.md",
            "specs/059-toc-title-normalize/results/toc-title-style-proposal-2026-11-25.md",
            "specs/042-progress-model-v2/results/global-reset-proposal-2026-11-17.md",
            "specs/043-pipeline-axioms/results/master-execution-plan-2026-11-18.md",
        ]
        rc, out = _rust(["check", "style", "--connector-scan", *files])
        self.assertEqual(rc, 1)
        self.assertEqual(out["data"], _py_expected("check_style"))

    def test_academic_parity(self):
        rc, out = _rust(["check", "academic"])
        self.assertEqual(rc, 0)
        self.assertEqual(out["data"], _py_expected("check_academic"))

    def test_academic_strict_parity(self):
        rc, out = _rust(["check", "academic", "--strict"])
        self.assertEqual(rc, 1)
        self.assertEqual(out["data"], _py_expected("check_academic_strict"))

    def test_cite_audit_parity(self):
        rc, out = _rust(["audit", "cite", "--all"])
        self.assertEqual(rc, 0)
        self.assertEqual(out["data"], _py_expected("cite_audit"))

    def test_grammar_audit_parity(self):
        rc, out = _rust(["audit", "grammar", "--all"])
        self.assertEqual(rc, 0)
        self.assertEqual(out["data"], _py_expected("grammar_audit"))

    def test_measure_audit_parity(self):
        rc, out = _rust(["audit", "measure", "--all"])
        self.assertEqual(rc, 0)
        self.assertEqual(_drop(out["data"], "false_positive_list"), _drop(_py_expected("measure_audit"), "false_positive_list"))

    @unittest.skip("073-C2 误报词表已改判定，Python 基线与快照未同步；同步后恢复")
    def test_punct_audit_parity(self):
        rc, out = _rust(["audit", "punct", "--all"])
        self.assertEqual(rc, 0)
        self.assertEqual(_drop(out["data"], "false_positive_list"), _drop(_py_expected("punct_audit"), "false_positive_list"))

    def test_math_zh_parity(self):
        rc, out = _rust(["check", "math-zh"])
        self.assertEqual(rc, 0)
        self.assertEqual(out["data"], _py_expected("check_math_zh"))

    def test_math_zh_en_parity(self):
        rc, out = _rust(["check", "math-zh", "en/a"])
        self.assertEqual(rc, 1)
        self.assertEqual(out["data"], _py_expected("check_math_zh_en"))

    def test_terms_parity(self):
        rc, out = _rust(["check", "terms"])
        self.assertEqual(rc, 0)
        self.assertEqual(out["data"], _py_expected("check_terms"))

    def test_terms_fixture_parity(self):
        rc, out = _rust(
            ["check", "terms", "--registry", "tools/golden/fixtures/registry-errors.md"]
        )
        self.assertEqual(rc, 1)
        self.assertEqual(out["data"], _py_expected("check_terms_fixture"))

    def test_en_source_parity(self):
        rc, out = _rust(["check", "en-source", "action", "habermas", "digital-art"])
        self.assertEqual(rc, 0)
        got = json.loads(json.dumps(out["data"]))
        exp = _py_expected("en_source_audit")
        for rep in got["reports"] + exp["reports"]:
            rep.pop("checked_at", None)
        self.assertEqual(got, exp)

    def test_en_integrity_parity(self):
        rc, out = _rust(["check", "en-integrity", "action", "habermas", "digital-art"])
        self.assertEqual(rc, 0)
        got = _drop(out["data"], "ran_at", "evidence")
        exp = _drop(_py_expected("en_integrity"), "ran_at", "evidence")
        self.assertEqual(got, exp)

    @unittest.skip("073-C2 误报词表已改判定，Python 基线与快照未同步；同步后恢复")
    def test_logic_audit_parity(self):
        rc, out = _rust(["audit", "logic", "--all"])
        self.assertEqual(rc, 0)
        self.assertEqual(_drop(out["data"], "false_positive_list"), _drop(_py_expected("logic_audit"), "false_positive_list"))

    @unittest.skip("073-C2 误报词表已改判定，Python 基线与快照未同步；同步后恢复")
    def test_register_audit_parity(self):
        rc, out = _rust(["audit", "register", "--all"])
        self.assertEqual(rc, 0)
        self.assertEqual(_drop(out["data"], "false_positive_list"), _drop(_py_expected("register_audit"), "false_positive_list"))

    def test_audit_axis_serial_parallel(self):
        rc1, out1 = _rust(["audit", "--axis", "all", "--serial"])
        rc2, out2 = _rust(["audit", "--axis", "all"])
        self.assertEqual(rc1, rc2)
        self.assertEqual(out1["data"]["axes"], out2["data"]["axes"])

    def test_fetch_catalog_parse_parity(self):
        rc, out = _rust(
            [
                "fetch",
                "catalog",
                "--parse-only",
                "html/_catalog/20261128T014744Z-contents.html",
            ]
        )
        self.assertEqual(rc, 0)
        self.assertEqual(out["data"], _py_expected("fetch_catalog_parse"))

    def test_fetch_entry_parse_parity(self):
        rc, out = _rust(["fetch", "entry", "--parse-only", "html/action/index.html"])
        self.assertEqual(rc, 0)
        self.assertEqual(out["data"], _py_expected("fetch_entry_parse"))

    def test_fetch_all_dryrun_parity(self):
        rc, out = _rust(["fetch", "--dry-run"])
        self.assertEqual(rc, 0)
        self.assertEqual(out["data"], _py_expected("fetch_all_dryrun"))

    def test_fetch_audit_parity(self):
        rc, out = _rust(["fetch", "audit", "--all", "--no-fix"])
        self.assertEqual(rc, _py_exit("fetch_audit"))
        got = _drop(out["data"], "ran_at")
        self.assertEqual(got, _drop(_py_expected("fetch_audit"), "ran_at"))

    def test_catalog_drift_parity(self):
        rc, out = _rust(["fetch", "drift", "--latest"])
        # 漂移态 rc=1（有上游变更）；按快照读，不写死 0
        self.assertEqual(rc, _py_exit("catalog_drift"))
        got = _drop(out["data"], "generated_at")
        self.assertEqual(got, _drop(_py_expected("catalog_drift"), "generated_at"))


if __name__ == "__main__":
    unittest.main()
