import QtQuick
import QtQuick.Layouts

// 直方图 + 正态参考曲线 + 规格线。
Item {
    id: page
    property bool themeDark: Theme.dark
    required property var chartData
    required property bool showLimits
    required property bool showMean

    function plotRect() {
        return {
            x: 56,
            y: 16,
            w: Math.max(16, canvas.width - 72),
            h: Math.max(16, canvas.height - 56)
        };
    }

    function bounds() {
        var edges = page.chartData.edges || [];
        if (edges.length < 2) {
            return { min: 0, max: 1 };
        }
        var min = edges[0];
        var max = edges[edges.length - 1];
        if (page.chartData.lower !== null && page.chartData.lower !== undefined) {
            min = Math.min(min, page.chartData.lower);
        }
        if (page.chartData.upper !== null && page.chartData.upper !== undefined) {
            max = Math.max(max, page.chartData.upper);
        }
        if (Math.abs(max - min) < 1e-9) {
            return { min: min - 1, max: max + 1 };
        }
        var margin = (max - min) * 0.02;
        return { min: min - margin, max: max + margin };
    }

    // 正态曲线按「每个区间的期望计数」缩放，和柱高同一量纲。
    function normalPeak(binWidth) {
        var count = page.chartData.count || 0;
        var std = page.chartData.std;
        if (!std || std <= 0 || count === 0) {
            return 0;
        }
        return count * binWidth / (std * Math.sqrt(2 * Math.PI));
    }

    function stackSeries() {
        var list = page.chartData && page.chartData.series;
        if (!list || list.length <= 1) {
            return [];
        }
        for (var i = 0; i < list.length; ++i) {
            if (!list[i] || !list[i].counts || typeof list[i].counts.length !== "number") {
                return [];
            }
        }
        return list;
    }

    function stackColor(index) {
        return Theme.chartPalette[index % Theme.chartPalette.length];
    }

    function elideCanvasText(ctx, text, maxWidth) {
        if (ctx.measureText(text).width <= maxWidth) {
            return text;
        }
        var out = text;
        while (out.length > 1 && ctx.measureText(out + "…").width > maxWidth) {
            out = out.slice(0, -1);
        }
        return out + "…";
    }

    function drawLegend(ctx, r) {
        var series = page.stackSeries();
        if (series.length === 0) {
            return;
        }
        ctx.save();
        ctx.font = "11px 'Microsoft YaHei UI'";
        var maxRows = Math.min(series.length, 6);
        var labels = [];
        var widths = [];
        var maxText = 120;
        for (var i = 0; i < maxRows; ++i) {
            var name = String(series[i].file || "");
            var shown = page.elideCanvasText(ctx, name, maxText);
            labels.push(shown);
            widths.push(14 + ctx.measureText(shown).width + 6);
        }
        if (series.length > maxRows) {
            var more = "+" + (series.length - maxRows);
            labels.push(more);
            widths.push(14 + ctx.measureText(more).width + 6);
        }
        var boxW = 0;
        for (var w = 0; w < widths.length; ++w) {
            if (widths[w] > boxW) {
                boxW = widths[w];
            }
        }
        var rowH = 18;
        var boxH = labels.length * rowH + 6;
        var boxX = r.x + r.w - boxW - 8;
        if (boxX < r.x + 4) {
            boxX = r.x + 4;
        }
        var boxY = r.y + 8;
        ctx.fillStyle = "#E6FFFFFF";
        ctx.fillRect(boxX, boxY, boxW, boxH);
        ctx.strokeStyle = Theme.separator;
        ctx.lineWidth = 1;
        ctx.strokeRect(boxX + 0.5, boxY + 0.5, boxW - 1, boxH - 1);
        ctx.textAlign = "left";
        ctx.textBaseline = "middle";
        for (var k = 0; k < labels.length; ++k) {
            var rowY = boxY + 3 + k * rowH;
            var textX = boxX + 6;
            if (k < maxRows) {
                ctx.fillStyle = page.stackColor(k);
                ctx.fillRect(textX, rowY + 5, 8, 8);
                textX += 12;
            }
            ctx.fillStyle = Theme.textSecondary;
            ctx.fillText(labels[k], textX, rowY + rowH / 2);
        }
        ctx.restore();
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
        ctx.fillStyle = Theme.bgContent;
        ctx.fillRect(0, 0, canvas.width, canvas.height);

        ctx.font = "11px 'Microsoft YaHei UI'";
        var counts = page.chartData.counts || [];
        var edges = page.chartData.edges || [];
        if (counts.length === 0 || edges.length < 2) {
            ctx.fillStyle = Theme.textTertiary;
            ctx.font = "13px 'Microsoft YaHei UI'";
            ctx.textAlign = "center";
            ctx.textBaseline = "middle";
            ctx.fillText("当前筛选条件下没有可绘制的数据", canvas.width / 2, canvas.height / 2);
            return;
        }

        var r = page.plotRect();
        var b = page.bounds();
        var binWidth = edges[1] - edges[0];
        var peak = page.normalPeak(binWidth);
        var ymax = Math.max(1, Math.max.apply(null, counts), peak);
        var stacked = page.stackSeries();

        ctx.lineWidth = 1;
        ctx.strokeStyle = Theme.grid;
        ctx.fillStyle = Theme.textTertiary;
        ctx.textAlign = "right";
        ctx.textBaseline = "middle";
        for (var i = 0; i <= 4; ++i) {
            var ty = r.y + r.h * i / 4;
            ctx.beginPath();
            ctx.moveTo(r.x, ty);
            ctx.lineTo(r.x + r.w, ty);
            ctx.stroke();
            ctx.fillText(String(Math.round(ymax * (1 - i / 4))), r.x - 8, ty);
        }

        ctx.textAlign = "center";
        ctx.textBaseline = "top";
        for (var j = 0; j <= 4; ++j) {
            var tx = r.x + r.w * j / 4;
            ctx.fillText(page.formatValue(b.min + (b.max - b.min) * j / 4), tx, r.y + r.h + 8);
        }

        function xOf(value) {
            return r.x + (value - b.min) / (b.max - b.min) * r.w;
        }

        function yOf(value) {
            return r.y + r.h - value / ymax * r.h;
        }

        if (stacked.length > 0) {
            for (var k = 0; k < counts.length; ++k) {
                var x0 = xOf(edges[k]);
                var x1 = xOf(edges[k + 1]);
                var width = Math.max(1, x1 - x0 - 1);
                var bottom = 0;
                for (var si = 0; si < stacked.length; ++si) {
                    var seriesCounts = stacked[si].counts || [];
                    var part = seriesCounts[k] || 0;
                    if (part <= 0) {
                        continue;
                    }
                    var y0 = yOf(bottom + part);
                    var y1 = yOf(bottom);
                    ctx.fillStyle = page.stackColor(si);
                    ctx.fillRect(x0, y0, width, Math.max(1, y1 - y0));
                    bottom += part;
                }
            }
        } else {
            ctx.fillStyle = "#330A7AFF";
            ctx.strokeStyle = Theme.accent;
            for (var k2 = 0; k2 < counts.length; ++k2) {
                var ax0 = xOf(edges[k2]);
                var ax1 = xOf(edges[k2 + 1]);
                var top = yOf(counts[k2]);
                var awidth = Math.max(1, ax1 - ax0 - 1);
                ctx.fillRect(ax0, top, awidth, r.y + r.h - top);
            }
        }

        if (peak > 0) {
            var mean = page.chartData.mean;
            var std = page.chartData.std;
            ctx.strokeStyle = Theme.textSecondary;
            ctx.lineWidth = 1.4;
            ctx.beginPath();
            var steps = 160;
            for (var s = 0; s <= steps; ++s) {
                var x = b.min + (b.max - b.min) * s / steps;
                var density = Math.exp(-0.5 * Math.pow((x - mean) / std, 2)) / (std * Math.sqrt(2 * Math.PI));
                var expected = (page.chartData.count || 0) * density * binWidth;
                var px = xOf(x);
                var py = yOf(expected);
                if (s === 0) {
                    ctx.moveTo(px, py);
                } else {
                    ctx.lineTo(px, py);
                }
            }
            ctx.stroke();
            ctx.lineWidth = 1;
        }

        function vline(value, color, dash) {
            if (value === null || value === undefined || !isFinite(value)) {
                return null;
            }
            var x = xOf(value);
            if (x < r.x || x > r.x + r.w) {
                return null;
            }
            ctx.strokeStyle = color;
            ctx.setLineDash(dash);
            ctx.beginPath();
            ctx.moveTo(x, r.y);
            ctx.lineTo(x, r.y + r.h);
            ctx.stroke();
            ctx.setLineDash([]);
            return x;
        }

        var lowerX = null;
        var upperX = null;
        if (page.showLimits) {
            lowerX = vline(page.chartData.lower, Theme.warning, [4, 4]);
            upperX = vline(page.chartData.upper, Theme.warning, [4, 4]);
        }
        if (page.showMean) {
            vline(page.chartData.mean, Theme.accent, [2, 3]);
        }

        if (page.showLimits) {
            if (lowerX !== null) {
                var lowerText = "LSL " + Theme.formatLimit(page.chartData.lower);
                var lowerWidth = Theme.limitTagWidth(ctx, lowerText);
                if (lowerX - lowerWidth - 4 >= r.x + 2) {
                    Theme.drawLimitTag(ctx, lowerText, lowerX - 4, r.y + 6, "right", r);
                } else {
                    Theme.drawLimitTag(ctx, lowerText, lowerX + 4, r.y + 6, "left", r);
                }
            }
            if (upperX !== null) {
                var upperText = "USL " + Theme.formatLimit(page.chartData.upper);
                var upperWidth = Theme.limitTagWidth(ctx, upperText);
                if (upperX + upperWidth + 4 <= r.x + r.w - 2) {
                    Theme.drawLimitTag(ctx, upperText, upperX + 4, r.y + 6, "left", r);
                } else {
                    Theme.drawLimitTag(ctx, upperText, upperX - 4, r.y + 6, "right", r);
                }
            }
        }

        if (stacked.length > 0) {
            page.drawLegend(ctx, r);
        }

        ctx.strokeStyle = Theme.border;
        ctx.strokeRect(r.x, r.y, r.w, r.h);
    }

    onChartDataChanged: canvas.requestPaint()
    onShowLimitsChanged: canvas.requestPaint()
    onShowMeanChanged: canvas.requestPaint()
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
                    text: page.chartData.name || "直方图"
                    font.pixelSize: Theme.fsLabel
                    font.bold: true
                    color: Theme.textPrimary
                }

                Text {
                    Layout.fillWidth: true
                    text: "N " + (page.chartData.count === undefined ? "—" : page.chartData.count)
                        + "  ·  均值 " + (page.chartData.mean === null || page.chartData.mean === undefined ? "—" : Number(page.chartData.mean).toFixed(3))
                        + "  ·  σ " + (page.chartData.std === null || page.chartData.std === undefined ? "—" : Number(page.chartData.std).toFixed(3))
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
        }
    }
}
