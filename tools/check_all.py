# -*- coding: utf-8 -*-
"""一键全量合规复核（用户 2026-10-27 指令：新增一整套流程确保项目整体符合
哲学学术规范并落地；收工前/推审前跑一次，输出逐项门禁结果）。

覆盖（与 checks.yml CI 一致，另含需本地数据的项；2026-11-17 增第 11 项转换保真，specs/039 P9；
2026-11-17 增目录布局一致性，ADR-0067；2026-11-19 增账实一致性严格档，specs/052）：
  check_summary / check_layout（layout.json 单一源，L1–L4） / check_stages（pipeline.json 判据表，S1–S4） /
  check_mulu_s / check_doc_size / check_junk / clean（缓存与临时物，--check --strict） /
  check_images / check_terms / check_quotes / check_academic（词条+任务版本钉）/
  check_math_zh（译文侧公式体例，021 九类，D26 接线）/
  divergence（原始物分歧账，ADR-0045：en/ 静默改动未登记即红）/ 单元测试；
  可选 --all：加 baseline_audit（依赖本地 en/ 原始物）、divergence --deep
  （base_commit 的 git blob 复算，需完整历史）与 compare 全量对比
  （依赖网络，默认不跑）。

用法:
  python tools/check_all.py [--all] [--quiet] [--python-gates]
  python tools/check_all.py --list-gates   # 输出 CI 门禁矩阵 JSON（checks.yml 的 strategy 数据源）
输出: 人读逐项结果走 stdout；退出码 0 全绿 / 1 有失败。

门禁清单是本仓 CI 的唯一事实源：`.github/workflows/checks.yml` 不抄命令，
用 `--list-gates` 的 JSON 生成矩阵作业（每项一个作业，红灯即指向具体门禁）。
新增门禁只改 GATES，CI 自动跟随（ADR-0061）。

T054：本地存在 `sep-core/target/release/sep` 时，docsize／junk／quotes／clean 四项
改走 Rust；`--python-gates` 强制回退 Python（CI 无二进制自动回退）。
"""

import argparse
import json
import os
import subprocess
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# (人读名称, 矩阵键, argv)。argv 相对仓库根：门禁走 tools/，单元测试走 -m。
# 可判性四件套登记（rules/08 §14；specs/040 F-10）：机检谓词＝命令本身；预期
# 命中数＝硬违例 0（常态全绿；fidelity 预期 no-baseline 2 件历史孤儿豁免不拦，
# specs/039 P9；layout 首次全量预期 L2=0/L3=0/L4=0，L1 恒 0；clean 只拦保护件
# 缺失/越界，垃圾数量仅报告不改变退出码）；幂等＝全部只读判官
# （ADR-0063 判定权表）；一行回退＝git revert 引入该门禁的提交（GATES 删行即撤，
# CI 矩阵自动跟随）。
GATES = [
    ("SUMMARY 结构审计", "summary", ["tools/check_summary.py"]),
    ("目录布局一致性", "layout", ["tools/check_layout.py"]),
    # 文档形态三件套（ADR-0092）：机检谓词＝check_doc_shape.py；预期命中 0 issue；
    # 只读判官（幂等）；一行回退＝删除本行（CI 矩阵自动跟随）。
    ("文档形态三件套", "doc-shape", ["tools/check_doc_shape.py"]),
    ("判据登记表一致性", "stages", ["tools/check_stages.py"]),
    ("分类目录对应性", "mulu", ["tools/check_mulu_s.py"]),
    ("单体文件大小", "docsize", ["tools/check_doc_size.py"]),
    ("垃圾与产物入库", "junk", ["tools/check_junk.py"]),
    ("缓存与临时物", "clean", ["tools/clean.py", "--check", "--strict"]),
    ("图片引用完整性", "images", ["tools/check_images.py", "--gate"]),
    ("术语一致性", "terms", ["tools/check_terms.py"]),
    ("直角引号总检", "quotes", ["tools/check_quotes.py"]),
    ("哲学学术规范", "academic", ["tools/check_academic.py"]),
    ("公式体例总检", "mathzh", ["tools/check_math_zh.py", "--strict"]),
    ("原始物分歧账", "divergence", ["tools/divergence.py", "verify"]),
    ("转换保真（en≡html 基线）", "fidelity", ["tools/check_yuanwen_fidelity.py", "--gate"]),
    (
        "英文镜像完整性（引用闭包/游离件/补丁命中）",
        "en-integrity",
        ["tools/en_integrity.py", "--all", "--out", "state/en-integrity-full.json"],
    ),
    ("补丁池合法性（命中/准入/INDEX/公共性）", "en-patches", ["tools/check_en_patches.py", "--strict"]),
    ("中文体例归一（s2.4 三轴结构面）", "style", ["tools/check_pairs.py", "--gate", "--all"]),
    ("账实一致性（清账/过程记录，严格档）", "ledger", ["tools/check_taskfile_invariant.py", "--strict"]),
    ("目录四方重放网络", "catalog-net", ["tools/check_catalog_network.py", "--gate"]),
    ("规范登记册一致性", "standards", ["specs/046-standards-compliance/bin/verify_standards.py"]),
    ("规范标准表同步", "standards-table", ["tools/standards_table.py", "--check"]),
    ("流程 v2 校验", "v2-checks", ["tools/check_v2.py"]),
    ("术语概念层（ADR-0084 D5=B，2026-12-01 起新登记）", "term-concepts", ["tools/check_term_concepts.py"]),
    ("锚点零命中率（073-A1.9；阈值 2.0%）", "term-anchor", ["tools/check_term_anchor.py", "--threshold", "2.0"]),
    ("Q 台账与 TBX 双登记（073-F3）", "citation-overlap", ["tools/check_citation_overlap.py"]),
]
UNIT_TESTS = ("管线单元测试", "unittest", ["-m", "unittest", "discover", "-s", "tools/tests"])
OPTIONAL = [
    ("基线完整性审计（本地 en/）", ["tools/baseline_audit.py"], False),
    ("英文镜像深度复核（本地 en/）", ["tools/en_integrity.py", "--all", "--quiet"], False),
    ("原始物分歧深核（git 历史）", ["tools/divergence.py", "verify", "--deep"], False),
    # 069 T048：parity 只作本地档，不进 --list-gates／checks.yml 矩阵；无二进制显式跳过。
    ("TBX 渲染 parity（terms，本地档）", ["termbase", "render", "--kind", "terms", "--check"], True),
    ("TBX 渲染 parity（persons，本地档）", ["termbase", "render", "--kind", "persons", "--check"], True),
]

