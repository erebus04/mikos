// System-Seite, Teil „Paketquellen“. Ausgelagert aus SystemPage.qml (dort stehen Stand, Rückfrage
// und Selbsttest); `page` ist die Seite.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

SysSection {
    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page

    visible: page.part === "sources"
    heading: "Paketquellen"
    iconName: "folder-download"
    iconFallback: "package-x-generic"

    SysLine {
        font.weight: Font.DemiBold
        text: page.sources.active.length === 0 ? "Keine Paketquellen gefunden" : "Woher pacman Pakete holt"
    }
    Flow {
        Layout.fillWidth: true
        Layout.preferredWidth: 0
        visible: page.sources.active.length > 0
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: page.sources.active

            delegate: SysChip {
                required property string modelData

                text: modelData
                tone: page.sources.offers.some(o => o.id === modelData && !o.official) ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.positiveTextColor
            }
        }
    }
    SysLine {
        visible: page.sources.active.length > 1
        color: Kirigami.Theme.disabledTextColor
        text: "In dieser Reihenfolge: Gibt es ein Paket in mehreren Quellen, gilt die Fassung der vorderen."
    }
    Kirigami.Separator {
        Layout.fillWidth: true
        visible: page.sources.offers.length > 0
    }
    SysLine {
        visible: page.sources.offers.length > 0
        color: Kirigami.Theme.disabledTextColor
        text: "Zusätzliche Quellen (auf Wunsch):"
    }
    Repeater {
        model: page.sources.offers

        delegate: SysItemBlock {
            id: offer

            required property var modelData

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                QQC2.Label {
                    font.weight: Font.DemiBold
                    text: offer.modelData.name
                }
                SysChip {
                    text: offer.modelData.enabled ? "eingebunden" : "aus"
                    tone: offer.modelData.enabled ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.disabledTextColor
                }
                Item {
                    Layout.fillWidth: true
                }
                PillButton {
                    visible: page.can.change && !offer.modelData.enabled
                    enabled: page.changeable
                    icon.name: "list-add"
                    text: "Einbinden"
                    onClicked: page.ask("quelle-einbinden", [offer.modelData.id])
                }
                PillButton {
                    visible: page.can.change && offer.modelData.enabled && offer.modelData.ours
                    enabled: page.changeable
                    icon.name: "list-remove"
                    text: "Austragen"
                    onClicked: page.ask("quelle-entfernen", [offer.modelData.id])
                }
            }
            SysLine {
                text: offer.modelData.about
            }
            SysLine {
                color: Kirigami.Theme.disabledTextColor
                text: offer.modelData.enabled && !offer.modelData.ours
                    ? "Von Hand in /etc/pacman.conf eingetragen – das bleibt, wie es ist."
                    : offer.modelData.warning
            }
        }
    }
}
