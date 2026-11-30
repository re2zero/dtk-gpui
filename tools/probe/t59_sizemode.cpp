// t59_sizemode.cpp —— T59 SizeMode 页真值探针。
//
// 用法：t59_sizemode <outdir> [--dark]
//
// 目的：把「尺寸模式」从源码常量假设变成运行时实测真值：
//  1. DStyle::pixelMetric 全表（自定义 + 被覆写的 QStyle 项）在 Normal/Compact
//     两模式下的返回值——判断哪些指标真的随模式切换、哪些是固定值；
//  2. 代表控件的 sizeHint / 子控件几何在两种模式下的实测尺寸——验证
//     PM_ButtonMinimizedSize 等“有定义但可能无消费方”的指标是否可观测；
//  3. 两种模式下各控件 grab 图（normal-*.png / compact-*.png），用于和 gallery
//     SizeMode 页样例行逐像素对齐；
//  4. HiDPI 读数：QT_SCALE_FACTOR=1.5/2 下的 screen dpr、逻辑 sizeHint、grab 物理
//     尺寸，以及 DDciIcon::pixmap(dpr, 16/32) 的物理尺寸（round(逻辑×dpr)）。
//
// 输出：stdout 的 `[metric]/[widget]/[dialog]/[hidpi]` 行 + outdir 下 grab 图。

#include "probe_lib.h"

#include <QAbstractButton>
#include <QDir>
#include <QElapsedTimer>
#include <QEvent>
#include <QGuiApplication>
#include <QLineEdit>
#include <QMenu>
#include <QPushButton>
#include <QScreen>
#include <QTabBar>

#include <dcircleprogress.h>
#include <ddciicon.h>
#include <ddialog.h>
#include <ddrawer.h>
#include <dfloatingmessage.h>
#include <dfloatingwidget.h>
#include <dframe.h>
#include <diconbutton.h>
#include <dkeysequenceedit.h>
#include <dlineedit.h>
#include <dlistview.h>
#include <dprogressbar.h>
#include <dslider.h>
#include <dspinbox.h>
#include <dswitchbutton.h>
#include <dtabbar.h>
#include <dtextedit.h>
#include <dtitlebar.h>

DCORE_USE_NAMESPACE
DGUI_USE_NAMESPACE

// DTabBar::tabSizeHint 是 protected：派生类暴露出来读每个标签的 sizeHint。
class TabBarProbe : public DTabBar
{
public:
    using DTabBar::DTabBar;
    QSize tabHint(int i) const { return tabSizeHint(i); }
};

static bool g_dark = false;
static QString g_outdir;

static QColor bgColor()
{
    return qApp->palette().color(QPalette::Window);
}

static QString hex(const QColor &c)
{
    return QStringLiteral("#%1%2%3 a%4")
        .arg(c.red(), 2, 16, QLatin1Char('0'))
        .arg(c.green(), 2, 16, QLatin1Char('0'))
        .arg(c.blue(), 2, 16, QLatin1Char('0'))
        .arg(c.alpha());
}

// 合成到主题 Window 底后存 PNG（与 gallery 页面底色一致）。
static void saveGrab(QWidget *w, const QString &name, int addW = 0, int addH = 0)
{
    w->ensurePolished();
    QSize hint = w->sizeHint();
    if (addW > 0 || addH > 0)
        w->resize(w->width() > 0 ? w->width() : hint.width() + addW,
                  w->height() > 0 ? w->height() : hint.height() + addH);
    QPixmap pm = w->grab();
    QImage img = pm.toImage().convertToFormat(QImage::Format_ARGB32);
    QImage flat(img.size(), QImage::Format_RGB32);
    const QColor bg = bgColor();
    flat.fill(bg);
    for (int y = 0; y < img.height(); ++y) {
        for (int x = 0; x < img.width(); ++x) {
            const QColor c = img.pixelColor(x, y);
            const qreal a = c.alphaF();
            if (a <= 0.0)
                continue;
            QColor out;
            out.setRed(qRound(c.red() * a + bg.red() * (1 - a)));
            out.setGreen(qRound(c.green() * a + bg.green() * (1 - a)));
            out.setBlue(qRound(c.blue() * a + bg.blue() * (1 - a)));
            flat.setPixelColor(x, y, out);
        }
    }
    flat.save(g_outdir + "/" + name + ".png");
}

