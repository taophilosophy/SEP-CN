#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""T013 单组台账校验（spec-local，随 070 收口删除；不属 tools/ 长期工具链）。

用法：
  python specs/070-full-rust-migration/bin/t013_check.py <组.json> [...]
  python specs/070-full-rust-migration/bin/t013_check.py --all
  python specs/070-full-rust-migration/bin/t013_check.py --all --groups <groups.json>

校验：顶层字段、组名、候选字段与判定枚举、false_positive 必有 A–E 类、
totals 与逐条计数一致、slug 不重复；有 groups.json 时核对全覆盖与无多件。
退出码：0 通过；1 有错误。
"""

import argparse
import json
import os
import sys

VERDICTS = {"true_defect", "false_positive", "pending"}
CLASSES = {"A", "B", "C", "D", "E", None}
SPEC_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
T013_DIR = os.path.join(SPEC_DIR, "results", "t013")
REPO_ROOT = os.path.dirname(os.path.dirname(SPEC_DIR))


def load(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def is_int(value):
    return isinstance(value, int) and not isinstance(value, bool)


def check_ledger(data, expected_slugs=None):
    errors = []
    if not isinstance(data, dict):
        return ["顶层不是对象"]
    required = ["schema", "group", "session", "generated_at", "source_audit", "entries", "totals"]
    for key in required:
        if key not in data:
            errors.append("顶层缺字段 %s" % key)
    if data.get("schema") != "sep-cn-t013/1":
        errors.append("schema 非法: %r" % data.get("schema"))
    group = data.get("group")
    if not isinstance(group, str) or len(group) != 1 or not ("A" <= group <= "Z"):
        errors.append("group 非法: %r" % group)
    for key in ("session", "generated_at", "source_audit"):
        if not isinstance(data.get(key), str) or not data.get(key).strip():
            errors.append("%s 为空或非字符串" % key)
    src = data.get("source_audit")
    if isinstance(src, str) and src:
        path = src if os.path.isabs(src) else os.path.join(REPO_ROOT, src)
        if not os.path.exists(path):
            errors.append("source_audit 不存在: %s" % src)

    entries = data.get("entries")
    if not isinstance(entries, list) or not entries:
        errors.append("entries 必须为非空数组")
        entries = []

    seen = set()
    candidate_total = 0
    verdict_counts = {"true_defect": 0, "false_positive": 0, "pending": 0}
    kind_counts = {}

    for idx, entry in enumerate(entries):
        where = "entries[%d]" % idx
        if not isinstance(entry, dict):
            errors.append("%s 不是对象" % where)
            continue
        slug = entry.get("slug")
        if not isinstance(slug, str) or not slug:
            errors.append("%s.slug 为空" % where)
        elif slug in seen:
            errors.append("slug 重复: %s" % slug)
        else:
            seen.add(slug)
        if not is_int(entry.get("candidate_count")) or entry.get("candidate_count", -1) < 0:
            errors.append("%s.candidate_count 非非负整数" % where)
        if not isinstance(entry.get("hard"), list):
            errors.append("%s.hard 不是数组" % where)
        candidates = entry.get("candidates")
        if not isinstance(candidates, list):
            errors.append("%s.candidates 不是数组" % where)
            continue
        if is_int(entry.get("candidate_count")) and entry["candidate_count"] != len(candidates):
            errors.append("%s.candidate_count=%s 与 candidates=%d 不符"
                          % (where, entry["candidate_count"], len(candidates)))
        candidate_total += len(candidates)
        for cidx, cand in enumerate(candidates):
            cwhere = "%s.candidates[%d]" % (where, cidx)
            if not isinstance(cand, dict):
                errors.append("%s 不是对象" % cwhere)
                continue
            for key in ("kind", "token", "ctx", "verdict", "exempt_class", "reason", "evidence"):
                if key not in cand:
                    errors.append("%s 缺字段 %s" % (cwhere, key))
            kind = cand.get("kind")
            if not isinstance(kind, str) or not kind:
                errors.append("%s.kind 为空" % cwhere)
            else:
                kind_counts[kind] = kind_counts.get(kind, 0) + 1
            if cand.get("verdict") not in VERDICTS:
                errors.append("%s.verdict 非法: %r" % (cwhere, cand.get("verdict")))
            else:
                verdict_counts[cand["verdict"]] += 1
            if cand.get("exempt_class") not in CLASSES:
                errors.append("%s.exempt_class 非法: %r" % (cwhere, cand.get("exempt_class")))
            if cand.get("verdict") == "false_positive" and cand.get("exempt_class") not in {"A", "B", "C", "D", "E"}:
                errors.append("%s 误报未给 A–E 类" % cwhere)
            if not isinstance(cand.get("reason"), str) or not cand.get("reason").strip():
                errors.append("%s.reason 为空" % cwhere)

    totals = data.get("totals")
    if not isinstance(totals, dict):
        errors.append("totals 不是对象")
    else:
        for key in ("entries", "candidates", "true_defect", "false_positive", "pending"):
            if not is_int(totals.get(key)) or totals.get(key, -1) < 0:
                errors.append("totals.%s 非非负整数" % key)
        if is_int(totals.get("entries")) and totals["entries"] != len(entries):
            errors.append("totals.entries=%s 与 entries=%d 不符" % (totals["entries"], len(entries)))
        if is_int(totals.get("candidates")) and totals["candidates"] != candidate_total:
            errors.append("totals.candidates=%s 与逐条=%d 不符" % (totals["candidates"], candidate_total))
        for verdict, count in verdict_counts.items():
            if is_int(totals.get(verdict)) and totals[verdict] != count:
                errors.append("totals.%s=%s 与逐条=%d 不符" % (verdict, totals[verdict], count))
        by_kind = totals.get("by_kind")
        if not isinstance(by_kind, dict):
            errors.append("totals.by_kind 不是对象")
        else:
            for kind, count in by_kind.items():
                if not is_int(count) or count < 0:
                    errors.append("totals.by_kind[%s] 非非负整数" % kind)
            if by_kind != kind_counts:
                errors.append("totals.by_kind 与逐条不符: %r vs %r" % (by_kind, kind_counts))

    if expected_slugs is not None:
        missing = sorted(expected_slugs - seen)
        extra = sorted(seen - expected_slugs)
        if missing:
            errors.append("缺件 %d: %s" % (len(missing), ", ".join(missing[:5])))
        if extra:
            errors.append("多件 %d: %s" % (len(extra), ", ".join(extra[:5])))
    return errors


def load_groups(path):
    data = load(path)
    groups = {}
    for item in data.get("groups", []):
        groups[item.get("group")] = set(item.get("slugs", []))
    return data.get("total"), groups


def main():
    parser = argparse.ArgumentParser(description="T013 台账校验")
    parser.add_argument("paths", nargs="*", help="组台账 JSON")
    parser.add_argument("--all", action="store_true", help="校验 results/t013/A–Z.json")
    parser.add_argument("--groups", default=None, help="组清单；--all 时默认 results/t013/groups.json")
    args = parser.parse_args()

    total = None
    groups = {}
    groups_path = args.groups
    if args.all and groups_path is None:
        groups_path = os.path.join(T013_DIR, "groups.json")
    if groups_path and os.path.exists(groups_path):
        total, groups = load_groups(groups_path)

    paths = list(args.paths)
    if args.all:
        for group in sorted(groups):
            path = os.path.join(T013_DIR, group + ".json")
            if os.path.exists(path):
                paths.append(path)

    if not paths:
        print("没有可校验的台账；用 --all 或给出路径", file=sys.stderr)
        return 1

    failed = False
    covered = set()
    entries_covered = 0
    candidates_covered = 0
    for path in paths:
        name = os.path.basename(path)
        try:
            data = load(path)
        except Exception as exc:  # noqa: BLE001
            print("[FAIL] %s: 读取失败 %s" % (name, exc))
            failed = True
            continue
        group = data.get("group") if isinstance(data, dict) else None
        expected = groups.get(group) if groups else None
        errors = check_ledger(data, expected)
        if errors:
            failed = True
            print("[FAIL] %s" % name)
            for err in errors:
                print("  - " + err)
        else:
            print("[OK  ] %s" % name)
            covered.add(group)
            entries_covered += data["totals"]["entries"]
            candidates_covered += data["totals"]["candidates"]

    if args.all:
        missing_groups = sorted(set(groups) - covered)
        if missing_groups:
            print("[INFO] 尚未提交的组 %d: %s" % (len(missing_groups), " ".join(missing_groups)))
        if total is not None:
            print("[INFO] 覆盖 %d/%d 件，候选 %d" % (entries_covered, total, candidates_covered))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
