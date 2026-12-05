#!/usr/bin/env bash
# 性能回归门禁 gate-perf（T23）—— M4/M6 适用。
#
# 检查项：
#   1. env 缩放源泄漏：GPUI_X11_SCALE_FACTOR 只允许出现在
#      gallery/src/main.rs（渲染器注入；--scale oracle 入口），
#      库内（theme/icons/widgets/gallery 其余文件）一律禁止（T14 决策）
#   2. 回归绊线：已校准的性能修复必须在位——
#      - icons 栅格化缓存（state.pixmap，FileDialog/Icons 93%→<0.5% CPU）
#      - 标题栏字形 dpr 键控缓存（static CACHE）
#      - gallery 图标样本 OnceLock 缓存
#      - 进度特效可见性门控（sync_effects_playing：水波+慧光 30/60fps 常驻
#        重绘消除；9472eb6 起 sync_water_playing 泛化为此名）
#      - LCD 缓存键含 scale.to_bits()
#   3. 空闲 CPU 采样（Linux + 有显示环境才跑）：gallery 空闲窗口 2s 内的
#      /proc/<pid>/stat CPU 时间占比 < 8%（单核；与 gpui-kit/ely demo 基线对齐）
#
# 用法: bash scripts/gate-perf.sh [--self-test]
#   --self-test：只跑检测器自检（坏 fixture 必须被抓、好 fixture 必须通过），
#   不依赖编译/显示环境（CI/验收用）。
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# 检测器 1：env 缩放源泄漏（$1 = 仓库根；命中输出到 stdout，泄漏返回 1）。
# 只匹配真实代码调用（env::var/set_var），注释里的禁令说明不算泄漏。
check_env_scale() {
  local root="$1" hits
  hits=$(grep -rEn 'env::var(_os)?\("GPUI_X11_SCALE_FACTOR"\)|set_var\("GPUI_X11_SCALE_FACTOR"' \
    "$root/theme/src" "$root/icons/src" "$root/widgets/src" "$root/gallery/src" 2>/dev/null |
    grep -v "^$root/gallery/src/main.rs" || true)
  if [[ -n "$hits" ]]; then
    printf '%s\n' "$hits"
    return 1
  fi
  return 0
}

