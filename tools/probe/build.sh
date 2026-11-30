#!/usr/bin/env bash
# build.sh —— 编译 oracle 探针（C++17 + dtk6widget），输出到 /tmp/probe/。
# 用法：bash tools/probe/build.sh your_probe.cpp
set -euo pipefail
mkdir -p /tmp/probe
src="$1"
out="/tmp/probe/$(basename "${src%.cpp}")"
# shim/: dtk6 开发包缺个别大写转发头（如 DThemeManager），探针侧补齐。
shim="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/shim"
g++ -std=c++17 -fPIC -I"$shim" "$src" -o "$out" $(pkg-config --cflags --libs dtk6widget)
echo "built: $out"
