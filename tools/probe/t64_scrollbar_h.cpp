// t64_scrollbar_h.cpp —— T3 横向 ScrollBar 真值：subControlRect 几何 + 实绘制对比。
// 用法：/tmp/probe/t64_scrollbar_h /tmp/probe/out64 [--dark]
//
// 背景：T44 只校准竖向；本机 chameleon 6.7.47 的横向 CE_ScrollBarSlider 疑似
// 误用竖直线程（known-issues）。本探针把「几何」(QStyle::subControlRect) 与
// 「绘制」(drawComplexControl) 分开读：
//   1) 真实 QScrollArea 横向条 widget 几何 + slider subrect（value 0/中/尾）；
//   2) 320×16 与 220×16 画布：normal/hover/sunken × 占比 50/20/100，
//      dump 手柄 bbox / 中列颜色 / 上下边缘行，保存 PNG；
//   3) 竖向同参数对照（16×220），确认 cross-axis 规则是否可镜像。
#include "probe_lib.h"
#include <QDir>
#include <QFileInfo>
#include <QImage>
#include <QPainter>
#include <QScrollArea>
#include <QScrollBar>
#include <QStyle>
#include <QStyleOptionSlider>

static QRect slider_rect(QWidget *host, Qt::Orientation o, const QRect &rect, int range,
                         int page, int value) {
    QStyleOptionSlider opt;
    opt.initFrom(host);
    opt.orientation = o;
    opt.minimum = 0;
    opt.maximum = range;
    opt.pageStep = page;
    opt.sliderPosition = value;
    opt.sliderValue = value;
    opt.singleStep = 1;
    opt.rect = rect;
    opt.state = QStyle::State_Enabled;
    opt.subControls = QStyle::SC_All;
    return host->style()->subControlRect(QStyle::CC_ScrollBar, &opt,
                                         QStyle::SC_ScrollBarSlider, host);
}

static void dump_ink(const QImage &img, const QColor &bg, const char *tag) {
    int minx = 9999, miny = 9999, maxx = -1, maxy = -1;
    for (int y = 0; y < img.height(); ++y)
        for (int x = 0; x < img.width(); ++x)
            if (img.pixelColor(x, y).rgb() != bg.rgb()) {
                minx = qMin(minx, x); maxx = qMax(maxx, x);
                miny = qMin(miny, y); maxy = qMax(maxy, y);
            }
    if (maxx < 0) {
        printf("%-28s 无绘制\n", tag);
        return;
    }
    printf("%-28s ink x=[%d..%d] w=%d y=[%d..%d] h=%d\n", tag, minx, maxx,
           maxx - minx + 1, miny, maxy, maxy - miny + 1);
    // 中列（横向）/ 中行（竖向）颜色
    int mx = (minx + maxx) / 2, my = (miny + maxy) / 2;
    printf("  mid-col y:");
    for (int y = 0; y < img.height(); ++y)
        printf(" %02X", img.pixelColor(mx, y).red());
    printf("\n  mid-row x:");
    for (int x = 0; x < img.width(); ++x)
        printf(" %02X", img.pixelColor(x, my).red());
    printf("\n");
}

