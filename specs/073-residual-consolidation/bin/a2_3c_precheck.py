# -*- coding: utf-8 -*-
"""073-A2.3c 写前前置门：42 个主 slug 的 dry-run 与盘面比对。

归一（奇数反斜杠后的 < > 还原）后必须逐字节相同——差异若不止本次规则则停。
用法：python specs/073-residual-consolidation/bin/a2_3c_precheck.py
退出码 0 全清；1 有非规则差异。
"""

import json
import pathlib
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


def unescape_angles(s: str) -> str:
    out = []
    i = 0
    n = len(s)
    while i < n:
        if s[i] == "\\":
            j = i
            while j < n and s[j] == "\\":
                j += 1
            k = j - i
            if j < n and s[j] in "<>" and k % 2 == 1:
                out.append("\\" * (k - 1))
                out.append(s[j])
                i = j + 1
                continue
            out.append("\\" * k)
            i = j
            continue
        out.append(s[i])
        i += 1
    return "".join(out)


def find_disk(slug: str, base: str | None = None):
    name = f"{slug}.md" if base is None else f"{slug}.{base}.md"
    for p in pathlib.Path("en").glob(f"*/{name}"):
        return p
    return None


def main() -> int:
    bad = []
    checked = 0
    for slug in SLUGS:
        proc = subprocess.run(
            [BIN, "--json", "--root", ".", "convert", "entry", slug, "--normalize"],
            capture_output=True, text=True, encoding="utf-8", errors="replace",
        )
        data = (json.loads(proc.stdout) if proc.stdout.strip() else {}).get("data") or {}
        md = data.get("markdown") or ""
        disk = find_disk(slug)
        if disk is None:
            bad.append((slug, "main", "盘面缺件"))
            continue
        old = disk.read_text(encoding="utf-8")
        if unescape_angles(md).rstrip("\n") != unescape_angles(old).rstrip("\n"):
            bad.append((slug, "main", len(old), len(md)))
        checked += 1
        for supp in data.get("supplements") or []:
            base = supp.get("base") or ""
            sp = find_disk(slug, base)
            if sp is None:
                bad.append((slug, base, "盘面缺补充件"))
                continue
            old_sp = sp.read_text(encoding="utf-8")
            if unescape_angles(supp.get("markdown") or "").rstrip("\n") != unescape_angles(old_sp).rstrip("\n"):
                bad.append((slug, base, len(old_sp), len(supp.get("markdown") or "")))
            checked += 1
    print(f"checked={checked} bad={len(bad)}")
    for b in bad:
        print("DIFF", b)
    return 0 if not bad else 1


if __name__ == "__main__":
    sys.exit(main())
