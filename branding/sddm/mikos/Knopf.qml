// Runder Knopf mit einem Zeichen; hervorgehoben (Eisblau), wenn die Maus darauf steht, er den Fokus hat
// oder aktiv ist. Mit Kurzinfo. Teil des Anmeldebildschirms von MikOS, GPL-3.0-or-later.
import QtQuick
import QtQuick.Controls

AbstractButton {
    id: knopf
    property string pfad: ""
    property string hinweis: ""
    property bool aktiv: false
    property var farben
    property real groesse: 34

    implicitWidth: groesse
    implicitHeight: groesse
    focusPolicy: Qt.TabFocus
    Accessible.name: hinweis

    readonly property bool hervor: hovered || visualFocus || aktiv || down

    background: Rectangle {
        radius: height / 3.4
        color: knopf.hervor ? knopf.farben.accent : "transparent"
        Behavior on color { ColorAnimation { duration: 120 } }
    }
    contentItem: Item {
        Zeichen {
            anchors.centerIn: parent
            width: knopf.groesse * 0.52
            height: width
            pfad: knopf.pfad
            farbe: knopf.hervor ? knopf.farben.accentText : knopf.farben.text
        }
    }

    // Kurzinfo in den Farben des Anmeldebildschirms, nicht während die Auswahl des Knopfs offen ist
    property string schrift: "Inter"
    ToolTip {
        parent: knopf
        visible: knopf.hovered && !knopf.aktiv && knopf.hinweis !== ""
        delay: 600
        text: knopf.hinweis
        y: -implicitHeight - 8
        x: (knopf.width - implicitWidth) / 2
        padding: 7
        contentItem: Text {
            text: knopf.hinweis
            color: knopf.farben.text
            font.family: knopf.schrift
            font.pixelSize: 12
        }
        background: Rectangle {
            radius: 7
            color: knopf.farben.surface
            border.width: 1
            border.color: Qt.rgba(1, 1, 1, 0.08)
        }
    }
}
