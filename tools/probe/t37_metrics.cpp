// t37_metrics.cpp —— 按钮字体度量真值：advance vs ink vs sizeHint，定位 px_pad。
// 用法：/tmp/probe/t37_metrics
#include "probe_lib.h"

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    DPushButton w(QStringLiteral("普通按钮"));
    w.show();
    QApplication::processEvents();
    QFont f = w.font();
    QFontMetrics fm(f);
    printf("font: family=%s pointSize=%f pixelSize=%d\n",
           f.family().toLocal8Bit().constData(),
           f.pointSizeF(), f.pixelSize());
    printf("advance(\"普通按钮\")=%d  tightBoundingRect width=%d  boundingRect width=%d  height=%d\n",
           fm.horizontalAdvance(QStringLiteral("普通按钮")),
           fm.tightBoundingRect(QStringLiteral("普通按钮")).width(),
           fm.boundingRect(QStringLiteral("普通按钮")).width(),
           fm.height());
    printf("sizeHint=%dx%d  minimumSizeHint=%dx%d\n",
           w.sizeHint().width(), w.sizeHint().height(),
           w.minimumSizeHint().width(), w.minimumSizeHint().height());
    // 对照：英文文本 + 不同字号的 CJK advance
    printf("advance(\"普通按钮\")@14px=%d @15px=%d @17px=%d\n",
           QFontMetrics(QFont(f.family(), 14)).horizontalAdvance(QStringLiteral("普通按钮")),
           QFontMetrics(QFont(f.family(), 15)).horizontalAdvance(QStringLiteral("普通按钮")),
           QFontMetrics(QFont(f.family(), 17)).horizontalAdvance(QStringLiteral("普通按钮")));
    // DSuggestButton / DWarningButton sizeHint（同文本长不同）
    DSuggestButton s(QStringLiteral("建议操作"));
    printf("suggest sizeHint=%dx%d  advance=%d\n",
           s.sizeHint().width(), s.sizeHint().height(),
           QFontMetrics(s.font()).horizontalAdvance(QStringLiteral("建议操作")));
    DWarningButton wv;
    wv.setText(QStringLiteral("危险操作"));
    printf("warning sizeHint=%dx%d  advance=%d\n",
           wv.sizeHint().width(), wv.sizeHint().height(),
           QFontMetrics(wv.font()).horizontalAdvance(QStringLiteral("危险操作")));
    return 0;
}
