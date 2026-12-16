// Schematische Vorschau eines Layouts: der Bildschirm mit seinen Leisten und einem Fenster.
// Leisten, die sich ausblenden oder Fenstern ausweichen, sind durchscheinend gezeichnet und
// nehmen dem Fenster keinen Platz weg.
//
// Die Layout-Seite zeichnet damit ihre Vorlagen in den Farben des laufenden Programms. Die
// Übersicht gibt Farben und ein Hintergrundbild mit und bekommt so ein Bild des Desktops, wie er
// gerade eingestellt ist; dort können Leisten auch links und rechts stehen.
import QtQuick
import org.kde.kirigami as Kirigami

Rectangle {
    id: sketch

    // [{ edge: "top"|"bottom"|"left"|"right", fill, height, floating, hiding, left, center, right }]
    property var panels: []
    // Höhe durch Breite des Bildschirms
    property real aspect: 9 / 16
    property bool selected: false

    // Farben; ohne Angabe die des laufenden Programms
    property color deskColor: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.highlightColor, 0.18)
    property color windowColor: Kirigami.Theme.backgroundColor
    property color headerColor: Kirigami.ColorUtils.linearInterpolation(windowColor, textColor, 0.12)
    property color textColor: Kirigami.Theme.textColor
    property color accentColor: Kirigami.Theme.highlightColor
    // Leisten in der Fensterfarbe des Farbschemas (so zeichnet sie der Plasma-Stil von MikOS), ihr Inhalt in der Textfarbe
    property color panelColor: Kirigami.Theme.backgroundColor
    property color itemColor: Kirigami.Theme.textColor
    // Hintergrundbild (Adresse einer Bilddatei), leer für die einfarbige Fläche
    property url image: ""
    // im Fenster Textzeilen und einen Knopf andeuten
    property bool detailed: false

    function vertical(panel) {
        return panel.edge === "left" || panel.edge === "right"
    }
    // Dicke einer Leiste in der Vorschau: deutlich stärker als maßstäblich, sonst wäre sie ein Strich
    function thickness(panel) {
        return Math.max(6, Math.round(height * (0.06 + panel.height / 900)))
    }
    // Platz, den stehende Leisten an einer Kante belegen
    function reserved(edge) {
        let sum = 0
        for (const p of panels) {
            if (p.edge === edge && p.hiding === "none") {
                sum += thickness(p) + (p.floating ? Math.round(thickness(p) * 0.3) : 0)
            }
        }
        return sum
    }

    implicitHeight: Math.round(width * aspect)
    radius: Kirigami.Units.cornerRadius
    color: deskColor
    border.width: selected ? 3 : 1
    border.color: selected ? Kirigami.Theme.highlightColor
                           : Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.25)
    clip: true

    Image {
        anchors.fill: parent
        anchors.margins: sketch.border.width
        visible: sketch.image.toString().length > 0
        source: sketch.image
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        sourceSize.width: 960
    }

    // ein Fenster im freien Bereich
    Rectangle {
        id: win

        readonly property int gap: Math.max(3, Math.round(sketch.height * 0.06))
        readonly property int free: sketch.width - sketch.reserved("left") - sketch.reserved("right")

        x: sketch.reserved("left") + Math.round(free * 0.22)
        y: sketch.reserved("top") + gap
        width: Math.round(free * 0.56)
        height: sketch.height - sketch.reserved("top") - sketch.reserved("bottom") - 2 * gap
        radius: 3
        color: sketch.windowColor
        border.width: 1
        border.color: Kirigami.ColorUtils.linearInterpolation(sketch.windowColor, sketch.textColor, 0.3)

        // Titelleiste
        Rectangle {
            id: titleBar

            x: 1
            y: 1
            width: parent.width - 2
            height: Math.max(3, Math.round(sketch.height * 0.07))
            radius: 2
            color: sketch.headerColor
        }
        // angedeuteter Inhalt: drei Zeilen und ein Knopf in der Akzentfarbe
        Repeater {
            model: sketch.detailed ? 3 : 0

            delegate: Rectangle {
                required property int index
                readonly property int line: Math.max(2, Math.round(sketch.height * 0.025))

                x: Math.round(win.width * 0.08)
                y: titleBar.height + line * (3 + index * 3)
                width: Math.round(win.width * (index === 0 ? 0.5 : index === 1 ? 0.72 : 0.6))
                height: line
                radius: line / 2
                color: sketch.textColor
                opacity: index === 0 ? 0.9 : 0.5
            }
        }
        Rectangle {
            readonly property int line: Math.max(2, Math.round(sketch.height * 0.025))

            visible: sketch.detailed && win.height > titleBar.height + line * 16
            x: Math.round(win.width * 0.08)
            y: titleBar.height + line * 12.5
            width: Math.round(win.width * 0.28)
            height: line * 2.6
            radius: 3
            color: sketch.accentColor
        }
    }

    Repeater {
        model: sketch.panels

        delegate: Rectangle {
            id: panel

            required property var modelData
            readonly property bool vertical: sketch.vertical(modelData)
            readonly property int thick: sketch.thickness(modelData)
            readonly property int inset: modelData.floating ? Math.round(thick * 0.3) : 0
            readonly property int block: Math.max(3, Math.round(thick * 0.56))
            readonly property int gap: Math.max(2, Math.round(thick * 0.24))
            readonly property int count: modelData.left + modelData.center + modelData.right
            readonly property int pad: Math.round((thick - block) / 2) + (modelData.floating ? 2 : 0)
            // Länge entlang der Kante: über die ganze Kante oder so lang wie der Inhalt
            readonly property int along: modelData.fill ? (vertical ? sketch.height : sketch.width) - 2 * inset
                                                        : Math.max(thick, count * block + (count - 1) * gap + 2 * pad)

            width: vertical ? thick : along
            height: vertical ? along : thick
            x: vertical ? (modelData.edge === "left" ? inset : sketch.width - thick - inset)
                        : (modelData.fill ? inset : Math.round((sketch.width - width) / 2))
            y: vertical ? (modelData.fill ? inset : Math.round((sketch.height - height) / 2))
                        : (modelData.edge === "top" ? inset : sketch.height - thick - inset)
            radius: modelData.floating ? Math.round(thick * 0.3) : 0
            color: sketch.panelColor
            // feine Kante: hebt die Leiste von einer Fläche in ähnlicher Farbe ab
            border.width: 1
            border.color: Kirigami.ColorUtils.linearInterpolation(sketch.panelColor, sketch.itemColor, 0.3)
            opacity: modelData.hiding === "none" ? 0.95 : 0.5

            Row {
                visible: !panel.vertical
                x: panel.pad
                anchors.verticalCenter: parent.verticalCenter
                spacing: panel.gap
                Repeater {
                    model: panel.modelData.fill && !panel.vertical ? panel.modelData.left : 0
                    Rectangle { width: panel.block; height: panel.block; radius: 1; color: sketch.itemColor }
                }
            }
            Row {
                visible: !panel.vertical
                anchors.centerIn: parent
                spacing: panel.gap
                Repeater {
                    model: panel.vertical ? 0 : panel.modelData.fill ? panel.modelData.center : panel.count
                    Rectangle { width: panel.block; height: panel.block; radius: 1; color: sketch.itemColor }
                }
            }
            Row {
                visible: !panel.vertical
                anchors.right: parent.right
                anchors.rightMargin: panel.pad
                anchors.verticalCenter: parent.verticalCenter
                spacing: panel.gap
                Repeater {
                    model: panel.modelData.fill && !panel.vertical ? panel.modelData.right : 0
                    Rectangle { width: panel.block; height: panel.block; radius: 1; color: sketch.itemColor }
                }
            }
            // Leisten links und rechts: der Inhalt als eine Spalte von oben
            Column {
                visible: panel.vertical
                y: panel.pad
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: panel.gap
                Repeater {
                    model: panel.vertical ? Math.min(panel.count, 10) : 0
                    Rectangle { width: panel.block; height: panel.block; radius: 1; color: sketch.itemColor }
                }
            }
        }
    }
}
