# 黄金测试（契约测试）框架

064 T001–T004（R0）。用途：在把 Python 工具迁往 Rust（或任何重写）之前，先把现行行为录成可回放的契约；迁移后逐案例回放，差异即红。

## 目录

```
tools/golden/
  run_golden.py          录制／回放器
  README.md              本文件
  fixtures/fake_tool.py  正反例用假工具
  cases/<case>/
    meta.json            案例定义（命令、比对方式、动态字段）
    expected.json        录制结果（回放比对基准）
```

## meta.json

| 字段 | 必填 | 说明 |
| ---- | ---- | ---- |
| `name` | 是 | 案例名，与目录同名；`^[A-Za-z0-9][A-Za-z0-9._-]*$` |
| `command` | 是 | argv 列表；首项 `python`／`python3` 运行时替换为当前解释器；Rust 契约轨道留空数组 `[]`（A3.1c 换轨后 53 例均无 Python 命令，回放由 `sep_command` 驱动） |
| `compare_mode` | 是 | `byte`／`canonical-json`／`artifacts` |
| `exit_code` | 是 | 期望退出码（录制时写入 expected，meta 中仅为声明） |
| `result_schema` | 否 | 结果结构说明（人读；机检由比对承担） |
| `artifacts` | 否 | `artifacts` 模式要比对的文件（相对仓库根） |
| `dynamic_fields` | 否 | `canonical-json` 模式剔除的字段，点路径；`a[].b` 表示数组每项 |
| `float_tolerance` | 否 | 浮点绝对容差；默认 0，不擅自容忍 |
| `sep_command` | 否 | Rust 回放的 `sep` argv（不含 `--json`）；缺此项即“未映射”，`sep golden --check-map` 报红 |
| `env` | 否 | 追加环境变量；Rust 进程内回放不支持带 `env` 的案例 |
| `timeout` | 否 | 秒，默认 600；Rust 进程内回放只能事后判定 |
| `recorded_at`／`commit`／`tool_version`／`platform` | 录制时写 | 证据元数据，不参与比对 |

## expected.json

- `exit_code`：录制时的退出码。
- `byte` 模式：`stdout`／`stderr` 各为 `{"text": "..."}` 或 `{"b64": "..."}`（非 UTF-8 时）。
- `canonical-json` 模式：`stdout_json`（原始 JSON 值）＋`stderr_text`（非空才比对）。
- `artifacts` 模式：`artifacts` 为 `{相对路径: sha256}`。

## 比对语义

1. **byte**：仅用于声明 byte-contract 的输出；stdout／stderr 逐字节相等。
2. **canonical-json**：先 `json.loads`，再按键序归一（`sort_keys`）；剔除 `dynamic_fields` 后深度比较。键序变化不误红；时间戳等动态字段须显式登记才剔除。
3. **artifacts**：逐文件 sha256；文件缺失或哈希不同即红。
4. 浮点只按 `float_tolerance` 比较；未声明即精确相等。

## 用法

```bash
python tools/golden/run_golden.py --list
python tools/golden/run_golden.py --record check_doc_size
python tools/golden/run_golden.py check_doc_size
python tools/golden/run_golden.py --all

# Rust 回放（070-5 T040；比对 envelope data／exit_code，不比对 stderr）
cd sep-core && cargo build
./target/debug/sep golden --list --json
./target/debug/sep golden --check-map --json
./target/debug/sep golden check_doc_size --json
./target/debug/sep golden --all --json
```

Rust 回放以各案例 `meta.json` 的 `sep_command` 为映射，进程内走与 CLI 相同的
clap 解析和调度；`dynamic_fields` 双侧剔除后深度比对 `data`，退出码比对
`envelope.exit_code`。与 Python 回放器的显式差异见
`specs/070-full-rust-migration/results/070-5/golden-map.md` §2。

## 已录案例

| 案例 | 模式 | 说明 |
| ---- | ---- | ---- |
| `check_doc_size` | canonical-json | `--json` 输出；`scanned` 为动态字段，`violations` 集合为契约 |

## 纪律

- 录制只跑现行实现，不改工具行为；若工具无结构化输出，先加 `--json`（T003 判例：`check_doc_size`）。
- 回放只读；不得在回放时写仓库文件（artifact 案例除外，由被测工具自身写）。
- 每个迁移项至少一个案例；差异清单为空才可声称等价（064 验收门第 2 条）。
- `--record` 会更新 `meta.json` 的 `recorded_at`／`commit`／`tool_version`／`platform`；提交时一并入库，作为证据。
