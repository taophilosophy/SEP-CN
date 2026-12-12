# -*- coding: utf-8 -*-
"""A2.5b e2e：compare／detect-updates／reopen 的 en lint 门可红可绿（073-A2.5b，2026-12-12）。

在系统临时目录建最小树，不触碰生产文件。用法：
  python specs/073-residual-consolidation/bin/a2_5b_e2e.py [sep 路径]
退出码：0 全部符合；1 有不符合。
"""

import json
import pathlib
import subprocess
import sys
import tempfile

DEFAULT_SEP = pathlib.Path(__file__).resolve().parents[3] / "sep-core/target/release/sep.exe"
if sys.platform != "win32":
    DEFAULT_SEP = DEFAULT_SEP.with_suffix("")

CLEAN = "# X\n\n正文。\n\n* 甲\n\n## Related Entries\n\n[Y](../b/y.md)\n"
DIRTY = "# X\n\n- 甲\n"  # MD004（短横列表）+ MD022（标题下无空行）


def build_root(tag: str) -> pathlib.Path:
    root = pathlib.Path(tempfile.mkdtemp(prefix=f"a25b-{tag}-"))
    (root / "rules").mkdir()
    (root / "baseline").mkdir()
    (root / "zh" / "a").mkdir(parents=True)
    (root / "en" / "a").mkdir(parents=True)
    (root / "en" / "b").mkdir(parents=True)
    (root / "html" / "x").mkdir(parents=True)
    (root / "tasks" / "x").mkdir(parents=True)
    (root / "journal" / "x").mkdir(parents=True)
    (root / "en/b/y.md").write_text("# Y\n\n正文。\n", encoding="utf-8")
    (root / "en/a/x.md").write_text(CLEAN, encoding="utf-8")
    (root / "html/x/index.html").write_text(
        "<html><head><meta name=\"citation_title\" content=\"X\"></head>"
        "<body><!-- BEGIN ARTICLE HTML --><p>正文。</p><!-- END ARTICLE HTML --></body></html>",
        encoding="utf-8",
    )
    (root / "baseline/entries.json").write_text(
        json.dumps({"entries": [{
            "slug": "x",
            "title": "X",
            "files": [{"kind": "main", "sha256": "deadbeef"}],
            "yuanwen": {"md": "en/a/x.md", "sha256": "deadbeef"},
        }]}),
        encoding="utf-8",
    )
    (root / "rules/naming.json").write_text(
        json.dumps({
            "nodes": [{"identifier": "rv-01", "name": "review.term", "state": "rv-01_checked"}],
            "state_aliases": {},
            "revert_checkpoints": [],
        }),
        encoding="utf-8",
    )
    (root / "rules/pipeline.json").write_text(json.dumps({}), encoding="utf-8")
    (root / "tasks/x/x.json").write_text(
        json.dumps({"slug": "x", "kind": "retranslate", "state": "rv-01_checked",
                    "steps": [], "blockers": []}),
        encoding="utf-8",
    )
    return root


def run(sep: pathlib.Path, root: pathlib.Path, *args: str):
    proc = subprocess.run(
        [str(sep), "--root", str(root), "--json", *args],
        capture_output=True, text=True, encoding="utf-8", errors="replace",
    )
    try:
        data = json.loads(proc.stdout) if proc.stdout.strip() else {}
    except json.JSONDecodeError:
        data = {}
    return proc.returncode, data, proc.stderr


def main() -> int:
    sep = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_SEP
    results = []

    def check(name, got, want, detail=""):
        results.append({"case": name, "exit": got, "want": want,
                        "ok": got == want, "detail": detail})

    # 1) reopen --upstream-sync：干净／脏都只报告（默认不改退出码）
    for tag, body in (("clean", CLEAN), ("dirty", DIRTY)):
        root = build_root(f"reopen-{tag}")
        (root / "en/a/x.md").write_text(body, encoding="utf-8")
        rc, data, err = run(sep, root, "task", "reopen", "x", "--reason", "上游修订",
                            "--upstream-sync")
        check(f"reopen-{tag}-report", rc, 0, "默认只报告，不改变任务命令退出码")
        gate = (data.get("data") or {}).get("en_gate") or {}
        check(f"reopen-{tag}-status", gate.get("status"),
              "pass" if tag == "clean" else "fail", str(gate)[:200])

    # 2) reopen 带 --en-lint-gate：脏件红（3），干净件不红
    for tag, body, want in (("clean", CLEAN, 0), ("dirty", DIRTY, 3)):
        root = build_root(f"reopen-gate-{tag}")
        (root / "en/a/x.md").write_text(body, encoding="utf-8")
        rc, data, err = run(sep, root, "task", "reopen", "x", "--reason", "上游修订",
                            "--upstream-sync", "--en-lint-gate")
        check(f"reopen-gate-{tag}", rc, want, err[:200])

    # 3) detect-updates：队列 slug 命中本地 en 件时报告
    root = build_root("detect")
    new_html = root / "new.html"
    new_html.write_text(
        '<li><a href="entries/x/"><strong>X</strong></a> (A. Author) '
        "[REVISED: <em>December 1, 2026</em>]</li>",
        encoding="utf-8",
    )
    (root / "en/a/x.md").write_text(DIRTY, encoding="utf-8")
    rc, data, err = run(sep, root, "detect-updates", "--new-html", str(new_html),
                        "--feed", str(new_html), "--no-write")
    body = data.get("data") or {}
    gate = body.get("en_gate") or {}
    check("detect-report", rc, 0, err[:200])
    check("detect-status", gate.get("status"), "fail", str(gate)[:200])
    (root / "en/a/x.md").write_text(CLEAN, encoding="utf-8")
    rc, data, err = run(sep, root, "detect-updates", "--new-html", str(new_html),
                        "--feed", str(new_html), "--no-write")
    check("detect-clean-status", ((data.get("data") or {}).get("en_gate") or {}).get("status"),
          "pass", err[:200])

    bad = [r for r in results if not r["ok"]]
    print(json.dumps({"total": len(results), "failed": len(bad), "results": results},
                     ensure_ascii=False, indent=1))
    return 1 if bad else 0

if __name__ == "__main__":
    sys.exit(main())
