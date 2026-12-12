import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Basic
import QtQuick.Layouts
import "Theme.js" as Theme

Item {
    id: page
    required property string title
    required property string hint

    ColumnLayout {
        anchors.centerIn: parent
        spacing: Theme.spaceSm

        Text {
            Layout.alignment: Qt.AlignHCenter
            text: page.title
            font.pixelSize: Theme.fsTitle
            color: Theme.text
        }

        Text {
            Layout.alignment: Qt.AlignHCenter
            text: page.hint
            font.pixelSize: Theme.fsBody
            color: Theme.textMuted
        }
    }
}
