# -*- coding: utf-8 -*-
"""yuanwen 保真工具单测：strip_math_ex 跨度统计（specs/039 I3 标定，2026-11-17）。"""

import os
import sys
import unittest

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, REPO)

import shutil  # noqa: E402
import tempfile  # noqa: E402
from pathlib import Path  # noqa: E402


def _write_contained(path, text, base):
    """临时文件写入前校验目标在 base 之内，防路径穿越。"""
    root = Path(base).resolve()
    target = Path(path).resolve()
    target.relative_to(root)
    with target.open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)

from tools import check_yuanwen_fidelity as cyf  # noqa: E402
from tools.check_yuanwen_fidelity import (  # noqa: E402
    SENTINEL,
    strip_math,
    strip_math_ex,
)


class TestStripMathEx(unittest.TestCase):
    def test_inline_pair(self):
        t, s = strip_math_ex(r"a \(x+y\) b")
        self.assertEqual(s, {"spans": 1, "oversize": 0, "unclosed": 0})
        self.assertEqual(t, "a " + SENTINEL + " b")

    def test_tex_command_span_still_dropped(self):
        t, s = strip_math_ex(r"a \(\mathbf{Fx}\) b")
        self.assertEqual(s["spans"], 1)
        self.assertEqual(t, "a " + SENTINEL + " b")

    def test_display_pair_multiline(self):
        t, s = strip_math_ex("a $$x\n+y$$ b")
        self.assertEqual(s["spans"], 1)
        self.assertEqual(t, "a " + SENTINEL + " b")

    def test_left_paren_no_truncate(self):
        # \right) 内部括号不再提前截断（2026-11-16 formal-belief 判例）
        t, s = strip_math_ex(r"\(f(\left(x\right))\)")
        self.assertEqual(s["spans"], 1)
        self.assertEqual(t, SENTINEL)

    def test_escaped_opener_literal(self):
        t, s = strip_math_ex(r"价格 \$5 与 \$7")
        self.assertEqual(s, {"spans": 0, "oversize": 0, "unclosed": 0})
        self.assertIn("5", t)

    def test_unclosed_opener(self):
        t, s = strip_math_ex("a $x b")
        self.assertEqual(s["unclosed"], 1)
        self.assertEqual(s["spans"], 0)

    def test_oversize_span_flagged(self):
        body = "q" * 7000
        t, s = strip_math_ex("$" + body + "$ tail")
        self.assertEqual(s["spans"], 1)
        self.assertEqual(s["oversize"], 1)

    def test_span_count_symmetry_signal(self):
        # 合并跨度判例：html 两个公式夹正文 vs md 一个大跨度 → 计数不等
        _, sa = strip_math_ex(r"\(x\) and \(y\)")
        _, sb = strip_math_ex("$x and y$")
        self.assertEqual(sa["spans"], 2)
        self.assertEqual(sb["spans"], 1)
        self.assertNotEqual(sa["spans"], sb["spans"])  # 深比对据此判 math-asymmetric

    def test_strip_math_wrapper(self):
        self.assertEqual(strip_math(r"\(x\)"), SENTINEL)
        self.assertEqual(strip_math(r"\(\alpha\)"), SENTINEL)

    def test_closer_escaped_not_matched(self):
        # closer 前带反斜杠不闭合（v1 既有语义保留）
        t, s = strip_math_ex(r"\(a\) b \(c\)")
        self.assertEqual(s["spans"], 2)


