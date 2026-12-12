import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "Theme.js" as Theme

Rectangle {
    id: panel
    required property var backend
    required property var stats
    required property bool showLimits
    required property bool showMean
    required property int pointSize

    signal showLimitsEdited(bool value)
    signal showMeanEdited(bool value)
    signal pointSizeEdited(int value)

    property string query: ""

    function matches(label) {
        if (query.length === 0) {
            return true;
        }
        return label.toLowerCase().indexOf(query.toLowerCase()) >= 0;
    }

    function groupVisible(labels) {
        for (var i = 0; i < labels.length; ++i) {
            if (matches(labels[i])) {
                return true;
            }
        }
        return false;
    }

    color: Theme.surface

    Rectangle {
        anchors.left: parent.left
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
                text: "属性"
                font.pixelSize: Theme.fsSmall
                font.bold: true
                color: Theme.textSecondary
            }
        }

        TextField {
            Layout.fillWidth: true
            Layout.margins: Theme.spaceMd
            placeholderText: "搜索属性"
            font.pixelSize: Theme.fsBody
            onTextChanged: panel.query = text
        }

        ScrollView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            contentWidth: availableWidth

            ColumnLayout {
                width: panel.width
                spacing: 0

                Rectangle {
                    Layout.fillWidth: true
                    visible: panel.groupVisible(["图表", "点大小", "显示规格线", "显示均值线"])
                    color: "transparent"
                    implicitHeight: chartGroup.implicitHeight + Theme.spaceMd * 2

                    ColumnLayout {
                        id: chartGroup
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        anchors.margins: Theme.spaceMd
                        spacing: Theme.spaceSm

                        Text {
                            text: "图表"
                            font.pixelSize: Theme.fsSmall
                            font.bold: true
                            color: Theme.textMuted
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.matches("点大小")
                            Text {
                                Layout.fillWidth: true
                                text: "点大小"
                                font.pixelSize: Theme.fsBody
                                color: Theme.text
                            }
                            Slider {
                                Layout.preferredWidth: 110
                                from: 1
                                to: 6
                                stepSize: 1
                                value: panel.pointSize
                                onMoved: panel.pointSizeEdited(Math.round(value))
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.matches("显示规格线")
                            Text {
                                Layout.fillWidth: true
                                text: "显示规格线"
                                font.pixelSize: Theme.fsBody
                                color: Theme.text
                            }
                            Switch {
                                checked: panel.showLimits
                                onToggled: panel.showLimitsEdited(checked)
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.matches("显示均值线")
                            Text {
                                Layout.fillWidth: true
                                text: "显示均值线"
                                font.pixelSize: Theme.fsBody
                                color: Theme.text
                            }
                            Switch {
                                checked: panel.showMean
                                onToggled: panel.showMeanEdited(checked)
                            }
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 1
                    color: Theme.border
                    visible: panel.groupVisible(["图表", "点大小", "显示规格线", "显示均值线"])
                        && panel.groupVisible(["数据", "过滤", "分组"])
                }

                Rectangle {
                    Layout.fillWidth: true
                    visible: panel.groupVisible(["数据", "过滤", "分组"])
                    color: "transparent"
                    implicitHeight: dataGroup.implicitHeight + Theme.spaceMd * 2

                    ColumnLayout {
                        id: dataGroup
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        anchors.margins: Theme.spaceMd
                        spacing: Theme.spaceSm

                        Text {
                            text: "数据"
                            font.pixelSize: Theme.fsSmall
                            font.bold: true
                            color: Theme.textMuted
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.matches("过滤")
                            Text {
                                Layout.fillWidth: true
                                text: "过滤"
                                font.pixelSize: Theme.fsBody
                                color: Theme.text
                            }
                            ComboBox {
                                Layout.preferredWidth: 120
                                model: ["全部", "仅 Pass", "仅 Fail", "首 Fail"]
                                currentIndex: Math.max(0, ["all", "pass", "fail", "first_fail"].indexOf(panel.backend.filterName))
                                onActivated: panel.backend.setFilter(["all", "pass", "fail", "first_fail"][currentIndex])
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.matches("分组")
                            Text {
                                Layout.fillWidth: true
                                text: "分组"
                                font.pixelSize: Theme.fsBody
                                color: Theme.text
                            }
                            ComboBox {
                                Layout.preferredWidth: 120
                                model: ["Filename", "Lot No", "Site", "Tester"]
                                currentIndex: Math.max(0, ["filename", "lot", "site", "tester"].indexOf(panel.backend.groupByName))
                                onActivated: panel.backend.setGroupBy(["filename", "lot", "site", "tester"][currentIndex])
                            }
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 1
                    color: Theme.border
                    visible: panel.groupVisible(["数据", "过滤", "分组"])
                        && panel.groupVisible(["标记", "已标记", "清除标记"])
                }

                Rectangle {
                    Layout.fillWidth: true
                    visible: panel.groupVisible(["标记", "已标记", "清除标记"])
                    color: "transparent"
                    implicitHeight: markGroup.implicitHeight + Theme.spaceMd * 2

                    ColumnLayout {
                        id: markGroup
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        anchors.margins: Theme.spaceMd
                        spacing: Theme.spaceSm

                        Text {
                            text: "标记"
                            font.pixelSize: Theme.fsSmall
                            font.bold: true
                            color: Theme.textMuted
                        }

                        Text {
                            Layout.fillWidth: true
                            visible: panel.matches("已标记")
                            text: panel.backend.markedCount + " 行已标记"
                            font.pixelSize: Theme.fsBody
                            color: Theme.text
                        }

                        Button {
                            visible: panel.matches("清除标记")
                            text: "清除标记"
                            enabled: panel.backend.markedCount > 0
                            onClicked: panel.backend.clearSelection()
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 1
                    color: Theme.border
                    visible: panel.groupVisible(["标记", "已标记", "清除标记"])
                        && panel.groupVisible(["统计", "均值", "标准差", "样本数"])
                }

                Rectangle {
                    Layout.fillWidth: true
                    visible: panel.groupVisible(["统计", "均值", "标准差", "样本数"])
                    color: "transparent"
                    implicitHeight: statsGroup.implicitHeight + Theme.spaceMd * 2

                    ColumnLayout {
                        id: statsGroup
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        anchors.margins: Theme.spaceMd
                        spacing: Theme.spaceXs

                        Text {
                            text: "统计"
                            font.pixelSize: Theme.fsSmall
                            font.bold: true
                            color: Theme.textMuted
                        }

                        Text {
                            Layout.fillWidth: true
                            visible: panel.matches("均值")
                            text: "均值  " + (panel.stats.mean === null || panel.stats.mean === undefined ? "—" : Number(panel.stats.mean).toFixed(4))
                            font.pixelSize: Theme.fsBody
                            color: Theme.text
                        }

                        Text {
                            Layout.fillWidth: true
                            visible: panel.matches("标准差")
                            text: "标准差  " + (panel.stats.std === null || panel.stats.std === undefined ? "—" : Number(panel.stats.std).toFixed(4))
                            font.pixelSize: Theme.fsBody
                            color: Theme.text
                        }

                        Text {
                            Layout.fillWidth: true
                            visible: panel.matches("样本数")
                            text: "样本数  " + (panel.stats.count === undefined ? "—" : panel.stats.count)
                            font.pixelSize: Theme.fsBody
                            color: Theme.text
                        }
                    }
                }
            }
        }
    }
}
