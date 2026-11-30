//! DTK 图标子系统。
//!
//! 真值来源：`~/work/repo/dde/dtkcore/src/dci/ddcifile.cpp`（容器格式）、
//! `.reference/dtkgui/src/util/ddciicon.cpp`（布局/匹配/渲染）、
//! `.reference/dtkgui/src/util/dicontheme.cpp`（查找链）。

pub mod dci;
pub mod layout;
pub mod lookup;
pub mod render;
