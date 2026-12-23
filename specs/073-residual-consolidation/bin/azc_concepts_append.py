# -*- coding: utf-8 -*-
"""把切片概念行并入 baseline/term-concepts.md（追加式；按键幂等）。

用法：
    python specs/073-residual-consolidation/bin/azc_concepts_append.py --dry-run sq1 sq2 sq3
    python specs/073-residual-consolidation/bin/azc_concepts_append.py --go sq1 sq2 sq3

为什么需要本步骤：`sep termbase render` 只重建 `zh/shu-yu-biao.md` 与 `zh/ren-ming-biao.md`；
`baseline/term-concepts.md` 无生成器（唯一读取方是 `termbase extract`），而
`sep check term-concepts --strict` 读的正是该文件。故新登记术语的概念行须按既有批次同一路径追加。
列序与表头一致：键｜定义｜学科域｜概念关系｜依据｜裁定日期。
"""
import csv
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', '..'))
SLICES = os.path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c', 'slices')
CON = os.path.join(ROOT, 'baseline', 'term-concepts.md')
DATE = '2026-12-10'
HEADER = '| 键 | 定义 | 学科域 | 概念关系 | 依据 | 裁定日期 |'


def norm_quote(x):
    """直角引号「」→“”（`check quotes` 门禁要求；见 2026-12-10 CI 红）。"""
    return (x or '').replace('「', '“').replace('」', '”')


def norm_relation(rel):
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


def main(argv):
    go = '--go' in argv
    global SLICES
    if '--slices' in argv:
        SLICES = os.path.join(ROOT, argv[argv.index('--slices') + 1])
        argv = [a for a in argv if a != '--slices' and a != argv[argv.index('--slices') + 1]]
    slices = [a for a in argv if a.startswith('sq')]
    text = open(CON, encoding='utf-8').read()
    if HEADER not in text:
        print('表头缺失，停止'); return 1
    have = set()
    for line in text.splitlines():
        if line.startswith('|') and line.count('|') >= 6:
            k = line.split('|')[1].strip()
            if k and k != '键':
                have.add(k)
    add = []
    for sq in slices:
        p = os.path.join(SLICES, sq, 'adjudication-%s.tsv' % sq)
        adj = list(csv.DictReader(open(p, encoding='utf-8'), delimiter='\t'))
        con = {r['key']: r for r in csv.DictReader(
            open(os.path.join(SLICES, sq, 'concepts-%s.tsv' % sq), encoding='utf-8'), delimiter='\t')}
        for r in adj:
            if r['exit'] != 'registered':
                continue
            if r['key'] in have:
                continue
            c = con.get(r['key'])
            if not c:
                print('缺概念行，跳过: %s' % r['key']); continue
            row = '| %s | %s | %s | %s | %s | %s |' % (
                r['key'], norm_quote(c['definition']), c['subjectField'],
                norm_relation(c['relatedConcept']), norm_quote(r['basis']), DATE)
            add.append(row)
            have.add(r['key'])
    print('to append = %d' % len(add))
    if not go:
        for r in add[:5]:
            print('  ' + r[:120])
        return 0
    if add:
        with open(CON, 'a', encoding='utf-8', newline='\n') as f:
            for r in add:
                f.write(r + '\n')
    print('appended = %d' % len(add))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
