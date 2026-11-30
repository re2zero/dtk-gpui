// t60_lcdnumber.cpp —— LCDNumber 页真值探针（T60）。
//
// QLCDNumber 82×64、Dec、2 位、display("08")、NoFrame（collections lcdnumberexample.cpp
// 原样），亮/暗两轮 grab 到 PNG；透明区域合成到 palette Base（亮 #FFFFFF / 暗 #282828，
// 与 gallery 页白色/深灰面板一致）。另打印颜色直方图供斜边 AA 对比。
//
// 用法：bash tools/probe/build.sh tools/probe/t60_lcdnumber.cpp
//       /tmp/probe/t60_lcdnumber /tmp/t60/qt-light.png
//       /tmp/probe/t60_lcdnumber /tmp/t60/qt-dark.png --dark

#include "probe_lib.h"

#include <QFrame>
#include <QLCDNumber>
#include <QMap>
#include <QPalette>

int main(int argc, char **argv) {
    QApplication app(argc, argv);
    QString out;
    bool dark = false;
    if (!probe_args(argc, argv, &out, &dark))
        return 1;
    probe_set_theme(dark);

    // 放进同尺寸白/深灰父容器再 grab：QLCDNumber 自身不画底（真实布局里透出父级
    // 面板的 Base 色），直接 grab 控件会被 Qt 填成 Window #F8F8F8（字色偏 2 级）。
    // 声明顺序：stage 先构造 → 后析构（会 delete 子控件）；lcd 后构造 → 先析构。
    QWidget stage;
    stage.setFixedSize(82, 64);
    QLCDNumber lcd(&stage);
    lcd.setFixedSize(82, 64);
    lcd.setDecMode();
    lcd.setDigitCount(2);
    lcd.display("08");
    lcd.setFrameShape(QFrame::NoFrame);
    lcd.move(0, 0);

    const QColor bg = lcd.palette().color(QPalette::Base);
    stage.setAutoFillBackground(true);
    QPalette stagePal = stage.palette();
    stagePal.setColor(QPalette::Window, bg);
    stage.setPalette(stagePal);
    printf("base=%02X%02X%02X windowText=%s light=%02X%02X%02X dark=%02X%02X%02X\n",
           bg.red(), bg.green(), bg.blue(),
           qPrintable(lcd.palette().color(QPalette::WindowText).name(QColor::HexArgb)),
           lcd.palette().color(QPalette::Light).red(),
           lcd.palette().color(QPalette::Light).green(),
           lcd.palette().color(QPalette::Light).blue(),
           lcd.palette().color(QPalette::Dark).red(),
           lcd.palette().color(QPalette::Dark).green(),
           lcd.palette().color(QPalette::Dark).blue());

    QPixmap pm = stage.grab();
    QImage img = pm.toImage().convertToFormat(QImage::Format_RGB32);
    // 合成到页面底色（等价 gallery 面板：亮 Base 白 / 暗 Base #282828）。
    QImage flat(img.size(), QImage::Format_RGB32);
    flat.fill(bg);
    for (int y = 0; y < img.height(); ++y) {
        for (int x = 0; x < img.width(); ++x) {
            QColor c = QColor::fromRgba(img.pixel(x, y));
            if (c.alpha() < 255) {
                qreal a = c.alphaF();
                c.setRed(int(c.red() * a + bg.red() * (1 - a) + 0.5));
                c.setGreen(int(c.green() * a + bg.green() * (1 - a) + 0.5));
                c.setBlue(int(c.blue() * a + bg.blue() * (1 - a) + 0.5));
                c.setAlpha(255);
            }
            flat.setPixel(x, y, c.rgb());
        }
    }
    if (!flat.save(out)) {
        fprintf(stderr, "保存失败: %s\n", out.toLocal8Bit().constData());
        return 1;
    }
    printf("saved %s %dx%d\n", out.toLocal8Bit().constData(), flat.width(), flat.height());

    // Flat 段样式 = 只填充无浮雕（Qt SegmentStyle enum）：用于把「填充几何」与
    // 「浮雕笔迹」分开标定。输出 <out>-flat.png。先 hide 上面那枚 Filled 控件，
    // 否则半透明前景会叠在它上面（0.302×已有值，呈 23/46/69 假色）。
    lcd.hide();
    QLCDNumber flat_lcd(&stage);
    flat_lcd.setFixedSize(82, 64);
    flat_lcd.setDecMode();
    flat_lcd.setDigitCount(2);
    flat_lcd.display("08");
    flat_lcd.setFrameShape(QFrame::NoFrame);
    flat_lcd.setSegmentStyle(QLCDNumber::Flat);
    flat_lcd.move(0, 0);
    QPixmap pm2 = stage.grab();
    QImage img2 = pm2.toImage().convertToFormat(QImage::Format_RGB32);
    QString flat_out = out;
    flat_out.replace(QStringLiteral(".png"), QStringLiteral("-flat.png"));
    if (!img2.save(flat_out)) {
        fprintf(stderr, "保存失败: %s\n", flat_out.toLocal8Bit().constData());
        return 1;
    }
    printf("saved %s %dx%d (Flat)\n", flat_out.toLocal8Bit().constData(), img2.width(),
           img2.height());

    // Outline 段样式 = 只画浮雕（shadow），无填充；同样必须 hide 掉其余控件。
    // 只画描边可以直接标定「1px 笔 + SquareCap」在 45° 斜边上的覆盖率。
    flat_lcd.hide();
    QLCDNumber outline_lcd(&stage);
    outline_lcd.setFixedSize(82, 64);
    outline_lcd.setDecMode();
    outline_lcd.setDigitCount(2);
    outline_lcd.display("08");
    outline_lcd.setFrameShape(QFrame::NoFrame);
    outline_lcd.setSegmentStyle(QLCDNumber::Outline);
    outline_lcd.move(0, 0);
    QPixmap pm3 = stage.grab();
    QImage img3 = pm3.toImage().convertToFormat(QImage::Format_RGB32);
    QString outline_out = out;
    outline_out.replace(QStringLiteral(".png"), QStringLiteral("-outline.png"));
    if (!img3.save(outline_out)) {
        fprintf(stderr, "保存失败: %s\n", outline_out.toLocal8Bit().constData());
        return 1;
    }
    printf("saved %s %dx%d (Outline)\n", outline_out.toLocal8Bit().constData(), img3.width(),
           img3.height());

    // 颜色直方图（RGB 精确值）——斜边 AA 过渡色会出现在这里。
    QMap<QRgb, int> hist;
    for (int y = 0; y < flat.height(); ++y)
        for (int x = 0; x < flat.width(); ++x)
            hist[flat.pixel(x, y) & 0xFFFFFF] += 1;
    printf("distinct=%d\n", int(hist.size()));
    for (auto it = hist.cbegin(); it != hist.cend(); ++it)
        printf("%06X %d\n", unsigned(it.key()), it.value());
    return 0;
}
