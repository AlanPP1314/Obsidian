import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// 设置：主题、语言、更新源与版本检查/下载/安装。
Dialog {
    id: dialog
    required property var backend

    property var draft: ({
        "theme": "light",
        "language": "zh-CN",
        "updateSource": "",
        "autoCheckUpdates": true
    })
    property string fieldError: ""
    property string saveError: ""

    signal settingsSaved(var settings)
    signal restartRequested()

    modal: true
    anchors.centerIn: parent
    width: 600
    title: I18n.t("设置", "Settings")
    standardButtons: Dialog.NoButton
    closePolicy: Popup.CloseOnEscape
    padding: Theme.spaceLg

    background: Rectangle {
        color: Theme.bgContent
        radius: Theme.radiusLg
        border.width: 1
        border.color: Theme.borderStrong
    }

    function defaultUpdateSource() {
        return "https://api.github.com/repos/AlanPP1314/Obsidian/releases/latest";
    }

    function loadDraft() {
        var defaults = {
            "theme": "light",
            "language": "zh-CN",
            "updateSource": dialog.defaultUpdateSource(),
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
        if (!merged.updateSource || String(merged.updateSource).trim().length === 0) {
            merged.updateSource = dialog.defaultUpdateSource();
        }
        if (merged.theme !== "dark" && merged.theme !== "system") {
            merged.theme = "light";
        }
        if (merged.language !== "en-US") {
            merged.language = "zh-CN";
        }
        merged.autoCheckUpdates = merged.autoCheckUpdates === true;
        dialog.draft = merged;
        dialog.fieldError = "";
        dialog.saveError = "";
        themeCombo.currentIndex = merged.theme === "system" ? 0 : (merged.theme === "dark" ? 2 : 1);
        languageCombo.currentIndex = merged.language === "en-US" ? 1 : 0;
        autoSwitch.checked = merged.autoCheckUpdates;
        sourceField.text = merged.updateSource;
    }

    function setDraft(key, value) {
        var next = {};
        for (var k in dialog.draft) {
            next[k] = dialog.draft[k];
        }
        next[key] = value;
        dialog.draft = next;
        dialog.fieldError = "";
    }

    function save() {
        var source = String(dialog.draft.updateSource || "").trim();
        if (source.length > 0
            && !source.startsWith("http://")
            && !source.startsWith("https://")) {
            dialog.fieldError = I18n.t(
                "更新源必须以 http:// 或 https:// 开头",
                "Update source must start with http:// or https://"
            );
            return;
        }
        var settings = {
            "theme": dialog.draft.theme === "dark" || dialog.draft.theme === "system"
                ? dialog.draft.theme
                : "light",
            "language": dialog.draft.language === "en-US" ? "en-US" : "zh-CN",
            "updateSource": source,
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
        dialog.settingsSaved(settings);
        dialog.close();
    }

    function updateStatusText(backend) {
        var status = backend ? String(backend.updateStatus || "idle") : "idle";
        if (status === "checking") {
            return I18n.t("正在检查更新…", "Checking for updates…");
        }
        if (status === "available") {
            return I18n.t(
                "发现新版本 v" + String(backend.updateLatestVersion || ""),
                "New version v" + String(backend.updateLatestVersion || "") + " available"
            );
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
            return I18n.t("检查更新失败", "Update failed");
        }
        return I18n.t("尚未检查更新", "Not checked yet");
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

    onAboutToShow: dialog.loadDraft()

    ColumnLayout {
        anchors.fill: parent
        spacing: Theme.spaceMd

        RowLayout {
            Layout.fillWidth: true
            spacing: Theme.spaceSm

            Text {
                text: I18n.t("设置", "Settings")
                font.pixelSize: Theme.fsKpi
                font.bold: true
                color: Theme.textPrimary
            }

            Item {
                Layout.fillWidth: true
            }

            Text {
                objectName: "settingsVersionLabel"
                text: I18n.t("当前版本", "Current version") + " v"
                    + (dialog.backend ? dialog.backend.appVersion : "")
                font.pixelSize: Theme.fsSmall
                color: Theme.textTertiary
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Theme.separator
        }

        Text {
            text: I18n.t("外观", "Appearance")
            font.pixelSize: Theme.fsLabel
            font.bold: true
            color: Theme.textPrimary
        }

        GridLayout {
            Layout.fillWidth: true
            columns: 2
            columnSpacing: Theme.spaceMd
            rowSpacing: Theme.spaceSm

            Text {
                Layout.preferredWidth: 96
                text: I18n.t("主题", "Theme")
                font.pixelSize: Theme.fsBody
                color: Theme.textSecondary
                verticalAlignment: Text.AlignVCenter
            }

            AppComboBox {
                id: themeCombo
                objectName: "settingsThemeCombo"
                Layout.fillWidth: true
                model: I18n.language === "zh-CN"
                    ? ["跟随系统", "浅色", "深色"]
                    : ["Follow system", "Light", "Dark"]
                onActivated: function (index) {
                    dialog.setDraft("theme", index === 0 ? "system" : (index === 2 ? "dark" : "light"));
                }
            }

            Text {
                Layout.preferredWidth: 96
                text: I18n.t("语言", "Language")
                font.pixelSize: Theme.fsBody
                color: Theme.textSecondary
                verticalAlignment: Text.AlignVCenter
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2

                AppComboBox {
                    id: languageCombo
                    objectName: "settingsLanguageCombo"
                    Layout.fillWidth: true
                    model: ["简体中文", "English"]
                    onActivated: function (index) {
                        dialog.setDraft("language", index === 1 ? "en-US" : "zh-CN");
                    }
                }

                Text {
                    Layout.fillWidth: true
                    text: I18n.t(
                        "当前覆盖菜单、设置与更新界面，图表内部标签保持中文",
                        "Applies to menus, settings and updater; chart labels remain Chinese for now"
                    )
                    font.pixelSize: Theme.fsMicro
                    color: Theme.textTertiary
                    wrapMode: Text.WordWrap
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Theme.separator
        }

        Text {
            text: I18n.t("更新", "Updates")
            font.pixelSize: Theme.fsLabel
            font.bold: true
            color: Theme.textPrimary
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Theme.spaceSm

            Text {
                Layout.fillWidth: true
                text: I18n.t("自动检查更新", "Check for updates automatically")
                font.pixelSize: Theme.fsBody
                color: Theme.textSecondary
            }

            AppSwitch {
                id: autoSwitch
                objectName: "settingsAutoUpdateSwitch"
                checked: dialog.draft.autoCheckUpdates
                onToggled: {
                    if (dialog.draft.autoCheckUpdates !== checked) {
                        dialog.setDraft("autoCheckUpdates", checked);
                    }
                }
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: Theme.spaceXs

            Text {
                text: I18n.t("更新源", "Update source")
                font.pixelSize: Theme.fsBody
                color: Theme.textSecondary
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: Theme.spaceSm

                AppTextField {
                    id: sourceField
                    objectName: "settingsUpdateSourceField"
                    Layout.fillWidth: true
                    placeholderText: dialog.defaultUpdateSource()
                    onTextChanged: {
                        if (dialog.draft.updateSource !== text) {
                            dialog.setDraft("updateSource", text);
                        }
                    }
                }

                AppButton {
                    objectName: "settingsResetSourceButton"
                    text: I18n.t("恢复默认", "Reset")
                    variant: "ghost"
                    onClicked: {
                        sourceField.text = dialog.defaultUpdateSource();
                        dialog.setDraft("updateSource", sourceField.text);
                    }
                }
            }

            Text {
                Layout.fillWidth: true
                text: I18n.t(
                    "支持 GitHub 最新发布 API 或包含 version 与 downloadUrl 的 JSON 清单",
                    "Supports the GitHub latest-release API or a JSON manifest with version and downloadUrl"
                )
                font.pixelSize: Theme.fsMicro
                color: Theme.textTertiary
                wrapMode: Text.WordWrap
            }
        }

        Rectangle {
            Layout.fillWidth: true
            implicitHeight: updateColumn.implicitHeight + Theme.spaceMd * 2
            color: Theme.bgStatus
            radius: Theme.radius
            border.width: 1
            border.color: Theme.border

            ColumnLayout {
                id: updateColumn
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                anchors.margins: Theme.spaceMd
                spacing: Theme.spaceSm

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Theme.spaceSm

                    Text {
                        objectName: "settingsUpdateStatus"
                        Layout.fillWidth: true
                        text: dialog.updateStatusText(dialog.backend)
                        font.pixelSize: Theme.fsBody
                        font.bold: true
                        color: Theme.textPrimary
                        wrapMode: Text.Wrap
                    }

                    Text {
                        visible: dialog.backend
                            && String(dialog.backend.updateLatestVersion || "").length > 0
                        text: "v" + (dialog.backend ? String(dialog.backend.updateLatestVersion || "") : "")
                        font.pixelSize: Theme.fsSmall
                        color: Theme.textTertiary
                    }
                }

                Text {
                    Layout.fillWidth: true
                    visible: dialog.backend
                        && String(dialog.backend.updateMessage || "").length > 0
                    text: dialog.backend ? String(dialog.backend.updateMessage || "") : ""
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textSecondary
                    wrapMode: Text.Wrap
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 6
                    visible: dialog.progressVisible(dialog.backend)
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

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Theme.spaceSm

                    AppButton {
                        objectName: "settingsCheckUpdateButton"
                        text: I18n.t("检查更新", "Check for updates")
                        enabled: dialog.backend && !dialog.backend.updateBusy
                        onClicked: dialog.backend.checkForUpdates()
                    }

                    AppButton {
                        objectName: "settingsDownloadUpdateButton"
                        visible: dialog.backend
                            && (dialog.backend.updateStatus === "available"
                                || (String(dialog.backend.updateAssetUrl || "").length > 0
                                    && dialog.backend.updateStatus !== "ready"
                                    && dialog.backend.updateStatus !== "installing"))
                        text: I18n.t("下载更新", "Download update")
                        enabled: dialog.backend
                            && !dialog.backend.updateBusy
                            && String(dialog.backend.updateAssetUrl || "").length > 0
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
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Theme.spaceSm

            Text {
                objectName: "settingsErrorText"
                Layout.fillWidth: true
                visible: dialog.fieldError.length > 0 || dialog.saveError.length > 0
                text: dialog.saveError.length > 0 ? dialog.saveError : dialog.fieldError
                font.pixelSize: Theme.fsSmall
                color: Theme.warning
                wrapMode: Text.Wrap
            }

            AppButton {
                objectName: "settingsCancelButton"
                text: I18n.t("取消", "Cancel")
                onClicked: dialog.close()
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
