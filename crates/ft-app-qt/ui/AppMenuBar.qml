import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Basic

// 顶栏菜单：只挂已实现的动作，未实现项统一 enabled: false。
// 可勾选项在触发后需要恢复绑定，否则控件内部的 checked 赋值会切断 QML 绑定。
MenuBar {
    id: bar
    required property var backend
    property var charts: []
    property string activeChart: ""
    property bool dataDrawerOpen: false
    property bool inspectorDrawerOpen: false
    property bool limitsAvailable: true
    property bool meanAvailable: true
    property bool showLimits: true
    property bool showMean: true

    signal openRequested()
    signal closeAllDatasetsRequested()
    signal aboutRequested()
    signal settingsRequested()
    signal checkUpdatesRequested()
    signal chartSelected(string chart)
    signal dataDrawerToggled(bool open)
    signal inspectorDrawerToggled(bool open)
    signal showLimitsEdited(bool value)
    signal showMeanEdited(bool value)

    function rebind(item, read) {
        item.checked = Qt.binding(read);
    }

    implicitHeight: Theme.topBarHeight
    font.pixelSize: Theme.fsLabel
    background: Rectangle {
        color: "transparent"
    }

    delegate: MenuBarItem {
        id: barItem
        implicitHeight: Theme.topBarHeight
        leftPadding: Theme.spaceSm
        rightPadding: Theme.spaceSm

        contentItem: Text {
            text: barItem.text
            font: barItem.font
            color: barItem.highlighted ? Theme.textPrimary : Theme.textSecondary
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            renderType: Text.NativeRendering
        }

        background: Rectangle {
            anchors.fill: parent
            anchors.topMargin: 8
            anchors.bottomMargin: 8
            radius: Theme.radiusSm
            color: barItem.highlighted ? Theme.bgPressed : "transparent"
        }
    }

    AppMenu {
        title: "File"

        AppMenuItem {
            text: I18n.t("打开报告…", "Open Report…")
            onTriggered: bar.openRequested()
        }
        MenuSeparator {
            contentItem: Rectangle {
                implicitHeight: 1
                color: Theme.separator
            }
        }
        AppMenuItem {
            text: I18n.t("关闭数据集", "Close All Datasets")
            enabled: bar.backend.rowCount > 0
            onTriggered: bar.closeAllDatasetsRequested()
        }
        MenuSeparator {
            contentItem: Rectangle {
                implicitHeight: 1
                color: Theme.separator
            }
        }
        AppMenuItem {
            text: I18n.t("退出", "Quit")
            onTriggered: Qt.quit()
        }
    }

    AppMenu {
        title: "Edit"

        AppMenuItem {
            text: I18n.t("撤销", "Undo")
            enabled: false
        }
        AppMenuItem {
            text: I18n.t("重做", "Redo")
            enabled: false
        }
        MenuSeparator {
            contentItem: Rectangle {
                implicitHeight: 1
                color: Theme.separator
            }
        }
        AppMenuItem {
            text: I18n.t("复制", "Copy")
            enabled: false
        }
        MenuSeparator {
            contentItem: Rectangle {
                implicitHeight: 1
                color: Theme.separator
            }
        }
        AppMenuItem {
            text: I18n.t("清除标记", "Clear Marks")
            enabled: bar.backend.markedCount > 0
            onTriggered: bar.backend.clearSelection()
        }
    }

    AppMenu {
        title: "Data"

        AppMenu {
            title: I18n.t("过滤", "Filter")
            Repeater {
                model: [
                    { key: "all", label: I18n.t("全部", "All") },
                    { key: "pass", label: I18n.t("仅 Pass", "Pass Only") },
                    { key: "fail", label: I18n.t("仅 Fail", "Fail Only") },
                    { key: "first_fail", label: I18n.t("首 Fail", "First Fail") }
                ]
                AppMenuItem {
                    required property var modelData
                    text: modelData.label
                    checkable: true
                    checked: bar.backend.filterName === modelData.key
                    onTriggered: {
                        bar.backend.setFilter(modelData.key);
                        bar.rebind(this, function () {
                            return bar.backend.filterName === modelData.key;
                        });
                    }
                }
            }
        }

        AppMenu {
            title: I18n.t("分组", "Group By")
            Repeater {
                model: [
                    { key: "filename", label: I18n.t("Filename", "Filename") },
                    { key: "lot", label: I18n.t("Lot No", "Lot No") },
                    { key: "site", label: I18n.t("Site", "Site") },
                    { key: "tester", label: I18n.t("Tester", "Tester") }
                ]
                AppMenuItem {
                    required property var modelData
                    text: modelData.label
                    checkable: true
                    checked: bar.backend.groupByName === modelData.key
                    onTriggered: {
                        bar.backend.setGroupBy(modelData.key);
                        bar.rebind(this, function () {
                            return bar.backend.groupByName === modelData.key;
                        });
                    }
                }
            }
        }

        MenuSeparator {
            contentItem: Rectangle {
                implicitHeight: 1
                color: Theme.separator
            }
        }
        AppMenuItem {
            text: I18n.t("重新载入", "Reload")
            enabled: false
        }
    }

    AppMenu {
        title: "Visualization"

        Repeater {
            model: bar.charts
            AppMenuItem {
                required property var modelData
                text: modelData.title
                enabled: modelData.ready
                checkable: true
                checked: bar.activeChart === modelData.key
                onTriggered: {
                    bar.chartSelected(modelData.key);
                    bar.rebind(this, function () {
                        return bar.activeChart === modelData.key;
                    });
                }
            }
        }

        MenuSeparator {
            contentItem: Rectangle {
                implicitHeight: 1
                color: Theme.separator
            }
        }
        AppMenuItem {
            text: I18n.t("添加图表…", "Add Chart…")
            onTriggered: bar.chartSelected("gallery")
        }
    }

    AppMenu {
        title: "View"

        AppMenuItem {
            text: I18n.t("数据面板", "Data Panel")
            checkable: true
            checked: bar.dataDrawerOpen
            onTriggered: {
                bar.dataDrawerToggled(!bar.dataDrawerOpen);
                bar.rebind(this, function () {
                    return bar.dataDrawerOpen;
                });
            }
        }
        AppMenuItem {
            text: I18n.t("属性面板", "Inspector Panel")
            checkable: true
            checked: bar.inspectorDrawerOpen
            onTriggered: {
                bar.inspectorDrawerToggled(!bar.inspectorDrawerOpen);
                bar.rebind(this, function () {
                    return bar.inspectorDrawerOpen;
                });
            }
        }
        MenuSeparator {
            visible: bar.limitsAvailable || bar.meanAvailable
            contentItem: Rectangle {
                implicitHeight: 1
                color: Theme.separator
            }
        }
        AppMenuItem {
            text: I18n.t("显示规格线", "Show Spec Limits")
            visible: bar.limitsAvailable
            checkable: true
            checked: bar.showLimits
            onTriggered: {
                bar.showLimitsEdited(!bar.showLimits);
                bar.rebind(this, function () {
                    return bar.showLimits;
                });
            }
        }
        AppMenuItem {
            text: I18n.t("显示均值线", "Show Mean Line")
            visible: bar.meanAvailable
            checkable: true
            checked: bar.showMean
            onTriggered: {
                bar.showMeanEdited(!bar.showMean);
                bar.rebind(this, function () {
                    return bar.showMean;
                });
            }
        }
    }

    AppMenu {
        title: "Tools"

        AppMenuItem {
            text: I18n.t("脚本控制台", "Script Console")
            enabled: false
        }
        AppMenuItem {
            text: I18n.t("设置…", "Settings…")
            onTriggered: bar.settingsRequested()
        }
    }

    AppMenu {
        title: "Help"

        AppMenuItem {
            text: I18n.t("检查更新…", "Check for Updates…")
            onTriggered: bar.checkUpdatesRequested()
        }
        AppMenuItem {
            text: I18n.t("关于 Obsidian", "About Obsidian")
            onTriggered: bar.aboutRequested()
        }
    }
}
