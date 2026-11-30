// t49_tooltip.cpp —— DArrowRectangle / DToolTip 逐像素真值（T49）。
//
// 用法：/tmp/probe/t49_tooltip /tmp/probe/out49/arrows.png [--dark]
//
// 真值要点（对照源代码 + 本机 6.7 实测）：
// - collections 的两个 DArrowRectangle 都是 **FloatWidget** 模式（不是 FloatWindow）：
//   窗口内子控件 + QGraphicsDropShadowEffect（blur 20、offset 0,5、rgba(0,0,0,25)）。
//   FloatWidget 的 getFixedSize 用 delta = blur + margin = 25：
//     宽 = 内容 + 2*delta；高（上下箭头）= 内容 + 2*delta + arrowHeight − delta。
//   getXxxCornerPath 再按 delta/blur 收缩 rect → body 宽高 = 内容 + 2*margin + 箭头。
// - 四向默认箭头：Top/Bottom 12×8，Left/Right 16×16（构造按方向改）。
// - 圆角箭头（setRadiusArrowStyleEnable）：40×24，三段三次贝塞尔（控制点 aw/4.5、
//   中段控制点 = 尖点），实际视觉凸出只有 arrowHeight/4（贝塞尔中点 = cy − ah/4）。
// - 1px 描边 rgba(0,0,0,25) 居中于路径 → 边界像素约 50% 覆盖（235/255 观感）。
// - body 底色 = qApp palette Window（light #F8F8F8 / dark #252525）。
//
// 布局（与 gallery ToolTip 页的控件一一对应，父背景 = Base：light 白 / dark #282828）：
//   四向：内容 88×28（gallery 的四向卡）
//   圆角：内容 90×40（深度音乐）、300×300（图标列表）
// 输出：整体 grab + 每个控件的 widget/content 几何与关键行列像素 dump。
#include "probe_lib.h"

#include <QColor>
#include <QElapsedTimer>
#include <QLabel>
#include <QPainter>
#include <QVBoxLayout>
#include <QDebug>

#include <darrowrectangle.h>
#include <dtooltip.h>
#include <QToolTip>

DWIDGET_USE_NAMESPACE

struct Item {
    const char *name;
    DArrowRectangle *w;
};

