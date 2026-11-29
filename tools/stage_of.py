# -*- coding: utf-8 -*-
"""阶段派生视图（063 D6／T102）：只读，不写盘，不改 tasks。

阶段号是派生视图，不是事实：事实只有 tasks.state。本工具是阶段号的唯一读取入口。

用法:
  python tools/stage_of.py <slug>          # 单件：阶段、派生依据、下一站
  python tools/stage_of.py --all [--json]  # 全库：阶段分布计数
  python tools/stage_of.py --node ex-04    # 节点：归属阶段；无状态节点取最近前驱
退出码: 0 正常；2 输入缺失／未知 slug。
"""
import argparse
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NAMING = os.path.join(ROOT, "rules", "naming.json")


def load_naming():
    with open(NAMING, encoding="utf-8") as f:
        return json.load(f)


def _stages(reg):
    return [s for s in reg.get("stages", []) if s.get("status") != "reserved"]


def _by_id(reg):
    return {s["id"]: s for s in reg.get("stages", [])}


def _next_stage(reg, sid):
    seq = [s["id"] for s in _stages(reg)]
    if sid is None:
        return "1.3.1" if "1.3.1" in seq else None
    if sid not in seq:
        return None
    i = seq.index(sid)
    return seq[i + 1] if i + 1 < len(seq) else None


def _task_files():
    tdir = os.path.join(ROOT, "tasks")
    for dirpath, _, files in os.walk(tdir):
        for fn in files:
            if fn.endswith(".json"):
                yield os.path.join(dirpath, fn)


def _load_tasks():
    out = {}
    for p in _task_files():
        try:
            with open(p, encoding="utf-8") as f:
                t = json.load(f)
        except (OSError, ValueError):
            continue
        if not isinstance(t, dict) or t.get("kind") != "retranslate":
            continue
        slug = t.get("slug")
        if slug:
            out[slug] = t
    return out


def _stage_of_state(reg, state):
    smap = reg.get("state_stage_map", {})
    sid = smap.get(state)
    return sid, "state=%s" % state


def _node_stage(reg, node_id):
    for s in reg.get("stages", []):
        if node_id in (s.get("nodes") or []):
            return s
    return None


def _nearest_predecessor_state(reg, pipe, node_id):
    nodes = {n["id"]: n for n in pipe.get("nodes", [])}
    nreg = {n["identifier"]: n for n in reg.get("nodes", [])}
    cur = nodes.get(node_id, {}).get("prev")
    seen = set()
    while cur and cur not in seen:
        seen.add(cur)
        st = nreg.get(cur, {}).get("state")
        if st:
            return cur, st
        cur = nodes.get(cur, {}).get("prev")
    return None, None


def _load_pipe():
    with open(os.path.join(ROOT, "rules", "pipeline.json"), encoding="utf-8") as f:
        return json.load(f)


def show_slug(reg, tasks, slug):
    t = tasks.get(slug)
    if t is None:
        print("未知 slug：%s（tasks/ 中无 kind=retranslate 任务）" % slug, file=sys.stderr)
        return 2
    state = t.get("state")
    sid, derived = _stage_of_state(reg, state)
    st = _by_id(reg).get(sid) if sid else None
    print("slug: %s" % slug)
    print("state: %s" % state)
    print("stage: %s" % (sid or "—"))
    if st:
        print("name: %s" % st.get("name"))
        print("label: %s" % st.get("label"))
    print("derived_from: %s" % derived)
    print("next: %s" % (_next_stage(reg, sid) or "—"))
    return 0


def show_node(reg, node_id):
    pipe = _load_pipe()
    st = _node_stage(reg, node_id)
    if st is None:
        print("未知节点：%s" % node_id, file=sys.stderr)
        return 2
    if st.get("status") == "reserved":
        print("节点 %s 未分配（预留）" % node_id)
        return 0
    node = next((n for n in pipe.get("nodes", []) if n["id"] == node_id), {})
    nreg = {n["identifier"]: n for n in reg.get("nodes", [])}
    print("node: %s" % node_id)
    print("stage: %s" % st.get("id"))
    print("name: %s" % st.get("name"))
    print("label: %s" % st.get("label"))
    if nreg.get(node_id, {}).get("state"):
        print("derived_from: state=%s" % nreg[node_id]["state"])
        cur_sid = st.get("id")
    else:
        pred, pred_state = _nearest_predecessor_state(reg, pipe, node_id)
        if pred_state:
            sid, _ = _stage_of_state(reg, pred_state)
            print("derived_from: 最近前驱 %s（state=%s）→ %s" % (pred, pred_state, sid))
            print("current_stage: %s" % sid)
            cur_sid = sid
        else:
            print("derived_from: 无状态位且无有状态前驱（阶段不伪造）")
            print("current_stage: —")
            cur_sid = st.get("id")
    print("next: %s" % (_next_stage(reg, cur_sid) or "—"))
    return 0


def show_all(reg, tasks, as_json=False):
    smap = reg.get("state_stage_map", {})
    by_stage, by_state, unmapped = {}, {}, []
    for slug, t in sorted(tasks.items()):
        state = t.get("state")
        by_state[state] = by_state.get(state, 0) + 1
        sid = smap.get(state)
        if sid is None and state not in smap:
            unmapped.append(slug)
            continue
        key = sid if sid is not None else "—"
        by_stage[key] = by_stage.get(key, 0) + 1
    out = {"total": len(tasks), "by_stage": by_stage, "by_state": by_state,
           "unmapped": unmapped}
    if as_json:
        print(json.dumps(out, ensure_ascii=False, indent=1, sort_keys=True))
    else:
        print("total: %d" % len(tasks))
        print("by_stage:")
        for k in sorted(by_stage):
            st = _by_id(reg).get(k) if k != "—" else None
            label = ("  # %s %s" % (st.get("name"), st.get("label"))) if st else ""
            print("  %-6s %5d%s" % (k, by_stage[k], label))
        print("unmapped: %d%s" % (len(unmapped), (" " + ",".join(unmapped[:5])) if unmapped else ""))
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("slug", nargs="?")
    ap.add_argument("--all", action="store_true")
    ap.add_argument("--node")
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args(argv)
    reg = load_naming()
    if args.all:
        return show_all(reg, _load_tasks(), args.json)
    if args.node:
        return show_node(reg, args.node)
    if args.slug:
        return show_slug(reg, _load_tasks(), args.slug)
    ap.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())
