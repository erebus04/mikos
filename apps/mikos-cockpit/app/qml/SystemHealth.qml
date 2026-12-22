// System-Seite, Teil „Zustand“ (seit 0.41; seit 0.42 in Abschnitten): Platten, Dateisystem, Platz, gescheiterte
// Dienste, Sicherung – jeder Abschnitt mit einem Punkt in der Farbe seines Zustands. Ausgelagert aus SystemPage.qml;
// `page` ist die Seite. Gelesen wird in mikos_cockpit_core::health; ändern lässt sich nur der Prüflauf (über
// system-aendern), die Sicherung öffnet die Systemeinstellungen.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

// sehr breites Fenster: die Abschnitte zu zweit nebeneinander (SystemPage: wide)
GridLayout {
    id: part

    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page
    readonly property var health: page.health
    readonly property var areas: health.areas ?? ({})
    readonly property bool loaded: page.backend.healthJson.length > 0

    function tone(level) {
        return level === "bad" ? Kirigami.Theme.negativeTextColor : level === "warn" ? Kirigami.Theme.neutralTextColor
             : level === "ok" ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.disabledTextColor
    }

    Layout.fillWidth: true
    Layout.alignment: Qt.AlignTop
    visible: page.part === "zustand"
    columns: page.wide ? 2 : 1
    rowSpacing: Kirigami.Units.largeSpacing
    columnSpacing: Kirigami.Units.largeSpacing
    uniformCellWidths: true

    // --- Überblick ---
    PageSection {
        Layout.columnSpan: part.columns
        heading: "Zustand"
        iconName: "dialog-ok-apply"
        level: part.loaded ? part.health.level : ""

        BodyText {
            visible: !part.loaded
            color: Kirigami.Theme.disabledTextColor
            text: "Wird gelesen …"
        }
        BodyText {
            visible: part.loaded
            font.weight: Font.DemiBold
            color: part.tone(part.health.level)
            text: part.health.level === "ok" ? "Alles in Ordnung – Platten, Dateisystem, Platz und Dienste zeigen nichts Auffälliges."
                : part.health.level === "unknown" && part.health.live ? "Live-System: Hier zählt nur, was die Platten melden – alles andere gilt erst nach der Installation."
                : part.health.level === "unknown" ? "Nichts Auffälliges – aber nicht alles ließ sich lesen:"
                : part.health.level === "bad" ? "Hier ist Handeln nötig:"
                : (part.health.findings.length === 1 ? "Ein Hinweis:" : part.health.findings.length + " Hinweise:")
        }
        Repeater {
            model: part.loaded ? part.health.findings : []

            delegate: BodyText {
                required property var modelData

                textFormat: Text.PlainText
                leftPadding: Kirigami.Units.largeSpacing
                color: part.tone(modelData.level)
                text: "•  " + modelData.text
            }
        }
        Repeater {
            model: part.loaded ? part.health.notes : []

            delegate: BodyText {
                required property string modelData

                textFormat: Text.PlainText
                leftPadding: Kirigami.Units.largeSpacing
                color: Kirigami.Theme.disabledTextColor
                text: "•  " + modelData
            }
        }
    }

    // --- Platten: was sie über sich selbst sagen (SMART, über UDisks) ---
    PageSection {
        fill: part.columns > 1
        visible: part.loaded
        heading: "Platten"
        iconName: "drive-harddisk"
        level: part.areas.disks ?? ""

        Repeater {
            model: part.health.disks

            delegate: ColumnLayout {
                id: disk

                required property var modelData

                Layout.fillWidth: true
                spacing: 0

                BodyText {
                    textFormat: Text.PlainText
                    text: disk.modelData.name + "  ·  " + page.human(disk.modelData.size)
                          + (disk.modelData.details.length > 0 ? "  ·  " + disk.modelData.details.join("  ·  ") : "")
                }
                BodyText {
                    textFormat: Text.PlainText
                    color: part.tone(disk.modelData.level)
                    text: disk.modelData.summary
                }
            }
        }
        BodyText {
            visible: part.health.disks.length === 0
            color: Kirigami.Theme.disabledTextColor
            text: part.health.notes.length > 0 ? "Die Platten ließen sich nicht abfragen." : "Keine fest eingebaute Platte gefunden."
        }
    }

    // --- Dateisystem: Fehlerzähler von Btrfs und der Prüflauf ---
    PageSection {
        fill: part.columns > 1
        visible: part.loaded && (part.health.filesystems.length > 0 || part.health.scrub.available)
        heading: "Dateisystem"
        iconName: "view-list-tree"
        level: part.areas.filesystem ?? ""

        Repeater {
            model: part.health.filesystems

            delegate: BodyText {
                required property var modelData

                textFormat: Text.PlainText
                color: modelData.errors > 0 ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
                // Der Name ist die Bezeichnung des Dateisystems („MikOS“) oder schon „Btrfs …“ (ohne Bezeichnung)
                text: (modelData.name.startsWith("Btrfs ") ? modelData.name : "Btrfs „" + modelData.name + "“") + ": "
                      + (modelData.errors === 0 ? "keine Fehler gezählt" : modelData.counters.join(", "))
            }
        }
        RowLayout {
            Layout.fillWidth: true
            visible: part.health.scrub.available
            spacing: Kirigami.Units.smallSpacing

            BodyText {
                readonly property var scrub: part.health.scrub

                color: scrub.result === "errors" ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
                text: "Prüflauf: " + (scrub.running ? "läuft gerade"
                        : scrub.result === "ok" ? "zuletzt " + page.dayTime(scrub.last) + ", ohne Fehler"
                        : scrub.result === "errors" ? "zuletzt " + page.dayTime(scrub.last) + ", mit Fehlern (" + scrub.detail + ")"
                        : "noch kein Ergebnis im Journal")
                      + (scrub.timer ? (scrub.next > 0 ? " – der nächste " + page.dayTime(scrub.next) : " – monatlich eingeplant") : " – nicht eingeplant") + "."
            }
            PillButton {
                visible: page.can.change && page.can.scrub
                enabled: page.changeable && !part.health.scrub.running
                icon.name: "media-playback-start"
                text: "Jetzt prüfen"
                onClicked: page.ask("pruefung-starten", [])
            }
            PillButton {
                visible: page.can.change && page.can.scrub
                enabled: page.changeable
                flat: true
                icon.name: part.health.scrub.timer ? "chronometer-pause" : "chronometer"
                text: part.health.scrub.timer ? "Nicht mehr monatlich" : "Monatlich prüfen"
                onClicked: page.ask("pruefung-timer", [part.health.scrub.timer ? "aus" : "an"])
            }
        }
        MoreText {
            visible: part.health.scrub.available
            brief: "Beim Prüflauf liest Btrfs alle Daten und vergleicht sie mit ihren Prüfsummen."
            details: "So fallen beschädigte Daten auf, bevor man sie braucht – reparieren kann er sie auf einer einzelnen Platte nicht. "
                     + "Die Fehlerzähler führt das Dateisystem selbst; sie bleiben über Neustarts erhalten."
        }
    }

    // --- Platz: als Balken ---
    PageSection {
        fill: part.columns > 1
        visible: part.loaded && part.health.space.length > 0
        heading: "Platz"
        iconName: "disk-quota"
        iconFallback: "drive-multidisk"
        level: part.areas.space ?? ""

        Repeater {
            model: part.health.space

            delegate: ColumnLayout {
                id: space

                required property var modelData
                readonly property real share: Math.min(1, space.modelData.used / Math.max(1, space.modelData.size))

                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    BodyText {
                        text: space.modelData.label + "  ·  " + space.modelData.mount
                    }
                    QQC2.Label {
                        text: page.human(space.modelData.free) + " frei von " + page.human(space.modelData.size)
                        color: Kirigami.Theme.disabledTextColor
                    }
                }
                // der Balken: belegt in der Farbe des Zustands
                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: Kirigami.Units.smallSpacing * 1.5
                    radius: height / 2
                    color: Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(Kirigami.Theme.textColor, 0.12))
                    Accessible.role: Accessible.ProgressBar
                    Accessible.name: space.modelData.label + ": " + Math.round(space.share * 100) + " % belegt"

                    Rectangle {
                        width: parent.width * space.share
                        height: parent.height
                        radius: parent.radius
                        color: space.modelData.level === "ok" ? Kirigami.Theme.highlightColor : part.tone(space.modelData.level)
                    }
                }
                BodyText {
                    visible: space.modelData.hint.length > 0
                    color: part.tone(space.modelData.level)
                    text: space.modelData.hint
                }
            }
        }
    }

    // --- Gescheiterte Dienste ---
    PageSection {
        fill: part.columns > 1
        visible: part.loaded
        heading: "Dienste"
        iconName: "system-run"
        level: part.areas.services ?? ""

        BodyText {
            visible: part.health.failed.length === 0
            text: "Kein Dienst ist gescheitert."
        }
        Repeater {
            model: part.health.failed

            delegate: RowLayout {
                id: failedRow

                required property var modelData

                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                BodyText {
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
                    onClicked: page.showUnitLog(failedRow.modelData.unit)
                }
            }
        }
        MoreText {
            visible: part.health.failed.length > 0
            brief: "Ein gescheiterter Dienst ist nicht immer ein Schaden."
            details: "Manche scheitern einmal beim Start und werden nicht gebraucht. Das Protokoll sagt, woran es lag; nach einem Neustart "
                     + "ist die Liste wieder leer, wenn es ein einmaliger Fehler war."
        }
    }

    // --- Sicherung der eigenen Daten (Kup) ---
    PageSection {
        fill: part.columns > 1
        visible: part.loaded && part.health.backup.available
        heading: "Sicherung der eigenen Daten"
        iconName: "document-save"
        level: part.areas.backup ?? ""

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            BodyText {
                color: part.health.backup.level === "ok" ? Kirigami.Theme.textColor : Kirigami.Theme.neutralTextColor
                text: part.health.backup.summary + (part.health.backup.configured
                        ? " (" + (part.health.backup.plans === 1 ? "1 Sicherungsplan" : part.health.backup.plans + " Sicherungspläne") + ")" : "")
            }
            PillButton {
                // ein einfarbiges Icon: Das Icon von Kup ist ein farbiges Programm-Icon und würde zur Fläche
                icon.name: "document-save"
                text: part.health.backup.configured ? "Sicherung öffnen" : "Sicherung einrichten"
                onClicked: {
                    if (!page.backend.openSettings("sicherung")) {
                        page.showText("Sicherung", "", "Die Systemeinstellungen ließen sich nicht öffnen. Die Sicherung steht dort unter „Sicherung“ (Kup).")
                    }
                }
            }
        }
        MoreText {
            brief: "Snapshots schützen das System, nicht deine Dateien vor einem Schaden an der Platte."
            details: "Snapshots liegen auf derselben Platte und ohne deine eigenen Dateien. Gegen einen Schaden an der Platte oder einen "
                     + "verlorenen Rechner hilft nur eine Sicherung auf einen anderen Datenträger. Kup (in den Systemeinstellungen) sichert "
                     + "nach Zeitplan auf eine externe Platte oder ein Netzlaufwerk."
        }
    }
}
