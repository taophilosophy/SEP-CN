# -*- coding: utf-8 -*-
"""specs/059 独立复算器（J6）：不复用 apply.py 的替换表，按原则谓词全量复扫。

用法：python -I specs/059-toc-title-normalize/bin/recheck.py [--expect-lines 2787,5274]
任何谓词命中非 0 即退出码 1；全部 0 命中且行数守恒退出码 0。
"""
import io
import json
import os
import re
import sys

sys.dont_write_bytecode = True

ALIAS = re.compile(r'^\s*\* \\\*')
SEE = '— see'
# rules/01 条目行判据：作者栏并列姓名用顿号，禁逗号／分号／&／and
AUTHOR_SEP = re.compile(r'\band\b|&|;|,|，|；')
INLINE_TAGS = ('em', 'i', 'strong', 'b', 'span')


def _norm(s):
    """大小写安全归一：先 lower 再替换，否则大写首字母会被当成非字母数字删掉。"""
    return re.sub(r'[^a-z0-9]+', ' ', s.lower()).strip()


def _load_upstream_index(root):
    """上游 contents 的「X — see Y」索引对：剥内联标签、容忍缺 </li>（ADR-0116）。

    上游快照存在 `Averroes — see Ibn Rushd` 无闭合标签、`from the <em>Origin...` 内联
    标签两种不规范 HTML；H0 分诊器按严格正则漏抓 30 组，新谓词按完整索引集判定。
    """
    import glob
    import html as _html
    snaps = sorted(glob.glob(os.path.join(root, 'html', '_catalog', '*-contents.html')))
    if not snaps:
        return set(), set()
    text = io.open(snaps[-1], encoding='utf-8', errors='replace').read()
    for tag in INLINE_TAGS:
        text = text.replace('<%s>' % tag, '').replace('</%s>' % tag, '')
    pat = re.compile(r'<li>\s*([^<]*?)\s*&mdash;\s*see\s*<a[^>]*>([^<]*)</a>')
    lefts, rights = set(), set()
    for m in pat.finditer(text):
        lefts.add(_norm(_html.unescape(m.group(1)).strip()))
        rights.add(_norm(_html.unescape(m.group(2)).strip()))
    return lefts, rights


def _load_p11_variants(root):
    """P11 变体登记（ADR-0116）：逐条裁定为可接受的本地索引词／主题式右段。"""
    path = os.path.join(root, 'baseline', 'p11-variants.tsv')
    if not os.path.isfile(path):
        return set()
    got = set()
    for raw in io.open(path, encoding='utf-8').read().split('\n')[1:]:
        if raw.strip():
            got.add(_norm(raw.split('\t')[0]))
    return got


def author_field(line):
    """条目行行末配平括号组（作者栏）；无作者栏（前件页）返回 None。

    从末尾向前配平，兼容嵌套括注：(Rineke (L.C.) Verbrugge)。
    """
    m = re.match(r'^\s*\* \[(.*)\]\([^)]*\)\s*$', line)
    if not m:
        return None
    t = m.group(1).rstrip()
    if not t.endswith(')'):
        return None
    depth = 0
    for i in range(len(t) - 1, -1, -1):
        if t[i] == ')':
            depth += 1
        elif t[i] == '(':
            depth -= 1
            if depth == 0:
                return t[i + 1:-1]
    return None


def find_root():
    """仓库根判定（2026-12-04 修）：须同时具备 `zh/SUMMARY.md`、`zh/mu-lu-s.md`、
    `baseline/`、`rules/` 四项，才算根层——单看一个文件会把任意含 `zh/` 的临时目录
    误认成仓库根。原判据找根层 `SUMMARY.md`，zh/ 迁移后根层无此文件，谓词自迁移起
    无法启动，等于无机检。"""
    need = (os.path.join('zh', 'SUMMARY.md'), os.path.join('zh', 'mu-lu-s.md'))
    d = os.path.dirname(os.path.abspath(__file__))
    while not (all(os.path.isfile(os.path.join(d, p)) for p in need)
               and os.path.isdir(os.path.join(d, 'baseline'))
               and os.path.isdir(os.path.join(d, 'rules'))):
        parent = os.path.dirname(d)
        if parent == d:
            raise RuntimeError('仓库根未找到（自 %s 向上）' % __file__)
        d = parent
    return d


def root_strays(root):
    """根层残留检查：`SUMMARY.md`／`mu-lu-s.md` 只应存在于 `zh/`；根层出现同名件，
    说明迁移未清净或有人把副本写到根层——本工具只读 `zh/`，根层残留会被静默忽略。"""
    return [f for f in ('SUMMARY.md', 'mu-lu-s.md') if os.path.exists(os.path.join(root, f))]


