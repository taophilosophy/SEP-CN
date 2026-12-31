# PO／gettext 处理

**定位**：本文件规定 PO/gettext 消息目录的翻译、校验与到 Markdown 的投影。通用保真不变量见 [00-general-and-fidelity.md](00-general-and-fidelity.md)。PO 是消息目录，不是散文文档；翻译单位短、上下文关键、占位符敏感。

## 1. PO 文件结构

一个 PO 文件由条目组成：

```po
# 译者注释
#. 提取注释
#: src/file.c:42
#, fuzzy, c-format
#| msgid "previous source"
msgctxt "menu"
msgid "Open"
msgid_plural "Open files"
msgstr[0] "打开"
msgstr[1] "打开 %d 个文件"
```

有 `msgid_plural` 的条目不得再写单数 `msgstr`，只写 `msgstr[0]`、`msgstr[1]` 等复数形式；否则 `msgfmt` 会报错或忽略。

字段：

| 字段 | 含义 | 能否改 |
| ---- | ---- | ------ |
| `#` | 译者注释 | 可增，不译 |
| `#.` | 提取注释（给译者看） | 不译 |
| `#:` | 源码位置 | 不改 |
| `#,` | flags（fuzzy、c-format 等） | 不改；fuzzy 状态由审校决定 |
| `#\|` | 上次的源文 | 不改 |
| `msgctxt` | 上下文，区分同形消息 | 不改 |
| `msgid` | 源文 | **绝不改** |
| `msgid_plural` | 复数源文 | **绝不改** |
| `msgstr` | 译文 | 改 |
| `msgstr[n]` | 复数译文 | 改 |
| `#~` | 废弃条目 | 不译 |

## 2. 六条硬规则

1. **msgid 与 msgctxt 绝不修改。** 它们是源文与键；改了就不是翻译，是改源。
2. **占位符必须守恒。** `%s`、`%d`、`%1$s`、`{name}`、`%(name)s`、`$1`、`<tag>` 等，类型、数量、顺序按格式规则。
3. **fuzzy 不得发布。** fuzzy 是未确认的草稿；发布前必须清除 fuzzy 或完成审校。
4. **复数形式必须完整。** 目标语言的每个 plural form 都要填；不能只填 `msgstr[0]`。
5. **废弃条目不译。** `#~` 条目不进入发布目录。
6. **转义必须正确。** `\n`、`\t`、`\"`、`\\` 保留；不要引入未转义的控制字符。

## 3. 头部

PO 第一条是头部，`msgid ""`，`msgstr` 含元数据：

```po
msgid ""
msgstr ""
"Project-Id-Version: ...\n"
"Language: zh_CN\n"
"Content-Type: text/plain; charset=UTF-8\n"
"Plural-Forms: nplurals=1; plural=0;\n"
```

检查：

* `Language` 与目标语言一致；中文用 `zh_CN` 或 `zh_Hans`，按项目。
* `Content-Type` 为 UTF-8。
* `Plural-Forms` 与目标语言规则一致；中文通常 `nplurals=1; plural=0;`。
* 其他元数据（项目、版本、译者、日期）按项目要求。
* 头部不翻译，只校验。

## 4. 上下文与同形消息

* `msgctxt` 区分同形消息：`Open` 作按钮与作状态，译文可能不同。
* 翻译时必须读 `msgctxt`；不能只看 `msgid`。
* 同一 `msgid` 在不同 context 下可以有不同的 `msgstr`。
* 不要删除 `msgctxt`；不要把它译成中文。
* 如果 `msgctxt` 不足以判断，查看源码位置或提取注释；仍不清楚，标记待问。

## 5. 占位符

### 5.1 类型

* printf：`%s`、`%d`、`%f`、`%1$s`、`%02d`。
* Python：`%(name)s`、`{name}`、`{}`。
* ICU：`{count, plural, ...}`。
* Shell／模板：`$1`、`${name}`、`{{name}}`。
* HTML／XML：`<b>`、`</b>`、`<a href="...">`。

### 5.2 规则

* 占位符数量、类型、顺序按格式规则；`%d` 不能变 `%s`。
* 占位符可调整语序，但必须保持参数对应；用位置参数（`%1$s`）时更安全。
* 不翻译占位符名称；`{name}` 不改。
* 不把占位符拆开、合并、加空格、加标点。
* HTML 标签成对；属性值不改。
* 占位符出现在复数形式中时，每个 form 都要检查。

### 5.3 校验

`msgfmt` 只在条目带格式 flag 时检查占位符：

```bash
# 校验格式、头部、域
msgfmt -c --check-format --check-header -o /dev/null zh_CN.po

# 审校阶段把 fuzzy 也纳入检查（不用于发布）
msgfmt -c --check-format --check-header --use-fuzzy -o /dev/null zh_CN.po
```

没有格式 flag 的条目不会被检查；项目应自建占位符检查，覆盖 ICU、模板、HTML 等格式。

