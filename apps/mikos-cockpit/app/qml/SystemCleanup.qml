// System-Seite, Teil „Aufräumen“. Ausgelagert aus SystemPage.qml (dort stehen Stand, Rückfrage
// und Selbsttest); `page` ist die Seite.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

PageSection {
    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page

    visible: page.part === "cleanup"
    heading: "Aufräumen"
    iconName: "edit-clear-all-symbolic"
    iconFallback: "edit-clear-all"

    BodyText {
        font.weight: Font.DemiBold
        text: page.cleanup.orphans.length === 0
            ? "Keine verwaisten Pakete"
            : (page.cleanup.orphans.length === 1 ? "1 verwaistes Paket" : page.cleanup.orphans.length + " verwaiste Pakete")
              + " (" + page.human(page.cleanup.orphansBytes) + ")"
    }
    BodyText {
        visible: page.cleanup.orphans.length > 0
        color: Kirigami.Theme.disabledTextColor
        text: "Als Abhängigkeit installiert, aber von keinem Paket mehr gebraucht."
    }
    Repeater {
        model: page.showAllOrphans ? page.cleanup.orphans : page.cleanup.orphans.slice(0, 6)

        delegate: SysItemRow {
            id: orphanRow

            required property var modelData

            QQC2.CheckBox {
                visible: page.can.change
                enabled: page.changeable
                checked: page.isSelected(orphanRow.modelData.name)
                onToggled: page.select(orphanRow.modelData.name, checked)
                QQC2.ToolTip.text: "Zum Entfernen auswählen"
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
            }
            QQC2.Label {
                Layout.fillWidth: true
                elide: Text.ElideRight
                text: orphanRow.modelData.name + "  " + orphanRow.modelData.version
                      + (orphanRow.modelData.description.length > 0 ? " – " + orphanRow.modelData.description : "")
            }
            QQC2.Label {
                color: Kirigami.Theme.disabledTextColor
                text: page.human(orphanRow.modelData.size)
            }
        }
    }
    RowLayout {
        Layout.fillWidth: true
        visible: page.cleanup.orphans.length > 0
        spacing: Kirigami.Units.smallSpacing

        PillButton {
            visible: page.can.change
            enabled: page.changeable && page.selectedOrphans.length > 0
            icon.name: "edit-delete-remove"
            text: page.selectedOrphans.length === 0 ? "Ausgewählte entfernen"
                : "Ausgewählte entfernen (" + page.selectedOrphans.length + ")"
            onClicked: page.ask("verwaiste", page.selectedOrphans)
        }
        PillButton {
            visible: page.can.change
            enabled: page.changeable
            flat: true
            text: page.selectedOrphans.length === page.cleanup.orphans.length ? "Keine auswählen" : "Alle auswählen"
            onClicked: page.selectedOrphans = page.selectedOrphans.length === page.cleanup.orphans.length
                       ? [] : page.cleanup.orphans.map(o => o.name)
        }
        Item {
            Layout.fillWidth: true
        }
        PillButton {
            visible: page.cleanup.orphans.length > 6
            flat: true
            text: page.showAllOrphans ? "Weniger zeigen" : "Alle " + page.cleanup.orphans.length + " zeigen"
            onClicked: page.showAllOrphans = !page.showAllOrphans
        }
    }
    Kirigami.Separator {
        Layout.fillWidth: true
    }
    BodyText {
        font.weight: Font.DemiBold
        text: page.cleanup.cache
            ? "Paket-Zwischenspeicher: " + page.human(page.cleanup.cache.bytes) + " in "
              + (page.cleanup.cache.files === 1 ? "1 Paket" : page.cleanup.cache.files + " Paketen")
            : ""
    }
    BodyText {
        visible: !!page.cleanup.cache
        text: !page.cleanup.cache ? "" : page.cacheText(page.cleanup.cache)
    }
    BodyText {
        visible: !!page.cleanup.cache
        color: Kirigami.Theme.disabledTextColor
        text: !page.cleanup.cache ? ""
            : "Wöchentliches Aufräumen (paccache.timer): " + (page.cleanup.cache.timer ? "an" : "aus")
              + " · " + page.cleanup.cache.dirs.join(", ")
    }
    Flow {
        Layout.fillWidth: true
        Layout.preferredWidth: 0
        visible: page.can.change && !!page.cleanup.cache
        spacing: Kirigami.Units.smallSpacing

        PillButton {
            enabled: page.changeable && page.can.paccache && !!page.cleanup.cache
                     && page.cleanup.cache.oldBytes + page.cleanup.cache.goneBytes > 0
            icon.name: "edit-clear-all"
            text: "Zwischenspeicher aufräumen"
            onClicked: page.ask("zwischenspeicher", [])
        }
        PillButton {
            enabled: page.changeable && page.can.paccache
            flat: true
            icon.name: "chronometer"
            text: page.cleanup.cache && page.cleanup.cache.timer ? "Wöchentlich: ausschalten" : "Wöchentlich aufräumen einschalten"
            onClicked: page.ask("timer", [page.cleanup.cache && page.cleanup.cache.timer ? "aus" : "an"])
        }
    }
    Kirigami.Separator {
        Layout.fillWidth: true
    }
    BodyText {
        readonly property var snap: page.cleanup.snapshots

        font.weight: Font.DemiBold
        text: !snap ? ""
            : snap.state === "ok" ? (snap.count === 0 ? "Keine Snapshots" : snap.count + " Snapshots")
            : snap.state === "missing" ? "Snapshots: snapper ist nicht installiert"
            : snap.state === "denied" ? "Snapshots: nur mit Verwalterrechten lesbar"
            : "Snapshots: nicht lesbar"
    }
    BodyText {
        readonly property var snap: page.cleanup.snapshots

        visible: text.length > 0
        color: Kirigami.Theme.disabledTextColor
        text: !snap ? ""
            : snap.state === "ok" && snap.count > 0 ? "Ältester vom " + snap.oldest + " Uhr, jüngster vom " + snap.newest + " Uhr"
            : snap.state === "denied" ? "Die Liste zeigt „sudo snapper list“; die Snapshots stehen auch im Bootmenü."
              + (page.can.change ? "" : " Mit dem Werkzeug von MikOS Cockpit zeigt sie auch diese Seite.")
            : snap.state === "error" ? snap.note
            : ""
    }
}
