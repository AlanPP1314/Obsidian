pragma Singleton
import QtQuick

// 轻量国际化：当前覆盖设置、更新、菜单与主窗口壳层文案，
// 图表与数据面板内部标签保持中文，后续可逐步补充。
QtObject {
    id: i18n

    property string language: "zh-CN"

    function setLanguage(value) {
        i18n.language = value === "en-US" ? "en-US" : "zh-CN";
    }

    function isEnglish() {
        return i18n.language === "en-US";
    }

    function t(zh, en) {
        return i18n.isEnglish() ? en : zh;
    }
}
