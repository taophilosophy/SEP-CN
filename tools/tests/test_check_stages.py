# -*- coding: utf-8 -*-
"""check_stages 判据登记表核对单测（ADR-0068：pipeline.json 判据唯一事实源）。"""

import copy
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, REPO)

from tools import naming_lib  # noqa: E402
from tools.check_stages import (  # noqa: E402
    _check_stage_track,
    _scan_stage_write_ban,
    check,
    load_pipeline,
)


class CheckStagesTest(unittest.TestCase):
    def test_pipeline_valid(self):
        """rules/pipeline.json 应全绿（S1 链闭合／S2 判据唯一／S3 强制集／S4 类型／S5 承载体）。"""
        pipe = load_pipeline()
        hits = check(pipe, stage_track=False)
        self.assertTrue(all(h["ok"] for h in hits), [h for h in hits if not h["ok"]])

    def test_carrier_axis_resolves(self):
        """axis 型判据（errata_check → check_pairs#errata-apply）应被解析为真实承载体。"""
        pipe = load_pipeline()
        self.assertIn("errata_check", pipe["criteria_carrier"])
        c = pipe["criteria_carrier"]["errata_check"]
        self.assertEqual(c["kind"], "axis")
        host = os.path.join(REPO, "tools", "%s.py" % c["of"])
        self.assertTrue(os.path.exists(host))
        with open(host, encoding="utf-8") as fh:
            self.assertIn(c["rule"], fh.read())

    def test_negative_dual_gate(self):
        """构造判据双硬拦，S2 应失败。"""
        pipe = load_pipeline()
        for n in pipe["nodes"]:
            if n["id"] == "tr-03":
                n["criteria"] = ["check_pairs", "check_style"]
        hits = check(pipe, stage_track=False)
        self.assertTrue(any(not h["ok"] and h["code"] == "S2" for h in hits))

    def test_negative_break_chain(self):
        """构造断链（双链首），S1 应失败。"""
        pipe = load_pipeline()
        for n in pipe["nodes"]:
            if n["id"] == "ex-03":
                n["prev"] = None
        hits = check(pipe, stage_track=False)
        self.assertTrue(any(not h["ok"] and h["code"] == "S1" for h in hits))

    def test_negative_dangling_carrier(self):
        """登记一个无同名工具、无承载体声明的判据，S5 应失败。

        动机：`errata_check`／`markdownlint`／`ci_all` 曾长期是这种形态——S2 只查
        "登记双向一致"，判据悬空也能全绿，故补 S5。
        """
        pipe = load_pipeline()
        target = next(n for n in pipe["nodes"] if n["id"] == "tr-03")
        target["criteria"] = ["nonexistent_tool"]
        pipe["criteria_owner"].pop("check_pairs", None)
        pipe["criteria_owner"]["nonexistent_tool"] = ["tr-03"]
        hits = check(pipe, stage_track=False)
        self.assertTrue(any(not h["ok"] and h["name"] == "判据承载体可解析" for h in hits))

    def test_negative_warn_carrier_on_hard_gate(self):
        """硬拦位判据若由告警级承载体承担，S5 应失败（声明硬拦、实际不拦）。"""
        pipe = load_pipeline()
        pipe["criteria_carrier"]["check_style"] = {"kind": "external", "config": ".nonexistent.jsonc", "level": "warn"}
        hits = check(pipe, stage_track=False)
        self.assertTrue(any(not h["ok"] and h["name"] == "硬拦判据不由告警级承载" for h in hits))

    def test_negative_axis_rule_missing(self):
        """axis 指向宿主内不存在的规则名，S5 应失败。"""
        pipe = load_pipeline()
        pipe["criteria_carrier"]["errata_check"] = {
            "kind": "axis",
            "of": "check_pairs",
            "rule": "no-such-rule",
            "level": "hard",
        }
        hits = check(pipe, stage_track=False)
        self.assertTrue(any(not h["ok"] and h["name"] == "判据承载体可解析" for h in hits))

    def test_object_class_declared_for_multi_criteria(self):
        """S6：多判据节点必须声明 object_class（ADR-0079 补记）。"""
        pipe = load_pipeline()
        for n in pipe["nodes"]:
            crit = [g for g in n.get("criteria", []) if g]
            if len(crit) > 1:
                self.assertTrue(n.get("object_class"), n["id"])

    def test_negative_merge_detected_by_s6(self):
        """把六轴判据塞进 rv-09（原 S3）而不改 object_class，S6 应失败（防静默归并）。"""
        pipe = load_pipeline()
        for n in pipe["nodes"]:
            if n["id"] == "rv-09":
                n["criteria"] = n["criteria"] + ["cite_audit", "logic_audit"]
        hits = check(pipe, stage_track=False)
        bad = [h for h in hits if h["code"] == "S6" and not h["ok"]]
        self.assertTrue(bad, hits)

    # ---- ST1–ST14 反例试金石（063 §3 第 3 项；064 T101）----

    def test_stage_track_valid(self):
        """现行 naming v2 + pipeline 应使 ST1–ST14 全绿。"""
        hits = _check_stage_track(load_pipeline(), naming_lib.load(), check_git=False)
        self.assertTrue(all(h["ok"] for h in hits), [h for h in hits if not h["ok"]])

    def test_st4_ex04_lodged_in_12_is_red(self):
        """反例 a：ex-04 归属改 1.2.4，ST4 必红。"""
        reg = copy.deepcopy(naming_lib.load())
        for s in reg["stages"]:
            if s["id"] == "1.3.3":
                s["nodes"] = []
            elif s["id"] == "1.2.4":
                s["nodes"] = ["ex-04"]
        hits = _check_stage_track(load_pipeline(), reg, check_git=False)
        self.assertTrue(any(not h["ok"] and h["code"] == "ST4" for h in hits), hits)

    def test_st3_tr03_in_24_is_red(self):
        """反例 b：tr-03 子节改 2.4（与 tr-04 撞号），ST3 必红。"""
        reg = copy.deepcopy(naming_lib.load())
        for s in reg["stages"]:
            if s["id"] == "2.3":
                s["nodes"] = []
            elif s["id"] == "2.4":
                s["nodes"] = ["tr-04", "tr-03"]
        hits = _check_stage_track(load_pipeline(), reg, check_git=False)
        self.assertTrue(any(not h["ok"] and h["code"] == "ST3" for h in hits), hits)

    def test_st8_stage_token_in_tasks_is_red(self):
        """反例 c：tasks 结构字段植入阶段号 1.2.3，ST8 写入禁令必红。"""
        with tempfile.TemporaryDirectory() as td:
            with Path(os.path.join(td, "t.json")).open("w", encoding="utf-8") as f:
                json.dump({"kind": "retranslate", "state": "1.2.3"}, f)
            bad = _scan_stage_write_ban(td, td)
            self.assertTrue(bad, "阶段号写入应被拦截")


if __name__ == "__main__":
    unittest.main()
