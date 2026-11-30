// t37_box.cpp —— DButtonBox 成员尺寸真值：同图标 vs 混图标，定位 48×50 异常来源。
// 用法：/tmp/probe/t37_box
#include "probe_lib.h"
#include <QDir>

static void dump(DButtonBox &box, const char *label, const char *saveas = nullptr) {
    box.resize(box.sizeHint());
    box.show();
    QApplication::processEvents();
    QApplication::processEvents();
    printf("  after show: box=%dx%d\n", box.width(), box.height());
    printf("%s box sizeHint=%dx%d minSizeHint=%dx%d actual=%dx%d\n", label,
           box.sizeHint().width(), box.sizeHint().height(),
           box.minimumSizeHint().width(), box.minimumSizeHint().height(),
           box.width(), box.height());
    const QObjectList &kids = box.children();
    for (QObject *k : kids) {
        auto *b = qobject_cast<DButtonBoxButton*>(k);
        if (b)
            printf("  btn '%s' sizeHint=%dx%d actual=%dx%d iconSize=%dx%d iconActual=%dx%d\n",
                   b->text().isEmpty() ? "(icon)" : b->text().toLocal8Bit().constData(),
                   b->sizeHint().width(), b->sizeHint().height(),
                   b->width(), b->height(),
                   b->iconSize().width(), b->iconSize().height(),
                   b->icon().actualSize(QSize(64, 64)).width(),
                   b->icon().actualSize(QSize(64, 64)).height());
    }
    if (saveas) {
        QDir().mkpath(QStringLiteral("/tmp/probe/out92"));
        box.grab().save(QStringLiteral("/tmp/probe/out92/%1.png").arg(saveas));
        printf("  saved /tmp/probe/out92/%s.png\n", saveas);
    }
    box.close();
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    // 同图标
    DButtonBox boxA;
    boxA.setButtonList({
        new DButtonBoxButton(QIcon::fromTheme(QStringLiteral("search"))),
        new DButtonBoxButton(QIcon::fromTheme(QStringLiteral("search"))),
        new DButtonBoxButton(QIcon::fromTheme(QStringLiteral("search"))),
    }, false);
    dump(boxA, "A searchx3", "buttonboxA-light-normal");
    // 混图标（与首跑探针一致）
    DButtonBox boxB;
    boxB.setButtonList({
        new DButtonBoxButton(QIcon::fromTheme(QStringLiteral("search"))),
        new DButtonBoxButton(QIcon::fromTheme(QStringLiteral("list"))),
        new DButtonBoxButton(QIcon::fromTheme(QStringLiteral("ok"))),
    }, false);
    dump(boxB, "B search/list/ok");
    // gallery 实际用图
    DButtonBox boxC;
    boxC.setButtonList({
        new DButtonBoxButton(QIcon::fromTheme(QStringLiteral("search"))),
        new DButtonBoxButton(QIcon::fromTheme(QStringLiteral("grid"))),
        new DButtonBoxButton(QIcon::fromTheme(QStringLiteral("caret-up"))),
    }, false);
    dump(boxC, "C gallery icons", "buttonboxC-light-normal");
    return 0;
}
