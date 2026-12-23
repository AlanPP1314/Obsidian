import QtQuick
import QtQuick.Controls

ComboBox {
    id: control

    implicitHeight: Theme.controlHeight
    leftPadding: Theme.spaceSm
    rightPadding: 26
    font.pixelSize: Theme.fsBody

    contentItem: Text {
        leftPadding: Theme.spaceSm
        text: control.displayText
        font: control.font
        color: control.enabled ? Theme.textPrimary : Theme.textTertiary
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
    }

    indicator: Canvas {
        x: control.width - width - Theme.spaceSm
        y: (control.height - height) / 2
        width: 10
        height: 6
        onPaint: {
            var ctx = getContext("2d");
            ctx.reset();
            ctx.strokeStyle = Theme.textSecondary;
            ctx.lineWidth = 1.4;
            ctx.lineCap = "round";
            ctx.lineJoin = "round";
            ctx.beginPath();
            ctx.moveTo(1, 1);
            ctx.lineTo(5, 5);
            ctx.lineTo(9, 1);
            ctx.stroke();
        }
    }

    background: Rectangle {
        radius: Theme.radius
        color: control.hovered || control.down ? Theme.bgHover : Theme.bgContent
        border.width: 1
        border.color: control.activeFocus ? Theme.accent : Theme.border
    }

    // 只替换弹层外框，保留样式自带的列表与高亮逻辑。
    popup.padding: 4

    popup.background: Rectangle {
        radius: Theme.radius
        color: Theme.bgContent
        border.width: 1
        border.color: Theme.border
    }

    delegate: ItemDelegate {
        id: option
        required property var modelData
        required property int index

        width: control.width
        implicitHeight: 30
        highlighted: control.highlightedIndex === index

        contentItem: Text {
            leftPadding: Theme.spaceSm
            text: option.modelData
            font.pixelSize: Theme.fsBody
            color: Theme.textPrimary
            verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight
        }

        background: Rectangle {
            radius: Theme.radiusSm
            color: option.highlighted ? Theme.bgHover : "transparent"
        }
    }
}
