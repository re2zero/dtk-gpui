// smoke.cpp —— 探针工具链自检：一个 DPushButton 亮/暗抓图 + run 分析。
// 用法：/tmp/probe/smoke /tmp/probe/smoke-light.png ; /tmp/probe/smoke /tmp/probe/smoke-dark.png --dark
#include "probe_lib.h"

int main(int argc, char **argv) {
    DApplication app(argc, argv);
    QString out;
    bool dark = false;
    if (!probe_args(argc, argv, &out, &dark))
        return 2;
    probe_set_theme(dark);

    DPushButton btn(QStringLiteral("普通按钮"));
    btn.resize(120, 36);
    if (!probe_grab(&btn, out, 120, 36))
        return 1;

    // run 分析第 18 行（按钮中线：左右边框/圆角颜色变化点）
    probe_runs(out, 18, 18);
    return 0;
}
