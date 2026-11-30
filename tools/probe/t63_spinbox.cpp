// t63_spinbox.cpp —— T2 DSpinBox 真值：编辑区/上下钮 subControlRect + 调色板 + 抓图。
// 用法：/tmp/probe/t63_spinbox /tmp/probe/out63 [--dark]
// gallery Edit 页单件宽 320、DSpinBox 高取 sizeHint（T59 = 40/34）。
#include "probe_lib.h"
#include <QDir>
#include <QElapsedTimer>
#include <QStyleOptionSpinBox>
#include <dspinbox.h>

static QWidget *g_last_widget = nullptr;

static void active_grab(QWidget *w, const QString &png, int w_px, int h_px) {
    if (g_last_widget && g_last_widget != w)
        g_last_widget->hide();
    g_last_widget = w;
    w->activateWindow();
    w->raise();
    QElapsedTimer wait;
    wait.start();
    while (wait.elapsed() < 250)
        QApplication::processEvents();
    w->clearFocus();
    QApplication::processEvents();
    w->resize(w_px, h_px);
    QApplication::processEvents();
    probe_grab(w, png, w_px, h_px);
}

static void dump_palette(const char *tag, const QWidget *w) {
    const QPalette p = w->palette();
    auto show = [&](const char *role, QPalette::ColorRole r) {
        const QColor c = p.color(QPalette::Active, r);
        printf("%s %-10s (%3d,%3d,%3d) a=%d\n", tag, role, c.red(), c.green(), c.blue(), c.alpha());
    };
    show("Window", QPalette::Window);
    show("Base", QPalette::Base);
    show("Button", QPalette::Button);
    show("Light", QPalette::Light);
    show("Midlight", QPalette::Midlight);
    show("Dark", QPalette::Dark);
    show("Mid", QPalette::Mid);
    show("Text", QPalette::Text);
}