static QString modeName()
{
    return DGuiApplicationHelper::instance()->sizeMode() == DGuiApplicationHelper::CompactMode
               ? QStringLiteral("Compact")
               : QStringLiteral("Normal");
}

// ---------------------------------------------------------------------------
// 1. pixelMetric 全表
// ---------------------------------------------------------------------------

struct MetricDef {
    const char *name;
    unsigned metric;
    bool dstyle;
};

static const MetricDef kMetrics[] = {
    // DStyle 自定义
    {"PM_FocusBorderWidth", DStyle::PM_FocusBorderWidth, true},
    {"PM_FocusBorderSpacing", DStyle::PM_FocusBorderSpacing, true},
    {"PM_FrameRadius", DStyle::PM_FrameRadius, true},
    {"PM_ShadowRadius", DStyle::PM_ShadowRadius, true},
    {"PM_ShadowHOffset", DStyle::PM_ShadowHOffset, true},
    {"PM_ShadowVOffset", DStyle::PM_ShadowVOffset, true},
    {"PM_FrameMargins", DStyle::PM_FrameMargins, true},
    {"PM_IconButtonIconSize", DStyle::PM_IconButtonIconSize, true},
    {"PM_TopLevelWindowRadius", DStyle::PM_TopLevelWindowRadius, true},
    {"PM_SwitchButtonHandleWidth", DStyle::PM_SwitchButtonHandleWidth, true},
    {"PM_SwithcButtonHandleHeight", DStyle::PM_SwithcButtonHandleHeight, true},
    {"PM_FloatingWidgetRadius", DStyle::PM_FloatingWidgetRadius, true},
    {"PM_FloatingWidgetShadowRadius", DStyle::PM_FloatingWidgetShadowRadius, true},
    {"PM_FloatingWidgetShadowMargins", DStyle::PM_FloatingWidgetShadowMargins, true},
    {"PM_FloatingWidgetShadowHOffset", DStyle::PM_FloatingWidgetShadowHOffset, true},
    {"PM_FloatingWidgetShadowVOffset", DStyle::PM_FloatingWidgetShadowVOffset, true},
    {"PM_ContentsMargins", DStyle::PM_ContentsMargins, true},
    {"PM_ContentsSpacing", DStyle::PM_ContentsSpacing, true},
    {"PM_ButtonMinimizedSize", DStyle::PM_ButtonMinimizedSize, true},
    {"PM_ToolTipLabelWidth", DStyle::PM_ToolTipLabelWidth, true},
    {"PM_FloatingButtonFrameMargin", DStyle::PM_FloatingButtonFrameMargin, true},
    // Qt QStyle 项（DStyle 覆写）
    {"PM_LayoutLeftMargin", QStyle::PM_LayoutLeftMargin, false},
    {"PM_LayoutRightMargin", QStyle::PM_LayoutRightMargin, false},
    {"PM_LayoutTopMargin", QStyle::PM_LayoutTopMargin, false},
    {"PM_LayoutBottomMargin", QStyle::PM_LayoutBottomMargin, false},
    {"PM_LayoutHorizontalSpacing", QStyle::PM_LayoutHorizontalSpacing, false},
    {"PM_LayoutVerticalSpacing", QStyle::PM_LayoutVerticalSpacing, false},
    {"PM_DefaultFrameWidth", QStyle::PM_DefaultFrameWidth, false},
    {"PM_ButtonMargin", QStyle::PM_ButtonMargin, false},
    {"PM_ButtonDefaultIndicator", QStyle::PM_ButtonDefaultIndicator, false},
    {"PM_ButtonShiftHorizontal", QStyle::PM_ButtonShiftHorizontal, false},
    {"PM_ButtonShiftVertical", QStyle::PM_ButtonShiftVertical, false},
    {"PM_FocusFrameVMargin", QStyle::PM_FocusFrameVMargin, false},
    {"PM_FocusFrameHMargin", QStyle::PM_FocusFrameHMargin, false},
    {"PM_MenuBarPanelWidth", QStyle::PM_MenuBarPanelWidth, false},
    {"PM_MenuBarItemSpacing", QStyle::PM_MenuBarItemSpacing, false},
    {"PM_MenuBarHMargin", QStyle::PM_MenuBarHMargin, false},
    {"PM_MenuBarVMargin", QStyle::PM_MenuBarVMargin, false},
    {"PM_MenuDesktopFrameWidth", QStyle::PM_MenuDesktopFrameWidth, false},
    {"PM_MenuHMargin", QStyle::PM_MenuHMargin, false},
    {"PM_MenuVMargin", QStyle::PM_MenuVMargin, false},
    {"PM_IndicatorWidth", QStyle::PM_IndicatorWidth, false},
    {"PM_IndicatorHeight", QStyle::PM_IndicatorHeight, false},
    {"PM_ExclusiveIndicatorWidth", QStyle::PM_ExclusiveIndicatorWidth, false},
    {"PM_ExclusiveIndicatorHeight", QStyle::PM_ExclusiveIndicatorHeight, false},
    {"PM_ScrollBarSliderMin", QStyle::PM_ScrollBarSliderMin, false},
    {"PM_SliderLength", QStyle::PM_SliderLength, false},
    {"PM_ScrollBarExtent", QStyle::PM_ScrollBarExtent, false},
    {"PM_SliderControlThickness", QStyle::PM_SliderControlThickness, false},
    {"PM_SliderTickmarkOffset", QStyle::PM_SliderTickmarkOffset, false},
    {"PM_SmallIconSize", QStyle::PM_SmallIconSize, false},
    {"PM_ButtonIconSize", QStyle::PM_ButtonIconSize, false},
    {"PM_ListViewIconSize", QStyle::PM_ListViewIconSize, false},
    {"PM_LargeIconSize", QStyle::PM_LargeIconSize, false},
    {"PM_IconViewIconSize", QStyle::PM_IconViewIconSize, false},
    {"PM_ToolBarIconSize", QStyle::PM_ToolBarIconSize, false},
    {"PM_MenuButtonIndicator", QStyle::PM_MenuButtonIndicator, false},
    {"PM_ScrollView_ScrollBarOverlap", QStyle::PM_ScrollView_ScrollBarOverlap, false},
    {"PM_TabBarTabHSpace", QStyle::PM_TabBarTabHSpace, false},
    {"PM_TabBarTabVSpace", QStyle::PM_TabBarTabVSpace, false},
    {"PM_TabBarBaseHeight", QStyle::PM_TabBarBaseHeight, false},
    {"PM_TabBarTabOverlap", QStyle::PM_TabBarTabOverlap, false},
#if QT_VERSION >= QT_VERSION_CHECK(6, 2, 0)
    {"PM_LineEditIconSize", QStyle::PM_LineEditIconSize, false},
    {"PM_LineEditIconMargin", QStyle::PM_LineEditIconMargin, false},
#endif
};

