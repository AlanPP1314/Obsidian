import QtQuick
import QtQuick.Layouts

// Site 分布：横轴为 Site 编号，每个点是一颗 Die 的测量值，与散点图共享工具与行标记。
Item {
    id: page
    property bool themeDark: Theme.dark
    required property var backend
    required property var chartData
    required property bool showLimits
    property string tool: "pan"
    property int resetToken: 0

    readonly property real pointRadius: 5.2
    readonly property real markExtraRadius: 1.8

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
    property real lastClickTime: 0
    property real lastClickX: 0
    property real lastClickY: 0
    property bool doubleClickReset: false
    property real pendingClickX: 0
    property real pendingClickY: 0
    property bool pendingMark: false
    property string dataSignature: ""

    function plotRect() {
        return {
            x: 56,
            y: 16,
            w: Math.max(16, canvas.width - 72),
            h: Math.max(16, canvas.height - 56)
        };
    }

    function sites() {
        return (page.chartData && page.chartData.sites) || [];
    }

    function bounds() {
        var min = Infinity;
        var max = -Infinity;
        var list = sites();
        for (var i = 0; i < list.length; ++i) {
            var values = list[i].values || [];
            for (var j = 0; j < values.length; ++j) {
                var value = values[j];
                if (!isFinite(value)) {
                    continue;
                }
                min = Math.min(min, value);
                max = Math.max(max, value);
            }
        }
        if (page.chartData.lower !== null && page.chartData.lower !== undefined) {
            min = Math.min(min, page.chartData.lower);
        }
        if (page.chartData.upper !== null && page.chartData.upper !== undefined) {
            max = Math.max(max, page.chartData.upper);
        }
        if (!isFinite(min) || !isFinite(max)) {
            return { min: 0, max: 1 };
        }
        if (Math.abs(max - min) < 1e-9) {
            return { min: min - 1, max: max + 1 };
        }
        var margin = (max - min) * 0.08;
        return { min: min - margin, max: max + margin };
    }

    function signature() {
        var list = sites();
        var parts = [];
        for (var i = 0; i < list.length; ++i) {
            parts.push(list[i].id + ":" + ((list[i].values || []).length));
        }
        return parts.join("|") + "|" + page.chartData.lower + "|" + page.chartData.upper;
    }

    function niceStep(span, target) {
        if (!(span > 0)) {
            return 1;
        }
        var rough = span / Math.max(1, target);
        var power = Math.pow(10, Math.floor(Math.log10(rough)));
        var normalized = rough / power;
        var factor = normalized <= 1 ? 1 : (normalized <= 2 ? 2 : (normalized <= 5 ? 5 : 10));
        return factor * power;
    }

    function formatValue(value, step) {
        var magnitude = Math.abs(value);
        if (magnitude >= 10000 || (magnitude > 0 && magnitude < 0.001)) {
            return value.toExponential(1);
        }
        var decimals = Math.max(0, Math.min(6, Math.ceil(-Math.log10(Math.max(step, 1e-9))) + 1));
        return value.toFixed(decimals);
    }

    function resetView() {
        var list = sites();
        var b = bounds();
        viewXMin = 0;
        viewXMax = Math.max(1, list.length);
        viewYMin = b.min;
        viewYMax = b.max;
        canvas.requestPaint();
    }

    function resetChartView() {
        page.pendingMark = false;
        page.lastClickTime = 0;
        page.banding = false;
        page.doubleClickReset = false;
        markTimer.stop();
        resetView();
    }

    function zoomAt(px, py, factor) {
        var r = page.plotRect();
        if (px < r.x || px > r.x + r.w || py < r.y || py > r.y + r.h) {
            return;
        }
        var ax = viewXMin + (px - r.x) / r.w * (viewXMax - viewXMin);
        var ay = viewYMax - (py - r.y) / r.h * (viewYMax - viewYMin);
        var width = (viewXMax - viewXMin) * factor;
        var height = (viewYMax - viewYMin) * factor;
        viewXMin = ax - (ax - viewXMin) * factor;
        viewXMax = viewXMin + width;
        viewYMin = ay - (ay - viewYMin) * factor;
        viewYMax = viewYMin + height;
        canvas.requestPaint();
    }

    function pointAt(px, py) {
        var r = page.plotRect();
        if (viewXMax <= viewXMin || viewYMax <= viewYMin) {
            return null;
        }
        var list = sites();
        var best = null;
        var hitRadius = page.pointRadius + 4;
        var bestDistance = hitRadius * hitRadius;
        for (var s = 0; s < list.length; ++s) {
            var center = r.x + (s + 0.5 - viewXMin) / (viewXMax - viewXMin) * r.w;
            var values = list[s].values || [];
            var rows = list[s].rows || [];
            var datasets = list[s].datasets || [];
            for (var k = 0; k < values.length; ++k) {
                var value = values[k];
                if (!isFinite(value) || rows[k] === undefined || datasets[k] === undefined) {
                    continue;
                }
                var jitter = ((k % 9) - 4) * 0.9;
                var x = center + jitter;
                var y = r.y + r.h - (value - viewYMin) / (viewYMax - viewYMin) * r.h;
                var dx = x - px;
                var dy = y - py;
                var distance = dx * dx + dy * dy;
                if (distance < bestDistance) {
                    bestDistance = distance;
                    best = { dataset: datasets[k], row: rows[k] };
                }
            }
        }
        return best;
    }

    function rowsInRect(x0, y0, x1, y1) {
        var r = page.plotRect();
        var points = [];
        var list = sites();
        for (var s = 0; s < list.length; ++s) {
            var center = r.x + (s + 0.5 - viewXMin) / (viewXMax - viewXMin) * r.w;
            var values = list[s].values || [];
            var siteRows = list[s].rows || [];
            var siteDatasets = list[s].datasets || [];
            for (var k = 0; k < values.length; ++k) {
                var value = values[k];
                if (!isFinite(value)) {
                    continue;
                }
                var jitter = ((k % 9) - 4) * 0.9;
                var x = center + jitter;
                var y = r.y + r.h - (value - viewYMin) / (viewYMax - viewYMin) * r.h;
                if (x >= x0 && x <= x1 && y >= y0 && y <= y1
                    && siteRows[k] !== undefined && siteDatasets[k] !== undefined) {
                    points.push({ dataset: siteDatasets[k], row: siteRows[k] });
                }
            }
        }
        return points;
    }

    function markAt(px, py) {
        var point = page.pointAt(px, py);
        if (point) {
            page.backend.selectPoints(JSON.stringify([point]));
            canvas.requestPaint();
        }
    }

    function markRows(points) {
        if (points.length > 0) {
            page.backend.selectPoints(JSON.stringify(points));
            canvas.requestPaint();
        }
    }

    function draw() {
        var ctx = canvas.getContext("2d");
        ctx.clearRect(0, 0, canvas.width, canvas.height);
        ctx.fillStyle = Theme.bgContent;
        ctx.fillRect(0, 0, canvas.width, canvas.height);

        ctx.font = "11px 'Microsoft YaHei UI'";
        var list = sites();
        if (list.length === 0) {
            ctx.fillStyle = Theme.textTertiary;
            ctx.font = "13px 'Microsoft YaHei UI'";
            ctx.textAlign = "center";
            ctx.textBaseline = "middle";
            ctx.fillText("当前数据不包含 Site 列", canvas.width / 2, canvas.height / 2);
            return;
        }

        var r = page.plotRect();
        if (viewXMax <= viewXMin || viewYMax <= viewYMin) {
            return;
        }

        var yStep = niceStep(viewYMax - viewYMin, 5);
        var yFirst = Math.ceil(viewYMin / yStep) * yStep;
        for (var yt = yFirst; yt <= viewYMax + 1e-9; yt += yStep) {
            var ty = r.y + r.h - (yt - viewYMin) / (viewYMax - viewYMin) * r.h;
            ctx.strokeStyle = Theme.grid;
            ctx.beginPath();
            ctx.moveTo(r.x, ty);
            ctx.lineTo(r.x + r.w, ty);
            ctx.stroke();
            ctx.fillStyle = Theme.textTertiary;
            ctx.textAlign = "right";
            ctx.textBaseline = "middle";
            ctx.fillText(page.formatValue(yt, yStep), r.x - 8, ty);
        }

        var hasMark = false;
        for (var h = 0; h < list.length; ++h) {
            var marks = list[h].marked || [];
            for (var hm = 0; hm < marks.length; ++hm) {
                if (marks[hm] === true) {
                    hasMark = true;
                }
            }
        }

        for (var axisIndex = 0; axisIndex < list.length; ++axisIndex) {
            var center = r.x + (axisIndex + 0.5 - viewXMin) / (viewXMax - viewXMin) * r.w;
            var slotWidth = r.w / (viewXMax - viewXMin);
            if (center < r.x - slotWidth || center > r.x + r.w + slotWidth) {
                continue;
            }
            ctx.strokeStyle = Theme.grid;
            ctx.beginPath();
            ctx.moveTo(center, r.y);
            ctx.lineTo(center, r.y + r.h);
            ctx.stroke();
            ctx.fillStyle = Theme.textTertiary;
            ctx.textAlign = "center";
            ctx.textBaseline = "top";
            ctx.fillText("S" + list[axisIndex].id, center, r.y + r.h + 8);
        }

        var TAU = Math.PI * 2;
        for (var passIndex = 0; passIndex < 2; ++passIndex) {
            for (var s = 0; s < list.length; ++s) {
                var center = r.x + (s + 0.5 - viewXMin) / (viewXMax - viewXMin) * r.w;
                var values = list[s].values || [];
                var marked = list[s].marked || [];
                var baseColor = Theme.chartPalette[s % Theme.chartPalette.length];
                var drawMarked = passIndex === 1;
                var radius = drawMarked ? page.pointRadius + page.markExtraRadius : page.pointRadius;
                ctx.globalAlpha = hasMark && !drawMarked ? 0.32 : 0.92;
                ctx.fillStyle = drawMarked ? Theme.markMagenta : baseColor;
                // One path per (site, pass) keeps JS→Canvas calls bounded even
                // with tens of thousands of points; moveTo separates circles.
                ctx.beginPath();
                var any = false;
                for (var k = 0; k < values.length; ++k) {
                    var value = values[k];
                    if (!isFinite(value)) {
                        continue;
                    }
                    var isMarked = marked[k] === true;
                    if (isMarked !== drawMarked) {
                        continue;
                    }
                    var jitter = ((k % 9) - 4) * 0.9;
                    var px = center + jitter;
                    var py = r.y + r.h - (value - viewYMin) / (viewYMax - viewYMin) * r.h;
                    if (py < r.y - 4 || py > r.y + r.h + 4) {
                        continue;
                    }
                    ctx.moveTo(px + radius, py);
                    ctx.arc(px, py, radius, 0, TAU);
                    any = true;
                }
                if (any) {
                    ctx.fill();
                    if (drawMarked) {
                        ctx.strokeStyle = Theme.textPrimary;
                        ctx.lineWidth = 1;
                        ctx.stroke();
                    }
                }
            }
        }
        ctx.globalAlpha = 1;

        ctx.strokeStyle = Theme.border;
        ctx.lineWidth = 1;
        ctx.strokeRect(r.x, r.y, r.w, r.h);

        function lineAt(value, color, dash) {
            if (value === null || value === undefined || !isFinite(value)) {
                return null;
            }
            var y = r.y + r.h - (value - viewYMin) / (viewYMax - viewYMin) * r.h;
            if (y < r.y || y > r.y + r.h) {
                return null;
            }
            ctx.strokeStyle = color;
            ctx.setLineDash(dash);
            ctx.beginPath();
            ctx.moveTo(r.x, y);
            ctx.lineTo(r.x + r.w, y);
            ctx.stroke();
            ctx.setLineDash([]);
            return y;
        }

        var lowerY = null;
        var upperY = null;
        if (page.showLimits) {
            lowerY = lineAt(page.chartData.lower, Theme.warning, [4, 4]);
            upperY = lineAt(page.chartData.upper, Theme.warning, [4, 4]);
        }

        if (page.showLimits) {
            if (lowerY !== null) {
                Theme.drawLimitTag(
                    ctx,
                    "LSL " + Theme.formatLimit(page.chartData.lower),
                    r.x + 6,
                    lowerY + 4,
                    "left",
                    r
                );
            }
            if (upperY !== null) {
                Theme.drawLimitTag(
                    ctx,
                    "USL " + Theme.formatLimit(page.chartData.upper),
                    r.x + r.w - 6,
                    upperY - 22,
                    "right",
                    r
                );
            }
        }

        if (page.banding && (page.tool === "mark" || page.tool === "zoom")) {
            var bx = Math.min(page.bandX0, page.bandX1);
            var by = Math.min(page.bandY0, page.bandY1);
            var bw = Math.abs(page.bandX1 - page.bandX0);
            var bh = Math.abs(page.bandY1 - page.bandY0);
            ctx.fillStyle = page.tool === "zoom" ? "rgba(10, 122, 255, 0.10)" : "rgba(194, 65, 122, 0.10)";
            ctx.fillRect(bx, by, bw, bh);
            ctx.strokeStyle = page.tool === "zoom" ? Theme.accent : Theme.markMagenta;
            ctx.strokeRect(bx, by, bw, bh);
        }
    }

    Timer {
        id: markTimer
        interval: 260
        repeat: false
        onTriggered: {
            if (!page.pendingMark) {
                return;
            }
            page.pendingMark = false;
            page.markAt(page.pendingClickX, page.pendingClickY);
        }
    }

    onChartDataChanged: {
        var sig = signature();
        if (sig !== dataSignature) {
            dataSignature = sig;
            resetView();
        } else {
            canvas.requestPaint();
        }
    }
    onShowLimitsChanged: canvas.requestPaint()
    onToolChanged: canvas.requestPaint()
    onResetTokenChanged: resetChartView()
    onWidthChanged: canvas.requestPaint()
    onHeightChanged: canvas.requestPaint()
    onThemeDarkChanged: canvas.requestPaint()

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
                    text: "Site 分布"
                    font.pixelSize: Theme.fsLabel
                    font.bold: true
                    color: Theme.textPrimary
                }

                Text {
                    Layout.fillWidth: true
                    text: {
                        var list = page.sites();
                        var total = 0;
                        for (var i = 0; i < list.length; ++i) {
                            total += list[i].count || 0;
                        }
                        return list.length + " 个 Site · " + total + " 个样本";
                    }
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textTertiary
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
                cursorShape: page.tool === "pan" ? Qt.OpenHandCursor : Qt.CrossCursor

                onPressed: function (mouse) {
                    var pressTime = Date.now();
                    if (pressTime - page.lastClickTime < 450
                        && Math.abs(mouse.x - page.lastClickX) < 8
                        && Math.abs(mouse.y - page.lastClickY) < 8) {
                        page.doubleClickReset = true;
                        page.pendingMark = false;
                        markTimer.stop();
                        page.resetChartView();
                        return;
                    }
                    page.doubleClickReset = false;
                    page.bandX0 = mouse.x;
                    page.bandY0 = mouse.y;
                    page.bandX1 = mouse.x;
                    page.bandY1 = mouse.y;
                    if (page.tool === "pan") {
                        page.panX0 = mouse.x;
                        page.panY0 = mouse.y;
                        page.panDataX0 = viewXMin;
                        page.panDataY0 = viewYMin;
                        page.panWidth = viewXMax - viewXMin;
                        page.panHeight = viewYMax - viewYMin;
                        return;
                    }
                    page.banding = true;
                }

                onPositionChanged: function (mouse) {
                    if (page.doubleClickReset) {
                        return;
                    }
                    if (pressed && page.tool === "pan") {
                        var r = page.plotRect();
                        var dx = (mouse.x - page.panX0) / r.w * page.panWidth;
                        var dy = (mouse.y - page.panY0) / r.h * page.panHeight;
                        viewXMin = page.panDataX0 - dx;
                        viewXMax = viewXMin + page.panWidth;
                        viewYMin = page.panDataY0 + dy;
                        viewYMax = viewYMin + page.panHeight;
                        canvas.requestPaint();
                        return;
                    }
                    if (pressed) {
                        page.bandX1 = mouse.x;
                        page.bandY1 = mouse.y;
                        canvas.requestPaint();
                    }
                }

                onReleased: function (mouse) {
                    if (page.doubleClickReset) {
                        page.doubleClickReset = false;
                        page.banding = false;
                        return;
                    }
                    var r = page.plotRect();
                    var now = Date.now();
                    var clickDistanceX = Math.abs(page.bandX1 - page.bandX0);
                    var clickDistanceY = Math.abs(page.bandY1 - page.bandY0);
                    if (clickDistanceX <= 4 && clickDistanceY <= 4) {
                        page.lastClickTime = now;
                        page.lastClickX = mouse.x;
                        page.lastClickY = mouse.y;
                    }
                    if (page.tool === "pan") {
                        page.banding = false;
                        return;
                    }
                    if (page.tool === "zoom") {
                        if (clickDistanceX > 4 && clickDistanceY > 4) {
                            var xStart = viewXMin + (Math.min(page.bandX0, page.bandX1) - r.x) / r.w * (viewXMax - viewXMin);
                            var xEnd = viewXMin + (Math.max(page.bandX0, page.bandX1) - r.x) / r.w * (viewXMax - viewXMin);
                            var yEnd = viewYMax - (Math.min(page.bandY0, page.bandY1) - r.y) / r.h * (viewYMax - viewYMin);
                            var yStart = viewYMax - (Math.max(page.bandY0, page.bandY1) - r.y) / r.h * (viewYMax - viewYMin);
                            if (xEnd > xStart && yEnd > yStart) {
                                viewXMin = xStart;
                                viewXMax = xEnd;
                                viewYMin = yStart;
                                viewYMax = yEnd;
                                canvas.requestPaint();
                            }
                        }
                    } else if (clickDistanceX > 4 || clickDistanceY > 4) {
                        page.markRows(page.rowsInRect(
                            Math.min(page.bandX0, page.bandX1), Math.min(page.bandY0, page.bandY1),
                            Math.max(page.bandX0, page.bandX1), Math.max(page.bandY0, page.bandY1)));
                    } else {
                        page.pendingClickX = mouse.x;
                        page.pendingClickY = mouse.y;
                        page.pendingMark = true;
                        markTimer.restart();
                    }
                    page.banding = false;
                    canvas.requestPaint();
                }

                onDoubleClicked: function (mouse) {
                    page.pendingMark = false;
                    markTimer.stop();
                    page.lastClickTime = 0;
                    page.resetChartView();
                }

                onWheel: function (wheel) {
                    wheel.accepted = true;
                    page.zoomAt(wheel.x, wheel.y, wheel.angleDelta.y > 0 ? 0.85 : 1.15);
                }
            }
        }
    }
}
