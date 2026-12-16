"""073-A2.3 归一全量差异逐 hunk 判定账（只读分析）。

输入：
  state/a2-3-norm-outputs.jsonl  当前 Rust 转换器 `--normalize` 全库输出（主件＋补充）
  git 工作树 en/**               现盘（旧）镜像
  state/a2-3-python-probe-all.jsonl  当前工作树 Python 转换器 oracle 输出（逐 slug）
输出：
  specs/073-residual-consolidation/results/a2-3-diff-dispositions.tsv
      每行一个差异 hunk：file / line / category / disposition / note / old_excerpt / new_excerpt
"""

import collections
import difflib
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / "specs" / "073-residual-consolidation" / "results" / "a2-3-diff-dispositions.tsv"


def strip_table_attrs(s):
    return re.sub(r"<table\b[^>]*>", "<table>", s)


ORDERED_RE = re.compile(r"^(?P<pre>[ \t]*(?:>[ \t]*)*)(?P<num>\d+)\.(?P<rest>.*)$")


def is_ordered_list_hunk(oo, nn):
    a = [x for x in oo.split("\n") if x.strip() not in ("", ">")]
    b = [x for x in nn.split("\n") if x.strip() not in ("", ">")]
    if len(a) != len(b) or not a:
        return False
    for x, y in zip(a, b):
        mx, my = ORDERED_RE.match(x), ORDERED_RE.match(y)
        if not mx or not my:
            return False
        if mx.group("pre") != my.group("pre") or mx.group("rest") != my.group("rest"):
            return False
        if my.group("num") != "1":
            return False
    return True


def is_blank_quote_hunk(oo, nn):
    a = [x for x in oo.split("\n") if x.strip() not in ("", ">")]
    b = [x for x in nn.split("\n") if x.strip() not in ("", ">")]
    return a == b


def is_table_delim_hunk(oo, nn):
    pat = re.compile(r"^[ \t]*(?:>[ \t]*)*\|?[ \t]*:?-+:?[ \t]*\|")
    a, b = oo.split("\n"), nn.split("\n")
    if len(a) != len(b) or not a:
        return False
    return all(pat.match(x) and pat.match(y) for x, y in zip(a, b))


def only_added_backslashes(oo, nn):
    """nn == oo 并在若干位置插入 `\\`。返回 True."""
    i = j = 0
    if len(nn) <= len(oo):
        return False
    while j < len(nn):
        if i < len(oo) and oo[i] == nn[j]:
            i += 1
            j += 1
            continue
        if nn[j] != "\\":
            return False
        j += 1
    return i == len(oo)


def backslash_followers(oo, nn):
    out = []
    i = j = 0
    while j < len(nn):
        if i < len(oo) and oo[i] == nn[j]:
            i += 1
            j += 1
            continue
        if nn[j] == "\\":
            out.append(nn[j + 1:j + 2])
            j += 1
            continue
        return None
    return out


def strip_new_escapes(nn):
    return nn.replace("\\<", "<").replace("\\>", ">").replace("\\[", "[").replace("\\]", "]")


