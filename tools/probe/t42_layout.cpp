// t42_layout.cpp —— T42 Layout 页探针：DFrame / DHorizontalLine / DVerticalLine 真值。
// 用法：/tmp/probe/t42_layout /tmp/probe/out42 [--dark]
//
// 布局（单顶层容器，Window 底 + autoFillBackground，模拟 gallery 页面底）：
//   y=20   [ 20..320] DFrame 默认（圆角）300×120   [340..640] DFrame rounded(false) 300×120
//   y=160  [ 20..320] DFrame NoFrame 300×120        [340..640] DFrame NoType 300×120
//   y=300  [ 20..320] DHorizontalLine 300×20        [340..640] DHorizontalLine 300×3
//   y=360  [ 20..320] DHorizontalLine 300×sizeHint
//   y=420  [ 20..60 ] DVerticalLine 20×200          [100..140] DVerticalLine 3×200
//   y=650  [ 20..320] DFrame 默认 300×60（窄高，看圆角 clamp）
// 输出：容器整图 + 各控件 sizeHint / 关键扫描线数值。
#include "probe_lib.h"
#include <QTimer>
#include <QElapsedTimer>
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QDir>
#include <QFileInfo>
#include <QPainter>
#include <dpalettehelper.h>

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t42-layout-probe");
    QString out_png = QStringLiteral("/tmp/probe/out42/container-light.png");
    bool dark = false;
    if (!probe_args(argc, argv, &out_png, &dark))
        return 1;
    probe_set_theme(dark);
    QDir().mkpath(QFileInfo(out_png).absolutePath());
    const QString dir = QFileInfo(out_png).absolutePath();

    QWidget container;
    container.setAutoFillBackground(true);
    container.resize(660, 740);
    QPalette pal = container.palette();
    pal.setColor(QPalette::Window, dark ? QColor(0x25, 0x25, 0x25) : QColor(0xF8, 0xF8, 0xF8));
    container.setPalette(pal);

    // 1) 默认 DFrame（圆角）
    DFrame f_round(&container);
    f_round.setGeometry(20, 20, 300, 120);

    // 2) frameRounded(false)
    DFrame f_square(&container);
    f_square.setFrameRounded(false);
    f_square.setGeometry(340, 20, 300, 120);

    // 3) NoFrame（不画边框，看是否仍有 Base 填充）
    DFrame f_noframe(&container);
    f_noframe.setFrameStyle(QFrame::NoFrame);
    f_noframe.setGeometry(20, 160, 300, 120);

    // 4) setBackgroundRole(DPalette::NoType)
    DFrame f_notype(&container);
    f_notype.setBackgroundRole(DPalette::NoType);
    f_notype.setGeometry(340, 160, 300, 120);

    // 5) DHorizontalLine 显式高 20（线在中间行）与高 3
    DHorizontalLine hl20(&container);
    hl20.setGeometry(20, 300, 300, 20);
    DHorizontalLine hl3(&container);
    hl3.setGeometry(340, 300, 300, 3);
    // 6) sizeHint 高
    DHorizontalLine hl_hint(&container);
    hl_hint.setGeometry(20, 360, 300, hl_hint.sizeHint().height());

    // 7) DVerticalLine 宽 20 / 宽 3
    DVerticalLine vl20(&container);
    vl20.setGeometry(20, 420, 20, 200);
    DVerticalLine vl3(&container);
    vl3.setGeometry(100, 420, 3, 200);

    // 8) 窄高 frame（圆角半径 clamp 检查）
    DFrame f_short(&container);
    f_short.setGeometry(20, 650, 300, 60);

    for (QWidget *w : container.findChildren<QWidget *>())
        w->show();
    container.show();
    container.activateWindow();
    container.raise();
    QElapsedTimer wait;
    wait.start();
    while (wait.elapsed() < 250)
        QApplication::processEvents();
    container.clearFocus();
    QApplication::processEvents();

    printf("hl sizeHint=%dx%d  vl sizeHint=%dx%d  frame sizeHint=%dx%d\n",
           hl_hint.sizeHint().width(), hl_hint.sizeHint().height(),
           vl3.sizeHint().width(), vl3.sizeHint().height(),
           f_round.sizeHint().width(), f_round.sizeHint().height());
    printf("frame frameWidth=%d lineWidth=%d midLineWidth=%d\n",
           f_round.frameWidth(), f_round.lineWidth(), f_round.midLineWidth());
    printf("hl20 frameWidth=%d lineWidth=%d\n", hl20.frameWidth(), hl20.lineWidth());

    probe_grab(&container, out_png, 660, 740);

    // ---- 关键扫描线（写文本，便于不依赖 PNG 也核对）----
    QImage img(out_png);
    auto dump_row = [&](const char *tag, int y, int x0, int x1) {
        printf("%s y=%d:", tag, y);
        int last = -1, run_start = x0;
        for (int x = x0; x <= x1; ++x) {
            int v = qGray(img.pixel(x, y));
            if (v != last) {
                if (last >= 0)
                    printf(" [%d..%d]=%d", run_start, x - 1, last);
                last = v;
                run_start = x;
            }
        }
        printf(" [%d..%d]=%d\n", run_start, x1, last);
    };
    auto dump_col = [&](const char *tag, int x, int y0, int y1) {
        printf("%s x=%d:", tag, x);
        int last = -1, run_start = y0;
        for (int y = y0; y <= y1; ++y) {
            int v = qGray(img.pixel(x, y));
            if (v != last) {
                if (last >= 0)
                    printf(" [%d..%d]=%d", run_start, y - 1, last);
                last = v;
                run_start = y;
            }
        }
        printf(" [%d..%d]=%d\n", run_start, y1, last);
    };
    dump_row("f_round mid", 80, 10, 330);
    dump_col("f_round midcol", 170, 10, 150);
    dump_row("f_round top", 20, 10, 330);
    dump_row("f_round corner row y=21", 21, 10, 40);
    dump_col("f_round corner col x=21", 21, 10, 40);
    dump_row("f_square mid", 80, 330, 650);
    dump_row("f_square top", 20, 330, 650);
    dump_row("f_noframe mid", 220, 10, 330);
    dump_col("f_noframe midcol", 170, 150, 290);
    dump_row("f_notype mid", 220, 330, 650);
    dump_row("hl20 row 299/300/309/310", 300, 10, 330);
    dump_row("hl20 row310", 310, 10, 330);
    dump_col("hl20 col170", 170, 295, 325);
    dump_col("hl3 col470", 470, 295, 310);
    dump_row("hl_hint col170 rows", 170, 350, 400); // 水平扫描不直观，改列
    dump_col("hl_hint col170", 170, 350, 400);
    dump_row("vl20 row520", 520, 10, 60);
    dump_row("vl3 row520", 520, 90, 120);
    dump_row("f_short top", 650, 10, 330);
    dump_col("f_short midcol", 170, 645, 715);

    printf("saved dir=%s dark=%d\n", dir.toLocal8Bit().constData(), dark ? 1 : 0);

    // ---- 隔离 style 绘制：判断 CE_ShapedFrame 到底用什么颜色/几何 ----
    // 用容器实际 style（DStyle）把 QStyleOptionFrame 画到 QImage，避免 DFrame 干扰。
    auto iso = [&](const char *tag, bool rounded, bool pen_magenta) {
        QImage img(60, 40, QImage::Format_RGB32);
        img.fill(dark ? QColor(0x25, 0x25, 0x25) : QColor(0xF8, 0xF8, 0xF8));
        QPainter p(&img);
        QStyleOptionFrame opt;
        opt.initFrom(&container);
        opt.rect = QRect(0, 0, 60, 40);
        opt.frameShape = QFrame::StyledPanel;
        opt.lineWidth = 1;
        opt.midLineWidth = 0;
        opt.palette.setColor(QPalette::Base, QColor(0, 200, 0));
        opt.palette.setColor(QPalette::Window, QColor(200, 0, 0));
        opt.palette.setColor(QPalette::WindowText, QColor(0, 0, 200));
        if (rounded)
            opt.features |= QStyleOptionFrame::Rounded;
        if (pen_magenta)
            p.setPen(QPen(QColor(200, 0, 200), 1));
        container.style()->drawControl(QStyle::CE_ShapedFrame, &opt, &p, &container);
        p.end();
        QString fn = QString("%1/iso-%2-%3.png").arg(dir).arg(tag).arg(dark ? "dark" : "light");
        img.save(fn);
        printf("iso %s center=%06X edge=%06X corner2=%06X\n", tag,
               unsigned(img.pixel(30, 20) & 0xFFFFFF),
               unsigned(img.pixel(30, 0) & 0xFFFFFF),
               unsigned(img.pixel(2, 2) & 0xFFFFFF));
    };
    iso("round-pen", true, true);
    iso("round-nopen", true, false);
    iso("square-pen", false, true);
    iso("square-nopen", false, false);

    // 纯 QFrame（非 DFrame）在 Window 底上的默认外观：确认 Rounded 是否由 DFrame 传入。
    QWidget *qframe_host = new QWidget(&container);
    qframe_host->setGeometry(340, 650, 300, 60);
    qframe_host->setPalette(pal);
    qframe_host->setAutoFillBackground(true);
    QFrame qf(qframe_host);
    qf.setGeometry(0, 0, 300, 60);
    qf.setFrameShape(QFrame::StyledPanel);
    qf.show();
    qframe_host->show();
    QApplication::processEvents();
    {
        QString fn = QString("%1/plain-qframe-%2.png").arg(dir).arg(dark ? "dark" : "light");
        probe_grab(qframe_host, fn, 300, 60);
        QImage im(fn);
        printf("plain qframe: interior=%06X top=%06X corner=%06X\n",
               unsigned(im.pixel(150, 30) & 0xFFFFFF),
               unsigned(im.pixel(150, 0) & 0xFFFFFF),
               unsigned(im.pixel(1, 1) & 0xFFFFFF));
    }
    // 打印关键调色板角色
    const QPalette &cp = container.palette();
    printf("palette WindowText=%08X Base=%08X Window=%08X Button=%08X\n",
           unsigned(cp.color(QPalette::WindowText).rgba()),
           unsigned(cp.color(QPalette::Base).rgba()),
           unsigned(cp.color(QPalette::Window).rgba()),
           unsigned(cp.color(QPalette::Button).rgba()));
    DPalette dp = DPaletteHelper::instance()->palette(&hl20);
    printf("dpalette FrameBorder=%08X ObviousBackground=%08X WindowText=%08X\n",
           unsigned(dp.frameBorder().color().rgba()),
           unsigned(dp.color(DPalette::ObviousBackground).rgba()),
           unsigned(dp.color(DPalette::WindowText).rgba()));
    printf("hl foregroundRole=%d\n", int(hl20.foregroundRole()));
    return 0;
}
