# T054 二进制与垃圾入库门禁（2026-12-02）

- 目标：Rust 构建产物／二进制不得入库；CI 与本地门禁双拦。
- 结论：已落地并验证。

## 1 忽略规则

`.gitignore` 新增：

```
/sep-core/target/
*.exe
*.pdb
*.dll
*.rlib
*.rmeta
*.dSYM/
```

## 2 本地门禁

`tools/check_junk.py` 新增：

- `^sep-core/target/`：Rust 构建目录；
- `\.(exe|pdb|dll|rlib|rmeta)$`：Rust／Windows 二进制或元数据；
- `\.dSYM/`：macOS 调试符号。

## 3 CI 断言

`.github/workflows/rust.yml` 在 checkout 后新增：

```bash
bad=$(git ls-files 'sep-core/target/*' '*.exe' '*.pdb' '*.dll' '*.rlib' '*.rmeta' '*.dSYM/*')
[ -z "$bad" ] || { echo "$bad"; exit 1; }
```

`rules/05/ci-workflows.md` 的 `rust.yml` 行同步 T054 说明。

## 4 验证

| 项 | 结果 |
| ---- | ---- |
| 当前跟踪清单 `git ls-files`（Rust 产物／二进制） | 0 |
| `check_junk.py` 正常树 | 0 命中，退出 0 |
| `git add -f script/tmp/fake.exe` 后 | 1 命中，退出 1（规则 `\.exe$`） |
| 清理后 | 0 命中，退出 0 |
| `rust.yml` YAML 解析 | OK |

## 5 状态

T054 完成；`check_all` 的 junk 门禁已覆盖本地，CI 的 `rust.yml` 覆盖推送侧。