static void dumpMetrics(const char *mode)
{
    printf("\n[metric-mode] %s\n", mode);
    DStyle *ds = qobject_cast<DStyle *>(qApp->style());
    for (const auto &m : kMetrics) {
        const QStyle::PixelMetric qm = static_cast<QStyle::PixelMetric>(m.metric);
        const int value = qApp->style()->pixelMetric(qm, nullptr, nullptr);
        int viaStatic = -999;
        if (ds)
            viaStatic = DStyle::pixelMetric(qApp->style(), static_cast<DStyle::PixelMetric>(m.metric),
                                            nullptr, nullptr);
        printf("[metric]\t%s\t%s\t%d\t%d\n", mode, m.name, value, viaStatic);
    }
}

// ---------------------------------------------------------------------------
// 2. 控件 sizeHint
// ---------------------------------------------------------------------------

struct WidgetRow {
    QString name;
    QSize normal;
    QSize compact;
};

static QVector<WidgetRow> g_rows;

static void record(const QString &name, QWidget *w)
{
    w->ensurePolished();
    const QSize hint = w->sizeHint();
    // 同名行按模式先后出现：Normal 写入 normal，Compact 写入 compact
    for (auto &row : g_rows) {
        if (row.name == name) {
            if (modeName() == QLatin1String("Compact"))
                row.compact = hint;
            else
                row.normal = hint;
            return;
        }
    }
    WidgetRow row{name, QSize(-1, -1), QSize(-1, -1)};
    if (modeName() == QLatin1String("Compact"))
        row.compact = hint;
    else
        row.normal = hint;
    g_rows.append(row);
}

