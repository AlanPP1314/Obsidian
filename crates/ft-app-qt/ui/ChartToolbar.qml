import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// 图表操作工具条：顶栏右侧的互斥工具与复位动作，仅显示图标，悬停显示提示。
RowLayout {
    id: toolbar
    spacing: Theme.spaceXs

    signal toolSelected(string tool)
    signal resetRequested()

    property string currentTool: "pan"

    readonly property var tools: [
        { key: "pan", icon: "✥", tip: "拖动视图" },
        { key: "zoom", icon: "⌗", tip: "框选放大" },
        { key: "mark", icon: "✦", tip: "标记所选" }
    ]

    Repeater {
        model: toolbar.tools

        AppButton {
            required property var modelData
            implicitWidth: 32
            implicitHeight: 30
            leftPadding: 0
            rightPadding: 0
            hoverEnabled: true
            checkable: true
            checked: toolbar.currentTool === modelData.key
            text: modelData.icon
            font.pixelSize: 16
            onClicked: toolbar.toolSelected(modelData.key)

            ToolTip.visible: hovered
            ToolTip.delay: 350
            ToolTip.text: modelData.tip
        }
    }

    AppButton {
        implicitWidth: 32
        implicitHeight: 30
        leftPadding: 0
        rightPadding: 0
        hoverEnabled: true
        text: "⟲"
        font.pixelSize: 16
        variant: "ghost"
        onClicked: toolbar.resetRequested()

        ToolTip.visible: hovered
        ToolTip.delay: 350
        ToolTip.text: "复位视图"
    }
}
