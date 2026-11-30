# HANDOFF-014（sess_d5390b48 / 会话 #14 → 下一会话）
日期：2026-11-29  基线：git main @ e1aaa9d（T24）

## 一句话状态
本会话完成 **T24（DCrumbEdit / DKeySequenceEdit / DIpv4LineEdit）**，已提交
`e1aaa9d`。`cargo test -p widgets edits` **27 passed**；widgets **187 passed**；
全 workspace **223 passed**（widgets 187 + icons 19 + theme 17）。MCP
`relay_task_verify T24` 因 runner 持 `.relay/chain.lock` 超时（>600s，T18/T19
同因），按项目先例本地测试后 `relay_task set done` 手动验收。M4 的 6 个任务
（T19–T24）已全部 done；**M4 复选框仍未勾**——验收里的 Window 页依赖 T25 的
窗口壳。下一任务是 **T25（DMainWindow/DTitlebar 完整 + 窗口壳）**，当前 todo。

## 本会话已完成（含证据）
- T24 提交 `e1aaa9d`，7 files / +2417 −24：
  - `widgets/src/edits.rs`（约 2050 行）：
    - DCrumbEdit：`Crumb` / `CrumbEditState`（焦点实体 + on_blur 提交）、
      `CrumbEdit`；纯函数 `crumb_radius_for` / `crumb_panel_margin` /
      `crumb_intrinsic_size` / `crumb_visual_size` / `crumb_gradient` /
      `CrumbTagColor` / `simplify_text` / `split_crumb_text` / `append_crumbs` /
      `remove_crumb_at`。
    - DKeySequenceEdit：`KeySequenceEditState`（录制态 = 显示提示，Qt fastMode
      反转语义）、`KeySequenceEdit`；`qt_modifier_names`（Meta→Ctrl→Alt→Shift）/
      `qt_key_name` / `key_sequence_parts` / `parse_key_sequence` /
      `replace_writing` / `key_label_background` / `key_label_shadow`。
    - DIpv4LineEdit：`Ipv4LineEditState`（`[String;4]` + 段内光标 + 全局光标映射）、
      `Ipv4LineEdit`；`ipv4_segment_is_valid` / `ipv4_text` / `ipv4_from_text` /
      `ipv4_masked_text`；自由函数 `ipv4_focus` / `set_ipv4_masked` /
      `key_sequence_start_recording`。
  - `widgets/src/lib.rs`：`pub mod edits` + 全量 re-export。
  - `gallery/src/main.rs`：EXTRA_PAGES 7 项（新增 **Edits** 页，第 23 项），
    侧边栏注释 22→23；页内含可编辑面包屑（splitter "/"）、只读 tagColor 样例、
    快捷键录制（当前值标签 + 录制/清空）、IPv4 四段（当前值 + 掩码开关 + 重置）。
- 测试：`cargo test -p widgets edits` 27 passed；`cargo test -p widgets` 187；
  `cargo test --workspace` 223。
- oracle（本机 DTK 6.7 / Qt6.7，`/tmp/edits-oracle/probe.cpp`，12pt 字体）：
  - PE_PanelLineEdit：未聚焦 = Button 底 light #E5E5E5 / dark #444444、**无描边**；
    聚焦 = 2px #0081FF/#024CCA 描边，内容位置不变（只画不重排）。
  - DCrumbEdit：面板内边距 7（radius/2+1+2）；QTextDocument margin 4 + 对象
    LeftMargin 4/TopMargin 2 → 标签视觉原点 (15,13)；无 tag 胶囊视觉
    text+2r−2 × fmH+2（26 高），带 tag = text+fmH+r−2 × fmH−2（22 高），
    圆点 20 在 pill x+2、文字紧贴、右内缩 r；面板聚焦 2px 蓝框（oracle 图
    `crumb-focus-light.png`）。
  - DKeySequenceEdit：DKeyLabel 26 高（行高 24+2 边框）、y=5、间距 5、右缘距
    控件 8；浅白/深 #6D6D6D；提示 13px TextTips 右对齐。
  - DIpv4LineEdit：内层 DFrame frameShape=NoFrame、同 Button 底色 → 视觉不可见；
    四段 74/74/75/74 + 5px 点、内缩 4；**整体无焦点蓝框**（子段 noFocusRect）；
    `cursorPosition()` 全局映射 = 段前各计 len+1（oracle "192.168.1.10" → 4）。
  - QKeySequence 修饰键顺序 **Meta→Ctrl→Alt→Shift**（`Meta+Ctrl+A`），
    DTK 再按段替换 Meta→Super。Qt 的 crumb 渐变为随机（实现用确定性轮转）。
- 视觉/交互证据（全部目检，X11 实机不再用 offscreen）：
  - `/tmp/g-edits-light2.png`、`/tmp/g-edits-dark.png`、`/tmp/g-edits-dark-scrolled.png`
  - `/tmp/i-crumb-focus4.png`（聚焦蓝框+光标）、`/tmp/i-crumb-enter.png`
    （"test usr/local" → 两个胶囊）、`/tmp/i-crumb-backspace.png`（退格删尾标签）、
    `/tmp/i-crumb-dblclick2.png`（双击标签回到缓冲）
  - `/tmp/i2-key-clear.png`（清空→提示）、`/tmp/i2-key-altf9_000.png`
    （Alt+Shift+F9 录制 + 蓝框）
  - `/tmp/i-ip-edit.png`（192.168.255.7）、`/tmp/i2-ip-arrows.png`
    （句点跳段 + Right/End → 192.250.10.10）、`/tmp/i-ip-mask2.png`（掩码 •）、
    `/tmp/i2-ip-reset.png`（重置）
  - 并排对照：`/tmp/edits-compare-crumb.png`、`-crumbtag.png`、`-key.png`、
    `-ipv4.png`、`-crumb-dark.png`、`-key-dark.png`
  - oracle 工作目录 `/tmp/edits-oracle/`（probe.cpp/probe + `*-light/dark.png`
    + lightx/darkx.log 逐像素扫描）

