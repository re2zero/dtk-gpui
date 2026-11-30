// t55_window.cpp —— Window 页真值探针（T55）：
//   ① collections ExampTitlebar ×4（530×50：图标/三键/透明+剧照/无最大化）逐像素；
//   ② 三键 hover/press（TitleBarButton 10% 前景叠层 + press 字形 Highlight）矩阵；
//   ③ DMainWindow 实时演示（图标 + 侧边栏钮 + 中央标题 + 分隔线 + DShadowLine +
//      侧边栏 Button 底 + 窗口壳），屏幕抓图含 DXcb 阴影，另抓一张无窗口背景用于
//      反解阴影 alpha；
//   ④ QMenu 弹层位置（optionButton bottomLeft）与面板尺寸；
//   ⑤ 打印标题栏子控件几何/中央标题墨迹/分隔线行/阴影渐变剖面/窗口圆角边框。
//
// 用法：
//   /tmp/probe/t55_window /tmp/probe/out55            （亮色）
//   /tmp/probe/t55_window /tmp/probe/out55d --dark    （深色）
// 输出（每个主题一套）：
//   bar1..bar4.png            四只标题栏 grab（530×50）
//   bar1-hover-{menu,min,max,close}.png / bar1-press-*.png / bar2-press-close.png
//   demo-titlebar.png         DMainWindow 标题栏 grab（700×50，含中央标题/侧栏钮）
//   demo-screen.png           窗口 + 60px 外扩屏幕抓图（含 DXcb 阴影）
//   demo-bg.png              同区域无窗口背景（阴影 alpha 反解用）
//   menu-screen.png           打开标题栏菜单后的屏幕抓图
#include "probe_lib.h"

#include <QAction>
#include <QApplication>
#include <QDir>
#include <QEventLoop>
#include <QLabel>
#include <QMenu>
#include <QPainter>
#include <QScreen>
#include <QTimer>
#include <QVBoxLayout>
#include <QWidget>
#include <DPaletteHelper>
#include <dmainwindow.h>
#include <dtitlebar.h>
#include <dwindowmaxbutton.h>

DWIDGET_USE_NAMESPACE

static void spin(int ms) {
    QEventLoop loop;
    QTimer::singleShot(ms, &loop, &QEventLoop::quit);
    loop.exec();
}

// collections windowexample.cpp 的 ExampTitlebar（530 固定宽、上圆角 18 + FrameBorder）
class ExampTitlebar : public DTitlebar
{
public:
    explicit ExampTitlebar(QIcon icon)
    {
        setIcon(icon);
        setFixedWidth(530);
    }

protected:
    void paintEvent(QPaintEvent *e) override
    {
        DTitlebar::paintEvent(e);
        QPainter p(this);
        const DPalette &dp = DPaletteHelper::instance()->palette(this);
        p.save();
        p.setPen(QPen(dp.frameBorder(), 1));
        int radius = 18;
        QPainterPath path;
        path.addRoundedRect(QRectF(rect()).adjusted(0, 0, -1, -1), radius, radius);
        p.drawPath(path);
        p.restore();
    }
};

static void dump_children(const char *tag, QWidget *w) {
    printf("[%s] widget geometry=(%d,%d %dx%d)\n", tag, w->x(), w->y(), w->width(), w->height());
    for (QObject *o : w->children()) {
        if (auto *c = qobject_cast<QWidget *>(o)) {
            QRect g = c->geometry();
            printf("  %-28s %-22s geom=(%d,%d %dx%d) visible=%d\n",
                   c->metaObject()->className(), c->objectName().toUtf8().constData(), g.x(), g.y(),
                   g.width(), g.height(), c->isVisible());
            if (qstrcmp(c->objectName().toUtf8().constData(), "DTitlebarLeftArea") == 0) {
                for (QObject *o2 : c->children()) {
                    if (auto *c2 = qobject_cast<QWidget *>(o2)) {
                        QRect g2 = c2->geometry();
                        printf("    left: %-24s %-22s geom=(%d,%d %dx%d)\n",
                               c2->metaObject()->className(),
                               c2->objectName().toUtf8().constData(), g2.x(), g2.y(),
                               g2.width(), g2.height());
                    }
                }
            }
        }
    }
}

