# -*- coding: utf-8 -*-
"""A0.0 汇总：由盘点 TSV＋本会话复跑证据生成 a0-0-python-rust-diff.tsv。

用法：python specs/073-residual-consolidation/bin/a0_0_report.py
"""
import csv
import json
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]
RES = REPO / "specs" / "073-residual-consolidation" / "results"

# path -> (当前 parity 证据, 处置, 删除时点)
EVIDENCE = {
    "tools/build_term_pair_index.py": (
        "sep registry pair-index：records/by_key/en/cn＋std 四部深等（167947/22365/171337/124796；std 3911）",
        "已替换未删→删除", "2026-12-11 已删"),
    "tools/campaign.py": ("status：27 批/1875/done 11/pct 0.6 一致（T068 19 步基线）", "已替换未删→删除", "2026-12-11 已删"),
    "tools/check_all.py": ("27 门键集合与 sep check --list-gates 逐键相等；test_check_all 已迁 Rust 源 4/4 绿", "已替换未删→删除", "2026-12-11 已删"),
    "tools/check_mulu_s.py": ("sep check mulu：broken/not_in_summary/title_diff/duplicates/empty/hard 全 0", "已替换未删→删除", "2026-12-11 已删"),
    "tools/check_render_artifacts.py": ("双端 pages 0/artifacts 0（当前无 dist）", "已替换未删→删除", "2026-12-11 已删"),
    "tools/drift_scan.py": ("--limit 3 双端 total 3/unchanged 2/changed 1（2026-12-11 联网）", "已替换未删→删除", "2026-12-11 已删"),
    "tools/fetch_catalog.py": ("golden fetch_catalog_parse 通过（parse-only）；--snapshot-only 由 sep fetch catalog 承接", "已替换未删→删除", "2026-12-11 已删"),
    "tools/journal_migrate.py": ("dry-run 双端 tasks 1875/events 3751/done 11/synthetic 1875", "已替换未删→删除", "2026-12-11 已删"),
    "tools/journal_view.py": ("total 1875/core_done 11/mandatory 11/saturate 0；node_count 16 项一致", "已替换未删→删除", "2026-12-11 已删"),
    "tools/replay_state.py": ("classes 2：done-not-evented 11/no-journal-evidence 1864", "已替换未删→删除", "2026-12-11 已删"),
    "tools/roundtrip_drift.py": ("同 fresh/baseline 产物，JSON 逐字段全等（changed false）", "已替换未删→删除", "2026-12-11 已删"),
    "tools/spec_index.py": ("双端 --check 均 exit 1（同一不一致）", "已替换未删→删除", "2026-12-11 已删"),
    "tools/standards_table.py": ("双端 --check exit 0（matches true/cited 90）", "已替换未删→删除", "2026-12-11 已删"),
    "tools/summary_sync.py": ("report：add 0/remove 0/mapped 1875/verdict 路径一致", "已替换未删→删除", "2026-12-11 已删"),
    "tools/sync_official_snapshot.py": ("双端 changed false/written false", "已替换未删→删除", "2026-12-11 已删"),
    "tools/term_coverage.py": ("Python 根级路径失效扫 0 件（无效 oracle）；Rust 有效 14 词条/15007 行/698 缺口", "Python 改动无效→删除", "2026-12-11 已删"),
    "tools/term_relations.py": ("双端报告 416142 字节逐字节相等（sha256 c6f43b68…）", "已替换未删→删除", "2026-12-11 已删"),
    "tools/check_citation_overlap.py": ("q_layer 75/hits 0/details 0 同；TBX 计数口径差（items 29932 vs entries 14966）登记", "台账外补录→删除", "2026-12-11 已删"),
    "tools/check_term_anchor.py": ("total 10030/zero_hit 76/threshold 2.0/ok true 同；rate 精度与字段名差异登记", "台账外补录→删除", "2026-12-11 已删"),
    "tools/check_summary.py": ("golden check_summary 绿；Rust 无 --sync-headers（H1 同步工作流）", "缓删（能力缺口）", "待 Rust --sync-headers 或工作流退役"),
    "tools/check_catalog_network.py": ("G2 口径差已修（Rust G2 改 gen_en_summary）；五门复验全绿与 Python 同", "已替换未删→删除", "2026-12-11 已删"),
    "tools/yuanwen.py": ("12-10/12-11 宏展开＋prooftree＋平衡公式已补 Rust；en 树混合归一态，--normalize 917/1875 全等；括号转义 Rust 按 rules/01 更严", "Rust 跟随修正完成；删除待 A3.1", "A3.1 测试迁移＋全量归一决策"),
    "tools/parser.py": ("随 yuanwen 链；当前 Python 输出为 oracle，Rust 已覆盖块切分", "删除待 A3.1", "A3.1"),
    "tools/extract_text.py": ("随 yuanwen 链；test_common 消费", "删除待 A3.1", "A3.1"),
    "tools/check_yuanwen_fidelity.py": ("golden check_fidelity/check_fidelity_deep 绿；test_yuanwen_fidelity 消费", "删除待 A3.1", "A3.1"),
    "tools/check_format_closure.py": ("12-11 判据已迁 Rust；全库 2424 件双端 0/0（待本轮 release 复跑）", "Rust 跟随修正完成；删除待 A3.1", "A3.1"),
    "tools/logic_audit.py": ("golden 重录后 Rust candidates 42 vs Python 54（真实缺口）", "Rust 跟随修正未完成", "修复后删（A3.1 前）"),
    "tools/punct_audit.py": ("golden 重录后 P-13 13 vs 17、issues 15 vs 19（真实缺口）", "Rust 跟随修正未完成", "修复后删（A3.1 前）"),
    "tools/register_audit.py": ("golden 重录后 issues 6 vs 10（真实缺口）", "Rust 跟随修正未完成", "修复后删（A3.1 前）"),
    "tools/check_terms.py": ("golden 重录后 dangling 0 vs 15、warnings 143 vs 132（真实缺口）", "Rust 跟随修正未完成", "修复后删（I 组硬门用 Rust，不影响 I）"),
}

