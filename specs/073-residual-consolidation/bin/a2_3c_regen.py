# -*- coding: utf-8 -*-
"""073-A2.3c 重生成：42 个主 slug（含补充件）经转换器 --normalize --write 落盘。

写前前置门（a2_3c_precheck.py）已确认差异仅限：本次转义规则＋转换器既有修正
（引用标记补齐、有序列表递增编号）。用法：python .../a2_3c_regen.py
退出码 0 全成功；1 有失败件。
"""

import json
import subprocess
import sys

BIN = "sep-core/target/release/sep.exe"

SLUGS = [
    "ancient-political", "aristotle-commentators", "aristotle-mathematics",
    "aristotle-psychology", "benjamin", "boyle", "buridan", "burley",
    "dialectical-school", "dilthey", "empedocles", "evolution-development",
    "feminist-sex-markets", "francis-marchia", "fundamentality", "grounding",
    "heraclitus", "heytesbury", "ibn-rushd-natural", "justice-distributive",
    "kant-mathematics", "kant-religion", "kant-spacetime", "kilvington",
    "lakatos", "logic-ancient", "moore", "neo-kantianism",
    "normativity-metaethics", "olivi", "parmenides", "practical-reason-med",
    "presentism", "probability-medieval-renaissance", "robert-kilwardby",
    "simplicius", "speech-acts", "time", "truthmakers", "william-champeaux",
    "wollstonecraft", "wyclif",
]


def main() -> int:
    failed = []
    for slug in SLUGS:
        proc = subprocess.run(
            [BIN, "--json", "--root", ".", "convert", "entry", slug, "--normalize", "--write"],
            capture_output=True, text=True, encoding="utf-8", errors="replace",
        )
        try:
            d = json.loads(proc.stdout)
        except json.JSONDecodeError:
            failed.append((slug, "parse", proc.stderr[:200]))
            continue
        data = d.get("data") or {}
        print(f"{slug}: exit={d.get('exit_code')} written={data.get('written')} "
              f"supp={len(data.get('supplements') or [])}")
        if d.get("exit_code") != 0:
            failed.append((slug, d.get("exit_code"), (d.get("errors") or [])[:1]))
    print(f"\nfailed={len(failed)}")
    for f in failed:
        print("FAIL", f)
    return 0 if not failed else 1


if __name__ == "__main__":
    sys.exit(main())
