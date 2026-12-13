# -*- coding: utf-8 -*-
r"""原文 Markdown 镜像生成器（html/ → en/）——用户 2026-10-27 裁定。

把 html/<slug>/index.html（不可变原始抓取物）确定性转换为 en/<letter>/<slug>.md：
- 结构与中文仓库逐字符镜像（ADR-0009 A–Z 字母目录）：en/<letter>/<slug>.md，letter=slug 首字符
- 抓取的原始 HTML 一律存 html/<slug>/（不可变原始物，ADR-0027 起入库）；en/ 只存转换后的 md 镜像
- 脚注：正文 <sup>[<a href="notes.html#n">n</a>]</sup> → [^note-n]；notes.html → 文末脚注定义
  （定义名取注段自身锚点 id，即 <div id="note-N"> 的 N——旧实现取回链目标
  index.html#ref-N，与正文引用 notes.html#note-N 错位，D14）
- 补充材料：html/<slug>/<x>.html → en/<letter>/<slug>.<x>.md（点号命名），正文内相对互链
- 图片：本地化为 en/assets/<slug>/（上游同名 imageN.jpg，用户 2026-10-27 裁定复制而非外链），
  正文 <img> 一律接线为 ![](../assets/<slug>/<文件名>)——md 位于 <letter>/ 子目录，
  相对引用须跨一级（ADR-0010 修正根级时代的 assets/ 写法，D15）
- 参考文献转引用注释：文内 (Author year, page) 引用组后追加 [^key]；文献节改为脚注定义；
  数学定界符、DK 编号、古代作品行号原样保留；<sub>/<sup> 标签保留（工作底稿不受
  发布体例"禁止 HTML"约束，登记 demo-log）
- 嵌套表（2026-11-14 裁定，取代「（嵌套表：…）」降级文本）：消毒后原样 HTML 透传
  （font 剥壳、\(\)/\[\] 转 $/$$、img 改 ../assets/<slug>/、| 转 &#124;）；
  列表项/定义项内嵌真表转内容列缩进的 md 表（020 移交缺陷 10 件 41 表 + 16 件嵌套表）
- 确定性：同源 HTML 必得同 md；审计链登记于 baseline/entries.json（md 哈希 + 源哈希）

用法: python tools/yuanwen.py <slug>... | --all-baselined [--summary] [--force]
输出: stdout JSON {converted: [...], failures: [...], summary_links_rewritten}
"""
import json
import os
import re
import sys
from html import unescape

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from tools import en_patch_lib, parser  # noqa: E402
from tools.common import (  # noqa: E402
    load_json,
    read_text,
    repo_path,
    sha256_file,
    utcnow_iso,
    write_json_verified,
    write_text_verified,
)
from tools.common import writable_path  # noqa: E402

BLOCK_OPEN_RE = re.compile(
    r'<(?P<tag>h1|h2|h3|h4|h5|h6|p|blockquote|table|ul|ol|dl|pre|div)\b(?P<attrs>[^>]*)>', re.I)
MATH_RE = re.compile(r'(\$\$.*?\$\$|\\\[.*?\\\]|\\\(.*?\\\))', re.S)

PROOFTREE_RE = re.compile(r'\\begin\{prooftree\}[\s\S]*?\\end\{prooftree\}')
PROOFTREE_INF_RE = re.compile(
    r'\\(Axiom|UnaryInf|BinaryInf|TrinaryInf|QuaternaryInf|QuinaryInf)'
    r'(?![A-Za-z])\s*\$((?:\\.|[^$\\])*)\$')


def normalize_prooftree(text):
    r"""把 bussproofs 4 不接受的 `\Axiom$…$` 形态规范为 `\AxiomC{\(…\)}`。

    logic-propositional 判例：MathJax 4 的 bussproofs 对 `\Axiom$…$`/
    `\UnaryInf$…$`/`\BinaryInf$…$` 会在 `getSemantics` 抛 null 并刷 12 条
    console error ＋ 12 条 Noise ＋ SRE 警告；改成带 C 的形态后同一公式
    typeset 零消息。只改 prooftree 环境内，已经是 `…C` 的写法不动。
    """
    def _block(m):
        block = m.group(0)
        return PROOFTREE_INF_RE.sub(
            lambda x: '\\%sC{\\(%s\\)}' % (x.group(1), x.group(2)), block)
    return PROOFTREE_RE.sub(_block, text)


# --------------------------------------------------------- local.js macros ----
# 上游 html/<slug>/local.js 的 tex.macros：SEP 用 rA／CPC／turnstile 等宏；
# 站点不加载 local.js，缺宏时 TeX 会把 \rA 当重音 \r + A 静默渲染成错误字形。
# 转换层在这里读宏并在数学体内展开，保留站点零执行上游 JS 的边界。

_ACTIVE_MACROS = {}


def _js_unquote(text, i):
    """从 text[i] 的引号开始解析 JS 字符串，返回 (值, 结束位置)。"""
    quote = text[i]
    if quote not in "'\"":
        raise ValueError('not a string')
    i += 1
    out = []
    while i < len(text):
        ch = text[i]
        if ch == quote:
            return ''.join(out), i + 1
        if ch == '\\':
            if i + 1 >= len(text):
                break
            nxt = text[i + 1]
            if nxt == 'n':
                out.append('\n')
                i += 2
            elif nxt == 't':
                out.append('\t')
                i += 2
            elif nxt == 'r':
                out.append('\r')
                i += 2
            elif nxt == 'u' and i + 5 < len(text):
                out.append(chr(int(text[i + 2:i + 6], 16)))
                i += 6
            else:
                # \\ -> \，\" -> "，\' -> '；TeX 命令在 JS 里写 \\text，落到 \text
                out.append(nxt)
                i += 2
            continue
        out.append(ch)
        i += 1
    raise ValueError('unterminated string')


def _skip_js_ws(text, i):
    while i < len(text):
        if text[i] in ' \t\r\n':
            i += 1
        elif text.startswith('//', i):
            j = text.find('\n', i)
            i = len(text) if j < 0 else j + 1
        elif text.startswith('/*', i):
            j = text.find('*/', i + 2)
            i = len(text) if j < 0 else j + 2
        else:
            break
    return i


def parse_macros_text(text):
    """解析 local.js 里 `macros: { … }` 的宏表 → {name: (definition, argc)}。

    只接受该对象的字面量（字符串或 [字符串, 数字]）；解析失败返回 {}，
    不执行上游 JS。
    """
    m = re.search(r'\bmacros\s*:', text, re.I)
    if not m:
        return {}
    i = _skip_js_ws(text, m.end())
    if i >= len(text) or text[i] != '{':
        return {}
    i += 1
    macros = {}
    while True:
        i = _skip_js_ws(text, i)
        if i >= len(text) or text[i] == '}':
            break
        if text[i] in "'\"":
            key, i = _js_unquote(text, i)
        else:
            j = i
            while j < len(text) and (text[j].isalnum() or text[j] in '_$'):
                j += 1
            key = text[i:j]
            i = j
        i = _skip_js_ws(text, i)
        if i >= len(text) or text[i] != ':':
            break
        i = _skip_js_ws(text, i + 1)
        if i < len(text) and text[i] in "'\"":
            value, i = _js_unquote(text, i)
            macros[key] = (value, 0)
        elif i < len(text) and text[i] == '[':
            i = _skip_js_ws(text, i + 1)
            if i >= len(text) or text[i] not in "'\"":
                break
            value, i = _js_unquote(text, i)
            i = _skip_js_ws(text, i)
            argc = 0
            if i < len(text) and text[i] == ',':
                i = _skip_js_ws(text, i + 1)
                j = i
                while j < len(text) and text[j].isdigit():
                    j += 1
                if j > i:
                    argc = int(text[i:j])
                    i = j
                i = _skip_js_ws(text, i)
            if i >= len(text) or text[i] != ']':
                break
            i += 1
            macros[key] = (value, argc)
        else:
            break
        i = _skip_js_ws(text, i)
        if i < len(text) and text[i] == ',':
            i += 1
    return macros


def load_local_macros(slug):
    path = repo_path('html', slug, 'local.js')
    if not os.path.exists(path):
        return {}
    try:
        return parse_macros_text(read_text(path))
    except (ValueError, OSError):
        return {}


def _brace_arg(text, i):
    """text[i] == '{'；返回 (内文, 结束后位置)；不平衡返回 (None, i)。"""
    depth = 1
    j = i + 1
    out = []
    while j < len(text):
        ch = text[j]
        if ch == '\\' and j + 1 < len(text):
            out.append(text[j:j + 2])
            j += 2
            continue
        if ch == '{':
            depth += 1
        elif ch == '}':
            depth -= 1
            if depth == 0:
                return ''.join(out), j + 1
        out.append(ch)
        j += 1
    return None, i


def expand_macros(tex, macros=None, depth=0):
    """把数学体里的 local.js 宏展开；宏自身递归，深度上限 8。"""
    if macros is None:
        macros = _ACTIVE_MACROS
    if not macros or depth > 8 or '\\' not in tex:
        return tex
    out = []
    i = 0
    n = len(tex)
    while i < n:
        ch = tex[i]
        if ch != '\\':
            out.append(ch)
            i += 1
            continue
        if i + 1 < n and tex[i + 1] == '\\':
            out.append('\\\\')
            i += 2
            continue
        j = i + 1
        while j < n and tex[j].isalpha():
            j += 1
        name = tex[i + 1:j]
        if name and name in macros:
            definition, argc = macros[name]
            k = j
            args = []
            ok = True
            for _ in range(argc):
                while k < n and tex[k] in ' \t\r\n':
                    k += 1
                if k < n and tex[k] == '{':
                    arg, k2 = _brace_arg(tex, k)
                    if arg is None:
                        ok = False
                        break
                    args.append(arg)
                    k = k2
                else:
                    ok = False
                    break
            if ok:
                repl = definition
                for idx, arg in enumerate(args, 1):
                    repl = repl.replace('#%d' % idx, arg)
                out.append(expand_macros(repl, macros, depth + 1))
                i = k
                continue
        out.append('\\')
        i += 1
    return ''.join(out)


def expand_macros_in_markdown(md, macros=None):
    """对 md 内的 $…$／$$…$$ 数学体展开 local 宏（离线补修 en 用）。"""
    if macros is None:
        macros = _ACTIVE_MACROS
    if not macros:
        return md

    def _repl(m):
        seg = m.group(0)
        if seg.startswith('$$'):
            return '$$' + expand_macros(seg[2:-2], macros) + '$$'
        return '$' + expand_macros(seg[1:-1], macros) + '$'

    return re.sub(r'(\$\$[\s\S]*?\$\$|(?<!\\)\$[^$\n]+\$)', _repl, md)


def _math_span_end(s, i, opener, closer):
    r"""从 i 起的平衡定界符跨度结束位置；不匹配返回 None。

    `\(…\)` 体内可出现内层 `\(…\)`（SEP 的 prooftree：外层行内公式里每个
    `\AxiomC{\(…\)}` 又是一段行内公式）。旧非贪婪 `.*?` 在内层 `\)` 处截断，
    把一条 prooftree 切成多个残缺 `$` 片段（logic-propositional 判例）。
    这里对 `\(`/`\)`、`\[`/`\]` 计深度取最外层；`\\(` 是 TeX 换行，不是定界符。
    """
    if not s.startswith(opener, i):
        return None
    if i > 0 and s[i - 1] == '\\':
        return None
    depth = 1
    j = i + len(opener)
    while j < len(s):
        if s.startswith(opener, j) and (j == 0 or s[j - 1] != '\\'):
            depth += 1
            j += len(opener)
            continue
        if s.startswith(closer, j) and (j == 0 or s[j - 1] != '\\'):
            depth -= 1
            j += len(closer)
            if depth == 0:
                return j
            continue
        j += 1
    return None


def iter_math_spans(s, dollar=True):
    r"""按出现顺序产出 (start, end) 数学跨度；`\(…\)`/`\[…\]` 平衡匹配。"""
    i = 0
    n = len(s)
    while i < n:
        if dollar and s.startswith('$$', i):
            j = s.find('$$', i + 2)
            if j != -1:
                yield i, j + 2
                i = j + 2
                continue
        matched = False
        for opener, closer in ((r'\[', r'\]'), (r'\(', r'\)')):
            end = _math_span_end(s, i, opener, closer)
            if end is not None:
                yield i, end
                i = end
                matched = True
                break
        if matched:
            continue
        i += 1
SUP_KEEP_RE = re.compile(r'<(su[bp])>.*?</\1>', re.S | re.I)
NOTE_REF_RE = re.compile(
    r'<sup>\s*\[?\s*<a\s+href="notes\.html#(?P<ref>[A-Za-z0-9_-]+)"[^>]*>\s*[^<]*\s*</a>\s*\]?\s*</sup>', re.I)
SPECIAL_DIV_RE = re.compile(r'pubinfo|preamble|figure|bibliography', re.I)
SKIP_DIV_RE = re.compile(r'\btoc\b', re.I)
CROSS_MATH_RE = re.compile(r'(\\\[.*?\\\]|\\\(.*?\\\))', re.S)
CROSS_BLOCK_TAG_RE = re.compile(
    r'</?(?:p|div|table|ul|ol|blockquote|h[1-6]|dl|pre)\b', re.I)
# p 的隐式闭合边界（D16）：闭标签 / 列表与引用容器边界 / 下一块级开标签
IMPLIED_END_RE = re.compile(
    r'</p\s*>|</li\s*>|</blockquote\s*>|<(?:p|div|ul|ol|dl|table|blockquote|pre|h[1-6])\b',
    re.I)
# HTML 标签形态（浏览器一致语义）：<name 后随空白/></；<y 是数学比较不是标签
TAGLIKE_RE = re.compile(r'</?[a-zA-Z][a-zA-Z0-9]*(?:[\s/>]|$)')
# 073-A2.3c：CommonMark 会当标签吞掉的严格标签语法（与 Rust en_lint::TAG_RE 同源）
LITERAL_TAG_RE = re.compile(
    r'</?([A-Za-z][A-Za-z0-9-]*)'
    r'(?:\s+[A-Za-z_:][A-Za-z0-9_.:-]*(?:\s*=\s*(?:[^"\'<>`\s]+|\'[^\']*\'|"[^"]*"))?)*'
    r'\s*/?>'
)
INLINE_OK_TAGS = ('sub', 'sup', 'br', 'wbr', 'span', 'img')


def _escape_literal_tags(s):
    """文本层字面标签（上游 `&lt;…&gt;` 实体解码所得）两端加反斜杠，渲染为
    字面尖括号而非被 CommonMark 当 HTML 吞掉。判据与 Rust
    `checks::en_lint::literal_tag_spans` 同源（073-A2.3c）。"""
    def _repl(m):
        if m.group(1).lower() in INLINE_OK_TAGS:
            return m.group(0)
        lead = 0
        i = m.start() - 1
        while i >= 0 and s[i] == '\\':
            lead += 1
            i -= 1
        head = '\\' if lead % 2 == 0 else ''
        return head + m.group(0)[:-1] + '\\>'
    return LITERAL_TAG_RE.sub(_repl, s)
# SEP 用 <!--pdf include <table>…--> / <!--pdf exclude begin--> 注释开关
# 切换 PDF/HTML 两版内容；正确闭合的注释须在切块前剥除，否则切分器会把
# 注释里的标签当真块（编辑性注释政策一贯为丢弃）
COMMENT_RE = re.compile(r'<!--.*?-->', re.S)

