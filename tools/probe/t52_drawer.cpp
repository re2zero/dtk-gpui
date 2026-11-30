// t52_drawer.cpp —— DDrawer / DHeaderLine / DSwitchLineExpand / DArrowLineDrawer
// 逐像素真值（T52）。
//
// 用法：
//   /tmp/probe/t52_drawer /tmp/probe/out52 [/tmp/probe/out52d --dark]
//   /tmp/probe/t52_drawer /tmp/probe/out52 --anim    （单独跑，验证 InQuad 时长）
// 输出（目录下，文件名后缀 -light/-dark）：
//   header30-*.png         DHeaderLine 无内容控件 478×30（标题 "基础设置…"）
//   header38-*.png         DHeaderLine + DSwitchButton 478×38（gallery 同文案）
//   drawer-collapsed.png   767 宽 DDrawer（DHeaderLine 30 + 内容 68，折叠）
//   drawer-expanded.png    同上展开（1+30+3+68+3+1 = 106）
//   switchline-expanded/collapsed.png  DSwitchLineExpand（38+36 → 82 / 43）
//   arrow-expanded/collapsed.png       DArrowLineDrawer（30+36 → 74 / 35）
// 终端打印：控件/子控件几何与 sizeHint、字体、分隔线行、边框剖面、标题墨迹 bbox、
// 开关 bbox、箭头图标像素矩阵、DDrawerGroup 互斥行为；--anim 采样内容盒高度。
//
// 真值要点（2026-11-29 实测）：
// - DHeaderLine = DBaseLine(QLabel) + QHBoxLayout(margins 10/0/14/0)；标题 QLabel 24 高
//   垂直居中（30→y3 / 38→y7），无背景（父底透出）。
// - DSwitchHeaderLine 在构造里 setContent(DSwitchButton) → 38；开关 sizeHint 58×32
//   在右侧（右缘 = 宽−14），y=(38−32)/2=3。
// - ArrowHeaderLine：DIconButton(flat) + setContent + setFixedHeight(30)（先 38 再压回 30）；
//   flat sizeHint = iconSize = PM_ButtonIconSize 16×16（不是 12——12 是 DCI 墨迹），
//   y=(30−16)/2=7，go-down/go-up 由 DIconTheme("go-down"/"go-up") 提供。
// - DDrawer = DFrame（frameWidth=1 占布局）→ 内容区 = rect.adjusted(1,1,-1,-1)；
//   header + DHorizontalLine(3) + ContentBox + 底 DHorizontalLine(展开可见)。
//   内容高 = DVBoxWidget sizeHint（切到内容控件 sizeHint）。
// - 分隔线 = DHorizontalLine：3px 槽内 1px 线（y=1），10% 前景（light #E5E5E5 / dark #3E）。
// - D_DTK_DISABLE_ANIMATIONS 时 setExpand 直接切高度；否则 400ms InQuad (t²)。
#include "probe_lib.h"

#include <QAbstractButton>
#include <QDir>
#include <QElapsedTimer>
#include <QFontInfo>
#include <QFontMetrics>
#include <QHBoxLayout>
#include <QLabel>
#include <QLayout>
#include <QStyle>
#include <QVBoxLayout>

#include <darrowlinedrawer.h>
#include <ddrawer.h>
#include <ddrawergroup.h>
#include <dheaderline.h>
#include <dswitchlineexpand.h>

DWIDGET_USE_NAMESPACE

static int g_bg = 248;  // 父窗口背景（light Window #F8F8F8 / dark #252525）

// 把透明底合成到指定父底色（grab 的圆角外是透明）。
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

