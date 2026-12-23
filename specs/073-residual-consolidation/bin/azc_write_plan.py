# -*- coding: utf-8 -*-
"""I-c 并行切片 → 写库计划（只读生成，不写库）。

用法：
    python specs/073-residual-consolidation/bin/azc_write_plan.py sq1 sq2 sq3 sq4

产出：
    results/az/c/writeplan-2026-12-10.tsv   逐条待写（仅 exit=registered）
    results/az/c/writeplan-rejects.tsv      被剔除行及理由（过期池态／跨片重复／缺概念行）

规范化规则（写库前强制执行，不追溯改切片原件）：
  N1 以**当前** TBX 键为唯一权威：切片产出后若该键已在库（候选表 v2 冻结于 2026-12-09，
     其后 B9–B21 与新片均可能登记同一键），剔除并记 "already_in_tbx"。
  N2 跨片同键：保留切片序号最小者，其余剔除并记 "cross_slice_dup"。
  N3 registered 行若无对应概念行，整行剔除并记 "missing_concept_row"（不得半写）。
"""
import csv
import json
import os
import re
import sys
import unicodedata

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', '..'))
SLICES = os.path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c', 'slices')
OUT = os.path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c')
TBX = os.path.join(ROOT, 'baseline', 'termbase', 'terms.tbx')
DATE = '2026-12-10'
OWNER = '术语员'


def fold(s):
    s = unicodedata.normalize('NFKD', s)
    s = ''.join(c for c in s if not unicodedata.combining(c))
    return re.sub(r'\s+', ' ', s).strip().lower().replace('\u2019', "'")


def tbx_keys():
    raw = open(TBX, encoding='utf-8').read()
    keys = re.findall(r'<descrip type="key">(.*?)</descrip>', raw)
    return set(keys), {fold(k) for k in keys}


def norm_quote(x):
    """直角引号「」→“”（`check quotes` 门禁要求；见 2026-12-10 CI 红）。"""
    return (x or '').replace('「', '“').replace('」', '”')


def section_of(key):
    for ch in key:
        up = ch.upper()
        if 'A' <= up <= 'Z' and ch.isascii():
            return up
    return '#'


def norm_relation(rel):
    """体例归一：`关联:a,b` → `关联：a；关联：b`；分隔符统一全角冒号与分号。"""
    if not rel or not rel.strip():
        return ''
    out = []
    for clause in re.split(r'[；;]', rel):
        clause = clause.strip()
        if not clause:
            continue
        m = re.match(r'^(上位|下位|关联)[:：]\s*(.+)$', clause)
        if not m:
            out.append(clause)
            continue
        for tgt in re.split(r'[，,]', m.group(2)):
            tgt = tgt.strip()
            if tgt:
                out.append('%s：%s' % (m.group(1), tgt))
    return '；'.join(out)


def read(path):
    with open(path, encoding='utf-8') as f:
        return list(csv.reader(f.read().splitlines(), delimiter='\t'))


def main(argv):
    out_name = 'writeplan-2026-12-10.tsv'
    done_path = None
    if '--out' in argv:
        out_name = argv[argv.index('--out') + 1]
    if '--done' in argv:
        done_path = argv[argv.index('--done') + 1]
    slices = [a for a in argv if a.startswith('sq')]
    done = set()
    if done_path and os.path.exists(done_path):
        for r in csv.DictReader(open(done_path, encoding='utf-8'), delimiter='\t'):
            done.add(r['key'])
    keyset, folded = tbx_keys()
    plan, rejects = [], []
    seen = {}
    batch_done = 0
    for sq in slices:
        d = os.path.join(SLICES, sq)
        adj = read(os.path.join(d, 'adjudication-%s.tsv' % sq))[1:]
        con = read(os.path.join(d, 'concepts-%s.tsv' % sq))[1:]
        cmap = {r[0]: r for r in con if r}
        for r in adj:
            if len(r) < 8:
                continue
            slug, key, typ, freq, grade, trans, basis, ex = r[:8]
            if ex != 'registered':
                continue
            fk = fold(key)
            if key in done:
                batch_done += 1
                continue
            if fk in folded:
                rejects.append([sq, slug, key, 'already_in_tbx', ''])
                continue
            if fk in seen:
                rejects.append([sq, slug, key, 'cross_slice_dup', seen[fk]])
                continue
            c = cmap.get(key)
            if not c or len(c) < 6 or not c[1].strip() or not c[2].strip():
                rejects.append([sq, slug, key, 'missing_concept_row', ''])
                continue
            seen[fk] = sq
            plan.append([sq, slug, key, key, norm_quote(trans), norm_quote(basis), DATE, OWNER,
                         section_of(key), c[5], norm_quote(c[1]), c[2], norm_relation(c[3])])
    hdr = ['slice', 'slug', 'key', 'source', 'target', 'source_ref', 'date', 'owner',
           'section', 'first', 'definition', 'subject_field', 'relation']
    with open(os.path.join(OUT, out_name), 'w', encoding='utf-8', newline='') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(hdr)
        w.writerows(plan)
    rej_name = ('writeplan-rejects-%s' % out_name.replace('writeplan-', ''))
    with open(os.path.join(OUT, rej_name), 'w', encoding='utf-8', newline='') as f:
        w = csv.writer(f, delimiter='\t', lineterminator='\n')
        w.writerow(['slice', 'slug', 'key', 'reason', 'detail'])
        w.writerows(rejects)
    from collections import Counter
    print('plan rows = %d' % len(plan))
    print('by slice  = %s' % dict(Counter(p[0] for p in plan)))
    print('rejects   = %d %s' % (len(rejects), dict(Counter(r[3] for r in rejects))))
    print('batch_done= %d' % batch_done)
    print('by section= %s' % dict(sorted(Counter(p[8] for p in plan).items())))
    return 0


if __name__ == '__main__':
    argv = sys.argv[1:]
    if '--slices' in argv:
        i = argv.index('--slices')
        SLICES = os.path.join(ROOT, argv[i + 1])
        del argv[i:i + 2]
    sys.exit(main(argv or ['sq1', 'sq2', 'sq3', 'sq4']))
