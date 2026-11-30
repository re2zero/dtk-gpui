// t39_slider.cpp —— T39 Slider 页逐控件 oracle 探针。
//
// 覆盖：DSlider（水平/垂直/带刻度尖角柄/带左右图标/禁用/值 0,50,100）、
//       DSwitchButton（off/on/disabled）、DCheckBox（un/checked/partial/disabled）、
//       DRadioButton（off/on/disabled）。
//
// 真值来源备忘：
// - chameleonstyle.cpp CC_Slider：槽 pen width 4、dash [0.5,0.25]、颜色
//   adjustColor(ObviousBackground, a+15)；柄圆角 PM_FrameRadius、水平 20×24、
//   垂直 24×20；带刻度时尖角柄（polygon+圆角部分）；刻度线 pen
//   adjustColor(ObviousBackground, a+20)。
// - dstyle.cpp PE_SwitchButtonGroove/Handle：轨道 rect(4,4,W/2? ...)、
//   handle 宽 = rect.width()/2、高 rect.height()；groove 黑/白 20%。
// - chameleon PE_IndicatorRadioButton / CheckBox：16px 指示器 + 1px 描边。
//
// 用法：bash tools/probe/build.sh tools/probe/t39_slider.cpp
//       /tmp/probe/t39_slider /tmp/probe/out39 [--dark]
// 依赖 T38 固化的 active_grab（激活 + 事件泵 + clearFocus）。

#include "probe_lib.h"

#include <QApplication>
#include <QCheckBox>
#include <QDir>
#include <QElapsedTimer>
#include <QLabel>
#include <QRadioButton>
#include <dpalettehelper.h>
#include <QStyleOptionButton>
#include <QStyleOptionSlider>
#include <QVBoxLayout>
#include <qdebug.h>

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

// 抓显示在同一个已激活容器里的子控件（不激活子控件，避免焦点/置顶抖动）
static void child_grab(QWidget *w, const QString &png) {
    w->clearFocus();
    QApplication::processEvents();
    probe_grab(w, png, w->width(), w->height());
}

static QStyleOptionSlider slider_opt(QSlider *s, QSlider::TickPosition tick) {
    QStyleOptionSlider opt;
    opt.initFrom(s);
    opt.orientation = s->orientation();
    opt.minimum = s->minimum();
    opt.maximum = s->maximum();
    opt.sliderPosition = s->sliderPosition();
    opt.sliderValue = s->value();
    opt.singleStep = s->singleStep();
    opt.pageStep = s->pageStep();
    opt.tickInterval = s->tickInterval();
    opt.tickPosition = tick;
    opt.upsideDown = s->invertedAppearance();
    opt.subControls = QStyle::SC_All;
    return opt;
}

static void dump_slider(const char *name, DSlider *ds, const QString &dir, const char *theme) {
    QSlider *s = ds->slider();
    QStyleOptionSlider opt = slider_opt(s, ds->tickPosition());
    QRect h = s->style()->subControlRect(QStyle::CC_Slider, &opt, QStyle::SC_SliderHandle, s);
    QRect g = s->style()->subControlRect(QStyle::CC_Slider, &opt, QStyle::SC_SliderGroove, s);
    QRect t = s->style()->subControlRect(QStyle::CC_Slider, &opt, QStyle::SC_SliderTickmarks, s);
    printf("[%s] %s sizeHint=%dx%d ds_geom=(%d,%d,%d,%d) slider=(%d,%d,%d,%d) "
           "handle=(%d,%d,%d,%d) groove=(%d,%d,%d,%d) tick=(%d,%d,%d,%d) value=%d tickPos=%d\n",
           theme, name, ds->sizeHint().width(), ds->sizeHint().height(),
           ds->x(), ds->y(), ds->width(), ds->height(),
           s->x(), s->y(), s->width(), s->height(),
           h.x(), h.y(), h.width(), h.height(),
           g.x(), g.y(), g.width(), g.height(),
           t.x(), t.y(), t.width(), t.height(),
           ds->value(), int(ds->tickPosition()));
    // 子控件几何（IconButton / SliderStrip）
    for (QObject *c : ds->children()) {
        if (auto *cw = qobject_cast<QWidget *>(c)) {
            QString cn = cw->metaObject()->className();
            if (cn != "QSlider" && cn != "QGridLayout")
                printf("    child %s geom=(%d,%d,%d,%d) vis=%d\n",
                       cn.toLocal8Bit().constData(), cw->x(), cw->y(), cw->width(), cw->height(),
                       int(cw->isVisible()));
        }
    }
    child_grab(ds, QString("%1/%2-%3.png").arg(dir, name, theme));
}

