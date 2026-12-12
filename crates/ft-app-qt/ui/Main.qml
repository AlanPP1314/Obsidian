import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Ft.App 1.0

ApplicationWindow {
    id: window
    width: 1480
    height: 920
    minimumWidth: 1180
    minimumHeight: 760
    visible: true
    title: "FT Analyzer"
    color: "#F3F5F7"

    Backend {
        id: backend
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 48
            color: "#FFFFFF"
            border.color: "#D8DEE5"
            border.width: 1

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 20
                anchors.rightMargin: 20
                spacing: 12

                Text {
                    text: "FT Analyzer"
                    font.pixelSize: 16
                    font.bold: true
                    color: "#1F2328"
                }

                Item { Layout.fillWidth: true }

                TextField {
                    id: probe
                    Layout.preferredWidth: 260
                    placeholderText: "中文输入测试"
                    selectByMouse: true
                }

                Button {
                    text: "Ping"
                    onClicked: console.log(backend.ping())
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: "#F3F5F7"

            ColumnLayout {
                anchors.centerIn: parent
                spacing: 8

                Text {
                    text: "属性与数据面板 · 垂直切片"
                    font.pixelSize: 20
                    color: "#1F2328"
                }

                Text {
                    text: backend.status
                    font.pixelSize: 13
                    color: "#59636F"
                }
            }
        }
    }
}
