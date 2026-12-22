// Vela (seit 0.16): die zweite Desktop-Umgebung von MikOS installieren und entfernen. Gelesen wird
// in app/src/vela.rs bzw. mikos_cockpit_core::vela. Vela kommt als zusätzliche Sitzung, Plasma
// bleibt. Erfüllt der Rechner die Voraussetzungen nicht (x86-64-v3, Vulkan 1.4, Kernel ab 6.5),
// bleibt „Installieren“ gesperrt (Mike, 11.12.). Alles, was etwas ändert, zeigt vorher, was
// geschieht, und läuft über das Werkzeug system-aendern (Passwort eines Verwalters).
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    // Die Verbindung zur Programmlogik (app/src/vela.rs)
    readonly property VelaInfo backend: VelaInfo {}
    readonly property var info: JSON.parse(backend.stateJson.length > 0 ? backend.stateJson : "{}")
    readonly property bool loaded: backend.stateJson.length > 0
    readonly property bool installed: (info.installed ?? "").length > 0
    readonly property var can: info.can ?? ({ change: false, logout: false })
    readonly property var none: ({ ok: false, known: false, detail: "" })
    // Knöpfe, die etwas ändern: nur mit Werkzeug, nicht während etwas läuft
    readonly property bool changeable: can.change && !backend.working && !backend.busy

    property string askedKind: ""
    property var askedPlan: ({})
    property string planError: ""

    // Erst zeigen, dann tun: den Plan holen und die Rückfrage öffnen.
    function ask(kind) {
        const plan = JSON.parse(backend.planFor(kind))
        backend.dismissResult()
        if (!plan.ok) {
            planError = plan.error
            return
        }
        planError = ""
        askedKind = kind
        askedPlan = plan
        confirmDialog.open()
    }

    function confirmAsked() {
        confirmDialog.close()
        backend.run(askedKind)
    }

    // Stufe einer Voraussetzung für StatusRow: erfüllt, nicht erfüllt, unbekannt
    function grade(check) {
        return check.ok ? "ok" : check.known ? "bad" : "info"
    }

    function mib(bytes) {
        return (bytes / 1024 / 1024).toLocaleString(Qt.locale("de_DE"), "f", 1) + " MiB"
    }

    readonly property var others: (info.toInstall ?? []).filter(i => i.name !== "mikos-vela")
    readonly property real downloadBytes: (info.toInstall ?? []).reduce((sum, i) => sum + i.size, 0)

    // Für den Selbsttest: was die Seite gelesen hat, in einer Zeile.
    function selfTestSummary() {
        const mark = c => c.ok ? "ja" : c.known ? "nein" : "unbekannt"
        return "installiert: " + (installed ? info.installed : "nein")
               + ", Paketquelle: " + ((info.available ?? "").length > 0 ? info.available : "fehlt")
               + ", Prozessor: " + mark(info.cpu ?? none) + ", Grafik: " + mark(info.gpu ?? none)
               + ", Kernel: " + mark(info.kernel ?? none)
               + ", installierbar: " + (info.installable ? "ja (" + (info.toInstall ?? []).length + " Pakete)" : "nein")
    }

    // Für den Selbsttest: die beiden Rückfragen in einer Zeile.
    function selfTestPlans() {
        return ["vela-installieren", "vela-entfernen"].map(k => {
            const plan = JSON.parse(backend.planFor(k))
            return k + ": " + (plan.ok ? plan.title : plan.error)
        }).join(" | ")
    }

    // Für den Selbsttest: die Rückfrage zum Installieren öffnen.
    function selfTestAskInstall() {
        // wie ein Klick auf den Knopf: nicht, solange er gesperrt ist
        if (installed ? info.running === true : info.installable !== true) {
            return false
        }
        ask(installed ? "vela-entfernen" : "vela-installieren")
        return confirmDialog.opened || confirmDialog.visible
    }

    // Für den Selbsttest: die offene Rückfrage als Bild (das Element des Dialogs) und in Worten.
    readonly property Item confirmView: confirmDialog.contentItem ? confirmDialog.contentItem.parent : null
    function selfTestConfirmText() {
        return confirmDialog.title + " / " + confirmDialog.subtitle.replace(/\n+/g, " / ")
    }

    // Vom Hauptfenster gerufen, wenn es wieder nach vorn kommt.
    // Das Einlesen kostet hier etwas: Main.qml liest beim Wiederkommen nur neu ein, wenn der
    // Stand älter als eine halbe Minute ist.
    readonly property bool costlyRefresh: true

    function refreshFromSystem() {
        backend.load()
    }

    title: "Vela"
    Component.onCompleted: backend.load()

    actions: [
        Kirigami.Action {
            text: "Neu einlesen"
            icon.name: "view-refresh"
            enabled: !page.backend.busy && !page.backend.working
            onTriggered: page.backend.load()
        }
    ]





    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: Kirigami.Theme.disabledTextColor
                text: "Vela ist eine eigenständige Desktop-Umgebung für Wayland – mit eigener Leiste, eigenem Dateimanager "
                      + "und eigenen Einstellungen. Sie kommt als zusätzliche Sitzung dazu; Plasma bleibt, wie es ist, und "
                      + "im Anmeldebildschirm wählst du, womit du startest. Vela ist Beta-Software."
            }
            QQC2.BusyIndicator {
                Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                running: page.backend.busy
                visible: running
            }
        }

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.backend.working
            type: Kirigami.MessageType.Information
            text: page.askedKind === "vela-entfernen" ? "Vela wird entfernt …" : "Vela wird installiert … das kann ein paar Minuten dauern."
        }
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.backend.resultText.length > 0 && !page.backend.working
            type: page.backend.resultOk ? Kirigami.MessageType.Positive : Kirigami.MessageType.Error
            text: page.backend.resultText
            // nicht showCloseButton: Das setzte „visible“ fest und die nächste Meldung bliebe unsichtbar
            actions: [
                Kirigami.Action {
                    text: "Schließen"
                    icon.name: "dialog-close"
                    onTriggered: page.backend.dismissResult()
                }
            ]
        }
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.planError.length > 0
            type: Kirigami.MessageType.Warning
            text: page.planError
            actions: [
                Kirigami.Action {
                    text: "Schließen"
                    icon.name: "dialog-close"
                    onTriggered: page.planError = ""
                }
            ]
        }
        Repeater {
            model: page.info.notes ?? []

            delegate: Kirigami.InlineMessage {
                required property string modelData

                Layout.fillWidth: true
                visible: true
                type: Kirigami.MessageType.Warning
                text: modelData
            }
        }

        GridLayout {
            Layout.fillWidth: true
            visible: page.loaded
            columns: page.width >= Kirigami.Units.gridUnit * 46 ? 2 : 1
            rowSpacing: Kirigami.Units.largeSpacing
            columnSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: true

            // --- Vela: installiert oder nicht --------------------------------------------------------
            PageSection {
                fill: true
                heading: "Vela"
                iconName: "computer"

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    QQC2.Label {
                        Layout.fillWidth: true
                        font.weight: Font.DemiBold
                        wrapMode: Text.WordWrap
                        text: page.installed ? "Installiert" : "Nicht installiert"
                    }
                    Chip {
                        visible: page.info.running === true
                        text: "läuft gerade"
                    }
                }
                BodyText {
                    visible: page.installed
                    color: Kirigami.Theme.disabledTextColor
                    text: "Fassung " + (page.info.installed ?? "")
                          + ((page.info.stand ?? "").length > 0 ? "\nStand des Forks: " + page.info.stand : "")
                }
                BodyText {
                    visible: page.installed && (page.info.available ?? "").length > 0 && page.info.available !== page.info.installed
                    color: Kirigami.Theme.neutralTextColor
                    text: "In der Paketquelle liegt " + (page.info.available ?? "") + " – kommt mit dem nächsten Update."
                }
                BodyText {
                    visible: !page.installed && (page.info.available ?? "").length > 0
                    color: Kirigami.Theme.disabledTextColor
                    text: "In der MikOS-Paketquelle: " + (page.info.available ?? "")
                          + ((page.info.installedSize ?? "").length > 0 ? " (Installationsgröße " + page.info.installedSize + ")" : "")
                }
                BodyText {
                    visible: !page.installed && page.info.installable === true && (page.info.toInstall ?? []).length > 0
                    text: page.others.length > 0
                          ? "Dazu kämen " + page.others.length + (page.others.length === 1 ? " Paket" : " Pakete") + ": "
                            + page.others.map(i => i.name).join(", ") + " – zusammen " + page.mib(page.downloadBytes) + " herunterzuladen."
                          : "Herunterzuladen: " + page.mib(page.downloadBytes) + "."
                }
                Repeater {
                    model: !page.installed && page.info.installable !== true ? (page.info.blocked ?? []) : []

                    delegate: BodyText {
                        required property string modelData

                        color: Kirigami.Theme.negativeTextColor
                        text: modelData
                    }
                }
                BodyText {
                    visible: page.installed
                    text: page.info.running === true && page.info.session === "Vela"
                          ? "Du bist gerade in Vela angemeldet."
                          : "Zum Ausprobieren: abmelden und im Anmeldebildschirm die Sitzung „Vela“ wählen. Zurück geht es genauso mit „Plasma“."
                }
                Flow {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 0
                    Layout.topMargin: Kirigami.Units.smallSpacing
                    spacing: Kirigami.Units.smallSpacing

                    PillButton {
                        visible: !page.installed && page.can.change
                        enabled: page.changeable && page.info.installable === true
                        icon.name: "run-build-install"
                        text: "Vela installieren"
                        onClicked: page.ask("vela-installieren")
                    }
                    PillButton {
                        visible: page.installed && page.can.logout
                        icon.name: "system-log-out"
                        text: "Abmelden"
                        onClicked: {
                            if (!page.backend.logout()) {
                                page.planError = "Der Abmelden-Dialog ließ sich nicht öffnen (dbus-send fehlt)."
                            }
                        }
                    }
                    PillButton {
                        visible: page.installed && page.can.change
                        enabled: page.changeable && page.info.running !== true
                        flat: true
                        icon.name: "edit-delete"
                        text: "Vela entfernen"
                        onClicked: page.ask("vela-entfernen")
                    }
                }
            }

            // --- Voraussetzungen ---------------------------------------------------------------------
            PageSection {
                fill: true
                heading: "Voraussetzungen"
                iconName: "dialog-ok-apply"
                iconFallback: "checkmark"

                StatusRow {
                    label: "Prozessor"
                    readonly property var check: page.info.cpu ?? page.none
                    value: check.detail
                    level: page.grade(check)
                    labelWidth: Kirigami.Units.gridUnit * 6
                }
                StatusRow {
                    label: "Grafik"
                    readonly property var check: page.info.gpu ?? page.none
                    value: check.detail
                    level: page.grade(check)
                    labelWidth: Kirigami.Units.gridUnit * 6
                }
                StatusRow {
                    label: "Kernel"
                    readonly property var check: page.info.kernel ?? page.none
                    value: check.detail
                    level: page.grade(check)
                    labelWidth: Kirigami.Units.gridUnit * 6
                }
                StatusRow {
                    label: "Ton"
                    readonly property var check: page.info.sound ?? page.none
                    value: check.detail
                    // nur zur Auskunft: sperrt nicht
                    level: check.ok ? "ok" : "info"
                    labelWidth: Kirigami.Units.gridUnit * 6
                }
                BodyText {
                    Layout.topMargin: Kirigami.Units.smallSpacing
                    color: Kirigami.Theme.disabledTextColor
                    text: "Vela braucht einen Prozessor mit x86-64-v3 (etwa ab 2017), eine Grafikkarte mit Vulkan 1.4 "
                          + "(AMD oder Intel ab Mesa 25, NVIDIA ab Treiber 570) und PipeWire mit WirePlumber für den Ton. "
                          + "Ohne Prozessor oder Grafik startet die Sitzung nicht – dann bleibt „Installieren“ gesperrt."
                }
            }

            // --- Gut zu wissen -----------------------------------------------------------------------
            PageSection {
                fill: true
                heading: "Gut zu wissen"
                iconName: "help-about"

                BodyText {
                    text: "• Updates kommen mit der MikOS-Paketquelle, wie alles andere (sudo pacman -Syu). Velas eigener Updater ist abgeschaltet."
                }
                BodyText {
                    text: "• Nach einem Qt-Update wird Vela neu gebaut; bis das neue Paket da ist, kann Vela kurz nicht starten – dann Plasma wählen."
                }
                BodyText {
                    text: "• Vor dem Installieren und Entfernen entsteht ein Snapshot; über das Bootmenü geht es zurück."
                }
                BodyText {
                    text: "• Deine Einstellungen von Vela liegen in ~/.config/vela und bleiben beim Entfernen."
                }
            }
        }
    }

    // Erst zeigen, dann tun
    Kirigami.PromptDialog {
        id: confirmDialog

        title: page.askedPlan.title ?? ""
        subtitle: (page.askedPlan.lines ?? []).map(l => "• " + l).join("\n")
                  + ((page.askedPlan.note ?? "").length > 0 ? "\n\n" + page.askedPlan.note : "")
                  + "\n\nDanach fragt das System nach dem Passwort eines Verwalters."
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: confirmDialog.close()
            },
            Kirigami.Action {
                text: page.askedPlan.confirm ?? "Ausführen"
                icon.name: "dialog-ok-apply"
                onTriggered: page.confirmAsked()
            }
        ]
    }
}
