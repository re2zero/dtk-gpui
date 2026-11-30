// t40_progressbar.cpp —— T40 ProgressBar 页真值探针（dtk6widget + chameleon）。
//
// 取真值：DProgressBar（text 45 / no-text 62 / 0 / 100 / 禁用）× 亮暗；
// DColoredProgressBar 500×35 四阈值色；打印 sizeHint/子元素矩形/palette。
// 运行：DISPLAY=:0 /tmp/probe/t40_progressbar /tmp/probe/out40 [--dark]
#include <QDir>
#include <QStyleOptionProgressBar>
#include <QVBoxLayout>
#include <dcoloredprogressbar.h>

#include <QElapsedTimer>
#include <vector>
#include <utility>

#include "probe_lib.h"

static void child_grab(QWidget *w, const QString &png) {
    w->activateWindow();
    w->raise();
    QApplication::processEvents();
    QApplication::processEvents();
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

static void dump_bar(const char *name, QProgressBar *bar, const QString &dir, const char *theme) {
    QStyleOptionProgressBar opt;
    opt.initFrom(bar);
    opt.minimum = bar->minimum();
    opt.maximum = bar->maximum();
    opt.progress = bar->value();
    opt.text = bar->text();
    opt.textVisible = bar->isTextVisible();
    opt.textAlignment = bar->alignment();
    if (bar->orientation() == Qt::Horizontal)
        opt.state |= QStyle::State_Horizontal;

    QRect groove = bar->style()->subElementRect(QStyle::SE_ProgressBarGroove, &opt, bar);
    QRect label = bar->style()->subElementRect(QStyle::SE_ProgressBarLabel, &opt, bar);
    QRect contents = bar->style()->subElementRect(QStyle::SE_ProgressBarContents, &opt, bar);
    printf("[%s] %s sizeHint=%dx%d geom=%dx%d value=%d text='%s' textVisible=%d "
           "groove=(%d,%d,%d,%d) label=(%d,%d,%d,%d) contents=(%d,%d,%d,%d)\n",
           theme, name, bar->sizeHint().width(), bar->sizeHint().height(),
           bar->width(), bar->height(), bar->value(),
           bar->text().toLocal8Bit().constData(), int(bar->isTextVisible()),
           groove.x(), groove.y(), groove.width(), groove.height(),
           label.x(), label.y(), label.width(), label.height(),
           contents.x(), contents.y(), contents.width(), contents.height());
    child_grab(bar, QString("%1/%2-%3.png").arg(dir, name, theme));
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t40-progress-probe");
    QString dir = QStringLiteral("/tmp/probe/out40");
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

    printf("[%s] style=%s animations=%d\n", theme,
           app.style()->objectName().toLocal8Bit().constData(),
           int(DGuiApplicationHelper::testAttribute(DGuiApplicationHelper::HasAnimations)));
    QPalette pa = app.palette();
    printf("[%s] palette highlight=%s window=%s base=%s button=%s\n", theme,
           pa.color(QPalette::Highlight).name(QColor::HexArgb).toLocal8Bit().constData(),
           pa.color(QPalette::Window).name(QColor::HexArgb).toLocal8Bit().constData(),
           pa.color(QPalette::Base).name(QColor::HexArgb).toLocal8Bit().constData(),
           pa.color(QPalette::Button).name(QColor::HexArgb).toLocal8Bit().constData());
    DPalette dpa = DGuiApplicationHelper::instance()->applicationPalette();
    QColor obv = dpa.color(DPalette::ObviousBackground);
    printf("[%s] dpalette obvious=%s\n", theme, obv.name(QColor::HexArgb).toLocal8Bit().constData());

    // host 必须在控件之前声明（析构顺序：控件先于 host，避免父级先删子控件导致双 free）。
    QWidget host;
    QVBoxLayout lay(&host);

    // ---- DProgressBar ----
    DProgressBar t45;
    DProgressBar t0;
    DProgressBar t100;
    DProgressBar t62;
    DProgressBar dis;
    DProgressBar tDisabledValue;
    t45.setFixedWidth(500);
    t0.setFixedWidth(500);
    t100.setFixedWidth(500);
    t62.setFixedWidth(500);
    dis.setFixedWidth(500);
    tDisabledValue.setFixedWidth(500);
    t45.setValue(45);
    t45.setTextVisible(true);
    t45.setAlignment(Qt::AlignCenter);
    t45.setFormat(QStringLiteral("已下载%1%").arg(t45.value()));
    t0.setValue(0);
    t0.setTextVisible(true);
    t0.setAlignment(Qt::AlignCenter);
    t100.setValue(100);
    t100.setTextVisible(true);
    t100.setAlignment(Qt::AlignCenter);
    t62.setValue(62);
    t62.setTextVisible(false);
    dis.setValue(70);
    dis.setTextVisible(true);
    dis.setAlignment(Qt::AlignCenter);
    dis.setEnabled(false);
    tDisabledValue.setValue(70);
    tDisabledValue.setTextVisible(false);
    tDisabledValue.setEnabled(false);

    // ---- DColoredProgressBar（examples/collections/progressbarexample.cpp 阈值表）----
    DColoredProgressBar c20, c45, c75, c95;
    for (DColoredProgressBar *b : {&c20, &c45, &c75, &c95}) {
        b->addThreshold(10, QBrush(QColor(Qt::black)));
        b->addThreshold(20, QBrush(QColor(Qt::red)));
        b->addThreshold(30, QBrush(QColor(Qt::green)));
        b->addThreshold(40, QBrush(QColor(Qt::blue)));
        b->addThreshold(50, QBrush(QColor(Qt::cyan)));
        b->addThreshold(60, QBrush(QColor(Qt::darkGray)));
        b->addThreshold(70, QBrush(QColor(Qt::black)));
        b->addThreshold(80, QBrush(QColor(Qt::green)));
        b->addThreshold(90, QBrush(QColor(Qt::magenta)));
        b->setFixedSize(500, 35);
    }
    c20.setValue(20);
    c45.setValue(45);
    c75.setValue(75);
    c95.setValue(95);

    // 与 collections 一致：放进已 show 的容器布局再 grab（未 polish 的控件不画 groove）。
    std::vector<QProgressBar *> bars = {(QProgressBar *)&t45, (QProgressBar *)&t0,
                                       (QProgressBar *)&t100, (QProgressBar *)&t62,
                                       (QProgressBar *)&dis, (QProgressBar *)&tDisabledValue,
                                       (QProgressBar *)&c20, (QProgressBar *)&c45,
                                       (QProgressBar *)&c75, (QProgressBar *)&c95};
    std::vector<std::pair<const char *, QProgressBar *>> items = {
        {"t45", &t45}, {"t0", &t0}, {"t100", &t100}, {"t62-notext", &t62},
        {"t70-disabled", &dis}, {"t70-disabled-notext", &tDisabledValue},
        {"c20", &c20}, {"c45", &c45}, {"c75", &c75}, {"c95", &c95}};
    for (QProgressBar *b : bars)
        lay.addWidget(b, 0, Qt::AlignLeft);
    host.resize(560, 800);
    host.show();
    QElapsedTimer wait;
    wait.start();
    while (wait.elapsed() < 300)
        QApplication::processEvents();
    host.activateWindow();
    host.raise();
    wait.restart();
    while (wait.elapsed() < 250)
        QApplication::processEvents();
    host.clearFocus();
    QApplication::processEvents();

    for (auto &it : items)
        dump_bar(it.first, it.second, dir, theme);
    return 0;
}
