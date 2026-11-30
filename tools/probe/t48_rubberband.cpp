// t48_rubberband.cpp —— QRubberBand 描边真值（T48 复核 T31 的 0.30α vs 0.28α+余晖）。
// 用法：/tmp/probe/t48_rubberband /tmp/probe/out48/rubber.png [--dark] [--thin]
// 关键设计：容器背景 = gallery 页背景（light F8F8F8 / dark 252525），
// 橡皮筋几何用 collections rubberbandexample.cpp 的**两点构造**
// QRect(QPoint(100,80), QPoint(399,229)).normalized()（= w300/h150 含端点），
// 与 gallery rubberband_rect(跨度, 不 +1) + 描边画在 x..x+w 的映射 1:1 对齐：
// Qt 应在列 100/399、行 80/229 各画一条 1px 描边。
// --thin：追加 w=1（QRect(200,300)->(200,360)）与 1×1（QRect(300,300)->(300,300)）
// 退化矩形，验证 PE_Frame 在重合边上是否双重绘制（α 叠加）。
#include "probe_lib.h"

#include <QColor>
#include <QElapsedTimer>
#include <QPoint>
#include <QRubberBand>
#include <QRect>

// 逐像素 dump：沿 x（y 固定）或沿 y（x 固定）打印一段 RGBA。
static void dump_x(const QImage &img, int y, int x0, int x1, const char *tag) {
    printf("%s (y=%d, x=%d..%d):\n", tag, y, x0, x1);
    for (int x = x0; x <= x1; ++x) {
        QColor c = img.pixelColor(x, y);
        printf("  x=%d: %d,%d,%d,%d\n", x, c.red(), c.green(), c.blue(), c.alpha());
    }
}
static void dump_y(const QImage &img, int x, int y0, int y1, const char *tag) {
    printf("%s (x=%d, y=%d..%d):\n", tag, x, y0, y1);
    for (int y = y0; y <= y1; ++y) {
        QColor c = img.pixelColor(x, y);
        printf("  y=%d: %d,%d,%d,%d\n", y, c.red(), c.green(), c.blue(), c.alpha());
    }
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t48-rubberband");
    QString out = QStringLiteral("/tmp/probe/out48/rubber.png");
    bool dark = false;
    if (!probe_args(argc, argv, &out, &dark))
        return 1;
    bool thin = false;
    for (int i = 2; i < argc; ++i)
        if (QString::fromLocal8Bit(argv[i]) == QLatin1String("--thin"))
            thin = true;
    probe_set_theme(dark);

    QWidget c;
    c.setAutoFillBackground(true);
    c.resize(1000, 700);
    QPalette pal = c.palette();
    pal.setColor(QPalette::Window, dark ? QColor(0x25, 0x25, 0x25) : QColor(0xF8, 0xF8, 0xF8));
    c.setPalette(pal);

    // 主矩形：与 gallery 拖拽映射同源的两点构造（300×150 含右下端点）。
    QRubberBand *rb = new QRubberBand(QRubberBand::Rectangle, &c);
    rb->setGeometry(QRect(QPoint(100, 80), QPoint(399, 229)).normalized());
    rb->show();

    if (thin) {
        // w=1：两条竖边重合在同一列 → 若 PE_Frame 双重绘制，α ≈ 1-(1-a)^2。
        QRubberBand *t1 = new QRubberBand(QRubberBand::Rectangle, &c);
        t1->setGeometry(QRect(QPoint(200, 300), QPoint(200, 360)).normalized());
        t1->show();
        // 1×1：四边全重合在一个像素。
        QRubberBand *t2 = new QRubberBand(QRubberBand::Rectangle, &c);
        t2->setGeometry(QRect(QPoint(300, 300), QPoint(300, 300)).normalized());
        t2->show();
    }

    c.show();
    c.activateWindow();
    c.raise();
    QElapsedTimer t;
    t.start();
    while (t.elapsed() < 300)
        QApplication::processEvents();

    QImage img = c.grab().toImage();
    probe_grab(&c, out, 1000, 700);

    // 主矩形四边（几何：列 100/399、行 80/229）+ 角点邻域。
    dump_x(img, 155, 96, 106, "LEFT edge");
    dump_x(img, 155, 394, 404, "RIGHT edge");
    dump_y(img, 250, 76, 86, "TOP edge");
    dump_y(img, 250, 224, 234, "BOTTOM edge");
    // 左上角块：看角点像素与两侧线的关系。
    printf("CORNER (rows 78..84, cols 98..104):\n");
    for (int y = 78; y <= 84; ++y) {
        printf("  y=%d:", y);
        for (int x = 98; x <= 104; ++x) {
            QColor cc = img.pixelColor(x, y);
            printf(" %d", cc.red());
        }
        printf("\n");
    }
    if (thin) {
        dump_x(img, 330, 197, 204, "THIN w=1 (expect col 200)");
        dump_x(img, 300, 297, 304, "THIN 1x1 (expect col 300)");
    }
    // 样式信息：rubberBand 用的 PE_Frame 是否被 DStyle 特殊化
    printf("style=%s\n", rb->style()->name());
    return 0;
}
