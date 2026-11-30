// t60_lines.cpp —— 单线 AA 标定：Qt 用 QLCDNumber 的同一套笔/变换画独立的 45° 斜线，
// 与 gpui 的 1px stroke、以及「理想 1px 方帽线」面积模型对比，定位斜边 AA 差异来源。
//
// 画法：QWidget 82×64，白底，QPainter 开 Antialiasing，translate(0.5,0.5)，
// QPen(QColor) 默认（width 0 cosmetic、SquareCap、BevelJoin），drawLine。
//   L0: (12,7)-(17,12)  E6
//   L1: (12,6)-(17,11)  E3
//   L2: (12,32)-(17,30) E6（26.57° 缓斜线）
//   L3: (12,32)-(17,35.5) 非整数端点
// 一次画一条、单独 grab，输出 <out>-lN.png。

#include "probe_lib.h"

#include <QPainter>
#include <QPen>

class LineWidget : public QWidget {
public:
    int which = 0;
    QColor color;
    QPointF a, b;
    LineWidget(QWidget *parent = nullptr) : QWidget(parent) {}
    void paintEvent(QPaintEvent *) override {
        QPainter p(this);
        p.setRenderHint(QPainter::Antialiasing, true);
        p.fillRect(rect(), Qt::white);
        p.translate(0.5, 0.5);
        QPen pen(color);
        p.setPen(pen);
        p.drawLine(a, b);
    }
};

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    QString out;
    bool dark = false;
    if (!probe_args(argc, argv, &out, &dark))
        return 1;
    probe_set_theme(dark);

    struct Case { QPointF a, b; QColor c; };
    const Case cases[] = {
        {{12, 7}, {17, 12}, QColor(230, 230, 230)},
        {{12, 6}, {17, 11}, QColor(227, 227, 227)},
        {{12, 32}, {17, 30}, QColor(230, 230, 230)},
        {{12, 32}, {17, 35.5}, QColor(227, 227, 227)},
    };
    for (int i = 0; i < 4; ++i) {
        LineWidget w;
        w.color = cases[i].c;
        w.a = cases[i].a;
        w.b = cases[i].b;
        w.resize(82, 64);
        QPixmap pm = w.grab();
        QString path = out;
        path.replace(QStringLiteral(".png"), QStringLiteral("-l%1.png").arg(i));
        pm.save(path);
        printf("saved %s\n", path.toLocal8Bit().constData());
    }
    return 0;
}
