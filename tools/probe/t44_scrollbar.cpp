// t44_scrollbar.cpp —— T44 ScrollBar 页探针：QScrollBar（DScrollBar typedef）真值。
// 用法：/tmp/probe/t44_scrollbar /tmp/probe/out44/run.png [--dark]
//
// 背景（HANDOFF-032）：`widgets/src/scrollbar.rs` 原按 dtkdeclarative ScrollBar.qml
// 固化（padding2/把手4/hover12、黑 0.5/0.7/0.4），而 DTK 的 DScrollBar 只是
// QScrollBar typedef → 真实观感来自 Dtk DStyle（内含 chameleon 风格绘制，源码
// dde-qt6integration styleplugins/chameleon/chameleonstyle.cpp CE_ScrollBarSlider）。
// 本探针实测：
//   1) 度量：style 类名、PM_ScrollBarExtent/SliderMin/ScrollView_*、
//      SH_ScrollBar_Transient、PM_FocusBorderSpacing；
//   2) 真实 QScrollArea：滚动条 widget 宽（CT_ScrollBar = 16）、overlap 布局、
//      slider 子矩形；
//   3) 逐状态真值：CC_ScrollBar（transient 渐隐动画被跳过：styleObject 为空）
//      16 宽条 × {50%,20%,100%} 占比 × {normal,hover,sunken} → PNG + 手柄 bbox/配色。
//   4) 动画链路（实际交互）：hide/reveal 由 QScrollBar valueChanged 触发，
//      450ms 保持 + 1500ms 线性渐隐（dstyleanimation.cpp）。
#include "probe_lib.h"
#include <QScrollBar>
#include <QScrollArea>
#include <QStyleOptionSlider>
#include <QStyle>
#include <QPainter>
#include <QDir>
#include <QFileInfo>

static QImage render_cc(QWidget *host, int trough, int range, int page, int value,
                        QStyle::State st) {
    // 竖条 widget = CT_ScrollBar sizeHint 宽 16 × 槽长 trough
    QImage img(16, trough, QImage::Format_ARGB32_Premultiplied);
    img.fill(host->palette().color(QPalette::Window));
    QPainter p(&img);
    QStyleOptionSlider opt;
    opt.initFrom(host);
    opt.orientation = Qt::Vertical;
    opt.minimum = 0;
    opt.maximum = range;
    opt.pageStep = page;
    opt.sliderPosition = value;
    opt.sliderValue = value;
    opt.singleStep = 1;
    opt.rect = QRect(0, 0, 16, trough);
    opt.state = st;
    opt.subControls = QStyle::SC_All;
    opt.activeSubControls = QStyle::SC_ScrollBarSlider;
    host->style()->drawComplexControl(QStyle::CC_ScrollBar, &opt, &p, host);
    p.end();
    return img;
}

