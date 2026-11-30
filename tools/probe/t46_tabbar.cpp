// t46_tabbar.cpp —— T46 TabBar 页探针：DTabBar（QTabBar + DTabBar 外壳）真值。
// 用法：/tmp/probe/t46_tabbar /tmp/probe/out46/run.png [--dark]
//
// 背景（HANDOFF-033 / T18 规格）：TabBar 是 extra 页（Qt collections 无对应页），
// 真值来自 dtkwidget `dtabbar.cpp` + dde-qt6integration chameleon
// `CE_TabBarTab`/`PE_IndicatorTabClose`/`sizeFromContents(CT_TabBarTab)`。
// 本探针按 gallery 页 1:1 复刻（4 标签：标签一 / Tab 2 / 一个比较长的标签名称 /
// 带图标[folder]、closable、addButton、movable），输出：
//   1) 度量：bar sizeHint/tabRect/添加钮几何/字体（QFontInfo 实际 px 高度）
//   2) 亮/暗 grab：选中 0 / 选中 2 / hover 标签 1 三态
//   3) 逐像素颜色 dump：标签底/选中底/hover 底/关闭钮圆与 X/添加钮底与加号
// 所有 grab 的宿主底色 = 应用 palette Window（与 gallery 页同底），便于直接 diff。
#include "probe_lib.h"
#include <QTabBar>
#include <QTabWidget>
#include <QHoverEvent>
#include <QLabel>
#include <QStyleOptionTab>
#include <QPainterPath>
#include <QStyle>
#include <QDir>
#include <QFileInfo>
#include <QFontInfo>
#include <QFontMetrics>
#include <QElapsedTimer>
#include <dtabbar.h>
#include <diconbutton.h>

static void dump_palette(const char *tag) {
    QPalette p = qApp->palette();
    auto hex = [](const QColor &c) {
        return QString("%1,%2,%3 a%4")
            .arg(c.red()).arg(c.green()).arg(c.blue()).arg(c.alpha());
    };
    printf("[%s palette] Window=%s Base=%s Highlight=%s WindowText=%s\n", tag,
           qPrintable(hex(p.color(QPalette::Window))),
           qPrintable(hex(p.color(QPalette::Base))),
           qPrintable(hex(p.color(QPalette::Highlight))),
           qPrintable(hex(p.color(QPalette::WindowText))));
}

static void dump_metrics(DTabBar *bar, QWidget *host) {
    QFont f = bar->font();
    QFontInfo fi(f);
    QFontMetrics fm(f);
    printf("font: family=%s pt=%g px=%d height=%d ascent=%d descent=%d maxAdvance=%d\n",
           qPrintable(f.family()), f.pointSizeF(), fi.pixelSize(), fm.height(),
           fm.ascent(), fm.descent(), fm.maxWidth());
    printf("bar: size=%dx%d sizeHint=%dx%d minSizeHint=%dx%d\n", bar->width(),
           bar->height(), bar->sizeHint().width(), bar->sizeHint().height(),
           bar->minimumSizeHint().width(), bar->minimumSizeHint().height());
    printf("tabBar(internal): size=%dx%d\n", bar->width(), bar->height());
    for (int i = 0; i < bar->count(); ++i) {
        QRect r = bar->tabRect(i);
        printf("tab %d '%s' rect=(%d,%d,%d,%d)\n", i,
               qPrintable(bar->tabText(i)), r.x(), r.y(), r.width(), r.height());
    }
    QWidget *add = bar->findChild<QWidget *>("AddButton");
    if (add) {
        QPoint tl = add->mapTo(host, QPoint(0, 0));
        printf("addButton: size=%dx%d at host(%d,%d) sizeHint=%dx%d iconSize=%dx%d\n",
               add->width(), add->height(), tl.x(), tl.y(), add->sizeHint().width(),
               add->sizeHint().height(), add->property("iconSize").isValid() ? 1 : 0,
               add->property("iconSize").toSize().width());
        auto *ib = qobject_cast<DIconButton *>(add);
        if (ib)
            printf("addButton(icon): size=%dx%d iconSize=%dx%d\n", ib->width(),
                   ib->height(), ib->iconSize().width(), ib->iconSize().height());
    }
    QTabBar *inner = bar->findChild<QTabBar *>();
    if (inner)
        printf("inner QTabBar: class=%s geom=(%d,%d,%d,%d) drawBase=%d\n",
               inner->metaObject()->className(), inner->x(), inner->y(),
               inner->width(), inner->height(), int(inner->drawBase()));
}

