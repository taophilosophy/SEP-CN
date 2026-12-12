# -*- coding: utf-8 -*-
"""A2.2b e2e：apply-add 的 1.1 en lint 门可红可绿（073-A2.2b，2026-12-13）。

在系统临时目录建最小树，不触碰生产文件。用法：
  python specs/073-residual-consolidation/bin/a2_2b_e2e.py [sep 路径]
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

CLEAN_BODY = "<p>正文。</p>"
DIRTY_BODY = '<p>See <a href="../nonexistent/">Nonexistent</a>.</p>'  # 生成缺失本地链接


def build_root(tag: str, slug: str, body: str) -> pathlib.Path:
    root = pathlib.Path(tempfile.mkdtemp(prefix=f"a22b-{tag}-"))
    (root / "rules").mkdir()
    (root / "baseline/en-patches").mkdir(parents=True)
    (root / "baseline/en-patches/INDEX.json").write_text(
        json.dumps({"patches": []}), encoding="utf-8")
    (root / "zh").mkdir()
    (root / "en" / slug[0]).mkdir(parents=True)
    (root / "html" / slug).mkdir(parents=True)
    (root / "zh/SUMMARY.md").write_text("# Summary\n", encoding="utf-8")
    (root / f"html/{slug}/index.html").write_text(
        '<html><head><meta name="citation_title" content="X"></head>'
        f"<body><!-- BEGIN ARTICLE HTML -->{body}<!-- END ARTICLE HTML --></body></html>",
        encoding="utf-8",
    )
    (root / "baseline/entries.json").write_text(
        json.dumps({"entries": [{
            "slug": slug,
            "title": "X",
            "files": [{"kind": "main", "sha256": "deadbeef"}],
            "yuanwen": {"md": f"en/{slug[0]}/{slug}.md", "sha256": "deadbeef"},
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
    return root


def run(sep: pathlib.Path, root: pathlib.Path, *args: str):
    proc = subprocess.run(
        [str(sep), "--root", str(root), "--json", *args],
        capture_output=True, text=True, encoding="utf-8", errors="replace",
    )
    try:
        raw = json.loads(proc.stdout) if proc.stdout.strip() else {}
    except json.JSONDecodeError:
        raw = {}
    # Envelope 顶层；业务字段在 data 内
    data = raw.get("data") or {}
    return proc.returncode, data, proc.stderr


def main() -> int:
    sep = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_SEP
    results = []

    def check(name, cond, detail=""):
        results.append((name, cond, detail))

    # 绿例：干净转换 → en_gate pass；加 gate 也退 0
    g = build_root("green", "x", CLEAN_BODY)
    rc, data, err = run(sep, g, "catalog", "summary-add", "x", "--title-zh", "甲")
    gate = data.get("en_gate") or {}
    check("green 无 gate: rc=0", rc == 0, f"rc={rc} err={err[:120]}")
    check("green 无 gate: status=pass", gate.get("status") == "pass", json.dumps(gate, ensure_ascii=False)[:200])
    check("green en 件已生成", (g / "en/x/x.md").is_file())
    rc2, data2, err2 = run(sep, g, "catalog", "summary-add", "x", "--title-zh", "甲", "--en-lint-gate")
    check("green 重复 add 报已存在（夹具侧面证据）", rc2 == 3, f"rc={rc2}")

    g2 = build_root("green2", "y", CLEAN_BODY)
    rc, data, err = run(sep, g2, "catalog", "summary-add", "y", "--title-zh", "乙", "--en-lint-gate")
    gate = data.get("en_gate") or {}
    check("green --en-lint-gate: rc=0", rc == 0, f"rc={rc} err={err[:120]}")
    check("green --en-lint-gate: status=pass", gate.get("status") == "pass", json.dumps(gate, ensure_ascii=False)[:200])

    # 红例：生成缺失本地链接 → 有缺但默认只报告退 0；加 gate 判红退 1
    r = build_root("red", "z", DIRTY_BODY)
    rc, data, err = run(sep, r, "catalog", "summary-add", "z", "--title-zh", "丙")
    gate = data.get("en_gate") or {}
    check("red 无 gate: rc=0（只报告）", rc == 0, f"rc={rc} err={err[:160]}")
    check("red 无 gate: status=pass（不判红）", gate.get("status") == "pass", json.dumps(gate, ensure_ascii=False)[:300])
    check("red 无 gate: missing 非空（逐条入报告）",
          bool((gate.get("missing") or [])), json.dumps(gate, ensure_ascii=False)[:300])
    en_md = r / "en/z/z.md"
    check("red en 件含缺失链接", en_md.is_file() and "../n/nonexistent.md" in en_md.read_text(encoding="utf-8"),
          en_md.read_text(encoding="utf-8")[:200] if en_md.is_file() else "缺件")

    r2 = build_root("red2", "w", DIRTY_BODY)
    rc, data, err = run(sep, r2, "catalog", "summary-add", "w", "--title-zh", "丁", "--en-lint-gate")
    gate = data.get("en_gate") or {}
    check("red --en-lint-gate: rc=1（门红）", rc == 1, f"rc={rc} err={err[:160]}")
    check("red --en-lint-gate: status=fail", gate.get("status") == "fail", json.dumps(gate, ensure_ascii=False)[:300])

    failed = 0
    for name, cond, detail in results:
        print(("PASS " if cond else "FAIL ") + name + ("" if cond else f"  [{detail}]"))
        if not cond:
            failed += 1
    print(f"\n{len(results) - failed}/{len(results)} 通过")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
