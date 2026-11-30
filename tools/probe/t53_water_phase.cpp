// t53_water_phase.cpp —— DWaterProgress 初始相位 quirk 判定：
// frontXOffset 在构造时 = q->width()（默认 640），首个 timeout 先减再 clamp，
// 所以第 1 tick 后 front = canvasWidth（不是 canvasWidth − step）。
// 用法：/tmp/probe/t53_water_phase /tmp/probe/out53phase
#include "probe_lib.h"

#include <QDir>
#include <QElapsedTimer>
#include <QPainter>
#include <QThread>
#include <QTimer>

#include <dwaterprogress.h>

DWIDGET_USE_NAMESPACE

static int g_bg = 248;

static void run_ticks(DWaterProgress *w, int ticks) {
    QTimer *timer = w->findChild<QTimer *>();
    int count = 0;
    QObject::connect(timer, &QTimer::timeout, [&count] { ++count; });
    w->start();
    QElapsedTimer et;
    et.start();
    while (count < ticks && et.elapsed() < 60000) {
        QCoreApplication::processEvents(QEventLoop::AllEvents, 5);
        QThread::msleep(1);
    }
    w->stop();
}

static void save_over(QWidget *w, const QString &png) {
    QImage img = w->grab().toImage();
    QImage flat(img.size(), QImage::Format_RGB32);
    for (int y = 0; y < img.height(); ++y) {
        for (int x = 0; x < img.width(); ++x) {
            QColor c = img.pixelColor(x, y);
            qreal a = c.alphaF();
            flat.setPixelColor(x, y, QColor(int(c.red() * a + g_bg * (1 - a)),
                                            int(c.green() * a + g_bg * (1 - a)),
                                            int(c.blue() * a + g_bg * (1 - a))));
        }
    }
    flat.save(png);
}

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    QString out;
    bool dark = false;
    if (!probe_args(argc, argv, &out, &dark))
        return 2;
    probe_set_theme(dark);
    g_bg = dark ? 37 : 248;
    QDir().mkpath(out);
    // 先看构造态宽度（frontXOffset 初值）与 resize 后的宽度。
    auto *probe = new DWaterProgress;
    printf("constructed width=%d height=%d\n", probe->width(), probe->height());
    probe->setFixedSize(150, 150);
    printf("after setFixedSize width=%d\n", probe->width());
    delete probe;
    for (int ticks : {1, 2, 3, 5, 10}) {
        auto *w = new DWaterProgress;
        w->setFixedSize(150, 150);
        w->setValue(60);
        run_ticks(w, ticks);
        const QString png = out + QString("/water-150-t%1.png").arg(ticks);
        save_over(w, png);
        printf("saved %s (ticks=%d)\n", png.toLocal8Bit().constData(), ticks);
        delete w;
    }
    return 0;
}
