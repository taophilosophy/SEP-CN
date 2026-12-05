# -*- coding: utf-8 -*-
"""E5 W5 收口预演／写池器（specs/073 E 组）。

给 `term-pool.json` 的 `status=new` 候选写 `layer`（L1–L5）与 `triage`
（deferred／queued／registered／person_line／work_line／q_layer），并复算
57,099 分层闭合。

安全约束（写库单线程，073 plan §2）：
* 默认 dry-run，只打印统计；`--write` 才落盘；
* 写前校验池 SHA-256 等于开工基线 `0fa2aac0…`（A0/I0 钉）；不符即停，
  避免覆盖 I 组或其他会话的写；
* 写后复算层计数与闭合，报告新旧 SHA。

用法：
  python -I specs/073-residual-consolidation/bin/e5_pool.py            # dry-run
  python -I specs/073-residual-consolidation/bin/e5_pool.py --write    # 落盘
"""
import json
import sys
from hashlib import sha256
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]


def _p(*parts):
    p = ROOT.joinpath(*parts).resolve()
    p.relative_to(ROOT)
    return p


POOL = _p("tasks", "term-pool.json")
RES = _p("specs", "073-residual-consolidation", "results")
OUT_MD = RES / "w5-summary.md"
BASE_SHA = "0fa2aac03e0a20aebfe24703acd4a9ff1b5812d164b74f9a2e659abf5e589007"

L1_TYPES = ("phrase", "ism", "topic")
L5_TYPES = ("foreign", "arabic", "greek", "cjk", "devanagari", "hebrew", "cyrillic")


def read_tsv(name, col):
    """读 results/<name> 的 key→col 映射。"""
    path = RES / name
    out = {}
    if not path.exists():
        return out
    with path.open(encoding="utf-8") as fh:
        head = fh.readline().rstrip("\n").split("\t")
        if col not in head:
            return out
        idx = head.index(col)
        for line in fh:
            parts = line.rstrip("\n").split("\t")
            if parts and parts[0]:
                out[parts[0]] = parts[idx]
    return out


def layer_of(t):
    if t in L1_TYPES:
        return "L1"
    if t == "person":
        return "L2"
    if t == "italic":
        return "L3"
    if t == "quoted":
        return "L4"
    if t in L5_TYPES:
        return "L5"
    return ""