# ADR-0049 转换层并入（2026-11-15 用户指令「把转换并入 HTML 转 en .md 流程」）：
# 行内孤立希腊字母片段在转换时即转文字（变量斜体），与 specs/032 批量批次同口径。
# C 类嫌疑（孤立 Δ/μ/Ω/Σ/Λ 算子/专名须人工判读算符正体 vs 变量斜体）保持公式形态，
# 由 check_math_zh C10 在审计时提示、specs/032 台账流程人工处置。
GREEK_UNI = {
    'alpha': 'α', 'beta': 'β', 'gamma': 'γ', 'delta': 'δ', 'epsilon': 'ε',
    'varepsilon': 'ε', 'zeta': 'ζ', 'eta': 'η', 'theta': 'θ', 'iota': 'ι',
    'kappa': 'κ', 'lambda': 'λ', 'mu': 'μ', 'nu': 'ν', 'xi': 'ξ', 'pi': 'π',
    'rho': 'ρ', 'sigma': 'σ', 'tau': 'τ', 'phi': 'φ', 'varphi': 'φ', 'chi': 'χ',
    'psi': 'ψ', 'omega': 'ω', 'varpi': 'ϖ', 'varrho': 'ϱ', 'varsigma': 'ς',
    'vartheta': 'ϑ', 'Gamma': 'Γ', 'Delta': 'Δ', 'Theta': 'Θ', 'Lambda': 'Λ',
    'Xi': 'Ξ', 'Pi': 'Π', 'Sigma': 'Σ', 'Upsilon': 'Υ', 'Phi': 'Φ', 'Psi': 'Ψ',
    'Omega': 'Ω',
}
GREEK_C_DEFER = {'Delta', 'mu', 'Omega', 'Sigma', 'Lambda'}
# SEP 原文裸排显示环境（MathJax processEnvironments 语义）：不包裹则 markdown
# 把 \\ 行分隔吃成 \ 且未被 math-plugin 保护（specs/032 F1 实证 axiom-choice）。
ENV_SPAN_RE = re.compile(
    r'\\begin\{(align\*?|aligned|gather\*?|gathered|multline\*?|equation\*?|'
    r'eqnarray\*?|displaymath)\}[\s\S]*?\\end\{\1\}')


def wrap_naked_envs(s):
    r"""裸排显示环境包 `$$`（ADR-0049 决策 6）——状态感知，只包数学之外的裸环境。

    两代缺陷的教训（2026-11-16 全量重转＋真页面实测）：
      1. 紧邻 lookaround 只看一个字符，`$$ \begin{align}` 隔空格即漏判 → 双重包裹；
      2. 只看紧邻不看上下文，数学**内部**的环境也被再包一层
         （`$$ \frac{\begin{gathered}…}{} $$`）→ 页面 MathJax 报
         “Extra close brace or missing open brace”。
    故按 `$$`/`$` 开关状态判定：处于任一定界内一律原样；状态按行重置
    （还原后的公式单行不跨行，避免游离 `$` 污染后续行）。
    """
    out = []
    display = inline = False
    i, n = 0, len(s)
    while i < n:
        ch = s[i]
        if ch == '\n':
            display = inline = False
            out.append(ch)
            i += 1
            continue
        if s.startswith('$$', i):
            display = not display
            out.append('$$')
            i += 2
            continue
        if ch == '$':
            inline = not inline
            out.append(ch)
            i += 1
            continue
        m = ENV_SPAN_RE.match(s, i)
        if m:
            out.append(m.group(0) if (display or inline) else '$$' + m.group(0) + '$$')
            i = m.end()
            continue
        out.append(ch)
        i += 1
    return ''.join(out)



def strip_closed_comments(region):
    return COMMENT_RE.sub('', region)


def protect_cross_block_math(region):
    r"""区域级跨块公式保护（2026-10-27 数学保真裁定）。

    横跨块级标签的 \(…\)/\[…\] 公式在按块切分时被腰斩，两侧都无法配对。
    含块级标签的公式整体换成占位标记（切块、行内转换对标记透明），
    最终在 md 层还原为 $$/…$ 定界形式。返回 (region', {标记: 内部内容})。

    护栏（2026-10-28 D16）：仅当跨度像公式——无标题标签、块级开标签 ≤2、
    长度 ≤4000——才保护；typelogical-grammar 存在上游未配对的 \(，非贪婪
    匹配曾把 40KB 正文整段当公式吞进占位符，标题/列表全部失联。
    """
    stash = {}
    out = []
    last = 0
    for start, end in iter_math_spans(region, dollar=False):
        out.append(region[last:start])
        inner = region[start:end]
        if not CROSS_BLOCK_TAG_RE.search(inner):
            out.append(inner)
        elif (re.search(r'<h[1-6]\b', inner, re.I)
                or len(re.findall(r'<(?:p|div|ul|ol|li|table|blockquote|dl|pre)\b',
                                  inner, re.I)) > 2
                or len(inner) > 4000):
            out.append(inner)  # 跨度过大/含标题：是未配对定界符，不保护
        else:
            key = '\x00M%d\x00' % len(stash)
            stash[key] = inner
            out.append(key)
        last = end
    out.append(region[last:])
    return ''.join(out), stash


def restore_cross_block_math(text, stash):
    for key, inner in stash.items():
        v = re.sub(r'[ \t\r\n\f\v]+', ' ', unescape(inner)).strip()
        if v.startswith('\\(') and v.endswith('\\)'):
            v = '$' + expand_macros(v[2:-2]) + '$'
        elif v.startswith('\\[') and v.endswith('\\]'):
            v = '$$' + expand_macros(v[2:-2]) + '$$'
        text = text.replace(key, v)
    return normalize_prooftree(text)


# ---------------------------------------------------------------- blocks ----

def _div_kind(attrs):
    idm = re.search(r'id="([^"]*)"', attrs)
    clm = re.search(r'class="([^"]*)"', attrs)
    ident = (idm.group(1) if idm else '') + ' ' + (clm.group(1) if clm else '')
    if SKIP_DIV_RE.search(ident):
        return 'skip'
    if re.search(r'\bpubinfo\b', ident, re.I):
        return 'pubinfo'
    if re.search(r'\bpreamble\b', ident, re.I):
        return 'preamble'
    if re.search(r'\bbibliography\b', ident, re.I):
        return 'bib-container'
    if re.search(r'\bfigure\b', ident, re.I):
        return 'figure'
    return 'wrapper'


def _find_close(html, tag, start):
    """返回与 start 处开标签配对的闭标签结束位置；找不到返回 len(html)。

    p 是非嵌套标签（HTML 隐式闭合语义）：遇到 </p>、</li>、</blockquote>
    或下一个块级开标签即视为闭合。上游源 html 常漏写 </p>，深度配对永不归零
    会把余下全文吞成一个块（aquinas §2–13、set-theory §4 等 19 件吞章，
    2026-10-28 全量复核 D16）。
    """
    if tag.lower() == 'p':
        m = IMPLIED_END_RE.search(html, start)
        return m.start() if m else len(html)
    depth = 1
    for cm in re.finditer(r'<(/?)%s\b[^>]*>' % re.escape(tag), html[start:], re.I):
        depth += -1 if cm.group(1) else 1
        if depth == 0:
            return start + cm.end()
    return len(html)


def extract_blocks_raw(html):
    """按块级标签切分 HTML → [{type, attrs, inner}]，inner 为原始 HTML 片段。"""
    blocks = []
    i = 0
    n = len(html)
    while i < n:
        m = BLOCK_OPEN_RE.search(html, i)
        if not m:
            # 无更多块标签：剩余纯文本（无 <p> 包装的引文、块尾残余）不得丢弃
            if html[i:].strip():
                blocks.append({'type': 'p', 'attrs': '', 'inner': html[i:]})
            break
        gap = html[i:m.start()]
        if gap.strip():
            # 块间裸文本：SEP 的展示公式 \[…\] 常不带 <p> 标签（演示轮 2 复核发现）
            blocks.append({'type': 'p', 'attrs': '', 'inner': gap})
        tag = m.group('tag').lower()
        attrs = m.group('attrs') or ''
        if tag == 'div':
            kind = _div_kind(attrs)
            if kind == 'wrapper':
                i = m.end()          # 透明包装：递归处理其内容
                continue
            end = _find_close(html, 'div', m.end())
            inner = html[m.end():end]
            inner = re.sub(r'</div>\s*$', '', inner)  # 去掉自身闭标签残余
            if kind == 'skip':
                i = end
                continue
            blocks.append({'type': kind, 'attrs': attrs, 'inner': inner})
            i = end
            continue
        end = _find_close(html, tag, m.end())
        inner = html[m.end():end]
        cm = re.match(r'</%s[^>]*>\s*' % re.escape(tag), html[end:], re.I)
        if cm:
            end = end + cm.end()   # p 走隐式闭合时 end 停在闭标签起点，此处消费掉
        inner = re.sub(r'</%s>\s*$' % re.escape(tag), '', inner, flags=re.I)
        blocks.append({'type': tag, 'attrs': attrs, 'inner': inner})
        i = end
    return blocks


# ---------------------------------------------------------------- inline ----

# 用户 2026-10-28 裁定：上下标优先用 Unicode 原生字符（数字、常见小写字母、
# ±=() 与希腊部分有原生字形），整体不可映射时保持 _{…}/^{…} 纯文本记号。
# 大写仅上标有原生字形；q 无任何形态；全角负号 − 与半角 - 同映射。
SUP_MAP = {
    '0': '⁰', '1': '¹', '2': '²', '3': '³', '4': '⁴', '5': '⁵', '6': '⁶',
    '7': '⁷', '8': '⁸', '9': '⁹', '+': '⁺', '-': '⁻', '−': '⁻', '=': '⁼',
    '(': '⁽', ')': '⁾', 'n': 'ⁿ', 'i': 'ⁱ',
    'a': 'ᵃ', 'b': 'ᵇ', 'c': 'ᶜ', 'd': 'ᵈ', 'e': 'ᵉ', 'f': 'ᶠ', 'g': 'ᵍ',
    'h': 'ʰ', 'j': 'ʲ', 'k': 'ᵏ', 'l': 'ˡ', 'm': 'ᵐ', 'o': 'ᵒ', 'p': 'ᵖ',
    'r': 'ʳ', 's': 'ˢ', 't': 'ᵗ', 'u': 'ᵘ', 'v': 'ᵛ', 'w': 'ʷ', 'x': 'ˣ',
    'y': 'ʸ', 'z': 'ᶻ',
    'A': 'ᴬ', 'B': 'ᴮ', 'D': 'ᴰ', 'E': 'ᴱ', 'G': 'ᴳ', 'H': 'ᴴ', 'I': 'ᴵ',
    'J': 'ᴶ', 'K': 'ᴷ', 'L': 'ᴸ', 'M': 'ᴹ', 'N': 'ᴺ', 'O': 'ᴼ', 'P': 'ᴾ',
    'R': 'ᴿ', 'T': 'ᵀ', 'U': 'ᵁ', 'V': 'ⱽ', 'W': 'ᵂ',
    'α': 'ᵅ', 'β': 'ᵝ', 'γ': 'ᵞ', 'δ': 'ᵟ', 'ε': 'ᵋ', 'θ': 'ᶿ',
    'ι': 'ᶥ', 'φ': 'ᶲ', 'π': 'ᵠ',
}
SUB_MAP = {
    '0': '₀', '1': '₁', '2': '₂', '3': '₃', '4': '₄', '5': '₅', '6': '₆',
    '7': '₇', '8': '₈', '9': '₉', '+': '₊', '-': '₋', '−': '₋', '=': '₌',
    '(': '₍', ')': '₎',
    'a': 'ₐ', 'e': 'ₑ', 'h': 'ₕ', 'i': 'ᵢ', 'j': 'ⱼ', 'k': 'ₖ', 'l': 'ₗ',
    'm': 'ₘ', 'n': 'ₙ', 'o': 'ₒ', 'p': 'ₚ', 'r': 'ᵣ', 's': 'ₛ', 't': 'ₜ',
    'u': 'ᵤ', 'v': 'ᵥ', 'x': 'ₓ',
    'β': 'ᵦ', 'γ': 'ᵧ', 'ρ': 'ᵨ', 'φ': 'ᵩ', 'χ': 'ᵪ',
}

# 上下标 Unicode 字形 → ASCII（判号形态用：`¹⁵` 视同 `15`）
_SUPSUB_CHAR_REV = {v: k for k, v in list(SUP_MAP.items()) + list(SUB_MAP.items())}


def _subsup_md(inner, mapping, marker):
    """<sub>/<sup> 内容整体可映射 → Unicode 原生字符；否则保持纯文本记号。

    内容含标签/强调（如 <sub><i>x</i></sub>）或无原生字形的字符时不可映射，
    维持 _{…}/^{…} 交由站点渲染层处理（2026-10-28 裁定）。

    表现型包裹（`<font size="2">`／`<span …>`）先剥再判（specs/053 第五十四批，
    logical-constants 判例）：H0 的 `<sub><font size="2">2</font></sub>` 内层带
    font，旧式判不可映射 → md 留 `_{2}`；R 回 `<sub>2</sub>` 后 C 可映射 →
    `₂`，两遍不对称、B3.1 恒红。只剥纯表现层，不剥 em/i/strong（`_{<i>def</i>}`
    的斜体语义必须保留）。"""
    plain = re.sub(r'</?(?:font|span)\b[^>]*>', '', inner)
    if plain and all(ch in mapping for ch in plain):
        return ''.join(mapping[ch] for ch in plain)
    return marker % inner


_EMPH_TAG_RE = re.compile(r'<(/?)(em|i|strong|b)(?:\s[^>]*)?>', re.I)
# 定界符占位符（不参与文本层 `*`/`$` 转义；_emph_md_finish 收尾换成真星）
_O_EM, _C_EM, _O_ST, _C_ST = '\x08', '\x0e', '\x0f', '\x10'


