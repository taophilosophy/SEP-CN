# -*- coding: utf-8 -*-
"""073-A3.1 测试脱钩清点：tools/tests 对 tools/*.py 的依赖面。

输出 results/a3-1-import-map.tsv：模块、被哪些测试文件引用、引用形态
（from tools.X import Y 的函数名 / import tools.X / 仅 import 模块）。

用法：python specs/073-residual-consolidation/bin/a3_1_import_map.py
"""

import pathlib
import re

REPO = pathlib.Path(__file__).resolve().parents[3]
TESTS = REPO / "tools" / "tests"


def main() -> int:
    rows = []
    live = {p.stem for p in (REPO / "tools").glob("*.py")}
    for tp in sorted(TESTS.glob("*.py")):
        text = tp.read_text(encoding="utf-8", errors="replace")
        # from tools.X import A, B
        for m in re.finditer(r"^from\s+tools\.([a-z_0-9]+)\s+import\s+([^\n(]+)", text, re.M):
            mod, names = m.group(1), m.group(2).strip()
            if mod in live:
                rows.append((mod, tp.name, "from-import", names[:120]))
        # import tools.X  /  from tools import X
        for m in re.finditer(r"^import\s+tools\.([a-z_0-9]+)", text, re.M):
            if m.group(1) in live:
                rows.append((m.group(1), tp.name, "import", ""))
        for m in re.finditer(r"^from\s+tools\s+import\s+([a-z_0-9, ]+)", text, re.M):
            for name in re.split(r"[,\s]+", m.group(1)):
                if name in live:
                    rows.append((name, tp.name, "from-tools-import", ""))
    out = REPO / "specs/073-residual-consolidation/results/a3-1-import-map.tsv"
    with out.open("w", encoding="utf-8", newline="\n") as f:
        f.write("module\ttest_file\tkind\tnames\n")
        for r in rows:
            f.write("\t".join(r) + "\n")
    mods = sorted({r[0] for r in rows})
    print(f"引用记录 {len(rows)}；涉及模块 {len(mods)}；测试文件 {len({r[1] for r in rows})}")
    print(f"→ {out.relative_to(REPO)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