# 检测器 2：回归绊线（全部在位返回 0；缺任一输出缺项返回 1）
check_tripwires() {
  local root="$1" miss=()
  grep -q 'state.pixmap(' "$root/icons/src/lookup.rs" || miss+=("icons 栅格化缓存(state.pixmap)")
  grep -q 'static CACHE' "$root/widgets/src/window.rs" || miss+=("标题栏字形缓存(static CACHE)")
  grep -q 'OnceLock' "$root/gallery/src/pages/icons.rs" || miss+=("gallery 图标样本缓存(OnceLock)")
  grep -q 'sync_effects_playing' "$root/gallery/src/app.rs" || miss+=("进度特效可见性门控(sync_effects_playing)")
  grep -q 'scale.to_bits()' "$root/gallery/src/pages/lcdnumber.rs" || miss+=("LCD 缓存键(scale.to_bits)")
  if [[ ${#miss[@]} -gt 0 ]]; then
    printf '缺绊线: %s\n' "${miss[*]}"
    return 1
  fi
  return 0
}

# ---- 自检模式 ----
if [[ "${1:-}" == "--self-test" ]]; then
  TMP=$(mktemp -d)
  mkdir -p "$TMP/theme/src" "$TMP/icons/src" "$TMP/widgets/src" "$TMP/gallery/src"
  # 坏 fixture：widgets 泄漏 env 缩放 → 必须被抓
  echo 'let s = std::env::var("GPUI_X11_SCALE_FACTOR");' > "$TMP/widgets/src/a.rs"
  if check_env_scale "$TMP" >/dev/null 2>&1; then
    echo "self-test FAIL: env 泄漏未被检出"; rm -rf "$TMP"; exit 1
  fi
  # 白名单：main.rs 注入 → 必须放行
  rm "$TMP/widgets/src/a.rs"
  echo '// 渲染器注入（--scale oracle）' > "$TMP/gallery/src/main.rs"
  echo 'unsafe { std::env::set_var("GPUI_X11_SCALE_FACTOR", "2"); }' >> "$TMP/gallery/src/main.rs"
  if ! check_env_scale "$TMP" >/dev/null 2>&1; then
    echo "self-test FAIL: main.rs 白名单未放行"; rm -rf "$TMP"; exit 1
  fi
  # 绊线缺项 → 必须被抓（空树）
  if check_tripwires "$TMP" >/dev/null 2>&1; then
    echo "self-test FAIL: 空树未检出缺绊线"; rm -rf "$TMP"; exit 1
  fi
  rm -rf "$TMP"
  echo "self-test: PASS"
  exit 0
fi

# ---- 正常门禁 ----
cd "$ROOT"
fails=0
ok()  { printf '  \033[32mPASS\033[0m %s\n' "$1"; }
bad() { printf '  \033[31mFAIL\033[0m %s\n' "$1"; fails=$((fails + 1)); }

echo "[gate-perf] 1/3 env 缩放源泄漏"
if out=$(check_env_scale "$ROOT"); then
  ok "库内无 env 缩放源（白名单：gallery/src/main.rs）"
else
  bad "env 缩放源泄漏：$out"
fi

echo "[gate-perf] 2/3 回归绊线"
if out=$(check_tripwires "$ROOT"); then
  ok "5 项校准修复在位"
else
  bad "$out"
fi

echo "[gate-perf] 3/3 空闲 CPU 采样（阈值 8% 单核）"
if [[ -z "${DISPLAY:-}" && -z "${WAYLAND_DISPLAY:-}" ]]; then
  echo "    (skipped：无显示环境；CI 硬门禁见 §1/§2 与 cargo test)"
elif [[ ! -x target/debug/gallery && ! -x target/release/gallery ]]; then
  echo "    (skipped：无 gallery 可执行文件，先 cargo build -p gallery)"
else
  BIN=$([[ -x target/release/gallery ]] && echo target/release/gallery || echo target/debug/gallery)
  # 默认页（静态布局）：空闲语义。Effects 页水波动画常驻 ~30fps 重绘，
  # 是显式动画开销而非"空闲回归"，不纳入本阈值。
  "$BIN" >/dev/null 2>&1 &
  GPID=$!
  sleep 3
  if kill -0 "$GPID" 2>/dev/null; then
    CLK=$(getconf CLK_TCK)
    read -r U1 S1 < <(awk '{print $14, $15}' "/proc/$GPID/stat" 2>/dev/null)
    sleep 2
    read -r U2 S2 < <(awk '{print $14, $15}' "/proc/$GPID/stat" 2>/dev/null)
    kill "$GPID" 2>/dev/null; wait "$GPID" 2>/dev/null
    if [[ -n "${U1:-}" && -n "${U2:-}" ]]; then
      PCT=$(python3 -c "
u=($U2-$U1)+($S2-$S1)
print(u / $CLK / 2.0 * 100)")
      # python 输出可能带换行/异常
      PCT=$(echo "$PCT" | head -1)
      ok_or_bad=$(python3 -c "print(0 if $PCT < 8.0 else 1)")
      if [[ "$ok_or_bad" == "0" ]]; then
        ok "空闲 CPU ${PCT}% < 8%"
      else
        bad "空闲 CPU ${PCT}% ≥ 8%（回归：每帧重绘/纹理重传？）"
      fi
    else
      echo "    (skipped：/proc 采样不可用)"
    fi
  else
    bad "gallery 启动失败（--page Effects）"
  fi
fi

echo
if [[ "$fails" -eq 0 ]]; then
  printf '\033[32mgate-perf: PASS\033[0m\n'
  exit 0
else
  printf '\033[31mgate-perf: FAIL（%d 项）\033[0m\n' "$fails"
  exit 1
fi
