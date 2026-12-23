import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// 属性抽屉内容：图表显示项、数据过滤、标记与统计。
Rectangle {
    id: panel
    required property var backend
    required property var stats
    required property string chartKey
    required property string chartTitle
    required property var capabilities
    required property bool showLimits
    required property bool showMean
    required property bool showOutliers
    required property bool showLegend
    required property bool showFail
    required property bool showMarked
    required property int pointSize
    required property string boxGroup
    property var scopes: ({})
    property var datasets: []

    signal showLimitsEdited(bool value)
    signal showMeanEdited(bool value)
    signal showOutliersEdited(bool value)
    signal showLegendEdited(bool value)
    signal showFailEdited(bool value)
    signal showMarkedEdited(bool value)
    signal pointSizeEdited(int value)
    signal boxGroupEdited(string value)
    signal fileScopeModeEdited(string mode, string ids)
    signal fileScopeDatasetsEdited(string ids)
    signal closeRequested()

    property string query: ""

    readonly property var chartLabels: {
        var labels = [];
        if (panel.can("pointSize")) {
            labels.push("点大小");
        }
        if (panel.can("limits")) {
            labels.push("显示规格线");
        }
        if (panel.can("mean")) {
            labels.push("显示均值线");
        }
        if (panel.can("outliers")) {
            labels.push("显示异常值");
        }
        if (panel.can("legend")) {
            labels.push("显示图例");
        }
        if (panel.can("fail")) {
            labels.push("显示 Fail");
        }
        if (panel.can("marked")) {
            labels.push("显示标记");
        }
        if (panel.can("boxGroup")) {
            labels.push("箱线分组");
        }
        if (labels.length > 0) {
            labels.unshift("图表");
        }
        return labels;
    }

    readonly property var dataLabels: {
        var labels = [];
        if (panel.can("filter")) {
            labels.push("过滤");
        }
        if (panel.can("group")) {
            labels.push("分组");
        }
        if (panel.can("fileScope")) {
            labels.push("文件范围");
        }
        if (labels.length > 0) {
            labels.unshift("数据");
        }
        return labels;
    }

    readonly property var markLabels: {
        return panel.can("mark") ? ["标记", "已标记", "清除标记"] : [];
    }

    readonly property var statsLabels: {
        return panel.can("stats") ? ["统计", "均值", "标准差", "样本数"] : [];
    }

    readonly property bool hasAnyControl: {
        return panel.can("pointSize")
            || panel.can("limits")
            || panel.can("mean")
            || panel.can("outliers")
            || panel.can("legend")
            || panel.can("fail")
            || panel.can("marked")
            || panel.can("boxGroup")
            || panel.can("filter")
            || panel.can("group")
            || panel.can("fileScope")
            || panel.can("mark")
            || panel.can("stats");
    }

    readonly property bool hasVisibleGroups: {
        return panel.groupVisible(panel.chartLabels)
            || panel.groupVisible(panel.dataLabels)
            || panel.groupVisible(panel.markLabels)
            || panel.groupVisible(panel.statsLabels);
    }

    function can(name) {
        return panel.capabilities !== undefined
            && panel.capabilities !== null
            && panel.capabilities[name] === true;
    }

    function matches(label) {
        if (query.length === 0) {
            return true;
        }
        return label.toLowerCase().indexOf(query.toLowerCase()) >= 0;
    }

    function groupVisible(labels) {
        for (var i = 0; i < labels.length; ++i) {
            if (matches(labels[i])) {
                return true;
            }
        }
        return false;
    }

    function statText(value, digits) {
        if (value === null || value === undefined) {
            return "—";
        }
        return Number(value).toFixed(digits);
    }

    function scopeEntry() {
        var charts = panel.scopes && panel.scopes.charts ? panel.scopes.charts : {};
        return charts[panel.chartKey] || { mode: "global", datasets: [], effective: [] };
    }

    function scopeModeIndex() {
        var mode = panel.scopeEntry().mode || "global";
        return mode === "current" ? 1 : (mode === "custom" ? 2 : 0);
    }

    function scopeEffectiveIds() {
        return panel.scopeEntry().effective || [];
    }

    function scopeHas(id) {
        return panel.scopeEffectiveIds().indexOf(id) >= 0;
    }

    function toggleCustomScope(id, checked) {
        var effective = panel.scopeEffectiveIds();
        var ids = [];
        for (var i = 0; i < panel.datasets.length; ++i) {
            var dsId = panel.datasets[i].id;
            var include = dsId === id ? checked : effective.indexOf(dsId) >= 0;
            if (include) {
                ids.push(dsId);
            }
        }
        panel.fileScopeDatasetsEdited(ids.join(","));
    }

    onChartKeyChanged: {
        panel.query = "";
        if (searchField) {
            searchField.text = "";
        }
    }

    color: "transparent"

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Item {
            Layout.fillWidth: true
            Layout.preferredHeight: 40

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: Theme.spaceMd
                anchors.rightMargin: Theme.spaceSm
                spacing: Theme.spaceXs

                Text {
                    Layout.fillWidth: true
                    text: panel.chartTitle.length > 0 ? ("属性 · " + panel.chartTitle) : "属性"
                    font.pixelSize: Theme.fsLabel
                    font.bold: true
                    color: Theme.textPrimary
                    elide: Text.ElideRight
                }

                AppButton {
                    implicitWidth: 32
                    implicitHeight: 32
                    leftPadding: 0
                    rightPadding: 0
                    text: "✕"
                    variant: "ghost"
                    onClicked: panel.closeRequested()
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Theme.separator
        }

        AppTextField {
            id: searchField
            Layout.fillWidth: true
            Layout.leftMargin: Theme.spaceMd
            Layout.rightMargin: Theme.spaceMd
            Layout.topMargin: Theme.spaceSm
            Layout.bottomMargin: Theme.spaceSm
            placeholderText: "搜索属性"
            onTextChanged: panel.query = text
        }

        ScrollView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            contentWidth: availableWidth

            ColumnLayout {
                width: panel.width
                spacing: 0

                Rectangle {
                    Layout.fillWidth: true
                    visible: panel.groupVisible(panel.chartLabels)
                    color: "transparent"
                    implicitHeight: chartGroup.implicitHeight + Theme.spaceMd * 2

                    ColumnLayout {
                        id: chartGroup
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        anchors.margins: Theme.spaceMd
                        spacing: Theme.spaceSm

                        Text {
                            text: "图表"
                            font.pixelSize: Theme.fsSmall
                            color: Theme.textTertiary
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.can("pointSize") && panel.matches("点大小")
                            Text {
                                Layout.fillWidth: true
                                text: "点大小"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                            AppSlider {
                                Layout.preferredWidth: 132
                                from: 1
                                to: 6
                                stepSize: 1
                                value: panel.pointSize
                                onMoved: panel.pointSizeEdited(Math.round(value))
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.can("limits") && panel.matches("显示规格线")
                            Text {
                                Layout.fillWidth: true
                                text: "显示规格线"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                            AppSwitch {
                                checked: panel.showLimits
                                onToggled: panel.showLimitsEdited(checked)
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.can("mean") && panel.matches("显示均值线")
                            Text {
                                Layout.fillWidth: true
                                text: "显示均值线"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                            AppSwitch {
                                checked: panel.showMean
                                onToggled: panel.showMeanEdited(checked)
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.can("outliers") && panel.matches("显示异常值")
                            Text {
                                Layout.fillWidth: true
                                text: "显示异常值"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                            AppSwitch {
                                checked: panel.showOutliers
                                onToggled: panel.showOutliersEdited(checked)
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.can("legend") && panel.matches("显示图例")
                            Text {
                                Layout.fillWidth: true
                                text: "显示图例"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                            AppSwitch {
                                checked: panel.showLegend
                                onToggled: panel.showLegendEdited(checked)
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.can("fail") && panel.matches("显示 Fail")
                            Text {
                                Layout.fillWidth: true
                                text: "显示 Fail"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                            AppSwitch {
                                checked: panel.showFail
                                onToggled: panel.showFailEdited(checked)
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.can("marked") && panel.matches("显示标记")
                            Text {
                                Layout.fillWidth: true
                                text: "显示标记"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                            AppSwitch {
                                checked: panel.showMarked
                                onToggled: panel.showMarkedEdited(checked)
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.can("boxGroup") && panel.matches("箱线分组")
                            Text {
                                Layout.fillWidth: true
                                text: "箱线分组"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                            AppComboBox {
                                Layout.preferredWidth: 132
                                model: ["按文件", "按 Site"]
                                currentIndex: panel.boxGroup === "site" ? 1 : 0
                                onActivated: panel.boxGroupEdited(currentIndex === 1 ? "site" : "file")
                            }
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 1
                    color: Theme.separator
                    visible: panel.groupVisible(panel.chartLabels)
                        && panel.groupVisible(panel.dataLabels)
                }

                Rectangle {
                    Layout.fillWidth: true
                    visible: panel.groupVisible(panel.dataLabels)
                    color: "transparent"
                    implicitHeight: dataGroup.implicitHeight + Theme.spaceMd * 2

                    ColumnLayout {
                        id: dataGroup
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        anchors.margins: Theme.spaceMd
                        spacing: Theme.spaceSm

                        Text {
                            text: "数据"
                            font.pixelSize: Theme.fsSmall
                            color: Theme.textTertiary
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.can("filter") && panel.matches("过滤")
                            Text {
                                Layout.fillWidth: true
                                text: "过滤"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                            AppComboBox {
                                Layout.preferredWidth: 132
                                enabled: !panel.backend.loading
                                model: ["全部", "仅 Pass", "仅 Fail", "首 Fail"]
                                currentIndex: Math.max(0, ["all", "pass", "fail", "first_fail"].indexOf(panel.backend.filterName))
                                onActivated: panel.backend.setFilter(["all", "pass", "fail", "first_fail"][currentIndex])
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.can("group") && panel.matches("分组")
                            Text {
                                Layout.fillWidth: true
                                text: "分组"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                            AppComboBox {
                                Layout.preferredWidth: 132
                                enabled: !panel.backend.loading
                                model: ["Filename", "Lot No", "Site", "Tester"]
                                currentIndex: Math.max(0, ["filename", "lot", "site", "tester"].indexOf(panel.backend.groupByName))
                                onActivated: panel.backend.setGroupBy(["filename", "lot", "site", "tester"][currentIndex])
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.can("fileScope") && panel.matches("文件范围")
                            Text {
                                Layout.fillWidth: true
                                text: "文件范围"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                            Text {
                                text: panel.scopeEffectiveIds().length + " 个文件"
                                font.pixelSize: Theme.fsSmall
                                color: Theme.textTertiary
                            }
                            AppComboBox {
                                objectName: "fileScopeModeCombo"
                                Layout.preferredWidth: 110
                                enabled: !panel.backend.loading
                                model: ["跟随全局", "仅当前文件", "自定义"]
                                currentIndex: panel.scopeModeIndex()
                                onActivated: function (index) {
                                    var mode = ["global", "current", "custom"][index];
                                    var ids = mode === "custom"
                                        ? panel.scopeEffectiveIds().join(",") : "";
                                    panel.fileScopeModeEdited(mode, ids);
                                }
                            }
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            visible: panel.can("fileScope")
                                && panel.matches("文件范围")
                                && panel.scopeEntry().mode === "custom"
                            spacing: Theme.spaceXs

                            Repeater {
                                model: panel.datasets
                                delegate: RowLayout {
                                    Layout.fillWidth: true
                                    spacing: Theme.spaceSm

                                    AppCheckbox {
                                        objectName: "fileScopeCheckbox"
                                        checked: panel.scopeHas(modelData.id)
                                        enabled: !panel.backend.loading
                                        onToggled: function (checked) {
                                            panel.toggleCustomScope(modelData.id, checked);
                                        }
                                    }

                                    Text {
                                        Layout.fillWidth: true
                                        text: modelData.name
                                        font.pixelSize: Theme.fsLabel
                                        color: Theme.textPrimary
                                        elide: Text.ElideMiddle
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
                    visible: panel.groupVisible(panel.dataLabels)
                        && panel.groupVisible(panel.markLabels)
                }

                Rectangle {
                    Layout.fillWidth: true
                    visible: panel.groupVisible(panel.markLabels)
                    color: "transparent"
                    implicitHeight: markGroup.implicitHeight + Theme.spaceMd * 2

                    ColumnLayout {
                        id: markGroup
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        anchors.margins: Theme.spaceMd
                        spacing: Theme.spaceSm

                        Text {
                            text: "标记"
                            font.pixelSize: Theme.fsSmall
                            color: Theme.textTertiary
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.matches("已标记")
                            Text {
                                Layout.fillWidth: true
                                text: "已标记"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                            Text {
                                text: panel.backend.markedCount + " 行"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textSecondary
                            }
                        }

                        AppButton {
                            visible: panel.matches("清除标记")
                            text: "清除标记"
                            enabled: panel.backend.markedCount > 0
                            onClicked: panel.backend.clearSelection()
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 1
                    color: Theme.separator
                    visible: panel.groupVisible(panel.markLabels)
                        && panel.groupVisible(panel.statsLabels)
                }

                Rectangle {
                    Layout.fillWidth: true
                    visible: panel.groupVisible(panel.statsLabels)
                    color: "transparent"
                    implicitHeight: statsGroup.implicitHeight + Theme.spaceMd * 2

                    ColumnLayout {
                        id: statsGroup
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        anchors.margins: Theme.spaceMd
                        spacing: Theme.spaceXs

                        Text {
                            text: "统计"
                            font.pixelSize: Theme.fsSmall
                            color: Theme.textTertiary
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.matches("均值")
                            Text {
                                Layout.fillWidth: true
                                text: "均值"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textSecondary
                            }
                            Text {
                                text: panel.statText(panel.stats.mean, 4)
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.matches("标准差")
                            Text {
                                Layout.fillWidth: true
                                text: "标准差"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textSecondary
                            }
                            Text {
                                text: panel.statText(panel.stats.std, 4)
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            visible: panel.matches("样本数")
                            Text {
                                Layout.fillWidth: true
                                text: "样本数"
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textSecondary
                            }
                            Text {
                                text: panel.stats.count === undefined ? "—" : panel.stats.count
                                font.pixelSize: Theme.fsLabel
                                color: Theme.textPrimary
                            }
                        }
                    }
                }

                Text {
                    Layout.fillWidth: true
                    Layout.topMargin: Theme.spaceLg
                    Layout.leftMargin: Theme.spaceMd
                    Layout.rightMargin: Theme.spaceMd
                    visible: !panel.hasAnyControl
                    text: "此页面暂无可调属性"
                    font.pixelSize: Theme.fsBody
                    color: Theme.textTertiary
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.WordWrap
                }

                Text {
                    Layout.fillWidth: true
                    Layout.topMargin: Theme.spaceLg
                    Layout.leftMargin: Theme.spaceMd
                    Layout.rightMargin: Theme.spaceMd
                    visible: panel.hasAnyControl && !panel.hasVisibleGroups
                    text: "没有匹配的属性"
                    font.pixelSize: Theme.fsBody
                    color: Theme.textTertiary
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.WordWrap
                }
            }
        }
    }
}
