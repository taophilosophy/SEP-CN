# -*- coding: utf-8 -*-
"""A2.5 e2e：task create 覆盖 flags／find_zh_doc 三级／错误码（073-A2.5，2026-12-05）。

在系统临时目录建最小树，不触碰生产任务账。用法：
  python specs/073-residual-consolidation/bin/a2_5_e2e.py [sep 路径]
"""

import json
import pathlib
import subprocess
import sys
import tempfile

DEFAULT_SEP = pathlib.Path(__file__).resolve().parents[3] / "sep-core/target/release/sep.exe"


def main() -> int:
    sep = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_SEP
    root = pathlib.Path(tempfile.mkdtemp(prefix="a25-e2e-"))
    (root / "rules").mkdir()
    (root / "zh" / "a").mkdir(parents=True)
    (root / "baseline").mkdir()
    (root / "tasks").mkdir()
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
    # 一级（a.md）与二级（basename）都不命中；三级按英文标题唯一命中 c/other.md
    (root / "zh/SUMMARY.md").write_text("* [Some Prefix Test Entry Alpha](c/other.md)\n", encoding="utf-8")
    (root / "zh/a/a.md").write_text("# A\n", encoding="utf-8")

    def run(*args: str) -> tuple[int, str, str]:
        proc = subprocess.run(
            [str(sep), "--root", str(root), "task", *args],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
        )
        return proc.returncode, proc.stdout, proc.stderr

    results = []

    def check(name: str, got: int, want: int, detail: str = "") -> None:
        results.append({"case": name, "exit": got, "want": want, "ok": got == want, "detail": detail})

    code, _, _ = run("show", "missing")
    check("show 不存在 → 1", code, 1)

    code, out, _ = run("create", "b", "--kind", "bogus")
    check("create kind 非法 → 2", code, 2, out.strip()[:120])

    code, out, _ = run(
        "create",
        "a",
        "--kind",
        "retranslate",
        "--from",
        "a",
        "--spec-audience",
        "中文哲学研究者",
    )
    task = json.loads(out) if code == 0 else {}
    check("create 成功（含 --from 与 --spec-audience）", code, 0, out.strip()[:120])
    check(
        "find_zh_doc 三级命中 c/other.md",
        task.get("zh_doc") == "zh/c/other.md",
        True,
        str(task.get("zh_doc")),
    )
    check(
        "spec-audience 覆盖生效",
        (task.get("project_spec") or {}).get("audience") == "中文哲学研究者",
        True,
        str((task.get("project_spec") or {}).get("audience")),
    )

    code, out, _ = run("create", "a", "--kind", "retranslate")
    check("create 已存在 → 3", code, 3, out.strip()[:120])

    code, out, _ = run(
        "create",
        "c",
        "--kind",
        "retranslate",
        "--translation-mode",
        "human",
        "--spec-pe-level",
        "light",
    )
    check("spec-pe-level 与 human 冲突 → 2", code, 2, out.strip()[:120])

    print(json.dumps({"root": str(root), "results": results}, ensure_ascii=False, indent=2))
    return 0 if all(r["ok"] for r in results) else 1


if __name__ == "__main__":
    sys.exit(main())
