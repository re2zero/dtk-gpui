// t53_effects.cpp —— DCircleProgress / DWaterProgress / DTickEffect 逐像素真值（T53）。
//
// 用法：
//   /tmp/probe/t53_effects /tmp/probe/out53 [--dark]
// 输出 PNG（目录下，文件名已含主题后缀）：
//   circle-default-{light,dark}.png   100×100 lineWidth 3  默认 cyan/darkCyan 无文本
//   circle-click-{light,dark}.png     120×120 lineWidth 6  accent/Obvious 文本 "40%"
//   circle-thick-{light,dark}.png     100×100 lineWidth 8  TextWarning/Obvious "30%"+"下载中"(13px)
//   water-150/120/100-{light,dark}.png 指定 33ms tick 相位的水波（Window 底合成）
//   tick-t0-{light,dark}.png           DTickEffect 相位 0（主副本 0 / 副副本 −w）
//   tick-live-*.png                    DTickEffect 运行中采样（终端打印相位）
// 终端打印：圆环 QRect/角度/笔帽、标签几何与字体、水波相位/气泡/文本盒/阴影剖面、
// 跑马灯动画相位与整数吸附。
//
// 真值要点见 PLAN「T53 决策」（本探针输出的实测结论）。
#include "probe_lib.h"

#include <QDir>
#include <QElapsedTimer>
#include <QFontInfo>
#include <QFontMetrics>
#include <QImage>
#include <QLabel>
#include <QPainter>
#include <QThread>
#include <QTimer>
#include <QVBoxLayout>

#include <dcircleprogress.h>
#include <dtickeffect.h>
#include <dwaterprogress.h>
#include <DPalette>

DWIDGET_USE_NAMESPACE

static int g_bg = 248;
static bool g_dark = false;

// 把控件 grab 合成到父底色（grab 的透明区按 Window 色填充，与 gallery 页面底同）。
static bool save_over(QWidget *w, const QString &png) {
    QImage img = w->grab().toImage();
    QImage flat(img.size(), QImage::Format_RGB32);
    for (int y = 0; y < img.height(); ++y) {
        for (int x = 0; x < img.width(); ++x) {
            QColor c = img.pixelColor(x, y);
            qreal a = c.alphaF();
            flat.setPixelColor(x, y,
                               QColor(int(c.red() * a + g_bg * (1 - a)),
                                      int(c.green() * a + g_bg * (1 - a)),
                                      int(c.blue() * a + g_bg * (1 - a))));
        }
    }
    bool ok = flat.save(png);
    printf("saved %s %dx%d\n", png.toLocal8Bit().constData(), flat.width(), flat.height());
    return ok;
}

static void dump_label(const char *tag, QLabel *lab) {
    QFontInfo fi(lab->font());
    QFontMetrics fm(lab->font());
    QColor col = lab->palette().color(QPalette::WindowText);
    printf("[%s] label geom=(%d,%d %dx%d) sizeHint=%dx%d visible=%d text='%s' "
           "px=%d fmH=%d asc=%d desc=%d color=rgba(%d,%d,%d,%d)\n",
           tag, lab->x(), lab->y(), lab->width(), lab->height(), lab->sizeHint().width(),
           lab->sizeHint().height(), int(lab->isVisible()), qPrintable(lab->text()),
           fi.pixelSize(), fm.height(), fm.ascent(), fm.descent(), col.red(), col.green(),
           col.blue(), col.alpha());
}

