// Gezeichnete Vorschau eines Themes aus den Farben seines Farbschemas: ein Stück Arbeitsfläche
// mit Leiste und ein Fenster mit Kopfbereich, Liste, Auswahl und Knopf. Für Themes ohne Bild.
import QtQuick
import org.kde.kirigami as Kirigami

Rectangle {
    id: sketch

    // { window, view, text, accent, header } als "#rrggbb"; null, wenn das Farbschema nicht installiert ist
    property var colors: null
    property bool selected: false

    readonly property bool known: colors !== null && colors !== undefined
    readonly property color cWindow: known ? colors.window : Kirigami.Theme.alternateBackgroundColor
    readonly property color cView: known ? colors.view : Kirigami.Theme.backgroundColor
    readonly property color cText: known ? colors.text : Kirigami.Theme.disabledTextColor
    readonly property color cAccent: known ? colors.accent : Kirigami.Theme.disabledTextColor
    readonly property color cHeader: known ? colors.header : Kirigami.Theme.alternateBackgroundColor
    readonly property real u: Math.max(2, height / 28)

    implicitHeight: Math.round(width * 9 / 16)
    radius: Kirigami.Units.cornerRadius
    // die Arbeitsfläche: Fensterfarbe mit einem Schuss Akzent
    color: Kirigami.ColorUtils.linearInterpolation(cWindow, cAccent, 0.28)
    border.width: selected ? 3 : 1
    border.color: selected ? Kirigami.Theme.highlightColor
                           : Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.25)
    clip: true

    // Fenster
    Rectangle {
        id: win

        x: Math.round(sketch.width * 0.16)
        y: Math.round(sketch.u * 2.4)
        width: Math.round(sketch.width * 0.68)
        height: Math.round(sketch.height - sketch.u * 9)
        radius: 3
        color: sketch.cView
        border.width: 1
        border.color: Kirigami.ColorUtils.linearInterpolation(sketch.cWindow, sketch.cText, 0.3)
        clip: true

        Rectangle {
            id: head

            width: parent.width
            height: Math.round(sketch.u * 3.2)
            color: sketch.cHeader

            Rectangle {
                x: Math.round(sketch.u * 1.5)
                anchors.verticalCenter: parent.verticalCenter
                width: Math.round(win.width * 0.3)
                height: Math.max(2, Math.round(sketch.u * 0.9))
                radius: height / 2
                color: sketch.cText
                opacity: 0.85
            }
        }
        // Seitenleiste in Fensterfarbe
        Rectangle {
            y: head.height
            width: Math.round(win.width * 0.26)
            height: parent.height - head.height
            color: sketch.cWindow
        }
        // Zeilen einer Liste, die zweite ausgewählt
        Repeater {
            model: 4

            delegate: Rectangle {
                required property int index
                readonly property bool chosen: index === 1

                x: Math.round(win.width * 0.26) + Math.round(sketch.u)
                y: head.height + Math.round(sketch.u * (1 + index * 2.6))
                width: win.width - x - Math.round(sketch.u)
                height: Math.round(sketch.u * 2)
                radius: 2
                color: chosen ? sketch.cAccent : "transparent"

                Rectangle {
                    x: Math.round(sketch.u)
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.round(parent.width * (0.5 + (index % 3) * 0.12))
                    height: Math.max(2, Math.round(sketch.u * 0.8))
                    radius: height / 2
                    color: chosen ? sketch.cView : sketch.cText
                    opacity: chosen ? 1 : 0.7
                }
            }
        }
        // Knopf
        Rectangle {
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            anchors.margins: Math.round(sketch.u)
            width: Math.round(win.width * 0.2)
            height: Math.round(sketch.u * 2.4)
            radius: 3
            color: sketch.cAccent
        }
    }

    // Leiste
    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        y: sketch.height - height - Math.round(sketch.u * 1.2)
        width: Math.round(sketch.width * 0.9)
        height: Math.round(sketch.u * 3.6)
        radius: Math.round(sketch.u)
        color: sketch.cWindow

        Row {
            x: Math.round(sketch.u * 1.2)
            anchors.verticalCenter: parent.verticalCenter
            spacing: Math.round(sketch.u)

            Repeater {
                model: 5

                delegate: Rectangle {
                    required property int index

                    width: Math.round(sketch.u * 2)
                    height: width
                    radius: 2
                    color: index === 0 ? sketch.cAccent : sketch.cText
                    opacity: index === 0 ? 1 : 0.6
                }
            }
        }
    }

    // ohne Farbschema bleibt die Zeichnung grau; der Grund steht dabei
    Rectangle {
        visible: !sketch.known
        anchors.centerIn: parent
        width: hint.implicitWidth + Kirigami.Units.largeSpacing * 2
        height: hint.implicitHeight + Kirigami.Units.smallSpacing * 2
        radius: 3
        color: Kirigami.Theme.backgroundColor

        Text {
            id: hint

            anchors.centerIn: parent
            text: "Farbschema nicht installiert"
            color: Kirigami.Theme.textColor
            font: Kirigami.Theme.smallFont
        }
    }
}
