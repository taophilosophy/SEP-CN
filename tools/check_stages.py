# -*- coding: utf-8 -*-
"""管线判据登记表核对（ADR-0068：rules/pipeline.json 为判据唯一事实源）。

七谓词（全部只读，A11 判官只读）：
  S1 链闭合   prev 链首/链尾唯一、无环、无悬挂、覆盖全部节点
  S2 判据唯一 每个判据至多一个硬拦节点（gate_owner），且与 criteria_owner 双向一致
  S3 强制集   mandatory_minimum 是节点子集，且含 sg-01/sg-02/sg-03（原 R1–R3）
  S4 类型值域  type ∈ {pipe,stage,review,format}；review 必须属强制集
  S5 承载体   判据承载体可解析；硬拦判据不由告警级承载
  S6 对象域   判据对象域登记；节点 object_class 覆盖其判据域
  S7 命名词表 rules/naming.json 自洽、与 pipeline 一一对应、号段与 seg 一致、
              历史 journal 节点值与任务状态名均可经别名归一（ADR-0080）

用法: python tools/check_stages.py [--json]
退出码: 0 全绿；1 有违例；2 输入缺失（A12 禁静默兜底）。
"""

import argparse
import json
import os
import re
import subprocess
import sys

# 就地重配置编码：不替换 sys.stdout 对象，避免被 unittest 等宿主导入时缓冲区已关闭
try:
    sys.stdout.reconfigure(encoding="utf-8")
except (AttributeError, ValueError, OSError):
    pass

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PIPE = os.path.join(ROOT, "rules", "pipeline.json")
TYPES = {"pipe", "stage", "review", "format"}
SIGNOFF = frozenset(("sg-01", "sg-02", "sg-03"))
SEG_PREFIX = {"seg1": ("ex",), "seg2": ("tr",), "seg3": ("rv", "sg")}
STAGE_STATUS = {"accepted", "registered", "active", "reserved", "retired"}
CAMPAIGN_STATUS = {"registered", "active", "retired"}
MARK_STATUS = {"live", "retired"}
RESERVED_IDS = (
    ["1.%d" % i for i in range(4, 10)]
    + ["2.%d" % i for i in range(6, 10)]
    + ["3.%d" % i for i in range(10, 20)]
    + ["4.%d" % i for i in range(4, 10)]
)
EX_LODGING = {"ex-01": "1.2.1", "ex-02": "1.2.2", "ex-03": "1.2.3", "ex-04": "1.3.3", "ex-05": "1.3.4"}
STAGE_RE = re.compile(r"^[1-9]\.[0-9]{1,2}(\.[0-9]{1,2})?$")
CAMPAIGN_RE = re.compile(r"^specs/[0-9]{3}$")
STAGE_TOKEN_RE = STAGE_RE
CAMPAIGN_TOKEN_RE = re.compile(r"^(campaign\.[a-z][a-z0-9-]*|specs/[0-9]{3})$")
STD_TOKEN_RE = re.compile(r"(?:ISO(?:/IEC)?(?:/IEEE)?|GB(?:/T)?|CY/T)\s*[0-9]+(?:\.[0-9]+)?")


def load_pipeline(path=PIPE):
    if not os.path.exists(path):
        return None
    with open(path, "rb") as f:
        return json.loads(f.read().decode("utf-8"))


def _journal_node_values():
    """journal 中出现过的全部 node 值（只读；S7 用于验证别名可解析）。"""
    vals = set()
    jdir = os.path.join(ROOT, "journal")
    for dirpath, _, files in os.walk(jdir):
        for fn in files:
            if not fn.endswith(".ndjson"):
                continue
            try:
                with open(os.path.join(dirpath, fn), encoding="utf-8") as fh:
                    for line in fh:
                        line = line.strip()
                        if not line:
                            continue
                        try:
                            ev = json.loads(line)
                        except ValueError:
                            continue
                        if ev.get("node"):
                            vals.add(ev["node"])
            except OSError:
                continue
    return vals


def _task_state_values():
    """tasks/ 中词条任务（kind=retranslate）出现过的 state 值（S7 用）。

    词汇表维护与每日例行检查等非词条任务有自己的状态词（如 checked），不属管线
    状态机（ADR-0068 只覆盖 retranslate），故不纳入。
    """
    vals = set()
    tdir = os.path.join(ROOT, "tasks")
    for dirpath, _, files in os.walk(tdir):
        for fn in files:
            if not fn.endswith(".json"):
                continue
            try:
                with open(os.path.join(dirpath, fn), encoding="utf-8") as fh:
                    t = json.load(fh)
            except (OSError, ValueError):
                continue
            if isinstance(t, dict) and t.get("state") and str(t.get("kind") or "") == "retranslate":
                vals.add(t["state"])
    return vals


