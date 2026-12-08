# 变异测试验证（specs/078）

变异体 27，杀死 27，变异分数 100.00%。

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
| L2-task-slug-join | L2 | RS-TASK-SLUG-JOIN | RS-TASK-SLUG-JOIN | — | KILLED |
| L2-zh-abs-write | L2 | RS-ZH-ABS-WRITE | RS-ZH-ABS-WRITE | — | KILLED |