def _emph_tags_to_md(s):
    """em/i/strong/b 标签 → md 定界星（栈式单趟，取代旧四条单层正则）。

    旧实现三条正则各限 `[^<]*`，遇真嵌套整块失配、外层被行末兜底剥壳静默
    丢失（2026-11-21 全库实测：strong 套 em 679 处/77 件、em 套 strong 81
    处/38 件、em 套 em 255 处/82 件；`<b>…</b>` 含星时降级 raw 再被剥壳）。

    规则：
      · em/i → `*…*`，strong/b → `**…**`；
      · 同类相邻嵌套只发一层定界符——CommonMark 无 em 套 em 的双斜体，
        压平＝保留外层（渲染等价；内层标签由 B3.2 格式层池补）；
      · 异类嵌套照发（`**A *B* C**`、`*A **B** C*` 均为合法 CommonMark）；
      · 未闭合的开标签回删其定界符（H0 偶有缺闭合，宁缺标记不破配对）；
        孤立闭标签忽略；被外层收口“捞”回来的内层缺闭合标签按收口位置闭掉。

    星内侧空白在本函数内移到定界符外（CommonMark 翼规则：星内空白永不渲染）。"""
    out = []
    stack = []  # [(kind, out 下标 或 None＝同类嵌套未发定界符)]
    pos = 0
    for m in _EMPH_TAG_RE.finditer(s):
        if m.start() > pos:
            out.append(s[pos:m.start()])
        name = m.group(2).lower()
        kind = 'st' if name in ('strong', 'b') else 'em'
        if m.group(1):
            hit = None
            for k in range(len(stack) - 1, -1, -1):
                if stack[k][0] == kind:
                    hit = k
                    break
            if hit is not None:
                while len(stack) > hit + 1:
                    kk, slot = stack.pop()
                    if slot is not None:
                        out.append(_C_ST if kk == 'st' else _C_EM)
                kk, slot = stack.pop()
                if slot is not None:
                    out.append(_C_ST if kk == 'st' else _C_EM)
        else:
            if stack and stack[-1][0] == kind:
                stack.append((kind, None))
            else:
                out.append(_O_ST if kind == 'st' else _O_EM)
                stack.append((kind, len(out) - 1))
        pos = m.end()
    if pos < len(s):
        out.append(s[pos:])
    for _kk, slot in stack:  # 未闭合：回删定界符
        if slot is not None:
            out[slot] = ''
    t = ''.join(out)
    # 星内侧空白外移：闭星前的空白移到星后，开星后的空白移到星前。
    # `&nbsp;` 实体与字面 U+00A0 同属空白——H0 常见 `<em>题名&nbsp;</em>32`
    # （blame 判例）；实体此刻尚未 unescape，须一并识别。
    _WS = (r"(?:[ \t\r\n\f\v\xa0\u2028\u2029]|&nbsp;?|&#160;|&#xa0;"
           r"|&#8232;|&#8233;)")
    t = re.sub(r"(%s+)([%s%s])" % (_WS, _C_EM, _C_ST), r"\2\1", t)
    t = re.sub(r"([%s%s])(%s+)" % (_O_EM, _O_ST, _WS), r"\2\1", t)
    # 相邻同类强调（H0 `<em>a</em><em>b</em>`）合并为单个定界对：md 里
    # `*a**b*` 无法与“闭 em + 开 strong”区分（logic-epistemic 判例）；
    # 合并后渲染等价，拆分信息归 B3.2 格式层池
    t = t.replace(_C_EM + _O_EM, '').replace(_C_ST + _O_ST, '')
    # 跨行强调（H0 引块内 `<em>…<br />…</em>`，arabic-islamic-religion／dante
    # 判例）不发表：md 里 `*a\n> b*` 两个定界符落在外写器的不同块，右逆逐块
    # 解析必失配（B3.1）；去掉定界符宁丢斜体，标签信息归 B3.2 池
    t = _drop_multiline_emph(t)
    # 空强调（开闭紧邻）整对删除
    return t.replace(_O_EM + _C_EM, '').replace(_O_ST + _C_ST, '')


def _drop_multiline_emph(t):
    """内容跨引块行标记（`<br />`）的强调对，删两枚定界占位符（保内容）。

    只针对 BR_MARK：引块内 `<br />` 把行切成独立块，右逆逐块解析无法配对
    （arabic-islamic-religion／dante 判例）。段落内的源码换行不受影响——
    R 按段落整体解析，跨行强调照常配对（preferences `*weak\\nconnectivity*`）。

    同类嵌套已被压平，故每种定界符在 t 内天然良构配对；逐个开符找最近的
    同层闭合即可。"""
    res, i, n = [], 0, len(t)
    while i < n:
        c = t[i]
        if c in (_O_EM, _O_ST):
            close = _C_EM if c == _O_EM else _C_ST
            j = t.find(close, i + 1)
            if j > 0:
                inner = t[i + 1:j]
                if BR_MARK in inner:
                    res.append(inner)
                    i = j + 1
                    continue
        res.append(c)
        i += 1
    return ''.join(res)


def _mark_math_in_emph(s):
    """强调标签内的数学占位符改记 `\\x15N\\x15`（供希腊字母分支判“已在斜体内”）。

    H0 有 `<em>… such that \\(\\phi\\) is true …</em>`（tense-aspect 判例）：
    ADR-0049 的 `*φ*` 形态嵌在外层 `*…*` 里即得 `*…*φ*…*`——md 无法表达 em
    套 em，右逆必然错配。标记后还原阶段改出**公式形** `\\(\\phi\\)`（不包星），
    外层斜体照常包裹——md `*…\\(\\phi\\)…*` 与 H0 逐字符一致，右逆稳定。

    闭标签必须用回溯引用（`</\\1>`）：旧式 `</(?:em|i|strong|b)>` 遇跨型
    嵌套（`<em>…<i>G</i> …\\(\\varphi\\)</em>`，logic-epistemic 判例）在
    `</i>` 处早断，其后的数学未标记、转出裸字符即丢公式身份。
    """
    def _rep(m):
        return re.sub(r'\x00(\d+)\x00',
                      lambda mm: '\x15%s\x15' % mm.group(1), m.group(0))

    return re.sub(r'<(em|i|strong|b)\b[^>]*>.*?</\1>',
                  _rep, s, flags=re.S | re.I)


def _emph_md_finish(s):
    """占位定界符 → 真星（在文本层 `*`/`$` 转义之后调用，防被二次转义）。"""
    return (s.replace(_O_ST, '**').replace(_C_ST, '**')
            .replace(_O_EM, '*').replace(_C_EM, '*'))


def _esc_math_dollar(body, display=False):
    """数学体里的字面 `$` 转义为 `\\$`——防与 md 定界符连缀。

    H0 有 `\\($\\ell\\)`（币值写在公式里，formal-belief／dutch-book 判例）与
    `\\(n \\cdot $10{,}000\\)`（body 内部币值，rationality 判例），直接包成
    `$…$` 会产出 `$$…$`，右逆无法分辨哪两个美元是定界符。`\\$` 在 TeX 里本就
    渲染为 `$`，语义不变。
    display=True（`\\[…\\]` 体）只转义首尾：体内的 `$…$` 是真嵌套数学
    （qm-consistent-histories 判例），转义会破坏渲染。"""
    if display:
        if body.startswith('$'):
            body = '\\' + body
        if body.endswith('$') and not body.endswith('\\$'):
            body = body[:-1] + '\\$'
        return body
    return re.sub(r'(?<!\\)\$', r'\\$', body)


BR_LINE_RE = re.compile(r'[ \t\r\n\f\v]*<br\s*/?>[ \t\r\n\f\v]*', re.I)
BR_KEEP_ZONE_RE = re.compile(
    r'<(?:table|ul|ol|dl|pre)\b.*?</(?:table|ul|ol|dl|pre)>', re.S | re.I)
BR_MARK = '\x00BRL\x00'  # 引块内 <br> 行标记：非空白非标签，行内转换全程透明


def _split_br_lines(inner):
    """引块内 <br> 行结构 → 行标记（诗节/逻辑图式逐行，2026-11-13 审计
    实证 abduction 两处三行图式被并行成单行）；标记由 blockquote 分支在
    渲染后还原为换行，紧贴成行、不引入段间空行。表格/列表/定义/代码
    区内 <br> 维持旧行为（转空格），不动容器结构。

    容器区间按**配平**取（2026-11-25，typelogical-grammar 判例）：旧式非
    贪婪 `</(?:table|ul|ol|dl|pre)>` 会在内层 `</table>` 早断，外层表剩余
    部分的 `<br/>`（rowspan 格的 `↑I↓E` 之类）被打成行标记，还原成换行后
    把表行撕成多行、右逆认不出表。"""
    out, last, pos = [], 0, 0
    while True:
        m = _KEEP_OPEN_RE.search(inner, pos)
        if not m:
            break
        tag = m.group(1).lower()
        stop = _container_end(inner, m.start(), tag)
        out.append(BR_LINE_RE.sub(BR_MARK, inner[last:m.start()]))
        out.append(inner[m.start():stop])
        last = pos = stop
    out.append(BR_LINE_RE.sub(BR_MARK, inner[last:]))
    return ''.join(out)


_KEEP_OPEN_RE = re.compile(r'<(table|ul|ol|dl|pre)\b', re.I)


def _container_end(inner, start, tag):
    """容器 `<tag>` 的收口下标（含 `</tag>`；未闭合则到串尾）。"""
    depth = 0
    pat = re.compile(r'<(/?)%s\b' % re.escape(tag), re.I)
    for m in pat.finditer(inner, start):
        depth += -1 if m.group(1) else 1
        if depth == 0:
            close = re.compile(r'</%s\s*>' % re.escape(tag), re.I).search(inner, m.start())
            return close.end() if close else m.end()
    return len(inner)


_SUPSUB_OPEN_RE = re.compile(r'<span\s+class="supsub"\s*>', re.I)
_LOWER_OPEN_RE = re.compile(r'<span\s+class="lower"\s*>', re.I)


def _match_span_end(s, start):
    """`start` 处（`<span…>` 之后）的配平 `</span>` 结束下标。"""
    depth = 1
    for m in re.finditer(r'<span\b[^>]*>|</span\s*>', s[start:], re.I):
        depth += -1 if m.group(0).startswith("</") else 1
        if depth == 0:
            return start + m.start(), start + m.end()
    return None, None


def _rewrite_supsub(s):
    """剥掉 `<span class="supsub">` / `<span class="lower">` 包装，只留内容。

    SEP 用这对 span 表达「上次标＋下标」的**纯样式**（`a`ₙ`1`、ℵ`0` 族；全库
    180 处／5 件），可见文字就是内容本身，无上标字形。旧实现靠通用剥标签在
    流程末尾去掉，此时相邻 `<em>` 已各自转成 `*…*`，产出 `*a**n*1` 这种**相邻
    星号**：markdown 强调配对歧义，右逆把 `**` 当 strong 跨段配对，行内强调与
    逗号被吞（typelogical-grammar 判例：`capacity of **LG**,` 前冒出未闭合
    `<strong>`，B3.2 判 gap）。

    提前剥壳后，相邻 `<em>` 回到既有「相邻强调合并」判据（`<em>a</em><em>b</em>`
    → `*ab*`），得到 `*an*1`：文字不变、无歧义；标记形差（合并斜体 vs 两个
    斜体）由池补丁偿还。**不**转 `^{}／_{}` 或 Unicode 字形——那会给纯样式
    增加可见字符，与 H0 文字流不等。
    """
    out, pos = s, 0
    while True:
        m = _SUPSUB_OPEN_RE.search(out, pos)
        if not m:
            return out
        close_start, close_end = _match_span_end(out, m.end())
        if close_start is None:
            return out
        inner = out[m.end():close_start]
        rep = re.sub(r'<span\s+class="lower"\s*>|</span\s*>', '', inner,
                     flags=re.I)
        out = out[:m.start()] + rep + out[close_end:]
        pos = m.start() + len(rep)


