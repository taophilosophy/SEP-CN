# -*- coding: utf-8 -*-
"""termonline 审定名词库·浏览器通道批量查询（specs/008 第六轮标准流程）。

背景（2026-10-28 实测修正第五轮结论）：审定库 allSearch 的鉴权凭据是登录
cookie 会话（httpOnly，JS 与 Python 均不可读出复制），X-Access-Token 头单独
发送会被服务端静默降级为「200 + 全库 totalRecords=0」（与匿名不可区分）。
cookie 会话只在真实浏览器内成立，故查询经 ZCode 浏览器页面内 fetch
（credentials:"include"）执行；本工具承担两个纯本地环节：

  emit   产出查询清单 [{row_key, variant, display}]（登记册全量，归并行
         「主形 / 他形」拆成变体分别查询、结果合并回整行键）。
  ingest 把浏览器批次结果按 row_key 归并，写成与 cnki_query.py 同 schema 的
         凭证 JSON（provider=termonline-all，note 记各库 totalRecords，
         raw 留空——浏览器通道不落原始报文，hits 即凭证）。

标准作业（S.O.P. 全文见 specs/008-terminology-campaign/contracts/browser-channel.md）：
  1) python tools/tl_browser_batch.py --emit --out <tmp>/tl-batch.json
  2) 浏览器 REPL 按批次（每批 ≤10 词、相邻请求 ≥5s）fetch allSearch，
     结果 JSON 存 <tmp>/tl-batch-N.json
  3) python tools/tl_browser_batch.py --ingest <tmp>/tl-batch-N.json
  4) python tools/term_audit.py 复核四态；登记修改走登记流程（只报告不修改）。

退出码：0 完成；2 参数/输入错误。
"""

import json
import os
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

# 就地重配置编码：不替换 sys.stdout 对象，避免被 unittest 等宿主导入时缓冲区已关闭
try:
    sys.stdout.reconfigure(encoding="utf-8")
except (AttributeError, ValueError, OSError):
    pass
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if ROOT not in sys.path:
    sys.path.insert(0, ROOT)

from tools.common import readable_path, writable_path  # noqa: E402

QUERIES = os.path.join(ROOT, "specs", "008-terminology-campaign", "results", "queries")
OUTDIR = os.path.join(QUERIES, "termonline-all")
PROVIDER = "termonline-all"
# 与 cnki_query._tl_all_parse 的库名映射保持一致（tmDatabase/listFront 序）。
DB_NAMES = {"0": "审定公布名词库", "1": "海峡两岸名词对照库", "2": "其他来源数据库", "6": "预公布名词数据库"}


def _db_name(raw):
    """API 的 id 为 32 位十六进制串（…0006），折算十进制后查库名。"""
    s = str(raw)
    short = str(int(s, 16)) if re.fullmatch(r"[0-9a-fA-F]{4,}", s) else s
    return DB_NAMES.get(short, short)


def _verified_keys():
    """已查证键集合：termonline-all/standard 凭证存在且非 error（empty 也算已查证）。

    返回两种规范形：凭证内 key 原样 + safe_key 规范形。2026-11-15 修：emit 侧键来自
    check_terms.norm_key、凭证侧存 cnki_query.norm_key 结果，含 ʿ/ʾ 的人名两侧不等
    （'ʿabd al-jabbar' vs "'abd al-jabbar"），导致已查证行被反复重查；统一用 safe_key
    （只留字母数字）比对即免疫。
    """
    from tools import cnki_query

    keys = set()
    for prov in ("termonline-all", "termonline-standard"):
        d = os.path.join(QUERIES, prov)
        if not os.path.isdir(d):
            continue
        for name in os.listdir(d):
            if not name.endswith(".json"):
                continue
            try:
                rec = json.load(open(os.path.join(d, name), encoding="utf-8"))
            except (ValueError, OSError):
                continue
            if rec.get("status") in ("ok", "empty"):
                k = rec.get("key") or name[:-5]
                keys.add(k)
                keys.add(cnki_query.safe_key(k))
    return keys


def emit(out_path, pool=False, letter=None, table=None, unverified=False):
    """产出批次清单：登记册（+可选池）全量，归并行拆变体。

    letter      只取首字母分节为该字母的条目（A–Z；`#` 非拉丁起首，见 registry_azsort）
    table       term / person 限表（默认两表）
    unverified  跳过已查证键（termonline-all/standard 存在 ok/empty 凭证）
    """
    from tools import cnki_query, registry_azsort
    from tools.register_lib import norm_key_quote, parse_registry, person_path, term_path

    out_path = str(writable_path(out_path))
    args = type("Args", (), {"from_registry": True, "pool": pool, "terms": []})()
    pairs = cnki_query.collect_terms(args)
    if table:
        want = term_path() if table == "term" else person_path()
        rows, _ = parse_registry(want)
        keep = {norm_key_quote(r[0]) for r in rows}
        pairs = [(k, d) for k, d in pairs if k in keep]
    done = _verified_keys() if unverified else set()
    items, skipped = [], 0
    for key, display in pairs:
        if letter and registry_azsort.bucket_of(display).casefold() != letter.casefold():
            continue
        if key in done or (unverified and cnki_query.safe_key(key) in done):
            skipped += 1
            continue
        variants = [v.strip() for v in display.split("/") if v.strip()]
        for v in variants if len(variants) > 1 else [display]:
            items.append({"row_key": key, "variant": v, "display": v})
    target = writable_path(out_path)
    with target.open("w", encoding="utf-8", newline="\n") as f:
        json.dump(
            {
                "generated_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
                "count": len(items),
                "items": items,
            },
            f,
            ensure_ascii=False,
            indent=1,
        )
    print(
        "emit 待查 %d 项（键 %d，归并行已拆变体）%s%s%s → %s"
        % (
            len(items),
            len({i["row_key"] for i in items}),
            "，letter=%s" % letter if letter else "",
            "，表=%s" % table if table else "",
            "，跳过已查证键 %d" % skipped if unverified else "",
            out_path,
        )
    )
    return 0


