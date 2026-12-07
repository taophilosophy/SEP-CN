# -*- coding: utf-8 -*-
"""管线公共设施：路径、UTF-8 无 BOM 读写、SHA-256、写后读回自校验。

零信任约束（宪法 I/II）：本仓库位于 SMB 网络映射盘，实测存在"报告写入成功
但文件未落盘"的假成功（见 specs/001-sep-sync-pipeline/plan.md 环境补充约束）。
所有 JSON 落盘必须经 write_json_verified()：写临时文件→读回比对→原子替换→
再读回哈希复核，任何一步不符即抛 OSError。
"""

import hashlib
import io
import json
import os
import sys
import tempfile
import threading
import time
from datetime import datetime, timezone
from pathlib import Path

# baseline/entries.json 的读改写全程互斥（并发抓取多线程共用一把锁；
# 锁须横跨 读→改→写 整体，单函数内部分段加锁不构成原子性）
BASELINE_LOCK = threading.Lock()

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def writable_path(path):
    """解析写目标并限制在仓库根或系统临时目录内（Mimosa 路径穿越判据）。"""
    target = Path(path).resolve()
    for root in (Path(ROOT).resolve(), Path(tempfile.gettempdir()).resolve()):
        try:
            target.relative_to(root)
            return target
        except ValueError:
            continue
    raise ValueError("write outside repo/temp: %s" % target)


def readable_path(path):
    """解析读目标并限制在仓库根或系统临时目录内（Mimosa 路径穿越判据）。"""
    target = Path(path).resolve()
    for root in (Path(ROOT).resolve(), Path(tempfile.gettempdir()).resolve()):
        try:
            target.relative_to(root)
            return target
        except ValueError:
            continue
    raise ValueError("read outside repo/temp: %s" % target)


# Windows 原生 stdout 在管道下默认 gbk：仅在尚未是 UTF-8 时包装一次
# （重复包装会让旧 TextIOWrapper 被 GC 时关闭底层 buffer——演示轮 2 教训）
def _force_utf8(stream):
    if stream is None:
        return stream
    enc = (getattr(stream, "encoding", "") or "").lower().replace("-", "")
    if enc == "utf8":
        return stream
    try:
        return io.TextIOWrapper(stream.buffer, encoding="utf-8", errors="replace")
    except Exception:
        return stream


sys.stdout = _force_utf8(sys.stdout)
sys.stderr = _force_utf8(sys.stderr)


def repo_path(*parts):
    return os.path.join(ROOT, *parts)


def contained_path(base, *parts, root=None):
    """把 parts 约束在 base 内，越界抛 ValueError。

    上游 HTML 的图片/补充材料相对路径是外部输入；直接 os.path.join 落盘会被
    `../` 或绝对路径带出词条包目录。所有“包内资产”落盘一律经此校验。
    root 给出时，base 解析后的真实路径也必须位于 root 内——防 `html/<slug>`
    本身是指向仓库外的符号链接。
    """
    base_real = os.path.realpath(base)
    if root is not None:
        root_real = os.path.realpath(root)
        try:
            base_inside = os.path.commonpath([root_real, base_real]) == root_real
        except ValueError:  # Windows 跨盘符
            base_inside = False
        if not base_inside:
            raise ValueError("包根越界：%r 不在 %r 内" % (base, root))
    dest = os.path.realpath(os.path.join(base_real, *parts))
    try:
        inside = os.path.commonpath([base_real, dest]) == base_real
    except ValueError:  # Windows 跨盘符
        inside = False
    if not inside:
        raise ValueError("路径越界：%r 不在 %r 内" % (parts, base))
    return dest


def utcnow_iso():
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def sha256_bytes(data):
    return hashlib.sha256(data).hexdigest()


def sha256_file(path):
    path = str(readable_path(path))
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 16), b""):
            h.update(chunk)
    return h.hexdigest()


def read_text(path):
    """UTF-8 无 BOM 读入；容忍带 BOM 的历史文件但返回已剥离内容。"""
    path = str(readable_path(path))
    with open(path, "rb") as f:
        data = f.read()
    if data.startswith(b"\xef\xbb\xbf"):
        data = data[3:]
    return data.decode("utf-8")


def write_text(path, text):
    """UTF-8 无 BOM、LF 行尾写入。"""
    data = text.replace("\r\n", "\n").replace("\r", "\n").encode("utf-8")
    target = writable_path(path)
    with target.open("wb") as f:
        f.write(data)


def write_text_verified(path, text):
    """写文本并读回比对（零信任：SMB 写入可能静默不一致），重试 3 次。"""
    data = text.replace("\r\n", "\n").replace("\r", "\n").encode("utf-8")
    target = writable_path(path)
    last = None
    for attempt in range(3):
        try:
            with target.open("wb") as f:
                f.write(data)
                f.flush()
                os.fsync(f.fileno())
            with target.open("rb") as f:
                if f.read() == data:
                    return sha256_bytes(data)
            last = OSError("readback mismatch on %s (attempt %d)" % (path, attempt + 1))
        except OSError as e:
            last = e
        import time

        time.sleep(0.5)
    raise OSError("write_text_verified failed after 3 attempts: %s: %s" % (path, last))