# T054：本地有 sep 二进制时四项 B1 判据改调 Rust；CI 无二进制自动回退 Python。
SEP_BIN = os.path.join(
    ROOT, "sep-core", "target", "release", "sep.exe" if os.name == "nt" else "sep")
SEP_ARGS = {
    "docsize": ["check", "doc-size"],
    "junk": ["check", "junk"],
    "quotes": ["check", "quotes"],
    "clean": ["clean", "--check", "--strict"],
    # T068／A5.4：Rust 门覆盖点号件（2,418）；无二进制时回退 Python（1,873）。
    "fidelity": ["check", "fidelity", "--gate"],
    "term-anchor": ["check", "term-anchor", "--threshold", "2.0"],
    # 073-F3：Rust 门读 Q 台账与三表；无二进制时回退 tools/check_citation_overlap.py。
    "citation-overlap": ["check", "citation-overlap"],
}


def run(argv):
    """执行 argv（首项为仓库相对脚本），返回退出码与合并输出。"""
    r = subprocess.run([sys.executable, *argv], cwd=ROOT, capture_output=True, text=True)
    return r.returncode, (r.stdout + r.stderr).strip()


def run_gate(key, argv, force_python=False):
    """四项 B1 判据优先走 sep；无二进制或强制回退时保持 Python。"""
    if force_python or not os.path.isfile(SEP_BIN) or key not in SEP_ARGS:
        return run(argv)
    r = subprocess.run(
        [SEP_BIN, "--json", "--root", ".", *SEP_ARGS[key]],
        cwd=ROOT, capture_output=True, text=True)
    return r.returncode, (r.stdout + r.stderr).strip()


def gate_matrix():
    """CI 门禁矩阵数据源（checks.yml 的 plan 作业消费）：每项 key/name/run。

    run 以 `python` 书写（GitHub Actions ubuntu runner 的解释器名），与本地
    sys.executable 无关；顺序即 GATES 顺序，末尾附单元测试项。
    """
    items = [{"key": key, "name": name, "run": "python " + " ".join(argv)} for name, key, argv in GATES]
    items.append({"key": UNIT_TESTS[1], "name": UNIT_TESTS[0], "run": "python " + " ".join(UNIT_TESTS[2])})
    return items


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--all", action="store_true", help="加本地数据项（baseline_audit）")
    ap.add_argument("--quiet", action="store_true", help="只输出失败项与汇总")
    ap.add_argument("--python-gates", action="store_true",
                    help="强制四项 B1 判据走 Python（sep 回退开关）")
    ap.add_argument(
        "--list-gates",
        action="store_true",
        dest="list_gates",
        help="输出 CI 门禁矩阵 JSON（单行，供 GITHUB_OUTPUT）后退出",
    )
    args = ap.parse_args(argv)

    if args.list_gates:
        # 单行紧凑 JSON：checks.yml 直接写入 GITHUB_OUTPUT 再 fromJSON 展开矩阵
        sys.stdout.write(json.dumps({"include": gate_matrix()}, ensure_ascii=False, separators=(",", ":")))
        return 0

    # 各门禁相互独立，并行执行（能并行的并行）
    from concurrent.futures import ThreadPoolExecutor

    results = []
    with ThreadPoolExecutor(max_workers=4) as pool:
        futs = {pool.submit(run_gate, key, cmd, args.python_gates): name for name, key, cmd in GATES}
        for fut, name in futs.items():
            rc, out = fut.result()
            results.append((name, rc, out))
    for name, rc, out in results:
        if not args.quiet or rc:
            print("[%s] %s%s" % ("OK " if rc == 0 else "FAIL", name, "" if rc == 0 else "\n" + out[-1200:]))

    # 单元测试
    name, _key, cmd = UNIT_TESTS
    rc, out = run(cmd)
    results.append((name, rc, out))
    if not args.quiet or rc:
        print("[%s] %s" % ("OK " if rc == 0 else "FAIL", name))

    if args.all:
        for name, cmd, rust in OPTIONAL:
            if rust:
                if not os.path.isfile(SEP_BIN):
                    print("[SKIP] %s（无 sep 二进制：先 cargo build --release）" % name)
                    continue
                r = subprocess.run([SEP_BIN, "--json", "--root", ".", *cmd],
                                   cwd=ROOT, capture_output=True, text=True)
                rc, out = r.returncode, (r.stdout + r.stderr).strip()
            else:
                rc, out = run(cmd)
            results.append((name, rc, out))
            print("[%s] %s" % ("OK " if rc == 0 else "WARN", name))

    failed = [n for n, rc, _ in results if rc not in (0,)]
    print(
        "\n== 汇总：%d 项，失败 %d%s" % (len(results), len(failed), ("：" + "、".join(failed)) if failed else "，全绿")
    )
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
