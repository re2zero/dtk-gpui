// t43_listview.cpp —— T43 ListView 页探针：DListView + DStyledItemDelegate 真值。
// 用法：/tmp/probe/t43_listview /tmp/probe/out43/container-light.png [--dark]
//
// 坑（本探针首版踩过）：
// - DVariantListModel::data 对 **所有 role** 都返回同一 QVariant（实测 role 0..30
//   均为同一 QString）。用它做项模型会让 BackgroundRole/ForegroundRole 异常，
//   渲染成黑底白字。真实业务用 QStandardItemModel/DStandardItem，探针必须同口径。
// - DListView 默认 itemSize=-1x-1，不调 setItemSize 时 QListView 布局出 -1 高
//   visualRect（空视图）。真值视图显式 setItemSize(204,40)。
//
// 探针输出（<dir> = 输出 png 所在目录）：
//   ① 三背景型视图属性：itemSize/itemMargins/spacing/viewMode/visualRect/font;
//   ② 真实 grab：normal + 选中行 0/1/7 + hover 行 0/3/7（合成 HoverMove）；
//   ③ 扫描线/列 dump（背景几何、圆角、配色、文字位置）；
//   ④ 委托 initStyleOption 真值（font/text 色 role/margins），子类暴露 protected；
//   ⑤ DBounceAnimation 采样（若 DListView 自带；另做孤立动画计时）。
#include "probe_lib.h"

#include <QDir>
#include <QElapsedTimer>
#include <QFileInfo>
#include <QFontInfo>
#include <QFontMetrics>
#include <QHash>
#include <QHoverEvent>
#include <QImage>
#include <QPainter>
#include <QScrollBar>
#include <QStandardItemModel>
#include <QStyleOptionViewItem>
#include <QVariantList>
#include <algorithm>
#include <cstring>
#include <dlistview.h>
#include <dstyleditemdelegate.h>
#include <dbounceanimation.h>

static QWidget *g_last_widget = nullptr;

// 暴露 protected initStyleOption 供真值打印。
class ProbeDelegate : public DStyledItemDelegate {
public:
    using DStyledItemDelegate::DStyledItemDelegate;
    QStyleOptionViewItem option_for(const QModelIndex &idx, const QStyleOptionViewItem &base) const {
        QStyleOptionViewItem opt = base;
        initStyleOption(&opt, idx);
        return opt;
    }
};

static void active_grab(QWidget *w, const QString &png) {
    if (g_last_widget && g_last_widget != w)
        g_last_widget->hide();
    g_last_widget = w;
    w->activateWindow();
    w->raise();
    QElapsedTimer wait;
    wait.start();
    while (wait.elapsed() < 200)
        QApplication::processEvents();
    w->clearFocus();
    QApplication::processEvents();
    probe_grab(w, png, w->width(), w->height());
}

static DListView *make_view(QWidget *parent, int type, const QString &name) {
    auto *v = new DListView(parent);
    v->setObjectName(name);
    v->setItemSize(QSize(204, 40));
    if (type >= 0)
        v->setBackgroundType(DStyledItemDelegate::BackgroundType(type));
    auto *model = new QStandardItemModel(v);
    for (int i = 1; i <= 8; ++i)
        model->appendRow(new QStandardItem(QStringLiteral("列表项 %1").arg(i)));
    v->setModel(model);
    v->setSelectionMode(QAbstractItemView::SingleSelection);
    return v;
}

static void dump_runs_rgb(const QImage &img, const char *tag, int y, int x0, int x1) {
    printf("%s y=%d:", tag, y);
    QRgb prev = img.pixel(x0, y);
    int run = x0;
    for (int x = x0 + 1; x <= x1; ++x) {
        QRgb c = img.pixel(x, y);
        if (c != prev) {
            printf(" [%d..%d]=%06X", run, x - 1, unsigned(prev & 0xFFFFFF));
            prev = c;
            run = x;
        }
    }
    printf(" [%d..%d]=%06X\n", run, x1, unsigned(prev & 0xFFFFFF));
}

