//! 跨平台用户目录抽象（T2）。
//!
//! 库代码不直接读 `$HOME`：统一走 [`dirs`](https://docs.rs/dirs) 的
//! known-folders 语义 —— Linux 尊重 `XDG_*` 环境变量与
//! `~/.config/user-dirs.dirs`，Windows 用 Known Folders，macOS 用
//! `NSHomeDirectory` 系列约定。返回 `None` 表示当前平台/环境无法确定该
//! 目录，调用方按「不可用」处理（FileDialog 侧栏隐藏、初始目录回退）。
//!
//! 测试不直接测环境探测（并发跑会互相污染），只测注入路径的纯逻辑：
//! [`trash_dir_under`] 与 [`crate::filedialog::FileSidebarKey`] 的
//! resolve 链（见 `filedialog` 测试）。

use std::path::PathBuf;

/// 用户主目录（`$HOME` / `%USERPROFILE%`）。
pub fn home_dir() -> Option<PathBuf> {
    dirs::home_dir()
}

/// 桌面目录。
pub fn desktop_dir() -> Option<PathBuf> {
    dirs::desktop_dir()
}

/// 文档目录。
pub fn documents_dir() -> Option<PathBuf> {
    dirs::document_dir()
}

/// 下载目录。
pub fn downloads_dir() -> Option<PathBuf> {
    dirs::download_dir()
}

/// 图片目录。
pub fn pictures_dir() -> Option<PathBuf> {
    dirs::picture_dir()
}

/// 视频目录。
pub fn videos_dir() -> Option<PathBuf> {
    dirs::video_dir()
}

/// 音乐目录。
pub fn music_dir() -> Option<PathBuf> {
    dirs::audio_dir()
}

/// 回收站（XDG Trash `files` 子目录）。
///
/// 只有 Linux/Unix 有可路径化的回收站约定（`$XDG_DATA_HOME/Trash/files`，
/// 默认 `~/.local/share/Trash/files`）；Windows 回收站与 macOS 废纸篓不是
/// 普通目录，返回 `None`，UI 按「不可用」隐藏。
pub fn trash_dir() -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        // dirs::data_dir = $XDG_DATA_HOME 或 ~/.local/share。
        Some(trash_dir_under(&dirs::data_dir()?))
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// [`trash_dir`] 的可注入核心：给定数据根目录（`$XDG_DATA_HOME` 或
/// `~/.local/share`），返回回收站 files 子目录。
pub fn trash_dir_under(data_home: &std::path::Path) -> PathBuf {
    data_home.join("Trash/files")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_paths_trash_under_data_home() {
        let data = std::path::Path::new("/data-home");
        assert_eq!(
            trash_dir_under(data),
            PathBuf::from("/data-home/Trash/files")
        );
    }

    #[test]
    fn platform_paths_sidebar_availability_matches_trash_dir_platform() {
        // 回收站只在 Linux 可路径化；其余条目全平台可用。
        assert_eq!(
            crate::filedialog::FileSidebarKey::Trash.is_available(),
            cfg!(target_os = "linux")
        );
        assert!(crate::filedialog::FileSidebarKey::Home.is_available());
        assert!(crate::filedialog::FileSidebarKey::Downloads.is_available());
    }

    #[test]
    fn platform_paths_home_dir_resolves_in_dev_environment() {
        // 开发/CI 环境总有 home；只断言成功路径，不依赖具体值。
        assert!(home_dir().is_some());
    }
}
