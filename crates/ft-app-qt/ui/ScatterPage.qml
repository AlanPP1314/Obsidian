import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "Theme.js" as Theme

Item {
    id: page
    required property var backend
    required property var series
    required property var stats
    required property var marked
    required property bool showLimits
    required property bool showMean
    required property int pointSize

    property int hoverIndex: -1
    property real hoverX: 0
    property real hoverY: 0
    property bool banding: false
    property real bandX0: 0
    property real bandY0: 0
    property real bandX1: 0
    property real bandY1: 0

    function plotRect() {
        var left = 68;
        var top = 18;
        var right = 24;
        var bottom = 44;
        return {
            x: left,
            y: top,
            w: Math.max(16, canvas.width - left - right),
            h: Math.max(16, canvas.height - top - bottom)
        };
    }

    function formatValue(value) {
        var magnitude = Math.abs(value);
        if (magnitude >= 10000 || (magnitude > 0 && magnitude < 0.01)) {
            return value.toExponential(1);
        }
        return value.toFixed(magnitude < 10 ? 3 : 1);
    }

    function draw() {
        var ctx = canvas.getContext("2d");
        ctx.clearRect(0, 0, canvas.width, canvas.height);
        ctx.fillStyle = Theme.surface;
        ctx.fillRect(0, 0, canvas.width, canvas.height);

        var r = page.plotRect();
        var data = page.series || {};
        var xs = data.x || [];
        var ys = data.y || [];
        var passes = data.pass || [];

        ctx.font = "11px 'Microsoft YaHei UI'";
        if (xs.length === 0) {
            ctx.fillStyle = Theme.textMuted;
            ctx.font = "13px 'Microsoft YaHei UI'";
            ctx.textAlign = "center";
            ctx.textBaseline = "middle";
            ctx.fillText("打开报告后显示散点", canvas.width / 2, canvas.height / 2);
            return;
        }

        var xmin = data.xmin;
        var xmax = data.xmax;
        var ymin = data.ymin;
        var ymax = data.ymax;

        ctx.lineWidth = 1;
        ctx.strokeStyle = Theme.grid;
        ctx.fillStyle = Theme.textMuted;
        ctx.textAlign = "right";
        ctx.textBaseline = "middle";
        for (var i = 0; i <= 4; ++i) {
            var ty = r.y + r.h * i / 4;
            ctx.beginPath();
            ctx.moveTo(r.x, ty);
            ctx.lineTo(r.x + r.w, ty);
            ctx.stroke();
            ctx.fillText(page.formatValue(ymax - (ymax - ymin) * i / 4), r.x - 8, ty);
        }

        ctx.textAlign = "center";
        ctx.textBaseline = "top";
        for (var j = 0; j <= 4; ++j) {
            var tx = r.x + r.w * j / 4;
            ctx.beginPath();
            ctx.moveTo(tx, r.y);
            ctx.lineTo(tx, r.y + r.h);
            ctx.stroke();
            ctx.fillText(page.formatValue(xmin + (xmax - xmin) * j / 4), tx, r.y + r.h + 8);
        }

        ctx.strokeStyle = Theme.border;
        ctx.strokeRect(r.x, r.y, r.w, r.h);

        function lineAt(value, color, dash) {
            if (value === null || value === undefined) {
                return;
            }
            var y = r.y + r.h - (value - ymin) / (ymax - ymin) * r.h;
            ctx.strokeStyle = color;
            ctx.setLineDash(dash);
            ctx.beginPath();
            ctx.moveTo(r.x, y);
            ctx.lineTo(r.x + r.w, y);
            ctx.stroke();
            ctx.setLineDash([]);
        }

        if (page.showLimits) {
            lineAt(data.lower, Theme.warning, [4, 4]);
            lineAt(data.upper, Theme.warning, [4, 4]);
        }
        if (page.showMean) {
            lineAt(data.mean, Theme.accent, [2, 3]);
        }

        var size = page.pointSize;
        var markedSet = {};
        for (var m = 0; m < page.marked.length; ++m) {
            markedSet[page.marked[m]] = true;
        }
        var hasMark = page.marked.length > 0;

        function points(wantPass, alpha, markedOnly) {
            ctx.globalAlpha = alpha;
            ctx.fillStyle = wantPass ? Theme.success : Theme.danger;
            for (var k = 0; k < xs.length; ++k) {
                if (passes[k] !== wantPass) {
                    continue;
                }
                var isMarked = markedSet[xs[k]] === true;
                if (hasMark && isMarked !== markedOnly) {
                    continue;
                }
                var px = r.x + (xs[k] - xmin) / (xmax - xmin) * r.w;
                var py = r.y + r.h - (ys[k] - ymin) / (ymax - ymin) * r.h;
                ctx.fillRect(px - size / 2, py - size / 2, size, size);
            }
        }

        if (hasMark) {
            points(true, 0.25, false);
            points(false, 0.25, false);
            points(true, 1.0, true);
            points(false, 1.0, true);
        } else {
            points(true, 0.9, false);
            points(false, 0.9, false);
        }
        ctx.globalAlpha = 1.0;

        if (hasMark) {
            ctx.strokeStyle = Theme.text;
            ctx.lineWidth = 1;
            for (var q = 0; q < xs.length; ++q) {
                if (markedSet[xs[q]] !== true) {
                    continue;
                }
                var qx = r.x + (xs[q] - xmin) / (xmax - xmin) * r.w;
                var qy = r.y + r.h - (ys[q] - ymin) / (ymax - ymin) * r.h;
                ctx.beginPath();
                ctx.arc(qx, qy, size + 2.5, 0, Math.PI * 2);
                ctx.stroke();
            }
        }

        if (page.hoverIndex >= 0 && page.hoverIndex < xs.length) {
            var hx = r.x + (xs[page.hoverIndex] - xmin) / (xmax - xmin) * r.w;
            var hy = r.y + r.h - (ys[page.hoverIndex] - ymin) / (ymax - ymin) * r.h;
            ctx.strokeStyle = Theme.textSecondary;
            ctx.setLineDash([3, 3]);
            ctx.beginPath();
            ctx.moveTo(r.x, hy);
            ctx.lineTo(r.x + r.w, hy);
            ctx.moveTo(hx, r.y);
            ctx.lineTo(hx, r.y + r.h);
            ctx.stroke();
            ctx.setLineDash([]);
            ctx.beginPath();
            ctx.arc(hx, hy, size + 4, 0, Math.PI * 2);
            ctx.strokeStyle = Theme.text;
            ctx.stroke();
        }

        if (page.banding) {
            var bx = Math.min(page.bandX0, page.bandX1);
            var by = Math.min(page.bandY0, page.bandY1);
            var bw = Math.abs(page.bandX1 - page.bandX0);
            var bh = Math.abs(page.bandY1 - page.bandY0);
            ctx.fillStyle = "rgba(47, 111, 179, 0.12)";
            ctx.fillRect(bx, by, bw, bh);
            ctx.strokeStyle = Theme.accent;
            ctx.strokeRect(bx, by, bw, bh);
        }
    }

    onSeriesChanged: canvas.requestPaint()
    onMarkedChanged: canvas.requestPaint()
    onShowLimitsChanged: canvas.requestPaint()
    onShowMeanChanged: canvas.requestPaint()
    onPointSizeChanged: canvas.requestPaint()
    onWidthChanged: canvas.requestPaint()
    onHeightChanged: canvas.requestPaint()

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 44
            color: Theme.surface

            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                height: 1
                color: Theme.border
            }

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: Theme.spaceLg
                anchors.rightMargin: Theme.spaceLg
                spacing: Theme.spaceMd

                Text {
                    text: page.series.name || "主图表"
                    font.pixelSize: Theme.fsBody
                    font.bold: true
                    color: Theme.text
                }

                Text {
                    text: page.series.unit ? ("单位 " + page.series.unit) : ""
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textMuted
                }

                Item {
                    Layout.fillWidth: true
                }

                Text {
                    text: "均值 " + (page.stats.mean === null || page.stats.mean === undefined ? "—" : Number(page.stats.mean).toFixed(3))
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textSecondary
                }

                Text {
                    text: "标准差 " + (page.stats.std === null || page.stats.std === undefined ? "—" : Number(page.stats.std).toFixed(3))
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textSecondary
                }

                Text {
                    text: "样本 " + (page.stats.count === undefined ? "—" : page.stats.count)
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textSecondary
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: Theme.surface

            Canvas {
                id: canvas
                anchors.fill: parent
                onPaint: page.draw()
                Component.onCompleted: requestPaint()
            }

            MouseArea {
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.CrossCursor

                onPressed: function (mouse) {
                    page.bandX0 = mouse.x;
                    page.bandY0 = mouse.y;
                    page.bandX1 = mouse.x;
                    page.bandY1 = mouse.y;
                    page.banding = true;
                }

                onPositionChanged: function (mouse) {
                    if (pressed) {
                        page.bandX1 = mouse.x;
                        page.bandY1 = mouse.y;
                        canvas.requestPaint();
                        return;
                    }
                    var r = page.plotRect();
                    var index = page.backend.hitTest(mouse.x, mouse.y, r.x, r.y, r.w, r.h);
                    if (index !== page.hoverIndex) {
                        page.hoverIndex = index;
                        page.hoverX = mouse.x;
                        page.hoverY = mouse.y;
                        canvas.requestPaint();
                    }
                }

                onReleased: function (mouse) {
                    var r = page.plotRect();
                    var dx = Math.abs(page.bandX1 - page.bandX0);
                    var dy = Math.abs(page.bandY1 - page.bandY0);
                    if (dx > 4 || dy > 4) {
                        page.backend.selectRect(page.bandX0, page.bandY0, page.bandX1, page.bandY1, r.x, r.y, r.w, r.h);
                    } else if (page.hoverIndex >= 0) {
                        page.backend.selectRect(mouse.x - 6, mouse.y - 6, mouse.x + 6, mouse.y + 6, r.x, r.y, r.w, r.h);
                    }
                    page.banding = false;
                    canvas.requestPaint();
                }

                onExited: {
                    page.hoverIndex = -1;
                    canvas.requestPaint();
                }
            }

            Rectangle {
                id: tooltip
                visible: page.hoverIndex >= 0 && !page.banding
                x: Math.min(Math.max(Theme.spaceSm, page.hoverX + 14), parent.width - width - Theme.spaceSm)
                y: Math.max(Theme.spaceSm, page.hoverY - height - 12)
                width: tooltipText.implicitWidth + Theme.spaceMd * 2
                height: tooltipText.implicitHeight + Theme.spaceSm * 2
                radius: Theme.radius
                color: "#FFFFFF"
                border.color: Theme.borderStrong
                border.width: 1

                Text {
                    id: tooltipText
                    anchors.centerIn: parent
                    font.pixelSize: Theme.fsSmall
                    color: Theme.text
                    text: {
                        if (page.hoverIndex < 0) {
                            return "";
                        }
                        var xs = page.series.x || [];
                        var ys = page.series.y || [];
                        var passes = page.series.pass || [];
                        if (page.hoverIndex >= xs.length) {
                            return "";
                        }
                        return "行 " + xs[page.hoverIndex] + "  ·  " + Number(ys[page.hoverIndex]).toFixed(4)
                            + "  ·  " + (passes[page.hoverIndex] ? "Pass" : "Fail");
                    }
                }
            }
        }
    }
}