// 圆环逐行剖面：经过中心的竖直线/水平线上的颜色变化点（用于半径/线宽）。
static void dump_ring_profile(const char *tag, QWidget *w) {
    QImage img = w->grab().toImage().convertToFormat(QImage::Format_RGB32);
    const int cx = img.width() / 2, cy = img.height() / 2;
    printf("[%s ring vertical @x=%d] ", tag, cx);
    QRgb prev = img.pixel(cx, 0);
    printf("y0=%06X", unsigned(prev & 0xFFFFFF));
    for (int y = 1; y < img.height(); ++y) {
        QRgb c = img.pixel(cx, y);
        if (c != prev) {
            printf(" | y%d %06X->%06X", y, unsigned(prev & 0xFFFFFF), unsigned(c & 0xFFFFFF));
            prev = c;
        }
    }
    printf("\n[%s ring horizontal @y=%d] ", tag, cy);
    prev = img.pixel(0, cy);
    printf("x0=%06X", unsigned(prev & 0xFFFFFF));
    for (int x = 1; x < img.width(); ++x) {
        QRgb c = img.pixel(x, cy);
        if (c != prev) {
            printf(" | x%d %06X->%06X", x, unsigned(prev & 0xFFFFFF), unsigned(c & 0xFFFFFF));
            prev = c;
        }
    }
    printf("\n");
}

// 角度 θ（屏幕坐标：0=3 点、90=6 点）方向的半径扫描：从中心向外打印变化点。
static void dump_ray(const char *tag, QWidget *w, double deg) {
    QImage img = w->grab().toImage().convertToFormat(QImage::Format_RGB32);
    const double cx = img.width() / 2.0, cy = img.height() / 2.0;
    const double a = deg * M_PI / 180.0;
    printf("[%s ray %.1f°] ", tag, deg);
    QRgb prev = 0;
    bool started = false;
    for (double r = 0; r < std::max(img.width(), img.height()) / 2.0 + 2; r += 0.5) {
        int x = int(cx + r * std::cos(a));
        int y = int(cy + r * std::sin(a));
        if (x < 0 || y < 0 || x >= img.width() || y >= img.height())
            break;
        QRgb c = img.pixel(x, y);
        if (!started) {
            prev = c;
            printf("r%.1f=%06X", r, unsigned(c & 0xFFFFFF));
            started = true;
        } else if (c != prev) {
            printf(" | r%.1f %06X->%06X", r, unsigned(prev & 0xFFFFFF), unsigned(c & 0xFFFFFF));
            prev = c;
        }
    }
    printf("\n");
}

// ---------------------------------------------------------------------------
// DCircleProgress
// ---------------------------------------------------------------------------

static void circle_case(const QString &dir, const char *name, int w, int h, int lw, int value,
                        const QColor &chunk, const QColor &bg, const QString &text,
                        const QString &bottom, int label_px) {
    auto *c = new DCircleProgress;
    c->setFixedSize(w, h);
    c->setLineWidth(lw);
    c->setChunkColor(chunk);
    c->setBackgroundColor(bg);
    c->setValue(value);
    if (!text.isEmpty())
        c->setText(text);
    if (!bottom.isEmpty()) {
        c->bottomLabel()->setText(bottom);
        c->bottomLabel()->show();
    }
    if (label_px > 0) {
        QFont f = c->topLabel()->font();
        f.setPixelSize(label_px);
        c->topLabel()->setFont(f);
        c->bottomLabel()->setFont(f);
    }
    // 失焦窗口的 QWidget::palette() 解析到 Inactive 组（T38 教训）——标签显式
    // 固化 Active 组，与 gallery（活动窗口）同色。
    for (QLabel *lab : {c->topLabel(), c->bottomLabel()}) {
        QPalette pal = lab->palette();
        pal.setColor(QPalette::Inactive, QPalette::WindowText,
                     pal.color(QPalette::Active, QPalette::WindowText));
        pal.setColor(QPalette::Disabled, QPalette::WindowText,
                     pal.color(QPalette::Active, QPalette::WindowText));
        lab->setPalette(pal);
    }
    c->show();
    QCoreApplication::processEvents();
    printf("== circle %s %dx%d lw=%d value=%d chunk=%s bg=%s labelPx=%d\n", name, w, h, lw, value,
           qPrintable(chunk.name(QColor::HexArgb)), qPrintable(bg.name(QColor::HexArgb)),
           label_px);
    dump_label(name, c->topLabel());
    dump_label(name, c->bottomLabel());
    dump_ring_profile(name, c);
    // value=40 → 前景终点 54°（屏幕坐标，90 起点顺时针 144°），背景终点 −126°。
    dump_ray(name, c, 90.0);
    dump_ray(name, c, 54.0);
    dump_ray(name, c, 54.5);
    dump_ray(name, c, -126.0);
    dump_ray(name, c, 180.0);
    save_over(c, dir + QString("/circle-%1-%2.png").arg(name).arg(g_dark ? "dark" : "light"));
    c->hide();
    delete c;
}

