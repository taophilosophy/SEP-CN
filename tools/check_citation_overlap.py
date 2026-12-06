#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""citation-overlap 门禁（Python 过渡实现，073-F3）。

判据与 Rust `sep check citation-overlap` 一致：Q 层条目（citations.json 中
q_layer=true）的引文归一化后，与 TBX 条目（terms／persons／quotations）的
key 或 source 完全相等，即双登记。0 命中退出 0，任一命中退出 1。

只比 key／source，不比 context：Q-T 的 context 按 ADR-0118 承载原句全文，
属语境内嵌，不是独立登记。T068 全 Rust 化后本脚本随迁移移除。
"""
import argparse
import hashlib
import html
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

PUNCT = re.compile(r"[*_‘’“”\".,;:!?()\[\]…—–-]")
SPACE = re.compile(r"\s+")
DESCRIP = re.compile(r'<descrip type="(key|source)">(.*?)</descrip>')
CIT = os.path.join("baseline", "citations", "citations.json")
TBX = ["terms.tbx", "persons.tbx", "quotations.tbx"]


def norm(text):
    return SPACE.sub(" ", PUNCT.sub(" ", text).strip()).lower()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=ROOT)
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()
    root = os.path.abspath(args.root)

    path = os.path.join(root, CIT)
    if not os.path.exists(path):
        print("FAIL Q 台账缺失: %s（先跑 F1 build）" % path)
        return 2
    doc = json.load(open(path, encoding="utf-8"))
    q_layer = [(e.get("id", ""), norm(e.get("quote", "")))
               for e in doc.get("citations", []) if e.get("q_layer")]

    items = []
    for name in TBX:
        p = os.path.join(root, "baseline", "termbase", name)
        if not os.path.exists(p):
            if name == "quotations.tbx":
                continue
            print("FAIL TBX 缺失: %s" % p)
            return 2
        text = open(p, encoding="utf-8").read()
        for typ, value in DESCRIP.findall(text):
            items.append((name, typ, norm(html.unescape(value))))

    hits = []
    for cid, quote in q_layer:
        if not quote:
            continue
        for name, typ, value in items:
            if value and value == quote:
                hits.append({"id": cid, "tbx": name, "field": typ,
                             "hash": hashlib.sha256(quote.encode("utf-8")).hexdigest()[:16],
                             "quote": quote[:120]})
    if args.json:
        print(json.dumps({"q_layer": len(q_layer), "tbx_items": len(items),
                          "hits": len(hits), "details": hits},
                         ensure_ascii=False, indent=1))
    else:
        print("q_layer=%d tbx_items=%d hits=%d"
              % (len(q_layer), len(items), len(hits)))
        for h in hits:
            print("  %s ↔ %s[%s]: %s" % (h["id"], h["tbx"], h["field"], h["quote"]))
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())
