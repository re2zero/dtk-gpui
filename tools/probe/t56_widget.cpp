// t56_widget.cpp —— T56 Widget 页探针：DCalendarWidget（QCalendarWidget typedef）
// 逐像素真值。
//
// 用法：
//   /tmp/probe/t56_widget /tmp/probe/out56 [--dark]
// 输出（目录下，文件名后缀由 --dark 决定）：
//   cal.png                 日历本体 grab（自然尺寸，通常 391×338）
//   cal-hover-prev.png      悬停「◀」按钮
//   cal-press-prev.png      按下「◀」按钮
//   cal-hover-month.png     悬停月按钮
//   cal-hover-day.png       悬停日期格（11/15）
//   cal-yearedit.png        点年按钮后，原位 QSpinBox
//   year-edit.png           yearEdit 单独 grab
//   month-menu.png          月按钮 QMenu（popup 后 grab）
// 终端打印：控件/子控件几何与 sizeHint、字体（QFontInfo 实际 px/字重）、
//   palette（QPalette/DPalette 关键角色）、model 每格 visualRect/前景/背景、
//   导航周标题分隔线、日期墨迹 bbox、选中圆 bbox、菜单 actionGeometry。
//
// 真值要点（2026-11-30 实测，见 PLAN「T56 决策」）：
// - chameleon Polish：日历 view 换成 QStyledItemDelegate；周末前景 =
//   palette().highlight()（即系统 accent，不是 Qt 源码里的 Qt::red）；
//   导航条背景角色 = Base、布局 margins = PM_TopLevelWindowRadius/2；
//   prev/next 最小 36×36；月/年按钮绑 DFontSizeManager T5（Normal 字重）。
// - 选中格 = PE_PanelItemViewItem 特制分支：cell 矩形取宽=高、居中后
//   adjusted(1,1,-1,-1) 画抗锯齿椭圆 → 直径 = 行高−2。
// - 周标题下分隔线 = CE_ItemViewItem 的 row==0 分支：FrameBorder 色 ×0.05
//   再 alpha=255*0.05，2px 笔，首末列各内缩 PM_ContentsMargins。
// - 年按钮点击 = 原位 QSpinBox（QCalendarWidgetPrivate::_q_yearClicked），
//   不是 QMenu；月按钮 = InstantPopup QMenu（12 项）。
#include "probe_lib.h"

#include <QAbstractItemModel>
#include <QCalendarWidget>
#include <QDir>
#include <QElapsedTimer>
#include <QFontInfo>
#include <QFontMetrics>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QHoverEvent>
#include <QLabel>
#include <QLayout>
#include <QLineEdit>
#include <QMenu>
#include <QMouseEvent>
#include <QSpinBox>
#include <QStyle>
#include <QStyleOption>
#include <QTableView>
#include <QTextCharFormat>
#include <QToolButton>
#include <QVBoxLayout>
#include <cmath>

DWIDGET_USE_NAMESPACE

static int g_bg = 255;

static QString hex(const QColor &c) {
    return QString("rgba(%1,%2,%3,%4)").arg(c.red()).arg(c.green()).arg(c.blue()).arg(c.alpha());
}

static bool save_over(QWidget *w, const QString &png, int bg) {
    QImage img = w->grab().toImage();
    QImage flat(img.size(), QImage::Format_RGB32);
    for (int y = 0; y < img.height(); ++y) {
        for (int x = 0; x < img.width(); ++x) {
            QColor c = img.pixelColor(x, y);
            qreal a = c.alphaF();
            QColor out(int(c.red() * a + bg * (1 - a)), int(c.green() * a + bg * (1 - a)),
                       int(c.blue() * a + bg * (1 - a)));
            flat.setPixelColor(x, y, out);
        }
    }
    bool ok = flat.save(png);
    printf("saved %s %dx%d\n", png.toLocal8Bit().constData(), flat.width(), flat.height());
    return ok;
}

