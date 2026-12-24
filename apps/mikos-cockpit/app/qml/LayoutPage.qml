// Layout: eine fertige Anordnung der Leisten wählen und anwenden – oder die jetzige unter einem
// Namen sichern und später wieder anwenden (eigene Layouts). Vor jedem Wechsel wird die jetzige
// Anordnung gesichert; „Rückgängig“ holt sie Schritt für Schritt zurück.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    // Die Verbindung zur Programmlogik (app/src/layouts.rs)
    readonly property Layouts backend: Layouts {}
    // [{ id, title, description, note, isDefault, panels: [...] }]
    readonly property var entries: JSON.parse(backend.entriesJson.length > 0 ? backend.entriesJson : "[]")

    // eigene Layouts: [{ id: "own:…", name, created, panels: [...], description, current }]
    readonly property var own: JSON.parse(backend.ownJson.length > 0 ? backend.ownJson : "[]")

    property string selectedId: ""
    readonly property var selected: entries.find(e => e.id === selectedId) ?? own.find(e => e.id === selectedId) ?? null
    readonly property bool selectedOwn: selected !== null && selected.id.startsWith("own:")
    readonly property string selectedName: selected === null ? "" : (selectedOwn ? selected.name : selected.title)
    // das eigene Layout, für das die Rückfrage zum Löschen offen ist
    property var asked: null

    // Seitenverhältnis des breitesten Bildschirms, für die Vorschau (Höhe durch Breite)
    readonly property real screenAspect: {
        let best = 9 / 16
        let widest = 0
        for (const s of Qt.application.screens) {
            if (s.width > 0 && s.height > 0 && s.width / s.height > widest) {
                widest = s.width / s.height
                best = s.height / s.width
            }
        }
        // sehr hohe oder sehr flache Formate begrenzen, damit die Karten brauchbar bleiben
        return Math.min(0.7, Math.max(0.25, best))
    }

    readonly property string undoText: {
        if (backend.undoCount <= 0) {
            return "Noch keine Sicherung vorhanden."
        }
        const when = new Date(backend.undoTime).toLocaleString(Qt.locale(), "dd.MM.yyyy, HH:mm")
        return "Letzte Sicherung: " + when + " Uhr"
               + (backend.undoCount > 1 ? "  (" + backend.undoCount + " Sicherungen, „Rückgängig“ geht jeweils einen Schritt zurück)" : "")
    }

    // Für den Selbsttest im Paketbau: die Rückfrage einmal öffnen und schließen (ein Fehler darin
    // fiele sonst erst beim Bedienen auf), dann derselbe Weg wie „Anwenden“ nach der Rückfrage.
    function selfTestApply(id) {
        selectedId = id
        confirmDialog.open()
        confirmDialog.close()
        backend.apply(id)
    }

    // Für den Selbsttest: die Rückfragen zu eigenen Layouts einmal öffnen und schließen.
    function selfTestDialogs() {
        asked = own.length > 0 ? own[0] : null
        for (const d of [saveDialog, deleteDialog]) {
            d.open()
            d.close()
        }
    }

    function dateText(seconds) {
        return seconds > 0 ? "Gesichert am " + new Date(seconds * 1000).toLocaleString(Qt.locale(), "dd.MM.yyyy, HH:mm") + " Uhr" : ""
    }

    // Vom Hauptfenster gerufen, wenn es wieder nach vorn kommt.
    function refreshFromSystem() {
        if (!backend.busy) {
            backend.load()
        }
    }

    title: "Layout"
    Component.onCompleted: backend.load()

    // Plasma schreibt seine Dateien mit etwas Verzug. Nach einem Wechsel deshalb kurz darauf noch
    // einmal nachsehen, welches Layout jetzt eingerichtet ist.
    Timer {
        id: settleTimer

        interval: 3000
        onTriggered: page.refreshFromSystem()
    }
    Connections {
        target: page.backend

        function onBusyChanged() {
            if (!page.backend.busy) {
                settleTimer.restart()
            }
        }
    }

    actions: [
        Kirigami.Action {
            text: "Rückgängig"
            icon.name: "edit-undo"
            tooltip: "Die Anordnung vor dem letzten Wechsel wiederherstellen"
            enabled: !page.backend.busy && page.backend.undoCount > 0
            onTriggered: page.backend.restore()
        },
        Kirigami.Action {
            text: "Sichern …"
            icon.name: "document-save-as"
            tooltip: "Die jetzige Anordnung als eigenes Layout festhalten"
            enabled: !page.backend.busy
            onTriggered: {
                nameField.text = ""
                saveDialog.open()
            }
        },
        Kirigami.Action {
            text: "Anwenden"
            icon.name: "dialog-ok-apply"
            enabled: !page.backend.busy && page.selected !== null
            onTriggered: confirmDialog.open()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.backend.message.length > 0
            type: page.backend.messageOk ? Kirigami.MessageType.Positive : Kirigami.MessageType.Error
            text: page.backend.message
        }

        QQC2.Label {
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            text: "Ein Layout ersetzt alle vorhandenen Leisten. Die jetzige Anordnung wird vorher gesichert."
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: Kirigami.Theme.disabledTextColor
                text: page.undoText
            }
            QQC2.BusyIndicator {
                Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                running: page.backend.busy
                visible: running
            }
        }

        GridLayout {
            id: grid

            // So viele Spalten, wie Karten von mindestens 22 Einheiten Breite nebeneinander passen;
            // alle Spalten gleich breit. In einer Reihe sind die Karten durch fillHeight gleich
            // hoch, selbst wenn ihre Texte verschieden lang sind. (uniformCellHeights taugt hier
            // nicht: Es rechnet mit der Höhe der Texte vor dem Umbruch und schneidet sie dann ab.)
            Layout.fillWidth: true
            columns: Math.max(1, Math.floor((page.width - Kirigami.Units.gridUnit * 2 + columnSpacing) / (Kirigami.Units.gridUnit * 22 + columnSpacing)))
            rowSpacing: Kirigami.Units.largeSpacing
            columnSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: true

            Repeater {
                model: page.entries

                delegate: Card {
                    id: card

                    required property var modelData
                    readonly property bool isSelected: page.selectedId === modelData.id

                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    // feste Wunschbreite: Die Breite der Karte hängt nicht von ihrem Inhalt ab (siehe SystemPage, Section)
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 12
                    showClickFeedback: true
                    enabled: !page.backend.busy
                    onClicked: {
                        page.selectedId = modelData.id
                        page.backend.dismissMessage()
                    }

                    contentItem: ColumnLayout {
                        spacing: Kirigami.Units.smallSpacing

                        LayoutSketch {
                            Layout.fillWidth: true
                            panels: card.modelData.panels
                            aspect: page.screenAspect
                            selected: card.isSelected
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            Kirigami.Heading {
                                Layout.fillWidth: true
                                level: 4
                                text: card.modelData.title
                                elide: Text.ElideRight
                            }
                            QQC2.Label {
                                visible: card.modelData.isDefault
                                text: "Vorgabe"
                                color: Kirigami.Theme.disabledTextColor
                            }
                            QQC2.Label {
                                visible: card.modelData.current
                                text: "aktiv"
                                color: Kirigami.Theme.positiveTextColor
                            }
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            text: card.modelData.description
                            wrapMode: Text.WordWrap
                            color: Kirigami.Theme.disabledTextColor
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            visible: card.modelData.note.length > 0
                            text: card.modelData.note
                            wrapMode: Text.WordWrap
                        }
                        // hält den Inhalt oben, wenn die Karte höher ist als ihr Text
                        Item {
                            Layout.fillHeight: true
                        }
                    }
                }
            }
            // In einem sehr breiten Fenster gibt es mehr Spalten als Karten: Leere Plätze füllen
            // die Reihe auf, damit die Karten nicht breiter werden als eine Spalte.
            Repeater {
                model: Math.max(0, grid.columns - page.entries.length)

                delegate: Item {
                    Layout.fillWidth: true
                    implicitHeight: 0
                }
            }
        }

        SectionHeading {
            Layout.topMargin: Kirigami.Units.largeSpacing
            text: "Eigene Layouts"
            iconName: "document-save"
        }
        QQC2.Label {
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            color: Kirigami.Theme.disabledTextColor
            text: page.own.length === 0
                  ? "Noch keine eigenen Layouts. „Sichern …“ hält die jetzige Anordnung der Leisten unter einem Namen fest – samt der Widgets auf der Arbeitsfläche."
                  : "Beim Anwenden bleibt der Desktop-Hintergrund, wie er ist; die Arbeitsfläche startet dafür kurz neu."
        }

        GridLayout {
            id: ownGrid

            Layout.fillWidth: true
            visible: page.own.length > 0
            columns: grid.columns
            rowSpacing: Kirigami.Units.largeSpacing
            columnSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: true

            Repeater {
                model: page.own

                delegate: Card {
                    id: ownCard

                    required property var modelData

                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    // feste Wunschbreite: Die Breite der Karte hängt nicht von ihrem Inhalt ab (siehe SystemPage, Section)
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 12
                    showClickFeedback: true
                    enabled: !page.backend.busy
                    onClicked: {
                        page.selectedId = modelData.id
                        page.backend.dismissMessage()
                    }

                    contentItem: ColumnLayout {
                        spacing: Kirigami.Units.smallSpacing

                        LayoutSketch {
                            Layout.fillWidth: true
                            panels: ownCard.modelData.panels
                            aspect: page.screenAspect
                            selected: page.selectedId === ownCard.modelData.id
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            Kirigami.Heading {
                                Layout.fillWidth: true
                                level: 4
                                text: ownCard.modelData.name
                                elide: Text.ElideRight
                            }
                            QQC2.Label {
                                visible: ownCard.modelData.current
                                text: "aktiv"
                                color: Kirigami.Theme.positiveTextColor
                            }
                            QQC2.ToolButton {
                                icon.name: "edit-delete"
                                display: QQC2.AbstractButton.IconOnly
                                text: "Löschen"
                                QQC2.ToolTip.text: text
                                QQC2.ToolTip.visible: hovered
                                enabled: !page.backend.busy
                                onClicked: {
                                    page.asked = ownCard.modelData
                                    page.backend.dismissMessage()
                                    deleteDialog.open()
                                }
                            }
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            text: ownCard.modelData.description
                            wrapMode: Text.WordWrap
                            color: Kirigami.Theme.disabledTextColor
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            visible: ownCard.modelData.created > 0
                            color: Kirigami.Theme.disabledTextColor
                            font: Kirigami.Theme.smallFont
                            text: page.dateText(ownCard.modelData.created)
                        }
                        Item {
                            Layout.fillHeight: true
                        }
                    }
                }
            }
            Repeater {
                model: Math.max(0, ownGrid.columns - page.own.length)

                delegate: Item {
                    Layout.fillWidth: true
                    implicitHeight: 0
                }
            }
        }

        // Zonen (seit 0.51)
        ZoneSection {
            Layout.topMargin: Kirigami.Units.largeSpacing
        }
    }

    Kirigami.PromptDialog {
        id: confirmDialog

        title: page.selected ? "Layout „" + page.selectedName + "“ anwenden?" : ""
        subtitle: (page.selectedOwn
                   ? "Leisten und Widgets auf der Arbeitsfläche werden ersetzt; der Desktop-Hintergrund bleibt. "
                     + "Die Arbeitsfläche startet dafür kurz neu. "
                   : "Die vorhandenen Leisten werden ersetzt. "
                     + (page.selected && page.selected.note.length > 0 ? page.selected.note + " " : ""))
                  + "Die jetzige Anordnung wird gesichert und lässt sich mit „Rückgängig“ zurückholen."
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: confirmDialog.close()
            },
            Kirigami.Action {
                text: "Anwenden"
                icon.name: "dialog-ok-apply"
                onTriggered: {
                    confirmDialog.close()
                    if (page.selected) {
                        page.backend.apply(page.selected.id)
                    }
                }
            }
        ]
    }

    Kirigami.PromptDialog {
        id: saveDialog

        title: "Jetzige Anordnung sichern"
        subtitle: "Unter welchem Namen soll das Layout stehen? Festgehalten werden die Leisten mit ihrem Inhalt und die Widgets auf der Arbeitsfläche."
        standardButtons: Kirigami.Dialog.NoButton
        onOpened: nameField.forceActiveFocus()

        QQC2.TextField {
            id: nameField

            placeholderText: "Name des Layouts"
            maximumLength: 80
            onAccepted: saveAction.trigger()
        }

        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: saveDialog.close()
            },
            Kirigami.Action {
                id: saveAction

                text: "Sichern"
                icon.name: "document-save"
                enabled: nameField.text.trim().length > 0
                onTriggered: {
                    saveDialog.close()
                    page.backend.saveCurrent(nameField.text)
                }
            }
        ]
    }

    Kirigami.PromptDialog {
        id: deleteDialog

        title: page.asked ? "Layout „" + page.asked.name + "“ löschen?" : ""
        subtitle: "An den Leisten ändert sich dadurch nichts."
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: deleteDialog.close()
            },
            Kirigami.Action {
                text: "Löschen"
                icon.name: "edit-delete"
                onTriggered: {
                    deleteDialog.close()
                    if (page.asked) {
                        page.backend.removeOwn(page.asked.id)
                        if (page.selectedId === page.asked.id) {
                            page.selectedId = ""
                        }
                    }
                }
            }
        ]
    }
}
