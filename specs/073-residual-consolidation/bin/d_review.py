# -*- coding: utf-8 -*-
"""073-D 组第二轮全量复核：独立复算 D1–D7（不复用 D 组自报结论）。

只读。逐项对事实源复算：两登记册、terms.tbx／persons.tbx、audit.jsonl、
rules/03 判例指针、D 组产物 TSV／MD；D3 冻结 27 组从并键提交的父版本重建。

用法：python specs/073-residual-consolidation/bin/d_review.py
退出码：0 全过；1 有不一致。
"""

import csv
import io
import os
import re
import subprocess
import sys
import xml.etree.ElementTree as ET

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
RES = os.path.join(ROOT, "specs", "073-residual-consolidation", "results")
NS = {"t": "urn:iso:std:iso:30042:ed-2"}
SPLIT = re.compile(r"[/／；、;，]")
YIZUO = re.compile(r'(?:亦作|又称|亦译)[“"]([^”"]{1,40})[”"]')
HALF = re.compile(r"^(.+)\(([^()]*)\)$")
FULL = re.compile(r"^(.+)（([^（）]*)）$")
CANON = re.compile(r"^撞形(豁免|改定|处置|残余并键) \d{4}-\d{2}-\d{2}：.+?(不合并|formerId 留痕)$")
D3_PARENT = "b6adaaaaa^"      # D3 并键提交的父版本（冻结 27 组的登记册状态）
D2_PARENT = "b50f6f6ae^"      # D1/D2 提交的父版本（4 个全角键的旧 id）

problems = []


def fail(msg):
    problems.append(msg)


def ok(cond, msg):
    if not cond:
        fail(msg)
    return cond


def main_forms(s):
    return [x.strip() for x in SPLIT.split(s.split("（")[0].strip()) if x.strip()]


def parse_table(text, kind):
    rows, in_fence = [], False
    for i, ln in enumerate(text.split("\n"), 1):
        s = ln.strip()
        if s.startswith("```") or s.startswith("~~~"):
            in_fence = not in_fence
            continue
        if in_fence or not s.startswith("| "):
            continue
        c = [x.strip() for x in s.strip("|").split("|")]
        if len(c) < 6:
            continue
        if c[0] == "键" and c[1] == "原文":
            continue
        if c[0] in ("原文", "term", "key") and c[2] in ("译法", "译文", "translation"):
            continue
        if all(set(x) <= set(":-— ") for x in c):
            continue
        rows.append({"line": i, "kind": kind, "key": c[0], "src": c[1], "trans": c[2],
                     "first": c[3], "basis": c[4], "date": c[5] if len(c) > 5 else ""})
    return rows


def read_registry():
    out = []
    for rel, kind in [("zh/shu-yu-biao.md", "术语"), ("zh/ren-ming-biao.md", "人名")]:
        out += parse_table(io.open(os.path.join(ROOT, rel), encoding="utf-8").read(), kind)
    return out


def git_show(rev_path):
    p = subprocess.run(["git", "-C", ROOT, "show", rev_path], capture_output=True,
                       text=True, encoding="utf-8")
    if p.returncode != 0:
        raise SystemExit(f"git show {rev_path} 失败：{p.stderr}")
    return p.stdout


def read_tbx(name):
    # 输入为本仓库受版本控制的 TBX，非外部不可信数据；不引入 defusedxml 依赖。
    tree = ET.parse(os.path.join(ROOT, "baseline", "termbase", name))  # nosemgrep: python.lang.security.use-defused-xml-parse
    out = {}
    for ce in tree.getroot().iter("{%s}conceptEntry" % NS["t"]):
        d = {"id": ce.get("id", "")}
        for desc in ce.findall("t:descrip", NS):
            d[desc.get("type")] = (desc.text or "").strip()
        terms = []
        for term in ce.iter("{%s}term" % NS["t"]):
            terms.append((term.text or "").strip())
        d["term"] = terms[0] if terms else ""
        if d.get("key"):
            out[d["key"]] = d
    return out


def read_tsv(name):
    return list(csv.DictReader(io.open(os.path.join(RES, name), encoding="utf-8"), delimiter="\t"))


def groups_of(rows):
    idx = {}
    for r in rows:
        for f in main_forms(r["src"]):
            idx.setdefault(f, []).append(r)
    return {f: rs for f, rs in idx.items() if len(rs) > 1}


