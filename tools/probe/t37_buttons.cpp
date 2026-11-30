// t37_buttons.cpp —— T37 Button 页探针：八变体 × 状态 × 亮暗真值。
//
// 用法（巡检结束后跑，GUI 独占）：
//   /tmp/probe/t37_buttons /tmp/probe/out            # light
//   /tmp/probe/t37_buttons /tmp/probe/out --dark     # dark
// 输出 <dir>/<variant>-<state>.png。
// 真值取法（PLAN SOP）：normal/disabled 用真实 widget grab()（含 DTK 自定义 paint：
// DFloatingButton/DCommandLinkButton 只能走这条）；hover/press 用 QStyleOptionButton
// 置 State_MouseOver/State_Sunken 走 style()->drawControl（与 DStyle::generatedBrush
// 同一着色路径，和真实 widget hover 时的 PE/CE 调用一致）。
#include "probe_lib.h"
#include <QStylePainter>
#include <QDir>
#include <QStyleOptionButton>
#include <dsearchedit.h>
#include <QRegularExpression>

enum class BtnKind { Push, Suggest, Warning, IconFlat, IconCircle };

static QImage render_state(QWidget *w, QStyle::State extra, QSize sz, BtnKind kind) {
    // DStyle::getState 要求 State_MouseOver 时 widget 带 WA_Hover（未 show 的探针
    // widget 必须手动设，否则 hover 一律回落 Normal——首版探针踩过的坑）
    w->setAttribute(Qt::WA_Hover, true);
    QImage img(sz, QImage::Format_ARGB32_Premultiplied);
    img.fill(0xFFFFFFFF);
    QPainter p(&img);
    DStyleOptionButton opt;
    opt.QStyleOptionButton::initFrom(w);
    opt.init(w);
    opt.rect = QRect(QPoint(0, 0), sz);
    opt.text = w->property("text").toString();
    opt.icon = w->property("icon").value<QIcon>();
    opt.iconSize = QSize(16, 16);
    opt.state = QStyle::State_Enabled | QStyle::State_Active | extra;
    switch (kind) {
    case BtnKind::Push:
        opt.state |= QStyle::State_Raised;
        break;
    case BtnKind::Suggest: {
        // dsuggestbutton.cpp paintEvent：SuggestButton + Light/Dark/ButtonText 覆盖
        opt.state |= QStyle::State_Raised;
        opt.features |= QStyleOptionButton::ButtonFeature(DStyleOptionButton::SuggestButton);
        QColor start = w->palette().color(QPalette::Highlight);
        QColor end = DGuiApplicationHelper::adjustColor(start, 0, 0, +10, 0, 0, 0, 0);
        opt.palette.setBrush(QPalette::Light, QBrush(end));
        opt.palette.setBrush(QPalette::Dark, QBrush(start));
        opt.palette.setBrush(QPalette::ButtonText, opt.palette.highlightedText());
        break;
    }
    case BtnKind::Warning:
        opt.state |= QStyle::State_Raised;
        opt.features |= QStyleOptionButton::ButtonFeature(DStyleOptionButton::WarningButton);
        break;
    case BtnKind::IconFlat:
        opt.features |= QStyleOptionButton::Flat;
        break;
    case BtnKind::IconCircle:
        opt.state |= QStyle::State_Raised;
        opt.features |= QStyleOptionButton::ButtonFeature(DStyleOptionButton::CircleButton);
        break;
    }
    QStyle::ControlElement ce = (kind == BtnKind::IconFlat || kind == BtnKind::IconCircle)
        ? static_cast<QStyle::ControlElement>(DStyle::CE_IconButton)
        : QStyle::CE_PushButton;
    w->style()->drawControl(ce, &opt, &p, w);
    p.end();
    return img;
}

