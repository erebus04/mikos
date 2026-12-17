// System-Seite, Teil „Updates“. Ausgelagert aus SystemPage.qml (dort stehen Stand, Rückfrage
// und Selbsttest); `page` ist die Seite.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

SysSection {
    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page

    visible: page.part === "updates"
    heading: "Updates"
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
            : "Im Protokoll von pacman steht kein vollständiges Update."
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

            // Paket: Name, alte → neue Fassung. Flatpak: Name der App, neue Fassung (wenn sie eine nennt), Art
            text: modelData.kind === "paket" ? modelData.name + "  " + modelData.from + " → " + modelData.to
                : (modelData.title.length > 0 ? modelData.title : modelData.name) + (modelData.to.length > 0 ? "  → " + modelData.to : "")
                  + (modelData.kind === "flatpak-eigen" ? "  ·  Flatpak, nur für dich" : "  ·  Flatpak")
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
        onClicked: page.ask("aktualisieren", page.pending.map(p => p.item))
    }
    SysLine {
        color: Kirigami.Theme.disabledTextColor
        text: "Die Suche lädt die Paketlisten in einen eigenen Ordner und ändert nichts am System"
              + (page.can.flatpak ? "; bei Flatpak fragt sie nur nach, was es Neues gibt. " : ". ")
              + "„Jetzt aktualisieren“ tut dasselbe wie „sudo pacman -Syu“ – mit Snapshot davor"
              + (page.can.flatpak ? " –, danach kommen die Flatpak-Apps dran. Stehen nur Updates für Flatpak-Apps aus, "
                                    + "die allein für dich installiert sind, geht es ohne Passwort." : ".")
    }

    // --- Firmware (fwupd): UEFI/BIOS, SSDs, Docks – was der Hersteller bereitstellt ---
    Kirigami.Separator {
        Layout.fillWidth: true
        visible: page.can.firmware
    }
    SysLine {
        visible: page.can.firmware
        font.weight: Font.DemiBold
        text: "Firmware"
    }
    SysLine {
        visible: page.can.firmware
        color: page.firmware.length > 0 ? Kirigami.Theme.neutralTextColor
             : page.backend.firmwareMessage.length > 0 && !page.backend.firmwareChecked ? Kirigami.Theme.negativeTextColor
             : Kirigami.Theme.textColor
        text: page.backend.checking ? "Suche läuft …"
            : page.backend.firmwareMessage.length > 0 ? page.backend.firmwareMessage
            : "Noch nicht gesucht – „Nach Updates suchen“ fragt auch nach Firmware für die Geräte dieses Rechners."
    }
    Repeater {
        model: page.can.firmware ? page.firmware : []

        delegate: SysLine {
            required property var modelData

            text: modelData.name + (modelData.vendor.length > 0 ? " (" + modelData.vendor + ")" : "") + "  "
                  + (modelData.from.length > 0 ? modelData.from : "?") + " → " + modelData.to
                  + (modelData.summary.length > 0 ? " – " + modelData.summary : "")
            elide: Text.ElideRight
            wrapMode: Text.NoWrap
        }
    }
    PillButton {
        visible: page.can.firmware && page.firmware.length > 0
        enabled: !page.backend.working && !page.backend.busy && !page.backend.checking
        icon.name: "system-software-update"
        text: "Firmware einspielen …"
        onClicked: page.askFirmware()
    }
    SysLine {
        visible: page.can.firmware
        color: Kirigami.Theme.disabledTextColor
        text: "Firmware kommt vom Hersteller über fwupd (Linux Vendor Firmware Service). Nicht jedes Gerät wird versorgt – "
              + "steht hier nichts, bietet der Hersteller nichts an. Eingespielt wird nur nach Rückfrage."
    }
}
