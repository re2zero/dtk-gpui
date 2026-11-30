// t50_about.cpp —— DAboutDialog / DLicenseDialog 逐像素真值（T50，M9 Dialog 页）。
//
// 用法：/tmp/probe/t50_about /tmp/probe/out50/light/about.png [--dark]
// 同目录输出 about.png / license.png；打印所有 QLabel/QScrollArea/QListView 几何、
// 字体像素尺寸与行高（对照 gallery 的 0.75/0.8 预览排版）。
//
// 内容与 gallery Dialog 页一致：
// - About：标题「关于深度终端」、产品图标 deepin-terminal 128、产品名「深度终端」、
//   版本 6.0.19、描述、网站「深度科技」、license「本程序遵循 GPL-3.0-or-later 授权协议发布。」
// - License：三组件 JSON（dtkwidget/dtkcore/Qt）+ LGPL 正文节选（search path 临时目录）。
#include "probe_lib.h"

#include <QAbstractButton>
#include <QApplication>
#include <QDebug>
#include <QElapsedTimer>
#include <QFontMetrics>
#include <QImage>
#include <QLabel>
#include <QLineEdit>
#include <QListView>
#include <QPainter>
#include <QScrollArea>
#include <QScreen>
#include <QVBoxLayout>

#include <daboutdialog.h>
#include <dlicensedialog.h>

DWIDGET_USE_NAMESPACE

static QWidget *g_last = nullptr;

static QImage grab_card(QWidget *w) {
    for (QWidget *k : w->findChildren<QWidget *>(QString(), Qt::FindDirectChildrenOnly)) {
        if (QString(k->metaObject()->className()).contains("Blur"))
            k->hide();
    }
    QPalette pal = w->palette();
    QColor win = pal.color(QPalette::Active, QPalette::Window);
    QImage img(w->size(), QImage::Format_ARGB32);
    img.fill(win);
    {
        QPainter p(&img);
        w->render(&p);
    }
    return img;
}

static void dump_widgets(QWidget *root, const char *tag) {
    printf("[%s] window=%dx%d\n", tag, root->width(), root->height());
    const auto kids = root->findChildren<QWidget *>();
    for (QWidget *k : kids) {
        QString cls = k->metaObject()->className();
        if (cls.contains("Blur") || cls.contains("DWindow") || cls.contains("DIconButton"))
            continue;
        QRect g = k->geometry();
        QString text;
        if (auto *l = qobject_cast<QLabel *>(k))
            text = l->text();
        else if (auto *v = qobject_cast<QListView *>(k))
            text = QString("rows=%1").arg(v->model() ? v->model()->rowCount() : -1);
        if (text.isEmpty() && !qobject_cast<QScrollArea *>(k) && !cls.contains("DListView") &&
            !cls.contains("QListView") && !cls.contains("QStackedWidget") &&
            !cls.contains("QScrollArea") && !cls.contains("QLabel"))
            continue;
        printf("  %-26s geo=(%d,%d %dx%d) vis=%d", cls.toLatin1().constData(), g.x(),
               g.y(), g.width(), g.height(), int(k->isVisible()));
        if (!text.isEmpty())
            printf(" text=%s", text.left(60).toUtf8().constData());
        if (auto *l = qobject_cast<QLabel *>(k)) {
            QFont f = l->font();
            QFontMetrics fm(f);
            printf(" font px=%d weight=%d fmH=%d ls=%d adv=%d wordwrap=%d",
                   f.pixelSize(), int(f.weight()), fm.height(), fm.lineSpacing(),
                   fm.horizontalAdvance(l->text()), int(l->wordWrap()));
        }
        printf("\n");
    }
    const auto views = root->findChildren<QListView *>();
    for (QListView *v : views) {
        if (!v->isVisible())
            continue;
        printf("  listview vis geo=(%d,%d %dx%d) rows=%d rowHint=%d\n", v->x(), v->y(),
               v->width(), v->height(), v->model() ? v->model()->rowCount() : -1,
               v->sizeHintForRow(0));
        if (v->model() && v->model()->rowCount() > 0) {
            QRect r = v->visualRect(v->model()->index(0, 0));
            printf("  listview row0 rect=(%d,%d %dx%d)\n", r.x(), r.y(), r.width(),
                   r.height());
        }
    }
}

