// t51_message.cpp —— DFloatingWidget / DFloatingMessage / DMessageManager 逐像素真值（T51）。
//
// 用法：
//   /tmp/probe/t51_message /tmp/probe/out51 [--dark] [--anim]
// 输出（目录下）：
//   msg-transient-{light,dark}.png   单独 grab 临时消息（含 6px 阴影边）
//   msg-resident-{light,dark}.png    单独 grab 常驻消息（图标+文本+按钮+关闭钮）
//   par-{transient,resident}-{light,dark}.png  父窗口 grab（贴底居中/堆叠位置）
//   anim/resident-{light,dark}.png   HasAnimations=true 的动画结束态（描边/间距/底距 50）
// 终端打印：sizeHint/子控件几何/字体/调色板；阴影环四向剖面；关闭钮 32×32 像素矩阵。
//
// 关键真值（本探针实测，2026-11-29）：
// - 常驻 519×64 @12pt：contentsRect(6,6 507x52)；内容行 icon(8,11 30x30)、
//   QLabel(43,8 304x36)、DPushButton(352,8 110x36)、DDialogCloseButton(467,10 32x32)。
//   **radius 余量 18 给动作按钮**（sizeHint 92 → 拉伸 110）；无按钮时给文本
//   （临时 241×58：QLabel 160→178）。文本与按钮间距恒 5。
// - PE_FloatingWidget：body = 控件内缩 6（SE_FloatingWidget）；阴影 rect = body 外扩 12
//   再偏移 (0,4)；DDrawUtils::drawShadow 内部 ×0.3 → 可见环峰值 α≈4/255（不是 19）。
//   发行版 ENABLE_ANIMATIONS=0：无 1px 描边；动画开启：1px 黑 12%/白 10% + QGraphics
//   DropShadowEffect(blur20,α.1) + 内容底 = 父底 −50 + icon/label 间距追加。
#include "probe_lib.h"

#include <QAbstractButton>
#include <QDir>
#include <QElapsedTimer>
#include <QFontInfo>
#include <QFontMetrics>
#include <QHBoxLayout>
#include <QLabel>
#include <QLayout>
#include <QStyle>
#include <QTimer>

#include <ddialogclosebutton.h>
#include <dfloatingmessage.h>
#include <dfloatingwidget.h>
#include <dmessagemanager.h>
#include <dsuggestbutton.h> // dtk6widget 无 dpushbutton.h（经此传递引入）

DWIDGET_USE_NAMESPACE

static void dump_widget(const char *tag, QWidget *w) {
    QSize sh = w->sizeHint();
    printf("[%s] sizeHint=%dx%d geom=(%d,%d %dx%d) contentsRect=(%d,%d %dx%d)\n", tag,
           sh.width(), sh.height(), w->x(), w->y(), w->width(), w->height(),
           w->contentsRect().x(), w->contentsRect().y(), w->contentsRect().width(),
           w->contentsRect().height());
    for (QWidget *c : w->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly)) {
        printf("  child %s geom=(%d,%d %dx%d) sh=%dx%d\n", c->metaObject()->className(), c->x(),
               c->y(), c->width(), c->height(), c->sizeHint().width(), c->sizeHint().height());
        for (QWidget *cc : c->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly)) {
            QString extra;
            if (auto *lab = qobject_cast<QLabel *>(cc)) {
                QFont f = lab->font();
                QFontInfo fi(f);
                extra = QString(" text='%1' px=%2 pt=%3 fam=%4 fmH=%5 color=rgba(%6,%7,%8,%9)")
                            .arg(lab->text())
                            .arg(fi.pixelSize())
                            .arg(f.pointSizeF())
                            .arg(fi.family())
                            .arg(QFontMetrics(f).height())
                            .arg(lab->palette().color(QPalette::WindowText).red())
                            .arg(lab->palette().color(QPalette::WindowText).green())
                            .arg(lab->palette().color(QPalette::WindowText).blue())
                            .arg(lab->palette().color(QPalette::WindowText).alpha());
            }
            if (auto *b = qobject_cast<QAbstractButton *>(cc)) {
                extra += QString(" iconSize=%1x%2 objName='%3'")
                             .arg(b->iconSize().width())
                             .arg(b->iconSize().height())
                             .arg(b->objectName());
            }
            printf("    grandchild %s geom=(%d,%d %dx%d) sh=%dx%d%s\n",
                   cc->metaObject()->className(), cc->x(), cc->y(), cc->width(), cc->height(),
                   cc->sizeHint().width(), cc->sizeHint().height(), qPrintable(extra));
        }
    }
    QPalette pal = w->palette();
    printf("  palette Window=#%02x%02x%02x Base=#%02x%02x%02x Button=#%02x%02x%02x "
           "frameShadowBorder=#%02x%02x%02x a=%d\n",
           pal.color(QPalette::Window).red(), pal.color(QPalette::Window).green(),
           pal.color(QPalette::Window).blue(), pal.color(QPalette::Base).red(),
           pal.color(QPalette::Base).green(), pal.color(QPalette::Base).blue(),
           pal.color(QPalette::Button).red(), pal.color(QPalette::Button).green(),
           pal.color(QPalette::Button).blue(), pal.color(QPalette::Shadow).red(),
           pal.color(QPalette::Shadow).green(), pal.color(QPalette::Shadow).blue(),
           pal.color(QPalette::Shadow).alpha());
}