static void probe_circles(const QString &dir) {
    QColor accent = DGuiApplicationHelper::instance()->applicationPalette().color(QPalette::Highlight);
    printf("palette Highlight=%s\n", qPrintable(accent.name(QColor::HexArgb)));
    QColor obvious = DGuiApplicationHelper::instance()->applicationPalette().color(DPalette::ObviousBackground);
    QColor warning = DGuiApplicationHelper::instance()->applicationPalette().color(DPalette::TextWarning);
    DPalette p;
    Q_UNUSED(p);
    printf("ObviousBackground=%s TextWarning=%s\n", qPrintable(obvious.name(QColor::HexArgb)),
           qPrintable(warning.name(QColor::HexArgb)));

    circle_case(dir, "default", 100, 100, 3, 40, QColor(Qt::cyan), QColor(Qt::darkCyan),
                QString(), QString(), 0);
    // gallery circle-click：120 / lw6 / **主题 Highlight**（亮 #1f6ee7 / 暗 #024cca）/ Obvious / "40%"
    circle_case(dir, "click", 120, 120, 6, 40, accent, obvious, "40%", QString(), 0);
    // gallery circle-thick：100 / lw8 / TextWarning / Obvious / "30%"+"下载中" / 13px
    circle_case(dir, "thick", 100, 100, 8, 30, warning, obvious, "30%", QString::fromUtf8("下载中"),
                13);
}

// ---------------------------------------------------------------------------
// DWaterProgress
// ---------------------------------------------------------------------------

// 手动推进 33ms 定时器到指定 tick 数后冻结。
static void run_ticks(DWaterProgress *w, int ticks) {
    QTimer *timer = w->findChild<QTimer *>();
    if (!timer) {
        printf("!! water timer not found\n");
        return;
    }
    int count = 0;
    QObject::connect(timer, &QTimer::timeout, [&count] { ++count; });
    w->start();
    QElapsedTimer et;
    et.start();
    while (count < ticks && et.elapsed() < 60000) {
        QCoreApplication::processEvents(QEventLoop::AllEvents, 5);
        QThread::msleep(1);
    }
    w->stop();
}

