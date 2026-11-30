// t54_menu.cpp —— Menu 页真值探针（T54）：
//   ① QMenu 面板（menuexample.cpp 同款 9 项 + 2 分隔线 + 3 子菜单）逐像素；
//   ② 悬停/激活项高亮（Highlight + HighlightedText）；
//   ③ 子菜单箭头像素矩阵、分隔线行、面板边框/圆角/阴影；
//   ④ DMenu.png 静态卡（QLabel ScaledContents 采样）；四卡源图缩放口径；
//   ⑤ DMenuExample::paintRegion 的描边路径与「右键点击空白区域」文本真值；
//   ⑥ QPropertyAnimation 描边 alpha 曲线（1000ms 255→0→255）。
//
// 用法：
//   /tmp/probe/t54_menu /tmp/probe/out54            （亮色）
//   /tmp/probe/t54_menu /tmp/probe/out54 --dark     （深色）
// 输出：
//   menu-normal-{light,dark}.png   QMenu 抓图（无悬停）
//   menu-hover-*.png               悬停「排序方式」（第 3 项，0 基）
//   menu-screen-*.png              含平台阴影的屏幕裁剪（popup 外扩 30）
//   label-stroke-*.png             DMenu.png + 满 alpha 描边 + 文本（paintRegion）
// 终端打印全部几何/配色/墨迹 bbox/像素矩阵。
#include "probe_lib.h"

#include <QAction>
#include <QApplication>
#include <QDir>
#include <QElapsedTimer>
#include <QFontInfo>
#include <QFontMetrics>
#include <QLabel>
#include <QMenu>
#include <QPainter>
#include <QPainterPath>
#include <QPixmap>
#include <QScreen>
#include <QVariantAnimation>

// 打印控件矩形（QMenu 是顶层窗口，geometry 相对屏幕）
static void dump_menu(const char *tag, QMenu *m) {
    printf("[%s] menu geometry=(%d,%d %dx%d) sizeHint=%dx%d\n", tag, m->x(), m->y(),
           m->width(), m->height(), m->sizeHint().width(), m->sizeHint().height());
    const auto acts = m->actions();
    for (int i = 0; i < acts.size(); ++i) {
        QAction *a = acts[i];
        QRect g = m->actionGeometry(a);
        const char *kind = a->isSeparator() ? "sep" : (a->menu() ? "submenu" : "item");
        printf("  [%d] %-7s rect=(%d,%d %dx%d) text=\"%s\" enabled=%d\n", i, kind, g.x(), g.y(),
               g.width(), g.height(), a->text().toUtf8().constData(), a->isEnabled());
    }
}

// 区域内非白（暗）像素 bbox
static QRect ink_bbox(const QImage &img, QRect area, int thresh = 200 * 3) {
    int x0 = 1 << 30, y0 = 1 << 30, x1 = -1, y1 = -1;
    for (int y = area.top(); y <= area.bottom(); ++y) {
        for (int x = area.left(); x <= area.right(); ++x) {
            if (x < 0 || y < 0 || x >= img.width() || y >= img.height())
                continue;
            QRgb c = img.pixel(x, y);
            if (qRed(c) + qGreen(c) + qBlue(c) < thresh) {
                x0 = qMin(x0, x);
                y0 = qMin(y0, y);
                x1 = qMax(x1, x);
                y1 = qMax(y1, y);
            }
        }
    }
    if (x1 < 0)
        return QRect();
    return QRect(QPoint(x0, y0), QPoint(x1, y1));
}

// 把抓图合成到白底（QMenu 是透明圆角顶层窗口，pixel() 读到的是预乘残值）
static QImage flatten(const QImage &img, int bg = 255) {
    QImage out(img.size(), QImage::Format_RGB32);
    for (int y = 0; y < img.height(); ++y)
        for (int x = 0; x < img.width(); ++x) {
            QColor c = img.pixelColor(x, y);
            qreal a = c.alphaF();
            QColor o(int(c.red() * a + bg * (1 - a)), int(c.green() * a + bg * (1 - a)),
                     int(c.blue() * a + bg * (1 - a)));
            out.setPixelColor(x, y, o);
        }
    return out;
}

// 像素矩阵（行 y0..y1，列 x0..x1）：只打印灰度/彩色摘要，便于识别箭头形状
static void dump_matrix(const QImage &img, int x0, int x1, int y0, int y1) {
    for (int y = y0; y <= y1; ++y) {
        printf("    y=%2d ", y);
        for (int x = x0; x <= x1; ++x) {
            QRgb c = img.pixel(x, y);
            int r = qRed(c), g = qGreen(c), b = qBlue(c);
            // 亮度 0..9（白=`.`，越暗数字越大）
            int lum = (r * 299 + g * 587 + b * 114) / 1000;  // 0..255
            if (r > 200 && g > 200 && b > 200)
                printf(".");
            else
                printf("%X", qBound(0, 9 - lum * 9 / 255, 9));
        }
        printf("\n");
    }
}