static void dump_range(const QImage &img, const char *tag, bool horizontal, int fixed, int a0, int a1) {
    printf("%s %s=%d %s=%d..%d:\n", tag, horizontal ? "y" : "x", fixed,
           horizontal ? "x" : "y", a0, a1);
    for (int a = a0; a <= a1; ++a) {
        QColor c = horizontal ? img.pixelColor(a, fixed) : img.pixelColor(fixed, a);
        printf("  %d: %d,%d,%d\n", a, c.red(), c.green(), c.blue());
    }
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t49-tooltip");

    QString out = QStringLiteral("/tmp/probe/out49/arrows.png");
    bool dark = false;
    if (!probe_args(argc, argv, &out, &dark))
        return 1;
    probe_set_theme(dark);

    QWidget c;
    c.setAutoFillBackground(true);
    c.resize(1100, 780);
    QPalette pal = c.palette();
    // 父背景 = Base（gallery 页 stage 同色）；body 是 Window，两者 light 下相差 7 级。
    pal.setColor(QPalette::Window, dark ? QColor(0x28, 0x28, 0x28) : QColor(0xFF, 0xFF, 0xFF));
    c.setPalette(pal);

    QList<Item> items;

    auto add_arrow = [&](const char *name, DArrowRectangle::ArrowDirection dir, int cx, int cy,
                         int cw, int ch, bool rounded, int radius, const QString &text) {
        DArrowRectangle *r = new DArrowRectangle(dir, DArrowRectangle::FloatWidget, &c);
        if (rounded)
            r->setRadiusArrowStyleEnable(true);
        r->setRadius(radius);
        QWidget *content;
        if (text.isEmpty()) {
            content = new QWidget;
            content->setFixedSize(cw, ch);
        } else {
            QLabel *l = new QLabel(text);
            l->setAlignment(Qt::AlignCenter);
            l->setFixedSize(cw, ch);
            content = l;
        }
        r->setContent(content);
        r->resize(r->getFixedSize());
        // DArrowRectangle 重载了 move(x,y)（把箭头尖点对到屏幕坐标）→ 显式调 QWidget::move。
        r->QWidget::move(cx, cy);
        r->QWidget::show();
        items.append({name, r});
        return r;
    };

    const int CONTENT_W = 88, CONTENT_H = 28;
    // 四向：左上角放置点只是控制位置，真正的对齐以打印的 body 矩形为准。
    add_arrow("left", DArrowRectangle::ArrowLeft, 40, 40, CONTENT_W, CONTENT_H, false, 3, QString());
    add_arrow("right", DArrowRectangle::ArrowRight, 320, 40, CONTENT_W, CONTENT_H, false, 3, QString());
    add_arrow("top", DArrowRectangle::ArrowTop, 620, 40, CONTENT_W, CONTENT_H, false, 3, QString());
    add_arrow("bottom", DArrowRectangle::ArrowBottom, 900, 40, CONTENT_W, CONTENT_H, false, 3, QString());

    add_arrow("music", DArrowRectangle::ArrowBottom, 60, 330, 90, 40, true, 8,
              QStringLiteral("深度音乐"));
    add_arrow("card", DArrowRectangle::ArrowBottom, 340, 330, 300, 300, true, 8, QString());

    c.show();
    c.activateWindow();
    c.raise();
    QElapsedTimer t;
    t.start();
    while (t.elapsed() < 400)
        QApplication::processEvents();

    // 几何打印：widget | fixedSize | content 位置 = 关键换算的锚点。
    for (const Item &it : items) {
        QRect g = it.w->geometry();
        QSize fs = it.w->getFixedSize();
        QWidget *content = it.w->findChild<QWidget *>(QString(), Qt::FindDirectChildrenOnly);
        // findChild 会先命中非内容子控件（无），按类型过滤不可靠 → 用 content 的固定尺寸识别。
        QRect cg;
        for (QObject *child : it.w->children()) {
            if (auto *cw = qobject_cast<QWidget *>(child)) {
                if (cw->size() == QSize(88, 28) || cw->size() == QSize(90, 40) ||
                    cw->size() == QSize(300, 300)) {
                    cg = cw->geometry();
                }
            }
        }
        printf("[%s] widget=(%d,%d %dx%d) fixed=(%dx%d) content=(%d,%d %dx%d) radius=%d aw=%d ah=%d\n",
               it.name, g.x(), g.y(), g.width(), g.height(), fs.width(), fs.height(),
               cg.x(), cg.y(), cg.width(), cg.height(), it.w->radius(),
               it.w->arrowWidth(), it.w->arrowHeight());
        Q_UNUSED(content);
    }

    probe_grab(&c, out, 1100, 780);

    QImage img = c.grab().toImage();

    // 四向：沿 body 边缘 dump。先用几何算出 body 矩形再 dump 关键几行。
    for (const Item &it : items) {
        QRect g = it.w->geometry();
        int w = g.width(), h = g.height();
        int delta = int(it.w->shadowBlurRadius() + 5);  // blur + margin
        int blur = int(it.w->shadowBlurRadius());
        if (it.w->arrowDirection() == DArrowRectangle::ArrowLeft ||
            it.w->arrowDirection() == DArrowRectangle::ArrowRight) {
            int x0 = g.x() + (it.w->arrowDirection() == DArrowRectangle::ArrowLeft ? 0 : blur);
            int x1 = g.x() + (it.w->arrowDirection() == DArrowRectangle::ArrowLeft ? w - blur : w);
            dump_range(img, it.name, true, g.y() + h / 2, x0, x1);
            dump_range(img, it.name, false, g.x() + (it.w->arrowDirection() == DArrowRectangle::ArrowLeft ? w / 2 : 0), g.y(), g.y() + h - 1);
        } else {
            // body 上边 = widget.y + (blur − margin)，下边 = widget 底（Bottom）或 body 底（Top）
            int y0 = g.y() + (it.w->arrowDirection() == DArrowRectangle::ArrowTop ? blur : blur - 5);
            int y1 = g.y() + (it.w->arrowDirection() == DArrowRectangle::ArrowTop ? h : h);
            dump_range(img, it.name, false, g.x() + w / 2, y0, y1);
            dump_range(img, it.name, true, g.y() + (it.w->arrowDirection() == DArrowRectangle::ArrowTop ? blur : blur - 5), g.x(), g.x() + w - 1);
        }
    }


    // 实际屏幕上的 tooltip 是 Qt 的 QTipLabel（QToolTip::showText 创建），
    // 不是 DToolTip 控件 —— 抓真正的 QTipLabel 得到最终尺寸/字体/文案排版。
    for (const QString &txt : {QStringLiteral("返回上一级"),
                               QStringLiteral("点击搜索或输入地址")}) {
        QToolTip::showText(QPoint(300, 600), txt, &c);
        t.restart();
        while (t.elapsed() < 250)
            QApplication::processEvents();
        for (QWidget *w : QApplication::topLevelWidgets()) {
            if (w->inherits("QTipLabel") && w->isVisible()) {
                printf("[qtip] text=%s geometry=(%d,%d %dx%d) fontPx=%d lineSpacing=%d "
                       "advance=%d height=%d margins=%d,%d,%d,%d\n",
                       txt.toUtf8().constData(), w->x(), w->y(), w->width(), w->height(),
                       w->font().pixelSize(), w->fontMetrics().lineSpacing(),
                       w->fontMetrics().horizontalAdvance(txt), w->fontMetrics().height(),
                       w->contentsMargins().left(), w->contentsMargins().top(),
                       w->contentsMargins().right(), w->contentsMargins().bottom());
                QImage qimg = w->grab().toImage();
                QString qp = out;
                qp.replace(QStringLiteral(".png"),
                           QStringLiteral("-qtip-%1.png").arg(w->fontMetrics().horizontalAdvance(txt)));
                qimg.save(qp);
                printf("saved %s %dx%d\n", qp.toLocal8Bit().constData(), qimg.width(), qimg.height());
            }
        }
        QToolTip::hideText();
        while (t.elapsed() < 350)
            QApplication::processEvents();
    }

    // DToolTip：sizeHint / 实际尺寸 / 文本色。窗口本体无背景绘制（chameleon
    // PE_PanelTipLabel 直接 return），屏上是平台圆角 + 阴影；这里抓控件局部验证排版。
    DToolTip tip(QStringLiteral("返回上一级"), false);
    QSize sh = tip.sizeHint();
    tip.resize(sh);
    tip.show(QPoint(80, 700), 2000);
    t.restart();
    while (t.elapsed() < 300)
        QApplication::processEvents();
    printf("[tip] sizeHint=(%dx%d) size=(%dx%d) fontPixelSize=%d lineSpacing=%d\n",
           sh.width(), sh.height(), tip.width(), tip.height(), tip.font().pixelSize(),
           tip.fontMetrics().lineSpacing());
    QImage tip_img = tip.grab().toImage();
    // 统计文本墨迹 bbox（alpha 通道，DTipLabel 无背景）
    int tx0 = 1 << 30, tx1 = -1, ty0 = 1 << 30, ty1 = -1;
    for (int y = 0; y < tip_img.height(); ++y)
        for (int x = 0; x < tip_img.width(); ++x) {
            QColor px = tip_img.pixelColor(x, y);
            if (px.alpha() > 8) {
                tx0 = qMin(tx0, x); tx1 = qMax(tx1, x);
                ty0 = qMin(ty0, y); ty1 = qMax(ty1, y);
            }
        }
    printf("[tip] ink bbox=(%d,%d)-(%d,%d) alpha@10,10=%d\n", tx0, ty0, tx1, ty1,
           tip_img.pixelColor(10, 10).alpha());
    QString tip_png = out;
    tip_png.replace(QStringLiteral(".png"), QStringLiteral("-tip.png"));
    tip_img.save(tip_png);
    printf("saved %s %dx%d\n", tip_png.toLocal8Bit().constData(), tip_img.width(), tip_img.height());

    return 0;
}
