#!/usr/bin/env bash
# 图标门禁 gate-icons（T13）—— M3/M6 适用。
#
# 检查项：
#   1. MANIFEST.json 逐项 sha256/大小与实际字节一致（与 icons/build.rs 同规则，
#      python 复核不依赖编译）
#   2. 引用全覆盖：widgets/gallery 引用的图标名全部内嵌（referenced_icons_are_bundled）
#      + 内嵌表一致（bundled_manifest）
#   3. 空环境完整性：清空 HOME/DSG_DATA_DIRS/XDG_* 后图标测试仍绿
#      （内嵌路径不碰环境变量——跨平台一致渲染的硬前提）
#   4. 体积预算：内嵌合计 ≤ 4 MiB（DCI 多尺寸容器，见 docs/icon-assets.md）
#
# 用法: bash scripts/gate-icons.sh
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

fails=0
ok()  { printf '  \033[32mPASS\033[0m %s\n' "$1"; }
bad() { printf '  \033[31mFAIL\033[0m %s\n' "$1"; fails=$((fails + 1)); }

echo "[gate-icons] 1/4 manifest sha256/大小复核"
if python3 - <<'PYEOF'
import hashlib, json, sys
from pathlib import Path
m = json.loads(Path("icons/assets/MANIFEST.json").read_text())
bad = 0
print(f"  [manifest] {len(m['icons'])} 项")
for e in m["icons"]:
    p = Path("icons/assets") / e["file"]
    if not p.exists():
        print(f"  missing: {e['file']}"); bad += 1; continue
    data = p.read_bytes()
    if len(data) != e["bytes"] or hashlib.sha256(data).hexdigest() != e["sha256"]:
        print(f"  mismatch: {e['file']}"); bad += 1
sys.exit(1 if bad else 0)
PYEOF
then ok "字节真值一致（数量见上）"; else bad "manifest 校验不符"; fi

echo "[gate-icons] 2/4 引用全覆盖 + 内嵌表一致"
# 注：不用 `cargo test | grep -q`——grep -q 早退触发 SIGPIPE，pipefail 会误判。
LOG=$(mktemp)
if cargo test -p icons referenced_icons_are_bundled >"$LOG" 2>&1 \
   && cargo test -p icons bundled_manifest >>"$LOG" 2>&1 \
   && grep -q "test result: ok" "$LOG"; then
  ok "referenced_icons_are_bundled + bundled_manifest"
else
  bad "引用覆盖/内嵌表测试未过（tail $LOG）"; tail -5 "$LOG"
fi

echo "[gate-icons] 3/4 空环境完整性（无 HOME/DSG/XDG）"
if env -u HOME -u DSG_DATA_DIRS -u XDG_DATA_HOME -u XDG_DATA_DIRS \
   cargo test -p icons >"$LOG" 2>&1 && grep -q "test result: ok" "$LOG"; then
  ok "空环境图标完整"
else
  bad "空环境测试未过（内嵌路径不应依赖环境变量）"; tail -5 "$LOG"
fi
rm -f "$LOG"

echo "[gate-icons] 4/4 体积预算 ≤ 4 MiB"
total=$(python3 -c "
import json
m=json.load(open('icons/assets/MANIFEST.json'))
print(sum(e['bytes'] for e in m['icons']))")
if [[ "$total" -le $((4 * 1024 * 1024)) ]]; then
  ok "内嵌合计 $((total / 1024)) KiB"
else
  bad "内嵌合计 $((total / 1024)) KiB 超预算 4 MiB"
fi

echo
if [[ "$fails" -eq 0 ]]; then
  printf '\033[32mgate-icons: PASS\033[0m\n'
  exit 0
else
  printf '\033[31mgate-icons: FAIL（%d 项）\033[0m\n' "$fails"
  exit 1
fi
