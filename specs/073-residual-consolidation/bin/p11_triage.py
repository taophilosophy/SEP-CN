# -*- coding: utf-8 -*-
"""P11 别名行分诊器（specs/073 H 组，只读、可复跑）。

原 specs/075 已于 2026-12-04 并入 073-H 并销号；脚本随证据迁入 073/bin。
P11 谓词（specs/059 recheck.py）：别名行左段英文既非 baseline 任一完整标题、
也不等于右段索引名 → 记一条。谓词本身不区分“上游照录”与“本地残缺”，
故 484 条需按三源（上游 contents 快照、baseline 标题、本地结构）分诊。

分诊类（优先级自上而下，命中即止）：
  A_upstream   左段、右段与上游 contents 的“X — see Y”逐字对应（忽略大小写）——有意照录
  B_index_title 左段是上游索引项、右段是 baseline 完整标题——右段本地可读化
  D_artifact   左段两源皆无：疑括号/书名号泄漏或截断残段（待逐条核）
  D_variant    左段两源皆无但形态正常：旧快照索引词或异体拼写（待逐条核）
  C_title      左段为 baseline 标题（P11 本应放行；若出现说明谓词口径漂移）

用法：
  python -I specs/073-residual-consolidation/bin/p11_triage.py            # 写 results/
  python -I specs/073-residual-consolidation/bin/p11_triage.py --check    # 只复算，不写
"""
import glob
import html
import io
import json
import os
import re
import sys

sys.dont_write_bytecode = True
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
SUMMARY = os.path.join(ROOT, "zh", "SUMMARY.md")
OUT_TSV = os.path.join(ROOT, "specs", "073-residual-consolidation", "results", "p11-inventory.tsv")
OUT_JSON = os.path.join(ROOT, "specs", "073-residual-consolidation", "results", "p11-triage.json")
COLS = ["line", "zh_index", "zh_target", "left", "right", "class", "note"]


def norm(s):
    return re.sub(r"[^a-z0-9]+", " ", s).strip().lower()


def load_upstream():
    snap = sorted(glob.glob(os.path.join(ROOT, "html", "_catalog", "*-contents.html")))
    if not snap:
        raise SystemExit("缺 html/_catalog/*-contents.html，无法定性上游")
    path = snap[-1]
    text = io.open(path, encoding="utf-8", errors="replace").read()
    pat = re.compile(r"<li>\s*([^<]*?)\s*&mdash;\s*see\s*<a[^>]*>([^<]*)</a>\s*</li>")
    lefts, rights, pairs = set(), set(), set()
    for m in pat.finditer(text):
        left = html.unescape(m.group(1)).strip()
        right = html.unescape(m.group(2)).strip()
        lefts.add(left.lower())
        rights.add(right.lower())
        pairs.add((left.lower(), right.lower()))
    return os.path.relpath(path, ROOT), lefts, rights, pairs


def load_titles():
    data = json.load(io.open(os.path.join(ROOT, "baseline", "entries.json"), encoding="utf-8"))
    ents = data["entries"] if isinstance(data, dict) and "entries" in data else data
    if isinstance(ents, dict):
        ents = list(ents.values())
    return {norm((e.get("title") or "").strip()) for e in ents if isinstance(e, dict) and e.get("title")}


def split_alias(line):
    """按 recheck P11 的同一口径取左段/右段，另解析中文索引词与中文目标（仅供人读）。

    左段＝首个“— see”之前、最后一个汉字之后的英文片段（去 `\\*`）；
    右段＝首个“— see”之后的原文。阈值与 recheck.py 逐字一致，保证 484 可复算。
    """
    left_raw, right = line.split("— see", 1)
    k = max((i for i, ch in enumerate(left_raw) if "\u4e00" <= ch <= "\u9fff"), default=-1)
    left = left_raw[k + 1 :].strip().replace("\\*", "").strip()
    body = left_raw[: k + 1].strip()
    body = re.sub(r"^\*\s*\\?\*?\s*", "", body).strip()
    if "——见" in body:
        zh_index, zh_target = body.split("——见", 1)
    else:
        zh_index, zh_target = body, ""
    return zh_index.strip(), zh_target.strip(), left, right.strip(), body


def main():
    check = "--check" in sys.argv[1:]
    snap, up_lefts, up_rights, up_pairs = load_upstream()
    up_lefts_norm = {norm(x) for x in up_lefts}
    up_rights_norm = {norm(x) for x in up_rights}
    up_pairs_norm = {(norm(a), norm(b)) for a, b in up_pairs}
    titles = load_titles()
    rows = []
    for line_no, raw in enumerate(io.open(SUMMARY, encoding="utf-8").read().split("\n"), 1):
        if "— see" not in raw:
            continue
        zh_index, zh_target, left, right, zh_part = split_alias(raw)
        nf, nr = norm(left), norm(right)
        # P11 谓词（与 specs/059 recheck.py 逐字同口径）：左段非任一 baseline 标题且不等于右段
        if not left or nf in titles or nf == nr:
            continue
        fl, rl = left.lower(), right.lower()
        if (nf, nr) in up_pairs_norm:
            cls, note = "A_upstream", "上游 contents 逐字对应"
        elif nf in up_lefts_norm and nr in titles:
            cls, note = "B_index_title", "左段上游索引项；右段改题名"
        elif left.startswith(("）", "》", ")")):
            cls, note = "F_split_paren", "英文段起于闭括号：切分假象，已人工核为完整题名"
        elif re.sub(r"（[^）]*）", "", zh_index).strip() == re.sub(r"（[^）]*）", "", zh_target).strip():
            cls, note = "E_selfref", "索引词与目标题同指（递归自指别名）"
        else:
            cls, note = "D_variant", "左段两源皆无（旧索引词或异体）"
        rows.append(
            {"line": line_no, "zh_index": zh_index, "zh_target": zh_target, "left": left, "right": right,
             "class": cls, "note": note}
        )
    counts = {}
    for r in rows:
        counts[r["class"]] = counts.get(r["class"], 0) + 1
    print(json.dumps({"snapshot": snap, "p11_hits": len(rows), "classes": counts}, ensure_ascii=False, indent=1))
    if check:
        return 0
    os.makedirs(os.path.dirname(OUT_TSV), exist_ok=True)
    with io.open(OUT_TSV, "w", encoding="utf-8", newline="\n") as f:
        f.write("\t".join(COLS) + "\n")
        for r in rows:
            f.write("\t".join(str(r[c]).replace("\t", " ") for c in COLS) + "\n")
    io.open(OUT_JSON, "w", encoding="utf-8", newline="\n").write(
        json.dumps({"snapshot": snap, "counts": counts, "rows": rows}, ensure_ascii=False, indent=1) + "\n"
    )
    print("写出 %s（%d 行）" % (os.path.relpath(OUT_TSV, ROOT), len(rows)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
