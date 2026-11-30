// t50_dialog.cpp —— DDialog / DInputDialog 逐像素真值（T50）。
//
// 用法：
//   /tmp/probe/t50_dialog /tmp/probe/out50/plain.png [--dark]
// 输出（同目录）：plain.png / icon.png / kinds.png / input.png
// 每个对话框 show + processEvents 后 QWidget::grab()；打印：
//   - 对话框 size / DTitlebar 几何 / 标题/正文 QLabel 几何 / 内容控件几何
//   - 每个按钮 text/class/几何/palette(Button,ButtonText)/像素采样
//   - 关键行 run（按钮行上下边界、标题行）
//
// 真值要点（对照 dtkwidget 源码）：
// - DAbstractDialog 构造 resize(380,120) 后 WA_Resized=false → show 时
//   DDialogPrivate::updateSize：宽 = min(maxWidth, max(sizeHint, 380))、高 = 总高
//   (不低于 120)。
// - DDialog 结构：DTitlebar(50，紧凑 40，透明底) + contentWidget(左右 10)
//   [textLayout: Title T5 Medium α.9 + 5 + Message T6 Medium α.7] + spacer(10,
//   首个按钮加入时) + buttonLayout(spacing 5，边距 10/0/10/10)。
// - 按钮：Normal=QPushButton、Warning=DWarningButton、Recommend=DSuggestButton，
//   均 objectName=ActionButton；按钮之间插 DVerticalLine(高 30/20)；首个 VLine 隐藏。
// - DIALOG::BUTTON_HEIGHT=28 在 ddialog.cpp **未被引用**（真实高度由 QPushButton
//   的 sizeHint/布局决定，本探针实测）。
#include "probe_lib.h"

#include <QAbstractButton>
#include <QApplication>
#include <QDebug>
#include <QElapsedTimer>
#include <QFontMetrics>
#include <QImage>
#include <QLabel>
#include <QLineEdit>
#include <QPainter>
#include <QPushButton>
#include <QScreen>
#include <QVBoxLayout>

#include <ddialog.h>
#include <dlineedit.h>
#include <dpasswordedit.h>
#include <dinputdialog.h>
#include <dtkwidget_global.h>

DWIDGET_USE_NAMESPACE

static QImage grab_flatten(QWidget *w) {
    // 隐藏 DAbstractDialog 的 80% 模糊底（BehindWindowBlend 在 grab 里无法取到窗口
    // 背后内容，会得到半透明灰蒙层；项目约定卡面用 Window 实色），再把控件渲染到
    // 预填 Window 色的图上 —— 与 gallery 的「卡面 = Window」口径一致。
    for (QWidget *k : w->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly)) {
        if (QString(k->metaObject()->className()).contains("Blur"))
            k->hide();
    }
    QPalette pal = w->palette();
    QColor win = pal.color(QPalette::Active, QPalette::Window);
    QPixmap pm = w->grab();
    QImage raw = pm.toImage();
    QRgb rp = raw.pixel(4, 25);
    printf("  grab raw: %dx%d fmt=%d px(4,25)=#%08X\n", raw.width(), raw.height(),
           int(raw.format()), rp);
    QImage img(w->size(), QImage::Format_ARGB32);
    img.fill(win);
    {
        QPainter p(&img);
        w->render(&p);
    }
    QImage flat(img.size(), QImage::Format_RGB32);
    flat.fill(0xFFFFFFFF);
    for (int y = 0; y < img.height(); ++y) {
        for (int x = 0; x < img.width(); ++x) {
            QColor c = img.pixelColor(x, y);
            if (c.alpha() < 255) {
                qreal a = c.alphaF();
                c.setRed(int(c.red() * a + 255 * (1 - a)));
                c.setGreen(int(c.green() * a + 255 * (1 - a)));
                c.setBlue(int(c.blue() * a + 255 * (1 - a)));
                c.setAlpha(255);
            }
            flat.setPixelColor(x, y, c);
        }
    }
    return flat;
}

static void save_img(const QImage &img, const QString &path) {
    if (!img.save(path))
        fprintf(stderr, "保存失败: %s\n", path.toLocal8Bit().constData());
    else
        printf("saved %s %dx%d\n", path.toLocal8Bit().constData(), img.width(), img.height());
}

