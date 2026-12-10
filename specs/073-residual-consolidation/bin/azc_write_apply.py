# -*- coding: utf-8 -*-
"""I-c 写库计划执行器（单线程；每写一条即落日志；失败即停）。

用法：
    python specs/073-residual-consolidation/bin/azc_write_apply.py --dry-run
    python specs/073-residual-consolidation/bin/azc_write_apply.py --limit 5      # 小批实跑
    python specs/073-residual-consolidation/bin/azc_write_apply.py --all

前置：先跑 azc_slice_validate.py 与 azc_write_plan.py，并取得 plan TSV。
纪律：写库单线程（ADR-0034 的写侧约束照旧）；不并发；失败不跳过、不重试到掩盖。
幂等：已在 TBX 的键自动跳过（resume），不计失败。
"""
import csv
import json
import os
import subprocess
import time
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..', '..'))
BIN = os.path.join(ROOT, 'sep-core', 'target', 'release', 'sep.exe')
PLAN = os.path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c',
                    'writeplan-2026-12-10.tsv')
LOG = os.path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c',
                   'write-apply-2026-12-10.log')


def tbx_keys():
    raw = open(os.path.join(ROOT, 'baseline', 'termbase', 'terms.tbx'), encoding='utf-8').read()
    import re
    return set(re.findall(r'<descrip type="key">(.*?)</descrip>', raw))


def main(argv):
    dry = '--dry-run' in argv
    all_in = '--all' in argv
    limit = None
    if '--limit' in argv:
        limit = int(argv[argv.index('--limit') + 1])
    plan = PLAN
    if '--plan' in argv:
        plan = os.path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c',
                            argv[argv.index('--plan') + 1])
    rows = list(csv.DictReader(open(plan, encoding='utf-8'), delimiter='\t'))
    have = tbx_keys()
    todo = [r for r in rows if r['key'] not in have]
    done = len(rows) - len(todo)
    print('plan=%d already=%d todo=%d dry=%s' % (len(rows), done, len(todo), dry))
    if dry:
        for r in todo[:15]:
            print('  + %-38s %-24s %s' % (r['key'], r['target'], r['subject_field']))
        print('  ... 共 %d 条' % len(todo))
        return 0
    batch = todo if all_in else todo[:(limit or 5)]
    ok = fail = 0
    with open(LOG, 'a', encoding='utf-8', newline='') as lf:
        lw = csv.writer(lf, delimiter='\t', lineterminator='\n')
        for i, r in enumerate(batch, 1):
            args = [BIN, '--json', '--root', ROOT, 'termbase', 'add',
                    '--key', r['key'], '--source', r['source'], '--target', r['target'],
                    '--source-ref', r['source_ref'], '--date', r['date'], '--owner', r['owner'],
                    '--section', r['section'], '--first', r['first'],
                    '--definition', r['definition'], '--subject-field', r['subject_field']]
            if r['relation'].strip():
                args += ['--relation', r['relation']]
            p = subprocess.run(args, cwd=ROOT, capture_output=True, text=True)
            code = p.returncode
            tries = 1
            while code == 3 and tries < 4:      # rc=3 EXIT_DATA_ERROR：多为并发读导致的文件占用，退避重试
                time.sleep(2 * tries)
                p = subprocess.run(args, cwd=ROOT, capture_output=True, text=True)
                code = p.returncode
                tries += 1
            if tries > 1:
                print('     retry x%d -> rc=%d' % (tries - 1, code))
            brief = ''
            try:
                j = json.loads(p.stdout)
                brief = (j.get('data') or {}).get('check', {}).get('summary', '') or ''
            except Exception:
                brief = (p.stdout or p.stderr)[:120].replace('\t', ' ')
            lw.writerow([i, r['slice'], r['key'], r['target'], r['subject_field'], code, brief])
            if code == 0:
                ok += 1
                print('%3d OK   %-38s %s' % (i, r['key'], r['target']))
            else:
                fail += 1
                print('%3d FAIL %-38s rc=%d %s' % (i, r['key'], code, (p.stderr or brief)[:200]))
                break
    print('written ok=%d fail=%d' % (ok, fail))
    return 0 if fail == 0 else 1


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
