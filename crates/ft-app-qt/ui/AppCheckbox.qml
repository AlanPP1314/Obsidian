import QtQuick

// 18×18 复选框：不自行修改 checked，由调用方在 toggled 中更新数据源。
Item {
    id: control

    property bool checked: false
    signal toggled(bool checked)

    implicitWidth: 18
    implicitHeight: 18

    Rectangle {
        anchors.fill: parent
        radius: Theme.radiusSm
        color: control.checked ? Theme.accent : Theme.bgContent
        border.width: 1
        border.color: control.checked ? Theme.accent : Theme.border

        Text {
            anchors.centerIn: parent
            visible: control.checked
            text: "✓"
            color: "#FFFFFF"
            font.pixelSize: 12
            font.bold: true
        }
    }

    MouseArea {
        anchors.fill: parent
        enabled: control.enabled
        cursorShape: Qt.PointingHandCursor
        onClicked: control.toggled(!control.checked)
    }
}