// 水平扫描：打印某行颜色变化点（x 范围限制）
static void scan_row(const QImage &img, int y, int x0, int x1) {
    printf("  scan row y=%d:\n", y);
    QRgb prev = img.pixel(x0, y);
    for (int x = x0 + 1; x <= x1; ++x) {
        QRgb c = img.pixel(x, y);
        if (c != prev) {
            printf("    x=%d %06X -> %06X\n", x, unsigned(prev & 0xFFFFFF),
                   unsigned(c & 0xFFFFFF));
            prev = c;
        }
    }
}

static void scan_col(const QImage &img, int x, int y0, int y1) {
    printf("  scan col x=%d:\n", x);
    QRgb prev = img.pixel(x, y0);
    for (int y = y0 + 1; y <= y1; ++y) {
        QRgb c = img.pixel(x, y);
        if (c != prev) {
            printf("    y=%d %06X -> %06X\n", y, unsigned(prev & 0xFFFFFF),
                   unsigned(c & 0xFFFFFF));
            prev = c;
        }
    }
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t54-menu-probe");

    QString dir = QStringLiteral("/tmp/probe/out54");
    bool dark = false;
    if (argc >= 2)
        dir = QString::fromLocal8Bit(argv[1]);
    for (int i = 2; i < argc; ++i)
        if (strcmp(argv[i], "--dark") == 0)
            dark = true;
    probe_set_theme(dark);
    QDir().mkpath(dir);
    const QString th = dark ? "dark" : "light";

    // 父窗口：白底（menuexample 的示例区就是白底），激活窗口拿 Active 调色板。
    // 注意：不能给宿主设 QSS —— stylesheet 会传播到 QMenu，使其走 QStyleSheetStyle
    // 而非 DStyle（首跑实测菜单宽 188、hover 无高亮底色）。用 palette 铺白。
    QWidget host;
    {
        QPalette hp = host.palette();
        hp.setColor(QPalette::Window, dark ? QColor(0x25, 0x25, 0x25) : Qt::white);
        host.setPalette(hp);
        host.setAutoFillBackground(true);
    }
    host.setGeometry(100, 100, 700, 520);
    host.show();
    host.activateWindow();
    host.raise();
    QElapsedTimer wait;
    wait.start();
    while (wait.elapsed() < 250)
        QApplication::processEvents();

    // ---- ① QMenu：menuexample.cpp 同构 ----
    QMenu menu(&host);
    QAction *aNewDir = menu.addAction(QStringLiteral("新建文件夹"));
    QMenu *docMenu = new QMenu(QStringLiteral("新建文档"), &menu);
    docMenu->addAction(QStringLiteral("办公文档"));
    docMenu->addAction(QStringLiteral("电子表格"));
    docMenu->addAction(QStringLiteral("演示文档"));
    docMenu->addAction(QStringLiteral("文本文档"));
    QAction *aDoc = menu.addMenu(docMenu);
    QMenu *showMenu = new QMenu(QStringLiteral("显示方式"), &menu);
    showMenu->addAction(QStringLiteral("图标"));
    showMenu->addAction(QStringLiteral("列表"));
    showMenu->addAction(QStringLiteral("分栏"));
    QAction *aShow = menu.addMenu(showMenu);
    QMenu *sortMenu = new QMenu(QStringLiteral("排序方式"), &menu);
    sortMenu->addAction(QStringLiteral("名称"));
    sortMenu->addAction(QStringLiteral("修改时间"));
    sortMenu->addAction(QStringLiteral("大小"));
    sortMenu->addAction(QStringLiteral("类型"));
    QAction *aSort = menu.addMenu(sortMenu);
    menu.addAction(QStringLiteral("以管理员身份打开"));
    menu.addAction(QStringLiteral("在终端中打开"));
    menu.addSeparator();
    QAction *aPaste = menu.addAction(QStringLiteral("粘贴"));
    menu.addAction(QStringLiteral("全选"));
    menu.addSeparator();
    menu.addAction(QStringLiteral("属性"));
    Q_UNUSED(aNewDir);
    Q_UNUSED(aPaste);

    // 字体/调色板真值
    QFontInfo fi(menu.font());
    QFontMetrics fm(menu.font());
    printf("font family=%s pixelSize=%d pt=%d height=%d ascent=%d descent=%d\n",
           fi.family().toUtf8().constData(), fi.pixelSize(), fi.pointSize(), fm.height(),
           fm.ascent(), fm.descent());
    const QPalette pal = menu.palette();
    auto showc = [](const char *role, QColor c) {
        printf("palette %-12s = #%02X%02X%02X a=%d\n", role, c.red(), c.green(), c.blue(),
               c.alpha());
    };
    showc("Window", pal.color(QPalette::Window));
    showc("WindowText", pal.color(QPalette::WindowText));
    showc("Base", pal.color(QPalette::Base));
    showc("Text", pal.color(QPalette::Text));
    showc("Highlight", pal.color(QPalette::Highlight));
    showc("HighlightedText", pal.color(QPalette::HighlightedText));
    showc("Button", pal.color(QPalette::Button));
    printf("style class=%s\n", menu.style()->metaObject()->className());

    // 宽度公式标定：不同文本宽度的 sizeHint
    {
        QMenu m1(&host);
        m1.addAction(QStringLiteral("属性"));
        QMenu m2(&host);
        m2.addAction(QStringLiteral("以管理员身份打开"));
        QMenu m3(&host);
        m3.addAction(QStringLiteral("a"));
        printf("width probe: 2CJK=%dx%d 8CJK=%dx%d 1ASCII=%dx%d\n", m1.sizeHint().width(),
               m1.sizeHint().height(), m2.sizeHint().width(), m2.sizeHint().height(),
               m3.sizeHint().width(), m3.sizeHint().height());
        printf("advance 2CJK=%d 1ASCII=%d\n", fm.horizontalAdvance(QStringLiteral("属性")),
               fm.horizontalAdvance(QStringLiteral("a")));
        printf("fm.size 8CJK=%dx%d 2CJK=%dx%d ; bounding 8CJK=%dx%d\n",
               fm.size(Qt::TextSingleLine, QStringLiteral("以管理员身份打开")).width(),
               fm.size(Qt::TextSingleLine, QStringLiteral("以管理员身份打开")).height(),
               fm.size(Qt::TextSingleLine, QStringLiteral("属性")).width(),
               fm.size(Qt::TextSingleLine, QStringLiteral("属性")).height(),
               fm.boundingRect(QStringLiteral("以管理员身份打开")).width(),
               fm.boundingRect(QStringLiteral("以管理员身份打开")).height());
        printf("PM_FrameRadius=%d PM_SmallIconSize=%d PM_ButtonIconSize=%d\n",
               int(menu.style()->pixelMetric((QStyle::PixelMetric)DStyle::PM_FrameRadius)),
               int(menu.style()->pixelMetric(QStyle::PM_SmallIconSize)),
               int(menu.style()->pixelMetric(QStyle::PM_ButtonIconSize)));
    }

    menu.popup(QPoint(200, 150));
    wait.restart();
    while (wait.elapsed() < 300)
        QApplication::processEvents();
    printf("menu visible=%d\n", menu.isVisible());
    dump_menu("normal", &menu);
    for (QAction *a : menu.actions())
        if (!a->isSeparator())
            printf("  advance(\"%s\") = %d\n", a->text().toUtf8().constData(),
                   fm.horizontalAdvance(a->text()));

    printf("menu WA_TranslucentBackground=%d windowOpacity=%.2f autoFill=%d\n",
           menu.testAttribute(Qt::WA_TranslucentBackground), menu.windowOpacity(),
           menu.autoFillBackground());
    {
        const QPalette mp = menu.palette();
        printf("menu Window color=#%02X%02X%02X a=%d\n", mp.color(QPalette::Window).red(),
               mp.color(QPalette::Window).green(), mp.color(QPalette::Window).blue(),
               mp.color(QPalette::Window).alpha());
    }
    // 抓 QMenu 自身（无平台阴影）
    QPixmap pmNormal = menu.grab();
    {
        QImage raw = pmNormal.toImage();
        printf("grab format=%d alpha@center=%d rgb@center=#%06X alpha@corner=%d\n",
               int(raw.format()), qAlpha(raw.pixel(raw.width() / 2, raw.height() / 2)),
               unsigned(raw.pixel(raw.width() / 2, raw.height() / 2) & 0xFFFFFF),
               qAlpha(raw.pixel(0, 0)));
    }
    pmNormal.save(dir + "/menu-normal-" + th + ".png");
    printf("saved menu-normal-%s.png %dx%d\n", th.toUtf8().constData(), pmNormal.width(),
           pmNormal.height());
    QImage imgNormal = flatten(pmNormal.toImage(), dark ? 0x25 : 255);

    // 屏幕抓（含 dxcb 平台阴影；坐标相对屏幕）
    QScreen *screen = QGuiApplication::primaryScreen();
    const qreal dpr = screen->devicePixelRatio();
    QRect mg = menu.geometry();
    QPixmap pmScreen = screen->grabWindow(0, mg.x() - 30, mg.y() - 30, mg.width() + 60,
                                          mg.height() + 60);
    pmScreen.save(dir + "/menu-screen-" + th + ".png");
    printf("saved menu-screen-%s.png %dx%d dpr=%.2f (screen crop origin %d,%d)\n",
           th.toUtf8().constData(), pmScreen.width(), pmScreen.height(), dpr, mg.x() - 30,
           mg.y() - 30);

    // 文本实色：item0 区域最暗像素与分布（验证 WindowText α0.7 还是纯黑）
    {
        QRect g = menu.actionGeometry(menu.actions()[0]);
        int mn = 999, cnt = 0;
        QPoint at;
        for (int y = g.top(); y <= g.bottom(); ++y)
            for (int x = g.left(); x <= g.right(); ++x) {
                QRgb c = imgNormal.pixel(x, y);
                int v = qGray(c);
                if (v < mn) { mn = v; at = QPoint(x, y); }
                if (v < 40) cnt++;
            }
        printf("item0 darkest gray=%d at (%d,%d) rgb=#%06X ; pixels<40 = %d\n", mn, at.x(),
               at.y(), unsigned(imgNormal.pixel(at.x(), at.y()) & 0xFFFFFF), cnt);
        printf("  text pixel histogram core: ");
        for (int v : {0, 32, 64, 75, 96, 128, 160, 200})
            printf("%d:%d ", v, [&] {
                int n = 0;
                for (int y = g.top(); y <= g.bottom(); ++y)
                    for (int x = g.left(); x <= g.right(); ++x)
                        if (qAbs(qGray(imgNormal.pixel(x, y)) - v) <= 2) n++;
                return n;
            }());
        printf("\n");
    }

    // 文本墨迹/基线：boundingRect 相对基线
    for (int i : {0, 4}) {
        QAction *a = menu.actions()[i];
        QRect g = menu.actionGeometry(a);
        QRect br = fm.boundingRect(a->text());
        int x0 = 1 << 30, y0 = 1 << 30, x1 = -1, y1 = -1;
        for (int y = g.top(); y <= g.bottom(); ++y)
            for (int x = g.left(); x <= g.right(); ++x) {
                QRgb c = imgNormal.pixel(x, y);
                bool ink = dark ? (qGray(c) > 150) : (qGray(c) < 100);
                if (ink) { x0 = qMin(x0, x); y0 = qMin(y0, y); x1 = qMax(x1, x); y1 = qMax(y1, y); }
            }
        printf("item%d ink=(%d,%d..%d,%d) boundingRect rel-baseline=(%d,%d %dx%d) => pen=(%d,%d)\n",
               i, x0, y0, x1, y1, br.x(), br.y(), br.width(), br.height(), x0 - br.x(),
               y0 - br.y() + 0);
        int mn = 999, mx = -1;
        for (int y = g.top(); y <= g.bottom(); ++y)
            for (int x = g.left(); x <= g.right(); ++x) {
                int v = qGray(imgNormal.pixel(x, y));
                mn = qMin(mn, v); mx = qMax(mx, v);
            }
        printf("item%d text gray min=%d max=%d\n", i, mn, mx);
    }

    // ---- ② 悬停/激活项：排序方式（第 3 个 action） ----
    menu.setActiveAction(aSort);
    wait.restart();
    while (wait.elapsed() < 200)
        QApplication::processEvents();
    QPixmap pmHover = menu.grab();
    pmHover.save(dir + "/menu-hover-" + th + ".png");
    QImage imgHover = flatten(pmHover.toImage(), dark ? 0x25 : 255);
    printf("saved menu-hover-%s.png\n", th.toUtf8().constData());

    // 高亮矩形：两图差异 bbox
    QRect diffBox;
    {
        int x0 = 1 << 30, y0 = 1 << 30, x1 = -1, y1 = -1;
        for (int y = 0; y < imgHover.height(); ++y)
            for (int x = 0; x < imgHover.width(); ++x)
                if (imgNormal.pixel(x, y) != imgHover.pixel(x, y)) {
                    x0 = qMin(x0, x);
                    y0 = qMin(y0, y);
                    x1 = qMax(x1, x);
                    y1 = qMax(y1, y);
                }
        if (x1 >= 0)
            diffBox = QRect(QPoint(x0, y0), QPoint(x1, y1));
    }
    printf("hover diff bbox=(%d,%d %dx%d)\n", diffBox.x(), diffBox.y(), diffBox.width(),
           diffBox.height());

    // 高亮内部颜色（取项中心偏左上，避开文字）
    if (!diffBox.isEmpty()) {
        int cx = diffBox.left() + 6;
        int cy = diffBox.center().y();
        QRgb c = imgHover.pixel(cx, cy);
        printf("hover fill @(%d,%d) = #%06X\n", cx, cy, unsigned(c & 0xFFFFFF));
        // 高亮填充精确 bbox（与 #1F6EE7 同色）
        {
            int bx0 = 1 << 30, by0 = 1 << 30, bx1 = -1, by1 = -1;
            for (int y = 0; y < imgHover.height(); ++y)
                for (int x = 0; x < imgHover.width(); ++x) {
                    QRgb q = imgHover.pixel(x, y);
                    if (qRed(q) < 60 && qGreen(q) > 80 && qGreen(q) < 150 && qBlue(q) > 200) {
                        bx0 = qMin(bx0, x);
                        by0 = qMin(by0, y);
                        bx1 = qMax(bx1, x);
                        by1 = qMax(by1, y);
                    }
                }
            printf("hover fill bbox=(%d,%d %dx%d)\n", bx0, by0, bx1 - bx0 + 1, by1 - by0 + 1);
            printf("  fill corner rows: y=%d x=%d..%d ; y=%d x=%d..%d\n", by0, bx0, bx0 + 6,
                   by0 + 3, bx0, bx0 + 6);
            for (int y = by0; y <= by0 + 5; ++y) {
                printf("  fill row y=%d:", y);
                for (int x = bx0 - 1; x <= bx0 + 7; ++x) {
                    QRgb q = imgHover.pixel(x, y);
                    printf(" %02X%02X%02X", qRed(q), qGreen(q), qBlue(q));
                }
                printf("\n");
            }
        }
        printf("hover corner pixels: TL #%06X TR #%06X BL #%06X BR #%06X\n",
               unsigned(imgHover.pixel(diffBox.left(), diffBox.top()) & 0xFFFFFF),
               unsigned(imgHover.pixel(diffBox.right(), diffBox.top()) & 0xFFFFFF),
               unsigned(imgHover.pixel(diffBox.left(), diffBox.bottom()) & 0xFFFFFF),
               unsigned(imgHover.pixel(diffBox.right(), diffBox.bottom()) & 0xFFFFFF));
        scan_row(imgHover, diffBox.center().y(), diffBox.left() - 4, diffBox.right() + 4);
        scan_col(imgHover, diffBox.center().x(), diffBox.top() - 3, diffBox.bottom() + 3);
    }

    // 文本墨迹 bbox：普通项 vs 高亮项（item rect 内）
    {
        QRect g = menu.actionGeometry(menu.actions()[0]);
        QRect ink = ink_bbox(imgNormal, g);
        printf("item0 \"新建文件夹\" rect=(%d,%d %dx%d) ink=(%d,%d %dx%d) dx=%d\n", g.x(), g.y(),
               g.width(), g.height(), ink.x(), ink.y(), ink.width(), ink.height(),
               ink.x() - g.x());
        QRect gh = menu.actionGeometry(aSort);
        QRect inkh = ink_bbox(imgHover, gh, 255 * 3 + 1);  // 白字：找非高亮底的像素
        // 白字 bbox：在 高亮内取与底色不同的亮像素
        int x0 = 1 << 30, y0 = 1 << 30, x1 = -1, y1 = -1;
        QRgb hb = imgHover.pixel(gh.left() + 6, gh.center().y());
        for (int y = gh.top(); y <= gh.bottom(); ++y)
            for (int x = gh.left(); x <= gh.right(); ++x) {
                QRgb c = imgHover.pixel(x, y);
                if (c != hb) {
                    x0 = qMin(x0, x);
                    y0 = qMin(y0, y);
                    x1 = qMax(x1, x);
                    y1 = qMax(y1, y);
                }
            }
        printf("submenu item \"排序方式\" rect=(%d,%d %dx%d) nonfill bbox=(%d,%d %dx%d)\n",
               gh.x(), gh.y(), gh.width(), gh.height(), x0, y0, x1 - x0 + 1, y1 - y0 + 1);
        (void)inkh;
    }

    // ---- ③ 子菜单箭头：排序方式项右侧 ----
    {
        QRect g = menu.actionGeometry(aSort);
        // 箭头在项右内边距附近：打印右侧 22 列 × 项高矩阵（局部坐标）
        int ax0 = g.right() - 21;
        int ax1 = g.right();
        printf("arrow matrix (item rect x=%d..%d y=%d..%d), non-bg bbox:\n", g.left(), g.right(),
               g.top(), g.bottom());
        QImage crop = imgHover;
        // 亮底（高亮）上白箭头，用与底色差判定 bbox
        int x0 = 1 << 30, y0 = 1 << 30, x1 = -1, y1 = -1;
        for (int y = g.top(); y <= g.bottom(); ++y)
            for (int x = ax0; x <= ax1; ++x) {
                QRgb c = crop.pixel(x, y);
                // 与局部高亮底色比对
                QRgb base = crop.pixel(ax0 + 2, g.center().y());
                if (qAbs(qRed(c) - qRed(base)) + qAbs(qGreen(c) - qGreen(base)) +
                        qAbs(qBlue(c) - qBlue(base)) > 24) {
                    x0 = qMin(x0, x);
                    y0 = qMin(y0, y);
                    x1 = qMax(x1, x);
                    y1 = qMax(y1, y);
                }
            }
        if (x1 >= 0)
            printf("arrow ink bbox=(%d,%d %dx%d) right-gap=%d\n", x0, y0, x1 - x0 + 1, y1 - y0 + 1,
                   g.right() - x1);
        // 非高亮项（新建文档）的箭头：暗箭头 on white，直接 dump 灰度矩阵
        QRect g2 = menu.actionGeometry(aDoc);
        printf("submenu arrow matrix (新建文档, item x=%d..%d y=%d..%d):\n", g2.left(), g2.right(),
               g2.top(), g2.bottom());
        dump_matrix(imgNormal, g2.right() - 21, g2.right(), g2.top(), g2.bottom());
    }

    // ---- 分隔线：几何/颜色/横向范围 ----
    {
        for (int i = 0; i < menu.actions().size(); ++i) {
            QAction *a = menu.actions()[i];
            if (!a->isSeparator())
                continue;
            QRect g = menu.actionGeometry(a);
            printf("separator[%d] rect=(%d,%d %dx%d)\n", i, g.x(), g.y(), g.width(), g.height());
            int yy = g.top() - 1;
            scan_row(imgNormal, g.top(), 0, imgNormal.width() - 1);
            for (int y = g.top() - 2; y <= g.bottom() + 2; ++y) {
                printf("  sep row y=%d:", y);
                // 横向取样：x = 8, 16, 100, g.right()-10
                for (int x : {8, 16, 100, g.right() - 10})
                    printf(" x%d=#%06X", x, unsigned(imgNormal.pixel(x, y) & 0xFFFFFF));
                printf("\n");
            }
            yy = yy;  // silence
        }
    }

    // ---- 面板边框/圆角：四角 + 边 ----
    {
        printf("panel top-left corner matrix (0..12 x 0..12):\n");
        dump_matrix(imgNormal, 0, 12, 0, 12);
        printf("panel top edge scan row y=1:\n");
        scan_row(imgNormal, 1, 0, 30);
        printf("panel left edge col x=1:\n");
        scan_col(imgNormal, 1, 0, 30);
        printf("panel bottom-right corner matrix:\n");
        dump_matrix(imgNormal, imgNormal.width() - 13, imgNormal.width() - 1,
                    imgNormal.height() - 13, imgNormal.height() - 1);
        QRgb inner = imgNormal.pixel(imgNormal.width() / 2, imgNormal.height() - 12);
        printf("panel inner bg @bottom-center = #%06X\n", unsigned(inner & 0xFFFFFF));
        printf("panel mid-row left profile x=0..10 (y=%d):\n", imgNormal.height() / 2);
        for (int x = 0; x <= 10; ++x)
            printf("  x=%d #%06X\n", x, unsigned(imgNormal.pixel(x, imgNormal.height() / 2) & 0xFFFFFF));
        printf("panel mid-col top profile y=0..10 (x=%d):\n", imgNormal.width() / 2);
        for (int y = 0; y <= 10; ++y)
            printf("  y=%d #%06X\n", y, unsigned(imgNormal.pixel(imgNormal.width() / 2, y) & 0xFFFFFF));
    }

    // 平台阴影：屏幕图里 popup 外 30px 的剖面（相对 crop 原点)
    {
        QImage si = pmScreen.toImage();
        int cx = si.width() / 2;
        printf("shadow top profile (screen crop col=%d, y=0..34):\n", cx);
        for (int y = 0; y <= 34; ++y)
            printf("  y=%d #%06X\n", y, unsigned(si.pixel(cx, y) & 0xFFFFFF));
        printf("shadow left profile (row center, x=0..34):\n");
        int cy = si.height() / 2;
        for (int x = 0; x <= 34; ++x)
            printf("  x=%d #%06X\n", x, unsigned(si.pixel(x, cy) & 0xFFFFFF));
    }

    // 半透明判定：把宿主刷成纯红，看菜单内部屏幕合成色是否随背景改变。
    {
        QPalette hp = host.palette();
        hp.setColor(QPalette::Window, QColor(255, 0, 0));
        host.setPalette(hp);
        host.setAutoFillBackground(true);
        host.update();
        wait.restart();
        while (wait.elapsed() < 200)
            QApplication::processEvents();
        QPixmap p2 = screen->grabWindow(0, mg.x(), mg.y(), 60, 40);
        QImage i2 = p2.toImage();
        printf("translucency test over RED host: menu interior (10,10)=#%06X (20,20)=#%06X\n",
               unsigned(i2.pixel(10, 10) & 0xFFFFFF), unsigned(i2.pixel(20, 20) & 0xFFFFFF));
        QPalette hp2 = host.palette();
        hp2.setColor(QPalette::Window, Qt::white);
        host.setPalette(hp2);
        host.update();
        wait.restart();
        while (wait.elapsed() < 200)
            QApplication::processEvents();
        QPixmap p3 = screen->grabWindow(0, mg.x(), mg.y(), 60, 40);
        QImage i3 = p3.toImage();
        printf("translucency test over WHITE host: menu interior (10,10)=#%06X\n",
               unsigned(i3.pixel(10, 10) & 0xFFFFFF));
    }
    menu.hide();
    QApplication::processEvents();

    // ---- ④ 静态卡：QLabel ScaledContents 采样口径 ----
    // 与 menuexample 同构：源图 448×982 → label 182×400 + ScaledContents。
    // 用 DMenuPicture_1 重放三种口径（drawPixmap 缩放 = QPainter 默认 non-smooth?
    // 还是 smooth），抓图对比以判定 Qt 实际滤镜。
    {
        const QString src = QStringLiteral("/home/zero/deeprs/dtk-gpui/gallery/assets/"
                                           "dmenu-picture-1.png");
        QPixmap srcPm(src);
        QLabel lab;
        lab.setFixedSize(182, 400);
        lab.setScaledContents(true);
        lab.setPixmap(srcPm);
        {
            QPalette lp = lab.palette();
            lp.setColor(QPalette::Window, dark ? QColor(0x25, 0x25, 0x25) : Qt::white);
            lab.setPalette(lp);
            lab.setAutoFillBackground(true);
        }
        lab.show();
        lab.activateWindow();
        wait.restart();
        while (wait.elapsed() < 250)
            QApplication::processEvents();
        QPixmap lp = lab.grab();
        lp.save(dir + "/card1-scaledcontents-" + th + ".png");
        printf("saved card1-scaledcontents-%s.png %dx%d (src %dx%d)\n", th.toUtf8().constData(),
               lp.width(), lp.height(), srcPm.width(), srcPm.height());
        // 对照：QPixmap::scaled 两种 TransformationMode
        srcPm.scaled(182, 400, Qt::IgnoreAspectRatio, Qt::FastTransformation)
            .save(dir + "/card1-fast-" + th + ".png");
        srcPm.scaled(182, 400, Qt::IgnoreAspectRatio, Qt::SmoothTransformation)
            .save(dir + "/card1-smooth-" + th + ".png");
        // drawPixmap(rect,pm) 的 QPainter 默认（无 SmoothPixmapTransform）与开启后
        QPixmap canvas(182, 400);
        canvas.fill(Qt::white);
        {
            QPainter p(&canvas);
            p.drawPixmap(QRect(0, 0, 182, 400), srcPm);
        }
        canvas.save(dir + "/card1-drawpixmap-default-" + th + ".png");
        {
            QPainter p(&canvas);
            p.setRenderHint(QPainter::SmoothPixmapTransform, true);
            p.drawPixmap(QRect(0, 0, 182, 400), srcPm);
        }
        canvas.save(dir + "/card1-drawpixmap-smooth-" + th + ".png");
        lab.hide();
        QApplication::processEvents();
    }

    // ---- ④b 其余三张卡：同一 ScaledContents 口径（182×391 / 162×211 / 350×113）----
    {
        const struct {
            const char *name;
            int w, h;
        } cards[] = {
            {"card2", 182, 391},
            {"card3", 162, 211},
            {"card4", 350, 113},
        };
        const char *srcs[] = {"dmenu-picture-2.png", "dmenu-picture-3.png", "dmenu-picture-4.png"};
        for (int i = 0; i < 3; ++i) {
            QPixmap srcPm(QStringLiteral("/home/zero/deeprs/dtk-gpui/gallery/assets/%1")
                              .arg(QString::fromLatin1(srcs[i])));
            QLabel lab;
            lab.setFixedSize(cards[i].w, cards[i].h);
            lab.setScaledContents(true);
            lab.setPixmap(srcPm);
            {
                QPalette lp = lab.palette();
                lp.setColor(QPalette::Window, dark ? QColor(0x25, 0x25, 0x25) : Qt::white);
                lab.setPalette(lp);
                lab.setAutoFillBackground(true);
            }
            lab.show();
            lab.activateWindow();
            wait.restart();
            while (wait.elapsed() < 250)
                QApplication::processEvents();
            QPixmap lp = lab.grab();
            lp.save(dir + "/" + cards[i].name + "-scaledcontents-" + th + ".png");
            printf("saved %s-scaledcontents-%s.png %dx%d (src %dx%d)\n", cards[i].name,
                   th.toUtf8().constData(), lp.width(), lp.height(), srcPm.width(),
                   srcPm.height());
            lab.hide();
            QApplication::processEvents();
        }
    }

    // ---- ⑤ paintRegion：满 alpha 描边 + 文本 ----
    {
        const QString src = QStringLiteral("/home/zero/deeprs/dtk-gpui/gallery/assets/dmenu.png");
        QPixmap source(src);
        QPixmap pic = source.scaled(550, 373, Qt::IgnoreAspectRatio, Qt::SmoothTransformation);
        {
            QPainter p(&pic);
            QPainterPath path;
            path.moveTo(QPoint(76, 236));
            path.lineTo(QPoint(278, 236));
            path.lineTo(QPoint(278, 136));
            path.lineTo(QPoint(537, 136));
            path.lineTo(QPoint(537, 345));
            path.lineTo(QPoint(76, 345));
            path.lineTo(QPoint(76, 236));
            p.setPen(QColor(15, 207, 255, 255));
            p.setBrush(Qt::NoBrush);
            p.drawPath(path);
            p.drawText(QPoint(370, 218), QStringLiteral("右键点击空白区域"));
        }
        QLabel lab;
        lab.setFixedSize(550, 373);
        lab.setScaledContents(true);
        lab.setPixmap(pic);
        {
            QPalette lp = lab.palette();
            lp.setColor(QPalette::Window, dark ? QColor(0x25, 0x25, 0x25) : Qt::white);
            lab.setPalette(lp);
            lab.setAutoFillBackground(true);
        }
        lab.show();
        lab.activateWindow();
        wait.restart();
        while (wait.elapsed() < 250)
            QApplication::processEvents();
        QPixmap lp = lab.grab();
        lp.save(dir + "/label-stroke-" + th + ".png");
        printf("saved label-stroke-%s.png %dx%d\n", th.toUtf8().constData(), lp.width(),
               lp.height());
        QImage li = lp.toImage();
        // 描边颜色/AA：竖线 x=76 在 y=250..300；横线 y=236 在 x=100..270
        for (int y : {240, 260, 300})
            printf("  stroke vline x=76 y=%d col: 75=#%06X 76=#%06X 77=#%06X\n", y,
                   unsigned(li.pixel(75, y) & 0xFFFFFF), unsigned(li.pixel(76, y) & 0xFFFFFF),
                   unsigned(li.pixel(77, y) & 0xFFFFFF));
        for (int x : {100, 200, 300})
            printf("  stroke hline y=236 x=%d row: 235=#%06X 236=#%06X 237=#%06X\n", x,
                   unsigned(li.pixel(x, 235) & 0xFFFFFF), unsigned(li.pixel(x, 236) & 0xFFFFFF),
                   unsigned(li.pixel(x, 237) & 0xFFFFFF));
        scan_col(li, 76, 230, 245);
        // 文本墨迹 bbox：在 (360,190)-(550,235) 内找青色像素
        int x0 = 1 << 30, y0 = 1 << 30, x1 = -1, y1 = -1;
        for (int y = 180; y < 240; ++y)
            for (int x = 340; x < 550; ++x) {
                QRgb c = li.pixel(x, y);
                if (qBlue(c) > 150 && qRed(c) < 120) {
                    x0 = qMin(x0, x);
                    y0 = qMin(y0, y);
                    x1 = qMax(x1, x);
                    y1 = qMax(y1, y);
                }
            }
        printf("  overlay text ink bbox=(%d,%d %dx%d) (drawText baseline y=218 x=370)\n", x0, y0,
               x1 - x0 + 1, y1 - y0 + 1);
        lab.hide();
        QApplication::processEvents();
    }

    // ---- ⑥ 描边动画 alpha 曲线 ----
    // QPropertyAnimation 在探针里需要 Q_OBJECT 属性；改用同一 QColor 插值的
    // QVariantAnimation（QPropertyAnimation 的属性插值走同一 QColorInterpolator），
    // 采样 currentValue 验证曲线与默认缓和。
    {
        QVariantAnimation anim;
        anim.setStartValue(QColor(15, 207, 255, 255));
        anim.setEndValue(QColor(15, 207, 255, 0));
        anim.setDuration(1000);
        printf("anim easing type=%d (0=Linear)\n", int(anim.easingCurve().type()));
        anim.start();
        QElapsedTimer t;
        t.start();
        int next = 0;
        while (t.elapsed() <= 1100) {
            QApplication::processEvents();
            if (t.elapsed() >= next) {
                QColor c = anim.currentValue().value<QColor>();
                printf("  anim t=%4dms rgba=(%d,%d,%d,%d)\n", int(t.elapsed()), c.red(),
                       c.green(), c.blue(), c.alpha());
                next += 100;
            }
        }
        // 反向（finished 后 restoreAnimation 的 0→255）
        QVariantAnimation back;
        back.setStartValue(QColor(15, 207, 255, 0));
        back.setEndValue(QColor(15, 207, 255, 255));
        back.setDuration(1000);
        back.start();
        t.restart();
        next = 0;
        while (t.elapsed() <= 1100) {
            QApplication::processEvents();
            if (t.elapsed() >= next) {
                QColor c = back.currentValue().value<QColor>();
                printf("  anim-rev t=%4dms a=%d\n", int(t.elapsed()), c.alpha());
                next += 200;
            }
        }
    }

    printf("done %s\n", th.toUtf8().constData());
    return 0;
}
