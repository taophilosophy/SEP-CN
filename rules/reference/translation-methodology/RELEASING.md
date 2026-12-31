# 发布清单

本清单用于 `translation-methodology` 的版本发布。版本号遵循语义化版本（SemVer 2.0.0），变更记录遵循 Keep a Changelog 1.1.1。

Python 命令一律加 `-B`（或设 `PYTHONDONTWRITEBYTECODE=1`）：测试命令会写字节码，否则解释器会在技能目录写出 `__pycache__/`，被自带校验判为卫生错误。

## 1. 发布前

* [ ] 工作树干净；无 `.work/`、`output/`、`.mimosa/` 等运行态文件。
* [ ] `源仓 scripts/validate_skill.py --strict --audit` 通过（错误 0，警告 0 或逐条记录理由）。
* [ ] `源仓 scripts/check_output.py --strict tests/fixtures/valid-output.md` 通过。
* [ ] `源仓 scripts/check_output.py --strict --dir . --exclude .git --exclude .github`（技能自身文档自检）通过。
* [ ] `源仓 tests/ 下 unittest` 全部通过。
* [ ] 官方校验通过：`cd .. && uvx --from skills-ref==0.1.1 agentskills validate translation-methodology`。
* [ ] 版本号同步六处：`SKILL.md` frontmatter `metadata.version`、`README.md`、`references/README.md`、`CHANGELOG.md`、`CITATION.cff`、`scripts/*.py` 的 `TOOL_VERSION` 一致。
* [ ] 日期同步：`metadata.updated` 与 `CHANGELOG.md` 最新版本日期一致。
* [ ] 模板数量与索引一致（`assets/templates/` 实际文件数＝README／references/README／SKILL 所列）。
* [ ] 标准登记册检索日已更新；规则依赖的标准条款已逐字照录并注明出处；状态不确定项标“待核”。
* [ ] 新增／删除文件已更新 `SKILL.md` 路由、`references/README.md` 索引与 `CHANGELOG.md`。
* [ ] 各客户端 skills 目录与下游项目的参考副本同源；具体路径见个人备忘，不入库。

## 2. 发布

* [ ] 更新 `CHANGELOG.md`：`## [Unreleased]` 改为 `## X.Y.Z - YYYY-MM-DD`。
* [ ] 提交信息：`方法论 vX.Y.Z：一句话变更`。
* [ ] 打标签：`git tag -a vX.Y.Z -m "translation-methodology vX.Y.Z"`；推送标签。
* [ ] 生成发布说明：摘要、破坏性变更、迁移步骤、校验证据。
* [ ] 如适用，生成 SBOM／校验和并附在发布物。

## 3. 发布后

* [ ] `vX.Y.Z` 标签已推送。
* [ ] 验证 GitHub Actions `validate` 工作流全绿。
* [ ] 核对各副本哈希一致。
* [ ] 在下一周期创建新的 `## [Unreleased]` 节。

## 4. 回退

* 发布后发现严重问题：回退标签与副本；在 `CHANGELOG.md` 记录回退原因；发布修订版。
* 不重写已发布历史；修正以新版本发布。
