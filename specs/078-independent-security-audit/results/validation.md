# 变异测试验证（specs/078）

变异体 41，杀死 41，变异分数 100.00%。

**规则覆盖率**：审计器实际产出 13 条可检验规则（另有 3 条人工发现不适用变异样本），其中 13 条有样本覆盖，覆盖率 100.00%。

| 用例 | 层 | 期望规则 | active 命中 | inactive 命中 | 判定 |
| ---- | -- | ---- | ---- | ---- | ---- |
| L1-eval | L1 | PY-SINK-EVAL | PY-SINK-EVAL | — | KILLED |
| L1-exec | L1 | PY-SINK-EXEC | PY-SINK-EXEC | — | KILLED |
| L1-os-system | L1 | PY-SINK-OS-SYSTEM | PY-SINK-OS-SYSTEM | — | KILLED |
| L1-subprocess-shell | L1 | PY-SINK-SUBPROCESS-RUN | PY-SHELL-FSTRING, PY-SINK-SUBPROCESS-RUN | — | KILLED |
| L1-pickle | L1 | PY-SINK-PICKLE-LOADS | PY-SINK-PICKLE-LOADS | — | KILLED |
| L1-yaml | L1 | PY-SINK-YAML-LOAD | PY-SINK-YAML-LOAD | — | KILLED |
| L1-tls-unverified | L1 | PY-TLS-UNVERIFIED | PY-TLS-UNVERIFIED | — | KILLED |
| L1-tls-verify-off | L1 | PY-TLS-VERIFY-OFF | PY-TLS-VERIFY-OFF | — | KILLED |
| L1-path-write | L1 | PY-PATH-WRITE | PY-PATH-WRITE | PY-PATH-WRITE-GUARDED | KILLED |
| L1-mktemp | L1 | PY-TEMPFILE-MKTEMP | PY-TEMPFILE-MKTEMP | — | KILLED |
| L1-hardcoded-secret | L1 | PY-HARDCODED-SECRET | PY-HARDCODED-SECRET | — | KILLED |
| L2-unsafe | L2 | RS-UNSAFE | RS-UNSAFE | — | KILLED |
| L2-shell-command | L2 | RS-SHELL-COMMAND | RS-SHELL-COMMAND | — | KILLED |
| L2-env | L2 | RS-ENV | RS-ENV | — | KILLED |
| L3-ci-expr | L3 | CI-EXPR-UNTRUSTED | CI-EXPR-UNTRUSTED | — | KILLED |
| L3-ci-action-tag | L3 | CI-ACTION-TAG | CI-ACTION-TAG | — | KILLED |
| L3-ci-perm | L3 | CI-PERM-WRITE-ALL | CI-PERM-WRITE-ALL | — | KILLED |
| L3-ci-self-hosted | L3 | CI-SELF-HOSTED | CI-SELF-HOSTED | — | KILLED |
| L5-jwt | L5 | SEC-JWT | SEC-HIGH-ENTROPY, SEC-JWT | — | KILLED |
| L5-private-key | L5 | SEC-PRIVATE-KEY | SEC-PRIVATE-KEY | — | KILLED |
| L5-aws | L5 | SEC-AWS-KEY | SEC-AWS-KEY | — | KILLED |
| L6-ps-invoke | L6 | PS-INVOKE-EXPR | PS-INVOKE-EXPR | — | KILLED |
| L6-sh-eval | L6 | SH-EVAL | SH-EVAL | — | KILLED |
| L4-time | L4 | SUP-RS-KNOWN | SUP-RS-KNOWN | — | KILLED |
| L1-task-slug-join | L1 | PY-TASK-SLUG-JOIN | PY-TASK-SLUG-JOIN | — | KILLED |
| L2-task-slug-join | L2 | RS-TASK-SLUG-JOIN | RS-TASK-SLUG-JOIN | RS-TASK-SLUG-JOIN-GUARDED | KILLED |
| L2-zh-abs-write | L2 | RS-ZH-ABS-WRITE | RS-ZH-ABS-WRITE | — | KILLED |
| L3-ci-expr-trusted | L3 | CI-EXPR-TRUSTED | CI-EXPR-TRUSTED | — | KILLED |
| L1-path-write-guarded | L1 | PY-PATH-WRITE-GUARDED | PY-PATH-WRITE-GUARDED | — | KILLED |
| L1-subprocess-popen | L1 | PY-SINK-SUBPROCESS-POPEN | PY-SINK-SUBPROCESS-POPEN | — | KILLED |
| L1-dunder-import | L1 | PY-SINK-__IMPORT__ | PY-SINK-__IMPORT__ | — | KILLED |
| L2-expect | L2 | RS-EXPECT | RS-EXPECT | — | KILLED |
| L2-fs-write | L2 | RS-FS-WRITE | RS-FS-WRITE | — | KILLED |
| L6-ps-remove-var | L6 | PS-REMOVE-VAR | PS-REMOVE-VAR | — | KILLED |
| L5-high-entropy | L5 | SEC-HIGH-ENTROPY | SEC-HIGH-ENTROPY | — | KILLED |
| L2-unwrap | L2 | RS-UNWRAP | RS-UNWRAP | — | KILLED |
| L2-slug-guard-comment | L2 | RS-TASK-SLUG-JOIN | RS-TASK-SLUG-JOIN | RS-TASK-SLUG-JOIN-GUARDED | KILLED |
| L2-path-guard-comment | L2 | RS-ZH-ABS-WRITE | RS-ZH-ABS-WRITE | — | KILLED |
| L1-slug-guard-comment | L1 | PY-TASK-SLUG-JOIN | PY-TASK-SLUG-JOIN | PY-TASK-SLUG-JOIN-GUARDED | KILLED |
| L2-task-slug-valid-guard | L2 | RS-TASK-SLUG-JOIN-GUARDED | RS-TASK-SLUG-JOIN-GUARDED | — | KILLED |
| L2-zh-abs-write-valid-guard | L2 | RS-ZH-ABS-WRITE-GUARDED | RS-ZH-ABS-WRITE-GUARDED | — | KILLED |