static void probe_water_one(const QString &dir, int size, int value, int ticks, int label_px) {
    auto *w = new DWaterProgress;
    w->setFixedSize(size, size);
    w->setValue(value);
    if (label_px > 0)
        w->setFont([&] { QFont f = w->font(); f.setPixelSize(label_px); return f; }());
    run_ticks(w, ticks);
    QImage img = w->grab().toImage();
    printf("== water %d value=%d ticks=%d\n", size, value, ticks);
    printf("  widget=%dx%d sizeHint=%dx%d fontPx=%d fmH=%d desc=%d\n", w->width(), w->height(),
           w->sizeHint().width(), w->sizeHint().height(), QFontInfo(w->font()).pixelSize(),
           QFontMetrics(w->font()).height(), QFontMetrics(w->font()).descent());
    // 文本盒几何（复刻 paint 里的公式）。
    {
        QFontMetrics fm(w->font());
        int sz_h = size, sz_w = size;
        if (value == 100) {
            int px = sz_h * 35 / 100;
            QFont f = w->font();
            f.setPixelSize(px);
            QFontMetrics fm2(f);
            QSize ts = fm2.size(Qt::TextSingleLine | Qt::AlignCenter, QString::number(value));
            int aw = qMax(ts.width(), sz_w * 60 / 100);
            int ah = qMax(ts.height(), sz_h * 35 / 100);
            QRect r(0, 0, aw, ah);
            r.moveCenter(QPoint(sz_w / 2, sz_h / 2));
            printf("  text100 px=%d fontText=%dx%d rect=(%d,%d %dx%d)\n", px, ts.width(),
                   ts.height(), r.x(), r.y(), r.width(), r.height());
        } else {
            int px = sz_h * 40 / 100;
            QFont f = w->font();
            f.setPixelSize(px);
            QFontMetrics fm2(f);
            QSize ts = fm2.size(Qt::TextSingleLine | Qt::AlignCenter, QString::number(value));
            int aw = qMax(ts.width(), sz_w * 45 / 100);
            int ah = qMax(ts.height(), sz_h * 40 / 100);
            QRect r(0, 0, aw, ah);
            r.moveCenter(QPoint(sz_w / 2, sz_h / 2));
            r.moveLeft(int(sz_w * 0.45 * 0.5));
            QFont pf = w->font();
            pf.setPixelSize(px / 2);
            QFontMetrics pfm(pf);
            int design_height = sz_h * 20 / 100;
            int pah = qMax(pfm.height(), design_height);
            int descent_diff = fm2.descent() - pfm.descent();
            QRect pr(QPoint(r.right(), r.bottom() - descent_diff - pah),
                     QPoint(r.right() + int(sz_w * 0.2), r.bottom() - descent_diff));
            printf("  text px=%d fontText=%dx%d rect=(%d,%d %dx%d) percent px=%d h=%d "
                   "rect=(%d,%d %dx%d) descentDiff=%d\n",
                   px, ts.width(), ts.height(), r.x(), r.y(), r.width(), r.height(), px / 2,
                   pah, pr.x(), pr.y(), pr.width(), pr.height(), descent_diff);
        }
    }
    // 纵向/横向剖面：中心列与中心行（水色/阴影边界）。
    {
        QImage g = img.convertToFormat(QImage::Format_RGB32);
        const int c = size / 2;
        printf("  center col y=0..16:");
        for (int y = 0; y < 17 && y < size; ++y) printf(" %3d", qRed(g.pixel(c, y)));
        printf("\n  center col y=size-17..size-1:");
        for (int y = size - 17; y < size; ++y) printf(" %3d", qRed(g.pixel(c, y)));
        printf("\n  center row x=0..16:");
        for (int x = 0; x < 17; ++x) printf(" %3d", qRed(g.pixel(x, c)));
        printf("\n  center row x=size-17..size-1:");
        for (int x = size - 17; x < size; ++x) printf(" %3d", qRed(g.pixel(x, c)));
        printf("\n");
    }
    save_over(w, dir + QString("/water-%1-%2.png").arg(size).arg(g_dark ? "dark" : "light"));
    w->hide();
    delete w;
}

static void probe_waters(const QString &dir) {
    // 相位与 gallery 截图模式对齐：91 ticks = 3003ms（150 主）、183 ticks = 6039ms
    // （120 冻结）、273 ticks = 9009ms（100）。
    probe_water_one(dir, 150, 60, 91, 0);
    probe_water_one(dir, 120, 99, 183, 0);
    probe_water_one(dir, 100, 100, 273, 0);
}

// ---------------------------------------------------------------------------
// DTickEffect
// ---------------------------------------------------------------------------

class StripeContent : public QWidget {
public:
    using QWidget::QWidget;

protected:
    void paintEvent(QPaintEvent *) override {
        QPainter p(this);
        p.fillRect(rect(), QColor(240, 240, 240));
        p.fillRect(QRect(10, 0, 10, height()), QColor(255, 0, 255));   // magenta 竖条 x=10..19
        QFont f = font();
        f.setPixelSize(14);
        p.setFont(f);
        p.setPen(Qt::black);
        p.drawText(QRect(0, 0, width(), height()), Qt::AlignVCenter | Qt::AlignLeft,
                   QStringLiteral("TTTTTTTT 0123456789"));
    }
};

