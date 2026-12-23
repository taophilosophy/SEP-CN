#!/usr/bin/env python3
"""A1.10 一次性校验：tools/data/subject-fields.json 与 zh/mu-lu-s.md 对齐。

校验项（全部为二值断言，任一失败即退出 1）：
  1. JSON 含 version／separator／level1／fields／flat，separator == "."；
  2. mu-lu-s 的 # 一级域（排除“前言”“关于”）恰为 5 个，且与 level1 顺序一致；
  3. mu-lu-s 的 ## 二级分区恰为 36 个，无重复；
  4. fields 的 level1 与 level2 并集逐项覆盖 mu-lu-s 的 36 个二级分区（36/36）；
  5. flat 是 fields 笛卡尔积的等价映射：36 键、无多余、无缺失；
  6. 每个 flat 键恰含一个分隔符，且 level1／level2 均在表内（禁自由文本）。

只读脚本：不写 JSON、不写 mu-lu-s、不改任何登记表。退出码 0＝全过，1＝有失败。
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

EXCLUDE_L1 = {"前言", "关于"}


def repo_root() -> Path:
    # <root>/specs/073-residual-consolidation/bin/a1_subject_fields.py
    return Path(__file__).resolve().parents[3]


def parse_mulu(path: Path) -> tuple[list[str], list[tuple[str, list[str]]]]:
    """返回 (一级域列表, [(一级域, [二级域...])...])，按文档顺序。"""
    level1: list[str] = []
    groups: list[tuple[str, list[str]]] = []
    current: int | None = None
    for raw in path.read_text(encoding="utf-8").splitlines():
        if raw.startswith("# "):
            name = raw[2:].strip()
            if name in EXCLUDE_L1:
                current = None
                continue
            level1.append(name)
            groups.append((name, []))
            current = len(groups) - 1
        elif raw.startswith("## ") and current is not None:
            groups[current][1].append(raw[3:].strip())
    return level1, groups


def fail(errors: list[str], msg: str) -> None:
    errors.append(msg)


def main(argv: list[str] | None = None) -> int:
    root = repo_root()
    ap = argparse.ArgumentParser(description="校验 subject-fields.json 与 zh/mu-lu-s.md 对齐")
    ap.add_argument("--json", default=str(root / "tools/data/subject-fields.json"))
    ap.add_argument("--mulu", default=str(root / "zh/mu-lu-s.md"))
    args = ap.parse_args(argv)

    json_path = Path(args.json)
    mulu_path = Path(args.mulu)
    errors: list[str] = []

    try:
        obj = json.loads(json_path.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001 - 一次性校验，错误直出
        print(f"FAIL 读 JSON 失败：{json_path}: {exc}")
        return 1
    try:
        mulu_l1, mulu_groups = parse_mulu(mulu_path)
    except Exception as exc:  # noqa: BLE001
        print(f"FAIL 读 mu-lu-s 失败：{mulu_path}: {exc}")
        return 1

    # 1. 顶层字段
    for key in ("version", "separator", "level1", "fields", "flat"):
        if key not in obj:
            fail(errors, f"JSON 缺字段：{key}")
    if obj.get("separator") != ".":
        fail(errors, f"separator 须为 '.'，实为 {obj.get('separator')!r}")

    level1 = obj.get("level1")
    fields = obj.get("fields")
    flat = obj.get("flat")
    if not isinstance(level1, list) or not all(isinstance(x, str) and x.strip() == x and x for x in level1):
        fail(errors, "level1 须为非空、无首尾空白的字符串列表")
        level1 = level1 if isinstance(level1, list) else []
    if not isinstance(fields, list):
        fail(errors, "fields 须为列表")
        fields = []
    if not isinstance(flat, dict):
        fail(errors, "flat 须为对象映射（键＝一级域.二级域）")
        flat = {}

    # 2. 一级域：mu-lu-s 恰 5 个，且与 JSON 顺序一致
    if len(mulu_l1) != 5:
        fail(errors, f"mu-lu-s 一级域应为 5 个，实为 {len(mulu_l1)}：{mulu_l1}")
    if level1 != mulu_l1:
        fail(errors, f"level1 与 mu-lu-s 一级域不一致：JSON={level1} / mu-lu-s={mulu_l1}")
    if len(set(level1)) != len(level1):
        fail(errors, f"level1 有重复：{level1}")

    # 3. 二级分区：mu-lu-s 恰 36 个，无重复
    mulu_l2_flat: list[str] = []
    for l1, l2s in mulu_groups:
        for l2 in l2s:
            mulu_l2_flat.append(f"{l1}.{l2}")
    if len(mulu_l2_flat) != 36:
        fail(errors, f"mu-lu-s 二级分区应为 36 个，实为 {len(mulu_l2_flat)}")
    dup_mulu = sorted({x for x in mulu_l2_flat if mulu_l2_flat.count(x) > 1})
    if dup_mulu:
        fail(errors, f"mu-lu-s 二级分区有重复：{dup_mulu}")

    # 4/5. fields 与 flat 的等价性
    field_pairs: list[tuple[str, str]] = []
    seen_l1: set[str] = set()
    for idx, item in enumerate(fields):
        if not isinstance(item, dict):
            fail(errors, f"fields[{idx}] 须为对象")
            continue
        l1 = item.get("level1")
        l2s = item.get("level2")
        if not isinstance(l1, str) or not l1:
            fail(errors, f"fields[{idx}].level1 非法：{l1!r}")
            continue
        if l1 in seen_l1:
            fail(errors, f"fields 中 level1 重复：{l1}")
        seen_l1.add(l1)
        if not isinstance(l2s, list) or not l2s:
            fail(errors, f"fields[{idx}].level2 须为非空列表")
            continue
        for l2 in l2s:
            if not isinstance(l2, str) or not l2 or l2.strip() != l2:
                fail(errors, f"fields[{idx}].level2 含非法值：{l2!r}")
                continue
            field_pairs.append((l1, l2))

    dup_pairs = sorted({p for p in field_pairs if field_pairs.count(p) > 1})
    if dup_pairs:
        fail(errors, f"fields 二级分区有重复：{dup_pairs}")
    field_keys = [f"{l1}.{l2}" for l1, l2 in field_pairs]
    if len(field_keys) != 36:
        fail(errors, f"fields 二级分区合计应为 36，实为 {len(field_keys)}")
    if set(field_keys) != set(mulu_l2_flat):
        missing = sorted(set(mulu_l2_flat) - set(field_keys))
        extra = sorted(set(field_keys) - set(mulu_l2_flat))
        fail(errors, f"fields 与 mu-lu-s 覆盖不一致：缺 {missing}；多 {extra}")

    if len(flat) != 36:
        fail(errors, f"flat 映射应为 36 键，实为 {len(flat)}")
    if set(flat) != set(field_keys):
        missing = sorted(set(field_keys) - set(flat))
        extra = sorted(set(flat) - set(field_keys))
        fail(errors, f"flat 与 fields 不一致：缺 {missing}；多 {extra}")

    for key, val in flat.items():
        if not isinstance(key, str) or key.count(".") != 1:
            fail(errors, f"flat 键须恰含一个分隔符 '.': {key!r}")
            continue
        l1, l2 = key.split(".")
        if l1 not in level1:
            fail(errors, f"flat 键的一级域不在表内：{key!r}")
        if not isinstance(val, dict):
            fail(errors, f"flat[{key!r}] 须为对象")
            continue
        if val.get("level1") != l1 or val.get("level2") != l2:
            fail(errors, f"flat[{key!r}] 与键不自洽：{val!r}")

    # 输出报告
    print(f"JSON: {json_path}")
    print(f"mu-lu-s: {mulu_path}")
    print(f"separator: {obj.get('separator')!r}")
    print(f"level1: {len(level1)}")
    for l1, l2s in mulu_groups:
        print(f"  {l1}: {len(l2s)}")
    print(f"level2 total: {len(mulu_l2_flat)}")
    print(f"flat keys: {len(flat)}")
    dup_l2 = sorted({x for x in mulu_l2_flat if mulu_l2_flat.count(x) > 1})
    print(f"duplicate level2: {len(dup_l2)}")
    covered = len(set(field_keys) & set(mulu_l2_flat))
    print(f"fields coverage: {covered}/36")
    flat_covered = len(set(flat) & set(mulu_l2_flat))
    print(f"flat coverage: {flat_covered}/36")

    if errors:
        print(f"FAIL ({len(errors)}):")
        for e in errors:
            print(f"  - {e}")
        return 1
    print("OK: 5 一级域 / 36 二级分区全覆盖 / flat 36 键 / 无重复 / 自由文本 0")
    return 0


if __name__ == "__main__":
    sys.exit(main())