// 区域内非背景色像素的 bbox（按与 bg 的最大通道差 > tol 判定）。
static void ink_bbox(const QImage &img, int x0, int y0, int x1, int y1, QRgb bg,
                     int tol, const char *tag) {
    int minx = 1 << 30, miny = 1 << 30, maxx = -1, maxy = -1, n = 0;
    for (int y = y0; y <= y1 && y < img.height(); ++y) {
        for (int x = x0; x <= x1 && x < img.width(); ++x) {
            QRgb c = img.pixel(x, y);
            int d = qMax(qMax(qAbs(qRed(c) - qRed(bg)), qAbs(qGreen(c) - qGreen(bg))),
                         qAbs(qBlue(c) - qBlue(bg)));
            if (d > tol) {
                minx = qMin(minx, x);
                maxx = qMax(maxx, x);
                miny = qMin(miny, y);
                maxy = qMax(maxy, y);
                ++n;
            }
        }
    }
    if (maxx < 0)
        printf("[%s] 无绘制\n", tag);
    else
        printf("[%s] bbox=(%d,%d)-(%d,%d) %dx%d n=%d\n", tag, minx, miny, maxx, maxy,
               maxx - minx + 1, maxy - miny + 1, n);
}

static void hist_region(const QImage &img, int x0, int y0, int x1, int y1, const char *tag,
                        int topn = 8) {
    QHash<QRgb, int> hist;
    for (int y = y0; y <= y1 && y < img.height(); ++y)
        for (int x = x0; x <= x1 && x < img.width(); ++x)
            hist[img.pixel(x, y) & 0xFFFFFF]++;
    QVector<QPair<int, QRgb>> v;
    for (auto it = hist.begin(); it != hist.end(); ++it)
        v.append({it.value(), it.key()});
    std::sort(v.begin(), v.end(), [](auto &a, auto &b) { return a.first > b.first; });
    printf("[%s] %d colors:", tag, v.size());
    for (int i = 0; i < qMin(topn, v.size()); ++i)
        printf(" %06X×%d", unsigned(v[i].second), v[i].first);
    printf("\n");
}

// 某行颜色 run（只打印变化点）。
static void runs_at(const QImage &img, int y, int x0, int x1, const char *tag) {
    printf("[%s y=%d]", tag, y);
    QRgb prev = img.pixel(x0, y) & 0xFFFFFF;
    printf(" (%d,%06X)", x0, unsigned(prev));
    int printed = 1;
    for (int x = x0 + 1; x <= x1 && x < img.width(); ++x) {
        QRgb c = img.pixel(x, y) & 0xFFFFFF;
        if (c != prev) {
            if (printed++ < 40)
                printf(" (%d,%06X)", x, unsigned(c));
            prev = c;
        }
    }
    printf("%s\n", printed >= 40 ? " …" : "");
}

static void dump_palette(const char *tag) {
    QPalette p = qApp->palette();
    auto row = [&](const char *name, QPalette::ColorRole r) {
        printf("  %-16s Active=%s Inactive=%s Disabled=%s\n", name,
               qPrintable(hex(p.color(QPalette::Active, r))),
               qPrintable(hex(p.color(QPalette::Inactive, r))),
               qPrintable(hex(p.color(QPalette::Disabled, r))));
    };
    printf("[%s QPalette] style=%s\n", tag, qApp->style()->metaObject()->className());
    row("Window", QPalette::Window);
    row("Base", QPalette::Base);
    row("Button", QPalette::Button);
    row("Text", QPalette::Text);
    row("WindowText", QPalette::WindowText);
    row("ButtonText", QPalette::ButtonText);
    row("BrightText", QPalette::BrightText);
    row("Highlight", QPalette::Highlight);
    row("HighlightedText", QPalette::HighlightedText);
    row("AlternateBase", QPalette::AlternateBase);
    DPalette dp = DGuiApplicationHelper::instance()->applicationPalette();
    printf("  DPalette TextTitle=%s TextTips=%s FrameBorder=%s PlaceholderText=%s "
           "ItemBackground=%s\n",
           qPrintable(hex(dp.color(DPalette::TextTitle))),
           qPrintable(hex(dp.color(DPalette::TextTips))),
           qPrintable(hex(dp.color(DPalette::FrameBorder))),
           qPrintable(hex(dp.color(DPalette::PlaceholderText))),
           qPrintable(hex(dp.color(DPalette::ItemBackground))));
}

static void dump_font(const char *tag, const QFont &f) {
    QFontInfo fi(f);
    QFontMetrics fm(f);
    printf("[%s font] family=%s px=%d pt=%g weight=%d bold=%d height=%d ascent=%d "
           "descent=%d\n",
           tag, qPrintable(f.family()), fi.pixelSize(), f.pointSizeF(), int(f.weight()),
           int(f.bold()), fm.height(), fm.ascent(), fm.descent());
}