static void dump_button(const char *name, QWidget *w, const QString &dir, const char *theme) {
    printf("[%s] %s sizeHint=%dx%d geom=%dx%d enabled=%d\n", theme, name,
           w->sizeHint().width(), w->sizeHint().height(), w->width(), w->height(),
           int(w->isEnabled()));
    if (auto *btn = qobject_cast<QAbstractButton *>(w)) {
        printf("    checked=%d tristate(partial)=%d\n", int(btn->isChecked()),
               int(w->property("tristate").toBool()));
    }
    child_grab(w, QString("%1/%2-%3.png").arg(dir, name, theme));
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t39-slider-probe");
    QString dir = QStringLiteral("/tmp/probe/out39");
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

    printf("[%s] style=%s animations=%d\n", theme, app.style()->objectName().toLocal8Bit().constData(),
           int(DGuiApplicationHelper::testAttribute(DGuiApplicationHelper::HasAnimations)));
    printf("[%s] styleClass=%s sheetLen=%d hasAnim(now)=%d envSub=%d\n", theme,
           app.style()->metaObject()->className(),
           int(app.styleSheet().size()),
           int(DGuiApplicationHelper::testAttribute(DGuiApplicationHelper::HasAnimations)),
           int(qEnvironmentVariableIsSet("DTK_DISABLE_ANIMATION_CHECKBOX")));
    QPalette pa = app.palette();
    printf("[%s] palette highlight=%s window=%s base=%s text=%s windowText=%s button=%s buttonText=%s "
           "light=%s dark=%s mid=%s\n",
           theme, pa.color(QPalette::Highlight).name().toLocal8Bit().constData(),
           pa.color(QPalette::Window).name().toLocal8Bit().constData(),
           pa.color(QPalette::Base).name().toLocal8Bit().constData(),
           pa.color(QPalette::Text).name().toLocal8Bit().constData(),
           pa.color(QPalette::WindowText).name().toLocal8Bit().constData(),
           pa.color(QPalette::Button).name().toLocal8Bit().constData(),
           pa.color(QPalette::ButtonText).name().toLocal8Bit().constData(),
           pa.color(QPalette::Light).name().toLocal8Bit().constData(),
           pa.color(QPalette::Dark).name().toLocal8Bit().constData(),
           pa.color(QPalette::Mid).name().toLocal8Bit().constData());

    // 一个容器承载全部控件（激活一次，所有子控件共享 Active palette）
    QWidget host;
    host.setObjectName("t39-host");
    QVBoxLayout *lay = new QVBoxLayout(&host);
    lay->setContentsMargins(10, 10, 10, 10);
    lay->setSpacing(10);

    // ---- DSlider 水平（无刻度，值 0/50/100）----
    DSlider h0(Qt::Horizontal);
    DSlider h50(Qt::Horizontal);
    DSlider h100(Qt::Horizontal);
    DSlider hdis(Qt::Horizontal);
    h0.setMinimumWidth(479);
    h50.setMinimumWidth(479);
    h100.setMinimumWidth(479);
    hdis.setMinimumWidth(479);
    h50.setValue(50);
    h100.setValue(100);
    hdis.setValue(40);
    hdis.setEnabled(false);

    // ---- DSlider 水平带左右图标（collections hSlider）----
    DSlider hicon(Qt::Horizontal);
    hicon.setMinimumWidth(479);
    QIcon leftIcon = QIcon::fromTheme("emblem-remove");
    QIcon rightIcon = QIcon::fromTheme("emblem-added");
    printf("[%s] emblem-remove null=%d sizes=%d emblem-added null=%d sizes=%d\n", theme,
           int(leftIcon.isNull()), int(leftIcon.availableSizes().size()),
           int(rightIcon.isNull()), int(rightIcon.availableSizes().size()));
    hicon.setLeftIcon(leftIcon);
    hicon.setRightIcon(rightIcon);
    hicon.setIconSize(QSize(16, 16));

    // ---- 垂直（min height 283）----
    DSlider v0(Qt::Vertical);
    DSlider v100(Qt::Vertical);
    v0.setMinimumHeight(283);
    v100.setMinimumHeight(283);
    v100.setValue(100);

    // ---- 带刻度（尖角柄，collections hCalibration）----
    DSlider cal0(Qt::Horizontal);
    DSlider cal50(Qt::Horizontal);
    DSlider cal100(Qt::Horizontal);
    cal0.setMinimumWidth(507);
    cal50.setMinimumWidth(507);
    cal100.setMinimumWidth(507);
    QStringList ticks;
    for (int i = 0; i < 7; ++i)
        ticks << QString();
    cal0.setBelowTicks(ticks);
    cal50.setBelowTicks(ticks);
    cal100.setBelowTicks(ticks);
    cal50.setValue(50);
    cal100.setValue(100);

    // ---- SwitchButton ----
    DSwitchButton swOff;
    DSwitchButton swOn;
    DSwitchButton swDis;
    swOn.setChecked(true);
    swDis.setEnabled(false);

    // ---- CheckBox ----
    DCheckBox cbUn(QStringLiteral("复选框"));
    DCheckBox cbOn(QStringLiteral("复选框"));
    DCheckBox cbPart(QStringLiteral("复选框"));
    DCheckBox cbDis(QStringLiteral("复选框"));
    DCheckBox cbDisOn(QStringLiteral("复选框"));
    cbOn.setChecked(true);
    cbPart.setTristate(true);
    cbPart.setCheckState(Qt::PartiallyChecked);
    cbDis.setEnabled(false);
    cbDisOn.setChecked(true);
    cbDisOn.setEnabled(false);

    // ---- RadioButton ----
    DRadioButton rdOff(QStringLiteral("选项 1"));
    DRadioButton rdOn(QStringLiteral("选项 1"));
    DRadioButton rdDis(QStringLiteral("选项 1"));
    rdOn.setChecked(true);
    rdDis.setEnabled(false);

    struct Item {
        QWidget *w;
        const char *name;
    };
    QList<Item> items = {
        {&h0, "slider-h-0"}, {&h50, "slider-h-50"}, {&h100, "slider-h-100"},
        {&hdis, "slider-h-disabled"}, {&hicon, "slider-h-icons"},
        {&v0, "slider-v-0"}, {&v100, "slider-v-100"},
        {&cal0, "slider-cal-0"}, {&cal50, "slider-cal-50"}, {&cal100, "slider-cal-100"},
        {&swOff, "switch-off"}, {&swOn, "switch-on"}, {&swDis, "switch-disabled"},
        {&cbUn, "check-unchecked"}, {&cbOn, "check-checked"}, {&cbPart, "check-partial"},
        {&cbDis, "check-disabled"}, {&cbDisOn, "check-disabled-checked"},
        {&rdOff, "radio-off"}, {&rdOn, "radio-on"}, {&rdDis, "radio-disabled"},
    };
    for (const Item &it : items)
        lay->addWidget(it.w, 0, Qt::AlignLeft);

    // DSlider 的高度来自布局 sizeHint；开关/复选/单选同样。
    // 注意不能用 setFixedSize(sizeHint())——会把前面 setMinimumWidth 覆盖掉。
    for (const Item &it : items) {
        if (it.w->inherits("Dtk::Widget::DSlider")) {
            QSize hint = it.w->sizeHint();
            // sizeHint 应已含 minimumWidth/Height；再兜底一次
            if (auto *ds = qobject_cast<DSlider *>(it.w)) {
                Q_UNUSED(ds);
            }
            it.w->resize(hint);
        } else {
            it.w->setFixedSize(it.w->sizeHint());
        }
        printf("[%s] layout %s -> %dx%d\n", theme, it.name, it.w->width(), it.w->height());
    }

    host.resize(700, 1600);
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

    for (const Item &it : items) {
        if (auto *ds = qobject_cast<DSlider *>(it.w))
            dump_slider(it.name, ds, dir, theme);
        else
            dump_button(it.name, it.w, dir, theme);
    }
    printf("[%s] hasAnim(after pump)=%d\n", theme,
           int(DGuiApplicationHelper::testAttribute(DGuiApplicationHelper::HasAnimations)));

    // 深色/浅色组色板（DPalette 扩展角色）
    if (auto *ds = qobject_cast<DSlider *>(&h50)) {
        auto dpa = DPaletteHelper::instance()->palette(ds);
        printf("[%s] dpalette obvious=%s textTips=%s textTitle=%s windowText=%s Highlight=%s\n", theme,
               dpa.color(DPalette::ObviousBackground).name(QColor::HexArgb).toLocal8Bit().constData(),
               dpa.color(DPalette::TextTips).name(QColor::HexArgb).toLocal8Bit().constData(),
               dpa.color(DPalette::TextTitle).name(QColor::HexArgb).toLocal8Bit().constData(),
               dpa.color(DPalette::WindowText).name(QColor::HexArgb).toLocal8Bit().constData(),
               dpa.color(DPalette::Highlight).name(QColor::HexArgb).toLocal8Bit().constData());
    }
    // 关键 QPalette 角色（含 alpha）与 generatedBrush 加工结果
    {
        QIcon ck = QIcon::fromTheme("checked");
        printf("[%s] icon theme=%s searchPaths=%d checkedIcon null=%d sizes=%d\n", theme,
               QIcon::themeName().toLocal8Bit().constData(), int(QIcon::themeSearchPaths().size()),
               int(ck.isNull()), int(ck.availableSizes().size()));
        for (const QSize &s : ck.availableSizes())
            printf("    checked size %dx%d\n", s.width(), s.height());
        if (!ck.isNull()) {
            QPixmap cpm = ck.pixmap(QSize(20, 20));
            cpm.save(QString("%1/checked-icon-%2.png").arg(dir, theme));
            printf("    checked pixmap %dx%d hasAlpha=%d\n", cpm.width(), cpm.height(),
                   int(cpm.hasAlphaChannel()));
            const char *mode_names[] = {"normal", "disabled", "active", "selected"};
            for (int m = 0; m < 4; ++m) {
                QPixmap pm2 = ck.pixmap(QSize(20, 20), QIcon::Mode(m), QIcon::Off);
                pm2.save(QString("%1/checked-icon-%2-%3.png").arg(dir, theme, mode_names[m]));
                QImage i2 = pm2.toImage();
                QColor c0 = i2.pixelColor(10, 10);
                printf("    checked mode %s pixel(10,10)=%s a=%d\n", mode_names[m],
                       c0.name().toLocal8Bit().constData(), c0.alpha());
            }
        }
        QStyleOption opt;
        opt.initFrom(&swOff);
        QStyleOption optDis;
        optDis.initFrom(&swDis);
        optDis.state &= ~QStyle::State_Enabled;
        optDis.palette.setCurrentColorGroup(QPalette::Disabled);
        DStyleHelper helper(app.style());
        auto fmt = [](const QColor &c) {
            return QStringLiteral("%1 a=%2").arg(c.name(), QString::number(c.alpha()));
        };
        printf("[%s] swOff palette ButtonText=%s WindowText=%s Window=%s | generated ButtonText=%s\n",
               theme, fmt(swOff.palette().color(QPalette::ButtonText)).toLocal8Bit().constData(),
               fmt(swOff.palette().color(QPalette::WindowText)).toLocal8Bit().constData(),
               fmt(swOff.palette().color(QPalette::Window)).toLocal8Bit().constData(),
               fmt(helper.getColor(&opt, QPalette::ButtonText)).toLocal8Bit().constData());
        printf("[%s] swDis palette ButtonText=%s (disabled group) | generated ButtonText=%s\n", theme,
               fmt(swDis.palette().color(QPalette::Disabled, QPalette::ButtonText)).toLocal8Bit().constData(),
               fmt(helper.getColor(&optDis, QPalette::ButtonText)).toLocal8Bit().constData());
        printf("[%s] swOn palette Highlight=%s | generated Highlight=%s | light=%s dark=%s\n", theme,
               fmt(swOn.palette().color(QPalette::Highlight)).toLocal8Bit().constData(),
               fmt(helper.getColor(&opt, QPalette::Highlight)).toLocal8Bit().constData(),
               fmt(swOff.palette().color(QPalette::Light)).toLocal8Bit().constData(),
               fmt(swOff.palette().color(QPalette::Dark)).toLocal8Bit().constData());
        printf("[%s] cb palette WindowText=%s TextTitle=%s textTips=%s\n", theme,
               fmt(cbUn.palette().color(QPalette::WindowText)).toLocal8Bit().constData(),
               fmt(DPaletteHelper::instance()->palette(&cbUn).color(DPalette::TextTitle)).toLocal8Bit().constData(),
               fmt(DPaletteHelper::instance()->palette(&cbUn).color(DPalette::TextTips)).toLocal8Bit().constData());
    }
    return 0;
}
