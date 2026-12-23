# -*- coding: utf-8 -*-
"""D5 译法变体层撞形检测（主形＋亦作形并集）与初判。

规则初判 + 人工覆盖（OVERRIDE）。产出 results/d5-variants.tsv（一形一行）。

用法：python specs/073-residual-consolidation/bin/d5_variants.py
"""

import csv
import io
import os
import re
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
RES = os.path.join(ROOT, "specs", "073-residual-consolidation", "results")
SPLIT = re.compile(r"[/／；、;，]")
YIZUO = re.compile(r'(?:亦作|又称|亦译)[“"]([^”"]{1,40})[”"]')
CJK = re.compile(r"[\u4e00-\u9fff]")
from d5_codes import ACTIONS, CODES, NOTES  # noqa: E402
# 技术性占位／非术语译法值
PLACEHOLDER = {"保留原文", "拉丁原文保留"}
DELETED_ALIAS = re.compile(r"删[^；;。]*$")


def chinese_forms(trans, basis):
    head = trans.split("（")[0].strip()
    main = [v.strip() for v in SPLIT.split(head) if v.strip()]
    aliases = []
    for part in (trans, basis):
        for m in YIZUO.finditer(part):
            # 依据列的历史注记“删亦作‘…’”/“删生造亦作‘…’”不是现行别名。
            if DELETED_ALIAS.search(part[max(0, m.start() - 12):m.start()]):
                continue
            aliases.append(m.group(1).strip())
    return main, aliases


def fold(s):
    return re.sub(r"[\s\-_/·,，.。()（）\[\]【】“”\"'’]+", "", s).casefold()


def load_rows():
    out = []
    for path, label in (("zh/shu-yu-biao.md", "术语"), ("zh/ren-ming-biao.md", "人名")):
        in_fence = False
        for i, ln in enumerate(io.open(os.path.join(ROOT, path), encoding="utf-8").read().split("\n")):
            trimmed = ln.lstrip()
            if trimmed.startswith("```") or trimmed.startswith("~~~"):
                in_fence = not in_fence
                continue
            # 登记格式说明的代码围栏示例行不是登记行。
            if in_fence or not ln.startswith("| ") or "----" in ln:
                continue
            c = [x.strip() for x in ln.strip().strip("|").split("|")]
            legacy_header = (
                c[0].casefold() in ("原文", "term", "key")
                and len(c) > 2
                and c[2].casefold() in ("译法", "译文", "translation")
            )
            if len(c) < 6 or not c[0] or c[0].casefold() == "键" or legacy_header or set(c[0]) <= set(":-— "):
                continue
            main, alias = chinese_forms(c[2], c[4])
            out.append({"table": label, "line": i + 1, "key": c[0], "orig": c[1], "trans": c[2],
                        "first": c[3], "basis": c[4], "main": main, "alias": alias})
    return out


def base_key(k):
    return re.sub(r"\s*[\(（][^()（）]*[\)）]\s*$", "", k).strip()


def classify(form, hits):
    rows = []
    seen = set()
    for r, kind in hits:
        if r["key"] in seen:
            continue
        seen.add(r["key"])
        rows.append((r, kind))
    keys = [r["key"] for r, _ in rows]
    tables = {r["table"] for r, _ in rows}
    if form in PLACEHOLDER:
        return "误报", "译法列占位语（保留原文），非术语形"
    if not CJK.search(form):
        if tables == {"人名"}:
            return "误报", "人名英文原名同形；按 ADR-0022 保留英文，消歧在首现括注"
        return "误报", "非中文形（原文／转写）重复，不属译法变体层"
    if form.startswith("《"):
        return "处置", "同名书／篇，所指不同；按条目语境区分，键已分列或需加限定"
    if tables == {"人名"}:
        return "处置", "人名同姓／同名异人；裸姓氏需消歧备注（rules/03 S6）"
    # 键已加括注分列
    if any(r["key"] != base_key(r["key"]) for r, _ in rows):
        return "处置", "同形异义，键已加括注分列，按条目语境区分"
    # 同一原文形（同语）→ 重复登记或异译
    origs = {fold(r["orig"]) for r, _ in rows if r["orig"] not in ("—", "")}
    if len(origs) == 1 and len(rows) > 1:
        return "并键候选", "同一原文形对应多键，疑同概念重复登记；须逐对回源核（D3 先例：Mīmāṃsā）"
    # 跨语同义：原文不同、译法主形相同
    return "豁免／处置待判", "跨语或跨传统共用中文形；同概念异语则豁免，同形异义则处置"


# 人工覆盖：形 → (结论, 理由, 动作)
OVERRIDE = {}


def main():
    rows = load_rows()
    idx = {}
    for r in rows:
        for f, kind in [(x, "主形") for x in r["main"]] + [(x, "亦作") for x in r["alias"]]:
            idx.setdefault(f, []).append((r, kind))
    cands = []
    for form, hits in sorted(idx.items()):
        if len({h[0]["key"] for h in hits}) < 2:
            continue
        cands.append((form, hits))
    out = []
    for i, (form, hits) in enumerate(cands, 1):
        code = CODES.get(form)
        if not code:
            raise SystemExit(f"候选形无人工结论：{form}")
        if code == "F":
            verdict, why = "误报", "非术语形／英文原名保留，不属译法变体撞形"
        elif code == "H":
            verdict, why = "豁免", "同概念异语／异名（音译意译、全称简称、跨语同指），按条目语境引用，不合并"
        elif code == "C":
            verdict, why = "处置", "同形异义（跨概念或跨传统），按条目语境区分，不合并"
        elif code == "R":
            verdict, why = "改定候选", "同概念而主形不一致，改定候选；交译法变更流程，本任务不写库"
        else:
            verdict, why = "既有组", "既有 D3 组，已按撞形判例表裁定"
        if form in NOTES:
            why += "；" + NOTES[form]
        seen = set()
        detail = []
        for r, kind in hits:
            if r["key"] in seen:
                continue
            seen.add(r["key"])
            detail.append(f"{r['key']}|{r['orig']}|{r['trans']}|{r['table']}L{r['line']}")
        kinds = "＋".join(sorted({k for _, k in hits}))
        out.append([str(i), form, kinds, "；".join(sorted(seen)), "；".join(detail), verdict, why,
                    ACTIONS.get(form, "无（只报告）" if verdict != "改定候选" else "交译法变更流程（不写库）")])
    with io.open(os.path.join(RES, "d5-variants.tsv"), "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(["序号", "中文形", "形态", "键集合", "键详情（键|原文|译法|表行）", "结论", "理由", "动作"])
        w.writerows(out)
    from collections import Counter
    print("候选形", len(out), dict(Counter(r[5] for r in out)))
    print("落盘", os.path.join(RES, "d5-variants.tsv"))


if __name__ == "__main__":
    main()
