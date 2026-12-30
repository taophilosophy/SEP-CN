# 贡献指南

本项目是《斯坦福哲学百科全书》（Stanford Encyclopedia of Philosophy）的简体中文翻译，基于 GitBook 发布、辅以 Zola 阅读站。贡献前请先读：

* [AGENTS.md](AGENTS.md) —— AI 代理入口与规范层级
* [规则目录](rules/README.md) —— 仓库结构、编写体例、术语、翻译流程、CI、治理
* [任务协议](tasks/README.md) —— 文档任务与三审三校状态机
* [项目宪法](.specify/memory/constitution.md) —— 七项核心原则

## 如何参与

任何任务开工前，先按 `rules/08-intent-first.md` 写方向声明：复述用户到底要什么、目标/非目标与验收判据；需求含糊先问不猜。

1. **翻译 / 校对词条**：在 [PROGRESS.md](zh/PROGRESS.md) 与 `tasks/` 领取任务 → `sep task create <slug> --kind retranslate`（前置：词条已建英文基线）→ 按六道状态机推进（一校→二校→三校→初审→复审→终审，禁止跳步）→ 每步留 `evidence` 凭证 → 完成即提交（中文一行信息）。
2. **新词条 / 新页面**：文件与路径由 ykla 统一创建；缺条目请开 issue。
3. **术语 / 人名**：用 `sep termbase` 子命令先写入 `baseline/termbase/terms.tbx`（人名 `persons.tbx`），再跑 `sep termbase render` 生成 `zh/shu-yu-biao.md`（人名 `zh/ren-ming-biao.md`）后使用；两份 MD 是装配产物，禁手改（见 `rules/03-terminology.md`；ADR-0106）。
4. **改结构 / 标题**：只改 `zh/SUMMARY.md`，再跑 `sep check summary --sync-headers` 在本地同步各文件 H1（`sep check summary` 与 CI 只校验不写回，ADR-0024）；分类目录 `mu-lu-s.md` 改动后跑 `sep check mulu`。
5. **提交前**：跑 `sep check --all`（全部门禁，清单以 `sep check --list-gates` 为准，不含单元测试）；Rust 单元测试单独跑 `cargo test --locked`；定点再用 `sep check style <改动文件>`；lint 用 `bunx markdownlint-cli2`。

## 本地预览阅读站

依赖与构建入口在构建壳 [taophilosophy.github.io](https://github.com/taophilosophy/taophilosophy.github.io)（本仓是其 `docs/` 子模块，ADR-0055）。需要 Zola 0.23.6、Rust stable 与 Pagefind extended 就绪：

```sh
git clone https://github.com/taophilosophy/taophilosophy.github.io
cd taophilosophy.github.io && git submodule update --init
cargo run --locked --release --manifest-path themes/zola-sep/tools/Cargo.toml -p sepctl -- \
  site build --minify --check
zola serve  # 本地预览
```

本仓不持有 `package.json` / `bun.lock`，不在本仓跑包管理；构建壳与主题也已移除 `package.json` 与 Bun 脚本链。站点构建统一由主题的 Rust 工具 `sepctl` 完成（壳仓 CI 经主题复合 action `site-build` 安装 Zola／Rust／Pagefind 后执行 `sepctl site build --minify --check`）；旧 `builder/` 二进制、手跑 `zola build`／`pagefind` 与 `bun run serve` 已弃用。构建细节（构建器、主题契约、搜索、URL 约定）见 [specs/072-zola-site/spec.md](specs/072-zola-site/spec.md) 与 [rules/05/site.md](rules/05/site.md)。

## 历史说明

* 早期条目由机器翻译（GPT-3.5，工具链与参数见 git 历史）生成，质量不达标。项目已裁定 **全量重译**：既有译文不作底稿或修改依据，一律以新抓取的英文源为唯一底稿（宪法 I、FR-013）。
* 当前进度见 [PROGRESS.md](zh/PROGRESS.md)（由 `sep progress` 自动生成）。

## 许可

Rust 工具与项目自有治理文本使用 BSD-2-Clause；SEP 英文原文与本项目译文按 CC BY-NC-SA 4.0 发布；`translations/` 外部参考译本著作权与许可归各自原作者与来源（见 `NOTICE` 与 `REUSE.toml`），不以本仓 BSD 许可授权。“reprinted with permission” 图片在译文中标注来源。
