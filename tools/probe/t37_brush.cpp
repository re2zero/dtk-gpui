// t37_brush.cpp —— 权威 brush 真值：直接调 DStyle::generatedBrush + 读运行时调色板。
// 用法：/tmp/probe/t37_brush [--dark]
#include "probe_lib.h"
#include <dstyleoption.h>

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    bool dark = false;
    for (int i = 1; i < argc; ++i)
        if (strcmp(argv[i], "--dark") == 0) dark = true;
    probe_set_theme(dark);

    auto col = [](const QBrush &b) { return b.color(); };
    auto colc = [](const QColor &c) { return c; };
    DPushButton w(QStringLiteral("普通按钮"));
    w.resize(92, 36); // 需要一个 widget 让 style/polish 生效
    DStyleOptionButton opt;
    opt.QStyleOptionButton::initFrom(&w);
    opt.init(&w);
    opt.rect = QRect(0, 0, 92, 36);
    opt.state = QStyle::State_Enabled | QStyle::State_Active | QStyle::State_Raised;

    DStyle *dstyle = qobject_cast<DStyle *>(w.style());
    if (!dstyle) { fprintf(stderr, "style 不是 DStyle\n"); return 1; }
    const DPalette &dp = opt.dpalette;
    auto hex = [](const QColor &c) {
        return QString("%1 %2,%3,%4 a=%5").arg(c.name(), QString::number(c.red()),
            QString::number(c.green()), QString::number(c.blue()), QString::number(c.alphaF(), 'f', 2));
    };
    printf("runtime highlight = %s\n", hex(col(dp.highlight())).toLocal8Bit().constData());
    printf("runtime button    = %s\n", hex(col(dp.button())).toLocal8Bit().constData());
    printf("runtime buttontext= %s\n", hex(col(dp.buttonText())).toLocal8Bit().constData());

    struct Case { const char *name; DPalette::ColorRole role; QColor base; DStyle::StyleState st; };
    Case cases[] = {
        {"button-normal", DPalette::Button, col(dp.button()), DStyle::SS_NormalState},
        {"button-hover", DPalette::Button, col(dp.button()), DStyle::SS_HoverState},
        {"button-press", DPalette::Button, col(dp.button()), DStyle::SS_PressState},
        {"dark-hover", DPalette::Dark, col(dp.dark()), DStyle::SS_HoverState},
        {"dark-press", DPalette::Dark, col(dp.dark()), DStyle::SS_PressState},
        {"light-hover", DPalette::Light, col(dp.light()), DStyle::SS_HoverState},
        {"light-press", DPalette::Light, col(dp.light()), DStyle::SS_PressState},
        {"bt-hover", DPalette::ButtonText, col(dp.buttonText()), DStyle::SS_HoverState},
        {"bt-press", DPalette::ButtonText, col(dp.buttonText()), DStyle::SS_PressState},
    };
    for (const Case &c : cases) {
        DStyleOptionButton o = opt;
        o.state = QStyle::State_Enabled | QStyle::State_Active;
        QColor out = dstyle->generatedBrush(c.st, &o, c.base, DPalette::Current, c.role).color();
        printf("%s -> %s\n", c.name, hex(out).toLocal8Bit().constData());
    }
    return 0;
}
