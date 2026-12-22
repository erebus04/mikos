// Eine Zeile „Name – Zustand“ mit Zeichen davor: Voraussetzungen von Vela, Grundausstattung der Drucker (seit 0.46
// gemeinsam). „ok“ grün, „bad“ rot, „info“ neutral (sperrt nichts oder ist unbekannt).
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

RowLayout {
    id: status

    property string label
    property string value
    property string level: "ok"
    property real labelWidth: Kirigami.Units.gridUnit * 9

    Layout.fillWidth: true
    spacing: Kirigami.Units.largeSpacing

    Kirigami.Icon {
        Layout.preferredWidth: Kirigami.Units.iconSizes.small
        Layout.preferredHeight: Kirigami.Units.iconSizes.small
        Layout.topMargin: 1
        Layout.alignment: Qt.AlignTop
        source: status.level === "ok" ? "dialog-ok-apply" : status.level === "bad" ? "dialog-cancel" : "help-about"
        color: status.level === "ok" ? Kirigami.Theme.positiveTextColor
             : status.level === "bad" ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.neutralTextColor
        isMask: true
    }
    QQC2.Label {
        Layout.preferredWidth: status.labelWidth
        Layout.alignment: Qt.AlignTop
        wrapMode: Text.WordWrap
        text: status.label
    }
    QQC2.Label {
        Layout.fillWidth: true
        Layout.alignment: Qt.AlignTop
        wrapMode: Text.WordWrap
        color: status.level === "bad" ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
        text: status.value
    }
}
