// t45_tree.cpp —— T45 Tree 页探针：DTreeView(=QTreeView) / DHeaderView(=QHeaderView)
//                / DGroupBox(=QGroupBox) / DBackgroundGroup 真值（v2）。
// 用法：/tmp/probe/t45_tree /tmp/probe/out45/container-light.png [--dark]
//
// v2 修正（v1 教训）：
// - show-all 循环会把 QTreeView 自带表头也 show 出来（覆盖 setHeaderHidden）→
//   行 y 全部被表头高度偏移。v2 在 show 后强制 header()->hide() 再取值。
// - 表头 hover/pressed 合成事件不生效（QHeaderView 不吃合成 Hover）→ 改用
//   paintSection + QStyleOptionHeader 强制态（与 T43 QStyleOption 同思路）。
// - QStyleOptionGroupBox 文本成员叫 text 不是 title。
// 枚举序：BackgroundType = NoBackground(0)/ClipCornerBackground(1)/RoundedBackground(2)。
#include "probe_lib.h"

#include <QBoxLayout>
#include <QDir>
#include <QElapsedTimer>
#include <QFileInfo>
#include <QFrame>
#include <QGroupBox>
#include <QHeaderView>
#include <QHoverEvent>
#include <QImage>
#include <QLabel>
#include <QPainter>
#include <QStandardItemModel>
#include <QTreeView>
#include <QStyleOptionHeader>
#include <QStyleOptionGroupBox>
#include <dbackgroundgroup.h>
#include <dstyleditemdelegate.h>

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

// 区域内非 bg 像素包盒（箭头/文字墨迹定位用）
static QRect ink_bbox(const QImage &img, const QRect &area, QRgb bg, int tol = 12) {
    int x0 = INT_MAX, y0 = INT_MAX, x1 = -1, y1 = -1;
    for (int y = area.y(); y < area.y() + area.height(); ++y)
        for (int x = area.x(); x < area.x() + area.width(); ++x) {
            QColor c = img.pixelColor(x, y), b(bg);
            if (qAbs(c.red() - b.red()) > tol || qAbs(c.green() - b.green()) > tol ||
                qAbs(c.blue() - b.blue()) > tol) {
                x0 = qMin(x0, x); y0 = qMin(y0, y);
                x1 = qMax(x1, x); y1 = qMax(y1, y);
            }
        }
    if (x1 < 0)
        printf("none");
    else
        printf("(%d,%d,%d,%d)", x0, y0, x1 - x0 + 1, y1 - y0 + 1);
    return QRect();
}

