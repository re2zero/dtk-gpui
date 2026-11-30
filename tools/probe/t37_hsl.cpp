// t37_hsl.cpp —— Qt QColor HSL 整数管线真值：getHsl/adjustColorValue/fromHsl/toRgb 逐步打印。
// 用途：校准 theme/src/color.rs 的 get_hsl/from_hsl（Qt 16 位定点存储 + qt_div_257 读回）。
// 用法：/tmp/probe/t37_hsl
#include "probe_lib.h"
#include <QColor>

int main(int argc, char **argv) {
    DApplication app(argc, argv);

    struct Case { int r, g, b; };
    Case cases[] = {
        {31, 110, 231},   // accent #1F6EE7（运行时 light Highlight）
        {0, 129, 255},    // dtkgui 表 #0081FF
        {229, 229, 229},  // light Button #E5E5E5（hover 源）
        {68, 68, 68},     // dark Button #444444
    };
    for (const Case &c : cases) {
        QColor col = QColor::fromRgb(c.r, c.g, c.b);
        int H, S, L, A;
        col.getHsl(&H, &S, &L, &A);
        printf("#%02X%02X%02X getHsl: H=%d S=%d L=%d A=%d\n", c.r, c.g, c.b, H, S, L, A);
        // adjustColorValue 手工复算（C++ double→int 截断）
        int H2 = H > 0 ? int((359 - H) * 10 / 100.0 + H) : H; // +10 hue 仅示意
        int S2 = S;
        int L2 = int((255 - L) * 10 / 100.0 + L);
        printf("  after adjust(+10L): H=%d S=%d L=%d\n", H2, S2, L2);
        QColor f = QColor::fromHsl(H2, S2, L2, A);
        QColor rgb = f.toRgb();
        printf("  fromHsl->toRgb: (%d,%d,%d)  spec=%d\n", rgb.red(), rgb.green(), rgb.blue(), int(f.spec()));
        // 全链 adjustColor（spec Rgb → HSL only，RGB 段全 0）
        QColor out = DGuiApplicationHelper::adjustColor(col, 0, 0, +10, 0, 0, 0, 0);
        printf("  adjustColor(+10L): (%d,%d,%d)\n", out.red(), out.green(), out.blue());
        // L-20（press 路径用）
        int Lp = int(L * (1 + (-20) / 100.0));
        QColor fp = QColor::fromHsl(H, S, Lp, A);
        QColor op = DGuiApplicationHelper::adjustColor(col, 0, 0, -20, 20, 20, 20, 0);
        printf("  adjustColor(L-20,B+20): (%d,%d,%d)  [Lp=%d fromHsl->toRgb (%d,%d,%d)]\n",
               op.red(), op.green(), op.blue(), Lp,
               fp.toRgb().red(), fp.toRgb().green(), fp.toRgb().blue());
    }
    return 0;
}