def _record_status(group):
    stats = [g.get("status") for g in group]
    if any(s == "ok" for s in stats):
        return "ok"
    if all(s == "error" for s in stats):
        return "error"
    return "empty"


def load_variant_map(map_path):
    """emit 清单 → {norm_key(variant): row_key}；变体冲突取首个并告警。"""
    from tools import cnki_query

    if not map_path:
        return {}
    map_path = str(readable_path(map_path))
    if not os.path.exists(map_path):
        return {}
    data = json.load(open(map_path, encoding="utf-8"))
    vmap, clash = {}, []
    for item in data.get("items", []):
        k = cnki_query.norm_key(item.get("variant", ""))
        if not k:
            continue
        if k in vmap and vmap[k] != item.get("row_key"):
            clash.append(k)
            continue
        vmap[k] = item["row_key"]
    if clash:
        print("变体键冲突（取首）：", sorted(set(clash)))
    return vmap


def ingest(in_path, map_path=None):
    """浏览器批次结果 → 凭证 JSON（按 row_key 归并，覆盖写）。"""
    from tools import cnki_query

    in_path = readable_path(in_path)
    batch = json.loads(in_path.read_text(encoding="utf-8"))
    results = batch.get("results") if isinstance(batch, dict) else batch
    if not isinstance(results, list):
        print("输入须为 {results:[...]} 或 [...]（浏览器批次结果）")
        return 2
    _ = load_variant_map(map_path)
    groups = {}
    order = []
    for r in results:
        # 键统一重折叠（2026-10-31 修）：旧批次文件中的 row_key 由旧版无折叠
        # norm_key 算出（变音符残留），照抄会让凭证文件名损坏、审计查不到
        raw = r.get("row_key") or r.get("term", r.get("variant", ""))
        key = cnki_query.norm_key(raw)
        if key not in groups:
            groups[key] = []
            order.append(key)
        groups[key].append(r)
    os.makedirs(OUTDIR, exist_ok=True)
    stat = {"ok": 0, "empty": 0, "error": 0}
    for key in order:
        group = groups[key]
        hits, notes, errs = [], [], []
        for g in group:
            notes.append("variant=%s" % g.get("term", g.get("variant", "")))
            if g.get("error"):
                errs.append("%s: %s" % (g.get("term"), g["error"]))
            for db in g.get("dbs") or []:
                name = _db_name(db.get("db"))
                notes.append("%s=%s" % (name, db.get("total") or 0))
                for w in db.get("words") or []:
                    hits.append(
                        {
                            "cn": w.get("cn"),
                            "en": w.get("en"),
                            "code": w.get("wordNumber"),
                            "standard": w.get("source"),
                            "subject": w.get("subjectFullName") or w.get("subjectName"),
                        }
                    )
        status = _record_status(group)
        display = " / ".join(dict.fromkeys(g.get("term", g.get("variant", "")) for g in group))
        matches = sorted({str(g["match"]) for g in group if g.get("match")})
        record = {
            "key": key,
            "term": display,
            "provider": PROVIDER,
            "queried_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
            "status": status,
            "note": "; ".join(notes)
            + ("; match=%s" % ",".join(matches) if matches else "")
            + "; browser-channel（cookie 会话，raw 略）",
            "hits": hits[:60],
            "error": "; ".join(errs) if errs else None,
            "raw": None,
        }
        path = writable_path(os.path.join(OUTDIR, cnki_query.safe_key(key) + ".json"))
        tmp = writable_path(str(path) + ".tmp")
        with tmp.open("w", encoding="utf-8", newline="\n") as f:
            json.dump(record, f, ensure_ascii=False, indent=1)
        os.replace(tmp, path)
        stat[status] += 1
        print("[%s] %s → %d hits" % (status, display, len(hits)))
    print("ingest 完成：ok=%d empty=%d error=%d（凭证 %s）" % (stat["ok"], stat["empty"], stat["error"], OUTDIR))
    return 0


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    out_path, in_path, map_path, pool = None, None, None, False
    letter = table = None
    unverified = False
    i = 0
    while i < len(argv):
        a = argv[i]
        if a == "--emit":
            pass
        elif a == "--ingest":
            i += 1
            in_path = argv[i]
        elif a == "--out":
            i += 1
            out_path = argv[i]
        elif a == "--map":
            i += 1
            map_path = argv[i]
        elif a == "--pool":
            pool = True
        elif a == "--letter":
            i += 1
            letter = argv[i]
        elif a == "--table":
            i += 1
            table = argv[i]
            if table not in ("term", "person"):
                print("--table 只接受 term / person")
                return 2
        elif a == "--unverified":
            unverified = True
        i += 1
    if in_path:
        target = Path(in_path).resolve()
        target.relative_to(Path(ROOT).resolve())
        return ingest(str(target), map_path)
    if out_path:
        return emit(out_path, pool, letter=letter, table=table, unverified=unverified)
    print(__doc__)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