static void active_grab(QWidget *w, const QString &png) {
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

static void hover_at(QWidget *vp, const QPoint &pos) {
    vp->setAttribute(Qt::WA_Hover, true);
    vp->setMouseTracking(true);
    QHoverEvent enter(QEvent::HoverEnter, pos, pos, QPoint());
    QApplication::sendEvent(vp, &enter);
    QHoverEvent move(QEvent::HoverMove, pos, pos, QPoint());
    QApplication::sendEvent(vp, &move);
    QApplication::processEvents();
}

// 暴露 protected initStyleOption（对齐/字体真值）。
class ProbeDelegate : public DStyledItemDelegate {
public:
    using DStyledItemDelegate::DStyledItemDelegate;
    QStyleOptionViewItem option_for(const QModelIndex &idx, const QStyleOptionViewItem &base) const {
        QStyleOptionViewItem opt = base;
        initStyleOption(&opt, idx);
        return opt;
    }
};

// 表头强制态真值（Qt6 paintSection 只收 logicalIndex → 直接 drawControl CE_Header）。
class ProbeHeader : public QHeaderView {
public:
    using QHeaderView::QHeaderView;
    void paint_forced(QImage *img, int section, QStyle::State extra,
                      QStyleOptionHeader::SortIndicator sort) {
        QPainter p(img);
        QStyleOptionHeader opt;
        initStyleOption(&opt);
        opt.rect = QRect(0, 0, img->width(), img->height());
        opt.section = section;
        opt.orientation = Qt::Horizontal;
        opt.position = QStyleOptionHeader::Beginning;
        opt.selectedPosition = QStyleOptionHeader::NotAdjacent;
        opt.sortIndicator = sort;
        opt.state |= extra | QStyle::State_Horizontal;
        opt.text = model()->headerData(section, Qt::Horizontal).toString();
        opt.textAlignment = Qt::AlignCenter;
        style()->drawControl(QStyle::CE_Header, &opt, &p, this);
        p.end();
    }
};

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t45-tree-probe");
    QString out_png = QStringLiteral("/tmp/probe/out45/container-light.png");
    bool dark = false;
    if (!probe_args(argc, argv, &out_png, &dark))
        return 1;
    probe_set_theme(dark);
    QDir().mkpath(QFileInfo(out_png).absolutePath());
    const QString dir = QFileInfo(out_png).absolutePath();
    const QColor parent_bg = dark ? QColor(0x25, 0x25, 0x25) : QColor(0xF8, 0xF8, 0xF8);

    QWidget container;
    container.setAutoFillBackground(true);
    container.resize(1020, 560);
    QPalette pal = container.palette();
    pal.setColor(QPalette::Window, parent_bg);
    container.setPalette(pal);

    // ---- A) DTreeView（三层树，展开 好友/工作；单列）----
    auto *model = new QStandardItemModel(&container);
    auto add = [&](QStandardItem *parent, const QString &t) {
        auto *it = new QStandardItem(t);
        if (parent)
            parent->appendRow(it);
        else
            model->appendRow(it);
        return it;
    };
    add(nullptr, QStringLiteral("新的朋友"));
    auto *grp = add(nullptr, QStringLiteral("群"));
    add(grp, QStringLiteral("Deepin 开发群"));
    auto *fr = add(nullptr, QStringLiteral("好友"));
    add(fr, QStringLiteral("张三"));
    add(fr, QStringLiteral("安吉"));
    auto *wk = add(fr, QStringLiteral("工作"));
    add(wk, QStringLiteral("Barbara"));
    auto *cl = add(nullptr, QStringLiteral("同学"));
    add(cl, QStringLiteral("Mae Atkins"));

    QTreeView *tree = new QTreeView(&container);
    tree->setModel(model);
    tree->setItemDelegate(new DStyledItemDelegate(tree));
    tree->setHeaderHidden(true);
    tree->expand(model->index(2, 0));
    tree->expand(model->index(2, 0, model->index(2, 0)).sibling(2, 0)); // 工作
    tree->setSelectionMode(QAbstractItemView::SingleSelection);
    tree->setGeometry(20, 20, 280, 400);

    // ---- B) DHeaderView（探针子类，4 段与 gallery 同宽）----
    auto *hmodel = new QStandardItemModel(0, 4, &container);
    hmodel->setHeaderData(0, Qt::Horizontal, QStringLiteral("名称"));
    hmodel->setHeaderData(1, Qt::Horizontal, QStringLiteral("修改时间"));
    hmodel->setHeaderData(2, Qt::Horizontal, QStringLiteral("类型"));
    hmodel->setHeaderData(3, Qt::Horizontal, QStringLiteral("大小"));
    ProbeHeader *header = new ProbeHeader(Qt::Horizontal, &container);
    header->setModel(hmodel);
    header->setSectionsClickable(true);
    header->setSortIndicatorShown(true);
    header->setSortIndicator(0, Qt::AscendingOrder);
    header->setStretchLastSection(false);
    header->resizeSection(0, 150);
    header->resizeSection(1, 120);
    header->resizeSection(2, 100);
    header->resizeSection(3, 90);

    // ---- C) DGroupBox（标题 网络；两按钮同 gallery）----
    QGroupBox *gb = new QGroupBox(QStringLiteral("网络"), &container);
    gb->setGeometry(20, 440, 280, 100);
    auto *gl = new QVBoxLayout(gb);
    gl->setContentsMargins(10, 4, 10, 8);
    gl->setSpacing(8);
    auto *b1 = new QPushButton(QStringLiteral("有线连接"), gb);
    auto *b2 = new QPushButton(QStringLiteral("保存"), gb);
    b1->setFixedHeight(36);
    b2->setFixedHeight(36);
    gl->addWidget(b1);
    gl->addWidget(b2);

    // ---- D) DBackgroundGroup（垂直 2 项 / 水平 3 项，行 36）----
    auto mkrow = [&](const QString &t) {
        auto *f = new QFrame(&container);
        f->setFixedHeight(36);
        auto *lab = new QLabel(t, f);
        lab->setStyleSheet("background:transparent;");
        auto *fl = new QHBoxLayout(f);
        fl->setContentsMargins(10, 0, 10, 0);
        fl->addWidget(lab);
        return f;
    };
    auto *bgv = new DBackgroundGroup(new QVBoxLayout, &container);
    bgv->setItemMargins(QMargins(8, 8, 8, 8));
    bgv->layout()->addWidget(mkrow(QStringLiteral("蓝牙")));
    bgv->layout()->addWidget(mkrow(QStringLiteral("蓝牙设备可被发现")));
    bgv->setGeometry(320, 140, 280, 110);
    auto *bgh = new DBackgroundGroup(new QHBoxLayout, &container);
    bgh->setItemMargins(QMargins(8, 8, 8, 8));
    bgh->layout()->addWidget(mkrow(QStringLiteral("自动")));
    bgh->layout()->addWidget(mkrow(QStringLiteral("手动")));
    bgh->layout()->addWidget(mkrow(QStringLiteral("禁用")));
    bgh->setGeometry(620, 140, 240, 52);

    header->setGeometry(320, 300, 480, header->sizeHint().height());
    header->show();

    for (QWidget *w : container.findChildren<QWidget *>()) {
        if (w != &container)
            w->show();
    }
    // show-all 会把 tree 自带表头 re-show，重新藏掉（v2 教训）
    tree->header()->hide();
    container.show();
    container.activateWindow();
    container.raise();
    QElapsedTimer wait;
    wait.start();
    while (wait.elapsed() < 200)
        QApplication::processEvents();
    container.clearFocus();
    QApplication::processEvents();

    // ---- ① 属性真值 ----
    {
        auto *d = static_cast<DStyledItemDelegate *>(tree->itemDelegate());
        printf("[enum] NoBackground=%d ClipCorner=%d Rounded=%d\n", int(DStyledItemDelegate::NoBackground),
               int(DStyledItemDelegate::ClipCornerBackground), int(DStyledItemDelegate::RoundedBackground));
        printf("[tree] indentation=%d headerH(after hide)=%d frameW=%d bgType=%d "
               "margins=(%d,%d,%d,%d)\n",
               tree->indentation(), tree->header()->height(), tree->frameWidth(),
               int(d->backgroundType()), d->margins().left(), d->margins().top(),
               d->margins().right(), d->margins().bottom());
        for (int r = 0; r < model->rowCount(); ++r) {
            QModelIndex idx = model->index(r, 0);
            QRect rc = tree->visualRect(idx);
            printf("  row(%d) rect=(%d,%d,%d,%d)\n", r, rc.x(), rc.y(), rc.width(), rc.height());
        }
        for (int cr = 0; cr < model->rowCount(model->index(2, 0)); ++cr) {
            QRect rc = tree->visualRect(model->index(cr, 0, model->index(2, 0)));
            printf("  row(2,%d) rect=(%d,%d,%d,%d)\n", cr, rc.x(), rc.y(), rc.width(), rc.height());
        }
        // 委托 option：对齐/字体
        QStyleOptionViewItem base;
        base.initFrom(tree);
        base.rect = tree->visualRect(model->index(1, 0));
        base.widget = tree;
        base.state = QStyle::State_Enabled | QStyle::State_Active;
        QStyleOptionViewItem opt = base;
        ProbeDelegate pd(tree);
        opt = pd.option_for(model->index(1, 0), base);
        printf("[tree-option] displayAlignment=%d font=%s %dpt inkH=%d\n", int(opt.displayAlignment),
               opt.font.family().toUtf8().constData(), opt.font.pointSize(),
               QFontMetrics(opt.font).height());
        // 调色板（与 gpui 常量对账）
        QPalette pal0 = DGuiApplicationHelper::instance()->applicationPalette();
        auto hex0 = [](const QColor &c) { return QStringLiteral("#%1").arg(c.rgba(), 8, 16, QChar('0')); };
        printf("[dtkpalette] Window=%s Base=%s WindowText=%s Text=%s Highlight=%s Button=%s "
               "Mid=%s Midlight=%s Dark=%s Light=%s FrameBorder=%s\n",
               hex0(pal0.color(QPalette::Window)).toUtf8().constData(),
               hex0(pal0.color(QPalette::Base)).toUtf8().constData(),
               hex0(pal0.color(QPalette::WindowText)).toUtf8().constData(),
               hex0(pal0.color(QPalette::Text)).toUtf8().constData(),
               hex0(pal0.color(QPalette::Highlight)).toUtf8().constData(),
               hex0(pal0.color(QPalette::Button)).toUtf8().constData(),
               hex0(pal0.color(QPalette::Mid)).toUtf8().constData(),
               hex0(pal0.color(QPalette::Midlight)).toUtf8().constData(),
               hex0(pal0.color(QPalette::Dark)).toUtf8().constData(),
               hex0(pal0.color(QPalette::Light)).toUtf8().constData(),
               "n/a");
        QPalette pal2 = tree->palette();
        auto hex = [](const QColor &c) { return QStringLiteral("#%1").arg(c.rgba(), 8, 16, QChar('0')); };
        printf("[palette] Window=%s Base=%s WindowText=%s Text=%s Highlight=%s HighlightedText=%s "
               "Button=%s ButtonText=%s\n",
               hex(pal2.color(QPalette::Window)).toUtf8().constData(),
               hex(pal2.color(QPalette::Base)).toUtf8().constData(),
               hex(pal2.color(QPalette::WindowText)).toUtf8().constData(),
               hex(pal2.color(QPalette::Text)).toUtf8().constData(),
               hex(pal2.color(QPalette::Highlight)).toUtf8().constData(),
               hex(pal2.color(QPalette::HighlightedText)).toUtf8().constData(),
               hex(pal2.color(QPalette::Button)).toUtf8().constData(),
               hex(pal2.color(QPalette::ButtonText)).toUtf8().constData());
        printf("[header] naturalH=%d sizeHintH=%d sectionPos(1)=%d sizes=%d/%d/%d/%d font=%s %dpt\n",
               header->height(), header->sizeHint().height(), header->sectionPosition(1),
               header->sectionSize(0), header->sectionSize(1), header->sectionSize(2),
               header->sectionSize(3), header->font().family().toUtf8().constData(),
               header->font().pointSize());
        QStyleOptionGroupBox gopt;
        gopt.initFrom(gb);
        gopt.text = gb->title();
        gopt.subControls = QStyle::SC_All;
        QRect lab = gb->style()->subControlRect(QStyle::CC_GroupBox, &gopt,
                                                QStyle::SC_GroupBoxLabel, gb);
        QRect frame = gb->style()->subControlRect(QStyle::CC_GroupBox, &gopt,
                                                  QStyle::SC_GroupBoxFrame, gb);
        QRect cont = gb->style()->subControlRect(QStyle::CC_GroupBox, &gopt,
                                                 QStyle::SC_GroupBoxContents, gb);
        printf("[groupbox] label=(%d,%d,%d,%d) frame=(%d,%d,%d,%d) contents=(%d,%d,%d,%d)\n",
               lab.x(), lab.y(), lab.width(), lab.height(), frame.x(), frame.y(), frame.width(),
               frame.height(), cont.x(), cont.y(), cont.width(), cont.height());
        printf("[bgv] layoutSpacing=%d item0=(%d,%d,%d,%d) item1=(%d,%d,%d,%d)\n",
               static_cast<QVBoxLayout *>(bgv->layout())->spacing(),
               bgv->layout()->itemAt(0)->geometry().x(), bgv->layout()->itemAt(0)->geometry().y(),
               bgv->layout()->itemAt(0)->geometry().width(),
               bgv->layout()->itemAt(0)->geometry().height(),
               bgv->layout()->itemAt(1)->geometry().x(), bgv->layout()->itemAt(1)->geometry().y(),
               bgv->layout()->itemAt(1)->geometry().width(),
               bgv->layout()->itemAt(1)->geometry().height());
    }

    // ---- ② 树三态 grab（normal / hover 行 3 / 选中行 3；header 已藏，widget y ≈ viewport y+1）----
    QModelIndex sel_idx = model->index(1, 0, model->index(2, 0)); // 安吉
    QRect hr = tree->visualRect(sel_idx);
    tree->setCurrentIndex(QModelIndex());
    QApplication::processEvents();
    active_grab(tree, dir + "/tree-normal.png");
    hover_at(tree->viewport(), hr.center());
    active_grab(tree, dir + "/tree-hover.png");
    tree->setCurrentIndex(sel_idx);
    QApplication::processEvents();
    active_grab(tree, dir + "/tree-selected.png");
    // Active 态复核:不清焦点,激活后直接 grab(Highlight 应为 Active 全色)
    tree->activateWindow();
    tree->raise();
    tree->setFocus();
    {
        QElapsedTimer w2;
        w2.start();
        while (w2.elapsed() < 300)
            QApplication::processEvents();
    }
    printf("[tree-active] isActiveWindow=%d palette.InactiveHighlight=%s palette.ActiveHighlight=%s\n",
           int(tree->isActiveWindow()),
           QColor(tree->palette().color(QPalette::Inactive, QPalette::Highlight)).name().toUtf8().constData(),
           QColor(tree->palette().color(QPalette::Active, QPalette::Highlight)).name().toUtf8().constData());
    probe_grab(tree, dir + "/tree-selected-active.png", tree->width(), tree->height());
    tree->setCurrentIndex(QModelIndex());
    hover_at(tree->viewport(), QPoint(-100, -100));
    QApplication::processEvents();

    // ---- ③ 表头强制态图（paintSection 直绘：normal/hover/pressed × sort 三态）----
    {
        QImage base(header->width(), header->height(), QImage::Format_RGB32);
        base.fill(parent_bg);
        QStyle::State st = QStyle::State_Enabled | QStyle::State_Active | QStyle::State_Raised;
        header->paint_forced(&base, 0, st, QStyleOptionHeader::SortUp);
        base.save(dir + "/header-forced-normal.png");
        QImage img2 = base;
        header->paint_forced(&img2, 0, st | QStyle::State_MouseOver, QStyleOptionHeader::SortUp);
        img2.save(dir + "/header-forced-hover.png");
        QImage img3 = base;
        header->paint_forced(&img3, 0, st | QStyle::State_Sunken, QStyleOptionHeader::SortUp);
        img3.save(dir + "/header-forced-pressed.png");
        QImage img4 = base;
        header->paint_forced(&img4, 0, st, QStyleOptionHeader::SortDown);
        img4.save(dir + "/header-forced-sortdown.png");
        QImage img5 = base;
        header->paint_forced(&img5, 0, st, QStyleOptionHeader::SortIndicator());
        img5.save(dir + "/header-forced-nonesort.png");
    }
    // 实况 grab（sortUp / sortDown / 无指示 三对照——定箭头方向语义）
    active_grab(header, dir + "/header-live-sortup.png");
    header->setSortIndicator(0, Qt::DescendingOrder);
    QApplication::processEvents();
    active_grab(header, dir + "/header-live-sortdown.png");
    header->setSortIndicatorShown(false);
    QApplication::processEvents();
    active_grab(header, dir + "/header-live-none.png");
    header->setSortIndicatorShown(true);
    header->setSortIndicator(0, Qt::AscendingOrder);
    QApplication::processEvents();

    // ---- ④ GroupBox / 背景组 grab ----
    active_grab(gb, dir + "/groupbox.png");
    active_grab(bgv, dir + "/bggroup-v.png");
    active_grab(bgh, dir + "/bggroup-h.png");

    probe_grab(&container, out_png, 1020, 560);

    // ---- ⑤ 扫描线/包盒 dump ----
    // 树：分支箭头包盒（群 › x0..20 y40..80；好友 ⌄ y80..120）；行带几何
    QImage tn(dir + "/tree-normal.png");
    printf("[tree-ink] gt-arrow bbox="); ink_bbox(tn, QRect(0, 40, 20, 40), tn.pixelColor(19, 40).rgba()); printf("\n");
    printf("[tree-ink] v-arrow bbox="); ink_bbox(tn, QRect(0, 80, 20, 40), tn.pixelColor(19, 80).rgba()); printf("\n");
    // 文字墨迹包盒（bg 取行尾空白）
    printf("[tree-ink] row0-text bbox="); ink_bbox(tn, QRect(22, 0, 256, 40), tn.pixelColor(270, 0).rgba()); printf("\n");
    printf("[tree-ink] row1-text bbox="); ink_bbox(tn, QRect(22, 40, 256, 40), tn.pixelColor(270, 40).rgba()); printf("\n");
    dump_runs_col(tn, "tree-normal col21", 21, 0, 130);
    dump_runs_rgb(tn, "tree-normal row1-mid", 60, 0, 279);
    QImage th(dir + "/tree-hover.png");
    dump_runs_col(th, "tree-hover col21", 21, hr.y() - 6, hr.y() + hr.height() + 6);
    dump_runs_rgb(th, "tree-hover row-mid", hr.y() + hr.height() / 2, 0, 279);
    QImage ts(dir + "/tree-selected.png");
    dump_runs_col(ts, "tree-selected col2", 2, hr.y() - 6, hr.y() + hr.height() + 6);
    dump_runs_col(ts, "tree-selected col21", 21, hr.y() - 6, hr.y() + hr.height() + 6);
    dump_runs_rgb(ts, "tree-selected row-mid", hr.y() + hr.height() / 2, 0, 279);
    dump_runs_rgb(ts, "tree-selected row-top", hr.y() + 1, 0, 279);
    dump_runs_rgb(ts, "tree-selected row+41", hr.y() + 41 > 399 ? 399 : hr.y() + 41, 0, 279);
    QImage ta(dir + "/tree-selected-active.png");
    dump_runs_rgb(ta, "tree-selected-active row-mid", hr.y() + hr.height() / 2, 0, 120);
    QImage hsd(dir + "/header-live-sortdown.png");
    printf("[hdr-ink] live-sortdown-arrow bbox="); ink_bbox(hsd, QRect(100, 0, 45, hsd.height()), QColor(255, 255, 255).rgba()); printf("\n");
    QImage hsn(dir + "/header-live-none.png");
    printf("[hdr-ink] live-none-arrow bbox="); ink_bbox(hsn, QRect(100, 0, 45, hsn.height()), QColor(255, 255, 255).rgba()); printf("\n");
    // 表头强制态
    QImage hn(dir + "/header-forced-normal.png");
    QImage hh(dir + "/header-forced-hover.png");
    QImage hp(dir + "/header-forced-pressed.png");
    int hh2 = hn.height();
    dump_runs_rgb(hn, "hdr-normal mid", hh2 / 2, 0, 250);
    dump_runs_col(hn, "hdr-normal col149", 149, 0, hh2 - 1);
    dump_runs_col(hn, "hdr-normal col0", 0, 0, hh2 - 1);
    printf("[hdr-ink] sortup-arrow bbox="); ink_bbox(hn, QRect(100, 0, 49, hh2), hn.pixelColor(120, hh2 / 2).rgba()); printf("\n");
    dump_runs_rgb(hh, "hdr-hover mid", hh2 / 2, 100, 300);
    dump_runs_col(hh, "hdr-hover col200", 200, 0, hh2 - 1);
    dump_runs_rgb(hp, "hdr-pressed mid", hh2 / 2, 100, 300);
    dump_runs_col(hp, "hdr-pressed col200", 200, 0, hh2 - 1);
    QImage hs2(dir + "/header-forced-sortdown.png");
    printf("[hdr-ink] sortdown-arrow bbox="); ink_bbox(hs2, QRect(100, 0, 49, hh2), hs2.pixelColor(120, hh2 / 2).rgba()); printf("\n");
    // GroupBox
    QImage hg(dir + "/groupbox.png");
    dump_runs_col(hg, "groupbox col0", 0, 0, 99);
    dump_runs_col(hg, "groupbox col4", 4, 0, 99);
    dump_runs_col(hg, "groupbox col140", 140, 0, 30);
    printf("[gb-ink] label bbox="); ink_bbox(hg, QRect(0, 0, 280, 12), QColor(0xF8, 0xF8, 0xF8).rgba()); printf("\n");
    dump_runs_rgb(hg, "groupbox frame-mid", 50, 0, 30);
    // 背景组
    QImage hv(dir + "/bggroup-v.png");
    dump_runs_col(hv, "bgv col4", 4, 0, hv.height() - 1);
    dump_runs_rgb(hv, "bgv gap", 54, 0, 279);
    dump_runs_rgb(hv, "bgv item0-mid", 26, 0, 40);
    QImage hhb(dir + "/bggroup-h.png");
    dump_runs_col(hhb, "bgh col4", 4, 0, hhb.height() - 1);
    dump_runs_rgb(hhb, "bgh gap", hhb.height() / 2, 55, 100);
    return 0;
}
