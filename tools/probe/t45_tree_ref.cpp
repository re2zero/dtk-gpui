// t45_tree_ref.cpp —— 与 gallery Tree 页同构的 Qt 参考图（T45 oracle diff 用）。
// 用法：/tmp/probe/t45_tree_ref /tmp/probe/out45ref/ref-light.png [--dark]
// 布局坐标与 gallery 截图 1:1（容器 1000×700，控件放在与 gallery 页相同的
// 绝对坐标上；gallery 截图直接按同坐标裁剪对比）。
#include "probe_lib.h"

#include <QBoxLayout>
#include <QDir>
#include <QElapsedTimer>
#include <QFileInfo>
#include <QFrame>
#include <QGroupBox>
#include <QHeaderView>
#include <QLabel>
#include <QStandardItemModel>
#include <QTreeView>
#include <dbackgroundgroup.h>
#include <dsuggestbutton.h>
#include <dstyleditemdelegate.h>

static QFrame *mkrow(const QString &t, int w = -1) {
    auto *f = new QFrame;
    f->setFixedHeight(36);
    if (w > 0)
        f->setFixedWidth(w);
    auto *lab = new QLabel(t, f);
    lab->setStyleSheet("background:transparent; font-size:14px;");
    auto *fl = new QHBoxLayout(f);
    fl->setContentsMargins(10, 0, 10, 0);
    fl->addWidget(lab);
    return f;
}

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    app.setApplicationName("t45-tree-ref");
    QString out = QStringLiteral("/tmp/probe/out45ref/ref-light.png");
    bool dark = false;
    if (!probe_args(argc, argv, &out, &dark))
        return 1;
    // QHeaderView 只支持单一排序指示器：--sort2 把指示器放到段 2（Down），
    // 覆盖段 0 的 Up——gallery 双指示器陈列需两次抓图分段对照。
    bool sort2 = false;
    for (int i = 2; i < argc; ++i)
        if (QString::fromLocal8Bit(argv[i]) == QLatin1String("--sort2"))
            sort2 = true;
    probe_set_theme(dark);
    QDir().mkpath(QFileInfo(out).absolutePath());
    QWidget c;
    c.setAutoFillBackground(true);
    c.resize(1000, 700);
    QPalette pal = c.palette();
    pal.setColor(QPalette::Window, dark ? QColor(0x25, 0x25, 0x25) : QColor(0xF8, 0xF8, 0xF8));
    c.setPalette(pal);

    // ---- DGroupBox（gallery：280 宽、标题 网络、按钮 36、pt=25/pb=10/gap=8）----
    QGroupBox *gb = new QGroupBox(QStringLiteral("网络"), &c);
    gb->setGeometry(216, 136, 280, 116);
    auto *gl = new QVBoxLayout(gb);
    gl->setContentsMargins(10, 0, 10, 10);
    gl->setSpacing(8);
    auto *b1 = new DPushButton(QStringLiteral("有线连接"), gb);
    auto *b2 = new DSuggestButton(QStringLiteral("保存"), gb);
    b1->setFixedHeight(36);
    b2->setFixedHeight(36);
    gl->addWidget(b1);
    gl->addWidget(b2);

    // ---- DBackgroundGroup 垂直（280×109：2 行 36、margins 8、spacing 21）----
    auto *bgv = new DBackgroundGroup(new QVBoxLayout, &c);
    bgv->setItemMargins(QMargins(8, 8, 8, 8));
    bgv->layout()->addWidget(mkrow(QStringLiteral("蓝牙")));
    bgv->layout()->addWidget(mkrow(QStringLiteral("蓝牙设备可被发现")));
    bgv->setGeometry(520, 136, 280, 109);

    // ---- DBackgroundGroup 水平（202×52：3 行 48、margins 8）----
    auto *bgh = new DBackgroundGroup(new QHBoxLayout, &c);
    bgh->setItemMargins(QMargins(8, 8, 8, 8));
    bgh->layout()->addWidget(mkrow(QStringLiteral("自动"), 48));
    bgh->layout()->addWidget(mkrow(QStringLiteral("手动"), 48));
    bgh->layout()->addWidget(mkrow(QStringLiteral("禁用"), 48));
    bgh->setGeometry(216, 287, 202, 52);

    // ---- DTreeView（280×322 = 8 行×40 + 2px 框；展开 好友/工作、选中 安吉）----
    auto *model = new QStandardItemModel(&c);
    auto add = [&](QStandardItem *parent, const QString &t) {
        auto *it = new QStandardItem(t);
        if (parent)
            parent->appendRow(it);
        else
            model->appendRow(it);
        return it;
    };
    add(nullptr, QStringLiteral("新的朋友"));
    auto *grp = add(nullptr, QStringLiteral("群"));
    add(grp, QStringLiteral("Deepin 开发群"));
    auto *fr = add(nullptr, QStringLiteral("好友"));
    add(fr, QStringLiteral("张三"));
    auto *anj = add(fr, QStringLiteral("安吉"));
    auto *wk = add(fr, QStringLiteral("工作"));
    add(wk, QStringLiteral("Barbara"));
    auto *cl = add(nullptr, QStringLiteral("同学"));
    add(cl, QStringLiteral("Mae Atkins"));
    QTreeView *tree = new QTreeView(&c);
    tree->setModel(model);
    tree->setItemDelegate(new DStyledItemDelegate(tree));
    tree->setHeaderHidden(true);
    tree->setSelectionMode(QAbstractItemView::SingleSelection);
    tree->setEditTriggers(QAbstractItemView::NoEditTriggers);
    tree->expand(model->index(2, 0));               // 好友
    tree->expand(model->index(2, 0, model->index(2, 0)).sibling(2, 0)); // 工作
    tree->setCurrentIndex(anj->index());
    tree->setGeometry(520, 287, 280, 322);

    // ---- DHeaderView（480×32：段 150/120/100/90，sort Up/None/Down/None）----
    auto *hmodel = new QStandardItemModel(0, 4, &c);
    hmodel->setHeaderData(0, Qt::Horizontal, QStringLiteral("名称"));
    hmodel->setHeaderData(1, Qt::Horizontal, QStringLiteral("修改时间"));
    hmodel->setHeaderData(2, Qt::Horizontal, QStringLiteral("类型"));
    hmodel->setHeaderData(3, Qt::Horizontal, QStringLiteral("大小"));
    QHeaderView *header = new QHeaderView(Qt::Horizontal, &c);
    header->setModel(hmodel);
    header->setSectionsClickable(true);
    header->setSortIndicatorShown(true);
    if (sort2)
        header->setSortIndicator(2, Qt::DescendingOrder);
    else
        header->setSortIndicator(0, Qt::AscendingOrder);
    header->setStretchLastSection(false);
    header->resizeSection(0, 150);
    header->resizeSection(1, 120);
    header->resizeSection(2, 100);
    header->resizeSection(3, 90);
    header->setGeometry(216, 644, 480, 32);
    header->show();

    for (QWidget *w : c.findChildren<QWidget *>()) {
        if (w != &c && w != tree->header())
            w->show();
    }
    tree->header()->hide();
    c.show();
    c.activateWindow();
    c.raise();
    // 选中色按 Active 组（gpui 截图窗口恒激活）：树拿焦点 → State_Active
    tree->setFocus();
    QElapsedTimer t;
    t.start();
    while (t.elapsed() < 300)
        QApplication::processEvents();
    probe_grab(&c, out, 1000, 700);
    return 0;
}
