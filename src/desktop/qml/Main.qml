import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ApplicationWindow {
    id: window
    visible: true
    title: "Chercio"
    width: 1040
    height: 680
    minimumWidth: 420
    minimumHeight: 520
    color: "#111820"
    font.family: window.aradFamily.length ? window.aradFamily : Qt.application.font.family
    font.pixelSize: 15

    palette.windowText: "#eff5f9"
    palette.text: "#eff5f9"
    palette.buttonText: "#eff5f9"
    palette.window: "#111820"
    palette.button: "#273746"
    palette.base: "#18232d"
    palette.alternateBase: "#202c38"
    palette.highlight: "#63dfc7"
    palette.highlightedText: "#111820"

    required property var draftController
    required property string aradFamily
    property bool persian: false
    readonly property bool compact: width < 760
    property int expandedCard: 0
    property string statusMessage: ""
    function tx(en, fa) { return persian ? fa : en }
    function inkAlignment() { return persian ? Text.AlignRight : Text.AlignLeft }
    function toggleLocale() { persian = !persian; statusMessage = "" }
    function resetDetails() { expandedCard = 0; statusMessage = "" }

    Shortcut { sequence: "Ctrl+Shift+L"; onActivated: window.toggleLocale() }

    component ActionButton: Button {
        id: action
        hoverEnabled: true
        padding: 8
        background: Rectangle {
            implicitHeight: 35
            implicitWidth: 82
            radius: 6
            color: action.down ? "#304555" : (action.hovered ? "#283c4b" : "#20303e")
            border.color: action.activeFocus ? "#83efd8" : "#405565"
        }
    }

    header: ToolBar {
        implicitHeight: 54
        background: Rectangle { color: "#18232d" }
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 16
            anchors.rightMargin: 16
            Label {
                text: "CHERCIO"
                color: "#83efd8"
                font.pixelSize: 22
                font.bold: true
            }
            Item { Layout.fillWidth: true }
            ActionButton {
                text: window.compact ? window.tx("Full view", "نمای کامل") : window.tx("Compact view", "نمای فشرده")
                onClicked: window.width = window.compact ? 1040 : 460
            }
            ActionButton {
                text: window.persian ? "English" : "فارسی"
                Accessible.name: window.tx("Switch to Persian", "تغییر زبان به انگلیسی")
                onClicked: window.toggleLocale()
            }
        }
    }

    component TeamPanel: Frame {
        id: panel
        required property bool blue
        Layout.fillWidth: true
        padding: 9
        background: Rectangle { color: "#18232d"; radius: 10; border.color: "#344758" }
        contentItem: ColumnLayout {
            spacing: 7
            Label {
                Layout.fillWidth: true
                text: panel.blue ? window.tx("Blue team", "تیم آبی") : window.tx("Red team", "تیم قرمز")
                horizontalAlignment: window.inkAlignment()
                color: panel.blue ? "#9bcaff" : "#ffadb0"
                font.bold: true
            }
            Repeater {
                model: 5
                delegate: ComboBox {
                    id: slotPicker
                    required property int index
                    readonly property int draftSlot: (panel.blue ? 0 : 5) + index
                    Layout.fillWidth: true
                    hoverEnabled: true
                    background: Rectangle {
                        implicitHeight: 34
                        implicitWidth: 90
                        radius: 6
                        color: slotPicker.down || slotPicker.hovered ? "#293e4e" : "#21313f"
                        border.color: slotPicker.activeFocus ? "#83efd8" : "#3a4e5e"
                    }
                    model: window.draftController.champions
                    textRole: window.persian ? "fa" : "en"
                    currentIndex: window.draftController.picks[draftSlot]
                    Accessible.name: (panel.blue ? window.tx("Blue slot ", "جایگاه آبی ") : window.tx("Red slot ", "جایگاه قرمز ")) + (index + 1)
                    onActivated: function(selected) {
                        if (window.draftController.setPick(draftSlot, selected))
                            window.resetDetails()
                        else
                            window.statusMessage = window.tx("Already picked in this draft.", "این قهرمان قبلاً انتخاب شده است.")
                        currentIndex = Qt.binding(function() { return window.draftController.picks[slotPicker.draftSlot] })
                    }
                }
            }
        }
    }

    ScrollView {
        id: draftScroll
        anchors.fill: parent
        anchors.margins: 14
        contentWidth: availableWidth
        ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
        GridLayout {
            width: draftScroll.availableWidth
            columns: window.compact ? 1 : 2
            columnSpacing: 16
            rowSpacing: 16
            layoutDirection: Qt.LeftToRight

            ColumnLayout {
                Layout.row: window.compact ? 1 : 0
                Layout.column: 0
                Layout.fillWidth: true
                Layout.preferredWidth: 450
                Layout.alignment: Qt.AlignTop
                spacing: 10
                Label {
                    Layout.fillWidth: true
                    text: window.tx("DRAFT BOARD", "صفحهٔ درفت")
                    horizontalAlignment: window.inkAlignment()
                    color: "#b6c7d6"
                    font.bold: true
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 9
                    layoutDirection: Qt.LeftToRight
                    TeamPanel { blue: true }
                    TeamPanel { blue: false }
                }
                Flow {
                    Layout.fillWidth: true
                    spacing: 7
                    layoutDirection: window.persian ? Qt.RightToLeft : Qt.LeftToRight
                    ActionButton {
                        text: window.draftController.playerBlue ? window.tx("Playing Blue", "بازی در تیم آبی") : window.tx("Playing Red", "بازی در تیم قرمز")
                        onClicked: { window.draftController.playerBlue = !window.draftController.playerBlue; window.resetDetails() }
                    }
                    ActionButton {
                        text: window.tx("Reset demo", "بازنشانی نمونه")
                        onClicked: { window.draftController.reset(); window.resetDetails() }
                    }
                    ActionButton {
                        text: window.tx("Clear", "پاک کردن")
                        onClicked: { window.draftController.clear(); window.resetDetails() }
                    }
                }
                Label {
                    Layout.fillWidth: true
                    visible: text.length > 0
                    text: window.statusMessage
                    horizontalAlignment: window.inkAlignment()
                    color: "#ffae9b"
                    wrapMode: Text.WordWrap
                }
            }

            ColumnLayout {
                Layout.row: 0
                Layout.column: window.compact ? 0 : 1
                Layout.fillWidth: true
                Layout.preferredWidth: 500
                Layout.alignment: Qt.AlignTop
                spacing: 10
                Label {
                    Layout.fillWidth: true
                    text: window.tx("PICKS TO CONSIDER", "انتخاب‌های پیشنهادی")
                    horizontalAlignment: window.inkAlignment()
                    color: "#b6c7d6"
                    font.bold: true
                }
                Label {
                    Layout.fillWidth: true
                    visible: window.draftController.recommendations.length === 0
                    text: window.tx("No champion remains in this demo pool.", "قهرمانی در فهرست نمونه باقی نمانده است.")
                    horizontalAlignment: window.inkAlignment()
                    wrapMode: Text.WordWrap
                }
                Repeater {
                    model: window.draftController.recommendations
                    delegate: Frame {
                        id: card
                        required property int index
                        required property var modelData
                        Layout.fillWidth: true
                        padding: 12
                        background: Rectangle {
                            color: "#18232d"
                            radius: 10
                            border.color: window.expandedCard === card.index ? "#83efd8" : "#344758"
                        }
                        contentItem: ColumnLayout {
                            spacing: 6
                            ActionButton {
                                Layout.fillWidth: true
                                text: (card.index + 1) + "  " + window.tx(card.modelData.en, card.modelData.fa)
                                font.bold: true
                                Accessible.description: window.expandedCard === card.index ? window.tx("Expanded", "باز") : window.tx("Collapsed", "بسته")
                                onClicked: window.expandedCard = window.expandedCard === card.index ? -1 : card.index
                            }
                            Label {
                                Layout.fillWidth: true
                                visible: window.expandedCard === card.index
                                color: "#83efd8"
                                horizontalAlignment: window.inkAlignment()
                                wrapMode: Text.WordWrap
                                text: window.tx("Why it fits: ", "دلیل انتخاب: ") + window.tx(card.modelData.reasonEn, card.modelData.reasonFa)
                            }
                            Label {
                                Layout.fillWidth: true
                                visible: window.expandedCard === card.index
                                color: "#f2bfa3"
                                horizontalAlignment: window.inkAlignment()
                                wrapMode: Text.WordWrap
                                text: window.tx("Watch out: ", "نکتهٔ احتیاط: ") + window.tx(card.modelData.riskEn, card.modelData.riskFa)
                            }
                        }
                    }
                }
            }
        }
    }

    footer: ToolBar {
        implicitHeight: 36
        background: Rectangle { color: "#18232d" }
        Label {
            anchors.fill: parent
            anchors.leftMargin: 10
            anchors.rightMargin: 10
            verticalAlignment: Text.AlignVCenter
            horizontalAlignment: Text.AlignHCenter
            elide: Text.ElideRight
            text: window.tx("OFFLINE PROTOTYPE · SYNTHETIC DATA", "نمونهٔ آفلاین · دادهٔ ساختگی")
            font.pixelSize: 12
            color: "#b6c7d6"
        }
    }
}
