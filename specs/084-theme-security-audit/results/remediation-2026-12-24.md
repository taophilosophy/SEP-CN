# 084 主题仓审计整改记录（2026-12-24）

* 审计基线：`taophilosophy/zola-sep@95ac726daf39f8702b56e32201377e748954d330`
* 主题仓修复链：`14a7f67`（clippy 门禁）→ `01fee60`（7 项 CONFIRMED_DEFECT 修复＋回归测试）→ `d724a82`（`SECURITY-AUDIT-2026-12-24.md` 首档）
* 用户批准：2026-12-24 “全部批准。有问题问我，批准多个子代理，同时进行回归测试”；授权边界与验收见 `spec.md` §9
* 子代理：3 路并行（A：SEC-084-01/05/07；B：SEC-084-04/06；C：SEC-084-02/03），互不重叠文件面；主代理统一复核、整合与全量回归

## 1 修复对应表

| 发现 | 级别 | 修复摘要（主题仓 `01fee60`） | 回归测试 |
| ---- | ---- | ---- | ---- |
| SEC-084-01 | medium | GitBook 暂存：`walk_files` 拒绝反斜杠/控制字符/非法组件；`.gitbook.yaml` 路径严格校验＋内容根 canonicalize 包含；全部输出走 `write_under` 安全相对路径＋父目录 canonicalize 包含 | `gitbook.rs` 跨平台单测；`tests/sec084_a.rs`（`cfg(unix)` 反斜杠目录/文件越界） |
| SEC-084-02 | medium | `gates.yml` matrix 只携带 `id`/`timeout_min`；固定调用 `sepctl gates --run --leg "$LEG" --only "$GATE_ID"`（env 传入，Rust `Command` 参数数组直跑，不经 shell）；`--verify` 与 `--run` 共用 `safety_violations` 拒绝非法 id 与 shell 元字符；plan 先 `--verify` | `gates.rs` 单测：matrix 两键、`select_for_run` 语义、元字符/id 拒绝、workflow 静态断言 |
| SEC-084-03 | low | 删除未钉版 `choco install unzip`；Windows 步骤仅校验 runner 自带 `unzip` 或 `7z`，缺失即明确失败（`taiki-e/install-action` v2.91.3 缺失 unzip 时回退 7z） | workflow 变更＋本地门禁回归（Windows 步骤未在真实 Actions 跑，见 §3） |
| SEC-084-04 | low | 共享 `safe_relative_path`（拒控制字符/反斜杠/冒号盘符/越界 `..`，仅普通组件）＋`contained_existing_file`（canonicalize 根包含）；接入 `sitecheck` 与 `audit::local_exists`，百分号解码后校验 | `sitecheck` 跨平台 helper/resolve 测试、`#[cfg(windows)]` 反斜杠端到端；`audit` 逃逸路径测试 |
| SEC-084-05 | low | `zh_dir_alias_line` 校验目录并用 `toml_string` 输出 zh README alias（普通页面 alias 同步 `toml_string`） | `zh_dir_alias_is_toml_escaped`（含 `"`、非法路径拒绝、可 TOML 解析） |
| SEC-084-06 | low | 浏览器静态服务器 `resolve` 仅允许普通组件（拒绝 `Component::Prefix` 等）＋读取前 canonicalize 包含检查 | `server.rs` 测试：`C:foo`、`%5c..`、目录 index 等 |
| SEC-084-07 | info | 合并 JUnit XML 新增 `xml_escape` 转义 `testcase name` 与 `failure message` | 转义单测＋解析还原属性测试 |
| SEC-084-08/09 | low/info | 保持 `ACCEPTED_RISK`（CI Chrome `--no-sandbox`；compat 周作业未钉版 Zola 仅只读） | 不实施行为变更 |

## 2 主代理回归实跑（2026-12-24，主题仓，Windows win32 x64）

| 检查 | 结果 |
| ---- | ---- |
| `cargo fmt --all --check`（`tools/`） | 通过 |
| `cargo clippy --locked --manifest-path tools/Cargo.toml --all-targets -- -D warnings -D unsafe_code` | 通过（exit 0） |
| `cargo test --workspace --locked`（`tools/`） | **303 passed / 0 failed / 0 ignored**（13+10+8+72+132+61+0+0+7） |
| `sepctl gates --verify` | 通过：17 条、3 条腿 |
| `sepctl gates --diff-legs` | 通过：差异仅 `{browser}` |
| `sepctl gates --leg linux --format json` | 17 条，仅 `id`/`timeout_min`；含 `clippy` |
| `sepctl gates --run --leg linux --except browser` | **16 条全绿，0 失败** |
| `sepctl docs --check-commands`／`vendor-pins --check` | 通过（17 条门禁内部一致；9 文件钉值一致） |
| 产物抽查 | `sepctl linkcheck public`：pages=38 links=293 broken=0；`sepctl audit public --expect-integrity`：38 HTML／0 告警 |

## 3 残余风险与未实跑说明

1. `tests/sec084_a.rs` 的 GitBook 反斜杠文件系统回归按 `#[cfg(unix)]` 标注，本机 Windows 只编译不执行，需 Linux/macOS CI 实跑；Windows 专属路径用例已在本机通过，跨平台 helper 输入测试已覆盖 Windows 形态。
2. 未触发真实 GitHub Actions：`gates.yml` 新执行链（env 传 leg/id → `gates --run --only`）已在本地逐条跑通 `--leg linux --except browser`，但 Windows runner 的 7z 分支与超时余量需首次 CI 运行确认。
3. 历史归档 `docs/2026-12-12-audit/` 保留旧设计片段不改写；现行 `tools/gates.toml`、`gates.yml` 与文档已同步（`docs --check-commands` 通过）。
4. 未运行线上浏览器全量扫描与部署；不宣称未核证标准符合性。
5. 主题仓首档 `SECURITY-AUDIT-2026-12-24.md` 已落库（`d724a82`）；历史 `SECURITY-AUDIT-2026-12-08/09/23.md` 保留。