def check(pipe, naming_path=None, journal_nodes=None, task_states=None, stage_track=True):
    """纯函数：对 pipeline dict 求值，返回 hits 列表。

    S7 默认读 rules/naming.json 与磁盘 journal/tasks；单测可注入 naming_path／
    journal_nodes／task_states 以免依赖工作区现状。
    """
    nodes = pipe.get("nodes", [])
    by = {n["id"]: n for n in nodes}
    ids = set(by)
    mand = set(pipe.get("mandatory_minimum", {}).get("nodes", []))
    owner = {k: v for k, v in pipe.get("criteria_owner", {}).items() if k != "note"}

    hits = []

    def rec(code, name, ok, detail=""):
        hits.append({"code": code, "name": name, "ok": bool(ok), "detail": detail})

    # ---- S1 链闭合 ----
    heads = [i for i in by if not by[i].get("prev")]
    tails = [i for i in by if i not in {n.get("prev") for n in nodes}]
    rec("S1", "链首唯一", len(heads) == 1, "链首=%s" % heads)
    rec("S1", "链尾唯一", len(tails) == 1, "链尾=%s" % tails)

    cyc = []
    for start in by:
        path, cur = [], start
        while cur and cur not in path:
            path.append(cur)
            cur = by.get(cur, {}).get("prev")
        if cur:
            cyc.append(path)
    rec("S1", "无环", not cyc, "环=%s" % (cyc[:2] if cyc else "无"))

    dangling = [n["id"] for n in nodes if n.get("prev") and n["prev"] not in ids]
    rec("S1", "prev 无悬挂", not dangling, "悬挂=%s" % (dangling or "无"))

    # ---- S2 判据唯一 ----
    hard = {}
    for n in nodes:
        if n.get("gate_owner"):
            for g in n.get("criteria", []):
                hard.setdefault(g, []).append(n["id"])
    multi = {g: v for g, v in hard.items() if len(v) > 1}
    rec("S2", "判据硬拦唯一", not multi, "多挂=%s" % (multi or "无"))

    unreg, back = [], []
    for n in nodes:
        if not n.get("gate_owner"):
            continue
        for g in n.get("criteria", []):
            if g not in owner or n["id"] not in owner[g]:
                unreg.append("%s:%s" % (n["id"], g))
    for g, ns in owner.items():
        for nid in ns:
            if nid not in by or g not in by[nid].get("criteria", []):
                back.append("%s->%s" % (g, nid))
    rec("S2", "硬拦判据已登记", not unreg, "未登记=%s" % (unreg or "无"))
    rec("S2", "登记表反向完备", not back, "悬挂=%s" % (back or "无"))

    # ---- S3 强制集 ----
    rec("S3", "强制集是节点子集", mand <= ids, "越界=%s" % sorted(mand - ids))
    rec("S3", "终审三节点在强制集内", SIGNOFF <= mand, "差集=%s" % sorted(SIGNOFF - mand))

    # ---- S4 类型值域 ----
    badtype = [n["id"] for n in nodes if n.get("type") not in TYPES]
    rec("S4", "type 值域合法", not badtype, "非法=%s" % (badtype or "无"))
    lax = [n["id"] for n in nodes if n.get("type") == "review" and n["id"] not in mand]
    rec("S4", "review 必属强制", not lax, "非强制=%s" % (lax or "无"))

    # ---- S5 判据承载体（2026-11-18 补：判据名 ≠ 工具名的情形须显式登记）----
    # 动机：`errata_check` 曾是 check_pairs 的一个轴、`markdownlint` 是 CI 外部工具、
    # `ci_all` 是聚合门禁——三者都不存在同名 tools/*.py，S2 却只查"登记双向一致"，
    # 于是"登记完备"与"有真实承载体"被混为一谈，判据可悬空登记而全绿通过。
    carriers = {k: v for k, v in pipe.get("criteria_carrier", {}).items() if k != "note"}

    def _carrier_ok(name):
        """返回 (resolved, detail)：承载体能否落到真实文件/规则。"""
        c = carriers.get(name)
        if c is None:
            # 缺省承载体＝同名本地工具
            path = os.path.join(ROOT, "tools", "%s.py" % name)
            return (os.path.exists(path), "tools/%s.py%s" % (name, "" if os.path.exists(path) else "（不存在）"))
        kind = c.get("kind")
        if kind == "axis":
            host = c.get("of")
            path = os.path.join(ROOT, "tools", "%s.py" % host)
            if not os.path.exists(path):
                return (False, "轴宿主 tools/%s.py 不存在" % host)
            # 规则名须真出现在宿主源码里（防"登记了一个不存在的轴"）
            try:
                with open(path, encoding="utf-8") as fh:
                    src = fh.read()
            except OSError:
                return (False, "轴宿主不可读")
            rule = c.get("rule") or ""
            return (bool(rule) and rule in src, "%s#%s%s" % (host, rule, "" if rule in src else "（宿主内无此规则）"))
        if kind == "external":
            cfg = c.get("config")
            wf = c.get("workflow")
            miss = [x for x in (cfg, wf) if x and not os.path.exists(os.path.join(ROOT, x))]
            return (not miss, "external:%s%s" % (cfg or wf, "" if not miss else "（缺 %s）" % ",".join(miss)))
        if kind == "manual":
            # 人工审核判据：无工具承载体，凭据为签字（ADR-0079 S6 补登记）
            return True, "manual:%s" % (c.get("note") or "")
        if kind == "aggregate":
            host = c.get("of")
            # 显式 carrier（Rust 聚合门等）；缺省仍按 tools/<host>.py 解析。
            carrier = c.get("carrier")
            rel = carrier or os.path.join("tools", "%s.py" % host)
            if ".." in rel.replace("\\", "/").split("/"):
                return (False, "aggregate:%s（carrier 越界）" % host)
            path = os.path.join(ROOT, rel)
            return (os.path.exists(path), "aggregate:%s" % host)
        if kind == "rust":
            # Rust 承载体（073-A3.1）：Python 对件删除后判据由 sep-core 源码承接
            rel = c.get("path") or ""
            if not rel or ".." in rel.replace("\\", "/").split("/"):
                return (False, "rust:path 缺失或越界")
            return (os.path.isfile(os.path.join(ROOT, rel)), "rust:%s" % rel)
        return (False, "未知 carrier kind=%s" % kind)

    dangling_carrier = []
    for g in sorted(owner):
        ok, detail = _carrier_ok(g)
        if not ok:
            dangling_carrier.append("%s->%s" % (g, detail))
    rec("S5", "判据承载体可解析", not dangling_carrier, "悬挂=%s" % (dangling_carrier or "无"))

    # 硬拦级判据不得由告警级承载体承担（"声明硬拦、实际不拦"）
    level_bad = []
    hard_gates = {g for n in nodes if n.get("gate_owner") for g in n.get("criteria", [])}
    for g in sorted(hard_gates):
        c = carriers.get(g)
        lvl = (c or {}).get("level", "hard")
        if lvl != "hard":
            level_bad.append("%s（硬拦位，承载体 level=%s）" % (g, lvl))
    rec("S5", "硬拦判据不由告警级承载", not level_bad, "不符=%s" % (level_bad or "无"))

    # ---- S6 对象域双登记（ADR-0079 补记，2026-11-25 用户批准）----
    domains = {k: v for k, v in pipe.get("criteria_domain", {}).items() if k != "note"}
    undeclared = [g for g in sorted(owner) if g not in domains]
    rec("S6", "判据对象域已登记", not undeclared, "未登记=%s" % (undeclared or "无"))

    class_bad, overload = [], []
    for n in nodes:
        crit = [g for g in n.get("criteria", []) if g]
        if not crit:
            continue
        oc = n.get("object_class")
        if len(crit) > 1 and not oc:
            class_bad.append("%s：多判据未声明 object_class" % n["id"])
            continue
        ocs = set(oc if isinstance(oc, list) else [oc]) if oc else set()
        miss = [g for g in crit if domains.get(g) not in ocs]
        if miss:
            class_bad.append("%s：%s 的 domain 不在 object_class %s" % (n["id"], ",".join(miss), sorted(ocs)))
        if len(ocs) > 3:
            overload.append("%s=%d" % (n["id"], len(ocs)))
    rec("S6", "节点对象类覆盖判据域", not class_bad, "不符=%s" % (class_bad or "无"))
    rec("S6", "节点对象类未过载（提示，≤3）", True, "过载=%s" % (overload or "无"))

    # ---- S7 命名词表（ADR-0080：identifier／name／state 三层分离）----
    # 动机：旧命名把标识与名称压成一个字符串（s2.4、global、S3），于是“改语义名”等于
    # “改标识”，历史 journal（只追加，P5）就成了改名的锁死项。三层分离后改名只动
    # name／label。本谓词是分离不被悄悄放弃的哨兵：登记表缺项、号段越界、
    # 历史节点名解析不了、状态名游离在别名表外，一律红。
    try:
        from tools import naming_lib
    except ImportError:  # 直连脚本运行（无包路径）
        sys.path.insert(0, ROOT)
        from tools import naming_lib
    npath = naming_path or naming_lib.REGISTRY_PATH
    try:
        reg = naming_lib.load(npath)
        v_errs = naming_lib.validate(npath)
    except (RuntimeError, ValueError, OSError) as exc:
        rec("S7", "登记表自洽", False, "rules/naming.json 不可读：%s" % exc)
        return hits
    rec("S7", "登记表自洽", not v_errs, "违例=%s" % (v_errs[:4] or "无"))

    reg_ids = [n["identifier"] for n in reg.get("nodes", [])]
    missing = sorted(set(ids) - set(reg_ids))
    extra = sorted(set(reg_ids) - set(ids))
    rec(
        "S7",
        "登记表与管线一一对应",
        not missing and not extra,
        "未登记=%s；无对应节点=%s" % (missing or "无", extra or "无"),
    )

    seg_bad = []
    for n in nodes:
        nid = n["id"]
        if "-" not in nid:
            seg_bad.append("%s：非 identifier 形态" % nid)
            continue
        prefix = nid.split("-")[0]
        allow = SEG_PREFIX.get(n.get("seg") or "", ())
        if allow and prefix not in allow:
            seg_bad.append("%s：号段 %s 与 seg %s 不符" % (nid, prefix, n.get("seg")))
    rec("S7", "号段与管线段一致", not seg_bad, "不符=%s" % (seg_bad or "无"))

    dup = [n["id"] for n in nodes if "label" in n or "name" in n]
    rec(
        "S7",
        "命名属性不在管线重复",
        not dup,
        "重复=%s（label／name 归 rules/naming.json，管线只放判据）" % (dup or "无"),
    )

    unresolved = sorted(
        {
            v
            for v in (journal_nodes if journal_nodes is not None else _journal_node_values())
            if naming_lib.try_identifier(v) is None
        }
    )
    rec("S7", "历史节点名可归一", not unresolved, "解析失败=%s" % (unresolved or "无"))

    known = set(reg.get("non_node_states", [])) | set(naming_lib.all_states()) | set(reg.get("state_aliases", {}))
    stray = sorted({s for s in (task_states if task_states is not None else _task_state_values()) if s not in known})
    rec("S7", "任务状态名在词表内", not stray, "游离=%s" % (stray or "无"))

    # ---- ST1–ST14 阶段轨（063 ST1–ST9；064 AX15–AX19→ST10–ST14）----
    if stage_track:
        hits.extend(_check_stage_track(pipe, reg))

    return hits