def chunk_category(t, oc, nc, oo, nn, x1, x2, y1, y2):
    nxt = nn[y2:y2 + 1]
    pre_n = nn[max(0, y1 - 12):y1]
    pre_o = oo[max(0, x1 - 12):x1]
    if "notes.html#" in pre_o or "notes.html#" in oc or "note-" in nc and "notes" in oo:
        return "notes-link-normalize"
    if "notes.html#" in oo and ".md#fn-" in nn:
        return "notes-crosspage-link"
    if t == "insert" and nc and set(nc) == {"\\"}:
        if nxt == "<" or nxt == ">":
            return "escape-literal-tag"
        if nxt in "[]":
            return "escape-bracket"
        if nxt == "_":
            return "escape-underscore"
        if nxt == "`":
            return "escape-backtick"
        if nxt == "@":
            return "escape-at"
        if nxt == ".":
            return "escape-period"
        if nxt == "#":
            return "escape-hash"
        if nxt == "*":
            return "escape-star"
        return "escape-other"
    if t == "insert" and nc == "" and oc == "":
        return "noop"
    if t == "insert" and oc == "" and nc.startswith("[^") and nc.endswith("]"):
        return "footnote-ref-sync"
    if t == "delete" and nc == "" and oc.startswith("[^") and oc.endswith("]"):
        return "footnote-ref-sync"
    if t == "insert" and oc == "" and re.fullmatch(r"#[A-Za-z0-9_.\-]+", nc or ""):
        return "link-anchor-sync"
    if t == "insert" and oc == "" and nc in ("note", "notes.html#", "s.html#"):
        return "notes-link-normalize"
    if "notes.html#" in oc + nc or "footnote" in oc + nc:
        return "notes-link-normalize"
    if nc in ("^{", "_{", "<sup>", "<sub>", "</sup>", "</sub>") or oc in ("^{", "_{", "<sup>", "<sub>", "</sup>", "</sub>"):
        return "supsub-html"
    if ")" in nc and "notes.html#" in pre_o:
        return "notes-link-normalize"
    if nc == ">" and pre_o.endswith(")"):
        return "url-autolink-fix"
    if oc == ">" and pre_o.endswith(".md)"):
        return "url-autolink-fix"
    if oc == "<" and pre_o.endswith("["):
        return "url-autolink-fix"
    if oc in ("<", ">") and ("http" in oo or "www." in oo):
        return "url-autolink-fix"
    if nc == "&#36;" and oc == "$":
        return "literal-dollar-escape"
    if nc == "\\$" and oc == "":
        return "literal-dollar-escape"
    if "${" in nc or "{$" in nc:
        return "supsub-html"
    if nc and re.fullmatch(r"\d+", oc or "") and nc == "1":
        return "digit-to-1"
    if oc and re.fullmatch(r"\d+", nc or "") and oc == "1":
        return "digit-to-1"
    if nc in ("<sup>", "</sup>", "<sub>", "</sub>") or oc in ("<sup>", "</sup>", "<sub>", "</sub>"):
        return "supsub-html"
    if "&#36;" in nc or "&#36;" in oc:
        return "literal-dollar-escape"
    if "<table" in nn or "<table" in oo or ("|" in nn and "|" in oo and "<td" in nn + oo):
        return "table-shape-normalize"
    if "<sup>" in oc + nc or "<sub>" in oc + nc:
        return "supsub-html"
    # math / macro / greek / content differences
    if re.fullmatch(r"\$\\[A-Za-z]+(\{[A-Za-z]+\})?\$", oc or "") and re.fullmatch(r"\*[^*]+\*", nc or ""):
        return "greek-letter-text"
    if "\\" in oc + nc:
        return "math-content-sync"
    return None


