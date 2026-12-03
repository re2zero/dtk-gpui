//! filedialog 页（控件陈列）。

use crate::prelude::*;
use crate::app::Gallery;

/// FileDialog 页：DFileDialog（T27）——DDE 文件对话框外观复刻 + 实时目录驱动。
///
/// 视觉对照：collections 的 `DFileDialog_1.png`（无格式行）/ `_2.png`（格式行），
/// 组件 native 1074×658，gallery 0.72 预览。交互：侧栏切换目录、返回/前进、
/// 单击选中、双击文件夹进入 / 文件接受、文件名输入与清除、三视图切换、
/// 格式过滤轮换、取消/保存关闭（关闭后显示重开按钮）。
pub(crate) fn build_filedialog_page(g: &Gallery, p: &theme::Palette) -> gpui_kit::AnyElement {
    use gpui_kit::{div, px, IntoElement, Styled};

    let filters = fd_filters();
    let (visible, _) = fd_visible(g);

    let dialog = FileDialog::new("demo-filedialog")
        .mode(g.fd_mode)
        .entries(visible)
        .sidebar_index(g.fd_sidebar)
        .selected(g.fd_selected)
        .view(g.fd_view)
        .filename_input(g.fd_filename.clone())
        // 选择目录模式没有"格式"概念（DDE：目录对话框不显示过滤行）。
        .filters(if g.fd_mode == FileDialogMode::Directory {
            Vec::new()
        } else {
            filters
        })
        .filter_index(g.fd_filter)
        .scale(0.72)
        .history_state(g.fd_hist.can_back(), g.fd_hist.can_forward())
        .on_sidebar({
            let h = g.handle.clone();
            move |index, _window, cx| {
                let _ = h.update(cx, |g, cx| {
                    let Some(key) = FileSidebarKey::from_index(index) else {
                        return;
                    };
                    g.fd_sidebar = index;
                    match key.resolve_path(&g.fd_home) {
                        Some(path) if path.exists() => g.fd_navigate(path, true, cx),
                        Some(path) => {
                            g.fd_status =
                                SharedString::from(format!("目录不存在：{}", path.display()));
                            cx.notify();
                        }
                        None => {
                            // 平台不可用条目（如非 Linux 的回收站）不导航。
                            cx.notify();
                        }
                    }
                });
            }
        })
        .on_select({
            let h = g.handle.clone();
            move |index, window, cx| {
                let _ = h.update(cx, |g, cx| {
                    let (visible, _) = fd_visible(g);
                    let Some(entry) = visible.get(index) else {
                        return;
                    };
                    g.fd_selected = Some(index);
                    if !entry.is_dir() {
                        let name = entry.name.clone();
                        g.fd_filename
                            .update(cx, |state, cx| state.set_value(name, window, cx));
                    }
                    cx.notify();
                });
            }
        })
        .on_activate({
            let h = g.handle.clone();
            move |index, _window, cx| {
                let _ = h.update(cx, |g, cx| {
                    let (visible, _) = fd_visible(g);
                    let Some(entry) = visible.get(index) else {
                        return;
                    };
                    if entry.is_dir() {
                        let path = entry.path.clone();
                        // 双击进入的目录不一定对应侧栏项：清空选中态。
                        g.fd_sidebar = usize::MAX;
                        g.fd_navigate(path, true, cx);
                    } else {
                        g.fd_status = SharedString::from(format!(
                            "已选择：{}",
                            entry.path.display()
                        ));
                        g.fd_open = false;
                        cx.notify();
                    }
                });
            }
        })
        .on_navigate_history({
            let h = g.handle.clone();
            move |back, _window, cx| {
                let _ = h.update(cx, |g, cx| {
                    let target = if back {
                        g.fd_hist.back().map(|p| p.to_path_buf())
                    } else {
                        g.fd_hist.forward().map(|p| p.to_path_buf())
                    };
                    if let Some(path) = target {
                        g.fd_navigate(path, false, cx);
                    }
                });
            }
        })
        .on_home({
            let h = g.handle.clone();
            move |_window, cx| {
                let _ = h.update(cx, |g, cx| {
                    let home = g.fd_home.clone();
                    g.fd_sidebar = 1;
                    g.fd_navigate(home, true, cx);
                });
            }
        })
        .on_close({
            let h = g.handle.clone();
            move |_window, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_open = false;
                    g.fd_status = SharedString::from("已关闭（DFileDialog close）");
                    cx.notify();
                });
            }
        })
        .on_cancel({
            let h = g.handle.clone();
            move |_window, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_open = false;
                    g.fd_status = SharedString::from("已取消（QDialog::Rejected）");
                    cx.notify();
                });
            }
        })
        .on_accept({
            let h = g.handle.clone();
            move |_window, cx| {
                let _ = h.update(cx, |g, cx| {
                    let path = if g.fd_mode == FileDialogMode::Directory {
                        g.fd_hist.current().map(|p| p.to_path_buf())
                    } else {
                        let name = g.fd_filename.read(cx).value();
                        let dir = g.fd_hist.current().map(|p| p.to_path_buf());
                        joined_path(dir.as_deref().unwrap_or_else(|| std::path::Path::new("")), &name)
                            .or_else(|| {
                                g.fd_selected
                                    .and_then(|i| fd_visible(g).0.get(i).map(|e| e.path.clone()))
                            })
                    };
                    g.fd_status = match path {
                        Some(path) => SharedString::from(format!(
                            "{}：{}",
                            file_accept_text(g.fd_mode),
                            path.display()
                        )),
                        None => SharedString::from("未选择文件或未输入文件名"),
                    };
                    g.fd_open = false;
                    cx.notify();
                });
            }
        })
        .on_view_mode({
            let h = g.handle.clone();
            move |view, _window, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_view = view;
                    g.fd_status = SharedString::from(format!(
                        "视图：{}（{} 项）",
                        match view {
                            FileViewMode::Icon => "图标",
                            FileViewMode::List => "列表",
                            FileViewMode::Detail => "详情",
                        },
                        fd_visible(g).0.len()
                    ));
                    cx.notify();
                });
            }
        })
        .on_filter({
            let h = g.handle.clone();
            move |index, _window, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_filter = index;
                    g.fd_selected = None;
                    let filter = fd_filters().get(index).map(|f| f.label.clone());
                    g.fd_status = SharedString::from(format!(
                        "格式：{} · {} 项（文件夹始终显示）",
                        filter.map(|f| f.to_string()).unwrap_or_default(),
                        fd_visible(g).0.len()
                    ));
                    cx.notify();
                });
            }
        })
        .on_clear_filename({
            let h = g.handle.clone();
            move |window, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_filename
                        .update(cx, |state, cx| state.set_value("", window, cx));
                    cx.notify();
                });
            }
        })
        .on_search({
            let h = g.handle.clone();
            move |_window, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_status = SharedString::from(
                        "搜索钮：DDE 文件对话框的搜索面板不在本任务范围（仅图标态）",
                    );
                    cx.notify();
                });
            }
        })
        .into_any_element();

    let mode_toggle = {
        let h = g.handle.clone();
        // 保存 → 打开 → 选择目录 → 保存（三种模式的标题/标签/主按钮文案都能看到）。
        let next = match g.fd_mode {
            FileDialogMode::SaveFile => FileDialogMode::OpenFile,
            FileDialogMode::OpenFile => FileDialogMode::Directory,
            FileDialogMode::Directory => FileDialogMode::SaveFile,
        };
        PushButton::new("filedialog-mode", format!("切换为{}", next.title())).on_click(
            move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_mode = next;
                    g.fd_status = SharedString::from(format!("模式：{}", next.title()));
                    cx.notify();
                });
            },
        )
    };

    let body: gpui_kit::AnyElement = if g.fd_open {
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(dialog)
            .child(label_caption(
                "DFileDialog · native 1074×658 / 预览 0.72 · 侧栏 · 图标网格 · 文件名编辑 · 取消/保存",
                p,
            ))
            .into_any_element()
    } else {
        let reopen = {
            let h = g.handle.clone();
            PushButton::new("filedialog-reopen", "重新打开 DFileDialog").on_click(move |_, _, cx| {
                let _ = h.update(cx, |g, cx| {
                    g.fd_open = true;
                    g.fd_status = SharedString::from(format!(
                        "{} · {} 项",
                        g.fd_hist
                            .current()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default(),
                        fd_visible(g).0.len()
                    ));
                    cx.notify();
                });
            })
        };
        div()
            .flex()
            .flex_row()
            .gap(px(8.))
            .child(div().w(px(220.)).child(reopen))
            .into_any_element()
    };

    div()
        .id("filedialog-page")
        // gpui：auto 高度下不产生滚动区域，显式高度与 sidebar 一致。
        .h_full()
        .flex_1()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(10.))
        .overflow_y_scroll()
        .child(
            div()
                .text_size(px(20.))
                .text_color(p.text_title().to_hsla())
                .child("FileDialog"),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(p.text_tips().to_hsla())
                .child(
                    "DFileDialog（dtkwidget 仅对 QFileDialog 做薄封装，可见 UI 由 DDE 平台主题渲染）按 collections 截图复刻：\
                     工具条 58（home / 返回前进 / 搜索·三视图·关闭）、侧栏 163.5（11 项·42.25 行高，选中蓝胶囊）、\
                     图标卡片 198×197.5、页脚 143/197（计数+143×29 滑杆 / 标题 53 / 文件名编辑+清除 / 取消·保存 / 格式行）。",
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(p.text().to_hsla())
                        .child(format!(
                            "模式：{} · 侧栏：{}",
                            g.fd_mode.title(),
                            FileSidebarKey::from_index(g.fd_sidebar)
                                .map(|k| widgets::i18n::t(k.label_key()))
                                .unwrap_or_else(|| "（自定义目录）".to_owned())
                        )),
                )
                .child(mode_toggle),
        )
        .child(
            div()
                .text_size(px(12.))
                .text_color(p.text_tips().to_hsla())
                .child(g.fd_status.clone()),
        )
        .child(body)
        .into_any_element()
}

/// FileDialog 页的格式过滤（Qt nameFilter 语义；"所有文件"匹配全部）。
fn fd_filters() -> Vec<FileFilter> {
    vec![
        FileFilter::parse("图片文件 (*.png *.jpg *.jpeg *.webp *.svg)"),
        FileFilter::parse("文本文件 (*.txt *.md *.rs *.toml *.json)"),
        FileFilter::parse("所有文件"),
    ]
}

/// 当前过滤下可见的条目及其在 `fd_entries` 中的下标。
fn fd_visible(g: &Gallery) -> (Vec<FileEntry>, Vec<usize>) {
    let filters = fd_filters();
    let filter = filters.get(g.fd_filter).cloned();
    let indices = filter_entry_indices(&g.fd_entries, filter.as_ref());
    let entries = indices
        .iter()
        .filter_map(|i| g.fd_entries.get(*i).cloned())
        .collect();
    (entries, indices)
}
