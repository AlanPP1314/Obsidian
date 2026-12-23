pragma Singleton
import QtQuick
import QtQuick.Controls

// 语义令牌 + 主题切换：浅色 / 深色 / 跟随系统。
// 颜色使用响应式属性，切换 mode 后所有引用 Theme.* 的绑定会自动刷新。
// 半透明色一律写成 #AARRGGBB，避免 rgba() 字符串在不同渲染路径上的解析差异。
Item {
    id: theme
    visible: false
    width: 0
    height: 0

    property string mode: "light"

    SystemPalette {
        id: systemPalette
        colorGroup: SystemPalette.Active
    }

    function isDarkColor(color) {
        if (!color) {
            return false;
        }
        try {
            var r = color.r !== undefined ? color.r : 1;
            var g = color.g !== undefined ? color.g : 1;
            var b = color.b !== undefined ? color.b : 1;
            return (0.2126 * r + 0.7152 * g + 0.0722 * b) < 0.5;
        } catch (e) {
            return false;
        }
    }

    function setMode(value) {
        theme.mode = (value === "dark" || value === "system") ? value : "light";
    }

    readonly property bool dark: {
        if (theme.mode === "dark") {
            return true;
        }
        if (theme.mode === "system") {
            return theme.isDarkColor(systemPalette.window);
        }
        return false;
    }

    // ── 表面 ──────────────────────────────────────────────
    readonly property string bgWindow: theme.dark ? "#111214" : "#ECEEF1"
    readonly property string bgContent: theme.dark ? "#1B1D21" : "#FFFFFF"
    readonly property string bgSidebar: theme.dark ? "#E61B1D21" : "#B8F6F7F9"
    readonly property string bgDrawer: theme.dark ? "#1F2126" : "#F7F8FA"
    readonly property string bgRail: theme.dark ? "#181A1E" : "#DBF0F2F5"
    readonly property string bgToolbar: theme.dark ? "#1C1E22" : "#FAFBFC"
    readonly property string bgStatus: theme.dark ? "#1A1C20" : "#F7F8FA"
    readonly property string bgHover: theme.dark ? "#262A30" : "#F5F7FA"
    readonly property string bgPressed: theme.dark ? "#30353D" : "#EDF0F4"

    // ── 线条 ──────────────────────────────────────────────
    readonly property string border: theme.dark ? "#30343B" : "#E1E4E8"
    readonly property string borderStrong: theme.dark ? "#454B55" : "#D3D8DE"
    readonly property string separator: theme.dark ? "#2A2E35" : "#EBEDF0"
    readonly property string grid: theme.dark ? "#272B32" : "#EDEFF2"
    readonly property string axis: theme.dark ? "#7A8494" : "#9A9FA6"

    // ── 文字 ──────────────────────────────────────────────
    readonly property string textPrimary: theme.dark ? "#F2F4F7" : "#1D1D1F"
    readonly property string textSecondary: theme.dark ? "#C2C8D0" : "#5F5F64"
    readonly property string textTertiary: theme.dark ? "#9AA3AE" : "#6F6F75"

    // ── 强调与语义 ────────────────────────────────────────
    readonly property string accent: theme.dark ? "#4D9FFF" : "#0A7AFF"
    readonly property string accentText: theme.dark ? "#8CBFFF" : "#0060C7"
    readonly property string accentSoft: theme.dark ? "#334D9FFF" : "#1A0A7AFF"
    readonly property string warning: theme.dark ? "#F0A030" : "#B25000"
    readonly property string markMagenta: theme.dark ? "#FF4DA6" : "#E6007E"
    readonly property string dotPass: theme.dark ? "#4CC38A" : "#1F9D55"
    readonly property string dotFail: theme.dark ? "#F26B6B" : "#E5484D"

    // 多序列图表配色：低饱和，避免压过数据本身。
    readonly property var chartPalette: theme.dark ? [
        "#4D9FFF",
        "#4CC38A",
        "#E8A33D",
        "#A78BFA",
        "#2DD4BF",
        "#A3C24B",
        "#7C9CE6",
        "#9CA3AF"
    ] : [
        "#0A7AFF",
        "#1F9D55",
        "#B25000",
        "#7C5CBF",
        "#0E8A8A",
        "#7D8A2E",
        "#4E6BA8",
        "#6B7280"
    ]

    // ── 间距 ──────────────────────────────────────────────
    readonly property int spaceXs: 4
    readonly property int spaceSm: 8
    readonly property int spaceMd: 12
    readonly property int spaceLg: 16
    readonly property int spaceXl: 24

    // ── 字号 ──────────────────────────────────────────────
    readonly property int fsMicro: 10
    readonly property int fsSmall: 11
    readonly property int fsBody: 12
    readonly property int fsLabel: 13
    readonly property int fsKpi: 15
    readonly property int fsDisplay: 20

    // ── 圆角 ──────────────────────────────────────────────
    readonly property int radiusSm: 4
    readonly property int radius: 6
    readonly property int radiusLg: 8

    // ── 度量 ──────────────────────────────────────────────
    readonly property int topBarHeight: 44
    readonly property int statusBarHeight: 24
    readonly property int railWidth: 44
    readonly property int sidebarWidth: 272
    readonly property int inspectorWidth: 336
    readonly property int tabBarHeight: 34
    readonly property int panelHeaderHeight: 30
    readonly property int rowHeight: 30
    readonly property int controlHeight: 32

    // ── 图表标注 ──────────────────────────────────────────
    // 上下限标识使用固定有效小数位，与轴刻度的小数位逻辑分开，缩放后仍保持稳定。
    function formatLimit(value) {
        if (value === null || value === undefined || !isFinite(value)) {
            return "";
        }
        var magnitude = Math.abs(value);
        if (magnitude >= 100000 || (magnitude > 0 && magnitude < 0.001)) {
            return value.toExponential(2);
        }
        var decimals = magnitude >= 100 ? 1 : (magnitude >= 1 ? 3 : 4);
        return String(Number(value.toFixed(decimals)));
    }

    function limitTagWidth(ctx, text) {
        ctx.save();
        ctx.font = "11px 'Microsoft YaHei UI'";
        var width = Math.ceil(ctx.measureText(text).width) + 10;
        ctx.restore();
        return width;
    }

    // 在绘图区内绘制规格线标签；bounds 用于把标签限制在图表内部。
    function drawLimitTag(ctx, text, x, y, align, bounds) {
        if (!text) {
            return;
        }
        var width = limitTagWidth(ctx, text);
        var height = 18;
        var left = x;
        if (align === "right") {
            left = x - width;
        } else if (align === "center") {
            left = x - width / 2;
        }
        if (bounds) {
            left = Math.max(bounds.x + 3, Math.min(left, bounds.x + bounds.w - width - 3));
            y = Math.max(bounds.y + 3, Math.min(y, bounds.y + bounds.h - height - 3));
        }
        ctx.save();
        ctx.fillStyle = theme.dark ? "#F21B1D21" : "#F2FFFFFF";
        ctx.strokeStyle = theme.dark ? "#66F0A030" : "#66B25000";
        ctx.lineWidth = 1;
        ctx.fillRect(left, y, width, height);
        ctx.strokeRect(left + 0.5, y + 0.5, width - 1, height - 1);
        ctx.font = "11px 'Microsoft YaHei UI'";
        ctx.textAlign = "left";
        ctx.textBaseline = "middle";
        ctx.fillStyle = theme.warning;
        ctx.fillText(text, left + 5, y + height / 2 + 0.5);
        ctx.restore();
    }
}