// 找到洋红竖条的最左 x（可能两份副本都在视口内）。
static QList<int> stripes(const QImage &img) {
    QList<int> out;
    bool in = false;
    for (int x = 0; x < img.width(); ++x) {
        bool hit = false;
        for (int y = 0; y < img.height(); ++y) {
            QRgb c = img.pixel(x, y);
            if (qRed(c) > 240 && qGreen(c) < 40 && qBlue(c) > 240) {
                hit = true;
                break;
            }
        }
        if (hit && !in) out.append(x);
        in = hit;
    }
    return out;
}

static void probe_tick(const QString &dir) {
    auto *container = new QWidget;
    container->setFixedSize(360, 32);
    container->setAutoFillBackground(true);
    QPalette pal = container->palette();
    pal.setColor(QPalette::Window, QColor(g_bg, g_bg, g_bg));
    container->setPalette(pal);
    auto *content = new StripeContent(container);
    content->setFixedSize(360, 32);
    content->setFont([] {
        QFont f;
        f.setPixelSize(14);
        return f;
    }());
    auto *effect = new DTickEffect(content, container);
    // 强制 initDirection：切到别的方向再切回，保证动画启动。
    effect->setDirection(DTickEffect::RightToLeft);
    effect->setDirection(DTickEffect::LeftToRight);
    container->show();
    QCoreApplication::processEvents();
    // 立即 grab（动画尚未推进）＝相位 0。
    {
        QImage img = container->grab().toImage();
        printf("[tick t0] stripes:");
        for (int x : stripes(img)) printf(" %d", x);
        printf("\n");
        QImage flat = img.convertToFormat(QImage::Format_RGB32);
        flat.save(dir + QString("/tick-t0-%1.png").arg(g_dark ? "dark" : "light"));
    }
    // 采样运行相位：每 ~250ms grab 一次，读洋红条位置并反推 p。
    QElapsedTimer et;
    et.start();
    for (int i = 0; i < 6; ++i) {
        const qint64 deadline = (i + 1) * 250;
        while (et.elapsed() < deadline) {
            QCoreApplication::processEvents(QEventLoop::AllEvents, 5);
            QThread::msleep(1);
        }
        QImage img = container->grab().toImage();
        QList<int> st = stripes(img);
        printf("[tick t=%lldms] stripes:", et.elapsed());
        for (int x : st) printf(" %d", x);
        printf("\n");
        if (i == 2) {
            img.convertToFormat(QImage::Format_RGB32)
                .save(dir + QString("/tick-live-%1.png").arg(g_dark ? "dark" : "light"));
        }
        // 相位：主副本 x = round(360 * t/12000) mod 360，视口内条纹 x = 10 + phase (mod 360)。
        // 副副本（p−360）在 t<1 时可能也可见：条纹 x = 10 + phase − 360。
    }
    effect->stop();
    delete container;
}

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    QString out_dir;
    bool dark = false;
    if (!probe_args(argc, argv, &out_dir, &dark))
        return 2;
    probe_set_theme(dark);
    g_dark = dark;
    g_bg = dark ? 37 : 248;  // Window #252525 / #F8F8F8
    QDir().mkpath(out_dir);
    printf("theme=%s bg=%d\n", dark ? "dark" : "light", g_bg);
    for (int px : {20, 24, 30, 35, 40, 44, 48, 60}) {
        QFont f;
        f.setPixelSize(px);
        QFontMetrics fm(f);
        printf("fm px=%d h=%d asc=%d desc=%d adv60=%d adv100=%d\n", px, fm.height(),
               fm.ascent(), fm.descent(), fm.horizontalAdvance(QStringLiteral("60")),
               fm.horizontalAdvance(QStringLiteral("100")));
    }
    probe_circles(out_dir);
    probe_waters(out_dir);
    probe_tick(out_dir);
    return 0;
}
