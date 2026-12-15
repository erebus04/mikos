// Ein kleines Merkmal hinter einem Namen („läuft“, „LTS“). Baustein von SystemPage.qml und ihren Teilen (System*.qml).
// Ein Merkmal in einem abgerundeten Feld
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

Rectangle {
    id: chip

    property alias text: chipLabel.text
    property color tone: Kirigami.Theme.positiveTextColor

    implicitWidth: chipLabel.implicitWidth + Kirigami.Units.largeSpacing * 2
    implicitHeight: chipLabel.implicitHeight + Kirigami.Units.smallSpacing * 2
    radius: height / 2
    color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, tone, 0.18)

    QQC2.Label {
        id: chipLabel

        anchors.centerIn: parent
        color: chip.tone
        font.weight: Font.DemiBold
    }
}