static void recordAndGrab(const QString &name, QWidget *w)
{
    record(name, w);
    saveGrab(w, QStringLiteral("%1-%2").arg(modeName().toLower(), name));
}

static void buildWidgets()
{
    const QString suffix = modeName().toLower();

    auto *btn = new QPushButton(QStringLiteral("OK"));
    recordAndGrab(QStringLiteral("QPushButton"), btn);
    {
        QPushButton *pb = new QPushButton(QStringLiteral("OK"));
        pb->setIcon(QIcon::fromTheme(QStringLiteral("search")));
        pb->setIconSize(QSize(16, 16));
        recordAndGrab(QStringLiteral("QPushButtonIcon"), pb);
    }
    {
        QPushButton *pb = new QPushButton(QStringLiteral("OK"));
        QMenu *menu = new QMenu(pb);
        menu->addAction(QStringLiteral("Open"));
        menu->addAction(QStringLiteral("Close"));
        pb->setMenu(menu);
        record(QStringLiteral("QPushButtonMenu"), pb);
    }
    {
        DSuggestButton *b = new DSuggestButton(QStringLiteral("OK"));
        record(QStringLiteral("DSuggestButton"), b);
    }
    {
        DWarningButton *b = new DWarningButton;
        b->setText(QStringLiteral("OK"));
        record(QStringLiteral("DWarningButton"), b);
    }
    {
        DCommandLinkButton *b = new DCommandLinkButton(QStringLiteral("Link"));
        record(QStringLiteral("DCommandLinkButton"), b);
    }
    {
        DIconButton *b = new DIconButton;
        b->setIcon(QIcon::fromTheme(QStringLiteral("search")));
        b->setIconSize(QSize(16, 16));
        recordAndGrab(QStringLiteral("DIconButton"), b);
    }
    {
        DIconButton *b = new DIconButton;
        b->setFlat(true);
        b->setIcon(QIcon::fromTheme(QStringLiteral("search")));
        b->setIconSize(QSize(16, 16));
        record(QStringLiteral("DIconButtonFlat"), b);
    }
    {
        DFloatingButton *b = new DFloatingButton;
        b->setIcon(QIcon::fromTheme(QStringLiteral("search")));
        recordAndGrab(QStringLiteral("DFloatingButton"), b);
    }
    {
        DSwitchButton *s = new DSwitchButton;
        recordAndGrab(QStringLiteral("DSwitchButtonOff"), s);
        DSwitchButton *on = new DSwitchButton;
        on->setChecked(true);
        recordAndGrab(QStringLiteral("DSwitchButtonOn"), on);
    }
    {
        DLineEdit *e = new DLineEdit;
        e->setText(QStringLiteral("text"));
        recordAndGrab(QStringLiteral("DLineEditText"), e);
        DLineEdit *empty = new DLineEdit;
        record(QStringLiteral("DLineEditEmpty"), empty);
    }
    {
        QLineEdit *e = new QLineEdit(QStringLiteral("text"));
        record(QStringLiteral("QLineEdit"), e);
    }
    {
        DSpinBox *s = new DSpinBox;
        s->setValue(42);
        recordAndGrab(QStringLiteral("DSpinBox"), s);
    }
    {
        DSlider *s = new DSlider(Qt::Horizontal);
        s->setValue(40);
        recordAndGrab(QStringLiteral("DSliderH"), s);
        DSlider *v = new DSlider(Qt::Vertical);
        v->setValue(40);
        record(QStringLiteral("DSliderV"), v);
    }
    {
        DProgressBar *p = new DProgressBar;
        p->setValue(45);
        p->setFixedWidth(200);
        recordAndGrab(QStringLiteral("DProgressBar200"), p);
    }
    {
        DTextEdit *t = new DTextEdit;
        t->setPlainText(QStringLiteral("text"));
        record(QStringLiteral("DTextEdit"), t);
    }
    {
        DFrame *f = new DFrame;
        f->setFixedSize(120, 80);
        record(QStringLiteral("DFrame"), f);
    }
    {
        DTabBar *tb = new DTabBar;
        tb->addTab(QStringLiteral("Tab 1"));
        tb->addTab(QStringLiteral("Tab 2"));
        record(QStringLiteral("DTabBar2Tabs"), tb);
        saveGrab(tb, QStringLiteral("%1-dtabbar").arg(suffix));
    }
    {
        DButtonBox *bb = new DButtonBox;
        DButtonBoxButton *b1 = new DButtonBoxButton(QStringLiteral("One"));
        DButtonBoxButton *b2 = new DButtonBoxButton(QStringLiteral("Two"));
        bb->setButtonList({b1, b2}, true);
        record(QStringLiteral("DButtonBox2"), bb);
        for (auto *b : {b1, b2})
            printf("[formula]\t%s\tbuttonbox-seg='%s'\tsize=%dx%d\n", qPrintable(modeName()),
                   qPrintable(b->text()), b->sizeHint().width(), b->sizeHint().height());
        saveGrab(bb, QStringLiteral("%1-dbuttonbox").arg(modeName().toLower()));
    }
    {
        DToolButton *tb = new DToolButton;
        tb->setText(QStringLiteral("T"));
        tb->setIcon(QIcon::fromTheme(QStringLiteral("search")));
        record(QStringLiteral("DToolButton"), tb);
    }
    {
        DKeySequenceEdit *k = new DKeySequenceEdit;
        record(QStringLiteral("DKeySequenceEdit"), k);
    }
    {
        DMenu *shortMenu = new DMenu;
        shortMenu->addAction(QStringLiteral("OK"));
        shortMenu->ensurePolished();
        printf("[formula]\t%s\tmenu-short\thint=%dx%d\n", qPrintable(modeName()),
               shortMenu->sizeHint().width(), shortMenu->sizeHint().height());
    }
    {
        DMenu *m = new DMenu;
        m->addAction(QStringLiteral("以管理员身份打开"));
        m->addAction(QStringLiteral("打开"));
        m->addSeparator();
        m->addAction(QStringLiteral("属性"));
        record(QStringLiteral("DMenu"), m);
        saveGrab(m, QStringLiteral("%1-dmenu").arg(suffix));
    }
    {
        DTitlebar *tb = new DTitlebar;
        tb->setTitle(QStringLiteral("Title"));
        record(QStringLiteral("DTitlebar"), tb);
    }
    {
        DListView *lv = new DListView;
        record(QStringLiteral("DListView"), lv);
    }
    {
        DDrawer *d = new DDrawer;
        d->setFixedWidth(300);
        record(QStringLiteral("DDrawer"), d);
    }
    {
        DCircleProgress *cp = new DCircleProgress;
        record(QStringLiteral("DCircleProgress"), cp);
    }
}