static void dump_runs_col(const QImage &img, const char *tag, int x, int y0, int y1) {
    printf("%s x=%d:", tag, x);
    QRgb prev = img.pixel(x, y0);
    int run = y0;
    for (int y = y0 + 1; y <= y1; ++y) {
        QRgb c = img.pixel(x, y);
        if (c != prev) {
            printf(" [%d..%d]=%06X", run, y - 1, unsigned(prev & 0xFFFFFF));
            prev = c;
            run = y;
        }
    }
    printf(" [%d..%d]=%06X\n", run, y1, unsigned(prev & 0xFFFFFF));
}

// 行/列变化点（按灰度，忽略文字 AA 噪声时用）
static void dump_gray_row(const QImage &img, const char *tag, int y, int x0, int x1) {
    printf("%s y=%d:", tag, y);
    int prev = -1, run = x0;
    for (int x = x0; x <= x1; ++x) {
        int v = qGray(img.pixel(x, y));
        if (v != prev) {
            if (prev >= 0)
                printf(" [%d..%d]=%d", run, x - 1, prev);
            prev = v;
            run = x;
        }
    }
    printf(" [%d..%d]=%d\n", run, x1, prev);
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t43-listview-probe");
    QString out_png = QStringLiteral("/tmp/probe/out43/container-light.png");
    bool dark = false;
    if (!probe_args(argc, argv, &out_png, &dark))
        return 1;
    probe_set_theme(dark);
    QDir().mkpath(QFileInfo(out_png).absolutePath());
    const QString dir = QFileInfo(out_png).absolutePath();
    const QColor parent_bg = dark ? QColor(0x25, 0x25, 0x25) : QColor(0xF8, 0xF8, 0xF8);

    QWidget container;
    container.setAutoFillBackground(true);
    container.resize(940, 400);
    QPalette pal = container.palette();
    pal.setColor(QPalette::Window, parent_bg);
    container.setPalette(pal);

    // 三列：ClipCorner / Rounded / NoBackground；另加默认型视图（type=-1 不设）。
    DListView *v_clip = make_view(&container, DStyledItemDelegate::ClipCornerBackground, "clip");
    DListView *v_round = make_view(&container, DStyledItemDelegate::RoundedBackground, "rounded");
    DListView *v_nobg = make_view(&container, DStyledItemDelegate::NoBackground, "nobg");
    DListView *v_def = make_view(&container, -1, "default");
    v_clip->setGeometry(20, 20, 204, 340);
    v_round->setGeometry(250, 20, 204, 340);
    v_nobg->setGeometry(480, 20, 204, 340);
    v_def->setGeometry(710, 20, 204, 340);

    for (QWidget *w : container.findChildren<QWidget *>()) {
        if (w != &container)
            w->show();
    }
    container.show();
    container.activateWindow();
    container.raise();
    QElapsedTimer wait;
    wait.start();
    while (wait.elapsed() < 200)
        QApplication::processEvents();
    container.clearFocus();
    QApplication::processEvents();

    const struct { DListView *v; const char *name; } views[] = {
        {v_clip, "clip"}, {v_round, "rounded"}, {v_nobg, "nobg"}, {v_def, "default"}};

    // ---- ① 属性 / 委托真值 ----
    for (auto &x : views) {
        DListView *v = x.v;
        auto *d = static_cast<DStyledItemDelegate *>(v->itemDelegate());
        printf("[%s] bgType=%d itemSize=%dx%d margins=(%d,%d,%d,%d) spacing=%d "
               "viewMode=%d flow=%d spacingView=%d viewport=%dx%d\n",
               x.name, int(d->backgroundType()), d->itemSize().width(), d->itemSize().height(),
               d->margins().left(), d->margins().top(), d->margins().right(), d->margins().bottom(),
               d->spacing(), int(v->viewMode()), int(v->flow()), v->spacing(),
               v->viewport()->width(), v->viewport()->height());
        for (int row = 0; row < v->model()->rowCount(); ++row) {
            QModelIndex idx = v->model()->index(row, 0);
            QRect r = v->visualRect(idx);
            printf("  row=%d rect=(%d,%d,%d,%d)\n", row, r.x(), r.y(), r.width(), r.height());
        }
        ProbeDelegate probe_d(v);
        QStyleOptionViewItem base;
        base.initFrom(v);
        base.rect = v->visualRect(v->model()->index(1, 0));
        base.widget = v;
        base.state = QStyle::State_Enabled | QStyle::State_Active;
        QStyleOptionViewItem opt = probe_d.option_for(v->model()->index(1, 0), base);
        printf("  option: rect=(%d,%d,%d,%d) font=%s %dpt bold=%d text=%s\n",
               opt.rect.x(), opt.rect.y(), opt.rect.width(), opt.rect.height(),
               opt.font.family().toUtf8().constData(), opt.font.pointSize(), int(opt.font.bold()),
               opt.text.toUtf8().constData());
        printf("  fontMetrics height=%d lineSpacing=%d pixelSize=%d pointSizeF=%.2f dpi=%d\n",
               QFontMetrics(opt.font).height(), QFontMetrics(opt.font).lineSpacing(),
               QFontInfo(opt.font).pixelSize(), opt.font.pointSizeF(),
               v->logicalDpiY());
        auto bans = v->findChildren<DBounceAnimation *>();
        printf("  bounceAnimations=%lld scrollVisible=%d range=%d..%d\n",
               (long long)bans.size(), int(v->verticalScrollBar()->isVisible()),
               v->verticalScrollBar()->minimum(), v->verticalScrollBar()->maximum());
    }

    // ---- ② 真实 grab ----
    auto capture = [&](const char *state, int row, bool selected) {
        for (auto &x : views) {
            if (selected) {
                x.v->setCurrentIndex(row < 0 ? QModelIndex() : x.v->model()->index(row, 0));
            } else {
                x.v->setCurrentIndex(QModelIndex());
                x.v->viewport()->setAttribute(Qt::WA_Hover, true);
                x.v->viewport()->setMouseTracking(true);
                QRect r = x.v->visualRect(x.v->model()->index(row, 0));
                QPoint pos = r.center();
                QHoverEvent enter(QEvent::HoverEnter, pos, pos, QPoint());
                QApplication::sendEvent(x.v->viewport(), &enter);
                QHoverEvent move(QEvent::HoverMove, pos, pos, QPoint());
                QApplication::sendEvent(x.v->viewport(), &move);
            }
            QApplication::processEvents();
            active_grab(x.v, dir + QStringLiteral("/%1-%2.png").arg(x.name, state));
        }
    };

    capture("normal", -1, true); // 无选中
    capture("sel0", 0, true);
    capture("sel1", 1, true);
    capture("sel7", 7, true);
    capture("hover0", 0, false);
    capture("hover3", 3, false);
    capture("hover7", 7, false);

    // 整容器图（四列并排，最后状态 hover7）
    probe_grab(&container, out_png, 940, 400);

    // ---- ③ 扫描线 ----
    for (auto &x : views) {
        QImage n(dir + QStringLiteral("/%1-normal.png").arg(x.name));
        QImage s(dir + QStringLiteral("/%1-sel1.png").arg(x.name));
        QImage sf(dir + QStringLiteral("/%1-sel0.png").arg(x.name));
        QImage sl(dir + QStringLiteral("/%1-sel7.png").arg(x.name));
        QImage h(dir + QStringLiteral("/%1-hover3.png").arg(x.name));
        QString p = x.name;
        dump_gray_row(n, qPrintable(p + "-normal-mid-y20"), 20, 0, 203);
        dump_gray_row(n, qPrintable(p + "-normal-top-y4"), 4, 0, 203);
        dump_gray_row(n, qPrintable(p + "-normal-rowtop-y8"), 8, 0, 203);
        dump_runs_col(n, qPrintable(p + "-normal-col-x2"), 2, 0, 90);
        dump_runs_col(n, qPrintable(p + "-normal-col-x100"), 100, 0, 90);
        dump_gray_row(s, qPrintable(p + "-sel1-mid-y60"), 60, 0, 203);
        dump_runs_col(s, qPrintable(p + "-sel1-col-x2"), 2, 40, 130);
        dump_gray_row(sf, qPrintable(p + "-sel0-y4"), 4, 0, 203);
        dump_gray_row(sf, qPrintable(p + "-sel0-y20"), 20, 0, 203);
        dump_gray_row(sl, qPrintable(p + "-sel7-mid-y300"), 300, 0, 203);
        dump_gray_row(h, qPrintable(p + "-hover3-mid-y140"), 140, 0, 203);
        // 文字 bbox（行内与底色差异且灰度差>40），normal 行 0 / sel1 行 1 / nobg 行 0
        auto text_bbox = [&](const QImage &img, int y0, int y1, const char *tag) {
            int minx = 999, maxx = -1, miny = 999, maxy = -1;
            QRgb base = img.pixel(100, y0 + 30 - 8);
            for (int y = y0; y < y1; ++y)
                for (int xx = 0; xx < 204; ++xx) {
                    QRgb c = img.pixel(xx, y);
                    if (abs(qGray(c) - qGray(base)) > 40) {
                        minx = qMin(minx, xx); maxx = qMax(maxx, xx);
                        miny = qMin(miny, y); maxy = qMax(maxy, y);
                    }
                }
            printf("%s bbox=(%d,%d,%d,%d) base=%06X\n", tag, minx, miny,
                   maxx - minx + 1, maxy - miny + 1, unsigned(base & 0xFFFFFF));
        };
        text_bbox(s, 40, 70, qPrintable(p + "-sel1-textbbox"));
        if (QString(x.name) == "nobg")
            text_bbox(n, 0, 30, qPrintable(p + "-normal-textbbox"));
    }

    // 文字起点/颜色：normal 与 selected 行内找到第一处非底色像素（x>10 避开圆角）
    for (auto &x : views) {
        for (const char *state : {"normal", "sel1"}) {
            QImage img(dir + QStringLiteral("/%1-%2.png").arg(x.name, state));
            int base_y = (!strcmp(state, "normal")) ? 20 : 60;
            QRgb bg = img.pixel(12, base_y - 14);
            int minx = -1;
            QRgb text_px = 0;
            for (int y = base_y - 16; y < base_y + 16 && minx < 0; ++y)
                for (int xx = 10; xx < 203; ++xx) {
                    QRgb c = img.pixel(xx, y);
                    if (c != bg && qGray(c) < qGray(bg) - 40) {
                        minx = xx;
                        text_px = c;
                        break;
                    }
                }
            printf("[%s-%s] bg@ (12,%d)=%06X firstTextX=%d color=%06X\n",
                   x.name, state, base_y - 14, unsigned(bg & 0xFFFFFF), minx,
                   unsigned(text_px & 0xFFFFFF));
        }
    }

    // ---- ④ 选中/悬停配色直方图（量化真值）----
    for (auto &x : views) {
        for (const char *state : {"normal", "sel1", "hover3"}) {
            QImage img(dir + QStringLiteral("/%1-%2.png").arg(x.name, state));
            QHash<QRgb, int> hist;
            for (int y = 0; y < 160; ++y)
                for (int xx = 0; xx < 204; ++xx)
                    hist[img.pixel(xx, y) & 0xFFFFFF]++;
            QList<QPair<int, QRgb>> top;
            for (auto it = hist.begin(); it != hist.end(); ++it)
                top.append({it.value(), it.key()});
            std::sort(top.begin(), top.end(), [](const QPair<int, QRgb> &a, const QPair<int, QRgb> &b) {
                return a.first > b.first;
            });
            printf("[%s-%s] top:", x.name, state);
            for (int i = 0; i < 6 && i < top.size(); ++i)
                printf(" %06X×%d", unsigned(top[i].second), top[i].first);
            printf("\n");
        }
    }

    // ---- ⑤ 委托 margins 随背景型切换 ----
    {
        DListView tmp;
        auto *d = static_cast<DStyledItemDelegate *>(tmp.itemDelegate());
        printf("margins fresh=(%d,%d,%d,%d) bg=%d\n", d->margins().left(), d->margins().top(),
               d->margins().right(), d->margins().bottom(), int(d->backgroundType()));
        d->setBackgroundType(DStyledItemDelegate::RoundedBackground);
        printf("margins rounded=(%d,%d,%d,%d) bg=%d\n", d->margins().left(), d->margins().top(),
               d->margins().right(), d->margins().bottom(), int(d->backgroundType()));
        d->setBackgroundType(DStyledItemDelegate::ClipCornerBackground);
        printf("margins clip=(%d,%d,%d,%d) bg=%d\n", d->margins().left(), d->margins().top(),
               d->margins().right(), d->margins().bottom(), int(d->backgroundType()));
        d->setBackgroundType(DStyledItemDelegate::NoBackground);
        printf("margins nobg=(%d,%d,%d,%d) bg=%d\n", d->margins().left(), d->margins().top(),
               d->margins().right(), d->margins().bottom(), int(d->backgroundType()));
    }

    // ---- ⑥ bounce 采样：独立 DBounceAnimation + 160 高视口 ----
    {
        QWidget bc;
        bc.setAutoFillBackground(true);
        bc.resize(240, 200);
        QPalette bp = bc.palette();
        bp.setColor(QPalette::Window, parent_bg);
        bc.setPalette(bp);
        DListView *bv = new DListView(&bc);
        bv->setItemSize(QSize(204, 40));
        bv->setBackgroundType(DStyledItemDelegate::RoundedBackground);
        auto *model = new QStandardItemModel(bv);
        for (int i = 1; i <= 8; ++i)
            model->appendRow(new QStandardItem(QStringLiteral("列表项 %1").arg(i)));
        bv->setModel(model);
        bv->setGeometry(10, 10, 204, 160);
        DBounceAnimation bounce(bv);
        bounce.setAnimationTarget(bv);
        bc.show();
        bc.activateWindow();
        QElapsedTimer t;
        t.start();
        while (t.elapsed() < 300)
            QApplication::processEvents();
        printf("bounce: range=%d..%d value=%d\n", bv->verticalScrollBar()->minimum(),
               bv->verticalScrollBar()->maximum(), bv->verticalScrollBar()->value());
        // 顶部继续向上滚（delta>0）→ 越界
        QPoint vp_c = bv->viewport()->rect().center();
        QWheelEvent up(QPointF(vp_c), QPointF(bv->viewport()->mapToGlobal(vp_c)),
                       QPoint(0, 120), QPoint(0, 120), Qt::NoButton, Qt::NoModifier,
                       Qt::NoScrollPhase, false);
        QElapsedTimer bt;
        bt.start();
        QApplication::sendEvent(bv->viewport(), &up);
        QList<int> marks = {0, 10, 20, 30, 50, 80, 100, 120, 150, 200, 300, 500, 800, 1100, 1300};
        int mi = 0;
        while (mi < marks.size()) {
            if (bt.elapsed() >= marks[mi]) {
                QImage frame = bv->viewport()->grab().toImage();
                int first_bg = -1;
                for (int y = 0; y < frame.height(); ++y) {
                    if ((frame.pixel(100, y) & 0xFFFFFF) != (parent_bg.rgb() & 0xFFFFFF)) {
                        first_bg = y;
                        break;
                    }
                }
                printf("bounce t=%dms scroll=%d firstNonBgY=%d\n", bt.elapsed(),
                       bv->verticalScrollBar()->value(), first_bg);
                ++mi;
            }
            QApplication::processEvents();
        }
    }

    return 0;
}
