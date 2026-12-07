# -*- coding: utf-8 -*-
"""测试临时文件写入的容器校验（Mimosa 路径穿越判据：解析后必须落在基座内）。"""

from pathlib import Path


def write_text(path, text, base, newline=None):
    root = Path(base).resolve()
    target = Path(path).resolve()
    target.relative_to(root)
    if newline is None:
        target.write_text(text, encoding="utf-8")
    else:
        with target.open("w", encoding="utf-8", newline=newline) as fh:
            fh.write(text)


def touch(path, base):
    write_text(path, "", base)


def touch_bytes(path, base):
    root = Path(base).resolve()
    target = Path(path).resolve()
    target.relative_to(root)
    target.write_bytes(b"")
