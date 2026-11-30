#!/usr/bin/env python
# -*- coding: utf-8 -*-
"""装配补丁池的列式编解码（v1）。

存储形态 `sep-cn-assembly-patch-col/1`：

    {"schema": ..., "slug": ..., "generated_by": ..., "note": ...,
     "stats": {...}, "dict_sha256": "...", "patches": [...]}

其中 u 补丁（占全库体积 98.8%）改写为：

    {"u": 267471, "len": 21246, "sha": "70825c0e5c92c430",
     "mk": [0, 0, 1, ...],            # 标记字符串的全局字典索引
     "tx": [0, 2, 2, 4, ...],         # [起点增量, 长度] 成对；增量相对前一起点
     "alt": 0}                        # 或 "seq": "<base64 位图>"

    · mk：字典见 assembly-dict.json，按 UTF-8 字节序编号（确定性）
    · tx：首项相对 0 求增量，其后相对前一个 tx 起点；升序故增量非负
    · alt：items 严格交替时用，0=mk 起、1=tx 起（最省，无位图）
    · seq：非严格交替时用，第 i 位为 1 表示 items[i] 是 mk

    m / r 补丁保持 v4 原样（合计仅 1.3 MB，不值得再编码）。

判据：`unpack_pool(pack_pool(p), dict)["patches"]` 与输入的 `patches` 结构完全相等。
"""
import base64
import hashlib
import io
import json

SCHEMA_V4 = "sep-cn-assembly-patch/4"
SCHEMA_COL = "sep-cn-assembly-patch-col/1"
SCHEMA_DICT = "sep-cn-assembly-dict/1"


def _dump(obj):
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":")).encode("utf-8")


def _bitmap(kinds):
    buf = bytearray((len(kinds) + 7) // 8)
    for i, k in enumerate(kinds):
        if k:
            buf[i >> 3] |= 1 << (i & 7)
    return base64.b64encode(bytes(buf)).decode("ascii")


def _unbitmap(seq, n):
    raw = base64.b64decode(seq.encode("ascii"))
    if len(raw) * 8 < n:
        raise ValueError("seq 位图长度不足：%d 位 < %d" % (len(raw) * 8, n))
    return [(raw[i >> 3] >> (i & 7)) & 1 for i in range(n)]


def dict_entries(pool_payloads):
    """从若干 v4 池 payload 收集全部 mk 字符串，按 UTF-8 字节序编号。"""
    seen = set()
    for p in pool_payloads:
        for x in p.get("patches") or []:
            if "u" in x:
                for it in x.get("items") or []:
                    if it and it[0] == "mk":
                        seen.add(it[1])
    return sorted(seen, key=lambda s: s.encode("utf-8"))


def dict_sha256(entries):
    return hashlib.sha256(_dump(entries)).hexdigest()


def pack_u(x, index):
    items = x["items"]
    kinds = [1 if it[0] == "mk" else 0 for it in items]
    strict = all(kinds[i] != kinds[i + 1] for i in range(len(kinds) - 1))
    mk, tx, prev = [], [], 0
    for it in items:
        if it[0] == "mk":
            try:
                mk.append(index[it[1]])
            except KeyError:
                raise KeyError("mk 不在字典中：%r" % (it[1],))
        else:
            tx.append(it[1] - prev)
            tx.append(it[2])
            prev = it[1]
    out = {"u": x["u"], "len": x["len"], "sha": x["sha"], "mk": mk, "tx": tx}
    if items:
        if strict:
            out["alt"] = 0 if kinds[0] == 1 else 1
        else:
            out["seq"] = _bitmap(kinds)
    return out


def unpack_u(x, entries):
    mk, tx = x["mk"], x["tx"]
    total = len(mk) + len(tx) // 2
    if not total:
        return []
    if "alt" in x:
        kinds = None
        cur = x["alt"] == 0
    elif "seq" in x:
        kinds = _unbitmap(x["seq"], total)
        cur = kinds[0] == 1
    else:
        raise ValueError("u 补丁缺少 alt/seq：u=%r" % (x.get("u"),))
    items, mi, ti, prev = [], 0, 0, 0
    for i in range(total):
        if kinds is not None:
            cur = kinds[i]
        if cur:
            items.append(["mk", entries[mk[mi]]])
            mi += 1
        else:
            prev += tx[ti]
            items.append(["tx", prev, tx[ti + 1]])
            ti += 2
        cur = not cur
    return items


def pack_pool(payload, index, dsha):
    """v4 payload → 列式 payload。m/r 原样保留。dsha 为字典哈希，调用方算一次传入。"""
    out = {}
    for k in ("schema", "slug", "generated_by", "note", "stats"):
        if k in payload:
            out[k] = payload[k]
    out["schema"] = SCHEMA_COL
    out["dict_sha256"] = dsha
    ps = []
    for x in payload.get("patches") or []:
        ps.append(pack_u(x, index) if "u" in x else x)
    out["patches"] = ps
    return out


def unpack_pool(payload, entries):
    """列式 payload → v4 payload（结构完全还原，供既有判官消费）。"""
    out = {}
    for k in ("schema", "slug", "generated_by", "note", "stats"):
        if k in payload:
            out[k] = payload[k]
    out["schema"] = SCHEMA_V4
    ps = []
    for x in payload.get("patches") or []:
        ps.append({"u": x["u"], "len": x["len"], "sha": x["sha"], "items": unpack_u(x, entries)}
                  if "mk" in x else x)
    out["patches"] = ps
    return out


def load_dict(path):
    obj = json.load(io.open(path, encoding="utf-8"))
    if obj.get("schema") != SCHEMA_DICT:
        raise ValueError("字典 schema 不符：%r" % (obj.get("schema"),))
    entries = obj["entries"]
    want = obj.get("sha256")
    if want and dict_sha256(entries) != want:
        raise ValueError("字典自校验失败（sha256 不符）")
    return entries


def save_dict(entries, path):
    obj = {"schema": SCHEMA_DICT, "generated_by": "tools/patch_pack.py",
           "count": len(entries), "sha256": dict_sha256(entries), "entries": entries}
    with io.open(path, "w", encoding="utf-8", newline="\n") as f:
        json.dump(obj, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")


def dump_pool(payload, path, compact=True):
    """写池文件。compact=True 用紧凑序列化（列式存储形态，避免缩进放大 3 倍）；
    compact=False 用 indent=1（v4 原格式，供还原与逐字节比对）。"""
    with io.open(path, "w", encoding="utf-8", newline="\n") as f:
        if compact:
            json.dump(payload, f, ensure_ascii=False, separators=(",", ":"))
        else:
            json.dump(payload, f, ensure_ascii=False, indent=1)
        f.write("\n")
