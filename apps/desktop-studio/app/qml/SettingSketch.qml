// Kleine Zeichnung einer der neun Einstellungen für die Kacheln der Übersicht. Wo sich etwas aus
// den installierten Dateien ablesen lässt, zeigt sie es: das Vorschaubild des Globalen Designs,
// die Farben von Farbschema, Plasma-Stil, Kvantum- und GTK-Theme, Symbole aus dem Icon-Theme.
// Anwendungsstil, Mauszeiger und Fensterrahmen sind schematisch in den Farben des Farbschemas.
import QtQuick
import QtQuick.Layouts
import QtQuick.Shapes
import org.kde.kirigami as Kirigami

Rectangle {
    id: sketch

    // { id, image, colors: { window, view, text, accent, header } | null, ownColors, icons: [...] }
    property var info: null
    // Adressen der Bilddateien (die Übersicht wandelt die Pfade um)
    property url imageUrl: ""
    property var iconUrls: []

    readonly property string kind: info ? info.id : ""
    readonly property var c: info && info.colors ? info.colors : null
    readonly property color cWindow: c ? c.window : Kirigami.Theme.backgroundColor
    readonly property color cView: c ? c.view : Kirigami.Theme.alternateBackgroundColor
    readonly property color cText: c ? c.text : Kirigami.Theme.textColor
    readonly property color cAccent: c ? c.accent : Kirigami.Theme.highlightColor
    readonly property color cHeader: c ? c.header : Kirigami.ColorUtils.linearInterpolation(cWindow, cText, 0.08)
    readonly property real u: height / 10

    implicitHeight: Kirigami.Units.gridUnit * 4
    radius: Kirigami.Units.cornerRadius
    color: Kirigami.ColorUtils.linearInterpolation(cWindow, cAccent, 0.2)
    border.width: 1
    border.color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.2)
    clip: true

    // ein Fenster mit Kopfzeile, wie es mehrere Zeichnungen brauchen
    component MiniWindow: Rectangle {
        property color body: sketch.cView
        property color head: sketch.cHeader
        property real headHeight: sketch.u * 1.6

        radius: sketch.u * 0.5
        color: body
        border.width: 1
        border.color: Kirigami.ColorUtils.linearInterpolation(body, sketch.cText, 0.25)
        clip: true

        Rectangle {
            anchors { left: parent.left; right: parent.right; top: parent.top }
            height: parent.headHeight
            radius: parent.radius
            color: parent.head

            Rectangle {
                anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
                height: parent.radius
                color: parent.color
            }
        }
    }

    // eine Textzeile
    component Line: Rectangle {
        height: Math.max(2, sketch.u * 0.55)
        radius: height / 2
        color: sketch.cText
        opacity: 0.55
    }

    // --- Globales Design: sein Vorschaubild ---
    Image {
        anchors.fill: parent
        anchors.margins: 1
        visible: sketch.kind === "look-and-feel" && status === Image.Ready
        source: sketch.kind === "look-and-feel" ? sketch.imageUrl : ""
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        sourceSize.width: 400
    }

    // --- Farbschema: ein Fenster mit Liste und ausgewählter Zeile ---
    MiniWindow {
        visible: sketch.kind === "color-scheme"
        x: sketch.width * 0.12; y: sketch.u * 1.2
        width: sketch.width * 0.76; height: sketch.u * 7.8

        Column {
            x: sketch.u; y: sketch.u * 2.3
            width: parent.width - 2 * sketch.u
            spacing: sketch.u * 0.7

            Line { width: parent.width * 0.7 }
            Rectangle {
                width: parent.width; height: sketch.u * 1.4; radius: sketch.u * 0.3
                color: sketch.cAccent

                Rectangle {
                    x: sketch.u * 0.6; anchors.verticalCenter: parent.verticalCenter
                    width: parent.width * 0.5; height: Math.max(2, sketch.u * 0.55); radius: height / 2
                    color: Kirigami.ColorUtils.brightnessForColor(sketch.cAccent) === Kirigami.ColorUtils.Dark ? "white" : "black"
                    opacity: 0.7
                }
            }
            Line { width: parent.width * 0.55 }
            Line { width: parent.width * 0.8 }
        }
    }

    // --- Plasma-Stil: Leiste unten mit aufgeklapptem Menü ---
    Item {
        anchors.fill: parent
        visible: sketch.kind === "plasma-theme"

        Rectangle {
            x: sketch.u; width: parent.width * 0.42
            anchors.bottom: bar.top; anchors.bottomMargin: sketch.u * 0.5
            height: sketch.u * 5.5
            radius: sketch.u * 0.6
            color: sketch.cWindow
            border.width: 1
            border.color: Kirigami.ColorUtils.linearInterpolation(sketch.cWindow, sketch.cText, 0.25)

            Column {
                x: sketch.u * 0.8; y: sketch.u * 0.8
                width: parent.width - 1.6 * sketch.u
                spacing: sketch.u * 0.6

                Rectangle { width: parent.width; height: sketch.u * 1.2; radius: sketch.u * 0.3; color: sketch.cAccent; opacity: 0.85 }
                Line { width: parent.width * 0.8 }
                Line { width: parent.width * 0.6 }
            }
        }
        Rectangle {
            id: bar

            anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: sketch.u * 0.6 }
            height: sketch.u * 1.8
            radius: sketch.u * 0.5
            color: sketch.cWindow
            border.width: 1
            border.color: Kirigami.ColorUtils.linearInterpolation(sketch.cWindow, sketch.cText, 0.25)

            Row {
                x: sketch.u * 0.5; anchors.verticalCenter: parent.verticalCenter
                spacing: sketch.u * 0.5

                Repeater {
                    model: 3

                    Rectangle {
                        required property int index

                        width: sketch.u * 1.1; height: width; radius: width * 0.25
                        color: index === 0 ? sketch.cAccent : sketch.cText
                        opacity: index === 0 ? 1 : 0.6
                    }
                }
            }
            Line {
                anchors.right: parent.right; anchors.rightMargin: sketch.u * 0.6; anchors.verticalCenter: parent.verticalCenter
                width: sketch.u * 2.5
            }
        }
    }

    // --- Anwendungsstil und Kvantum: Knopf, Kästchen und Regler ---
    MiniWindow {
        visible: sketch.kind === "widget-style" || sketch.kind === "kvantum"
        x: sketch.width * 0.1; y: sketch.u * 1.2
        width: sketch.width * 0.8; height: sketch.u * 7.8
        body: sketch.cWindow

        Column {
            x: sketch.u; y: sketch.u * 2.4
            width: parent.width - 2 * sketch.u
            spacing: sketch.u * 0.8

            Row {
                spacing: sketch.u * 0.6

                Rectangle {
                    width: sketch.u * 1.2; height: width; radius: sketch.u * 0.25
                    color: sketch.cAccent
                }
                Line { width: sketch.u * 5; anchors.verticalCenter: parent.verticalCenter }
            }
            Rectangle {
                width: parent.width * 0.55; height: sketch.u * 1.6; radius: sketch.u * 0.4
                color: sketch.cHeader
                border.width: 1
                border.color: Kirigami.ColorUtils.linearInterpolation(sketch.cHeader, sketch.cText, 0.3)

                Line { anchors.centerIn: parent; width: parent.width * 0.5 }
            }
            Item {
                width: parent.width; height: sketch.u * 1.2

                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width; height: Math.max(2, sketch.u * 0.35); radius: height / 2
                    color: sketch.cText; opacity: 0.3
                }
                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width * 0.6; height: Math.max(2, sketch.u * 0.35); radius: height / 2
                    color: sketch.cAccent
                }
                Rectangle {
                    x: parent.width * 0.6 - width / 2; anchors.verticalCenter: parent.verticalCenter
                    width: sketch.u * 1.2; height: width; radius: width / 2
                    color: sketch.cAccent
                }
            }
        }
    }

    // --- GTK: Fenster mit Kopfleiste, Schließknopf und hervorgehobenem Knopf ---
    MiniWindow {
        visible: sketch.kind === "gtk-theme"
        x: sketch.width * 0.1; y: sketch.u * 1.2
        width: sketch.width * 0.8; height: sketch.u * 7.8
        body: sketch.cWindow
        headHeight: sketch.u * 2.2

        Line { x: parent.width / 2 - width / 2; y: sketch.u * 0.85; width: parent.width * 0.3 }
        Rectangle {
            x: parent.width - width - sketch.u * 0.6; y: sketch.u * 0.5
            width: sketch.u * 1.2; height: width; radius: width / 2
            color: sketch.cText; opacity: 0.45
        }
        Rectangle {
            x: sketch.u; y: sketch.u * 3.2
            width: parent.width - 2 * sketch.u; height: sketch.u * 2
            radius: sketch.u * 0.4
            color: sketch.cView
        }
        Rectangle {
            x: parent.width - width - sketch.u; y: parent.height - height - sketch.u * 0.8
            width: parent.width * 0.35; height: sketch.u * 1.6; radius: sketch.u * 0.4
            color: sketch.cAccent
        }
    }

    // --- Icons: ein paar Symbole aus dem Icon-Theme ---
    Row {
        anchors.centerIn: parent
        visible: sketch.kind === "icons" && sketch.iconUrls.length > 0
        spacing: sketch.u * 1.2

        Repeater {
            model: sketch.kind === "icons" ? sketch.iconUrls : []

            Image {
                required property var modelData

                width: Math.min(sketch.u * 4.8, (sketch.width - 6 * sketch.u) / 4)
                height: width
                source: modelData
                sourceSize.width: 96
                sourceSize.height: 96
                fillMode: Image.PreserveAspectFit
                asynchronous: true
            }
        }
    }

    // --- Mauszeiger: ein Pfeil über einem Fensterrand (der Zeiger selbst lässt sich nicht lesen) ---
    Item {
        anchors.fill: parent
        visible: sketch.kind === "cursor"

        MiniWindow {
            x: sketch.width * 0.08; y: sketch.u * 1.5
            width: sketch.width * 0.5; height: sketch.u * 7
        }
        Shape {
            x: sketch.width * 0.55; y: sketch.u * 2.2
            width: sketch.u * 4; height: sketch.u * 6

            ShapePath {
                fillColor: sketch.cText
                strokeColor: sketch.cWindow
                strokeWidth: Math.max(1, sketch.u * 0.25)
                joinStyle: ShapePath.RoundJoin
                startX: 0; startY: 0
                PathLine { x: 0; y: sketch.u * 5.4 }
                PathLine { x: sketch.u * 1.4; y: sketch.u * 4.1 }
                PathLine { x: sketch.u * 2.4; y: sketch.u * 6 }
                PathLine { x: sketch.u * 3.2; y: sketch.u * 5.6 }
                PathLine { x: sketch.u * 2.3; y: sketch.u * 3.7 }
                PathLine { x: sketch.u * 4; y: sketch.u * 3.7 }
                PathLine { x: 0; y: 0 }
            }
        }
    }

    // --- Fensterdekoration: Kopfzeile mit den drei Knöpfen ---
    MiniWindow {
        visible: sketch.kind === "decoration"
        x: sketch.width * 0.1; y: sketch.u * 1.5
        width: sketch.width * 0.8; height: sketch.u * 7.5
        headHeight: sketch.u * 2.4

        Line { x: sketch.u; y: sketch.u * 0.9; width: parent.width * 0.35 }
        Row {
            x: parent.width - width - sketch.u * 0.6; y: sketch.u * 0.55
            spacing: sketch.u * 0.6

            Repeater {
                model: 3

                Rectangle {
                    required property int index

                    width: sketch.u * 1.3; height: width; radius: width / 2
                    color: index === 2 ? sketch.cAccent : sketch.cText
                    opacity: index === 2 ? 1 : 0.45
                }
            }
        }
    }

    // ohne Bild und ohne Symbole: das Symbol der Einstellung
    Kirigami.Icon {
        anchors.centerIn: parent
        width: Kirigami.Units.iconSizes.large
        height: width
        visible: (sketch.kind === "look-and-feel" && sketch.info !== null && sketch.info.image.length === 0)
                 || (sketch.kind === "icons" && sketch.iconUrls.length === 0)
        source: sketch.kind === "icons" ? "preferences-desktop-icons" : "preferences-desktop-theme-global"
    }
}