static void dump_tree(const char *tag, QWidget *w, int depth = 1) {
    QSize sh = w->sizeHint();
    printf("[%s] %s size=%dx%d sizeHint=%dx%d contentsRect=(%d,%d %dx%d)\n", tag,
           w->metaObject()->className(), w->width(), w->height(), sh.width(), sh.height(),
           w->contentsRect().x(), w->contentsRect().y(), w->contentsRect().width(),
           w->contentsRect().height());
    const auto kids = w->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly);
    for (QWidget *c : kids) {
        QSize csh = c->sizeHint();
        QString extra;
        if (auto *lab = qobject_cast<QLabel *>(c)) {
            QFontInfo fi(lab->font());
            QFontMetrics fm(lab->font());
            QColor col = lab->palette().color(QPalette::WindowText);
            extra = QString(" text='%1' px=%2 pt=%3 fmH=%4 asc=%5 color=rgba(%6,%7,%8,%9)")
                        .arg(lab->text())
                        .arg(fi.pixelSize())
                        .arg(lab->font().pointSizeF())
                        .arg(fm.height())
                        .arg(fm.ascent())
                        .arg(col.red())
                        .arg(col.green())
                        .arg(col.blue())
                        .arg(col.alpha());
        }
        if (auto *b = qobject_cast<QAbstractButton *>(c)) {
            QFontInfo fi(b->font());
            extra += QString(" iconSize=%1x%2 checked=%3 fontPx=%4 fmH=%5")
                         .arg(b->iconSize().width())
                         .arg(b->iconSize().height())
                         .arg(int(b->isChecked()))
                         .arg(fi.pixelSize())
                         .arg(QFontMetrics(b->font()).height());
        }
        printf("%*schild %s obj='%s' geom=(%d,%d %dx%d) sh=%dx%d%s\n", depth * 2, "",
               c->metaObject()->className(), qPrintable(c->objectName()), c->x(), c->y(),
               c->width(), c->height(), csh.width(), csh.height(), qPrintable(extra));
        if (depth < 2)
            dump_tree(tag, c, depth + 1);
    }
}

// 逐行变化点（在 x 处竖向扫描；用于分隔线/边框）。
static void dump_rows(const char *tag, QWidget *w, int x) {
    QImage img = w->grab().toImage();
    printf("[%s rows @x=%d]\n", tag, x);
    QRgb prev = img.pixel(x, 0);
    printf("  y=0 %06X\n", unsigned(prev & 0xFFFFFF));
    for (int y = 1; y < img.height(); ++y) {
        QRgb c = img.pixel(x, y);
        if (c != prev) {
            printf("  y=%d %06X -> %06X\n", y, unsigned(prev & 0xFFFFFF),
                   unsigned(c & 0xFFFFFF));
            prev = c;
        }
    }
}

// 边框剖面：中线左/右 0..6px、中线上下 0..6px、左上角逐行首个非背景像素。
static void dump_frame(const char *tag, QWidget *w, int bg) {
    QImage img = w->grab().toImage().convertToFormat(QImage::Format_RGB32);
    const int W = img.width(), H = img.height();
    const int y = H / 2, x = W / 2;
    {
        QColor e0 = img.pixelColor(0, y);
        QColor et = img.pixelColor(x, 0);
        QColor el = img.pixelColor(W - 1, y);
        printf("[%s edge colors] left=rgba(%d,%d,%d,%d) top=rgba(%d,%d,%d,%d) right=rgba(%d,%d,%d,%d)\n",
               tag, e0.red(), e0.green(), e0.blue(), e0.alpha(), et.red(), et.green(), et.blue(),
               et.alpha(), el.red(), el.green(), el.blue(), el.alpha());
    }
    printf("[%s frame mid-row x=0..6]", tag);
    for (int i = 0; i <= 6; ++i) printf(" %3d", qRed(img.pixel(i, y)));
    printf(" | x=W-1..W-7:");
    for (int i = 0; i <= 6; ++i) printf(" %3d", qRed(img.pixel(W - 1 - i, y)));
    printf("\n[%s frame mid-col y=0..6]", tag);
    for (int i = 0; i <= 6; ++i) printf(" %3d", qRed(img.pixel(x, i)));
    printf(" | y=H-1..H-7:");
    for (int i = 0; i <= 6; ++i) printf(" %3d", qRed(img.pixel(x, H - 1 - i)));
    printf("\n[%s corner tl rows: first x != bg + rgb]\n", tag);
    for (int yy = 0; yy < 12; ++yy) {
        int fx = -1;
        for (int xx = 0; xx < 20; ++xx) {
            QColor c = img.pixelColor(xx, yy);
            int r = int(c.red() * c.alphaF() + bg * (1 - c.alphaF()));
            if (qAbs(r - bg) > 1) { fx = xx; break; }
        }
        if (fx >= 0) {
            QColor c = img.pixelColor(fx, yy);
            int r = int(c.red() * c.alphaF() + bg * (1 - c.alphaF()));
            printf("  y=%d x=%d v=%d\n", yy, fx, r);
        } else {
            printf("  y=%d (empty)\n", yy);
        }
    }
}

