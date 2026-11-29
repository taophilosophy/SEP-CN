# -*- coding: utf-8 -*-
"""标准状态监测表校验（064 T176／EP-01）。

用法: python tools/check_standard_monitor.py [--json]
退出码: 0 通过；1 有缺项；2 输入缺失。
"""
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PATH = os.path.join(ROOT, "rules", "standard-monitor.json")
REQUIRED = ("id", "std", "current", "watch", "trigger", "action", "owner", "evidence", "checked")


def check(path=PATH):
    if not os.path.exists(path):
        return None
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    issues = []
    if data.get("schema") != "sep-cn-standard-monitor/1":
        issues.append("schema 非 sep-cn-standard-monitor/1")
    items = data.get("items") or []
    if not items:
        issues.append("items 为空")
    ids = set()
    for item in items:
        iid = item.get("id", "?")
        for key in REQUIRED:
            if not str(item.get(key) or "").strip():
                issues.append("%s 缺 %s" % (iid, key))
        if iid in ids:
            issues.append("id 重复：%s" % iid)
        ids.add(iid)
        ev = str(item.get("evidence") or "")
        if ev and not ev.startswith("http"):
            issues.append("%s evidence 非 URL" % iid)
    return issues


def main(argv=None):
    issues = check()
    if issues is None:
        print("输入缺失：rules/standard-monitor.json", file=sys.stderr)
        return 2
    if "--json" in (argv or sys.argv[1:]):
        print(json.dumps({"ok": not issues, "issues": issues}, ensure_ascii=False, sort_keys=True))
    else:
        for issue in issues:
            print("FAIL: %s" % issue)
        print("标准监测表：%d 项，%s" % (len(issues), "全绿" if not issues else "有缺项"))
    return 1 if issues else 0


if __name__ == "__main__":
    sys.exit(main())