// 阴影环剖面：body = 控件内缩 6；打印四向 0..11px 的 RGB（光栅化后合成在 Window 底上）。
static void dump_shadow(QWidget *w, const char *tag) {
    QImage img = w->grab().toImage().convertToFormat(QImage::Format_RGB32);
    const int W = img.width(), H = img.height();
    int y = H / 2, x = W / 2;
    printf("[%s shadow] ring (RGB, from widget edge to body edge):\n", tag);
    printf("  left :");
    for (int i = 0; i < 12; ++i) printf(" %3d", qRed(img.pixel(i, y)));
    printf("\n  right:");
    for (int i = 0; i < 12; ++i) printf(" %3d", qRed(img.pixel(W - 1 - i, y)));
    printf("\n  top  :");
    for (int i = 0; i < 12; ++i) printf(" %3d", qRed(img.pixel(x, i)));
    printf("\n  bottom:");
    for (int i = 0; i < 12; ++i) printf(" %3d", qRed(img.pixel(x, H - 1 - i)));
    printf("\n  body left edge profile (y=%d, x=0..14):", y);
    for (int i = 0; i <= 14; ++i) printf(" %3d", qRed(img.pixel(i, y)));
    printf("\n");
}

// 关闭钮 32×32 像素矩阵（灰度，每像素 3 字符，仅 R 通道足够区分白圆/灰 X）。
static void dump_close(QWidget *msg) {
    for (QWidget *c : msg->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly)) {
        for (QWidget *cc : c->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly)) {
            if (QString(cc->metaObject()->className()).contains("Close")) {
                QImage img = cc->grab().toImage().convertToFormat(QImage::Format_RGB32);
                printf("[close %dx%d]\n", img.width(), img.height());
                for (int y = 0; y < img.height(); ++y) {
                    printf("  ");
                    for (int x = 0; x < img.width(); ++x) {
                        QRgb p = img.pixel(x, y);
                        int v = (qRed(p) + qGreen(p) + qBlue(p)) / 3;
                        printf("%3d", v);
                    }
                    printf("\n");
                }
            }
        }
    }
}

