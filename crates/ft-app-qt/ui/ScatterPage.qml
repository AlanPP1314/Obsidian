import QtQuick
import QtQuick.Layouts

Item {
    id: page
    property bool themeDark: Theme.dark
    required property var backend
    required property var series
    required property var stats
    required property var marked
    required property bool showLimits
    required property bool showMean
    required property bool showOutliers
    required property bool showLegend
    required property int pointSize
    property string tool: "pan"
    property int resetToken: 0

    property int hoverIndex: -1
    property real hoverX: 0
    property real hoverY: 0
    // 本轮实际绘制出的点（屏幕坐标 + 扁平索引）。命中测试只在这个集合内进行，
    // 这样密集采样下未绘制的中间点、被隐藏的异常值不会在空白处触发悬停。
    property var visiblePoints: []
    // 图例项点击区域（本帧绘制时填充）与按序列隐藏状态。
    property var legendHits: []
    property var hiddenSeries: ({})
    property int legendPressIndex: -1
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
    property real pendingClickX: 0
    property real pendingClickY: 0
    property bool pendingMark: false
    property bool doubleClickReset: false

    property real viewXMin: 0
    property real viewXMax: 1
    property real viewYMin: 0
    property real viewYMax: 1

    function plotRect() {
        var left = 64;
        var top = 16;
        var right = 16;
        var bottom = 40;
        return {
            x: left,
            y: top,
            w: Math.max(16, canvas.width - left - right),
            h: Math.max(16, canvas.height - top - bottom)
        };
    }

    function formatCount(value) {
        var text = String(Math.round(value));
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

    function tickText(value, step, isX) {
        if (isX) {
            return formatCount(value);
        }
        var magnitude = Math.abs(value);
        if (magnitude >= 10000 || (magnitude > 0 && magnitude < 0.001)) {
            return value.toExponential(1);
        }
        var decimals = Math.max(0, Math.min(6, Math.ceil(-Math.log10(Math.max(step, 1e-9))) + 1));
        return value.toFixed(decimals);
    }

    function seriesList() {
        return (page.series && page.series.series) || [];
    }

    // hitTest 返回跨序列的扁平点序号；这里映射回序列内的 x/y/pass。
    function flatPoint(index) {
        var list = page.seriesList();
        var offset = 0;
        for (var i = 0; i < list.length; ++i) {
            var item = list[i];
            var length = (item.y || []).length;
            if (index >= offset && index < offset + length) {
                var local = index - offset;
                return {
                    x: (item.x || [])[local],
                    y: (item.y || [])[local],
                    pass: (item.pass || [])[local] === true
                };
            }
            offset += length;
        }
        return null;
    }

    // 采样只取决于当前视口、像素列和当前有效数据（隐藏异常值时不参与采样）。
    // 每个 CPU 像素列最多保留 min/max 两个点；点稀疏时逐点。
    function collectSamples(r, item, baseIndex) {
        var points = item.y || [];
        var xpoints = item.x || [];
        var outliers = item.outlier || [];
        var count = points.length;
        var samples = [];
        if (count === 0) {
            return samples;
        }
        var spanX = viewXMax - viewXMin;
        var spanY = viewYMax - viewYMin;
        var dense = count > Math.max(1200, Math.floor(r.w * 3));
        if (!dense) {
            for (var k = 0; k < count; ++k) {
                var isOutlier = outliers[k] === true;
                if (isOutlier && !page.showOutliers) {
                    continue;
                }
                var x = xpoints[k];
                var y = points[k];
                if (!isFinite(x) || !isFinite(y)) {
                    continue;
                }
                var px = r.x + (x - viewXMin) / spanX * r.w;
                var py = r.y + r.h - (y - viewYMin) / spanY * r.h;
                if (px < r.x - 4 || px > r.x + r.w + 4 || py < r.y - 4 || py > r.y + r.h + 4) {
                    continue;
                }
                samples.push({
                    px: px,
                    py: py,
                    index: baseIndex + k,
                    x: x,
                    outlier: isOutlier
                });
            }
            return samples;
        }

        var columns = Math.max(1, Math.ceil(r.w));
        var minData = new Array(columns);
        var maxData = new Array(columns);
        var minY = new Array(columns);
        var maxY = new Array(columns);
        for (var c = 0; c < columns; ++c) {
            minData[c] = null;
            maxData[c] = null;
            minY[c] = Infinity;
            maxY[c] = -Infinity;
        }
        for (var j = 0; j < count; ++j) {
            var outlier = outliers[j] === true;
            if (outlier && !page.showOutliers) {
                continue;
            }
            var xj = xpoints[j];
            var yj = points[j];
            if (!isFinite(xj) || !isFinite(yj)) {
                continue;
            }
            var pxj = r.x + (xj - viewXMin) / spanX * r.w;
            var pyj = r.y + r.h - (yj - viewYMin) / spanY * r.h;
            if (pxj < r.x - 4 || pxj > r.x + r.w + 4 || pyj < r.y - 4 || pyj > r.y + r.h + 4) {
                continue;
            }
            var col = Math.floor(pxj - r.x);
            col = Math.max(0, Math.min(columns - 1, col));
            var sample = {
                px: pxj,
                py: pyj,
                index: baseIndex + j,
                x: xj,
                outlier: outlier
            };
            if (pyj < minY[col]) {
                minY[col] = pyj;
                minData[col] = sample;
            }
            if (pyj > maxY[col]) {
                maxY[col] = pyj;
                maxData[col] = sample;
            }
        }
        for (var d = 0; d < columns; ++d) {
            var lo = minData[d];
            var hi = maxData[d];
            if (lo === null) {
                continue;
            }
            samples.push(lo);
            if (hi !== null && hi.index !== lo.index) {
                samples.push(hi);
            }
        }
        return samples;
    }

    function drawPointPass(ctx, r, samples, color, size, markedSet, hasMark, drawMarked, visible) {
        var drawSize = drawMarked ? size + 1.5 : size;
        var radius = Math.max(0.75, drawSize / 2);
        var TAU = Math.PI * 2;
        ctx.fillStyle = drawMarked ? Theme.markMagenta : color;
        ctx.globalAlpha = hasMark && !drawMarked ? 0.32 : 0.92;
        ctx.beginPath();
        var any = false;
        for (var i = 0; i < samples.length; ++i) {
            var s = samples[i];
            if (!page.showOutliers && s.outlier) {
                continue;
            }
            if ((markedSet[s.x] === true) !== drawMarked) {
                continue;
            }
            ctx.moveTo(s.px + radius, s.py);
            ctx.arc(s.px, s.py, radius, 0, TAU);
            visible.push({ px: s.px, py: s.py, index: s.index });
            any = true;
        }
        if (any) {
            ctx.fill();
            if (drawMarked) {
                // 标记点除洋红填充外再加一圈深色描边，避免与系列颜色混淆，
                // 也为色觉差异用户提供形状/明度上的第二重区分。
                ctx.strokeStyle = Theme.textPrimary;
                ctx.lineWidth = 1;
                ctx.stroke();
            }
        }
    }

    function seriesKey(item, index) {
        return (item && item.datasetId !== undefined && item.datasetId !== null)
            ? String(item.datasetId)
            : String(index);
    }

    function isSeriesHidden(item, index) {
        return page.hiddenSeries[page.seriesKey(item, index)] === true;
    }

    function toggleSeriesHidden(index) {
        var list = page.seriesList();
        if (index < 0 || index >= list.length) {
            return;
        }
        var key = page.seriesKey(list[index], index);
        var copy = {};
        for (var k in page.hiddenSeries) {
            if (page.hiddenSeries[k] === true && k !== key) {
                copy[k] = true;
            }
        }
        if (page.hiddenSeries[key] !== true) {
            copy[key] = true;
        }
        page.hiddenSeries = copy;
        page.hoverIndex = -1;
        canvas.requestPaint();
    }

    function legendAt(px, py) {
        var hits = page.legendHits || [];
        for (var i = 0; i < hits.length; ++i) {
            var h = hits[i];
            if (px >= h.x && px <= h.x + h.w && py >= h.y && py <= h.y + h.h) {
                return h.index;
            }
        }
        return -1;
    }

    function padRange(min, max) {
        if (Math.abs(max - min) < 1e-12) {
            var delta = Math.abs(min) > 1 ? Math.abs(min) * 0.05 : 1;
            return { min: min - delta, max: max + delta };
        }
        var margin = (max - min) * 0.06;
        return { min: min - margin, max: max + margin };
    }

    // 隐藏异常值后按剩余有效数据与规格线重新计算视图范围，避免已隐藏的
    // 异常值继续把坐标轴撑旧。
    function viewBounds() {
        var data = page.series || {};
        var fallback = {
            xmin: data.xmin === undefined ? 0 : data.xmin,
            xmax: data.xmax === undefined ? 1 : data.xmax,
            ymin: data.ymin === undefined ? 0 : data.ymin,
            ymax: data.ymax === undefined ? 1 : data.ymax
        };
        if (page.showOutliers) {
            return fallback;
        }
        var xmin = Infinity;
        var xmax = -Infinity;
        var ymin = Infinity;
        var ymax = -Infinity;
        var list = page.seriesList();
        for (var i = 0; i < list.length; ++i) {
            var xs = list[i].x || [];
            var ys = list[i].y || [];
            var outs = list[i].outlier || [];
            var count = Math.min(xs.length, ys.length);
            for (var k = 0; k < count; ++k) {
                if (outs[k] === true) {
                    continue;
                }
                var x = xs[k];
                var y = ys[k];
                if (!isFinite(x) || !isFinite(y)) {
                    continue;
                }
                xmin = Math.min(xmin, x);
                xmax = Math.max(xmax, x);
                ymin = Math.min(ymin, y);
                ymax = Math.max(ymax, y);
            }
        }
        if (!isFinite(xmin) || !isFinite(xmax) || !isFinite(ymin) || !isFinite(ymax)) {
            return fallback;
        }
        if (page.showLimits) {
            if (typeof data.lower === "number" && isFinite(data.lower)) {
                ymin = Math.min(ymin, data.lower);
                ymax = Math.max(ymax, data.lower);
            }
            if (typeof data.upper === "number" && isFinite(data.upper)) {
                ymin = Math.min(ymin, data.upper);
                ymax = Math.max(ymax, data.upper);
            }
        }
        var xr = page.padRange(xmin, xmax);
        var yr = page.padRange(ymin, ymax);
        return { xmin: xr.min, xmax: xr.max, ymin: yr.min, ymax: yr.max };
    }

    function resetView() {
        var bounds = page.viewBounds();
        viewXMin = bounds.xmin;
        viewXMax = bounds.xmax;
        viewYMin = bounds.ymin;
        viewYMax = bounds.ymax;
        syncViewport();
        canvas.requestPaint();
    }

    function syncViewport() {
        if (page.backend && viewXMax > viewXMin && viewYMax > viewYMin) {
            page.backend.setViewport(viewXMin, viewXMax, viewYMin, viewYMax);
        }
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
        syncViewport();
        page.hoverIndex = -1;
        canvas.requestPaint();
    }

    function draw() {
        var ctx = canvas.getContext("2d");
        ctx.clearRect(0, 0, canvas.width, canvas.height);
        ctx.fillStyle = Theme.bgContent;
        ctx.fillRect(0, 0, canvas.width, canvas.height);

        page.visiblePoints = [];
        page.legendHits = [];
        var r = page.plotRect();
        var chartSeries = page.seriesList();
        var totalPoints = 0;
        for (var s = 0; s < chartSeries.length; ++s) {
            totalPoints += ((chartSeries[s].y || []).length);
        }
        if (totalPoints === 0 || viewXMax <= viewXMin || viewYMax <= viewYMin) {
            ctx.fillStyle = Theme.textTertiary;
            ctx.font = "13px 'Microsoft YaHei UI'";
            ctx.textAlign = "center";
            ctx.textBaseline = "middle";
            ctx.fillText("打开报告后显示散点", canvas.width / 2, canvas.height / 2);
            return;
        }

        var xStep = niceStep(viewXMax - viewXMin, 6);
        var yStep = niceStep(viewYMax - viewYMin, 5);
        var xFirst = Math.ceil(viewXMin / xStep) * xStep;
        var yFirst = Math.ceil(viewYMin / yStep) * yStep;

        ctx.font = "11px 'Microsoft YaHei UI'";
        ctx.lineWidth = 1;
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
            ctx.fillText(page.tickText(yt, yStep, false), r.x - 8, ty);
        }
        for (var xt = xFirst; xt <= viewXMax + 1e-9; xt += xStep) {
            var tx = r.x + (xt - viewXMin) / (viewXMax - viewXMin) * r.w;
            ctx.strokeStyle = Theme.grid;
            ctx.beginPath();
            ctx.moveTo(tx, r.y);
            ctx.lineTo(tx, r.y + r.h);
            ctx.stroke();
            ctx.fillStyle = Theme.textTertiary;
            ctx.textAlign = "center";
            ctx.textBaseline = "top";
            ctx.fillText(page.tickText(xt, xStep, true), tx, r.y + r.h + 8);
        }
        ctx.strokeStyle = Theme.border;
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
            lowerY = lineAt(page.series.lower, Theme.warning, [4, 4]);
            upperY = lineAt(page.series.upper, Theme.warning, [4, 4]);
        }
        if (page.showMean) {
            lineAt(page.series.mean, Theme.accent, [2, 3]);
        }

        var size = page.pointSize;
        var markedSet = {};
        for (var m = 0; m < page.marked.length; ++m) {
            markedSet[page.marked[m]] = true;
        }
        var hasMark = page.marked.length > 0;

        // 本帧实际绘制的点集合，供鼠标悬停/标记做命中测试；未绘制（如下采样
        // 丢弃的中间点、隐藏的异常值、隐藏序列、视口外的点）不会进入此集合。
        var visible = [];
        var baseOffsets = [];
        var runningBase = 0;
        for (var bi = 0; bi < chartSeries.length; ++bi) {
            baseOffsets.push(runningBase);
            runningBase += ((chartSeries[bi].y || []).length);
        }
        // 先对每个可见序列按视口/像素列采样一次；异常值和标记状态只影响
        // 已采样点的显隐与颜色，不重新采样，避免开关或标记后凭空多出/移走散点。
        var seriesSamples = [];
        for (var si = 0; si < chartSeries.length; ++si) {
            if (page.isSeriesHidden(chartSeries[si], si)) {
                seriesSamples.push([]);
            } else {
                seriesSamples.push(page.collectSamples(r, chartSeries[si], baseOffsets[si]));
            }
        }

        for (var passIndex = 0; passIndex < 2; ++passIndex) {
            if (passIndex === 1 && !hasMark) {
                continue;
            }
            for (var si2 = 0; si2 < chartSeries.length; ++si2) {
                if (page.isSeriesHidden(chartSeries[si2], si2)) {
                    continue;
                }
                page.drawPointPass(
                    ctx,
                    r,
                    seriesSamples[si2],
                    Theme.chartPalette[si2 % Theme.chartPalette.length],
                    size,
                    markedSet,
                    hasMark,
                    passIndex === 1,
                    visible
                );
            }
        }
        page.visiblePoints = visible;
        ctx.globalAlpha = 1;

        if (page.showLegend && chartSeries.length > 1) {
            var hits = [];
            var legendY = r.y + 18;
            var legendRight = r.x + r.w - 10;
            var dotRadius = 4;
            var textGap = 6;
            ctx.font = "11px 'Microsoft YaHei UI'";
            ctx.textBaseline = "middle";
            ctx.textAlign = "left";
            for (var li = chartSeries.length - 1; li >= 0; --li) {
                var legendItem = chartSeries[li];
                var label = legendItem.name || ("文件 " + (li + 1));
                var isHidden = page.isSeriesHidden(legendItem, li);
                var labelWidth = ctx.measureText(label).width;
                var itemWidth = dotRadius * 2 + textGap + labelWidth;
                var itemLeft = legendRight - itemWidth;
                if (itemLeft < r.x + 4) {
                    break;
                }
                ctx.globalAlpha = isHidden ? 0.35 : 1;
                ctx.fillStyle = Theme.chartPalette[li % Theme.chartPalette.length];
                ctx.beginPath();
                ctx.arc(itemLeft + dotRadius, legendY, dotRadius, 0, Math.PI * 2);
                ctx.fill();
                ctx.fillStyle = isHidden ? Theme.textTertiary : Theme.textSecondary;
                ctx.fillText(label, itemLeft + dotRadius * 2 + textGap, legendY);
                ctx.globalAlpha = 1;
                hits.push({
                    x: itemLeft - 8,
                    y: legendY - 12,
                    w: itemWidth + 16,
                    h: 24,
                    index: li
                });
                legendRight = itemLeft - 14;
            }
            page.legendHits = hits;
        }

        // 下限贴在左侧线下、上限贴在右侧线上，两条标签不必争同一列空间。
        if (page.showLimits) {
            if (lowerY !== null) {
                Theme.drawLimitTag(
                    ctx,
                    "LSL " + Theme.formatLimit(page.series.lower),
                    r.x + 6,
                    lowerY + 4,
                    "left",
                    r
                );
            }
            if (upperY !== null) {
                Theme.drawLimitTag(
                    ctx,
                    "USL " + Theme.formatLimit(page.series.upper),
                    r.x + r.w - 6,
                    upperY - 22,
                    "right",
                    r
                );
            }
        }

        if (page.hoverIndex >= 0) {
            var point = page.flatPoint(page.hoverIndex);
            if (point !== null && point.x !== undefined && point.y !== undefined) {
                var hx = r.x + (point.x - viewXMin) / (viewXMax - viewXMin) * r.w;
                var hy = r.y + r.h - (point.y - viewYMin) / (viewYMax - viewYMin) * r.h;
                ctx.strokeStyle = Theme.axis;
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
                ctx.strokeStyle = Theme.textPrimary;
                ctx.stroke();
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

    // 仅在当前实际绘制的点中找最近点，避免命中未绘制（下采样/隐藏异常值）的点。
    function hitTestVisible(px, py) {
        var list = page.visiblePoints;
        var reach = Math.max(8, page.pointSize * 0.5 + 5);
        var best = reach * reach;
        var bestIndex = -1;
        for (var i = 0; i < list.length; ++i) {
            var dx = list[i].px - px;
            var dy = list[i].py - py;
            var dist = dx * dx + dy * dy;
            if (dist <= best) {
                best = dist;
                bestIndex = list[i].index;
            }
        }
        return bestIndex;
    }

    function markAt(px, py) {
        var r = page.plotRect();
        var index = page.hitTestVisible(px, py);
        if (index >= 0) {
            page.backend.selectRect(px - 8, py - 8, px + 8, py + 8, r.x, r.y, r.w, r.h);
            canvas.requestPaint();
        }
    }

    onSeriesChanged: {
        resetView();
    }
    onResetTokenChanged: {
        resetChartView();
    }
    onMarkedChanged: canvas.requestPaint()
    onShowLimitsChanged: canvas.requestPaint()
    onShowMeanChanged: canvas.requestPaint()
    onPointSizeChanged: canvas.requestPaint()
    onToolChanged: canvas.requestPaint()
    onShowOutliersChanged: {
        page.hoverIndex = -1;
        page.hoverX = 0;
        page.hoverY = 0;
        page.pendingMark = false;
        page.banding = false;
        markTimer.stop();
        resetView();
    }
    onShowLegendChanged: canvas.requestPaint()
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
                    text: page.series.name || "主图表"
                    font.pixelSize: Theme.fsLabel
                    font.bold: true
                    color: Theme.textPrimary
                }

                Text {
                    Layout.fillWidth: true
                    text: page.series.unit ? ("单位 " + page.series.unit) : ""
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textTertiary
                    elide: Text.ElideRight
                }

                Text {
                    text: "均值 " + (page.stats.mean === null || page.stats.mean === undefined ? "—" : Number(page.stats.mean).toFixed(3))
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textSecondary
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
                    var legendIndex = page.legendAt(mouse.x, mouse.y);
                    if (legendIndex >= 0) {
                        page.legendPressIndex = legendIndex;
                        page.lastClickTime = 0;
                        return;
                    }
                    page.legendPressIndex = -1;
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
                    if (page.legendPressIndex >= 0) {
                        return;
                    }
                    if (page.doubleClickReset) {
                        return;
                    }
                    var r = page.plotRect();
                    if (pressed && page.tool === "pan") {
                        var dx = (mouse.x - page.panX0) / r.w * page.panWidth;
                        var dy = (mouse.y - page.panY0) / r.h * page.panHeight;
                        viewXMin = page.panDataX0 - dx;
                        viewXMax = viewXMin + page.panWidth;
                        viewYMin = page.panDataY0 + dy;
                        viewYMax = viewYMin + page.panHeight;
                        syncViewport();
                        canvas.requestPaint();
                        return;
                    }
                    if (pressed) {
                        page.bandX1 = mouse.x;
                        page.bandY1 = mouse.y;
                        canvas.requestPaint();
                        return;
                    }
                    if (page.legendAt(mouse.x, mouse.y) >= 0) {
                        if (page.hoverIndex !== -1) {
                            page.hoverIndex = -1;
                            canvas.requestPaint();
                        }
                        return;
                    }
                    var index = page.hitTestVisible(mouse.x, mouse.y);
                    if (index !== page.hoverIndex) {
                        page.hoverIndex = index;
                        page.hoverX = mouse.x;
                        page.hoverY = mouse.y;
                        canvas.requestPaint();
                    }
                }

                onReleased: function (mouse) {
                    if (page.legendPressIndex >= 0) {
                        var legendIndex = page.legendAt(mouse.x, mouse.y);
                        var pressedLegend = page.legendPressIndex;
                        page.legendPressIndex = -1;
                        page.banding = false;
                        if (legendIndex === pressedLegend) {
                            page.toggleSeriesHidden(pressedLegend);
                        }
                        return;
                    }
                    var r = page.plotRect();
                    if (page.doubleClickReset) {
                        page.doubleClickReset = false;
                        page.banding = false;
                        return;
                    }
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
                                syncViewport();
                            }
                        }
                    } else if (clickDistanceX > 4 || clickDistanceY > 4) {
                        page.backend.selectRect(page.bandX0, page.bandY0, page.bandX1, page.bandY1, r.x, r.y, r.w, r.h);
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
                radius: Theme.radiusLg
                color: Theme.bgContent
                border.color: Theme.borderStrong
                border.width: 1

                Text {
                    id: tooltipText
                    anchors.centerIn: parent
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textPrimary
                    text: {
                        if (page.hoverIndex < 0) {
                            return "";
                        }
                        var point = page.flatPoint(page.hoverIndex);
                        if (point === null || point.x === undefined || point.y === undefined) {
                            return "";
                        }
                        return "行 " + point.x + "  ·  " + Number(point.y).toFixed(4)
                            + "  ·  " + (point.pass ? "Pass" : "Fail");
                    }
                }
            }
        }
    }

    Component.onCompleted: canvas.requestPaint()

    function applyTool(name) {
        page.tool = name;
    }

    function resetChartView() {
        page.pendingMark = false;
        page.lastClickTime = 0;
        page.banding = false;
        markTimer.stop();
        page.hoverIndex = -1;
        resetView();
    }
}