// ---------------------------------------------------------------------------
// 2b. 尺寸公式：文字 advance / 字体行高 → 控件宽高（推导紧凑模式边距）
// ---------------------------------------------------------------------------

static void dumpFormula()
{
    const QStringList texts = {
        QString(), QStringLiteral("O"), QStringLiteral("OK"), QStringLiteral("OKOK"),
        QStringLiteral("确定"), QStringLiteral("以管理员身份打开")};
    DStyle *ds = qobject_cast<DStyle *>(qApp->style());
    const int btn_margin = ds ? ds->pixelMetric(QStyle::PM_ButtonMargin) : -1;
    const int frame_w = ds ? ds->pixelMetric(QStyle::PM_DefaultFrameWidth) : -1;
    printf("\n[formula]\t%s\tPM_ButtonMargin=%d\tPM_DefaultFrameWidth=%d\n",
           qPrintable(modeName()), btn_margin, frame_w);
    for (const QString &t : texts) {
        QPushButton b(t);
        b.ensurePolished();
        const QFontMetrics fm(b.font());
        printf("[formula]\t%s\tpush-text='%s'\tadv=%d\tlineh=%d\tsize=%dx%d\n",
               qPrintable(modeName()), qPrintable(t), fm.horizontalAdvance(t), fm.height(),
               b.sizeHint().width(), b.sizeHint().height());
    }
    for (int px : {12, 16, 20, 24}) {
        QPushButton b(QStringLiteral("OK"));
        QFont f = b.font();
        f.setPixelSize(px);
        b.setFont(f);
        b.ensurePolished();
        printf("[formula]\t%s\tpush-font=%dpx\tlineh=%d\tsize=%dx%d\n", qPrintable(modeName()), px,
               QFontMetrics(b.font()).height(), b.sizeHint().width(), b.sizeHint().height());
    }
    for (int px : {12, 16, 20, 24}) {
        QLineEdit e(QStringLiteral("OK"));
        QFont f = e.font();
        f.setPixelSize(px);
        e.setFont(f);
        e.ensurePolished();
        printf("[formula]\t%s\tlineedit-font=%dpx\tlineh=%d\tsize=%dx%d\n", qPrintable(modeName()),
               px, QFontMetrics(e.font()).height(), e.sizeHint().width(), e.sizeHint().height());
    }
    for (int isz : {12, 16, 20, 24, 32}) {
        DIconButton b;
        b.setIcon(QIcon::fromTheme(QStringLiteral("search")));
        b.setIconSize(QSize(isz, isz));
        b.ensurePolished();
        printf("[formula]\t%s\ticonbutton-icon=%d\tsize=%dx%d\n", qPrintable(modeName()), isz,
               b.sizeHint().width(), b.sizeHint().height());
    }
    {
        DProgressBar p;
        p.setValue(45);
        p.setFixedWidth(200);
        p.ensurePolished();
        printf("[formula]\t%s\tprogress-text\tsize=%dx%d\n", qPrintable(modeName()),
               p.sizeHint().width(), p.sizeHint().height());
        p.setTextVisible(false);
        p.ensurePolished();
        printf("[formula]\t%s\tprogress-notext\tsize=%dx%d\n", qPrintable(modeName()),
               p.sizeHint().width(), p.sizeHint().height());
    }
    {
        TabBarProbe tb;
        tb.addTab(QStringLiteral("Tab 1"));
        tb.addTab(QStringLiteral("Tab 2"));
        tb.ensurePolished();
        printf("[formula]\t%s\ttabbar\thint=%dx%d\ttab0=%dx%d\ttab1=%dx%d\tshape=%d\n",
               qPrintable(modeName()), tb.sizeHint().width(), tb.sizeHint().height(),
               tb.tabHint(0).width(), tb.tabHint(0).height(),
               tb.tabHint(1).width(), tb.tabHint(1).height(), int(tb.shape()));
    }
}

