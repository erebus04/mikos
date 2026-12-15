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

    ToolTip.visible: hovered && hinweis !== ""
    ToolTip.delay: 600
    ToolTip.text: hinweis
}
