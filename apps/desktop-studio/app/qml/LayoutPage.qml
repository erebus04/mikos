// Layout: eine fertige Anordnung der Leisten wählen und anwenden. Vor jedem Wechsel wird die
// jetzige Anordnung gesichert; „Rückgängig“ holt sie Schritt für Schritt zurück.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

Kirigami.ScrollablePage {
    id: page

    // Die Verbindung zur Programmlogik (app/src/layouts.rs)
    readonly property Layouts backend: Layouts {}
    // [{ id, title, description, note, isDefault, panels: [...] }]
    readonly property var entries: JSON.parse(backend.entriesJson.length > 0 ? backend.entriesJson : "[]")

    property string selectedId: ""
    readonly property var selected: entries.find(e => e.id === selectedId) ?? null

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
            columns: Math.max(1, Math.floor((width + columnSpacing) / (Kirigami.Units.gridUnit * 22 + columnSpacing)))
            rowSpacing: Kirigami.Units.largeSpacing
            columnSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: true

            Repeater {
                model: page.entries

                delegate: Kirigami.AbstractCard {
                    id: card

                    required property var modelData
                    readonly property bool isSelected: page.selectedId === modelData.id

                    Layout.fillWidth: true
                    Layout.fillHeight: true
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
    }

    Kirigami.PromptDialog {
        id: confirmDialog

        title: page.selected ? "Layout „" + page.selected.title + "“ anwenden?" : ""
        subtitle: "Die vorhandenen Leisten werden ersetzt. "
                  + (page.selected && page.selected.note.length > 0 ? page.selected.note + " " : "")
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
}