## 关键决策与死路（本会话新增）
- **面板底色不用 Base**：三个控件都复刻 PE_PanelLineEdit 的 Button 底、无描边；
  仅 DCrumbEdit 与 DKeySequenceEdit 聚焦时画 2px Highlight，并把 padding 减 1
  保持内容位移为 0。DIpv4LineEdit 整体不画焦点框（DTK 子段 noFocusRect 实测）。
- **DCrumbEdit 不走 QTextDocument**：gpui 无富文本对象接口，改为 flex-wrap
  胶囊 + 尾部单光标；尺寸用 `crumb_intrinsic_size`/`crumb_visual_size` 复刻
  drawObject 的 new_rect 内缩；渐变轮转代替随机；双击标签并入缓冲（Qt 插回
  原位置，已知简化）；失焦 on_blur → commit（对齐 focusOutEvent）。
- **DKeySequenceEdit 录制态是 fastMode 反转**：显示提示 = 等待按键；显示键标签
  = 按键不录制；点击控件回到提示态；「录制」按钮走 focus + start_recording。
  `set_sequence` 先解析再显示；Modifiers 顺序按 Qt6 oracle 校准。
- **DIpv4LineEdit 光标算术直接复刻 Qt**：`global_cursor` / `set_global_cursor`
  （pos>len 时跳过 len+1），左右跨段、段首退格只跳段不删字、数字溢出跳下一
  空段；掩码 `set_masked` 是 gallery 演示扩展（Qt 无 echoMode）。
- **oracle 平台坑（重要）**：`QT_QPA_PLATFORM=offscreen` 下深色主题的
  PE_PanelLineEdit 仍被算成 #E5E5E5（浅色调色板未生效）；必须跑 X11 实机才是
  #444444。以后取色一律 `DISPLAY=:0` 跑 probe。
- relay verify 的 CLI 路径在 runner 持 chain.lock 时会等待 >600s 超时；按
  T18/T19 先例：本地跑 verify 命令 → MCP `relay_task set done`，并在 findings
  记录超时原因（plan.json 的 result 仍留 timeout 尾巴，属已知现象）。

## 下一步精确动作
1. 认领 **T25**：`relay_task_claim T25`（runner 可能已预认领；被拒先
   `relay_status`，同一 runner 就继续做）。读
   `.reference/dtkwidget/src/widgets/dmainwindow.cpp`、`dtitlebar.cpp` +
   private 头 + `dstyle.cpp` 窗口三键/标题栏绘制；verify 命令是
   `cargo test -p widgets window && cargo run -p gallery -- --screenshot /tmp/g-win.png && test -s /tmp/g-win.png`。
   新模块建议 `widgets/src/window.rs`（`mod tests` 天然带 window）。
2. gallery 的 **Window 页**（Qt collections 第 5 页，现在是占位）实现后再判 M4
   验收：ToolTip/Dialog/Window 三页对照通过 → 在 PLAN.md 勾 M4。
3. 之后 T26 DAboutDialog/DLicenseDialog → T27–T29（按 plan.json），最后 16 页
   全回归 + README/使用文档 → M5 完成，写 RELAY:EXIT。
4. 提交前 `cargo test -p widgets`；共享文件（`widgets/src/lib.rs`、
   `gallery/src/main.rs`）只暂存本任务 hunk；完成/上下文将满时做交接三步。

## 风险与阻塞
- runner（`relay.js run --fuse 8 --max 12`）仍持 `.relay/chain.lock`，本会话
  verify 超时即此因；T25 认领/verify 同样需走 MCP + 本地测试。
- `.relay/config.json`、`.relay/runs.jsonl`、`.relay/board.*` 仍是 runner
  产物，未提交（沿用前几任务做法）。
- DCrumbEdit 只支持尾部单光标（无文档内光标/选区/剪贴板）；双击标签并入缓冲
  尾部而非原位置；DKeySequenceEdit 对 Shift+数字的 Qt possibleKeys 怪癖
  （可能产生 Shift+Shift+!）未复刻，实现输出 Shift+!；DIpv4LineEdit 无选区/
  剪贴板；以上均已在模块文档标注。
- gallery 页面滚动位置在状态 notify 后会回到顶部（既有 gpui scroll 行为），
  交互截图时需重新滚动定位。

## 上下文指针
- 视觉基准：`tools/golden/{00-check,02-Slider,06-ToolTip,08-Dialog,15-ImageViewer}.png`
- T24 产物：`widgets/src/edits.rs`、gallery `build_edits_page`
- oracle 工作目录：`/tmp/edits-oracle/`（probe.cpp/probe、`crumb-*.png`、
  `keyseq-*.png`、`ipv4-*.png`、`lightx.log`/`darkx.log`）
- 规格速查：`.relay/PLAN.md`「关键规格速查」新增 DCrumbEdit/DKeySequenceEdit/
  DIpv4LineEdit 条目；决策区新增 T24 决策
- 测试入口：`cargo test -p widgets edits` / `cargo test -p widgets` /
  `cargo test --workspace`
