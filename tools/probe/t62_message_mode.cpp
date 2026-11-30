// t62_message_mode.cpp —— DFloatingMessage 紧凑/普通两模式几何真值（T1，第三轮）。
//
// 背景：known-issues 记录「紧凑 DFloatingMessage 卡高 gallery 公式 46、Qt 实测 42」。
// T51 只标定了普通态；本探针在**同一进程**内切换 Normal/Compact 各建一套消息，
// dump 布局边距/子控件几何/sizeHint，并 grab 卡片，用来定位 4px 差异来源。
//
// 用法：
//   bash tools/probe/build.sh tools/probe/t62_message_mode.cpp
//   /tmp/probe/t62_message_mode /tmp/t62 [--dark]
// 输出：$out/{normal,compact}-{transient,resident}.png + 终端打印。
#include "probe_lib.h"

#include <QAbstractButton>
#include <QDir>
#include <QElapsedTimer>
#include <QFontInfo>
#include <QFontMetrics>
#include <QHBoxLayout>
#include <QLabel>
#include <QLayout>
#include <QPushButton>
#include <QTimer>

#include <ddialogclosebutton.h>
#include <dfloatingmessage.h>
#include <dfloatingwidget.h>
#include <dmessagemanager.h>

static void pump(int ms)
{
    QElapsedTimer t;
    t.start();
    while (t.elapsed() < ms)
        QApplication::processEvents();
}

static void dumpLayout(QLayout *lay, const char *tag)
{
    if (!lay) {
        printf("  [%s layout] null\n", tag);
        return;
    }
    QMargins m = lay->contentsMargins();
    printf("  [%s layout] margins=(%d,%d,%d,%d) spacing=%d count=%d\n", tag, m.left(),
           m.top(), m.right(), m.bottom(), lay->spacing(), lay->count());
    for (int i = 0; i < lay->count(); ++i) {
        QLayoutItem *it = lay->itemAt(i);
        if (QWidget *w = it->widget()) {
            printf("    item %d widget=%s geom=(%d,%d %dx%d) sh=%dx%d msh=%dx%d\n", i,
                   w->metaObject()->className(), w->x(), w->y(), w->width(), w->height(),
                   w->sizeHint().width(), w->sizeHint().height(),
                   w->minimumSizeHint().width(), w->minimumSizeHint().height());
        } else {
            printf("    item %d spacer geom=(%d,%d %dx%d) hfw=%d\n", i, it->geometry().x(),
                   it->geometry().y(), it->geometry().width(), it->geometry().height(),
                   it->hasHeightForWidth());
        }
    }
}

static void dumpLabel(QWidget *w, const char *tag)
{
    auto *lab = qobject_cast<QLabel *>(w);
    if (!lab)
        return;
    QFont f = lab->font();
    QFontInfo fi(f);
    QFontMetrics fm(f);
    QRect br = fm.boundingRect(QRect(), Qt::TextSingleLine, lab->text());
    QSize sz = fm.size(Qt::TextSingleLine, lab->text());
    printf("  [%s label] geom=(%d,%d %dx%d) sh=%dx%d msh=%dx%d hfw(1000)=%d hfw(%d)=%d\n", tag,
           lab->x(), lab->y(), lab->width(), lab->height(), lab->sizeHint().width(),
           lab->sizeHint().height(), lab->minimumSizeHint().width(),
           lab->minimumSizeHint().height(), lab->heightForWidth(1000), lab->width(),
           lab->heightForWidth(lab->width()));
    printf("  [%s label] text='%s' px=%d pt=%.1f fam=%s fmH=%d br=%dx%d size=%dx%d\n", tag,
           qPrintable(lab->text()), fi.pixelSize(), f.pointSizeF(), qPrintable(fi.family()),
           fm.height(), br.width(), br.height(), sz.width(), sz.height());
}

static void dumpMessage(const char *tag, DFloatingMessage *msg)
{
    printf("=== %s ===\n", tag);
    printf("  msg geom=(%d,%d %dx%d) sh=%dx%d msh=%dx%d cm=(%d,%d,%d,%d)\n", msg->x(), msg->y(),
           msg->width(), msg->height(), msg->sizeHint().width(), msg->sizeHint().height(),
           msg->minimumSizeHint().width(), msg->minimumSizeHint().height(),
           msg->contentsMargins().left(), msg->contentsMargins().top(),
           msg->contentsMargins().right(), msg->contentsMargins().bottom());
    printf("  contentsRect=(%d,%d %dx%d)\n", msg->contentsRect().x(), msg->contentsRect().y(),
           msg->contentsRect().width(), msg->contentsRect().height());
    dumpLayout(msg->layout(), tag);
    QWidget *content = msg->layout() && msg->layout()->count() > 0
                           ? msg->layout()->itemAt(0)->widget()
                           : nullptr;
    if (content) {
        printf("  content geom=(%d,%d %dx%d) sh=%dx%d\n", content->x(), content->y(),
               content->width(), content->height(), content->sizeHint().width(),
               content->sizeHint().height());
        dumpLayout(content->layout(), "content");
        if (content->layout()) {
            for (int i = 0; i < content->layout()->count(); ++i) {
                if (QWidget *w = content->layout()->itemAt(i)->widget())
                    dumpLabel(w, tag);
            }
        }
    }
}

