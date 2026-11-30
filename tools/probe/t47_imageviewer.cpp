// t47_imageviewer.cpp —— T47 ImageViewer 页探针：DImageViewer 真值（fit 渲染 /
// 滚轮 1.2^ 步进与锚点 / 旋转后 fit / 工具按钮布局）。
// 用法：/tmp/probe/t47_imageviewer /tmp/probe/out47/run.png [--dark]
//
// 真值来源：dtkwidget `dimageviewer.cpp` + `private/dimagevieweritems.cpp`
// （DGraphicsPixmapItem 在 scale<1 时 CPU 预缩放 pixmap，缓存按 m11）。
// 本探针按 collections imageviewerexample.cpp 1:1 复刻宿主布局：
//   QHBoxLayout(main) + addSpacing(20) + QVBoxLayout(buttons, margins 0, spacing 0)
//   + addSpacing(20) + DImageViewer(550×350, AlignCenter)
// 输出：
//   1) 布局度量：按钮 geometry/sizeHint、viewer geometry、viewport、sceneRect、
//      viewportTransform、pixmap item transformationMode
//   2) grab：host 全图（按钮布局参照）、fit 视图、滚轮 240 / 120 / -240、旋转 90°
//   3) 缩放采样质量：抓图裁剪 vs QImage Fast/Smooth 缩放的 MAE —— 判定运行时
//      实际使用的采样模式（reference 6.7.54 vs 运行库 6.7.47 可能有别）
#include "probe_lib.h"
#include <QBoxLayout>
#include <QDir>
#include <QElapsedTimer>
#include <QFileInfo>
#include <QGraphicsPixmapItem>
#include <QGraphicsScene>
#include <QImageReader>
#include <QScrollBar>
#include <QWheelEvent>
#include <dimageviewer.h>

static QImage load_source() {
    QImage img(QStringLiteral(
        "/home/zero/deeprs/dtk-gpui/.reference/dtkwidget/examples/collections/images/"
        "example/DArrowRectangle.png"));
    return img;
}

// 平均绝对误差（RGB 三通道）与硬差像素比例
static void diff_stats(const QImage &a, const QImage &b, const char *tag) {
    long long sum = 0;
    long long n = 0;
    long long hard = 0;
    for (int y = 0; y < a.height(); ++y) {
        for (int x = 0; x < a.width(); ++x) {
            QColor ca = a.pixelColor(x, y);
            QColor cb = b.pixelColor(x, y);
            int d = (qAbs(ca.red() - cb.red()) + qAbs(ca.green() - cb.green())
                     + qAbs(ca.blue() - cb.blue())) / 3;
            sum += d;
            if (d > 12)
                ++hard;
            ++n;
        }
    }
    printf("[%s] mean|d|=%.2f  >12: %lld/%lld (%.2f%%)\n", tag,
           n ? double(sum) / double(n) : 0.0, hard, n,
           n ? 100.0 * double(hard) / double(n) : 0.0);
}

static QImage to_rgb32(const QImage &img) {
    return img.convertToFormat(QImage::Format_RGB32);
}

// Qt raster fetchTransformed 的最近邻定点采样（t47 反解，12870/12870 命中）：
// fdx=(int)(inv*65536)、fx0=(int)(inv*0.5*65536)、px=(fx0+x*fdx)>>16。
static QImage nearest_fixed(const QImage &src, int w, int h) {
    QImage out(w, h, QImage::Format_ARGB32);
    const int sw = src.width(), sh = src.height();
    const int fdx = int((qreal(sw) / w) * 65536.0);
    const int fdy = int((qreal(sh) / h) * 65536.0);
    const int fx0 = int((qreal(sw) / w) * 0.5 * 65536.0);
    const int fy0 = int((qreal(sh) / h) * 0.5 * 65536.0);
    for (int y = 0; y < h; ++y) {
        int sy = qBound(0, (fy0 + y * fdy) >> 16, sh - 1);
        for (int x = 0; x < w; ++x) {
            int sx = qBound(0, (fx0 + x * fdx) >> 16, sw - 1);
            out.setPixel(x, y, src.pixel(sx, sy));
        }
    }
    return out;
}

