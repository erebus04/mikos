// Drucker (seit 0.15): Druckdienst, eingerichtete und gefundene Drucker. Gelesen wird in
// app/src/printers.rs bzw. mikos_cockpit_core::printers. Grundsatz: erst ohne Treiber, dann mit –
// Drucker, die AirPrint oder IPP Everywhere können, richtet die Seite selbst ein; braucht einer
// einen Treiber, führt der Weg in die Druckereinstellungen von KDE. Alles, was etwas ändert, zeigt
// vorher, was geschieht, und läuft über das Werkzeug system-aendern (Passwort eines Verwalters).
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    // Die Verbindung zur Programmlogik (app/src/printers.rs)
    readonly property PrinterInfo backend: PrinterInfo {}
    readonly property var info: JSON.parse(backend.stateJson.length > 0 ? backend.stateJson : "{}")
    readonly property bool loaded: backend.stateJson.length > 0
    readonly property var base: info.base ?? ({ packages: [], missing: [], cups: "", cupsBoot: false, avahi: "", avahiBoot: false, mdns: false, fix: false })
    readonly property var queues: info.queues ?? []
    readonly property var found: info.found ?? []
    readonly property var can: info.can ?? ({ change: false, settings: false, testpage: false })
    // Knöpfe, die etwas ändern: nur mit Werkzeug, nicht während etwas läuft
    readonly property bool changeable: can.change && !backend.working && !backend.busy

    // der Eingriff, nach dem die Rückfrage gerade fragt
    property string askedKind: ""
    property var askedItems: []
    property var askedPlan: ({})
    // Fehler beim Vorbereiten einer Rückfrage
    property string planError: ""

    // Erst zeigen, dann tun: den Plan holen und die Rückfrage öffnen.
    function ask(kind, items) {
        const plan = JSON.parse(backend.planFor(kind, JSON.stringify(items)))
        backend.dismissResult()
        if (!plan.ok) {
            planError = plan.error
            return
        }
        planError = ""
        askedKind = kind
        askedItems = items
        askedPlan = plan
        confirmDialog.open()
    }

    function confirmAsked() {
        confirmDialog.close()
        backend.run(askedKind, JSON.stringify(askedItems))
    }

    function openSettings() {
        if (!backend.openSettings()) {
            planError = "Die Druckereinstellungen ließen sich nicht öffnen (kcmshell6 oder systemsettings fehlt)."
        }
    }

    function packageVersion(name) {
        const p = base.packages.find(p => p.name === name)
        return p ? p.version : ""
    }

    // Zustand eines Bausteins: Text und ob er in Ordnung ist
    function cupsText() {
        switch (base.cups) {
        case "läuft": return [base.cupsBoot ? "läuft" : "läuft – nach einem Neustart aus", base.cupsBoot]
        case "bereit": return [base.cupsBoot ? "bereit, startet bei Bedarf" : "bereit – nach einem Neustart aus", base.cupsBoot]
        case "aus": return ["aus", false]
        case "fehlt": return ["nicht installiert", false]
        default: return ["Zustand unbekannt", true]
        }
    }
    function avahiText() {
        switch (base.avahi) {
        case "an": return [base.avahiBoot ? "an" : "an – nach einem Neustart aus", base.avahiBoot]
        case "aus": return ["aus – Drucker im Netz werden nicht gefunden", false]
        case "fehlt": return ["avahi ist nicht installiert", false]
        default: return ["Zustand unbekannt", true]
        }
    }

    // Für den Selbsttest: was die Seite gelesen hat, in einer Zeile.
    function selfTestSummary() {
        return "Druckdienst " + base.cups + (base.cupsBoot ? "" : " (nicht ab Start)")
               + ", Suche " + base.avahi + ", einzurichten: " + (base.fix ? "ja" : "nein")
               + ", eingerichtet: " + (queues.length === 0 ? "keine" : queues.map(q => q.name + (q.default ? " (Standard)" : "")
                                                                                     + (q.driverless ? " ohne Treiber" : " mit Treiber")).join(", "))
               + ", gefunden: " + (found.length === 0 ? "keine" : found.map(f => f.model + " [" + f.connection + ", "
                   + (f.queue.length > 0 ? "eingerichtet" : f.driverless && f.uri.length > 0 ? "ohne Treiber" : "Treiber nötig") + "]").join(", "))
    }

    // Für den Selbsttest: die Rückfragen, die es auf dieser Seite geben kann, in einer Zeile.
    function selfTestPlans() {
        const kinds = [["drucken-einrichten", [], ""]]
                      .concat(found.map(f => ["drucker-einrichten", [f.id], f.model]))
                      .concat(queues.map(q => ["drucker-entfernen", [q.name], q.name]))
        return kinds.map(k => {
            const plan = JSON.parse(backend.planFor(k[0], JSON.stringify(k[1])))
            return k[0] + (k[2].length > 0 ? " " + k[2] : "") + ": " + (plan.ok ? plan.title : plan.error)
        }).join(" | ")
    }

    // Für den Selbsttest: den ersten Drucker, der ohne Treiber geht, zum Einrichten vorschlagen.
    function selfTestAskSetup() {
        const f = found.find(f => f.queue.length === 0 && f.driverless && f.uri.length > 0)
        if (!f) {
            return false
        }
        ask("drucker-einrichten", [f.id])
        return confirmDialog.opened || confirmDialog.visible
    }

    // Für den Selbsttest: eine Testseite an den ersten eingerichteten Drucker.
    function selfTestTestPage() {
        if (queues.length === 0 || !can.testpage) {
            return false
        }
        backend.testPage(queues[0].name)
        return true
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

    title: "Drucker"
    Component.onCompleted: backend.load()

    actions: [
        Kirigami.Action {
            text: "Neu suchen"
            icon.name: "view-refresh"
            enabled: !page.backend.busy && !page.backend.working
            onTriggered: page.backend.load()
        },
        Kirigami.Action {
            text: "Druckereinstellungen"
            icon.name: "configure"
            visible: page.can.settings
            onTriggered: page.openSettings()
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
    component Section: Card {
        id: section

        property string heading
        property string iconName
        // falls das Icon-Theme das Symbol nicht hat
        property string iconFallback: "document-print"
        default property alias content: body.data

        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.alignment: Qt.AlignTop
        // feste Wunschbreite: siehe SystemPage (Karte und Flow schaukeln sich sonst auf)
        Layout.preferredWidth: Kirigami.Units.gridUnit * 20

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

    // Ein Baustein der Grundausstattung: Name links, Zustand rechts (grün oder rot)
    component Status: RowLayout {
        id: status

        property string label
        property string value
        property bool good: true

        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        QQC2.Label {
            Layout.preferredWidth: Kirigami.Units.gridUnit * 9
            text: status.label
            wrapMode: Text.WordWrap
        }
        QQC2.Label {
            Layout.fillWidth: true
            text: status.value
            color: status.good ? Kirigami.Theme.textColor : Kirigami.Theme.negativeTextColor
            wrapMode: Text.WordWrap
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
                text: "Die meisten Drucker brauchen keinen Treiber: Sie können AirPrint oder IPP Everywhere – im Netz "
                      + "oder am USB-Kabel. Solche Drucker richtet diese Seite selbst ein. Braucht einer doch einen "
                      + "Treiber, geht es in den Druckereinstellungen weiter. "
                      + (page.can.change ? "Jeder Knopf, der etwas ändert, zeigt vorher, was geschieht."
                                         : "Zum Ändern fehlt das Werkzeug von MikOS Cockpit (mikos-cockpit neu installieren).")
            }
            QQC2.BusyIndicator {
                Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                running: page.backend.busy
                visible: running
            }
        }

        // was gerade läuft, und wie es ausging
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.backend.busy && !page.loaded
            type: Kirigami.MessageType.Information
            text: "Suche nach Druckern im Netz … das dauert ein paar Sekunden."
        }
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.backend.working
            type: Kirigami.MessageType.Information
            text: page.askedPlan.title ? "Läuft: " + page.askedPlan.title.replace(/\?$/, "") + " …" : "Läuft …"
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

        // Hinweise aus dem Einlesen: ein Balken, bei mehreren als Liste
        Kirigami.InlineMessage {
            readonly property var notes: page.info.notes ?? []

            Layout.fillWidth: true
            visible: notes.length > 0
            type: Kirigami.MessageType.Warning
            text: notes.length === 1 ? notes[0] : "Beim Einlesen ist nicht alles gelungen:\n• " + notes.join("\n• ")
        }

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.loaded && page.base.fix
            type: Kirigami.MessageType.Warning
            text: "Zum Drucken fehlt noch etwas – Einzelheiten unter „Drucken“."
            actions: [
                Kirigami.Action {
                    visible: page.can.change
                    enabled: page.changeable
                    text: "Drucken einrichten"
                    icon.name: "run-build-install"
                    onTriggered: page.ask("drucken-einrichten", [])
                }
            ]
        }

        GridLayout {
            Layout.fillWidth: true
            visible: page.loaded
            columns: page.width >= Kirigami.Units.gridUnit * 46 ? 2 : 1
            rowSpacing: Kirigami.Units.largeSpacing
            columnSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: true

            // --- Gefundene Drucker ---------------------------------------------------------------
            Section {
                heading: "Gefundene Drucker"
                iconName: "network-workgroup"

                Line {
                    visible: !page.info.searched
                    color: Kirigami.Theme.disabledTextColor
                    text: "Im Netz wurde nicht gesucht: Die Druckersuche ist aus (siehe „Drucken“)."
                }
                Line {
                    visible: page.info.searched === true && page.found.length === 0
                    color: Kirigami.Theme.disabledTextColor
                    text: "Kein Drucker gefunden. Ist er eingeschaltet und im selben Netz? „Neu suchen“ sucht noch einmal."
                }

                Repeater {
                    model: page.found

                    delegate: ColumnLayout {
                        id: entry

                        required property var modelData
                        required property int index
                        readonly property bool ready: modelData.driverless && modelData.uri.length > 0

                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        Kirigami.Separator {
                            Layout.fillWidth: true
                            visible: entry.index > 0
                        }
                        Line {
                            font.weight: Font.DemiBold
                            text: entry.modelData.model
                        }
                        Line {
                            color: Kirigami.Theme.disabledTextColor
                            text: entry.modelData.connection === "USB"
                                  ? "Am USB-Kabel" + (entry.modelData.uri.length > 0 ? ", über ipp-usb" : "")
                                  : "Im Netz" + (entry.modelData.host.length > 0 ? " · " + entry.modelData.host : "")
                        }
                        Line {
                            color: entry.modelData.queue.length > 0 || entry.ready ? Kirigami.Theme.positiveTextColor
                                 : entry.modelData.driverless ? Kirigami.Theme.textColor : Kirigami.Theme.neutralTextColor
                            text: entry.modelData.queue.length > 0 ? "Eingerichtet als „" + entry.modelData.queue + "“"
                                : entry.ready ? "Geht ohne Treiber (AirPrint / IPP Everywhere)"
                                : entry.modelData.hint
                        }
                        Flow {
                            Layout.fillWidth: true
                            Layout.preferredWidth: 0
                            spacing: Kirigami.Units.smallSpacing
                            visible: entry.modelData.queue.length === 0 && (entry.ready ? page.can.change : !entry.modelData.driverless && page.can.settings)

                            PillButton {
                                visible: entry.ready
                                enabled: page.changeable
                                icon.name: "list-add"
                                text: "Einrichten"
                                onClicked: page.ask("drucker-einrichten", [entry.modelData.id])
                            }
                            PillButton {
                                visible: !entry.modelData.driverless
                                flat: true
                                icon.name: "configure"
                                text: "In den Druckereinstellungen einrichten"
                                onClicked: page.openSettings()
                            }
                        }
                    }
                }
            }

            // --- Eingerichtete Drucker -----------------------------------------------------------
            Section {
                heading: "Eingerichtete Drucker"
                iconName: "printer"

                Line {
                    visible: page.queues.length === 0
                    color: Kirigami.Theme.disabledTextColor
                    text: "Noch kein Drucker eingerichtet."
                }

                Repeater {
                    model: page.queues

                    delegate: ColumnLayout {
                        id: queue

                        required property var modelData
                        required property int index

                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        Kirigami.Separator {
                            Layout.fillWidth: true
                            visible: queue.index > 0
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            QQC2.Label {
                                Layout.fillWidth: true
                                font.weight: Font.DemiBold
                                text: queue.modelData.name
                                elide: Text.ElideRight
                            }
                            Chip {
                                visible: queue.modelData.default
                                text: "Standard"
                            }
                            Chip {
                                visible: queue.modelData.state === "angehalten" || !queue.modelData.accepting
                                tone: Kirigami.Theme.negativeTextColor
                                text: queue.modelData.state === "angehalten" ? "angehalten" : "nimmt nichts an"
                            }
                        }
                        Line {
                            color: queue.modelData.driverless ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.textColor
                            text: queue.modelData.driverless ? "Ohne Treiber (IPP Everywhere)"
                                : queue.modelData.model.length > 0 ? "Treiber: " + queue.modelData.model : "Treiber: unbekannt"
                        }
                        Line {
                            color: Kirigami.Theme.disabledTextColor
                            text: (queue.modelData.connection === "Netzwerk" ? "Im Netz" : queue.modelData.connection === "USB" ? "Am USB-Kabel"
                                   : queue.modelData.connection === "PDF" ? "Druckt in eine PDF-Datei" : "Andere Verbindung")
                                  + (queue.modelData.host.length > 0 ? " · " + queue.modelData.host : "")
                                  + (queue.modelData.state === "druckt" ? " · druckt gerade" : "")
                        }
                        Flow {
                            Layout.fillWidth: true
                            Layout.preferredWidth: 0
                            spacing: Kirigami.Units.smallSpacing

                            PillButton {
                                visible: page.can.testpage
                                enabled: !page.backend.working
                                icon.name: "document-print"
                                text: "Testseite"
                                onClicked: page.backend.testPage(queue.modelData.name)
                            }
                            PillButton {
                                visible: page.can.change
                                enabled: page.changeable
                                flat: true
                                icon.name: "edit-delete"
                                text: "Entfernen"
                                onClicked: page.ask("drucker-entfernen", [queue.modelData.name])
                            }
                        }
                    }
                }
            }

            // --- Grundausstattung -----------------------------------------------------------------
            Section {
                heading: "Drucken"
                iconName: "preferences-devices-printer"
                iconFallback: "printer"

                Status {
                    label: "Druckdienst (CUPS)"
                    value: page.cupsText()[0]
                    good: page.cupsText()[1]
                }
                Status {
                    label: "Druckersuche im Netz"
                    value: page.avahiText()[0]
                    good: page.avahiText()[1]
                }
                Status {
                    label: "Druckernamen im Netz"
                    value: page.base.mdns ? "werden aufgelöst (nss-mdns)"
                         : page.packageVersion("nss-mdns").length === 0 ? "nss-mdns fehlt – Drucker im Netz lassen sich nicht ansprechen"
                         : "nss-mdns nicht eingetragen – Drucker im Netz lassen sich nicht ansprechen"
                    good: page.base.mdns
                }
                Status {
                    label: "USB ohne Treiber (ipp-usb)"
                    value: page.packageVersion("ipp-usb").length > 0 ? "installiert" : "fehlt"
                    good: page.packageVersion("ipp-usb").length > 0
                }
                Status {
                    label: "Druckereinstellungen"
                    value: page.packageVersion("print-manager").length === 0 ? "fehlen (print-manager)"
                         : page.packageVersion("system-config-printer").length === 0 ? "da, aber ohne Treiber-Empfehlung (system-config-printer fehlt)"
                         : "da, mit Treiber-Empfehlung"
                    good: page.packageVersion("print-manager").length > 0 && page.packageVersion("system-config-printer").length > 0
                }
                Flow {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 0
                    Layout.topMargin: Kirigami.Units.smallSpacing
                    spacing: Kirigami.Units.smallSpacing

                    PillButton {
                        visible: page.base.fix && page.can.change
                        enabled: page.changeable
                        icon.name: "run-build-install"
                        text: "Drucken einrichten"
                        onClicked: page.ask("drucken-einrichten", [])
                    }
                    PillButton {
                        visible: page.can.settings
                        flat: true
                        icon.name: "configure"
                        text: "Druckereinstellungen öffnen"
                        onClicked: page.openSettings()
                    }
                }
                Line {
                    visible: !page.base.fix
                    color: Kirigami.Theme.disabledTextColor
                    text: "Alles da. Treiberpakete bringt MikOS bewusst nicht mit – die meisten Drucker brauchen keinen."
                }
            }
        }
    }

    // Erst zeigen, dann tun: was der Eingriff im Einzelnen macht, und was man vorher wissen sollte.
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