def inline_to_md(html, slug=None):
    """行内 HTML → Markdown 文本。数学与 sub/sup 占位保护后原样还原。"""
    if not html:
        return ''
    s = re.sub(r'<!--.*?-->', '', html, flags=re.S)
    s = _rewrite_supsub(s)
    def _noteref(m):
        ref = re.sub('^note-', '', m.group('ref'))
        return '[^note-%s]' % ref
    s = NOTE_REF_RE.sub(_noteref, s)
    # 嵌套表占位（消毒后原样 HTML 透传，2026-11-14 裁定）：书目列表项等
    # 行内语境嵌着真表时不得被标签剥壳丢弃；表格语境由 table_to_md 先行
    s, tstore = _stash_inline_tables(s, slug)
    # 用户 2026-10-27 指令：禁止 HTML 标签，保持洁净——sub/sup 一律转纯文本；
    # 2026-10-28 裁定升级：有原生 Unicode 字形直接用原生字符，否则保持
    # 下标 _{x}、上标 ^{x} 记号（站点渲染层兜底），不再保留 <sub>/<sup> 标签
    # sub/sup 改平衡扫描、内层优先（specs/053 第五十七批）：旧 `(.*?)` 非贪婪
    # 不支持嵌套——H0 的 `<sub><em>R</em><sub><em>i</em></sub></sub>`（嵌套
    # 下标）在内层 `</sub>` 截断、结构破坏（information-entropy 判例；R 侧
    # `_replace_supsub` 第五十四批已对称改平衡扫描）。内层优先使不可映射的
    # 外层把内层保留为 `_{…}` 记号，两遍对称（第二遍 md 的嵌套记号经 R 的
    # 平衡扫描同样保留）。
    def _balanced_subsup(s, tag):
        mp = SUB_MAP if tag == 'sub' else SUP_MAP
        marker = '_{%s}' if tag == 'sub' else '^{%s}'
        op_re = re.compile(r'<%s\b[^>]*>' % tag, re.I)
        cl_re = re.compile(r'</%s\s*>' % tag, re.I)
        while True:
            cm = cl_re.search(s)
            if not cm:
                return s
            om = None
            for om in op_re.finditer(s, 0, cm.start()):
                pass
            if not om:
                return s
            inner = s[om.end():cm.start()]
            s = s[:om.start()] + _subsup_md(inner, mp, marker) + s[cm.end():]

    s = _balanced_subsup(s, 'sub')
    s = _balanced_subsup(s, 'sup')
    store = []
    out = []
    last = 0
    for start, end in iter_math_spans(s):
        out.append(s[last:start])
        span = s[start:end]
        # 护栏（D16）：真实公式不含原始 HTML 标签（源中真 < 一律写作 &lt;，
        # 裸 < 按浏览器语义即标签）。含标签的 \(…\) 是未配对定界符
        # （如 typelogical-grammar 的 40KB 吞段），按普通文本走标签管线。
        if TAGLIKE_RE.search(span):
            out.append(span)
        else:
            store.append(span)
            out.append('\x00%d\x00' % (len(store) - 1))
        last = end
    out.append(s[last:])
    s = ''.join(out)
    # 裸排显示环境（SEP `\begin{align}` 不套定界符，ADR-0049 决策 6）先暂存：
    # 其内容是 TeX 而非正文文字，若走下面的文本层转义会被双写反斜杠、星号
    # 也会被转义成 `\*`（epistemology-visual-thinking 判例：`\begin{align\*}`
    # 此后既不匹配 ENV_SPAN_RE、又整块失去数学语义）。收尾处补 `$$` 包裹。
    env_store = []

    def _envstash(m):
        env_store.append(m.group(0))
        return '\x14%d\x14' % (len(env_store) - 1)

    s = ENV_SPAN_RE.sub(_envstash, s)

    def _link(m):
        href = (m.group('href') or '').strip()
        text = m.group('t')
        if href.startswith('#') or href == 'index.html' or href.startswith('index.html#'):
            return text
        if href.startswith('notes.html#'):
            ref = re.sub('^note-', '', href.split('#')[1].split('&')[0])
            if not ref:
                # 上游断锚（`notes.html#` 空片段，ratnakirti 判例）：纯文字照录，
                # 不留空键 `[^note-]`（无定义、右逆也还原不出链接）
                return text
            # 文字型注释链（`note 6`／`footnote 14`，全库 56 条）：H0 可见文是
            # 词语，不是上标号。旧式一律换 `[^note-N]` 会把词语抹成 `[6]`，与
            # H0 文字不等（wilhelm-humboldt 书目 dl 配对失败、整块回落散文，
            # 2026-11-25）。此类保留 md 链：可见文原样，右逆还原同形 `<a>`
            # 内链；裸数字／`[3]` 形才是上标号，仍走上标标记。
            _plain = re.sub(r'<[^>]+>', '', text).strip()
            # 上标号形态：纯编号（`6`／`34.`／`[3]`）、补充材料的 `S1`
            # （`note-supp1` 锚文，logic-normative 判例），或**位于 `<sup>` 内**
            # （H0 的 `[<a>note 10</a>]` 括注，fundamentality／kant-hume-causality
            # 判例：可见文是 `[10]`，须还原成上标形）。这些仍走 `[^note-N]`
            # 标记，否则补注定义失去键、整条被丢，或上标变正文词语。
            _pre = s[max(0, m.start() - 24):m.start()]
            _in_sup = bool(re.search(r'<sup[^>]*>\s*\[?\s*$', _pre, re.I))
            # 上/下标 Unicode 字形先折回 ASCII 再判号形态：C 的上下标步先于
            # 链接步，数字锚文此刻可能已是 `¹⁵`（scientific-explanation-20th
            # 判例：`^{[}¹⁵{]}` 被当散文链，补注定义失去键、整条被丢）。
            # 锚内自带上标包裹（`<a><sup>[3]</sup></a>`，cognitive-disability
            # 判例）同样先剥 `^{}／_{}` 记号再判。
            _numish = _plain.replace('^{', '').replace('_{', '').replace('}', '')
            _numish = "".join(_SUPSUB_CHAR_REV.get(c, c) for c in _numish)
            if (_plain and not _in_sup
                    and not re.fullmatch(r'\[?\s*[A-Za-z]?\d+\.?\s*\]?',
                                         _numish)):
                return '[%s](notes.html#note-%s)' % (text, ref)
            return '[^note-%s]' % ref
        if slug and re.fullmatch(r'[A-Za-z0-9._%+-]+\.(?:png|jpe?g|gif|svg|webp|pdf)', href):
            # 点图放大链（<a href="X-large.gif"> 包 <img src="X.gif">）：本地化引用，
            # 否则大图资产成为无引用孤儿（2026-10-28 复核）
            return '[%s](../assets/%s/%s)' % (text, slug, href)
        if re.fullmatch(r'[a-zA-Z0-9][a-zA-Z0-9._-]*\.html', href) and slug:
            base = href[:-5]
            return '[%s](%s.%s.md)' % (text, slug, base)
        if href.startswith(('https://plato.stanford.edu/', 'http://plato.stanford.edu/')):
            m = re.search(r'/entries/([A-Za-z0-9][A-Za-z0-9_-]*)/?(?:#(.*))?$', href)
            if m:
                slug_link = m.group(1)
                if slug_link != 'assets':
                    slug_link = (slug_link.lower() if slug_link[:1].isupper()
                                 else slug_link)
                    letter = (slug_link[0].lower()
                              if slug_link[:1].isalpha() else '1')
                    anchor = '#' + m.group(2) if m.group(2) else ''
                    return '[%s](../%s/%s.md%s)' % (
                        text, letter, slug_link, anchor)
        if href.startswith(('http:', 'https:')):
            # URL 内**不平衡**圆括号（pufendorf 判例：`…dateiformat=1%27)`，
            # 全库 1 处）在 md 链接语法里会被提前闭合，余下的 `)` 变正文
            # （B3.2 文字流因此不等）。按 RFC 3986 百分号编码括号：URL 语义
            # 不变，右逆可逆（生成的 href 拼写与 H0 差异由池 m/u 补丁偿还）。
            # 平衡括号（`…_(1973)`，privacy 等 8 件）保持原形，不动。
            if href.count(')') != href.count('('):
                href = href.replace('(', '%28').replace(')', '%29')
            return '[%s](%s)' % (text, href)
        # SEP 相对条目链接（Related Entries 与正文表格常见）：上游以 /entries/
        # 平铺为基准，本地镜像为 <letter>/<slug>.md；缺字母目录（../logic-modal/）
        # 与大小写（../Langer/）在此一并归一。本地未收录的保留原链接，不制造
        # 指向不存在文件的路径（Related 段的缺失项由 _fix_related_links 统一
        # 按 ADR-0122 写本地路径，只统计不回退外链）。
        rel = re.match(r'^\.\./([A-Za-z0-9][A-Za-z0-9_-]*)/?(#.*)?$', href)
        if rel:
            slug_link = rel.group(1)
            if slug_link == 'assets':
                return text
            slug_link = (slug_link.lower() if slug_link[:1].isupper()
                         else slug_link)
            letter = (slug_link[0].lower()
                      if slug_link[:1].isalpha() else '1')
            return '[%s](../%s/%s.md%s)' % (
                text, letter, slug_link, rel.group(2) or '')
        return text

    s = re.sub(r'<a\b[^>]*href="(?P<href>[^"]*)"[^>]*>(?P<t>.*?)</a>',
               _link, s, flags=re.S | re.I)
    # 2026-11-21 强调转换重构：旧四条正则（em/i 邻接转义两条、em/i、strong、
    # b 降级）各限单层，嵌套整块失配后外层被兜底剥壳静默丢失；邻接转义两条
    # （`</em>*` 与 `*<em>`）也由结构化扫描＋文本层统一转义取代。见
    # _emph_tags_to_md。code 先转反引号，其内容豁免星/美元转义。
    s = re.sub(r'<code>([^<]*)</code>', r'`\1`', s, flags=re.S | re.I)
    s = _mark_math_in_emph(s)
    s = _emph_tags_to_md(s)
    cstore = []

    def _cstash(m):
        cstore.append(m.group(0))
        return '\x07%d\x07' % (len(cstore) - 1)

    s = re.sub(r'`[^`]*`', _cstash, s)

    def _esc_lit(m):
        seg = m.group(0)
        if seg.startswith('<'):
            return seg
        # H0 文本层的字面 `\`/`*`/`$`（所有标签之外）逐字转义；定界星此时
        # 还是占位符不受影响。md 的定界星 ↔ H0 强调标签、md 的 `\\`/`\*`/
        # `\$` ↔ H0 字面字符，两侧单射——R 侧占位还原字面后，B3.1（C 对它们
        # 再转义）与 B3.2（与 H0 逐字符一致）同时成立。
        # 反斜杠必须双写：正文层孤立 `\` 后接 `$`/`*` 时会被 markdown 读成
        # 转义（H0 `\(C\in X\)\\\(\{P\}\)` 的中间那个 `\`，questions 判例）。
        seg = seg.replace('\\', '\\\\')
        seg = re.sub(r'\*', r'\\*', seg)
        return re.sub(r'\$', r'\\$', seg)

    s = re.sub(r'<[^>]+>|[^<]+', _esc_lit, s)
    for _ck, _cv in enumerate(cstore):
        s = s.replace('\x07%d\x07' % _ck, _cv)
    # 定界占位符 → 真星（必须在文本层转义之后）
    s = _emph_md_finish(s)
    s = re.sub(r'<br\s*/?>', ' ', s, flags=re.I)
    s = re.sub(r'</?span[^>]*>', '', s, flags=re.I)

    def _img(m):
        tag = m.group(0)
        sm = re.search(r'\ssrc="([^"]*)"', tag)
        if not sm:
            return ''
        src = unescape(sm.group(1)).strip()
        am = re.search(r'\salt="([^"]*)"', tag)
        alt = unescape(am.group(1)) if am else ''
        # ADR-0008 上游同名本地化 + ADR-0010 相对引用 ../assets/<slug>/（md 在
        # <letter>/ 子目录）；旧实现一律剥除 <img>，正文图片全部失联（D15）
        if slug and re.fullmatch(r'[A-Za-z0-9._%+-]+', src):
            return '![%s](../assets/%s/%s)' % (alt, slug, src)
        if src.startswith(('http://', 'https://')):
            return '![%s](%s)' % (alt, src)
        return ''

    s = re.sub(r'<img[^>]*>', _img, s, flags=re.I)
    s = re.sub(r'<[^>]+>', '', s)
    s = unescape(s)
    s = re.sub(r'[ \t\r\n\f\v]+', ' ', s).strip()
    # 073-A2.3c：真标签已在上一步剥除，此处的 <…> 均来自上游实体（字面尖括号）
    s = _escape_literal_tags(s)
    for idx, val in enumerate(store):
        # 恢复的数学内容：实体解码 + 定界符统一为 LaTeX（$…$ / $$…$$）；
        # sub/sup 已在占位前转纯文本。内部空白折叠为单空格（LaTeX 语义
        # 不依赖空白；保留源换行会让 md 行内 $ 计数失衡），其余字符原样
        v = re.sub(r'[ \t\r\n\f\v]+', ' ', unescape(val)).strip()
        # 行内数学体里的字面 `$`（币值 `\(n \cdot $10{,}000\)`，rationality
        # 判例；边缘 `\($\ell\)`，formal-belief 判例）一律转义 `\$`——否则与
        # md 定界符连缀成 `$$`/`$..$`，右逆无法分辨美元归属。TeX 语义不变。
        # 显示体（`\[…\]`）内 `$…$` 是真嵌套数学（qm-consistent-histories
        # 判例），只转义边缘、不碰内部。
        if v.startswith('\\(') and v.endswith('\\)'):
            body = _esc_math_dollar(expand_macros(v[2:-2]))
            if not body.strip():
                # 空公式 `\(\)`（propositional-function 判例）：不产 `$$`；但也不能丢——
                # H0 原文确有此定界符，丢了 B3.2 文字流不等（全库仅 1 处），
                # 原样保留字面形态，装配侧按文本透传。
                v = r'\(\)'
            else:
                # ADR-0049 转换层并入：孤立希腊字母行内片段转文字（变量斜体）；
                # C 类嫌疑与 B 类（派生形/复合式）保持公式
                m = re.fullmatch(r'\\([A-Za-z]+)', body)
                if (m and m.group(1) in GREEK_UNI
                        and m.group(1) not in GREEK_C_DEFER):
                    ch = GREEK_UNI[m.group(1)]
                    key = '\x00%d\x00' % idx
                    p = s.find(key)
                    prev_c = s[p - 1:p] if p > 0 else ''
                    after = s[p + len(key):p + len(key) + 1]
                    # 斜体内（`_mark_math_in_emph` 标记）或斜体边界外零空白紧贴
                    # 定界星：一律出公式形——包星会与外层 `*…*` 误配
                    # （`*…*φ*…*`），裸字符则丢公式身份（右逆还原不出 `\(\omega\)`）；
                    # `*…\(\phi\)…*` 与 H0 逐字符一致（self-reference／logic-epistemic
                    # 判例）
                    if ('\x15%d\x15' % idx) in s or prev_c == '*' or after == '*':
                        v = '\\(' + '\\' + m.group(1) + '\\)'
                    else:
                        v = '*' + ch + '*'
                else:
                    v = '$' + body + '$'
        elif v.startswith('\\[') and v.endswith('\\]'):
            v = '$$' + _esc_math_dollar(expand_macros(v[2:-2]), display=True) + '$$'
        s = s.replace('\x00%d\x00' % idx, v)
        s = s.replace('\x15%d\x15' % idx, v)
    # 裸排显示环境还原：补 `$$` 包裹（防 markdown 吃 `\\` 行分隔，ADR-0049
    # 决策 6）。内部空白折叠为单空格——保持“公式单行”不变量，否则块切分
    # 会把多行 `$$…$$` 拆开，右逆无法整段占位（specs/032 F1）。
    for idx, val in enumerate(env_store):
        v = re.sub(r'[ \t\r\n\f\v]+', ' ', unescape(val)).strip()
        s = s.replace('\x14%d\x14' % idx, '$$' + expand_macros(v) + '$$')
    # 二次清扫（2026-11-25，logic-intensional 判例）：裸排环境内容里可能有行内
    # 公式占位（`\mbox{for every \(f\)-variant …}`）。占位先于环境入库，环境
    # 还原在其后，首轮替换已过 → 不补扫就把 NUL 哨兵泄漏进 md（12 处）。
    # 这里的残留只可能在显示环境内。行内 `\(…\)` **保持字面 `\(…\)`**（2026-11-26，
    # logic-intensional 判例）：H0 环境体内的 `\(` 是公式原文的一部分（全库 21
    # 件 84 处），旧式转 `$…$` 与 H0 文字流不等；显示体 `[…]` 分支不变（其体
    # 在 MATH_RE 层整段占位、内嵌 `\(…\)` 本就未拆）。
    for idx, val in enumerate(store):
        key = '\x00%d\x00' % idx
        if key not in s:
            continue
        v = re.sub(r'[ \t\r\n\f\v]+', ' ', unescape(val)).strip()
        if v.startswith('\\(') and v.endswith('\\)'):
            body = _esc_math_dollar(expand_macros(v[2:-2]))
            v = ('\\(' + body + '\\)') if body.strip() else r'\(\)'
        elif v.startswith('\\[') and v.endswith('\\]'):
            v = '$$' + _esc_math_dollar(expand_macros(v[2:-2]), display=True) + '$$'
        s = s.replace(key, v)
    s = wrap_naked_envs(s)
    for idx, val in enumerate(tstore):
        # 嵌套表段原样还原：不解码、不归一（HTML 段不参与 markdown 处理）
        s = s.replace('\x00T%d\x00' % idx, val)
    return normalize_prooftree(s)


TABLE_OPEN_RE = re.compile(r'<table[\s>]', re.I)


def _split_tables(html):
    """按配平的 <table>…</table> 切分 → [(is_table, chunk)]。

    非贪婪正则会被内层 </table> 截断，故逐个开标签走 _find_close 配平；
    外层表已吞掉的内层开标签由 pos 守卫跳过。"""
    segs = []
    pos = 0
    for m in TABLE_OPEN_RE.finditer(html):
        if m.start() < pos:
            continue
        end = _find_close(html, 'table', m.end())
        segs.append((False, html[pos:m.start()]))
        segs.append((True, html[m.start():end]))
        pos = end
    tail = html[pos:]
    if tail:
        segs.append((False, tail))
    return segs


def _sanitize_table_html(seg, slug):
    r"""嵌套表消毒（2026-11-14 裁定：原样 HTML 透传，取代「（嵌套表：…）」
    降级文本）。markdown 管道表的单元格容纳不了子表结构，降级即丢结构，
    且中文注记与转义管道以原文形态混入英文镜像（020 移交缺陷 16 件/128 处，
    实为公式盒布局表——分数横线、∑ 布局、推理规则盒）。站点对平衡的 table
    标签白名单放行（.vitepress/math-plugin.mjs computeSafeTags），公式盒照
    上游形态渲染；实体不解码、空白不归一（HTML 段不参与 markdown 处理）。
    消毒四步：font 剥壳保内容（站点白名单无 font，残留会被转义成字面文本）；
    \(\)/\[\] 定界符转 $/$$（与全库行内约定一致，lookbehind 防 \\( 误伤）；
    裸文件名 <img> 重写为 ../assets/<slug>/（否则镜像页相对解析断链）；
    | 全转 &#124; 实体——外层 md 表行按字面 | 切列，HTML 段内的公式竖线
    必须屏蔽，实体由浏览器解码后 MathJax/文本所见与源一致。"""
    seg = re.sub(r'</?font\b[^>]*>', '', seg, flags=re.I)
    seg = re.sub(r'(?<!\\)\\\(', '$', seg)
    seg = re.sub(r'(?<!\\)\\\)', '$', seg)
    seg = re.sub(r'(?<!\\)\\\[', '$$', seg)
    seg = re.sub(r'(?<!\\)\\\]', '$$', seg)
    if slug:
        seg = re.sub(r'(<img\b[^>]*\ssrc=")([A-Za-z0-9._%+-]+)(")',
                     lambda m: '%s../assets/%s/%s%s' % (
                         m.group(1), slug, m.group(2), m.group(3)),
                     seg, flags=re.I)
    seg = seg.replace('|', '&#124;')
    # 反斜杠紧邻 `<`（源文 \ 算子贴标签）：md 渲染层把 \< 当转义，吞反斜杠
    # 且让标签闭合变孤儿（Vue 编译失败）；翻倍转义保字面反斜杠，幂等
    seg = re.sub(r'(?<!\\)\\<', lambda m: '\\\\<', seg)
    # 裸 `*` 转实体：透传段与真标签之间的文本 `*` 会被 markdown 强调规则跨
    # 标签配对成 <em>（nonwellfounded 树图 * 节点实证，2026-11-14 构建红），
    # 制造横跨真标签的非法嵌套；实体形态不参与配对，渲染所见不变
    seg = seg.replace('*', '&#42;')
    # HTML 段压成单行：md 管道表一行一条，段内换行会把外层表行打断；
    # HTML 语义不依赖空白（无 <pre>），实体保持原样
    return re.sub(r'[ \t\r\n\f\v]+', ' ', seg).strip()