static QImage draw_bar(QWidget *host, Qt::Orientation o, int len, const char *ratio,
                       int range, int page, int value, QStyle::State st) {
    const QColor bg = host->palette().color(QPalette::Window);
    QImage img = o == Qt::Horizontal ? QImage(len, 16, QImage::Format_ARGB32_Premultiplied)
                                     : QImage(16, len, QImage::Format_ARGB32_Premultiplied);
    img.fill(bg);
    QPainter p(&img);
    QStyleOptionSlider opt;
    opt.initFrom(host);
    opt.orientation = o;
    opt.minimum = 0;
    opt.maximum = range;
    opt.pageStep = page;
    opt.sliderPosition = value;
    opt.sliderValue = value;
    opt.singleStep = 1;
    opt.rect = QRect(0, 0, img.width(), img.height());
    opt.state = st;
    opt.subControls = QStyle::SC_All;
    opt.activeSubControls = QStyle::SC_ScrollBarSlider;
    QRect sr = host->style()->subControlRect(QStyle::CC_ScrollBar, &opt,
                                             QStyle::SC_ScrollBarSlider, host);
    host->style()->drawComplexControl(QStyle::CC_ScrollBar, &opt, &p, host);
    p.end();
    printf("  geo %s len=%d ratio=%s value=%d subrect=(%d,%d %dx%d)\n",
           o == Qt::Horizontal ? "H" : "V", len, ratio, value, sr.x(), sr.y(),
           sr.width(), sr.height());
    return img;
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t64-scrollbar-h-probe");
    QString dir = QStringLiteral("/tmp/probe/out64");
    bool dark = false;
    if (argc >= 2) dir = QString::fromLocal8Bit(argv[1]);
    for (int i = 2; i < argc; ++i)
        if (strcmp(argv[i], "--dark") == 0) dark = true;
    probe_set_theme(dark);
    QDir().mkpath(dir);
    const QString th = dark ? "dark" : "light";

    QWidget host;
    host.resize(100, 100);
    const QColor bg = host.palette().color(QPalette::Window);
    printf("style=%s Window=%06X\n", host.style()->metaObject()->className(),
           bg.rgb() & 0xFFFFFF);

    // 1) 真实 QScrollArea 横向条
    {
        QWidget top;
        top.setAutoFillBackground(true);
        top.resize(360, 160);
        auto *sa = new QScrollArea(&top);
        sa->setGeometry(20, 20, 320, 120);
        sa->setFrameShape(QFrame::NoFrame);
        sa->setHorizontalScrollBarPolicy(Qt::ScrollBarAlwaysOn);
        sa->setVerticalScrollBarPolicy(Qt::ScrollBarAlwaysOff);
        auto *inner = new QWidget;
        inner->setFixedSize(1200, 80);
        sa->setWidget(inner);
        top.show();
        app.processEvents();
        QScrollBar *hb = sa->horizontalScrollBar();
        printf("scrollarea hbar=(%d,%d %dx%d) visible=%d range=%d..%d page=%d value=%d\n",
               hb->x(), hb->y(), hb->width(), hb->height(), int(hb->isVisible()),
               hb->minimum(), hb->maximum(), hb->pageStep(), hb->value());
        for (int v : {0, hb->maximum() / 2, hb->maximum()}) {
            QStyleOptionSlider opt;
            opt.initFrom(hb);
            opt.orientation = hb->orientation();
            opt.minimum = hb->minimum();
            opt.maximum = hb->maximum();
            opt.pageStep = hb->pageStep();
            opt.sliderPosition = v;
            opt.sliderValue = v;
            opt.singleStep = 1;
            opt.subControls = QStyle::SC_All;
            QRect sl = hb->style()->subControlRect(QStyle::CC_ScrollBar, &opt,
                                                   QStyle::SC_ScrollBarSlider, hb);
            printf("  value=%d slider subrect=(%d,%d %dx%d)\n", v, sl.x(), sl.y(),
                   sl.width(), sl.height());
        }
        hb->grab().save(dir + "/" + th + "-hbar-real.png");
        top.hide();
    }

    // 2) 横向绘制 × 状态 × 占比
    struct PhaseCase { const char *name; QStyle::State st; } phases[] = {
        {"normal", QStyle::State_Enabled},
        {"hover", QStyle::State_Enabled | QStyle::State_MouseOver},
        {"sunken", QStyle::State_Enabled | QStyle::State_MouseOver | QStyle::State_Sunken},
    };
    struct RatioCase { const char *name; int range; int page; } ratios[] = {
        {"50", 220, 220}, {"20", 880, 220}, {"100", 0, 220},
    };
    for (const auto &r : ratios) {
        for (const auto &ph : phases) {
            QString tag = QString("H220-%1-%2").arg(r.name, ph.name);
            QImage img = draw_bar(&host, Qt::Horizontal, 220, r.name, r.range, r.page, 0, ph.st);
            img.save(dir + "/" + th + "-h220-" + r.name + "-" + ph.name + ".png");
            dump_ink(img, bg, tag.toLatin1().constData());
        }
    }
    // 3) 竖向同参数对照（16×220）
    for (const auto &r : ratios) {
        for (const auto &ph : phases) {
            QString tag = QString("V220-%1-%2").arg(r.name, ph.name);
            QImage img = draw_bar(&host, Qt::Vertical, 220, r.name, r.range, r.page, 0, ph.st);
            img.save(dir + "/" + th + "-v220-" + r.name + "-" + ph.name + ".png");
            dump_ink(img, bg, tag.toLatin1().constData());
        }
    }
    // 4) 真实横向条宽 320 的 hover 绘制（对照 220 是否同一规则）
    {
        QImage img = draw_bar(&host, Qt::Horizontal, 320, "real", 880, 320, 0,
                              QStyle::State_Enabled | QStyle::State_MouseOver);
        img.save(dir + "/" + th + "-h320-hover.png");
        dump_ink(img, bg, "H320-hover-880/320");
    }
    printf("probe done theme=%s\n", th.toLocal8Bit().constData());
    return 0;
}
