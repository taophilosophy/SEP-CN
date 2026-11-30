#!/usr/bin/env python
# -*- coding: utf-8 -*-
"""装配补丁池列式化：打包 / 还原 / 往返校验 / 体积统计。

用法：
  python tools/patch_pack.py pack   --src baseline/en-template/assembly-patches \
                                    --dst state/tmp/patch-col/assembly-patches \
                                    --dict state/tmp/patch-col/assembly-dict.json
  python tools/patch_pack.py verify --src <原目录> --dst <列式目录> --dict <字典>
  python tools/patch_pack.py unpack --src <列式目录> --dst <还原目录> --dict <字典>
  python tools/patch_pack.py stats  --src <目录> [--dst <目录>]

判据：verify 要求每件 `unpack(pack(x))` 重新序列化后与原文件**逐字节相等**。
"""
import argparse
import io
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)
sys.path.insert(0, os.path.join(ROOT, "specs", "053-en-template-audit", "bin"))

import patch_codec as C  # noqa: E402


def _files(d):
    return [f for f in sorted(os.listdir(d)) if f.endswith(".json") and not f.startswith("_")]


def _load(p):
    return json.load(io.open(p, encoding="utf-8"))


def _raw(p):
    return open(p, "rb").read()


def cmd_pack(a):
    os.makedirs(a.dst, exist_ok=True)
    payloads = [(f, _load(os.path.join(a.src, f))) for f in _files(a.src)]
    entries = C.dict_entries([p for _, p in payloads])
    index = {s: i for i, s in enumerate(entries)}
    dsha = C.dict_sha256(entries)
    C.save_dict(entries, a.dict)

    raw_b = col_b = 0
    for f, p in payloads:
        src = os.path.join(a.src, f)
        raw_b += os.path.getsize(src)
        out = C.pack_pool(p, index, dsha)
        dst = os.path.join(a.dst, f)
        tmp = dst + ".tmp"
        C.dump_pool(out, tmp)
        os.replace(tmp, dst)
        col_b += os.path.getsize(dst)

    sys.stderr.write("[pack] %d 件  原始 %.1f MB → 列式 %.1f MB（%.3f）  字典 %d 项 %.2f MB\n"
                     % (len(payloads), raw_b / 1048576, col_b / 1048576,
                        col_b / max(raw_b, 1), len(entries),
                        os.path.getsize(a.dict) / 1048576))
    return 0


def cmd_verify(a):
    entries = C.load_dict(a.dict)
    index = {s: i for i, s in enumerate(entries)}
    dsha = C.dict_sha256(entries)
    bad = []
    n = 0
    for f in _files(a.src):
        src = os.path.join(a.src, f)
        dst = os.path.join(a.dst, f)
        if not os.path.exists(dst):
            bad.append((f, "列式文件缺失"))
            continue
        n += 1
        back = C.unpack_pool(C.pack_pool(_load(src), index, dsha), entries)
        buf = json.dumps(back, ensure_ascii=False, indent=1) + "\n"
        if buf.encode("utf-8") != _raw(src):
            bad.append((f, "往返字节不等"))
    for f, why in bad[:20]:
        sys.stderr.write("  ✗ %s：%s\n" % (f, why))
    sys.stderr.write("[verify] 比对 %d 件，失败 %d\n" % (n, len(bad)))
    return 0 if not bad else 1


def cmd_unpack(a):
    entries = C.load_dict(a.dict)
    os.makedirs(a.dst, exist_ok=True)
    n = 0
    for f in _files(a.src):
        out = C.unpack_pool(_load(os.path.join(a.src, f)), entries)
        C.dump_pool(out, os.path.join(a.dst, f), compact=False)
        n += 1
    sys.stderr.write("[unpack] %d 件 → %s\n" % (n, a.dst))
    return 0


def cmd_stats(a):
    def total(d):
        fs = _files(d)
        return len(fs), sum(os.path.getsize(os.path.join(d, f)) for f in fs)

    n1, b1 = total(a.src)
    print("源 %-52s %5d 件 %9.2f MB" % (a.src, n1, b1 / 1048576))
    if a.dst:
        n2, b2 = total(a.dst)
        print("列式 %-50s %5d 件 %9.2f MB  比例 %.3f" % (a.dst, n2, b2 / 1048576, b2 / max(b1, 1)))
        print("节省 %.1f MB（%.0f%%）" % ((b1 - b2) / 1048576, 100.0 * (b1 - b2) / max(b1, 1)))
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("pack"); p.add_argument("--src", required=True); p.add_argument("--dst", required=True); p.add_argument("--dict", required=True)
    p = sub.add_parser("verify"); p.add_argument("--src", required=True); p.add_argument("--dst", required=True); p.add_argument("--dict", required=True)
    p = sub.add_parser("unpack"); p.add_argument("--src", required=True); p.add_argument("--dst", required=True); p.add_argument("--dict", required=True)
    p = sub.add_parser("stats"); p.add_argument("--src", required=True); p.add_argument("--dst")
    a = ap.parse_args(argv)
    return {"pack": cmd_pack, "verify": cmd_verify, "unpack": cmd_unpack, "stats": cmd_stats}[a.cmd](a)


if __name__ == "__main__":
    sys.exit(main())