// 区域内非背景像素 bbox（tol 通道差）+ 最暗像素 RGB。
static void ink_bbox(const char *tag, QWidget *w, QRect area, int bg, int tol = 8) {
    QImage img = w->grab().toImage().convertToFormat(QImage::Format_RGB32);
    int x0 = 1 << 30, y0 = 1 << 30, x1 = -1, y1 = -1, best = 999, br = 0, bgg = 0, bb = 0;
    for (int y = area.top(); y <= area.bottom() && y < img.height(); ++y) {
        for (int x = area.left(); x <= area.right() && x < img.width(); ++x) {
            QRgb c = img.pixel(x, y);
            int d = qMax(qAbs(qRed(c) - bg), qMax(qAbs(qGreen(c) - bg), qAbs(qBlue(c) - bg)));
            if (d > tol) {
                x0 = qMin(x0, x);
                y0 = qMin(y0, y);
                x1 = qMax(x1, x);
                y1 = qMax(y1, y);
                int lum = (qRed(c) + qGreen(c) + qBlue(c)) / 3;
                if (lum < best) { best = lum; br = qRed(c); bgg = qGreen(c); bb = qBlue(c); }
            }
        }
    }
    if (x1 < 0)
        printf("[%s ink] (none)\n", tag);
    else
        printf("[%s ink] bbox=(%d,%d)-(%d,%d) %dx%d darkest=rgb(%d,%d,%d)\n", tag, x0, y0, x1,
               y1, x1 - x0 + 1, y1 - y0 + 1, br, bgg, bb);
}

// 像素灰度矩阵（用于箭头图标，10..16px 见方）。
static void dump_matrix(const char *tag, QWidget *w) {
    QImage img = w->grab().toImage().convertToFormat(QImage::Format_RGB32);
    printf("[%s matrix %dx%d]\n", tag, img.width(), img.height());
    for (int y = 0; y < img.height(); ++y) {
        printf("  ");
        for (int x = 0; x < img.width(); ++x) {
            QRgb c = img.pixel(x, y);
            printf("%3d", (qRed(c) + qGreen(c) + qBlue(c)) / 3);
        }
        printf("\n");
    }
}

static QWidget *make_content(int h, const QString &line1, const QString &line2 = QString()) {
    auto *w = new QWidget;
    auto *lay = new QVBoxLayout(w);
    lay->setContentsMargins(10, 6, 10, 6);
    lay->setSpacing(8);
    auto *l1 = new QLabel(line1);
    lay->addWidget(l1);
    if (!line2.isEmpty()) {
        auto *l2 = new QLabel(line2);
        lay->addWidget(l2);
    }
    w->setFixedHeight(h);
    return w;
}