## 6. 复数

* 目标语言的 plural 规则决定 form 数；中文通常 1 个，英文 2 个，俄语 3 个等。
* 每个 form 都要填；不能留空。
* 半填的复数可能编译通过，但运行时返回空字符串；必须专门检查。
* 复数源文 `msgid_plural` 不改；译文按目标语言规则表达。
* 数量词、单位、标点按目标语言习惯；不要机械复制英文复数。

## 7. fuzzy、untranslated、obsolete

| 状态 | 含义 | 处置 |
| ---- | ---- | ---- |
| fuzzy | 机器／合并建议，未确认 | 人工审校；发布前清除 fuzzy |
| untranslated | `msgstr` 为空 | 翻译；不得发布空译文 |
| obsolete | `#~` 废弃 | 不译；不进入发布 |
| translated | 已翻译 | 仍需审校；不等于正确 |

检查命令（示例）：

```bash
# 统计
msgfmt --statistics -o /dev/null zh_CN.po

# 列出未翻译
msgattrib --untranslated zh_CN.po

# 列出 fuzzy
msgattrib --only-fuzzy zh_CN.po

# 与模板比较，检查过时／缺失
msgcmp zh_CN.po messages.pot
```

## 8. 转义与换行

* PO 字符串用双引号，C 风格转义；保留 `\n`、`\t`、`\"`、`\\`。
* 长字符串可跨行；每行以引号结尾，下一行续接；不要在多行之间插入空格。
* 不把 `\n` 改成真实换行；不把真实换行改成空格，除非语义允许。
* 不引入未转义的双引号；需要时用 `\"`。
* 检查控制字符、零宽字符、BOM。

## 9. 到 Markdown 的投影

PO 是消息目录，最终要求是目标语 Markdown（默认中文）。投影方式按项目定义；常见两种：

### 9.1 文档型投影

如果 PO 对应一个文档或帮助页：

* 按源文件／节／条目顺序分组。
* 每条消息渲染为段落、标题、列表项或表格单元格，按原结构。
* `msgctxt`、`msgid` 作为注释或锚点保留在源映射中，不进入正文。
* 标题消息映射为 Markdown 标题；按钮、标签映射为行内文本。
* 保留条目顺序与分组；不按字母重排。

### 9.2 界面型投影

如果 PO 对应界面字符串：

* 按界面区域／组件分组。
* 每条消息映射为界面文本；长度限制、占位符、HTML 标签保留。
* 不把界面字符串拼成散文；不添加解释。
* 交付物可能是 Markdown 对照表：`key | source | translation | context`。

### 9.3 投影校验

* 条目覆盖率：源条目 = 已译 + 明确排除。
* 顺序：投影顺序与源分组一致。
* 占位符：投影后仍守恒。
* 上下文：同一 `msgid` 不同 `msgctxt` 不混淆。
* 空值：无空译文、无 fuzzy。

## 10. 常见失败模式

| 失败 | 现象 | 根因 | 处置 |
| ---- | ---- | ---- | ---- |
| 改 msgid | 源文被“修正” | 把 PO 当普通文本 | 恢复 msgid；改为译 msgstr |
| 占位符错 | `%s` 变 `%d` | 未检查格式 | 修正；跑 msgfmt -c |
| fuzzy 发布 | 未审校建议进入发布 | 忘记清 fuzzy | 发布前清除 fuzzy |
| 复数半填 | 某些数量显示空 | 只填 form 0 | 填满所有 form；专项检查 |
| 上下文忽略 | 两个 Open 译成同一个 | 未读 msgctxt | 按 context 分译 |
| HTML 标签坏 | `<b>` 未闭合 | 标签被拆／漏 | 保留成对标签 |
| 转义错 | 引号、换行破坏语法 | 未转义 | 修正转义；重新解析 |
| 废弃条目译了 | 无用条目进入目录 | 未识别 `#~` | 跳过废弃条目 |
| 头部语言错 | `Language` 与目标不符 | 模板未改 | 修正头部 |
| 投影丢 key | 无法回溯 | 未保留 key map | 保留源映射 |

## 11. PO 检查清单

* [ ] PO 可解析；头部语言、编码、plural 正确。
* [ ] msgid、msgctxt、msgid_plural 未改。
* [ ] msgstr 全部非空；无 untranslated。
* [ ] fuzzy 已审校并清除；发布目录无 fuzzy。
* [ ] 复数所有 form 已填；无半填。
* [ ] 占位符类型、数量、顺序守恒。
* [ ] HTML／XML 标签成对；属性未改。
* [ ] 转义正确；无控制字符、零宽字符、BOM。
* [ ] 废弃条目不译；不进入发布。
* [ ] 投影顺序、分组、key map 正确。
* [ ] 发布前跑 `msgfmt -c`；有格式 flag 的条目全部通过。
* [ ] 中间产物（.pot、.mo、检查输出）在 `.work/`，未入库。
