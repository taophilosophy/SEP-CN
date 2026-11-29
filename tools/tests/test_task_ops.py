# -*- coding: utf-8 -*-
"""task_ops 状态机：禁止跳步、update 证据约束、clear gate 拒绝。"""

import os
import sys
import tempfile
import unittest

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, REPO)

from tools import (  # noqa: E402
    journal_lib,  # noqa: E402
    task_ops,  # noqa: E402
)
from tools.common import read_text, write_text  # noqa: E402


class TestTaskOps(unittest.TestCase):
    def setUp(self):
        self._dir = tempfile.TemporaryDirectory()
        self.old = task_ops.TASKS_DIR
        self.old_pin = task_ops._version_pin
        self.old_gate = task_ops._clear_gate
        self.old_audit = task_ops._audit_gate
        self.old_term = task_ops._term_gate
        self.old_src = task_ops._source_gate
        self.old_jdir = journal_lib.JOURNAL_DIR
        task_ops.TASKS_DIR = self._dir.name
        journal_lib.JOURNAL_DIR = os.path.join(self._dir.name, "journal")
        # 测试打桩：版本钉与基线 gate 注入，生产 gate 不变
        task_ops._version_pin = lambda slug: {
            "pubinfo_date": "Aug 9, 2026",
            "archive_edition": "Fall 2026",
            "sha256": "0" * 64,
        }
        task_ops._clear_gate = lambda slug: None
        task_ops._audit_gate = lambda zh_doc: None
        task_ops._term_gate = lambda zh_doc: None
        task_ops._source_gate = lambda slug: None
        self.old_axis = task_ops._axis_gate
        task_ops._axis_gate = lambda step, zh_doc: None

    def tearDown(self):
        task_ops.TASKS_DIR = self.old
        journal_lib.JOURNAL_DIR = self.old_jdir
        task_ops._version_pin = self.old_pin
        task_ops._clear_gate = self.old_gate
        task_ops._audit_gate = self.old_audit
        task_ops._term_gate = self.old_term
        task_ops._source_gate = self.old_src
        task_ops._axis_gate = self.old_axis
        self._dir.cleanup()

    def _qchain(self, slug, actor="t"):
        for st in ("q1", "q2", "q3", "q4", "q5", "q6"):
            task_ops.advance(slug, st, actor=actor, evidence="六轴凭证")

    def _md(self, name, body="# 测试标题\n\n旧正文。\n"):
        p = os.path.join(self._dir.name, name)
        write_text(p, body)
        return p

    def _competence(self, slug, *actors):
        for a in actors:
            task_ops.set_competence(slug, a, "测试资格", "测试经验", "测试哲学", "测试培训")

    def _review(self, slug, translator="t", first="rev1", second="rev2"):
        self._competence(slug, first, second, "rev3")
        task_ops.advance(slug, "s3", actor=translator, evidence="e")
        task_ops.advance(slug, "r1", actor=first, evidence="e")
        task_ops.advance(slug, "r2", actor=second, evidence="e")

    def _ready_s3(self, slug, md_name, translator="t"):
        task_ops.create(slug, "retranslate", zh_doc=self._md(md_name))
        task_ops.clear(slug)
        for step in ("s0", "draft", "s1", "s2"):
            task_ops.advance(slug, step, actor=translator, evidence="e")
        task_ops.advance(slug, "s24", actor=translator, evidence="e")
        task_ops.advance(slug, "audit", actor=translator, evidence="e；冷置回读＋密度统计")
        self._qchain(slug, actor=translator)
        task_ops.advance(slug, "s3", actor=translator, evidence="e")

    def test_skip_step_rejected(self):
        task_ops.create("test-a", "retranslate", zh_doc=self._md("a.md"))
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-a", "s2", actor="t", evidence="e")  # 未 clear/draft/s1

    def test_advance_happy_path(self):
        task_ops.create("test-b", "retranslate", zh_doc=self._md("b.md"))
        task_ops.clear("test-b")
        t = task_ops.advance("test-b", "s0", actor="t", evidence="源审计记录")
        self.assertEqual(t["state"], "ex-04_checked")
        task_ops.advance("test-b", "draft", actor="t", evidence="e")
        t = task_ops.advance("test-b", "s1", actor="t", evidence="对照记录")
        self.assertEqual(t["state"], "tr-03_checked")

    def test_draft_requires_s0(self):
        # 源审计前置（ADR-0052）：cleared → draft 跳过 s0 即拒
        task_ops.create("test-s0a", "retranslate", zh_doc=self._md("s0a.md"))
        task_ops.clear("test-s0a")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-s0a", "draft", actor="t", evidence="e")
        t = task_ops.advance("test-s0a", "s0", actor="t", evidence="源审计记录")
        self.assertEqual(t["state"], "ex-04_checked")

    def test_s3_requires_s0_history(self):
        # 进三校前必须有 s0 记录（ADR-0052 决策 5）：在途件补课后才放行。
        # 直接构造 ADR-0052 之前的 legacy 任务 JSON（state=s2.5_checked、无 s0 步），
        # 新状态机下已无法经 advance 走出这种流程。
        task_ops.create("test-s0b", "retranslate", zh_doc=self._md("s0b.md"))
        t = task_ops.load_task("test-s0b")
        t["state"] = "rv-02_checked"
        t["steps"] = [
            {"step": st, "status": "ok", "actor": "t", "at": "2026-11-01T00:00:00Z", "evidence": "e"}
            for st in ("clear", "draft", "s1", "s2", "s24", "s25")
        ]
        task_ops.save_task(t)
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-s0b", "s3", actor="t", evidence="e")
        t = task_ops.source_audit("test-s0b", actor="t", evidence="specs/036 补课凭证")
        self.assertEqual(t["state"], "rv-02_checked")  # 补课不迁移状态
        self.assertEqual(sum(1 for s in t["steps"] if s["step"] in ("s0", "ex-04")), 1)
        self._qchain("test-s0b")
        t = task_ops.advance("test-s0b", "s3", actor="t", evidence="e")
        self.assertEqual(t["state"], "rv-09_checked")

    def test_source_audit_makeup_rules(self):
        # 补课子命令边界：pending/cleared 走正常 advance；重复补课拒
        task_ops.create("test-s0c", "retranslate", zh_doc=self._md("s0c.md"))
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.source_audit("test-s0c", actor="t", evidence="e")  # pending
        task_ops.clear("test-s0c")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.source_audit("test-s0c", actor="t", evidence="e")  # cleared
        task_ops.advance("test-s0c", "s0", actor="t", evidence="源审计记录")
        task_ops.advance("test-s0c", "draft", actor="t", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.source_audit("test-s0c", actor="t", evidence="e")  # 已有 s0

    def test_clear_keeps_h1_only(self):
        md = self._md("c.md")
        task_ops.create("test-c", "retranslate", zh_doc=md)
        task_ops.clear("test-c")
        self.assertEqual(read_text(md), "# 测试标题\n")
        t = task_ops.load_task("test-c")
        self.assertEqual(t["state"], "cleared")

    def test_reopen_then_clear(self):
        # done → reopen（旧 steps 保留）→ clear 置空，回重译队列（ADR-0033）
        md = self._md("r.md", "# 测试标题\n\n旧译文。\n")
        task_ops.create("test-r", "retranslate", zh_doc=md)
        task_ops.clear("test-r")
        for step in ("s0", "draft", "s1", "s2"):
            task_ops.advance("test-r", step, actor="t", evidence="e")
        task_ops.advance("test-r", "s24", actor="t", evidence="e")
        task_ops.advance("test-r", "audit", actor="t", evidence="e；冷置回读＋密度统计")
        self._qchain("test-r")
        self._review("test-r")
        task_ops.advance(
            "test-r", "r3", actor="rev3", evidence="冷置重读", mandate="用户 2026-11-15 指定本会话终审（ADR-0054）"
        )  # 单会话形态留痕
        task_ops.advance("test-r", "done", actor="t", evidence="e")
        with self.assertRaises(task_ops.UsageError):
            task_ops.reopen("test-r", "", "t")  # 原因必填
        t = task_ops.reopen("test-r", "语体不合规：正文文言", "t")
        self.assertEqual(t["state"], "pending")
        self.assertEqual(t["steps"][-1]["step"], "reopen")
        self.assertEqual(sum(1 for s in t["steps"] if s["step"] == "done"), 1)  # 旧步骤留史
        t = task_ops.clear("test-r")
        self.assertEqual(t["state"], "cleared")
        self.assertEqual(read_text(md), "# 测试标题\n")

    def test_create_rejects_update(self):
        # ADR-0068 W5：update 死序列删除，create 拒绝非 retranslate
        with self.assertRaises(task_ops.UsageError):
            task_ops.create("test-upd", "update", zh_doc=self._md("u.md"))

    def test_journal_double_write_consistency(self):
        # ADR-0068 W3 双写：完整流程推进后，journal 的 pass 节点序列与推进一致
        task_ops.create("test-jw", "retranslate", zh_doc=self._md("jw.md"))
        task_ops.clear("test-jw")
        for step in ("s0", "draft", "s1", "s2", "s24", "audit"):
            ev = "e；冷置回读＋密度统计" if step == "audit" else "e"
            task_ops.advance("test-jw", step, actor="t", evidence=ev)
        self._qchain("test-jw")
        self._review("test-jw")
        events = journal_lib.read_events("test-jw")
        pass_nodes = [e["node"] for e in events if e["type"] == "pass"]
        self.assertEqual(
            pass_nodes,
            [
                "ex-04",
                "tr-02",
                "tr-03",
                "tr-04",
                "rv-01",
                "rv-02",
                "rv-03",
                "rv-04",
                "rv-05",
                "rv-06",
                "rv-07",
                "rv-08",
                "rv-09",
                "sg-01",
                "sg-02",
            ],
        )
        # state 与最后 pass 节点一致（r2 → R2 → r2_reviewed）
        t = task_ops.load_task("test-jw")
        self.assertEqual(t["state"], "sg-02_checked")

    def test_clear_gate_rejected_without_baseline(self):
        # 还原真 gate：仓库基线无此词条 → 必须拒绝（宪法附加约束）
        task_ops._clear_gate = self.old_gate
        task_ops.create("test-no-baseline-xyz", "retranslate", zh_doc=self._md("x.md"))
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.clear("test-no-baseline-xyz")

    def test_done_requires_r3(self):
        # done 不得绕过 r3（2026-11-10 修 done 分支缺前置校验，实测重复 done 由并发撞出）
        task_ops.create("test-e", "retranslate", zh_doc=self._md("e.md"))
        task_ops.clear("test-e")
        for step in ("s0", "draft", "s1", "s2"):
            task_ops.advance("test-e", step, actor="t", evidence="e")
        task_ops.advance("test-e", "s24", actor="t", evidence="e")
        task_ops.advance("test-e", "audit", actor="t", evidence="e；冷置回读＋密度统计")
        self._qchain("test-e")
        self._competence("test-e", "rev1", "rev2", "rev3")
        task_ops.advance("test-e", "s3", actor="t", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-e", "done", actor="t", evidence="跳步收口")
        task_ops.advance("test-e", "r1", actor="rev1", evidence="e")
        task_ops.advance("test-e", "r2", actor="rev2", evidence="e")
        t = task_ops.advance(
            "test-e", "r3", actor="rev3", evidence="冷置重读", mandate="用户 2026-11-15 指定本会话终审（ADR-0054）"
        )
        t = task_ops.advance("test-e", "done", actor="t", evidence="e")
        self.assertEqual(t["state"], "done")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-e", "done", actor="t", evidence="重复收口")

    def test_r3_requires_user_mandate(self):
        # 终审会话用户指定硬门（ADR-0054）：无 --mandate 拒绝，条目停 r2_reviewed
        task_ops.create("test-m", "retranslate", zh_doc=self._md("m.md"))
        task_ops.clear("test-m")
        for step in ("s0", "draft", "s1", "s2"):
            task_ops.advance("test-m", step, actor="t", evidence="e")
        task_ops.advance("test-m", "s24", actor="t", evidence="e")
        task_ops.advance("test-m", "audit", actor="t", evidence="e；冷置回读＋密度统计")
        self._qchain("test-m")
        self._review("test-m")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-m", "r3", actor="rev3", evidence="自作主张终审")
        self.assertEqual(task_ops.load_task("test-m")["state"], "sg-02_checked")
        t = task_ops.advance(
            "test-m", "r3", actor="rev3", evidence="冷置重读", mandate="用户 2026-11-15 指定本会话终审（ADR-0054）"
        )
        self.assertEqual(t["state"], "sg-03_checked")
        self.assertEqual(t["steps"][-1].get("mandate"), "用户 2026-11-15 指定本会话终审（ADR-0054）")

    def test_r3_independence_same_actor_always_rejected(self):
        # 终审分离硬门（ADR-0084 D1=C）：同一 actor 即使记明冷置也拒绝
        task_ops.create("test-i1", "retranslate", zh_doc=self._md("i1.md"))
        task_ops.clear("test-i1")
        for step in ("s0", "draft", "s1", "s2"):
            task_ops.advance("test-i1", step, actor="t", evidence="e")
        task_ops.advance("test-i1", "s24", actor="t", evidence="e")
        task_ops.advance("test-i1", "audit", actor="t", evidence="e；冷置回读＋密度统计")
        self._qchain("test-i1")
        self._review("test-i1")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance(
                "test-i1",
                "r3",
                actor="t",
                evidence="冷置：先做其他任务后回读",
                mandate="用户 2026-11-15 指定本会话终审（ADR-0054）",
            )
        t = task_ops.advance(
            "test-i1", "r3", actor="rev3", evidence="e", mandate="用户 2026-11-15 指定本会话终审（ADR-0054）"
        )
        self.assertEqual(t["state"], "sg-03_checked")

    def test_r3_rejects_actor_who_did_first_review(self):
        # 初审 actor 不得签发终审（三审任何两环节不得同一人）
        task_ops.create("test-i3", "retranslate", zh_doc=self._md("i3.md"))
        task_ops.clear("test-i3")
        for step in ("s0", "draft", "s1", "s2"):
            task_ops.advance("test-i3", step, actor="w", evidence="e")
        task_ops.advance("test-i3", "s24", actor="w", evidence="e")
        task_ops.advance("test-i3", "audit", actor="w", evidence="e；冷置回读＋密度统计")
        self._qchain("test-i3", actor="w")
        self._competence("test-i3", "rev1", "rev2", "rev3")
        task_ops.advance("test-i3", "s3", actor="w", evidence="e")
        task_ops.advance("test-i3", "r1", actor="rev1", evidence="e")
        task_ops.advance("test-i3", "r2", actor="rev2", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance(
                "test-i3", "r3", actor="rev1", evidence="e", mandate="用户 2026-11-15 指定本会话终审（ADR-0054）"
            )
        t = task_ops.advance(
            "test-i3", "r3", actor="rev3", evidence="e", mandate="用户 2026-11-15 指定本会话终审（ADR-0054）"
        )
        self.assertEqual(t["state"], "sg-03_checked")

    def test_llm_pe_requires_fields_and_evidence(self):
        # 译后编辑定位（ADR-0084 D2=B；ISO 18587／GB/T 40036）
        with self.assertRaises(task_ops.UsageError):
            task_ops.create(
                "test-pe0", "retranslate", zh_doc=self._md("pe0.md"), translation_mode="llm-pe"
            )  # 缺 pe_system
        task_ops.create(
            "test-pe",
            "retranslate",
            zh_doc=self._md("pe.md"),
            translation_mode="llm-pe",
            pe_system="test-engine 1.0",
            pe_level="full",
        )
        task_ops.clear("test-pe")
        task_ops.advance("test-pe", "s0", actor="t", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-pe", "draft", actor="t", evidence="直接成稿")
        t = task_ops.advance("test-pe", "draft", actor="t", evidence="译后编辑：全文 PE 复核；引擎 test-engine 1.0")
        self.assertEqual(t["state"], "tr-02_checked")

    def test_llm_pe_light_requires_basis(self):
        task_ops.create(
            "test-pe2",
            "retranslate",
            zh_doc=self._md("pe2.md"),
            translation_mode="llm-pe",
            pe_level="light",
            pe_system="test-engine 1.0",
        )
        task_ops.clear("test-pe2")
        task_ops.advance("test-pe2", "s0", actor="t", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-pe2", "draft", actor="t", evidence="PE 轻编辑")

    def test_project_spec_defaults_written(self):
        # 项目规格（ISO 11669:2024；ADR-0086）：建账即写六项
        t = task_ops.create("test-ps1", "retranslate", zh_doc=self._md("ps1.md"))
        for k in task_ops.PROJECT_SPEC_FIELDS:
            self.assertTrue(t["project_spec"][k])

    def test_project_spec_missing_blocks_tr02(self):
        task_ops.create("test-ps2", "retranslate", zh_doc=self._md("ps2.md"))
        t = task_ops.load_task("test-ps2")
        t.pop("project_spec")
        task_ops.save_task(t)
        task_ops.clear("test-ps2")
        task_ops.advance("test-ps2", "s0", actor="t", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-ps2", "draft", actor="t", evidence="e")

    def test_project_spec_cli_passthrough(self):
        rc = task_ops.main(
            [
                "create",
                "test-ps6",
                "--kind",
                "retranslate",
                "--zh-doc",
                self._md("ps6.md"),
                "--spec-purpose",
                "命令行覆盖用途",
            ]
        )
        self.assertEqual(rc, 0)
        t = task_ops.load_task("test-ps6")
        self.assertEqual(t["project_spec"]["purpose"], "命令行覆盖用途")
        self.assertTrue(t["project_spec"]["audience"])

    def test_project_spec_override_and_validation(self):
        t = task_ops.create("test-ps3", "retranslate", zh_doc=self._md("ps3.md"), project_spec={"audience": "测试受众"})
        self.assertEqual(t["project_spec"]["audience"], "测试受众")
        with self.assertRaises(task_ops.UsageError):
            task_ops.create("test-ps4", "retranslate", zh_doc=self._md("ps4.md"), project_spec={"bogus": "x"})
        with self.assertRaises(task_ops.UsageError):
            task_ops.create("test-ps5", "retranslate", zh_doc=self._md("ps5.md"), project_spec={"purpose": "  "})

    def test_project_spec_three_categories(self):
        t = task_ops.create("test-ps7", "retranslate", zh_doc=self._md("ps7.md"))
        flat = [k for keys in task_ops.PROJECT_SPEC_SCHEMA.values() for k in keys]
        self.assertEqual(set(flat), set(task_ops.PROJECT_SPEC_FIELDS))
        for cat, keys in task_ops.PROJECT_SPEC_SCHEMA.items():
            for k in keys:
                self.assertIn(k, t["project_spec"], cat)
                self.assertTrue(str(t["project_spec"][k]).strip())

    def test_project_spec_critical_fields_block_tr02(self):
        for field in task_ops.PROJECT_SPEC_REQUIRED:
            slug = "test-ps-" + field
            task_ops.create(slug, "retranslate", zh_doc=self._md(slug + ".md"))
            t = task_ops.load_task(slug)
            t["project_spec"].pop(field)
            task_ops.save_task(t)
            task_ops.clear(slug)
            task_ops.advance(slug, "s0", actor="t", evidence="e")
            with self.assertRaises(task_ops.PreconditionError):
                task_ops.advance(slug, "draft", actor="t", evidence="e")

    def test_project_spec_enum_validation(self):
        task_ops.create("test-ps8", "retranslate", zh_doc=self._md("ps8.md"))
        t = task_ops.load_task("test-ps8")
        t["project_spec"]["risk_level"] = "X"
        task_ops.save_task(t)
        task_ops.clear("test-ps8")
        task_ops.advance("test-ps8", "s0", actor="t", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-ps8", "draft", actor="t", evidence="e")
        with self.assertRaises(task_ops.UsageError):
            task_ops.create(
                "test-ps9",
                "retranslate",
                zh_doc=self._md("ps9.md"),
                translation_mode="llm-pe",
                pe_system="test 1.0",
                pe_level="full",
                project_spec={"pe_level": "light"},
            )

    def test_competence_required_for_reviews(self):
        self._ready_s3("test-c1", "c1.md")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-c1", "r1", actor="rev1", evidence="e")
        task_ops.set_competence("test-c1", "rev1", "q", "e", "d", "t")
        task_ops.advance("test-c1", "r1", actor="rev1", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-c1", "r2", actor="rev2", evidence="e")
        task_ops.set_competence("test-c1", "rev2", "q", "e", "d", "t")
        task_ops.advance("test-c1", "r2", actor="rev2", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-c1", "r3", actor="rev3", evidence="e", mandate="用户指定终审")
        task_ops.set_competence("test-c1", "rev3", "q", "e", "d", "t")
        t = task_ops.advance("test-c1", "r3", actor="rev3", evidence="e", mandate="用户指定终审")
        self.assertEqual(t["state"], "sg-03_checked")

    def test_review_independence_same_actor_rejected(self):
        self._ready_s3("test-c2", "c2.md")
        self._competence("test-c2", "rev1", "rev2", "rev3")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-c2", "r1", actor="t", evidence="冷置回读")
        task_ops.advance("test-c2", "r1", actor="rev1", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-c2", "r2", actor="rev1", evidence="e")
        task_ops.advance("test-c2", "r2", actor="rev2", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-c2", "r3", actor="rev2", evidence="e", mandate="用户指定终审")
        t = task_ops.advance("test-c2", "r3", actor="rev3", evidence="e", mandate="用户指定终审")
        self.assertEqual(t["state"], "sg-03_checked")

    def test_review_independence_uses_latest_redo_actor(self):
        # 重做场景：旧 sg-01 步已被新 sg-01 步取代，复审独立性须按最新 actor 判
        self._ready_s3("test-i4", "i4.md")
        self._competence("test-i4", "rev1", "rev2", "rev3")
        task_ops.advance("test-i4", "r1", actor="rev1", evidence="旧初审")
        t = task_ops.load_task("test-i4")
        t["steps"].append(
            {
                "step": "sg-01",
                "status": "ok",
                "actor": "rev2",
                "at": "2026-11-29T00:00:00Z",
                "evidence": "全量重审（取代旧步）",
            }
        )
        task_ops.save_task(t)
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-i4", "r2", actor="rev2", evidence="e")
        t = task_ops.advance("test-i4", "r2", actor="rev3", evidence="e")
        self.assertEqual(t["state"], "sg-02_checked")

    def test_competence_cli_passthrough(self):
        task_ops.create("test-c3", "retranslate", zh_doc=self._md("c3.md"))
        rc = task_ops.main(
            [
                "competence",
                "test-c3",
                "--actor",
                "revX",
                "--qualification",
                "q",
                "--experience",
                "e",
                "--domain",
                "d",
                "--training",
                "t",
            ]
        )
        self.assertEqual(rc, 0)
        rec = task_ops.load_task("test-c3")["competences"]["revX"]
        self.assertEqual(rec["domain"], "d")
        with self.assertRaises(task_ops.UsageError):
            task_ops.set_competence("test-c3", "revY", "q", "", "d", "t")

    def test_r3_independence_cross_actor_passes(self):
        # 评审线交叉（specs/005 §6）：r3 由初译以外 actor 执行即满足，无需冷置记明
        task_ops.create("test-i2", "retranslate", zh_doc=self._md("i2.md"))
        task_ops.clear("test-i2")
        for step in ("s0", "draft", "s1", "s2"):
            task_ops.advance("test-i2", step, actor="w", evidence="e")
        task_ops.advance("test-i2", "s24", actor="w", evidence="e")
        task_ops.advance("test-i2", "audit", actor="w", evidence="e；冷置回读＋密度统计")
        self._qchain("test-i2", actor="w")
        self._review("test-i2", translator="w")
        t = task_ops.advance(
            "test-i2", "r3", actor="rev3", evidence="e", mandate="用户 2026-11-15 指定本会话终审（ADR-0054）"
        )
        self.assertEqual(t["state"], "sg-03_checked")

    def test_advance_requires_actor_and_evidence(self):
        # actor/evidence 非空机检（FR-017；brouwer draft actor='?' 同类缺口防再犯）
        task_ops.create("test-f", "retranslate", zh_doc=self._md("f.md"))
        task_ops.clear("test-f")
        with self.assertRaises(task_ops.UsageError):
            task_ops.advance("test-f", "draft", actor="", evidence="e")
        with self.assertRaises(task_ops.UsageError):
            task_ops.advance("test-f", "draft", actor="t", evidence="")

    def test_block_unblock(self):
        task_ops.create("test-d", "retranslate", zh_doc=self._md("d.md"))
        task_ops.block("test-d", "等待术语裁定")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.clear("test-d")
        t = task_ops.advance("test-d", None, actor="t", evidence="裁定完成", unblock=True)
        self.assertEqual(t["blockers"], [])
        task_ops.clear("test-d")
        task_ops.advance("test-d", "s0", actor="t", evidence="e")
        t2 = task_ops.advance("test-d", "draft", actor="t", evidence="e")
        self.assertEqual(t2["state"], "tr-02_checked")

    def test_audit_step_required_before_s3(self):
        # 审计已译环节（ADR-0040）：s2_checked → s3 跳过 audited 即拒
        task_ops.create("test-a1", "retranslate", zh_doc=self._md("a1.md"))
        task_ops.clear("test-a1")
        for step in ("s0", "draft", "s1", "s2"):
            task_ops.advance("test-a1", step, actor="t", evidence="e")
        task_ops.advance("test-a1", "s24", actor="t", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-a1", "s3", actor="t", evidence="跳过审计")
        t = task_ops.advance("test-a1", "audit", actor="t", evidence="三向比对记录；单会话冷置回读＋密度统计")
        self.assertEqual(t["state"], "rv-02_checked")
        self._qchain("test-a1")
        t = task_ops.advance("test-a1", "s3", actor="t", evidence="e")
        self.assertEqual(t["state"], "rv-09_checked")

    def test_audit_gate_blocks_bare_dollar(self):
        # audited 挂钩：check_math_zh 默认档硬错误（裸 $）拦下审计（ADR-0040）
        task_ops._audit_gate = self.old_audit  # 还原真 gate
        bad_body = "# 测试标题\n\n值 $x 未配对。\n"
        bad = self._md("g-bad.md", bad_body)
        task_ops.create("test-g1", "retranslate", zh_doc=bad)
        task_ops.clear("test-g1")
        write_text(bad, bad_body)  # clear 置空后写回，模拟 draft 成稿含裸 $
        for step in ("s0", "draft", "s1", "s2"):
            task_ops.advance("test-g1", step, actor="t", evidence="e")
        task_ops.advance("test-g1", "s24", actor="t", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-g1", "audit", actor="t", evidence="三向比对记录")
        good_body = "# 测试标题\n\n值 $x$ 配对完好。\n"
        good = self._md("g-good.md", good_body)
        task_ops.create("test-g2", "retranslate", zh_doc=good)
        task_ops.clear("test-g2")
        write_text(good, good_body)
        for step in ("s0", "draft", "s1", "s2"):
            task_ops.advance("test-g2", step, actor="t", evidence="e")
        task_ops.advance("test-g2", "s24", actor="t", evidence="e")
        t = task_ops.advance("test-g2", "audit", actor="t", evidence="三向比对记录；冷置回读＋密度统计")
        self.assertEqual(t["state"], "rv-02_checked")

    def test_audit_independence_same_actor_requires_compensation(self):
        # 审计独立性机检（rules/04 同源盲区对冲、specs/027 FR-001）：
        # audit 与初译 actor 全同时，evidence 须记明冷置或密度统计补偿
        task_ops.create("test-n1", "retranslate", zh_doc=self._md("n1.md"))
        task_ops.clear("test-n1")
        for step in ("s0", "draft", "s1", "s2"):
            task_ops.advance("test-n1", step, actor="t", evidence="e")
        task_ops.advance("test-n1", "s24", actor="t", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("test-n1", "audit", actor="t", evidence="三向比对记录")
        t = task_ops.advance("test-n1", "audit", actor="rev", evidence="三向比对记录")
        self.assertEqual(t["state"], "rv-02_checked")

    def test_reopen_upstream_sync_from_s25(self):
        # R3（ADR-0051）：在途 s2.5_checked 遇上游实质修订——无 flag 拒绝（禁跳步），
        # --upstream-sync 显式绕过打回 pending，step 留 bypass 标记
        md = self._md("u.md", "# 测试标题\n\n旧译文。\n")
        task_ops.create("test-u2", "retranslate", zh_doc=md)
        task_ops.clear("test-u2")
        for step in ("s0", "draft", "s1", "s2"):
            task_ops.advance("test-u2", step, actor="t", evidence="e")
        task_ops.advance("test-u2", "s24", actor="t", evidence="e")
        t = task_ops.advance("test-u2", "audit", actor="rev", evidence="e")
        self.assertEqual(t["state"], "rv-02_checked")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.reopen("test-u2", "上游修订", actor="t")
        t = task_ops.reopen("test-u2", "上游实质修订，compare/u.json 在案", actor="t", upstream_sync=True)
        self.assertEqual(t["state"], "pending")
        self.assertTrue(any(st.get("bypass", "").startswith("upstream-sync") for st in t["steps"]))

    def test_reopen_upstream_sync_rejects_done_and_blocked(self):
        # blocked 即使带 flag 也拒（先 --unblock）；done 走默认 R1/R2 语义（flag 不适用）
        md = self._md("u3.md", "# 测试标题\n\n旧译文。\n")
        task_ops.create("test-u3", "retranslate", zh_doc=md)
        task_ops.clear("test-u3")
        task_ops.advance("test-u3", "s0", actor="t", evidence="e")
        task_ops.advance("test-u3", "draft", actor="t", evidence="e")
        task_ops.block("test-u3", "挂起核查")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.reopen("test-u3", "上游修订", actor="t", upstream_sync=True)
        # done 件：flag 不适用（done 走默认 R1/R2），默认 reopen 照常
        md2 = self._md("u4.md", "# 测试标题\n\n旧译文。\n")
        task_ops.create("test-u4", "retranslate", zh_doc=md2)
        task_ops.clear("test-u4")
        for step in ("s0", "draft", "s1", "s2"):
            task_ops.advance("test-u4", step, actor="t", evidence="e")
        task_ops.advance("test-u4", "s24", actor="t", evidence="e")
        task_ops.advance("test-u4", "audit", actor="rev", evidence="e")
        self._qchain("test-u4", actor="rev")
        self._review("test-u4")
        task_ops.advance(
            "test-u4", "r3", actor="rev3", evidence="e", mandate="用户 2026-11-15 指定本会话终审（ADR-0054）"
        )
        task_ops.advance("test-u4", "done", actor="t", evidence="e")
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.reopen("test-u4", "上游修订", actor="t", upstream_sync=True)
        t = task_ops.reopen("test-u4", "上游实质修订", actor="t")
        self.assertEqual(t["state"], "pending")


class TestS25ThreeAxes(unittest.TestCase):
    """s2.5 三轴并挂（ADR-0063 2026-11-17 补记）。

    背景：受控回退目标态为 s2.4_termchecked（该 checkpoint 视为已完成），
    随后正常推进即 s25——advance s24 对回退件不可达。若不把术语/体例/勘误
    三轴并挂到 s25，P8 的 416 件回退重走会整体绕过体例硬门。
    """

    def setUp(self):
        self._dir = tempfile.TemporaryDirectory()
        self.old = task_ops.TASKS_DIR
        self.old_jdir = journal_lib.JOURNAL_DIR
        task_ops.TASKS_DIR = self._dir.name
        journal_lib.JOURNAL_DIR = os.path.join(self._dir.name, "journal")
        self.calls = []
        self._old = {
            n: getattr(task_ops, n)
            for n in (
                "_version_pin",
                "_clear_gate",
                "_audit_gate",
                "_term_gate",
                "_source_gate",
                "_style_gate",
                "_audit_independence_gate",
            )
        }
        task_ops._version_pin = lambda slug: {
            "pubinfo_date": "Aug 9, 2026",
            "archive_edition": "Fall 2026",
            "sha256": "0" * 64,
        }
        task_ops._clear_gate = lambda slug: None
        task_ops._source_gate = lambda slug: None
        self.old_axis = task_ops._axis_gate
        task_ops._axis_gate = lambda step, zh_doc: None
        task_ops._audit_independence_gate = lambda task, actor, ev: None
        task_ops._term_gate = lambda zh: self.calls.append("term")
        task_ops._style_gate = lambda zh: self.calls.append("style")
        task_ops._audit_gate = lambda zh: self.calls.append("audit")

    def tearDown(self):
        task_ops.TASKS_DIR = self.old
        journal_lib.JOURNAL_DIR = self.old_jdir
        for n, f in self._old.items():
            setattr(task_ops, n, f)
        task_ops._axis_gate = self.old_axis
        self._dir.cleanup()

    def _md(self, name):
        p = os.path.join(self._dir.name, name)
        write_text(p, "# 测试标题\n\n旧正文。\n")
        return p

    def _walk_s24(self, slug):
        task_ops.create(slug, "retranslate", zh_doc=self._md(slug + ".md"))
        task_ops.clear(slug)
        for step in ("s0", "draft", "s1", "s2", "s24"):
            task_ops.advance(slug, step, actor="t", evidence="e")

    def test_normal_path_s25_refires_three_axes(self):
        self._walk_s24("t-s25a")
        self.calls.clear()
        t = task_ops.advance("t-s25a", "s25", actor="t", evidence="两轴比对记录")
        self.assertEqual(t["state"], "rv-02_checked")
        self.assertEqual(sorted(self.calls), ["audit", "style", "term"])

    def test_revert_then_s25_refires_three_axes(self):
        self._walk_s24("t-s25b")
        task_ops.advance("t-s25b", "s25", actor="t", evidence="e")
        t = task_ops.revert_state("t-s25b", "s2.4_termchecked", "体例归一全量回退（specs/039 P8）", actor="t")
        self.assertEqual(t["state"], "rv-01_checked")
        self.calls.clear()
        t = task_ops.advance("t-s25b", "s25", actor="t", evidence="体例轴增项并入 s25")
        self.assertEqual(t["state"], "rv-02_checked")
        self.assertEqual(sorted(self.calls), ["audit", "style", "term"])

    def test_style_gate_failure_blocks_s25(self):
        self._walk_s24("t-s25c")

        def boom(zh):
            raise task_ops.PreconditionError("体例轴未通过：tail-order")

        task_ops._style_gate = boom
        with self.assertRaises(task_ops.PreconditionError):
            task_ops.advance("t-s25c", "s25", actor="t", evidence="e")
        self.assertEqual(task_ops.load_task("t-s25c")["state"], "rv-01_checked")


if __name__ == "__main__":
    unittest.main()
