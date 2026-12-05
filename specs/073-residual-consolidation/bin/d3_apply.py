# -*- coding: utf-8 -*-
"""D3 落库：27 组撞形中需要写依据列／并键的组。

读 results/d3-collisions.tsv；对“新增／并键＋新增”行：
  - 组 5、19 先 merge，再追加规范句；
  - 其余追加规范句到指定成员键的 source（依据）列。
幂等：句已在 source 中则跳过；merge 的 from 键不存在则跳过。
默认干跑；--apply 实写。

用法：
  python specs/073-residual-consolidation/bin/d3_apply.py
  python specs/073-residual-consolidation/bin/d3_apply.py --apply
"""

import subprocess
import sys
import os

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
BIN = os.path.join(ROOT, "sep-core", "target", "debug", "sep.exe")
sys.path.insert(0, os.path.join(ROOT, "specs", "073-residual-consolidation", "bin"))
import d_group_data as dg  # noqa: E402

# 组号 → 依据列落点键（None 表示不写依据列）
TARGET = {
    3: "import",
    5: "Ethical Life",
    7: "dictum (Abelard)",
    8: "sophisma/sophismata",
    9: "theōria",
    10: "monē / proodos / epistrophē",
    11: "adharma(静止媒介)",
    12: "abhāva",
    13: "karma(胜论句义)",
    14: "guṇa(认识论善德义)",
    15: "dharma(运动媒介)",
    16: "pudgala(佛教补特伽罗义)",
    17: "pratyakṣa",
    18: "pramāṇa(认知凭据义)",
    19: "Mīmāṃsā / Pūrva Mīmāṃsā",
    20: "śabda / āgama",
    21: "monē / proodos / epistrophē",
    23: "Six Arts",
    24: "nanushi",
    25: "michi",
    26: "The Temple of the Golden Pavilion",
    27: "kishin",
}
MERGES = {
    5: ("Sittlichkeit", "Ethical Life", "同概念重复登记（黑格尔 Sittlichkeit＝Ethical Life）"),
    19: ("Mīmāṃsā", "Mīmāṃsā / Pūrva Mīmāṃsā", "同概念重复登记（Mīmāṃsā＝Mīmāṃsā / Pūrva Mīmāṃsā）"),
}
# merge 后需要恢复原文列（避免出现同一行重复形）


def run(args):
    p = subprocess.run([BIN] + args, cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    return p.returncode, (p.stdout or "") + (p.stderr or "")


def main():
    apply = "--apply" in sys.argv
    import csv
    import io

    rows = list(csv.reader(io.open(os.path.join(ROOT, "specs", "073-residual-consolidation", "results", "d3-collisions.tsv"), encoding="utf-8"), delimiter="\t"))
    sentences = {int(r[0]): (r[4], r[5]) for r in rows[1:]}
    terms = dg.load_tbx(os.path.join(ROOT, "baseline", "termbase", "terms.tbx"))
    src_cache = {k: v.get("source", "") for k, v in terms.items()}
    planned = 0
    for g in sorted(TARGET):
        key = TARGET[g]
        _, sentence = sentences[g]
        if g in MERGES:
            frm, to, reason = MERGES[g]
            if frm in terms:
                print(f"[merge] {frm} -> {to}")
                planned += 1
                if apply:
                    rc, out = run(["termbase", "merge", "--kind", "terms", "--from", frm, "--to", to, "--date", "2026-12-05", "--reason", reason])
                    if rc != 0:
                        raise SystemExit(f"merge 失败 {frm}: {out}")
            else:
                print(f"[merge] 跳过（from 不存在）：{frm}")
        rec = terms.get(key)
        if not rec:
            raise SystemExit(f"未找到依据列落点键：{key}")
        src = src_cache.get(key, "")  # 依据列（TBX descrip type="source"）
        if sentence in src:
            print(f"[set] 跳过（已有句）：{key}")
            continue
        new_src = src + ("；" if src and not src.endswith("；") else "") + sentence
        src_cache[key] = new_src
        print(f"[set] {key} ← +{sentence[:40]}…")
        planned += 1
        if apply:
            rc, out = run(["termbase", "set", "--kind", "terms", "--key", key, "--field", "source_ref", "--value", new_src])
            if rc != 0:
                raise SystemExit(f"set 失败 {key}: {out}")
    print(("实写" if apply else "干跑") + f"操作数 {planned}")


if __name__ == "__main__":
    main()