def write_json_verified(path, obj):
    """写入 JSON 并自校验（宪法 I：不信任写入回执）。

    步骤：序列化→写临时文件→读回逐字节比对→os.replace 原子替换→
    最终读回再比对一次。任一环节不符抛 OSError，绝不留半截文件。
    """
    data = json.dumps(obj, ensure_ascii=False, indent=2).encode("utf-8")
    path = str(writable_path(path))
    directory = os.path.dirname(path)
    os.makedirs(directory, exist_ok=True)
    fd, tmp = tempfile.mkstemp(dir=directory, suffix=".tmp")
    try:
        with os.fdopen(fd, "wb") as f:
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
        with open(tmp, "rb") as f:
            if f.read() != data:
                raise OSError("write_json_verified: temp file content mismatch: %s" % tmp)
        # os.replace 在 Windows 上会因他进程持有句柄瞬时失败（并发抓取窗口），重试放行
        for attempt in range(5):
            try:
                os.replace(tmp, path)
                break
            except PermissionError:
                if attempt == 4:
                    raise
                time.sleep(0.2)
    finally:
        if os.path.exists(tmp):
            try:
                os.remove(tmp)
            except OSError:
                pass
    with open(path, "rb") as f:
        if f.read() != data:
            raise OSError("write_json_verified: final file content mismatch: %s" % path)
    return sha256_bytes(data)


def load_json(path):
    last: Exception | None = None
    for attempt in range(5):
        try:
            with open(path, "rb") as f:
                return json.loads(f.read().decode("utf-8"))
        except (PermissionError, FileNotFoundError) as e:
            # 并发抓取时 entries.json 处于"替换瞬间"会瞬时不可读，退避重试
            last = e
            time.sleep(0.2)
    if last is None:
        raise RuntimeError("load_json: 重试耗尽且无异常记录")
    raise last


def ensure_dirs():
    for d in ("zh", "en", "html", "html/_catalog", "baseline", "baseline/changes", "tasks", "script"):
        os.makedirs(repo_path(d), exist_ok=True)


def http_log_path():
    return repo_path("script", "http-log.jsonl")


def zh_doc_from_lines(slug, title_en, lines):
    """find_zh_doc 的纯函数核：对预解析的 SUMMARY 行做三级匹配。

    独立导出供批量调用方（migrate_exec 等）复用——解析一次 SUMMARY，
    避免逐词条重读整个文件（此前 O(n²) 重读曾使干跑卡死）。
    """
    import re

    def ok(path):
        return "-see-" not in path.lower()

    m = re.search(r"\]\(([a-z0-9]/%s\.md)\)" % re.escape(slug), "\n".join(lines))
    if m and ok(m.group(1)):
        return m.group(1)
    cands = []
    # 逐行解析（演示轮 2 复核：链接文字含 \[Abailard\] 转义括号时，
    # finditer 的 \[[^\]]*\] 会在文字中途截断导致整行漏配）
    slug_base = slug.lower()
    for line in lines:
        pm = re.search(r"\]\(([^)]+)\)", line)
        if not pm:
            continue
        link_text, path = line[: pm.start()], pm.group(1)
        if "-see-" in path.lower() or "-see-" in link_text.lower():
            continue
        # 二级：仅精确文件名匹配。ADR-0009 后 SUMMARY 链接必为 <letter>/<slug>.md
        # （一级已覆盖），此处只兜底同名文件——子串/分词模糊匹配曾把 trans 伪映射
        # 到 feminism-trans、srigupta 伪映射到 definitions（2026-10-27 复核废除）。
        if path.rsplit("/", 1)[-1].lower() == "%s.md" % slug_base:
            cands.append(path)
    if cands:
        cands.sort(key=len)
        return cands[0]
    if title_en:
        # 三级：整短语、词边界、且全 SUMMARY 唯一命中才返回。集群子词条的短标题
        # （ethics / and language / philosophy of）曾因子串包含被任意含词行认领，
        # 16 条 increment 词条被伪映射，既不进 ADD 也不进 REMOVE（2026-10-27 收紧）。
        # 单词标题不参与：SUMMARY 内条目由一级按精确路径命中，到不了三级的单词条目
        # 应返回 None 走 ADD（ideology→law-ideology、srigupta→definitions 教训）。
        words = [w.lower() for w in re.findall(r"[A-Za-z]+", title_en) if len(w) > 1]
        if len(words) >= 2:
            phrase = re.compile(r"\b" + r"\s+".join(re.escape(w) for w in words) + r"\b")
            hits = []
            for line in lines:
                pm = re.search(r"\]\(([^)]+)\)", line)
                if not pm:
                    continue
                link_text, path = line[: pm.start()], pm.group(1)
                if "-see-" in path.lower() or "-see-" in link_text.lower():
                    continue
                hay = (link_text + " " + path.replace("/", " ")).lower()
                if phrase.search(hay):
                    hits.append(path)
            if len(set(hits)) == 1:
                return hits[0]
            # 多命中 = 歧义，一律 None 交 ADD/人工裁定
    return None


def find_zh_doc(slug, title_en=None):
    """zh/SUMMARY.md → 中文文档路径（相对 zh/，三级匹配，演示轮 2 教训：

    1) 路径以 slug.md 结尾；
    2) slug 首字母目录下、文件名含 slug（子串或分词）——排除 '— see' 别名词条；
    3) 链接文字含英文标题全词（title_en 来自 citation_title）。
    目录型词条（如 ji-he-lun-set-theory-joan-bagaria/）按 SUMMARY 实际链接形态匹配。
    """
    summary = repo_path("zh", "SUMMARY.md")
    try:
        text = open(summary, encoding="utf-8-sig").read()
    except FileNotFoundError:
        return None
    return zh_doc_from_lines(slug, title_en, text.split("\n"))
