// t57_filedialog.cpp —— FileDialog 页真值探针（T57）：
//   QFileDialog 非 Qt 自绘（DontUseNativeDialog=false）→ DDE 平台主题
//   QDeepinFileDialogHelper 走 DBus 让 dde-file-dialog 服务显示真实 DDE 文件对话框。
//   探针只负责：打开对话框、设置模式/文件名/过滤器、打印窗口信息、保持存活供外壳
//   （tools/probe/t57_live.sh）用 wmctrl/xdotool/scrot 抓 1x 屏幕真值。
//
// 用法：
//   /tmp/probe/t57_filedialog --save   [--keep 8000]
//   /tmp/probe/t57_filedialog --open   [--keep 8000]
//   /tmp/probe/t57_filedialog --dir    [--keep 8000]
//   可选 --no-filter（无格式行，对齐 DFileDialog_1.png）
//   --dump  打印 QFileDialog 自身属性（模式/过滤器/选中文件）
//
// 说明：对话框实际窗口属于 dde-file-dialog 进程，探针拿不到它的 QWidget 树；
// 几何/像素由外壳脚本对窗口抓图后离线测量（与 collections golden 同口径）。
#include "probe_lib.h"

#include <QDir>
#include <QFileDialog>
#include <QTimer>

int main(int argc, char **argv)
{
    DApplication app(argc, argv);
    app.setApplicationName("t57_filedialog");
    DGuiApplicationHelper::instance()->setPaletteType(DGuiApplicationHelper::LightType);

    QFileDialog::AcceptMode accept = QFileDialog::AcceptSave;
    QFileDialog::FileMode fileMode = QFileDialog::AnyFile;
    QString mode = "--save";
    bool noFilter = false;
    int keepMs = 8000;
    bool dump = false;
    for (int i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "--save") == 0) {
            accept = QFileDialog::AcceptSave;
        } else if (strcmp(argv[i], "--open") == 0) {
            accept = QFileDialog::AcceptOpen;
            fileMode = QFileDialog::ExistingFile;
            mode = "--open";
        } else if (strcmp(argv[i], "--dir") == 0) {
            accept = QFileDialog::AcceptOpen;
            fileMode = QFileDialog::FileMode::Directory;
            mode = "--dir";
        } else if (strcmp(argv[i], "--no-filter") == 0) {
            noFilter = true;
        } else if (strcmp(argv[i], "--dump") == 0) {
            dump = true;
        } else if (strcmp(argv[i], "--keep") == 0 && i + 1 < argc) {
            keepMs = QString::fromLocal8Bit(argv[++i]).toInt();
        }
    }

    QFileDialog dlg;
    dlg.setAcceptMode(accept);
    dlg.setFileMode(fileMode);
    dlg.setDirectory(QDir::homePath());
    if (!noFilter) {
        dlg.setNameFilters({QStringLiteral("JPG (*.jpg)"),
                            QStringLiteral("PNG (*.png)"),
                            QStringLiteral("所有文件 (*)")});
        dlg.selectNameFilter(QStringLiteral("JPG (*.jpg)"));
    }
    if (accept == QFileDialog::AcceptSave) {
        dlg.selectFile(QStringLiteral("deepin_V20.jpg"));
    }
    dlg.setWindowTitle(QStringLiteral("保存文件"));
    dlg.setOption(QFileDialog::DontUseNativeDialog, false);
    dlg.setModal(false);

    if (dump) {
        printf("mode=%s accept=%d filemode=%d dir=%s filters=%s selected=%s\n",
               mode.toUtf8().constData(), int(accept), int(fileMode),
               dlg.directory().absolutePath().toUtf8().constData(),
               dlg.nameFilters().join(" | ").toUtf8().constData(),
               dlg.selectedNameFilter().toUtf8().constData());
    }

    dlg.show();
    QTimer::singleShot(600, [&dlg]() {
        printf("qt-dialog visible=%d geom=(%d,%d %dx%d) winid=%llx\n",
               dlg.isVisible(), dlg.x(), dlg.y(), dlg.width(), dlg.height(),
               (unsigned long long)dlg.winId());
        fflush(stdout);
        // 真实 UI 是 dde-file-dialog 进程的独立窗口；QFileDialog 本体不可见。
    });
    QTimer::singleShot(keepMs, &app, &QApplication::quit);
    return app.exec();
}
