#!/usr/bin/env bash
# 全量门禁收口 gate-all（T24）—— M6 验收入口。
#
# 汇总本地可执行门禁；跨平台项按 design.md 分工：
#   - 本地/CI 硬门禁：编译 + 单测 + 四个专项 gate（platform/icons/i18n/perf）
#   - Linux 逐像素基准：oracle 管线（显式字体环境），不在本脚本
#   - macOS/Windows 运行冒烟：发布前人工清单（docs/hidpi.md §4）
#
# 用法: bash scripts/gate-all.sh [--skip-release]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

fails=0
run() { # $1=名称 $2=命令...
  local name="$1"; shift
  echo "── $name"
  if "$@"; then
    printf '  \033[32mPASS\033[0m %s\n' "$name"
  else
    printf '  \033[31mFAIL\033[0m %s\n' "$name"
    fails=$((fails + 1))
  fi
}

echo "==================== gate-all ===================="
run "cargo test --workspace"          cargo test --workspace
if [[ "${1:-}" == "--skip-release" ]]; then
  echo "── cargo build --workspace --release (skipped by --skip-release)"
else
  run "cargo build --workspace --release" cargo build --workspace --release
fi
run "gate-platform"                   bash scripts/gate-platform.sh
run "gate-icons"                      bash scripts/gate-icons.sh
run "gate-i18n"                       bash scripts/gate-i18n.sh
run "gate-a11y"                       bash scripts/gate-a11y.sh
run "gate-perf"                       bash scripts/gate-perf.sh

echo "=================================================="
if [[ "$fails" -eq 0 ]]; then
  printf '\033[32mgate-all: PASS\033[0m\n'
  exit 0
else
  printf '\033[31mgate-all: FAIL（%d 项）\033[0m\n' "$fails"
  exit 1
fi
