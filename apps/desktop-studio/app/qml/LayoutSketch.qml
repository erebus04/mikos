// Schematische Vorschau eines Layouts: der Bildschirm mit seinen Leisten und einem Fenster.
// Leisten, die sich ausblenden oder Fenstern ausweichen, sind durchscheinend gezeichnet und
// nehmen dem Fenster keinen Platz weg.
import QtQuick
import org.kde.kirigami as Kirigami

Rectangle {
    id: sketch

    // [{ edge: "top"|"bottom", fill, height, floating, hiding, left, center, right }]
    property var panels: []
    // Höhe durch Breite des Bildschirms
    property real aspect: 9 / 16
    property bool selected: false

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
    color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.highlightColor, 0.18)
    border.width: selected ? 3 : 1
    border.color: selected ? Kirigami.Theme.highlightColor
                           : Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.25)
    clip: true

    // ein Fenster im freien Bereich
    Rectangle {
        readonly property int gap: Math.max(3, Math.round(sketch.height * 0.06))

        x: Math.round(sketch.width * 0.22)
        y: sketch.reserved("top") + gap
        width: Math.round(sketch.width * 0.56)
        height: sketch.height - sketch.reserved("top") - sketch.reserved("bottom") - 2 * gap
        radius: 3
        color: Kirigami.Theme.backgroundColor
        border.width: 1
        border.color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.3)

        // Titelleiste
        Rectangle {
            x: 1
            y: 1
            width: parent.width - 2
            height: Math.max(3, Math.round(sketch.height * 0.07))
            radius: 2
            color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.12)
        }
    }

    Repeater {
        model: sketch.panels

        delegate: Rectangle {
            id: panel

            required property var modelData
            readonly property int thick: sketch.thickness(modelData)
            readonly property int inset: modelData.floating ? Math.round(thick * 0.3) : 0
            readonly property int block: Math.max(3, Math.round(thick * 0.56))
            readonly property int gap: Math.max(2, Math.round(thick * 0.24))
            readonly property int count: modelData.left + modelData.center + modelData.right
            readonly property int pad: Math.round((thick - block) / 2) + (modelData.floating ? 2 : 0)

            width: modelData.fill ? sketch.width - 2 * inset : count * block + (count - 1) * gap + 2 * pad
            height: thick
            x: modelData.fill ? inset : Math.round((sketch.width - width) / 2)
            y: modelData.edge === "top" ? inset : sketch.height - thick - inset
            radius: modelData.floating ? Math.round(thick * 0.3) : 0
            color: Kirigami.Theme.textColor
            opacity: modelData.hiding === "none" ? 0.9 : 0.5

            Row {
                x: panel.pad
                anchors.verticalCenter: parent.verticalCenter
                spacing: panel.gap
                Repeater {
                    model: panel.modelData.fill ? panel.modelData.left : 0
                    Rectangle { width: panel.block; height: panel.block; radius: 1; color: Kirigami.Theme.backgroundColor }
                }
            }
            Row {
                anchors.centerIn: parent
                spacing: panel.gap
                Repeater {
                    model: panel.modelData.fill ? panel.modelData.center : panel.count
                    Rectangle { width: panel.block; height: panel.block; radius: 1; color: Kirigami.Theme.backgroundColor }
                }
            }
            Row {
                anchors.right: parent.right
                anchors.rightMargin: panel.pad
                anchors.verticalCenter: parent.verticalCenter
                spacing: panel.gap
                Repeater {
                    model: panel.modelData.fill ? panel.modelData.right : 0
                    Rectangle { width: panel.block; height: panel.block; radius: 1; color: Kirigami.Theme.backgroundColor }
                }
            }
        }
    }
}
