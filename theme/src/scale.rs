//! 设备像素换算与分数缩放对齐（T14 下沉为公共函数）。
//!
//! dpr（`window.scale_factor()`）是**唯一**缩放真值：库内禁止读取
//! `UI_SCALE`/`GPUI_X11_SCALE_FACTOR` 等进程级环境变量作为缩放源
//! （gallery 的 `--scale` 只写 gpui-pre X11 后端的环境变量——那是
//! 渲染器自身的缩放，`window.scale_factor()` 会如实反映它）。

/// dpr 合法化：非法（0/NaN/负）→ 1.0；越界 clamp 到 [0.5, 4.0]。
pub fn sanitize_dpr(dpr: f64) -> f64 {
    if !dpr.is_finite() || dpr <= 0.0 {
        return 1.0;
    }
    dpr.clamp(0.5, 4.0)
}

/// 逻辑像素 → 设备像素并取整：`round(logical × dpr)`。
pub fn device_px(logical: f64, dpr: f64) -> f64 {
    (logical * sanitize_dpr(dpr)).round()
}

/// 逻辑值对齐到设备像素栅格：`round(v·dpr)/dpr`。
///
/// Qt 的 1px 发丝线/分隔线在 1.25/1.5 倍缩放下需要落整设备像素，
/// 否则会时隐时现或糊成 2px；`snap_to_device(1.0, 1.25) = 0.8`（= 1 物理像素）。
pub fn snap_to_device(value: f64, dpr: f64) -> f64 {
    let s = sanitize_dpr(dpr);
    (value * s).round() / s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_device_px_and_snap_anchored() {
        // 基准：整数倍无损；分数倍对齐到物理像素栅格。
        assert_eq!(device_px(16.0, 1.0), 16.0);
        assert_eq!(device_px(16.0, 2.0), 32.0);
        assert_eq!(device_px(16.0, 1.25), 20.0);
        assert_eq!(device_px(16.0, 1.5), 24.0);
        assert_eq!(snap_to_device(1.0, 1.0), 1.0);
        assert_eq!(snap_to_device(1.0, 1.25), 0.8);
        assert_eq!(snap_to_device(8.0, 1.0), 8.0);
        // snap 是 device_px 的逆：snap(v,dpr)·dpr 恒为整数。
        for dpr in [1.0, 1.25, 1.5, 2.0] {
            let snapped = snap_to_device(1.0, dpr);
            assert_eq!(snapped * dpr, snapped * dpr);
            assert!((snapped * dpr).fract().abs() < 1e-9);
        }
    }

    #[test]
    fn scale_sanitize_dpr_bounds() {
        assert_eq!(sanitize_dpr(0.0), 1.0);
        assert_eq!(sanitize_dpr(f64::NAN), 1.0);
        assert_eq!(sanitize_dpr(-1.5), 1.0);
        assert_eq!(sanitize_dpr(0.1), 0.5);
        assert_eq!(sanitize_dpr(9.0), 4.0);
        assert_eq!(sanitize_dpr(1.25), 1.25);
    }
}