static void dump_spin(DSpinBox &spin, const char *tag) {
    const QRect r = spin.rect();
    printf("%s rect=(%d,%d %dx%d) sizeHint=%dx%d buttonSymbols=%d frame=%d\n", tag,
           r.x(), r.y(), r.width(), r.height(), spin.sizeHint().width(),
           spin.sizeHint().height(), int(spin.buttonSymbols()), int(spin.hasFrame()));
    if (QLayout *lay = spin.layout())
        printf("%s layout margin=(%d,%d,%d,%d) spacing=%d count=%d\n", tag,
               lay->contentsMargins().left(), lay->contentsMargins().top(),
               lay->contentsMargins().right(), lay->contentsMargins().bottom(),
               lay->spacing(), lay->count());
    QLineEdit *le = spin.lineEdit();
    if (le) {
        const QRect g = le->geometry();
        printf("%s lineEdit geom=(%d,%d %dx%d) sizeHint=%dx%d visible=%d\n", tag,
               g.x(), g.y(), g.width(), g.height(), le->sizeHint().width(),
               le->sizeHint().height(), int(le->isVisible()));
        printf("%s lineEdit contentsMargins=(%d,%d,%d,%d) textMargins=(%d,%d,%d,%d)\n", tag,
               le->contentsMargins().left(), le->contentsMargins().top(),
               le->contentsMargins().right(), le->contentsMargins().bottom(),
               le->textMargins().left(), le->textMargins().top(),
               le->textMargins().right(), le->textMargins().bottom());
    }
    // QStyle 计算：编辑区 / 上钮 / 下钮
    QStyleOptionSpinBox opt;
    opt.initFrom(&spin);
    opt.rect = r.adjusted(0, 0, -1, -1);
    opt.frame = spin.hasFrame();
    opt.buttonSymbols = spin.buttonSymbols();
    opt.stepEnabled = QAbstractSpinBox::StepUpEnabled | QAbstractSpinBox::StepDownEnabled;
    opt.subControls = QStyle::SC_All;
    const QStyle *st = spin.style();
    auto sub = [&](const char *name, QStyle::SubControl sc) {
        const QRect sr = st->subControlRect(QStyle::CC_SpinBox, &opt, sc, &spin);
        printf("%s %-20s=(%d,%d %dx%d) right=%d bottom=%d\n", tag, name, sr.x(), sr.y(),
               sr.width(), sr.height(), sr.x() + sr.width(), sr.y() + sr.height());
    };
    sub("SC_SpinBoxFrame", QStyle::SC_SpinBoxFrame);
    sub("SC_SpinBoxEditField", QStyle::SC_SpinBoxEditField);
    sub("SC_SpinBoxUp", QStyle::SC_SpinBoxUp);
    sub("SC_SpinBoxDown", QStyle::SC_SpinBoxDown);

    // 字体与句柄/箭头指标
    printf("%s font pt=%.1f px=%d lineSpacing=%d\n", tag, spin.font().pointSizeF(),
           spin.fontMetrics().height(), spin.fontMetrics().lineSpacing());
    printf("%s PM_SpinBoxSliderHeight=%d PM_ButtonIconSize=%d PM_FrameRadius=%d\n", tag,
           st->pixelMetric(QStyle::PM_SpinBoxSliderHeight, &opt, &spin),
           st->pixelMetric(QStyle::PM_ButtonIconSize, &opt, &spin),
           st->pixelMetric((QStyle::PixelMetric)DStyle::PM_FrameRadius, &opt, &spin));
    // 子控件列表（DLineEdit 包装是否在树里）
    for (QObject *child : spin.children()) {
        if (auto *w = qobject_cast<QWidget *>(child)) {
            const QRect g = w->geometry();
            printf("%s child %s geom=(%d,%d %dx%d) visible=%d\n", tag,
                   w->metaObject()->className(), g.x(), g.y(), g.width(), g.height(),
                   int(w->isVisible()));
        }
    }
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t63-spinbox-probe");
    QString dir = QStringLiteral("/tmp/probe/out63");
    bool dark = false;
    if (argc >= 2) dir = QString::fromLocal8Bit(argv[1]);
    for (int i = 2; i < argc; ++i)
        if (strcmp(argv[i], "--dark") == 0) dark = true;
    probe_set_theme(dark);
    QDir().mkpath(dir);
    const QString th = dark ? "dark" : "light";

    printf("app style=%s meta=%s\n", QApplication::style()->objectName().toLocal8Bit().constData(),
           QApplication::style()->metaObject()->className());

    auto run_mode = [&](DGuiApplicationHelper::ColorType, const char *mode_name, int h_px,
                        bool do_grab) {
        DGuiApplicationHelper::instance()->setSizeMode(
            strcmp(mode_name, "Compact") == 0 ? DGuiApplicationHelper::CompactMode
                                              : DGuiApplicationHelper::NormalMode);
        QApplication::processEvents();
        DSpinBox spin;
        spin.setValue(42);
        spin.resize(320, spin.sizeHint().height());
        spin.show();
        QApplication::processEvents();
        char tag[32];
        snprintf(tag, sizeof(tag), "%s", mode_name);
        dump_spin(spin, tag);
        dump_palette(tag, &spin);
        if (spin.lineEdit())
            dump_palette("lineEdit", spin.lineEdit());
        if (do_grab) {
            active_grab(&spin, QString("%1/spin-%2-%3.png").arg(dir, th, mode_name).toLower(), 320, h_px);
            spin.setFocus();
            QApplication::processEvents();
            spin.resize(320, h_px);
            QApplication::processEvents();
            probe_grab(&spin, QString("%1/spin-%2-%3-focus.png").arg(dir, th, mode_name).toLower(), 320, h_px);
            spin.setEnabled(false);
            QApplication::processEvents();
            spin.resize(320, h_px);
            QApplication::processEvents();
            probe_grab(&spin, QString("%1/spin-%2-%3-disabled.png").arg(dir, th, mode_name).toLower(), 320, h_px);
            spin.setEnabled(true);
        }
        spin.hide();
    };

    run_mode(DGuiApplicationHelper::LightType, "Normal", 40, true);
    run_mode(DGuiApplicationHelper::LightType, "Compact", 34, true);

    printf("probe done theme=%s\n", th.toLocal8Bit().constData());
    return 0;
}
