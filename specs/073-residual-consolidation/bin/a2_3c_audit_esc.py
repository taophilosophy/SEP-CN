# -*- coding: utf-8 -*-
"""073-A2.3c 逐条复核：en 中每处 `\\<…\\>` 回到上游 HTML 核对同文实体。

映射：en/<letter>/<slug>.md -> html/<slug>/index.html；
      en/<letter>/<slug>.<base>.md -> html/<slug>/<base>.html。
判定：精确（&lt;内容&gt; 原样）＞宽松（去 md 标记/HTML 标签后比对）＞未命中。
输出 TSV 到 results/a2-3c-patch-audit-esc.tsv；退出码 1 若有未命中。
"""

import pathlib
import re
import sys

REPO = pathlib.Path(__file__).resolve().parents[3]
ESC_RE = re.compile(r"(?<!\\)\\<([^<>]+)\\>")
TAG_STRIP = re.compile(r"<[^>]+>")
MD_MARK = re.compile(r"[*_`]")
WS = re.compile(r"\s+")


def html_candidates(en_rel: pathlib.Path) -> list[pathlib.Path]:
    """候选源：主件 index.html＋notes.html；点号补充件 <base>.html（先自身、再父件）。"""
    name = en_rel.name[:-3]  # 去 .md
    if "." in name:
        slug, base = name.split(".", 1)
        return [REPO / "html" / slug / f"{base}.html"]
    d = REPO / "html" / name
    return [d / "index.html", d / "notes.html"]


def main() -> int:
    rows = []
    miss = 0
    for p in sorted((REPO / "en").rglob("*.md")):
        text = p.read_text(encoding="utf-8", errors="replace")
        rel = p.relative_to(REPO).as_posix()
        for m in ESC_RE.finditer(text):
            line = text.count("\n", 0, m.start()) + 1
            content = m.group(1)
            hit = "未命中"
            for hp in html_candidates(p):
                if not hp.is_file():
                    continue
                # 上游实体常跨行（`&lt;insert\npresent time stamp&gt;`），先归一空白
                html = WS.sub(" ", hp.read_text(encoding="utf-8", errors="replace"))
                if f"&lt;{content}&gt;" in html:
                    hit = "精确"
                    break
                loose = MD_MARK.sub("", content)
                h2 = TAG_STRIP.sub("", html)
                if (loose and loose in h2) or (loose and TAG_STRIP.sub("", loose) in h2):
                    hit = "宽松"
            if hit == "未命中":
                miss += 1
            rows.append((rel, str(line), content[:80], hit))

    out = REPO / "specs/073-residual-consolidation/results/a2-3c-patch-audit-esc.tsv"
    with out.open("w", encoding="utf-8", newline="\n") as f:
        f.write("en_path\tline\tcontent\thtml_hit\n")
        for r in rows:
            f.write("\t".join(r) + "\n")
    from collections import Counter
    c = Counter(r[3] for r in rows)
    print(f"总 {len(rows)}，{dict(c)}，TSV -> {out.relative_to(REPO)}")
    return 0 if miss == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