// ---------------------------------------------------------------------------
// 3. HiDPI
// ---------------------------------------------------------------------------

static void dumpHidpi()
{
    QScreen *screen = QGuiApplication::primaryScreen();
    const qreal dpr = screen ? screen->devicePixelRatio() : 1.0;
    // 逻辑 100×50 的控件 grab 后的物理尺寸
    QWidget probe;
    probe.setFixedSize(100, 50);
    QPixmap pm = probe.grab();
    printf("\n[hidpi]\tscreen_dpr=%.3f\twidget100x50_grab=%dx%d\n", dpr, pm.width(), pm.height());

    // 1px 线的物理宽度：QPainter 在逻辑 y=0.5 画 1px 线，grab 后看物理行剖面
    class LineWidget : public QWidget {
    public:
        explicit LineWidget(QWidget *parent = nullptr) : QWidget(parent) { setFixedSize(20, 8); }
    protected:
        void paintEvent(QPaintEvent *) override
        {
            QPainter p(this);
            p.fillRect(rect(), Qt::white);
            p.setPen(QPen(Qt::black, 1));
            p.drawLine(QPointF(0, 0.5), QPointF(20, 0.5));
        }
    };
    {
        LineWidget lw;
        QImage img = lw.grab().toImage();
        printf("[hidpi]\t1px-line-widget-grab=%dx%d\trows=", img.width(), img.height());
        for (int y = 0; y < qMin(5, img.height()); ++y)
            printf("%d%s", qGray(img.pixel(10, y)), y == 4 ? "\n" : ",");
    }

    // DCI 物理尺寸：DDciIcon::pixmap(dpr, iconSize) —— Qt 的 round(逻辑×dpr)
    const QString dciPath = QStringLiteral("/usr/share/dsg/icons/bloom/actions/24/add.dci");
    const QString altPath = QStringLiteral("/usr/share/dsg/icons/bloom/actions/32/add.dci");
    QString path = QFileInfo::exists(dciPath) ? dciPath : (QFileInfo::exists(altPath) ? altPath : QString());
    if (path.isEmpty()) {
        // 兜底：取 bloom 下第一个 dci
        for (const QFileInfo &fi : QDir(QStringLiteral("/usr/share/dsg/icons/bloom"))
                                       .entryInfoList({QStringLiteral("*.dci")}, QDir::Files, QDir::Name)) {
            path = fi.absoluteFilePath();
            break;
        }
    }
    if (path.isEmpty())
        return;
    DDciIcon icon(path);
    for (qreal d : {1.0, 1.25, 1.5, 2.0}) {
        const QPixmap a = icon.pixmap(d, 16, DDciIcon::Light, DDciIcon::Normal);
        const QPixmap b = icon.pixmap(d, 32, DDciIcon::Light, DDciIcon::Normal);
        printf("[hidpi]\tdci=%s\tdpr=%.2f\t16->%dx%d\t32->%dx%d\n", qPrintable(QFileInfo(path).fileName()),
               d, a.width(), a.height(), b.width(), b.height());
    }
}