// 可疑区域颜色直方图（找主色/描边/文字墨迹）
static void region_stats(const QImage &img, int x0, int y0, int x1, int y1,
                         const char *tag) {
    QHash<QRgb, int> hist;
    for (int y = y0; y <= y1; ++y)
        for (int x = x0; x <= x1; ++x)
            hist[img.pixel(x, y) & 0xFFFFFF]++;
    QVector<QPair<int, QRgb>> v;
    for (auto it = hist.begin(); it != hist.end(); ++it)
        v.append({it.value(), it.key()});
    std::sort(v.begin(), v.end(), [](auto &a, auto &b) { return a.first > b.first; });
    printf("[%s] %d colors:", tag, v.size());
    for (int i = 0; i < qMin(8, v.size()); ++i)
        printf(" %06X×%d", unsigned(v[i].second), v[i].first);
    printf("\n");
}

static void runs_at(const QImage &img, int y, int x0, int x1, const char *tag) {
    printf("[%s y=%d]", tag, y);
    QRgb prev = img.pixel(x0, y);
    printf(" (%d,%06X)", x0, unsigned(prev & 0xFFFFFF));
    for (int x = x0 + 1; x <= x1; ++x) {
        QRgb c = img.pixel(x, y) & 0xFFFFFF;
        if (c != (prev & 0xFFFFFF)) {
            printf(" (%d,%06X)", x, unsigned(c));
            prev = c;
        }
    }
    printf("\n");
}