static void finish(QWidget *w, const QString &png, const char *tag) {
    if (g_last && g_last != w)
        g_last->hide();
    g_last = w;
    w->show();
    w->activateWindow();
    w->raise();
    QElapsedTimer wait;
    wait.start();
    while (wait.elapsed() < 400)
        QApplication::processEvents();
    w->clearFocus();
    for (QWidget *k : w->findChildren<QWidget *>()) {
        if (k->hasFocus())
            k->clearFocus();
    }
    QApplication::processEvents();
    QImage img = grab_card(w);
    if (!img.save(png))
        fprintf(stderr, "保存失败 %s\n", png.toLocal8Bit().constData());
    else
        printf("saved %s %dx%d\n", png.toLocal8Bit().constData(), img.width(), img.height());
    dump_widgets(w, tag);
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t50-about");

    QString out = QStringLiteral("/tmp/probe/out50/light/about.png");
    bool dark = false;
    if (!probe_args(argc, argv, &out, &dark))
        return 1;
    probe_set_theme(dark);
    QString dir = out.section('/', 0, -2);
    printf("theme=%s dir=%s\n", dark ? "dark" : "light", dir.toLocal8Bit().constData());

    // ---- About（与 gallery about_demo 同内容，native 1.0）
    {
        DAboutDialog d;
        d.setWindowTitle(QStringLiteral("关于深度终端"));
        d.setProductIcon(QIcon::fromTheme("deepin-terminal"));
        d.setProductName(QStringLiteral("深度终端"));
        d.setVersion(QStringLiteral("6.0.19"));
        d.setDescription(QStringLiteral(
            "深度终端是深度科技为深度操作系统量身打造的终端模拟器，支持分屏、远程管理、"
            "自定义主题等特性。"));
        d.setWebsiteName(QStringLiteral("深度科技"));
        d.setWebsiteLink(QStringLiteral("https://www.deepin.org/"));
        d.setLicense(QStringLiteral("本程序遵循 GPL-3.0-or-later 授权协议发布。"));
        finish(&d, dir + "/about.png", "about");
        d.hide();
    }

    // ---- License（三组件 JSON + 临时 search path）
    {
        DLicenseDialog d;
        d.setLicenseSearchPath(dir + "/licenses");
        d.setContent(QByteArray(R"([
            {"name":"dtkwidget","version":"6.7.47","copyright":"Copyright (C) 2015-2026 UnionTech Software Technology Co., Ltd.","license":"LGPL-3.0-or-later"},
            {"name":"dtkcore","version":"6.7.47","copyright":"Copyright (C) 2015-2026 UnionTech Software Technology Co., Ltd.","license":"LGPL-3.0-or-later"},
            {"name":"Qt","version":"6.8.3","copyright":"Copyright (C) 2016 The Qt Company Ltd.","license":"LGPL-3.0-only"}
        ])"));
        printf("load=%d valid=%d\n", int(d.load()), int(d.isValid()));
        finish(&d, dir + "/license.png", "license");
        // 详情页：对列表首行发 clicked 信号（源码里 clicked → 设置 stacked 页 1）。
        if (QListView *v = d.findChild<QListView *>()) {
            if (v->model() && v->model()->rowCount() > 0) {
                QModelIndex idx = v->model()->index(0, 0);
                QMetaObject::invokeMethod(v, "clicked", Qt::DirectConnection,
                                          Q_ARG(QModelIndex, idx));
                QApplication::processEvents();
                finish(&d, dir + "/license-detail.png", "license-detail");
            }
        }
        d.hide();
    }
    return 0;
}
