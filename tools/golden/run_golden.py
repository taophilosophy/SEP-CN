# -*- coding: utf-8 -*-
"""黄金测试录制／回放器（064 T001–T004）。

只读回放：按 meta.json 的 compare_mode 选择比对方式。
  byte            仅声明 byte-contract 的输出逐字节比对
  canonical-json  JSON 解析后按键序归一比对；dynamic_fields 指定的字段剔除；
                  float_tolerance 只由 meta 显式给出（默认 0，不擅自容忍）
  artifacts       按 artifacts 列表逐文件 sha256 比对

用法:
  python tools/golden/run_golden.py --list
  python tools/golden/run_golden.py --record check_doc_size
  python tools/golden/run_golden.py check_doc_size
  python tools/golden/run_golden.py --all
退出码: 0 通过；1 失败；2 输入缺失。
"""
import argparse
import base64
import datetime
import hashlib
import json
import os
import platform
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CASES = ROOT / "tools" / "golden" / "cases"
NAME_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]*$")


def _case_dir(name):
    """案例名先过白名单，再在 cases 目录项中精确匹配。"""
    if not NAME_RE.fullmatch(str(name)):
        raise SystemExit("非法案例名：%r" % name)
    if not CASES.is_dir():
        raise SystemExit("缺 cases 目录")
    for entry in CASES.iterdir():
        if entry.is_dir() and entry.name == name:
            return entry
    raise SystemExit("案例不存在：%s" % name)


def _repo_file(rel):
    """artifact 路径必须落在仓库内；解析后做 relative_to 校验。"""
    p = (ROOT / str(rel)).resolve()
    try:
        p.relative_to(ROOT)
    except ValueError:
        raise SystemExit("artifact 越界：%r" % rel)
    return p


