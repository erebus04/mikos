// Theme: das Aussehen des Desktops als Ganzes wählen – das Design von MikOS, eigene gesicherte
// Stände und die installierten Designs von Plasma. Eigene Themes lassen sich sichern,
// exportieren, importieren und löschen. Wallpaper und Leisten gehören nicht zum Theme.
import QtQuick
import QtQuick.Layouts
import QtQuick.Window
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    // Die Verbindung zur Programmlogik (app/src/themes.rs)
    readonly property Themes backend: Themes {}
    // [{ id, name, origin, description, note, preview, colors, components: [{ id, label, value, installed }], current, missing }]
    readonly property var entries: JSON.parse(backend.entriesJson.length > 0 ? backend.entriesJson : "[]")
    readonly property var groups: [
        { origin: "mikos", title: "MikOS", empty: "" },
        { origin: "saved", title: "Eigene Themes",
          empty: "Noch keine eigenen Themes. „Sichern …“ hält den jetzigen Stand unter einem Namen fest." },
        { origin: "global", title: "Installierte Globale Designs", empty: "" }
    ]

    property string selectedId: ""
    readonly property var selected: entries.find(e => e.id === selectedId) ?? null
    // der Stand vor dem letzten Wechsel (Theme, Darstellung oder Vorgabe), für „Rückgängig“
    readonly property var previous: entries.find(e => e.id === "saved:vor-dem-letzten-wechsel") ?? null

    function missingText(n) {
        return n === 1 ? "1 Bestandteil fehlt" : n + " Bestandteile fehlen"
    }

    // Für den Selbsttest im Paketbau: jede Rückfrage einmal öffnen und schließen – ein Fehler
    // darin fiele sonst erst beim Bedienen auf.
    function selfTestDialogs() {
        missingInfo = { packages: ["beispiel"], unknown: ["Icons „X“"], count: 2 }
        for (const d of [saveDialog, confirmDialog, deleteDialog, exportChoice, installDialog]) {
            d.open()
            d.close()
        }
    }

    // was einem Theme fehlt: { packages: [...], unknown: [...], count }
    property var missingInfo: ({ packages: [], unknown: [], count: 0 })
    property string missingFor: ""

    // Die Suche nach den Paketen kann einige Sekunden dauern; sie läuft im Hintergrund, die
    // Rückfrage zeigt so lange „Suche …“.
    function askInstall(id) {
        missingFor = id
        missingInfo = ({ packages: [], unknown: [], count: 0 })
        backend.lookUpMissing(id)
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

    // Vom Hauptfenster gerufen, wenn es wieder nach vorn kommt.
    function refreshFromSystem() {
        if (!backend.busy) {
            backend.load()
        }
    }

    // Akzentfarbe: { current, default, custom, presets: [{ name, color }] }
    readonly property var accent: JSON.parse(backend.accentJson.length > 0 ? backend.accentJson : "{}")
    readonly property var accentPresets: accent.presets ?? []
    // Hell oder dunkel: { available, current: "light" | "dark" | "" }
    readonly property var appearance: JSON.parse(backend.appearanceJson.length > 0 ? backend.appearanceJson : "{}")

    title: "Theme"
    Component.onCompleted: backend.load()

    ColorDialog {
        id: colorDialog

        title: "Akzentfarbe wählen"
        onAccepted: {
            // als #rrggbb, ohne Deckkraft
            const part = v => Math.round(v * 255).toString(16).padStart(2, "0")
            page.backend.applyAccent("#" + part(selectedColor.r) + part(selectedColor.g) + part(selectedColor.b))
        }
    }

    Connections {
        target: page.backend

        // was eben gesichert oder importiert wurde, ist danach ausgewählt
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
            tooltip: "Den Stand vor dem letzten Wechsel von Theme oder Darstellung wiederherstellen"
            enabled: !page.backend.busy && page.previous !== null && !page.previous.current
            onTriggered: page.backend.apply(page.previous.id)
        },
        Kirigami.Action {
            text: "Sichern …"
            icon.name: "document-save-as"
            tooltip: "Den jetzigen Stand als eigenes Theme festhalten"
            enabled: !page.backend.busy
            onTriggered: {
                nameField.text = ""
                saveDialog.open()
            }
        },
        Kirigami.Action {
            text: "Importieren …"
            icon.name: "document-import"
            enabled: !page.backend.busy
            onTriggered: importDialog.open()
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

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: "Ein Theme legt Farben, Stile, Icons, Mauszeiger und Fensterrahmen fest. Wallpaper und Leisten haben eigene Seiten."
            }
            QQC2.BusyIndicator {
                Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                running: page.backend.busy
                visible: running
            }
        }

        // Darstellung: hell oder dunkel (nur auf MikOS), dazu die Akzentfarbe – beides unabhängig
        // vom Theme. Das erste Farbfeld ist die Farbe der Vorgaben für die geltende Darstellung.
        Card {
            Layout.fillWidth: true
            visible: page.accentPresets.length > 0 || page.appearance.available === true

            contentItem: ColumnLayout {
                spacing: Kirigami.Units.smallSpacing

                RowLayout {
                    Layout.fillWidth: true
                    Layout.bottomMargin: Kirigami.Units.largeSpacing
                    visible: page.appearance.available === true
                    spacing: Kirigami.Units.smallSpacing

                    Kirigami.Heading {
                        Layout.fillWidth: true
                        level: 4
                        text: "Darstellung"
                    }
                    PillButton {
                        text: "Dunkel"
                        icon.name: "weather-clear-night"
                        checkable: true
                        checked: page.appearance.current === "dark"
                        enabled: !page.backend.busy
                        tip: "Die dunkle Darstellung von MikOS, so wie es ausgeliefert wird"
                        // gedrückt bleibt, was gilt – bis der neue Stand eingelesen ist
                        onClicked: {
                            checked = Qt.binding(() => page.appearance.current === "dark")
                            if (page.appearance.current !== "dark") {
                                page.backend.applyAppearance("dark")
                            }
                        }
                    }
                    PillButton {
                        text: "Hell"
                        icon.name: "weather-clear"
                        checkable: true
                        checked: page.appearance.current === "light"
                        enabled: !page.backend.busy
                        tip: "Helle Farben für Plasma, KDE-, Qt- und GTK-Programme; Wallpaper, Leisten und Fensterrahmen bleiben"
                        onClicked: {
                            checked = Qt.binding(() => page.appearance.current === "light")
                            if (page.appearance.current !== "light") {
                                page.backend.applyAppearance("light")
                            }
                        }
                    }
                }

                // Farbton (seit 0.37): die dunklen Farbschemas von MikOS. Nur das Farbschema wechselt; aus der
                // hellen Darstellung heraus wird zuerst auf die dunkle umgestellt.
                RowLayout {
                    Layout.fillWidth: true
                    Layout.bottomMargin: Kirigami.Units.largeSpacing
                    visible: page.appearance.available === true && (page.appearance.variants ?? []).length > 0
                    spacing: Kirigami.Units.smallSpacing

                    Kirigami.Heading {
                        Layout.fillWidth: true
                        level: 4
                        text: "Farbton"
                    }
                    Repeater {
                        model: page.appearance.variants ?? []

                        delegate: PillButton {
                            id: tone

                            required property var modelData
                            readonly property bool current: page.appearance.current === "dark" && page.appearance.scheme === modelData.id

                            text: modelData.name
                            checkable: true
                            checked: current
                            enabled: !page.backend.busy
                            // Farbfeld: Fensterfarbe mit einem Punkt in der Akzentfarbe
                            leftPadding: toneSwatch.width + Kirigami.Units.largeSpacing * 1.4
                            rightPadding: Kirigami.Units.largeSpacing * 1.6
                            QQC2.ToolTip.text: "Das dunkle Farbschema „MikOS " + modelData.name + "“; Icons, Leisten und Wallpaper bleiben"
                            QQC2.ToolTip.visible: hovered
                            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                            onClicked: {
                                checked = Qt.binding(() => tone.current)
                                if (!tone.current) {
                                    page.backend.applyAppearance(modelData.id)
                                }
                            }

                            Rectangle {
                                id: toneSwatch

                                x: Kirigami.Units.largeSpacing * 0.8
                                anchors.verticalCenter: parent.verticalCenter
                                width: Kirigami.Units.iconSizes.small
                                height: width
                                radius: width / 4
                                color: tone.modelData.window
                                border.width: 1
                                border.color: Qt.alpha(Kirigami.Theme.textColor, 0.35)

                                Rectangle {
                                    anchors.centerIn: parent
                                    width: parent.width * 0.45
                                    height: width
                                    radius: width / 2
                                    color: tone.modelData.accent
                                }
                            }
                        }
                    }
                }

                // Icons (seit 0.43): die Icon-Themes von MikOS. Gewählt wird die Fassung der geltenden Darstellung;
                // beim Wechsel Hell/Dunkel bleibt die Wahl. Vorschau: der Ordner „Downloads“ aus dem Theme.
                RowLayout {
                    Layout.fillWidth: true
                    Layout.bottomMargin: Kirigami.Units.largeSpacing
                    visible: page.appearance.available === true && (page.appearance.icons ?? []).length > 0
                    spacing: Kirigami.Units.smallSpacing

                    Kirigami.Heading {
                        Layout.fillWidth: true
                        level: 4
                        text: "Icons"
                    }
                    Repeater {
                        model: page.appearance.icons ?? []

                        delegate: PillButton {
                            id: iconStyle

                            required property var modelData

                            text: modelData.name
                            checkable: true
                            checked: modelData.current
                            enabled: !page.backend.busy
                            leftPadding: (iconPreview.visible ? iconPreview.width + Kirigami.Units.largeSpacing * 1.4 : Kirigami.Units.largeSpacing * 1.6)
                            rightPadding: Kirigami.Units.largeSpacing * 1.6
                            tip: modelData.text
                            onClicked: {
                                checked = Qt.binding(() => iconStyle.modelData.current)
                                if (!iconStyle.modelData.current) {
                                    page.backend.applyIcons(modelData.id)
                                }
                            }

                            // farbig, nicht als Maske wie die Icons der Knöpfe
                            Image {
                                id: iconPreview

                                x: Kirigami.Units.largeSpacing * 0.8
                                anchors.verticalCenter: parent.verticalCenter
                                width: Kirigami.Units.iconSizes.small
                                height: width
                                visible: iconStyle.modelData.preview !== ""
                                source: visible ? "file://" + iconStyle.modelData.preview : ""
                                sourceSize.width: width * Screen.devicePixelRatio
                                sourceSize.height: height * Screen.devicePixelRatio
                                asynchronous: true
                            }
                        }
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    Kirigami.Heading {
                        Layout.fillWidth: true
                        level: 4
                        text: "Akzentfarbe"
                    }
                    QQC2.Label {
                        text: page.accent.custom ? "eigene Farbe " + page.accent.current : "wie vorgegeben"
                        color: Kirigami.Theme.disabledTextColor
                    }
                }
                Flow {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 0
                    spacing: Kirigami.Units.smallSpacing

                    Repeater {
                        model: page.accentPresets

                        delegate: QQC2.AbstractButton {
                            id: swatch

                            required property var modelData
                            required property int index
                            readonly property bool isCurrent: modelData.color === page.accent.current

                            implicitWidth: Kirigami.Units.gridUnit * 2
                            implicitHeight: Kirigami.Units.gridUnit * 2
                            enabled: !page.backend.busy
                            Accessible.name: modelData.name + (isCurrent ? ", gewählt" : "")
                            QQC2.ToolTip.text: modelData.name
                            QQC2.ToolTip.visible: hovered
                            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                            onClicked: index === 0 ? page.backend.resetAccent() : page.backend.applyAccent(modelData.color)

                            background: Rectangle {
                                radius: width / 2
                                color: swatch.modelData.color
                                border.width: swatch.isCurrent ? 3 : 1
                                border.color: swatch.isCurrent ? Kirigami.Theme.textColor
                                    : Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.3)
                            }
                        }
                    }
                    PillButton {
                        text: "Eigene …"
                        icon.name: "color-picker"
                        enabled: !page.backend.busy
                        onClicked: {
                            if (page.accent.current.length > 0) {
                                colorDialog.selectedColor = page.accent.current
                            }
                            colorDialog.open()
                        }
                    }
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    color: Kirigami.Theme.disabledTextColor
                    text: "Die Akzentfarbe gilt für Plasma, KDE- und Qt-Programme. GTK-Programme und die Ordner-Icons behalten die Farbe des Themes."
                }
            }
        }

        // Das gewählte Theme: woraus es besteht, was damit geht
        Card {
            Layout.fillWidth: true
            visible: page.selected !== null

            contentItem: ColumnLayout {
                spacing: Kirigami.Units.smallSpacing

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    Kirigami.Heading {
                        Layout.fillWidth: true
                        level: 3
                        text: page.selected ? page.selected.name : ""
                        elide: Text.ElideRight
                    }
                    PillButton {
                        text: "Exportieren …"
                        icon.name: "document-export"
                        enabled: !page.backend.busy
                        onClicked: exportChoice.open()
                    }
                    PillButton {
                        visible: page.selected !== null && page.selected.origin === "saved"
                        text: "Löschen"
                        icon.name: "edit-delete"
                        enabled: !page.backend.busy
                        onClicked: deleteDialog.open()
                    }
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    visible: page.selected !== null && page.selected.note.length > 0
                    text: page.selected ? page.selected.note : ""
                    wrapMode: Text.WordWrap
                }
                GridLayout {
                    Layout.fillWidth: true
                    Layout.topMargin: Kirigami.Units.smallSpacing
                    columns: 2
                    columnSpacing: Kirigami.Units.largeSpacing
                    rowSpacing: Kirigami.Units.smallSpacing / 2

                    Repeater {
                        model: page.selected ? page.selected.components.filter(c => c.value.length > 0) : []

                        delegate: QQC2.Label {
                            required property var modelData
                            required property int index

                            Layout.row: index
                            Layout.column: 0
                            text: modelData.label
                            color: Kirigami.Theme.disabledTextColor
                        }
                    }
                    Repeater {
                        model: page.selected ? page.selected.components.filter(c => c.value.length > 0) : []

                        delegate: QQC2.Label {
                            required property var modelData
                            required property int index

                            Layout.row: index
                            Layout.column: 1
                            Layout.fillWidth: true
                            text: modelData.value + (modelData.installed ? "" : "  –  nicht installiert")
                            color: modelData.installed ? Kirigami.Theme.textColor : Kirigami.Theme.negativeTextColor
                            elide: Text.ElideRight
                        }
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    visible: page.selected !== null && page.selected.missing > 0
                    spacing: Kirigami.Units.smallSpacing

                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.disabledTextColor
                        text: page.selected && page.selected.origin === "saved"
                              ? "Was nicht installiert ist, wird beim Anwenden übersprungen – oder hier nachinstalliert."
                              : "Fehlende Bestandteile lassen sich nachinstallieren."
                    }
                    PillButton {
                        text: "Installieren"
                        icon.name: "download"
                        enabled: !page.backend.busy
                        onClicked: page.askInstall(page.selected.id)
                    }
                }
            }
        }

        Repeater {
            model: page.groups

            delegate: ColumnLayout {
                id: group

                required property var modelData
                readonly property var shown: page.entries.filter(e => e.origin === modelData.origin)

                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing
                visible: shown.length > 0 || modelData.empty.length > 0

                SectionHeading {
                    text: group.modelData.title
                    iconName: "color-management"
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    visible: group.shown.length === 0
                    wrapMode: Text.WordWrap
                    color: Kirigami.Theme.disabledTextColor
                    text: group.modelData.empty
                }
                GridLayout {
                    id: grid

                    // So viele Spalten, wie Karten von mindestens 18 Einheiten Breite nebeneinander
                    // passen; alle Spalten gleich breit. In einer Reihe sind die Karten durch
                    // fillHeight auch gleich hoch.
                    Layout.fillWidth: true
                    visible: group.shown.length > 0
                    columns: Math.max(1, Math.floor((page.width - Kirigami.Units.gridUnit * 2 + columnSpacing) / (Kirigami.Units.gridUnit * 18 + columnSpacing)))
                    rowSpacing: Kirigami.Units.largeSpacing
                    columnSpacing: Kirigami.Units.largeSpacing
                    uniformCellWidths: true

                    Repeater {
                        model: group.shown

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

                                // Vorschaubild des Designs, wenn es eines mitbringt …
                                Rectangle {
                                    Layout.fillWidth: true
                                    implicitHeight: Math.round(width * 9 / 16)
                                    visible: card.modelData.preview.length > 0
                                    radius: Kirigami.Units.cornerRadius
                                    color: Kirigami.Theme.alternateBackgroundColor
                                    border.width: card.isSelected ? 3 : 1
                                    border.color: card.isSelected ? Kirigami.Theme.highlightColor
                                        : Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.25)
                                    clip: true

                                    Image {
                                        anchors.fill: parent
                                        anchors.margins: parent.border.width
                                        source: card.modelData.preview.length > 0 ? page.backend.fileUrl(card.modelData.preview) : ""
                                        fillMode: Image.PreserveAspectCrop
                                        asynchronous: true
                                        sourceSize.width: 640
                                    }
                                }
                                // … sonst eine Zeichnung aus den Farben des Farbschemas
                                ThemeSketch {
                                    Layout.fillWidth: true
                                    visible: card.modelData.preview.length === 0
                                    colors: card.modelData.colors
                                    selected: card.isSelected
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
                                QQC2.Label {
                                    Layout.fillWidth: true
                                    text: card.modelData.description
                                    wrapMode: Text.WordWrap
                                    maximumLineCount: 3
                                    elide: Text.ElideRight
                                    color: Kirigami.Theme.disabledTextColor
                                }
                                QQC2.Label {
                                    Layout.fillWidth: true
                                    visible: card.modelData.missing > 0
                                    text: page.missingText(card.modelData.missing)
                                    color: Kirigami.Theme.neutralTextColor
                                }
                                // hält den Inhalt oben, wenn die Karte höher ist als ihr Text
                                Item {
                                    Layout.fillHeight: true
                                }
                            }
                        }
                    }
                    // Stehen in der Gruppe weniger Karten als Spalten da sind, füllen leere Plätze
                    // die Reihe auf – sonst würde sich eine einzelne Karte über das Fenster dehnen.
                    Repeater {
                        model: Math.max(0, grid.columns - group.shown.length)

                        delegate: Item {
                            Layout.fillWidth: true
                            implicitHeight: 0
                        }
                    }
                }
            }
        }
    }

    Kirigami.PromptDialog {
        id: saveDialog

        title: "Jetzigen Stand sichern"
        subtitle: "Unter welchem Namen soll das Theme in der Auswahl stehen?"
        standardButtons: Kirigami.Dialog.NoButton
        onOpened: nameField.forceActiveFocus()

        QQC2.TextField {
            id: nameField

            placeholderText: "Name des Themes"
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
        id: confirmDialog

        title: page.selected ? "„" + page.selected.name + "“ anwenden?" : ""
        subtitle: (page.selected && page.selected.note.length > 0 ? page.selected.note + " " : "")
                  + "Der jetzige Stand wird vorher als „Stand vor dem letzten Wechsel“ unter den eigenen Themes festgehalten."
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
        id: deleteDialog

        title: page.selected ? "„" + page.selected.name + "“ löschen?" : ""
        subtitle: "Gelöscht wird nur der Eintrag in MikOS Cockpit. Am eingestellten Aussehen ändert das nichts."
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
                    if (page.selected) {
                        const id = page.selected.id
                        page.selectedId = ""
                        page.backend.remove(id)
                    }
                }
            }
        ]
    }

    FileDialog {
        id: importDialog

        title: "Theme importieren"
        nameFilters: ["Themes von MikOS Cockpit (*.json *.tar.gz *.tgz)", "Alle Dateien (*)"]
        onAccepted: page.backend.importFrom(selectedFile)
    }

    FileDialog {
        id: exportDialog

        // samt Dateien (Archiv) oder nur die Namen
        property bool withFiles: false

        title: withFiles ? "Theme samt Dateien exportieren" : "Theme exportieren"
        fileMode: FileDialog.SaveFile
        defaultSuffix: withFiles ? "tar.gz" : "json"
        nameFilters: withFiles ? ["Archiv samt Dateien (*.tar.gz)"] : ["Themes von MikOS Cockpit (*.json)"]
        onAccepted: {
            if (page.selected) {
                page.backend.exportTo(page.selected.id, selectedFile, withFiles)
            }
        }
    }

    Kirigami.PromptDialog {
        id: exportChoice

        title: page.selected ? "„" + page.selected.name + "“ exportieren" : ""
        subtitle: "Nur die Namen: eine kleine Textdatei; auf einem anderen Rechner müssen die Bestandteile installiert sein.\n\n"
                  + "Samt Dateien: ein Archiv mit Farbschema, Plasma-Stil, Icons, Mauszeiger und GTK-Theme, "
                  + "so wie sie hier installiert sind. Das Globale Design und Programmteile (Anwendungsstil, manche "
                  + "Fensterrahmen) kommen nur beim Namen mit – sie können Programmcode enthalten."
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: exportChoice.close()
            },
            Kirigami.Action {
                text: "Nur die Namen …"
                icon.name: "text-x-generic"
                onTriggered: {
                    exportChoice.close()
                    exportDialog.withFiles = false
                    exportDialog.open()
                }
            },
            Kirigami.Action {
                text: "Samt Dateien …"
                icon.name: "package-x-generic"
                onTriggered: {
                    exportChoice.close()
                    exportDialog.withFiles = true
                    exportDialog.open()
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
                    page.backend.installMissing(page.missingFor)
                }
            }
        ]
    }
}
