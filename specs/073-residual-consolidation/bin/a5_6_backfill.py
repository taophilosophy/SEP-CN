# -*- coding: utf-8 -*-
"""A5.6 任务账回填：zh_docs／scope_files（073-A5.6，2026-12-06）。

- zh_docs：现行 zh_doc 的单值转列表（主文在首；兼容期保留 zh_doc）；
- scope_files：catalog bundle（baseline/bundles.json 投影）映射的原子内 en 清单，
  `html/<slug>/index.html → en/<letter>/<slug>.md`，其余 `<base>.html → en/<letter>/<slug>.<base>.md`；
- 幂等：已有 zh_docs 且 scope_files 的件跳过；默认干跑，--go 写回（LF、indent=2、无末换行）。
"""

import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
TASKS = ROOT / "tasks"
BUNDLES = ROOT / "baseline/bundles.json"


def en_paths(slug: str, files: list[dict]) -> list[str]:
    letter = slug[0]
    main = f"en/{letter}/{slug}.md"
    out = []
    for item in files:
        name = item.get("file", "")
        if not name.endswith(".html"):
            continue
        base = name[: -len(".html")]
        # notes.html 是脚注承载，en 转换并入主文（073-G1 判例），不是独立原子。
        if base == "notes":
            continue
        out.append(main if base == "index" else f"en/{letter}/{slug}.{base}.md")
    out = sorted(set(out), key=lambda p: (p != main, p))
    return out


def main() -> int:
    go = "--go" in sys.argv
    # 移除旧字段（兼容期结束、Python 消费方清零后）：--go --drop-legacy
    drop_legacy = "--drop-legacy" in sys.argv
    bundles = json.loads(BUNDLES.read_text(encoding="utf-8"))["bundles"]
    report = {"go": go, "tasks": 0, "skipped": 0, "written": 0, "missing": [], "no_bundle": []}
    for path in sorted(TASKS.glob("*/*.json")):
        if path.parent.name == "manifests":
            continue
        task = json.loads(path.read_text(encoding="utf-8"))
        slug = task.get("slug")
        if not slug or task.get("kind") != "retranslate":
            continue
        report["tasks"] += 1
        if task.get("zh_docs") and task.get("scope_files") and not drop_legacy:
            report["skipped"] += 1
            continue
        files = bundles.get(slug)
        if not files:
            report["no_bundle"].append(slug)
            files = []
        scope = en_paths(slug, files)
        missing = [p for p in scope if not (ROOT / p).is_file()]
        if missing:
            report["missing"].append({"slug": slug, "paths": missing})
        zh_doc = task.get("zh_doc")
        task["zh_docs"] = [zh_doc] if zh_doc else []
        task["scope_files"] = scope
        if drop_legacy:
            task.pop("zh_doc", None)
        if go:
            raw = json.dumps(task, ensure_ascii=False, indent=2)
            with path.open("w", encoding="utf-8", newline="\n") as f:
                f.write(raw)
            report["written"] += 1
    summary = {
        "tasks": report["tasks"],
        "skipped": report["skipped"],
        "written": report["written"],
        "missing_count": len(report["missing"]),
        "no_bundle": len(report["no_bundle"]),
    }
    print(json.dumps({**summary, "go": go, "missing_sample": report["missing"][:5], "no_bundle_sample": report["no_bundle"][:5]}, ensure_ascii=False, indent=2))
    return 0 if not report["missing"] and not report["no_bundle"] else 1


if __name__ == "__main__":
    sys.exit(main())