def _load_json(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def _write_json(path, obj):
    """只写 cases 目录内文件；先 resolve 再 relative_to 校验。"""
    p = Path(path).resolve()
    try:
        p.relative_to(CASES.resolve())
    except ValueError:
        raise SystemExit("写入越界：%s" % p)
    p.write_text(json.dumps(obj, ensure_ascii=False, indent=1, sort_keys=True) + "\n",
                 encoding="utf-8", newline="\n")


def _command(cmd):
    out = list(cmd)
    if out and out[0] in ("python", "python3"):
        out[0] = sys.executable
    return out


def _run(meta):
    env = dict(os.environ)
    env.update(meta.get("env") or {})
    proc = subprocess.run(_command(meta["command"]), cwd=str(ROOT), env=env,
                          capture_output=True, timeout=meta.get("timeout", 600))
    return proc.returncode, proc.stdout, proc.stderr


def _text(raw):
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError:
        return None


def _b64(raw):
    return base64.b64encode(raw).decode("ascii")


def _from_expected_bytes(exp):
    if exp.get("b64"):
        return base64.b64decode(exp["b64"])
    return str(exp.get("text") or "").encode("utf-8")


def _artifact_hash(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def _parse_json(raw, where):
    txt = raw.decode("utf-8", errors="replace").strip()
    try:
        return json.loads(txt)
    except ValueError as exc:
        raise SystemExit("%s 不是合法 JSON：%s" % (where, exc))


def _tokens(path):
    parts = []
    for seg in str(path).split("."):
        while seg.endswith("[]"):
            parts.append(seg[:-2])
            parts.append("[]")
            seg = seg[:-2]
        if seg:
            parts.append(seg)
    return parts


def drop_dynamic(obj, paths):
    """按点路径剔除动态字段；`a[].b` 表示 a 的每个元素里的 b。"""
    for p in paths or []:
        _drop(obj, _tokens(p))


def _drop(node, parts):
    if not parts:
        return
    head, rest = parts[0], parts[1:]
    if head == "[]":
        if isinstance(node, list):
            for item in node:
                _drop(item, rest)
        return
    if isinstance(node, dict):
        if not rest:
            node.pop(head, None)
        elif head in node:
            _drop(node[head], rest)


def _num_eq(a, b, tol):
    if isinstance(a, bool) or isinstance(b, bool):
        return a == b
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return abs(a - b) <= tol
    return a == b


def diff(exp, act, tol=0.0, path="$"):
    out = []
    if type(exp) is not type(act) and not (_num_eq(exp, act, tol) and
                                           isinstance(exp, (int, float))):
        return ["%s 类型不同：%r vs %r" % (path, type(exp).__name__, type(act).__name__)]
    if isinstance(exp, dict):
        for k in sorted(set(exp) | set(act)):
            if k not in act:
                out.append("%s.%s 缺失" % (path, k))
            elif k not in exp:
                out.append("%s.%s 多出" % (path, k))
            else:
                out.extend(diff(exp[k], act[k], tol, "%s.%s" % (path, k)))
    elif isinstance(exp, list):
        if len(exp) != len(act):
            out.append("%s 长度不同：%d vs %d" % (path, len(exp), len(act)))
        for i, (x, y) in enumerate(zip(exp, act)):
            out.extend(diff(x, y, tol, "%s[%d]" % (path, i)))
    elif not _num_eq(exp, act, tol):
        out.append("%s 值不同：%r vs %r" % (path, exp, act))
    return out


def compare(meta, expected, rc, out_raw, err_raw):
    mode = meta.get("compare_mode", "canonical-json")
    failures = []
    if rc != expected.get("exit_code"):
        failures.append("退出码不同：%r vs %r" % (expected.get("exit_code"), rc))
    if mode == "byte":
        for key, raw in (("stdout", out_raw), ("stderr", err_raw)):
            exp = expected.get(key) or {}
            if _from_expected_bytes(exp) != raw:
                failures.append("%s 字节不一致" % key)
    elif mode == "canonical-json":
        exp = expected.get("stdout_json")
        act = _parse_json(out_raw, "stdout")
        if exp is None:
            failures.append("expected 缺 stdout_json")
        else:
            exp = json.loads(json.dumps(exp))
            act = json.loads(json.dumps(act))
            drop_dynamic(exp, meta.get("dynamic_fields"))
            drop_dynamic(act, meta.get("dynamic_fields"))
            failures.extend(diff(exp, act, meta.get("float_tolerance", 0.0)))
        if expected.get("stderr_text"):
            if expected["stderr_text"] != err_raw.decode("utf-8", errors="replace"):
                failures.append("stderr 文本不一致")
    elif mode == "artifacts":
        for rel, sha in (expected.get("artifacts") or {}).items():
            path = _repo_file(rel)
            if not path.exists():
                failures.append("artifact 缺失：%s" % rel)
            elif _artifact_hash(path) != sha:
                failures.append("artifact 哈希不一致：%s" % rel)
    else:
        failures.append("未知 compare_mode：%s" % mode)
    return failures


def record(name):
    cdir = _case_dir(name)
    meta_path = cdir / "meta.json"
    if not meta_path.exists():
        raise SystemExit("缺 meta.json：%s" % meta_path)
    meta = _load_json(meta_path)
    rc, out_raw, err_raw = _run(meta)
    expected = {"exit_code": rc}
    mode = meta.get("compare_mode", "canonical-json")
    if mode == "byte":
        for key, raw in (("stdout", out_raw), ("stderr", err_raw)):
            txt = _text(raw)
            expected[key] = {"text": txt} if txt is not None else {"b64": _b64(raw)}
    elif mode == "canonical-json":
        expected["stdout_json"] = _parse_json(out_raw, "stdout")
        expected["stderr_text"] = err_raw.decode("utf-8", errors="replace")
    elif mode == "artifacts":
        expected["artifacts"] = {
            rel: _artifact_hash(_repo_file(rel))
            for rel in meta.get("artifacts") or []
        }
    _write_json(cdir / "expected.json", expected)
    meta.update({
        "recorded_at": datetime.datetime.now().astimezone().isoformat(timespec="seconds"),
        "commit": _git_head(),
        "tool_version": platform.python_version(),
        "platform": platform.platform(),
    })
    _write_json(meta_path, meta)
    print("已录制 %s：exit=%d mode=%s" % (name, rc, mode))
    return 0


def _git_head():
    try:
        r = subprocess.run(["git", "rev-parse", "HEAD"], cwd=str(ROOT),
                           capture_output=True, text=True)
        return r.stdout.strip() if r.returncode == 0 else ""
    except OSError:
        return ""


def replay(name):
    cdir = _case_dir(name)
    meta_path = cdir / "meta.json"
    expected_path = cdir / "expected.json"
    if not (meta_path.exists() and expected_path.exists()):
        raise SystemExit("案例不完整：%s" % name)
    meta = _load_json(meta_path)
    expected = _load_json(expected_path)
    rc, out_raw, err_raw = _run(meta)
    failures = compare(meta, expected, rc, out_raw, err_raw)
    if failures:
        print("[FAIL] %s（%d 项）" % (name, len(failures)))
        for f in failures[:12]:
            print("  - " + f)
        return 1
    print("[OK ] %s" % name)
    return 0


def list_cases():
    if not CASES.is_dir():
        return []
    return sorted(x.name for x in CASES.iterdir()
                  if x.is_dir() and (x / "meta.json").is_file())


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("case", nargs="?")
    ap.add_argument("--record", metavar="CASE")
    ap.add_argument("--all", action="store_true")
    ap.add_argument("--list", action="store_true")
    args = ap.parse_args(argv)
    if args.list:
        for name in list_cases():
            print(name)
        return 0
    if args.record:
        return record(args.record)
    if args.all:
        names = list_cases()
        if not names:
            raise SystemExit("无案例")
        bad = 0
        for name in names:
            bad += replay(name)
        print("汇总：%d 个案例，失败 %d" % (len(names), bad))
        return 0 if bad == 0 else 1
    if args.case:
        return replay(args.case)
    ap.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())