// 用 DMessageManager 发送一条消息（tmp 父窗口固定 800×400，便于取真实布局几何）。
static DFloatingMessage *sendAndDump(const char *tag, bool resident, const QString &text,
                                     const QString &icon, const QString &outdir,
                                     const char *pngname)
{
    auto *par = new DWidget;
    par->setFixedSize(800, 400);
    par->setAutoFillBackground(true);
    par->show();
    par->activateWindow();
    pump(120);

    auto *msg = new DFloatingMessage(resident ? DFloatingMessage::ResidentType
                                              : DFloatingMessage::TransientType);
    msg->setIcon(QIcon::fromTheme(icon));
    msg->setMessage(text);
    if (resident)
        msg->setWidget(new QPushButton(QStringLiteral("重新载入")));
    DMessageManager::instance()->sendMessage(par, msg);
    pump(250);

    dumpMessage(tag, msg);
    msg->grab().save(QString("%1/%2.png").arg(outdir, pngname));
    printf("  saved %s/%s.png (%dx%d)\n", qPrintable(outdir), pngname, msg->width(),
           msg->height());
    // 消息是 par 的子控件，删 par 即清理（DMessageManager 无 clear 接口）；
    // 探针进程结束后统一销毁，这里只把窗口藏起来避免遮挡。
    par->hide();
    return msg;
}

static void dumpStyleMetrics(const char *modeTag)
{
    QStyle *st = qApp->style();
    printf("--- style metrics (%s) ---\n", modeTag);
    struct Row {
        const char *name;
        QStyle::PixelMetric pm;
    } rows[] = {
        {"PM_LayoutLeftMargin", QStyle::PM_LayoutLeftMargin},
        {"PM_LayoutTopMargin", QStyle::PM_LayoutTopMargin},
        {"PM_LayoutRightMargin", QStyle::PM_LayoutRightMargin},
        {"PM_LayoutBottomMargin", QStyle::PM_LayoutBottomMargin},
        {"PM_LayoutHorizontalSpacing", QStyle::PM_LayoutHorizontalSpacing},
        {"PM_LayoutVerticalSpacing", QStyle::PM_LayoutVerticalSpacing},
        {"PM_ButtonMinimizedSize", (QStyle::PixelMetric)DStyle::PM_ButtonMinimizedSize},
        {"PM_ContentsMargins", (QStyle::PixelMetric)DStyle::PM_ContentsMargins},
        {"PM_FloatingWidgetShadowMargins",
         (QStyle::PixelMetric)DStyle::PM_FloatingWidgetShadowMargins},
        {"PM_FloatingWidgetRadius", (QStyle::PixelMetric)DStyle::PM_FloatingWidgetRadius},
        {"PM_IconButtonIconSize", (QStyle::PixelMetric)DStyle::PM_IconButtonIconSize},
    };
    for (const auto &r : rows)
        printf("  %s=%d\n", r.name, st->pixelMetric(r.pm));

    QPushButton btn(QStringLiteral("重新载入"));
    printf("  QPushButton('重新载入') sh=%dx%d msh=%dx%d\n", btn.sizeHint().width(),
           btn.sizeHint().height(), btn.minimumSizeHint().width(),
           btn.minimumSizeHint().height());
    QLabel lab(QStringLiteral("SizeMode 消息"));
    QFontMetrics fm(lab.font());
    printf("  QLabel font px=%d fmH=%d size(0,text)=%dx%d\n", QFontInfo(lab.font()).pixelSize(),
           fm.height(), fm.size(Qt::TextSingleLine, lab.text()).width(),
           fm.size(Qt::TextSingleLine, lab.text()).height());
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
    QDir().mkpath(outdir);

    DApplication app(argc, argv);
    app.setApplicationName("t62-message-mode");
    probe_set_theme(dark);
    printf("[app] style=%s dark=%d font=%s/%dpx h=%d\n",
           qApp->style()->metaObject()->className(), dark ? 1 : 0,
           qPrintable(qApp->font().family()), qApp->font().pixelSize(),
           QFontMetrics(qApp->font()).height());

    DGuiApplicationHelper::instance()->setSizeMode(DGuiApplicationHelper::NormalMode);
    QApplication::processEvents();
    dumpStyleMetrics("Normal");
    sendAndDump("Normal transient", false, QStringLiteral("成功添加到\"校园民谣\""),
                QStringLiteral("dialog-information"), outdir, "normal-transient");
    sendAndDump("Normal resident", true,
                QStringLiteral("磁盘中的原文件已被修改，是否重新输入？"),
                QStringLiteral("dialog-information"), outdir, "normal-resident");

    DGuiApplicationHelper::instance()->setSizeMode(DGuiApplicationHelper::CompactMode);
    QApplication::processEvents();
    dumpStyleMetrics("Compact");
    sendAndDump("Compact transient", false, QStringLiteral("成功添加到\"校园民谣\""),
                QStringLiteral("dialog-information"), outdir, "compact-transient");
    sendAndDump("Compact resident", true,
                QStringLiteral("磁盘中的原文件已被修改，是否重新输入？"),
                QStringLiteral("dialog-information"), outdir, "compact-resident");

    return 0;
}