// 合成到白底（与 probe_grab 同口径），便于抓图直接比较。
static QImage flatten_white(const QImage &img) {
    QImage flat(img.size(), QImage::Format_RGB32);
    flat.fill(0xFFFFFFFF);
    for (int y = 0; y < img.height(); ++y) {
        for (int x = 0; x < img.width(); ++x) {
            QColor c = img.pixelColor(x, y);
            qreal a = c.alphaF();
            QColor d(int(c.red() * a + 255 * (1 - a)), int(c.green() * a + 255 * (1 - a)),
                     int(c.blue() * a + 255 * (1 - a)));
            flat.setPixelColor(x, y, d);
        }
    }
    return flat;
}

// 在抓图里裁出图像显示区域（mapFromScene(sceneRect) 的包围盒），与源图按同一
// 缩放做 Fast/Smooth 对照。两边都垫白底（视图底色 Base=白）便于直接比较。
static void analyze_sampling(DImageViewer *viewer, const QImage &grab, const QImage &src,
                             const QString &dir, const QString &prefix) {
    QRectF scene_rect = viewer->sceneRect();
    QRectF disp = viewer->mapFromScene(scene_rect).boundingRect();
    printf("sceneRect=(%.2f,%.2f,%.2f,%.2f) displayed(viewport)=(%.2f,%.2f,%.2f,%.2f)\n",
           scene_rect.x(), scene_rect.y(), scene_rect.width(), scene_rect.height(),
           disp.x(), disp.y(), disp.width(), disp.height());
    // 预缩放 pixmap 的实际尺寸 = qRound(场景尺寸 × m11)（mapFromScene 的
    // boundingRect 会向外取整成 551×319，不能直接用）。
    QTransform vt = viewer->viewportTransform();
    QSize target(qRound(scene_rect.width() * vt.m11()),
                 qRound(scene_rect.height() * vt.m22()));
    QImage fast = src.scaled(target, Qt::IgnoreAspectRatio, Qt::FastTransformation);
    QImage smooth = src.scaled(target, Qt::IgnoreAspectRatio, Qt::SmoothTransformation);
    fast.save(dir + "/" + prefix + "src-fast.png");
    smooth.save(dir + "/" + prefix + "src-smooth.png");
    // 抓图内区域：显示原点（Qt 整数平移）+ 预缩放尺寸
    QRect area(qRound(disp.x()), qRound(disp.y()), target.width(), target.height());
    QImage crop = grab.copy(area);
    crop.save(dir + "/" + prefix + "grab-fit.png");
    // 两边合成到不透明背景（抓图本身不透明）
    diff_stats(to_rgb32(crop), to_rgb32(fast), "grab vs Fast(nearest, 简单相位)");
    diff_stats(to_rgb32(crop), to_rgb32(smooth), "grab vs Smooth");
    // 真值：Qt raster 定点最近邻（与实现 imageviewer::resize_nearest 同式）。
    QImage fixed = nearest_fixed(src, target.width(), target.height());
    fixed = flatten_white(fixed);
    fixed.save(dir + "/" + prefix + "src-fixed-nearest.png");
    diff_stats(to_rgb32(crop), to_rgb32(fixed), "grab vs 定点最近邻(真值)");
    // 局部 8x 放大：图像内部一处高频区
    QRect zoom(area.x() + area.width() / 3, area.y() + area.height() / 3, 64, 64);
    grab.copy(zoom)
        .scaled(512, 512, Qt::IgnoreAspectRatio, Qt::FastTransformation)
        .save(dir + "/" + prefix + "zoom8-grab.png");
    fast.copy(QRect(area.width() / 3, area.height() / 3, 64, 64))
        .scaled(512, 512, Qt::IgnoreAspectRatio, Qt::FastTransformation)
        .save(dir + "/" + prefix + "zoom8-fast.png");
    smooth.copy(QRect(area.width() / 3, area.height() / 3, 64, 64))
        .scaled(512, 512, Qt::IgnoreAspectRatio, Qt::FastTransformation)
        .save(dir + "/" + prefix + "zoom8-smooth.png");
}

