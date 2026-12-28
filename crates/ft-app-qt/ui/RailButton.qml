import QtQuick
import QtQuick.Controls

// 工具轨按钮：20px 线性图标 + 选中态浅底。图标用 Canvas 画，
// 避免依赖系统符号字体（Segoe Fluent Icons 的码位在 Win10/11 不一致）。
Item {
    id: button
    property string kind: "data"
    property string tip: ""
    property bool selected: false
    property bool badge: false
    readonly property bool themeDark: Theme.dark
    signal clicked()

    width: Theme.railWidth
    height: 36

    Rectangle {
        anchors.centerIn: parent
        width: 28
        height: 28
        radius: Theme.radius
        color: button.selected ? Theme.accentSoft : (mouse.containsMouse ? Theme.bgHover : "transparent")

        Canvas {
            id: icon
            anchors.centerIn: parent
            width: 20
            height: 20
            onPaint: {
                var ctx = getContext("2d");
                ctx.reset();
                ctx.strokeStyle = button.selected ? Theme.accent : Theme.textSecondary;
                ctx.lineWidth = 1.4;
                ctx.lineCap = "round";
                ctx.lineJoin = "round";

                if (button.kind === "data") {
                    ctx.beginPath();
                    ctx.moveTo(2.5, 4.5);
                    ctx.lineTo(17.5, 4.5);
                    ctx.lineTo(17.5, 15.5);
                    ctx.lineTo(2.5, 15.5);
                    ctx.closePath();
                    ctx.moveTo(2.5, 8.5);
                    ctx.lineTo(17.5, 8.5);
                    ctx.moveTo(2.5, 12.5);
                    ctx.lineTo(17.5, 12.5);
                    ctx.moveTo(7.5, 4.5);
                    ctx.lineTo(7.5, 15.5);
                    ctx.stroke();
                } else if (button.kind === "chart") {
                    ctx.beginPath();
                    ctx.moveTo(3.5, 3.5);
                    ctx.lineTo(3.5, 16.5);
                    ctx.lineTo(17, 16.5);
                    ctx.stroke();
                    ctx.fillStyle = ctx.strokeStyle;
                    var dots = [[7, 11], [10.5, 7.5], [13.5, 12], [15.5, 5.5]];
                    for (var i = 0; i < dots.length; ++i) {
                        ctx.beginPath();
                        ctx.arc(dots[i][0], dots[i][1], 1.5, 0, Math.PI * 2);
                        ctx.fill();
                    }
                } else if (button.kind === "preferences") {
                    var teeth = 8;
                    var outerRadius = 8.2;
                    var innerRadius = 5.9;
                    var step = Math.PI * 2 / teeth;
                    var halfOuter = 0.14;
                    var halfInner = 0.25;
                    ctx.beginPath();
                    for (var i = 0; i < teeth; ++i) {
                        var center = i * step - Math.PI / 2;
                        var rootStartAngle = center - halfInner;
                        var outerStartAngle = center - halfOuter;
                        var outerEndAngle = center + halfOuter;
                        var rootEndAngle = center + halfInner;
                        if (i === 0) {
                            ctx.moveTo(10 + Math.cos(rootStartAngle) * innerRadius,
                                10 + Math.sin(rootStartAngle) * innerRadius);
                        } else {
                            ctx.lineTo(10 + Math.cos(rootStartAngle) * innerRadius,
                                10 + Math.sin(rootStartAngle) * innerRadius);
                        }
                        ctx.lineTo(10 + Math.cos(outerStartAngle) * outerRadius,
                            10 + Math.sin(outerStartAngle) * outerRadius);
                        ctx.lineTo(10 + Math.cos(outerEndAngle) * outerRadius,
                            10 + Math.sin(outerEndAngle) * outerRadius);
                        ctx.lineTo(10 + Math.cos(rootEndAngle) * innerRadius,
                            10 + Math.sin(rootEndAngle) * innerRadius);
                    }
                    ctx.closePath();
                    ctx.stroke();
                    ctx.beginPath();
                    ctx.arc(10, 10, 2.6, 0, Math.PI * 2);
                    ctx.stroke();
                } else if (button.kind === "settings") {
                    ctx.beginPath();
                    ctx.moveTo(3.5, 6);
                    ctx.lineTo(16.5, 6);
                    ctx.moveTo(3.5, 10);
                    ctx.lineTo(16.5, 10);
                    ctx.moveTo(3.5, 14);
                    ctx.lineTo(16.5, 14);
                    ctx.stroke();
                    ctx.fillStyle = ctx.strokeStyle;
                    var knobs = [[7, 6], [13, 10], [8.5, 14]];
                    for (var j = 0; j < knobs.length; ++j) {
                        ctx.beginPath();
                        ctx.arc(knobs[j][0], knobs[j][1], 1.9, 0, Math.PI * 2);
                        ctx.fill();
                    }
                } else {
                    ctx.beginPath();
                    ctx.moveTo(2.5, 5.5);
                    ctx.lineTo(17.5, 5.5);
                    ctx.lineTo(17.5, 14.5);
                    ctx.lineTo(2.5, 14.5);
                    ctx.closePath();
                    ctx.stroke();
                    ctx.beginPath();
                    ctx.moveTo(6, 9);
                    ctx.lineTo(8.2, 11);
                    ctx.lineTo(6, 13);
                    ctx.stroke();
                    ctx.beginPath();
                    ctx.moveTo(10.5, 13);
                    ctx.lineTo(13.8, 13);
                    ctx.stroke();
                }
            }
        }
    }

    Rectangle {
        visible: button.badge
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.rightMargin: 6
        anchors.topMargin: 5
        width: 7
        height: 7
        radius: 3.5
        color: Theme.accent
        border.color: Theme.bgRail
        border.width: 1
        z: 2
    }

    onSelectedChanged: icon.requestPaint()
    onKindChanged: icon.requestPaint()
    onThemeDarkChanged: icon.requestPaint()

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: button.clicked()
    }

    ToolTip.visible: mouse.containsMouse && button.tip !== ""
    ToolTip.text: button.tip
    ToolTip.delay: 500
}
