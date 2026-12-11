# -*- coding: utf-8 -*-
"""ex-05 格式闭合检查（rules/11 §6 八项；T166／T281）。

用法: python tools/check_format_closure.py <路径>...
输出: JSON {files, issues:[{path,line,rule,detail}], pass}
规则: heading-skip｜table-sep｜code-fence｜math-delim｜html-entity｜
      trailing-space｜consecutive-blank｜final-newline
退出码: 0 无问题；1 有 issue。零差异写 pass=true。
"""

import json
import re
import sys

sys.path.insert(
    0, __import__("os").path.dirname(__import__("os").path.dirname(__import__("os").path.abspath(__file__)))
)

HEADING_RE = re.compile(r"^(#{1,6})\s+\S")
ENTITY_RE = re.compile(r"&(?:amp|lt|gt|quot|apos|#\d+|#x[0-9A-Fa-f]+);")
# 行内代码、数学体、图片 alt 都不属于 Markdown 文本层的 HTML 实体语境：
# 数学内 `\&` 是 TeX 命令，`$1M` 之类只是 alt 文字，不能当 $ 定界符。
CODE_SPAN_RE = re.compile(r"`+[^`]*`+")
MATH_SPAN_RE = re.compile(
    r"(\$\$[\s\S]*?\$\$|(?<!\\)\$[^$\n]+\$|\\\(.*?\\\)|\\\[.*?\\\])"
)
IMAGE_ALT_RE = re.compile(r"!\[[^\]]*\]")
LINK_DEST_RE = re.compile(r"\]\([^)]*\)")
HTML_TAG_RE = re.compile(r"<[^>]*>")
COMMON_ENTITIES = {"amp", "lt", "gt", "quot", "apos", "nbsp"}


def _text_only(line):
    """去掉行内代码/数学/图片 alt/链接目标/HTML 标签，留下 Markdown 文本层。"""
    line = CODE_SPAN_RE.sub(" ", line)
    line = MATH_SPAN_RE.sub(" ", line)
    line = LINK_DEST_RE.sub("]", line)
    line = IMAGE_ALT_RE.sub(" ", line)
    return HTML_TAG_RE.sub(" ", line)


def _delim_only(line):
    """留下参与 $ 配对计数的文本：去行内代码/图片 alt/转义美元。

    只有**奇数个**反斜杠前的 `$` 才是转义；`\\\\$`（两个反斜杠）里的 `$`
    仍是定界符。旧实现 replace("\\$", "") 会把后者误删。
    """
    line = CODE_SPAN_RE.sub(" ", line)
    line = IMAGE_ALT_RE.sub(" ", line)
    return ESCAPED_DOLLAR_RE.sub(r"\1", line)


ESCAPED_DOLLAR_RE = re.compile(r"(?<!\\)((?:\\\\)*)\\\$")
ENTITY_NO_SEMI_RE = re.compile(r"&([A-Za-z][A-Za-z0-9]*)(?![A-Za-z0-9;])")


def _bad_entity(text):
    """只把「已知 HTML5 实体名但缺分号」判为 html-entity。

    裸 `&` 是 Markdown 字面量（“A & B”“R&D”）；`&foo;` 是未知名字，
    CommonMark 按字面文本处理（上游 `&amp;llquo;` 的转义残迹即属此类，
    由 en 镜像原样保留，不是格式错误）。`&amp B` 才是真缺分号。
    """
    for m in ENTITY_NO_SEMI_RE.finditer(text):
        if m.group(1) in COMMON_ENTITIES:
            return m.group(0)
    return None


def check_text(text, path="<text>"):
    issues = []
    lines = text.split("\n")
    in_fence = False
    fence_count = 0
    prev_blank = False
    last_heading = 0
    math_open = False

    for i, line in enumerate(lines, 1):
        if line.lstrip().startswith("```"):
            fence_count += 1
            in_fence = not in_fence
            prev_blank = False
            continue
        if in_fence:
            continue
        if line.strip() == "":
            if prev_blank and i < len(lines):
                issues.append({"path": path, "line": i, "rule": "consecutive-blank", "detail": "连续空行"})
            prev_blank = True
            continue
        prev_blank = False
        m = HEADING_RE.match(line)
        if m:
            level = len(m.group(1))
            if last_heading and level - last_heading > 1:
                issues.append(
                    {
                        "path": path,
                        "line": i,
                        "rule": "heading-skip",
                        "detail": "标题跳级 H%d → H%d" % (last_heading, level),
                    }
                )
            last_heading = level
        if line.rstrip() != line:
            issues.append({"path": path, "line": i, "rule": "trailing-space", "detail": "行尾空白"})
        prev_line = lines[i - 2] if i >= 2 else ""
        if line.lstrip().startswith("|") and not prev_line.lstrip().startswith("|"):
            nxt = lines[i] if i < len(lines) else ""
            sep = [c.strip() for c in nxt.strip().strip("|").split("|")] if "|" in nxt else []
            if not (sep and all(re.match(r"^:?-+:?$", c) for c in sep if c)):
                issues.append({"path": path, "line": i, "rule": "table-sep", "detail": "表块缺对齐行"})
        if _delim_only(line).count("$") % 2:
            math_open = not math_open
        bad = _bad_entity(_text_only(line))
        if bad:
            issues.append({"path": path, "line": i, "rule": "html-entity", "detail": "非法实体 %s" % bad})
    if fence_count % 2:
        issues.append({"path": path, "line": len(lines), "rule": "code-fence", "detail": "代码围栏未闭合"})
    if math_open:
        issues.append({"path": path, "line": len(lines), "rule": "math-delim", "detail": "行内 $ 定界符未闭合"})
    if text and not text.endswith("\n"):
        issues.append({"path": path, "line": len(lines), "rule": "final-newline", "detail": "文件末缺换行"})
    return issues


def main(argv):
    paths = [a for a in argv if not a.startswith("-")]
    if not paths:
        print(__doc__)
        return 2
    files, issues = [], []
    for p in paths:
        with open(p, encoding="utf-8") as f:
            text = f.read()
        files.append(p)
        issues.extend(check_text(text, p))
    print(json.dumps({"files": files, "issues": issues, "pass": not issues}, ensure_ascii=False, indent=1))
    return 0 if not issues else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
