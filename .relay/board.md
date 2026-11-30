# 看板：dtk-gpui

- 状态：active · 阶段：execute
- 当前里程碑：M10
- 任务进度：4/6 done（66%）
- 门禁：proposal approved · plan approved
- 心跳：6s 前 · 渲染：2026-11-30 07:12:55

## 任务

| ID | 任务 | 状态 | 里程碑 | 认领 | 尝试 | 审计 |
|----|------|------|--------|------|------|------|
| T1 | 紧凑 FloatingMessage 高度校准（known-issues 在册）：oracle 探针紧凑模式消息真值（icon 30/按钮 36/内边距随 size_mode 收缩），修 widgets 消息布局 | done | M1 | - | 0 | none |
| T2 | DSpinBox stepper 重排（known-issues 在册）：Qt 形态=编辑区 221+右侧独立 38×38 圆角方钮 caret-up/down 间隙 13/10、高 40；fork/包装 NumberInput 实现按钮排布与数值读写 | done | M1 | - | 0 | none |
| T3 | 横向滚动条 golden 校准（known-issues 在册）：Qt 横向 ScrollBar 真值探针（槽/柄几何与纵向差异），修 widgets 滚动条横向路径 | done | M1 | - | 0 | none |
| T4 | DSearchEdit 补全：空闲态图标+文本居中、聚焦 OutCubic 滑到 x=10 动画、前缀图标 20（PM_LineEditIconSize） | done | M2 | - | 0 | none |
| T5 | 按钮 bevel 1px 顶/底 shade 描边 + 聚焦描边 2px 实边（T37/T38 遗留）：消除 Δ10-13 边缘差与 ring 宽度差 | todo | M2 | - | 4 | none |
| T6 | 第三轮全量回归收尾+归档 | todo | M2 | - | 0 | none |

## 最近轮次

| 轮 | 时间 | 任务 | 退出 | 耗时(s) |
|----|------|------|------|---------|
| 1 | 2026-11-30T06:31:27+08:00 | - | 1 | 7.7 |
| 2 | 2026-11-30T06:31:35+08:00 | - | 1 | 7.9 |
| 3 | 2026-11-30T06:31:43+08:00 | - | 1 | 7.7 |
| 4 | 2026-11-30T06:31:50+08:00 | - | 1 | 7.7 |
| 1 | 2026-11-30T07:12:32+08:00 | T5 | 1 | 8 |
| 2 | 2026-11-30T07:12:40+08:00 | T5 | 1 | 7.7 |
| 3 | 2026-11-30T07:12:47+08:00 | T5 | 1 | 7.7 |
| 4 | 2026-11-30T07:12:55+08:00 | T5 | 1 | 7.6 |

## 审计结论

（尚无审计轮）

## 会话

- #60 `sess_cd4fa35a-60b9-44d2-8f7e-478f7a682114` active 交接 -
- #61 `sess_fc11df35-1603-4988-b5aa-3d847ab8e2ab` active 交接 -
- #62 `sess_0018fc2e-f042-4663-ba23-1c59d040aae3` active 交接 -
