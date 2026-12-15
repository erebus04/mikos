// Ein Bereich der System-Seite. Baustein von SystemPage.qml und ihren Teilen (System*.qml).
// Ein Bereich (Entwurf F): die Überschrift klein über der Karte, darin der Inhalt in Zeilen
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

ColumnLayout {
    id: section

    property string heading
    // früher das Symbol neben der Überschrift; die Bereiche nennen es weiter, gezeigt wird es nicht mehr
    property string iconName
    property string iconFallback
    default property alias content: body.data

    Layout.fillWidth: true
    Layout.alignment: Qt.AlignTop
    // Feste Wunschbreite: Die Breite des Bereichs darf nicht von seinem Inhalt abhängen. Ein Flow
    // meldet als Wunschbreite, was er bei seiner jetzigen Breite belegt – hinge der Bereich
    // daran, schaukelten sich beide auf (breit → eine Zeile → breiter Wunsch → …), und die
    // Seite fror beim Anordnen ein (Mikes Notebook, 12.12.2026: fünf Paket-Felder).
    Layout.preferredWidth: Kirigami.Units.gridUnit * 20
    spacing: Kirigami.Units.smallSpacing

    QQC2.Label {
        Layout.fillWidth: true
        Layout.preferredWidth: 0
        Layout.leftMargin: Kirigami.Units.smallSpacing
        elide: Text.ElideRight
        font.pointSize: Kirigami.Theme.smallFont.pointSize
        font.capitalization: Font.AllUppercase
        font.weight: Font.DemiBold
        font.letterSpacing: 0.5
        color: Kirigami.Theme.disabledTextColor
        text: section.heading
        Accessible.role: Accessible.Heading
    }
    Card {
        Layout.fillWidth: true
        Layout.preferredWidth: 0

        contentItem: ColumnLayout {
            id: body

            spacing: Kirigami.Units.smallSpacing * 1.5
        }
    }
}