// ---------------------------------------------------------------------------
// 4. 组合控件（需要 show + 事件泵）
// ---------------------------------------------------------------------------

static void pump(int ms)
{
    QElapsedTimer t;
    t.start();
    while (t.elapsed() < ms)
        QApplication::processEvents();
}

static void dumpDialog()
{
    DDialog dlg;
    dlg.setWindowTitle(QStringLiteral("T59"));
    dlg.addButton(QStringLiteral("取消"));
    dlg.addButton(QStringLiteral("确定"), true, DDialog::ButtonRecommend);
    dlg.show();
    pump(250);
    printf("\n[dialog]\t%s\tsize=%dx%d\n", qPrintable(modeName()), dlg.width(), dlg.height());
    for (QWidget *w : dlg.findChildren<QWidget *>()) {
        const QString cls = QString::fromLatin1(w->metaObject()->className());
        if (cls.contains(QLatin1String("VerticalLine"))) {
            printf("[dialog]\t%s\t%s\tgeo=%dx%d+%d+%d\n", qPrintable(modeName()), qPrintable(cls),
                   w->width(), w->height(), w->x(), w->y());
        }
        if (qobject_cast<QPushButton *>(w) && !w->objectName().isEmpty())
            ;
        if (auto *btn = qobject_cast<QAbstractButton *>(w); btn && !btn->text().isEmpty()) {
            printf("[dialog]\t%s\tbutton='%s'\tsize=%dx%d\tgeo=+%d+%d\n", qPrintable(modeName()),
                   qPrintable(btn->text()), btn->width(), btn->height(), btn->x(), btn->y());
        }
    }
    saveGrab(&dlg, QStringLiteral("%1-dialog").arg(modeName().toLower()));
    dlg.close();
    pump(50);
}

