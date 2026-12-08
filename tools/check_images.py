# -*- coding: utf-8 -*-
"""图片引用检查（rules/01「图片」条款；CI check-images 工作流的数据源）。

检查项：
  1. 悬空引用 —— md 引用的本地图片文件不存在；
  2. 大小写不符 —— 仅大小写不同的文件存在（Windows 不敏感、Linux CI 404）；
  3. 未本地化 —— 引用 http(s)/data 等外部地址；
  4. 镜像资产对账 —— `en/assets/**` 是图片唯一派生库（ADR-0115）：每件须在 `html/<slug>/`
     有同路径对应且 sha256 一致；`html` 有而 `en` 无的单列报告（不硬拦）；
  5. 中文引用基座 —— `zh/**` 的图片引用须以 `../../en/assets/` 开头（ADR-0115）。

口径：
  * 只扫 md（跳过代码块与行内代码里的字面量，如文档示例 `<img src="imageN.jpg">`）；
  * `html/**` ADR-0027 起入库：目录在场即照常解析镜像引用；仅当克隆缺该目录（稀疏检出）时跳过并计数（ADR-0010 镜像桥）；
  * `html` 整目录缺位时镜像对账跳过（不假红）；
  * 只报告，不改内容；默认退出码 0（问题经报告落地，CI 由 check-images 工作流开 issue）；
  * `--gate`：悬空／大小写／外链／镜像对账硬项／中文基座任一 >0 退出 1（`tools/check_all.py` 门禁用）。

用法：
    python tools/check_images.py                  # 报告写 state/image-report.md（本地，不入库）
    python tools/check_images.py --out image-report.md   # CI 工作流用法（仓库根）
    python tools/check_images.py --gate           # 门禁模式：硬项 >0 退出 1
"""

import argparse
import hashlib
import os
import re
import sys
from pathlib import Path

# 就地重配置编码：不替换 sys.stdout 对象，避免被 unittest 等宿主导入时缓冲区已关闭
try:
    sys.stdout.reconfigure(encoding="utf-8")
except (AttributeError, ValueError, OSError):
    pass
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)
from tools.common import writable_path  # noqa: E402

SKIP_DIRS = {
    ".git",
    ".gitbook",
    "node_modules",
    "script",
    "state",
    ".zcode",
    ".vitepress",
    "public",
    "dist",
    "en",
    "html",
}
MD_IMG = re.compile(r"!\[(?:[^\[\]]|\[[^\[\]]*\])*\]\(\s*([^)\s]+)")
HTML_IMG = re.compile(r'<img[^>]*\bsrc=["\']([^"\']+)["\']', re.I)
# 图片文件作为链接目标（如 `[![](small.gif)](large.gif)` 的点击放大）；
# 同一行的两种写法可能重复命中，scan() 按（文件, 引用）去重。
LINK_IMG = re.compile(r"\]\(\s*([^)\s]+\.(?:png|jpe?g|gif|svg|webp|bmp))(?:\s|\))", re.I)
REMOTE = re.compile(r"^(https?:|data:|mailto:|ftp:|//)", re.I)
# 站点绝对路径（/xxx）：不是本仓相对引用（rules/01 要求 assets/ 相对路径），
# 多来自抄录的上游/检索页 HTML（如 termonline 数据里的 <img src='/root/...'>）。
# 单列为 absolute 告警，不计悬空（2026-11-19 specs/008 审计报告实测假阳性）。
ABS_PATH = re.compile(r"^/")
INLINE_CODE = re.compile(r"`[^`]*`")
IMG_EXT = (".png", ".jpg", ".jpeg", ".gif", ".svg", ".webp", ".bmp")

# 中文图片引用的唯一基座（ADR-0115：根 assets 已注销，en/assets 是唯一派生库）
ZH_IMG_BASE = "../../en/assets/"


