//! gallery capture 模块。

use crate::prelude::*;

pub(crate) const WIN_TITLE: &str = "dtk-gpui gallery";

/// 截图模式（`--screenshot`）：冻结页内动画相位，保证回归截图逐像素可复现
/// （Spinner 菊的旋转 / 不确定进度条滑块；其余页面动画本就有确定性相位）。
/// 交互模式保持运行。
pub(crate) static SCREENSHOT_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 立即退出（跳过 libc atexit：部分页面的图形资源在 exit() 的
/// 静态析构阶段会踩内存导致 SIGSEGV，截图模式必须拿到 0 退出码）。
pub(crate) fn exit_immediately(code: i32) -> ! {
    unsafe extern "C" {
        fn _exit(code: i32) -> !;
    }
    unsafe { _exit(code) }
}

/// 渲染稳定后截取本窗口并退出（X11 专用，配 oracle 对照管线）。
pub(crate) fn capture_and_exit(path: String) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(2500));

        let id = Command::new("wmctrl")
            .arg("-l")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| {
                s.lines()
                    .find(|l| l.contains(WIN_TITLE))
                    .and_then(|l| l.split_whitespace().next().map(str::to_owned))
            });
        let Some(id) = id else {
            eprintln!("[gallery] 未找到自身窗口，截图失败");
            exit_immediately(1);
        };

        let geo = Command::new("xwininfo")
            .args(["-id", &id, "-stats"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| {
                let get = |k: &str| {
                    s.lines()
                        .find(|l| l.trim_start().starts_with(k))
                        .and_then(|l| l.split_whitespace().last().and_then(|v| v.parse::<i32>().ok()))
                        .unwrap_or(0)
                };
                (
                    get("Absolute upper-left X"),
                    get("Absolute upper-left Y"),
                    get("Width:"),
                    get("Height:"),
                )
            })
            .unwrap_or((0, 0, 0, 0));
        let (x, y, w, h) = geo;

        // gallery 必须置顶后再截屏：ZCode 等全屏窗口会遮住同一屏幕区域。
        // 先把指针移开避免 hover 态（T27 实测：不置顶会截到宿主窗口；T43 起把指针
        // 移到屏幕右下角，防止列表项等 hover 样式被指针悬停染色）。
        let _ = Command::new("wmctrl").args(["-i", "-r", &id, "-b", "add,above"]).status();
        let _ = Command::new("wmctrl").args(["-i", "-a", &id]).status();
        if let Some(out) = Command::new("xdotool")
            .arg("getdisplaygeometry")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
        {
            let mut it = out.split_whitespace().filter_map(|v| v.parse::<i32>().ok());
            if let (Some(sw), Some(sh)) = (it.next(), it.next()) {
                // 窗口固定在 (0,0) 1000×760：屏幕右下角一定在窗口外
                let _ = Command::new("xdotool")
                    .args(["mousemove", "--sync", &(sw - 3).to_string(), &(sh - 3).to_string()])
                    .status();
            }
        }
        std::thread::sleep(Duration::from_millis(300));

        let _ = std::fs::remove_file(&path);
        let ok = Command::new("scrot")
            .args(["-a", &format!("{x},{y},{w},{h}"), &path])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            eprintln!("[gallery] scrot 截图失败");
            exit_immediately(1);
        }
        println!("[gallery] 已保存截图：{path}");
        exit_immediately(0);
    });
}
