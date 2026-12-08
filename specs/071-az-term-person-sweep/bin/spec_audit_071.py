# -*- coding: utf-8 -*-
"""071 数字与引用审计（只读，可复跑）。

用途：071 的规模数字在三天内即漂移过一次（波次表 1,830→1,873）。本脚本把
spec 内的算术闭合与外部实测逐项对账，防止再出现“表内自洽、表外失效”。

检查三类：
  A 表内算术：键长／依据档／首现锚点／波次／池状态／池分层 的求和与合计行
  B 表外实测：zh／en／html 文件数、TBX 条目、候选池、测试数、学科分区数
  C 引用存在：spec 提到的 ADR 编号文件在位；自有任务号 40–71 连续

用法：
  python specs/071-az-term-person-sweep/bin/spec_audit_071.py
  python specs/071-az-term-person-sweep/bin/spec_audit_071.py --strict
退出码：0 全部闭合；1 有偏差（--strict 时）；2 路径缺失。
"""

import argparse
import collections
import glob
import json
import os
import re
import sys
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
SPEC = os.path.join(ROOT, "specs", "071-az-term-person-sweep", "spec.md")
OUT = os.path.join(ROOT, "specs", "071-az-term-person-sweep", "results")


def _write(path, text):
    root = Path(ROOT).resolve()
    target = Path(path).resolve()
    target.relative_to(root)
    with target.open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)


def num(s):
    return int(str(s).replace(",", ""))


def read(p):
    with open(p, encoding="utf-8", errors="replace") as f:
        return f.read()


def count_files(root, sub):
    main = dot = 0
    base = os.path.join(ROOT, root)
    for d in os.listdir(base):
        p = os.path.join(base, d)
        if len(d) != 1 or not os.path.isdir(p):
            continue
        for f in os.listdir(p):
            if not f.endswith(".md"):
                continue
            if "." in f[:-3]:
                dot += 1
            else:
                main += 1
    return main, dot


def grep_count(path, pat):
    return len(re.findall(pat, read(path), re.M))