static void dump_ink(const char *tag, const QImage &img, QRect area, int bg_lum = 255) {
    int x0 = 1 << 30, y0 = 1 << 30, x1 = -1, y1 = -1;
    for (int y = qMax(0, area.top()); y <= qMin(img.height() - 1, area.bottom()); ++y)
        for (int x = qMax(0, area.left()); x <= qMin(img.width() - 1, area.right()); ++x) {
            QRgb c = img.pixel(x, y);
            int lum = (qRed(c) * 299 + qGreen(c) * 587 + qBlue(c) * 114) / 1000;
            if (qAbs(lum - bg_lum) > 30) {
                x0 = qMin(x0, x);
                y0 = qMin(y0, y);
                x1 = qMax(x1, x);
                y1 = qMax(y1, y);
            }
        }
    if (x1 < 0) {
        printf("[%s] ink: none\n", tag);
        return;
    }
    printf("[%s] ink bbox=(%d,%d)-(%d,%d) %dx%d\n", tag, x0, y0, x1, y1, x1 - x0 + 1, y1 - y0 + 1);
}

static void scan_col_rgb(const char *tag, const QImage &img, int x, int y0, int y1) {
    printf("[%s] col x=%d y=%d..%d\n", tag, x, y0, y1);
    QRgb prev = img.pixel(x, y0);
    printf("  y=%d %06X\n", y0, unsigned(prev & 0xFFFFFF));
    for (int y = y0 + 1; y <= y1; ++y) {
        QRgb c = img.pixel(x, y);
        if (c != prev) {
            printf("  y=%d %06X (prev %06X)\n", y, unsigned(c & 0xFFFFFF),
                   unsigned(prev & 0xFFFFFF));
            prev = c;
        }
    }
}

