# -*- coding: utf-8 -*-
"""D2 分行键格式检查。

口径：2026-11-21 键形归一（全角括注／斜线改半角，键须为源语形）——
分行键形为 `原键(限定语)`，半角圆括号；限定语 2–8 字。
仅检查带括注的键；不带括注的键不在本检查范围。
存量长限定语（>8 字）为历史遗留，报告但不判违规；新键（--new）必须 2–8 字。

用法：
  python specs/073-residual-consolidation/bin/d2_check_keys.py
  python specs/073-residual-consolidation/bin/d2_check_keys.py --new "Gautama(正理)" ...
退出码：0 合规；1 新键违规。
"""

import io
import os
import re
import sys
import xml.etree.ElementTree as ET

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
NS = {"t": "urn:iso:std:iso:30042:ed-2"}
HALF = re.compile(r"^(.+)\(([^()]*)\)$")
FULL = re.compile(r"^(.+)（([^（）]*)）$")


def keys_of(path):
    out = []
    in_fence = False
    for ln in io.open(path, encoding="utf-8"):
        trimmed = ln.lstrip()
        if trimmed.startswith("```") or trimmed.startswith("~~~"):
            in_fence = not in_fence
            continue
        # 登记格式说明的代码围栏示例行不是登记行。
        if in_fence or not ln.startswith("| ") or "----" in ln:
            continue
        cells = [c.strip() for c in ln.strip().strip("|").split("|")]
        legacy_header = (
            cells[0].casefold() in ("原文", "term", "key")
            and len(cells) > 2
            and cells[2].casefold() in ("译法", "译文", "translation")
        )
        if len(cells) < 2 or not cells[0] or cells[0].casefold() == "键" or legacy_header:
            continue
        if set(cells[0]) <= set(":-— "):
            continue
        out.append(cells[0])
    return out


def former_ids(path):
    tree = ET.parse(path)  # nosemgrep: python.lang.security.use-defused-xml-parse
    ids = {}
    for ce in tree.getroot().iter("{%s}conceptEntry" % NS["t"]):
        key = ""
        fid = ""
        for d in ce.findall("t:descrip", NS):
            if d.get("type") == "key":
                key = (d.text or "").strip()
            elif d.get("type") == "formerId":
                fid = (d.text or "").strip()
        if key:
            ids[key] = fid
    return ids


def main(argv):
    new = [a for a in argv if a != "--new"]
    all_keys = keys_of(os.path.join(ROOT, "zh", "shu-yu-biao.md")) + keys_of(
        os.path.join(ROOT, "zh", "ren-ming-biao.md")
    )
    half = [k for k in all_keys if HALF.match(k)]
    full = [k for k in all_keys if FULL.match(k)]
    short = [(k, len(HALF.match(k).group(2))) for k in half]
    longq = [(k, n) for k, n in short if not 2 <= n <= 8]
    print(f"keys={len(all_keys)} half={len(half)} full={len(full)} legacy_long_qualifier={len(longq)}")
    if full:
        print("FULL（违规）：")
        for k in full:
            print("  " + k)
    bad_new = []
    for k in new:
        m = HALF.match(k)
        if not m:
            bad_new.append((k, "不是半角括注键"))
        elif not 2 <= len(m.group(2)) <= 8:
            bad_new.append((k, f"限定语 {len(m.group(2))} 字，应为 2–8"))
    if new:
        print(f"new={len(new)} bad={len(bad_new)}")
        for k, why in bad_new:
            print(f"  BAD {k}: {why}")
    pids = former_ids(os.path.join(ROOT, "baseline", "termbase", "persons.tbx"))
    tid = former_ids(os.path.join(ROOT, "baseline", "termbase", "terms.tbx"))
    for k in new:
        fid = pids.get(k) or tid.get(k)
        print(f"  formerId {k}: {fid or 'MISSING'}")
        if not fid:
            bad_new.append((k, "缺 formerId"))
    return 1 if full or bad_new else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