# ---------- A 登记册 / TBX ----------
def check_registry(rows, terms, persons):
    print("== A 登记册与 TBX ==")
    n_t = sum(1 for r in rows if r["kind"] == "术语")
    n_p = sum(1 for r in rows if r["kind"] == "人名")
    ok(n_t == len(terms) == 9242, f"术语行 {n_t} / TBX {len(terms)}，应 9,242")
    ok(n_p == len(persons) == 4935, f"人名行 {n_p} / TBX {len(persons)}，应 4,935")
    md_keys = {r["key"] for r in rows}
    ok(md_keys == set(terms) | set(persons), "登记册键集合与 TBX 不一致")
    print(f"   rows={len(rows)} terms={n_t} persons={n_p}；键集合与 TBX 全等")


# ---------- B D4 表头与污染 ----------
def check_d4(rows):
    print("== B D4 表头污染 ==")
    t = io.open(os.path.join(ROOT, "zh/shu-yu-biao.md"), encoding="utf-8").read()
    p = io.open(os.path.join(ROOT, "zh/ren-ming-biao.md"), encoding="utf-8").read()
    n_header = t.count("| 键 | 原文 |")
    ok(n_header == 27, f"术语表分节表头应 27，实 {n_header}")
    gs = groups_of(rows)
    ok("原文" not in gs and "键" not in gs, "表头词仍成组")
    ok(len(gs) == 25, f"当前撞形组应 25，实 {len(gs)}")
    print(f"   术语分节表头={n_header}；当前组={len(gs)}；无「原文／键」假组")


# ---------- C D1 ----------
def check_d1(rows):
    print("== C D1 多义行 ==")
    poly = [r for r in rows if len(main_forms(r["src"])) >= 2]
    d1 = read_tsv("pool-d1.tsv")
    ok(len(poly) == 50, f"真实多义行应 50，实 {len(poly)}")
    ok(len(d1) == 50, f"pool-d1 应 50 行，实 {len(d1)}")
    want = {(r["kind"], r["key"], str(r["line"])) for r in poly}
    got = {(r["表"], r["键"], r["行"]) for r in d1}
    ok(want == got, f"D1 清单与真实多义行不一致：缺 {want - got} 多 {got - want}")
    for r in d1:
        if not all(r.get(k) for k in ("语境证", "域证", "译法证", "结论", "动作")):
            fail(f"D1 行 {r['行']} 三证／结论不齐")
    from collections import Counter
    cats = Counter(r["子类"] for r in d1)
    concl = Counter(r["结论"] for r in d1)
    ok(cats == {"V": 12, "P": 20, "N": 18}, f"D1 子类分布异常：{dict(cats)}")
    ok(concl == {"并键": 50}, f"D1 结论分布异常：{dict(concl)}")
    print(f"   真实多义=50；清单=50；V12/P20/N18；并键 50；三证齐全")


# ---------- D D2 ----------
def check_d2(rows, terms, persons):
    print("== D D2 键形与 formerId ==")
    keys = [r["key"] for r in rows]
    full = [k for k in keys if FULL.match(k)]
    ok(not full, f"全角括注键残留：{full}")
    half = [k for k in keys if HALF.match(k)]
    long_q = [k for k in half if len(HALF.match(k).group(2)) > 8]
    ok(len(long_q) == 168, f"存量长限定语应 168，实 {len(long_q)}")
    # 4 个 D2 新键：限定语 2–8 字 + formerId 指向父版本全角键
    parent = {d["id"]: d for d in read_tbx_from("b50f6f6ae^:baseline/termbase/persons.tbx").values()}
    new4 = [(k, d) for k, d in persons.items() if d.get("formerId")]
    ok(len(new4) == 4, f"人名 formerId 应 4，实 {len(new4)}")
    for k, d in new4:
        m = HALF.match(k)
        ok(bool(m), f"formerId 键不是半角括注：{k}")
        if m:
            ok(2 <= len(m.group(2)) <= 8, f"新键限定语超 2–8 字：{k}")
        old = parent.get(d["formerId"])
        ok(old is not None and FULL.match(old["key"] or "") is not None,
           f"formerId {d['formerId']} 未指向父版本全角键")
        if old:
            ok(old["key"].startswith(m.group(1)) if m else False,
               f"formerId 旧键基名不符：{old['key']} → {k}")
    # 术语 2 组合并的 formerId 指向父版本对应键
    tparent = {d["id"]: d for d in read_tbx_from("b6adaaaaa^:baseline/termbase/terms.tbx").values()}
    merges = [(k, d) for k, d in terms.items() if d.get("formerId")]
    ok(len(merges) == 2, f"术语 formerId 应 2（两组合并），实 {len(merges)}")
    for k, d in merges:
        ok(d["formerId"] in tparent, f"术语 formerId {d['formerId']} 不在父版本")
    print(f"   全角键 0；半角括注 {len(half)}；存量长限定语 168；人名 formerId 4/4；术语 formerId 2/2")


