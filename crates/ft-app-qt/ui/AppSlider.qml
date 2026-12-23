import QtQuick
import QtQuick.Controls

Slider {
    id: control

    implicitHeight: 28
    implicitWidth: 132

    background: Rectangle {
        x: 0
        y: (control.height - height) / 2
        width: control.width
        height: 3
        radius: 1.5
        color: Theme.border

        Rectangle {
            width: control.visualPosition * parent.width
            height: parent.height
            radius: 1.5
            color: Theme.accent
        }
    }

    handle: Rectangle {
        x: control.visualPosition * (control.width - width)
        y: (control.height - height) / 2
        width: 16
        height: 16
        radius: 8
        color: "#FFFFFF"
        border.width: 1
        border.color: control.pressed ? Theme.accent : Theme.borderStrong
    }
}