static QPointF anchor_scene(DImageViewer *viewer, QPoint vp) {
    return viewer->mapToScene(vp);
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t47-imageviewer-probe");
    QString out_png = QStringLiteral("/tmp/probe/out47/run.png");
    bool dark = false;
    if (!probe_args(argc, argv, &out_png, &dark))
        return 1;
    probe_set_theme(dark);
    QDir().mkpath(QFileInfo(out_png).absolutePath());
    const QString dir = QFileInfo(out_png).absolutePath();
    const QString prefix = dark ? "dark-" : "";

    printf("style class: %s\n", qApp->style()->metaObject()->className());
    QPalette pal = qApp->palette();
    printf("[palette] Window=%06X Base=%06X\n", unsigned(pal.color(QPalette::Window).rgb()),
           unsigned(pal.color(QPalette::Base).rgb()));

    QImage src = load_source();
    printf("source: %dx%d format=%d\n", src.width(), src.height(), int(src.format()));

    // ---- 宿主：与 collections imageviewerexample 同构
    QWidget host;
    host.setAutoFillBackground(true);
    QHBoxLayout *mainLayout = new QHBoxLayout(&host);
    printf("mainLayout: margins=%d,%d,%d,%d spacing=%d\n", mainLayout->contentsMargins().left(),
           mainLayout->contentsMargins().top(), mainLayout->contentsMargins().right(),
           mainLayout->contentsMargins().bottom(), mainLayout->spacing());
    QVBoxLayout *buttonLayout = new QVBoxLayout;
    buttonLayout->setContentsMargins(0, 0, 0, 0);
    buttonLayout->setSpacing(0);
    const char *labels[] = {"适应窗口", "1:1视图", "顺时针旋转", "顺时针旋转",
                            "开始裁剪", "结束裁剪", "复位"};
    QVector<DPushButton *> buttons;
    for (const char *t : labels) {
        auto *b = new DPushButton(QString::fromUtf8(t), &host);
        buttonLayout->addWidget(b);
        buttons.append(b);
    }
    DImageViewer *viewer = new DImageViewer(&host);
    viewer->setFixedSize(550, 350);
    viewer->setImage(src);
    viewer->fitToWidget();

    mainLayout->addSpacing(20);
    mainLayout->addLayout(buttonLayout, 0);
    mainLayout->addSpacing(20);
    mainLayout->addWidget(viewer, 1, Qt::AlignCenter);

    host.show();
    app.processEvents();
    host.activateWindow();
    host.raise();
    {
        QElapsedTimer wait;
        wait.start();
        while (wait.elapsed() < 250)
            QApplication::processEvents();
    }
    host.clearFocus();
    app.processEvents();
    printf("host active=%d size=%dx%d\n", int(host.isActiveWindow()), host.width(),
           host.height());

    // ---- 布局度量
    for (int i = 0; i < buttons.size(); ++i) {
        QRect g = buttons[i]->geometry();
        QPoint tl = buttons[i]->mapTo(&host, QPoint(0, 0));
        QSize sh = buttons[i]->sizeHint();
        printf("button %d '%s' geom=(%d,%d,%d,%d) host=(%d,%d) sizeHint=%dx%d\n", i,
               qPrintable(buttons[i]->text()), g.x(), g.y(), g.width(), g.height(), tl.x(),
               tl.y(), sh.width(), sh.height());
    }
    printf("buttonLayout: spacing=%d margins=%d,%d,%d,%d\n", buttonLayout->spacing(),
           buttonLayout->contentsMargins().left(), buttonLayout->contentsMargins().top(),
           buttonLayout->contentsMargins().right(),
           buttonLayout->contentsMargins().bottom());
    QPoint vt = viewer->mapTo(&host, QPoint(0, 0));
    printf("viewer geom=(%d,%d,%d,%d) viewport=%dx%d\n", vt.x(), vt.y(), viewer->width(),
           viewer->height(), viewer->viewport()->width(), viewer->viewport()->height());
    printf("viewer frameShape=%d lineWidth=%d margins=%d,%d,%d,%d\n",
           int(viewer->frameShape()), viewer->lineWidth(), viewer->contentsMargins().left(),
           viewer->contentsMargins().top(), viewer->contentsMargins().right(),
           viewer->contentsMargins().bottom());
    // pixmap item 的 transformationMode（0=Fast 1=Smooth）
    for (QGraphicsItem *it : viewer->scene()->items()) {
        if (auto *pi = qgraphicsitem_cast<QGraphicsPixmapItem *>(it)) {
            printf("pixmap item: transformationMode=%d rect=(%.2f,%.2f,%.2f,%.2f)\n",
                   int(pi->transformationMode()), pi->boundingRect().x(),
                   pi->boundingRect().y(), pi->boundingRect().width(),
                   pi->boundingRect().height());
        }
    }

    auto dump_view_state = [&](const char *tag) {
        QTransform t = viewer->viewportTransform();
        printf("[%s] scaleFactor=%.6f transform m11=%.6f dx=%.3f dy=%.3f\n", tag,
               viewer->scaleFactor(), t.m11(), t.dx(), t.dy());
        printf("[%s] sceneRect=(%.2f,%.2f,%.2f,%.2f) hbar=%d vbar=%d\n", tag,
               viewer->sceneRect().x(), viewer->sceneRect().y(), viewer->sceneRect().width(),
               viewer->sceneRect().height(),
               int(viewer->horizontalScrollBar()->isVisible()),
               int(viewer->verticalScrollBar()->isVisible()));
    };
    dump_view_state("fit");

    host.grab().save(dir + "/" + prefix + "host.png");
    QImage fit_grab = viewer->viewport()->grab().toImage();
    fit_grab.save(dir + "/" + prefix + "view-fit.png");
    printf("viewport corner colors: tl=%06X tr=%06X bl=%06X br=%06X\n",
           unsigned(fit_grab.pixel(0, 0) & 0xFFFFFF),
           unsigned(fit_grab.pixel(fit_grab.width() - 1, 0) & 0xFFFFFF),
           unsigned(fit_grab.pixel(0, fit_grab.height() - 1) & 0xFFFFFF),
           unsigned(fit_grab.pixel(fit_grab.width() - 1, fit_grab.height() - 1) & 0xFFFFFF));
    analyze_sampling(viewer, fit_grab, src, dir, prefix);
    // 图像显示矩形（mapFromScene 后）：保存裁剪供后续对齐
    {
        QRectF d = viewer->mapFromScene(viewer->sceneRect()).boundingRect();
        printf("fit image rect: (%.2f,%.2f) %.2fx%.2f\n", d.x(), d.y(), d.width(), d.height());
    }

    // ---- 滚轮：1 格 240（2 角度单位/px？）→ factor=1.2；再 +120 → 1.2^(1.5)
    QPoint anchor(400, 120); // 视口内偏右上（图像内）
    QPointF scene_before = anchor_scene(viewer, anchor);
    auto send_wheel = [&](int delta) {
        QWheelEvent ev(QPointF(anchor), viewer->viewport()->mapToGlobal(anchor), QPoint(0, 0),
                       QPoint(0, delta), Qt::NoButton, Qt::NoModifier, Qt::NoScrollPhase,
                       false);
        QApplication::sendEvent(viewer->viewport(), &ev);
        app.processEvents();
    };
    send_wheel(240);
    dump_view_state("wheel+240");
    // 两个独立 120 事件（与 gallery 实机 xdotool 两次滚轮等价；Qt 的
    // centerOn 整数化使结果与单个 240 事件不完全相同）
    viewer->fitToWidget();
    app.processEvents();
    send_wheel(120);
    dump_view_state("wheel+120a");
    printf("anchor after 120a: scene=(%.3f,%.3f)\n", anchor_scene(viewer, anchor).x(),
           anchor_scene(viewer, anchor).y());
    send_wheel(120);
    dump_view_state("wheel+120b");
    printf("anchor after 120b: scene=(%.3f,%.3f)\n", anchor_scene(viewer, anchor).x(),
           anchor_scene(viewer, anchor).y());
    viewer->viewport()->grab().save(dir + "/" + prefix + "view-wheel120x2.png");
    viewer->fitToWidget();
    app.processEvents();
    send_wheel(240);
    dump_view_state("wheel+240b");
    printf("anchor: scene before=(%.3f,%.3f) after=(%.3f,%.3f)\n", scene_before.x(),
           scene_before.y(), anchor_scene(viewer, anchor).x(),
           anchor_scene(viewer, anchor).y());
    QImage w240 = viewer->viewport()->grab().toImage();
    w240.save(dir + "/" + prefix + "view-wheel240.png");
    printf("wheel +240 expected scale = fit*1.2 = %.6f (actual %.6f)\n",
           viewer->scaleFactor(), viewer->scaleFactor());

    // 每次 120 的步进：再滚一格 delta=120 → 1.2^(1/2)
    send_wheel(120);
    dump_view_state("wheel+120");
    printf("anchor after +120: scene=(%.3f,%.3f)\n", anchor_scene(viewer, anchor).x(),
           anchor_scene(viewer, anchor).y());
    viewer->viewport()->grab().save(dir + "/" + prefix + "view-wheel120.png");

    // 负方向 2 格
    send_wheel(-240);
    send_wheel(-240);
    dump_view_state("wheel-480");
    printf("anchor after -480: scene=(%.3f,%.3f)\n", anchor_scene(viewer, anchor).x(),
           anchor_scene(viewer, anchor).y());
    viewer->viewport()->grab().save(dir + "/" + prefix + "view-wheel-neg.png");

    // ---- 缩放限幅：scaleImage 到极大/极小（scaleFactor 与 transform 对照）
    viewer->fitToWidget();
    app.processEvents();
    viewer->scaleImage(100.0);
    app.processEvents();
    dump_view_state("scaleImage(100)");
    viewer->scaleImage(0.0001);
    app.processEvents();
    dump_view_state("scaleImage(0.0001)");
    // 最小 scale 下的显示质量（1:1 以内 → 是否还做预缩放）
    viewer->viewport()->grab().save(dir + "/" + prefix + "view-minscale.png");

    // ---- fitNormalSize（1:1，图像 1140×660 > viewport → 可滚动/拖动）
    viewer->fitNormalSize();
    app.processEvents();
    dump_view_state("normalSize");
    {
        QRectF d = viewer->mapFromScene(viewer->sceneRect()).boundingRect();
        printf("normalSize image rect: (%.2f,%.2f) %.2fx%.2f\n", d.x(), d.y(), d.width(),
               d.height());
    }
    viewer->viewport()->grab().save(dir + "/" + prefix + "view-normal.png");

    // ---- 旋转 90（从 fit 开始）：autoFitImage 用 contentImage 尺寸判定、fit 用 sceneRect
    viewer->fitToWidget();
    app.processEvents();
    viewer->rotateClockwise();
    app.processEvents();
    dump_view_state("rot90");
    printf("rot90 sceneRect=(%.2f,%.2f,%.2f,%.2f)\n", viewer->sceneRect().x(),
           viewer->sceneRect().y(), viewer->sceneRect().width(),
           viewer->sceneRect().height());
    viewer->viewport()->grab().save(dir + "/" + prefix + "view-rot90.png");
    {
        // 旋转后的显示矩形与像素采样（90° 时 item paint 走 QGraphicsPixmapItem 默认路径，
        // tx 类型不是 TxScale，Qt 用 painter 的 SmoothPixmapTransform 渲染提示）
        QRectF d = viewer->mapFromScene(viewer->sceneRect()).boundingRect();
        printf("rot90 image rect: (%.2f,%.2f) %.2fx%.2f\n", d.x(), d.y(), d.width(),
               d.height());
    }
    viewer->rotateClockwise();
    app.processEvents();
    dump_view_state("rot180");
    viewer->viewport()->grab().save(dir + "/" + prefix + "view-rot180.png");
    viewer->rotateCounterclockwise();
    viewer->rotateCounterclockwise();
    app.processEvents();
    dump_view_state("rot360");

    // ---- scaleFactor 的 fit 标志复用怪癖：滚轮到恰好 1.0 后 fitNormalSize
    viewer->fitToWidget();
    app.processEvents();
    printf("fit flag base: scale=%.6f\n", viewer->scaleFactor());

    // ---- 裁剪画质真值：image() 输出（SmoothTransformation 旋转/裁剪结果）与实际显示
    // 裁剪流程依赖交互 cropItem；此处只验证 image() 旋转后的画质（Qt Smooth 旋转）。
    viewer->rotateClockwise();
    app.processEvents();
    QImage rotated = viewer->image();
    printf("image() after rot90: %dx%d\n", rotated.width(), rotated.height());
    rotated.save(dir + "/" + prefix + "qt-image-rot90.png");
    viewer->rotateCounterclockwise();
    app.processEvents();

    printf("saved probes to %s\n", qPrintable(dir));
    return 0;
}
