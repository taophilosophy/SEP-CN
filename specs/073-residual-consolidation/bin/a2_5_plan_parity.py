# -*- coding: utf-8 -*-
"""A2.5 复核：task_plan 决策逐条对拍＋序列化字节一致（073-A2.5，2026-12-05）。

只读：调用 Python task_ops 的派生态与 `sep task plan` 比较；序列化用 A2.5 e2e
临时树产出的任务文件（不存在时自建）。
"""

import json
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[3]
SEP = ROOT / "sep-core/target/release/sep.exe"
sys.path.insert(0, str(ROOT))

from tools import task_ops  # noqa: E402


def sep_plan() -> dict:
    proc = subprocess.run(
        [str(SEP), "--json", "--root", str(ROOT), "task", "plan"],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if proc.returncode != 0:
        raise SystemExit(f"sep task plan 失败：{proc.returncode}\n{proc.stderr}")
    return json.loads(proc.stdout)["data"]


def main() -> int:
    rust = sep_plan()
    py = {
        "order": task_ops.ORDER["retranslate"],
        "steps": task_ops.STEPS,
        "expected_prev": {step: task_ops.expected_prev("retranslate", step) for step in task_ops.STEPS},
    }
    report = {
        "order": {"python": len(py["order"]), "rust": len(rust["order"]), "equal": py["order"] == rust["order"]},
        "steps": {"python": len(py["steps"]), "rust": len(rust["steps"]), "equal": py["steps"] == rust["steps"]},
        "expected_prev": {
            "python": len(py["expected_prev"]),
            "rust": len(rust["expected_prev"]),
            "equal": py["expected_prev"] == rust["expected_prev"],
        },
    }

    # 二次序列化：同一任务内容按 Python indent=2 重新编码，与 Rust 落盘逐字节比较。
    root = pathlib.Path(tempfile.mkdtemp(prefix="a25-serde-"))
    for sub in ("rules", "zh/a", "baseline", "tasks"):
        (root / sub).mkdir(parents=True, exist_ok=True)
    (root / "rules/naming.json").write_text(
        json.dumps({"nodes": [], "state_aliases": {}, "revert_checkpoints": []}), encoding="utf-8"
    )
    (root / "baseline/entries.json").write_text(
        json.dumps(
            {
                "entries": [
                    {
                        "slug": "a",
                        "title": "Test Entry Alpha",
                        "pubinfo": {"substantive_revision": "2024-01-01"},
                        "archive_edition": "e1",
                        "files": [{"kind": "main", "sha256": "abc"}],
                    }
                ]
            }
        ),
        encoding="utf-8",
    )
    (root / "zh/SUMMARY.md").write_text("* [A](a/a.md)\n", encoding="utf-8")
    (root / "zh/a/a.md").write_text("# A\n", encoding="utf-8")
    proc = subprocess.run(
        [str(SEP), "--root", str(root), "task", "create", "a", "--kind", "retranslate"],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if proc.returncode != 0:
        raise SystemExit(f"create 失败：{proc.returncode}\n{proc.stderr}")
    task = json.loads(proc.stdout)
    on_disk = (root / "tasks/a/a.json").read_bytes()
    py_bytes = json.dumps(task, ensure_ascii=False, indent=2).encode("utf-8")
    report["serialization"] = {
        "bytes_rust": len(on_disk),
        "bytes_python": len(py_bytes),
        "equal": on_disk == py_bytes,
        "trailing_newline": on_disk.endswith(b"\n"),
    }

    ok = all(v["equal"] for v in report.values()) and not report["serialization"]["trailing_newline"]
    print(json.dumps({"ok": ok, "report": report}, ensure_ascii=False, indent=2))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
