// Ein Abschnitt einer Seite: die Überschrift mit Icon über der Karte, darin der Inhalt in Zeilen. Seit 0.46 für alle
// Seiten (vorher je einer für System, Drucker, Vela und AppImages).
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

ColumnLayout {
    id: section

    property string heading
    // ein einfarbiges Icon (Linien, keine gefüllten Ordner)
    property string iconName
    property string iconFallback
    // Zustand des Bereichs als Punkt neben der Überschrift (leer: keiner)
    property string level
    // Die Karte füllt die Höhe der Zeile: für Karten, die nebeneinander stehen
    property bool fill: false
    // Knöpfe rechts neben der Überschrift
    property alias trailing: extra.data
    default property alias content: body.data

    // Den Abschnitt kurz hervorheben (die Suche springt hierher)
    function flash() {
        flashAnimation.restart()
    }

    Layout.fillWidth: true
    Layout.fillHeight: fill
    Layout.alignment: Qt.AlignTop
    Layout.preferredWidth: Kirigami.Units.gridUnit * 20
    spacing: Kirigami.Units.smallSpacing

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        SectionHeading {
            Layout.preferredWidth: 0
            text: section.heading
            iconName: section.iconName
            iconFallback: section.iconFallback
            level: section.level
        }
        RowLayout {
            id: extra

            spacing: Kirigami.Units.smallSpacing
        }
    }
    Card {
        id: card

        Layout.fillWidth: true
        Layout.fillHeight: section.fill
        Layout.preferredWidth: 0

        contentItem: ColumnLayout {
            spacing: 0

            ColumnLayout {
                id: body

                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing * 1.5
            }
            Item {
                visible: section.fill
                Layout.fillHeight: true
            }
        }

        Rectangle {
            anchors.fill: parent
            radius: Kirigami.Units.gridUnit * 0.8
            color: "transparent"
            border.width: 2
            border.color: Kirigami.Theme.highlightColor
            opacity: 0
            visible: opacity > 0

            SequentialAnimation on opacity {
                id: flashAnimation

                running: false

                NumberAnimation {
                    to: 1
                    duration: Kirigami.Units.shortDuration
                }
                PauseAnimation {
                    duration: 1200
                }
                NumberAnimation {
                    to: 0
                    duration: Kirigami.Units.veryLongDuration
                }
            }
        }
    }
}
