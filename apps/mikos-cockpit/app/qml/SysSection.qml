// Ein Bereich der System-Seite: die Überschrift mit Icon über der Karte, darin der Inhalt in Zeilen. Baustein von
// SystemPage.qml und ihren Teilen (System*.qml); die Überschrift ist dieselbe wie auf den anderen Seiten
// (SectionHeading.qml).
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

ColumnLayout {
    id: section

    property string heading
    property string iconName
    property string iconFallback
    // Zustand des Bereichs als Punkt neben der Überschrift (leer: keiner)
    property string level
    default property alias content: body.data

    Layout.fillWidth: true
    Layout.alignment: Qt.AlignTop
    Layout.preferredWidth: Kirigami.Units.gridUnit * 20
    spacing: Kirigami.Units.smallSpacing

    SectionHeading {
        Layout.preferredWidth: 0
        text: section.heading
        iconName: section.iconName
        iconFallback: section.iconFallback
        level: section.level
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
