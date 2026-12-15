// Liste zum Auswählen über einem Knopf (Sitzung, Tastaturbelegung, Ein/Aus). Öffnet nach oben.
// Teil des Anmeldebildschirms von MikOS, GPL-3.0-or-later.
import QtQuick
import QtQuick.Controls

Popup {
    id: auswahl
    // Einträge: [{ text: "…", gewaehlt: bool }] – gewählt wird über den Index (Signal gewaehlt)
    property var eintraege: []
    property var farben
    property string schrift: "Inter"
    property real s: 1
    signal gewaehlt(int index)

    padding: 6 * s
    width: Math.max(170 * s, liste.contentWidth + 2 * padding)
    height: Math.min(liste.contentHeight, 260 * s) + 2 * padding
    modal: false
    focus: true
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutsideParent

    background: Rectangle {
        radius: 10 * auswahl.s
        color: auswahl.farben.surface
        border.width: 1
        border.color: Qt.rgba(1, 1, 1, 0.06)
    }

    contentItem: ListView {
        id: liste
        clip: true
        model: auswahl.eintraege
        spacing: 2 * auswahl.s
        implicitHeight: contentHeight
        keyNavigationEnabled: true
        currentIndex: {
            for (let i = 0; i < auswahl.eintraege.length; i++)
                if (auswahl.eintraege[i].gewaehlt) return i
            return 0
        }
        delegate: ItemDelegate {
            id: zeile
            required property var modelData
            required property int index
            width: ListView.view.width
            height: 32 * auswahl.s
            highlighted: ListView.isCurrentItem
            background: Rectangle {
                radius: 7 * auswahl.s
                color: zeile.hovered || zeile.highlighted ? auswahl.farben.surfaceHover : "transparent"
            }
            contentItem: Text {
                text: zeile.modelData.text
                color: zeile.modelData.gewaehlt ? auswahl.farben.accent : auswahl.farben.text
                font.family: auswahl.schrift
                font.pixelSize: 14 * auswahl.s
                font.weight: zeile.modelData.gewaehlt ? Font.DemiBold : Font.Normal
                verticalAlignment: Text.AlignVCenter
                leftPadding: 8 * auswahl.s
                rightPadding: 8 * auswahl.s
                elide: Text.ElideRight
            }
            onClicked: { auswahl.gewaehlt(index); auswahl.close() }
            Keys.onReturnPressed: clicked()
        }
    }
}
