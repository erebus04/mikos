// Ein Zeichen aus den Symbolen von MikOS: Linien im Raster 64×64 (wie branding/symbole/zeichen.py),
// in der Farbe, die der Knopf gerade braucht. Ohne Bilddateien, deshalb in jeder Größe scharf.
// Teil des Anmeldebildschirms von MikOS, GPL-3.0-or-later.
import QtQuick
import QtQuick.Shapes

Item {
    id: zeichen
    property string pfad: ""
    property color farbe: "#d8dee9"
    property real staerke: 5.5
    implicitWidth: 20
    implicitHeight: 20

    Shape {
        width: 64
        height: 64
        preferredRendererType: Shape.CurveRenderer
        transform: Scale { xScale: zeichen.width / 64; yScale: zeichen.height / 64 }
        ShapePath {
            strokeColor: zeichen.farbe
            strokeWidth: zeichen.staerke
            fillColor: "transparent"
            capStyle: ShapePath.RoundCap
            joinStyle: ShapePath.RoundJoin
            PathSvg { path: zeichen.pfad }
        }
    }
}
