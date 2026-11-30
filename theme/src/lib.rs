//! DTK 主题层。
//!
//! 真值来源：`.reference/dtkgui/src/kernel/dguiapplicationhelper.cpp` L793-867
//! 四张颜色表与派生规则；实现内容见任务账本 T2。

// T2 实现：color（adjustColor/blendColor/toColorType）、palette（四张色表 +
// DPalette 11 扩展角色 + Disabled/Inactive 派生）、theme_json（gpui-kit
// ThemeRegistry JSON 映射）、size_mode（紧凑/普通）。
