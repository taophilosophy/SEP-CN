# -*- coding: utf-8 -*-
"""I-c 并行切片返校校验（只读）。

用法：
    python specs/073-residual-consolidation/bin/azc_slice_validate.py sq1 sq2 ...

校验项（任一不过即退出码 1，逐条打印）：
  V1  文件齐备、列名与顺序与契约一致
  V2  grade／exit 词表合法
  V3  subjectField ∈ tools/data/subject-fields.json 的 canonical 值，自由文本 0
  V4  concepts 行数 == new_registered 行数；D_grade ∈ {D1,D2}
  V5  definition 12–80 字、禁式（"指…的术语""即…""又称…"）、不含该键译名、不循环
  V6  relatedConcept 目标键存在于 terms.tbx；前缀只取 上位/下位/关联
  V7  counts 闭合：adjudicated+deferred+missing_concept == queue
  V8  与 TBX 既有键重复检测（大小写与变音符折叠后）
  V9  TSV UTF-8 无 BOM、LF 换行
"""
import csv
import json
import os
import re
import sys
import unicodedata

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', '..'))
SLICES = os.path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c', 'slices')
TBX = os.path.join(ROOT, 'baseline', 'termbase', 'terms.tbx')

GRADES = {'A_direct', 'B_check', 'C_deferred', 'I_person', 'W_work'}
EXITS = {'registered', 'deferred', 'person_line', 'work_line', 'reject_fragment', 'reject_trunc', 'verify', 'merge_request'}
COLS = {
    'adjudication': ['slug', 'key', 'type', 'freq', 'grade', 'translation', 'basis', 'exit'],
    'concepts': ['key', 'definition', 'subjectField', 'relatedConcept', 'D_grade', 'anchor'],
    'persons': ['name', 'translation', 'nationality', 'life', 'basis', 'status'],
    'counts': ['slug', 'title', 'source_words', 'candidates', 'queue', 'adjudicated', 'new_registered',
               'deferred', 'missing_concept', 'from_supplement', 'status', 'evidence'],
}
# 2026-12-29 b5 起 BRIEF 改用 8 列 counts（slug/queue/adjudicated/new_registered/deferred/
# missing_concept/status/evidence）；两套列集都接受，按表头定位各列，不按固定下标。
COLS_COMPACT = {
    'counts': ['slug', 'queue', 'adjudicated', 'new_registered', 'deferred', 'missing_concept',
               'status', 'evidence'],
}
FORBID = ['指…的术语', '指的是术语', '又称', '亦称', '即指']


def fold(s):
    s = unicodedata.normalize('NFKD', s)
    s = ''.join(c for c in s if not unicodedata.combining(c))
    return re.sub(r'\s+', ' ', s).strip().lower()


def load_fields():
    d = json.load(open(os.path.join(ROOT, 'tools', 'data', 'subject-fields.json'), encoding='utf-8'))
    return set(d['flat'].keys())


def load_tbx_keys():
    raw = open(TBX, encoding='utf-8').read()
    keys = re.findall(r'<descrip type="key">(.*?)</descrip>', raw)
    return set(keys), {fold(k) for k in keys}


def read_tsv(path):
    with open(path, 'rb') as f:
        b = f.read()
    prob = []
    if b.startswith(b'\xef\xbb\xbf'):
        prob.append('V9 BOM')
    if b'\r\n' in b:
        prob.append('V9 CRLF')
    text = b.decode('utf-8')
    rows = list(csv.reader(text.splitlines(), delimiter='\t'))
    if not rows:
        return [], [], prob + ['V1 空文件']
    return rows[0], rows[1:], prob