def _stash_inline_tables(s, slug):
    """行内语境的嵌套表整体占位 → (新文本, [消毒后 HTML])。

    表格语境的占位在 table_to_md 行解析前先行（防非贪婪 td 匹配截断）；
    此处兜底其余行内语境（书目列表项、题注等）。无表时原串返回零改动。"""
    tstore = []
    parts = _split_tables(s)
    if not any(t for t, _ in parts):
        return s, tstore
    chunks = []
    for is_t, chunk in parts:
        if is_t:
            tstore.append(_sanitize_table_html(chunk, slug))
            chunks.append('\x00T%d\x00' % (len(tstore) - 1))
        else:
            chunks.append(chunk)
    return ''.join(chunks), tstore


def table_to_md(inner, slug):
    # 容错剥壳：列表项/定义项路径传入的是含外层标签的完整表 HTML，
    # 行/列解析只认表内容；外层不剥，嵌套表占位会把整表吞成哨兵
    m0 = re.match(r'\s*<table[^>]*>', inner, re.I)
    if m0:
        cm0 = re.search(r'</table>\s*$', inner, re.I)
        inner = inner[m0.end():cm0.start()] if cm0 else inner[m0.end():]
    # 嵌套表先整体占位再做行/列解析，否则非贪婪 td 匹配被内层 </td> 截断，
    # 外层单元格内容丢失（2026-10-28 复核缺陷；占位在行解析前完成）
    inner, tstash = _stash_inline_tables(inner, slug)
    cap = ''
    cm = re.search(r'<caption[^>]*>(.*?)</caption>', inner, re.S | re.I)
    if cm:
        # 表题（caption）是表格语义的一部分，丢弃即丢其中的公式/文字
        # （epistemic-game 表题 \(\lambda_A(a_1)\)，2026-10-28 复核）
        cap = inline_to_md(cm.group(1), slug)
        inner = inner[:cm.start()] + inner[cm.end():]
    rows = []
    for rm in re.finditer(r'<tr[^>]*>(.*?)</tr>', inner, re.S | re.I):
        row = rm.group(1)
        # 单元格按**开标签序**切（shared-agency 判例：末格 `<td><sub>Yes</sub>
        # &#9586;<sup>No</sup></tr>` 省 `</td>`，硬要闭标签则整格文字丢失）
        opens = list(re.finditer(r'<t[dh][^>]*>', row, re.I))
        cells = []
        for k2, om in enumerate(opens):
            end = opens[k2 + 1].start() if k2 + 1 < len(opens) else len(row)
            chunk = row[om.end():end]
            chunk = re.sub(r'</t[dh]>\s*$', '', chunk, flags=re.I)
            cells.append(_cell(chunk, slug))
        if cells:
            rows.append(cells)
    if not rows:
        return cap
    width = max(len(r) for r in rows)
    rows = [r + [' '] * (width - len(r)) for r in rows]
    out = ['| ' + ' | '.join(r) + ' |' for r in rows]
    out.insert(1, '|' + ' --- |' * width)
    table = '\n'.join(out)
    for i, v in enumerate(tstash):
        # 单元格里嵌的原表 HTML 原样是多行（H0 折行），md 表行不能带换行——
        # 带换行会把一行拆成多行、右逆认不出表（typelogical-grammar 判例：
        # rowspan 格内的嵌套表让后续行变散段、页内整表退回字面管道）。
        # 压成空格只动空白，可见文字不变；换行差异由池补丁（m/u）偿还。
        table = table.replace('\x00T%d\x00' % i, re.sub(r"[ \t]*\n\s*", " ", v))
    return ('*%s*\n\n' % cap + table) if cap else table


def _cell(cell_html, slug):
    t = inline_to_md(cell_html, slug)
    # 格内 `<br/>` 折行压成空格：md 表行不能带换行，否则一行拆多行、右逆认
    # 不出表（同 table_to_md 内嵌表注；空白差异由池补丁偿还）
    t = re.sub(r"[ \t]*\n\s*", " ", t)
    # 表格竖线转义只作用于数学之外；数学内容里的 | 若被转成 \| 会改语义
    # （LaTeX \| = ‖），故数学段内的 | 用 &#124; 实体保真（渲染时还原为 |）
    # 转义感知（C 侧字面美元写作 `\$`，不得与真数学定界符配对）
    parts = re.split(r'(\$\$.*?\$\$|(?<!\\)\$(?:\\.|[^$\\])*\$)', t, flags=re.S)
    out = []
    for i, p in enumerate(parts):
        if i % 2:  # 数学段
            out.append(p.replace('|', '&#124;'))
        else:
            out.append(p.replace('|', '\\|'))
    t = ''.join(out)
    return t or ' '


def list_to_md(inner, ordered, slug, indent=0):
    out = []
    pad = ' ' * indent
    items = re.split(r'<li[^>]*>', inner, flags=re.I)[1:]
    for it in items:
        it = re.sub(r'</li>\s*$', '', it.strip(), flags=re.I)
        sub = ''
        sm = re.search(r'(<ul[^>]*>.*</ul>|<ol[^>]*>.*</ol>)\s*$', it, re.S | re.I)
        if sm:
            sub_html = sm.group(1)
            it = it[:sm.start()]
            sub_o = sub_html.lower().startswith('<ol')
            sub = '\n' + list_to_md(re.sub(r'(?:(?:^<(?:ul|ol)[^>]*>)|(?:</(?:ul|ol)>\s*$))', '', sub_html,
                                           count=1, flags=re.I),
                                    sub_o, slug, indent + 2)
        # 有序列表统一 `1. `（MD029 one_or_ordered：列表被段落打断时递增编号违规；
        # 与 Rust normalize 同规则，073-A2.3c 判例）
        marker = '1. ' if ordered else '- '
        segs = _split_tables(it)
        if not any(t for t, _ in segs):
            out.append(('%s%s%s' % (pad, marker, inline_to_md(it, slug))) + sub)
            continue
        # 列表项内嵌真表（020 移交缺陷：logic-dialogical 等 10 件 41 表曾被
        # 行内剥壳降为裸文本）：文本行 + 内容列缩进的 md 表 + 续文本行；
        # 缩进对齐 CommonMark 列表项内容列（marker 宽度 + 基础缩进）
        content_pad = ' ' * (indent + len(marker))
        lines = []
        for is_t, chunk in segs:
            if is_t:
                tbl = table_to_md(chunk, slug)
                lines.append('')
                lines.extend(content_pad + ln for ln in tbl.split('\n'))
            else:
                t = inline_to_md(chunk, slug)
                if t:
                    if lines:
                        lines.append('')
                        lines.append(content_pad + t)
                    else:
                        lines.append(pad + marker + t)
        out.append('\n'.join(lines) + sub)
    return '\n'.join(out)


def figure_to_md(inner, slug):
    out = []
    fl = re.search(r'<span class="figlabel">(.*?)</span>', inner, re.S | re.I)
    cap = inline_to_md(fl.group(1), slug) if fl else ''
    labels = []
    if fl:
        # 2026-11-14 全量回归（缺陷三）：图注 span 旧式被摘出到块首另行成行，
        # 而原 <p> 里的同一段文字仍留在正文，致图注成对重复（*Figure 3.* 与
        # 其后正文里的 Figure 3.；198 词条 903 处）。改为就地转斜体，按源序
        # 只出现一次；块未保留 span 时下面兜底仍补图注行。
        # 2026-11-21：注入的定界星不能走后面的 inline_to_md（文本层全转义会
        # 把它写成 `\*Figure 1:\*` 字面星，B3.2 逐字比对失败，action-perception
        # 等 204 件判例）——先占位、渲染后还原为真定界星。
        def _lab(m):
            labels.append(inline_to_md(m.group(1), slug))
            return '\x17%d\x17' % (len(labels) - 1)

        inner = re.sub(r'<span class="figlabel">(.*?)</span>', _lab, inner,
                       flags=re.S | re.I)
    # 图注与其余内容不再丢弃（2026-10-27 数学保真裁定：SEP 常把表格、公式
    # 段落整个包进 <div class="figure">）；图片统一由 inline_to_md 接线
    # （2026-10-28 D15：不再单独挑首图、不再剥除其余 <img>）
    sub = Ctx(slug)
    render_blocks(extract_blocks_raw(inner), sub)
    body = '\n'.join(sub.out).strip()
    for i, lab in enumerate(labels):
        body = body.replace('\x17%d\x17' % i, '*%s*' % lab)
    if cap and cap not in body:
        out.append('*%s*' % cap)
    if body:
        out.append(body)
    return '\n\n'.join(out)


# ------------------------------------------------------------ block loop ----

class Ctx:
    def __init__(self, slug):
        self.slug = slug
        self.out = []
        self.in_bib = False
        self.bib_lvl = 0
        self.bib_section = ''
        self.bib_entries = []

    def emit(self, *lines):
        self.out.extend(lines)


def _escape_leading_hash(text):
    """块级文本行首结构义转义：字面 `#`（标题）与 `N.`（有序列表）。

    上游偶见作者在例句/段落起句处打字面 `#`（`<dd># Absolument! …`，
    亦有紧贴无空格的 `#Absolument`），原样落行首会被渲染为标题——md
    语义失真。文字照录不变（ADR-0062），仅转义结构义；仅处理行首。
    标题分支（h1–h6 emit）不经此处，不受影响。

    同理 H0 有 `<p>\n1. (Quantity) According…` 这类**字面编号段落**
    （全库 224 处/35 件，alyngton／kilvington 判例）：落行首会被 markdown 当
    有序列表，右逆发 `<ol>` 丢掉数字、文字层不等。转义点为 `N\\.`，右逆按
    字面 `N.` 还原并发 `<p>`。"""
    if text.startswith('#'):
        return '\\' + text
    if re.match(r'^[-+] ', text):
        # 行首列表标记形（berkeley 判例：H0 引块首行 `+ Mind is a congeries…`）：
        # 不转义则被当无序列表，符号丢失且体例失真
        return '\\' + text
    # 仅当点号后有空白/行尾才构成有序列表标记（specs/053 第五十三批，
    # possibilism-actualism 判例）：`1.\*` 的点后紧跟反斜杠，本不会渲染成
    # 列表，旧式无 lookahead 一律转义 → R 侧还原成 `1.` 后与 md0 的
    # `1\.` 不等
    return re.sub(r'^(\d+)\.(?=\s|$)', r'\1\\.', text)


def _drop_duplicate_h1(md):
    """统一题名源（specs/039 P5 尾）：旧模板条目正文自带与题名同文的 <h1>
    （figure 先于 h1，`startswith('# ')` 守卫漏判）→ 前置题名后成双重标题。
    围栏外存在多条**同文** H1 时保留首条、删其余（含其相邻一空行）；
    异文不动（禁静默丢文，重转 diff 复核兜底）。"""
    lines = md.split('\n')
    fence, h1_idx, h1_texts = False, [], []
    for i, ln in enumerate(lines):
        if ln.strip().startswith('```'):
            fence = not fence
            continue
        if not fence and ln.startswith('# '):
            h1_idx.append(i)
            h1_texts.append(ln[2:].strip())
    if len(h1_idx) > 1 and len(set(h1_texts)) == 1:
        drop = set(h1_idx[1:])
        for i in h1_idx[1:]:
            if i + 1 < len(lines) and lines[i + 1] == '':
                drop.add(i + 1)
            elif i - 1 >= 0 and lines[i - 1] == '' and (i - 1) not in h1_idx:
                drop.add(i - 1)
        md = '\n'.join(ln for i, ln in enumerate(lines) if i not in drop)
    return md


def _close_dl_optional_end(inner):
    """补齐 `<dl>` 内可省略的结束标签（HTML5 允许 `<dt>`／`<dd>` 省 `</dt>`
    `</dd>`；SEP 大量这样写）。

    旧匹配式硬要 `</dt>`／`</dd>`：未闭合 `<dt>` 的文字落进 `dt/dd` 间隙被
    `_emit_gap` 按“含结构标签不碰”跳过（anaphora `(1)` 判例），未闭合
    `<dd>` 的整段文字不入 md（criminal-law “We control \\(X\\) if …” 判例）。
    只补本级、内容中不再含 dl 结构标签者；嵌套 dl 原样留给既有间隙逻辑
    （al-khunaji 判例行为不变）。

    dt：内容到下一个 `<dd>`／`</dl>`／末尾；dd：内容到 `</dl>`／末尾。
    """
    inner = re.sub(
        r'<dt([^>]*)>((?:(?!</?(?:dt|dd)\b).)*?)(?=<dd\b|</dl>|\Z)',
        r'<dt\1>\2</dt>', inner, flags=re.S | re.I)
    inner = re.sub(
        r'<dd([^>]*)>((?:(?!</?(?:dt|dd)\b).)*?)(?=</dl>|\Z)',
        r'<dd\1>\2</dd>', inner, flags=re.S | re.I)
    return inner