SECURITY_ONLY = {
    "tools/axis_lib.py", "tools/campaign.py", "tools/check_images.py",
    "tools/check_summary.py", "tools/check_tables_images.py", "tools/check_terms.py",
    "tools/common.py", "tools/compare.py", "tools/divergence.py",
    "tools/en_source_audit.py", "tools/fetch.py", "tools/fetch_entry.py",
    "tools/gen_en_summary.py", "tools/grammar_audit.py", "tools/journal_migrate.py",
    "tools/logic_audit.py", "tools/measure_audit.py", "tools/mech_audit.py",
    "tools/progress.py", "tools/punct_audit.py", "tools/register_audit.py",
    "tools/registry_azsort.py", "tools/spec_index.py", "tools/standards_table.py",
    "tools/summary_sync.py", "tools/term_flow.py", "tools/term_grade.py",
    "tools/term_harvest.py", "tools/term_prescreen.py", "tools/check_layout.py",
}


def main():
    inv = list(csv.DictReader(
        (RES / "a0-0-inventory.tsv").open(encoding="utf-8"), delimiter="\t"))
    post = {}
    for row in csv.DictReader(
            (RES / "a0-0-postport.tsv").open(encoding="utf-8"), delimiter="\t"):
        post.setdefault(row["path"], []).append(row["commit"])

    out = []
    for r in inv:
        path = r["path"]
        ev, disp, when = EVIDENCE.get(path, ("", "", ""))
        if not ev:
            if r["class"] == "无替换件":
                ev, disp, when = "无 Rust 替换件（测试/golden/术语在线四件）", "留 A3.1／A3.2／A2.8", "—"
            elif r["class"] == "退役豁免":
                ev, disp, when = "retire（ADR 既有裁定）", "留 A3.2", "—"
            elif r["class"] == "部分替换":
                ev, disp, when = "报告称 parity 已过（A2.2/A2.5/A2.7）；对件删除待消费者", "部分替换", "A3.1"
            else:
                ev, disp, when = "parity 于批次报告留档；本会话未单列复跑（文件自 parity 未变）", "已替换未删", "待 A3.1"
        note = "安全写路径加固（非语义）" if path in SECURITY_ONLY else ""
        out.append({
            "path": path,
            "class": r["class"],
            "batch": r["batch"],
            "changed_since_parity": r["changed_since_parity"],
            "postport_commits": ",".join(post.get(path, [])[:6]),
            "current_parity": ev,
            "consumers_note": note,
            "disposition": disp,
            "deletion": when,
            "date": "2026-12-11",
        })

    cols = ["path", "class", "batch", "changed_since_parity", "postport_commits",
            "current_parity", "consumers_note", "disposition", "deletion", "date"]
    with (RES / "a0-0-python-rust-diff.tsv").open(
            "w", encoding="utf-8", newline="\n") as f:
        w = csv.DictWriter(f, fieldnames=cols, delimiter="\t")
        w.writeheader()
        w.writerows(out)
    print("rows", len(out))


if __name__ == "__main__":
    main()
