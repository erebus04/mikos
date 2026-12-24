// Profile: der ganze Desktop unter einem Namen – Theme, Akzentfarbe, Hintergrund von Desktop und
// Sperrbildschirm und die Leisten. Ein Profil anzuwenden, stellt alles auf einmal um; der Stand
// davor wird festgehalten, „Rückgängig“ holt ihn zurück.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    // Die Verbindung zur Programmlogik (app/src/profiles.rs)
    readonly property Profiles backend: Profiles {}
    // { entries: [{ id, name, created, current, colors, appearance, themeText, accent, wallpaper,
    //               wallpaperName, panels, layoutName, missing: [..] }], previousTime, previousCurrent }
    readonly property var profileState: JSON.parse(backend.stateJson.length > 0 ? backend.stateJson : "{}")
    readonly property var entries: profileState.entries ?? []

    property string selectedId: ""
    readonly property var selected: entries.find(e => e.id === selectedId) ?? null
    // der Eintrag, für den eine Rückfrage offen ist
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
        return Math.min(0.7, Math.max(0.25, best))
    }

    readonly property string undoText: {
        const time = profileState.previousTime ?? 0
        if (time <= 0) {
            return "Vor jedem Wechsel wird der jetzige Stand festgehalten; „Rückgängig“ holt ihn zurück."
        }
        const when = new Date(time * 1000).toLocaleString(Qt.locale(), "dd.MM.yyyy, HH:mm")
        return (profileState.previousCurrent ? "Der Desktop entspricht dem Stand vor dem letzten Wechsel (" : "Festgehalten vor dem letzten Wechsel: ")
               + when + " Uhr" + (profileState.previousCurrent ? ")." : "")
    }

    function dateText(seconds) {
        return seconds > 0 ? "Gesichert am " + new Date(seconds * 1000).toLocaleString(Qt.locale(), "dd.MM.yyyy, HH:mm") + " Uhr" : ""
    }

    // Für den Selbsttest im Paketbau: jede Rückfrage einmal öffnen und schließen – ein Fehler
    // darin fiele sonst erst beim Bedienen auf.
    // was einem Profil fehlt: { packages: [...], unknown: [...], count }
    property var missingInfo: ({ packages: [], unknown: [], count: 0 })

    // Die Suche nach den Paketen kann einige Sekunden dauern; sie läuft im Hintergrund, die
    // Rückfrage zeigt so lange „Suche …“.
    function askInstall(entry) {
        asked = entry
        missingInfo = ({ packages: [], unknown: [], count: 0 })
        backend.lookUpMissing(entry.id)
        installDialog.open()
    }

    Connections {
        target: page.backend

        function onMissingResultChanged() {
            if (page.backend.missingResult.length > 0) {
                page.missingInfo = JSON.parse(page.backend.missingResult)
            }
        }
    }

    function selfTestDialogs() {
        asked = entries.length > 0 ? entries[0] : null
        for (const d of [saveDialog, applyDialog, overwriteDialog, deleteDialog, installDialog]) {
            d.open()
            d.close()
        }
    }

    // Selbsttest: die Dock-Automatik – festlegen, einschalten, ausschalten
    function selfTestDock() {
        const before = dockSection.selfTestText()
        if (entries.length > 0) {
            dockSection.dock.choose("", entries[0].id)
            dockSection.dock.enable(true)
        }
        const text = before + " | " + dockSection.selfTestText()
        dockSection.dock.enable(false)
        dockSection.dock.choose("", "")
        return text
    }

    // Vom Hauptfenster gerufen, wenn es wieder nach vorn kommt.
    function refreshFromSystem() {
        dockSection.dock.load()
        if (!backend.busy) {
            backend.load()
        }
    }

    function ask(dialog, entry) {
        asked = entry
        selectedId = entry.id
        backend.dismissMessage()
        dialog.open()
    }

    title: "Profile"
    Component.onCompleted: backend.load()

    Connections {
        target: page.backend

        // was eben gesichert wurde, ist danach ausgewählt
        function onLastIdChanged() {
            if (page.backend.lastId.length > 0) {
                page.selectedId = page.backend.lastId
            }
        }
    }

    actions: [
        Kirigami.Action {
            text: "Rückgängig"
            icon.name: "edit-undo"
            tooltip: "Den Stand vor dem letzten Profilwechsel wiederherstellen"
            enabled: !page.backend.busy && (page.profileState.previousTime ?? 0) > 0 && !page.profileState.previousCurrent
            onTriggered: page.backend.undo()
        },
        Kirigami.Action {
            text: "Sichern …"
            icon.name: "document-save-as"
            tooltip: "Den jetzigen Desktop als Profil festhalten"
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
            onTriggered: page.ask(applyDialog, page.selected)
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
            text: "Ein Profil hält den ganzen Desktop fest: Theme und Akzentfarbe, das Wallpaper von Desktop und "
                  + "Sperrbildschirm und die Leisten. Anwenden stellt alles auf einmal um – etwa zwischen „Arbeit“ und „Abends“."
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

        Kirigami.PlaceholderMessage {
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.gridUnit * 2
            visible: page.entries.length === 0
            icon.name: "preferences-desktop-theme-global"
            text: "Noch keine Profile"
            explanation: "Richte den Desktop so ein, wie er sein soll, und halte ihn mit „Sichern …“ unter einem Namen fest."
            helpfulAction: Kirigami.Action {
                text: "Jetzigen Desktop sichern …"
                icon.name: "document-save-as"
                enabled: !page.backend.busy
                onTriggered: {
                    nameField.text = ""
                    saveDialog.open()
                }
            }
        }

        GridLayout {
            id: grid

            Layout.fillWidth: true
            visible: page.entries.length > 0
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
                    readonly property var c: modelData.colors
                    readonly property bool known: c !== null && c !== undefined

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

                        // der Desktop des Profils: Hintergrund, Leisten und Farben
                        LayoutSketch {
                            readonly property color cWindow: card.known ? card.c.window : Kirigami.Theme.backgroundColor
                            readonly property color cAccent: card.known ? card.c.accent : Kirigami.Theme.highlightColor

                            Layout.fillWidth: true
                            panels: card.modelData.panels
                            aspect: page.screenAspect
                            selected: card.isSelected
                            image: card.modelData.wallpaper.length > 0 ? page.backend.fileUrl(card.modelData.wallpaper) : ""
                            deskColor: Qt.tint(cWindow, Qt.alpha(cAccent, card.known ? 0.28 : 0.18))
                            windowColor: card.known ? card.c.view : Kirigami.Theme.backgroundColor
                            headerColor: card.known ? card.c.header : Kirigami.Theme.alternateBackgroundColor
                            textColor: card.known ? card.c.text : Kirigami.Theme.textColor
                            accentColor: cAccent
                            panelColor: cWindow
                            itemColor: card.known ? card.c.text : Kirigami.Theme.textColor
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            Kirigami.Heading {
                                Layout.fillWidth: true
                                level: 4
                                text: card.modelData.name
                                elide: Text.ElideRight
                            }
                            QQC2.Label {
                                visible: card.modelData.current
                                text: "aktiv"
                                color: Kirigami.Theme.positiveTextColor
                            }
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            Rectangle {
                                visible: card.modelData.accent.length > 0
                                implicitWidth: Kirigami.Units.iconSizes.small
                                implicitHeight: Kirigami.Units.iconSizes.small
                                radius: width / 2
                                color: card.modelData.accent.length > 0 ? card.modelData.accent : "transparent"
                                border.width: 1
                                border.color: Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(Kirigami.Theme.textColor, 0.3))
                            }
                            QQC2.Label {
                                Layout.fillWidth: true
                                wrapMode: Text.WordWrap
                                text: card.modelData.themeText + (card.modelData.accent.length > 0 ? ", Akzent " + card.modelData.accent : "")
                            }
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: Kirigami.Theme.disabledTextColor
                            text: "Leisten: " + card.modelData.layoutName
                                  + (card.modelData.wallpaperName.length > 0 ? "\nWallpaper: " + card.modelData.wallpaperName : "")
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            visible: card.modelData.missing.length > 0
                            spacing: Kirigami.Units.smallSpacing

                            QQC2.Label {
                                Layout.fillWidth: true
                                wrapMode: Text.WordWrap
                                color: Kirigami.Theme.neutralTextColor
                                text: "Hier nicht installiert, wird übersprungen: " + card.modelData.missing.join(", ")
                            }
                            PillButton {
                                text: "Installieren"
                                icon.name: "download"
                                enabled: !page.backend.busy
                                onClicked: page.askInstall(card.modelData)
                            }
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            visible: card.modelData.created > 0
                            color: Kirigami.Theme.disabledTextColor
                            font: Kirigami.Theme.smallFont
                            text: page.dateText(card.modelData.created)
                        }
                        // hält die Knöpfe unten, wenn die Karte höher ist als ihr Text
                        Item {
                            Layout.fillHeight: true
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            PillButton {
                                text: "Anwenden"
                                icon.name: "dialog-ok-apply"
                                enabled: !page.backend.busy
                                onClicked: page.ask(applyDialog, card.modelData)
                            }
                            Item {
                                Layout.fillWidth: true
                            }
                            QQC2.ToolButton {
                                icon.name: "document-save"
                                display: QQC2.AbstractButton.IconOnly
                                text: "Mit dem jetzigen Desktop überschreiben"
                                QQC2.ToolTip.text: text
                                QQC2.ToolTip.visible: hovered
                                enabled: !page.backend.busy
                                onClicked: page.ask(overwriteDialog, card.modelData)
                            }
                            QQC2.ToolButton {
                                icon.name: "edit-delete"
                                display: QQC2.AbstractButton.IconOnly
                                text: "Löschen"
                                QQC2.ToolTip.text: text
                                QQC2.ToolTip.visible: hovered
                                enabled: !page.backend.busy
                                onClicked: page.ask(deleteDialog, card.modelData)
                            }
                        }
                    }
                }
            }
            Repeater {
                model: Math.max(0, grid.columns - page.entries.length)

                delegate: Item {
                    Layout.fillWidth: true
                    implicitHeight: 0
                }
            }
        }

        // An- und Abstecken (seit 0.51)
        DockSection {
            id: dockSection

            Layout.topMargin: Kirigami.Units.largeSpacing
            profiles: page.entries
        }
    }

    Kirigami.PromptDialog {
        id: saveDialog

        title: "Jetzigen Desktop sichern"
        subtitle: "Unter welchem Namen soll das Profil stehen? Festgehalten werden Theme, Akzentfarbe, "
                  + "Wallpaper von Desktop und Sperrbildschirm und die Leisten."
        standardButtons: Kirigami.Dialog.NoButton
        onOpened: nameField.forceActiveFocus()

        QQC2.TextField {
            id: nameField

            placeholderText: "Name des Profils, z. B. Arbeit"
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
        id: applyDialog

        title: page.asked ? "Profil „" + page.asked.name + "“ anwenden?" : ""
        subtitle: "Theme, Akzentfarbe, Wallpaper und Leisten werden umgestellt. Ändern sich Leisten oder Wallpaper, "
                  + "startet die Arbeitsfläche dafür kurz neu. Der jetzige Stand wird festgehalten; „Rückgängig“ holt ihn zurück."
                  + (page.asked && page.asked.missing.length > 0 ? "\n\nHier nicht installiert, wird übersprungen: " + page.asked.missing.join(", ") : "")
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: applyDialog.close()
            },
            Kirigami.Action {
                text: "Anwenden"
                icon.name: "dialog-ok-apply"
                onTriggered: {
                    applyDialog.close()
                    if (page.asked) {
                        page.backend.apply(page.asked.id)
                    }
                }
            }
        ]
    }

    Kirigami.PromptDialog {
        id: overwriteDialog

        title: page.asked ? "Profil „" + page.asked.name + "“ überschreiben?" : ""
        subtitle: "Das Profil hält danach den Desktop fest, wie er jetzt ist. Was es bisher festhielt, geht verloren."
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: overwriteDialog.close()
            },
            Kirigami.Action {
                text: "Überschreiben"
                icon.name: "document-save"
                onTriggered: {
                    overwriteDialog.close()
                    if (page.asked) {
                        page.backend.overwrite(page.asked.id)
                    }
                }
            }
        ]
    }

    Kirigami.PromptDialog {
        id: deleteDialog

        title: page.asked ? "Profil „" + page.asked.name + "“ löschen?" : ""
        subtitle: "Am Desktop ändert sich dadurch nichts."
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
                        page.backend.remove(page.asked.id)
                        if (page.selectedId === page.asked.id) {
                            page.selectedId = ""
                        }
                    }
                }
            }
        ]
    }

    Kirigami.PromptDialog {
        id: installDialog

        title: "Fehlendes installieren?"
        subtitle: page.backend.looking ? "Suche die Pakete, die die fehlenden Bestandteile mitbringen …" : ((page.missingInfo.packages.length > 0
                   ? "Diese Pakete bringen die fehlenden Bestandteile mit: " + page.missingInfo.packages.join(", ")
                     + ". Das System fragt nach dem Passwort."
                   : "Für die fehlenden Bestandteile ließ sich kein Paket finden.")
                  + (page.missingInfo.unknown.length > 0
                     ? "\n\nOhne bekanntes Paket: " + page.missingInfo.unknown.join(", ")
                       + ". Welches Paket eine Datei enthält, zeigt „pacman -F“ – dafür muss die Dateiliste einmal geladen sein (sudo pacman -Fy)."
                     : ""))
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: page.missingInfo.packages.length > 0 ? "Abbrechen" : "Schließen"
                icon.name: "dialog-cancel"
                onTriggered: installDialog.close()
            },
            Kirigami.Action {
                text: "Installieren"
                icon.name: "download"
                enabled: !page.backend.looking && page.missingInfo.packages.length > 0
                onTriggered: {
                    installDialog.close()
                    if (page.asked) {
                        page.backend.installMissing(page.asked.id)
                    }
                }
            }
        ]
    }
}
