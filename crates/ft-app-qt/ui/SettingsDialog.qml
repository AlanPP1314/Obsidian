import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// 设置：外观（主题 / 语言）、更新检查与安装。
Dialog {
    id: dialog
    required property var backend

    property var draft: ({
        "theme": "light",
        "language": "zh-CN",
        "autoCheckUpdates": true
    })
    property string saveError: ""
    property string originalTheme: "light"
    property string originalLanguage: "zh-CN"
    property bool committed: false

    readonly property var themeOptions: [
        { "value": "system", "titleZh": "跟随系统", "titleEn": "System", "preview": "split" },
        { "value": "light", "titleZh": "浅色", "titleEn": "Light", "preview": "light" },
        { "value": "dark", "titleZh": "深色", "titleEn": "Dark", "preview": "dark" }
    ]
    readonly property var languageOptions: [
        { "value": "zh-CN", "label": "简体中文" },
        { "value": "en-US", "label": "English" }
    ]

    signal settingsSaved(var settings)
    signal restartRequested()

    modal: true
    anchors.centerIn: parent
    width: 600
    title: I18n.t("设置", "Settings")
    header: null
    standardButtons: Dialog.NoButton
    closePolicy: Popup.CloseOnEscape
    padding: 0

    background: Rectangle {
        color: Theme.bgContent
        radius: Theme.radiusLg
        border.width: 1
        border.color: Theme.borderStrong
    }

    function loadDraft() {
        var defaults = {
            "theme": "light",
            "language": "zh-CN",
            "autoCheckUpdates": true
        };
        var parsed = {};
        if (dialog.backend) {
            try {
                parsed = JSON.parse(dialog.backend.settingsJson || "{}");
            } catch (e) {
                parsed = {};
            }
        }
        var merged = defaults;
        for (var key in defaults) {
            if (parsed && parsed[key] !== undefined && parsed[key] !== null) {
                merged[key] = parsed[key];
            }
        }
        if (merged.theme !== "dark" && merged.theme !== "system") {
            merged.theme = "light";
        }
        if (merged.language !== "en-US") {
            merged.language = "zh-CN";
        }
        merged.autoCheckUpdates = merged.autoCheckUpdates === true;
        dialog.originalTheme = Theme.mode;
        dialog.originalLanguage = I18n.language;
        dialog.committed = false;
        dialog.saveError = "";
        dialog.draft = merged;
        autoSwitch.checked = merged.autoCheckUpdates;
    }

    function setDraft(key, value) {
        var next = {};
        for (var k in dialog.draft) {
            next[k] = dialog.draft[k];
        }
        next[key] = value;
        dialog.draft = next;
        dialog.saveError = "";
    }

    function selectTheme(value) {
        if (dialog.draft.theme === value) {
            return;
        }
        dialog.setDraft("theme", value);
        Theme.setMode(value);
    }

    function selectLanguage(value) {
        if (dialog.draft.language === value) {
            return;
        }
        dialog.setDraft("language", value);
        I18n.setLanguage(value);
    }

    function save() {
        var settings = {
            "theme": dialog.draft.theme === "dark" || dialog.draft.theme === "system"
                ? dialog.draft.theme
                : "light",
            "language": dialog.draft.language === "en-US" ? "en-US" : "zh-CN",
            "autoCheckUpdates": dialog.draft.autoCheckUpdates === true
        };
        var error = "";
        if (dialog.backend) {
            error = String(dialog.backend.saveSettings(JSON.stringify(settings)));
        }
        if (error.length > 0) {
            dialog.saveError = error;
            return;
        }
        dialog.saveError = "";
        dialog.committed = true;
        dialog.settingsSaved(settings);
        dialog.close();
    }

    function cancel() {
        dialog.close();
    }

    onAboutToShow: dialog.loadDraft()
    onAboutToHide: {
        if (!dialog.committed) {
            Theme.setMode(dialog.originalTheme);
            I18n.setLanguage(dialog.originalLanguage);
        }
        dialog.saveError = "";
    }

    function updateStatusText(backend) {
        var status = backend ? String(backend.updateStatus || "idle") : "idle";
        if (status === "checking") {
            return I18n.t("正在检查更新…", "Checking for updates…");
        }
        if (status === "available") {
            return I18n.t("发现新版本", "New version available");
        }
        if (status === "up-to-date") {
            return I18n.t("当前已是最新版本", "You are up to date");
        }
        if (status === "downloading") {
            return I18n.t("正在下载更新包…", "Downloading update…");
        }
        if (status === "ready") {
            return I18n.t("更新包已就绪", "Update ready to install");
        }
        if (status === "installing") {
            return I18n.t("正在安装更新…", "Installing update…");
        }
        if (status === "error") {
            return I18n.t("更新失败", "Update failed");
        }
        return I18n.t("尚未检查更新", "Not checked yet");
    }

    function statusDotColor(backend) {
        var status = backend ? String(backend.updateStatus || "idle") : "idle";
        if (status === "up-to-date" || status === "ready") {
            return Theme.dotPass;
        }
        if (status === "error") {
            return Theme.warning;
        }
        if (status === "idle") {
            return Theme.textTertiary;
        }
        return Theme.accent;
    }

    function detailText(backend) {
        if (!backend) {
            return "";
        }
        var status = String(backend.updateStatus || "idle");
        var message = String(backend.updateMessage || "").trim();
        if (status === "up-to-date" || message.length === 0) {
            return "";
        }
        if (status === "available" && message.indexOf("发现新版本") === 0) {
            var separator = message.indexOf("：");
            if (separator < 0) {
                return "";
            }
            return message.substring(separator + 1);
        }
        return message;
    }

    function progressVisible(backend) {
        if (!backend) {
            return false;
        }
        var status = String(backend.updateStatus || "");
        return status === "downloading" || status === "ready" || status === "installing";
    }

    function progressFraction(backend) {
        if (!backend) {
            return 0;
        }
        var value = Number(backend.updateProgress);
        return isFinite(value) ? Math.max(0, Math.min(1, value)) : 0;
    }

    function canDownload(backend) {
        if (!backend || backend.updateBusy) {
            return false;
        }
        var status = String(backend.updateStatus || "idle");
        if (status !== "available" && status !== "error") {
            return false;
        }
        return String(backend.updateAssetUrl || "").length > 0;
    }

    function primaryAction(backend) {
        if (!backend) {
            return "check";
        }
        var status = String(backend.updateStatus || "idle");
        if (status === "ready" || status === "installing") {
            return "install";
        }
        if (dialog.canDownload(backend)) {
            return "download";
        }
        return "check";
    }

    contentItem: ColumnLayout {
        spacing: 0

        RowLayout {
            Layout.fillWidth: true
            Layout.leftMargin: Theme.spaceXl
            Layout.rightMargin: Theme.spaceLg
            Layout.topMargin: Theme.spaceLg
            Layout.bottomMargin: Theme.spaceMd
            spacing: Theme.spaceMd

            ColumnLayout {
                spacing: 2

                Text {
                    text: I18n.t("设置", "Settings")
                    font.pixelSize: Theme.fsDisplay
                    font.bold: true
                    color: Theme.textPrimary
                }

                Text {
                    text: I18n.t("外观、语言与版本更新", "Appearance, language and updates")
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textTertiary
                }
            }

            Item {
                Layout.fillWidth: true
            }

            Rectangle {
                Layout.alignment: Qt.AlignVCenter
                implicitWidth: versionLabel.implicitWidth + Theme.spaceMd * 2
                implicitHeight: 26
                radius: 13
                color: Theme.bgStatus
                border.width: 1
                border.color: Theme.border

                Text {
                    id: versionLabel
                    objectName: "settingsVersionLabel"
                    anchors.centerIn: parent
                    text: I18n.t("当前版本", "Version") + " v"
                        + (dialog.backend ? dialog.backend.appVersion : "")
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textSecondary
                }
            }

            AppButton {
                objectName: "settingsCloseButton"
                implicitWidth: 30
                implicitHeight: 30
                leftPadding: 0
                rightPadding: 0
                text: "✕"
                variant: "ghost"
                onClicked: dialog.cancel()
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Theme.separator
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.leftMargin: Theme.spaceXl
            Layout.rightMargin: Theme.spaceXl
            Layout.topMargin: Theme.spaceLg
            Layout.bottomMargin: Theme.spaceLg
            spacing: Theme.spaceMd

            ColumnLayout {
                Layout.fillWidth: true
                spacing: Theme.spaceSm

                Text {
                    text: I18n.t("外观", "APPEARANCE")
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textTertiary
                }

                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: appearanceColumn.implicitHeight + Theme.spaceLg * 2
                    color: Theme.bgStatus
                    radius: Theme.radiusLg
                    border.width: 1
                    border.color: Theme.border

                    ColumnLayout {
                        id: appearanceColumn
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        anchors.margins: Theme.spaceLg
                        spacing: Theme.spaceMd

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Theme.spaceMd

                            Text {
                                text: I18n.t("主题", "Theme")
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }

                            Text {
                                Layout.fillWidth: true
                                text: I18n.t("选择界面配色，切换后立即预览", "Pick a colour scheme; changes preview instantly")
                                font.pixelSize: Theme.fsSmall
                                color: Theme.textTertiary
                                elide: Text.ElideRight
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Theme.spaceSm

                            Repeater {
                                model: dialog.themeOptions

                                delegate: Rectangle {
                                    id: themeTile
                                    required property var modelData
                                    readonly property bool selected: dialog.draft.theme === modelData.value
                                    objectName: "settingsTheme_" + modelData.value
                                    Layout.fillWidth: true
                                    Layout.preferredHeight: 68
                                    radius: Theme.radius
                                    color: selected ? Theme.accentSoft
                                        : (tileMouse.containsMouse ? Theme.bgHover : Theme.bgContent)
                                    border.width: selected ? 2 : 1
                                    border.color: selected ? Theme.accent : Theme.border

                                    MouseArea {
                                        id: tileMouse
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: dialog.selectTheme(themeTile.modelData.value)
                                    }

                                    ColumnLayout {
                                        anchors.centerIn: parent
                                        spacing: 5

                                        Rectangle {
                                            Layout.alignment: Qt.AlignHCenter
                                            width: 42
                                            height: 26
                                            radius: 5
                                            color: "#D9DEE5"
                                            clip: true

                                            Rectangle {
                                                width: parent.width
                                                height: parent.height
                                                color: themeTile.modelData.preview === "dark"
                                                    ? "#22262C" : "#F6F8FA"
                                            }

                                            Rectangle {
                                                visible: themeTile.modelData.preview === "split"
                                                x: parent.width / 2
                                                width: parent.width / 2
                                                height: parent.height
                                                color: "#22262C"
                                            }

                                            Rectangle {
                                                x: 5
                                                y: 5
                                                width: 4
                                                height: parent.height - 10
                                                radius: 2
                                                color: themeTile.modelData.preview === "dark"
                                                    ? "#3A404A" : "#D7DDE5"
                                            }

                                            Rectangle {
                                                x: 15
                                                y: 7
                                                width: parent.width - 22
                                                height: 4
                                                radius: 2
                                                color: "#0A7AFF"
                                            }

                                            Rectangle {
                                                x: 15
                                                y: 15
                                                width: parent.width - 26
                                                height: 4
                                                radius: 2
                                                color: themeTile.modelData.preview === "dark"
                                                    ? "#6C7685" : "#C3CBD6"
                                            }
                                        }

                                        Text {
                                            Layout.alignment: Qt.AlignHCenter
                                            text: I18n.language === "zh-CN"
                                                ? themeTile.modelData.titleZh
                                                : themeTile.modelData.titleEn
                                            font.pixelSize: Theme.fsBody
                                            font.bold: themeTile.selected
                                            color: themeTile.selected ? Theme.accentText : Theme.textSecondary
                                        }
                                    }
                                }
                            }
                        }

                        Rectangle {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 1
                            color: Theme.separator
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Theme.spaceMd

                            Text {
                                text: I18n.t("语言", "Language")
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }

                            Text {
                                Layout.fillWidth: true
                                text: I18n.t("菜单与界面文案", "Menus and interface text")
                                font.pixelSize: Theme.fsSmall
                                color: Theme.textTertiary
                                elide: Text.ElideRight
                            }

                            Rectangle {
                                Layout.preferredWidth: 196
                                Layout.preferredHeight: 34
                                radius: Theme.radius
                                color: Theme.bgContent
                                border.width: 1
                                border.color: Theme.border

                                RowLayout {
                                    anchors.fill: parent
                                    anchors.margins: 3
                                    spacing: 3

                                    Repeater {
                                        model: dialog.languageOptions

                                        delegate: Rectangle {
                                            id: languageOption
                                            required property var modelData
                                            readonly property bool selected: dialog.draft.language === modelData.value
                                            objectName: "settingsLanguage_" + modelData.value
                                            Layout.fillWidth: true
                                            Layout.fillHeight: true
                                            radius: Theme.radiusSm
                                            color: selected ? Theme.accentSoft
                                                : (languageMouse.containsMouse ? Theme.bgHover : "transparent")
                                            border.width: selected ? 1 : 0
                                            border.color: Theme.accent

                                            Text {
                                                anchors.centerIn: parent
                                                text: languageOption.modelData.label
                                                font.pixelSize: Theme.fsBody
                                                font.bold: languageOption.selected
                                                color: languageOption.selected ? Theme.accentText : Theme.textSecondary
                                            }

                                            MouseArea {
                                                id: languageMouse
                                                anchors.fill: parent
                                                hoverEnabled: true
                                                cursorShape: Qt.PointingHandCursor
                                                onClicked: dialog.selectLanguage(languageOption.modelData.value)
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: Theme.spaceSm

                Text {
                    text: I18n.t("更新", "UPDATES")
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textTertiary
                }

                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: updateColumn.implicitHeight + Theme.spaceLg * 2
                    color: Theme.bgStatus
                    radius: Theme.radiusLg
                    border.width: 1
                    border.color: Theme.border

                    ColumnLayout {
                        id: updateColumn
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        anchors.margins: Theme.spaceLg
                        spacing: Theme.spaceSm

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Theme.spaceSm

                            Rectangle {
                                Layout.alignment: Qt.AlignTop
                                Layout.topMargin: 4
                                width: 8
                                height: 8
                                radius: 4
                                color: dialog.statusDotColor(dialog.backend)
                            }

                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 3

                                RowLayout {
                                    Layout.fillWidth: true
                                    spacing: Theme.spaceSm

                                    Text {
                                        objectName: "settingsUpdateStatus"
                                        Layout.fillWidth: true
                                        text: dialog.updateStatusText(dialog.backend)
                                        font.pixelSize: Theme.fsLabel
                                        font.bold: true
                                        color: Theme.textPrimary
                                        wrapMode: Text.Wrap
                                    }

                                    Rectangle {
                                        visible: dialog.backend
                                            && String(dialog.backend.updateLatestVersion || "").length > 0
                                        implicitWidth: latestLabel.implicitWidth + Theme.spaceSm * 2
                                        implicitHeight: 22
                                        radius: 11
                                        color: Theme.accentSoft

                                        Text {
                                            id: latestLabel
                                            objectName: "settingsLatestVersion"
                                            anchors.centerIn: parent
                                            text: "v" + (dialog.backend
                                                ? String(dialog.backend.updateLatestVersion || "")
                                                : "")
                                            font.pixelSize: Theme.fsSmall
                                            font.bold: true
                                            color: Theme.accentText
                                        }
                                    }
                                }

                                Text {
                                    Layout.fillWidth: true
                                    visible: dialog.detailText(dialog.backend).length > 0
                                    text: dialog.detailText(dialog.backend)
                                    font.pixelSize: Theme.fsSmall
                                    color: Theme.textSecondary
                                    wrapMode: Text.Wrap
                                }
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: dialog.progressVisible(dialog.backend)
                            spacing: Theme.spaceSm

                            Rectangle {
                                Layout.fillWidth: true
                                Layout.preferredHeight: 6
                                radius: 3
                                color: Theme.border

                                Rectangle {
                                    width: parent.width * dialog.progressFraction(dialog.backend)
                                    height: parent.height
                                    radius: 3
                                    color: Theme.accent
                                    Behavior on width {
                                        NumberAnimation {
                                            duration: 120
                                            easing.type: Easing.OutCubic
                                        }
                                    }
                                }
                            }

                            Text {
                                visible: dialog.backend
                                    && String(dialog.backend.updateStatus || "") === "downloading"
                                text: Math.round(dialog.progressFraction(dialog.backend) * 100) + "%"
                                font.pixelSize: Theme.fsSmall
                                color: Theme.textSecondary
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            Layout.topMargin: Theme.spaceXs
                            spacing: Theme.spaceSm

                            AppButton {
                                objectName: "settingsCheckUpdateButton"
                                text: I18n.t("检查更新", "Check for updates")
                                variant: dialog.primaryAction(dialog.backend) === "check"
                                    ? "primary" : "default"
                                enabled: dialog.backend && !dialog.backend.updateBusy
                                onClicked: dialog.backend.checkForUpdates()
                            }

                            AppButton {
                                objectName: "settingsDownloadUpdateButton"
                                visible: dialog.canDownload(dialog.backend)
                                text: dialog.backend && String(dialog.backend.updateStatus || "") === "error"
                                    ? I18n.t("重试下载", "Retry download")
                                    : I18n.t("下载更新", "Download update")
                                variant: "primary"
                                enabled: dialog.canDownload(dialog.backend)
                                onClicked: dialog.backend.downloadUpdate()
                            }

                            AppButton {
                                objectName: "settingsInstallUpdateButton"
                                visible: dialog.backend
                                    && (dialog.backend.updateStatus === "ready"
                                        || dialog.backend.updateStatus === "installing")
                                text: I18n.t("安装并重启", "Install & restart")
                                variant: "primary"
                                enabled: dialog.backend
                                    && dialog.backend.updateStatus === "ready"
                                    && !dialog.backend.updateBusy
                                onClicked: {
                                    var started = dialog.backend.installUpdate();
                                    if (started) {
                                        dialog.restartRequested();
                                    }
                                }
                            }

                            Item {
                                Layout.fillWidth: true
                            }

                            AppButton {
                                objectName: "settingsOpenReleaseButton"
                                visible: dialog.backend
                                    && String(dialog.backend.updateReleaseUrl || "").length > 0
                                text: I18n.t("打开下载页", "Release page")
                                variant: "ghost"
                                onClicked: Qt.openUrlExternally(dialog.backend.updateReleaseUrl)
                            }
                        }

                        Rectangle {
                            Layout.fillWidth: true
                            Layout.topMargin: Theme.spaceXs
                            Layout.preferredHeight: 1
                            color: Theme.separator
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Theme.spaceMd

                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 2

                                Text {
                                    text: I18n.t("自动检查更新", "Check for updates automatically")
                                    font.pixelSize: Theme.fsBody
                                    color: Theme.textPrimary
                                }

                                Text {
                                    text: I18n.t("启动应用时自动检查是否有新版本", "Check for a new version when the app starts")
                                    font.pixelSize: Theme.fsSmall
                                    color: Theme.textTertiary
                                    wrapMode: Text.Wrap
                                }
                            }

                            AppSwitch {
                                id: autoSwitch
                                objectName: "settingsAutoUpdateSwitch"
                                onToggled: {
                                    if (dialog.draft.autoCheckUpdates !== checked) {
                                        dialog.setDraft("autoCheckUpdates", checked);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Theme.separator
        }

        Text {
            objectName: "settingsErrorText"
            Layout.fillWidth: true
            Layout.leftMargin: Theme.spaceXl
            Layout.rightMargin: Theme.spaceXl
            Layout.topMargin: Theme.spaceSm
            visible: dialog.saveError.length > 0
            text: dialog.saveError
            font.pixelSize: Theme.fsSmall
            color: Theme.warning
            wrapMode: Text.Wrap
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.leftMargin: Theme.spaceXl
            Layout.rightMargin: Theme.spaceLg
            Layout.topMargin: Theme.spaceMd
            Layout.bottomMargin: Theme.spaceMd
            spacing: Theme.spaceSm

            Item {
                Layout.fillWidth: true
            }

            AppButton {
                objectName: "settingsCancelButton"
                text: I18n.t("取消", "Cancel")
                onClicked: dialog.cancel()
            }

            AppButton {
                objectName: "settingsSaveButton"
                text: I18n.t("保存", "Save")
                variant: "primary"
                onClicked: dialog.save()
            }
        }
    }
}