class TestMdSideSymmetry(unittest.TestCase):
    """md 面侧向对称三修（specs/039 I3 定性，2026-11-17）：逐字搬运的 HTML 片段、
    链接目标、图 alt 阈值与围栏体分流——四者都只为消假阳性，不放松判据。"""

    def _text(self, body):
        import tempfile

        from tools.check_yuanwen_fidelity import md_text

        fd, path = tempfile.mkstemp(suffix=".md")
        os.close(fd)
        try:
            _write_contained(path, body, tempfile.gettempdir())
            t, _stats = md_text(path)
            return t
        finally:
            os.unlink(path)

    def test_url_target_stripped_with_nested_sigla(self):
        # jefferson 判例：[[[F] available online](https://…)] 三层方括号
        t = self._text("[[[F] available online](https://founders.archives.gov/doc-1)]\n")
        self.assertNotIn("https", t)
        self.assertNotIn("founders", t)
        self.assertIn("available online", t)

    def test_url_target_with_balanced_parens(self):
        # philosophy-religion 判例：维基类 URL 自带圆括号
        t = self._text("[x](https://en.wikipedia.org/wiki/Foo_(bar))\n")
        self.assertNotIn("wikipedia", t)
        self.assertNotIn("bar", t)

    def test_relative_asset_target_stripped(self):
        t = self._text("![long enough description text for the figure here](assets/a/b1.png)\n")
        self.assertNotIn("assets", t)
        self.assertNotIn("b1", t)

    def test_raw_html_fragment_tags_dropped_text_kept(self):
        # nonwellfounded 判例：复杂表格原样搬运，标签名不得计入
        t = self._text("<table><tr><td>alpha</td><td>beta</td></tr></table>\n")
        self.assertIn("alpha", t)
        self.assertIn("beta", t)
        for tag in ("table", "tr", "td"):
            self.assertNotIn(tag, t)

    def test_html_entity_decoded(self):
        t = self._text("a&nbsp;b\n")
        self.assertNotIn("nbsp", t)

    def test_short_alt_dropped_long_alt_kept(self):
        t = self._text("![icon](a.png) ![a figure description that is long enough to count](b.png)\n")
        self.assertNotIn("icon", t)
        self.assertIn("figure description", t)

    def test_angle_bracket_prose_kept(self):
        # action 判例：源文 `&lt;I will go to the store…&gt;` 转成裸尖括号散文，
        # 不得被标签剥离整句吃掉（带空格却无属性的“标签”不是标签）
        t = self._text("<I will go to the store in virtue of this thought>\n")
        self.assertIn("store", t)
        self.assertIn("virtue", t)

    def test_attribute_tag_still_stripped(self):
        t = self._text('<table><tr><td colspan="2">cell</td></tr></table>\n')
        self.assertIn("cell", t)
        for tag in ("table", "tr", "td", "colspan"):
            self.assertNotIn(tag, t)

    def test_marker_before_parenthetical_kept(self):
        # gadamer/action/secession 判例：`[^key](括注原文)` 不得被链接规则
        # 当成 `[文字](目标)` 把括注原文删掉
        t = self._text("见前文[^walhof-2022](on many of the topics, see also the chapters)\n")
        self.assertIn("chapters", t)
        self.assertIn("topics", t)

    def test_fence_body_kept_for_plain_text(self):
        # linguistics 判例：围栏里是 XML 句法样例（正文内容），不得整段剔除
        t = self._text("```\n<clause>\n<noun>freeway</noun>\n```\n")
        self.assertIn("freeway", t)

    def test_fence_body_dropped_for_tex(self):
        t = self._text("```\n\\begin{array}{c} x \\end{array}\n```\n")
        self.assertNotIn("begin", t)


class TestIterEntriesDirScope(unittest.TestCase):
    """iter_entries 的目录枚举面（回归：2026-11-18 修数字目录漏扫）。

    原实现只认 ``d.isalpha() and d.islower()`` 的单字母目录，漏掉数字目录
    ``en/1/``，使数字开头词条（如 18thGerman-preKant）在 B1 全库审计里
    报 "no yuanwen md"——把"审计器看不见"误报成"产物不存在"。这是覆盖面缺陷，
    不是数据缺陷，故须以回归测试钉住枚举面。

    A5.4（2026-12-05）起枚举面同时包含点号补充材料子文档；主文与点号件统一
    以 `<slug>` / `<slug>.<base>` 为键。
    """

    def setUp(self):
        self._dir = tempfile.mkdtemp()
        for letter, slug in (("a", "abduction"), ("1", "18thGerman-preKant")):
            d = os.path.join(self._dir, "en", letter)
            os.makedirs(d)
            _write_contained(os.path.join(d, slug + ".md"), "# t\n", self._dir)
        # 非单字符目录（容器）须跳过；点号命名是补充材料子文档，A5.4 起纳入受检面
        os.makedirs(os.path.join(self._dir, "en", "ab"))
        _write_contained(os.path.join(self._dir, "en", "a", "abduction.notes.md"), "# s\n", self._dir)
        self._old = cyf.repo_path
        cyf.repo_path = lambda *parts: os.path.join(self._dir, *parts)

    def tearDown(self):
        cyf.repo_path = self._old
        shutil.rmtree(self._dir, ignore_errors=True)

    def test_digit_dir_enumerated(self):
        slugs = {s for s, _ in cyf.iter_entries()}
        self.assertIn("18thGerman-preKant", slugs)

    def test_letter_dir_enumerated_and_supplement_included(self):
        slugs = {s for s, _ in cyf.iter_entries()}
        self.assertIn("abduction", slugs)
        self.assertIn("abduction.notes", slugs)

    def test_multi_char_dir_skipped(self):
        slugs = {s for s, _ in cyf.iter_entries()}
        self.assertNotIn("ab", slugs)

    def test_only_filter(self):
        slugs = [s for s, _ in cyf.iter_entries(only="18thGerman-preKant")]
        self.assertEqual(slugs, ["18thGerman-preKant"])

    def test_only_filter_dotted(self):
        entries = cyf.iter_entries(only="abduction.notes")
        self.assertEqual([s for s, _ in entries], ["abduction.notes"])
        self.assertTrue(entries[0][1].endswith("abduction.notes.md"))


