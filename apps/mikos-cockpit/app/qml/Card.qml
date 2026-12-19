// Eine Karte im Stil von MikOS (Entwurf F): ohne Rahmen, großer Radius, ruhige Fläche. Ersetzt
// Kirigami.AbstractCard – dieselben Eigenschaften, soweit die Seiten sie brauchen: contentItem,
// showClickFeedback, clicked, highlighted.
import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

QQC2.ItemDelegate {
    id: card

    // anklickbar: reagiert auf Zeiger und Tastatur
    property bool showClickFeedback: false
    readonly property color surface: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.055)

    padding: Kirigami.Units.largeSpacing * 2
    // Der Stil von Plasma rückt die Fläche eines ItemDelegate ein; dann stünde die Karte nicht auf einer Kante mit
    // dem Text der Seite (seit 0.42: Fläche bis an den Rand des Elements)
    leftInset: 0
    rightInset: 0
    topInset: 0
    bottomInset: 0
    hoverEnabled: showClickFeedback
    focusPolicy: showClickFeedback ? Qt.StrongFocus : Qt.NoFocus

    background: Rectangle {
        radius: Kirigami.Units.gridUnit * 0.8
        color: card.highlighted ? Kirigami.ColorUtils.linearInterpolation(card.surface, Kirigami.Theme.highlightColor, 0.22)
             : card.showClickFeedback && card.down ? Kirigami.ColorUtils.linearInterpolation(card.surface, Kirigami.Theme.textColor, 0.10)
             : card.showClickFeedback && card.hovered ? Kirigami.ColorUtils.linearInterpolation(card.surface, Kirigami.Theme.textColor, 0.05)
             : card.surface
        border.width: card.visualFocus ? 2 : 0
        border.color: Kirigami.Theme.focusColor
    }
}