static void dump_px(const QImage &img, const char *tag, int x, int y) {
    QColor c = img.pixelColor(x, y);
    printf("  px[%s @%d,%d] = %d,%d,%d (a=%d)\n", tag, x, y, c.red(), c.green(),
           c.blue(), c.alpha());
}

static void dump_row(const QImage &img, const char *tag, int y, int x0, int x1) {
    printf("  row %s y=%d x=%d..%d:", tag, y, x0, x1);
    QRgb prev = img.pixel(x0, y) & 0xFFFFFF;
    printf(" %06X", prev);
    for (int x = x0 + 1; x <= x1 && x < img.width(); ++x) {
        QRgb c = img.pixel(x, y) & 0xFFFFFF;
        if (c != prev) {
            printf(" |x=%d %06X", x, c);
            prev = c;
        }
    }
    printf("\n");
}

static void dump_col(const QImage &img, const char *tag, int x, int y0, int y1) {
    printf("  col %s x=%d y=%d..%d:", tag, x, y0, y1);
    QRgb prev = img.pixel(x, y0) & 0xFFFFFF;
    printf(" %06X", prev);
    for (int y = y0 + 1; y <= y1 && y < img.height(); ++y) {
        QRgb c = img.pixel(x, y) & 0xFFFFFF;
        if (c != prev) {
            printf(" |y=%d %06X", y, c);
            prev = c;
        }
    }
    printf("\n");
}

// 打印控件树里所有按钮/标签/编辑框/标题栏几何。
static void dump_tree(QWidget *root, const char *tag) {
    printf("[%s] window=%dx%d\n", tag, root->width(), root->height());
    const auto kids = root->findChildren<QWidget *>();
    for (QWidget *k : kids) {
        QString cls = k->metaObject()->className();
        QString name = k->objectName();
        QString text;
        if (auto *l = qobject_cast<QLabel *>(k))
            text = l->text();
        else if (auto *b = qobject_cast<QAbstractButton *>(k))
            text = b->text();
        else if (auto *e = qobject_cast<QLineEdit *>(k))
            text = e->text();
        if (!qobject_cast<QLabel *>(k) && !qobject_cast<QAbstractButton *>(k) &&
            !qobject_cast<QLineEdit *>(k) && name.isEmpty())
            continue;
        QRect g = k->geometry();
        printf("  %-28s name=%-20s geo=(%d,%d %dx%d) vis=%d text=%s\n",
               cls.toLatin1().constData(), name.toLatin1().constData(), g.x(), g.y(),
               g.width(), g.height(), int(k->isVisible()),
               text.toUtf8().constData());
    }
}

static void dump_buttons(QWidget *root, const QImage &img) {
    const auto buttons = root->findChildren<QAbstractButton *>();
    for (QAbstractButton *b : buttons) {
        QRect g = b->geometry();
        QPoint tl = b->mapTo(root, QPoint(0, 0));
        QPalette pal = b->palette();
        printf("  button '%s' %s geo=(%d,%d %dx%d) rel=(%d,%d)\n",
               b->text().toUtf8().constData(), b->metaObject()->className(),
               g.x(), g.y(), g.width(), g.height(), tl.x(), tl.y());
        QColor bc = pal.color(QPalette::Active, QPalette::Button);
        QColor bt = pal.color(QPalette::Active, QPalette::ButtonText);
        printf("    palette Button=%d,%d,%d ButtonText=%d,%d,%d\n", bc.red(),
               bc.green(), bc.blue(), bt.red(), bt.green(), bt.blue());
        int cx = tl.x() + g.width() / 2;
        int cy = tl.y() + g.height() / 2;
        dump_px(img, "btn-mid", cx, cy);
        dump_px(img, "btn-top", cx, tl.y());
        dump_px(img, "btn-2nd", cx, tl.y() + 1);
        dump_px(img, "btn-bot", cx, tl.y() + g.height() - 1);
        dump_px(img, "btn-left", tl.x(), cy);
        dump_px(img, "btn-right", tl.x() + g.width() - 1, cy);
        // 按钮左缘列（顶角半径剖面）
        dump_row(img, "btn-toprow", tl.y(), tl.x(), tl.x() + 12);
        dump_col(img, "btn-leftcol", tl.x(), tl.y(), tl.y() + 12);
    }
}

