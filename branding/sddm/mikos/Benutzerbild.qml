// Rundes Benutzerbild; ohne Bild die Anfangsbuchstaben des Namens auf Eisblau.
// Teil des Anmeldebildschirms von MikOS, GPL-3.0-or-later.
import QtQuick
import QtQuick.Effects

Item {
    id: bild
    property string quelle: ""
    property string name: ""
    property var farben
    property string schrift: "Inter"

    readonly property bool hatBild: foto.status === Image.Ready
    // Das allgemeine Gesicht von SDDM (faces/.face.icon) zeigt niemanden: dann lieber die Anfangsbuchstaben
    readonly property bool allgemein: /\/faces\/\.face\.icon$/.test(quelle)

    Rectangle {
        id: grund
        anchors.fill: parent
        radius: width / 2
        color: bild.farben.surface
        border.width: Math.max(2, width / 40)
        border.color: bild.farben.accent
        visible: !bild.hatBild
        Text {
            anchors.centerIn: parent
            text: {
                const teile = bild.name.trim().split(/\s+/).filter(t => t.length > 0)
                if (teile.length === 0) return "?"
                return (teile[0][0] + (teile.length > 1 ? teile[teile.length - 1][0] : "")).toUpperCase()
            }
            color: bild.farben.accent
            font.family: bild.schrift
            font.pixelSize: bild.height * 0.36
            font.weight: Font.Bold
        }
    }

    Image {
        id: foto
        anchors.fill: parent
        source: bild.quelle === "" || bild.allgemein ? "" : (bild.quelle.startsWith("/") ? "file://" + bild.quelle : bild.quelle)
        sourceSize: Qt.size(width * 2, height * 2)
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        visible: false
        layer.enabled: true
    }
    Rectangle {
        id: maske
        anchors.fill: parent
        radius: width / 2
        visible: false
        layer.enabled: true
        layer.smooth: true
    }
    MultiEffect {
        anchors.fill: parent
        source: foto
        visible: bild.hatBild
        maskEnabled: true
        maskSource: maske
        maskThresholdMin: 0.5
        maskSpreadAtMin: 1.0
    }
}
