// t38_edits.cpp —— T38 Edit 页探针：六输入件 + 告警态真值（normal/focused/disabled/alert）。
// 用法：/tmp/probe/t38_edits /tmp/probe/out38 [--dark]
// 布局与 gallery 对齐：单行件宽 320、DTextEdit 320×96。
#include "probe_lib.h"
#include <QTimer>
#include <QElapsedTimer>
#include <dpasswordedit.h>
#include <dsearchedit.h>
#include <dfilechooseredit.h>

// 激活窗口后再抓：失焦窗口 palette 走 Inactive 组（dark Button 68→49，
// light 229→236），与实现（活跃真值）对比必须同基准。
static QWidget *g_last_widget = nullptr;

static void active_grab(QWidget *w, const QString &png, int w_px, int h_px) {
    // 多顶层窗口连续 activateWindow 会被 X11 焦点抢占防护拒绝——先藏上一个
    if (g_last_widget && g_last_widget != w)
        g_last_widget->hide();
    g_last_widget = w;
    w->activateWindow();
    w->raise();
    // WM 焦点事件是异步往返，光 processEvents 两轮不够——泵 250ms 等激活落地
    QElapsedTimer wait;
    wait.start();
    while (wait.elapsed() < 250)
        QApplication::processEvents();
    // normal 态只要 Active 调色板，不要控件聚焦（show 会自动抢焦点）
    w->clearFocus();
    QApplication::processEvents();
    w->resize(w_px, h_px);
    QApplication::processEvents();
    probe_grab(w, png, w_px, h_px);
}

static void focus_grab(QWidget *w, const QString &png, int w_px, int h_px) {
    // 顶层窗口 activateWindow 可能被 WM 按最小尺寸重设（DLineEdit 36→50 实测），
    // 每次 grab 前显式 resize 锁定几何。
    w->activateWindow();
    w->setFocus();
    QApplication::processEvents();
    w->resize(w_px, h_px);
    QApplication::processEvents();
    probe_grab(w, png, w_px, h_px);
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t38-edits-probe");
    QString dir = QStringLiteral("/tmp/probe/out38");
    bool dark = false;
    if (argc >= 2) dir = QString::fromLocal8Bit(argv[1]);
    for (int i = 2; i < argc; ++i)
        if (strcmp(argv[i], "--dark") == 0) dark = true;
    probe_set_theme(dark);
    QDir().mkpath(dir);
    const QString th = dark ? "dark" : "light";

    // DLineEdit：空内容 + placeholder（与 gallery 一致的视觉信息量）
    DLineEdit line;
    line.setPlaceholderText(QStringLiteral("请输入内容"));
    line.resize(320, line.sizeHint().height());
    line.show();
    QApplication::processEvents();
    printf("line sizeHint=%dx%d\n", line.sizeHint().width(), line.sizeHint().height());
    active_grab(&line, QString("%1/line-%2-normal.png").arg(dir, th), 320, 36);
    focus_grab(&line, QString("%1/line-%2-focus.png").arg(dir, th), 320, 36);
    line.setEnabled(false);
    line.resize(320, 36);
    active_grab(&line, QString("%1/line-%2-disabled.png").arg(dir, th), 320, 36);
    line.setEnabled(true);
    line.setAlert(true);
    line.resize(320, 36);
    QApplication::processEvents();
    active_grab(&line, QString("%1/line-%2-alert.png").arg(dir, th), 320, 36);
    line.setAlert(false);

    DPasswordEdit pwd;
    pwd.setPlaceholderText(QStringLiteral("请输入密码"));
    pwd.resize(320, pwd.sizeHint().height());
    pwd.show();
    QApplication::processEvents();
    printf("pwd sizeHint=%dx%d\n", pwd.sizeHint().width(), pwd.sizeHint().height());
    active_grab(&pwd, QString("%1/password-%2-normal.png").arg(dir, th), 320, 36);
    focus_grab(&pwd, QString("%1/password-%2-focus.png").arg(dir, th), 320, 36);

    DSearchEdit search;
    search.setPlaceholderText(QStringLiteral("搜索"));
    search.resize(320, search.sizeHint().height());
    search.show();
    QApplication::processEvents();
    printf("search sizeHint=%dx%d\n", search.sizeHint().width(), search.sizeHint().height());
    active_grab(&search, QString("%1/search-%2-normal.png").arg(dir, th), 320, 36);
    focus_grab(&search, QString("%1/search-%2-focus.png").arg(dir, th), 320, 36);

    DFileChooserEdit chooser;
    chooser.setPlaceholderText(QStringLiteral("选择文件"));
    chooser.resize(320, chooser.sizeHint().height());
    chooser.show();
    QApplication::processEvents();
    printf("chooser sizeHint=%dx%d fileDialog=%d\n",
           chooser.sizeHint().width(), chooser.sizeHint().height(),
           chooser.fileDialog() ? 1 : 0);
    active_grab(&chooser, QString("%1/chooser-%2-normal.png").arg(dir, th), 320, 36);
    focus_grab(&chooser, QString("%1/chooser-%2-focus.png").arg(dir, th), 320, 36);

    DSpinBox spin;
    spin.resize(320, spin.sizeHint().height());
    spin.show();
    QApplication::processEvents();
    printf("spin sizeHint=%dx%d value=%d\n", spin.sizeHint().width(), spin.sizeHint().height(), spin.value());
    active_grab(&spin, QString("%1/spin-%2-normal.png").arg(dir, th), 320, 40);
    focus_grab(&spin, QString("%1/spin-%2-focus.png").arg(dir, th), 320, 40);
    spin.setEnabled(false);
    active_grab(&spin, QString("%1/spin-%2-disabled.png").arg(dir, th), 320, 40);
    spin.setEnabled(true);

    DTextEdit text;
    text.setPlaceholderText(QStringLiteral("多行输入"));
    text.resize(320, 96);
    text.show();
    QApplication::processEvents();
    printf("text sizeHint=%dx%d\n", text.sizeHint().width(), text.sizeHint().height());
    active_grab(&text, QString("%1/text-%2-normal.png").arg(dir, th), 320, 96);
    focus_grab(&text, QString("%1/text-%2-focus.png").arg(dir, th), 320, 96);

    printf("probe done theme=%s\n", th.toLocal8Bit().constData());
    return 0;
}
