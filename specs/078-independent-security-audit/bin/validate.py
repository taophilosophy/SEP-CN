#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""变异测试验证器（specs/078）。

方法：对每条审计规则构造「active 样本」（植入该缺陷）与「inactive 样本」（等价安全
写法），在系统临时目录实例化后喂给审计器的对应层，检查：
  * active 样本必须命中 expect 中的规则（检出能力，equivalent to "kill"）；
  * inactive 样本不得命中 expect 中的规则（特异性，避免把安全写法判成缺陷）。

输出 results/validation.json + results/validation.md；任一不满足即退出码 1。
"""

from __future__ import annotations

import importlib.util
import json
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
SPEC = HERE.parent
AUDIT = HERE / "audit.py"
SAMPLES = HERE / "mutation_samples" / "samples.json"


def load_audit():
    spec = importlib.util.spec_from_file_location("sep078_audit", AUDIT)
    mod = importlib.util.module_from_spec(spec)
    sys.modules["sep078_audit"] = mod
    spec.loader.exec_module(mod)
    return mod


def run_layer(mod, layer: str, path: Path, text: str):
    if layer == "L1":
        return mod.check_python_ast(path, text)
    if layer == "L2":
        return mod.check_rust(path, text)
    if layer == "L3":
        return mod.check_ci_yaml(path, text)
    if layer == "L4":
        return mod.check_supply(path, text)
    if layer == "L5":
        return mod.check_secrets(path, text)
    if layer == "L6":
        rules = mod.PS_RULES if path.suffix == ".ps1" else mod.SH_RULES
        return mod.check_shell(path, text, rules)
    raise ValueError(layer)


def instantiate(tmp: Path, case: dict, content: str) -> Path:
    hint = case.get("path_hint")
    if hint:
        p = tmp / hint
        p.parent.mkdir(parents=True, exist_ok=True)
    else:
        p = tmp / f"{case['id']}{case['ext']}"
    p.write_text(content, encoding="utf-8")
    return p


def main() -> int:
    mod = load_audit()
    cases = json.loads(SAMPLES.read_text(encoding="utf-8"))["cases"]
    rows = []
    failures = []
    with tempfile.TemporaryDirectory(prefix="sep078-mut-") as td:
        tmp = Path(td)
        for case in cases:
            # active：必须命中
            pa = instantiate(tmp, case, case["active"])
            got_a = {f.rule_id for f in run_layer(mod, case["layer"], pa, case["active"])}
            missing = [r for r in case["expect"] if r not in got_a]
            # inactive：不得命中 expect（及 inactive_forbid）
            pi = instantiate(tmp, case, case["inactive"])
            got_i = {f.rule_id for f in run_layer(mod, case["layer"], pi, case["inactive"])}
            forbidden = set(case["expect"]) | set(case.get("inactive_forbid", []))
            unexpected = sorted(forbidden & got_i)
            ok = not missing and not unexpected
            rows.append({
                "id": case["id"],
                "layer": case["layer"],
                "expect": case["expect"],
                "active_hits": sorted(got_a),
                "missing": missing,
                "inactive_hits": sorted(got_i),
                "unexpected": unexpected,
                "killed": ok,
            })
            if not ok:
                failures.append(rows[-1])

    total = len(rows)
    killed = sum(1 for r in rows if r["killed"])
    score = killed / total if total else 0.0
    out = {
        "total": total,
        "killed": killed,
        "mutation_score": round(score, 4),
        "failures": failures,
        "cases": rows,
    }
    res_dir = SPEC / "results"
    res_dir.mkdir(parents=True, exist_ok=True)
    (res_dir / "validation.json").write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8")

    lines = ["# 变异测试验证（specs/078）", "",
             f"变异体 {total}，杀死 {killed}，变异分数 {score:.2%}。", "",
             "| 用例 | 层 | 期望规则 | active 命中 | inactive 命中 | 判定 |",
             "| ---- | -- | ---- | ---- | ---- | ---- |"]
    for r in rows:
        lines.append("| {id} | {layer} | {exp} | {a} | {i} | {v} |".format(
            id=r["id"], layer=r["layer"], exp=", ".join(r["expect"]),
            a=", ".join(r["active_hits"]) or "—",
            i=", ".join(r["inactive_hits"]) or "—",
            v="KILLED" if r["killed"] else "SURVIVED"))
    if failures:
        lines += ["", "## 存活变异体", ""]
        for r in failures:
            lines.append(f"- `{r['id']}`：缺失 {r['missing'] or '—'}；误报 {r['unexpected'] or '—'}")
    (res_dir / "validation.md").write_text("\n".join(lines) + "\n", encoding="utf-8")

    print(f"mutation score {score:.2%} ({killed}/{total})")
    for r in failures:
        print("  SURVIVED", r["id"], "missing", r["missing"], "unexpected", r["unexpected"])
    return 0 if not failures else 1


if __name__ == "__main__":
    sys.exit(main())
