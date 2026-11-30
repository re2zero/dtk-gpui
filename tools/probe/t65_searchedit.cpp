// t65_searchedit.cpp —— T4 DSearchEdit 真值：空闲居中 / 聚焦编辑态 / 文字态几何。
// 用法：/tmp/probe/t65_searchedit /tmp/probe/out65 [--dark]
#include "probe_lib.h"
#include <QAction>
#include <QDir>
#include <QElapsedTimer>
#include <QFontInfo>
#include <QFontMetrics>
#include <QLabel>
#include <QLineEdit>
#include <QStyleOption>
#include <dsearchedit.h>

static QWidget *g_last = nullptr;

static void active_grab(QWidget *w, const QString &png, int w_px, int h_px) {
    if (g_last && g_last != w)
        g_last->hide();
    g_last = w;
    w->activateWindow();
    w->raise();
    QElapsedTimer wait;
    wait.start();
    while (wait.elapsed() < 250)
        QApplication::processEvents();
    w->clearFocus();
    QApplication::processEvents();
    w->resize(w_px, h_px);
    QApplication::processEvents();
    probe_grab(w, png, w_px, h_px);
}

static void rect_of(const char *tag, QWidget *w) {
    if (!w) {
        printf("%s null\n", tag);
        return;
    }
    const QRect g = w->geometry();
    printf("%s geom=(%d,%d %dx%d) visible=%d pos=(%d,%d) sizeHint=%dx%d\n", tag, g.x(),
           g.y(), g.width(), g.height(), int(w->isVisible()), w->pos().x(), w->pos().y(),
           w->sizeHint().width(), w->sizeHint().height());
}

