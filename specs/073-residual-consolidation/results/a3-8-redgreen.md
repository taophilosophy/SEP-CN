# 073-A3.8 `sep check python-zero` 红→绿演练日志（2026-12-17）

- 装置：临时独立 git 仓 `state/_pz-drill`（已清理），root 经 `cygpath -m` 传入；空冻结清单仅含表头。
- 命令：`sep check --root <tmp> python-zero --json`；退出码 0＝绿、1＝违例。

## 1 绿灯基线

```json
{"ok":true,"exit_code":0,"data":{"ok":true,"tools_py":[],"specs_py":0,"specs_py_outside_frozen":[],"active_ref_hits":0}}
```

## 2 反例 1：`tools/` 下新增 Python（`tools/check_x.py`）

```json
{"ok":false,"exit_code":1,"data":{"ok":false,"tools_py":["tools/check_x.py"],"specs_py":0,"specs_py_outside_frozen":[],"active_ref_hits":0}}
```

## 3 反例 2：未冻结 `specs/foo/bin/oneoff.py`

```json
{"ok":false,"exit_code":1,"data":{"ok":false,"tools_py":[],"specs_py":1,"specs_py_outside_frozen":["specs/foo/bin/oneoff.py"],"active_ref_hits":0}}
```

## 4 反例 3：活跃文档出现 Python 调用

```json
{"ok":false,"exit_code":1,"data":{"ok":false,"tools_py":[],"specs_py":0,"specs_py_outside_frozen":[],"active_ref_hits":1}}
```

## 5 恢复后回绿

```json
{"ok":true,"exit_code":0,"data":{"ok":true,"tools_py":[],"specs_py":0,"specs_py_outside_frozen":[],"active_ref_hits":0}}
```

## 6 真实仓库状态（同命令）

- 2026-12-18 实跑（提交 f134fe984）：`tracked=49497`、`tools_py=[]`、`specs_py=464`、`specs_py_outside_frozen=[]`、`manifest_paths=463`、`active_ref_hits=[]`、`ok=true`、`exit=0`。
- 冻结清单：`specs/073-residual-consolidation/results/py-history-manifest.tsv`（463 数据行＝history 462＋exempt-pdf 1＋active-a3-6 0；generator 自身白名单）。
