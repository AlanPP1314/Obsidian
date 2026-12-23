import QtQuick
import QtQuick.Controls

// 下拉菜单外框：白底、1px 描边、8px 圆角，内边距收紧。
// 自定义菜单项不会回填 ListView 的隐式宽度，这里按最宽项显式收敛，
// 否则弹层会塌成只剩内边距的窄条。
Menu {
    id: menu

    font.pixelSize: Theme.fsBody
    padding: 4

    implicitWidth: {
        var widest = 0;
        for (var i = 0; i < count; ++i) {
            var item = itemAt(i);
            if (item && item.implicitWidth > widest) {
                widest = item.implicitWidth;
            }
        }
        return widest + leftPadding + rightPadding;
    }

    // 嵌套 Menu 时 Qt 会用 delegate 生成子菜单行，默认 delegate 是 Basic 样式的
    // 40px 高位图箭头项，与自定义项不是一套；这里统一成 AppMenuItem。
    delegate: AppMenuItem {}

    background: Rectangle {
        radius: Theme.radiusLg
        color: Theme.bgContent
        border.width: 1
        border.color: Theme.border
    }
}
