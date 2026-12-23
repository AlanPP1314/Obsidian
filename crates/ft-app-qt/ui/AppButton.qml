import QtQuick
import QtQuick.Controls

// 三种形态：default（描边）/ primary（实心强调）/ ghost（无边框）。
Button {
    id: control
    property string variant: "default"

    implicitHeight: Theme.controlHeight
    leftPadding: Theme.spaceMd
    rightPadding: Theme.spaceMd
    font.pixelSize: Theme.fsBody

    contentItem: Text {
        text: control.text
        font: control.font
        color: control.variant === "primary" ? "#FFFFFF"
            : (control.enabled ? Theme.textPrimary : Theme.textTertiary)
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
    }

    background: Rectangle {
        radius: Theme.radius
        border.width: control.variant === "default" ? 1 : 0
        border.color: control.enabled ? (control.checkable && control.checked ? Theme.accent : Theme.border) : Theme.separator
        color: {
            if (control.variant === "primary") {
                return control.down ? "#0060C7" : (control.hovered ? "#2A8CFF" : Theme.accent);
            }
            if (!control.enabled) {
                return "transparent";
            }
            if (control.checkable && control.checked) {
                return Theme.accentSoft;
            }
            if (control.variant === "ghost") {
                return control.down ? Theme.bgPressed : (control.hovered ? Theme.bgHover : "transparent");
            }
            return control.down ? Theme.bgPressed : (control.hovered ? Theme.bgHover : Theme.bgContent);
        }
        opacity: control.enabled ? 1 : 0.6
    }
}