def _criterion_carrier(pipe, name):
    """ST11 用：判据承载体能否落到真实文件/规则（与 S5 同口径）。"""
    carriers = {k: v for k, v in pipe.get("criteria_carrier", {}).items() if k != "note"}
    c = carriers.get(name)
    if c is None:
        path = os.path.join(ROOT, "tools", "%s.py" % name)
        return (os.path.exists(path), "tools/%s.py%s" % (name, "" if os.path.exists(path) else "（不存在）"))
    kind = c.get("kind")
    if kind == "axis":
        host = c.get("of")
        path = os.path.join(ROOT, "tools", "%s.py" % host)
        if not os.path.exists(path):
            return (False, "轴宿主 tools/%s.py 不存在" % host)
        try:
            with open(path, encoding="utf-8") as fh:
                src = fh.read()
        except OSError:
            return (False, "轴宿主不可读")
        rule = c.get("rule") or ""
        return (bool(rule) and rule in src, "%s#%s%s" % (host, rule, "" if rule in src else "（宿主内无此规则）"))
    if kind == "external":
        cfg = c.get("config")
        wf = c.get("workflow")
        miss = [x for x in (cfg, wf) if x and not os.path.exists(os.path.join(ROOT, x))]
        return (not miss, "external:%s%s" % (cfg or wf, "" if not miss else "（缺 %s）" % ",".join(miss)))
    if kind == "manual":
        return True, "manual:%s" % (c.get("note") or "")
    if kind == "aggregate":
        host = c.get("of")
        carrier = c.get("carrier")
        rel = carrier or os.path.join("tools", "%s.py" % host)
        if ".." in rel.replace("\\", "/").split("/"):
            return (False, "aggregate:%s（carrier 越界）" % host)
        path = os.path.join(ROOT, rel)
        return (os.path.exists(path), "aggregate:%s" % host)
    if kind == "rust":
        # Rust 承载体（073-A3.1）：与 S5 `_carrier_ok` 同口径
        rel = c.get("path") or ""
        if not rel or ".." in rel.replace("\\", "/").split("/"):
            return (False, "rust:path 缺失或越界")
        return (os.path.isfile(os.path.join(ROOT, rel)), "rust:%s" % rel)
    return (False, "未知 carrier kind=%s" % kind)