def main(slices):
    fields = load_fields()
    keyset, folded = load_tbx_keys()
    bad = 0
    for sq in slices:
        d = os.path.join(SLICES, sq)
        print('== %s ==' % sq)
        if not os.path.isdir(d):
            print('  V1 目录不存在'); bad += 1; continue
        problems = []
        data = {}
        for kind, cols in COLS.items():
            p = os.path.join(d, '%s-%s.tsv' % (kind, sq))
            if not os.path.exists(p):
                problems.append('V1 缺 %s' % os.path.basename(p)); continue
            hdr, rows, prob = read_tsv(p)
            problems.extend(prob)
            if hdr != cols:
                if kind == 'counts' and hdr == COLS_COMPACT['counts']:
                    pass  # b5 起的 8 列紧凑契约，按表头定位
                else:
                    problems.append('V1 列不符 %s: %s' % (os.path.basename(p), hdr))
            data[kind] = rows
            if kind == 'counts':
                data['counts_hdr'] = hdr
        if 'counts' not in data:
            print('  ' + '\n  '.join(problems) if problems else '  V1 结构不可校验')
            bad += 1; continue

        adj = data.get('adjudication', [])
        con = data.get('concepts', [])
        cnt = data['counts']
        for i, r in enumerate(adj, 1):
            if len(r) < 8:
                problems.append('V1 adjudication 行 %d 列数 %d' % (i, len(r))); continue
            slug, key, typ, freq, grade, trans, basis, ex = r[:8]
            if grade not in GRADES:
                problems.append('V2 grade 非法 %s: %s' % (key, grade))
            if ex not in EXITS:
                problems.append('V2 exit 非法 %s: %s' % (key, ex))
            if not basis.strip():
                problems.append('V2 空依据 %s' % key)
            if ex == 'registered' and fold(key) in folded:
                problems.append('V8 与 TBX 既有键重复 %s' % key)
        for i, r in enumerate(con, 1):
            if len(r) < 6:
                problems.append('V1 concepts 行 %d 列数 %d' % (i, len(r))); continue
            key, definition, sf, rel, dg, anchor = r[:6]
            if sf not in fields:
                problems.append('V3 subjectField 非受控 %s: %s' % (key, sf))
            if dg not in ('D1', 'D2'):
                problems.append('V4 D_grade %s: %s' % (key, dg))
            n = len(definition)
            if not (12 <= n <= 80):
                problems.append('V5 定义长度 %d %s' % (n, key))
            for pat in FORBID:
                if pat in definition:
                    problems.append('V5 定义含禁式「%s」 %s' % (pat, key))
            tr = next((a[5] for a in adj if a and a[1] == key), None)
            if tr and tr in definition:
                problems.append('V5 定义含该键译名 %s' % key)
            if rel:
                for part in re.split(r'[；;]', rel):
                    part = part.strip()
                    if not part:
                        continue
                    m = re.match(r'^(上位|下位|关联)[:：]\s*(.+)$', part)
                    if not m:
                        problems.append('V6 关系格式 %s: %s' % (key, part)); continue
                    for tgt in re.split(r'[，,]', m.group(2)):
                        tgt = tgt.strip()
                        if tgt and tgt not in keyset:
                            problems.append('V6 关系目标不存在 %s -> %s' % (key, tgt))
        reg = sum(1 for r in adj if len(r) >= 8 and r[7] == 'registered')
        if reg != len(con):
            problems.append('V4 concepts %d 行 != registered %d 行' % (len(con), reg))
        for r in cnt:
            ch = data.get('counts_hdr') or COLS['counts']
            idx = {name: i for i, name in enumerate(ch)}
            need = ('slug', 'queue', 'adjudicated', 'new_registered', 'deferred', 'missing_concept')
            if any(k not in idx for k in need):
                problems.append('V1 counts 列缺失: %s' % ch); continue
            slug = r[idx['slug']] if idx['slug'] < len(r) else ''
            try:
                q = int(r[idx['queue']]); a = int(r[idx['adjudicated']])
                n = int(r[idx['new_registered']]); df = int(r[idx['deferred']])
                mc = int(r[idx['missing_concept']])
            except (ValueError, IndexError):
                problems.append('V7 counts 非数值: %s' % slug); continue
            if a + df + mc != q:
                problems.append('V7 闭合失败 %s: adj %d + deferred %d + missing %d != queue %d' % (slug, a, df, mc, q))
            if n > a:
                problems.append('V7 new_registered %d > adjudicated %d：%s' % (n, a, slug))
        print('  件 %d｜裁定行 %d｜入册 %d｜概念 %d｜问题 %d' % (len(cnt), len(adj), reg, len(con), len(problems)))
        for p in problems:
            print('   - ' + p)
        bad += len(problems)
    print('TOTAL problems = %d' % bad)
    return 1 if bad else 0


if __name__ == '__main__':
    argv = sys.argv[1:]
    if '--slices' in argv:
        i = argv.index('--slices')
        SLICES = os.path.join(ROOT, argv[i + 1])
        del argv[i:i + 2]
    sys.exit(main(argv or ['sq1', 'sq2', 'sq3', 'sq4']))
