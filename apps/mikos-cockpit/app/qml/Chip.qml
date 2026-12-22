// Eine Marke: kurzes Merkmal in einem abgerundeten Feld („läuft“, „LTS“, „Alpha“, „Arch“). Seit 0.46 ein Baustein für
// alle Seiten; vorher hatte ihn jede für sich. Die Fläche ist ein Hauch der Schriftfarbe über dem Grund – gemischt im
// RGB-Raum (Qt.tint). Kirigami.ColorUtils mischt über den Farbton: Gelb auf dem blauen Grund wurde so zu Türkis.
import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

Rectangle {
    id: chip

    property alias text: chipLabel.text
    property color tone: Kirigami.Theme.positiveTextColor
    // in kleiner Schrift, für Tabellen und dichte Listen
    property bool small: false

    visible: text.length > 0
    implicitWidth: chipLabel.implicitWidth + Kirigami.Units.largeSpacing * (small ? 1.2 : 2)
    implicitHeight: chipLabel.implicitHeight + (small ? 2 : Kirigami.Units.smallSpacing * 2)
    radius: height / 2
    color: Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(tone, 0.16))

    QQC2.Label {
        id: chipLabel

        anchors.centerIn: parent
        color: chip.tone
        font.pointSize: chip.small ? Kirigami.Theme.smallFont.pointSize : Kirigami.Theme.defaultFont.pointSize
        font.weight: Font.DemiBold
    }
}
