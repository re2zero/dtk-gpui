#!/usr/bin/env bash
# i18n 门禁 gate-i18n（T20）—— M5/M6 适用。
#
# 检查项：
#   1. 目录文件在位：widgets/locales/{en,zh-CN}.yml，含 `_version: 1`
#   2. 键集一致：en 与 zh-CN 的 key 集完全相等（缺译/多译都算失败）
#   3. 值非空：所有 key 两语言都有非空翻译
#   4. 接线证据：cargo test -p widgets i18n_keys_exist（双目录存在性 + zh 基线）
#
# 用法: bash scripts/gate-i18n.sh
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

fails=0
ok()  { printf '  \033[32mPASS\033[0m %s\n' "$1"; }
bad() { printf '  \033[31mFAIL\033[0m %s\n' "$1"; fails=$((fails + 1)); }

echo "[gate-i18n] 1/4 目录文件在位"
for f in widgets/locales/en.yml widgets/locales/zh-CN.yml; do
  if [[ -s "$f" ]] && grep -q '^_version: 1' "$f"; then
    ok "$f"
  else
    bad "$f 缺失或缺 _version: 1"
  fi
done

echo "[gate-i18n] 2/4 键集一致 + 值非空"
python3 - <<'PYEOF'
import re, sys
def keys_of(path):
    ks = {}
    for line in open(path, encoding="utf-8"):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        m = re.match(r'^([A-Za-z0-9_.\-]+):\s*"(.*)"\s*$', line)
        if m:
            ks[m.group(1)] = m.group(2)
    return ks
en = keys_of("widgets/locales/en.yml")
zh = keys_of("widgets/locales/zh-CN.yml")
problems = []
if not en or not zh:
    problems.append("目录为空（解析失败？）")
only_en = set(en) - set(zh)
only_zh = set(zh) - set(en)
if only_en:
    problems.append(f"仅 en 有: {sorted(only_en)}")
if only_zh:
    problems.append(f"仅 zh-CN 有: {sorted(only_zh)}")
empty = [k for k in set(en) & set(zh) if not en[k].strip() or not zh[k].strip()]
if empty:
    problems.append(f"空翻译: {sorted(empty)}")
if problems:
    for p in problems:
        print(f"  {p}")
    sys.exit(1)
print(f"  键集一致（{len(en)} keys），值均非空")
PYEOF
if [[ $? -eq 0 ]]; then ok "键集一致"; else bad "键集/值校验失败"; fi

echo "[gate-i18n] 3/4 接线测试（i18n_keys_exist）"
LOG=$(mktemp)
if cargo test -p widgets i18n_keys_exist >"$LOG" 2>&1 && grep -q "test result: ok" "$LOG"; then
  ok "i18n_keys_exist"
else
  bad "接线测试未过"; tail -5 "$LOG"
fi

echo "[gate-i18n] 4/4 语义抽查（zh-CN = 旧中文基线）"
if python3 - <<'PYEOF'
import re, sys
def val(path, key):
    for line in open(path, encoding="utf-8"):
        m = re.match(rf'^{re.escape(key)}:\s*"(.*)"\s*$', line.strip())
        if m:
            return m.group(1)
    return None
checks = [
    ("dtk.dialog.ok", "确定"),
    ("dtk.dialog.cancel", "取消"),
    ("dtk.file_dialog.sidebar.home", "主文件夹"),
    ("dtk.file_dialog.sidebar.trash", "回收站"),
]
bad = [(k, val("widgets/locales/zh-CN.yml", k), want)
       for k, want in checks if val("widgets/locales/zh-CN.yml", k) != want]
if bad:
    for k, got, want in bad:
        print(f"  {k}: {got!r} != 基线 {want!r}")
    sys.exit(1)
PYEOF
then ok "基线值抽查"; else bad "基线值漂移"; fi
rm -f "$LOG"

echo
if [[ "$fails" -eq 0 ]]; then
  printf '\033[32mgate-i18n: PASS\033[0m\n'
  exit 0
else
  printf '\033[31mgate-i18n: FAIL（%d 项）\033[0m\n' "$fails"
  exit 1
fi
