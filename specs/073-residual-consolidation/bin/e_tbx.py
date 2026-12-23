# -*- coding: utf-8 -*-
"""E 组共用：TBX 条目索引（specs/073 E 组，只读）。

TBX profile v1 冻结（baseline/termbase/tbx-profile.md）：两空格缩进、
conceptEntry／descrip／langSec 结构固定，故用文本状态机解析（不引 XML 解析器，
避免 XXE 面；输入为本仓库受版本控制的可信文件）。

索引口径：`tools/register_lib.norm_key`（B 基础折叠键）。
"""
import html
import re
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]
TBX = ROOT / "baseline" / "termbase" / "terms.tbx"

sys.path.insert(0, str(ROOT / "tools"))
from register_lib import norm_key  # noqa: E402


def load_tbx(path=None):
    """返回 (by_key, by_src, by_zh)；值为 dict(id/key/lang/term/zh/status/first)。"""
    text = Path(path or TBX).read_text(encoding="utf-8")
    by_key, by_src, by_zh = {}, {}, {}
    for m in re.finditer(r'<conceptEntry id="([^"]+)">(.*?)</conceptEntry>', text, re.S):
        eid, body = m.group(1), m.group(2)
        rec = {"id": eid, "key": "", "lang": "", "term": "", "zh": "", "status": "", "first": ""}
        for t, field in (("key", "key"), ("status", "status"), ("firstOccurrence", "first")):
            d = re.search(r'<descrip type="%s">(.*?)</descrip>' % t, body, re.S)
            if d:
                rec[field] = html.unescape(d.group(1)).strip()
        for ls in re.finditer(r'<langSec xml:lang="([^"]+)">(.*?)</langSec>', body, re.S):
            lang = ls.group(1)
            tm = re.search(r"<term>(.*?)</term>", ls.group(2), re.S)
            term = html.unescape(tm.group(1)).strip() if tm else ""
            if lang == "zh-Hans":
                rec["zh"] = term
            elif not rec["lang"]:
                rec["lang"], rec["term"] = lang, term
        by_key[norm_key(rec["key"])] = rec
        if rec["term"]:
            by_src.setdefault(norm_key(rec["term"]), rec)
        if rec["zh"]:
            by_zh.setdefault(norm_key(rec["zh"]), rec)
    return by_key, by_src, by_zh
