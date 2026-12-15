// System-Seite, Teil „Aktualisierungen“. Ausgelagert aus SystemPage.qml (dort stehen Stand, Rückfrage
// und Selbsttest); `page` ist die Seite.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

SysSection {
    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page

    visible: page.part === "updates"
    heading: "Aktualisierungen"
    iconName: "system-software-update"
    iconFallback: "update-none"

    // AppImages aktualisieren sich nicht mit dem System – der Weg dorthin
    RowLayout {
        Layout.fillWidth: true
        visible: page.appImageUpdates > 0
        spacing: Kirigami.Units.smallSpacing

        SysLine {
            text: (page.appImageUpdates === 1 ? "Für 1 AppImage gibt es eine neuere Fassung" : "Für " + page.appImageUpdates + " AppImages gibt es neuere Fassungen")
                  + " – sie werden unter Software › AppImages eingespielt."
        }
        PillButton {
            icon.name: "go-next"
            text: "AppImages öffnen"
            onClicked: page.openAppImages()
        }
    }

    SysLine {
        text: page.updates.lastUpgradeText.length > 0
            ? "Zuletzt vollständig aktualisiert am " + page.updates.lastUpgradeText + " Uhr"
              + (page.updates.lastUpgrade > 0 ? " – " + page.ago(page.updates.lastUpgrade) : "")
              + " (" + (page.updates.lastUpgradePackages === 1 ? "1 Paket" : page.updates.lastUpgradePackages + " Pakete") + ")."
            : "Im Protokoll von pacman steht keine vollständige Aktualisierung."
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        PillButton {
            text: page.backend.checking ? "Suche läuft …" : "Nach Updates suchen"
            icon.name: "system-software-update"
            QQC2.ToolTip.text: "Die Paketlisten in einen eigenen Ordner laden und vergleichen – braucht das Netz, ändert nichts am System"
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
            enabled: !page.backend.checking
            onClicked: page.backend.checkUpdates()
        }
        QQC2.BusyIndicator {
            Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
            Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
            running: page.backend.checking
            visible: running
        }
        Item {
            Layout.fillWidth: true
        }
    }
    SysLine {
        visible: page.backend.checked && !page.backend.checking
        font.weight: Font.DemiBold
        color: page.pending.length > 0 ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.textColor
        text: page.backend.updatesMessage
    }
    Repeater {
        model: page.showAllPending ? page.pending : page.pending.slice(0, 8)

        delegate: SysLine {
            required property var modelData

            text: modelData.name + "  " + modelData.from + " → " + modelData.to
            elide: Text.ElideRight
            wrapMode: Text.NoWrap
        }
    }
    PillButton {
        visible: page.pending.length > 8
        flat: true
        text: page.showAllPending ? "Weniger zeigen" : "Alle " + page.pending.length + " zeigen"
        onClicked: page.showAllPending = !page.showAllPending
    }
    PillButton {
        visible: page.pending.length > 0 && page.can.change
        enabled: page.changeable
        icon.name: "system-software-update"
        text: "Jetzt aktualisieren"
        onClicked: page.ask("aktualisieren", page.pending.map(p => p.name))
    }
    SysLine {
        color: Kirigami.Theme.disabledTextColor
        text: "Die Suche lädt die Paketlisten in einen eigenen Ordner und ändert nichts am System. "
              + "„Jetzt aktualisieren“ tut dasselbe wie „sudo pacman -Syu“ – mit Snapshot davor"
              + (page.can.flatpak ? " –, danach kommen die Flatpak-Apps dran." : ".")
    }
}
