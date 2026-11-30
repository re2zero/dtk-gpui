// t43_gallery_ref.cpp —— 与 gallery ListView 页同构的 Qt 参考图。
// 用法：/tmp/probe/t43_gallery_ref /tmp/probe/out43/gallery-ref.png [--dark]
// 三列 DListView 204×340（8 行），背景型 ClipCorner/Rounded/NoBackground，
// 选中第 2 行（index 1），父底 #F8F8F8/#252525。
#include "probe_lib.h"
#include <QDir>
#include <QElapsedTimer>
#include <QFileInfo>
#include <QPalette>
#include <QScrollBar>
#include <QStandardItemModel>
#include <dlistview.h>
#include <dstyleditemdelegate.h>

static DListView *mk(QWidget *c, int type, int x, int y) {
    auto *v = new DListView(c);
    v->setItemSize(QSize(204, 40));
    v->setBackgroundType(DStyledItemDelegate::BackgroundType(type));
    auto *m = new QStandardItemModel(v);
    for (int i = 1; i <= 8; ++i)
        m->appendRow(new QStandardItem(QStringLiteral("列表项 %1").arg(i)));
    v->setModel(m);
    v->setGeometry(x, y, 204, 340);
    v->setCurrentIndex(m->index(1, 0));
    return v;
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t43-gallery-ref");
    QString out = QStringLiteral("/tmp/probe/out43/gallery-ref.png");
    bool dark = false;
    if (!probe_args(argc, argv, &out, &dark))
        return 1;
    probe_set_theme(dark);
    QDir().mkpath(QFileInfo(out).absolutePath());
    QWidget c;
    c.setAutoFillBackground(true);
    c.resize(644, 340);
    QPalette pal = c.palette();
    pal.setColor(QPalette::Window, dark ? QColor(0x25, 0x25, 0x25) : QColor(0xF8, 0xF8, 0xF8));
    c.setPalette(pal);
    mk(&c, DStyledItemDelegate::ClipCornerBackground, 0, 0);
    mk(&c, DStyledItemDelegate::RoundedBackground, 220, 0);
    mk(&c, DStyledItemDelegate::NoBackground, 440, 0);
    for (QWidget *w : c.findChildren<QWidget *>())
        if (w != &c)
            w->show();
    c.show();
    c.activateWindow();
    c.raise();
    QElapsedTimer t;
    t.start();
    while (t.elapsed() < 250)
        QApplication::processEvents();
    c.clearFocus();
    QApplication::processEvents();
    probe_grab(&c, out, 644, 340);
    return 0;
}
