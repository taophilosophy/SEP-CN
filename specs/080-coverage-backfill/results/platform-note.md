# 平台口径记录（080）

同一套测试在 Windows 本地与 Linux CI 的行覆盖统计不同：CI（Ubuntu）通常比本地低约
5–6 个百分点（历史观测：本地 51.75% 时 CI 46.13%）。门限取 **CI Linux 实测值**为准，
本地数字只作趋势参考；本卡不承诺跨平台数字相等。

另：`cargo llvm-cov` 0.9.4 在 `--lcov --output-path` 模式下遇到阈值不满足时静默退出 1；
CI 作业已拆为「先生成 lcov」与「`report --summary-only --fail-under-lines`」两步，
后者会打印 TOTAL 行，保证失败有可读数字。