static QWidget *g_last = nullptr;

static void finish(QWidget *w, const QString &png, const char *tag) {
    if (g_last && g_last != w)
        g_last->hide();
    g_last = w;
    w->show();
    w->activateWindow();
    w->raise();
    // WM 焦点事件异步：泵 250ms 等激活落地（T38 active_grab 方法学）。
    QElapsedTimer wait;
    wait.start();
    while (wait.elapsed() < 250)
        QApplication::processEvents();
    w->clearFocus();
    // DInputDialog 会把焦点放到内嵌 QLineEdit（聚焦 ring + 选中文本）——与 gallery
    // 静态预览的未聚焦态不同口径，这里显式清焦点/取消选区。
    for (QWidget *k : w->findChildren<QWidget *>()) {
        if (k->hasFocus())
            k->clearFocus();
    }
    for (QLineEdit *le : w->findChildren<QLineEdit *>())
        le->setSelection(0, 0);
    QApplication::processEvents();
    QPalette pal = w->palette();
    QColor win = pal.color(QPalette::Active, QPalette::Window);
    printf("[%s] window=%dx%d active=%d palette Window=%d,%d,%d Highlight=%d,%d,%d\n", tag,
           w->width(), w->height(), int(w->isActiveWindow()), win.red(), win.green(),
           win.blue(),
           pal.color(QPalette::Active, QPalette::Highlight).red(),
           pal.color(QPalette::Active, QPalette::Highlight).green(),
           pal.color(QPalette::Active, QPalette::Highlight).blue());
    for (QLabel *l : w->findChildren<QLabel *>()) {
        if (l->objectName().isEmpty())
            continue;
        QFont f = l->font();
        QFontMetrics fm(f);
        printf("  label %-14s font px=%d pt=%.1f weight=%d fm.height=%d lineSpacing=%d "
               "advance=%d geo=(%d,%d %dx%d)\n",
               l->objectName().toLatin1().constData(), f.pixelSize(), f.pointSizeF(),
               int(f.weight()), fm.height(), fm.lineSpacing(),
               fm.horizontalAdvance(l->text()), l->x(), l->y(), l->width(), l->height());
    }
    for (QWidget *k : w->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly)) {
        if (QString(k->metaObject()->className()).contains("Blur")) {
            printf("  blur child %s vis=%d geo=(%d,%d %dx%d)\n",
                   k->metaObject()->className(), int(k->isVisible()), k->x(), k->y(),
                   k->width(), k->height());
        }
    }
    QImage img = grab_flatten(w);
    save_img(img, png);
    dump_tree(w, tag);
    dump_buttons(w, img);
    printf("[%s] key pixels:\n", tag);
    dump_px(img, "titlerow0", w->width() / 2, 0);
    dump_px(img, "titlebar-mid", 4, 25);
    dump_px(img, "body-left", 4, w->height() - 8);

    // 关闭钮 X 字形：在右上 50×50 内找非底色的暗像素 bbox（排除圆角/底）。
    {
        int cx0 = w->width() - 50, cy0 = 0;
        int minx = 1 << 20, miny = 1 << 20, maxx = -1, maxy = -1;
        long sum[3] = {0, 0, 0};
        int n = 0;
        for (int y = cy0; y < cy0 + 50 && y < img.height(); ++y) {
            for (int x = cx0; x < cx0 + 50; ++x) {
                QColor c = img.pixelColor(x, y);
                int lum = (c.red() + c.green() + c.blue()) / 3;
                if (lum < 220) {
                    minx = qMin(minx, x); maxx = qMax(maxx, x);
                    miny = qMin(miny, y); maxy = qMax(maxy, y);
                    sum[0] += c.red(); sum[1] += c.green(); sum[2] += c.blue();
                    ++n;
                }
            }
        }
        if (n)
            printf("  close ink bbox=(%d,%d)-(%d,%d) n=%d avg=%ld,%ld,%ld\n", minx, miny,
                   maxx, maxy, n, sum[0] / n, sum[1] / n, sum[2] / n);
        else
            printf("  close ink: none\n");
        // 穿过 X 中心的水平行
        int cy = 25;
        dump_row(img, "close-row", cy, cx0, cx0 + 49);
    }

    // 按钮间 1px 分隔线：找 VLine 的可见 x，dump 竖直剖面。
    for (QWidget *k : w->findChildren<QWidget *>()) {
        if (QString(k->metaObject()->className()).contains("DVerticalLine") &&
            k->isVisible()) {
            QPoint tl = k->mapTo(w, QPoint(0, 0));
            printf("  vline geo=(%d,%d %dx%d)\n", tl.x(), tl.y(), k->width(), k->height());
            for (int lx = tl.x(); lx < tl.x() + k->width(); ++lx) {
                QColor c = img.pixelColor(lx, tl.y() + k->height() / 2);
                printf("    vline x=%d mid=#%02X%02X%02X\n", lx, c.red(), c.green(),
                       c.blue());
            }
        }
    }
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t50-dialog");

    QString out = QStringLiteral("/tmp/probe/out50/plain.png");
    bool dark = false;
    if (!probe_args(argc, argv, &out, &dark))
        return 1;
    probe_set_theme(dark);
    QString dir = out.section('/', 0, -2);
    printf("theme=%s out=%s\n", dark ? "dark" : "light", dir.toLocal8Bit().constData());

    // ---- 1) plain：标题 + 正文 + 取消/授权（推荐）
    {
        DDialog d;
        d.setTitle(QStringLiteral("还原当前系统需要管理员权限"));
        d.setMessage(QStringLiteral("请输入管理员密码以继续操作"));
        d.addButton(QStringLiteral("取消"));
        d.addButton(QStringLiteral("授权"), true, DDialog::ButtonRecommend);
        finish(&d, dir + "/plain.png", "plain");
        d.hide();
    }

    // ---- 2) icon：标题栏图标 + 内容控件（DPasswordEdit，与 gallery 同构）+ 两按钮
    {
        DDialog d;
        d.setWindowTitle(QString());
        d.setIcon(QIcon::fromTheme("dialog-warning"));
        d.setTitle(QStringLiteral("还原当前系统需要管理员权限"));
        DPasswordEdit *edit = new DPasswordEdit;
        edit->lineEdit()->setPlaceholderText(QStringLiteral("密码"));
        d.addSpacing(10);
        d.addContent(edit);
        d.addButton(QStringLiteral("取消"));
        d.addButton(QStringLiteral("授权"), true, DDialog::ButtonRecommend);
        finish(&d, dir + "/icon.png", "icon");
        d.hide();
    }

    // ---- 3) kinds：Normal / Warning / Recommend 三色按钮
    {
        DDialog d;
        d.setTitle(QStringLiteral("按钮类型 · Normal / Warning / Recommend"));
        d.addButton(QStringLiteral("普通"), false, DDialog::ButtonNormal);
        d.addButton(QStringLiteral("警告"), false, DDialog::ButtonWarning);
        d.addButton(QStringLiteral("推荐"), true, DDialog::ButtonRecommend);
        finish(&d, dir + "/kinds.png", "kinds");
        d.hide();
    }

    // ---- 4) input：DInputDialog（与 gallery 同文案）
    {
        DInputDialog d;
        d.setWindowTitle(QString());
        d.setTitle(QStringLiteral("重命名"));
        d.setMessage(QStringLiteral("请输入新的名称："));
        // gallery 静态预览里该字段只有 placeholder「普通输入」（mk_input 只设
        // placeholder），不是真实文本 → 无清除钮。探针取同口径。
        if (QLineEdit *le = d.findChild<QLineEdit *>())
            le->setPlaceholderText(QStringLiteral("普通输入"));
        // DInputDialog::init 把焦点放到 lineEdit（聚焦 ring/选区）——gallery 静态预览
        // 是未聚焦态；把内部编辑框改为 NoFocus 以取同口径真值。
        if (QLineEdit *le = d.findChild<QLineEdit *>())
            le->setFocusPolicy(Qt::NoFocus);
        finish(&d, dir + "/input.png", "input");
        d.hide();
    }

    return 0;
}
