# -*- coding: utf-8 -*-
"""TBX 样本数据质量校验（064 T177／EP-02）。

只读：解析 baseline/termbase-sample.tbx，按 rules/tbx-profile.json 的质量维度
报告 completeness／uniqueness／consistency／provenance／currentness。
用法: python tools/check_tbx_quality.py [--tbx PATH] [--json]
退出码: 0 无错误（告警不拦）；1 有错误；2 输入缺失。
"""
import argparse
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)

from tools import term_tbx  # noqa: E402

PROFILE = os.path.join(ROOT, "rules", "tbx-profile.json")
STATUSES = {"current", "deprecated", "candidate"}
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
NEW_RULE_DATE = "2026-12-01"


def check(path, profile_path=PROFILE):
    if not os.path.exists(path):
        return None
    with open(profile_path, encoding="utf-8") as f:
        profile = json.load(f)
    items = term_tbx.parse_tbx(path)
    errors, warnings = [], []
    ids, terms = set(), {}
    for rec in items:
        rid = str(rec.get("id") or "").strip()
        term = str(rec.get("target") or "").strip()
        status = str(rec.get("status") or "").strip()
        source = str(rec.get("source_ref") or "").strip()
        date = str(rec.get("date") or "").strip()
        owner = str(rec.get("owner") or "").strip()
        if not rid:
            errors.append({"id": "<无>", "dimension": "completeness", "message": "缺 id"})
        elif rid in ids:
            errors.append({"id": rid, "dimension": "uniqueness", "message": "id 重复"})
        ids.add(rid)
        if not term:
            errors.append({"id": rid, "dimension": "completeness", "message": "缺 term"})
        elif term in terms and terms[term] != rid:
            warnings.append({"id": rid, "dimension": "uniqueness",
                             "message": "中文主形重复：%s（另见 %s）" % (term, terms[term])})
        else:
            terms[term] = rid
        if status not in STATUSES:
            errors.append({"id": rid, "dimension": "consistency", "message": "status 非法：%r" % status})
        if date and not DATE_RE.match(date):
            errors.append({"id": rid, "dimension": "consistency", "message": "date 非 YYYY-MM-DD：%r" % date})
        if not source:
            warnings.append({"id": rid, "dimension": "provenance", "message": "缺 source"})
        if not date:
            warnings.append({"id": rid, "dimension": "provenance", "message": "缺 date"})
        if not owner:
            warnings.append({"id": rid, "dimension": "provenance", "message": "缺 owner"})
        if status == "current" and date >= NEW_RULE_DATE and not str(rec.get("definition") or "").strip():
            warnings.append({"id": rid, "dimension": "currentness",
                             "message": "current 且 %s 后登记，缺 definition" % NEW_RULE_DATE})
    return {
        "profile": profile.get("schema"),
        "count": len(items),
        "errors": errors,
        "warnings": warnings,
        "ok": not errors,
    }


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--tbx", default=os.path.join(ROOT, "baseline", "termbase-sample.tbx"))
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args(argv)
    result = check(args.tbx)
    if result is None:
        print("输入缺失：%s" % args.tbx, file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(result, ensure_ascii=False, sort_keys=True))
    else:
        print("TBX 质量：%d 条；错误 %d／告警 %d" % (result["count"], len(result["errors"]), len(result["warnings"])))
        for issue in result["errors"]:
            print("ERROR [%s] %s：%s" % (issue["dimension"], issue["id"], issue["message"]))
        for issue in result["warnings"]:
            print("WARN  [%s] %s：%s" % (issue["dimension"], issue["id"], issue["message"]))
    return 0 if result["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