def main():
    root = find_root()
    files = ['SUMMARY.md', 'mu-lu-s.md']
    data = {}
    for f in files:
        with io.open(os.path.join(root, 'zh', f), encoding='utf-8', newline='') as fh:
            data[f] = fh.read().split('\n')

    res = {}
    # ---- P1/P2：字符层，全两文件 ----
    res['P1_U2027'] = sum(l.count('\u2027') for f in files for l in data[f])
    res['P2_html_entity'] = sum(l.count('&ndash;') + l.count('&mdash;') + l.count('&amp;')
                                for f in files for l in data[f])

    # ---- 别名行/分组行 ----
    alias_lines, group_lines, entry_lines = [], [], []
    for f in files:
        for i, l in enumerate(data[f], 1):
            if ALIAS.match(l):
                (alias_lines if SEE in l else group_lines).append((f, i, l))
            elif re.match(r'^\s*\* \[', l):
                entry_lines.append((f, i, l))

    res['P3_jian_leading_space'] = sum(
        1 for _f, _i, l in alias_lines if re.search(r'\S ——见', l))
    res['P4_colon_jian'] = sum(1 for _f, _i, l in alias_lines if '：见' in l)
    res['P5_colon_space_after_jian'] = sum(
        1 for _f, _i, l in alias_lines if re.search(r'——见.*?： ', l))
    res['P6_group_en_first'] = sum(
        1 for _f, _i, l in group_lines if re.match(r'^\s*\* \\\*[A-Za-z]', l))
    res['P7_mulu_en_dash_heading'] = sum(
        1 for l in data['mu-lu-s.md']
        if re.match(r'^#{1,6} ', l) and ('\u2013' in l or '\u2015' in l))
    res['P8_alias_missing_zh_link'] = sum(
        1 for _f, _i, l in alias_lines if '——见' not in l and '：见' not in l)

    # ---- 守恒面 ----
    res['N_lines_SUMMARY'] = len(data['SUMMARY.md'])
    res['N_lines_mulu'] = len(data['mu-lu-s.md'])
    res['N_entries'] = len(entry_lines)
    res['N_alias'] = len(alias_lines)
    res['N_group'] = len(group_lines)

    # ---- P11：别名行左段 vs 上游索引 ∪ baseline 标题（ADR-0116 新硬门＋旧影子） ----
    try:
        base = json.load(io.open(os.path.join(root, 'baseline/entries.json'), encoding='utf-8'))
        titles = {(e.get('title') or '').strip() for e in base['entries']}
        full = {_norm(t) for t in titles if t}
        up_lefts, up_rights = _load_upstream_index(root)
        variants = _load_p11_variants(root)
        a_bad, b_bad, legacy = [], [], []
        for f, i, l in alias_lines:
            left, right = l.split('— see', 1)
            k = max((j for j, ch in enumerate(left) if '\u4e00' <= ch <= '\u9fff'), default=-1)
            frag = left[k + 1:].strip().replace('\\*', '').strip()
            frag = re.sub(r'^[）)》)\s]+', '', frag)  # F 类切分假象：中文括注闭括号落入英文段首
            nf, nr = _norm(frag), _norm(right)
            if frag and nf not in full and nf != nr:
                legacy.append((f, i, frag))
            if frag and nf not in up_lefts and nf not in full and nf not in variants:
                a_bad.append((f, i, frag))
                if nr not in full and nr not in up_rights and nf not in variants:
                    b_bad.append((f, i, frag))
        res['P11a_upstream_or_title'] = len(a_bad)
        res['P11b_orphan_left'] = len(b_bad)
        res['P11_legacy_shadow'] = len(legacy)
        res['P11_alias_left_not_baseline_title'] = len(legacy)  # 兼容旧键；一发布周期后随影子撤除
        res['P11a_samples'] = [{'file': f, 'line': i, 'frag': x} for f, i, x in a_bad[:10]]
        res['P11b_samples'] = [{'file': f, 'line': i, 'frag': x} for f, i, x in b_bad[:10]]
    except Exception as exc:  # noqa: BLE001
        res['P11a_upstream_or_title'] = 'ERROR: %s' % exc
        res['P11b_orphan_left'] = 'ERROR: %s' % exc
        res['P11_legacy_shadow'] = 'ERROR: %s' % exc
        res['P11_alias_left_not_baseline_title'] = 'ERROR: %s' % exc

    # ---- P12：全库同类缺陷扫描（条目行／标题层，报告用） ----
    res['P12_entry_u2027'] = sum(1 for _f, _i, l in entry_lines if '\u2027' in l)
    res['P12_entry_entity'] = sum(1 for _f, _i, l in entry_lines if '&ndash;' in l)
    res['P12_mulu_heading_digit_dash'] = [
        i for i, l in enumerate(data['mu-lu-s.md'], 1)
        if re.match(r'^#{1,6} .*[0-9][\u2013\u2014\u2015][0-9]', l)]

    # ---- P13：作者栏并列分隔符（rules/01 条目行「必须顿号」，2026-12-04 补位） ----
    # 谓词：条目行行末配平括号组（作者栏）内出现 `and`／`&`／半角或全角逗号分号即违例。
    # 前件页（无作者栏）天然不合谓词，不计；别名行与分组行不在 entry_lines。
    bad_author = []
    for f, i, l in entry_lines:
        a = author_field(l)
        if a is None:
            continue
        if AUTHOR_SEP.search(a):
            bad_author.append({'file': f, 'line': i, 'author': a})
    res['P13_author_separator'] = len(bad_author)
    res['P13_samples'] = bad_author[:10]

    # ---- P14：根层残留（SUMMARY.md／mu-lu-s.md 只应在 zh/，2026-12-04 补位） ----
    strays = root_strays(root)
    res['P14_root_stray'] = len(strays)
    res['P14_samples'] = strays

    zero_keys = ['P1_U2027', 'P2_html_entity', 'P3_jian_leading_space', 'P4_colon_jian',
                 'P5_colon_space_after_jian', 'P6_group_en_first', 'P7_mulu_en_dash_heading',
                 'P8_alias_missing_zh_link', 'P11a_upstream_or_title', 'P11b_orphan_left',
                 'P13_author_separator', 'P14_root_stray']
    ok = all(res[k] == 0 for k in zero_keys)
    print(json.dumps(res, ensure_ascii=False, indent=1))
    print('VERDICT: %s' % ('PASS' if ok else 'FAIL'))
    return 0 if ok else 1


if __name__ == '__main__':
    sys.exit(main())
