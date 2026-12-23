import QtQuick
import QtQuick.Controls

TextField {
    id: control

    implicitHeight: Theme.controlHeight
    leftPadding: Theme.spaceSm
    rightPadding: Theme.spaceSm
    font.pixelSize: Theme.fsBody
    color: Theme.textPrimary
    placeholderTextColor: Theme.textTertiary
    selectionColor: Theme.accent
    selectedTextColor: "#FFFFFF"

    background: Rectangle {
        radius: Theme.radius
        color: Theme.bgContent
        border.width: 1
        border.color: control.activeFocus ? Theme.accent : Theme.border
    }
}
