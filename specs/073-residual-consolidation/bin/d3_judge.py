# -*- coding: utf-8 -*-
"""D3 27 组撞形逐组判定。

读 results/d3-groups.tsv（27 组冻结快照，D3 前状态；不随并键重生成），写 results/d3-collisions.tsv。
出口按 071 §7.3：豁免／改定／处置／残余并键。
规范句格式：撞形{出口} YYYY-MM-DD：理由（对象），不合并（残余并键写并键去向）。

用法：python specs/073-residual-consolidation/bin/d3_judge.py
"""

import csv
import io
import os
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
RES = os.path.join(ROOT, "specs", "073-residual-consolidation", "results")
D = "2026-12-05"

# 组号 → (出口, 规范句, 落地, 备注)
# 落地：既有＝依据列已有句（引用）；新增＝本批写入依据列；并键＝merge 动作＋句
J = {
    1: ("豁免", "撞形豁免 2026-11-21：同形异语／同概念异形，按条目语境区分，不合并", "既有（2026-11-21 两句）", "两行依据均已载；逐字引用，不改写"),
    2: ("豁免", "撞形豁免 2026-11-21：同形异语／同概念异形，按条目语境区分，不合并", "既有（2026-11-21 两句）", "两行依据均已载；逐字引用，不改写"),
    3: ("处置", f"撞形处置 {D}：同形异义（Gehalt 作品内容义／import 意蕴义），按条目语境区分，不合并", "新增（import 行）", "Gehalt 行旧句为泛化豁免，与本组语义不符；新增句落在 import 行"),
    4: ("豁免", "撞形豁免 2026-11-21：同形异语／同概念异形，按条目语境区分，不合并", "既有（2026-11-21 两句）", "两行依据均已载；逐字引用，不改写"),
    5: ("残余并键", f"撞形残余并键 {D}：同概念重复登记（黑格尔 Sittlichkeit＝Ethical Life），Sittlichkeit 并入 Ethical Life，formerId 留痕", "并键＋新增（Ethical Life 行）", "译法以“伦理生活”为主形；“伦理”旧作保留在依据"),
    6: ("豁免", "撞形豁免 2026-11-21：德语 Vergeschichtlichung 同概念异语，不合并", "既有（2026-11-21 两句）", "两行依据均已载；逐字引用，不改写"),
    7: ("处置", f"撞形处置 {D}：同形异义（dictum 中世纪逻辑“所述”／阿伯拉尔“所言”），按条目语境区分，不合并", "新增（dictum (Abelard) 行）", "键已加括注分列"),
    8: ("处置", f"撞形处置 {D}：同形异义（sophisma 诡辩句／sophismata 诡辩题，单数与题式分工），按条目语境区分，不合并", "新增（sophisma/sophismata 行）", "键形归一后仍两行分列"),
    9: ("处置", f"撞形处置 {D}：同形异义（θεωρία 静观义／注疏体“要义通观”义），按条目语境区分，不合并", "新增（theōria 行）", "与奥林匹奥多罗斯三词组并存"),
    10: ("豁免", f"撞形豁免 {D}：同概念异形（πρόοδος 单词条与三词组并存；三词组为注疏体成套术语），按条目语境引用，不合并", "新增（三词组行）", "成员 prohodos 行已有旧句"),
    11: ("处置", f"撞形处置 {D}：同形异义（耆那“静止之媒介”／胜论“非功德”），按条目语境区分，不合并", "新增（adharma(静止媒介) 行）", "键已加括注分列"),
    12: ("处置", f"撞形处置 {D}：同形异义（因明“无体量”／胜论“非存在”），按条目语境区分，不合并", "新增（abhāva 行）", "键已加括注分列"),
    13: ("处置", f"撞形处置 {D}：同形异义（佛教业报“业”／胜论句义“运动”），按条目语境区分，不合并", "新增（karma(胜论句义) 行）", "键已加括注分列"),
    14: ("处置", f"撞形处置 {D}：同形异义（胜论“性质（德）”／新正理“善德”），按条目语境区分，不合并", "新增（guṇa(认识论善德义) 行）", "键已加括注分列"),
    15: ("处置", f"撞形处置 {D}：同形异义（佛教“法”／胜论“功德”／耆那“运动媒介”），按条目语境区分，不合并", "新增（dharma(运动媒介) 行）", "三行分列"),
    16: ("处置", f"撞形处置 {D}：同语异义（佛教补特伽罗“人我”／耆那教物质），键已加括注分列，不合并", "新增（pudgala(佛教补特伽罗义) 行）", "旧句用“豁免”字样但语义为同语异义；新增规范句，不改写旧句"),
    17: ("处置", f"撞形处置 {D}：同形异义（量论“现量”／感官知觉活动），按条目语境区分，不合并", "新增（pratyakṣa 行）", "键已加括注分列"),
    18: ("处置", f"撞形处置 {D}：同形异义（因明“量”／散文义“认知凭据”），按条目语境区分，不合并", "新增（pramāṇa(认知凭据义) 行）", "键已加括注分列"),
    19: ("残余并键", f"撞形残余并键 {D}：同概念重复登记（Mīmāṃsā＝Mīmāṃsā / Pūrva Mīmāṃsā），并键至全称行，formerId 留痕", "并键＋新增（全称行）", "短形行 L5074 并入 L5075"),
    20: ("处置", f"撞形处置 {D}：同形异义（认识论“证言”／量论“声量·圣典量”），按条目语境区分，不合并", "新增（śabda / āgama 行）", "042 既有 FLAG 裁定维持分行"),
    21: ("豁免", f"撞形豁免 {D}：同概念异形（ἐπιστροφή 单词条与三词组并存；三词组为注疏体成套术语），按条目语境引用，不合并", "新增（三词组行）", "成员 epistrophe 行已有旧句"),
    22: ("豁免", f"撞形豁免 {D}：非真撞形（检测口径将 12,215 条无原文行并入“—”组），不合并", "判例表（无单行落点）", "成员为无原文行，逐行不可标注；建议检测器后续跳过“—”"),
    23: ("豁免", f"撞形豁免 {D}：同概念异语（六艺：Liu yi／Six Arts），按条目语境引用，不合并", "新增（Six Arts 行）", "Liu yi / Liu jing 行为六艺·六经并称行，D1 判并键"),
    24: ("处置", f"撞形处置 {D}：同形异读（myōshu 地方名主／nanushi 村落名主），源文分用，按条目语境区分，不合并", "新增（nanushi 行）", "源文：local lords (myōshu)／village headman (nanushi)"),
    25: ("处置", f"撞形处置 {D}：同形异义（中国哲学“道”／日本古道 michi），按条目语境区分，不合并", "新增（michi 行）", "跨传统同形"),
    26: ("处置", f"撞形处置 {D}：同形异指（京都金阁寺／三岛由纪夫小说《金阁寺》），原文括注已分，不合并", "新增（The Temple of the Golden Pavilion 行）", "检测器剥括注导致同形"),
    27: ("处置", f"撞形处置 {D}：同形异义（中国“鬼神”／平田学派“显灵”kishin），按条目语境区分，不合并", "新增（kishin 行）", "跨传统同形"),
}


def main():
    src = os.path.join(RES, "d3-groups.tsv")
    rows = list(csv.reader(io.open(src, encoding="utf-8"), delimiter="\t"))
    groups = {}
    for r in rows[1:]:
        if r[0] == "group":
            groups[int(r[1])] = {"form": r[2], "n": int(r[3]), "note": r[4], "members": []}
        else:
            groups[int(r[1])]["members"].append(r[7])
    out = []
    for g in sorted(groups):
        if g not in J:
            raise SystemExit(f"组 {g} 未判定")
        exit_, sentence, landing, note = J[g]
        members = "；".join(groups[g]["members"]) if groups[g]["members"] else f"（{groups[g]['n']} 行未展开）"
        out.append([str(g), groups[g]["form"], members, str(groups[g]["n"]), exit_, sentence, landing, note])
    dst = os.path.join(RES, "d3-collisions.tsv")
    with io.open(dst, "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(["组", "撞形", "成员键", "成员数", "出口", "规范句", "落地", "备注"])
        w.writerows(out)
    from collections import Counter
    print("组数", len(out), "出口", dict(Counter(r[4] for r in out)))
    print("落盘", dst)


if __name__ == "__main__":
    main()
