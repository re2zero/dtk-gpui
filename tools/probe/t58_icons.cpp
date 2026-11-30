// t58_icons.cpp —— T58 Icons 页真值探针。
//
// 用法：t58_icons <outdir> [--dark]
//
// 输出：
//  - dci-<name>-1x.png / dci-<name>-2x.png：与 gallery Icons 页同名单的 12 个 bloom
//    DCI（亮=bloom / 暗=bloom-dark），DDciIcon::pixmap(dpr, 32, theme, Normal)；
//    1x 用于逐像素对齐，2x（HiDPI iconSize 32 → 64 物理）用于验证「逻辑尺寸匹配」。
//  - dci 结构/缩放路径日志：/96/<mode.<theme>>/3/1.webp 的 native 尺寸与
//    QImageReader ScaledSize 支持（判断 Qt 是解码时缩放还是 QImage::scaled 平滑缩放）。
//  - roles.dci + roles-<palette|raw>.png：合成 4 层 DCI，第 1..4 层分别绑定
//    Foreground/Background/HighlightForeground/Highlight 角色；验证 palette 4 角色着色。
//  - svg-<name>.png：与 gallery Icons 页同源的 XDG SVG（24px），DIconTheme::findQIcon
//    → XdgIconProxyEngine（ColorScheme 替换）在亮/暗两态下的真值。
//  - svg-qt-<name>.png：QIcon::fromTheme 直读（不注入 ColorScheme）对照，用于确认
//    代理引擎是否生效（应当保留 SVG 内嵌 #536076）。

#include "probe_lib.h"

#include <ddciicon.h>
#include <ddciiconpalette.h>
#include <ddcifile.h>
#include <dicontheme.h>

#include <QBuffer>
#include <QDataStream>
#include <QDir>
#include <QFileInfo>
#include <QIcon>
#include <QImageReader>
#include <QPainter>

DCORE_USE_NAMESPACE
DGUI_USE_NAMESPACE

static void savePixmap(const QPixmap &pm, const QString &path)
{
    QImage img = pm.toImage().convertToFormat(QImage::Format_ARGB32);
    img.save(path);
}

static QByteArray makeWebp(const QImage &img)
{
    QByteArray data;
    QBuffer buf(&data);
    buf.open(QIODevice::WriteOnly);
    img.save(&buf, "WEBP", 90);
    buf.close();
    return data;
}

// 合成 4 层 DCI：节点 /32，normal.light/normal.dark，scale 1，每层一条竖带，
// prior 1..4 分别绑定角色 0/1/2/3。
static bool build_role_dci(const QString &path)
{
    DDciFile df;
    for (const char *mode : {"/32", "/32/normal.light", "/32/normal.dark",
                             "/32/normal.light/1", "/32/normal.dark/1"}) {
        if (!df.mkdir(QString::fromLatin1(mode))) {
            fprintf(stderr, "mkdir %s failed: %s\n", mode, qPrintable(df.lastErrorString()));
            return false;
        }
    }
    // 每层：32x32 透明画布上第 i 条 8px 竖带，白色不透明（蒙版）
    for (int i = 0; i < 4; ++i) {
        QImage layer(32, 32, QImage::Format_ARGB32);
        layer.fill(Qt::transparent);
        for (int y = 0; y < 32; ++y)
            for (int x = i * 8; x < (i + 1) * 8; ++x)
                layer.setPixelColor(x, y, QColor(255, 255, 255, 255));
        QByteArray data = makeWebp(layer);
        if (data.isEmpty()) {
            fprintf(stderr, "webp encode layer %d failed\n", i);
            return false;
        }
        for (const char *mode : {"normal.light", "normal.dark"}) {
            QString p = QStringLiteral("/32/%1/1/%2.%3.webp").arg(mode).arg(i + 1).arg(i);
            if (!df.writeFile(p, data)) {
                fprintf(stderr, "writeFile %s failed: %s\n", qPrintable(p), qPrintable(df.lastErrorString()));
                return false;
            }
        }
    }
    if (!df.writeToFile(path)) {
        fprintf(stderr, "writeToFile failed\n");
        return false;
    }
    return true;
}