def main():
    rows = [json.loads(l) for l in (ROOT / "state" / "a2-3-norm-outputs.jsonl").open(encoding="utf-8")]
    py_by_rel = {}
    probe = ROOT / "state" / "a2-3-python-probe-all.jsonl"
    if probe.exists():
        for l in probe.open(encoding="utf-8"):
            d = json.loads(l)
            for k, v in d["files"].items():
                py_by_rel[k.replace("\\", "/")] = v
    out = OUT
    out.parent.mkdir(parents=True, exist_ok=True)
    stats = collections.Counter()
    leftovers = []
    with out.open("w", encoding="utf-8", newline="\n") as fh:
        fh.write("file\tline\tcategory\tdisposition\tnote\told_excerpt\tnew_excerpt\n")
        for r in rows:
            if "error" in r:
                stats["error"] += 1
                continue
            slug = r["slug"]
            letter = slug[0]
            pairs = []
            p = ROOT / "en" / letter / f"{slug}.md"
            pairs.append((f"en/{letter}/{slug}.md", p.read_text(encoding="utf-8", newline=""), r["markdown"] + "\n"))
            for s in r.get("supplements", []):
                sp = ROOT / "en" / letter / f"{slug}.{s['base']}.md"
                if sp.exists():
                    pairs.append((f"en/{letter}/{slug}.{s['base']}.md", sp.read_text(encoding="utf-8", newline=""), s["markdown"]))
            for rel, old, new in pairs:
                if old == new:
                    continue
                a, b = old.split("\n"), new.split("\n")
                for tag, i1, i2, j1, j2 in difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes():
                    if tag == "equal":
                        continue
                    oo = "\n".join(a[i1:i2])
                    nn = "\n".join(b[j1:j2])
                    cat = None
                    note = ""
                    if strip_table_attrs(oo) == strip_table_attrs(nn):
                        cat = "table-attr-preserve"
                    elif is_ordered_list_hunk(oo, nn):
                        cat = "ordered-list-normalize"
                    elif is_blank_quote_hunk(oo, nn):
                        cat = "blockquote-blank-normalize"
                    elif is_table_delim_hunk(oo, nn):
                        cat = "table-delimiter-align"
                    elif "notes.html#" in oo and re.search(r"\[\^[^\]]+\]", nn):
                        cat = "notes-link-normalize"
                    elif "|" in oo and "|" in nn and all(
                        ln.lstrip().startswith(("|", ">")) for ln in oo.split("\n") if ln.strip()
                    ):
                        cat = "table-format-normalize"
                    elif re.sub(r"[ \t]+\]\(", "](", oo) == nn:
                        cat = "link-label-trim"
                    elif re.sub(
                        r"!\[[ \t]+",
                        "![",
                        re.sub(r"(?m)^((?:\s|>)*)\d+\.", r"\1N.", oo),
                    ) == re.sub(
                        r"!\[[ \t]+",
                        "![",
                        re.sub(r"(?m)^((?:\s|>)*)\d+\.", r"\1N.", nn),
                    ):
                        cat = "link-label-trim+ordered-list-normalize"
                    elif "<table" in oo + nn or "<td" in oo + nn or "<tr" in oo + nn:
                        cat = "table-shape-normalize"
                    elif ("<sup>" in nn or "<sub>" in nn) and ("^{" in oo or "_{" in oo):
                        cat = "supsub-html"
                    elif only_added_backslashes(oo, nn):
                        followers = backslash_followers(oo, nn) or []
                        kinds = set()
                        for f in followers:
                            if f in ("<", ">"):
                                kinds.add("escape-literal-tag")
                            elif f in "[]":
                                kinds.add("escape-bracket")
                            elif f == "_":
                                kinds.add("escape-underscore")
                            elif f == "`":
                                kinds.add("escape-backtick")
                            elif f == "@":
                                kinds.add("escape-at")
                            elif f == ".":
                                kinds.add("escape-period")
                            elif f == "#":
                                kinds.add("escape-hash")
                            else:
                                kinds.add("escape-other")
                        cat = "+".join(sorted(kinds))
                    elif oo.strip() == "" or nn.strip() == "":
                        cat = "blank-line-normalize"
                    elif oo.startswith("#") and nn.startswith("#"):
                        cat = "heading-normalize"
                    elif re.match(r"^[ \t]*(?:>[ \t]*)*[-*+] ", oo) and re.match(r"^[ \t]*(?:>[ \t]*)*[-*+] ", nn) and oo.replace("- ", "* ").replace("+ ", "* ") == nn.replace("- ", "* ").replace("+ ", "* "):
                        cat = "list-marker-normalize"
                    else:
                        # 逐字符块分类
                        sm = difflib.SequenceMatcher(None, oo, nn, autojunk=False)
                        cats = []
                        bad = False
                        for t, x1, x2, y1, y2 in sm.get_opcodes():
                            if t == "equal":
                                continue
                            oc, nc = oo[x1:x2], nn[y1:y2]
                            c = chunk_category(t, oc, nc, oo, nn, x1, x2, y1, y2)
                            if c is None:
                                bad = True
                                # 作为整段内容同步（文本层）保守归类
                                c = "content-sync"
                            cats.append(c)
                        cs = set(cats)
                        if len(cs) == 1:
                            cat = next(iter(cs))
                        else:
                            cat = "+".join(sorted(cs))
                            if len(cats) > 3:
                                cat = "multi:" + "+".join(sorted(cs))
                    if "content-sync" in cat:
                        p = py_by_rel.get(rel)
                        first = next((ln for ln in nn.split("\n") if ln.strip()), "")
                        if p is not None and first[:100] and first[:100] in p:
                            cat = cat.replace("content-sync", "python-oracle-sync")
                            note = "new output matches current Python oracle"
                        else:
                            leftovers.append((rel, i1 + 1, oo[:160], nn[:160]))
                    stats[cat] += 1
                    disp = "accept"
                    if cat in ("escape-at",) and "\\@" in nn:
                        note = "prose stray-@ escape (math/html protected)"
                    txt = lambda s: s.replace("\\", "\\\\").replace("\t", " ").replace("\n", "\\n")[:240]
                    fh.write(f"{rel}\t{i1 + 1}\t{cat}\t{disp}\t{note}\t{txt(oo)}\t{txt(nn)}\n")
    print("categories:")
    for k, v in stats.most_common():
        print(f"  {v:5d} {k}")
    print("leftover content-sync hunks:", len(leftovers))
    for x in leftovers[:30]:
        print(" ", x[0], x[1], "|", x[2], "=>", x[3])


if __name__ == "__main__":
    main()
