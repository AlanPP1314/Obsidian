import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Basic
import QtQuick.Layouts
import QtQuick.Dialogs
import "Theme.js" as Theme
import Ft.App 1.0

ApplicationWindow {
    id: window
    width: 1480
    height: 920
    minimumWidth: 1180
    minimumHeight: 760
    visible: true
    title: "FT Analyzer"
    color: Theme.bg

    property string activePage: "scatter"
    property bool showLimits: true
    property bool showMean: true
    property int pointSize: 3

    property var items: JSON.parse(backend.itemsJson)
    property var datasets: JSON.parse(backend.datasetsJson)
    property var series: JSON.parse(backend.seriesJson)
    property var stats: JSON.parse(backend.statsJson)
    property var marked: JSON.parse(backend.selectedJson)

    Backend {
        id: backend
    }

    Component.onCompleted: {
        // Files passed on the command line load without going through the dialog.
        var args = Qt.application.arguments.slice(1).filter(function (arg) {
            return arg.length > 0 && arg.charAt(0) !== "-";
        });
        if (args.length > 0) {
            backend.openPaths(args.join("\n"));
        }
    }

    FileDialog {
        id: fileDialog
        title: "打开报告"
        fileMode: FileDialog.OpenFiles
        nameFilters: ["报告文件 (*.csv *.txt)", "所有文件 (*)"]
        onAccepted: backend.openPaths(selectedFiles.map(function (file) {
            return file.toString();
        }).join("\n"))
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 48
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
                    text: "FT Analyzer"
                    font.pixelSize: Theme.fsKpi
                    font.bold: true
                    color: Theme.text
                }

                Rectangle {
                    width: 1
                    height: 18
                    color: Theme.border
                }

                Text {
                    Layout.fillWidth: true
                    text: backend.status
                    color: Theme.textSecondary
                    font.pixelSize: Theme.fsSmall
                    elide: Text.ElideRight
                }

                Button {
                    text: "打开报告"
                    onClicked: fileDialog.open()
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 0

            Rectangle {
                Layout.preferredWidth: 48
                Layout.fillHeight: true
                color: Theme.surfaceAlt

                Rectangle {
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.bottom: parent.bottom
                    width: 1
                    color: Theme.border
                }

                Column {
                    anchors.top: parent.top
                    anchors.topMargin: Theme.spaceSm
                    width: parent.width
                    spacing: Theme.spaceXs

                    RailButton {
                        label: "▤"
                        tip: "数据"
                        selected: window.activePage === "scatter"
                        onClicked: window.activePage = "scatter"
                    }
                    RailButton {
                        label: "◔"
                        tip: "Wafer"
                        selected: window.activePage === "wafer"
                        onClicked: window.activePage = "wafer"
                    }
                    RailButton {
                        label: "⌨"
                        tip: "脚本"
                        selected: window.activePage === "script"
                        onClicked: window.activePage = "script"
                    }
                }
            }

            DataPanel {
                Layout.preferredWidth: 264
                Layout.fillHeight: true
                backend: backend
                items: window.items
                datasets: window.datasets
            }

            StackLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                currentIndex: window.activePage === "scatter" ? 0 : (window.activePage === "wafer" ? 1 : 2)

                ScatterPage {
                    backend: backend
                    series: window.series
                    stats: window.stats
                    marked: window.marked
                    showLimits: window.showLimits
                    showMean: window.showMean
                    pointSize: window.pointSize
                }

                EmptyPage {
                    title: "Wafer Map"
                    hint: "垂直切片暂未覆盖该视图，数据通道已就绪。"
                }

                EmptyPage {
                    title: "脚本"
                    hint: "Rhai 脚本面板将在后续阶段迁移。"
                }
            }

            InspectorPanel {
                Layout.preferredWidth: 300
                Layout.fillHeight: true
                backend: backend
                stats: window.stats
                showLimits: window.showLimits
                showMean: window.showMean
                pointSize: window.pointSize
                onShowLimitsEdited: window.showLimits = value
                onShowMeanEdited: window.showMean = value
                onPointSizeEdited: window.pointSize = value
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 26
            color: Theme.surface

            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                height: 1
                color: Theme.border
            }

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: Theme.spaceMd
                anchors.rightMargin: Theme.spaceMd
                spacing: Theme.spaceMd

                Text {
                    text: backend.markedCount + " of " + backend.rowCount + " rows"
                    color: Theme.textSecondary
                    font.pixelSize: Theme.fsSmall
                }

                Item {
                    Layout.fillWidth: true
                }

                Text {
                    text: backend.activeItem > 0 ? ("测试项 " + backend.activeItem) : "未选择测试项"
                    color: Theme.textMuted
                    font.pixelSize: Theme.fsSmall
                }
            }
        }
    }
}