int main(int argc, char **argv) {
    QString out_dir;
    bool dark = false, anim = false;
    for (int i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "--dark") == 0) dark = true;
        else if (strcmp(argv[i], "--anim") == 0) anim = true;
        else out_dir = QString::fromLocal8Bit(argv[i]);
    }
    if (out_dir.isEmpty()) {
        fprintf(stderr, "用法: %s <out_dir> [--dark] [--anim]\n", argv[0]);
        return 1;
    }
    QDir().mkpath(out_dir);
    if (!anim)
        qputenv("D_DTK_DISABLE_ANIMATIONS", "1");

    DApplication app(argc, argv);
    probe_set_theme(dark);
    const char *suffix = dark ? "dark" : "light";
    g_bg = dark ? 37 : 248;
    const int base = dark ? 40 : 255;  // Base #282828 / #FFFFFF

    auto *par = new DWidget;
    par->setFixedSize(800, 780);
    auto *lay = new QVBoxLayout(par);
    lay->setContentsMargins(16, 16, 16, 16);
    lay->setSpacing(12);
    par->show();
    par->activateWindow();
    auto pump = [&](int ms) {
        QElapsedTimer t; t.start();
        while (t.elapsed() < ms) app.processEvents();
    };
    pump(250);

    // 白色（Base）底板：header 样张（gallery 页的 stage 同款白卡内）。
    auto *stage = new QWidget;
    stage->setFixedWidth(480);
    stage->setAutoFillBackground(true);
    {
        QPalette pal = stage->palette();
        pal.setColor(QPalette::Window, dark ? QColor(0x28, 0x28, 0x28) : Qt::white);
        stage->setPalette(pal);
    }
    auto *slay = new QVBoxLayout(stage);
    slay->setContentsMargins(1, 8, 1, 8);
    slay->setSpacing(0);
    auto *h30 = new DHeaderLine;
    h30->setTitle(QString::fromUtf8("基础设置（无内容控件 · 高 30）"));
    auto *h38 = new DHeaderLine;
    h38->setTitle(QString::fromUtf8("启用功能（DSwitchButton 内容 · 高 38）"));
    auto *sw = new DSwitchButton;
    sw->setChecked(true);
    h38->setContent(sw);
    slay->addWidget(h30);
    slay->addWidget(h38);
    lay->addWidget(stage);

    // DDrawer：自定义 header + 68 内容（折叠/展开各一份）。
    auto make_generic = [&](bool expanded) {
        auto *d = new DDrawer;
        d->setFixedWidth(767);
        auto *h = new DHeaderLine;
        h->setTitle(QString::fromUtf8("高级选项（自定义 header）"));
        d->setHeader(h);
        d->setContent(make_content(68, QString::fromUtf8("抽屉内容：标签一"),
                                   QString::fromUtf8("第二行内容：点击标题可收起")),
                      Qt::AlignTop);
        lay->addWidget(d);
        if (expanded) d->setExpand(true);
        return d;
    };
    auto *dcol = make_generic(false);
    auto *dexp = make_generic(true);

    // DSwitchLineExpand：展开/折叠。
    auto make_switch = [&](bool expanded) {
        auto *d = new DSwitchLineExpand;
        d->setFixedWidth(767);
        d->setTitle(QString::fromUtf8("开关抽屉（DSwitchLineExpand）"));
        d->setContent(make_content(36, QString::fromUtf8("开关控制的内容")), Qt::AlignTop);
        lay->addWidget(d);
        if (expanded) d->setExpand(true);
        return d;
    };
    auto *sexp = make_switch(true);
    auto *scol = make_switch(false);

    // DArrowLineDrawer：展开/折叠。
    auto make_arrow = [&](bool expanded) {
        auto *d = new DArrowLineDrawer;
        d->setFixedWidth(767);
        d->setTitle(QString::fromUtf8("箭头抽屉（DArrowLineDrawer）"));
        d->setContent(make_content(36, QString::fromUtf8("箭头控制的内容")), Qt::AlignTop);
        lay->addWidget(d);
        if (expanded) d->setExpand(true);
        return d;
    };
    auto *aexp = make_arrow(true);
    auto *acol = make_arrow(false);

    pump(400);

    printf("=== T52 drawer probe (%s) bg=%d base=%d anim=%d ===\n", suffix, g_bg, base,
           int(anim));
    {
        QPalette pp = par->palette();
        QColor w = pp.color(QPalette::Window);
        QPalette dp2 = dexp->palette();
        QColor dw = dp2.color(QPalette::Window), db = dp2.color(QPalette::Base);
        printf("[palette] par.Window=rgba(%d,%d,%d,%d) drawer.Window=rgba(%d,%d,%d,%d) "
               "drawer.Base=rgba(%d,%d,%d,%d) frameBorder(rgba)=%08X\n",
               w.red(), w.green(), w.blue(), w.alpha(), dw.red(), dw.green(), dw.blue(),
               dw.alpha(), db.red(), db.green(), db.blue(), db.alpha(),
               dexp->palette().color(QPalette::Window).rgba());
        QImage img = dexp->grab().toImage();
        for (int yy = 0; yy <= 3; ++yy) {
            QColor c = img.pixelColor(100, yy);
            printf("[edge y=%d x=100] rgba(%d,%d,%d,%d)\n", yy, c.red(), c.green(), c.blue(),
                   c.alpha());
        }
    }

    // ---------------- 几何/字体 ----------------
    dump_tree("header30", h30);
    ink_bbox("header30-title", h30, QRect(0, 0, 300, h30->height()), base);
    dump_tree("header38", h38);
    ink_bbox("header38-title", h38, QRect(0, 0, 300, h38->height()), base);
    ink_bbox("header38-switch", h38, QRect(300, 0, h38->width() - 300, h38->height()), base);
    for (QWidget *c : h38->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly))
        for (QWidget *cc : c->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly))
            if (auto *b = qobject_cast<QAbstractButton *>(cc))
                printf("[header38 switch] geom=(%d,%d %dx%d) sh=%dx%d checked=%d\n", b->x(),
                       b->y(), b->width(), b->height(), b->sizeHint().width(),
                       b->sizeHint().height(), int(b->isChecked()));
    const QVector<QPair<const char *, QWidget *>> samples = {
        {"drawer-collapsed", dcol},   {"drawer-expanded", dexp},
        {"switchline-expanded", sexp}, {"switchline-collapsed", scol},
        {"arrow-expanded", aexp},     {"arrow-collapsed", acol}};
    for (const auto &pair : samples) {
        dump_tree(pair.first, pair.second);
        printf("  sizeHint h=%d\n", pair.second->sizeHint().height());
    }

    // ---------------- 分隔线/边框 ----------------
    const QVector<QPair<const char *, QWidget *>> expanded = {
        {"drawer-expanded", dexp}, {"switchline-expanded", sexp}, {"arrow-expanded", aexp}};
    for (const auto &pair : expanded) {
        dump_rows(pair.first, pair.second, 400);
        dump_frame(pair.first, pair.second, g_bg);
    }
    // 分隔线横向范围（expanded drawer 的第一条分隔线整行）。
    {
        QImage img = dexp->grab().toImage().convertToFormat(QImage::Format_RGB32);
        int y = 1 + 30;  // 边框 1 + header 30 → 分隔线槽首行
        for (int yy = y - 1; yy <= y + 4; ++yy) {
            int x0 = -1, x1 = -1;
            for (int x = 0; x < img.width(); ++x) {
                QRgb c = img.pixel(x, yy);
                if (qRed(c) < 250 && qRed(c) > 200) { if (x0 < 0) x0 = x; x1 = x; }
            }
            printf("[drawer-expanded sep] y=%d span=%d..%d rgb=%06X\n", yy, x0, x1,
                   unsigned(img.pixel(img.width() / 2, yy) & 0xFFFFFF));
        }
    }

    // ---------------- 标题墨迹（各 drawer header） ----------------
    ink_bbox("dexp-title", dexp, QRect(5, 3, 295, 27), base);
    ink_bbox("sexp-title", sexp, QRect(5, 3, 295, 35), base);
    ink_bbox("aexp-title", aexp, QRect(5, 3, 295, 27), base);
    ink_bbox("sexp-switch", sexp, QRect(660, 2, 100, 38), base);

    // ---------------- 箭头图标 ----------------
    for (QWidget *c : aexp->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly)) {
        printf("[aexp child] %s geom=(%d,%d %dx%d)\n", c->metaObject()->className(), c->x(),
               c->y(), c->width(), c->height());
        for (QWidget *cc : c->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly)) {
            printf("  [aexp grandchild] %s geom=(%d,%d %dx%d) sh=%dx%d\n",
                   cc->metaObject()->className(), cc->x(), cc->y(), cc->width(), cc->height(),
                   cc->sizeHint().width(), cc->sizeHint().height());
            if (auto *b = qobject_cast<QAbstractButton *>(cc)) {
                printf("    iconSize=%dx%d\n", b->iconSize().width(), b->iconSize().height());
                dump_matrix("arrow-button", b);
            }
        }
    }

    // ---------------- DDrawerGroup ----------------
    {
        DDrawerGroup group;
        auto *g1 = new DDrawer;
        auto *g2 = new DDrawer;
        group.addExpand(g1);
        group.addExpand(g2);
        printf("[group] ids=%d,%d\n", group.id(g1), group.id(g2));
        g1->setExpand(true);
        printf("[group] expand g1 → g1=%d g2=%d checkedId=%d checked=g1:%d\n", int(g1->expand()),
               int(g2->expand()), group.checkedId(), int(group.checkedExpand() == g1));
        g2->setExpand(true);
        printf("[group] expand g2 → g1=%d g2=%d checkedId=%d checked=g2:%d\n", int(g1->expand()),
               int(g2->expand()), group.checkedId(), int(group.checkedExpand() == g2));
        g2->setExpand(false);
        printf("[group] collapse g2 → g1=%d g2=%d checkedId=%d\n", int(g1->expand()),
               int(g2->expand()), group.checkedId());
        delete g2;
        delete g1;
    }

    // ---------------- 动画（InQuad / 400ms） ----------------
    if (anim) {
        auto *ad = new DSwitchLineExpand;
        ad->setFixedWidth(767);
        ad->setTitle(QString::fromUtf8("动画抽屉"));
        ad->setContent(make_content(36, QString::fromUtf8("动画内容")), Qt::AlignTop);
        lay->addWidget(ad);
        pump(300);
        printf("[anim] hasAnimations=%d\n",
               DGuiApplicationHelper::instance()->testAttribute(DGuiApplicationHelper::HasAnimations));
        QWidget *box = nullptr;
        for (QWidget *c : ad->findChildren<QWidget *>())
            if (c->accessibleName() == "DDrawerContentBox") box = c;
        printf("[anim] contentBox=%p\n", (void *)box);
        QElapsedTimer t; t.start();
        ad->setExpand(true);
        int lastH = -1;
        while (t.elapsed() < 520) {
            app.processEvents();
            int h = box ? box->height() : -1;
            if (h != lastH) {
                printf("[anim] t=%lldms h=%d progress=%.4f expected_t2=%.4f\n",
                       (long long)t.elapsed(), h, h / 36.0,
                       double(t.elapsed()) * double(t.elapsed()) / (400.0 * 400.0));
                lastH = h;
            }
        }
        printf("[anim] final h=%d drawerH=%d\n", box ? box->height() : -1, ad->height());
    }

    // ---------------- 存图 ----------------
    save_over(h30, out_dir + QString("/header30-%1.png").arg(suffix), base);
    save_over(h38, out_dir + QString("/header38-%1.png").arg(suffix), base);
    save_over(dcol, out_dir + QString("/drawer-collapsed-%1.png").arg(suffix), g_bg);
    save_over(dexp, out_dir + QString("/drawer-expanded-%1.png").arg(suffix), g_bg);
    save_over(sexp, out_dir + QString("/switchline-expanded-%1.png").arg(suffix), g_bg);
    save_over(scol, out_dir + QString("/switchline-collapsed-%1.png").arg(suffix), g_bg);
    save_over(aexp, out_dir + QString("/arrow-expanded-%1.png").arg(suffix), g_bg);
    save_over(acol, out_dir + QString("/arrow-collapsed-%1.png").arg(suffix), g_bg);
    return 0;
}
