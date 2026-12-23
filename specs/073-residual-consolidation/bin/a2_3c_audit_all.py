# -*- coding: utf-8 -*-
"""073 既有补丁逐条复核：补丁池 4 条、notes 链接、有序列表，回 HTML／en 双侧取证。

输出 results/a2-3c-patch-audit-all.tsv（逐条）与终端汇总。
退出码 1 若有判定不过。
"""

import pathlib
import re
import sys
from collections import Counter

REPO = pathlib.Path(__file__).resolve().parents[3]
PATCH_DIR = REPO / "baseline" / "en-patches"

# 补丁池：id -> (slug, find, replace, en 侧证据函数说明, en 证据判定)
PATCHES = [
    ("P-001", "incommensurability", "Einstein1949b", "Einstein 1949b"),
    ("P-002", "lakatos", "Lakatos1978a", "Lakatos 1978a"),
    ("P-003", "yorck", "pp.23", "pp. 23"),
]


def en_path(slug: str) -> pathlib.Path:
    return REPO / "en" / slug[0] / f"{slug}.md"


def main() -> int:
    rows = []
    bad = 0

    # 1) 补丁池（3 条文字类，逐条 HTML find/replace＋en 效果）
    for pid, slug, find, repl in PATCHES:
        html = (REPO / "html" / slug / "index.html").read_text(encoding="utf-8", errors="replace")
        en = en_path(slug).read_text(encoding="utf-8", errors="replace")
        n_find = html.count(find)
        ok = n_find == 1 and repl in en and find not in en
        rows.append((pid, slug, f"HTML find={n_find}(expect 1)", f"en repl存在={repl in en}, find残留={find in en}", "通过" if ok else "不过"))
        bad += 0 if ok else 1

    # P-005：结构错位（en 侧以 md 形态核）
    aug_en = en_path("augustine").read_text(encoding="utf-8", errors="replace")
    aug_html = (REPO / "html" / "augustine" / "index.html").read_text(encoding="utf-8", errors="replace")
    ok = aug_html.count("<h4>Spanish</h4> </li>") == 1 and "#### Spanish" in aug_en
    rows.append(("P-005", "augustine", "HTML find=1(expect 1)", "en #### Spanish 独立成节", "通过" if ok else "不过"))
    bad += 0 if ok else 1

    # 2) notes 链接：HTML 侧每条本件 notes.html#note-N，查对应 en 件的脚注引用/定义
    # 归属：index.html/notes.html → 主件；<base>.html → <slug>.<base>.md；
    # 绝对 URL（.../entries/<other>/notes.html#...）是跨条目外链，不参与本件判定。
    ABS_URL = re.compile(r"https?://[^\s\"]+")
    stat = Counter()
    uncovered = 0
    for hp in sorted((REPO / "html").rglob("*.html")):
        raw = hp.read_text(encoding="utf-8", errors="replace")
        html = ABS_URL.sub(" ", raw)  # 剔除外链后再提取本件 notes 锚点
        refs = set(re.findall(r"notes\.html#(note-[A-Za-z0-9_-]+)", html))
        if not refs:
            continue
        slug_dir, stem = hp.parent.name.split(".")[0], hp.stem
        if stem in ("index", "notes"):
            ep = en_path(slug_dir)
        else:
            ep = REPO / "en" / slug_dir[0] / f"{slug_dir}.{stem}.md"
        if not ep.is_file():
            continue
        en = ep.read_text(encoding="utf-8", errors="replace")
        for ref in sorted(refs):
            has_ref = f"[^{ref}]" in en
            has_def = bool(re.search(rf"^\[\^{ref}\]:", en, re.M))
            resid = f"notes.html#{ref}" in en
            verdict = "脚注引用" if has_ref and not resid else ("残留链接" if resid else "未体现")
            stat[verdict] += 1
            if verdict == "未体现":
                uncovered += 1
                rows.append(("notes", f"{slug_dir}/{stem}", f"HTML notes.html#{ref}", "en 无引用/定义", "登记待查"))
    rows.append(("notes-summary", "-", f"本件 notes 链接 {sum(stat.values())} 条", str(dict(stat)), "汇总"))
    bad += uncovered

    # 3) 有序列表：本轮重生成件的 en 无递增编号残留
    for slug in ["ibn-rushd-natural", "truthmakers", "kant-religion", "heytesbury"]:
        ep = en_path(slug)
        if not ep.is_file():
            continue
        en = ep.read_text(encoding="utf-8", errors="replace")
        inc = [ln for ln in en.splitlines() if re.match(r"^\s*(>\s*)*([2-9]|\d\d+)\.\s", ln)]
        rows.append(("list", slug, "HTML <ol> 已转换", f"en 递增编号行 {len(inc)}", "通过" if not inc else "不过"))
        bad += 0 if not inc else 1

    out = REPO / "specs/073-residual-consolidation/results/a2-3c-patch-audit-all.tsv"
    with out.open("w", encoding="utf-8", newline="\n") as f:
        f.write("kind\tslug\thtml_side\ten_side\tverdict\n")
        for r in rows:
            f.write("\t".join(r) + "\n")
    print(f"行 {len(rows)}，不过 {bad}；TSV -> {out.relative_to(REPO)}")
    print("notes 汇总:", dict(stat))
    return 0 if bad == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
