// t53_icon_dump.cpp —— 先导探针：DWaterProgress 用的 "water_front" 图标
// 在不同目标尺寸下的实际栅格形态（判定 QSvgRenderer 是否保持宽高比）。
//
// 用法：/tmp/probe/t53_icon_dump /tmp/probe/out53icon [--dark]
#include "probe_lib.h"

#include <QDir>
#include <QImage>
#include <QPainter>

#include <DIconTheme>

DGUI_USE_NAMESPACE

// 取 alpha>128 的列范围 / 每列首个不透明行 y。
static void profile(const char *tag, const QImage &img) {
    int first_col = -1, last_col = -1;
    int top_min = 1 << 30, top_max = -1;
    for (int x = 0; x < img.width(); ++x) {
        int top = -1;
        for (int y = 0; y < img.height(); ++y) {
            if (qAlpha(img.pixel(x, y)) > 128) {
                top = y;
                break;
            }
        }
        if (top >= 0) {
            if (first_col < 0) first_col = x;
            last_col = x;
            top_min = qMin(top_min, top);
            top_max = qMax(top_max, top);
        }
    }
    printf("[%s] %dx%d opaque cols=%d..%d topY min=%d max=%d\n", tag,
           img.width(), img.height(), first_col, last_col, top_min, top_max);
    // 打印若干列波峰 y（含 alpha 值），便于与我们的 WAVE_Y_TABLE 对比。
    printf("  columns:");
    int cols[9] = {0, 1, 10, 50, 100, 200, 300, 400, 500};
    for (int i = 0; i < 9; ++i) {
        int x = cols[i];
        if (x >= img.width()) continue;
        int top = -1;
        for (int y = 0; y < img.height(); ++y)
            if (qAlpha(img.pixel(x, y)) > 0) { top = y; break; }
        int alpha = top >= 0 ? qAlpha(img.pixel(x, top)) : 0;
        printf(" x=%d:y=%d(a=%d)", x, top, alpha);
    }
    printf("\n");
}

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    QString out_png;
    bool dark = false;
    if (!probe_args(argc, argv, &out_png, &dark))
        return 2;
    probe_set_theme(dark);
    QDir().mkpath(out_png);

    QIcon icon = DIconTheme::findQIcon("water_front");
    printf("icon null=%d builtin=%d xdg=%d\n", icon.isNull(), DIconTheme::isBuiltinIcon(icon),
           DIconTheme::isXdgIcon(icon));
    printf("availableSizes:");
    for (const QSize &s : icon.availableSizes())
        printf(" %dx%d", s.width(), s.height());
    printf("\n");
    for (QSize req : {QSize(750, 165), QSize(500, 110), QSize(490, 108), QSize(383, 115)}) {
        QSize actual = icon.actualSize(req);
        printf("actualSize(%dx%d) = %dx%d\n", req.width(), req.height(), actual.width(),
               actual.height());
        QImage img(req, QImage::Format_ARGB32_Premultiplied);
        img.fill(Qt::transparent);
        QPainter p(&img);
        icon.paint(&p, QRect(QPoint(0, 0), req));
        p.end();
        const QString path = out_png + QString("/wave_%1x%2.png").arg(req.width()).arg(req.height());
        img.save(path);
        printf("saved %s\n", path.toLocal8Bit().constData());
        profile(qPrintable(QString("front %1x%2").arg(req.width()).arg(req.height())), img);
    }

    QIcon back = DIconTheme::findQIcon("water_back");
    printf("back icon null=%d builtin=%d xdg=%d\n", back.isNull(),
           DIconTheme::isBuiltinIcon(back), DIconTheme::isXdgIcon(back));
    QImage img(750, 165, QImage::Format_ARGB32_Premultiplied);
    img.fill(Qt::transparent);
    QPainter p(&img);
    back.paint(&p, QRect(0, 0, 750, 165));
    p.end();
    img.save(out_png + "/wave_back_750x165.png");
    profile("back 750x165", img);
    return 0;
}
