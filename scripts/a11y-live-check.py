#!/usr/bin/env python3
"""AT-SPI 实测抽查（M12/T4，可选，不进 CI）。

在**真实 DDE 会话**里启动 gallery（或应用）后运行，枚举应用的 AT-SPI 树，
按可访问名 / AccessibleId 抽查核心控件是否暴露。

依赖：python3-pyatspi + 已启用的 a11y bus（DDE 默认开启；裸 Xvfb 需先起
`org.a11y.Bus` 并设置 `QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1` 类似开关，见 docs/a11y.md）。

用法：
    python3 scripts/a11y-live-check.py --app gallery \
        --expect-id dtk.titlebar.close \
        --expect-name 最小化

退出码：0 = 应用与全部期望项都找到；1 = 缺失；2 = 环境缺 pyatspi / a11y bus。
"""
from __future__ import annotations

import argparse
import re
import sys
import time

try:
    import pyatspi  # type: ignore
except ImportError:
    print("[a11y-live] 缺少 python3-pyatspi；安装后重试。", file=sys.stderr)
    sys.exit(2)


def accessible_id(acc) -> str:
    """尽力取 AccessibleId（AT-SPI 2.49+）。

    libatspi 侧是 `org.a11y.atspi.Accessible` 的 `AccessibleId` 属性，
    pyatspi 暴露为 `get_accessible_id()`（没有同名 Python 属性）。
    """
    getter = getattr(acc, "get_accessible_id", None)
    if callable(getter):
        try:
            val = getter()
            if isinstance(val, str) and val:
                return val
        except Exception:
            pass
    for attr in ("accessibleId", "accessible_id", "accessible-id"):
        val = getattr(acc, attr, None)
        if isinstance(val, str) and val:
            return val
    try:
        attrs = acc.getAttributes()
        # pyatspi 在不同版本返回 dict 或 "k:v;k:v" 串。
        if isinstance(attrs, dict):
            for key in ("accessible-id", "accessible_id", "id"):
                if attrs.get(key):
                    return str(attrs[key])
        elif isinstance(attrs, str):
            for part in attrs.split(";"):
                key, _, val = part.partition(":")
                if key in ("accessible-id", "accessible_id", "id") and val:
                    return val
    except Exception:
        pass
    return ""


def walk(acc, depth: int, out: list) -> None:
    try:
        role = acc.getRoleName() or ""
        name = acc.name or ""
        aid = accessible_id(acc)
    except Exception:
        return
    out.append((depth, role, name, aid))
    try:
        count = acc.getChildCount()
    except Exception:
        return
    for i in range(count):
        try:
            child = acc.getChildAtIndex(i)
        except Exception:
            continue
        if child is not None:
            walk(child, depth + 1, out)


def stale_bus_hint() -> str:
    """诊断提示：X11 根窗口 `AT_SPI_BUS` 被陈旧会话（如 Xvfb 调试）覆盖时，
    libatspi 优先连该属性指向的总线，真实会话的应用就看不见了。"""
    import shutil
    import subprocess

    if not shutil.which("xprop"):
        return ""
    try:
        out = subprocess.run(
            ["xprop", "-root", "AT_SPI_BUS"],
            capture_output=True, text=True, timeout=3,
        ).stdout.strip()
    except Exception:
        return ""
    if not out or "not found" in out:
        return ""
    if "xvfb" in out or ".cache/" in out:
        return (
            f"[a11y-live] 提示：X11 根窗口 {out}\n"
            "[a11y-live] 疑似被陈旧 Xvfb 调试环境覆盖（libatspi 优先使用它），"
            "与真实 a11y bus 不一致。恢复示例：\n"
            '  xprop -root -f AT_SPI_BUS 8s -set AT_SPI_BUS "unix:path='
            '$XDG_RUNTIME_DIR/at-spi/bus_0"'
        )
    return f"[a11y-live] 当前 X11 AT_SPI_BUS：{out}"


def find_application(pattern, timeout: float):
    deadline = time.monotonic() + timeout
    while True:
        try:
            desktop = pyatspi.Registry.getDesktop(0)
            for app in desktop:
                if app is None:
                    continue
                try:
                    if pattern.search(app.name or ""):
                        return app
                except Exception:
                    continue
        except Exception as exc:  # a11y bus 未起来时 getDesktop 可能抛错
            print(f"[a11y-live] desktop 枚举失败：{exc}", file=sys.stderr)
        if time.monotonic() >= deadline:
            return None
        time.sleep(0.5)


def main() -> int:
    parser = argparse.ArgumentParser(description="AT-SPI 可访问性抽查")
    parser.add_argument("--app", default="gallery", help="应用名正则（默认 gallery）")
    parser.add_argument("--timeout", type=float, default=5.0, help="等待应用出现的秒数")
    parser.add_argument("--expect-id", action="append", default=[], help="期望的 AccessibleId（可重复）")
    parser.add_argument("--expect-name", action="append", default=[], help="期望的可访问名（可重复）")
    parser.add_argument("--dump", action="store_true", help="打印整棵树的 role/name/id")
    args = parser.parse_args()

    app = find_application(re.compile(args.app, re.I), args.timeout)
    if app is None:
        print(f"[a11y-live] 未找到应用：{args.app}", file=sys.stderr)
        hint = stale_bus_hint()
        if hint:
            print(hint, file=sys.stderr)
        return 1

    rows: list = []
    walk(app, 0, rows)
    if args.dump:
        for depth, role, name, aid in rows:
            print(f"{'  ' * depth}{role}\t{name}\t{aid}")

    ids = {aid for _, _, _, aid in rows if aid}
    names = {name for _, _, name, _ in rows if name}
    missing = [x for x in args.expect_id if x not in ids]
    missing += [x for x in args.expect_name if x not in names]
    if missing:
        print(f"[a11y-live] 缺失：{missing}", file=sys.stderr)
        print(f"[a11y-live] 已见 id={sorted(ids)}; name={sorted(names)}", file=sys.stderr)
        return 1

    print(f"[a11y-live] OK：{app.name} 共 {len(rows)} 个节点，期望项全部命中")
    return 0


if __name__ == "__main__":
    sys.exit(main())
