import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// 「添加图表」面板：由顶栏或标签栏的 + 打开，选中后作为标签页加入图表区。
Item {
    id: panel
    required property var charts
    required property var openKeys

    signal chosen(string key)
    signal dismissed()

    implicitWidth: 660
    // 2 列网格：高度随图表数量自适应（头 48 + 分隔 1 + 上下边距 + 行高与行距）。
    readonly property int rows: Math.max(1, Math.ceil(panel.charts.length / 2))
    implicitHeight: 48 + 1 + Theme.spaceLg * 2
        + panel.rows * 84 + Math.max(0, panel.rows - 1) * Theme.spaceMd

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Item {
            Layout.fillWidth: true
            Layout.preferredHeight: 48

            RowLayout {
                anchors.left: parent.left
                anchors.leftMargin: Theme.spaceXl
                anchors.right: closeButton.left
                anchors.rightMargin: Theme.spaceMd
                anchors.verticalCenter: parent.verticalCenter
                spacing: Theme.spaceSm

                Text {
                    text: "添加图表"
                    font.pixelSize: Theme.fsKpi
                    font.bold: true
                    color: Theme.textPrimary
                }

                Text {
                    Layout.fillWidth: true
                    text: "选择一个视图，作为标签页打开"
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textTertiary
                    elide: Text.ElideRight
                }
            }

            AppButton {
                id: closeButton
                anchors.right: parent.right
                anchors.rightMargin: Theme.spaceLg
                anchors.verticalCenter: parent.verticalCenter
                width: 32
                text: "✕"
                variant: "ghost"
                onClicked: panel.dismissed()
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Theme.separator
        }

        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true

            Flickable {
                id: flick
                anchors.fill: parent
                contentWidth: width
                contentHeight: grid.implicitHeight + Theme.spaceLg * 2
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar {
                    policy: ScrollBar.AsNeeded
                }

            GridLayout {
                id: grid
                x: Theme.spaceLg
                y: Theme.spaceLg
                width: flick.width - Theme.spaceLg * 2
                columns: 2
                columnSpacing: Theme.spaceMd
                rowSpacing: Theme.spaceMd

            Repeater {
                model: panel.charts

                Rectangle {
                    id: card
                    Layout.fillWidth: true
                    Layout.preferredHeight: 84
                    radius: Theme.radiusLg
                    color: hover.hovered && modelData.ready ? Theme.bgHover : Theme.bgContent
                    border.width: 1
                    border.color: hover.hovered && modelData.ready ? Theme.borderStrong : Theme.border
                    opacity: modelData.ready ? 1 : 0.55

                    ColumnLayout {
                        anchors.fill: parent
                        anchors.margins: Theme.spaceLg
                        spacing: Theme.spaceXs

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Theme.spaceSm

                            Text {
                                text: modelData.title
                                font.pixelSize: Theme.fsLabel
                                font.bold: true
                                color: Theme.textPrimary
                            }

                            Item {
                                Layout.fillWidth: true
                            }

                            Rectangle {
                                visible: panel.openKeys.indexOf(modelData.key) >= 0
                                implicitWidth: badge.implicitWidth + Theme.spaceSm * 2
                                implicitHeight: 18
                                radius: Theme.radiusSm
                                color: Theme.accentSoft

                                Text {
                                    id: badge
                                    anchors.centerIn: parent
                                    text: "已打开"
                                    font.pixelSize: Theme.fsMicro
                                    color: Theme.accentText
                                }
                            }

                            Rectangle {
                                visible: !modelData.ready
                                implicitWidth: pending.implicitWidth + Theme.spaceSm * 2
                                implicitHeight: 18
                                radius: Theme.radiusSm
                                color: "transparent"
                                border.width: 1
                                border.color: Theme.border

                                Text {
                                    id: pending
                                    anchors.centerIn: parent
                                    text: "规划中"
                                    font.pixelSize: Theme.fsMicro
                                    color: Theme.textTertiary
                                }
                            }
                        }

                        Text {
                            Layout.fillWidth: true
                            text: modelData.detail
                            font.pixelSize: Theme.fsBody
                            color: Theme.textSecondary
                            wrapMode: Text.WordWrap
                            lineHeight: 1.25
                        }

                        Item {
                            Layout.fillHeight: true
                        }
                    }

                    MouseArea {
                        id: hover
                        anchors.fill: parent
                        hoverEnabled: true
                        enabled: modelData.ready
                        cursorShape: Qt.PointingHandCursor
                        onClicked: panel.chosen(modelData.key)
                    }
                }
            }
            }
            }
        }
        }
    }

