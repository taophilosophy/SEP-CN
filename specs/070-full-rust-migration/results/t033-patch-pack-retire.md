# 070 T033：patch_pack 退役处置（2026-12-02）

## 判定

`tools/patch_pack.py` 不迁 Rust，处置为 **retire**（T041 删除）。

依据：

1. **无生产调用**：仓库内引用仅
   - `specs/053-en-template-audit/bin/assembly_pool.py`（规格内装配审计脚本）；
   - `specs/053-en-template-audit/bin/patch_codec.py`（同规格的列式编解码）；
   - `specs/053-en-template-audit/results/patch-col-20261201.json`（一次性结果）；
   - `tools/tests/test_patch_codec.py`（测试）。
   无 `tools/` 生产脚本、workflow、`rules/05` 登记或门禁调用。
2. **权威源是原目录**：`baseline/en-template/assembly-patches/` 一补丁一文件仍是正本；
   列式打包（`assembly-dict.json`＋列式目录）只是体积派生物，不参与转换/校验正确性。
3. **规格局部性**：编解码 `patch_codec.py` 与装配脚本 `assembly_pool.py` 均属
   `specs/053` 的审计工件；把 `tools/patch_pack.py` 迁 Rust 会连带要求迁移规格内
   Python，超出 T033 的 `tools/*.py` 范围，且复活概率低。

## 处置

- `tool-inventory.json` 中 `tools/patch_pack.py` 标 `retire`。
- T041 删除 `tools/patch_pack.py`；`specs/053` 内的 `patch_codec.py`／`assembly_pool.py`
  保留为历史审计工件（不在 T042 的 `tools/*.py` 归零范围）。
- 若未来确需列式打包，按 ADR-0039 重新立卡，先给样本与体积收益，不得直接复用。

## 影响

- T033 剩余收敛为 **divergence 的 `register`／`carry`／`patch`／`list`**（verify 已迁）。
- 不改变 `baseline/en-template/assembly-patches/` 或任何门禁结果。
