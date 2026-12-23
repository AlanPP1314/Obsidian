import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
import Ft.App 1.0

ApplicationWindow {
    id: window
    width: 1480
    height: 920
    minimumWidth: 1180
    minimumHeight: 760
    visible: true
    title: "Obsidian"
    color: Theme.bgWindow

    property bool dataDrawerOpen: true
    property bool inspectorDrawerOpen: false
    property bool galleryOpen: false
    property string chartTool: "pan"
    property int chartResetToken: 0
    property bool dragActive: false
    property bool importActive: false
    property bool toastVisible: false
    property string toastText: ""
    property var pendingRemoveId: -1
    property string pendingRemoveName: ""
    property bool pendingRemoveActive: false
    property string importReportText: ""
    property var appSettings: ({
        "theme": "light",
        "language": "zh-CN",
        "updateSource": "https://api.github.com/repos/AlanPP1314/Obsidian/releases/latest",
        "autoCheckUpdates": true
    })
    property bool updatePromptShown: false

    property var chartTabs: [{ key: "scatter", title: "散点图" }]
    property int activeTabIndex: 0

    // 每个图表页各自保存显示属性，切换页面不会互相覆盖。
    property var chartSettings: ({
        "scatter": {
            "showLimits": true,
            "showMean": true,
            "showOutliers": true,
            "showLegend": true,
            "pointSize": 5
        },
        "site": { "showLimits": true },
        "sitebar": { "showFail": true, "showMarked": true },
        "box": { "boxGroup": "file" },
        "histogram": { "showLimits": true, "showMean": true },
        "yield": {},
        "summary": {},
        "bins": {},
        "lot": {}
    })

    property var items: JSON.parse(backend.itemsJson)
    property var datasets: JSON.parse(backend.datasetsJson)
    property var series: JSON.parse(backend.seriesJson)
    property var stats: JSON.parse(backend.statsJson)
    property var marked: JSON.parse(backend.selectedJson)
    property var site: JSON.parse(backend.siteJson)
    property var siteStats: JSON.parse(backend.siteStatsJson)
    property var siteBar: JSON.parse(backend.siteBarJson)
    property var scopes: JSON.parse(backend.scopesJson)
    property var boxplots: JSON.parse(backend.boxJson)
    readonly property int incompatibleCount: {
        var n = 0;
        for (var i = 0; i < window.datasets.length; ++i) {
            if (window.datasets[i].compatible === false) n += 1;
        }
        return n;
    }
    property var distribution: JSON.parse(backend.distributionJson)
    property var yields: JSON.parse(backend.yieldJson)
    property var summary: JSON.parse(backend.summaryJson)
    property var binStats: JSON.parse(backend.binStatsJson)
    property var lot: JSON.parse(backend.lotJson)

    readonly property var chartDefs: [
        {
            key: "scatter",
            title: "散点图",
            detail: "按行号展开测量值，框选标记行，支持规格线与均值线。",
            ready: true
        },
        {
            key: "site",
            title: "Site 分布",
            detail: "按 Site 分组查看测量值分布与离群点。",
            ready: true
        },
        {
            key: "sitebar",
            title: "Site 柱状图",
            detail: "按 Site 统计当前测试项样本数，区分 Fail 与已标记 part。",
            ready: true
        },
        {
            key: "box",
            title: "箱线图",
            detail: "五数统计与离群点，可按文件或 Site 分组。",
            ready: true
        },
        {
            key: "histogram",
            title: "直方图",
            detail: "分布形态与规格区间，叠加正态参考曲线。",
            ready: true
        },
        {
            key: "yield",
            title: "Yield 趋势",
            detail: "按分组顺序观察良率变化。",
            ready: true
        },
        {
            key: "summary",
            title: "文件汇总",
            detail: "每个文件的器件、批次、良率与测试项数。",
            ready: true
        },
        {
            key: "bins",
            title: "Bin 统计",
            detail: "Hard / Soft Bin 计数。",
            ready: true
        },
        {
            key: "lot",
            title: "Lot Summary",
            detail: "按分组汇总的良率与 Bin 分布。",
            ready: true
        },
        {
            key: "wafer",
            title: "Wafer Map",
            detail: "晶圆坐标上的空间分布，需要单独的 Wafer 文件。",
            ready: false
        }
    ]

    // 属性面板能力表：只列出每个页面真正支持的控件。
    readonly property var chartCapabilities: ({
        "scatter": {
            "pointSize": true,
            "limits": true,
            "mean": true,
            "outliers": true,
            "legend": true,
            "filter": true,
            "mark": true,
            "stats": true
        },
        "site": {
            "limits": true,
            "filter": true,
            "mark": true,
            "stats": true,
            "fileScope": true
        },
        "sitebar": { "fail": true, "marked": true },
        "box": { "boxGroup": true, "limits": true },
        "histogram": {
            "limits": true,
            "mean": true,
            "stats": true,
            "fileScope": true
        },
        "yield": { "fileScope": true },
        "summary": {},
        "bins": {},
        "lot": { "group": true }
    })

    readonly property var openKeys: chartTabs.map(function (tab) {
        return tab.key;
    })

    readonly property string activeChartKey: (activeTabIndex >= 0 && activeTabIndex < chartTabs.length)
        ? chartTabs[activeTabIndex].key : ""
    readonly property var activeCapabilities: window.chartCapabilities[window.activeChartKey] || ({})
    readonly property string activeChartTitle: (window.activeTabIndex >= 0
        && window.activeTabIndex < window.chartTabs.length)
        ? window.chartTabs[window.activeTabIndex].title : "当前页面"
    readonly property var inspectorStats: window.activeChartKey === "histogram"
        ? window.distribution
        : (window.activeChartKey === "site" ? window.siteStats : window.stats)

    function definition(key) {
        for (var i = 0; i < chartDefs.length; ++i) {
            if (chartDefs[i].key === key) {
                return chartDefs[i];
            }
        }
        return null;
    }

    function copyObject(source) {
        var out = {};
        for (var key in source) {
            if (Object.prototype.hasOwnProperty.call(source, key)) {
                out[key] = source[key];
            }
        }
        return out;
    }

    function chartSettingFor(key, name, fallback) {
        var page = window.chartSettings[key];
        if (page && page[name] !== undefined) {
            return page[name];
        }
        return fallback;
    }

    function chartSetting(name, fallback) {
        return window.chartSettingFor(window.activeChartKey, name, fallback);
    }

    function setChartSettingFor(key, name, value) {
        if (!key || key.length === 0) {
            return;
        }
        var all = window.copyObject(window.chartSettings);
        var page = window.copyObject(all[key] || ({}));
        page[name] = value;
        all[key] = page;
        window.chartSettings = all;
    }

    function setChartSetting(name, value) {
        window.setChartSettingFor(window.activeChartKey, name, value);
    }

    function chartSupports(name) {
        return window.activeCapabilities[name] === true;
    }

    function chartScopeMode(key) {
        var charts = window.scopes && window.scopes.charts ? window.scopes.charts : {};
        return charts[key] ? (charts[key].mode || "global") : "global";
    }

    function chartScopeEffective(key) {
        var charts = window.scopes && window.scopes.charts ? window.scopes.charts : {};
        return charts[key] ? (charts[key].effective || []) : [];
    }

    function chartScopeHas(key, id) {
        return window.chartScopeEffective(key).indexOf(id) >= 0;
    }

    function openChart(key) {
        var def = definition(key);
        if (!def || !def.ready) {
            return;
        }
        for (var i = 0; i < chartTabs.length; ++i) {
            if (chartTabs[i].key === key) {
                activeTabIndex = i;
                return;
            }
        }
        var tabs = chartTabs.slice();
        tabs.push({ key: key, title: def.title });
        chartTabs = tabs;
        activeTabIndex = tabs.length - 1;
        revealLastTab();
    }

    // 新标签落在末尾；标签多或属性抽屉推开时，把末尾滚动到可见区。
    function revealLastTab() {
        Qt.callLater(function () {
            if (!tabFlick) {
                return;
            }
            tabFlick.contentX = Math.max(0, tabRow.implicitWidth - tabFlick.width);
        });
    }

    function closeChart(index) {
        if (index < 0 || index >= chartTabs.length) {
            return;
        }
        var tabs = chartTabs.slice();
        tabs.splice(index, 1);
        chartTabs = tabs;
        if (tabs.length === 0) {
            activeTabIndex = -1;
        } else if (index < activeTabIndex) {
            activeTabIndex -= 1;
        } else if (activeTabIndex >= tabs.length) {
            activeTabIndex = tabs.length - 1;
        }
    }

    // StackLayout 子项顺序，末尾一个是空状态。
    function pageIndexFor(key) {
        var order = ["scatter", "site", "sitebar", "box", "histogram", "yield", "summary", "bins", "lot"];
        var index = order.indexOf(key);
        return index < 0 ? order.length : index;
    }

    // 仪器面板习惯：千位分隔，便于快速读行数。
    function formatCount(value) {
        var text = String(value);
        var out = "";
        var digits = 0;
        for (var i = text.length - 1; i >= 0; --i) {
            out = text.charAt(i) + out;
            digits += 1;
            if (digits % 3 === 0 && i > 0) {
                out = "," + out;
            }
        }
        return out;
    }

    function openPathsText(text) {
        var message = backend.openPaths(text);
        if (!backend.loading && message && message.length > 0) {
            window.reportImportStatus(message);
        }
    }

    function defaultUpdateSource() {
        return "https://api.github.com/repos/AlanPP1314/Obsidian/releases/latest";
    }

    function normalizeSettings(raw, fallback) {
        var base = fallback || ({
            "theme": "light",
            "language": "zh-CN",
            "updateSource": window.defaultUpdateSource(),
            "autoCheckUpdates": true
        });
        var out = {
            "theme": base.theme || "light",
            "language": base.language || "zh-CN",
            "updateSource": base.updateSource || window.defaultUpdateSource(),
            "autoCheckUpdates": base.autoCheckUpdates === true
        };
        if (!raw) {
            return out;
        }
        if (raw.theme === "light" || raw.theme === "dark" || raw.theme === "system") {
            out.theme = raw.theme;
        }
        if (raw.language === "zh-CN" || raw.language === "en-US") {
            out.language = raw.language;
        }
        if (raw.updateSource !== undefined && raw.updateSource !== null) {
            out.updateSource = String(raw.updateSource);
        }
        if (raw.autoCheckUpdates !== undefined && raw.autoCheckUpdates !== null) {
            out.autoCheckUpdates = raw.autoCheckUpdates === true;
        }
        return out;
    }

    function applySettings(settings) {
        window.appSettings = window.normalizeSettings(settings, window.appSettings);
        Theme.setMode(window.appSettings.theme);
        I18n.setLanguage(window.appSettings.language);
    }

    function applySettingsJson(text) {
        var parsed = {};
        try {
            parsed = JSON.parse(text || "{}");
        } catch (e) {
            parsed = {};
        }
        window.applySettings(window.normalizeSettings(parsed, null));
    }

    function isImportProblem(text) {
        return text.indexOf("失败") >= 0
            || text.indexOf("没有可导入") >= 0
            || text.indexOf("没有可用") >= 0
            || text.indexOf("无法") >= 0
            || text.indexOf("错误") >= 0;
    }

    function reportImportStatus(text) {
        if (!text || text.length === 0) {
            return;
        }
        var message = String(text);
        window.showToast(message);
        if (window.isImportProblem(message)) {
            window.importReportText = message;
            importReportDialog.open();
        }
    }

    function showToast(text) {
        if (!text || text.length === 0) {
            return;
        }
        window.toastText = String(text);
        window.toastVisible = true;
        toastTimer.restart();
    }

    function requestDatasetRemove(id) {
        var name = "";
        var active = false;
        for (var i = 0; i < window.datasets.length; ++i) {
            if (window.datasets[i].id === id) {
                name = window.datasets[i].name;
                active = window.datasets[i].active === true;
                break;
            }
        }
        window.pendingRemoveId = id;
        window.pendingRemoveName = name;
        window.pendingRemoveActive = active;
        removeDialog.open();
    }

    function removeConfirmText() {
        var text = "确定移除数据集「" + window.pendingRemoveName + "」？";
        if (window.pendingRemoveActive) {
            text += "\n这是当前正在查看的数据集。";
        }
        if (backend.markedCount > 0) {
            text += "\n当前标记也会被一并清除。";
        }
        return text;
    }

    Backend {
        id: backend
    }

    Connections {
        target: backend
        function onLoadingChanged() {
            if (backend.loading) {
                window.importActive = true;
            } else if (window.importActive) {
                window.importActive = false;
                window.reportImportStatus(backend.status);
            }
        }
        function onUpdateStatusChanged() {
            if (backend.updateStatus === "available" && !window.updatePromptShown) {
                window.updatePromptShown = true;
                window.showToast(I18n.t(
                    "发现新版本 v" + backend.updateLatestVersion + "，可在设置中更新",
                    "New version v" + backend.updateLatestVersion + " available in Settings"
                ));
            }
        }
    }

    Timer {
        id: toastTimer
        interval: 4200
        repeat: false
        onTriggered: window.toastVisible = false
    }

    Timer {
        id: autoCheckTimer
        interval: 2200
        repeat: false
        onTriggered: {
            if (window.appSettings.autoCheckUpdates === true && !backend.updateBusy) {
                backend.checkForUpdates();
            }
        }
    }

    Timer {
        id: restartTimer
        interval: 900
        repeat: false
        onTriggered: Qt.quit()
    }

    Component.onCompleted: {
        // Files passed on the command line load without going through the dialog.
        var args = Qt.application.arguments.slice(1).filter(function (arg) {
            return arg.length > 0 && arg.charAt(0) !== "-";
        });
        if (args.length > 0) {
            window.openPathsText(args.join("\n"));
        }
        window.applySettingsJson(backend.settingsJson);
        if (window.appSettings.autoCheckUpdates === true) {
            autoCheckTimer.restart();
        }
    }

    FileDialog {
        id: fileDialog
        title: I18n.t("打开报告", "Open Report")
        fileMode: FileDialog.OpenFiles
        nameFilters: [
            I18n.t("报告与压缩包 (*.csv *.txt *.zip *.7z)", "Reports & archives (*.csv *.txt *.zip *.7z)"),
            I18n.t("所有文件 (*)", "All files (*)")
        ]
        onAccepted: window.openPathsText(selectedFiles.map(function (file) {
            return file.toString();
        }).join("\n"))
    }

    SettingsDialog {
        id: settingsDialog
        backend: backend
        onSettingsSaved: function (settings) {
            window.applySettings(settings);
            if (settings.autoCheckUpdates === true
                && (backend.updateStatus === "idle" || backend.updateStatus === "error")
                && !backend.updateBusy) {
                autoCheckTimer.restart();
            }
        }
        onRestartRequested: {
            window.showToast(I18n.t(
                "更新程序已启动，应用即将重启并完成更新…",
                "Update installer started. Restarting to finish updating…"
            ));
            restartTimer.restart();
        }
    }

    Dialog {
        id: aboutDialog
        title: I18n.t("关于 Obsidian", "About Obsidian")
        modal: true
        anchors.centerIn: parent
        width: 380
        standardButtons: Dialog.Ok

        ColumnLayout {
            anchors.fill: parent
            spacing: Theme.spaceSm

            Text {
                text: "Obsidian"
                font.pixelSize: Theme.fsDisplay
                font.bold: true
                color: Theme.textPrimary
            }

            Text {
                text: I18n.t(
                    "FT 报告分析工作台 · Qt 6 / QML 前端",
                    "FT report analysis workbench · Qt 6 / QML"
                )
                font.pixelSize: Theme.fsBody
                color: Theme.textSecondary
            }

            Text {
                Layout.fillWidth: true
                text: I18n.t(
                    "数据统计与规格判定由 Rust 核心完成，视图层只负责渲染与命中测试。",
                    "Rust core handles statistics and spec checks; the QML layer only renders and hit-tests."
                )
                font.pixelSize: Theme.fsBody
                color: Theme.textTertiary
                wrapMode: Text.WordWrap
            }

            Text {
                objectName: "aboutVersionLabel"
                text: I18n.t("版本", "Version") + " v" + backend.appVersion
                font.pixelSize: Theme.fsSmall
                color: Theme.textTertiary
            }
        }
    }

    Dialog {
        id: removeDialog
        title: "移除数据集"
        modal: true
        anchors.centerIn: parent
        width: 380
        standardButtons: Dialog.NoButton
        onClosed: {
            window.pendingRemoveId = -1;
            window.pendingRemoveName = "";
            window.pendingRemoveActive = false;
        }

        contentItem: ColumnLayout {
            spacing: Theme.spaceMd

            Text {
                Layout.preferredWidth: 336
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: window.removeConfirmText()
                color: Theme.textPrimary
                font.pixelSize: Theme.fsBody
                lineHeight: 1.25
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: Theme.spaceSm

                Item {
                    Layout.fillWidth: true
                }

                AppButton {
                    text: "取消"
                    onClicked: removeDialog.close()
                }

                AppButton {
                    text: "移除"
                    variant: "primary"
                    onClicked: {
                        var id = window.pendingRemoveId;
                        removeDialog.close();
                        if (id >= 0) {
                            backend.removeDataset(id);
                        }
                    }
                }
            }
        }
    }

    Dialog {
        id: importReportDialog
        title: window.importReportText.indexOf("加载失败") >= 0
            || window.importReportText.indexOf("没有可导入") >= 0
            ? "导入失败" : "导入提示"
        modal: true
        anchors.centerIn: parent
        width: 480
        standardButtons: Dialog.NoButton

        contentItem: ColumnLayout {
            spacing: Theme.spaceMd

            Flickable {
                id: reportFlick
                Layout.fillWidth: true
                Layout.preferredWidth: 432
                Layout.preferredHeight: Math.min(reportText.implicitHeight, 240)
                contentWidth: width
                contentHeight: reportText.implicitHeight
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar {
                    policy: ScrollBar.AsNeeded
                }

                Text {
                    id: reportText
                    width: reportFlick.width
                    text: window.importReportText
                    color: Theme.textPrimary
                    font.pixelSize: Theme.fsBody
                    wrapMode: Text.WordWrap
                    lineHeight: 1.25
                }
            }

            RowLayout {
                Layout.fillWidth: true

                Item {
                    Layout.fillWidth: true
                }

                AppButton {
                    text: "知道了"
                    variant: "primary"
                    onClicked: importReportDialog.close()
                }
            }
        }
    }

    Shortcut {
        sequence: "Ctrl+O"
        onActivated: fileDialog.open()
    }

    Shortcut {
        sequence: "Ctrl+Q"
        onActivated: Qt.quit()
    }

    Shortcut {
        sequence: "Ctrl+T"
        onActivated: window.galleryOpen = true
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // 顶栏只放菜单；数据入口统一走左侧抽屉。
        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: Theme.topBarHeight
            color: Theme.bgToolbar

            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                height: 1
                color: Theme.separator
            }

            AppMenuBar {
                id: menu
                anchors.left: parent.left
                anchors.top: parent.top
                anchors.bottom: parent.bottom
                anchors.leftMargin: Theme.spaceSm
                anchors.rightMargin: Theme.spaceSm
                width: Math.min(implicitWidth, parent.width - 350)
                backend: backend
                charts: window.chartDefs
                activeChart: window.activeChartKey
                dataDrawerOpen: window.dataDrawerOpen
                inspectorDrawerOpen: window.inspectorDrawerOpen
                limitsAvailable: window.chartSupports("limits")
                meanAvailable: window.chartSupports("mean")
                showLimits: window.chartSetting("showLimits", true)
                showMean: window.chartSetting("showMean", true)

                onOpenRequested: fileDialog.open()
                onCloseAllDatasetsRequested: backend.clearDatasets()
                onAboutRequested: aboutDialog.open()
                onSettingsRequested: settingsDialog.open()
                onCheckUpdatesRequested: {
                    settingsDialog.open();
                    backend.checkForUpdates();
                }
                onChartSelected: function (key) {
                    if (key === "gallery") {
                        window.galleryOpen = true;
                    } else {
                        window.openChart(key);
                    }
                }
                onDataDrawerToggled: function (open) {
                    window.dataDrawerOpen = open;
                }
                onInspectorDrawerToggled: function (open) {
                    window.inspectorDrawerOpen = open;
                }
                onShowLimitsEdited: function (value) {
                    window.setChartSetting("showLimits", value);
                }
                onShowMeanEdited: function (value) {
                    window.setChartSetting("showMean", value);
                }
            }

            ChartToolbar {
                id: chartToolbar
                currentTool: window.chartTool
                anchors.right: parent.right
                anchors.rightMargin: Theme.spaceSm
                anchors.verticalCenter: parent.verticalCenter

                onToolSelected: function (tool) {
                    window.chartTool = tool;
                }
                onResetRequested: {
                    window.chartResetToken += 1;
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 0

            Rectangle {
                Layout.preferredWidth: Theme.railWidth
                Layout.fillHeight: true
                color: Theme.bgRail

                Rectangle {
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.bottom: parent.bottom
                    width: 1
                    color: Theme.separator
                }

                Column {
                    anchors.top: parent.top
                    anchors.topMargin: Theme.spaceSm
                    width: parent.width
                    spacing: Theme.spaceXs

                    RailButton {
                        kind: "data"
                        tip: I18n.t("数据", "Data")
                        selected: window.dataDrawerOpen
                        onClicked: window.dataDrawerOpen = !window.dataDrawerOpen
                    }
                    RailButton {
                        kind: "chart"
                        tip: I18n.t("添加图表", "Add chart")
                        selected: window.galleryOpen
                        onClicked: window.galleryOpen = true
                    }
                    RailButton {
                        kind: "settings"
                        tip: I18n.t("属性", "Properties")
                        selected: window.inspectorDrawerOpen
                        onClicked: window.inspectorDrawerOpen = !window.inspectorDrawerOpen
                    }
                }

                RailButton {
                    id: railSettingsButton
                    objectName: "railSettingsButton"
                    anchors.horizontalCenter: parent.horizontalCenter
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: Theme.spaceSm
                    kind: "preferences"
                    tip: I18n.t("设置", "Settings")
                    selected: settingsDialog.opened
                    badge: backend.updateStatus === "available" || backend.updateStatus === "ready"
                    onClicked: settingsDialog.open()
                }
            }

            Item {
                id: dataHost
                property real drawerWidth: window.dataDrawerOpen ? Theme.sidebarWidth : 0
                Layout.preferredWidth: drawerWidth
                Layout.fillHeight: true
                clip: true

                Behavior on drawerWidth {
                    NumberAnimation {
                        duration: 160
                        easing.type: Easing.OutCubic
                    }
                }

                Rectangle {
                    width: Theme.sidebarWidth
                    height: dataHost.height
                    color: Theme.bgDrawer

                    Rectangle {
                        anchors.right: parent.right
                        anchors.top: parent.top
                        anchors.bottom: parent.bottom
                        width: 1
                        color: Theme.separator
                    }

                    DataPanel {
                        anchors.fill: parent
                        backend: backend
                        items: window.items
                        datasets: window.datasets
                        onCloseRequested: window.dataDrawerOpen = false
                        onOpenRequested: fileDialog.open()
                        onDatasetRemoveRequested: function (id) {
                            window.requestDatasetRemove(id);
                        }
                        onDatasetActivateRequested: function (id) {
                            backend.setActiveDataset(id);
                        }
                    }
                }
            }

            Item {
                id: workspace
                Layout.fillWidth: true
                Layout.fillHeight: true

                ColumnLayout {
                    anchors.fill: parent
                    spacing: 0

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.preferredHeight: Theme.tabBarHeight
                        color: Theme.bgToolbar
                        clip: true

                        Rectangle {
                            anchors.left: parent.left
                            anchors.right: parent.right
                            anchors.bottom: parent.bottom
                            height: 1
                            color: Theme.separator
                        }

                        // 标签多、或属性抽屉推开导致工作区变窄时，标签栏可横向拖动。
                        Flickable {
                            id: tabFlick
                            anchors.fill: parent
                            anchors.leftMargin: Theme.spaceSm
                            contentWidth: tabRow.implicitWidth
                            contentHeight: height
                            flickableDirection: Flickable.HorizontalFlick
                            boundsBehavior: Flickable.StopAtBounds
                            clip: true

                            Row {
                                id: tabRow
                                width: implicitWidth
                                height: tabFlick.height
                                spacing: 2

                            Repeater {
                                model: window.chartTabs.length

                                delegate: Item {
                                    id: tabItem
                                    required property int index
                                    readonly property var tabData: window.chartTabs[index]
                                    implicitWidth: tabTitle.implicitWidth + 54
                                    width: implicitWidth
                                    height: tabRow.height

                                    Rectangle {
                                        anchors.fill: parent
                                        anchors.topMargin: 4
                                        anchors.bottomMargin: 4
                                        radius: Theme.radiusSm
                                        color: window.activeTabIndex === tabItem.index ? Theme.bgContent
                                            : (tabHover.containsMouse ? Theme.bgHover : "transparent")
                                        border.width: window.activeTabIndex === tabItem.index ? 1 : 0
                                        border.color: Theme.border
                                    }

                                    MouseArea {
                                        id: tabHover
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: window.activeTabIndex = tabItem.index
                                    }

                                    Text {
                                        id: tabTitle
                                        anchors.left: parent.left
                                        anchors.leftMargin: 10
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: tabItem.tabData.title
                                        font.pixelSize: Theme.fsBody
                                        color: window.activeTabIndex === tabItem.index ? Theme.textPrimary : Theme.textSecondary
                                    }

                                    Item {
                                        width: 22
                                        height: 22
                                        anchors.right: parent.right
                                        anchors.rightMargin: 4
                                        anchors.verticalCenter: parent.verticalCenter
                                        visible: window.chartTabs.length > 1

                                        Canvas {
                                            width: 10
                                            height: 10
                                            anchors.centerIn: parent
                                            onPaint: {
                                                var ctx = getContext("2d");
                                                ctx.reset();
                                                ctx.strokeStyle = Theme.textTertiary;
                                                ctx.lineWidth = 1.2;
                                                ctx.lineCap = "round";
                                                ctx.beginPath();
                                                ctx.moveTo(1, 1);
                                                ctx.lineTo(9, 9);
                                                ctx.moveTo(9, 1);
                                                ctx.lineTo(1, 9);
                                                ctx.stroke();
                                            }
                                        }

                                        MouseArea {
                                            anchors.fill: parent
                                            cursorShape: Qt.PointingHandCursor
                                            onClicked: window.closeChart(tabItem.index)
                                        }
                                    }
                                }
                            }

                                Item {
                                    implicitWidth: 32
                                    width: implicitWidth
                                    height: tabRow.height

                                Canvas {
                                    width: 10
                                    height: 10
                                    anchors.centerIn: parent
                                    onPaint: {
                                        var ctx = getContext("2d");
                                        ctx.reset();
                                        ctx.strokeStyle = Theme.textSecondary;
                                        ctx.lineWidth = 1.3;
                                        ctx.lineCap = "round";
                                        ctx.beginPath();
                                        ctx.moveTo(5, 1);
                                        ctx.lineTo(5, 9);
                                        ctx.moveTo(1, 5);
                                        ctx.lineTo(9, 5);
                                        ctx.stroke();
                                    }
                                }

                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: window.galleryOpen = true
                                }
                                }
                            }
                        }
                    }

                    StackLayout {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        currentIndex: window.activeChartKey === "" ? 9 : window.pageIndexFor(window.activeChartKey)

                        ScatterPage {
                            id: scatterPage
                            backend: backend
                            series: window.series
                            stats: window.stats
                            marked: window.marked
                            showLimits: window.chartSettingFor("scatter", "showLimits", true)
                            showMean: window.chartSettingFor("scatter", "showMean", true)
                            showOutliers: window.chartSettingFor("scatter", "showOutliers", true)
                            showLegend: window.chartSettingFor("scatter", "showLegend", true)
                            pointSize: window.chartSettingFor("scatter", "pointSize", 5)
                            tool: window.chartTool
                            resetToken: window.chartResetToken
                        }

                        SiteChart {
                            backend: backend
                            chartData: window.site
                            showLimits: window.chartSettingFor("site", "showLimits", true)
                            tool: window.chartTool
                            resetToken: window.chartResetToken
                        }

                        SiteBarChart {
                            chartData: window.siteBar
                            showFail: window.chartSettingFor("sitebar", "showFail", true)
                            showMarked: window.chartSettingFor("sitebar", "showMarked", true)
                            tool: window.chartTool
                            resetToken: window.chartResetToken
                        }

                        BoxPlotChart {
                            chartData: window.boxplots
                            groupBy: window.chartSettingFor("box", "boxGroup", "file")
                            showLimits: window.chartSettingFor("box", "showLimits", true)
                            tool: window.chartTool
                            resetToken: window.chartResetToken
                        }

                        HistogramChart {
                            chartData: window.distribution
                            showLimits: window.chartSettingFor("histogram", "showLimits", true)
                            showMean: window.chartSettingFor("histogram", "showMean", true)
                        }

                        YieldChart {
                            chartData: window.yields
                        }

                        ReportTable {
                            kind: "summary"
                            chartData: window.summary
                        }

                        ReportTable {
                            kind: "bins"
                            chartData: window.binStats
                        }

                        ReportTable {
                            kind: "lot"
                            chartData: window.lot
                        }

                        Item {
                            ColumnLayout {
                                anchors.centerIn: parent
                                spacing: Theme.spaceMd

                                Text {
                                    Layout.alignment: Qt.AlignHCenter
                                    text: "还没有打开图表"
                                    font.pixelSize: Theme.fsKpi
                                    color: Theme.textSecondary
                                }

                                Text {
                                    Layout.alignment: Qt.AlignHCenter
                                    text: "从左侧工具轨或菜单打开可视化"
                                    font.pixelSize: Theme.fsBody
                                    color: Theme.textTertiary
                                }

                                AppButton {
                                    Layout.alignment: Qt.AlignHCenter
                                    text: "添加图表"
                                    variant: "primary"
                                    onClicked: window.galleryOpen = true
                                }
                            }
                        }
                    }
                }

            }

            Item {
                id: inspectorHost
                property real drawerWidth: window.inspectorDrawerOpen ? Theme.inspectorWidth : 0
                Layout.preferredWidth: drawerWidth
                Layout.fillHeight: true
                clip: true

                Behavior on drawerWidth {
                    NumberAnimation {
                        duration: 160
                        easing.type: Easing.OutCubic
                    }
                }

                Rectangle {
                    width: Theme.inspectorWidth
                    height: inspectorHost.height
                    anchors.right: parent.right
                    color: Theme.bgContent

                    Rectangle {
                        anchors.left: parent.left
                        anchors.top: parent.top
                        anchors.bottom: parent.bottom
                        width: 1
                        color: Theme.separator
                    }

                    InspectorPanel {
                        anchors.fill: parent
                        backend: backend
                        chartKey: window.activeChartKey
                        chartTitle: window.activeChartTitle
                        capabilities: window.activeCapabilities
                        stats: window.inspectorStats
                        scopes: window.scopes
                        datasets: window.datasets
                        showLimits: window.chartSetting("showLimits", true)
                        showMean: window.chartSetting("showMean", true)
                        showOutliers: window.chartSetting("showOutliers", true)
                        showLegend: window.chartSetting("showLegend", true)
                        showFail: window.chartSetting("showFail", true)
                        showMarked: window.chartSetting("showMarked", true)
                        pointSize: window.chartSetting("pointSize", 5)
                        boxGroup: window.chartSettingFor("box", "boxGroup", "file")
                        onShowLimitsEdited: window.setChartSetting("showLimits", value)
                        onShowMeanEdited: window.setChartSetting("showMean", value)
                        onShowOutliersEdited: window.setChartSetting("showOutliers", value)
                        onShowLegendEdited: window.setChartSetting("showLegend", value)
                        onShowFailEdited: window.setChartSetting("showFail", value)
                        onShowMarkedEdited: window.setChartSetting("showMarked", value)
                        onPointSizeEdited: window.setChartSetting("pointSize", value)
                        onBoxGroupEdited: window.setChartSettingFor("box", "boxGroup", value)
                        onFileScopeModeEdited: function (mode, ids) {
                            backend.setChartScope(window.activeChartKey, mode, ids);
                        }
                        onFileScopeDatasetsEdited: function (ids) {
                            backend.setChartScopeDatasets(window.activeChartKey, ids);
                        }
                        onCloseRequested: window.inspectorDrawerOpen = false
                    }
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: Theme.statusBarHeight
            color: Theme.bgStatus

            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                height: 1
                color: Theme.separator
            }

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: Theme.spaceMd
                anchors.rightMargin: Theme.spaceMd
                spacing: Theme.spaceMd

                Text {
                    Layout.fillWidth: true
                    text: backend.status
                    color: Theme.textSecondary
                    font.pixelSize: Theme.fsSmall
                    elide: Text.ElideRight
                }

                Text {
                    visible: window.incompatibleCount > 0
                    text: window.incompatibleCount + " 个文件测试项不一致，建议剔除后再对比"
                    color: "#B25000"
                    font.pixelSize: Theme.fsSmall
                }

                Rectangle {
                    visible: backend.loading
                    Layout.preferredWidth: 96
                    Layout.preferredHeight: 4
                    radius: 2
                    color: Theme.border
                    Rectangle {
                        width: parent.width * Math.max(0, Math.min(1, backend.loadProgress))
                        height: parent.height
                        radius: 2
                        color: Theme.accent
                    }
                }

                Text {
                    text: "已标记 " + window.formatCount(backend.activeMarkedCount) + " / "
                        + window.formatCount(backend.rowCount) + " 行"
                        + (backend.markedCount > backend.activeMarkedCount
                            ? "（全部文件 " + window.formatCount(backend.markedCount) + "）" : "")
                    color: Theme.textTertiary
                    font.pixelSize: Theme.fsSmall
                }

                Text {
                    text: backend.activeItem > 0 ? ("测试项 " + backend.activeItem) : "未选择测试项"
                    color: Theme.textTertiary
                    font.pixelSize: Theme.fsSmall
                }
            }
        }
    }

    Popup {
        id: gallery
        parent: Overlay.overlay
        anchors.centerIn: parent
        width: 660
        height: Math.min(parent.height - 48, galleryContent.implicitHeight)
        padding: 0
        modal: true
        visible: window.galleryOpen
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        onClosed: window.galleryOpen = false

        background: Rectangle {
            radius: Theme.radiusLg
            color: Theme.bgContent
            border.width: 1
            border.color: Theme.border
        }

        contentItem: ChartGallery {
            id: galleryContent
            charts: window.chartDefs
            openKeys: window.openKeys
            onChosen: function (key) {
                window.openChart(key);
                window.galleryOpen = false;
            }
            onDismissed: window.galleryOpen = false
        }
    }

    DropArea {
        id: windowDrop
        anchors.fill: parent
        z: 500
        onEntered: function (drag) {
            if (drag.hasUrls) {
                window.dragActive = true;
            }
        }
        onExited: window.dragActive = false
        onDropped: function (drop) {
            window.dragActive = false;
            if (!drop.hasUrls) {
                return;
            }
            var urls = [];
            for (var i = 0; i < drop.urls.length; ++i) {
                urls.push(drop.urls[i].toString());
            }
            if (urls.length > 0) {
                window.openPathsText(urls.join("\n"));
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        visible: window.dragActive
        z: 600
        color: "#1A0A7AFF"
        border.width: 2
        border.color: Theme.accent

        Rectangle {
            anchors.centerIn: parent
            width: dragHint.implicitWidth + 64
            height: dragHint.implicitHeight + 48
            radius: Theme.radiusLg
            color: Theme.bgContent
            border.width: 1
            border.color: Theme.border

            Column {
                id: dragHint
                anchors.centerIn: parent
                spacing: Theme.spaceSm

                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: "释放以导入报告"
                    font.pixelSize: Theme.fsKpi
                    font.bold: true
                    color: Theme.textPrimary
                }

                Text {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: "支持 CSV / TXT / ZIP / 7z，可一次拖入多个文件"
                    font.pixelSize: Theme.fsBody
                    color: Theme.textSecondary
                }
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        visible: backend.loading
        z: 700
        color: "#66000000"

        MouseArea {
            anchors.fill: parent
        }

        Rectangle {
            anchors.centerIn: parent
            width: 420
            height: loadingContent.implicitHeight + 48
            radius: Theme.radiusLg
            color: Theme.bgContent
            border.width: 1
            border.color: Theme.border

            ColumnLayout {
                id: loadingContent
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                anchors.margins: Theme.spaceLg
                spacing: Theme.spaceSm

                RowLayout {
                    Layout.fillWidth: true

                    Text {
                        Layout.fillWidth: true
                        text: "正在导入报告"
                        font.pixelSize: Theme.fsKpi
                        font.bold: true
                        color: Theme.textPrimary
                    }

                    Text {
                        text: Math.round(Math.max(0, Math.min(1, backend.loadProgress)) * 100) + "%"
                        font.pixelSize: Theme.fsLabel
                        color: Theme.textSecondary
                    }
                }

                Text {
                    Layout.fillWidth: true
                    text: backend.status
                    font.pixelSize: Theme.fsBody
                    color: Theme.textSecondary
                    elide: Text.ElideMiddle
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 6
                    radius: 3
                    color: Theme.border

                    Rectangle {
                        width: parent.width * Math.max(0, Math.min(1, backend.loadProgress))
                        height: parent.height
                        radius: 3
                        color: Theme.accent
                    }
                }

                Text {
                    Layout.fillWidth: true
                    text: "导入期间界面会保持响应，请稍候…"
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textTertiary
                }
            }
        }
    }

    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 40
        width: Math.min(window.width - 64, toastLabel.implicitWidth + 40)
        height: 38
        radius: Theme.radiusLg
        color: "#E61D1D1F"
        visible: window.toastVisible
        z: 800

        Text {
            id: toastLabel
            anchors.centerIn: parent
            width: Math.min(implicitWidth, window.width - 104)
            text: window.toastText
            color: "#FFFFFF"
            font.pixelSize: Theme.fsBody
            elide: Text.ElideMiddle
        }
    }
}
