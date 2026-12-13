// Vela (seit 0.16): die zweite Desktop-Umgebung von MikOS installieren und entfernen. Gelesen wird
// in app/src/vela.rs bzw. desktop_studio_core::vela. Vela kommt als zusätzliche Sitzung, Plasma
// bleibt. Erfüllt der Rechner die Voraussetzungen nicht (x86-64-v3, Vulkan 1.4, Kernel ab 6.5),
// bleibt „Installieren“ gesperrt (Mike, 11.12.). Alles, was etwas ändert, zeigt vorher, was
// geschieht, und läuft über das Werkzeug system-aendern (Passwort eines Verwalters).
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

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

    // Ein Merkmal in einem abgerundeten Feld
    component Chip: Rectangle {
        id: chip

        property alias text: chipLabel.text
        property color tone: Kirigami.Theme.positiveTextColor

        implicitWidth: chipLabel.implicitWidth + Kirigami.Units.largeSpacing * 2
        implicitHeight: chipLabel.implicitHeight + Kirigami.Units.smallSpacing * 2
        radius: height / 2
        color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, tone, 0.18)

        QQC2.Label {
            id: chipLabel

            anchors.centerIn: parent
            color: chip.tone
            font.weight: Font.DemiBold
        }
    }

    // Ein Bereich als Karte: Symbol, Überschrift, darunter der Inhalt
    component Section: Kirigami.AbstractCard {
        id: section

        property string heading
        property string iconName
        property string iconFallback: "preferences-desktop"
        default property alias content: body.data

        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.alignment: Qt.AlignTop

        contentItem: ColumnLayout {
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Kirigami.Icon {
                    Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                    Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                    source: section.iconName
                    fallback: section.iconFallback
                }
                Kirigami.Heading {
                    Layout.fillWidth: true
                    level: 3
                    text: section.heading
                    wrapMode: Text.WordWrap
                }
            }
            ColumnLayout {
                id: body

                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing
            }
            Item {
                Layout.fillHeight: true
            }
        }
    }

    // Ein Text in voller Breite, der umbricht
    component Line: QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
    }

    // Eine Voraussetzung: Name links, Ergebnis rechts (grün, rot, oder grau, wenn unbekannt)
    component Status: RowLayout {
        id: status

        property string label
        property var check: page.none
        // nur zur Auskunft (sperrt nicht): nicht rot, sondern neutral
        property bool soft: false

        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        Kirigami.Icon {
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Kirigami.Units.iconSizes.small
            Layout.alignment: Qt.AlignTop
            source: status.check.ok ? "dialog-ok-apply" : !status.check.known || status.soft ? "dialog-information" : "dialog-cancel"
            color: status.check.ok ? Kirigami.Theme.positiveTextColor
                 : !status.check.known || status.soft ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.negativeTextColor
            isMask: true
        }
        QQC2.Label {
            Layout.preferredWidth: Kirigami.Units.gridUnit * 6
            Layout.alignment: Qt.AlignTop
            text: status.label
        }
        QQC2.Label {
            Layout.fillWidth: true
            text: status.check.detail
            wrapMode: Text.WordWrap
            color: status.check.ok || status.soft || !status.check.known ? Kirigami.Theme.textColor : Kirigami.Theme.negativeTextColor
        }
    }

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
            Section {
                heading: "Vela"
                iconName: "vela"
                iconFallback: "preferences-desktop-display"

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
                Line {
                    visible: page.installed
                    color: Kirigami.Theme.disabledTextColor
                    text: "Fassung " + (page.info.installed ?? "")
                          + ((page.info.stand ?? "").length > 0 ? "\nStand des Forks: " + page.info.stand : "")
                }
                Line {
                    visible: page.installed && (page.info.available ?? "").length > 0 && page.info.available !== page.info.installed
                    color: Kirigami.Theme.neutralTextColor
                    text: "In der Paketquelle liegt " + (page.info.available ?? "") + " – kommt mit dem nächsten Update."
                }
                Line {
                    visible: !page.installed && (page.info.available ?? "").length > 0
                    color: Kirigami.Theme.disabledTextColor
                    text: "In der MikOS-Paketquelle: " + (page.info.available ?? "")
                          + ((page.info.installedSize ?? "").length > 0 ? " (Installationsgröße " + page.info.installedSize + ")" : "")
                }
                Line {
                    visible: !page.installed && page.info.installable === true && (page.info.toInstall ?? []).length > 0
                    text: page.others.length > 0
                          ? "Dazu kämen " + page.others.length + (page.others.length === 1 ? " Paket" : " Pakete") + ": "
                            + page.others.map(i => i.name).join(", ") + " – zusammen " + page.mib(page.downloadBytes) + " herunterzuladen."
                          : "Herunterzuladen: " + page.mib(page.downloadBytes) + "."
                }
                Repeater {
                    model: !page.installed && page.info.installable !== true ? (page.info.blocked ?? []) : []

                    delegate: Line {
                        required property string modelData

                        color: Kirigami.Theme.negativeTextColor
                        text: modelData
                    }
                }
                Line {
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

                    QQC2.Button {
                        visible: !page.installed && page.can.change
                        enabled: page.changeable && page.info.installable === true
                        icon.name: "run-build-install"
                        text: "Vela installieren"
                        onClicked: page.ask("vela-installieren")
                    }
                    QQC2.Button {
                        visible: page.installed && page.can.logout
                        icon.name: "system-log-out"
                        text: "Abmelden …"
                        onClicked: {
                            if (!page.backend.logout()) {
                                page.planError = "Der Abmelden-Dialog ließ sich nicht öffnen (dbus-send fehlt)."
                            }
                        }
                    }
                    QQC2.Button {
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
            Section {
                heading: "Voraussetzungen"
                iconName: "dialog-ok-apply"
                iconFallback: "checkmark"

                Status {
                    label: "Prozessor"
                    check: page.info.cpu ?? page.none
                }
                Status {
                    label: "Grafik"
                    check: page.info.gpu ?? page.none
                }
                Status {
                    label: "Kernel"
                    check: page.info.kernel ?? page.none
                }
                Status {
                    label: "Ton"
                    check: page.info.sound ?? page.none
                    soft: true
                }
                Line {
                    Layout.topMargin: Kirigami.Units.smallSpacing
                    color: Kirigami.Theme.disabledTextColor
                    text: "Vela braucht einen Prozessor mit x86-64-v3 (etwa ab 2017), eine Grafikkarte mit Vulkan 1.4 "
                          + "(AMD oder Intel ab Mesa 25, NVIDIA ab Treiber 570) und PipeWire mit WirePlumber für den Ton. "
                          + "Ohne Prozessor oder Grafik startet die Sitzung nicht – dann bleibt „Installieren“ gesperrt."
                }
            }

            // --- Gut zu wissen -----------------------------------------------------------------------
            Section {
                heading: "Gut zu wissen"
                iconName: "help-about"

                Line {
                    text: "• Updates kommen mit der MikOS-Paketquelle, wie alles andere (sudo pacman -Syu). Velas eigener Updater ist abgeschaltet."
                }
                Line {
                    text: "• Nach einem Qt-Update wird Vela neu gebaut; bis das neue Paket da ist, kann Vela kurz nicht starten – dann Plasma wählen."
                }
                Line {
                    text: "• Vor dem Installieren und Entfernen entsteht ein Snapshot; über das Bootmenü geht es zurück."
                }
                Line {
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