def read_tbx_from(spec):
    """git show 的 TBX 文本 → {id: entry}。"""
    text = git_show(spec)
    root = ET.fromstring(text)
    out = {}
    for ce in root.iter("{%s}conceptEntry" % NS["t"]):
        d = {"id": ce.get("id", "")}
        for desc in ce.findall("t:descrip", NS):
            d[desc.get("type")] = (desc.text or "").strip()
        out[d["id"]] = d
    return out


# ---------- E D3 ----------
def check_d3(rows, terms):
    print("== E D3 冻结 27 组 ==")
    pre = parse_table(git_show(f"{D3_PARENT}:zh/shu-yu-biao.md"), "术语")
    pre += parse_table(git_show(f"{D3_PARENT}:zh/ren-ming-biao.md"), "人名")
    g_pre = groups_of(pre)
    ok(len(g_pre) == 27, f"父版本撞形组应 27，实 {len(g_pre)}")
    d3 = read_tsv("d3-collisions.tsv")
    ok(len(d3) == 27, f"d3-collisions 应 27 行，实 {len(d3)}")
    ok({r["撞形"] for r in d3} == set(g_pre), "d3-collisions 撞形集合与父版本不一致")
    for r in d3:
        form = r["撞形"]
        if form.startswith("—"):
            ok(r["成员数"] == str(len(g_pre["—"])), f"组 22 成员数应为 {len(g_pre['—'])}，实 {r['成员数']}")
        else:
            mem = {x.strip() for x in r["成员键"].split("；") if x.strip()}
            ok(mem == {x["key"] for x in g_pre[form]}, f"组 {r['组']} {form} 成员不一致")
        ok(bool(CANON.match(r["规范句"])), f"组 {r['组']} 规范句不合体例：{r['规范句']}")
    # 判例表 27 行
    cases = io.open(os.path.join(RES, "d3-cases.md"), encoding="utf-8").read()
    case_rows = [ln for ln in cases.split("\n") if ln.startswith("| ") and "| # |" not in ln and "---" not in ln]
    ok(len(case_rows) == 27, f"d3-cases 应 27 行，实 {len(case_rows)}")
    ok("<!-- d3-collision-cases:start -->" in io.open(os.path.join(ROOT, "rules/03-terminology.md"),
                                                        encoding="utf-8").read(),
       "rules/03 缺判例表指针")
    # 规范句落 TBX：非“—”组每组至少一个成员（或并键目标）承载原句
    missing = []
    for r in d3:
        if r["撞形"].startswith("—"):
            continue
        need = r["规范句"]
        if need not in "\n".join(d.get("source", "") for d in terms.values()):
            missing.append(r["组"])
    ok(not missing, f"D3 规范句未落 TBX 的组：{missing}")
    # 2 组合并：from 消失、to 在位、audit 与 formerId 可追
    audits = [ln for ln in io.open(os.path.join(ROOT, "baseline/termbase/audit.jsonl"),
                                   encoding="utf-8") if '"action":"merge"' in ln]
    ok(len(audits) >= 2, "audit 缺 merge 记录")
    for ln in audits:
        import json
        a = json.loads(ln)
        ok(a["from"] not in {r["key"] for r in rows}, f"并键源键仍在册：{a['from']}")
        ok(a["to"] in {r["key"] for r in rows}, f"并键目标不在册：{a['to']}")
        ok(terms.get(a["to"], {}).get("formerId") == a["formerId"], f"formerId 与 audit 不符：{a['to']}")
    print(f"   父版本 27 组；判例表 27 行；组 22 成员 {len(g_pre['—'])}；规范句 26/26 落 TBX；merge 2")


# ---------- F D5 ----------
def check_d5(rows):
    print("== F D5 译法变体层 ==")
    idx = {}
    for r in rows:
        main = main_forms(r["trans"])
        alias = []
        for part in (r["trans"], r["basis"]):
            alias += [x.strip() for x in YIZUO.findall(part)]
        for f, kind in [(x, "主形") for x in main] + [(x, "亦作") for x in alias]:
            idx.setdefault(f, []).append((r["key"], kind))
    cands = {f for f, hits in idx.items() if len({k for k, _ in hits}) >= 2}
    d5 = read_tsv("d5-variants.tsv")
    ok(len(cands) == 251, f"独立复算候选形应 251，实 {len(cands)}")
    ok(len(d5) == 251, f"d5-variants 应 251 行，实 {len(d5)}")
    ok({r["中文形"] for r in d5} == cands, "D5 候选形集合与独立复算不一致")
    for r in d5:
        ok(bool(r.get("结论")) and bool(r.get("理由")), f"D5 形 {r['中文形']} 结论／理由缺失")
    from collections import Counter
    c = Counter(r["结论"] for r in d5)
    ok(c == {"豁免": 135, "处置": 98, "既有组": 12, "改定候选": 3, "误报": 3},
       f"D5 结论分布异常：{dict(c)}")
    print(f"   候选形 251；结论 135/98/12/3/3；0 未判")


