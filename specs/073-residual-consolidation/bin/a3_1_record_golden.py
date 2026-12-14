# -*- coding: utf-8 -*-
"""073-A3.1 golden 录制：为已迁移判据补录契约用例（sep_command → expected.json）。

用途：无 golden 的 Rust 命令件，批量补录后由 `sep golden --all` 回放。
前提：命令输出确定性（不含时间戳／随机；必要时登记 dynamic_fields）。
用法：python specs/073-residual-conso lidation/bin/a3_1_record_golden.py [--dry-run]
"""

import json
import pathlib
import subprocess
import sys

REPO = pathlib.Path(__file__).resolve().parents[3]
BIN = REPO / ("sep-core/target/release/sep.exe" if sys.platform == "win32" else "sep-core/target/release/sep")

CASES = {
    # case 名: (sep_command argv（不含 --json）, dynamic_fields)
    "check_math": (["check", "math"], []),
    "check_standard_monitor": (["check", "standard-monitor"], []),
    "check_format_closure": (["check", "format-closure", "en/a/action.md"], []),
    "mech_audit": (["mech-audit", "action"], []),
    "gen_en_summary": (["check", "gen-en-summary", "--check"], []),
}


def main() -> int:
    dry = "--dry-run" in sys.argv
    for case, (argv, dyn) in CASES.items():
        proc = subprocess.run(
            [str(BIN), "--json", "--root", str(REPO), *argv],
            capture_output=True, text=True, encoding="utf-8", errors="replace", cwd=REPO,
        )
        try:
            data = json.loads(proc.stdout)
        except json.JSONDecodeError:
            print(f"{case}: 输出非 JSON，跳过（rc={proc.returncode}）")
            continue
        exp = {"exit_code": proc.returncode, "stderr_text": "", "stdout_json": data.get("data") or {}}
        meta = {
            "artifacts": [],
            "command": [],
            "compare_mode": "canonical-json",
            "dynamic_fields": dyn,
            "exit_code": proc.returncode,
            "name": case,
            "sep_command": argv,
        }
        d = REPO / "tools/golden/cases" / case
        if dry:
            print(f"{case}: rc={proc.returncode} keys={list(exp['stdout_json'])[:6]}")
            continue
        d.mkdir(parents=True, exist_ok=True)
        (d / "meta.json").write_text(json.dumps(meta, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
        (d / "expected.json").write_text(json.dumps(exp, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
        print(f"{case}: 录制 rc={proc.returncode}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
