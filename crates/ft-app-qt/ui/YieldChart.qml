import QtQuick
import QtQuick.Layouts

// Yield 趋势：按行累计良率的折线，悬停显示具体数值。
Item {
    id: page
    property bool themeDark: Theme.dark
    required property var chartData

    property int hoverIndex: -1
    property real hoverX: 0
    property real hoverY: 0
    property string legendHoverFile: ""
    property var legendItems: []

    function values() {
        return (page.chartData && page.chartData.values) || [];
    }

    function seriesList() {
        var list = page.chartData && page.chartData.series;
        return (list && list.length > 1) ? list : [];
    }

    function seriesColor(index) {
        return Theme.chartPalette[index % Theme.chartPalette.length];
    }

    function maxSeriesLength() {
        var list = page.seriesList();
        var maxLen = 0;
        for (var i = 0; i < list.length; ++i) {
            var len = (list[i].values || []).length;
            if (len > maxLen) {
                maxLen = len;
            }
        }
        return maxLen;
    }

    function hoverRows(index) {
        var list = page.seriesList();
        var rows = [];
        for (var i = 0; i < list.length; ++i) {
            var values = list[i].values || [];
            var value = null;
            if (index >= 0 && index < values.length && isFinite(values[index])) {
                value = values[index];
            }
            rows.push({
                file: list[i].file || "",
                value: value,
                color: page.seriesColor(i)
            });
        }
        return rows;
    }

    function legendAt(px, py) {
        for (var i = 0; i < page.legendItems.length; ++i) {
            var item = page.legendItems[i];
            if (px >= item.x && px <= item.x + item.w
                && py >= item.y && py <= item.y + item.h) {
                return item;
            }
        }
        return null;
    }

    function formatCount(value) {
        var text = String(value);
        var out = "";
        var digits = 0;
        for (var i = text.length - 1; i >= 0; --i) {
            out = text.charAt(i) + out;
            digits += 1;
            if (digits % 3 === 0 && i > 0) {
                out = "," + out;
            }
        }
        return out;
    }

    function plotRect() {
        return {
            x: 56,
            y: 16,
            w: Math.max(16, canvas.width - 72),
            h: Math.max(16, canvas.height - 56)
        };
    }

    function bounds() {
        var series = page.seriesList();
        var list = [];
        if (series.length > 0) {
            for (var s = 0; s < series.length; ++s) {
                var fileValues = series[s].values || [];
                for (var f = 0; f < fileValues.length; ++f) {
                    list.push(fileValues[f]);
                }
            }
        } else {
            list = page.values();
        }
        if (list.length === 0) {
            return { min: 0, max: 100 };
        }
        var min = Infinity;
        var max = -Infinity;
        for (var i = 0; i < list.length; ++i) {
            var value = list[i];
            if (!isFinite(value)) {
                continue;
            }
            min = Math.min(min, value);
            max = Math.max(max, value);
        }
        if (!isFinite(min) || !isFinite(max)) {
            return { min: 0, max: 100 };
        }
        if (Math.abs(max - min) < 1e-9) {
            return { min: Math.max(0, min - 1), max: Math.min(100, max + 1) };
        }
        var margin = (max - min) * 0.15;
        return { min: Math.max(0, min - margin), max: Math.min(100, max + margin) };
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
        var series = page.seriesList();
        if (series.length === 0) {
            page.legendItems = [];
            return;
        }
        ctx.save();
        ctx.font = "11px 'Microsoft YaHei UI'";
        var maxRows = Math.min(series.length, 6);
        var labels = [];
        var widths = [];
        var maxText = 132;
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
        var items = [];
        for (var k = 0; k < labels.length; ++k) {
            var rowY = boxY + 3 + k * rowH;
            var textX = boxX + 6;
            if (k < maxRows) {
                ctx.fillStyle = page.seriesColor(k);
                ctx.fillRect(textX, rowY + 5, 8, 8);
                textX += 12;
            }
            ctx.fillStyle = Theme.textSecondary;
            ctx.fillText(labels[k], textX, rowY + rowH / 2);
            items.push({
                x: boxX,
                y: rowY,
                w: boxW,
                h: rowH,
                file: k < maxRows ? String(series[k].file || "") : ""
            });
        }
        ctx.restore();
        page.legendItems = items;
    }

    function draw() {
        var ctx = canvas.getContext("2d");
        ctx.clearRect(0, 0, canvas.width, canvas.height);
        ctx.fillStyle = Theme.bgContent;
        ctx.fillRect(0, 0, canvas.width, canvas.height);

        ctx.font = "11px 'Microsoft YaHei UI'";
        var list = page.values();
        var series = page.seriesList();
        if (series.length === 0 && list.length === 0) {
            page.legendItems = [];
            ctx.fillStyle = Theme.textTertiary;
            ctx.font = "13px 'Microsoft YaHei UI'";
            ctx.textAlign = "center";
            ctx.textBaseline = "middle";
            ctx.fillText("没有 yield 趋势数据", canvas.width / 2, canvas.height / 2);
            return;
        }

        var r = page.plotRect();
        var b = page.bounds();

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
            ctx.fillText((b.max - (b.max - b.min) * i / 4).toFixed(1) + "%", r.x - 8, ty);
        }

        ctx.strokeStyle = Theme.border;
        ctx.strokeRect(r.x, r.y, r.w, r.h);

        if (series.length > 0) {
            var maxLen = page.maxSeriesLength();

            function xOfMulti(index) {
                if (maxLen <= 1) {
                    return r.x + r.w / 2;
                }
                return r.x + r.w * index / (maxLen - 1);
            }

            function yOfMulti(value) {
                return r.y + r.h - (value - b.min) / (b.max - b.min) * r.h;
            }

            for (var si = 0; si < series.length; ++si) {
                var values = series[si].values || [];
                var color = page.seriesColor(si);
                ctx.strokeStyle = color;
                ctx.lineWidth = 1.6;
                ctx.beginPath();
                var started = false;
                for (var k = 0; k < values.length; ++k) {
                    if (!isFinite(values[k])) {
                        continue;
                    }
                    var px = xOfMulti(k);
                    var py = yOfMulti(values[k]);
                    if (!started) {
                        ctx.moveTo(px, py);
                        started = true;
                    } else {
                        ctx.lineTo(px, py);
                    }
                }
                if (started) {
                    ctx.stroke();
                }
                ctx.lineWidth = 1;
                ctx.fillStyle = color;
                for (var p = 0; p < values.length; ++p) {
                    if (!isFinite(values[p])) {
                        continue;
                    }
                    ctx.beginPath();
                    ctx.arc(xOfMulti(p), yOfMulti(values[p]), 2.6, 0, Math.PI * 2);
                    ctx.fill();
                }
            }

            ctx.fillStyle = Theme.textTertiary;
            ctx.textAlign = "center";
            ctx.textBaseline = "top";
            ctx.fillText("0", r.x, r.y + r.h + 8);
            if (maxLen > 1) {
                ctx.fillText(String(maxLen - 1), r.x + r.w, r.y + r.h + 8);
            }

            page.drawLegend(ctx, r);

            if (page.hoverIndex >= 0 && page.hoverIndex < maxLen) {
                var hx = xOfMulti(page.hoverIndex);
                ctx.strokeStyle = Theme.axis;
                ctx.setLineDash([3, 3]);
                ctx.beginPath();
                ctx.moveTo(hx, r.y);
                ctx.lineTo(hx, r.y + r.h);
                ctx.stroke();
                ctx.setLineDash([]);
                for (var hi = 0; hi < series.length; ++hi) {
                    var hvalues = series[hi].values || [];
                    var hIndex = page.hoverIndex;
                    if (hIndex >= hvalues.length || !isFinite(hvalues[hIndex])) {
                        continue;
                    }
                    var hy = yOfMulti(hvalues[hIndex]);
                    ctx.beginPath();
                    ctx.arc(hx, hy, 4.5, 0, Math.PI * 2);
                    ctx.fillStyle = "#FFFFFF";
                    ctx.fill();
                    ctx.strokeStyle = page.seriesColor(hi);
                    ctx.lineWidth = 2;
                    ctx.stroke();
                    ctx.lineWidth = 1;
                }
            }
            return;
        }

        page.legendItems = [];

        function xOf(index) {
            if (list.length === 1) {
                return r.x + r.w / 2;
            }
            return r.x + r.w * index / (list.length - 1);
        }

        function yOf(value) {
            return r.y + r.h - (value - b.min) / (b.max - b.min) * r.h;
        }

        ctx.strokeStyle = Theme.accent;
        ctx.lineWidth = 1.6;
        ctx.beginPath();
        for (var k = 0; k < list.length; ++k) {
            if (!isFinite(list[k])) {
                continue;
            }
            var px = xOf(k);
            var py = yOf(list[k]);
            if (k === 0) {
                ctx.moveTo(px, py);
            } else {
                ctx.lineTo(px, py);
            }
        }
        ctx.stroke();
        ctx.lineWidth = 1;

        ctx.fillStyle = Theme.accent;
        for (var p = 0; p < list.length; ++p) {
            if (!isFinite(list[p])) {
                continue;
            }
            ctx.beginPath();
            ctx.arc(xOf(p), yOf(list[p]), 2.6, 0, Math.PI * 2);
            ctx.fill();
        }

        ctx.fillStyle = Theme.textTertiary;
        ctx.textAlign = "center";
        ctx.textBaseline = "top";
        ctx.fillText("0", r.x, r.y + r.h + 8);
        if (list.length > 1) {
            ctx.fillText(String(list.length - 1), r.x + r.w, r.y + r.h + 8);
        }

        if (page.hoverIndex >= 0 && page.hoverIndex < list.length) {
            var hx2 = xOf(page.hoverIndex);
            var hy2 = yOf(list[page.hoverIndex]);
            ctx.strokeStyle = Theme.axis;
            ctx.setLineDash([3, 3]);
            ctx.beginPath();
            ctx.moveTo(hx2, r.y);
            ctx.lineTo(hx2, r.y + r.h);
            ctx.stroke();
            ctx.setLineDash([]);
            ctx.beginPath();
            ctx.arc(hx2, hy2, 4.5, 0, Math.PI * 2);
            ctx.strokeStyle = Theme.textPrimary;
            ctx.stroke();
        }
    }

    onChartDataChanged: {
        page.legendItems = [];
        page.legendHoverFile = "";
        canvas.requestPaint();
    }
    onHoverIndexChanged: canvas.requestPaint()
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
                    text: "Yield 趋势"
                    font.pixelSize: Theme.fsLabel
                    font.bold: true
                    color: Theme.textPrimary
                }

                Text {
                    Layout.fillWidth: true
                    text: {
                        var list = page.seriesList();
                        if (list.length > 0) {
                            return "按行累计良率 · " + list.length + " 个文件";
                        }
                        return "按行累计良率 · " + page.formatCount(page.values().length) + " 行";
                    }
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
                cursorShape: Qt.CrossCursor

                onPositionChanged: function (mouse) {
                    page.hoverX = mouse.x;
                    page.hoverY = mouse.y;
                    if (page.seriesList().length > 0) {
                        var hit = page.legendAt(mouse.x, mouse.y);
                        if (hit && hit.file.length > 0) {
                            page.legendHoverFile = hit.file;
                            page.hoverIndex = -1;
                            return;
                        }
                        page.legendHoverFile = "";
                    } else {
                        page.legendHoverFile = "";
                    }
                    var total = page.seriesList().length > 0
                        ? page.maxSeriesLength()
                        : page.values().length;
                    if (total <= 0) {
                        return;
                    }
                    var r = page.plotRect();
                    var ratio = (mouse.x - r.x) / Math.max(1, r.w);
                    var index = Math.round(ratio * Math.max(1, total - 1));
                    index = Math.max(0, Math.min(total - 1, index));
                    page.hoverIndex = index;
                }

                onExited: {
                    page.hoverIndex = -1;
                    page.legendHoverFile = "";
                }
            }

            Rectangle {
                visible: page.hoverIndex >= 0
                x: Math.min(Math.max(Theme.spaceSm, page.hoverX + 14), parent.width - width - Theme.spaceSm)
                y: Math.max(Theme.spaceSm, page.hoverY - height - 12)
                width: page.seriesList().length > 0
                    ? multiHover.implicitWidth + Theme.spaceMd * 2
                    : hoverText.implicitWidth + Theme.spaceMd * 2
                height: page.seriesList().length > 0
                    ? multiHover.implicitHeight + Theme.spaceSm * 2
                    : hoverText.implicitHeight + Theme.spaceSm * 2
                radius: Theme.radiusLg
                color: Theme.bgContent
                border.color: Theme.borderStrong
                border.width: 1
                z: 4

                Text {
                    id: hoverText
                    visible: page.seriesList().length === 0
                    anchors.centerIn: parent
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textPrimary
                    text: {
                        var list = page.values();
                        if (page.hoverIndex < 0 || page.hoverIndex >= list.length) {
                            return "";
                        }
                        return "分组 " + page.hoverIndex + "  ·  " + Number(list[page.hoverIndex]).toFixed(2) + "%";
                    }
                }

                Column {
                    id: multiHover
                    visible: page.seriesList().length > 0
                    anchors.centerIn: parent
                    spacing: 4

                    Text {
                        text: "分组 " + page.hoverIndex
                        font.pixelSize: Theme.fsSmall
                        color: Theme.textTertiary
                    }

                    Repeater {
                        model: page.seriesList().length > 0
                            ? page.hoverRows(page.hoverIndex)
                            : []

                        delegate: Row {
                            required property var modelData
                            spacing: 6

                            Rectangle {
                                width: 8
                                height: 8
                                y: 4
                                radius: 2
                                color: modelData.color
                            }

                            Text {
                                width: 132
                                height: 16
                                text: modelData.file
                                font.pixelSize: Theme.fsSmall
                                color: Theme.textSecondary
                                elide: Text.ElideMiddle
                                verticalAlignment: Text.AlignVCenter
                            }

                            Text {
                                width: 58
                                height: 16
                                horizontalAlignment: Text.AlignRight
                                text: modelData.value === null
                                    ? "—"
                                    : Number(modelData.value).toFixed(2) + "%"
                                font.pixelSize: Theme.fsSmall
                                color: Theme.textPrimary
                                verticalAlignment: Text.AlignVCenter
                            }
                        }
                    }
                }
            }

            Rectangle {
                visible: page.legendHoverFile.length > 0
                x: Math.min(Math.max(Theme.spaceSm, page.hoverX + 14), parent.width - width - Theme.spaceSm)
                y: Math.max(Theme.spaceSm, page.hoverY + 14)
                width: legendHoverText.width + Theme.spaceMd * 2
                height: legendHoverText.height + Theme.spaceSm * 2
                radius: Theme.radiusLg
                color: Theme.bgContent
                border.color: Theme.borderStrong
                border.width: 1
                z: 5

                Text {
                    id: legendHoverText
                    x: Theme.spaceMd
                    y: Theme.spaceSm
                    width: Math.min(implicitWidth, 360)
                    text: page.legendHoverFile
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textPrimary
                    wrapMode: Text.Wrap
                }
            }
        }
    }
}