static void dump_button(const char *tag, QToolButton *b, QWidget *cal) {
    QPoint tl = b->mapTo(cal, QPoint(0, 0));
    printf("[%s] object='%s' geom=(%d,%d %dx%d) sizeHint=%dx%d min=%dx%d "
           "autoRaise=%d style=%d popup=%d iconSize=%dx%d text='%s'\n",
           tag, qPrintable(b->objectName()), tl.x(), tl.y(), b->width(), b->height(),
           b->sizeHint().width(), b->sizeHint().height(), b->minimumWidth(),
           b->minimumHeight(), int(b->autoRaise()), int(b->toolButtonStyle()),
           int(b->popupMode()), b->iconSize().width(), b->iconSize().height(),
           qPrintable(b->text()));
    dump_font(tag, b->font());
    QFontMetrics fm(b->font());
    printf("[%s] advance(text)=%d bbox(text)=%d\n", tag, fm.horizontalAdvance(b->text()),
           fm.boundingRect(b->text()).width());
    if (QMenu *m = b->menu())
        printf("[%s] menu=%s actions=%d\n", tag, m->metaObject()->className(),
               m->actions().size());
}

static void dump_cell_model(QAbstractItemModel *model, QTableView *view) {
    printf("[model] rows=%d cols=%d\n", model->rowCount(), model->columnCount());
    QFontMetrics fm(view->font());
    printf("[view font] family=%s pixel=%d height=%d ascent=%d descent=%d advance(30)=%d "
           "advance(周一)=%d\n",
           qPrintable(view->font().family()), QFontInfo(view->font()).pixelSize(),
           fm.height(), fm.ascent(), fm.descent(), fm.horizontalAdvance("30"),
           fm.horizontalAdvance("周一"));
    for (int r = 0; r < model->rowCount(); ++r) {
        for (int c = 0; c < model->columnCount(); ++c) {
            QModelIndex idx = model->index(r, c);
            QRect vr = view->visualRect(idx);
            QColor fg = model->data(idx, Qt::ForegroundRole).value<QColor>();
            QColor bg = model->data(idx, Qt::BackgroundRole).value<QColor>();
            QFont f = model->data(idx, Qt::FontRole).value<QFont>();
            QString txt = model->data(idx, Qt::DisplayRole).toString();
            printf("cell r%d c%d rect=(%d,%d %dx%d) text='%s' fg=%s bg=%s fontpx=%d "
                   "bold=%d\n",
                   r, c, vr.x(), vr.y(), vr.width(), vr.height(), qPrintable(txt),
                   qPrintable(hex(fg)), qPrintable(hex(bg)),
                   QFontInfo(f).pixelSize(), int(f.bold()));
        }
    }
}

static void send_hover(QWidget *w, QPoint pos) {
    QEvent enter(QEvent::Enter);
    QApplication::sendEvent(w, &enter);
    QMouseEvent move(QEvent::MouseMove, QPointF(pos), w->mapToGlobal(pos),
                     Qt::NoButton, Qt::NoButton, Qt::NoModifier);
    QApplication::sendEvent(w, &move);
    QHoverEvent hoverEnter(QEvent::HoverEnter, QPointF(pos), QPointF(w->mapToGlobal(pos)));
    QApplication::sendEvent(w, &hoverEnter);
    QHoverEvent hoverMove(QEvent::HoverMove, QPointF(pos), QPointF(w->mapToGlobal(pos)));
    QApplication::sendEvent(w, &hoverMove);
}

