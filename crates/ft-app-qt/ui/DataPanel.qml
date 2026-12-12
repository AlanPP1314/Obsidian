import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "Theme.js" as Theme

Rectangle {
    id: panel
    required property var backend
    required property var items
    required property var datasets

    property string query: ""
    property var filtered: computeFiltered(items, query)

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

    color: Theme.surface

    Rectangle {
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        width: 1
        color: Theme.border
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 32
            color: Theme.headerBg

            Text {
                anchors.left: parent.left
                anchors.leftMargin: Theme.spaceMd
                anchors.verticalCenter: parent.verticalCenter
                text: "DATA IN ANALYSIS"
                font.pixelSize: Theme.fsSmall
                font.bold: true
                color: Theme.textSecondary
            }
        }

        Item {
            Layout.fillWidth: true
            Layout.preferredHeight: 92

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: Theme.spaceMd
                spacing: Theme.spaceXs

                Text {
                    text: "数据集"
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textMuted
                }

                ListView {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    model: panel.datasets
                    delegate: Rectangle {
                        width: ListView.view.width
                        height: 34
                        color: "transparent"

                        Column {
                            anchors.left: parent.left
                            anchors.verticalCenter: parent.verticalCenter
                            Text {
                                text: modelData.name
                                font.pixelSize: Theme.fsBody
                                color: Theme.text
                                elide: Text.ElideMiddle
                                width: 180
                            }
                            Text {
                                text: modelData.rows + " 行"
                                font.pixelSize: Theme.fsSmall
                                color: Theme.textMuted
                            }
                        }
                    }

                    Text {
                        anchors.centerIn: parent
                        visible: panel.datasets.length === 0
                        text: "尚未加载报告"
                        color: Theme.textMuted
                        font.pixelSize: Theme.fsSmall
                    }
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Theme.border
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.margins: Theme.spaceMd
            spacing: Theme.spaceSm

            TextField {
                id: search
                Layout.fillWidth: true
                placeholderText: "搜索测试项"
                font.pixelSize: Theme.fsBody
                onTextChanged: panel.query = text
            }
        }

        Text {
            Layout.leftMargin: Theme.spaceMd
            Layout.bottomMargin: Theme.spaceXs
            text: panel.filtered.length + " / " + (panel.items ? panel.items.length : 0) + " 项"
            font.pixelSize: Theme.fsSmall
            color: Theme.textMuted
        }

        ListView {
            id: itemList
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            model: panel.filtered
            delegate: Rectangle {
                width: ListView.view.width
                height: 42
                color: panel.backend.activeItem === modelData.number ? Theme.accentSoft : "transparent"

                Rectangle {
                    anchors.left: parent.left
                    anchors.top: parent.top
                    anchors.bottom: parent.bottom
                    width: 2
                    color: panel.backend.activeItem === modelData.number ? Theme.accent : "transparent"
                }

                Column {
                    anchors.left: parent.left
                    anchors.leftMargin: Theme.spaceMd
                    anchors.right: parent.right
                    anchors.rightMargin: Theme.spaceSm
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 1

                    Text {
                        text: modelData.number + " · " + modelData.name
                        font.pixelSize: Theme.fsBody
                        color: Theme.text
                        elide: Text.ElideRight
                        width: parent.width
                    }

                    Text {
                        text: {
                            var lower = modelData.lower;
                            var upper = modelData.upper;
                            if (lower === null && upper === null) {
                                return "无规格限";
                            }
                            return (lower === null ? "—" : Number(lower).toFixed(3)) + " .. " + (upper === null ? "—" : Number(upper).toFixed(3));
                        }
                        font.pixelSize: Theme.fsSmall
                        color: Theme.textMuted
                    }
                }

                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: panel.backend.selectItem(modelData.number)
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Theme.border
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.margins: Theme.spaceMd
            spacing: Theme.spaceSm

            RowLayout {
                Layout.fillWidth: true
                spacing: Theme.spaceSm
                Text {
                    text: "过滤"
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textSecondary
                    Layout.preferredWidth: 40
                }
                ComboBox {
                    Layout.fillWidth: true
                    model: ["全部", "仅 Pass", "仅 Fail", "首 Fail"]
                    currentIndex: Math.max(0, ["all", "pass", "fail", "first_fail"].indexOf(panel.backend.filterName))
                    onActivated: panel.backend.setFilter(["all", "pass", "fail", "first_fail"][currentIndex])
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: Theme.spaceSm
                Text {
                    text: "分组"
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textSecondary
                    Layout.preferredWidth: 40
                }
                ComboBox {
                    Layout.fillWidth: true
                    model: ["Filename", "Lot No", "Site", "Tester"]
                    currentIndex: Math.max(0, ["filename", "lot", "site", "tester"].indexOf(panel.backend.groupByName))
                    onActivated: panel.backend.setGroupBy(["filename", "lot", "site", "tester"][currentIndex])
                }
            }
        }
    }
}