def render_blocks(blocks, ctx, bib_container=False):
    """块渲染。`bib_container=True`：正在渲染书目 div 内部（容器边界即书目边界）。"""
    for b in blocks:
        t, inner = b['type'], b['inner']
        if t == 'h1':
            ctx.emit('# ' + inline_to_md(inner, ctx.slug))
        elif t in ('h2', 'h3', 'h4', 'h5', 'h6'):
            text = inline_to_md(inner, ctx.slug)
            hashes = '#' * {'h2': 2, 'h3': 3, 'h4': 4, 'h5': 5, 'h6': 6}[t]
            if re.fullmatch(r'(?:references|bibliography)', text, re.I):
                ctx.in_bib = True
                ctx.bib_lvl = {'h2': 2, 'h3': 3, 'h4': 4, 'h5': 5, 'h6': 6}[t]
                ctx.emit('', '%s References（引用注释）' % hashes, '',
                         '> 原文参考文献已转为脚注引用：文内“作者-年份”引用组后附 [^key] 标记，'
                         '完整条目见本文末脚注定义。')
            else:
                # 文献节后的任何同级/更高级标题都终止文献节
                # （演示轮 2 复核：in_bib 永不复位曾吞掉致谢/相关词条等尾段）。
                # 例外（2026-11-25，baudrillard 判例）：书目 div 内部再出现 h2 分节
                # （Bibliography→Primary→Secondary，全库 4 件）时，容器边界才是
                # 书目边界——按标题层级终止会把子分节甩到书目区外、装配顺序错位。
                if not (ctx.in_bib and (bib_container
                                        or {'h2': 2, 'h3': 3, 'h4': 4, 'h5': 5, 'h6': 6}[t] > ctx.bib_lvl)):
                    ctx.in_bib = False
                elif ctx.in_bib:
                    # 2026-11-15：文献节内小节标题是「某氏著作」分组的唯一线索——
                    # 该组条目常只写年份（`1913, “On the constitution…”`），无姓可扫，
                    # 旧式整条丢弃（bohr-correspondence 整节「Works by Bohr」蒸发，
                    # 全库 176 词条 2867 条此类条目）。标题随条目一并传入建键。
                    ctx.bib_section = text
                ctx.emit('', '%s %s' % (hashes, text))
        elif t == 'pubinfo':
            text = inline_to_md(inner, ctx.slug)
            if text:
                ctx.emit('*%s*' % text)
        elif t == 'preamble':
            # div#preamble 内是正文引言段落（演示轮 2 复核：v2 曾整段丢弃）
            render_blocks(extract_blocks_raw(inner), ctx)
        elif t == 'p':
            text = inline_to_md(inner, ctx.slug)
            if not text:
                continue
            if ctx.in_bib:
                # 书目区散文段与 li/dl 条目不同流：条目收口是脚注定义（R 再重排
                # 成 ul），而 `<p>` 是散文——折进定义会失去段落身份，且无年份者
                # 落到 `-nd` 伪键（首词当作者，leibniz-exoteric 的键成了
                # `note-nd`），被 R 的 note- 前缀排除、账的 pd 也定位不到，装配
                # 时整段消失（h0_extra 骨干，33 件）。
                # 无四位年份＝不可能是可引用条目 → 直接落段（文字照录）；
                # 含年份者维持定义流（可能被正文引用，键语义照旧）。
                # 引导句例外（specs/053 第五十一批，logic-propositional 判例）：
                # 以冒号收尾的散文段是「… 列举如下：」式导语，全库 24 件 31 段，
                # 后面必跟 ul/ol/table；含年份（多为句中引用如 “Quine 1982”）时
                # 旧规则把它建成伪条目（键 `among-1982`），页面文字随之错位。
                # 落段后必须同步刷账（`article_ledger.py --slugs`）——账的 bib_seq
                # 在 `pd`（定义项）与 `p`（散文段）之间切换，账不刷则装配错位
                # （第五十批修 B 首轮 22 件 gap 即此因）。
                if text.rstrip().endswith((':', '：')):
                    ctx.emit('', _escape_leading_hash(text))
                elif re.fullmatch(r'\*\*[^*]+\*\*', text.strip()):
                    # 整段单一加粗短语＝书目区 dt 产物（年份分组标记 `**1940**`／
                    # `**1857–64**`）的回放形态：dt 分支发段不入账，若此处按含
                    # 年份入账，第二遍与第一遍键集不等（goodman／wilhelm-humboldt／
                    # wilhelm-wundt「多 dt 一 dd」判例，specs/053 第五十八批）。
                    ctx.emit('', _escape_leading_hash(text))
                elif re.search(r'\b(1[6-9]\d\d|20\d\d)\b', text):
                    ctx.bib_entries.append((text, ctx.bib_section))
                else:
                    ctx.emit('', _escape_leading_hash(text))
            else:
                ctx.emit('', _escape_leading_hash(text))
        elif t == 'blockquote':
            # 引文块内完整渲染（2026-10-27 数学保真裁定）：旧实现只挑 <p>，
            # 会丢引文中的裸展示公式（p 间 gap）与无 <p> 包装的列表项；
            # 2026-11-13 审计修正：<br> 行结构先拆为段落边界再切块
            sub = Ctx(ctx.slug)
            render_blocks(extract_blocks_raw(_split_br_lines(inner)), sub)
            body = '\n'.join(sub.out).strip().replace(BR_MARK, '\n')
            # 连续空行折叠为 1（specs/053 第五十三批）：HTML 无法编码空行游程
            # （`<p>` 段间与 `<br />` 行都是同一空白语义），md0 却会生成
            # 2 个以上空 `>`——R 侧 _blocks 只能还原 1 个，B3.1 恒红
            # （contractualism／law-limits／logic-informal 等 5 件判例）。
            # 归一在 C 侧一次做净：md 里引块内最多一个空 `>`。
            body = re.sub(r'\n{2,}', '\n\n', body)
            if body:
                ctx.emit('')
                for ln in body.split('\n'):
                    # 引块行首多余空格归一（specs/053 第五十三批）：HTML 侧
                    # 空白折叠，`<br /> **AOT…` 的行首空格在 md 里成
                    # `>  **…`（双空格），R 无法保留（再经 HTML 折叠即丢），
                    # B3.1 恒红（reasoning-automated 判例）。列表标记行除外
                    # ——`>   - sub` 的缩进是嵌套层级，不可动。
                    if (ln[:1] == ' ' and ln.strip()
                            and not re.match(r'\s*(?:[-*+]|\d+[.)])\s', ln)):
                        ln = ln.lstrip()
                    ctx.emit('> ' + ln if ln.strip() else '>')
        elif t == 'table':
            ctx.emit('', table_to_md(inner, ctx.slug))
        elif t == 'figure':
            ctx.emit('', figure_to_md(inner, ctx.slug))
        elif t in ('ul', 'ol'):
            items = re.split(r'<li[^>]*>', inner, flags=re.I)[1:]
            texts = []
            for it in items:
                it = re.sub(r'</li>\s*$', '', it.strip(), flags=re.I)
                it = re.sub(r'<ul[^>]*>.*</ul>|<ol[^>]*>.*</ol>', '', it, flags=re.S | re.I)
                texts.append(inline_to_md(it, ctx.slug))
            if ctx.in_bib:
                ctx.bib_entries.extend((t, ctx.bib_section) for t in texts if t)
            else:
                ctx.emit('', list_to_md(re.sub(r'(?:(?:^<(?:ul|ol)[^>]*>)|(?:</(?:ul|ol)>\s*$))', '', inner,
                                               count=1, flags=re.I),
                                        t == 'ol', ctx.slug))
        elif t == 'dl':
            inner = _close_dl_optional_end(inner)
            # specs/039 D2 → 023 卡（al-khunaji 判例，2026-11-17）：`<dd>` 内嵌套
            # `<dl>` 时，非贪婪匹配在内部 `</dd>` 处截断，外层 `<dd>` 的尾随 `<p>`
            # 段落落在 match 间隙里被静默丢弃（“In neither case …”“Avicenna used
            # both definitions …”）。间隙里若有成段文字则收编；间隙含 `dt/dd`
            # 开标签者不碰（防重复输出，结构畸形件仍交审计器逐件定案）。
            def _emit_gap(gap):
                if not gap.strip() or re.search(r'<(?:dt|dd)\b', gap, re.I):
                    return
                # 段边界按 <p> 保留（同一间隙里两段不得并成一段）
                for part in re.split(r'</?p\b[^>]*>', gap, flags=re.I):
                    gtxt = inline_to_md(
                        re.sub(r'</?(?:dl|dt|dd)\b[^>]*>', ' ', part, flags=re.I), ctx.slug)
                    gtxt = re.sub(r'\s+', ' ', gtxt).strip()
                    if not gtxt:
                        continue
                    if ctx.in_bib:
                        ctx.bib_entries.append((gtxt, ctx.bib_section))
                    else:
                        ctx.emit('', _escape_leading_hash(gtxt))

            pos = 0
            for dm in re.finditer(r'<dt[^>]*>(.*?)</dt>|<dd[^>]*>(.*?)</dd>',
                                  inner, re.S | re.I):
                _emit_gap(inner[pos:dm.start()])
                pos = dm.end()
                if dm.group(1) is not None:
                    # 2026-10-30：dt 内容首尾常带空格/内含星号，无条件 `**%s**`
                    # 会产生星内空格（永不渲染）或跨距配对——strip 后仅对无星内容加粗
                    dtext = inline_to_md(dm.group(1), ctx.slug).strip()
                    ctx.emit('', '**%s**' % dtext if dtext and '*' not in dtext else dtext)
                else:
                    # dd 内嵌真表（020 移交缺陷：situations-semantics 等 2 件
                    # 7 表曾被行内剥壳）：文本段与表段按序完整转出
                    segs = _split_tables(dm.group(2))
                    if not any(t for t, _ in segs):
                        txt = inline_to_md(dm.group(2), ctx.slug)
                        if txt:
                            # specs/053 第五十八批（addams-jane 判例）：书目区内
                            # <dl><dt>缩写</dt><dd>条目</dd> 的 dd 是文献条目本体，
                            # 旧式一律发散文段——第一遍不建键，R 重建后第二遍把
                            # 同段认成条目建键，B3.1 键集恒不等（22 件 bib-keys）。
                            # 含四位年份者入定义流（判据与 <p> 分支同）；无年份
                            # dd 是散文/版本信息，仍落段。dt 仍原位发段：dl 位形
                            # 属账（bib_dl），装配按账从定义行取 dd（同批账/装配
                            # 同改），文字流顺序由账复原，不靠 md 段序。
                            if ctx.in_bib and re.search(r'\b(1[6-9]\d\d|20\d\d)\b', txt):
                                ctx.bib_entries.append((txt, ctx.bib_section))
                            else:
                                ctx.emit('', _escape_leading_hash(txt))
                        continue
                    for is_t, chunk in segs:
                        if is_t:
                            ctx.emit('', table_to_md(chunk, ctx.slug))
                        else:
                            txt = inline_to_md(chunk, ctx.slug)
                            if txt:
                                if (ctx.in_bib
                                        and re.search(r'\b(1[6-9]\d\d|20\d\d)\b', txt)):
                                    ctx.bib_entries.append((txt, ctx.bib_section))
                                else:
                                    ctx.emit('', _escape_leading_hash(txt))
            _emit_gap(inner[pos:])
        elif t == 'pre':
            code = unescape(re.sub(r'<[^>]+>', '', inner))
            ctx.emit('', '```\n%s\n```' % code.strip('\n'))
        elif t == 'bib-container':
            # 容器内的 h2 Bibliography 自行置位 in_bib；容器内部所有标题都留在书目区
            # （书目 div 内多 h2 分节：baudrillard／aristotle-ethics 等 4 件）
            render_blocks(extract_blocks_raw(inner), ctx, bib_container=True)


# ------------------------------------------------------------ citations -----

SECTION_AUTHOR_RES = (
    re.compile(r'\b(?:Works|Writings|Publications|Books|Articles|Essays|Papers|Letters|'
               r'Translations|Opera|Nachlass)\s+(?:by|of)\s+(.+?)\s*$', re.I),
    re.compile(r"^(.+?)[’']s\s+(?:[A-Za-z]+\s+){0,2}(?:Works|Writings|Publications|Books|"
               r"Articles|Essays|Papers|Collected Works|Principal Works)$", re.I),
)


def _section_author(section):
    """「Works by Bohr」「Ruth Barcan Marcus’s Works」→ 姓氏（取末词）。"""
    for rx in SECTION_AUTHOR_RES:
        m = rx.search(section or '')
        if m:
            name = re.sub(r'<[^>]+>', '', m.group(1)).strip(' .')
            toks = [t for t in re.split(r'\s+', name) if t]
            if toks:
                return toks[-1].strip('.,')
    return ''


def build_cite_keys(entry_texts, fallback_author=None, section_free=True):
    """文献条目 → [{key, pats, text}]。key 取 首作者姓-年份[后缀]，冲突加序号。

    条目可为 str 或 (text, section)：section 为该条所在小节标题，
    年份起首的条目（`1913, “On the constitution…”`）靠它推断作者。
    section_free（specs/053 第五十批，默认开）：年份起首且无姓可扫的条目不再向
    小节标题或前条姓氏推断作者，一律用 fallback_author——使键名可由 md 确定性
    复算（无译稿，键名重排零风险）。构建期与求值期同一规则，B3.1 方能闭合。
    fallback_author（specs/039 I3 标定，sartre 判例）：主文献区条目以年份起首、
    无作者名，节首 prev_surnames 为空时旧式整条 continue——30 条文献（含其中
    公式）从产物消失。兜底键 `<fallback_author>-<year>` 只保定义行不生文内
    标记（pats 不匹配即未引用 def），文字保真优先于键名语义。
    """
    keys = []
    prev_surnames = []
    prev_section = None
    seen = {}
    for raw in entry_texts:
        if isinstance(raw, (tuple, list)):
            raw, section = raw[0], raw[1] or ''
        else:
            section = ''
        text = re.sub(r'\s+', ' ', raw or '').strip()
        if not text:
            continue
        # 书目 `dl` 条目 dt 缩写前缀（`[DSE] Addams, Jane. …`）：缩写不是作者名，
        # 年代与姓氏扫描一律用剥离形；定义行输出（k['text']）保留原形
        # （specs/053 第五十八批——不剥则首作者姓被扫成 "DSE"，键名 dse-1902）。
        _abbr = re.match(r'^\[[^\]]{1,16}\]\s*', text)
        scan = text[_abbr.end():] if _abbr and _abbr.end() < len(text) else text
        if section != prev_section:
            # section_free（第五十八批补修）：小节边界不清空继承链——续行的
            # 「同上作者」在扁平定义列表里跨节可读，第一遍若在此清空会向小节
            # 标题取作者（watsuji-tetsuro 的 "Work"、ibn-bajja 的 "Books"），
            # 与第二遍跨节继承不等，B3.1 恒红。
            if not section_free:
                prev_surnames = []
            prev_section = section
        continued = scan.startswith('–––') or scan.startswith('———')
        # 缩写表把「作者名」单独作 <li>，其后另起 <dl> 列各版本（Descartes,
        # René／Leibniz, G. W.）：这类裸姓名条目无年份、无内容。旧式整条
        # continue——建 -nd 键只得一行残名，但**丢弃会让 H0 的 li 在产物中
        # 缺席**（leibniz-ethics 两条，h0_extra 族）。改为照常建 -nd 键保留
        # 定义行：无年份即无 pats，不会挂文内标记，只保文字（2026-11-23）。
        # 年份后缀大小写都认（2026-11-13 审计：1992A/2004B 旧正则只认小写，
        # 被当无年份条目，键退化为 gethin-nd / cox-nd-2，键名与年份脱钩）
        ym = re.search(r'\b(1[6-9]\d\d|20\d\d)([a-eA-E]?)\b', scan)
        year, suffix = (ym.group(1), ym.group(2).lower()) if ym else (None, '')
        if continued:
            surnames = list(prev_surnames)
            if not surnames and section and not section_free:
                # 续行小节（「Works by X」）标题是唯一作者线索，与前一并分支同法
                sec = _section_author(section)
                if sec:
                    surnames = [sec]
            if not surnames and fallback_author:
                # specs/039 D1 → 023 卡（ibn-bajja/watsuji 判例，2026-11-17）：小节
                # 首条即续行（`———, 1976, …`）且节内无可继承姓氏时，旧式整节 continue
                # ——两节文献（含条目内公式）从产物蒸发（889/926 字母）。兜底键只保
                # 定义行不生文内标记，文字保真优先于键名语义。
                surnames = [fallback_author]
            if not surnames:
                # 既无继承姓、无节名、无兜底：只能跳过（罕见）
                continue
        else:
            # 无年份条目（如版本卷次引用）：作者名在条目头部，
            # 取前 120 字符做姓氏扫描——此类条目不得整条丢弃
            scan_to = ym.start() if ym else min(len(scan), 120)
            toks = re.findall(r"[A-ZÀ-ÿ][\wÀ-ÿ'’\-]*\.?", scan[:scan_to])
            surnames = [t.rstrip('.') for t in toks
                        if not re.fullmatch(r"[A-ZÀ-ÿ]\.?", t)
                        and t.rstrip('.').lower() not in ('and', 'the', 'in', 'on', 'eds',
                                                          'ed', 'review', 'of')]
            if not surnames:
                # 2026-11-15：年份起首条目（`1913, “On the constitution…”`）无姓可扫，
                # 小节标题「Works by X」「X’s Works」是唯一作者线索；旧式直接落到
                # prev_surnames，首条即整条丢弃（bohr 的「Works by Bohr」整节蒸发）。
                sec = '' if section_free else _section_author(section)
                if sec:
                    surnames = [sec]
            if not surnames and not section_free:
                surnames = list(prev_surnames)
            if not surnames and fallback_author:
                # specs/039 I3 标定（sartre 判例）：主文献区节首年份起首条目
                # （作者＝条目主体本人）无可继承姓氏，旧式整条 continue＝
                # 30 条文献蒸发。兜底键保定义行（pats 不匹配＝未引用 def）。
                surnames = [fallback_author]
            if not surnames:
                continue
        prev_surnames = surnames
        first = surnames[0]
        joined = ' '.join(surnames)
        acronym = ''.join(s[0] for s in surnames) if len(surnames) >= 2 else ''
        # 2026-11-14（023 审计）：撇号体例两面不一——书目写 O'Brien、正文写
        # O’Brien，旧式按书目原样建键与建匹配式，两者互不命中（redistribution
        # 因此出现直/弯双键，其一无定义成孤儿引注）。键名统一取弯撇号；
        # 匹配式两种形态都认（下方 APOS_CLASS）。
        APOS_CLASS = "['’ʼ]"
        first = re.sub(APOS_CLASS, '’', first)
        joined = re.sub(APOS_CLASS, '’', joined)
        acronym = re.sub(APOS_CLASS, '’', acronym)
        # 无年份条目用 -nd 键；不生成文内标记 pats，但定义行必须保留，
        # 否则整条文献（含其中公式）从产物消失
        base = ('%s-%s%s' % (first, year or 'nd', suffix)).lower()
        seen[base] = seen.get(base, 0) + 1
        key = base if seen[base] == 1 else '%s-%d' % (base, seen[base])
        pats = []
        if ym:
            for name in (joined, first, acronym):
                if name and len(name) >= 3:
                    # 2026-11-14 全量回归：SEP 正文通行「姓, 年份」带逗号式，
                    # 旧式 [^,;()\[\]] 卡死在逗号上，致 124 条词条 cite_markers=0
                    # （african-ethics 34 条定义零挂键、althusser 126 条等）。
                    # 改后只排除分号/圆括号/方括号：同组内多引证仍按分号隔离，
                    # 不会跨条误配。
                    # 2026-11-14 023 审计（action §7.3 实证）：姓名须右词边界——
                    # Clark 是 Clarke 的前缀子串，无边界时 (Clarke 2010; 2014)
                    # 幻挂 Clark, Philip 2010 的键。
                    # 撇号：键名已归一为弯撇号，匹配式放宽为 ['’ʼ] 三类。
                    name_pat = re.escape(name).replace('’', APOS_CLASS)
                    pats.append(re.compile(
                        r'\b' + name_pat + r'\b' +
                        r'[^;()\[\]]{0,60}?\b' +
                        re.escape(year) + re.escape(suffix) + r'\b'))
        # 2026-11-14 审计（epistemology-language-tibetan 等）：SEP 亦通行
        # 「姓 (年份)」式——姓名在圆括号之外，旧式只在括号内找姓名，整类永不
        # 命中（cite_markers=0 的 96 条中 55 条属此类，haecceitism 165 处、
        # decision-causal 114 处）。此类只在括号内容是年份／页码、且姓名紧贴
        # 括号左侧时挂键，免把正文里的裸年份误挂给附近提过的人。
        pre = []
        yearre = None
        if ym:
            yearre = re.compile(r'(?<![\d])' + re.escape(year) + re.escape(suffix) + r'\b')
            for name in (joined, first, acronym):
                if name and len(name) >= 3:
                    name_pat = re.escape(name).replace('’', APOS_CLASS)
                    pre.append(re.compile(r'\b' + name_pat + r"(?:’s|'s)?\s*$"))
        keys.append({'key': key, 'pats': pats, 'pre': pre, 'yearre': yearre,
                     'text': text})
    return keys


