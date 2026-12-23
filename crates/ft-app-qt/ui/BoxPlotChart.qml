import QtQuick
import QtQuick.Layouts

// 箱线图：五数统计 + Tukey 离群点。分组方式（按文件 / 按 site）由属性栏
// 的 boxGroup 决定，经 window.chartData 中的 byFile / bySite 切换渲染。
Item {
    id: page
    property bool themeDark: Theme.dark
    required property var chartData
    required property string groupBy
    property bool showLimits: true
    property string tool: "pan"
    property int resetToken: 0

    readonly property var boxes: {
        if (!page.chartData) return [];
        return page.groupBy === "site"
            ? (page.chartData.bySite || [])
            : (page.chartData.byFile || []);
    }

    property string effectiveTool: page.tool === "zoom" ? "zoom" : "pan"

    property real viewXMin: 0
    property real viewXMax: 1
    property real viewYMin: 0
    property real viewYMax: 1
    property bool banding: false
    property real bandX0: 0
    property real bandY0: 0
    property real bandX1: 0
    property real bandY1: 0
    property real panX0: 0
    property real panY0: 0
    property real panDataX0: 0
    property real panDataY0: 0
    property real panWidth: 1
    property real panHeight: 1

    readonly property string itemTitle: {
        var name = page.chartData && page.chartData.itemName ? page.chartData.itemName : "箱线图";
        return name;
    }
    readonly property string summaryText: {
        var mode = page.groupBy === "site" ? "按 Site" : "按文件";
        return mode + " · " + page.boxes.length + " 组";
    }

    function plotRect() {
        return {
            x: 56,
            y: 16,
            w: Math.max(16, canvas.width - 72),
            h: Math.max(16, canvas.height - 56)
        };
    }

    // 直接从 chartData 取当前分组，避免 groupBy 变更时 page.boxes 绑定
    // 尚未求值导致视图范围按上一分组（例如 1 个文件）计算。
    function currentBoxes() {
        if (!page.chartData) return [];
        return page.groupBy === "site"
            ? (page.chartData.bySite || [])
            : (page.chartData.byFile || []);
    }

    function valueRange() {
        var lo = Infinity, hi = -Infinity;
        var list = page.currentBoxes();
        for (var i = 0; i < list.length; ++i) {
            var b = list[i];
            var vals = [b.whislo, b.whishi, b.min, b.max];
            for (var j = 0; j < vals.length; ++j) {
                var v = vals[j];
                if (typeof v === "number" && isFinite(v)) {
                    lo = Math.min(lo, v);
                    hi = Math.max(hi, v);
                }
            }
            if (page.showLimits) {
                var lims = [b.lower, b.upper];
                for (var m = 0; m < lims.length; ++m) {
                    if (typeof lims[m] === "number" && isFinite(lims[m])) {
                        lo = Math.min(lo, lims[m]);
                        hi = Math.max(hi, lims[m]);
                    }
                }
            }
            var outs = b.outliers || [];
            for (var k = 0; k < outs.length; ++k) {
                if (isFinite(outs[k].value)) {
                    lo = Math.min(lo, outs[k].value);
                    hi = Math.max(hi, outs[k].value);
                }
            }
        }
        if (lo === Infinity) return [0, 1];
        if (lo === hi) { lo -= 1; hi += 1; }
        var pad = (hi - lo) * 0.08;
        return [lo - pad, hi + pad];
    }

    function resetView() {
        var range = page.valueRange();
        var list = page.currentBoxes();
        page.viewXMin = 0;
        page.viewXMax = Math.max(1, list.length);
        page.viewYMin = range[0];
        page.viewYMax = range[1];
        canvas.requestPaint();
    }

    function resetChartView() {
        page.banding = false;
        page.resetView();
    }

    function zoomAt(px, py, factor) {
        var r = page.plotRect();
        if (px < r.x || px > r.x + r.w || py < r.y || py > r.y + r.h) return;
        var ax = page.viewXMin + (px - r.x) / r.w * (page.viewXMax - page.viewXMin);
        var ay = page.viewYMax - (py - r.y) / r.h * (page.viewYMax - page.viewYMin);
        var width = (page.viewXMax - page.viewXMin) * factor;
        var height = (page.viewYMax - page.viewYMin) * factor;
        page.viewXMin = ax - (ax - page.viewXMin) * factor;
        page.viewXMax = page.viewXMin + width;
        page.viewYMin = ay - (ay - page.viewYMin) * factor;
        page.viewYMax = page.viewYMin + height;
        canvas.requestPaint();
    }

    function niceStep(span, target) {
        var raw = span / Math.max(1, target);
        var mag = Math.pow(10, Math.floor(Math.log10(raw)));
        var norm = raw / mag;
        var step = norm <= 1 ? 1 : (norm <= 2 ? 2 : (norm <= 5 ? 5 : 10));
        return step * mag;
    }

    function fmt(v) {
        if (typeof v !== "number" || !isFinite(v)) return "";
        var a = Math.abs(v);
        if (a >= 1e6 || (a > 0 && a < 1e-3)) return v.toExponential(2);
        return Math.round(v * 1000) / 1000 + "";
    }

    function yOf(v, r) {
        return r.y + r.h - (v - page.viewYMin) / (page.viewYMax - page.viewYMin) * r.h;
    }

    function draw() {
        var ctx = canvas.getContext("2d");
        ctx.clearRect(0, 0, canvas.width, canvas.height);
        ctx.fillStyle = Theme.bgContent;
        ctx.fillRect(0, 0, canvas.width, canvas.height);
        ctx.font = "11px 'Microsoft YaHei UI'";

        var list = page.currentBoxes();
        if (list.length === 0) {
            ctx.fillStyle = Theme.textTertiary;
            ctx.textAlign = "center";
            ctx.textBaseline = "middle";
            ctx.fillText("当前测试项没有可绘制的箱线图数据", canvas.width / 2, canvas.height / 2);
            return;
        }
        var r = page.plotRect();
        if (page.viewXMax <= page.viewXMin || page.viewYMax <= page.viewYMin) return;
        var xSpan = page.viewXMax - page.viewXMin;
        var ySpan = page.viewYMax - page.viewYMin;
        var slotWidth = r.w / xSpan;

        // Y grid + ticks.
        var yStep = page.niceStep(ySpan, 5);
        ctx.textAlign = "right";
        ctx.textBaseline = "middle";
        var y0 = Math.ceil(page.viewYMin / yStep) * yStep;
        for (var g = y0; g <= page.viewYMax; g += yStep) {
            var gy = page.yOf(g, r);
            if (gy < r.y || gy > r.y + r.h) continue;
            ctx.strokeStyle = Theme.grid;
            ctx.lineWidth = 1;
            ctx.beginPath();
            ctx.moveTo(r.x, gy);
            ctx.lineTo(r.x + r.w, gy);
            ctx.stroke();
            ctx.fillStyle = Theme.textTertiary;
            ctx.fillText(page.fmt(g), r.x - 6, gy);
        }

        var boxW = Math.min(48, slotWidth * 0.55);
        for (var i = 0; i < list.length; ++i) {
            var b = list[i];
            var cx = r.x + (i + 0.5 - page.viewXMin) / xSpan * r.w;
            if (cx < r.x - slotWidth || cx > r.x + r.w + slotWidth) continue;
            var color = Theme.chartPalette[i % Theme.chartPalette.length];

            // Per-box spec lines (each file / site keeps its own limits).
            if (page.showLimits) {
                var specs = [b.lower, b.upper];
                for (var s = 0; s < specs.length; ++s) {
                    var sv = specs[s];
                    if (typeof sv !== "number" || !isFinite(sv)) continue;
                    var sy = page.yOf(sv, r);
                    if (sy < r.y || sy > r.y + r.h) continue;
                    ctx.strokeStyle = "#B25000";
                    ctx.setLineDash([4, 3]);
                    ctx.lineWidth = 1;
                    ctx.beginPath();
                    ctx.moveTo(cx - boxW / 2 - 4, sy);
                    ctx.lineTo(cx + boxW / 2 + 4, sy);
                    ctx.stroke();
                    ctx.setLineDash([]);
                }
            }

            var hasStats = typeof b.q1 === "number" && isFinite(b.q1)
                && typeof b.q3 === "number" && isFinite(b.q3);
            if (hasStats) {
                var yQ1 = page.yOf(b.q1, r);
                var yQ3 = page.yOf(b.q3, r);
                var yMed = page.yOf(b.median, r);
                var wlo = typeof b.whislo === "number" && isFinite(b.whislo) ? b.whislo : b.min;
                var whi = typeof b.whishi === "number" && isFinite(b.whishi) ? b.whishi : b.max;
                var yMin = page.yOf(wlo, r);
                var yMax = page.yOf(whi, r);

                // Whiskers stop inside the fences; outliers are drawn separately.
                ctx.strokeStyle = color;
                ctx.lineWidth = 1.2;
                ctx.beginPath();
                ctx.moveTo(cx, yMin);
                ctx.lineTo(cx, yMax);
                ctx.moveTo(cx - boxW / 4, yMin);
                ctx.lineTo(cx + boxW / 4, yMin);
                ctx.moveTo(cx - boxW / 4, yMax);
                ctx.lineTo(cx + boxW / 4, yMax);
                ctx.stroke();

                // Box body.
                ctx.fillStyle = color;
                ctx.globalAlpha = 0.28;
                ctx.fillRect(cx - boxW / 2, yQ3, boxW, Math.max(1, yQ1 - yQ3));
                ctx.globalAlpha = 1;
                ctx.strokeStyle = color;
                ctx.lineWidth = 1.4;
                ctx.strokeRect(cx - boxW / 2, yQ3, boxW, Math.max(1, yQ1 - yQ3));

                // Median line.
                ctx.strokeStyle = Theme.markMagenta;
                ctx.lineWidth = 2;
                ctx.beginPath();
                ctx.moveTo(cx - boxW / 2, yMed);
                ctx.lineTo(cx + boxW / 2, yMed);
                ctx.stroke();
            }

            // Outliers as small circles.
            var outs = b.outliers || [];
            ctx.beginPath();
            for (var k = 0; k < outs.length; ++k) {
                var ov = outs[k].value;
                if (!isFinite(ov)) continue;
                var oy = page.yOf(ov, r);
                if (oy < r.y || oy > r.y + r.h) continue;
                var jx = cx + ((k % 5) - 2) * 3;
                ctx.moveTo(jx + 2.6, oy);
                ctx.arc(jx, oy, 2.6, 0, Math.PI * 2);
            }
            ctx.fillStyle = color;
            ctx.fill();

            // X label.
            ctx.fillStyle = Theme.textSecondary;
            ctx.textAlign = "center";
            ctx.textBaseline = "top";
            var label = b.label || "";
            if (label.length > 12) label = label.substring(0, 11) + "…";
            ctx.fillText(label, cx, r.y + r.h + 8);
        }

        // Frame.
        ctx.strokeStyle = Theme.border;
        ctx.lineWidth = 1;
        ctx.strokeRect(r.x, r.y, r.w, r.h);
    }

    onChartDataChanged: page.resetView()
    onGroupByChanged: page.resetView()
    onShowLimitsChanged: { page.resetView(); canvas.requestPaint(); }
    onResetTokenChanged: page.resetChartView()
    onWidthChanged: canvas.requestPaint()
    onHeightChanged: canvas.requestPaint()
    onThemeDarkChanged: canvas.requestPaint()

    Component.onCompleted: page.resetView()

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: Theme.topBarHeight
            color: Theme.bgContent
            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                height: 1
                color: Theme.separator
            }
            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: Theme.spaceLg
                anchors.rightMargin: Theme.spaceLg
                spacing: Theme.spaceMd
                Text {
                    text: "箱线图"
                    font.pixelSize: Theme.fsLabel
                    font.bold: true
                    color: Theme.textPrimary
                }
                Text {
                    Layout.fillWidth: true
                    text: page.itemTitle + " · " + page.summaryText
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textTertiary
                    elide: Text.ElideRight
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: Theme.bgContent
            Canvas {
                id: canvas
                anchors.fill: parent
                onPaint: page.draw()
                Component.onCompleted: requestPaint()
            }
            MouseArea {
                anchors.fill: parent
                hoverEnabled: true
                acceptedButtons: Qt.LeftButton
                cursorShape: page.effectiveTool === "pan" ? Qt.OpenHandCursor : Qt.CrossCursor
                onPressed: function (mouse) {
                    page.bandX0 = mouse.x; page.bandY0 = mouse.y;
                    page.bandX1 = mouse.x; page.bandY1 = mouse.y;
                    if (page.effectiveTool === "pan") {
                        page.panX0 = mouse.x; page.panY0 = mouse.y;
                        page.panDataX0 = page.viewXMin; page.panDataY0 = page.viewYMin;
                        page.panWidth = page.viewXMax - page.viewXMin;
                        page.panHeight = page.viewYMax - page.viewYMin;
                        return;
                    }
                    page.banding = true;
                }
                onPositionChanged: function (mouse) {
                    if (pressed && page.effectiveTool === "pan") {
                        var r = page.plotRect();
                        var dx = (mouse.x - page.panX0) / r.w * page.panWidth;
                        var dy = (mouse.y - page.panY0) / r.h * page.panHeight;
                        page.viewXMin = page.panDataX0 - dx;
                        page.viewXMax = page.viewXMin + page.panWidth;
                        page.viewYMin = page.panDataY0 + dy;
                        page.viewYMax = page.viewYMin + page.panHeight;
                        canvas.requestPaint();
                        return;
                    }
                    if (pressed) {
                        page.bandX1 = mouse.x; page.bandY1 = mouse.y;
                        canvas.requestPaint();
                    }
                }
                onReleased: function (mouse) {
                    if (page.effectiveTool === "pan") { page.banding = false; return; }
                    var r = page.plotRect();
                    var dx = Math.abs(page.bandX1 - page.bandX0);
                    var dy = Math.abs(page.bandY1 - page.bandY0);
                    if (dx > 4 && dy > 4) {
                        var xStart = page.viewXMin + (Math.min(page.bandX0, page.bandX1) - r.x) / r.w * (page.viewXMax - page.viewXMin);
                        var xEnd = page.viewXMin + (Math.max(page.bandX0, page.bandX1) - r.x) / r.w * (page.viewXMax - page.viewXMin);
                        var yEnd = page.viewYMax - (Math.min(page.bandY0, page.bandY1) - r.y) / r.h * (page.viewYMax - page.viewYMin);
                        var yStart = page.viewYMax - (Math.max(page.bandY0, page.bandY1) - r.y) / r.h * (page.viewYMax - page.viewYMin);
                        if (xEnd > xStart && yEnd > yStart) {
                            page.viewXMin = xStart; page.viewXMax = xEnd;
                            page.viewYMin = yStart; page.viewYMax = yEnd;
                        }
                    }
                    page.banding = false;
                    canvas.requestPaint();
                }
                onDoubleClicked: page.resetChartView()
                onWheel: function (wheel) {
                    wheel.accepted = true;
                    page.zoomAt(wheel.x, wheel.y, wheel.angleDelta.y > 0 ? 0.85 : 1.15);
                }
            }
        }
    }
}