def _spec_dir_exists(identifier):
    """specs/NNN 或 specs/NNN-* 落点是否存在。"""
    if not identifier or not str(identifier).startswith("specs/"):
        return False
    m = re.match(r"^specs/([0-9]{3})$", identifier)
    specs = os.path.join(ROOT, "specs")
    if m:
        if not os.path.isdir(specs):
            return False
        return any(x.startswith(m.group(1) + "-") and os.path.isdir(os.path.join(specs, x)) for x in os.listdir(specs))
    return os.path.isdir(os.path.join(ROOT, identifier))


def _std_base(s):
    m = re.match(r"(ISO(?:/IEC)?(?:/IEEE)?|GB(?:/T)?|CY/T)\s*([0-9]+(?:\.[0-9]+)?)", s)
    return (m.group(1) + " " + m.group(2)) if m else s.strip()


def _standard_keys():
    path = os.path.join(ROOT, "rules", "standards.json")
    with open(path, encoding="utf-8") as f:
        d = json.load(f)
    keys = set()
    for c in d.get("cited", []):
        for k in c.get("std_key", []):
            keys.add(_std_base(k))
        if c.get("std"):
            keys.add(_std_base(c["std"]))
    return keys


def _scan_stage_write_ban(tasks_dir=None, journal_dir=None):
    """ST8 写入禁令：tasks／journal 的结构字段不得出现阶段号／战役号。"""
    bad = []
    tdir = tasks_dir or os.path.join(ROOT, "tasks")
    for dirpath, _, files in os.walk(tdir):
        for fn in files:
            if not fn.endswith(".json"):
                continue
            p = os.path.join(dirpath, fn)
            try:
                with open(p, encoding="utf-8") as f:
                    t = json.load(f)
            except (OSError, ValueError):
                continue
            if not isinstance(t, dict):
                continue
            vals = [t.get("state")]
            for s in t.get("steps") or []:
                if isinstance(s, dict):
                    vals.extend([s.get("step"), s.get("node"), s.get("state")])
            for v in vals:
                if isinstance(v, str) and (STAGE_TOKEN_RE.fullmatch(v) or CAMPAIGN_TOKEN_RE.fullmatch(v)):
                    bad.append("tasks:%s=%s" % (os.path.relpath(p, ROOT), v))
        if len(bad) > 8:
            return bad
    jdir = journal_dir or os.path.join(ROOT, "journal")
    for dirpath, _, files in os.walk(jdir):
        for fn in files:
            if not fn.endswith(".ndjson"):
                continue
            p = os.path.join(dirpath, fn)
            try:
                with open(p, encoding="utf-8") as f:
                    for line in f:
                        line = line.strip()
                        if not line:
                            continue
                        try:
                            ev = json.loads(line)
                        except ValueError:
                            continue
                        for k in ("node", "state", "step"):
                            v = ev.get(k)
                            if isinstance(v, str) and (STAGE_TOKEN_RE.fullmatch(v) or CAMPAIGN_TOKEN_RE.fullmatch(v)):
                                bad.append("journal:%s:%s=%s" % (os.path.relpath(p, ROOT), k, v))
                        if len(bad) > 8:
                            return bad
            except OSError:
                continue
    return bad


