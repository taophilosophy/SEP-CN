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

import hashlib
import importlib.util
import json
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
SPEC = HERE.parent
AUDIT = HERE / "audit.py"


def _sha256_file(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()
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

    # 覆盖率复算（2026-12-08 复核补）：样本通过率 ≠ 规则覆盖率。
    # 用「审计器在真实仓库上实际产出的规则集」对比「样本覆盖的规则集」，
    # 未覆盖者逐条列出，避免「36/36」被误读成「全部规则已验证」。
    live_rules: set[str] = set()
    manifest = SPEC / "results" / "run-manifest.json"
    if manifest.is_file():
        live_rules = set(json.loads(manifest.read_text(encoding="utf-8")).get("by_rule", {}))
    covered = {r for case in cases for r in case["expect"]}
    manual_prefix = "MANUAL-"
    checkable = {r for r in live_rules if not r.startswith(manual_prefix)}
    uncovered = sorted(checkable - covered)

    # 产物/引擎一致性自检（2026-12-08 复核补）：
    # 「二次运行幂等」只证明引擎确定性，不能证明**已提交产物**是由**当前引擎**生成的。
    # 首版就栽在这里：HEAD 的 findings.json 是 1709，而用 HEAD 的 audit.py 重算得 1695。
    # 此处把「manifest 的引擎哈希 + findings 条数」与实际产物做一致性核对。
    consistency = []
    findings_path = SPEC / "results" / "findings.json"
    if findings_path.is_file():
        disk = json.loads(findings_path.read_text(encoding="utf-8"))
        engine_now = _sha256_file(AUDIT)
        man_engine = None
        man_count = None
        if manifest.is_file():
            mdata = json.loads(manifest.read_text(encoding="utf-8"))
            man_engine = mdata.get("engine_hash")
            man_count = mdata.get("finding_count")
        consistency.append({
            "check": "engine_hash_matches_disk",
            "ok": man_engine == engine_now,
            "manifest": (man_engine or "")[:8],
            "disk": engine_now[:8],
        })
        consistency.append({
            "check": "finding_count_matches_disk",
            "ok": man_count == len(disk),
            "manifest": man_count,
            "disk": len(disk),
        })

    out = {
        "total": total,
        "killed": killed,
        "mutation_score": round(score, 4),
        "live_rules": len(live_rules),
        "checkable_rules": len(checkable),
        "covered_rules": len(checkable & covered),
        "rule_coverage": round(len(checkable & covered) / len(checkable), 4) if checkable else 0.0,
        "uncovered_rules": uncovered,
        "manual_findings_excluded": sorted(r for r in live_rules if r.startswith(manual_prefix)),
        "artifact_consistency": consistency,
        "failures": failures,
        "cases": rows,
    }
    res_dir = SPEC / "results"
    res_dir.mkdir(parents=True, exist_ok=True)
    (res_dir / "validation.json").write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8")

    lines = ["# 变异测试验证（specs/078）", "",
             f"变异体 {total}，杀死 {killed}，变异分数 {score:.2%}。", "",
             f"**规则覆盖率**：审计器实际产出 {len(checkable)} 条可检验规则（另有 "
             f"{len(out['manual_findings_excluded'])} 条人工发现不适用变异样本），"
             f"其中 {out['covered_rules']} 条有样本覆盖，覆盖率 {out['rule_coverage']:.2%}。", "",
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
    if uncovered:
        lines += ["", "## 未覆盖规则", "",
                  "以下规则在真实仓库产出 finding，但尚无变异样本证明其检出能力：", ""]
        for r in uncovered:
            lines.append(f"- `{r}`")
    (res_dir / "validation.md").write_text("\n".join(lines) + "\n", encoding="utf-8")

    print(f"mutation score {score:.2%} ({killed}/{total})")
    print(f"rule coverage {out['rule_coverage']:.2%} "
          f"({out['covered_rules']}/{len(checkable)} checkable rules)")
    if uncovered:
        print("  UNCOVERED:", ", ".join(uncovered))
    for r in failures:
        print("  SURVIVED", r["id"], "missing", r["missing"], "unexpected", r["unexpected"])
    bad_consistency = [c for c in consistency if not c["ok"]]
    for c in consistency:
        print(("  PASS " if c["ok"] else "  FAIL ") + c["check"]
              + f"  manifest={c['manifest']} disk={c['disk']}")
    return 0 if not failures and not bad_consistency else 1


if __name__ == "__main__":
    sys.exit(main())
