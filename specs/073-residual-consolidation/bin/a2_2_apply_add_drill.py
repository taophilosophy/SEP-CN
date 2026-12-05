# -*- coding: utf-8 -*-
"""A2.2 apply-add 实跑演练（073-A2.2，2026-12-06）。

在系统临时目录建最小树（复制生产 SUMMARY），跑 `sep catalog summary-add`，
断言：SUMMARY 新行、stub 内容、baseline zh_doc、幂等拒绝。不触碰生产树。
"""

import json
import pathlib
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[3]
SEP = ROOT / "sep-core/target/release/sep.exe"
SLUG = "zz-apply-add"


def main() -> int:
    tmp = pathlib.Path(tempfile.mkdtemp(prefix="a22-add-"))
    (tmp / "zh").mkdir()
    (tmp / "baseline").mkdir()
    (tmp / "en" / "z").mkdir(parents=True)
    shutil.copyfile(ROOT / "zh/SUMMARY.md", tmp / "zh/SUMMARY.md")
    entries = {
        "schema": "sep-cn-baseline/1",
        "entries": [
            {
                "slug": SLUG,
                "title": "Apply Add Drill",
                "authors": ["Doe, Jane"],
                "pubinfo": {"first_published": "2020-01-01"},
                "archive_edition": "e1",
                "files": [{"path": f"html/{SLUG}/index.html", "sha256": "x", "bytes": 1, "kind": "main"}],
            }
        ],
        "updated_at": "2026-12-06T00:00:00Z",
    }
    (tmp / "baseline/entries.json").write_text(json.dumps(entries, ensure_ascii=False, indent=2), encoding="utf-8")
    (tmp / "en/z" / f"{SLUG}.md").write_text("# Apply Add Drill\n\nBody.\n", encoding="utf-8")

    def run() -> tuple[int, str, str]:
        proc = subprocess.run(
            [str(SEP), "--json", "--root", str(tmp), "catalog", "summary-add", SLUG, "--title-zh", "申请演练", "--file", SLUG],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
        )
        return proc.returncode, proc.stdout, proc.stderr

    results = []

    def check(name: str, ok: bool, detail: str = "") -> None:
        results.append({"case": name, "ok": ok, "detail": detail})

    code, out, err = run()
    check("首次 apply-add 成功", code == 0, f"exit={code} err={err[:200]}")
    summary = (tmp / "zh/SUMMARY.md").read_text(encoding="utf-8")
    want_line = f"* [申请演练 Apply Add Drill (Jane Doe)](z/{SLUG}.md)"
    check("SUMMARY 新行（标题＋英文＋作者＋路径）", want_line in summary, want_line)
    stub = tmp / "zh/z" / f"{SLUG}.md"
    check("stub 仅 H1 且文字一致", stub.is_file() and stub.read_text(encoding="utf-8") == f"# 申请演练 Apply Add Drill (Jane Doe)\n", stub.read_text(encoding="utf-8") if stub.is_file() else "missing")
    base = json.loads((tmp / "baseline/entries.json").read_text(encoding="utf-8"))
    rec = next(e for e in base["entries"] if e["slug"] == SLUG)
    check("baseline zh_doc 回填", rec.get("zh_doc") == f"zh/z/{SLUG}.md", str(rec.get("zh_doc")))
    task = json.loads(out) if out.strip().startswith("{") else {}
    check("返回 envelope 报 convert 状态", "convert_ok" in (task.get("data") or {}), str(task.get("data", {}).get("convert_ok")))

    code2, _, _ = run()
    check("二次运行拒绝（目标文件已存在，退出 3）", code2 == 3, f"exit={code2}")

    print(json.dumps({"root": str(tmp), "results": results}, ensure_ascii=False, indent=2))
    ok = all(r["ok"] for r in results)
    if ok:
        shutil.rmtree(tmp, ignore_errors=True)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
