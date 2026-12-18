// System-Seite, Teil „Zustand“ (seit 0.41): Platten, Dateisystem, Platz, gescheiterte Dienste, Sicherung.
// Ausgelagert aus SystemPage.qml (dort stehen Stand, Rückfrage und Selbsttest); `page` ist die Seite.
// Gelesen wird in mikos_cockpit_core::health – alles ohne Verwalterrechte.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

SysSection {
    id: section

    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page
    readonly property var health: page.health
    readonly property bool loaded: page.backend.healthJson.length > 0

    function tone(level) {
        return level === "bad" ? Kirigami.Theme.negativeTextColor : level === "warn" ? Kirigami.Theme.neutralTextColor
             : level === "ok" ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.disabledTextColor
    }

    visible: page.part === "zustand"
    heading: "Zustand"
    iconName: "dialog-ok-apply"
    iconFallback: "emblem-ok-symbolic"

    SysLine {
        visible: !section.loaded
        color: Kirigami.Theme.disabledTextColor
        text: "Wird gelesen …"
    }
    SysLine {
        visible: section.loaded
        font.weight: Font.DemiBold
        color: section.tone(section.health.level)
        text: section.health.level === "ok" ? "Alles in Ordnung – Platten, Dateisystem, Platz und Dienste zeigen nichts Auffälliges."
            : section.health.level === "bad" ? "Hier ist Handeln nötig:" : (section.health.findings.length === 1 ? "Ein Hinweis:" : section.health.findings.length + " Hinweise:")
    }
    Repeater {
        model: section.loaded ? section.health.findings : []

        delegate: SysLine {
            required property string modelData

            textFormat: Text.PlainText
            leftPadding: Kirigami.Units.largeSpacing
            text: "•  " + modelData
        }
    }

    // --- Platten: was sie über sich selbst sagen (SMART, über UDisks) ---
    Kirigami.Separator {
        Layout.fillWidth: true
        visible: section.loaded
    }
    SysLine {
        visible: section.loaded
        font.weight: Font.DemiBold
        text: "Platten"
    }
    Repeater {
        model: section.loaded ? section.health.disks : []

        delegate: ColumnLayout {
            id: disk

            required property var modelData

            Layout.fillWidth: true
            spacing: 0

            SysLine {
                textFormat: Text.PlainText
                text: disk.modelData.name + "  ·  " + page.human(disk.modelData.size)
                      + (disk.modelData.details.length > 0 ? "  ·  " + disk.modelData.details.join("  ·  ") : "")
            }
            SysLine {
                textFormat: Text.PlainText
                color: section.tone(disk.modelData.level)
                text: disk.modelData.summary
            }
        }
    }
    SysLine {
        visible: section.loaded && section.health.disks.length === 0
        color: Kirigami.Theme.disabledTextColor
        text: section.health.notes.length > 0 ? section.health.notes.join(" ") : "Keine fest eingebaute Platte gefunden."
    }

    // --- Dateisystem: Fehlerzähler von Btrfs und der Prüflauf ---
    Kirigami.Separator {
        Layout.fillWidth: true
        visible: section.loaded && (section.health.filesystems.length > 0 || section.health.scrub.available)
    }
    SysLine {
        visible: section.loaded && (section.health.filesystems.length > 0 || section.health.scrub.available)
        font.weight: Font.DemiBold
        text: "Dateisystem"
    }
    Repeater {
        model: section.loaded ? section.health.filesystems : []

        delegate: SysLine {
            required property var modelData

            textFormat: Text.PlainText
            color: modelData.errors > 0 ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
            text: modelData.name + ": " + (modelData.errors === 0 ? "keine Fehler gezählt" : modelData.counters.join(", "))
        }
    }
    RowLayout {
        Layout.fillWidth: true
        visible: section.loaded && section.health.scrub.available
        spacing: Kirigami.Units.smallSpacing

        SysLine {
            readonly property var scrub: section.health.scrub

            color: scrub.result === "errors" ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
            text: "Prüflauf: " + (scrub.running ? "läuft gerade"
                    : scrub.result === "ok" ? "zuletzt " + page.dayTime(scrub.last) + ", ohne Fehler"
                    : scrub.result === "errors" ? "zuletzt " + page.dayTime(scrub.last) + ", mit Fehlern (" + scrub.detail + ")"
                    : "noch kein Ergebnis im Journal")
                  + (scrub.timer ? (scrub.next > 0 ? " – der nächste " + page.dayTime(scrub.next) : " – monatlich eingeplant") : " – nicht eingeplant") + "."
        }
        PillButton {
            visible: page.can.change && page.can.scrub
            enabled: page.changeable && !section.health.scrub.running
            icon.name: "media-playback-start"
            text: "Jetzt prüfen …"
            onClicked: page.ask("pruefung-starten", [])
        }
        PillButton {
            visible: page.can.change && page.can.scrub
            enabled: page.changeable
            flat: true
            icon.name: section.health.scrub.timer ? "chronometer-pause" : "chronometer"
            text: section.health.scrub.timer ? "Nicht mehr monatlich …" : "Monatlich prüfen …"
            onClicked: page.ask("pruefung-timer", [section.health.scrub.timer ? "aus" : "an"])
        }
    }
    SysLine {
        visible: section.loaded && section.health.scrub.available
        color: Kirigami.Theme.disabledTextColor
        text: "Beim Prüflauf liest Btrfs alle Daten und vergleicht sie mit ihren Prüfsummen. So fallen beschädigte Daten auf, bevor man sie braucht – "
              + "reparieren kann er sie auf einer einzelnen Platte nicht. Die Fehlerzähler führt das Dateisystem selbst; sie bleiben über Neustarts erhalten."
    }

    // --- Platz ---
    Kirigami.Separator {
        Layout.fillWidth: true
        visible: section.loaded && section.health.space.length > 0
    }
    SysLine {
        visible: section.loaded && section.health.space.length > 0
        font.weight: Font.DemiBold
        text: "Platz"
    }
    Repeater {
        model: section.loaded ? section.health.space : []

        delegate: ColumnLayout {
            id: space

            required property var modelData

            Layout.fillWidth: true
            spacing: 0

            SysLine {
                text: space.modelData.label + " (" + space.modelData.mount + "): " + page.human(space.modelData.free) + " frei von " + page.human(space.modelData.size)
                      + " – " + Math.round(space.modelData.used * 100 / Math.max(1, space.modelData.size)) + " % belegt"
            }
            SysLine {
                visible: space.modelData.hint.length > 0
                color: section.tone(space.modelData.level)
                text: space.modelData.hint
            }
        }
    }

    // --- Gescheiterte Dienste ---
    Kirigami.Separator {
        Layout.fillWidth: true
        visible: section.loaded
    }
    SysLine {
        visible: section.loaded
        font.weight: Font.DemiBold
        text: "Dienste"
    }
    SysLine {
        visible: section.loaded && section.health.failed.length === 0
        text: "Kein Dienst ist gescheitert."
    }
    Repeater {
        model: section.loaded ? section.health.failed : []

        delegate: RowLayout {
            id: failedRow

            required property var modelData

            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            SysLine {
                textFormat: Text.PlainText
                color: Kirigami.Theme.neutralTextColor
                text: failedRow.modelData.unit + (failedRow.modelData.user ? " (deiner Sitzung)" : "")
                      + (failedRow.modelData.description.length > 0 ? " – " + failedRow.modelData.description : "")
            }
            PillButton {
                flat: true
                icon.name: "view-list-text"
                text: "Protokoll"
                Accessible.name: "Protokoll zeigen: " + failedRow.modelData.unit
                onClicked: page.showText(failedRow.modelData.unit, "Die letzten Zeilen aus dem Journal seit dem Start.", page.backend.unitLog(failedRow.modelData.unit))
            }
        }
    }
    SysLine {
        visible: section.loaded && section.health.failed.length > 0
        color: Kirigami.Theme.disabledTextColor
        text: "Ein gescheiterter Dienst ist nicht immer ein Schaden – manche scheitern einmal beim Start und werden nicht gebraucht. Das Protokoll sagt, woran es lag; "
              + "nach einem Neustart ist die Liste wieder leer, wenn es ein einmaliger Fehler war."
    }

    // --- Sicherung der eigenen Daten (Kup) ---
    Kirigami.Separator {
        Layout.fillWidth: true
        visible: section.loaded && section.health.backup.available
    }
    SysLine {
        visible: section.loaded && section.health.backup.available
        font.weight: Font.DemiBold
        text: "Sicherung der eigenen Daten"
    }
    RowLayout {
        Layout.fillWidth: true
        visible: section.loaded && section.health.backup.available
        spacing: Kirigami.Units.smallSpacing

        SysLine {
            color: section.health.backup.level === "ok" ? Kirigami.Theme.textColor : Kirigami.Theme.neutralTextColor
            text: section.health.backup.summary + (section.health.backup.configured
                    ? " (" + (section.health.backup.plans === 1 ? "1 Sicherungsplan" : section.health.backup.plans + " Sicherungspläne") + ")" : "")
        }
        PillButton {
            icon.name: "kup"
            text: section.health.backup.configured ? "Sicherung öffnen" : "Sicherung einrichten"
            onClicked: {
                if (!page.backend.openSettings("sicherung")) {
                    page.showText("Sicherung", "", "Die Systemeinstellungen ließen sich nicht öffnen. Die Sicherung steht dort unter „Sicherung“ (Kup).")
                }
            }
        }
    }
    SysLine {
        visible: section.loaded && section.health.backup.available
        color: Kirigami.Theme.disabledTextColor
        text: "Snapshots halten den Stand des Systems fest – auf derselben Platte und ohne deine eigenen Dateien. Gegen einen Schaden an der Platte oder "
              + "einen verlorenen Rechner hilft nur eine Sicherung auf einen anderen Datenträger. Kup (in den Systemeinstellungen) sichert nach Zeitplan auf eine "
              + "externe Platte oder ein Netzlaufwerk."
    }
}
