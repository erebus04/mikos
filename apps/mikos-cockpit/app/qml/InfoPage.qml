// Info (über das Logo oben links): Fassung, Tastenkürzel, Verweise, Lizenz und der Bericht für die Fehlersuche. Bis 0.45
// die fertige Seite von Kirigami (AboutPage) – die zeigte die Tastenkürzel nicht an und sah anders aus als der Rest.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    // Die Verbindung zur Programmlogik (app/src/backend.rs)
    required property var studio

    // Der Benutzer möchte den Bericht für die Fehlersuche in der Zwischenablage haben.
    signal copyRequested(string text)

    readonly property string repo: "https://github.com/erebus04/mikos"
    readonly property var keys: [
        ["Strg + K", "Einstellung oder Seite suchen"],
        ["Strg + 1 … 6", "die Reiter der Reihe nach"],
        ["Strg + Tab", "nächster Unterreiter, mit Umschalt der vorige"],
        ["Strg + F", "ins Suchfeld der Seite (Software, Fundstücke)"],
        ["F5", "die offene Seite neu einlesen"],
        ["Esc", "Dialog schließen, zurück aus einer App"],
        ["Strg + Q", "MikOS Cockpit beenden"]
    ]

    title: "Info"

    actions: [
        Kirigami.Action {
            text: "Bericht kopieren"
            icon.name: "edit-copy"
            tooltip: "Fassung, Sitzung, erkannte Leisten und die Übersicht als Text in die Zwischenablage legen – zum Weitergeben, wenn etwas nicht stimmt"
            onTriggered: page.copyRequested(page.studio.diagnosis())
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Card {
            Layout.fillWidth: true

            contentItem: GridLayout {
                columns: page.width >= Kirigami.Units.gridUnit * 44 ? 3 : 2
                columnSpacing: Kirigami.Units.gridUnit
                rowSpacing: Kirigami.Units.largeSpacing

                Kirigami.Icon {
                    Layout.preferredWidth: Kirigami.Units.iconSizes.huge
                    Layout.preferredHeight: Kirigami.Units.iconSizes.huge
                    source: "mikos-cockpit"
                    fallback: "mikos-logo"
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    Kirigami.Heading {
                        Layout.fillWidth: true
                        level: 1
                        font.weight: Font.Bold
                        text: "MikOS Cockpit " + page.studio.appVersion
                    }
                    BodyText {
                        text: "Aussehen, Software und System von MikOS verwalten."
                    }
                    BodyText {
                        color: Kirigami.Theme.disabledTextColor
                        text: page.studio.systemName + (page.studio.mikos ? " · Vorgaben, Fassung " + page.studio.defaultsVersion : " · kein MikOS-System, deshalb ohne Vorgaben")
                    }
                }
                Flow {
                    Layout.columnSpan: page.width >= Kirigami.Units.gridUnit * 44 ? 1 : 2
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 20
                    Layout.fillWidth: page.width < Kirigami.Units.gridUnit * 44
                    layoutDirection: page.width >= Kirigami.Units.gridUnit * 44 ? Qt.RightToLeft : Qt.LeftToRight
                    spacing: Kirigami.Units.smallSpacing

                    PillButton {
                        icon.name: "internet-services"
                        text: "MikOS bei GitHub"
                        tip: page.repo
                        onClicked: Qt.openUrlExternally(page.repo)
                    }
                    PillButton {
                        icon.name: "edit-comment"
                        text: "Problem melden"
                        tip: "Öffnet die Meldungen im Browser. Den Bericht („Bericht kopieren“ oben rechts) am besten mit einfügen."
                        onClicked: Qt.openUrlExternally(page.repo + "/issues")
                    }
                }
            }
        }

        GridLayout {
            Layout.fillWidth: true
            columns: page.width >= Kirigami.Units.gridUnit * 46 ? 2 : 1
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: true

            PageSection {
                heading: "Tastenkürzel"
                iconName: "view-list-details"
                fill: true

                Repeater {
                    model: page.keys

                    delegate: RowLayout {
                        id: keyRow

                        required property var modelData

                        Layout.fillWidth: true
                        spacing: Kirigami.Units.largeSpacing

                        Item {
                            Layout.preferredWidth: Kirigami.Units.gridUnit * 6
                            implicitHeight: keyCap.implicitHeight

                            Rectangle {
                                id: keyCap

                                implicitWidth: keyLabel.implicitWidth + Kirigami.Units.largeSpacing * 1.5
                                implicitHeight: keyLabel.implicitHeight + Kirigami.Units.smallSpacing
                                radius: Kirigami.Units.cornerRadius
                                color: Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(Kirigami.Theme.textColor, 0.12))

                                QQC2.Label {
                                    id: keyLabel

                                    anchors.centerIn: parent
                                    font.weight: Font.DemiBold
                                    text: keyRow.modelData[0]
                                }
                            }
                        }
                        BodyText {
                            text: keyRow.modelData[1]
                        }
                    }
                }
            }
            PageSection {
                heading: "Bausteine und Lizenz"
                iconName: "help-about"
                fill: true

                BodyText {
                    text: "Freie Software unter der GNU General Public License, Version 3 oder neuer: Sie darf weitergegeben und verändert "
                        + "werden und kommt ohne Gewährleistung."
                }
                BodyText {
                    color: Kirigami.Theme.disabledTextColor
                    text: "© 2026 erebus04 und Mitwirkende"
                }
                BodyText {
                    // was Kirigami über seine Umgebung weiß: KDE Frameworks, Qt, Fenstersystem
                    text: "Gebaut mit " + Array.from(Kirigami.Settings.information).filter(t => /^(KDE|Qt)/.test(t)).map(t => t.replace(/ \(.*\)$/, "")).concat(["Rust", "cxx-qt"]).join(", ") + "."
                }
                BodyText {
                    color: Kirigami.Theme.disabledTextColor
                    text: "Der Lizenztext und die Lizenzen der eingebauten Bausteine liegen unter /usr/share/licenses/mikos-cockpit."
                }
                PillButton {
                    flat: true
                    icon.name: "internet-services"
                    text: "Was in MikOS von wem stammt"
                    tip: page.repo + "/blob/main/docs/LIZENZEN.md"
                    onClicked: Qt.openUrlExternally(page.repo + "/blob/main/docs/LIZENZEN.md")
                }
            }
        }
    }
}