int main(int argc, char **argv) {
    QString out_dir;
    bool dark = false, anim = false;
    {
        // 允许 argv[1] 为目录（probe_args 约定是 png）
        for (int i = 1; i < argc; ++i) {
            if (strcmp(argv[i], "--dark") == 0) dark = true;
            else if (strcmp(argv[i], "--anim") == 0) anim = true;
            else out_dir = QString::fromLocal8Bit(argv[i]);
        }
    }
    if (out_dir.isEmpty()) {
        fprintf(stderr, "用法: %s <out_dir> [--dark] [--anim]\n", argv[0]);
        return 1;
    }
    QDir().mkpath(out_dir);

    DApplication app(argc, argv);
    if (anim) {
        DGuiApplicationHelper::instance()->setAttribute(DGuiApplicationHelper::HasAnimations, true);
    }
    probe_set_theme(dark);
    printf("HasAnimations=%d dark=%d anim=%d\n",
           DGuiApplicationHelper::instance()->testAttribute(DGuiApplicationHelper::HasAnimations),
           int(dark), int(anim));

    const char *suffix = dark ? "dark" : "light";
    const char *sub = anim ? "anim/" : "";
    QDir().mkpath(out_dir + "/" + sub);

    auto *par = new DWidget;
    par->setFixedSize(600, 400);
    par->setAutoFillBackground(true);
    par->show();
    par->activateWindow();
    {
        QElapsedTimer t;
        t.start();
        while (t.elapsed() < 250) app.processEvents();
    }

    // 临时消息：19 字文本 → QLabel 160（9pt） / 178（12pt 拉伸 +18）
    auto *tr = new DFloatingMessage(DFloatingMessage::TransientType);
    tr->setAttribute(Qt::WA_DeleteOnClose);
    tr->setIcon(par->style()->standardIcon(QStyle::SP_MessageBoxWarning));
    tr->setMessage(QString::fromUtf8("成功添加到\"校园民谣\""));
    DMessageManager::instance()->sendMessage(par, tr);

    // 常驻消息：icon + text + DPushButton + close
    auto *res = new DFloatingMessage(DFloatingMessage::ResidentType);
    res->setIcon(par->style()->standardIcon(QStyle::SP_MessageBoxWarning));
    res->setMessage(QString::fromUtf8("磁盘中的原文件已被修改，是否重新输入？"));
    res->setWidget(new DPushButton(QString::fromUtf8("重新载入")));

    auto pump = [&](int ms) {
        QElapsedTimer t;
        t.start();
        while (t.elapsed() < ms) app.processEvents();
    };

    QTimer::singleShot(400, [&]() {
        pump(200);
        printf("=== transient (%s%s) ===\n", suffix, anim ? ",anim" : "");
        dump_widget("transient", tr);
        dump_shadow(tr, "transient");
        tr->grab().save(out_dir + "/" + sub + QString("msg-transient-%1.png").arg(suffix));
        par->grab().save(out_dir + "/" + sub + QString("par-transient-%1.png").arg(suffix));
        for (QWidget *c : par->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly)) {
            printf("  par-child '%s' %s geom=(%d,%d %dx%d) cm=(%d,%d,%d,%d)\n",
                   qPrintable(c->objectName()), c->metaObject()->className(), c->x(), c->y(),
                   c->width(), c->height(), c->contentsMargins().left(),
                   c->contentsMargins().top(), c->contentsMargins().right(),
                   c->contentsMargins().bottom());
            if (auto *lay = c->layout()) {
                for (int i = 0; i < lay->count(); ++i)
                    if (QWidget *w = lay->itemAt(i)->widget())
                        printf("    item %d: %s geom=(%d,%d %dx%d)\n", i,
                               w->metaObject()->className(), w->x(), w->y(), w->width(), w->height());
            }
        }
    });

    QTimer::singleShot(1800, [&]() {
        DMessageManager::instance()->sendMessage(par, res);
    });

    QTimer::singleShot(3000, [&]() {
        pump(200);
        printf("=== resident (%s%s) ===\n", suffix, anim ? ",anim" : "");
        dump_widget("resident", res);
        dump_shadow(res, "resident");
        dump_close(res);
        res->grab().save(out_dir + "/" + sub + QString("msg-resident-%1.png").arg(suffix));
        par->grab().save(out_dir + "/" + sub + QString("par-resident-%1.png").arg(suffix));
        for (QWidget *c : par->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly)) {
            printf("  par-child '%s' geom=(%d,%d %dx%d) cm=(%d,%d,%d,%d)\n",
                   qPrintable(c->objectName()), c->x(), c->y(), c->width(), c->height(),
                   c->contentsMargins().left(), c->contentsMargins().top(),
                   c->contentsMargins().right(), c->contentsMargins().bottom());
            if (auto *lay = c->layout()) {
                for (int i = 0; i < lay->count(); ++i)
                    if (QWidget *w = lay->itemAt(i)->widget())
                        printf("    item %d: %s geom=(%d,%d %dx%d)\n", i,
                               w->metaObject()->className(), w->x(), w->y(), w->width(), w->height());
            }
        }
        app.quit();
    });
    return app.exec();
}