static void save_pair(const QString &dir, const QString &name, const QImage &img) {
    img.save(QString("%1/%2.png").arg(dir, name));
    printf("saved %s/%s.png %dx%d\n", dir.toLocal8Bit().constData(),
           name.toLocal8Bit().constData(), img.width(), img.height());
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t37-buttons-probe");
    QString dir = QStringLiteral("/tmp/probe/out");
    bool dark = false;
    if (argc >= 2) dir = QString::fromLocal8Bit(argv[1]);
    for (int i = 2; i < argc; ++i)
        if (strcmp(argv[i], "--dark") == 0) dark = true;
    probe_set_theme(dark);
    QDir().mkpath(dir);
    // 可选尺寸覆盖（env）：T37_SIZE_PUSH=120x36 等，用于与 gallery 实现同尺寸对比
    struct SizeOverride { const char *key; QSize v; };
    QSize so_push(120, 36), so_icon(36, 36), so_tool(92, 36), so_cmd(110, 36);
    for (int i = 1; i < argc; ++i) {
        QString a = QString::fromLocal8Bit(argv[i]);
        QRegularExpression re("^--size-(push|icon|tool|cmd)=(\\d+)x(\\d+)$");
        auto m = re.match(a);
        if (m.hasMatch()) {
            QSize sz(m.captured(2).toInt(), m.captured(3).toInt());
            if (m.captured(1) == "push") so_push = sz;
            else if (m.captured(1) == "icon") so_icon = sz;
            else if (m.captured(1) == "tool") so_tool = sz;
            else if (m.captured(1) == "cmd") so_cmd = sz;
        }
    }

    const QString theme = dark ? "dark" : "light";
    QIcon search = QIcon::fromTheme("search");

    DPushButton push(QStringLiteral("普通按钮"));
    DSuggestButton suggest(QStringLiteral("建议操作"));
    DWarningButton warn;
    warn.setText(QStringLiteral("危险操作"));
    struct V { const char *name; DPushButton *btn; };
    V pushlike[] = {
        {"pushbutton", &push},
        {"suggestbutton", &suggest},
        {"warningbutton", &warn},
    };
    for (auto &v : pushlike) {
        v.btn->resize(so_push);
        save_pair(dir, QString("%1-%2-normal").arg(v.name, theme),
                  render_state(v.btn, QStyle::State_None, so_push,
                      v.name == std::string("suggestbutton") ? BtnKind::Suggest
                      : v.name == std::string("warningbutton") ? BtnKind::Warning
                      : BtnKind::Push));
        save_pair(dir, QString("%1-%2-hover").arg(v.name, theme),
                  render_state(v.btn, QStyle::State_MouseOver, so_push,
                      v.name == std::string("suggestbutton") ? BtnKind::Suggest
                      : v.name == std::string("warningbutton") ? BtnKind::Warning
                      : BtnKind::Push));
        save_pair(dir, QString("%1-%2-press").arg(v.name, theme),
                  render_state(v.btn, QStyle::State_Sunken, so_push,
                      v.name == std::string("suggestbutton") ? BtnKind::Suggest
                      : v.name == std::string("warningbutton") ? BtnKind::Warning
                      : BtnKind::Push));
        v.btn->setEnabled(false);
        save_pair(dir, QString("%1-%2-disabled").arg(v.name, theme),
                  v.btn->grab().toImage().convertToFormat(QImage::Format_ARGB32_Premultiplied));
        v.btn->setEnabled(true);
    }

    // DIconButton（QAbstractButton + DStyle CE_IconButton）：36×36 各态
    DIconButton iconbtn;
    iconbtn.setIcon(QIcon::fromTheme("search"));
    iconbtn.resize(so_icon);
    save_pair(dir, QString("iconbutton-%1-normal").arg(theme),
              render_state(&iconbtn, QStyle::State_None, so_icon, BtnKind::IconFlat));
    save_pair(dir, QString("iconbutton-%1-hover").arg(theme),
              render_state(&iconbtn, QStyle::State_MouseOver, so_icon, BtnKind::IconFlat));
    save_pair(dir, QString("iconbutton-%1-press").arg(theme),
              render_state(&iconbtn, QStyle::State_Sunken, so_icon, BtnKind::IconFlat));
    save_pair(dir, QString("iconbutton-panel-%1-normal").arg(theme),
              render_state(&iconbtn, QStyle::State_None, so_icon, BtnKind::IconCircle));

    // DToolButton（QToolButton）：CC_ToolButton 复杂控件绘制
    DToolButton tool;
    tool.setText(QStringLiteral("工具按钮"));
    tool.setIcon(QIcon::fromTheme("search"));
    tool.setToolButtonStyle(Qt::ToolButtonTextBesideIcon);
    tool.resize(so_tool);
    {
        QImage img(so_tool, QImage::Format_ARGB32_Premultiplied);
        img.fill(0xFFFFFFFF);
        QPainter p(&img);
        QStyleOptionToolButton opt;
        opt.initFrom(&tool);
        opt.rect = QRect(QPoint(0,0), so_tool);
        opt.text = tool.text();
        opt.icon = tool.icon();
        opt.iconSize = QSize(16, 16);
        opt.toolButtonStyle = Qt::ToolButtonTextBesideIcon;
        opt.state = QStyle::State_Enabled | QStyle::State_Raised | QStyle::State_Active | QStyle::State_AutoRaise;
        tool.style()->drawComplexControl(QStyle::CC_ToolButton, &opt, &p, &tool);
        p.end();
        save_pair(dir, QString("toolbutton-%1-normal").arg(theme), img);
        opt.state |= QStyle::State_MouseOver;
        QPainter p2(&img);
        tool.style()->drawComplexControl(QStyle::CC_ToolButton, &opt, &p2, &tool);
        p2.end();
        save_pair(dir, QString("toolbutton-%1-hover").arg(theme), img);
    }

    // DButtonBox：三个 DIconButton 成员（grab 整盒）
    DButtonBox box;
    DButtonBoxButton *b1 = new DButtonBoxButton(QIcon::fromTheme("search"));
    DButtonBoxButton *b2 = new DButtonBoxButton(QIcon::fromTheme("list"));
    DButtonBoxButton *b3 = new DButtonBoxButton(QIcon::fromTheme("ok"));
    box.setButtonList({b1, b2, b3}, false);
    box.resize(box.sizeHint()); // 自然 sizeHint（118×50），抓真实布局
    box.show();
    QApplication::processEvents();
    printf("box btn geoms: %dx%d@%d,%d  %dx%d@%d,%d  %dx%d@%d,%d\n",
           b1->width(), b1->height(), b1->x(), b1->y(),
           b2->width(), b2->height(), b2->x(), b2->y(),
           b3->width(), b3->height(), b3->x(), b3->y());
    printf("box btn sizeHints: %dx%d %dx%d %dx%d\n",
           b1->sizeHint().width(), b1->sizeHint().height(),
           b2->sizeHint().width(), b2->sizeHint().height(),
           b3->sizeHint().width(), b3->sizeHint().height());
    box.close();
    save_pair(dir, QString("buttonbox-%1-normal").arg(theme),
              box.grab().toImage());

    // DFloatingButton / DCommandLinkButton：自定义 paint，只能真实 grab
    DFloatingButton floating(QIcon::fromTheme("search"));
    floating.resize(floating.sizeHint()); // 自然 54×54
    save_pair(dir, QString("floatingbutton-%1-normal").arg(theme),
              floating.grab().toImage());

    DCommandLinkButton cmd(QStringLiteral("打开链接"));
    cmd.resize(cmd.sizeHint()); // 自然 sizeHint（78×30）
    save_pair(dir, QString("commandlink-%1-normal").arg(theme),
              cmd.grab().toImage());
    printf("sizeHint box=%dx%d float=%dx%d cmd=%dx%d\n",
           box.sizeHint().width(), box.sizeHint().height(),
           floating.sizeHint().width(), floating.sizeHint().height(),
           cmd.sizeHint().width(), cmd.sizeHint().height());

    // sizeHint 真值（对比我们实现的尺寸）
    printf("sizeHint push=%dx%d suggest=%dx%d warn=%dx%d icon=%dx%d tool=%dx%d box=%dx%d float=%dx%d cmd=%dx%d\n",
           push.sizeHint().width(), push.sizeHint().height(),
           suggest.sizeHint().width(), suggest.sizeHint().height(),
           warn.sizeHint().width(), warn.sizeHint().height(),
           iconbtn.sizeHint().width(), iconbtn.sizeHint().height(),
           ([&]{const QWidget &w=tool; return w.sizeHint();}()).width(), ([&]{const QWidget &w=tool; return w.sizeHint();}()).height(),
           box.sizeHint().width(), box.sizeHint().height(),
           floating.sizeHint().width(), floating.sizeHint().height(),
           cmd.sizeHint().width(), cmd.sizeHint().height());
    printf("probe done theme=%s\n", theme.toLocal8Bit().constData());
    return 0;
}
