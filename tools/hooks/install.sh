#!/usr/bin/env bash
# 安装仓库钩子（2026-12-30）：配 core.hooksPath 指向 tools/hooks/。
#
# 用法：bash tools/hooks/install.sh
#
# 为何用 core.hooksPath 而非拷进 .git/hooks：钩子随仓库版本走，新克隆只需跑一次本脚本，
# 不会出现「本机有效、换机失效」。
set -euo pipefail

repo_root="$(git rev-parse --show-toplevel)"
cd "$repo_root"

git config core.hooksPath tools/hooks
chmod +x tools/hooks/pre-push 2>/dev/null || true

echo "已配 core.hooksPath=tools/hooks"
git config --get core.hooksPath
echo "生效钩子："
ls -1 tools/hooks/ | grep -v install.sh || true
