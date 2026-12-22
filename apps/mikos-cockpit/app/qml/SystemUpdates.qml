// System-Seite, Teil „Updates“. Ausgelagert aus SystemPage.qml (dort stehen Stand, Rückfrage
// und Selbsttest); `page` ist die Seite.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

PageSection {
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

        BodyText {
            text: (page.appImageUpdates === 1 ? "Für 1 AppImage gibt es eine neuere Fassung" : "Für " + page.appImageUpdates + " AppImages gibt es neuere Fassungen")
                  + " – sie werden unter Software › AppImages eingespielt."
        }
        PillButton {
            icon.name: "go-next"
            text: "AppImages öffnen"
            onClicked: page.openAppImages()
        }
    }

    BodyText {
        text: page.updates.lastUpgradeText.length > 0
            ? "Zuletzt vollständig aktualisiert am " + page.updates.lastUpgradeText + " Uhr"
              + (page.updates.lastUpgrade > 0 ? " – " + page.ago(page.updates.lastUpgrade) : "")
              + " (" + (page.updates.lastUpgradePackages === 1 ? "1 Paket" : page.updates.lastUpgradePackages + " Pakete") + ")."
            : "Seit der Installation gab es noch kein Update."
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        PillButton {
            text: page.backend.checking ? "Suche läuft …" : "Nach Updates suchen"
            icon.name: "system-software-update"
            tip: "Die Paketlisten in einen eigenen Ordner laden und vergleichen – braucht das Netz, ändert nichts am System"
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
    BodyText {
        visible: page.backend.checked && !page.backend.checking
        font.weight: Font.DemiBold
        color: page.pending.length > 0 ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.textColor
        text: page.backend.updatesMessage
    }
    Repeater {
        model: page.showAllPending ? page.pending : page.pending.slice(0, 8)

        delegate: BodyText {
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
    // --- Update-Ampel: Was sagt die Probe zu genau diesen Fassungen? (Text aus dem Netz, nur angezeigt) ---
    BodyText {
        visible: (page.ampel.level ?? "").length > 0 && page.backend.checked && !page.backend.checking
        textFormat: Text.PlainText
        font.weight: Font.DemiBold
        color: page.ampel.level === "gruen" ? Kirigami.Theme.positiveTextColor
             : page.ampel.level === "gelb" ? Kirigami.Theme.neutralTextColor
             : page.ampel.level === "rot" ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
        text: "Update-Ampel: " + (page.ampel.summary ?? "")
    }
    Repeater {
        model: (page.ampel.level ?? "").length > 0 && page.backend.checked && !page.backend.checking ? (page.ampel.details ?? []) : []

        delegate: BodyText {
            required property string modelData

            textFormat: Text.PlainText
            leftPadding: Kirigami.Units.largeSpacing
            text: "•  " + modelData
        }
    }
    MoreText {
        visible: (page.ampel.level ?? "").length > 0 && page.backend.checked && !page.backend.checking
        brief: "Probe " + page.dayTime(page.ampel.when ?? 0)
               + (page.ampel.level === "rot" && (page.ampel.goodWhen ?? 0) > 0 ? ", zuletzt bestanden " + page.dayTime(page.ampel.goodWhen) : "")
               + " – eine frische Installation in einer VM, nicht dieser Rechner."
        details: "MikOS wird mehrmals am Tag mit dem aktuellen Stand von Arch Linux in eine VM installiert, gestartet und über die Tastatur "
                 + "angemeldet. Die Ampel ist eine Auskunft und sperrt nichts."
    }
    BodyText {
        visible: (page.ampel.note ?? "").length > 0 && page.backend.checked && !page.backend.checking
        textFormat: Text.PlainText
        color: Kirigami.Theme.disabledTextColor
        text: page.ampel.note ?? ""
    }
    // --- Was ist neu: was das Update an MikOS bringt, und was Arch Linux vorher meldet ---
    // Die Texte kommen aus dem Netz und werden nur angezeigt (reiner Text).
    Repeater {
        model: page.newsUpcoming

        delegate: ColumnLayout {
            id: coming

            required property var modelData

            Layout.fillWidth: true
            spacing: 0

            BodyText {
                textFormat: Text.PlainText
                font.weight: Font.DemiBold
                text: "Das bringt MikOS Cockpit " + coming.modelData.version + ": " + coming.modelData.title
            }
            Repeater {
                model: coming.modelData.points

                delegate: BodyText {
                    required property string modelData

                    textFormat: Text.PlainText
                    leftPadding: Kirigami.Units.largeSpacing
                    text: "•  " + modelData
                }
            }
        }
    }
    BodyText {
        visible: page.newsArch.length > 0
        font.weight: Font.DemiBold
        color: Kirigami.Theme.neutralTextColor
        text: page.newsArch.length === 1 ? "Arch Linux hat seit deinem letzten Update eine Meldung veröffentlicht – bitte vor dem Aktualisieren lesen:"
                                         : "Arch Linux hat seit deinem letzten Update " + page.newsArch.length + " Meldungen veröffentlicht – bitte vor dem Aktualisieren lesen:"
    }
    Repeater {
        model: page.newsArch

        delegate: RowLayout {
            id: archRow

            required property var modelData

            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            BodyText {
                textFormat: Text.PlainText
                elide: Text.ElideRight
                wrapMode: Text.NoWrap
                text: archRow.modelData.date + "  " + archRow.modelData.title
            }
            PillButton {
                flat: true
                icon.name: "internet-services"
                text: "Lesen"
                Accessible.name: "Meldung lesen: " + archRow.modelData.title
                onClicked: Qt.openUrlExternally(archRow.modelData.link)
            }
        }
    }
    MoreText {
        visible: page.newsArch.length > 0
        brief: "Steht dort „manual intervention“: erst lesen, dann aktualisieren."
        details: "Die Meldungen sind auf Englisch und öffnen sich im Browser (archlinux.org). Die meisten verlangen nichts."
    }
    BodyText {
        visible: (page.news.note ?? "").length > 0 && page.backend.checked && !page.backend.checking
        textFormat: Text.PlainText
        color: Kirigami.Theme.disabledTextColor
        text: page.news.note ?? ""
    }
    PillButton {
        visible: page.pending.length > 0 && page.can.change
        enabled: page.changeable
        icon.name: "system-software-update"
        text: page.ampel.level === "rot" ? "Trotzdem aktualisieren" : "Jetzt aktualisieren"
        onClicked: page.ask("aktualisieren", page.pending.map(p => p.item))
    }
    MoreText {
        brief: "Die Suche ändert nichts am System; „Jetzt aktualisieren“ legt vorher einen Snapshot an."
        details: "Die Suche lädt die Paketlisten in einen eigenen Ordner"
                 + (page.can.flatpak ? "; bei Flatpak fragt sie nur nach, was es Neues gibt. " : ". ")
                 + "Stehen Pakete an, fragt sie außerdem bei archlinux.org nach Meldungen, im Repo von MikOS nach der Update-Ampel und, "
                 + "für Pakete von MikOS, was sie bringen. „Jetzt aktualisieren“ tut dasselbe wie „sudo pacman -Syu“"
                 + (page.can.flatpak ? ", danach kommen die Flatpak-Apps dran. Stehen nur Updates für Flatpak-Apps aus, "
                                       + "die allein für dich installiert sind, geht es ohne Passwort." : ".")
    }

    // --- Nach dem Update: Neustart, Dienste in alter Fassung, abgelegte Einstellungsdateien (seit 0.40) ---
    Kirigami.Separator {
        Layout.fillWidth: true
        visible: afterUpdate.visible
    }
    BodyText {
        id: afterUpdate

        readonly property bool restart: page.kernels.reboot || page.followup.restart.length > 0

        visible: restart || page.followup.services.length > 0 || page.followup.leftovers.length > 0
        font.weight: Font.DemiBold
        text: "Nach dem Update"
    }
    BodyText {
        visible: afterUpdate.restart
        color: Kirigami.Theme.neutralTextColor
        text: (page.kernels.reboot ? "Neustart nötig: Der Kernel wurde aktualisiert"
                                     + (page.followup.restart.length > 0 ? ", außerdem " + page.followup.restart.join(", ") + "." : ".")
                                   : "Neustart empfohlen – seit dem Start aktualisiert: " + page.followup.restart.join(", ") + ".")
              + " Bis dahin läuft noch die Fassung von vor dem Update."
    }
    RowLayout {
        Layout.fillWidth: true
        visible: page.followup.services.length > 0
        spacing: Kirigami.Units.smallSpacing

        BodyText {
            text: (page.followup.services.length === 1 ? "1 Dienst läuft" : page.followup.services.length + " Dienste laufen")
                  + " noch in der Fassung von vor dem Update: " + page.followup.services.map(s => s.unit.replace(/\.service$/, "")).join(", ")
                  + (afterUpdate.restart ? ". Der Neustart des Rechners erledigt das mit." : ".")
        }
        PillButton {
            visible: page.can.change
            enabled: page.changeable
            icon.name: "view-refresh"
            text: page.followup.services.length === 1 ? "Dienst neu starten" : "Dienste neu starten"
            onClicked: page.ask("dienste-neustarten", page.followup.services.map(s => s.unit))
        }
    }
    BodyText {
        visible: page.followup.leftovers.length > 0
        text: (page.followup.leftovers.length === 1 ? "pacman hat 1 Einstellungsdatei abgelegt" : "pacman hat " + page.followup.leftovers.length + " Einstellungsdateien abgelegt")
              + " – deine Dateien gelten weiter:"
    }
    Repeater {
        model: page.followup.leftovers

        // schmales Fenster: die Knöpfe unter den Text (bis 0.45 blieb für ihn nur eine Spalte von wenigen Wörtern)
        delegate: GridLayout {
            id: leftRow

            required property var modelData

            Layout.fillWidth: true
            columns: page.width >= Kirigami.Units.gridUnit * 46 ? 2 : 1
            columnSpacing: Kirigami.Units.smallSpacing
            rowSpacing: 0

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                BodyText {
                    textFormat: Text.PlainText
                    elide: Text.ElideMiddle
                    wrapMode: Text.NoWrap
                    text: leftRow.modelData.path + (leftRow.modelData.when > 0 ? "  ·  " + page.ago(leftRow.modelData.when) : "")
                }
                BodyText {
                    color: Kirigami.Theme.disabledTextColor
                    text: leftRow.modelData.hint
                }
            }
            RowLayout {
                Layout.alignment: Qt.AlignRight
                spacing: Kirigami.Units.smallSpacing

                PillButton {
                    flat: true
                    icon.name: "vcs-diff"
                    text: leftRow.modelData.kind === "pacsave" ? "Ansehen" : "Unterschied"
                    Accessible.name: (leftRow.modelData.kind === "pacsave" ? "Ansehen: " : "Unterschied zeigen: ") + leftRow.modelData.path
                    onClicked: page.showDiff(leftRow.modelData)
                }
                PillButton {
                    visible: page.can.change && leftRow.modelData.adoptable
                    enabled: page.changeable
                    flat: true
                    icon.name: "dialog-ok-apply"
                    text: "Übernehmen"
                    Accessible.name: "Neue Vorlage übernehmen: " + leftRow.modelData.path
                    onClicked: page.ask("vorlage-uebernehmen", [leftRow.modelData.path])
                }
                PillButton {
                    visible: page.can.change
                    enabled: page.changeable
                    flat: true
                    icon.name: "edit-delete"
                    text: leftRow.modelData.kind === "pacsave" ? "Entfernen" : "Verwerfen"
                    Accessible.name: (leftRow.modelData.kind === "pacsave" ? "Entfernen: " : "Neue Vorlage verwerfen: ") + leftRow.modelData.path
                    onClicked: page.ask("vorlage-verwerfen", [leftRow.modelData.path])
                }
            }
        }
    }
    MoreText {
        visible: page.followup.leftovers.length > 0
        brief: "Nichts davon ist dringend."
        details: "Eine „.pacnew“ ist die neue Vorlage eines Pakets neben einer Datei, die auf diesem Rechner angepasst wurde; eine „.pacsave“ "
                 + "bleibt von einem entfernten Paket. Zusammenführen geht nur von Hand (im Terminal: sudo pacdiff)."
    }

    // --- Verlauf: die letzten Paketvorgänge aus dem Protokoll von pacman, mit dem Snapshot davor ---
    Kirigami.Separator {
        Layout.fillWidth: true
        visible: page.newsHistory.length > 0
    }
    BodyText {
        visible: page.newsHistory.length > 0
        font.weight: Font.DemiBold
        text: "Verlauf"
    }
    Repeater {
        model: page.showAllHistory ? page.newsHistory : page.newsHistory.slice(0, 4)

        delegate: RowLayout {
            id: past

            required property var modelData
            readonly property var parts: [
                modelData.upgraded > 0 ? modelData.upgraded + " aktualisiert" : "",
                modelData.installed > 0 ? modelData.installed + " installiert" : "",
                modelData.removed > 0 ? modelData.removed + " entfernt" : ""].filter(t => t.length > 0)

            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                BodyText {
                    text: past.modelData.date + " Uhr  ·  " + (past.modelData.full ? "Update" : "Paketvorgang") + "  ·  " + past.parts.join(", ")
                }
                BodyText {
                    visible: past.modelData.notable.length > 0
                    textFormat: Text.PlainText
                    color: Kirigami.Theme.disabledTextColor
                    elide: Text.ElideRight
                    wrapMode: Text.NoWrap
                    text: past.modelData.notable.join("  ·  ")
                }
            }
            PillButton {
                visible: past.modelData.snapshot > 0
                flat: true
                icon.name: "go-next"
                text: "Snapshot " + past.modelData.snapshot
                tip: "Der Snapshot unmittelbar vor diesem Vorgang – unter Snapshots lässt sich auf ihn zurückgehen"
                onClicked: page.showSnapshot(past.modelData.snapshot)
            }
        }
    }
    PillButton {
        visible: page.newsHistory.length > 4
        flat: true
        text: page.showAllHistory ? "Weniger zeigen" : "Alle " + page.newsHistory.length + " zeigen"
        onClicked: page.showAllHistory = !page.showAllHistory
    }
    BodyText {
        visible: page.newsHistory.length > 0
        color: Kirigami.Theme.disabledTextColor
        text: "Aus dem Protokoll von pacman. Steht ein Snapshot dabei, entstand er unmittelbar vor dem Vorgang; ältere räumt snapper mit der Zeit weg."
    }

    // --- Firmware (fwupd): UEFI/BIOS, SSDs, Docks – was der Hersteller bereitstellt ---
    Kirigami.Separator {
        Layout.fillWidth: true
        visible: page.can.firmware
    }
    BodyText {
        visible: page.can.firmware
        font.weight: Font.DemiBold
        text: "Firmware"
    }
    BodyText {
        visible: page.can.firmware
        color: page.firmware.length > 0 ? Kirigami.Theme.neutralTextColor
             : page.backend.firmwareMessage.length > 0 && !page.backend.firmwareChecked ? Kirigami.Theme.negativeTextColor
             : Kirigami.Theme.textColor
        text: page.backend.checking ? "Suche läuft …"
            : page.backend.firmwareMessage.length > 0
              ? page.backend.firmwareMessage + (page.backend.firmwareChecked && page.backend.firmwareWhen > 0
                    ? " Zuletzt gesucht " + page.ago(page.backend.firmwareWhen) + " um "
                      + new Date(page.backend.firmwareWhen * 1000).toLocaleTimeString(Qt.locale("de_DE"), "HH:mm") + " Uhr." : "")
            : "Noch nicht gesucht – „Nach Updates suchen“ fragt auch nach Firmware für die Geräte dieses Rechners."
    }
    Repeater {
        model: page.can.firmware ? page.firmware : []

        delegate: BodyText {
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
        text: "Firmware einspielen"
        onClicked: page.firmwareDialog.open()
    }
    MoreText {
        visible: page.can.firmware
        brief: "Firmware kommt vom Hersteller über fwupd; eingespielt wird nur nach Rückfrage."
        details: "Nicht jedes Gerät wird versorgt – steht hier nichts, bietet der Hersteller nichts an (Linux Vendor Firmware Service)."
    }
}
