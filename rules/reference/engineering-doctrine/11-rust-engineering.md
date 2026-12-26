# Rust 工程方法论（参考层）

> 本文件是 `rules/reference/` 参考方法论，**不具约束力**；采纳进 `rules/05/rust-engineering.md` 才生效。它解释“为什么”，不复制条文与预算数值。

## 1 结构与边界

- **信息隐藏**（Parnas 1972）：模块只暴露必要接口；CLI 解析与判据实现分离，库 API 可测，二进制只做路由。
- **高内聚低耦合**：命令域（check／fetch／term／catalog／journal／ops）与共享库分离；跨域复用走显式 API，不复制逻辑。
- **单一事实源**：门禁清单只由 `sep check --list-gates` 出；标准只改 `rules/standards.json`；预算只在 ADR-0111 表 1。
- **可演进**：workspace 统一 profiles／lints／dependencies；新增 crate 不复制配置。

## 2 工具链与可复现

- **滚动 stable** 把“追赶编译器”变成常态，降低长期钉版腐化；代价是跨版本不承诺字节一致。
- **LLVM 原生**：Windows 用 `x86_64-pc-windows-gnullvm` + llvm-mingw（clang 驱动 + lld），淘汰 MSVC 工具链、不引入 GNU 工具；工具链收敛到 LLVM，减少一层 CRT／SDK 耦合（ADR-0134）。
- 可复现构建的三要素：固定输入（锁文件、工具链、target triple）、固定路径（`--remap-path-prefix`）、固定时间（`SOURCE_DATE_EPOCH`）；Windows LLVM 原生（gnullvm）另需 `-Wl,/Brepro` 去掉 PE 时间戳。
- 可复现不是“每次构建都一样”，而是“同一输入在同一工具链下可复算”；跨版本差异应登记，不应静默。

## 3 依赖与供应链

- **最小依赖**：直接依赖逐项有理由与替代方案；传递依赖用 `cargo tree -d` 与 `cargo deny` 约束。
- **供应链可追溯**：锁文件、SBOM（SPDX 3.0.1）、provenance、checksums 共同回答“这个二进制从哪来、由什么构建、内容是什么”。
- **对标不认证**：标准条款映射用于发现缺口，不用于对外声称认证；SPDX 3.0.x 不是 ISO 编号，ISO/IEC 5962:2021 对应 SPDX 2.2.1。

## 4 构建、测试与度量

- **测试金字塔**：单测覆盖纯函数与边界；集成测试覆盖命令与文件系统；黄金回放覆盖端到端行为；parity 覆盖 Python→Rust 迁移。
- **Fail-fast**：缺输入 exit 2、数据错误 exit 3；不静默兜底；CI 失败显式归档。
- **度量驱动**：冷／热构建时间、二进制体积、`target` 体积、缓存命中率、依赖年龄、漏洞 MTTR、覆盖率；度量用于决策，不用于装饰。
- **性能预算**：二进制 ≤10 MB、冷构建与缓存有基线；超预算先报告再裁剪，不静默放宽。

## 5 缓存与清理

- **缓存失效正确性**：键必须含输入指纹（OS、工具链、锁文件、profile／target）；缓存不得掩盖依赖或工具链变化。
- **净构复验**：周期性清缓存跑全门，防“绿在缓存、红在净构”的假绿。
- **最小惊讶**：清理默认干跑；保护件不可越界；超预算只告警，不自动删除；删除可回滚、可追责。

## 6 CI 与第三方

- **最小权限**：工作流默认只读；发布作业单独授权；缓存不存密钥。
- **白名单**：只保留格式／分析／PDF 三类必要第三方；每项有理由与替代方案；新增 action 钉 SHA。
- **先补后删**：Python 门禁先由 Rust 对账通过，再删 Python；不以“入口改写”冒充迁移完成。

## 7 脚本分层与迁移

- Tier A（登记长期工具）＋Tier B（CI 调用）全迁；Tier C（一次性战役）分类留档；Tier D（本地草稿）只清理。
- 迁移以 Python 为 oracle：逐字节／逐字段 parity、≥3 件试金石、Rust 单测、删 Python、更新登记。
- 迁移完成判据是 `git ls-files 'tools/*.py'` 为空与门禁全 Rust，不是“新命令能跑”。

## 8 参考

- Parnas, D. L. (1972). On the Criteria To Be Used in Decomposing Systems into Modules.
- ISO/IEC/IEEE 12207:2026、29148:2018、15289:2019、26514:2022（过程与信息项）。
- ISO/IEC 25010:2023、25040:2024、5055:2021、29119 系列（质量、评价、测试）。
- SPDX 3.0.1、SLSA v1.0、NIST SSDF SP 800-218、OpenSSF Scorecard、REUSE 3.3。
- 本项目：`rules/05/rust-engineering.md`（约束）、`specs/070-full-rust-migration/`（任务与证据）。
