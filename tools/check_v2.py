#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""流程 v2 校验聚合门（T175 P1；check_all GATES）。

依次运行 T172–T175 的六个校验器；任一失败即退出 1。
TBX 样本校验自 T028（2026-12-05）起走 Rust `sep termbase tbx --check`。
"""

import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
COMMANDS = (
    ("rust", "termbase", "tbx", "--check", "baseline/termbase-sample.tbx"),
    ("tools/check_risk_matrix.py",),
    ("tools/check_model_registry.py",),
    ("tools/check_qa_scorecard.py",),
    ("tools/check_governance.py",),
    ("tools/check_t175.py",),
)


def sep_bin():
    """按 SEP_BIN → state/sep → target/release/sep 顺序探测二进制。"""
    env = os.environ.get("SEP_BIN")
    candidates = [env] if env else []
    candidates += [
        os.path.join(ROOT, "state", "sep"),
        os.path.join(ROOT, "state", "sep.exe"),
        os.path.join(ROOT, "sep-core", "target", "release", "sep"),
        os.path.join(ROOT, "sep-core", "target", "release", "sep.exe"),
    ]
    for path in candidates:
        if path and os.path.isfile(path):
            return path
    return None


def run(commands=COMMANDS):
    failures = []
    binary = sep_bin()
    for cmd in commands:
        if cmd[0] == "rust":
            if not binary:
                failures.append("%s -> 缺 sep 二进制（设 SEP_BIN 或先 cargo build --release）" % " ".join(cmd))
                continue
            argv = [binary] + list(cmd[1:])
        else:
            path = os.path.join(ROOT, cmd[0])
            argv = [sys.executable, path] + list(cmd[1:])
        r = subprocess.run(argv, cwd=ROOT, capture_output=True, text=True)
        if r.returncode != 0:
            out = (r.stdout or "") + (r.stderr or "")
            failures.append("%s -> %s" % (" ".join(cmd), out.strip()[-600:]))
    return failures


def main():
    failures = run()
    if failures:
        for item in failures:
            print("[FAIL] " + item)
        return 1
    print("[OK] 流程 v2 校验 6 项全部通过")
    return 0


if __name__ == "__main__":
    sys.exit(main())
