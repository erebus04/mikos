// Übersicht: das eingestellte Aussehen, verglichen mit den Vorgaben von MikOS. Liest nur.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

Kirigami.ScrollablePage {
    id: page

    required property Studio studio
    // Zeilen aus der Programmlogik: [{ id, label, current, expected, state }]
    readonly property var rows: JSON.parse(studio.rowsJson)

    title: "Übersicht"

    actions: [
        Kirigami.Action {
            text: "Neu einlesen"
            icon.name: "view-refresh"
            onTriggered: page.studio.refresh()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: true
            // Abweichungen sind erlaubt, deshalb ein Hinweis und keine Warnung
            type: page.studio.mikos && page.studio.deviations === 0 ? Kirigami.MessageType.Positive
                : Kirigami.MessageType.Information
            text: !page.studio.mikos
                ? "Das ist kein MikOS-System (" + page.studio.systemName + "). Es gibt keine Vorgaben zum Vergleich; angezeigt wird, was eingestellt ist."
                : page.studio.deviations === 0
                    ? "Alles entspricht den Vorgaben von MikOS."
                    : (page.studio.deviations === 1 ? "Eine Einstellung weicht" : page.studio.deviations + " Einstellungen weichen")
                      + " von den Vorgaben von MikOS ab. Das ist erlaubt – eigene Einstellungen bleiben bei Updates erhalten."
        }

        Kirigami.AbstractCard {
            Layout.fillWidth: true

            contentItem: ColumnLayout {
                spacing: 0

                Repeater {
                    model: page.rows

                    delegate: ColumnLayout {
                        id: entry

                        required property var modelData
                        required property int index

                        Layout.fillWidth: true
                        spacing: 0

                        Kirigami.Separator {
                            Layout.fillWidth: true
                            visible: entry.index > 0
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            Layout.margins: Kirigami.Units.smallSpacing
                            spacing: Kirigami.Units.largeSpacing

                            Kirigami.Icon {
                                Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                                Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                                source: entry.modelData.state === "match" ? "emblem-ok-symbolic"
                                    : entry.modelData.state === "differs" ? "dialog-warning"
                                    : entry.modelData.state === "unset" ? "dialog-question"
                                    : "preferences-desktop-theme-global"
                                fallback: "dialog-information"
                            }

                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 0

                                QQC2.Label {
                                    Layout.fillWidth: true
                                    text: entry.modelData.label
                                    opacity: 0.7
                                    elide: Text.ElideRight
                                }
                                QQC2.Label {
                                    Layout.fillWidth: true
                                    text: entry.modelData.current.length > 0 ? entry.modelData.current : "nicht eingestellt"
                                    font.weight: Font.DemiBold
                                    elide: Text.ElideMiddle
                                }
                            }

                            QQC2.Label {
                                Layout.maximumWidth: page.width * 0.4
                                visible: entry.modelData.state === "differs" || entry.modelData.state === "unset"
                                text: "Vorgabe: " + entry.modelData.expected
                                color: Kirigami.Theme.neutralTextColor
                                elide: Text.ElideMiddle
                                horizontalAlignment: Text.AlignRight
                            }
                            QQC2.Label {
                                visible: entry.modelData.state === "match"
                                text: "entspricht der Vorgabe"
                                color: Kirigami.Theme.positiveTextColor
                            }
                        }
                    }
                }
            }
        }

        QQC2.Label {
            Layout.fillWidth: true
            visible: page.studio.mikos
            wrapMode: Text.WordWrap
            opacity: 0.7
            text: "Zurück zu den Vorgaben geht im Terminal mit „mikos-look“. Vorgaben-Datei: Fassung "
                  + (page.studio.defaultsVersion.length > 0 ? page.studio.defaultsVersion : "?")
                  + " · Desktop Studio " + page.studio.appVersion
        }
    }
}
