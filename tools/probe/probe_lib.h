// probe_lib.h —— DTK C++ oracle 探针公共库（第二轮逐控件校准 T37+ 共用）。
//
// 编译：bash tools/probe/build.sh your_probe.cpp   → /tmp/probe/your_probe
// 运行：/tmp/probe/your_probe <out.png> [--dark]   → grab 控件到 PNG + 可选逐像素 dump
//
// 事实依据（第一轮已验证）：
// - DApplication + DGuiApplicationHelper::setPaletteType(LightType/DarkType)
// - 不 show 也能 QWidget::grab()；DDialog 类需 show()+processEvents 后 grab
// - offscreen 平台深色会算错（#E5E5E5），必须走本机 X11
// - DApplication 会压 qInfo，需 QT_LOGGING_RULES="*=true" 才看日志
#pragma once

#include <QApplication>
#include <QImage>
#include <QPixmap>
#include <QWidget>
#include <cstdio>
#include <cstring>
#include <dguiapplicationhelper.h>
#include <dapplication.h>
// dtk6widget 无伞头文件且无 dpushbutton.h（经 dsuggestbutton.h 传递引入）；
// DCheckBox/DRadioButton 是 QCheckBox/QRadioButton 的 typedef（dwidgetstype.h），
// 由 QtWidgets 提供。缺的控件在各探针里补 <dxxx.h>。
#include <dsuggestbutton.h>
#include <dwarningbutton.h>
#include <diconbutton.h>
#include <dtoolbutton.h>
#include <dbuttonbox.h>
#include <dfloatingbutton.h>
#include <dcommandlinkbutton.h>
#include <dswitchbutton.h>
#include <dslider.h>
#include <dprogressbar.h>
#include <dspinner.h>
#include <dframe.h>
#include <ddialog.h>
#include <dinputdialog.h>
#include <dlineedit.h>
#include <dtextedit.h>
#include <dspinbox.h>
#include <dstyle.h>
#include <dstyleoption.h>

DWIDGET_USE_NAMESPACE

// 命令行解析：argv[1]=输出 png，--dark 深色
inline bool probe_args(int argc, char **argv, QString *out_png, bool *dark) {
    *dark = false;
    if (argc < 2) {
        fprintf(stderr, "用法: %s <out.png> [--dark]\n", argv[0]);
        return false;
    }
    *out_png = QString::fromLocal8Bit(argv[1]);
    for (int i = 2; i < argc; ++i)
        if (strcmp(argv[i], "--dark") == 0)
            *dark = true;
    return true;
}

inline void probe_set_theme(bool dark) {
    DGuiApplicationHelper::instance()->setPaletteType(
        dark ? DGuiApplicationHelper::DarkType : DGuiApplicationHelper::LightType);
}

// 抓控件存 PNG（不 show；需要布局的控件先 resize 再 grab）
inline bool probe_grab(QWidget *w, const QString &png, int w_px = -1, int h_px = -1) {
    if (w_px > 0)
        w->resize(w_px, h_px > 0 ? h_px : w_px);
    QPixmap pm = w->grab();
    QImage img = pm.toImage();
    // 与 Qt golden 同口径：alpha 合成到白底（Qt 截图管道 scrot 是合成的屏幕，
    // 探针透明底控件统一垫白底便于逐像素对比）
    QImage flat(img.size(), QImage::Format_RGB32);
    flat.fill(0xFFFFFFFF);
    for (int y = 0; y < img.height(); ++y)
        for (int x = 0; x < img.width(); ++x) {
            QColor c = img.pixelColor(x, y);
            if (c.alpha() < 255) {
                qreal a = c.alphaF();
                c.setRed(int(c.red() * a + 255 * (1 - a)));
                c.setGreen(int(c.green() * a + 255 * (1 - a)));
                c.setBlue(int(c.blue() * a + 255 * (1 - a)));
                c.setAlpha(255);
            }
            flat.setPixelColor(x, y, c);
        }
    if (!flat.save(png)) {
        fprintf(stderr, "保存失败: %s\n", png.toLocal8Bit().constData());
        return false;
    }
    printf("saved %s %dx%d\n", png.toLocal8Bit().constData(), flat.width(), flat.height());
    return true;
}

// 逐行 run 分析：输出每行「颜色变化点」的 (x, 旧色, 新色)，用于定位边框/圆角/配色。
// 用法：probe_runs(png, y0, y1) —— 打印 y0..y1 行的水平扫描变化点。
inline void probe_runs(const QString &png, int y0, int y1) {
    QImage img(png);
    for (int y = y0; y <= y1 && y < img.height(); ++y) {
        QRgb prev = img.pixel(0, y);
        for (int x = 1; x < img.width(); ++x) {
            QRgb c = img.pixel(x, y);
            if (c != prev) {
                printf("y=%d x=%d %06X -> %06X\n", y, x,
                       unsigned(prev & 0xFFFFFF), unsigned(c & 0xFFFFFF));
                prev = c;
            }
        }
    }
}