def audit():
    t = read(SPEC)
    rows = []

    def add(name, got, want, detail=""):
        rows.append({"item": name, "spec": want, "actual": got,
                     "ok": got == want, "detail": detail})

    # A1 键长分布
    words = [num(x) for x in re.findall(r"(\d+) 词 ([\d,]+)", t)[0:0]]  # placeholder
    lens = [num(m.group(2)) for m in re.finditer(r"(\d+) 词 ([\d,]+)", t)]
    extra = re.search(r"13 词以上 ([\d,]+)（合计 ([\d,]+)）", t)
    add("键长分布求和", sum(lens) + (num(extra.group(1)) if extra else 0),
        num(extra.group(2)) if extra else 9244)

    # A2 依据分层（§1.3 四行）
    sec13 = t.split("### 1.3")[1].split("### 1.4")[0]
    tiers = [num(m.group(1)) for m in re.finditer(r"\| (?:学界惯例／通行|审定（术语在线／标准库）|其他／专名|权威译本) \| ([\d,]+) \|", sec13)]
    add("依据分层四档求和", sum(tiers), 9244, "行数 %d" % len(tiers))

    # A3 首现锚点（§1.4 五行）
    sec14 = t.split("### 1.4")[1].split("### 1.5")[0]
    firsts = [num(m.group(1)) for m in re.finditer(r"\| [^|]+ \| \*{0,2}([\d,]+)\*{0,2} \|", sec14)]
    add("首现锚点五行求和", sum(firsts), 9244, "行数 %d" % len(firsts))

    # A4 波次表
    waves = [num(m.group(2)) for m in re.finditer(r"W1-\d+ \| `([^`]+)` \| ([\d,]+)", t)]
    add("波次表 27 项求和", sum(waves), 1873, "项数 %d" % len(waves))

    # A5 池状态四行
    pool_sec = t.split("### 1.7")[1].split("### 1.8")[0]
    pnew = num(re.search(r"\| `new` \| \*\*([\d,]+)\*\* \|", pool_sec).group(1))
    pr = num(re.search(r"\| `rejected:…`[^|]*\| ([\d,]+) \|", pool_sec).group(1))
    pp = num(re.search(r"\| `published@日期` \| ([\d,]+) \|", pool_sec).group(1))
    po = num(re.search(r"\| 其他状态 \| ([\d,]+) \|", pool_sec).group(1))
    add("池状态四项求和", pnew + pr + pp + po, 71936)

    # A6 池分层 L1–L5
    l1 = num(re.search(r"\| L1 术语主战场[^|]*\|[^|]*\| ([\d,]+) \|", t).group(1))
    l2 = num(re.search(r"\| L2 人名 \|[^|]*\| ([\d,]+) \|", t).group(1))
    l3 = num(re.search(r"\| L3 书名／刊名 \|[^|]*\| ([\d,]+) \|", t).group(1))
    l4 = num(re.search(r"\| L4 引文 \|[^|]*\| ([\d,]+) \|", t).group(1))
    l5 = num(re.search(r"\| L5 原文 \|[^|]*\| \*\*([\d,]+)\*\* \|", t).group(1))
    add("池分层 L1–L5 求和", l1 + l2 + l3 + l4 + l5, pnew)
    add("L5 旧值残留（5,292）", t.count("5,292"), 0)

    # B1 文件数
    zh_main, zh_dot = count_files("zh", "")
    en_main, en_dot = count_files("en", "")
    add("zh 主件", zh_main, 1873)
    add("zh 点号", zh_dot, 16)
    add("en 主件", en_main, 1873)
    add("en 点号", en_dot, 545)
    pkgs = sum(1 for d in os.listdir(os.path.join(ROOT, "html"))
               if os.path.isfile(os.path.join(ROOT, "html", d, "index.html")))
    add("html 词条包", pkgs, 1873)

    # B2 TBX
    add("terms.tbx 概念条目", grep_count(os.path.join(ROOT, "baseline/termbase/terms.tbx"), r"<conceptEntry"),
        9244)
    add("persons.tbx 条目", grep_count(os.path.join(ROOT, "baseline/termbase/persons.tbx"), r"<conceptEntry"),
        4935)

    # B3 候选池
    pool = json.load(open(os.path.join(ROOT, "tasks/term-pool.json"), encoding="utf-8"))
    c = pool["candidates"]
    st = collections.Counter(x.get("status", "?") for x in c)
    actual = {
        "total": len(c),
        "new": st.get("new", 0),
        "published": sum(v for k, v in st.items() if k.startswith("published")),
        "rejected": sum(v for k, v in st.items() if k.startswith("rejected")),
    }
    actual["other"] = actual["total"] - actual["new"] - actual["published"] - actual["rejected"]
    add("池 total", actual["total"], pnew + pr + pp + po)
    add("池 new", actual["new"], pnew)
    add("池 rejected", actual["rejected"], pr)
    add("池 published", actual["published"], pp)
    add("池 other", actual["other"], po)

    # B4 测试数
    py = 0
    for p in glob.glob(os.path.join(ROOT, "tools", "tests", "*.py")):
        py += grep_count(p, r"^\s*def test_")
    rs = 0
    for p in glob.glob(os.path.join(ROOT, "sep-core", "**", "*.rs"), recursive=True):
        rs += grep_count(p, r"#\[test\]")
    add("Python 测试", py, 973)
    add("Rust 测试", rs, 309)

    # B5 学科分区
    secs = len(re.findall(r"^## ", read(os.path.join(ROOT, "zh/mu-lu-s.md")), re.M))
    add("mu-lu-s 二级分区", secs, 36)

    # C1 ADR 存在
    adrs = sorted({int(x) for x in re.findall(r"ADR-(\d{4})", t)})
    missing = [n for n in adrs
               if not glob.glob(os.path.join(ROOT, "rules", "adr", "%04d-*.md" % n))]
    add("ADR 引用文件缺失", len(missing), 0, ",".join(map(str, missing)))

    # C2 任务号连续（自有 40–71）
    ids = {int(x) for x in re.findall(r"\*\*T(\d{3})\*\*", t)}
    gaps = [n for n in range(40, 72) if n not in ids]
    add("任务号 40–71 缺号", len(gaps), 0, ",".join(map(str, gaps)))
    add("任务定义数", len(ids), 42)

    bad = [r for r in rows if not r["ok"]]
    return {"schema": "sep-spec-audit/1", "spec": "specs/071-az-term-person-sweep/spec.md",
            "checked": len(rows), "failed": len(bad), "rows": rows}


def to_md(rep):
    L = ["# 071 数字与引用审计\n",
         "对象：`specs/071-az-term-person-sweep/spec.md`；只读，可复跑。\n",
         "| 项 | spec | 实测 | 结果 | 备注 |", "| ---- | ---- | ---- | ---- | ---- |"]
    for r in rep["rows"]:
        L.append("| %s | %s | %s | %s | %s |" % (
            r["item"], r["spec"], r["actual"], "PASS" if r["ok"] else "FAIL", r["detail"]))
    L.append("\n汇总：%d 项，失败 %d。\n" % (rep["checked"], rep["failed"]))
    return "\n".join(L)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--strict", action="store_true")
    args = ap.parse_args()
    if not os.path.exists(SPEC):
        print("缺少 spec：%s" % SPEC, file=sys.stderr)
        return 2
    rep = audit()
    os.makedirs(OUT, exist_ok=True)
    _write(os.path.join(OUT, "audit-2026-12-04.json"), json.dumps(rep, ensure_ascii=False, indent=1) + "\n")
    _write(os.path.join(OUT, "audit-2026-12-04.md"), to_md(rep))
    print("检查 %d 项，失败 %d" % (rep["checked"], rep["failed"]))
    for r in rep["rows"]:
        if not r["ok"]:
            print("  FAIL %s：spec=%s 实测=%s %s" % (r["item"], r["spec"], r["actual"], r["detail"]))
    return 1 if (args.strict and rep["failed"]) else 0


if __name__ == "__main__":
    sys.exit(main())
