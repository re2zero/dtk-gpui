// t53_arc_cap.cpp —— 判定 QPainter::drawArc 的笔帽形状（DCircleProgress 两段弧
// 在共享端点处的重叠暗带宽度）。用法：/tmp/probe/t53_arc_cap /tmp/probe/out53cap
#include <QApplication>
#include <QImage>
#include <QPainter>
#include <QPen>
#include <QDebug>
#include <QDir>
#include <cstdio>

static void draw(const char *name, Qt::PenCapStyle cap) {
    QImage img(120, 120, QImage::Format_RGB32);
    img.fill(QColor(248, 248, 248));
    QPainter p(&img);
    p.setRenderHint(QPainter::Antialiasing);
    QPen pen(QColor("#1F6EE7"));
    pen.setWidth(6);
    pen.setCapStyle(cap);
    p.setPen(pen);
    QRect r(5, 5, 105, 105);
    // chunk：90° 起顺时针 144°；background：90° 起逆时针 216°（与 DCircleProgress 同）。
    p.drawArc(r, 90 * 16, -144 * 16);
    pen.setColor(QColor(0, 0, 0, 26));
    p.setPen(pen);
    p.drawArc(r, 90 * 16, 216 * 16);
    p.end();
    img.save(QString("/tmp/probe/out53cap/%1.png").arg(name));
    // 沿 r=52.5 的角度扫描 45..63，打印颜色分类。
    printf("[%s] ", name);
    for (int a = 45; a <= 63; ++a) {
        double rad = a * M_PI / 180.0;
        int x = int(57.5 + 52.5 * std::cos(rad));
        int y = int(57.5 + 52.5 * std::sin(rad));
        QRgb c = img.pixel(x, y);
        printf(" %d:%02X%02X%02X", a, qRed(c), qGreen(c), qBlue(c));
    }
    printf("\n");
}

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    QPen def;
    printf("QPen default capStyle=%d (Square=%d Round=%d Flat=%d) width=%d\n", int(def.capStyle()),
           int(Qt::SquareCap), int(Qt::RoundCap), int(Qt::FlatCap), def.width());
    QDir().mkpath("/tmp/probe/out53cap");
    draw("square", Qt::SquareCap);
    draw("round", Qt::RoundCap);
    draw("flat", Qt::FlatCap);
    return 0;
}
