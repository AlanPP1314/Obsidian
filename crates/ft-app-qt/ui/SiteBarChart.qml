import QtQuick
import QtQuick.Layouts

// Site 柱状图：横轴为 Site，纵轴为当前测试项在该 Site 的样本数。
// 文件下拉是图表本地状态，不改变应用的活动数据集；其他图表继续跟随活动文件。
Item {
    id: page
    property bool themeDark: Theme.dark
    required property var chartData
    required property bool showFail
    required property bool showMarked
    property string tool: "pan"
    property int resetToken: 0

    readonly property var datasets: (page.chartData && page.chartData.datasets) || []
    readonly property var datasetLabels: {
        var labels = [];
        for (var i = 0; i < datasets.length; ++i) {
            labels.push(datasets[i].file || "");
        }
        return labels;
    }
    property int selectedDatasetId: -1
    property bool manualSelection: false
    property string manualFile: ""
    property string viewSignature: ""
    readonly property int selectorIndex: page.selectorIndexFor()

    readonly property int selectedIndex: {
        for (var i = 0; i < datasets.length; ++i) {
            if (datasets[i].id === page.selectedDatasetId) {
                return i;
            }
        }
        return datasets.length > 0 ? 0 : -1;
    }
    readonly property var selectedData: selectedIndex >= 0 ? datasets[selectedIndex] : null
    readonly property string summaryText: {
        var data = page.selectedData;
        if (!data) {
            return "没有可显示的文件";
        }
        var list = data.sites || [];
        var total = 0;
        var fail = 0;
        for (var i = 0; i < list.length; ++i) {
            total += list[i].total || 0;
            fail += list[i].fail || 0;
        }
        var name = page.chartData && page.chartData.itemName ? page.chartData.itemName + " · " : "";
        var text = name + list.length + " 个 Site · " + total + " 个样本";
        if (data.hasLimits) {
            text += " · " + fail + " Fail";
        }
        return text;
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

    function plotRect() {
        return {
            x: 56,
            y: 16,
            w: Math.max(16, canvas.width - 72),
            h: Math.max(16, canvas.height - 56)
        };
    }

    function sites() {
        var data = page.selectedDataset();
        return (data && data.sites) || [];
    }

    // 直接从当前载荷取数据：属性变更处理器比依赖绑定先运行，
    // 视图复位若读取 selectedData 会用到上一个文件的落点。
    function selectedDataset() {
        var list = (page.chartData && page.chartData.datasets) || [];
        for (var i = 0; i < list.length; ++i) {
            if (list[i].id === page.selectedDatasetId) {
                return list[i];
            }
        }
        return null;
    }

    function selectorIndexFor() {
        // 读取 datasetLabels 以建立依赖：文件列表变化时 Controls 会把
        // currentIndex 重置为 0，需要重新求值才能对齐图表当前选择。
        return page.datasetLabels.length > 0 ? page.selectedIndex : -1;
    }

    function dataSignature() {
        var data = page.selectedDataset();
        if (!data) {
            return "";
        }
        var parts = [data.id, data.file, data.total, data.fail, data.hasLimits ? 1 : 0];
        var list = data.sites || [];
        for (var i = 0; i < list.length; ++i) {
            parts.push(list[i].id + ":" + list[i].total);
        }
        return parts.join("|");
    }

    function selectDataset(index) {
        var list = page.datasets;
        if (index < 0 || index >= list.length) {
            return;
        }
        var id = list[index].id;
        page.manualSelection = true;
        page.manualFile = list[index].file || "";
        if (page.selectedDatasetId !== id) {
            page.selectedDatasetId = id;
            page.resetView();
        }
        canvas.requestPaint();
    }

    // 手动选择的文件仍然存在时保留；否则回退到活动文件，再回退到第一个文件。
    // 文件按 id 和文件名双重匹配：重新打开文件集时 id 会从 1 重新分配。
    function syncSelection(forceReset) {
        var list = (page.chartData && page.chartData.datasets) || [];
        var previous = page.selectedDatasetId;
        var existing = false;
        for (var i = 0; i < list.length; ++i) {
            if (list[i].id === previous && (list[i].file || "") === page.manualFile) {
                existing = true;
            }
        }
        if (!(page.manualSelection && existing)) {
            var activeId = -1;
            var firstId = -1;
            for (var j = 0; j < list.length; ++j) {
                if (firstId < 0) {
                    firstId = list[j].id;
                }
                if (list[j].active === true) {
                    activeId = list[j].id;
                    break;
                }
            }
            page.selectedDatasetId = activeId >= 0 ? activeId : firstId;
            page.manualSelection = false;
            page.manualFile = "";
        }
        var selectedChanged = page.selectedDatasetId !== previous;
        // 视图只跟随当前文件的样本结构；其他文件或标记变化不打断缩放。
        var signature = page.dataSignature();
        var structural = signature !== page.viewSignature;
        page.viewSignature = signature;
        if (forceReset || selectedChanged || structural) {
            page.resetView();
        } else {
            canvas.requestPaint();
        }
    }

    function siteSegments(site) {
        var total = Math.max(0, site ? (site.total || 0) : 0);
        var fail = page.showFail ? Math.max(0, Math.min(total, site.fail || 0)) : 0;
        var marked = page.showMarked ? Math.max(0, Math.min(total, site.marked || 0)) : 0;
        var markedFail = page.showFail && page.showMarked
            ? Math.max(0, Math.min(Math.min(marked, fail), site.markedFail || 0))
            : 0;
        var passMarked = Math.max(0, marked - markedFail);
        var failUnmarked = Math.max(0, fail - markedFail);
        var passUnmarked = Math.max(0, total - fail - passMarked);
        return {
            passUnmarked: passUnmarked,
            passMarked: passMarked,
            failUnmarked: failUnmarked,
            failMarked: markedFail,
            total: total,
            fail: fail
        };
    }

    function maxTotal() {
        var list = sites();
        var max = 0;
        for (var i = 0; i < list.length; ++i) {
            max = Math.max(max, list[i].total || 0);
        }
        return max;
    }

    function resetView() {
        var list = sites();
        page.viewXMin = 0;
        page.viewXMax = Math.max(1, list.length);
        page.viewYMin = 0;
        page.viewYMax = Math.max(1, page.maxTotal() * 1.2);
        canvas.requestPaint();
    }

    function resetChartView() {
        page.banding = false;
        page.resetView();
    }

    function zoomAt(px, py, factor) {
        var r = page.plotRect();
        if (px < r.x || px > r.x + r.w || py < r.y || py > r.y + r.h) {
            return;
        }
        var ax = page.viewXMin + (px - r.x) / r.w * (page.viewXMax - page.viewXMin);
        var ay = page.viewYMax - (py - r.y) / r.h * (page.viewYMax - page.viewYMin);
        var width = (page.viewXMax - page.viewXMin) * factor;
        var height = (page.viewYMax - page.viewYMin) * factor;
        page.viewXMin = ax - (ax - page.viewXMin) * factor;
        page.viewXMax = page.viewXMin + width;
        page.viewYMin = Math.max(0, ay - (ay - page.viewYMin) * factor);
        page.viewYMax = page.viewYMin + height;
        canvas.requestPaint();
    }

    function draw() {
        var ctx = canvas.getContext("2d");
        ctx.clearRect(0, 0, canvas.width, canvas.height);
        ctx.fillStyle = Theme.bgContent;
        ctx.fillRect(0, 0, canvas.width, canvas.height);

        ctx.font = "11px 'Microsoft YaHei UI'";
        var list = sites();
        if (page.datasets.length === 0) {
            page.drawEmpty(ctx, "没有可显示的文件");
            return;
        }
        var data = page.selectedDataset();
        if (!data) {
            page.drawEmpty(ctx, "当前没有可显示的 Site 数据");
            return;
        }
        if (list.length === 0) {
            page.drawEmpty(ctx, "当前测试项在该文件中没有可绘制的 Site 数据");
            return;
        }

        var r = page.plotRect();
        if (page.viewXMax <= page.viewXMin || page.viewYMax <= page.viewYMin) {
            return;
        }
        var xSpan = page.viewXMax - page.viewXMin;
        var ySpan = page.viewYMax - page.viewYMin;
        var slotWidth = r.w / xSpan;

        var yStep = page.niceStep(ySpan, 5);
        var yFirst = Math.ceil(page.viewYMin / yStep) * yStep;
        ctx.textAlign = "right";
        ctx.textBaseline = "middle";
        for (var yt = yFirst; yt <= page.viewYMax + 1e-9; yt += yStep) {
            var ty = r.y + r.h - (yt - page.viewYMin) / ySpan * r.h;
            ctx.strokeStyle = Theme.grid;
            ctx.beginPath();
            ctx.moveTo(r.x, ty);
            ctx.lineTo(r.x + r.w, ty);
            ctx.stroke();
            ctx.fillStyle = Theme.textTertiary;
            ctx.fillText(String(Math.round(yt)), r.x - 8, ty);
        }

        var labelStep = Math.max(1, Math.ceil(26 / Math.max(1, slotWidth)));
        ctx.textAlign = "center";
        ctx.textBaseline = "top";
        for (var i = 0; i < list.length; ++i) {
            var center = r.x + (i + 0.5 - page.viewXMin) / xSpan * r.w;
            if (center < r.x - slotWidth || center > r.x + r.w + slotWidth) {
                continue;
            }
            if (i % labelStep !== 0) {
                continue;
            }
            ctx.fillStyle = Theme.textTertiary;
            ctx.fillText("S" + list[i].id, center, r.y + r.h + 8);
        }

        var anyMarked = false;
        var anyMarkedFail = false;
        for (var m = 0; m < list.length; ++m) {
            var seg0 = page.siteSegments(list[m]);
            if (seg0.passMarked + seg0.failMarked > 0) {
                anyMarked = true;
            }
            if (seg0.failMarked > 0) {
                anyMarkedFail = true;
            }
        }

        ctx.save();
        ctx.beginPath();
        ctx.rect(r.x, r.y, r.w, r.h);
        ctx.clip();

        var barWidth = Math.max(1, Math.min(slotWidth * 0.62, 64));
        for (var s = 0; s < list.length; ++s) {
            var barCenter = r.x + (s + 0.5 - page.viewXMin) / xSpan * r.w;
            if (barCenter + barWidth / 2 < r.x || barCenter - barWidth / 2 > r.x + r.w) {
                continue;
            }
            var seg = page.siteSegments(list[s]);
            var bottom = r.y + r.h;
            var segs = [
                [seg.passUnmarked, Theme.accent],
                [seg.passMarked, Theme.markMagenta],
                [seg.failUnmarked, Theme.dotFail],
                [seg.failMarked, "#9B1B5A"]
            ];
            for (var k = 0; k < segs.length; ++k) {
                var count = segs[k][0];
                if (count <= 0) {
                    continue;
                }
                var height = count / ySpan * r.h;
                bottom -= height;
                ctx.fillStyle = segs[k][1];
                ctx.fillRect(barCenter - barWidth / 2, bottom, barWidth, height);
            }

            if (page.showFail && data.hasLimits && seg.fail > 0 && slotWidth >= 34) {
                var top = r.y + r.h - (seg.total / ySpan) * r.h;
                ctx.fillStyle = Theme.dotFail;
                ctx.textAlign = "center";
                ctx.textBaseline = "bottom";
                ctx.fillText(((seg.fail / seg.total) * 100).toFixed(1) + "%", barCenter, top - 3);
            }
        }
        ctx.restore();

        ctx.strokeStyle = Theme.border;
        ctx.lineWidth = 1;
        ctx.strokeRect(r.x, r.y, r.w, r.h);

        if (page.banding) {
            var bx = Math.min(page.bandX0, page.bandX1);
            var by = Math.min(page.bandY0, page.bandY1);
            var bw = Math.abs(page.bandX1 - page.bandX0);
            var bh = Math.abs(page.bandY1 - page.bandY0);
            ctx.fillStyle = "rgba(10, 122, 255, 0.10)";
            ctx.fillRect(bx, by, bw, bh);
            ctx.strokeStyle = Theme.accent;
            ctx.strokeRect(bx, by, bw, bh);
        }

        page.drawLegend(ctx, r, anyMarked, anyMarkedFail);
    }

    function drawEmpty(ctx, text) {
        ctx.fillStyle = Theme.textTertiary;
        ctx.font = "13px 'Microsoft YaHei UI'";
        ctx.textAlign = "center";
        ctx.textBaseline = "middle";
        ctx.fillText(text, canvas.width / 2, canvas.height / 2);
    }

    function drawLegend(ctx, r, anyMarked, anyMarkedFail) {
        var data = page.selectedDataset();
        var entries = [[Theme.accent, "通过"]];
        if (page.showFail && data && data.hasLimits) {
            entries.push([Theme.dotFail, "Fail"]);
        }
        if (page.showMarked && anyMarked) {
            entries.push([Theme.markMagenta, "已标记"]);
        }
        if (page.showFail && page.showMarked && anyMarkedFail) {
            entries.push(["#9B1B5A", "标记 Fail"]);
        }
        if (entries.length <= 1) {
            return;
        }
        var itemWidths = [];
        var width = 0;
        for (var i = 0; i < entries.length; ++i) {
            var w = 16 + ctx.measureText(entries[i][1]).width;
            itemWidths.push(w);
            width += w + (i > 0 ? 12 : 0);
        }
        width += 20;
        if (width > r.w - 16) {
            return;
        }
        var height = 22;
        var left = r.x + r.w - width - 8;
        var top = r.y + 8;
        ctx.fillStyle = "rgba(255, 255, 255, 0.88)";
        ctx.fillRect(left, top, width, height);
        ctx.strokeStyle = Theme.border;
        ctx.strokeRect(left, top, width, height);
        ctx.textAlign = "left";
        ctx.textBaseline = "middle";
        var x = left + 10;
        for (var j = 0; j < entries.length; ++j) {
            ctx.fillStyle = entries[j][0];
            ctx.fillRect(x, top + height / 2 - 4, 8, 8);
            ctx.fillStyle = Theme.textSecondary;
            ctx.fillText(entries[j][1], x + 12, top + height / 2);
            x += itemWidths[j] + (j < entries.length - 1 ? 12 : 0);
        }
    }

    function niceStep(span, target) {
        if (!(span > 0)) {
            return 1;
        }
        var rough = span / Math.max(1, target);
        var power = Math.pow(10, Math.floor(Math.log10(rough)));
        var normalized = rough / power;
        var factor = normalized <= 1 ? 1 : (normalized <= 2 ? 2 : (normalized <= 5 ? 5 : 10));
        return Math.max(1, factor * power);
    }

    onChartDataChanged: {
        page.syncSelection(false);
        canvas.requestPaint();
    }
    onSelectedDataChanged: {
        canvas.requestPaint();
    }
    onShowFailChanged: canvas.requestPaint()
    onShowMarkedChanged: canvas.requestPaint()
    onToolChanged: canvas.requestPaint()
    onResetTokenChanged: page.resetChartView()
    onWidthChanged: canvas.requestPaint()
    onHeightChanged: canvas.requestPaint()
    onThemeDarkChanged: canvas.requestPaint()

    Component.onCompleted: {
        page.syncSelection(true);
    }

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
                    text: "Site 柱状图"
                    font.pixelSize: Theme.fsLabel
                    font.bold: true
                    color: Theme.textPrimary
                }

                Text {
                    Layout.fillWidth: true
                    text: page.summaryText
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textTertiary
                    elide: Text.ElideRight
                }

                AppComboBox {
                    id: fileSelector
                    Layout.preferredWidth: 220
                    enabled: page.datasetLabels.length > 0
                    model: page.datasetLabels
                    currentIndex: page.selectorIndex
                    onActivated: function (index) {
                        page.selectDataset(index);
                    }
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
                    page.bandX0 = mouse.x;
                    page.bandY0 = mouse.y;
                    page.bandX1 = mouse.x;
                    page.bandY1 = mouse.y;
                    if (page.effectiveTool === "pan") {
                        page.panX0 = mouse.x;
                        page.panY0 = mouse.y;
                        page.panDataX0 = page.viewXMin;
                        page.panDataY0 = page.viewYMin;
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
                        page.bandX1 = mouse.x;
                        page.bandY1 = mouse.y;
                        canvas.requestPaint();
                    }
                }

                onReleased: function (mouse) {
                    var r = page.plotRect();
                    var clickDistanceX = Math.abs(page.bandX1 - page.bandX0);
                    var clickDistanceY = Math.abs(page.bandY1 - page.bandY0);
                    if (page.effectiveTool === "pan") {
                        page.banding = false;
                        return;
                    }
                    if (clickDistanceX > 4 && clickDistanceY > 4) {
                        var xStart = page.viewXMin + (Math.min(page.bandX0, page.bandX1) - r.x) / r.w * (page.viewXMax - page.viewXMin);
                        var xEnd = page.viewXMin + (Math.max(page.bandX0, page.bandX1) - r.x) / r.w * (page.viewXMax - page.viewXMin);
                        var yEnd = page.viewYMax - (Math.min(page.bandY0, page.bandY1) - r.y) / r.h * (page.viewYMax - page.viewYMin);
                        var yStart = page.viewYMax - (Math.max(page.bandY0, page.bandY1) - r.y) / r.h * (page.viewYMax - page.viewYMin);
                        if (xEnd > xStart && yEnd > yStart) {
                            page.viewXMin = xStart;
                            page.viewXMax = xEnd;
                            page.viewYMin = yStart;
                            page.viewYMax = yEnd;
                        }
                    }
                    page.banding = false;
                    canvas.requestPaint();
                }

                onDoubleClicked: function (mouse) {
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
