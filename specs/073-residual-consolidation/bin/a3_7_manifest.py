#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""073-A3.7 历史 specs .py 冻结清单生成器。

从 `git ls-files 'specs/**/*.py'` 取全量路径（排除生成器自身），逐件计算
当前工作树字节的 SHA-256、所属规格、模块 docstring 首行用途、git 最后
变更日期与分类，输出 UTF-8 + LF 的 TSV：

  specs/073-residual-consolidation/results/py-history-manifest.tsv

列：path, sha256, spec, purpose, last_ref_date, category

口径：
  * 路径域：`git ls-files 'specs/**/*.py'` 减去生成器自身
    `specs/073-residual-consolidation/bin/a3_7_manifest.py`。生成器不是
    历史冻结件，且不在 A3.6 活跃件／035 豁免件名单内；显式排除可保持
    清单与跟踪清单逐行对账 0 差异，并避免自指。生成器被提交后仍按同一
    排除口径处理（对账时两侧同时剔除该路径）。
  * sha256：`Path.read_bytes()` 原样字节，不归一换行／编码。
  * spec：路径第二段，如 `058-term-full-reextraction`。
  * purpose：模块 docstring 首个非空物理行；压缩空白、弯引号规范、截断
    200 字符；无 docstring 记空。
  * last_ref_date：`git log -1 --format=%as -- <path>` 的等价聚合实现
    （单次 `git log --format=%as --name-only` 按路径取首次出现），无记录记空。
  * category：`active-a3-6`（A3.6 点名的 13 件活跃证据脚本）、
    `exempt-pdf`（035 entry_pdf，随 PDF 豁免）、其余为 `history`。

用法：
  python specs/073-residual-consolidation/bin/a3_7_manifest.py
  python specs/073-residual-consolidation/bin/a3_7_manifest.py --check