static void dumpFloatingMessage()
{
    QWidget host;
    host.resize(600, 200);
    host.show();
    DFloatingWidget *fw = new DFloatingWidget(&host);
    DFloatingMessage *msg = new DFloatingMessage(DFloatingMessage::TransientType, fw);
    msg->setMessage(QStringLiteral("SizeMode 消息"));
    msg->setIcon(QIcon::fromTheme(QStringLiteral("dialog-information")));
    msg->setDuration(5000);
    fw->setWidget(msg);
    host.layout() ? nullptr : nullptr;
    fw->show();
    pump(250);
    printf("\n[floating]\t%s\tcard=%dx%d\n", qPrintable(modeName()), msg->width(), msg->height());
    if (QLayout *lay = fw->layout())
        printf("[floating]\t%s\tcard-layout-margins=%d,%d,%d,%d spacing=%d\n", qPrintable(modeName()),
               lay->contentsMargins().left(), lay->contentsMargins().top(),
               lay->contentsMargins().right(), lay->contentsMargins().bottom(),
               lay->spacing());
    if (QLayout *lay = msg->layout())
        printf("[floating]\t%s\tmsg-layout-margins=%d,%d,%d,%d spacing=%d\n", qPrintable(modeName()),
               lay->contentsMargins().left(), lay->contentsMargins().top(),
               lay->contentsMargins().right(), lay->contentsMargins().bottom(),
               lay->spacing());
    for (QWidget *w : msg->findChildren<QWidget *>()) {
        const QString cls = QString::fromLatin1(w->metaObject()->className());
        if (auto *btn = qobject_cast<QAbstractButton *>(w)) {
            printf("[floating]\t%s\t%s\ticonSize=%dx%d\tsize=%dx%d\n", qPrintable(modeName()),
                   qPrintable(cls), btn->iconSize().width(), btn->iconSize().height(), btn->width(),
                   btn->height());
        } else if (w->inherits("QLabel")) {
            printf("[floating]\t%s\t%slabel=%dx%d\n", qPrintable(modeName()), qPrintable(cls),
                   w->width(), w->height());
        }
    }
    saveGrab(msg, QStringLiteral("%1-floating-message").arg(modeName().toLower()));
    host.close();
    pump(50);
}

int main(int argc, char **argv)
{
    QString outdir;
    bool dark = false;
    if (argc < 2) {
        fprintf(stderr, "用法: %s <outdir> [--dark]\n", argv[0]);
        return 1;
    }
    outdir = QString::fromLocal8Bit(argv[1]);
    for (int i = 2; i < argc; ++i)
        if (strcmp(argv[i], "--dark") == 0)
            dark = true;
    DApplication app(argc, argv);
    app.setApplicationName("t59-sizemode");
    g_dark = dark;
    g_outdir = outdir;
    QDir().mkpath(outdir);
    probe_set_theme(dark);

    printf("[app]\tstyle=%s\tdark=%d\tfont=%s/%dpx\th=%d\n",
           qApp->style()->metaObject()->className(), dark ? 1 : 0,
           qPrintable(qApp->font().family()), qApp->font().pixelSize(),
           QFontMetrics(qApp->font()).height());
    printf("[app]\twindow-bg=%s\n", qPrintable(hex(bgColor())));

    // Normal 先行（基线），再 Compact；每轮重建控件。
    DGuiApplicationHelper::instance()->setSizeMode(DGuiApplicationHelper::NormalMode);
    QApplication::processEvents();
    dumpMetrics("Normal");
    buildWidgets();
    dumpFormula();
    dumpDialog();
    dumpFloatingMessage();

    DGuiApplicationHelper::instance()->setSizeMode(DGuiApplicationHelper::CompactMode);
    QApplication::processEvents();
    dumpMetrics("Compact");
    buildWidgets();
    dumpFormula();
    dumpDialog();
    dumpFloatingMessage();

    printf("\n[widget-hint]\tname\tNormal\tCompact\n");
    for (const auto &row : g_rows) {
        printf("[widget-hint]\t%s\t%dx%d\t%dx%d\n", qPrintable(row.name), row.normal.width(),
               row.normal.height(), row.compact.width(), row.compact.height());
    }

    dumpHidpi();
    return 0;
}