static void scan_row_rgb(const char *tag, const QImage &img, int y, int x0, int x1) {
    printf("[%s] row y=%d x=%d..%d\n", tag, y, x0, x1);
    QRgb prev = img.pixel(x0, y);
    printf("  x=%d %06X\n", x0, unsigned(prev & 0xFFFFFF));
    for (int x = x0 + 1; x <= x1; ++x) {
        QRgb c = img.pixel(x, y);
        if (c != prev) {
            printf("  x=%d %06X (prev %06X)\n", x, unsigned(c & 0xFFFFFF),
                   unsigned(prev & 0xFFFFFF));
            prev = c;
        }
    }
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t55-window-probe");

    QString dir = QStringLiteral("/tmp/probe/out55");
    bool dark = false;
    if (argc >= 2)
        dir = QString::fromLocal8Bit(argv[1]);
    for (int i = 2; i < argc; ++i)
        if (strcmp(argv[i], "--dark") == 0)
            dark = true;
    probe_set_theme(dark);
    QDir().mkpath(dir);
    const int bglum = dark ? 40 : 255;

    // ---------------- ① 四只 ExampTitlebar ----------------
    auto *host = new QWidget;
    host->setAutoFillBackground(true);
    QPalette hp = host->palette();
    hp.setColor(QPalette::Window, Qt::white);
    host->setPalette(hp);
    auto *vlay = new QVBoxLayout(host);
    vlay->setContentsMargins(10, 10, 10, 10);
    vlay->setSpacing(20);

    ExampTitlebar *bar1 = new ExampTitlebar(QIcon::fromTheme("preferences-system"));
    ExampTitlebar *bar2 = new ExampTitlebar(QIcon(":/images/example/movie-logo.svg"));
    if (QFile::exists("gallery/assets/movie-logo.svg"))
        bar2->setIcon(QIcon("gallery/assets/movie-logo.svg"));
    ExampTitlebar *bar3 = new ExampTitlebar(QIcon::fromTheme("preferences-system"));
    bar3->findChild<DWindowMaxButton *>()->setFixedSize(0, 0);
    ExampTitlebar *bar4 = new ExampTitlebar(QIcon::fromTheme("preferences-system"));
    bar4->findChild<DWindowMaxButton *>()->setFixedSize(0, 0);

    // bar2：透明底 + 550×70 剧照背景（collections windowexample.cpp 同款）
    bar2->setBackgroundTransparent(true);
    auto *background = new QLabel(bar2);
    background->setObjectName("background");
    background->setFixedSize(550, 70);
    QPixmap bgpix("gallery/assets/movie-background.png");
    if (!bgpix.isNull())
        background->setPixmap(bgpix);
    background->setScaledContents(true);
    background->move(-10, -5);
    background->lower();
    auto *caption = new QLabel("avatar(2009)108...-ndi[Team DRSD].mkv", bar2);
    bar2->addWidget(caption, Qt::AlignLeft);

    vlay->addWidget(bar1, 0, Qt::AlignCenter);
    vlay->addWidget(bar2, 0, Qt::AlignCenter);
    vlay->addWidget(bar3, 0, Qt::AlignCenter);
    vlay->addWidget(bar4, 0, Qt::AlignCenter);
    host->resize(600, 4 * 50 + 3 * 20 + 20);
    host->show();
    host->activateWindow();
    spin(350);

    dump_children("bar1", bar1);
    dump_children("bar3", bar3);
    dump_children("bar2", bar2);
    {
        QImage img = bar1->grab().toImage();
        img.save(dir + "/bar1.png");
        QWidget *left = bar1->findChild<QWidget *>("DTitlebarLeftArea");
        QWidget *right = bar1->findChild<QWidget *>("DTitlebarButtonArea");
        QPoint ro = right ? right->mapTo(bar1, QPoint(0, 0)) : QPoint(0, 0);
        QPoint lo = left ? left->mapTo(bar1, QPoint(0, 0)) : QPoint(0, 0);
        printf("[bar1-origin] left=(%d,%d) right=(%d,%d)\n", lo.x(), lo.y(), ro.x(), ro.y());
        dump_ink("bar1-icon", img, QRect(lo.x(), lo.y(), 48, 50), bglum);
        const char *names[4] = {"DTitlebarDWindowOptionButton", "DTitlebarDWindowMinButton",
                                "DTitlebarDWindowMaxButton", "DTitlebarDWindowCloseButton"};
        const char *tags[4] = {"menu", "min", "max", "close"};
        for (int i = 0; i < 4; ++i) {
            auto *btn = bar1->findChild<QWidget *>(names[i]);
            if (!btn)
                continue;
            QPoint p = btn->mapTo(bar1, QPoint(0, 0));
            QRect g(p, btn->size());
            printf("[bar1-%s] geom=(%d,%d %dx%d)\n", tags[i], g.x(), g.y(), g.width(), g.height());
            dump_ink(tags[i], img, g, bglum);
        }
        bar2->grab().toImage().save(dir + "/bar2.png");
        bar3->grab().toImage().save(dir + "/bar3.png");
        bar4->grab().toImage().save(dir + "/bar4.png");
    }

    // 三键 hover/press（WA_UnderMouse / setDown 强制态，grab 直接渲染子控件状态）
    struct Btn { const char *name; const char *obj; };
    const Btn btns[] = {
        {"menu", "DTitlebarDWindowOptionButton"},
        {"min", "DTitlebarDWindowMinButton"},
        {"max", "DTitlebarDWindowMaxButton"},
        {"close", "DTitlebarDWindowCloseButton"},
    };
    for (const auto &b : btns) {
        auto *btn = bar1->findChild<DIconButton *>(b.obj);
        if (!btn) {
            printf("missing button %s\n", b.obj);
            continue;
        }
        QPoint p = btn->mapTo(bar1, QPoint(0, 0));
        QRect g(p, btn->size());
        btn->setAttribute(Qt::WA_UnderMouse, true);
        btn->update();
        spin(80);
        bar1->grab().toImage().save(dir + QString("/bar1-hover-%1.png").arg(b.name));
        btn->setAttribute(Qt::WA_UnderMouse, false);

        btn->setDown(true);
        btn->update();
        spin(80);
        bar1->grab().toImage().save(dir + QString("/bar1-press-%1.png").arg(b.name));
        QImage pressed = bar1->grab().toImage();
        printf("[press-%s] geom=(%d,%d %dx%d) corner=%06X center=%06X\n", b.name, g.x(), g.y(),
               g.width(), g.height(),
               unsigned(pressed.pixel(g.left() + 1, g.top() + 1) & 0xFFFFFF),
               unsigned(pressed.pixel(g.center()) & 0xFFFFFF));
        dump_ink(QString("press-%1-glyph").arg(b.name).toUtf8().constData(), pressed, g, bglum);
        btn->setDown(false);
        btn->update();
    }
    // bar1 hover 底色/字形色剖面（用 mapTo 后的真实矩形）
    {
        QImage hov(dir + "/bar1-hover-min.png");
        QImage pre(dir + "/bar1-press-min.png");
        auto *minBtn = bar1->findChild<QWidget *>("DTitlebarDWindowMinButton");
        QPoint mp = minBtn->mapTo(bar1, QPoint(0, 0));
        QRect g(mp, minBtn->size());
        if (!hov.isNull()) {
            printf("[hover-min] rect=(%d,%d %dx%d)\n", g.x(), g.y(), g.width(), g.height());
            for (int y = g.top() - 1; y <= g.top() + 2; ++y)
                printf("  hover row y=%d: %06X %06X %06X\n", y,
                       unsigned(hov.pixel(g.center().x(), y) & 0xFFFFFF),
                       unsigned(hov.pixel(g.left(), y) & 0xFFFFFF),
                       unsigned(hov.pixel(g.right(), y) & 0xFFFFFF));
            for (int x = g.left() - 1; x <= g.left() + 2; ++x)
                printf("  hover col x=%d: %06X\n", x,
                       unsigned(hov.pixel(x, g.center().y()) & 0xFFFFFF));
            dump_ink("hover-min-glyph", hov, g, bglum);
            printf("[hover-min] center=%06X\n", unsigned(hov.pixel(g.center()) & 0xFFFFFF));
        }
        if (!pre.isNull()) {
            dump_ink("press-min-glyph", pre, g, bglum);
            printf("[press-min] center=%06X corner=%06X\n",
                   unsigned(pre.pixel(g.center()) & 0xFFFFFF),
                   unsigned(pre.pixel(g.left() + 1, g.top() + 1) & 0xFFFFFF));
        }
    }

    // ---------------- ② DMainWindow 实时演示 ----------------
    host->hide();
    spin(200);
    // 均匀不透明背板窗口：窗口阴影（KWin 合成）落在纯色上，便于反解 alpha
    auto *back = new QWidget;
    back->setWindowFlags(Qt::Window | Qt::FramelessWindowHint);
    back->setAutoFillBackground(true);
    QPalette bp = back->palette();
    bp.setColor(QPalette::Window, dark ? QColor(0x25, 0x25, 0x25) : QColor(0xFF, 0xFF, 0xFF));
    back->setPalette(bp);
    back->setGeometry(180, 60, 1020, 640);
    back->show();
    back->lower();
    spin(300);
    DMainWindow win;
    win.setWindowTitle("t55 demo");
    win.resize(700, 400);
    // 中央不透明内容（DMainWindow 在 setSidebarWidget 后 WA_TranslucentBackground，
    // 不设 central widget 时内容区透明，无法量 DShadowLine/边框）
    auto *central = new QWidget;
    central->setAutoFillBackground(true);
    QPalette cp = central->palette();
    cp.setColor(QPalette::Window, dark ? QColor(0x25, 0x25, 0x25) : QColor(0xF8, 0xF8, 0xF8));
    central->setPalette(cp);
    win.setCentralWidget(central);
    auto *tb = win.titlebar();
    tb->setIcon(QIcon::fromTheme("preferences-system"));
    tb->setTitle("documents — 文件管理器");
    tb->setSeparatorVisible(true);

    auto *side = new QWidget;
    side->setAutoFillBackground(true);
    QPalette sp = side->palette();
    sp.setColor(QPalette::Window, dark ? QColor(61, 61, 61) : QColor(229, 229, 229));
    side->setPalette(sp);
    win.setSidebarWidget(side);
    win.setSidebarWidth(200);
    win.setSidebarVisible(true);
    win.setSidebarExpanded(true);
    win.setTitlebarShadowEnabled(true);

    win.show();
    win.activateWindow();
    win.move(300, 150);
    spin(600);

    dump_children("demo-titlebar", tb);
    printf("[demo-shape] radius=%d borderWidth=%d borderColor=%08X shadowRadius=%d "
           "shadowOffset=(%d,%d) shadowColor=%08X\n",
           win.windowRadius(), win.borderWidth(), win.borderColor().rgba(), win.shadowRadius(),
           win.shadowOffset().x(), win.shadowOffset().y(), win.shadowColor().rgba());
    printf("[demo-palette] base=%06X window=%06X button=%06X text=%06X highlight=%06X\n",
           unsigned(tb->palette().color(QPalette::Base).rgb() & 0xFFFFFF),
           unsigned(tb->palette().color(QPalette::Window).rgb() & 0xFFFFFF),
           unsigned(tb->palette().color(QPalette::Button).rgb() & 0xFFFFFF),
           unsigned(tb->palette().color(QPalette::WindowText).rgb() & 0xFFFFFF),
           unsigned(tb->palette().color(QPalette::Highlight).rgb() & 0xFFFFFF));
    {
        QImage img = tb->grab().toImage();
        img.save(dir + "/demo-titlebar.png");
        printf("[demo-titlebar] size=%dx%d\n", img.width(), img.height());
        // 中央标题墨迹（x 中点附近）
        dump_ink("demo-title", img, QRect(200, 0, 300, 50), bglum);
        // 分隔线行：底部 1px
        scan_col_rgb("demo-titlebar-bottom", img, 350, 45, 50);
        // 侧边栏钮字形
        dump_ink("demo-sidebar-glyph", img, QRect(48, 0, 70, 50), bglum);
    }

    QPoint gp = win.mapToGlobal(QPoint(0, 0));
    QScreen *screen = QGuiApplication::primaryScreen();
    const int M = 60;
    printf("[demo-geom] frame=(%d,%d %dx%d)\n", win.x(), win.y(), win.frameGeometry().width(),
           win.frameGeometry().height());
    QImage withWin = screen->grabWindow(0, gp.x() - M, gp.y() - M, win.width() + 2 * M,
                                        win.height() + 2 * M)
                         .toImage();
    withWin.save(dir + "/demo-screen.png");
    printf("[demo-screen] global=(%d,%d) size=(%d,%d) grab=(%dx%d)\n", gp.x(), gp.y(),
           win.width(), win.height(), withWin.width(), withWin.height());
    // 标题栏下方 DShadowLine 剖面（窗口内 x=350）
    {
        QImage img = withWin;
        scan_col_rgb("demo-shadowline", img, M + 350, M + 40, M + 80);
        scan_col_rgb("demo-left-border", img, M - 4, M + 100, M + 100);
        scan_row_rgb("demo-left-edge", img, M + 200, M - 40, M + 4);
        scan_row_rgb("demo-right-edge", img, M + 200, M + win.width() - 4, M + win.width() + 40);
        scan_col_rgb("demo-top-edge", img, M + 350, M - 40, M + 4);
        scan_col_rgb("demo-bottom-edge", img, M + 350, M + win.height() - 4,
                     M + win.height() + 40);
        // 四角圆角形状
        for (int dy = 0; dy < 26; ++dy) {
            int first = -1;
            for (int dx = 0; dx < 40; ++dx) {
                QRgb c = img.pixel(M - 4 + dx, M - 4 + dy);
                if (qRed(c) + qGreen(c) + qBlue(c) < 720) { first = dx - 4; break; }
            }
            if (first >= 0)
                printf("[corner-tl] y=%d first_nonbg_x=%d\n", dy - 4, first);
        }
    }
    // 无窗口背景：同区域再抓一次
    win.hide();
    spin(400);
    QImage bg = screen->grabWindow(0, gp.x() - M, gp.y() - M, win.width() + 2 * M,
                                   win.height() + 2 * M)
                    .toImage();
    bg.save(dir + "/demo-bg.png");

    // ---------------- ③ 标题栏菜单位置 ----------------
    win.show();
    win.activateWindow();
    spin(400);
    QMenu *menu = tb->menu();
    if (!menu)
        menu = new QMenu(tb);
    menu->clear();
    const char *labels[] = {"dfm-settings", "dt-settings", "testPrinter", "SizeMode/Normal",
                            "sub-menu", "主题", "关于", "退出"};
    for (int i = 0; i < 8; ++i) {
        if (i == 6)
            menu->addSeparator();
        QAction *a = menu->addAction(QString::fromUtf8(labels[i]));
        if (i == 4 || i == 5)
            a->setMenu(new QMenu(menu));
    }
    tb->setMenu(menu);
    // QMenu::exec 会阻塞 → 用 popup 同位置复现 showMenu 的坐标
    menu->popup(tb->findChild<QWidget *>("DTitlebarDWindowOptionButton")
                    ->mapToGlobal(
                        tb->findChild<QWidget *>("DTitlebarDWindowOptionButton")->rect().bottomLeft()));
    spin(400);
    printf("[menu] geometry=(%d,%d %dx%d) sizeHint=%dx%d  (window global %d,%d, %dx%d)\n",
           menu->x(), menu->y(), menu->width(), menu->height(), menu->sizeHint().width(),
           menu->sizeHint().height(), gp.x(), gp.y(), win.width(), win.height());
    printf("[menu] rel-to-window=(%d,%d)\n", menu->x() - gp.x(), menu->y() - gp.y());
    QImage menuWin = screen->grabWindow(0, gp.x() - M, gp.y() - M, win.width() + 2 * M,
                                        win.height() + 2 * M)
                         .toImage();
    menuWin.save(dir + "/menu-screen.png");
    menu->hide();
    spin(100);

    printf("done\n");
    // 不走 exit() 的静态析构（部分 DTK 全局对象析构会 SIGSEGV）
    fflush(stdout);
    _Exit(0);
}
