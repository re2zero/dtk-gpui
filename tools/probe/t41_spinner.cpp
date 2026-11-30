// t41_spinner.cpp —— T41 Spinner 页真值探针（dtk6widget）。
//
// 取真值：
// ① DSpinner 16/32/48：真实 timer 驱动（30ms/14°），连续抓多帧（相位由帧图像反推）
//    + stop() 后抓冻结帧（几何/alpha/AA 分析）。
// ② DIndeterminateProgressbar 300×35（slider 150 宽、200px/s）：停 timer/animation 后
//    手动摆 slider/spot 到确定位置再 grab（槽/滑块/描边/光斑三停靠渐变真值）。
// 运行：DISPLAY=:0 /tmp/probe/t41_spinner /tmp/probe/out41 [--dark]
#include <QDir>
#include <QElapsedTimer>
#include <QTimer>
#include <QPropertyAnimation>
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <dindeterminateprogressbar.h>

#include <vector>

#include "probe_lib.h"

static void pump(int ms) {
    QElapsedTimer t;
    t.start();
    while (t.elapsed() < ms)
        QApplication::processEvents();
}

static void child_grab(QWidget *w, const QString &png) {
    QPixmap pm = w->grab();
    QImage img = pm.toImage();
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
    flat.save(png);
    printf("saved %s %dx%d\n", png.toLocal8Bit().constData(), flat.width(), flat.height());
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t41-spinner-probe");
    QString dir = QStringLiteral("/tmp/probe/out41");
    bool dark = false;
    if (argc >= 2)
        dir = QString::fromLocal8Bit(argv[1]);
    for (int i = 2; i < argc; ++i)
        if (strcmp(argv[i], "--dark") == 0)
            dark = true;
    probe_set_theme(dark);
    QDir().mkpath(dir);
    const char *theme = dark ? "dark" : "light";
    app.processEvents();

    printf("[%s] style=%s animations=%d dtk_disable_animation_progressbar=%d\n", theme,
           app.style()->objectName().toLocal8Bit().constData(),
           int(DGuiApplicationHelper::testAttribute(DGuiApplicationHelper::HasAnimations)),
           int(qEnvironmentVariableIsSet("DTK_DISABLE_ANIMATION_PROGRESSBAR")));
    QPalette pa = app.palette();
    printf("[%s] highlight=%s window=%s base=%s\n", theme,
           pa.color(QPalette::Highlight).name(QColor::HexArgb).toLocal8Bit().constData(),
           pa.color(QPalette::Window).name(QColor::HexArgb).toLocal8Bit().constData(),
           pa.color(QPalette::Base).name(QColor::HexArgb).toLocal8Bit().constData());

    // host 在控件之前声明（T40 析构顺序坑）。
    QWidget host;
    QVBoxLayout lay(&host);
    lay.setContentsMargins(20, 20, 20, 20);
    lay.setSpacing(20);

    // ---- DSpinner 16/32/48 ----
    DSpinner s16, s32, s48;
    s16.setFixedSize(16, 16);
    s32.setFixedSize(32, 32);
    s48.setFixedSize(48, 48);
    QHBoxLayout *row = new QHBoxLayout;
    row->setSpacing(30);
    row->addWidget(&s16);
    row->addWidget(&s32);
    row->addWidget(&s48);
    row->addStretch(1);
    lay.addLayout(row);

    // ---- DIndeterminateProgressbar 300×35 ----
    DIndeterminateProgressbar ind;
    ind.setFixedSize(300, 35);
    lay.addWidget(&ind, 0, Qt::AlignLeft);

    host.resize(460, 200);
    host.show();
    pump(350);
    host.activateWindow();
    host.raise();
    pump(250);
    host.clearFocus();
    QApplication::processEvents();

    // ===== Spinner =====
    // 几何真值打印（与 dspinner.cpp 相同算式）。
    struct SItem { const char *name; DSpinner *w; };
    std::vector<SItem> spinners = {{"spin16", &s16}, {"spin32", &s32}, {"spin48", &s48}};
    for (auto &it : spinners) {
        double radius = qMin(it.w->width(), it.w->height()) / 2.0;
        double indicatorRadius = radius / 2 / 2 * 1.1;
        printf("[%s] %s geom=%dx%d radius=%.3f indicatorRadius=%.4f orbit=%.4f "
               "center=(%.2f,%.2f) cycle_ms=%.3f\n",
               theme, it.name, it.w->width(), it.w->height(), radius, indicatorRadius,
               radius - indicatorRadius, it.w->width() / 2.0, it.w->height() / 2.0,
               30.0 * 360.0 / 14.0);
    }
    for (auto &it : spinners)
        it.w->start();
    // 连续帧：每帧间隔约 30ms（相位从图像反推；帧间步进 14°）。
    for (int f = 0; f < 10; ++f) {
        pump(30);
        for (auto &it : spinners) {
            child_grab(it.w, QString("%1/%2-%3-f%4.png").arg(dir, it.name, theme).arg(f));
        }
    }
    for (auto &it : spinners) {
        it.w->stop();
        pump(20);
        child_grab(it.w, QString("%1/%2-%3-frozen.png").arg(dir, it.name, theme));
    }

    // ===== DIndeterminateProgressbar =====
    QList<QWidget *> kids = ind.findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly);
    QWidget *slider = nullptr;
    QWidget *spot = nullptr;
    for (QWidget *k : kids) {
        printf("[%s] child %s geom=(%d,%d,%d,%d) visible=%d\n", theme,
               k->metaObject()->className(), k->x(), k->y(), k->width(), k->height(),
               int(k->isVisible()));
        if (k->width() == 150)
            slider = k;
        else if (k->width() == 200)
            spot = k;
    }
    QList<QTimer *> timers = ind.findChildren<QTimer *>();
    QList<QPropertyAnimation *> anims = ind.findChildren<QPropertyAnimation *>();
    printf("[%s] ind timers=%d animations=%d slider=%p spot=%p\n", theme, int(timers.count()),
           int(anims.count()), (void *)slider, (void *)spot);
    for (QTimer *t : timers)
        t->stop();
    for (QPropertyAnimation *a : anims)
        a->stop();

    if (slider && spot) {
        printf("[%s] ind running-geom slider=(%d,%d,%d,%d) spot=(%d,%d,%d,%d)\n", theme,
               slider->x(), slider->y(), slider->width(), slider->height(), spot->x(),
               spot->y(), spot->width(), spot->height());
        struct Combo { int sx, px; };
        // slider 0/75/150 × spot -200/-100/0/50/100/150（t 反推：x=-200+499t²）
        std::vector<Combo> combos = {
            {0, -200},  {0, -100}, {0, -50},  {0, 0},    {75, -100}, {75, -50}, {75, 0},
            {75, 50},   {75, 100}, {75, 150}, {150, 0},  {150, 50}, {150, 100}, {150, 150},
            {150, 199},
        };
        for (auto &c : combos) {
            slider->move(c.sx, 0);
            spot->move(c.px, 0);
            QApplication::processEvents();
            child_grab(&ind, QString("%1/ind-%2-s%3-p%4.png")
                                 .arg(dir, theme).arg(c.sx).arg(c.px));
        }
        // 恢复动画态，确认 spot 真实存在（相位随机，仅做存在性检查）。
        for (QPropertyAnimation *a : anims)
            a->start();
        for (QTimer *t : timers)
            t->start();
        pump(120);
        child_grab(&ind, QString("%1/ind-%2-running.png").arg(dir, theme));
    }
    return 0;
}