static void dump(DSearchEdit &search, const char *tag) {
    QLineEdit *le = search.lineEdit();
    printf("[%s] search=(%dx%d) text='%s' placeholder='%s' focus=%d\n", tag,
           search.width(), search.height(), search.text().toUtf8().constData(),
           le->placeholderText().toUtf8().constData(), int(search.hasFocus()));
    rect_of("  lineEdit", le);
    QWidget *icon = le->findChild<QWidget *>("iconWidget");
    rect_of("  iconWidget", icon);
    if (icon) {
        for (QObject *c : icon->children()) {
            if (auto *w = qobject_cast<QWidget *>(c)) {
                rect_of(QString("    %1").arg(w->metaObject()->className()).toLocal8Bit(),
                        w);
                if (auto *label = qobject_cast<QLabel *>(w)) {
                    QFontMetrics fm(label->font());
                    DPalette dp = label->palette();
                    const QColor wp = dp.color(DPalette::WindowText);
                    const QColor tp = dp.color(DPalette::TextTips);
                    const QColor app_tp = DGuiApplicationHelper::instance()
                                              ->applicationPalette()
                                              .color(DPalette::TextTips);
                    printf("    label text='%s' fmH=%d advance=%d win=%02X%02X%02X/%d "
                           "tips=%02X%02X%02X/%d appTips=%02X%02X%02X/%d font=%dpx\n",
                           label->text().toUtf8().constData(), fm.height(),
                           fm.horizontalAdvance(label->text()), wp.red(), wp.green(),
                           wp.blue(), wp.alpha(), tp.red(), tp.green(), tp.blue(),
                           tp.alpha(), app_tp.red(), app_tp.green(), app_tp.blue(),
                           app_tp.alpha(), QFontInfo(label->font()).pixelSize());
                }
            }
        }
    }
    for (QAction *a : le->actions()) {
        printf("  action '%s' visible=%d\n", a->objectName().toUtf8().constData(),
               int(a->isVisible()));
        for (QObject *c : a->children()) {
            if (auto *w = qobject_cast<QWidget *>(c))
                rect_of("    action child", w);
        }
    }
    printf("  textMargins=(%d,%d,%d,%d)\n", le->textMargins().left(),
           le->textMargins().top(), le->textMargins().right(),
           le->textMargins().bottom());
    printf("  PM_LineEditIconSize=%d PM_LineEditIconMargin=%d\n",
           search.style()->pixelMetric(QStyle::PM_LineEditIconSize),
           search.style()->pixelMetric(QStyle::PM_LineEditIconMargin));
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t65-searchedit-probe");
    QString dir = QStringLiteral("/tmp/probe/out65");
    bool dark = false;
    if (argc >= 2) dir = QString::fromLocal8Bit(argv[1]);
    for (int i = 2; i < argc; ++i)
        if (strcmp(argv[i], "--dark") == 0) dark = true;
    probe_set_theme(dark);
    QDir().mkpath(dir);
    const QString th = dark ? "dark" : "light";
    printf("HasAnimations=%d\n",
           int(DGuiApplicationHelper::instance()->testAttribute(
               DGuiApplicationHelper::HasAnimations)));

    DSearchEdit search;
    search.setPlaceholderText(QStringLiteral("搜索"));
    search.setPlaceHolder(QStringLiteral("搜索"));
    search.resize(320, search.sizeHint().height());
    search.show();
    QApplication::processEvents();
    printf("sizeHint=%dx%d\n", search.sizeHint().width(), search.sizeHint().height());
    dump(search, "idle");
    active_grab(&search, QString("%1/search-%2-idle.png").arg(dir, th), 320, 36);

    // 聚焦（空文本）：图标滑到 x=10
    search.setFocus();
    {
        QElapsedTimer wait;
        wait.start();
        while (wait.elapsed() < 400)
            QApplication::processEvents();
    }
    search.resize(320, 36);
    QApplication::processEvents();
    dump(search, "focus-empty");
    probe_grab(&search, QString("%1/search-%2-focus.png").arg(dir, th), 320, 36);

    // 有文本（编辑态）
    search.setText(QStringLiteral("abc"));
    {
        QElapsedTimer wait;
        wait.start();
        while (wait.elapsed() < 350)
            QApplication::processEvents();
    }
    QApplication::processEvents();
    search.resize(320, 36);
    QApplication::processEvents();
    dump(search, "text");
    probe_grab(&search, QString("%1/search-%2-text.png").arg(dir, th), 320, 36);

    // 清空 + 失焦：回空闲居中
    search.setText(QString());
    search.clearFocus();
    {
        QElapsedTimer wait;
        wait.start();
        while (wait.elapsed() < 400)
            QApplication::processEvents();
    }
    search.resize(320, 36);
    QApplication::processEvents();
    dump(search, "idle-again");
    probe_grab(&search, QString("%1/search-%2-idle-again.png").arg(dir, th), 320, 36);

    // 紧凑模式：高 30 下 idle 几何（iconWidget 垂直居中）。
    DGuiApplicationHelper::instance()->setSizeMode(DGuiApplicationHelper::CompactMode);
    QApplication::processEvents();
    const int compact_h = search.sizeHint().height();
    search.resize(320, compact_h);
    QApplication::processEvents();
    printf("[compact] sizeHintH=%d\n", compact_h);
    dump(search, "compact-idle");
    probe_grab(&search, QString("%1/search-%2-compact-idle.png").arg(dir, th), 320,
               compact_h);
    // 紧凑聚焦：action 图标垂直位置（widgetHeight=icon+2 居中）。
    search.setFocus();
    {
        QElapsedTimer wait;
        wait.start();
        while (wait.elapsed() < 250)
            QApplication::processEvents();
    }
    dump(search, "compact-focus");
    probe_grab(&search, QString("%1/search-%2-compact-focus.png").arg(dir, th), 320,
               compact_h);
    search.clearFocus();
    DGuiApplicationHelper::instance()->setSizeMode(DGuiApplicationHelper::NormalMode);

    printf("probe done theme=%s\n", th.toLocal8Bit().constData());
    return 0;
}