def _rule_scope_issues():
    """ST14 过渡实现（073-A3.1 第 15 批）：check_doc_shape.py 删件后、本文件删件前
    保留同口径的作用域检查（手写 applies_to／owner 闭合／承载体存在）。"""
    import json as _json
    import re as _re

    issues = []
    rules_dir = os.path.join(ROOT, "rules")
    if not os.path.isdir(rules_dir):
        return issues
    for name in sorted(os.listdir(rules_dir)):
        if not _re.match(r"^0\d-.*\.md$", name):
            continue
        p = os.path.join(rules_dir, name)
        with open(p, encoding="utf-8") as f:
            head = "".join(f.readline() for _ in range(20))
        if _re.search(r"(?mi)^\s*applies_to\s*:", head):
            issues.append({"rule": "hand-scope", "detail": "%s 手写 applies_to" % name})
    pj = os.path.join(rules_dir, "pipeline.json")
    if not os.path.isfile(pj):
        return issues
    with open(pj, encoding="utf-8") as f:
        pipe = _json.load(f)
    owner = pipe.get("criteria_owner", {})
    carrier = pipe.get("criteria_carrier", {})
    used = set()
    for node in pipe.get("nodes", []):
        for c in node.get("criteria", []):
            used.add(c)
            if c not in owner:
                issues.append({"rule": "owner-missing", "detail": "节点 %s 判据 %s 无 owner" % (node.get("id"), c)})
    for c in owner:
        if c == "note":
            continue
        if c not in used:
            issues.append({"rule": "orphan-owner", "detail": "owner 键 %s 无节点引用" % c})
        if c in carrier:
            continue
        if not os.path.isfile(os.path.join(ROOT, "tools", c + ".py")):
            issues.append({"rule": "carrier-missing", "detail": "判据 %s 无承载体" % c})
    return issues