static void bbox_of(const QImage &img, int x0, int y0, int x1, int y1, QRgb bg,
                    const char *tag) {
    int minx = 9999, miny = 9999, maxx = -1, maxy = -1;
    for (int y = y0; y <= y1; ++y)
        for (int x = x0; x <= x1; ++x) {
            if ((img.pixel(x, y) & 0xFFFFFF) != (bg & 0xFFFFFF)) {
                minx = qMin(minx, x); maxx = qMax(maxx, x);
                miny = qMin(miny, y); maxy = qMax(maxy, y);
            }
        }
    if (maxx < 0)
        printf("[%s] 无绘制\n", tag);
    else
        printf("[%s] bbox=(%d,%d)-(%d,%d) w=%d h=%d\n", tag, minx, miny, maxx, maxy,
               maxx - minx + 1, maxy - miny + 1);
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t46-tabbar-probe");
    QString out_png = QStringLiteral("/tmp/probe/out46/run.png");
    bool dark = false;
    if (!probe_args(argc, argv, &out_png, &dark))
        return 1;
    probe_set_theme(dark);
    QDir().mkpath(QFileInfo(out_png).absolutePath());
    const QString dir = QFileInfo(out_png).absolutePath();
    const QString prefix = dark ? "dark-" : "";

    printf("style class: %s\n", qApp->style()->metaObject()->className());
    dump_palette(dark ? "dark" : "light");

    // ---- 宿主：与 gallery 页同底（palette Window），bar 放在 (16,16)
    const int HOST_W = 799, HOST_H = 120;
    const int BAR_W = 767, BAR_H = 40;
    QWidget host;
    host.setAutoFillBackground(true);
    QPalette hp = host.palette();
    hp.setColor(QPalette::Window, qApp->palette().color(QPalette::Window));
    host.setPalette(hp);
    host.resize(HOST_W, HOST_H);

    auto *bar = new DTabBar(&host);
    bar->move(16, 16);
    bar->resize(BAR_W, BAR_H);
    bar->addTab("标签一");
    bar->addTab("Tab 2");
    bar->addTab("一个比较长的标签名称");
    int icon_idx = bar->addTab(QIcon::fromTheme("folder"), "带图标");
    bar->setTabsClosable(true);
    bar->setMovable(true);
    bar->setCurrentIndex(0);
    host.show();
    app.processEvents();
    // T38 教训：失焦窗口 palette 走 Inactive 组（WindowText α.4、Button 236）；
    // 真值必须激活窗口后 grab，否则与 gallery（活动窗口）差一整级。
    host.activateWindow();
    host.raise();
    {
        QElapsedTimer wait;
        wait.start();
        while (wait.elapsed() < 250)
            QApplication::processEvents();
    }
    host.clearFocus();
    app.processEvents();
    printf("host active=%d\n", int(host.isActiveWindow()));
    host.grab().save(dir + "/" + prefix + "sel0.png");

    QIcon folder = QIcon::fromTheme("folder");
    printf("folder icon: available=%d actualSize(16)=%dx%d actualSize(32)=%dx%d\n",
           int(!folder.isNull()), folder.actualSize(QSize(16, 16)).width(),
           folder.actualSize(QSize(16, 16)).height(), folder.actualSize(QSize(32, 32)).width(),
           folder.actualSize(QSize(32, 32)).height());
    dump_metrics(bar, &host);

    QImage img0 = host.grab().toImage();
    const QRgb wbg = app.palette().color(QPalette::Window).rgb();
    // 选中标签：绘制矩形 = tabRect 左右内缩 6 / 上下内缩 1
    QRect t0 = bar->tabRect(0);
    QRect t1 = bar->tabRect(1);
    QRect t2 = bar->tabRect(2);
    QRect t3 = bar->tabRect(3);
    // bar 原点 (16,16)
    auto to_host = [](QRect r) { return r.translated(16, 16); };
    QRect h0 = to_host(t0), h1 = to_host(t1), h2 = to_host(t2), h3 = to_host(t3);
    printf("paint rects: t0=(%d,%d,%d,%d) t1=(%d,%d,%d,%d) t2=(%d,%d,%d,%d) t3=(%d,%d,%d,%d)\n",
           h0.x() + 6, h0.y() + 1, h0.width() - 12, h0.height() - 2,
           h1.x() + 6, h1.y() + 1, h1.width() - 12, h1.height() - 2,
           h2.x() + 6, h2.y() + 1, h2.width() - 12, h2.height() - 2,
           h3.x() + 6, h3.y() + 1, h3.width() - 12, h3.height() - 2);
    runs_at(img0, h0.y() + 17, h0.x(), h0.x() + h0.width(), "sel0 mid");
    runs_at(img0, h1.y() + 17, h1.x(), h1.x() + h1.width(), "tab1 mid");
    runs_at(img0, h2.y() + 17, h2.x(), h2.x() + h2.width(), "tab2 mid");
    runs_at(img0, h3.y() + 17, h3.x(), h3.x() + h3.width(), "tab3 mid");
    runs_at(img0, h0.y() + 3, h0.x(), h0.x() + h0.width(), "sel0 top+2");
    region_stats(img0, h0.x() + 2, h0.y() + 2, h0.x() + 20, h0.y() + 20, "sel0 corner");
    region_stats(img0, h1.x() + 2, h1.y() + 2, h1.x() + 20, h1.y() + 20, "tab1 corner");
    bbox_of(img0, h0.x(), h0.y(), h0.x() + h0.width(), h0.y() + h0.height(), wbg,
            "sel0 非底色 bbox");

    // ---- 选中第 2 个（长标签）→ 关闭钮出现在长标签
    bar->setCurrentIndex(2);
    app.processEvents();
    host.grab().save(dir + "/" + prefix + "sel2.png");

    // ---- hover 标签 1：QTabBar 内部 hover 由 HoverMove 跟踪
    QTabBar *inner = bar->findChild<QTabBar *>();
    if (inner) {
        QPoint local = QPoint(t1.x() + t1.width() / 2, t1.y() + t1.height() / 2);
        QHoverEvent he(QEvent::HoverEnter, local, local);
        QApplication::sendEvent(inner, &he);
        QHoverEvent hm(QEvent::HoverMove, local, local);
        QApplication::sendEvent(inner, &hm);
        QMouseEvent mm(QEvent::MouseMove, local, inner->mapToGlobal(local),
                       Qt::NoButton, Qt::NoButton, Qt::NoModifier);
        QApplication::sendEvent(inner, &mm);
        app.processEvents();
        host.grab().save(dir + "/" + prefix + "hover1.png");
        QImage ih = host.grab().toImage();
        runs_at(ih, h1.y() + 17, h1.x(), h1.x() + h1.width(), "hover1 mid");
        region_stats(ih, h1.x() + 2, h1.y() + 2, h1.x() + 20, h1.y() + 20, "hover1 corner");
        region_stats(ih, h1.x() + 40, h1.y() + 8, h1.x() + h1.width() - 40, h1.y() + 26,
                     "hover1 inner");
    }

    // ---- 关闭钮细节：选中第 0，裁 close 槽 22×22
    bar->setCurrentIndex(0);
    app.processEvents();
    QImage ic = host.grab().toImage();
    // 关闭槽 = 绘制矩形右缘内缩 3，垂直居中；扫描右端 30px 区域
    QRect paint0(h0.x() + 6, h0.y() + 1, h0.width() - 12, h0.height() - 2);
    int cx1 = paint0.right() - 3;
    bbox_of(ic, cx1 - 30, paint0.y(), cx1, paint0.bottom(), 0xFFFFFF, "close area(non-white)");
    runs_at(ic, paint0.y() + 17, cx1 - 30, cx1, "close mid");
    // 关闭钮圆的主色/边框
    region_stats(ic, cx1 - 26, paint0.y() + 2, cx1 - 2, paint0.bottom() - 2, "close zone");

    // ---- 添加钮细节
    QWidget *add = bar->findChild<QWidget *>("AddButton");
    if (add) {
        QPoint tl = add->mapTo(&host, QPoint(0, 0));
        printf("add host tl = (%d,%d) size %dx%d\n", tl.x(), tl.y(), add->width(), add->height());
        bbox_of(ic, tl.x() - 2, tl.y() - 2, tl.x() + add->width() + 2,
                tl.y() + add->height() + 2, wbg, "add button non-bg");
        runs_at(ic, tl.y() + add->height() / 2, tl.x() - 4, tl.x() + add->width() + 4,
                "add mid");
        region_stats(ic, tl.x(), tl.y(), tl.x() + add->width(), tl.y() + add->height(),
                     "add zone");
        // 加号墨迹 bbox：与按钮底色不同
        QColor bg = ic.pixelColor(tl.x() + 3, tl.y() + add->height() / 2);
        printf("add bg sample = %d,%d,%d\n", bg.red(), bg.green(), bg.blue());
        bbox_of(ic, tl.x() + 8, tl.y() + 8, tl.x() + add->width() - 8,
                tl.y() + add->height() - 8, bg.rgb(), "add plus ink");
    }

    // ---- 顶部/底部行：确认无外边距/无基线
    runs_at(ic, h0.y(), 0, HOST_W - 1, "top row");
    runs_at(ic, h0.y() + 39, 0, HOST_W - 1, "bar bottom row");
    ic.save(dir + "/" + prefix + "sel0-crop.png");
    printf("saved probes to %s\n", qPrintable(dir));
    return 0;
}