GROUP_RE = re.compile(r'\([^()]{0,300}?\)|(?<!\])\[[^()\[\]]{0,300}?\](?!\()')
# 「姓 (年份)」式：括号里只有年份与页码，才允许把键挂在括号后。
BARE_CITE_RE = re.compile(
    r'^\(\s*\d{4}[a-e]?(?:(?:\s*[,;]\s*\d{4}[a-e]?)*)'
    r'(?:\s*[,:]\s*\d+(?:\s*[–—-]\s*\d+)?)?\s*\)$')


def link_citations(md_text, keys):
    """文内引用组后追加 [^key]；返回 (新文本, 追加数, 命中 key 集)。

    图片段先占位（specs/053 第五十六批，royce 判例）：alt 可含
    「Author (Year)」形（`Portrait of Josiah Royce (1914)`），旧式整篇
    匹配会把引用标记挂进 alt；R 原样带入 `<img alt>`，C 第二遍再挂一次，
    B3.1 恒红。alt 不是正文，不参与引用匹配。"""
    used = set()
    count = [0]
    imgs = []

    def _stash_img(m):
        imgs.append(m.group(0))
        return '\x04IMG%d\x04' % (len(imgs) - 1)

    md_text = re.sub(
        r'!\[(?:[^\[\]]|\[[^\[\]]*\])*\]\((?:[^()\s]|\([^()]*\))*\)',
        _stash_img, md_text)

    def _sub(m):
        group = m.group(0)
        hits = []
        for k in keys:
            if any(p.search(group) for p in k['pats']):
                hits.append(k['key'])
        if not hits and BARE_CITE_RE.match(group):
            pre_txt = md_text[max(0, m.start() - 90):m.start()]
            if pre_txt:
                for k in keys:
                    if not k.get('yearre') or not k['yearre'].search(group):
                        continue
                    if any(p.search(pre_txt) for p in k.get('pre') or ()):
                        hits.append(k['key'])
        if hits:
            count[0] += len(hits)
            used.update(hits)
            return group + ''.join('[^%s]' % h for h in hits)
        return group

    out = GROUP_RE.sub(_sub, md_text)
    for i, t in enumerate(imgs):
        out = out.replace('\x04IMG%d\x04' % i, t)
    return out, count[0], used


# ------------------------------------------------------------ notes/supp ----

NOTE_ANCHOR_RE = re.compile(
    r'<(?:a|div|p|li|dt|dd)\b[^>]*\bid="(note-[A-Za-z0-9_-]+)"[^>]*>', re.I)
# notes.html 自带页标题（如 <h2>Notes to Abhidharma</h2>）：正文侧已由转换器
# 输出「## Notes（原文脚注）」节标题，保留即双标题（2026-11-13 审计 692 处）
NOTES_TITLE_RE = re.compile(r'<h[1-4][^>]*>(?:(?!</h[1-4]>).)*?</h[1-4]>', re.S | re.I)
BACKLINK_RE = re.compile(
    r'<a\b[^>]*\bhref="index\.html#[^"]*"[^>]*>\s*(?:\d+\.?|\^)?\s*</a>', re.I | re.S)


def _render_note_inner(inner, slug):
    """注段 div 内块 → md 文本；去掉段首回链标记（^ / 1.，旧实现同样不保留）。"""
    inner = BACKLINK_RE.sub('', inner, count=1)
    sub = Ctx(slug)
    render_blocks(extract_blocks_raw(inner), sub)
    return '\n'.join(sub.out).strip()


def _notes_gap_defs(gap, slug):
    """注段间隙的裸内容（无 div 包裹的公式段、dl 公理列表等）原样转出。"""
    out = []
    for b in extract_blocks_raw(gap):
        if b['type'] == 'p':
            txt = inline_to_md(b['inner'], slug)
            if txt:
                out.append(txt)
        else:
            sub = Ctx(slug)
            render_blocks([b], sub)
            body = '\n'.join(sub.out).strip()
            if body:
                out.append(body)
    return out


def convert_notes(html, slug):
    """notes.html → [^note-n]: 文本 列表。

    注段按 id="note-N" 锚点切段（锚点可能在包裹 div 上，如 tarski，也可能
    直接钉在回链 <a> 上，如 common-knowledge）——定义名一律取锚点 id。旧实现
    取回链目标 index.html#ref-N，与正文引用 notes.html#note-N 错位，646 文件
    3931 引用悬空（2026-10-28 全量复核 D14）。锚点间隙的裸内容（<dl> 公理
    列表、表格、无 <p> 包装的展示公式等）一律完整保留（2026-10-27 数学保真
    裁定，不得过滤）。
    """
    m, e = parser.HEAD_RE.search(html), parser.TAIL_RE.search(html)
    article = html[m.end():e.start()] if (m and e) else html
    article = strip_closed_comments(article)
    # 丢掉 notes.html 自带页标题（仅限页首 500 字符内的 Notes 标题，避免误删注内标题）
    m0 = NOTES_TITLE_RE.search(article)
    if m0 and m0.start() < 500:
        htext = re.sub(r'<[^>]+>', '', m0.group(0))
        if re.search(r'\bnotes?\b', unescape(htext), re.I):
            article = article[:m0.start()] + article[m0.end():]
    article, stash = protect_cross_block_math(article)
    defs = []
    marks = [(mm.start(), mm.group(1)) for mm in NOTE_ANCHOR_RE.finditer(article)]
    if marks:
        pos = 0
        for j, (start, key) in enumerate(marks):
            end = marks[j + 1][0] if j + 1 < len(marks) else len(article)
            if start < pos:
                continue  # 异常嵌套防串段
            gap = article[pos:start]
            if gap.strip():
                defs.extend(_notes_gap_defs(gap, slug))
            body = _render_note_inner(article[start:end], slug)
            if body:
                defs.append('[^note-%s]: %s' % (re.sub('^note-', '', key), body))
            pos = end
        if article[pos:].strip():
            defs.extend(_notes_gap_defs(article[pos:], slug))
    else:
        # 无 div 包裹的旧版式：p 内锚点 id 优先，回链目标兜底
        for b in extract_blocks_raw(article):
            if b['type'] == 'p':
                inner = b['inner']
                idm = re.search(r'\bid="(note-[A-Za-z0-9_-]+)"', inner, re.I)
                nm = re.match(r'\s*<a href="index\.html#(?:note-)?([A-Za-z0-9_-]+)"[^>]*>\s*\d*\.?\s*</a>',
                              inner, re.I)
                if idm:
                    body = inline_to_md(BACKLINK_RE.sub('', inner, count=1), slug)
                    if body:
                        defs.append('[^note-%s]: %s'
                                    % (re.sub('^note-', '', idm.group(1)), body))
                elif nm:
                    defs.append('[^note-%s]: %s'
                                % (re.sub('^note-', '', nm.group(1)),
                                   inline_to_md(inner[nm.end():], slug)))
                else:
                    txt = inline_to_md(inner, slug)
                    if txt:
                        defs.append(txt)
            else:
                sub = Ctx(slug)
                render_blocks([b], sub)
                body = '\n'.join(sub.out).strip()
                if body:
                    defs.append(body)
    return [restore_cross_block_math(d, stash) for d in defs]


def convert_supplement(html, slug, base):
    m, e = parser.HEAD_RE.search(html), parser.TAIL_RE.search(html)
    article = html[m.end():e.start()] if (m and e) else html
    ctx = Ctx(slug)
    article = strip_closed_comments(article)
    article, stash = protect_cross_block_math(article)
    render_blocks(extract_blocks_raw(article), ctx)
    text = restore_cross_block_math('\n'.join(ctx.out).strip() + '\n', stash)
    header = '# %s — %s（supplement）\n\n> （《%s》词条补充材料，源：plato.stanford.edu/entries/%s/%s.html）\n\n' % (
        slug, base, slug, slug, base)
    return header + text


# --------------------------------------------------------------- convert ----

def update_baseline(slug, patch):
    from tools.common import BASELINE_LOCK
    path = repo_path('baseline', 'entries.json')
    with BASELINE_LOCK:
        base = load_json(path)
        changed = False
        for rec in base['entries']:
            if rec['slug'] != slug:
                continue
            for k, v in patch.items():
                # 免抖动（specs/039）：嵌套记录里只有 converted_at 变化时视为
                # 内容未变——不写、保留旧时间戳，全量重转不得产生 1881 行噪音
                if isinstance(v, dict) and isinstance(rec.get(k), dict):
                    sub_old, sub_new = rec[k], dict(v)
                    ts = sub_new.pop('converted_at', None)
                    # 旧侧的 converted_at 不参与比较（键集合亦须一致）
                    same = (set(sub_old) - {'converted_at'} == set(sub_new)
                            and all(sub_old.get(f) == sv for f, sv in sub_new.items()))
                    if not same:
                        if ts:
                            sub_new['converted_at'] = ts
                        rec[k] = sub_new
                        changed = True
                elif rec.get(k) != v:
                    rec[k] = v
                    changed = True
            break
        if changed:
            base['updated_at'] = utcnow_iso()
            write_json_verified(path, base)


def _write_if_changed(path, content):
    """同字节不写盘（免 mtime/时间戳抖动）；返回是否实际写入。"""
    if os.path.exists(path):
        with open(path, encoding='utf-8', newline='') as f:
            if f.read() == content:
                return False
    write_text_verified(path, content)
    return True


class PatchMismatch(Exception):
    """格式层补丁命中计数不符（ADR-0062）：上游漂移或补丁池失配，禁静默跳过。"""


_EN_PATCH_CACHE = None


def _load_en_patches():
    """读补丁池目录正本（baseline/en-patches/*.patch，ADR-0063 目录化）。

    解析唯一实现在 tools/en_patch_lib.py；本函数只做进程内缓存。
    """
    global _EN_PATCH_CACHE
    if _EN_PATCH_CACHE is None:
        _EN_PATCH_CACHE = en_patch_lib.load_patches()
    return _EN_PATCH_CACHE


def apply_en_patches(slug, html, filename='index.html'):
    """格式层补丁应用（ADR-0062/0063）：html/ 本体零改动，格式修正只在转换层生效。

    行锚定：find 为整行；命中计数必须等于 expect，上下文行须在 html 中出现；
    不符抛 PatchMismatch（该件转换硬失败，防上游漂移静默失配）。
    文字层缺陷不在本池（登记全局勘误表＋中文译注）。

    `filename` 限定作用文件：补丁头 `file` 的基名一致才应用（2026-11-25 修：
    原实现把本词条全部补丁套到 index.html，notes.html 一类补丁必报命中 0）。
    """
    for p in _load_en_patches().get(slug, []):
        target = (p.get('file') or '').replace('\\', '/').rsplit('/', 1)[-1]
        if target and target != filename:
            continue
        n = html.count(p['find'])
        if n != p['expect']:
            raise PatchMismatch(
                '%s 补丁 %s 命中 %d 次，expect %d（上游漂移？先核对 html/ 与 %s）'
                % (slug, p.get('id', '?'), n, p['expect'],
                   p.get('patch_file', 'baseline/en-patches/')))
        for ctx in p.get('context', []):
            if ctx and ctx not in html:
                raise PatchMismatch(
                    '%s 补丁 %s 上下文失配（%s；上游漂移？先核对 html/ 与 %s）'
                    % (slug, p.get('id', '?'), ctx[:40],
                       p.get('patch_file', 'baseline/en-patches/')))
        html = html.replace(p['find'], p['replace'])
    return html


_EN_INDEX_CACHE = None


def _en_index():
    """主条目 slug（小写）→ (letter, 实际文件名 stem)。

    只收 en/<单字符目录>/<stem>.md 的主条目；补充件（stem 含点）与 assets 跳过。
    首次修正时构建一次，供跨引用修正使用。
    """
    global _EN_INDEX_CACHE
    if _EN_INDEX_CACHE is None:
        index = {}
        en_dir = repo_path('en')
        for letter in os.listdir(en_dir):
            if len(letter) != 1:
                continue
            d = os.path.join(en_dir, letter)
            if not os.path.isdir(d):
                continue
            for name in os.listdir(d):
                if not name.endswith('.md'):
                    continue
                stem = name[:-3]
                if '.' in stem:
                    continue
                index[stem.lower()] = (letter, stem)
        _EN_INDEX_CACHE = index
    return _EN_INDEX_CACHE


