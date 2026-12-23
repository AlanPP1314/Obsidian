import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// 共用数据表格：固定表头、双向滚动、自适应列宽、排序、行选择、TSV 复制与可展开明细。
Item {
    id: table
    focus: true
    activeFocusOnTab: true
    clip: true

    required property var columns
    required property var rows

    property bool expandable: false
    property var detailComponent: null
    property var detailHeight: function (row) { return 0 }

    property int sortColumn: -1
    property bool sortDescending: false
    property var selectedIndices: []
    property real contentWidth: 0
    property var columnWidths: []
    property var columnOffsets: []

    property var expandedKeys: ({})
    property int _anchorIndex: -1
    property bool _ready: false
    property var _sortedRows: []

    property string hoverText: ""
    property real hoverX: 0
    property real hoverY: 0

    signal copyRequested()
    signal sortChanged()

    function visibleColumns() {
        return table.columns || [];
    }

    function rowKey(row) {
        if (row && row.__key !== undefined && row.__key !== null) {
            return String(row.__key);
        }
        try {
            return JSON.stringify(row);
        } catch (e) {
            return String(row);
        }
    }

    function rowDetailHeight(row) {
        if (!table.detailComponent || typeof table.detailHeight !== "function") {
            return 0;
        }
        var h = Number(table.detailHeight(row));
        return (isFinite(h) && h > 0) ? h : 0;
    }

    function isExpanded(index) {
        if (index < 0 || index >= table._sortedRows.length) {
            return false;
        }
        var key = table.rowKey(table._sortedRows[index]);
        return table.expandedKeys[key] === true;
    }

    function toggleExpand(index) {
        if (index < 0 || index >= table._sortedRows.length) {
            return;
        }
        var row = table._sortedRows[index];
        if (table.rowDetailHeight(row) <= 0) {
            return;
        }
        var key = table.rowKey(row);
        var next = {};
        for (var k in table.expandedKeys) {
            next[k] = table.expandedKeys[k];
        }
        next[key] = !(next[key] === true);
        table.expandedKeys = next;
    }

    function group(value) {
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

    function cellText(row, column) {
        if (!row || !column) {
            return "";
        }
        var value = row[column.key];
        if (value === undefined || value === null) {
            return "—";
        }
        if (column.format === "int") {
            return table.group(value);
        }
        if (column.format === "pct") {
            return Number(value).toFixed(2) + "%";
        }
        return String(value);
    }

    function sanitizeCell(value) {
        return String(value).replace(/[\t\r\n]+/g, " ");
    }

    function copyCellText(row, column) {
        if (!row || !column) {
            return "";
        }
        var value = row[column.key];
        if (value === undefined || value === null) {
            return "";
        }
        if (column.format === "int") {
            return table.sanitizeCell(String(value));
        }
        if (column.format === "pct") {
            return table.sanitizeCell(Number(value).toFixed(2) + "%");
        }
        return table.sanitizeCell(String(value));
    }

    function recomputeSort() {
        var source = table.rows || [];
        var pairs = [];
        for (var i = 0; i < source.length; ++i) {
            pairs.push({ row: source[i], index: i });
        }
        var cols = table.visibleColumns();
        if (table.sortColumn >= 0 && table.sortColumn < cols.length) {
            var column = cols[table.sortColumn];
            var descending = table.sortDescending;
            var numeric = column.format === "int" || column.format === "pct";
            pairs.sort(function (a, b) {
                var av = a.row ? a.row[column.key] : undefined;
                var bv = b.row ? b.row[column.key] : undefined;
                var cmp = 0;
                if (numeric) {
                    var an = Number(av);
                    var bn = Number(bv);
                    var aFinite = av !== null && av !== undefined && isFinite(an);
                    var bFinite = bv !== null && bv !== undefined && isFinite(bn);
                    if (aFinite && bFinite) {
                        cmp = an < bn ? -1 : (an > bn ? 1 : 0);
                    } else if (aFinite !== bFinite) {
                        cmp = aFinite ? -1 : 1;
                    }
                } else {
                    var as = (av === undefined || av === null) ? "" : String(av).toLowerCase();
                    var bs = (bv === undefined || bv === null) ? "" : String(bv).toLowerCase();
                    cmp = as < bs ? -1 : (as > bs ? 1 : 0);
                }
                if (cmp !== 0) {
                    return descending ? -cmp : cmp;
                }
                return a.index - b.index;
            });
        }
        var sorted = [];
        for (var j = 0; j < pairs.length; ++j) {
            sorted.push(pairs[j].row);
        }
        table._sortedRows = sorted;
    }

    function sortedRows() {
        return table._sortedRows;
    }

    function sortBy(columnIndex) {
        var cols = table.visibleColumns();
        if (columnIndex < 0 || columnIndex >= cols.length) {
            return;
        }
        if (table.sortColumn === columnIndex) {
            table.sortDescending = !table.sortDescending;
        } else {
            table.sortColumn = columnIndex;
            table.sortDescending = false;
        }
        table.selectedIndices = [];
        table._anchorIndex = -1;
        table.recomputeSort();
        table.sortChanged();
    }

    function hasDetailRows() {
        var source = table.rows || [];
        var count = Math.min(source.length, 5);
        for (var i = 0; i < count; ++i) {
            if (table.rowDetailHeight(source[i]) > 0) {
                return true;
            }
        }
        return false;
    }

    function textWidth(text, fontPx) {
        var metrics = fontPx === Theme.fsSmall ? titleMetrics : bodyMetrics;
        metrics.text = String(text);
        var width = metrics.advanceWidth;
        if (!(width > 0)) {
            width = metrics.width;
        }
        return (width > 0) ? width : 0;
    }

    function measureColumns() {
        if (!table._ready) {
            return;
        }
        var cols = table.visibleColumns();
        var source = table.rows || [];
        var sampleCount = Math.min(source.length, 500);
        var hasDetail = table.hasDetailRows();
        var natural = [];
        var total = 0;
        for (var c = 0; c < cols.length; ++c) {
            var column = cols[c];
            var minWidth = column.minWidth !== undefined ? Number(column.minWidth) : 72;
            var maxWidth = column.maxWidth !== undefined ? Number(column.maxWidth) : 360;
            if (!(maxWidth >= minWidth)) {
                maxWidth = minWidth;
            }
            var width = table.textWidth(column.title || "", Theme.fsSmall) + 16;
            for (var r = 0; r < sampleCount; ++r) {
                var text = table.cellText(source[r], column);
                if (!text || text.length === 0) {
                    continue;
                }
                var measured = table.textWidth(text, Theme.fsBody) + 16;
                if (c === 0 && hasDetail) {
                    measured += 10;
                }
                if (measured > width) {
                    width = measured;
                }
            }
            if (column.width !== undefined && Number(column.width) > width) {
                width = Number(column.width);
            }
            if (c === 0 && hasDetail) {
                width += 10;
            }
            width = Math.max(minWidth, Math.min(maxWidth, width));
            natural.push(width);
            total += width;
        }
        if (natural.length === 0) {
            table.columnWidths = [];
            table.columnOffsets = [];
            table.contentWidth = Math.max(0, table.width);
            return;
        }
        var available = Math.max(0, table.width);
        var widths = [];
        var offsets = [];
        var content = 0;
        if (total <= available && available > 0 && total > 0) {
            var acc = 0;
            for (var i = 0; i < natural.length; ++i) {
                offsets.push(acc);
                var scaled = i === natural.length - 1
                    ? available - acc
                    : natural[i] * available / total;
                widths.push(scaled);
                acc += scaled;
            }
            content = available;
        } else {
            var sum = 0;
            for (var j = 0; j < natural.length; ++j) {
                offsets.push(sum);
                widths.push(natural[j]);
                sum += natural[j];
            }
            content = sum;
        }
        table.columnOffsets = offsets;
        table.columnWidths = widths;
        table.contentWidth = content;
    }

    function cellColumnAtX(x) {
        var offsets = table.columnOffsets;
        for (var i = offsets.length - 1; i >= 0; --i) {
            if (x >= offsets[i]) {
                return i;
            }
        }
        return -1;
    }

    function tooltipTextWidth(text) {
        if (!text || text.length === 0) {
            return 40;
        }
        return Math.min(420, Math.max(40, table.textWidth(text, Theme.fsSmall) + 2));
    }

    function toggleRow(index, modifiers) {
        var total = table._sortedRows.length;
        if (index < 0 || index >= total) {
            return;
        }
        var mods = (modifiers === undefined || modifiers === null) ? 0 : modifiers;
        var ctrl = false;
        var shift = false;
        if (typeof mods === "number") {
            ctrl = (mods & Qt.ControlModifier) !== 0;
            shift = (mods & Qt.ShiftModifier) !== 0;
        } else if (typeof mods === "string") {
            var lower = mods.toLowerCase();
            ctrl = lower.indexOf("ctrl") >= 0 || lower.indexOf("control") >= 0;
            shift = lower.indexOf("shift") >= 0;
        } else if (typeof mods === "object") {
            ctrl = !!mods.ctrlKey;
            shift = !!mods.shiftKey;
        }
        var selection = table.selectedIndices.slice();
        if (ctrl) {
            var pos = selection.indexOf(index);
            if (pos >= 0) {
                selection.splice(pos, 1);
            } else {
                selection.push(index);
            }
            selection.sort(function (a, b) { return a - b; });
            table.selectedIndices = selection;
            table._anchorIndex = index;
        } else if (shift && table._anchorIndex >= 0 && table._anchorIndex < total) {
            var start = Math.min(table._anchorIndex, index);
            var end = Math.max(table._anchorIndex, index);
            var range = [];
            for (var row = start; row <= end; ++row) {
                range.push(row);
            }
            table.selectedIndices = range;
        } else {
            table.selectedIndices = [index];
            table._anchorIndex = index;
        }
    }

    function selectAll() {
        var all = [];
        for (var i = 0; i < table._sortedRows.length; ++i) {
            all.push(i);
        }
        table.selectedIndices = all;
        table._anchorIndex = all.length > 0 ? 0 : -1;
    }

    function copyText(includeAll) {
        var cols = table.visibleColumns();
        if (cols.length === 0) {
            return "";
        }
        var source = table._sortedRows;
        var header = [];
        for (var c = 0; c < cols.length; ++c) {
            header.push(table.sanitizeCell(cols[c].title || ""));
        }
        var lines = [header.join("\t")];
        var indices = [];
        if (includeAll) {
            for (var i = 0; i < source.length; ++i) {
                indices.push(i);
            }
        } else {
            var selected = table.selectedIndices.slice();
            selected.sort(function (a, b) { return a - b; });
            for (var s = 0; s < selected.length; ++s) {
                if (selected[s] >= 0 && selected[s] < source.length) {
                    indices.push(selected[s]);
                }
            }
        }
        for (var r = 0; r < indices.length; ++r) {
            var row = source[indices[r]];
            var cells = [];
            for (var j = 0; j < cols.length; ++j) {
                cells.push(table.copyCellText(row, cols[j]));
            }
            lines.push(cells.join("\t"));
        }
        return lines.join("\n");
    }

    function writeClipboard(text) {
        clipboard.text = text;
        clipboard.selectAll();
        clipboard.copy();
    }

    function copySelected() {
        if (table.selectedIndices.length === 0) {
            return "";
        }
        var text = table.copyText(false);
        if (text.length === 0) {
            return "";
        }
        table.writeClipboard(text);
        table.copyRequested();
        return text;
    }

    function copyAll() {
        if (table._sortedRows.length === 0) {
            return "";
        }
        var text = table.copyText(true);
        if (text.length === 0) {
            return "";
        }
        table.writeClipboard(text);
        table.copyRequested();
        return text;
    }

    function clearSelectionState() {
        table.selectedIndices = [];
        table._anchorIndex = -1;
        table.hoverText = "";
    }

    onRowsChanged: {
        if (!table._ready) {
            return;
        }
        table.clearSelectionState();
        table.recomputeSort();
        table.measureColumns();
    }

    onColumnsChanged: {
        if (!table._ready) {
            return;
        }
        if (table.sortColumn >= table.visibleColumns().length) {
            table.sortColumn = -1;
            table.sortDescending = false;
        }
        table.recomputeSort();
        table.measureColumns();
    }

    onWidthChanged: table.measureColumns()
    onDetailComponentChanged: table.measureColumns()
    onDetailHeightChanged: table.measureColumns()

    Component.onCompleted: {
        table._ready = true;
        table.recomputeSort();
        table.measureColumns();
    }

    Keys.onPressed: function (event) {
        if (event.key === Qt.Key_C && (event.modifiers & Qt.ControlModifier)) {
            table.copySelected();
            event.accepted = true;
        } else if (event.key === Qt.Key_A && (event.modifiers & Qt.ControlModifier)) {
            table.selectAll();
            event.accepted = true;
        }
    }

    TextMetrics {
        id: titleMetrics
        font.family: "Microsoft YaHei UI"
        font.pixelSize: Theme.fsSmall
    }

    TextMetrics {
        id: bodyMetrics
        font.family: "Microsoft YaHei UI"
        font.pixelSize: Theme.fsBody
    }

    TextEdit {
        id: clipboard
        objectName: "tableClipboard"
        visible: false
        width: 1
        height: 1
    }

    // ── 顶部工具栏 ───────────────────────────────────────
    Item {
        id: toolbar
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        height: 30

        Rectangle {
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            height: 1
            color: Theme.separator
        }

        Text {
            anchors.left: parent.left
            anchors.leftMargin: Theme.spaceSm
            anchors.verticalCenter: parent.verticalCenter
            text: table.selectedIndices.length > 0
                ? "已选 " + table.selectedIndices.length + " 行"
                : ""
            font.pixelSize: Theme.fsSmall
            color: Theme.textTertiary
        }

        Rectangle {
            id: copySelectedButton
            objectName: "tableCopyButton"
            anchors.right: copyAllButton.left
            anchors.rightMargin: Theme.spaceSm
            anchors.verticalCenter: parent.verticalCenter
            width: 48
            height: 22
            radius: Theme.radiusSm
            enabled: table.selectedIndices.length > 0
            color: !enabled
                ? Theme.bgStatus
                : (copySelectedMouse.pressed
                    ? Theme.bgPressed
                    : (copySelectedButton.hovered ? Theme.bgHover : Theme.bgContent))
            border.color: Theme.border
            border.width: 1
            opacity: enabled ? 1.0 : 0.6
            property bool hovered: false
            signal clicked()

            Text {
                anchors.centerIn: parent
                text: "复制"
                font.pixelSize: Theme.fsSmall
                color: copySelectedButton.enabled ? Theme.textPrimary : Theme.textTertiary
            }

            MouseArea {
                id: copySelectedMouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: copySelectedButton.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                onClicked: copySelectedButton.clicked()
                onEntered: copySelectedButton.hovered = true
                onExited: copySelectedButton.hovered = false
            }

            onClicked: table.copySelected()
        }

        Rectangle {
            id: copyAllButton
            objectName: "tableCopyAllButton"
            anchors.right: parent.right
            anchors.rightMargin: Theme.spaceSm
            anchors.verticalCenter: parent.verticalCenter
            width: 72
            height: 22
            radius: Theme.radiusSm
            enabled: table._sortedRows.length > 0
            color: !enabled
                ? Theme.bgStatus
                : (copyAllMouse.pressed
                    ? Theme.bgPressed
                    : (copyAllButton.hovered ? Theme.bgHover : Theme.bgContent))
            border.color: Theme.border
            border.width: 1
            opacity: enabled ? 1.0 : 0.6
            property bool hovered: false
            signal clicked()

            Text {
                anchors.centerIn: parent
                text: "复制全部"
                font.pixelSize: Theme.fsSmall
                color: copyAllButton.enabled ? Theme.textPrimary : Theme.textTertiary
            }

            MouseArea {
                id: copyAllMouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: copyAllButton.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                onClicked: copyAllButton.clicked()
                onEntered: copyAllButton.hovered = true
                onExited: copyAllButton.hovered = false
            }

            onClicked: table.copyAll()
        }
    }

    // ── 固定表头（横向与表体同步） ───────────────────────
    Flickable {
        id: headerFlick
        objectName: "tableHeader"
        anchors.top: toolbar.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        height: 26
        clip: true
        interactive: false
        contentWidth: table.contentWidth
        contentHeight: height
        contentX: body.contentX
        boundsBehavior: Flickable.StopAtBounds

        Item {
            width: table.contentWidth
            height: headerFlick.height

            Repeater {
                model: table.visibleColumns()

                delegate: Item {
                    id: headerCell
                    required property int index
                    readonly property var column: table.visibleColumns()[headerCell.index] || ({})
                    readonly property var sortState: table.sortColumn === headerCell.index
                        ? (table.sortDescending ? -1 : 1)
                        : 0
                    x: table.columnOffsets[headerCell.index] || 0
                    width: table.columnWidths[headerCell.index] || 0
                    height: headerFlick.height

                    Rectangle {
                        anchors.fill: parent
                        color: headerMouse.containsMouse ? Theme.bgHover : "transparent"
                    }

                    Text {
                        anchors.fill: parent
                        leftPadding: Theme.spaceSm
                        rightPadding: Theme.spaceSm
                        text: (headerCell.column.title || "")
                            + (headerCell.sortState === 1 ? "  ▲" : (headerCell.sortState === -1 ? "  ▼" : ""))
                        font.pixelSize: Theme.fsSmall
                        color: Theme.textTertiary
                        horizontalAlignment: headerCell.column.align === "right"
                            ? Text.AlignRight
                            : Text.AlignLeft
                        verticalAlignment: Text.AlignVCenter
                        elide: Text.ElideRight
                    }

                    MouseArea {
                        id: headerMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: table.sortBy(headerCell.index)
                    }
                }
            }
        }
    }

    Rectangle {
        id: headerSeparator
        anchors.top: headerFlick.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        height: 1
        color: Theme.separator
    }

    // ── 表体：外层横向滚动 + 内部纵向 ListView ────────────
    Item {
        id: bodyArea
        anchors.top: headerSeparator.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        clip: true

        Flickable {
            id: body
            objectName: "tableBody"
            anchors.fill: parent
            clip: true
            flickableDirection: Flickable.HorizontalFlick
            contentWidth: table.contentWidth
            contentHeight: height
            boundsBehavior: Flickable.StopAtBounds
            interactive: table.contentWidth > body.width

            ScrollBar.horizontal: ScrollBar {
                policy: ScrollBar.AsNeeded
            }

            ListView {
                id: listView
                objectName: "tableRows"
                width: Math.max(table.contentWidth, body.width)
                height: body.height
                clip: true
                model: table._sortedRows
                boundsBehavior: Flickable.StopAtBounds
                reuseItems: false
                flickableDirection: Flickable.VerticalFlick

                ScrollBar.vertical: ScrollBar {
                    policy: ScrollBar.AsNeeded
                }

                delegate: Item {
                    id: rowItem
                    required property int index
                    readonly property var row: (rowItem.index >= 0
                        && rowItem.index < table._sortedRows.length)
                        ? table._sortedRows[rowItem.index]
                        : null
                    readonly property bool expanded: table.isExpanded(rowItem.index)
                    readonly property real detailH: table.rowDetailHeight(rowItem.row)
                    property bool hovered: false
                    width: listView.width
                    height: Theme.rowHeight + (rowItem.expanded ? rowItem.detailH : 0)

                    Rectangle {
                        id: rowBackground
                        width: rowItem.width
                        height: Theme.rowHeight
                        color: table.selectedIndices.indexOf(rowItem.index) >= 0
                            ? Theme.accentSoft
                            : (rowItem.hovered ? Theme.bgHover : "transparent")
                    }

                    Rectangle {
                        y: Theme.rowHeight - 1
                        width: rowItem.width
                        height: 1
                        color: Theme.separator
                    }

                    Item {
                        id: cellRow
                        width: rowItem.width
                        height: Theme.rowHeight

                        Repeater {
                            model: table.visibleColumns()

                            delegate: Text {
                                id: cellText
                                required property int index
                                readonly property var column: table.visibleColumns()[cellText.index] || ({})
                                x: table.columnOffsets[cellText.index] || 0
                                width: table.columnWidths[cellText.index] || 0
                                height: Theme.rowHeight
                                leftPadding: (cellText.index === 0 && rowItem.detailH > 0)
                                    ? 22
                                    : Theme.spaceSm
                                rightPadding: Theme.spaceSm
                                text: table.cellText(rowItem.row, cellText.column)
                                font.pixelSize: Theme.fsBody
                                color: cellText.column.align === "right"
                                    ? Theme.textPrimary
                                    : Theme.textSecondary
                                horizontalAlignment: cellText.column.align === "right"
                                    ? Text.AlignRight
                                    : Text.AlignLeft
                                verticalAlignment: Text.AlignVCenter
                                elide: Text.ElideRight
                            }
                        }
                    }

                    Rectangle {
                        visible: rowItem.expanded && rowItem.detailH > 0
                        x: 0
                        y: Theme.rowHeight
                        width: rowItem.width
                        height: rowItem.detailH
                        color: Theme.bgStatus
                    }

                    Loader {
                        id: detailLoader
                        x: 0
                        y: Theme.rowHeight
                        width: rowItem.width
                        height: rowItem.expanded ? rowItem.detailH : 0
                        visible: rowItem.expanded && rowItem.detailH > 0
                        active: rowItem.expanded && rowItem.detailH > 0
                        sourceComponent: table.detailComponent
                        onLoaded: {
                            var content = detailLoader.item;
                            if (content) {
                                content.rowData = rowItem.row;
                                try {
                                    content.rowIndex = rowItem.index;
                                } catch (e) {
                                }
                            }
                        }
                    }

                    Binding {
                        target: detailLoader.item
                        property: "rowData"
                        value: rowItem.row
                        when: detailLoader.item !== null
                    }

                    MouseArea {
                        id: rowMouse
                        width: rowItem.width
                        height: Theme.rowHeight
                        hoverEnabled: true
                        acceptedButtons: Qt.LeftButton

                        onClicked: function (mouse) {
                            table.forceActiveFocus();
                            table.toggleRow(rowItem.index, mouse.modifiers);
                        }

                        onDoubleClicked: function (mouse) {
                            table.forceActiveFocus();
                            if (rowItem.detailH > 0) {
                                table.toggleExpand(rowItem.index);
                            }
                        }

                        onEntered: rowItem.hovered = true

                        onExited: {
                            rowItem.hovered = false;
                            table.hoverText = "";
                        }

                        onPositionChanged: function (mouse) {
                            var cols = table.visibleColumns();
                            var columnIndex = table.cellColumnAtX(mouse.x);
                            if (columnIndex >= 0 && columnIndex < cols.length) {
                                var text = table.cellText(rowItem.row, cols[columnIndex]);
                                if (text && text.length > 0) {
                                    var point = rowItem.mapToItem(table, mouse.x, mouse.y);
                                    table.hoverText = text;
                                    table.hoverX = point.x;
                                    table.hoverY = point.y;
                                    return;
                                }
                            }
                            table.hoverText = "";
                        }
                    }

                    Item {
                        id: expandArrow
                        visible: rowItem.detailH > 0
                        x: 0
                        y: 0
                        width: 18
                        height: Theme.rowHeight
                        z: 2

                        Text {
                            anchors.centerIn: parent
                            text: rowItem.expanded ? "▾" : "▸"
                            font.pixelSize: Theme.fsSmall
                            color: Theme.textTertiary
                        }

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: function (mouse) {
                                table.forceActiveFocus();
                                table.toggleExpand(rowItem.index);
                            }
                        }
                    }
                }
            }
        }

        Text {
            anchors.centerIn: parent
            visible: table._sortedRows.length === 0
            text: "没有可显示的行"
            font.pixelSize: Theme.fsBody
            color: Theme.textTertiary
            z: 3
        }
    }

    // ── 悬停完整内容 Tooltip ────────────────────────────
    Rectangle {
        id: tooltip
        objectName: "tableTooltip"
        visible: table.hoverText.length > 0
        z: 100
        x: Math.max(0, Math.min(table.width - width, table.hoverX + 12))
        y: Math.max(0, Math.min(table.height - height, table.hoverY + 14))
        width: tooltipText.width + Theme.spaceSm * 2
        height: tooltipText.height + Theme.spaceSm * 2
        radius: Theme.radius
        color: Theme.bgContent
        border.color: Theme.borderStrong
        border.width: 1

        Text {
            id: tooltipText
            x: Theme.spaceSm
            y: Theme.spaceSm
            width: table.tooltipTextWidth(table.hoverText)
            text: table.hoverText
            font.pixelSize: Theme.fsSmall
            color: Theme.textPrimary
            wrapMode: Text.Wrap
        }
    }
}