class TestSupplementFidelity(unittest.TestCase):
    """A5.4 点号件 I2/I3 回归（真实仓库样本）。

    body=abduction.peirce；chain=evil.alternate；shared=set-theory.basic-set-theory
    与 goedel.incompleteness-hilbert。shared 件允许既有数学审计档，但不得出现
    text-stream-diff。
    """

    def _check(self, key):
        entries = cyf.iter_entries(only=key)
        self.assertEqual(len(entries), 1, "应恰好枚举到 %s" % key)
        got_key, relpath = entries[0]
        self.assertEqual(got_key, key)
        return cyf.check_entry(got_key, relpath, cyf.load_baseline(), True)

    def test_body_chain_deep_clean(self):
        for key in ("abduction.peirce", "evil.alternate"):
            issues, deep_done, _ = self._check(key)
            self.assertTrue(deep_done, "%s 应完成 I3 深判" % key)
            self.assertEqual(issues, [], "%s 不应有保真问题：%r" % (key, issues))

    def test_shared_deep_no_text_stream_diff(self):
        for key in ("set-theory.basic-set-theory", "goedel.incompleteness-hilbert"):
            issues, deep_done, _ = self._check(key)
            self.assertTrue(deep_done, "%s 应完成 I3 深判" % key)
            self.assertFalse(
                [i for i in issues if i["rule"] == "text-stream-diff"],
                "%s 不应有文字流差异：%r" % (key, issues),
            )
            self.assertTrue(
                all(i["rule"] == "math-asymmetric-diff" for i in issues),
                "%s 的告警只能是既有数学审计档：%r" % (key, issues),
            )

    def test_supplement_mismatch_turns_red(self):
        tmp = tempfile.mkdtemp()
        old_repo_path = cyf.repo_path
        try:
            html = "<!-- BEGIN ARTICLE HTML --><p>Alpha beta gamma.</p><!-- END ARTICLE HTML -->"
            html_path = os.path.join(tmp, "html", "pkg", "s1.html")
            os.makedirs(os.path.dirname(html_path))
            _write_contained(html_path, html, tmp)
            md_path = os.path.join(tmp, "en", "t", "pkg.s1.md")
            os.makedirs(os.path.dirname(md_path))
            _write_contained(md_path, "Alpha beta delta.", tmp)
            baseline = {
                "pkg": {
                    "files": [
                        {
                            "path": "html/pkg/s1.html",
                            "sha256": cyf.sha256_file(html_path),
                            "bytes": len(html.encode("utf-8")),
                            "kind": "supplement",
                        }
                    ],
                    "yuanwen": {"supplements": ["pkg.s1.md"]},
                }
            }
            cyf.repo_path = lambda *parts: os.path.join(tmp, *parts)
            issues, deep_done, _ = cyf.check_entry("pkg.s1", "en/t/pkg.s1.md", baseline, True)
            self.assertTrue(deep_done)
            self.assertTrue(
                [i for i in issues if i["rule"] == "text-stream-diff"],
                "失配反例应报 text-stream-diff：%r" % (issues,),
            )
        finally:
            cyf.repo_path = old_repo_path
            shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    unittest.main()
