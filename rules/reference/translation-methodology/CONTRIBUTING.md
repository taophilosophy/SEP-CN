# 贡献指南

欢迎改进 `translation-methodology`。本 skill 是参考方法论，不是约束性规则；贡献应保持可迁移、可复核、无项目特有信息。

## 1. 开始之前

* 先开 Issue 或 Discussion，说明要解决的问题、影响范围与建议方案。
* 安全问题不要开公开 Issue，按 [SECURITY.md](SECURITY.md) 报告。
* 引用外部标准：凡规则依赖某标准条款才能执行，必须逐字照录该条款原文，并注明标准编号、版本、条款号与出处；登记处见 [标准登记册](references/09-appendix/02-standards-register.md)。
* 拿不到标准原文时依次降级：有等同采用国标的照录国标并注明等同关系 → 联网查找可获取的官方文本 → 经项目负责人批准可转述，并标注 `转述，原文未获取` 与检索日期。

## 2. 修改规则

1. **单一事实源**：每类规则只在一个文件定义，其他文件链接而不复述。
2. **最小改动**：一次提交只解决一件事；不顺手重排全文、不改无关格式。
3. **保持结构**：`SKILL.md` 是入口与路由；细节放 `references/`；可填写模板放 `assets/templates/`，提示词模板放 `assets/prompts/`，词表放 `assets/lexicon/`；不要把所有内容塞回 `SKILL.md`。
4. **版本语义**：按下列条件升版，并同步六处版本号。
   * **主版本**：方法论结构或对译者的硬性要求发生不兼容变更（流程阶段、核心询问项、七维分类、质量等级定义等）时升。
   * **次版本**：新增章节、模板、指标、工具能力，以及工具契约的向后不兼容变更（退出码、JSON 结构、schema、运行环境下限）时升，并在变更记录写明迁移办法。
   * **修订号**：文字澄清、链接修复、判例补充时升。
   * **同步六处**：`SKILL.md` 的 `metadata.version`、`README.md`、`references/README.md`、`CHANGELOG.md`、`CITATION.cff`、`scripts/*.py` 的 `TOOL_VERSION`。
5. **询问硬规则**：任何流程修改不得削弱“开工前必须询问并留记录”的要求；未答项仍须阻塞。
6. **安全边界**：不添加联网、写文件、执行外部命令的脚本；确需添加时，先说明权限、数据边界、替代方案与回退方式。
7. **无项目特有信息**：不写入内部任务号、词条 slug、客户名称、个人路径、密钥或未公开材料。

## 3. 校验

提交前运行（需 Python 3.11+）：

```sh
源仓 scripts/validate_skill.py --strict --audit
源仓 scripts/check_output.py --strict tests/fixtures/valid-output.md
源仓 scripts/check_output.py --strict --dir . --exclude .git --exclude .github
源仓 tests/ 下 unittest
```

测试命令会写字节码：加 `-B` 或设 `PYTHONDONTWRITEBYTECODE=1`，否则解释器会在技能目录写出 `__pycache__/`，被自带校验判为卫生错误。

官方规范校验（`skills-ref` 0.1.1 需 Python 3.11+；在父目录运行）：

```sh
cd ..
uvx --from skills-ref==0.1.1 agentskills validate translation-methodology
```

要求：

* 错误为 0；警告逐条判断并记录理由（`--strict` 会把警告升为错误）。
* 所有相对链接可达；`references/` 与 `assets/` 无孤儿文件。
* `SKILL.md` 不超过 500 行；单个 Markdown 不超过 1000 行或 100 KB。
* 无秘密、绝对路径、运行态缓存与 `.work/` 残留。
* 脚本只读、离线、标准库白名单；写盘与网络调用会被校验器拒绝。
* 退出码约定：0 成功、1 判据违例、2 输入缺失或参数错误、3 数据或实现错误；错误码与 JSON 结构见 源仓 `scripts/README.md`。
* 方法论自身文档同样过 `check_output.py`：散文行不超过 200 字符（表格行除外），不用直角引号与英文直引号。
* 发布前按 [RELEASING.md](RELEASING.md) 执行发布清单。

## 4. 提交信息

* 中文一行，说明改了什么与为什么。
* 例：`方法论：开工询问改为硬步骤并补询问记录`
* 例：`修正：模板相对链接与版本索引`
* 不把多个无关改动塞进一条提交。

## 5. 许可

本仓库以 BSD-2-Clause 许可发布，全文见 [LICENSE](LICENSE)。提交贡献即表示同意以同一许可发布。

## 6. 行为准则

参与讨论与提交时，遵守 [Contributor Covenant](https://www.contributor-covenant.org/version/2/1/code_of_conduct/) 与 GitHub 社区准则；不进行人身攻击、骚扰、歧视或泄露他人隐私。