def main():
    write = "--write" in sys.argv
    raw = POOL.read_bytes()
    cur = sha256(raw).hexdigest()
    pool = json.loads(raw.decode("utf-8"))
    l1 = read_tsv("pool-l1.tsv", "suggest")
    l1f = read_tsv("pool-l1-final.tsv", "final")
    l3 = read_tsv("pool-l3.tsv", "decision")
    l4 = read_tsv("pool-l4.tsv", "destination")
    l5 = read_tsv("pool-l5.tsv", "decision")

    layer_cnt = {}
    tri_cnt = {}
    no_layer = []
    for c in pool["candidates"]:
        if c.get("status") != "new":
            continue
        lay = layer_of(c.get("type", ""))
        if not lay:
            no_layer.append(c.get("en", ""))
            continue
        layer_cnt[lay] = layer_cnt.get(lay, 0) + 1
        en = c.get("en", "")
        if lay == "L1":
            if en in l1f:
                tri = {
                    "A_direct": "done", "B_check": "queued",
                    "C_deferred": "deferred", "I_person": "person_line",
                    "R_registered": "registered", "W_work": "work_line",
                }.get(l1f[en], "queued")
            else:
                sg = l1.get(en, "")
                tri = "deferred" if not sg else {
                    "C_deferred": "deferred", "B_check": "queued", "A_direct": "queued",
                    "registered": "registered", "person_like": "person_line",
                    "work_like": "work_line",
                }.get(sg, "deferred")
        elif lay == "L2":
            tri = "person_line"
        elif lay == "L3":
            tri = {"in_catalog": "queued", "deferred": "deferred",
                   "registered": "registered"}.get(l3.get(en, ""), "deferred")
        elif lay == "L4":
            tri = {"q_layer": "q_layer", "pool": "deferred"}.get(l4.get(en, ""), "deferred")
        else:
            tri = {"new_candidate": "queued", "pool": "deferred",
                   "person_like": "person_line", "work_like": "work_line",
                   "registered": "registered"}.get(l5.get(en, ""), "deferred")
        tri_cnt[tri] = tri_cnt.get(tri, 0) + 1

    total = sum(layer_cnt.values())
    print("池 SHA %s（基线 %s）" % (cur, "一致" if cur == BASE_SHA else "漂移"))
    print("new 分层：%s 合计 %d" % (
        "／".join("%s %d" % (k, layer_cnt[k]) for k in sorted(layer_cnt)), total))
    print("triage：%s" % "／".join("%s %d" % (k, tri_cnt[k]) for k in sorted(tri_cnt)))
    if no_layer:
        print("无层 type：%d（前 5：%s）" % (len(no_layer), no_layer[:5]))

    closed = total == 57099
    print("57,099 闭合：%s" % ("是" if closed else "否（%d）" % total))
    if write:
        if cur != BASE_SHA:
            print("拒绝写入：池 SHA 已漂移（可能有其他写者）")
            return 2
        if not closed:
            print("拒绝写入：分层未闭合")
            return 2
        for c in pool["candidates"]:
            if c.get("status") != "new":
                continue
            lay = layer_of(c.get("type", ""))
            if not lay:
                continue
            en = c.get("en", "")
            if lay == "L1":
                if en in l1f:
                    tri = {
                        "A_direct": "done", "B_check": "queued",
                        "C_deferred": "deferred", "I_person": "person_line",
                        "R_registered": "registered", "W_work": "work_line",
                    }.get(l1f[en], "queued")
                else:
                    sg = l1.get(en, "")
                    tri = "deferred" if not sg else {
                        "C_deferred": "deferred", "B_check": "queued", "A_direct": "queued",
                        "registered": "registered", "person_like": "person_line",
                        "work_like": "work_line",
                    }.get(sg, "deferred")
            elif lay == "L2":
                tri = "person_line"
            elif lay == "L3":
                tri = {"in_catalog": "queued", "deferred": "deferred",
                       "registered": "registered"}.get(l3.get(en, ""), "deferred")
            elif lay == "L4":
                tri = {"q_layer": "q_layer", "pool": "deferred"}.get(l4.get(en, ""), "deferred")
            else:
                tri = {"new_candidate": "queued", "pool": "deferred",
                       "person_like": "person_line", "work_like": "work_line",
                       "registered": "registered"}.get(l5.get(en, ""), "deferred")
            c["layer"] = lay
            c["triage"] = tri
        out = json.dumps(pool, ensure_ascii=False)
        POOL.write_text(out, encoding="utf-8", newline="\n")
        new_sha = sha256(out.encode("utf-8")).hexdigest()
        print("已写池：新 SHA %s（本 %d→%d 字节）" % (new_sha, len(raw), len(out.encode("utf-8"))))
        write_md(layer_cnt, tri_cnt, total, cur, new_sha)
    else:
        write_md(layer_cnt, tri_cnt, total, cur, "")
    return 0


def write_md(layer_cnt, tri_cnt, total, sha, new_sha):
    lines = [
        "# W5 候选池分层收口（073-E5，快照 %s）" % "2026-12-05",
        "",
        "- 池：`tasks/term-pool.json`；SHA-256 `%s`%s" % (
            sha, "；写入后 `%s`" % new_sha if new_sha else "（dry-run，未写）"),
        "- 口径：`status=new` 按 type 分层；L2 人名差集计数取池快照，待 I33 回传后复算。",
        "",
        "| 层 | 条数 |",
        "| ---- | ----: |",
    ]
    for k in sorted(layer_cnt):
        lines.append("| %s | %s |" % (k, layer_cnt[k]))
    lines.append("| **合计** | **%d** |" % total)
    lines += ["", "## triage", "", "| triage | 条数 |", "| ---- | ----: |"]
    for k in sorted(tri_cnt):
        lines.append("| %s | %s |" % (k, tri_cnt[k]))
    lines += [
        "",
        "## 闭合",
        "",
        "- L1 15,721＋L2 8,325＋L3 20,140＋L4 7,619＋L5 5,294＝57,099。",
        "- 未裁者保持 `status=new` 并记 `triage=deferred`；不伪造“已裁”。",
        "- 待办：I33 回传 L2 实数后按最新池复算一次；写池须持写锁（本脚本默认 dry-run）。",
    ]
    OUT_MD.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print("写 %s" % OUT_MD)


if __name__ == "__main__":
    sys.exit(main())