def _fix_notes_links(md, cross_page=None):
    """notes 链接归一（073-A2.3c／A2.3d 判例）：

    * 本件有同名脚注定义：HTML 表格 href → `#note-N`（Zola 脚注 id 是 `note-N`，
      曾误写 `#fn-note-N` 成死锚）；正文整链接 → 脚注引用 `[^note-N]`。
    * 本件无定义且给 `cross_page`（补充件）：转跨页 `../<letter>/<slug>.md#note-N`
      ——补充件独立页渲染，同页脚注引用会原样输出字面，跨页链接是唯一可用形态。
    * 其余保留原样，避免悬空。

    正文 <sup> 引用已由 inline_to_md 转成 [^note-N]；原样透传的 HTML 表格不经过
    该分支（buddhism-tiantai 判例），这里按“同名脚注定义存在”才改，避免悬空。
    """
    def repl(ref):
        if re.search(r'^\[\^%s\]:' % re.escape(ref), md, re.M):
            return ref
        return None

    def cross(ref):
        if not cross_page:
            return None
        return '../%s/%s.md#%s' % (cross_page[0].lower(), cross_page, ref)

    def html_repl(m):
        ref = repl(m.group(1))
        if ref:
            return 'href="#%s"' % ref
        url = cross(m.group(1))
        return 'href="%s"' % url if url else m.group(0)

    def md_repl(m):
        text, ref = m.group(1), m.group(2)
        if repl(ref):
            return '[^%s]' % ref
        url = cross(ref)
        return '[%s](%s)' % (text, url) if url else m.group(0)

    md = re.sub(r'href="notes\.html#(note-[A-Za-z0-9_-]+)"', html_repl, md)
    return re.sub(r'\[([^\]]*)\]\(notes\.html#(note-[A-Za-z0-9_-]+)\)', md_repl, md)


def _fix_entry_links(md):
    """正文相对条目链接 ../<slug>/ → ../<letter>/<slug>.md（补字母目录）。

    上游 SEP 的相对 URL 以 /entries/ 平铺为基准；本地镜像按 <letter>/<slug>.md，
    表格里的 ../logic-classical/ 从 en/c/ 会解析成 en/c/logic-classical（不存在）。
    只改本地确有主条目的 slug；未收录的保留原样，交其他流程处理。
    """
    index = _en_index()

    def html_repl(m):
        slug = m.group(1).lower()
        if slug not in index:
            return m.group(0)
        letter, stem = index[slug]
        return 'href="../%s/%s.md%s"' % (letter, stem, m.group(2) or '')

    def md_repl(m):
        slug = m.group(1).lower()
        if slug not in index:
            return m.group(0)
        letter, stem = index[slug]
        return '](../%s/%s.md%s)' % (letter, stem, m.group(2) or '')

    md = re.sub(r'href="\.\./([A-Za-z0-9][A-Za-z0-9_-]*)/(#[^"]*)?"', html_repl, md)
    return re.sub(r'\]\(\.\./([A-Za-z0-9][A-Za-z0-9_-]*)/(#[^)]*)?\)', md_repl, md)


def _fix_related_links(md):
    """Related Entries 段：SEP 条目链接 → ../<letter>/<slug>.md（ADR-0122）。

    该段一律本地化；目标缺失时也写本地路径（slug 首字母 + 小写 slug），只统计
    不改外链。上游 href 可能是 https://plato.stanford.edu/entries/<slug>、
    ../<Slug>/ 或已本地化的 ../<letter>/<Name>.md（大小写按实际文件名校正）。
    """
    index = _en_index()

    def target_new(target):
        m = re.match(
            r'^(?:https://plato\.stanford\.edu/entries/|\.\./)([A-Za-z0-9][A-Za-z0-9_-]*)/?$',
            target)
        if m:
            slug = m.group(1).lower()
            letter, stem = index.get(slug, (slug[0], slug))
            return '../%s/%s.md' % (letter, stem)
        m = re.match(r'^\.\./([A-Za-z0-9])/([A-Za-z0-9._-]+\.md)$', target)
        if m:
            name = m.group(2)
            hit = index.get(name[:-3].lower())
            if hit and name != hit[1] + '.md':
                return '../%s/%s.md' % (hit[0], hit[1])
        return None

    def link_repl(m):
        new = target_new(m.group(1))
        return '](%s)' % new if new else m.group(0)

    def section_repl(m):
        body = re.sub(r'\]\(([^)]+)\)', link_repl, m.group(1))
        return m.group(0)[:m.start(1) - m.start(0)] + body

    return re.sub(r'(?ms)^## Related Entries\s*\n(.*?)(?=(?:^## )|\Z)',
                  section_repl, md)


def _fix_local_link_case(md):
    """本地主条目链接大小写按实际文件名校正（上游 ../Langer/ 判例）。

    只改 en/<letter>/<name>.md 存在但大小写不同的；缺失条目保持 ADR-0122
    的本地路径不动。
    """
    index = _en_index()

    def repl(m):
        name = m.group(2)
        hit = index.get(name[:-3].lower())
        if hit and name != hit[1] + '.md':
            return '../%s/%s.md' % (hit[0], hit[1])
        return m.group(0)

    return re.sub(r'\.\./([A-Za-z0-9])/([A-Za-z0-9._-]+\.md)', repl, md)


def fix_crossrefs(md, cross_page=None):
    """转换层交叉引用修正（幂等；只改可解析到本地主条目的链接）。

    `cross_page` 传主 slug（补充件场景）：本件无脚注定义的 notes 链接转跨页。"""
    md = _fix_notes_links(md, cross_page)
    md = _fix_entry_links(md)
    md = _fix_related_links(md)
    return _fix_local_link_case(md)


def convert_entry(slug):
    global _ACTIVE_MACROS
    _ACTIVE_MACROS = load_local_macros(slug)
    src_dir = repo_path('html', slug)
    idx_path = os.path.join(src_dir, 'index.html')
    if not os.path.exists(idx_path):
        return {'slug': slug, 'error': 'no local snapshot（先 fetch_entry）'}
    html = read_text(idx_path)
    try:
        html = apply_en_patches(slug, html)
    except (PatchMismatch, en_patch_lib.PatchPoolMissing) as ex:
        return {'slug': slug, 'error': str(ex)}
    m, e = parser.HEAD_RE.search(html), parser.TAIL_RE.search(html)
    article = html[m.end():e.start()] if (m and e) else html
    article = strip_closed_comments(article)
    article, stash = protect_cross_block_math(article)
    tm = re.search(r'<meta name="citation_title" content="([^"]*)"', html)
    # 空 citation_author 不计入作者行（plato-ethics-shorter 判例，2026-11-24：
    # H0 带 content="" 的 meta，join 后 '*%s*' 产出孤立 '**' 行，全库唯一）
    authors = [unescape(a) for a in
               re.findall(r'<meta name="citation_author" content="([^"]*)"', html)
               if a.strip()]

    letter = slug[0]
    ydir = repo_path('en', letter)
    os.makedirs(ydir, exist_ok=True)

    ctx = Ctx(slug)
    render_blocks(extract_blocks_raw(article), ctx)
    md = '\n'.join(ctx.out).strip()
    if not md.startswith('# '):
        title = unescape(tm.group(1)) if tm else slug
        md = '# %s\n\n%s' % (title, md)
    md = _drop_duplicate_h1(md)
    if authors:
        md = md.replace('\n\n', '\n\n*%s*\n\n' % ', '.join(authors), 1)

    # 脚注（notes.html）
    note_defs = []
    notes_path = os.path.join(src_dir, 'notes.html')
    if os.path.exists(notes_path):
        # 不得过滤非 [^note- 行：notes.html 里裸公式段与"where…"接续段
        # 是原文内容（2026-10-27 数学保真裁定），过滤即丢公式
        try:
            notes_html = apply_en_patches(slug, read_text(notes_path), 'notes.html')
        except (PatchMismatch, en_patch_lib.PatchPoolMissing) as ex:
            return {'slug': slug, 'error': str(ex)}
        note_defs = convert_notes(notes_html, slug)
        if note_defs:
            md += '\n\n## Notes（原文脚注）\n\n' + '\n\n'.join(note_defs)

    # 图片本地化（用户 2026-10-27 裁定复制而非外链；ADR-0008 上游同名，存
    # en/assets/<slug>/）。仅复制图片类资产：local.js 等站点脚本不被
    # md 引用（2026-10-28 D15 复核），历史误复制的一并清除。
    adir = repo_path('en', 'assets', slug)
    image_exts = ('.png', '.jpg', '.jpeg', '.gif', '.svg', '.webp', '.pdf')
    image_files = []
    for f in sorted(os.listdir(src_dir)):
        src_f = os.path.join(src_dir, f)
        if f.endswith('.html') or os.path.isdir(src_f):
            continue
        os.makedirs(adir, exist_ok=True)
        dst_f = os.path.join(adir, f)
        if not f.lower().endswith(image_exts):
            if os.path.exists(dst_f):
                os.remove(dst_f)
            continue
        data = open(src_f, 'rb').read()
        with writable_path(dst_f).open('wb') as fh:
            fh.write(data)
        image_files.append('en/assets/%s/%s' % (slug, f))

    # 补充材料
    supp_files = []
    for f in sorted(os.listdir(src_dir)):
        if f.endswith('.html') and f not in ('index.html', 'notes.html'):
            base = f[:-5]
            try:
                supp_html = apply_en_patches(
                    slug, read_text(os.path.join(src_dir, f)), f)
            except (PatchMismatch, en_patch_lib.PatchPoolMissing) as ex:
                return {'slug': slug, 'error': str(ex)}
            sp = convert_supplement(supp_html, slug, base)
            if note_defs and '[^note-' in sp:
                # 补充材料引用主文脚注：定义随被引条目附于文末，页内自洽
                # （2026-10-28 复核：46 文件引用悬空，D14 伴生缺陷）
                need = list(dict.fromkeys(
                    re.findall(r'\[\^(note-[^\]\s]+)\](?!:)', sp)))
                defmap = {}
                for d in note_defs:
                    dm = re.match(r'\[\^(note-[^\]]+)\]:', d)
                    if dm:
                        defmap.setdefault(dm.group(1), d)
                extra = [defmap[n] for n in need if n in defmap]
                if extra:
                    sp += ('\n\n## Notes（原文脚注，引自主文）\n\n'
                           + '\n\n'.join(extra))
            sp_path = os.path.join(ydir, '%s.%s.md' % (slug, base))
            _write_if_changed(sp_path, sp)
            supp_files.append('%s.%s.md' % (slug, base))

    # 引用注释（文献 → 脚注）
    keys = build_cite_keys(ctx.bib_entries, fallback_author=slug)
    cite_markers, cite_defs = 0, 0
    if keys:
        md, cite_markers, _used = link_citations(md, keys)
        md += '\n\n' + '\n\n'.join('[^%s]: %s' % (k['key'], k['text']) for k in keys)
        cite_defs = len(keys)

    md = restore_cross_block_math(md, stash)
    md = fix_crossrefs(md)

    # 连续空行折叠为 1（specs/053 第五十五批）：markdown 段间只需一个空行，
    # 3+ 连续空行是 C 的 emit 过产（多块拼接时 `''` 与段间隔叠加），HTML 侧
    # 无对应语义、R 只能还原一个 → B3.1 恒红（blank 14 件中 13 件同型：
    # buddhism-tiantai／church／meinong 等；全库普查 15 件 32 处）。
    # 松散列表只需 2 个 `\n`，不受此折叠影响。
    md = re.sub(r'\n{3,}', '\n\n', md)

    # 后置硬校验（2026-11-25，logic-intensional 判例）：占位哨兵是转换器内部记号，
    # 泄漏进 md 即成不可见污染（NUL 会一路进译文与站点）。宁可该件转换失败。
    leak = {c: md.count(c) for c in ('\x00', '\x07', '\x14', '\x15', '\x1b') if c in md}
    if leak:
        return {'slug': slug,
                'error': 'md 哨兵泄漏 %r（内部占位未还原，禁写盘）' % leak}

    md_path = os.path.join(ydir, slug + '.md')
    _write_if_changed(md_path, md + '\n')
    if not os.path.exists(md_path):
        raise OSError('yuanwen write failed: %s' % md_path)

    update_baseline(slug, {'yuanwen': {
        'md': 'en/%s/%s.md' % (letter, slug),
        'sha256': sha256_file(md_path),
        'source_sha256': sha256_file(idx_path),
        'converted_at': utcnow_iso(),
        'cite_markers': cite_markers,
        'cite_defs': cite_defs,
        'supplements': supp_files,
        'images': image_files,
        'notes': len(note_defs),
    }})
    return {'slug': slug, 'md': 'en/%s/%s.md' % (letter, slug),
            'cite_markers': cite_markers, 'cite_defs': cite_defs,
            'supplements': supp_files, 'notes': len(note_defs)}


def write_summary():
    """镜像 zh/SUMMARY.md → en/SUMMARY.md。

    条目链接（<letter>/<slug>.md）两侧相对路径逐字符一致，原样拷贝；
    导航行（../README.md、../mu-lu-s.md）已是根相对，原样保留；中文目录
    （qian-yan/*、guan-yu/* 等）在 en/ 下无镜像，改写为 ../zh/ 前缀使其
    自 en/ 可解析（specs/007-review-campaign 审阅实证 167 处断链，2026-10-28）。
    """
    src = read_text(repo_path('zh', 'SUMMARY.md'))
    out = []
    for line in src.split('\n'):
        if '](../' in line:
            out.append(line)
            continue

        def _rw(m):
            target, frag = m.group(1), m.group(2) or ''
            if re.match(r'^(https?:|mailto:)', target):
                return m.group(0)
            en_side = repo_path('en', target)
            zh_side = repo_path('zh', target)
            root_side = repo_path(target)
            if os.path.exists(en_side):
                return m.group(0)
            if os.path.exists(zh_side):
                return '](../zh/%s%s)' % (target, frag)
            if os.path.exists(root_side):
                return '](../%s%s)' % (target, frag)
            return m.group(0)

        out.append(re.sub(r'\]\(([^)#\s]+)(#[^)]*)?\)', _rw, line))
    _write_if_changed(repo_path('en', 'SUMMARY.md'), '\n'.join(out))
    return 0


# ------------------------------------------------------------------ main ----

def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    do_summary = '--summary' in argv
    argv = [a for a in argv if not a.startswith('--')]
    if '--all-baselined' in sys.argv[1:]:
        base = load_json(repo_path('baseline', 'entries.json'))
        argv = [r['slug'] for r in base['entries']]
    if not argv and not do_summary:
        print(json.dumps({'error': '用法: python tools/yuanwen.py <slug>... | '
                                   '--all-baselined [--summary]'}, ensure_ascii=False))
        return 2
    converted, failures = [], []
    for slug in argv:
        sys.stderr.write('[yuanwen] %s ...\n' % slug)
        try:
            converted.append(convert_entry(slug))
        except Exception as exc:
            failures.append({'slug': slug, 'error': repr(exc)})
    summary_n = write_summary() if do_summary else None
    print(json.dumps({'converted': converted, 'failures': failures,
                      'summary_links_rewritten': summary_n},
                     ensure_ascii=False, indent=2))
    return 1 if failures else 0


if __name__ == '__main__':
    sys.exit(main())
