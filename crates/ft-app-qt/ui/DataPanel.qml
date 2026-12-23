import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// 数据抽屉内容：数据集与测试项。过滤、分组统一在属性面板中操作。
Rectangle {
    id: panel
    required property var backend
    required property var items
    required property var datasets

    signal closeRequested()
    signal openRequested()
    signal datasetRemoveRequested(var id)
    signal datasetActivateRequested(var id)

    property string query: ""
    property var filtered: computeFiltered(items, query)
    property real datasetHeight: 148
    readonly property int scopedCount: (panel.datasets || []).filter(function (dataset) {
        return dataset.inScope === true;
    }).length

    function datasetIdsCsv() {
        return (panel.datasets || []).map(function (dataset) {
            return dataset.id;
        }).join(",");
    }

    function computeFiltered(list, text) {
        if (!list || list.length === 0) {
            return [];
        }
        var needle = (text || "").toLowerCase();
        if (needle.length === 0) {
            return list;
        }
        return list.filter(function (item) {
            var name = (item.name || "").toLowerCase();
            return name.indexOf(needle) >= 0 || String(item.number).indexOf(needle) >= 0;
        });
    }

    function formatLimit(value) {
        if (value === null || value === undefined) {
            return "—";
        }
        var magnitude = Math.abs(value);
        if (magnitude >= 1000 || (magnitude > 0 && magnitude < 0.01)) {
            return value.toExponential(1);
        }
        return String(Math.round(value * 1000) / 1000);
    }

    function limitsText(item) {
        var lower = item.lower;
        var upper = item.upper;
        if (lower === null && upper === null) {
            return "";
        }
        return formatLimit(lower) + " … " + formatLimit(upper);
    }

    color: "transparent"

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Item {
            Layout.fillWidth: true
            Layout.preferredHeight: 40

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: Theme.spaceMd
                anchors.rightMargin: Theme.spaceSm
                spacing: Theme.spaceXs

                Text {
                    Layout.fillWidth: true
                    text: "数据"
                    font.pixelSize: Theme.fsLabel
                    font.bold: true
                    color: Theme.textPrimary
                }

                AppButton {
                    implicitHeight: 32
                    leftPadding: Theme.spaceSm
                    rightPadding: Theme.spaceSm
                    text: "打开报告"
                    variant: "ghost"
                    enabled: !panel.backend.loading
                    onClicked: panel.openRequested()
                }

                AppButton {
                    implicitWidth: 32
                    implicitHeight: 32
                    leftPadding: 0
                    rightPadding: 0
                    text: "✕"
                    variant: "ghost"
                    onClicked: panel.closeRequested()
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Theme.separator
        }

        Item {
            Layout.fillWidth: true
            Layout.minimumHeight: 64
            Layout.preferredHeight: Math.max(64, Math.min(panel.datasetHeight, panel.height * 0.6))

            ColumnLayout {
                anchors.fill: parent
                anchors.leftMargin: Theme.spaceMd
                anchors.rightMargin: Theme.spaceMd
                anchors.topMargin: Theme.spaceSm
                anchors.bottomMargin: Theme.spaceSm
                spacing: Theme.spaceXs

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Theme.spaceXs

                    Text {
                        Layout.fillWidth: true
                        text: panel.datasets.length > 0 ? "数据集 · " + panel.datasets.length : "数据集"
                        font.pixelSize: Theme.fsSmall
                        color: Theme.textTertiary
                    }

                    AppButton {
                        objectName: "selectAllButton"
                        implicitHeight: 22
                        leftPadding: Theme.spaceXs
                        rightPadding: Theme.spaceXs
                        text: "全选"
                        variant: "ghost"
                        enabled: !panel.backend.loading && panel.datasets.length > 0
                        onClicked: panel.backend.setDatasetScope(panel.datasetIdsCsv())
                    }

                    AppButton {
                        objectName: "clearScopeButton"
                        implicitHeight: 22
                        leftPadding: Theme.spaceXs
                        rightPadding: Theme.spaceXs
                        text: "清空"
                        variant: "ghost"
                        enabled: !panel.backend.loading && panel.scopedCount > 0
                        onClicked: panel.backend.setDatasetScope("")
                    }
                }

                Text {
                    objectName: "scopeEmptyHint"
                    visible: panel.datasets.length > 0 && panel.scopedCount === 0
                    text: "未选择文件，图表将为空"
                    font.pixelSize: Theme.fsSmall
                    color: Theme.warning
                }

                ListView {
                    id: datasetList
                    objectName: "datasetList"
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    model: panel.datasets
                    delegate: Rectangle {
                        width: ListView.view.width
                        height: 34
                        color: modelData.active ? Theme.accentSoft : (datasetHover.containsMouse ? Theme.bgHover : "transparent")

                        Rectangle {
                            anchors.left: parent.left
                            anchors.top: parent.top
                            anchors.bottom: parent.bottom
                            width: 2
                            color: modelData.active ? Theme.accent : "transparent"
                        }

                        AppCheckbox {
                            anchors.left: parent.left
                            anchors.leftMargin: Theme.spaceSm
                            anchors.verticalCenter: parent.verticalCenter
                            z: 2
                            checked: modelData.inScope === true
                            enabled: !panel.backend.loading
                            onToggled: function (checked) {
                                panel.backend.toggleDatasetScope(modelData.id, checked);
                            }
                        }

                        Text {
                            anchors.left: parent.left
                            anchors.leftMargin: Theme.spaceLg + 18
                            anchors.right: warnBadge.left
                            anchors.rightMargin: Theme.spaceSm
                            anchors.verticalCenter: parent.verticalCenter
                            text: modelData.name
                            font.pixelSize: Theme.fsLabel
                            color: modelData.active ? Theme.accentText : Theme.textPrimary
                            elide: Text.ElideMiddle
                        }

                        Text {
                            id: warnBadge
                            anchors.right: rowCount.left
                            anchors.rightMargin: Theme.spaceSm
                            anchors.verticalCenter: parent.verticalCenter
                            visible: modelData.compatible === false
                            text: "⚠"
                            font.pixelSize: Theme.fsLabel
                            color: "#B25000"
                            ToolTip.visible: warnMouse.containsMouse
                            ToolTip.text: modelData.mismatch === "count" ? "测试项数量不同，建议剔除后再对比" : "测试项名称或顺序不同，建议剔除后再对比"
                            MouseArea {
                                id: warnMouse
                                anchors.fill: parent
                                hoverEnabled: true
                            }
                        }

                        Text {
                            id: rowCount
                            anchors.right: removeButton.left
                            anchors.rightMargin: Theme.spaceXs
                            anchors.verticalCenter: parent.verticalCenter
                            text: modelData.rows + " 行"
                            font.pixelSize: Theme.fsSmall
                            color: Theme.textTertiary
                        }

                        AppButton {
                            id: removeButton
                            anchors.right: parent.right
                            anchors.rightMargin: 2
                            anchors.verticalCenter: parent.verticalCenter
                            implicitWidth: 30
                            implicitHeight: 30
                            leftPadding: 0
                            rightPadding: 0
                            text: "✕"
                            variant: "ghost"
                            hoverEnabled: true
                            enabled: !panel.backend.loading
                            onClicked: panel.datasetRemoveRequested(modelData.id)

                            ToolTip.visible: hovered
                            ToolTip.delay: 400
                            ToolTip.text: "移除数据集"
                        }

                        MouseArea {
                            id: datasetHover
                            anchors.fill: parent
                            anchors.leftMargin: Theme.spaceLg + 22
                            anchors.rightMargin: 36
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            enabled: !panel.backend.loading
                            onClicked: panel.datasetActivateRequested(modelData.id)
                        }
                    }

                    Text {
                        anchors.centerIn: parent
                        visible: panel.datasets.length === 0
                        text: "尚未加载报告"
                        color: Theme.textTertiary
                        font.pixelSize: Theme.fsSmall
                    }
                }
            }
        }

        Rectangle {
            id: datasetSplitter
            Layout.fillWidth: true
            Layout.preferredHeight: 8
            color: "transparent"

            Rectangle {
                anchors.centerIn: parent
                width: 40
                height: 2
                radius: 1
                color: splitArea.pressed ? Theme.accent : (splitArea.containsMouse ? Theme.textTertiary : Theme.border)
            }

            MouseArea {
                id: splitArea
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.SplitVCursor
                property real pressY: 0
                property real pressHeight: 0
                onPressed: function (mouse) {
                    pressY = mapToItem(panel, mouse.x, mouse.y).y;
                    pressHeight = panel.datasetHeight;
                }
                onPositionChanged: function (mouse) {
                    if (!pressed) {
                        return;
                    }
                    var y = mapToItem(panel, mouse.x, mouse.y).y;
                    panel.datasetHeight = Math.max(64, Math.min(panel.height * 0.6, pressHeight + (y - pressY)));
                }
            }
        }

        AppTextField {
            Layout.fillWidth: true
            Layout.leftMargin: Theme.spaceMd
            Layout.rightMargin: Theme.spaceMd
            Layout.topMargin: Theme.spaceSm
            placeholderText: "搜索测试项"
            onTextChanged: panel.query = text
        }

        Text {
            Layout.leftMargin: Theme.spaceMd
            Layout.topMargin: Theme.spaceXs
            Layout.bottomMargin: Theme.spaceXs
            text: panel.filtered.length + " / " + (panel.items ? panel.items.length : 0) + " 项"
            font.pixelSize: Theme.fsSmall
            color: Theme.textTertiary
        }

        ListView {
            id: itemList
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            model: panel.filtered
            delegate: Rectangle {
                id: row
                width: ListView.view.width
                height: Theme.rowHeight

                readonly property bool active: panel.backend.activeItem === modelData.number

                color: row.active ? Theme.accentSoft : (rowHover.containsMouse ? Theme.bgHover : "transparent")

                Rectangle {
                    anchors.left: parent.left
                    anchors.top: parent.top
                    anchors.bottom: parent.bottom
                    width: 2
                    color: row.active ? Theme.accent : "transparent"
                }

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: Theme.spaceMd
                    anchors.rightMargin: Theme.spaceSm
                    spacing: Theme.spaceSm

                    Text {
                        Layout.preferredWidth: 20
                        text: modelData.number
                        font.pixelSize: Theme.fsSmall
                        color: row.active ? Theme.accentText : Theme.textTertiary
                        horizontalAlignment: Text.AlignRight
                    }

                    Text {
                        Layout.fillWidth: true
                        text: modelData.name
                        font.pixelSize: Theme.fsLabel
                        color: Theme.textPrimary
                        elide: Text.ElideRight
                    }

                    Text {
                        text: panel.limitsText(modelData)
                        font.pixelSize: Theme.fsSmall
                        color: Theme.textTertiary
                        visible: text.length > 0
                    }
                }

                MouseArea {
                    id: rowHover
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    enabled: !panel.backend.loading
                    onClicked: panel.backend.selectItem(modelData.number)
                }
            }
        }
    }
}
