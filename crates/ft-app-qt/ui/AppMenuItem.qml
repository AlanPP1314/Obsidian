import QtQuick
import QtQuick.Controls

// 菜单项：30px 行高、12px 字号、左侧预留勾选列。
MenuItem {
    id: control

    implicitHeight: 30
    leftPadding: 22
    rightPadding: 24
    font.pixelSize: Theme.fsBody

    contentItem: Text {
        text: control.text
        font: control.font
        color: control.enabled ? Theme.textPrimary : Theme.textTertiary
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        renderType: Text.NativeRendering
    }

    indicator: Text {
        x: 7
        anchors.verticalCenter: parent.verticalCenter
        visible: control.checkable && control.checked
        text: "✓"
        font.pixelSize: 10
        color: Theme.accent
        renderType: Text.NativeRendering
    }

    // 子菜单箭头：与下拉框同款的细线 chevron，替换样式自带的位图箭头。
    arrow: Canvas {
        x: control.mirrored ? control.leftPadding : control.width - width - control.rightPadding
        y: control.topPadding + (control.availableHeight - height) / 2
        width: 5
        height: 9
        visible: control.subMenu !== null && control.subMenu !== undefined
        onVisibleChanged: if (visible) {
            requestPaint();
        }
        onPaint: {
            var ctx = getContext("2d");
            ctx.reset();
            ctx.strokeStyle = Theme.textTertiary;
            ctx.lineWidth = 1.3;
            ctx.lineCap = "round";
            ctx.lineJoin = "round";
            ctx.beginPath();
            ctx.moveTo(1, 1);
            ctx.lineTo(4, 4.5);
            ctx.lineTo(1, 8);
            ctx.stroke();
        }
    }

    background: Rectangle {
        radius: Theme.radiusSm
        color: control.highlighted ? Theme.bgHover : "transparent"
    }
}