# ---------- G D6 ----------
def check_d6(rows):
    print("== G D6 无原文归并行 ==")
    slash = [r for r in rows if "/" in r["key"]]
    na = [r for r in slash if r["src"] in ("—", "-")]
    d6 = read_tsv("d6-judgments.tsv")
    ok(len(slash) == 510, f"归并行应 510，实 {len(slash)}")
    ok(len(na) == 336, f"第二列—的归并行应 336，实 {len(na)}")
    ok(len(d6) == 336, f"d6-judgments 应 336 行，实 {len(d6)}")
    want = {(r["kind"], r["key"], str(r["line"])) for r in na}
    got = {(r["表"], r["键"], r["行"]) for r in d6}
    ok(want == got, f"D6 清单与真实归并行不一致：缺 {want - got} 多 {got - want}")
    for r in d6:
        ok(r.get("结论") == "不补" and r.get("理由"), f"D6 行 {r['行']} 结论／理由异常")
    from collections import Counter
    c = Counter(r["类别"] for r in d6)
    ok(c == {"书目": 156, "人名": 135, "英语术语": 38, "非英语查无": 6, "非英语原形": 1},
       f"D6 类别分布异常：{dict(c)}")
    rest = [r for r in slash if r["src"] not in ("—", "-")]
    ok(len(rest) == 174, f"第二列有原文的归并行应 174，实 {len(rest)}")
    print(f"   归并行 510；—行 336（判定 336，不补 336）；余 174；分类 156/135/38/6/1")


# ---------- H D7 ----------
def check_d7(rows):
    print("== H D7 收口 ==")
    p = subprocess.run([sys.executable, os.path.join(ROOT, "specs/073-residual-consolidation/bin/d7_check.py")],
                       cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    ok(p.returncode == 0, f"d7_check 失败：{p.stdout}\n{p.stderr}")
    gs = groups_of(rows)
    tab = {ln.split("|")[2].strip().replace("—（无原文）", "—") for ln in io.open(os.path.join(RES, "d3-cases.md"),
                                                      encoding="utf-8") if ln.startswith("| ")
           and "| # |" not in ln and "---" not in ln}
    ok(set(gs) <= tab, f"当前撞形组缺判例：{set(gs) - tab}")
    print("   判例表 27；当前 25 组全有判例；三清单 0 未判")


# ---------- I 写库总账 ----------
def check_writes(rows, terms, persons):
    print("== I 写库总账 ==")
    new_re = re.compile(r"撞形(?:豁免|改定|处置|残余并键) 2026-12-05：")
    news = sum(len(new_re.findall(d.get("source", ""))) for d in terms.values())
    ok(news == 22, f"2026-12-05 撞形规范句应 22 条，实 {news}")
    ok(len([d for d in terms.values() if d.get("formerId")]) == 2, "术语并键 formerId 应 2")
    ok(len([d for d in persons.values() if d.get("formerId")]) == 4, "D2 人名 formerId 应 4")
    concepts = [ln for ln in io.open(os.path.join(ROOT, "baseline/term-concepts.md"), encoding="utf-8")
                if ln.startswith("| ") and "---" not in ln and "| 键 |" not in ln]
    ok(len(concepts) == 2, f"概念行应 2，实 {len(concepts)}")
    import json
    fields = json.load(io.open(os.path.join(ROOT, "tools/data/subject-fields.json"), encoding="utf-8"))
    known = {x for x in (fields if isinstance(fields, list) else fields.get("flat", {}))}
    for ln in concepts:
        domain = ln.strip().strip("|").split("|")[2].strip()
        ok(domain in known, f"概念行学科域不在受控表：{domain}")
    print(f"   规范句 22；merge 2；rename 4；概念行 2；学科域均在受控表")


def main():
    rows = read_registry()
    terms = read_tbx("terms.tbx")
    persons = read_tbx("persons.tbx")
    check_registry(rows, terms, persons)
    check_d4(rows)
    check_d1(rows)
    check_d2(rows, terms, persons)
    check_d3(rows, terms)
    check_d5(rows)
    check_d6(rows)
    check_d7(rows)
    check_writes(rows, terms, persons)
    print()
    if problems:
        print(f"FAIL：{len(problems)} 项")
        for x in problems:
            print(" -", x)
        return 1
    print("OK：D1–D7 全部复算通过")
    return 0


if __name__ == "__main__":
    sys.exit(main())