int main(int argc, char **argv) {
    QString out_png;
    bool dark = false;
    if (!probe_args(argc, argv, &out_png, &dark))
        return 1;
    DApplication app(argc, argv);
    app.setApplicationName("t56-widget");
    probe_set_theme(dark);

    QDir().mkpath(out_png);
    const QString suffix = dark ? "-dark" : "-light";
    g_bg = dark ? 37 : 255;

    auto pump = [&](int ms) {
        QElapsedTimer t;
        t.start();
        while (t.elapsed() < ms) app.processEvents();
    };

    {
        // generatedBrush 复算：hover = Button ±10L；press = Button -20L +20S 再叠 highlight α0.1
        QColor btn = qApp->palette().color(QPalette::Button);
        QColor hov = DGuiApplicationHelper::adjustColor(
            btn, 0, 0, dark ? 10 : -10, 0, 0, 0, 0);
        QColor pr = DGuiApplicationHelper::adjustColor(btn, 0, 0, -20, 0, 0, 20, 0);
        QColor hi = qApp->palette().color(QPalette::Highlight);
        hi.setAlphaF(0.1);
        QColor prb = DGuiApplicationHelper::blendColor(pr, hi);
        printf("[calc] button=%s hover(adj)=%s press(adj)=%s press(blend)=%s\n",
               qPrintable(hex(btn)), qPrintable(hex(hov)), qPrintable(hex(pr)),
               qPrintable(hex(prb)));
    }
    dump_palette(dark ? "dark" : "light");
    dump_font("app", qApp->font());

    QWidget host;
    host.setObjectName("host");
    QVBoxLayout *hostLayout = new QVBoxLayout(&host);
    hostLayout->setContentsMargins(0, 0, 0, 0);
    hostLayout->setSpacing(0);
    QCalendarWidget *cal = new QCalendarWidget(&host);
    cal->setObjectName("cal");
    cal->setSelectedDate(QDate(2026, 11, 29));
    cal->setCurrentPage(2026, 11);
    hostLayout->addWidget(cal, 0, Qt::AlignHCenter | Qt::AlignTop);
    host.resize(1542, 800);
    host.show();
    pump(400);
    // golden 里日历高度被页面布局拉伸到 338（nav 58 + 7×40）；宽度仍是
    // minimumSizeHint 的 392（7×56）。显式固定成同一尺寸取真值。
    cal->setFixedSize(392, 337);
    pump(300);

    printf("[cal] pos=(%d,%d) size=%dx%d sizeHint=%dx%d minSizeHint=%dx%d\n", cal->x(),
           cal->y(), cal->width(), cal->height(), cal->sizeHint().width(),
           cal->sizeHint().height(), cal->minimumSizeHint().width(),
           cal->minimumSizeHint().height());
    dump_font("cal", cal->font());

    QWidget *nav = cal->findChild<QWidget *>("qt_calendar_navigationbar");
    auto *prev = cal->findChild<QToolButton *>("qt_calendar_prevmonth");
    auto *next = cal->findChild<QToolButton *>("qt_calendar_nextmonth");
    auto *monthBtn = cal->findChild<QToolButton *>("qt_calendar_monthbutton");
    auto *yearBtn = cal->findChild<QToolButton *>("qt_calendar_yearbutton");
    auto *yearEdit = cal->findChild<QSpinBox *>("qt_calendar_yearedit");
    auto *view = cal->findChild<QTableView *>("qt_calendar_calendarview");
    if (nav) {
        QPoint tl = nav->mapTo(cal, QPoint(0, 0));
        printf("[nav] geom=(%d,%d %dx%d) sizeHint=%dx%d bgRole=%d margins=%d,%d,%d,%d "
               "spacing=%d\n",
               tl.x(), tl.y(), nav->width(), nav->height(), nav->sizeHint().width(),
               nav->sizeHint().height(), int(nav->backgroundRole()),
               nav->layout()->contentsMargins().left(),
               nav->layout()->contentsMargins().top(),
               nav->layout()->contentsMargins().right(),
               nav->layout()->contentsMargins().bottom(), nav->layout()->spacing());
    }
    if (prev) dump_button("prev", prev, cal);
    if (next) dump_button("next", next, cal);
    if (monthBtn) dump_button("month", monthBtn, cal);
    if (yearBtn) dump_button("year", yearBtn, cal);
    if (view) {
        QPoint tl = view->mapTo(cal, QPoint(0, 0));
        printf("[view] geom=(%d,%d %dx%d) frameWidth=%d grid=%d "
               "hbarVisible=%d vbarVisible=%d\n",
               tl.x(), tl.y(), view->width(), view->height(), view->frameWidth(),
               int(view->showGrid()), int(view->horizontalHeader()->isVisible()),
               int(view->verticalHeader()->isVisible()));
        if (view->model())
            dump_cell_model(view->model(), view);
    }
    if (yearEdit) {
        printf("[yearEdit] visible=%d geom=(%d,%d %dx%d) sizeHint=%dx%d maxw=%d "
               "frame=%d buttonSymbols=%d value=%d\n",
               int(yearEdit->isVisible()), yearEdit->x(), yearEdit->y(),
               yearEdit->width(), yearEdit->height(), yearEdit->sizeHint().width(),
               yearEdit->sizeHint().height(), yearEdit->maximumWidth(),
               int(yearEdit->hasFrame()), int(yearEdit->buttonSymbols()),
               yearEdit->value());
    }
    // 周末格式（chameleon updateWeekendTextFormat 的落地值）
    printf("[weekday fmt] Sat fg=%s Sun fg=%s header fmt px=%d\n",
           qPrintable(hex(cal->weekdayTextFormat(Qt::Saturday).foreground().color())),
           qPrintable(hex(cal->weekdayTextFormat(Qt::Sunday).foreground().color())),
           QFontInfo(cal->headerTextFormat().font()).pixelSize());

    // ---- 正常态 grab（先清焦点：golden 的日历没有键盘焦点，选中圆无线框）----
    cal->setFocusPolicy(Qt::NoFocus);
    if (view) view->clearFocus();
    qApp->setActiveWindow(cal->window());
    pump(200);
    printf("[focus] cal focus=%d view focus=%d\n", int(cal->hasFocus()),
           int(view && view->hasFocus()));
    const QString calPng = out_png + "/cal" + suffix + ".png";
    save_over(cal, calPng, g_bg);
    QImage img(calPng);
    hist_region(img, 0, 0, cal->width() - 1, nav ? nav->height() - 1 : 57, "nav-hist");
    // 导航条：各按钮墨迹 bbox（相对日历）
    if (prev && next && monthBtn && yearBtn) {
        auto btn_bbox = [&](QToolButton *b, const char *tag) {
            QPoint tl = b->mapTo(cal, QPoint(0, 0));
            ink_bbox(img, tl.x(), tl.y(), tl.x() + b->width() - 1,
                     tl.y() + b->height() - 1, img.pixel(2, 2), 6, tag);
        };
        btn_bbox(prev, "prev-ink");
        btn_bbox(next, "next-ink");
        btn_bbox(monthBtn, "month-ink");
        btn_bbox(yearBtn, "year-ink");
    }
    if (view) {
        QPoint vtl = view->mapTo(cal, QPoint(0, 0));
        // 周标题行（row0）分隔线：行剖面
        for (int y = vtl.y() - 2; y <= vtl.y() + 42; ++y) {
            if (y < 0 || y >= img.height())
                continue;
            int n = 0, minx = 1 << 30, maxx = -1;
            for (int x = vtl.x(); x < vtl.x() + view->width(); ++x) {
                QRgb c = img.pixel(x, y) & 0xFFFFFF;
                if (c != 0xFFFFFF && c != 0x282828) {
                    ++n;
                    minx = qMin(minx, x);
                    maxx = qMax(maxx, x);
                }
            }
            if (n > view->width() / 2)
                printf("[header-sep] y=%d n=%d x=%d..%d color=%06X\n", y, n, minx, maxx,
                       unsigned(img.pixel(minx + 2, y) & 0xFFFFFF));
        }
        // 单元格墨迹 + 选中圆
        for (int r = 0; r <= 6; ++r) {
            for (int c = 0; c < 7; ++c) {
                QRect vr = view->visualRect(view->model()->index(r, c));
                if (!vr.isValid())
                    continue;
                char tag[64];
                snprintf(tag, sizeof tag, "cell r%dc%d", r, c);
                // 文字墨迹（避开选中圆区域时仍能取到白字，颜色另测）
                ink_bbox(img, vtl.x() + vr.x() + 2, vtl.y() + vr.y() + 2,
                         vtl.x() + vr.x() + vr.width() - 3,
                         vtl.y() + vr.y() + vr.height() - 3, img.pixel(2, 2), 18, tag);
            }
        }
        // 选中圆 bbox（accent 像素，只扫选中格内部）
        QColor hi = qApp->palette().color(QPalette::Highlight);
        QRect selCell = view->visualRect(view->model()->index(5, 6));
        int minx = 1 << 30, miny = 1 << 30, maxx = -1, maxy = -1;
        for (int y = vtl.y() + selCell.y(); y < vtl.y() + selCell.y() + selCell.height();
             ++y) {
            for (int x = vtl.x() + selCell.x(); x < vtl.x() + selCell.x() + selCell.width();
                 ++x) {
                QColor c = img.pixelColor(x, y);
                if (qAbs(c.red() - hi.red()) < 30 && qAbs(c.green() - hi.green()) < 30 &&
                    qAbs(c.blue() - hi.blue()) < 30) {
                    minx = qMin(minx, x);
                    miny = qMin(miny, y);
                    maxx = qMax(maxx, x);
                    maxy = qMax(maxy, y);
                }
            }
        }
        printf("[selected-circle] highlight=%s bbox=(%d,%d)-(%d,%d) %dx%d "
               "viewOrigin=(%d,%d)\n",
               qPrintable(hex(hi)), minx, miny, maxx, maxy, maxx - minx + 1,
               maxy - miny + 1, vtl.x(), vtl.y());
        // 选中圆中心/半径行剖面（只扫选中格所在行）
        int cy = (miny + maxy) / 2;
        if (maxx >= 0)
            runs_at(img, cy, vtl.x() + (minx + maxx) / 2 - 40,
                    vtl.x() + (minx + maxx) / 2 + 40, "selected-mid-row");
    }

    // ---- 月按钮 hover（不点击，避免改月）----
    if (monthBtn) {
        send_hover(monthBtn, monthBtn->rect().center());
        pump(120);
        printf("[month-hover-state] text='%s' geom=(%d,%d %dx%d) sizeHint=%dx%d fontpx=%d "
               "advance=%d\n",
               qPrintable(monthBtn->text()), monthBtn->x(), monthBtn->y(),
               monthBtn->width(), monthBtn->height(), monthBtn->sizeHint().width(),
               monthBtn->sizeHint().height(), QFontInfo(monthBtn->font()).pixelSize(),
               monthBtn->fontMetrics().horizontalAdvance(monthBtn->text()));
        save_over(monthBtn, out_png + "/month-btn-hover" + suffix + ".png", g_bg);
        save_over(cal, out_png + "/cal-hover-month" + suffix + ".png", g_bg);
        QImage himg(out_png + "/cal-hover-month" + suffix + ".png");
        QPoint tl = monthBtn->mapTo(cal, QPoint(0, 0));
        hist_region(himg, tl.x(), tl.y(), tl.x() + monthBtn->width() - 1,
                    tl.y() + monthBtn->height() - 1, "hover-month-btn");
        QEvent leave(QEvent::Leave);
        QApplication::sendEvent(monthBtn, &leave);
        pump(80);
    }

    // ---- 月菜单：InstantPopup 的真实锚点 = 按钮 bottomLeft + (0,1)
    //      （Qt6 qtoolbutton.cpp positionMenu；不能用真实 press——QMenu::exec 阻塞）
    if (monthBtn && monthBtn->menu()) {
        QMenu *menu = monthBtn->menu();
        QPoint at = monthBtn->mapToGlobal(monthBtn->rect().bottomLeft()) + QPoint(0, 1);
        menu->popup(at);
        pump(300);
        printf("[month-menu] visible=%d geom=%d,%d %dx%d sizeHint=%dx%d fontpx=%d "
               "actions=%d relToBtn=(%d,%d)\n",
               int(menu->isVisible()), menu->x(), menu->y(), menu->width(),
               menu->height(), menu->sizeHint().width(), menu->sizeHint().height(),
               QFontInfo(menu->font()).pixelSize(), menu->actions().size(),
               menu->x() - monthBtn->mapToGlobal(QPoint(0, 0)).x(),
               menu->y() - monthBtn->mapToGlobal(QPoint(0, 0)).y());
        for (int i = 0; i < menu->actions().size(); ++i) {
            QRect ar = menu->actionGeometry(menu->actions().at(i));
            printf("[month-menu] action %d '%s' rect=(%d,%d %dx%d)\n", i,
                   qPrintable(menu->actions().at(i)->text()), ar.x(), ar.y(),
                   ar.width(), ar.height());
        }
        save_over(menu, out_png + "/month-menu" + suffix + ".png", g_bg);
        QImage mimg(out_png + "/month-menu" + suffix + ".png");
        hist_region(mimg, 0, 0, mimg.width() - 1, mimg.height() - 1, "month-menu-hist");
        runs_at(mimg, 8, 0, mimg.width() - 1, "month-menu-top");
        runs_at(mimg, mimg.height() / 2, 0, mimg.width() - 1, "month-menu-mid");
        menu->hide();
        pump(120);
    }

    // ---- 左右翻页 hover/press（press+release 会真正换月，之后恢复）----
    if (prev) {
        send_hover(prev, prev->rect().center());
        pump(120);
        save_over(cal, out_png + "/cal-hover-prev" + suffix + ".png", g_bg);
        QImage himg(out_png + "/cal-hover-prev" + suffix + ".png");
        QPoint tl = prev->mapTo(cal, QPoint(0, 0));
        hist_region(himg, tl.x(), tl.y(), tl.x() + prev->width() - 1,
                    tl.y() + prev->height() - 1, "hover-prev-btn");
        QMouseEvent press(QEvent::MouseButtonPress, QPointF(prev->rect().center()),
                          prev->mapToGlobal(prev->rect().center()), Qt::LeftButton,
                          Qt::LeftButton, Qt::NoModifier);
        QApplication::sendEvent(prev, &press);
        pump(120);
        save_over(cal, out_png + "/cal-press-prev" + suffix + ".png", g_bg);
        QImage pimg(out_png + "/cal-press-prev" + suffix + ".png");
        hist_region(pimg, tl.x(), tl.y(), tl.x() + prev->width() - 1,
                    tl.y() + prev->height() - 1, "press-prev-btn");
        QMouseEvent release(QEvent::MouseButtonRelease, QPointF(prev->rect().center()),
                            prev->mapToGlobal(prev->rect().center()), Qt::LeftButton,
                            Qt::NoButton, Qt::NoModifier);
        QApplication::sendEvent(prev, &release);
        QEvent leave(QEvent::Leave);
        QApplication::sendEvent(prev, &leave);
        pump(150);
        // 恢复 2026-11 / 选 29（press+release 已把页面切到 10 月）
        cal->setCurrentPage(2026, 11);
        cal->setSelectedDate(QDate(2026, 11, 29));
        pump(200);
    }

    // ---- 日期格 hover（chameleon 日历分支无 hover 绘制，预期与 normal 相同）----
    if (view) {
        QRect cell = view->visualRect(view->model()->index(3, 2));
        QPoint pos = cell.center();
        send_hover(view->viewport(), pos);
        pump(150);
        save_over(cal, out_png + "/cal-hover-day" + suffix + ".png", g_bg);
        printf("[hover-day] cell=(%d,%d %dx%d)\n", cell.x(), cell.y(), cell.width(),
               cell.height());
        QEvent leave(QEvent::Leave);
        QApplication::sendEvent(view->viewport(), &leave);
        pump(80);
    }

    // ---- 年编辑框（点击年按钮 → 原位 QSpinBox，selectAll）----
    if (yearBtn && yearEdit) {
        yearBtn->click();
        pump(250);
        printf("[yearEdit-after-click] visible=%d geom=(%d,%d %dx%d) sizeHint=%dx%d "
               "maxw=%d value=%d focus=%d selAll=%d\n",
               int(yearEdit->isVisible()), yearEdit->x(), yearEdit->y(),
               yearEdit->width(), yearEdit->height(), yearEdit->sizeHint().width(),
               yearEdit->sizeHint().height(), yearEdit->maximumWidth(), yearEdit->value(),
               int(yearEdit->hasFocus()),
               int(yearEdit->findChild<QLineEdit *>() &&
                   !yearEdit->findChild<QLineEdit *>()->selectedText().isEmpty()));
        dump_font("yearEdit", yearEdit->font());
        save_over(cal, out_png + "/cal-yearedit" + suffix + ".png", g_bg);
        save_over(yearEdit, out_png + "/year-edit" + suffix + ".png", g_bg);
        QImage yimg(out_png + "/year-edit" + suffix + ".png");
        hist_region(yimg, 0, 0, yimg.width() - 1, yimg.height() - 1, "year-edit-hist");
        if (yimg.width() > 20) {
            runs_at(yimg, 0, 0, yimg.width() - 1, "year-edit-top");
            runs_at(yimg, yimg.height() - 1, 0, yimg.width() - 1, "year-edit-bottom");
            runs_at(yimg, yimg.height() / 2, 0, yimg.width() - 1, "year-edit-mid");
        }
        yearEdit->hide();
        yearBtn->show();
        pump(120);
    }

    // 深色下 SP_ArrowLeft/Right 图标单独 grab（判断是内置折线还是主题图标）
    if (prev && next) {
        save_over(prev, out_png + "/prev-icon" + suffix + ".png", g_bg);
        save_over(next, out_png + "/next-icon" + suffix + ".png", g_bg);
    }

    printf("done %s\n", dark ? "dark" : "light");
    return 0;
}