int main(int argc, char **argv)
{
    QString outdir;
    bool dark = false;
    for (int i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "--dark") == 0)
            dark = true;
        else if (outdir.isEmpty())
            outdir = QString::fromLocal8Bit(argv[i]);
    }
    if (outdir.isEmpty()) {
        fprintf(stderr, "用法: %s <outdir> [--dark]\n", argv[0]);
        return 2;
    }
    DApplication app(argc, argv);
    app.setApplicationName("t58-icons");
    QDir().mkpath(outdir);
    probe_set_theme(dark);
    qInfo() << "palette dark?" << (DGuiApplicationHelper::instance()->paletteType() == DGuiApplicationHelper::DarkType);

    const DDciIcon::Theme theme = dark ? DDciIcon::Dark : DDciIcon::Light;
    const QString themeDir = dark ? "/usr/share/dsg/icons/bloom-dark" : "/usr/share/dsg/icons/bloom";
    const QString modeName = dark ? "normal.dark" : "normal.light";

    // 与 gallery system_icon_samples() 同名同序：bloom 目录排序、长名过滤、前 12 个。
    QStringList all;
    for (const QFileInfo &fi : QDir("/usr/share/dsg/icons/bloom").entryInfoList({"*.dci"}, QDir::Files, QDir::Name))
        all << fi.completeBaseName();
    QStringList names;
    for (const QString &n : all)
        if (n.size() < 40 && names.size() < 12)
            names << n;
    qInfo() << "dci names:" << names;

    for (const QString &n : names) {
        QString path = themeDir + "/" + n + ".dci";
        if (!QFileInfo::exists(path))
            path = "/usr/share/dsg/icons/" + n + ".dci";
        DDciIcon icon(path);
        if (icon.isNull()) {
            qWarning() << "DCI null:" << n << path;
            continue;
        }
        QPixmap pm1 = icon.pixmap(1.0, 32, theme, DDciIcon::Normal);
        savePixmap(pm1, outdir + "/dci-" + n + "-1x.png");
        QPixmap pm2 = icon.pixmap(2.0, 32, theme, DDciIcon::Normal);
        savePixmap(pm2, outdir + "/dci-" + n + "-2x.png");
        qInfo().nospace() << "  " << n << " pm1=" << pm1.size() << " dpr=" << pm1.devicePixelRatio()
                          << " pm2=" << pm2.size() << " dpr=" << pm2.devicePixelRatio()
                          << " sizes=" << icon.availableSizes(theme)
                          << " actual32=" << icon.actualSize(32, theme);
    }

    // 结构 + 解码缩放路径（第一个图标）：/96/<mode>/<scale>/<layer>
    if (!names.isEmpty()) {
        QString path = themeDir + "/" + names[0] + ".dci";
        if (!QFileInfo::exists(path))
            path = "/usr/share/dsg/icons/" + names[0] + ".dci";
        DDciFile df(path);
        QString dir = "/96/" + modeName;
        QStringList scales = df.list(dir, true);  // onlyFileName：只取段名
        qInfo() << "structure" << path << "sizes" << df.list("/", true) << "mode dirs" << df.list("/96", true)
                << "scales" << scales;
        for (const QString &s : scales) {
            QString scaleDir = dir + "/" + s;
            QStringList layers = df.list(scaleDir, true);
            for (const QString &l : layers) {
                QByteArray data = df.dataRef(scaleDir + "/" + l);
                // 原始 webp 落盘，供 Rust 侧/离线核对解码与缩放
                QString base = outdir + "/layer-" + names[0] + "-" + s + "-" + l;
                {
                    QFile f(base + ".webp");
                    if (f.open(QIODevice::WriteOnly))
                        f.write(data);
                }
                QBuffer buf(&data);
                buf.open(QIODevice::ReadOnly);
                QImageReader rd(&buf, "webp");
                const QSize native = rd.size();
                const bool scaledSupported = rd.supportsOption(QImageIOHandler::ScaledSize);
                qInfo().nospace() << "  layer " << scaleDir << "/" << l << " native=" << native
                                  << " scaledSizeSupported=" << scaledSupported;
                // 三条参照：原始解码 / 显式 smooth 缩放 / 解码器 ScaledSize
                QBuffer b1(&data);
                b1.open(QIODevice::ReadOnly);
                QImage raw;
                QImageReader r1(&b1, "webp");
                r1.read(&raw);
                raw.save(base + "-native.png");
                if (!raw.isNull()) {
                    raw.scaled(32, 32, Qt::KeepAspectRatio, Qt::SmoothTransformation)
                        .save(base + "-smooth32.png");
                }
                if (scaledSupported) {
                    QBuffer b2(&data);
                    b2.open(QIODevice::ReadOnly);
                    QImage scaledImg;
                    QImageReader r2(&b2, "webp");
                    r2.setScaledSize(QSize(32, 32));
                    r2.read(&scaledImg);
                    scaledImg.save(base + "-reader32.png");
                }
            }
        }
    }

    // 4 角色合成 DCI（亮暗都写，便于任一主题调用）
    const QString rolesPath = outdir + "/roles.dci";
    if (build_role_dci(rolesPath)) {
        DDciIcon ri(rolesPath);
        DDciIconPalette pal(QColor(255, 0, 0),          // Foreground 红
                            QColor(0, 255, 0),          // Background 绿
                            QColor(255, 255, 0),        // Highlight 黄（构造第 3 参）
                            QColor(0, 0, 255));         // HighlightForeground 蓝（第 4 参）
        QPixmap pmPal = ri.pixmap(1.0, 32, DDciIcon::Light, DDciIcon::Normal, pal);
        savePixmap(pmPal, outdir + "/roles-palette.png");
        QPixmap pmRaw = ri.pixmap(1.0, 32, DDciIcon::Light, DDciIcon::Normal);
        savePixmap(pmRaw, outdir + "/roles-raw.png");
        qInfo() << "roles pixmap" << pmPal.size() << "palette-quadrants expected R,G,Y,B (x=4,12,20,28)";
        QImage img = pmPal.toImage();
        for (int x : {4, 12, 20, 28})
            qInfo().nospace() << "  x=" << x << " y=16 rgb=" << img.pixelColor(x, 16).name();
    } else {
        qWarning() << "build_role_dci failed";
    }

    // 符号 DCI：root 级 dsg 图标（真实 palette role 0 绑定）。按
    // DDciIconEngine::dciPalettle 的默认调色板渲染（Foreground=windowText、
    // Background=window、Highlight=highlight、HighlightForeground=highlightedText）。
    const QStringList symNames = {
        "network-wireless-6-high-symbolic", "network-vpn-active-symbolic",
        "network-error-symbolic", "network-offline-symbolic", "keyboard-symbolic",
        "network-hotspot", "network-mobile-4g-on", "network-wired-symbolic",
    };
    {
        const QPalette qp = qApp->palette();
        DDciIconPalette defPal(qp.windowText().color(), qp.window().color(),
                               qp.highlight().color(), qp.highlightedText().color());
        qInfo() << "default dci palette: fg" << qp.windowText().color().name(QColor::HexArgb)
                << "bg" << qp.window().color().name() << "hl" << qp.highlight().color().name()
                << "hfg" << qp.highlightedText().color().name();
        for (const QString &n : symNames) {
            DDciIcon icon("/usr/share/dsg/icons/" + n + ".dci");
            if (icon.isNull()) {
                qInfo() << "sym null:" << n;
                continue;
            }
            QPixmap pm = icon.pixmap(1.0, 24, theme, DDciIcon::Normal, defPal);
            savePixmap(pm, outdir + "/sym-" + n + ".png");
            QPixmap rawPm = icon.pixmap(1.0, 24, theme, DDciIcon::Normal);
            savePixmap(rawPm, outdir + "/sym-raw-" + n + ".png");
        }
    }

    // XDG SVG 文件真值：gallery 的固定 14 名单（find_xdg_icon 语义：sizes ≥ 24
    // 升序、再 < 24 降序；bloom/actions 下全部命中 SVG）。用 QIcon(file) 直接
    // 渲染 = DTK followColorScheme=false 时的 raw 路径（内嵌 ColorScheme 原色）。
    const QStringList xdgNames = {
        "search", "media-eject-symbolic", "view-list-icons", "view-refresh",
        "media-playback-start", "media-seek-backward", "go-down", "folder-new",
        "go-next", "help-contents", "window-close", "document-save", "go-up",
        "media-playback-pause",
    };
    {
        const QString actions = "/usr/share/icons/bloom/actions";
        QStringList sizes;
        for (const QFileInfo &fi : QDir(actions).entryInfoList(QDir::Dirs | QDir::NoDotAndDotDot))
            if (fi.fileName().toUInt() > 0)
                sizes << fi.fileName();
        std::sort(sizes.begin(), sizes.end(), [](const QString &a, const QString &b) {
            return a.toUInt() < b.toUInt();
        });
        QStringList ordered;
        for (const QString &s : sizes)
            if (s.toUInt() >= 24)
                ordered << s;
        for (auto it = sizes.rbegin(); it != sizes.rend(); ++it)
            if (it->toUInt() < 24)
                ordered << *it;
        for (const QString &n : xdgNames) {
            QString path;
            for (const QString &s : ordered) {
                QString p = actions + "/" + s + "/" + n + ".svg";
                if (QFileInfo::exists(p)) {
                    path = p;
                    break;
                }
            }
            if (path.isEmpty()) {
                qInfo() << "xdg missing:" << n;
                continue;
            }
            QIcon icon(path);
            QPixmap pm = icon.pixmap(QSize(24, 24), QIcon::Normal, QIcon::Off);
            savePixmap(pm, outdir + "/xdg-" + n + ".png");
            qInfo() << "xdg" << n << path << pm.size();
        }
    }

    // XDG SVG：gallery SVG 行同源名单（存在即渲染）
    const QStringList svgNames = {
        "search", "media-eject-symbolic", "view-list-icons", "view-refresh",
        "go-down", "folder-new", "go-next", "help-contents", "window-close",
        "document-save", "go-up",
    };
    for (const QString &n : svgNames) {
        QIcon icon = DIconTheme::findQIcon(n);
        if (icon.isNull()) {
            qInfo() << "svg null (findQIcon):" << n;
            continue;
        }
        QPixmap pm = icon.pixmap(QSize(24, 24), QIcon::Normal, QIcon::Off);
        savePixmap(pm, outdir + "/svg-" + n + ".png");
        QIcon plain = QIcon::fromTheme(n);
        if (!plain.isNull()) {
            QPixmap pmq = plain.pixmap(QSize(24, 24), QIcon::Normal, QIcon::Off);
            savePixmap(pmq, outdir + "/svg-qt-" + n + ".png");
        }
        qInfo() << "svg" << n << "pm=" << pm.size() << "plain=" << (plain.isNull() ? QSize() : plain.pixmap(QSize(24,24)).size());
    }

    return 0;
}