def _check_stage_track(pipe, reg, check_git=True):
    """ST1–ST14：阶段轨（063 ST1–ST9；064 AX15–AX19→ST10–ST14）。"""
    hits = []

    def rec(code, name, ok, detail=""):
        hits.append({"code": code, "name": name, "ok": bool(ok), "detail": detail})

    stages = reg.get("stages") or []
    campaigns = reg.get("campaigns") or []
    marks = reg.get("marks") or []
    smap = reg.get("state_stage_map") or {}
    stage_ids = [s.get("id") for s in stages]
    stage_set = set(stage_ids)
    node_by = {n["id"]: n for n in pipe.get("nodes", [])}

    # ---- ST1 stages 自洽 ----
    schema_ok = reg.get("schema") == "sep-naming/v2"
    rec("ST1", "schema 为 sep-naming/v2", schema_ok, "schema=%s" % reg.get("schema"))
    counts_ok = len(stages) == 60 and len(campaigns) == 6 and len(marks) == 8 and len(smap) == 19
    rec(
        "ST1",
        "阶段轨基数 60／6／8／19",
        counts_ok,
        "实得 %d／%d／%d／%d" % (len(stages), len(campaigns), len(marks), len(smap)),
    )
    dup = sorted({i for i in stage_ids if stage_ids.count(i) > 1})
    bad_id = [s.get("id") for s in stages if not STAGE_RE.match(str(s.get("id", "")))]
    rec("ST1", "阶段号唯一且合正则", not dup and not bad_id, "重复=%s；非法=%s" % (dup or "无", bad_id or "无"))
    bad_status = [s.get("id") for s in stages if s.get("status") not in STAGE_STATUS]
    rec("ST1", "阶段 status 在值域", not bad_status, "越界=%s" % (bad_status or "无"))
    bad_specs = [s.get("id") for s in stages if s.get("specs") and not _spec_dir_exists(s.get("specs"))]
    rec("ST1", "specs 落点存在", not bad_specs, "缺=%s" % (bad_specs or "无"))
    bad_parent = [s.get("id") for s in stages if s.get("parent") and s["parent"] not in stage_set]
    rec("ST1", "parent 指向存在", not bad_parent, "悬挂=%s" % (bad_parent or "无"))

    # ---- ST2 节点↔阶段双向一致 ----
    seen = {}
    bad_nodes = []
    for s in stages:
        for nid in s.get("nodes") or []:
            if nid not in node_by:
                bad_nodes.append("%s->%s" % (s.get("id"), nid))
            seen[nid] = seen.get(nid, 0) + 1
    miss = [n for n in node_by if seen.get(n, 0) == 0]
    multi = {n: c for n, c in seen.items() if c > 1}
    rec("ST2", "每节点恰属一个阶段", not miss and not multi, "未归属=%s；多归属=%s" % (miss or "无", multi or "无"))
    rec("ST2", "阶段引用节点存在", not bad_nodes, "悬挂=%s" % (bad_nodes or "无"))

    # ---- ST3 大段 2–4 子节号＝节点号 ----
    seg_bad = []
    for s in stages:
        sid = str(s.get("id", ""))
        if sid[:2] not in ("2.", "3.", "4."):
            continue
        nodes = s.get("nodes") or []
        if s.get("status") == "reserved":
            if nodes:
                seg_bad.append("%s：预留却有节点" % sid)
            continue
        if len(nodes) != 1:
            seg_bad.append("%s：非预留须恰一节点" % sid)
            continue
        try:
            num = int(sid.split(".", 1)[1])
            nnum = int(nodes[0].split("-")[1])
        except (ValueError, IndexError):
            seg_bad.append("%s：号段不可解析" % sid)
            continue
        if num != nnum:
            seg_bad.append("%s≠%s" % (sid, nodes[0]))
    rec("ST3", "大段 2–4 子节号＝节点号", not seg_bad, "不符=%s" % (seg_bad or "无"))

    # ---- ST4 ex 寄居表硬比对 ----
    ex_bad = []
    for nid, sid in EX_LODGING.items():
        st = next((s for s in stages if s.get("id") == sid), None)
        if st is None or nid not in (st.get("nodes") or []):
            ex_bad.append("%s 不在 %s" % (nid, sid))
    ex04_in_12 = [
        s.get("id") for s in stages if str(s.get("id", "")).startswith("1.2") and "ex-04" in (s.get("nodes") or [])
    ]
    rec(
        "ST4",
        "ex 寄居表逐条一致",
        not ex_bad and not ex04_in_12,
        "不符=%s；ex-04 误入 1.2=%s" % (ex_bad or "无", ex04_in_12 or "无"),
    )

    # ---- ST5 注册表自洽（marks／campaigns／源文件零改写）----
    mk_bad = []
    prefixes = [m.get("prefix") for m in marks]
    if len(prefixes) != len(set(prefixes)):
        mk_bad.append("prefix 重复")
    for m in marks:
        if m.get("status") not in MARK_STATUS:
            mk_bad.append("%s status 越界" % m.get("prefix"))
        attach = m.get("attach") or []
        for a in attach:
            if a == "*":
                continue
            if a in stage_set:
                continue
            if CAMPAIGN_RE.match(a) and any(c.get("identifier") == a for c in campaigns):
                continue
            mk_bad.append("%s attach=%s 悬空" % (m.get("prefix"), a))
        eq = m.get("equivalent") or {}
        for q, nid in eq.items():
            if nid not in node_by:
                mk_bad.append("%s equivalent %s->%s 悬空" % (m.get("prefix"), q, nid))
    camp_bad = []
    cids = [c.get("identifier") for c in campaigns]
    if len(cids) != len(set(cids)):
        camp_bad.append("identifier 重复")
    for c in campaigns:
        cid = c.get("identifier")
        if not CAMPAIGN_RE.match(str(cid)):
            camp_bad.append("%s 形态非法" % cid)
        elif not _spec_dir_exists(cid):
            camp_bad.append("%s 目录不存在" % cid)
        if c.get("status") not in CAMPAIGN_STATUS:
            camp_bad.append("%s status 越界" % cid)
        for sp in c.get("scope") or []:
            if not _spec_dir_exists(sp):
                camp_bad.append("%s scope=%s 悬空" % (cid, sp))
    src_bad = []
    for m in marks:
        for sp in m.get("sources") or []:
            if not _spec_dir_exists(sp) and not os.path.exists(os.path.join(ROOT, sp)):
                src_bad.append("%s source=%s 不存在" % (m.get("prefix"), sp))
    git_bad = []
    if check_git and os.path.isdir(os.path.join(ROOT, ".git")):
        for m in marks:
            sources = [sp for sp in (m.get("sources") or []) if os.path.exists(os.path.join(ROOT, sp))]
            if not sources:
                continue
            try:
                r = subprocess.run(
                    ["git", "status", "--porcelain", "--"] + sources, cwd=ROOT, capture_output=True, text=True
                )
                if r.stdout.strip():
                    git_bad.append("%s 源文件有未提交改动" % m.get("prefix"))
            except OSError:
                pass
    rec("ST5", "marks 注册自洽", not mk_bad, "不符=%s" % (mk_bad or "无"))
    rec("ST5", "campaigns 注册自洽", not camp_bad, "不符=%s" % (camp_bad or "无"))
    rec("ST5", "marks 源文件零改写", not src_bad and not git_bad, "不符=%s" % ((src_bad + git_bad) or "无"))

    # ---- ST6 非节点子节有落点或母节 ----
    free = []
    for s in stages:
        if s.get("status") == "reserved" or s.get("nodes"):
            continue
        if not s.get("parent") and not (s.get("specs") and _spec_dir_exists(s.get("specs"))):
            free.append(s.get("id"))
    rec("ST6", "非节点子节不游离", not free, "游离=%s" % (free or "无"))

    # ---- ST7 预留完整性 ----
    reserved = {s.get("id") for s in stages if s.get("status") == "reserved"}
    used = {s.get("id") for s in stages if s.get("status") != "reserved"}
    expected = set(RESERVED_IDS)
    rec(
        "ST7",
        "预留 26 项在册",
        reserved == expected,
        "缺=%s；多=%s" % (sorted(expected - reserved), sorted(reserved - expected)),
    )
    rec("ST7", "已用号与预留号不重叠", not (used & reserved), "重叠=%s" % sorted(used & reserved))
    retired = [s.get("id") for s in stages if s.get("status") == "retired"]
    rec("ST7", "retired 号未复用", not (set(retired) & used), "复用=%s" % sorted(set(retired) & used))

    # ---- ST8 映射完整性＋写入禁令 ----
    node_states = {n.get("state") for n in reg.get("nodes", []) if n.get("state")}
    expected_keys = node_states | set(reg.get("non_node_states") or [])
    map_bad = []
    if set(smap) != expected_keys:
        map_bad.append(
            "键集不符：缺 %s／多 %s" % (sorted(expected_keys - set(smap)), sorted(set(smap) - expected_keys))
        )
    for k, v in smap.items():
        if v is None:
            if k != "pending":
                map_bad.append("%s 无阶段但非 pending" % k)
        elif v not in stage_set:
            map_bad.append("%s->%s 阶段不存在" % (k, v))
    rec("ST8", "state→stage 映射完整", not map_bad, "不符=%s" % (map_bad or "无"))
    ban = _scan_stage_write_ban()
    rec("ST8", "tasks／journal 无阶段号写入", not ban, "命中=%s" % (ban or "无"))

    # ---- ST9 判据归属 ----
    owner = {k: v for k, v in pipe.get("criteria_owner", {}).items() if k != "note"}
    crit_all = set()
    st_bad = []
    for c in owner:
        owners = owner[c]
        found = [s for s in stages if c in (s.get("criteria") or [])]
        if len(found) != 1:
            st_bad.append("%s 出现 %d 次" % (c, len(found)))
            continue
        if not any(n in (found[0].get("nodes") or []) for n in owners):
            st_bad.append("%s 未落在 owner 节点阶段" % c)
        crit_all.add(c)
    extra = {c for s in stages for c in (s.get("criteria") or [])} - set(owner)
    rec(
        "ST9",
        "判据恰属一个阶段且与 owner 一致",
        not st_bad and not extra,
        "不符=%s；未知判据=%s" % (st_bad or "无", sorted(extra) or "无"),
    )

    # ---- ST10 退役守恒（AX15）----
    retired_nodes = [n.get("identifier") for n in reg.get("nodes", []) if n.get("status") == "retired"]
    ret_bad = []
    for nid in retired_nodes:
        if any(nid in (s.get("nodes") or []) for s in stages):
            ret_bad.append("%s 已退役却仍归属阶段" % nid)
        rec_node = next(n for n in reg.get("nodes", []) if n.get("identifier") == nid)
        if rec_node.get("state"):
            ret_bad.append("%s 已退役却有状态" % nid)
    for s in stages:
        if s.get("status") != "retired":
            continue
        if any(n not in retired_nodes for n in (s.get("nodes") or [])):
            ret_bad.append("%s 已退役却挂非退役节点" % s.get("id"))
    rec("ST10", "退役节点与阶段号保留不复用", not ret_bad, "不符=%s" % (ret_bad or "无"))

    # ---- ST11 判据承载（AX16）----
    car_bad = []
    for s in stages:
        for nid in s.get("nodes") or []:
            n = node_by.get(nid) or {}
            if not n.get("gate_owner"):
                continue
            owned = [c for c, ns in owner.items() if nid in ns]
            missing = [c for c in owned if c not in (s.get("criteria") or [])]
            if missing:
                car_bad.append("%s 缺判据 %s" % (s.get("id"), ",".join(missing)))
            for c in owned:
                ok, detail = _criterion_carrier(pipe, c)
                if not ok:
                    car_bad.append("%s->%s" % (c, detail))
    rec("ST11", "gate_owner 判据有可解析承载体", not car_bad, "不符=%s" % (car_bad or "无"))

    # ---- ST12 文档承载（AX17）----
    doc_bad = []
    for s in stages:
        if s.get("status") == "retired":
            continue
        for f in ("id", "name", "label", "standard", "status"):
            if not str(s.get(f) or "").strip():
                doc_bad.append("%s 缺列 %s" % (s.get("id"), f))
        std = str(s.get("standard") or "")
        if std.startswith("不适用"):
            inner = std[std.find("（") + 1 : std.rfind("）")] if "（" in std and "）" in std else ""
            if not inner.strip():
                doc_bad.append("%s 不适用缺理由" % s.get("id"))
    rec("ST12", "阶段六列有值或 N/A 附理由", not doc_bad, "不符=%s" % (doc_bad or "无"))

    # ---- ST13 标准单源（AX18）----
    try:
        std_keys = _standard_keys()
    except (OSError, ValueError) as exc:
        std_keys = set()
        rec("ST13", "标准登记可读", False, str(exc))
    std_bad = []
    for item in stages + campaigns:
        txt = str(item.get("standard") or "")
        if txt.startswith("不适用") or txt.startswith("自身即"):
            continue
        for tok in STD_TOKEN_RE.findall(txt):
            base = _std_base(tok)
            if base not in std_keys:
                std_bad.append("%s:%s" % (item.get("id") or item.get("identifier"), base))
    rec("ST13", "标准身份指向 standards.json", not std_bad, "未登记=%s" % (std_bad or "无"))
    rules10 = os.path.join(ROOT, "rules", "10-standards-clauses.md")
    rec(
        "ST13",
        "条款落点 rules/10 在位",
        os.path.exists(rules10),
        "rules/10=%s" % ("在位" if os.path.exists(rules10) else "缺失"),
    )

    # ---- ST14 规则作用域（AX19）----
    try:
        scope_issues = _rule_scope_issues()
    except (ImportError, OSError, ValueError) as exc:
        scope_issues = [{"rule": "scope-check-error", "detail": str(exc)}]
    rec(
        "ST14",
        "作用域由 pipeline.json 派生",
        not scope_issues,
        "不符=%s" % ([i.get("detail") for i in scope_issues[:3]] or "无"),
    )

    return hits


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--pipe", default=PIPE, help="被验的 pipeline JSON（负向测试用）")
    args = ap.parse_args()
    OUT = sys.stdout
    if args.json:
        sys.stdout = sys.stderr  # 人读输出走 stderr，stdout 只留 JSON

    pipe_path = args.pipe if os.path.isabs(args.pipe) else os.path.join(ROOT, args.pipe)
    if not os.path.exists(pipe_path):
        print("输入缺失: %s（判据唯一事实源，A12 禁静默兜底）" % pipe_path, file=sys.stderr)
        return 2

    with open(pipe_path, "rb") as f:
        pipe = json.loads(f.read().decode("utf-8"))

    hits = check(pipe)
    fails = [h for h in hits if not h["ok"]]
    for h in hits:
        print(
            "[%s] %-18s %s%s"
            % (h["code"], h["name"], "PASS" if h["ok"] else "FAIL", "" if h["ok"] else "  -> " + h["detail"])
        )
    print("汇总：%d 项，通过 %d，失败 %d" % (len(hits), len(hits) - len(fails), len(fails)))

    if args.json:
        OUT.write(
            json.dumps(
                {
                    "nodes": len(pipe.get("nodes", [])),
                    "total": len(hits),
                    "passed": len(hits) - len(fails),
                    "failed": len(fails),
                    "results": hits,
                },
                ensure_ascii=False,
                indent=1,
            )
            + "\n"
        )
        OUT.flush()
    return 0 if not fails else 1


if __name__ == "__main__":
    sys.exit(main())
