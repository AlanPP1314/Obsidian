import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// 汇总类视图：文件汇总 / Bin 统计 / Lot Summary。
Item {
    id: page
    required property string kind
    required property var chartData

    readonly property var summaryColumns: [
        { title: "文件", key: "file", width: 236 },
        { title: "设备", key: "device", width: 132 },
        { title: "Lot", key: "lot", width: 112 },
        { title: "日期", key: "date", width: 148 },
        { title: "总数", key: "total", width: 76, format: "int", align: "right" },
        { title: "Pass", key: "pass", width: 76, format: "int", align: "right" },
        { title: "良率", key: "yield", width: 84, format: "pct", align: "right" },
        { title: "测试项", key: "items", width: 76, format: "int", align: "right" }
    ]

    readonly property var binColumns: [
        { title: "文件", key: "file", width: 280 },
        { title: "Hard Bin", key: "hard", width: 300 },
        { title: "Soft Bin", key: "soft", width: 300 },
        { title: "总数", key: "total", width: 90, format: "int", align: "right" }
    ]

    readonly property var lotColumns: [
        { title: "文件", key: "file", width: 200 },
        { title: "Lot", key: "lot", width: 100 },
        { title: "设备", key: "device", width: 100 },
        { title: "日期", key: "date", width: 118 },
        { title: "总数", key: "total", width: 76, format: "int", align: "right" },
        { title: "Pass", key: "pass", width: 76, format: "int", align: "right" },
        { title: "Fail", key: "fail", width: 76, format: "int", align: "right" },
        { title: "良率", key: "yield", width: 84, format: "pct", align: "right" }
    ]

    readonly property var columns: kind === "summary" ? summaryColumns
        : (kind === "bins" ? binColumns : lotColumns)

    readonly property var rows: kind === "lot" ? (chartData.rows || []) : (chartData || [])

    readonly property string heading: kind === "summary" ? "文件汇总"
        : (kind === "bins" ? "Bin 统计" : "Lot Summary")

    readonly property string note: {
        if (kind === "lot") {
            return "按 " + (chartData.groupBy || "Filename") + " 分组 · " + rows.length + " 组";
        }
        if (kind === "bins") {
            return rows.length + " 个文件";
        }
        return rows.length + " 个文件";
    }

    function detailHeight(row) {
        if (page.kind !== "lot" || !row) {
            return 0;
        }
        var hard = row.hardBins || [];
        var soft = row.softBins || [];
        return 44 + Math.max(hard.length, soft.length) * 22;
    }

    Component {
        id: lotDetail

        Item {
            id: lotDetailRoot
            property var rowData
            property int rowIndex: -1

            readonly property var hardEntries: (lotDetailRoot.rowData
                && lotDetailRoot.rowData.hardBins) || []
            readonly property var softEntries: (lotDetailRoot.rowData
                && lotDetailRoot.rowData.softBins) || []

            Rectangle {
                anchors.fill: parent
                color: Theme.bgStatus
            }

            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                height: 1
                color: Theme.separator
            }

            Row {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                anchors.leftMargin: Theme.spaceMd
                anchors.rightMargin: Theme.spaceMd
                anchors.topMargin: 6
                spacing: 24

                Column {
                    id: hardDetail
                    objectName: "hardBinDetail"
                    width: Math.max(0, (lotDetailRoot.width - 24) / 2)
                    spacing: 0

                    Text {
                        text: "Hard Bin"
                        height: 16
                        verticalAlignment: Text.AlignVCenter
                        font.pixelSize: Theme.fsSmall
                        font.bold: true
                        color: Theme.textSecondary
                    }

                    Row {
                        visible: lotDetailRoot.hardEntries.length > 0
                        height: 14
                        width: hardDetail.width

                        Text {
                            width: 64
                            height: 14
                            text: "Bin"
                            font.pixelSize: Theme.fsMicro
                            color: Theme.textTertiary
                            verticalAlignment: Text.AlignVCenter
                        }
                        Text {
                            width: Math.max(48, hardDetail.width - 64 - 84)
                            height: 14
                            text: "数量"
                            horizontalAlignment: Text.AlignRight
                            font.pixelSize: Theme.fsMicro
                            color: Theme.textTertiary
                            verticalAlignment: Text.AlignVCenter
                        }
                        Text {
                            width: 84
                            height: 14
                            text: "占比"
                            horizontalAlignment: Text.AlignRight
                            font.pixelSize: Theme.fsMicro
                            color: Theme.textTertiary
                            verticalAlignment: Text.AlignVCenter
                        }
                    }

                    Repeater {
                        model: lotDetailRoot.hardEntries

                        delegate: Row {
                            required property var modelData
                            width: hardDetail.width
                            height: 20

                            Text {
                                width: 64
                                height: 20
                                text: String(modelData.bin)
                                font.pixelSize: Theme.fsSmall
                                color: Theme.textSecondary
                                verticalAlignment: Text.AlignVCenter
                            }
                            Text {
                                width: Math.max(48, hardDetail.width - 64 - 84)
                                height: 20
                                text: String(modelData.count)
                                horizontalAlignment: Text.AlignRight
                                font.pixelSize: Theme.fsSmall
                                color: Theme.textPrimary
                                verticalAlignment: Text.AlignVCenter
                            }
                            Text {
                                width: 84
                                height: 20
                                text: Number(modelData.share).toFixed(2) + "%"
                                horizontalAlignment: Text.AlignRight
                                font.pixelSize: Theme.fsSmall
                                color: Theme.textSecondary
                                verticalAlignment: Text.AlignVCenter
                            }
                        }
                    }

                    Text {
                        visible: lotDetailRoot.hardEntries.length === 0
                        height: 16
                        text: "无数据"
                        font.pixelSize: Theme.fsSmall
                        color: Theme.textTertiary
                        verticalAlignment: Text.AlignVCenter
                    }
                }

                Column {
                    id: softDetail
                    objectName: "softBinDetail"
                    width: Math.max(0, (lotDetailRoot.width - 24) / 2)
                    spacing: 0

                    Text {
                        text: "Soft Bin"
                        height: 16
                        verticalAlignment: Text.AlignVCenter
                        font.pixelSize: Theme.fsSmall
                        font.bold: true
                        color: Theme.textSecondary
                    }

                    Row {
                        visible: lotDetailRoot.softEntries.length > 0
                        height: 14
                        width: softDetail.width

                        Text {
                            width: 64
                            height: 14
                            text: "Bin"
                            font.pixelSize: Theme.fsMicro
                            color: Theme.textTertiary
                            verticalAlignment: Text.AlignVCenter
                        }
                        Text {
                            width: Math.max(48, softDetail.width - 64 - 84)
                            height: 14
                            text: "数量"
                            horizontalAlignment: Text.AlignRight
                            font.pixelSize: Theme.fsMicro
                            color: Theme.textTertiary
                            verticalAlignment: Text.AlignVCenter
                        }
                        Text {
                            width: 84
                            height: 14
                            text: "占比"
                            horizontalAlignment: Text.AlignRight
                            font.pixelSize: Theme.fsMicro
                            color: Theme.textTertiary
                            verticalAlignment: Text.AlignVCenter
                        }
                    }

                    Repeater {
                        model: lotDetailRoot.softEntries

                        delegate: Row {
                            required property var modelData
                            width: softDetail.width
                            height: 20

                            Text {
                                width: 64
                                height: 20
                                text: String(modelData.bin)
                                font.pixelSize: Theme.fsSmall
                                color: Theme.textSecondary
                                verticalAlignment: Text.AlignVCenter
                            }
                            Text {
                                width: Math.max(48, softDetail.width - 64 - 84)
                                height: 20
                                text: String(modelData.count)
                                horizontalAlignment: Text.AlignRight
                                font.pixelSize: Theme.fsSmall
                                color: Theme.textPrimary
                                verticalAlignment: Text.AlignVCenter
                            }
                            Text {
                                width: 84
                                height: 20
                                text: Number(modelData.share).toFixed(2) + "%"
                                horizontalAlignment: Text.AlignRight
                                font.pixelSize: Theme.fsSmall
                                color: Theme.textSecondary
                                verticalAlignment: Text.AlignVCenter
                            }
                        }
                    }

                    Text {
                        visible: lotDetailRoot.softEntries.length === 0
                        height: 16
                        text: "无数据"
                        font.pixelSize: Theme.fsSmall
                        color: Theme.textTertiary
                        verticalAlignment: Text.AlignVCenter
                    }
                }
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: Theme.topBarHeight
            color: Theme.bgContent

            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                height: 1
                color: Theme.separator
            }

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: Theme.spaceLg
                anchors.rightMargin: Theme.spaceLg
                spacing: Theme.spaceSm

                Text {
                    text: page.heading
                    font.pixelSize: Theme.fsLabel
                    font.bold: true
                    color: Theme.textPrimary
                }

                Text {
                    Layout.fillWidth: true
                    text: page.note
                    font.pixelSize: Theme.fsSmall
                    color: Theme.textTertiary
                    elide: Text.ElideRight
                }
            }
        }

        DataTable {
            objectName: "reportDataTable"
            Layout.fillWidth: true
            Layout.fillHeight: true
            columns: page.columns
            rows: page.rows
            detailComponent: page.kind === "lot" ? lotDetail : null
            detailHeight: function (row) { return page.detailHeight(row); }
        }
    }
}
