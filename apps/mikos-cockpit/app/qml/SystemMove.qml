// System-Seite, Teil „Umzug“ (seit 0.50): Apps, Aussehen und Drucker in eine Datei sichern und auf einem anderen Rechner
// oder nach einer Neuinstallation zurückholen. Gelesen und geschrieben wird in app/src/moving.rs bzw.
// mikos_cockpit_core::moving; `page` ist die Seite.
import QtCore
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

ColumnLayout {
    id: part

    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page
    readonly property Mover mover: Mover {}
    readonly property var offer: mover.offerJson.length > 0 ? JSON.parse(mover.offerJson) : null
    readonly property var results: mover.resultsJson.length > 0 ? JSON.parse(mover.resultsJson) : []
    readonly property bool idle: !mover.busy && !mover.working
    // was zurückkommen soll: Kennung → true; Drucker als „drucker:NAME“, das Aussehen als „aussehen“
    property var chosen: ({})
    readonly property int chosenCount: Object.values(chosen).filter(v => v).length
    property var plan: ({})

    // Nach dem Zurückholen: Die Seite Software zeigt sonst noch den alten Stand
    signal restored()

    function missing(list) {
        return (list ?? []).filter(a => a.state === "fehlt")
    }
    function others(list) {
        const there = (list ?? []).filter(a => a.state === "da").length
        const unknown = (list ?? []).filter(a => a.state === "unbekannt").map(a => a.name)
        return [there > 0 ? there + " schon da" : "", unknown.length > 0 ? "hier nicht zu haben: " + unknown.join(", ") : ""].filter(t => t.length > 0).join(" · ")
    }
    function choose(key, on) {
        const next = Object.assign({}, chosen)
        next[key] = on
        chosen = next
    }
    function chooseAll(list, on) {
        const next = Object.assign({}, chosen)
        list.forEach(a => next[a.item] = on)
        chosen = next
    }
    // Vorschlag: alle Apps, die Drucker, die zu sehen sind, und das Aussehen; einzelne Pakete nur auf Wunsch
    function suggest() {
        const next = ({})
        if (offer !== null) {
            missing(offer.apps).forEach(a => next[a.item] = true)
            offer.printers.filter(p => p.state === "gefunden").forEach(p => next["drucker:" + p.name] = true)
            next["aussehen"] = results.length === 0
        }
        chosen = next
    }
    function choice() {
        const keys = Object.keys(chosen).filter(k => chosen[k])
        return JSON.stringify({ items: keys.filter(k => /^(paket|flatpak):/.test(k)), printers: keys.filter(k => k.startsWith("drucker:")).map(k => k.substring(8)), look: keys.includes("aussehen") })
    }
    function ask() {
        const found = JSON.parse(mover.planFor(choice()))
        plan = found.ok ? found : { title: "Das geht gerade nicht", lines: [], note: found.error, confirm: "" }
        restoreDialog.open()
    }
    function localPath(url) {
        const text = String(url)
        return text.startsWith("file://") ? decodeURIComponent(text.substring(7)) : ""
    }
    // Für den Selbsttest: der Vergleich in einer Zeile
    function selfTestText() {
        if (offer === null) {
            return "Fehler – " + mover.resultText
        }
        const p = JSON.parse(mover.planFor(choice()))
        return offer.host + "; Apps: " + offer.apps.map(a => a.name + " " + a.state).join(", ") + "; Pakete: " + offer.packages.map(a => a.name + " " + a.state).join(", ")
             + "; Drucker: " + offer.printers.map(a => a.name + " " + a.state).join(", ") + "; Aussehen: " + offer.look.join(", ")
             + "; Plan: " + (p.ok ? p.title + " " + p.lines.join(" / ") : p.error)
    }

    visible: page.part === "umzug"
    Layout.fillWidth: true
    Layout.alignment: Qt.AlignTop
    spacing: Kirigami.Units.largeSpacing

    onOfferChanged: suggest()

    Connections {
        target: part.mover

        function onWorkingChanged() {
            if (!part.mover.working) {
                part.restored()
            }
        }
    }

    BodyText {
        color: Kirigami.Theme.disabledTextColor
        text: "Nimmt deine Apps, das Aussehen des Desktops und deine Drucker mit – auf einen anderen Rechner oder über eine Neuinstallation hinweg. "
              + "Nicht dabei: Passwörter, WLAN-Zugänge, Einstellungen und Daten von Apps und deine Dokumente; die sichert Kup (System › Zustand)."
    }
    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: part.mover.resultText.length > 0
        type: part.mover.resultOk ? Kirigami.MessageType.Positive : Kirigami.MessageType.Error
        text: part.mover.resultText
        actions: [
            Kirigami.Action {
                text: "Schließen"
                icon.name: "dialog-close"
                onTriggered: part.mover.dismissResult()
            }
        ]
    }

    PageSection {
        heading: "Diesen Rechner sichern"
        iconName: "document-export"
        iconFallback: "document-save"

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            BodyText {
                text: "Schreibt eine Datei, die nur du lesen kannst. Lege sie auf einen USB-Stick oder in die Cloud, bevor du neu installierst."
            }
            QQC2.BusyIndicator {
                Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                running: part.mover.busy
                visible: running
            }
            PillButton {
                highlighted: part.offer === null
                enabled: part.idle
                icon.name: "document-save"
                text: "Sichern …"
                onClicked: {
                    saveDialog.selectedFile = saveDialog.currentFolder + "/" + part.mover.suggestedName()
                    saveDialog.open()
                }
            }
        }
    }

    PageSection {
        heading: "Aus einer Umzugsdatei zurückholen"
        iconName: "document-import"

        RowLayout {
            Layout.fillWidth: true
            visible: part.offer === null
            spacing: Kirigami.Units.largeSpacing

            BodyText {
                text: "Zeigt zuerst, was in der Datei steckt und was davon hier fehlt. Du wählst aus, was zurückkommt."
            }
            PillButton {
                enabled: part.idle
                icon.name: "document-open"
                text: "Datei wählen …"
                onClicked: openDialog.open()
            }
        }
        RowLayout {
            Layout.fillWidth: true
            visible: part.offer !== null
            spacing: Kirigami.Units.largeSpacing

            BodyText {
                font.weight: Font.DemiBold
                textFormat: Text.PlainText
                text: part.offer === null ? "" : "Von „" + part.offer.host + "“, gesichert am " + Qt.formatDate(new Date(part.offer.created * 1000), "dd.MM.yyyy")
            }
            PillButton {
                flat: true
                enabled: !part.mover.working
                icon.name: "dialog-close"
                text: "Schließen"
                onClicked: part.mover.forget()
            }
        }
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: part.mover.working
            type: Kirigami.MessageType.Information
            text: part.mover.stepText + (part.mover.lineText.length > 0 ? "\n" + part.mover.lineText : "")
        }
        Repeater {
            model: part.results

            delegate: Kirigami.InlineMessage {
                required property var modelData

                Layout.fillWidth: true
                visible: true
                type: modelData.ok ? Kirigami.MessageType.Positive : Kirigami.MessageType.Error
                text: modelData.text
            }
        }

        // Aussehen
        QQC2.CheckBox {
            Layout.fillWidth: true
            visible: part.offer !== null
            enabled: part.idle
            text: "Aussehen übernehmen"
            checked: part.chosen["aussehen"] === true
            onToggled: part.choose("aussehen", checked)
        }
        BodyText {
            Layout.leftMargin: Kirigami.Units.gridUnit * 1.5
            visible: part.offer !== null
            color: Kirigami.Theme.disabledTextColor
            text: part.offer === null ? "" : part.offer.look.join(" · ")
        }

        // Apps, weitere Pakete
        Repeater {
            model: part.offer === null ? [] : [{ title: "Apps", list: part.offer.apps, hint: "" },
                                               { title: "Weitere Pakete", list: part.offer.packages, hint: "Von Hand installierte Pakete ohne Fenster, etwa für die Konsole. Wähle nur, was du wirklich wieder brauchst." }]

            delegate: ColumnLayout {
                id: group

                required property var modelData
                readonly property var open: part.missing(modelData.list)
                readonly property string rest: part.others(modelData.list)
                readonly property int picked: open.filter(a => part.chosen[a.item] === true).length

                Layout.fillWidth: true
                visible: modelData.list.length > 0
                spacing: Kirigami.Units.smallSpacing

                Kirigami.Separator {
                    Layout.fillWidth: true
                    Layout.topMargin: Kirigami.Units.smallSpacing
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    BodyText {
                        font.weight: Font.DemiBold
                        text: group.modelData.title + (group.open.length > 0 ? " – " + group.picked + " von " + group.open.length + " gewählt" : " – nichts fehlt")
                    }
                    PillButton {
                        visible: group.open.length > 1
                        enabled: part.idle
                        text: group.picked === group.open.length ? "Keine" : "Alle"
                        Accessible.name: group.modelData.title + ": " + text
                        onClicked: part.chooseAll(group.open, group.picked !== group.open.length)
                    }
                }
                BodyText {
                    visible: group.modelData.hint.length > 0 && group.open.length > 0
                    color: Kirigami.Theme.disabledTextColor
                    text: group.modelData.hint
                }
                // nebeneinander, so viele wie hineinpassen
                GridLayout {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 0
                    columns: Math.max(1, Math.floor(group.width / (Kirigami.Units.gridUnit * 14)))
                    columnSpacing: Kirigami.Units.largeSpacing
                    rowSpacing: 0

                    Repeater {
                        model: group.open

                        delegate: QQC2.CheckBox {
                            required property var modelData

                            Layout.fillWidth: true
                            Layout.preferredWidth: 1
                            enabled: part.idle
                            text: modelData.name
                            checked: part.chosen[modelData.item] === true
                            onToggled: part.choose(modelData.item, checked)
                            QQC2.ToolTip.visible: hovered && modelData.summary.length > 0
                            QQC2.ToolTip.text: modelData.summary
                            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                        }
                    }
                }
                BodyText {
                    visible: group.rest.length > 0
                    color: Kirigami.Theme.disabledTextColor
                    textFormat: Text.PlainText
                    text: group.rest
                }
            }
        }

        // Drucker
        ColumnLayout {
            Layout.fillWidth: true
            visible: part.offer !== null && part.offer.printers.length > 0
            spacing: Kirigami.Units.smallSpacing

            Kirigami.Separator {
                Layout.fillWidth: true
                Layout.topMargin: Kirigami.Units.smallSpacing
            }
            BodyText {
                font.weight: Font.DemiBold
                text: "Drucker"
            }
            Repeater {
                model: part.offer === null ? [] : part.offer.printers

                delegate: ColumnLayout {
                    id: printer

                    required property var modelData

                    Layout.fillWidth: true
                    spacing: 0

                    QQC2.CheckBox {
                        Layout.fillWidth: true
                        visible: printer.modelData.state === "gefunden"
                        enabled: part.idle
                        text: printer.modelData.name + (printer.modelData.default ? " (Standard)" : "")
                        checked: part.chosen["drucker:" + printer.modelData.name] === true
                        onToggled: part.choose("drucker:" + printer.modelData.name, checked)
                    }
                    // nichts zu wählen: nur der Name, gut lesbar
                    BodyText {
                        Layout.leftMargin: Kirigami.Units.gridUnit * 1.5
                        visible: printer.modelData.state !== "gefunden"
                        text: printer.modelData.name + (printer.modelData.default ? " (Standard)" : "")
                    }
                    BodyText {
                        Layout.leftMargin: Kirigami.Units.gridUnit * 1.5
                        color: Kirigami.Theme.disabledTextColor
                        textFormat: Text.PlainText
                        text: (printer.modelData.model.length > 0 ? printer.modelData.model + " · " : "")
                              + (printer.modelData.state === "da" ? "schon eingerichtet" : printer.modelData.state === "gefunden" ? "gefunden, geht ohne Treiber"
                                 : printer.modelData.state === "weg" ? "gerade nicht zu sehen – einschalten und die Datei neu öffnen" : "braucht einen Treiber – unter Drucker von Hand einrichten")
                    }
                }
            }
        }

        // Was nicht von selbst geht
        ColumnLayout {
            Layout.fillWidth: true
            visible: part.offer !== null && part.offer.byHand.length > 0
            spacing: Kirigami.Units.smallSpacing

            Kirigami.Separator {
                Layout.fillWidth: true
                Layout.topMargin: Kirigami.Units.smallSpacing
            }
            BodyText {
                font.weight: Font.DemiBold
                text: "Das musst du selbst holen"
            }
            Repeater {
                model: part.offer === null ? [] : part.offer.byHand

                delegate: BodyText {
                    required property var modelData

                    textFormat: Text.PlainText
                    text: modelData.name + " – " + modelData.detail
                }
            }
        }
        PillButton {
            Layout.topMargin: Kirigami.Units.largeSpacing
            visible: part.offer !== null && part.page.can.change
            highlighted: true
            enabled: part.idle && part.chosenCount > 0
            icon.name: "document-import"
            text: "Zurückholen …"
            onClicked: part.ask()
        }
    }

    FileDialog {
        id: saveDialog

        title: "Umzugsdatei sichern"
        fileMode: FileDialog.SaveFile
        currentFolder: StandardPaths.writableLocation(StandardPaths.DocumentsLocation)
        nameFilters: ["Umzugsdatei (*.tar.gz)"]
        onAccepted: part.mover.save(part.localPath(selectedFile))
    }
    FileDialog {
        id: openDialog

        title: "Umzugsdatei wählen"
        currentFolder: StandardPaths.writableLocation(StandardPaths.DocumentsLocation)
        nameFilters: ["Umzugsdatei (*.tar.gz)", "Alle Dateien (*)"]
        onAccepted: part.mover.look(part.localPath(selectedFile))
    }
    Kirigami.PromptDialog {
        id: restoreDialog

        title: part.plan.title ?? ""
        subtitle: (part.plan.lines ?? []).map(l => "• " + l).join("\n") + ((part.plan.note ?? "").length > 0 ? "\n\n" + part.plan.note : "")
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: restoreDialog.close()
            },
            Kirigami.Action {
                visible: (part.plan.confirm ?? "").length > 0
                text: part.plan.confirm ?? ""
                icon.name: "dialog-ok-apply"
                onTriggered: {
                    restoreDialog.close()
                    part.mover.restore(part.choice())
                }
            }
        ]
    }
}