"""

from __future__ import annotations

import argparse
import ast
import hashlib
import pathlib
import re
import subprocess
import sys
import warnings

REPO = pathlib.Path(__file__).resolve().parents[3]
OUT_REL = "specs/073-residual-consolidation/results/py-history-manifest.tsv"
SELF_REL = "specs/073-residual-consolidation/bin/a3_7_manifest.py"

ACTIVE_A3_6 = {
    "specs/013-person-attribution/bin/gnd_triage.py",
    "specs/039-md-standardization/bin/migrate_en_patches.py",
    "specs/044-b0b1-baseline/bin/b0_scan_all.py",
    "specs/058-term-full-reextraction/bin/term_collision_notes.py",
    "specs/059-toc-title-normalize/bin/recheck.py",
    "specs/060-six-axis-quality-gates/bin/nonlatin_scan.py",
    "specs/062-phase12-recheck/bin/phase12.py",
    "specs/070-full-rust-migration/bin/t013_check.py",
    "specs/073-residual-consolidation/bin/citations_ledger.py",
    "specs/073-residual-consolidation/bin/d7_check.py",
    "specs/073-residual-consolidation/bin/p11_reclass.py",
    "specs/073-residual-consolidation/bin/p11_triage.py",
    "specs/078-independent-security-audit/bin/audit.py",
}

EXEMPT_PDF = {
    "specs/035-entry-pdf/bin/entry_pdf.py",
}

HEADER = ("path", "sha256", "spec", "purpose", "last_ref_date", "category")
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
MAX_PURPOSE = 200


def _git_bytes(repo: pathlib.Path, args: list[str]) -> bytes:
    proc = subprocess.run(
        ["git", "-C", str(repo)] + args,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=False,
    )
    if proc.returncode != 0:
        raise RuntimeError(
            "git 失败（退出码 %d）：git %s\n%s"
            % (
                proc.returncode,
                " ".join(args),
                proc.stderr.decode("utf-8", errors="replace").strip(),
            )
        )
    return proc.stdout


def list_specs_py(repo: pathlib.Path) -> list[str]:
    raw = _git_bytes(repo, ["ls-files", "-z", "--", "specs/**/*.py"])
    paths = []
    for item in raw.split(b"\0"):
        if not item:
            continue
        path = item.decode("utf-8")
        if path == SELF_REL:
            continue
        paths.append(path)
    paths.sort()
    if len(paths) != len(set(paths)):
        raise RuntimeError("git ls-files 返回重复路径")
    return paths


def last_change_dates(repo: pathlib.Path) -> dict[str, str]:
    raw = _git_bytes(
        repo,
        [
            "log",
            "--format=%as",
            "--name-only",
            "--no-renames",
            "--",
            "specs/**/*.py",
        ],
    )
    dates: dict[str, str] = {}
    current = ""
    for line in raw.decode("utf-8", errors="replace").splitlines():
        if DATE_RE.match(line):
            current = line
        elif line.endswith(".py") and current:
            dates.setdefault(line, current)
    return dates


def normalize_purpose(text: str) -> str:
    if not text:
        return ""
    stripped = text.strip()
    if not stripped:
        return ""
    first = stripped.splitlines()[0].strip()
    first = " ".join(first.split())
    # 项目文风：直角引号统一改弯引号（仅作用于展示字段）。
    first = (
        first.replace("\u300c", "\u201c")
        .replace("\u300d", "\u201d")
        .replace("\u300e", "\u2018")
        .replace("\u300f", "\u2019")
    )
    if len(first) > MAX_PURPOSE:
        first = first[:MAX_PURPOSE]
    return first


def module_purpose(path: pathlib.Path) -> str:
    data = path.read_bytes()
    text = data.decode("utf-8-sig", errors="replace")
    try:
        with warnings.catch_warnings():
            warnings.simplefilter("ignore", SyntaxWarning)
            tree = ast.parse(text, filename=str(path))
        doc = ast.get_docstring(tree) or ""
    except SyntaxError:
        doc = ""
    return normalize_purpose(doc)


def sha256_file(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def classify(path: str) -> str:
    if path in ACTIVE_A3_6:
        return "active-a3-6"
    if path in EXEMPT_PDF:
        return "exempt-pdf"
    return "history"


def build_rows(repo: pathlib.Path) -> list[tuple[str, str, str, str, str, str]]:
    paths = list_specs_py(repo)
    dates = last_change_dates(repo)
    rows = []
    for rel in paths:
        parts = rel.split("/")
        if len(parts) != 4 or parts[0] != "specs" or parts[2] != "bin":
            raise RuntimeError("非规格脚本形态：%s" % rel)
        abs_path = repo / rel
        if not abs_path.is_file():
            raise RuntimeError("跟踪文件不在工作树：%s" % rel)
        rows.append(
            (
                rel,
                sha256_file(abs_path),
                parts[1],
                module_purpose(abs_path),
                dates.get(rel, ""),
                classify(rel),
            )
        )
    return rows


def render(rows: list[tuple[str, str, str, str, str, str]]) -> bytes:
    lines = ["\t".join(HEADER)]
    for row in rows:
        cells = []
        for cell in row:
            cells.append(cell.replace("\t", " ").replace("\r", " ").replace("\n", " "))
        lines.append("\t".join(cells))
    return ("\n".join(lines) + "\n").encode("utf-8")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="生成或校验 A3.7 历史 specs .py 冻结清单")
    parser.add_argument(
        "--out",
        default=str(REPO / OUT_REL),
        help="输出路径（默认仓库内 results/py-history-manifest.tsv）",
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="不写回，仅校验现有清单与重算结果逐字节一致",
    )
    args = parser.parse_args(argv)

    rows = build_rows(REPO)
    payload = render(rows)
    out_path = pathlib.Path(args.out)
    counts = {
        "history": sum(1 for r in rows if r[5] == "history"),
        "active-a3-6": sum(1 for r in rows if r[5] == "active-a3-6"),
        "exempt-pdf": sum(1 for r in rows if r[5] == "exempt-pdf"),
    }

    if args.check:
        if not out_path.is_file():
            print("清单不存在：%s" % out_path, file=sys.stderr)
            return 1
        current = out_path.read_bytes()
        if current != payload:
            print(
                "清单不一致：现有 %d 字节，重算 %d 字节" % (len(current), len(payload)),
                file=sys.stderr,
            )
            return 1
        print(
            "OK 清单一致：%d 行数据（history=%d／active-a3-6=%d／exempt-pdf=%d）"
            % (len(rows), counts["history"], counts["active-a3-6"], counts["exempt-pdf"])
        )
        return 0

    out_path.parent.mkdir(parents=True, exist_ok=True)
    previous = out_path.read_bytes() if out_path.is_file() else None
    out_path.write_bytes(payload)
    state = "未变" if previous == payload else "已写入"
    print(
        "清单%s：%d 行数据（history=%d／active-a3-6=%d／exempt-pdf=%d）→ %s"
        % (
            state,
            len(rows),
            counts["history"],
            counts["active-a3-6"],
            counts["exempt-pdf"],
            OUT_REL,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