static void report(const QImage &img, const QColor &bg, const char *tag) {
    int minx = 9999, miny = 9999, maxx = -1, maxy = -1;
    for (int y = 0; y < img.height(); ++y)
        for (int x = 0; x < img.width(); ++x) {
            if (img.pixelColor(x, y).rgb() != bg.rgb()) {
                minx = qMin(minx, x); maxx = qMax(maxx, x);
                miny = qMin(miny, y); maxy = qMax(maxy, y);
            }
        }
    if (maxx < 0) { printf("%-22s 无绘制\n", tag); return; }
    int my = (miny + maxy) / 2;
    printf("%-22s handle x=[%d..%d] (w=%d) y=[%d..%d] (len=%d) mid:", tag, minx, maxx,
           maxx - minx + 1, miny, maxy, maxy - miny + 1);
    for (int x = 0; x < img.width(); ++x)
        printf(" %02X", img.pixelColor(x, my).red());
    printf("\n");
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t44-scrollbar-probe");
    QString out_png = QStringLiteral("/tmp/probe/out44/run.png");
    bool dark = false;
    if (!probe_args(argc, argv, &out_png, &dark))
        return 1;
    probe_set_theme(dark);
    QDir().mkpath(QFileInfo(out_png).absolutePath());
    const QString dir = QFileInfo(out_png).absolutePath();
    const QString prefix = dark ? "dark-" : "";

    printf("style class: %s\n", qApp->style()->metaObject()->className());
    printf("PM_ScrollBarExtent=%d PM_ScrollBarSliderMin=%d\n",
           qApp->style()->pixelMetric(QStyle::PM_ScrollBarExtent),
           qApp->style()->pixelMetric(QStyle::PM_ScrollBarSliderMin));
    printf("PM_ScrollView_ScrollBarSpacing=%d PM_ScrollView_ScrollBarOverlap=%d\n",
           qApp->style()->pixelMetric(QStyle::PM_ScrollView_ScrollBarSpacing),
           qApp->style()->pixelMetric(QStyle::PM_ScrollView_ScrollBarOverlap));
    printf("PM_FocusBorderSpacing=%d\n",
           qApp->style()->pixelMetric(static_cast<QStyle::PixelMetric>(DStyle::PM_FocusBorderSpacing)));
    printf("SH_ScrollBar_Transient=%d\n", qApp->style()->styleHint(QStyle::SH_ScrollBar_Transient));
    printf("isSpecialEffects=%d\n", int(DGuiApplicationHelper::isSpecialEffectsEnvironment()));

    // 真实 QScrollArea：滚动条 widget 宽度与 overlay 几何
    {
        QWidget top;
        top.setAutoFillBackground(true);
        top.resize(360, 360);
        auto *sa = new QScrollArea(&top);
        sa->setGeometry(20, 20, 320, 320);
        sa->setFrameShape(QFrame::NoFrame);
        auto *inner = new QWidget;
        inner->setFixedSize(280, 900);
        sa->setWidget(inner);
        top.show();
        app.processEvents();
        QScrollBar *vb = sa->verticalScrollBar();
        printf("scrollarea: viewport=(%d,%d %dx%d) vbar=(%d,%d %dx%d) visible=%d "
               "range=%d..%d page=%d value=%d\n",
               sa->viewport()->x(), sa->viewport()->y(), sa->viewport()->width(),
               sa->viewport()->height(), vb->x(), vb->y(), vb->width(), vb->height(),
               int(vb->isVisible()), vb->minimum(), vb->maximum(), vb->pageStep(), vb->value());
        QStyleOptionSlider opt;
        opt.initFrom(vb);
        opt.orientation = vb->orientation();
        opt.minimum = vb->minimum();
        opt.maximum = vb->maximum();
        opt.pageStep = vb->pageStep();
        opt.sliderPosition = vb->sliderPosition();
        opt.sliderValue = vb->value();
        opt.singleStep = vb->singleStep();
        opt.subControls = QStyle::SC_All;
        QRect sl = vb->style()->subControlRect(QStyle::CC_ScrollBar, &opt,
                                               QStyle::SC_ScrollBarSlider, vb);
        printf("  slider subrect=(%d,%d %dx%d)\n", sl.x(), sl.y(), sl.width(), sl.height());
        top.hide();
    }

    QWidget host;
    host.setAutoFillBackground(true);
    host.resize(100, 100);
    const QColor bg = host.palette().color(QPalette::Window);
    printf("palette Window=%06X Base=%06X\n", bg.rgb() & 0xFFFFFF,
           host.palette().color(QPalette::Base).rgb() & 0xFFFFFF);

    struct PhaseCase { const char *name; QStyle::State st; } phases[] = {
        {"normal", QStyle::State_Enabled},
        {"hover", QStyle::State_Enabled | QStyle::State_MouseOver},
        {"sunken", QStyle::State_Enabled | QStyle::State_MouseOver | QStyle::State_Sunken},
    };
    // 占比 50% / 20% / 100%（trough 220，page=220）：range = content - viewport
    // → 220（content 440）/ 880（content 1100）/ 0（content 220）
    struct RatioCase { const char *name; int range; int page; } ratios[] = {
        {"50", 220, 220}, {"20", 880, 220}, {"100", 0, 220},
    };
    for (const auto &r : ratios) {
        for (const auto &ph : phases) {
            QImage img = render_cc(&host, 220, r.range, r.page, 0, ph.st);
            QString path = dir + "/" + prefix + "strip-" + r.name + "-" + ph.name + ".png";
            img.save(path);
            QString tag = QString("%1-%2").arg(r.name, ph.name);
            report(img, bg, tag.toLatin1().constData());
        }
    }

    // 横向条（16 高 × 220 宽）——确认 cross-axis 规则（贴底 2px）
    {
        QImage img(220, 16, QImage::Format_ARGB32_Premultiplied);
        img.fill(bg);
        QPainter p(&img);
        QStyleOptionSlider opt;
        opt.initFrom(&host);
        opt.orientation = Qt::Horizontal;
        opt.minimum = 0;
        opt.maximum = 220;
        opt.pageStep = 220;
        opt.sliderPosition = 0;
        opt.sliderValue = 0;
        opt.rect = QRect(0, 0, 220, 16);
        opt.state = QStyle::State_Enabled | QStyle::State_MouseOver;
        opt.subControls = QStyle::SC_All;
        opt.activeSubControls = QStyle::SC_ScrollBarSlider;
        host.style()->drawComplexControl(QStyle::CC_ScrollBar, &opt, &p, &host);
        p.end();
        img.save(dir + "/" + prefix + "strip-h220-hover.png");
        int minx = 9999, miny = 9999, maxx = -1, maxy = -1;
        for (int y = 0; y < 16; ++y)
            for (int x = 0; x < 220; ++x)
                if (img.pixelColor(x, y).rgb() != bg.rgb()) {
                    minx = qMin(minx, x); maxx = qMax(maxx, x);
                    miny = qMin(miny, y); maxy = qMax(maxy, y);
                }
        printf("horizontal-hover handle x=[%d..%d] y=[%d..%d]\n", minx, maxx, miny, maxy);
        if (maxx >= 0) {
            int mx = (minx + maxx) / 2;
            printf("  col mid:");
            for (int y = 0; y < 16; ++y) printf(" %02X", img.pixelColor(mx, y).red());
            printf("\n");
        }
    }
    return 0;
}
