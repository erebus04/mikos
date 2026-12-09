// Zeigt den Ausschnitt eines Bildes, wie er auf einem Bildschirm mit dem Seitenverhältnis
// `targetAspect` (Höhe durch Breite) zu sehen wäre. Rechnet wie crop_rect in der Programmlogik:
// Ist das Bild höher als nötig, füllt es die Breite und `offset` schiebt es zwischen oben (−1) und
// unten (1); ist es breiter, entsprechend zwischen links und rechts.
import QtQuick
import org.kde.kirigami as Kirigami

Item {
    id: crop

    property url source
    property real targetAspect: 9 / 16
    property real offset: 0
    // Breite, in der das Bild höchstens eingelesen wird (spart Speicher bei großen Fotos)
    property int decodeWidth: 960
    readonly property bool ready: image.status === Image.Ready
    // Lässt sich der Ausschnitt verschieben? Nein, wenn das Bild genau passt.
    readonly property bool movable: ready && Math.abs(image.aspect - targetAspect) > 0.005

    implicitWidth: Kirigami.Units.gridUnit * 16
    implicitHeight: width * targetAspect
    clip: true

    Rectangle {
        anchors.fill: parent
        color: Kirigami.Theme.alternateBackgroundColor
    }

    Image {
        id: image

        readonly property real aspect: implicitWidth > 0 ? implicitHeight / implicitWidth : crop.targetAspect
        readonly property bool tall: aspect >= crop.targetAspect

        source: crop.source
        asynchronous: true
        cache: true
        sourceSize.width: crop.decodeWidth
        width: tall ? crop.width : crop.height / aspect
        height: tall ? crop.width * aspect : crop.height
        x: tall ? 0 : (crop.width - width) / 2 * (1 + crop.offset)
        y: tall ? (crop.height - height) / 2 * (1 + crop.offset) : 0
        visible: status === Image.Ready
    }

    Kirigami.Icon {
        anchors.centerIn: parent
        width: Kirigami.Units.iconSizes.large
        height: width
        visible: image.status === Image.Error || image.status === Image.Null
        source: "image-missing"
        fallback: "dialog-warning"
    }
}
