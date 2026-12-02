#!/usr/bin/env bash
# a11y 静态覆盖门禁（M12/T4）。
#
# 检查项：
#   1. 基础件在位：widgets/src/a11y.rs、lib.rs 注册、docs/a11y.md、实测脚本
#   2. 核心控件注解覆盖：每族最少 role / accessibility_id / label 调用数
#      （源码扫描；inputs 族由 gpui-kit Input 自带 role，只要求 id+label）
#   3. 文案键闭环：a11y.rs 的 KEY_* 常量全部登记进 LABEL_KEYS，且
#      cargo test -p widgets a11y 通过（en/zh-CN 双目录存在、非空、唯一）
#   4. 不做树门禁：scripts/ 与 CI 配置不得依赖 debug_a11y_tree_json
#      （TestPlatform 未实现 a11y_init，树 dump 在 CI 恒为空，见 docs/a11y.md）
#
# 用法: bash scripts/gate-a11y.sh
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

fails=0
ok()  { printf '  \033[32mPASS\033[0m %s\n' "$1"; }
bad() { printf '  \033[31mFAIL\033[0m %s\n' "$1"; fails=$((fails + 1)); }

echo "[gate-a11y] 1/4 基础件在位"
for f in widgets/src/a11y.rs widgets/src/lib.rs scripts/a11y-live-check.py docs/a11y.md; do
  if [[ -s "$f" ]]; then ok "$f"; else bad "$f 缺失"; fi
done
if grep -q '^pub mod a11y;' widgets/src/lib.rs; then
  ok "lib.rs 注册 pub mod a11y"
else
  bad "lib.rs 未注册 pub mod a11y"
fi
if python3 -c "compile(open('scripts/a11y-live-check.py', encoding='utf-8').read(), 'scripts/a11y-live-check.py', 'exec')" 2>/dev/null; then
  ok "a11y-live-check.py 语法"
else
  bad "a11y-live-check.py 语法错误"
fi

echo "[gate-a11y] 2/4 核心控件注解覆盖（源码扫描）"
python3 - <<'PYEOF'
import sys

# 每族最少调用数：role / accessibility_id / label 三件套。
# inputs 族的内核是 gpui-kit Input（role 由组件自持），只要求 id+label。
CHECKS = {
    "widgets/src/buttons.rs":   [("a11y_role(", 6), ("a11y_id(", 6), ("a11y_label(", 6)],
    "widgets/src/selectors.rs": [("a11y_role(", 4), ("a11y_id(", 4), ("a11y_label(", 4)],
    "widgets/src/window.rs":    [("a11y_role(", 3), ("a11y_id(", 3), ("a11y_label(", 2)],
    "widgets/src/inputs.rs":    [("accessibility_id(", 5), ("aria_label(", 5)],
    "widgets/src/dialogs.rs":   [("a11y_role(", 3), ("a11y_id(", 3), ("a11y_label(", 3)],
    "widgets/src/tooltip.rs":   [("a11y_role(", 1), ("a11y_id(", 1), ("a11y_label(", 1)],
    "widgets/src/listview.rs":  [("a11y_role(", 2), ("a11y_id(", 2), ("a11y_label(", 2)],
    "widgets/src/treeview.rs":  [("a11y_role(", 2), ("a11y_id(", 2), ("a11y_label(", 2)],
    "widgets/src/tabbar.rs":    [("a11y_role(", 4), ("a11y_id(", 4), ("a11y_label(", 4)],
    "widgets/src/progress.rs":  [("a11y_role(", 2), ("a11y_id(", 2), ("a11y_label(", 2)],
    "widgets/src/scrollbar.rs": [("a11y_role(", 1), ("a11y_id(", 1), ("a11y_label(", 1)],
    # M14 新增控件：ComboBox（字段/列表/选项）与 Segmented（TabList/Tab）。
    "widgets/src/combobox.rs":  [("a11y_role(", 3), ("a11y_id(", 3), ("a11y_label(", 2)],
    "widgets/src/segmented.rs": [("a11y_role(", 2), ("a11y_id(", 2), ("a11y_label(", 2)],
}

problems = []
for path, pats in CHECKS.items():
    try:
        src = open(path, encoding="utf-8").read()
    except OSError as e:
        problems.append(f"{path}: 读取失败 ({e})")
        continue
    for pat, need in pats:
        got = src.count(pat)
        if got < need:
            problems.append(f"{path}: {pat} {got} < {need}")

if problems:
    for p in problems:
        print(f"  {p}")
    sys.exit(1)
print(f"  {len(CHECKS)} 个核心文件注解数量达标")
PYEOF
if [[ $? -eq 0 ]]; then ok "核心控件注解覆盖"; else bad "注解覆盖不足"; fi

echo "[gate-a11y] 3/4 文案键闭环（KEY_* → LABEL_KEYS → 双目录）"
python3 - <<'PYEOF'
import re, sys

src = open("widgets/src/a11y.rs", encoding="utf-8").read()
consts = dict(re.findall(r'pub const (KEY_[A-Z0-9_]+): &str = "([^"]+)";', src))
m = re.search(r"pub const LABEL_KEYS: &\[&str\] = &\[(.*?)\];", src, re.S)
if not consts or not m:
    print("  无法解析 a11y.rs 的 KEY_* / LABEL_KEYS")
    sys.exit(1)
listed = set(re.findall(r"KEY_[A-Z0-9_]+", m.group(1)))
missing = sorted(set(consts) - listed)
if missing:
    print(f"  KEY 常量未登记进 LABEL_KEYS: {missing}")
    sys.exit(1)
print(f"  {len(consts)} 个 KEY_* 全部登记")
PYEOF
if [[ $? -eq 0 ]]; then ok "KEY_* / LABEL_KEYS 闭环"; else bad "KEY 登记缺失"; fi

LOG=$(mktemp)
if cargo test -p widgets a11y >"$LOG" 2>&1 && grep -q "test result: ok" "$LOG"; then
  ok "cargo test -p widgets a11y"
else
  bad "a11y 单测未过"; tail -8 "$LOG"
fi
rm -f "$LOG"

echo "[gate-a11y] 4/4 不依赖 debug_a11y_tree_json"
hits=$(grep -rn "debug_a11y_tree_json" scripts .github 2>/dev/null | grep -v "gate-a11y.sh" | head -5)
if [[ -z "$hits" ]]; then
  ok "scripts/CI 无 debug_a11y_tree_json 依赖"
else
  printf '%s\n' "$hits"
  bad "CI/脚本出现 debug_a11y_tree_json（TestPlatform 下恒为空，不能做门禁）"
fi

echo
if [[ "$fails" -eq 0 ]]; then
  printf '\033[32mgate-a11y: PASS\033[0m\n'
  exit 0
else
  printf '\033[31mgate-a11y: FAIL（%d 项）\033[0m\n' "$fails"
  exit 1
fi
