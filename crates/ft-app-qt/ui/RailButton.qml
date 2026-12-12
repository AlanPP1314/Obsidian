import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Basic
import "Theme.js" as Theme

Item {
    id: button
    property string label: ""
    property string tip: ""
    property bool selected: false
    signal clicked()

    width: 48
    height: 44

    Rectangle {
        anchors.fill: parent
        anchors.margins: 6
        radius: Theme.radius
        color: button.selected ? Theme.accentSoft : (mouse.containsMouse ? Theme.headerBg : "transparent")

        Text {
            anchors.centerIn: parent
            text: button.label
            font.pixelSize: 18
            color: button.selected ? Theme.accent : Theme.textSecondary
        }
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: button.clicked()
    }

    ToolTip.visible: mouse.containsMouse && button.tip !== ""
    ToolTip.text: button.tip
}