def sha256(path, root=None):
    """文件摘要；路径钳制在仓库根常量 `ROOT` 内，越界即拒绝（S8707 fail closed）。

    `root` 参数保留调用兼容，但不作为安全基准：`--root` 来自 CLI，若用它做
    relative_to 基准，Sonar 仍视为同源污染。安全钳制只用由 `__file__` 推出的常量 ROOT。
    """
    target = Path(path).resolve()
    base = Path(ROOT).resolve()
    try:
        target.relative_to(base)
    except ValueError:
        raise ValueError("路径越出仓库根：%s" % path)
    h = hashlib.sha256()
    with open(target, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def mirror_assets(root):
    """en/assets 与 html 包内图片对账（ADR-0115）。

    返回 (orphan, mismatch, html_only, skipped)：
      orphan    —— en/assets 有而 html 无对应，硬红；
      mismatch  —— 同名文件 sha256 不一致，硬红；
      html_only —— html 包内有而 en/assets 未镜像，报告不硬拦；
      skipped   —— html 或 en/assets 缺位（稀疏检出），跳过对账。
    """
    en_root = os.path.join(root, "en", "assets")
    html_root = os.path.join(root, "html")
    if not os.path.isdir(en_root) or not os.path.isdir(html_root):
        return [], [], [], True
    en_files = {}
    for dirpath, _dirnames, filenames in os.walk(en_root):
        for fn in filenames:
            if fn.lower().endswith(IMG_EXT):
                full = os.path.join(dirpath, fn)
                rel = os.path.relpath(full, en_root).replace(os.sep, "/")
                en_files[rel] = full
    orphan, mismatch = [], []
    for rel, full in sorted(en_files.items()):
        html_full = os.path.join(html_root, rel)
        if not os.path.isfile(html_full):
            orphan.append((rel, "html 无对应"))
            continue
        a, b = os.path.getsize(full), os.path.getsize(html_full)
        if a != b:
            mismatch.append((rel, "大小 %d≠%d" % (a, b)))
        elif sha256(full, root) != sha256(html_full, root):
            mismatch.append((rel, "sha256 不一致"))
    html_only = []
    for dirpath, _dirnames, filenames in os.walk(html_root):
        for fn in filenames:
            if not fn.lower().endswith(IMG_EXT):
                continue
            full = os.path.join(dirpath, fn)
            rel = os.path.relpath(full, html_root).replace(os.sep, "/")
            cand = rel[len("assets/"):] if rel.startswith("assets/") else rel
            if cand not in en_files:
                html_only.append((rel, cand))
    return orphan, mismatch, sorted(html_only), False


def iter_refs(text):
    """逐行产出（引用, 种类）；种类 img/html=嵌入图片，link=图片文件作链接目标。

    跳过围栏代码块与行内代码（文档示例里的 `<img src="imageN.jpg">` 不算引用）。
    """
    fence = False
    for line in text.split("\n"):
        s = line.strip()
        if s.startswith("```") or s.startswith("~~~"):
            fence = not fence
            continue
        if fence:
            continue
        s = INLINE_CODE.sub("", line)
        for m in MD_IMG.finditer(s):
            yield m.group(1), "img"
        for m in HTML_IMG.finditer(s):
            yield m.group(1), "html"
        for m in LINK_IMG.finditer(s):
            yield m.group(1), "link"


def resolve(md_path, ref):
    target = os.path.normpath(os.path.join(os.path.dirname(md_path), ref.split("#")[0]))
    return target


def exact_exists(target):
    """文件存在且文件名大小写逐字符一致（Windows 的 isfile 大小写不敏感，会掩盖 CI 404）。"""
    if not os.path.isfile(target):
        return False
    d, base = os.path.split(target)
    try:
        return base in os.listdir(d)
    except OSError:
        return False


def case_hit(target):
    d, base = os.path.split(target)
    if not os.path.isdir(d):
        return None
    for cand in os.listdir(d):
        if cand.lower() == base.lower():
            return os.path.join(d, cand)
    return None


def scan(root):
    dangling, case_bad, remote, absolute, zh_base_bad, readable = [], [], [], [], [], 0
    referenced = set()
    md_files = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for fn in filenames:
            if fn.endswith(".md"):
                md_files.append(os.path.join(dirpath, fn))
    for path in md_files:
        rel = os.path.relpath(path, root).replace(os.sep, "/")
        try:
            with open(path, encoding="utf-8-sig") as f:
                text = f.read()
        except (OSError, UnicodeDecodeError):
            continue
        seen = set()
        for ref, kind in iter_refs(text):
            if ref in seen:
                continue
            seen.add(ref)
            if rel.startswith("zh/") and kind in ("img", "html", "link"):
                if not (REMOTE.match(ref) or ref.startswith("#") or ABS_PATH.match(ref)):
                    if not ref.startswith(ZH_IMG_BASE):
                        zh_base_bad.append((rel, ref))
            if kind == "link":
                # 图片文件作链接目标（放大图 / 译注里的外部图片链接）：
                # 外部地址不属图片本地化范畴（外链检查归 links.yml），只核本地存在性
                if REMOTE.match(ref) or ref.startswith("#") or ABS_PATH.match(ref):
                    continue
            elif REMOTE.match(ref) or ref.startswith("#"):
                remote.append((rel, ref))
                continue
            elif ABS_PATH.match(ref):
                absolute.append((rel, ref))
                continue
            target = resolve(path, ref)
            if exact_exists(target):
                readable += 1
                referenced.add(os.path.abspath(target))
                continue
            rel_target = os.path.relpath(target, root).replace(os.sep, "/")
            if rel_target.startswith("en/assets/") and not os.path.isdir(os.path.join(root, "en", "assets")):
                continue  # 镜像资产未随仓（CI 检出只有 en 的少量跟踪文件），跳过
            hit = case_hit(target)
            if hit:
                case_bad.append((rel, ref, os.path.relpath(hit, root).replace(os.sep, "/")))
            else:
                dangling.append((rel, ref))
    # 镜像资产对账（ADR-0115：根 assets 已注销，en/assets 为唯一派生库）
    asset_orphan, asset_mismatch, html_only, mirror_skipped = mirror_assets(root)
    return {
        "md_files": len(md_files),
        "readable": readable,
        "dangling": dangling,
        "case": case_bad,
        "remote": remote,
        "absolute": absolute,
        "zh_base_bad": sorted(set(zh_base_bad)),
        "asset_orphan": asset_orphan,
        "asset_mismatch": asset_mismatch,
        "html_only": html_only,
        "mirror_skipped": mirror_skipped,
    }


def render(res):
    out = ["# 图片检查报告", ""]
    out.append(
        "扫描 md %d 个；可解析本地引用 %d 条；悬空 %d、大小写不符 %d、外部地址 %d、"
        "站点绝对路径 %d；镜像资产：en 无 html 对应 %d、字节不一致 %d、html 未镜像 %d（报告）；"
        "中文基座违规 %d。"
        % (
            res["md_files"],
            res["readable"],
            len(res["dangling"]),
            len(res["case"]),
            len(res["remote"]),
            len(res.get("absolute", [])),
            len(res.get("asset_orphan", [])),
            len(res.get("asset_mismatch", [])),
            len(res.get("html_only", [])),
            len(res.get("zh_base_bad", [])),
        )
    )
    out.append("")
    if res.get("mirror_skipped"):
        out += ["镜像资产对账已跳过（en/assets 或 html 目录缺位，稀疏检出）。", ""]
    if res["dangling"]:
        out += ["## 悬空引用（引用的图片文件不存在）", "", "| 词条 | 引用 |", "| ---- | ---- |"]
        out += ["| %s | `%s` |" % (a, b) for a, b in res["dangling"]]
        out.append("")
    if res["case"]:
        out += ["## 大小写不符（Linux CI 会 404）", "", "| 词条 | 引用 | 实际文件 |", "| ---- | ---- | ---- |"]
        out += ["| %s | `%s` | `%s` |" % (a, b, c) for a, b, c in res["case"]]
        out.append("")
    if res["remote"]:
        out += ["## 未本地化（外部地址）", "", "| 词条 | 引用 |", "| ---- | ---- |"]
        out += ["| %s | `%s` |" % (a, b) for a, b in res["remote"]]
        out.append("")
    if res.get("absolute"):
        out += ["## 站点绝对路径（`/...`，非本仓相对引用，告警）", "", "| 文档 | 引用 |", "| ---- | ---- |"]
        out += ["| %s | `%s` |" % (a, b) for a, b in res["absolute"]]
        out.append("")
    if res.get("zh_base_bad"):
        out += [
            "## 中文图片引用基座违规（应为 `../../en/assets/`，ADR-0115）",
            "",
            "| 文档 | 引用 |",
            "| ---- | ---- |",
        ]
        out += ["| %s | `%s` |" % (a, b) for a, b in res["zh_base_bad"]]
        out.append("")
    if res.get("asset_orphan"):
        out += ["## 镜像资产缺失 html 对应（`en/assets` 有、`html` 无）", "", "| 资产 | 说明 |", "| ---- | ---- |"]
        out += ["| `%s` | %s |" % (a, b) for a, b in res["asset_orphan"]]
        out.append("")
    if res.get("asset_mismatch"):
        out += ["## 镜像资产字节不一致（同名文件 sha256 不同）", "", "| 资产 | 说明 |", "| ---- | ---- |"]
        out += ["| `%s` | %s |" % (a, b) for a, b in res["asset_mismatch"]]
        out.append("")
    if res.get("html_only"):
        out += ["## html 包内资产未镜像（报告，不硬拦）", "", "| html 路径 | 期望 en 路径 |", "| ---- | ---- |"]
        out += ["| `%s` | `%s` |" % (a, b) for a, b in res["html_only"]]
        out.append("")
    return "\n".join(out).rstrip() + "\n"


def main(argv=None):
    ap = argparse.ArgumentParser(description="图片引用检查（rules/01 图片三条硬性要求）")
    ap.add_argument("--root", default=ROOT)
    ap.add_argument(
        "--out", default=os.path.join(ROOT, "state", "image-report.md"), help="报告输出路径（无问题时删除旧报告）"
    )
    ap.add_argument(
        "--gate", action="store_true", help="门禁模式：悬空／大小写／外链任一 >0 退出 1（未引用资产只告警）"
    )
    args = ap.parse_args(argv)

    # 报告输出同样钳制在仓库根常量内（Mimosa/S8707：--out 是 CLI 外部值）。
    out_path = Path(args.out).resolve()
    try:
        out_path.relative_to(Path(ROOT).resolve())
    except ValueError:
        print("--out 越出仓库根：%s" % args.out, file=sys.stderr)
        return 2
    args.out = str(out_path)

    res = scan(args.root)
    hard = (
        res["dangling"]
        or res["case"]
        or res["remote"]
        or res.get("asset_orphan")
        or res.get("asset_mismatch")
        or res.get("zh_base_bad")
    )
    total = (
        len(res["dangling"])
        + len(res["case"])
        + len(res["remote"])
        + len(res["absolute"])
        + len(res.get("asset_orphan", []))
        + len(res.get("asset_mismatch", []))
        + len(res.get("html_only", []))
        + len(res.get("zh_base_bad", []))
    )
    print(
        "图片引用检查：md %d | 可解析 %d | 悬空 %d | 大小写 %d | 外链 %d | 绝对路径 %d | "
        "镜像缺失 %d | 镜像不一致 %d | html 未镜像 %d | 中文基座违规 %d"
        % (
            res["md_files"],
            res["readable"],
            len(res["dangling"]),
            len(res["case"]),
            len(res["remote"]),
            len(res["absolute"]),
            len(res.get("asset_orphan", [])),
            len(res.get("asset_mismatch", [])),
            len(res.get("html_only", [])),
            len(res.get("zh_base_bad", [])),
        )
    )
    if total:
        os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
        with writable_path(args.out).open("w", encoding="utf-8", newline="") as f:
            f.write(render(res))
        print("报告：%s" % args.out)
    else:
        if os.path.isfile(args.out):
            os.remove(args.out)
        print("OK：图片引用无问题")
    if args.gate and hard:
        print(
            "GATE-FAIL：悬空 %d、大小写 %d、外链 %d、镜像缺失 %d、镜像不一致 %d、中文基座违规 %d"
            % (
                len(res["dangling"]),
                len(res["case"]),
                len(res["remote"]),
                len(res.get("asset_orphan", [])),
                len(res.get("asset_mismatch", [])),
                len(res.get("zh_base_bad", [])),
            )
        )
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
