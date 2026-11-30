//! DTK 图标子系统。
//!
//! 真值来源：`~/work/repo/dde/dtkcore/src/dci/ddcifile.cpp`（容器格式）、
//! `.reference/dtkgui/src/util/ddciicon.cpp`（布局/匹配/渲染）、
//! `.reference/dtkgui/src/util/dicontheme.cpp`（查找链）。实现内容见任务账本 T5-T8。

// T5-T8 实现：dci（容器解析）、layout（包内布局与匹配）、render（webp/alpha8/
// palette 着色）、lookup（三级查找链 + 缓存）、Icon::from_theme 组件。
