// Übersicht: der Desktop auf einen Blick. Oben ein Bild des jetzigen Stands – Wallpaper, Leisten
// und Farben – mit dem Vergleich zu den Vorgaben von MikOS in einem Satz; darunter drei Kacheln,
// die zu den Seiten Wallpaper, Layout und Theme führen; zuletzt, was von den Vorgaben abweicht,
// mit dem Weg zurück für jede einzelne Einstellung.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    required property Studio studio
    // Sichern, MikOS wiederherstellen und einzelne Vorgaben übernehmen erledigt die Programmlogik
    // der Theme-Seite (app/src/themes.rs).
    readonly property Themes backend: Themes {}
    // Zeilen aus der Programmlogik: [{ id, label, current, expected, state }]
    readonly property var rows: JSON.parse(studio.rowsJson)
    // Das Gesamtbild: { headline, compared, matching, differing, unset, colors, themeName,
    //   wallpaperName, wallpaperImage, panels, layoutName, layoutDetail, layoutBackups }
    readonly property var desk: JSON.parse(studio.deskJson)
    // Zeichnungen der neun Einstellungen: [{ id, image, colors, ownColors, icons }]
    readonly property var sketches: JSON.parse(studio.sketchesJson.length > 0 ? studio.sketchesJson : "[]")
    // was nicht der Vorgabe entspricht
    readonly property var open: rows.filter(r => r.state === "differs" || r.state === "unset")
    // die ganze Liste zeigen, nicht nur die Abweichungen
    property bool showAll: false
    // Platz für Bild und Text nebeneinander
    readonly property bool wide: width > Kirigami.Units.gridUnit * 36
    // Kacheln untereinander statt nebeneinander
    readonly property bool stacked: width <= Kirigami.Units.gridUnit * 30

    // Der Benutzer möchte zu einer anderen Seite: "wallpaper", "layout" oder "theme"
    signal openRequested(string name)

    // Für den Selbsttest im Paketbau: jede Rückfrage einmal öffnen und schließen.
    function selfTestDialogs() {
        for (const d of [saveDialog, resetDialog]) {
            d.open()
            d.close()
        }
    }

    function rowValue(id) {
        const row = rows.find(r => r.id === id)
        return row ? row.current : ""
    }

    title: "Mein Desktop"
    // Auf einer anderen Seite kann sich inzwischen etwas geändert haben.
    Component.onCompleted: studio.refresh()

    Connections {
        target: page.backend

        // nach dem Anwenden den Stand neu lesen
        function onBusyChanged() {
            if (!page.backend.busy) {
                page.studio.refresh()
            }
        }
    }

    actions: [
        Kirigami.Action {
            text: "Neu einlesen"
            icon.name: "view-refresh"
            onTriggered: page.studio.refresh()
        }
    ]

    // Ein Merkmal in einem abgerundeten Feld: „7 von 9 wie MikOS-Vorgabe“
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

    // Eine Kachel, die zu einer Seite führt: Vorschau, Bezeichnung, Name und ein Satz dazu.
    component Tile: Card {
        id: tile

        property string kind
        property string name
        property string detail
        // Satz in Link-Farbe: wohin die Kachel führt
        property string hint
        property string target
        property Component preview

        Layout.fillWidth: true
        Layout.fillHeight: true
        // feste Wunschbreite: Die Breite der Karte hängt nicht von ihrem Inhalt ab (siehe SystemPage, Section)
        Layout.preferredWidth: Kirigami.Units.gridUnit * 12
        showClickFeedback: true
        Accessible.name: kind + ": " + name + ". " + hint
        onClicked: page.openRequested(tile.target)

        contentItem: GridLayout {
            columns: page.stacked ? 2 : 1
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.smallSpacing

            Item {
                Layout.fillWidth: !page.stacked
                Layout.preferredWidth: page.stacked ? Kirigami.Units.gridUnit * 10 : -1
                Layout.alignment: Qt.AlignTop
                implicitHeight: Math.round(width * 9 / 16)

                Loader {
                    anchors.fill: parent
                    sourceComponent: tile.preview
                }
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                QQC2.Label {
                    Layout.fillWidth: true
                    text: tile.kind
                    font: Kirigami.Theme.smallFont
                    color: Kirigami.Theme.disabledTextColor
                }
                Kirigami.Heading {
                    Layout.fillWidth: true
                    level: 4
                    text: tile.name
                    elide: Text.ElideRight
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    visible: tile.detail.length > 0
                    text: tile.detail
                    wrapMode: Text.WordWrap
                    maximumLineCount: 2
                    elide: Text.ElideRight
                    color: Kirigami.Theme.disabledTextColor
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    Layout.topMargin: Kirigami.Units.smallSpacing
                    text: tile.hint
                    color: Kirigami.Theme.linkColor
                    elide: Text.ElideRight
                }
                // hält den Text oben, wenn die Kachel höher ist
                Item {
                    Layout.fillHeight: true
                }
            }
        }
    }

    // Eine der acht Einstellungen als Kachel: kleine Zeichnung, Name, eingestellter Wert, Vergleich mit der Vorgabe.
    component SettingTile: Card {
        id: tile

        required property var modelData
        readonly property var sketch: page.sketches.find(s => s.id === modelData.id) ?? null
        readonly property string rowState: modelData.state

        Layout.fillWidth: true
        Layout.fillHeight: true
        // Die Breite gibt das Raster vor; lange Namen werden gekürzt statt die Kachel zu verbreitern.
        Layout.preferredWidth: Kirigami.Units.gridUnit * 12

        contentItem: ColumnLayout {
            spacing: Kirigami.Units.smallSpacing

            SettingSketch {
                Layout.fillWidth: true
                info: tile.sketch
                imageUrl: tile.sketch && tile.sketch.image.length > 0 ? page.backend.fileUrl(tile.sketch.image) : ""
                iconUrls: tile.sketch ? tile.sketch.icons.map(p => page.backend.fileUrl(p)) : []
            }
            QQC2.Label {
                Layout.fillWidth: true
                text: tile.modelData.label
                opacity: 0.7
                elide: Text.ElideRight
            }
            QQC2.Label {
                Layout.fillWidth: true
                text: tile.modelData.current.length > 0 ? (tile.modelData.currentName || tile.modelData.current) : "nicht eingestellt"
                font.weight: Font.DemiBold
                elide: Text.ElideRight

                // die Kennung, unter der die Einstellung gespeichert ist – nur wenn sie anders heißt
                HoverHandler {
                    id: valueHover
                }
                QQC2.ToolTip.text: "Kennung: " + tile.modelData.current
                QQC2.ToolTip.visible: valueHover.hovered && tile.modelData.current.length > 0
                                      && (tile.modelData.currentName || tile.modelData.current) !== tile.modelData.current
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
            }
            RowLayout {
                Layout.fillWidth: true
                visible: tile.rowState === "match" || tile.rowState === "differs" || tile.rowState === "unset"
                spacing: Kirigami.Units.smallSpacing

                Kirigami.Icon {
                    Layout.preferredWidth: Kirigami.Units.iconSizes.small
                    Layout.preferredHeight: Kirigami.Units.iconSizes.small
                    source: tile.rowState === "match" ? "emblem-ok-symbolic" : tile.rowState === "differs" ? "dialog-warning" : "dialog-question"
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    text: tile.rowState === "match" ? "wie die Vorgabe" : "Vorgabe: " + (tile.modelData.expectedName || tile.modelData.expected)
                    color: tile.rowState === "match" ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.neutralTextColor
                    elide: Text.ElideRight
                }
            }
            // hält den Inhalt oben, wenn die Kachel höher ist als ihr Text
            Item {
                Layout.fillHeight: true
            }
        }
    }

    // Eine Einstellung: Stand, eingestellter Wert, Vorgabe – auf Wunsch mit dem Knopf zurück zur Vorgabe.
    component SettingRow: ColumnLayout {
        id: entry

        required property var modelData
        property bool withButton: false

        Layout.fillWidth: true
        spacing: 0

        Kirigami.Separator {
            Layout.fillWidth: true
        }
        RowLayout {
            Layout.fillWidth: true
            Layout.topMargin: Kirigami.Units.smallSpacing
            Layout.bottomMargin: Kirigami.Units.smallSpacing
            spacing: Kirigami.Units.largeSpacing

            Kirigami.Icon {
                Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                source: entry.modelData.state === "match" ? "emblem-ok-symbolic"
                    : entry.modelData.state === "differs" ? "dialog-warning"
                    : entry.modelData.state === "unset" ? "dialog-question"
                    : "preferences-desktop-theme-global"
                fallback: "dialog-information"
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                QQC2.Label {
                    Layout.fillWidth: true
                    text: entry.modelData.label
                    opacity: 0.7
                    elide: Text.ElideRight
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    text: entry.modelData.current.length > 0 ? (entry.modelData.currentName || entry.modelData.current) : "nicht eingestellt"
                    font.weight: Font.DemiBold
                    elide: Text.ElideRight
                }
            }
            QQC2.Label {
                Layout.maximumWidth: page.width * (entry.withButton ? 0.28 : 0.4)
                visible: entry.modelData.state === "differs" || entry.modelData.state === "unset"
                text: "Vorgabe: " + (entry.modelData.expectedName || entry.modelData.expected)
                color: Kirigami.Theme.neutralTextColor
                elide: Text.ElideRight
                horizontalAlignment: Text.AlignRight
            }
            QQC2.Label {
                visible: entry.modelData.state === "match"
                text: "entspricht der Vorgabe"
                color: Kirigami.Theme.positiveTextColor
            }
            PillButton {
                visible: entry.withButton
                text: "Vorgabe übernehmen"
                enabled: !page.backend.busy
                onClicked: page.backend.applyDefault(entry.modelData.id)
            }
        }
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.backend.message.length > 0
            type: page.backend.messageOk ? Kirigami.MessageType.Positive : Kirigami.MessageType.Error
            text: page.backend.message
        }

        // Der Desktop, wie er jetzt aussieht, und der Vergleich in einem Satz
        Card {
            Layout.fillWidth: true

            contentItem: GridLayout {
                columns: page.wide ? 2 : 1
                columnSpacing: Kirigami.Units.gridUnit
                rowSpacing: Kirigami.Units.largeSpacing

                LayoutSketch {
                    // Farben des eingestellten Farbschemas; ist es nicht zu finden, die des Programms
                    readonly property var c: page.desk.colors
                    readonly property bool known: c !== null && c !== undefined
                    readonly property color cWindow: known ? c.window : Kirigami.Theme.backgroundColor
                    readonly property color cAccent: known ? c.accent : Kirigami.Theme.highlightColor

                    Layout.fillWidth: true
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 20
                    Layout.maximumWidth: Kirigami.Units.gridUnit * 30
                    Layout.alignment: Qt.AlignTop
                    panels: page.desk.panels
                    detailed: true
                    image: page.desk.wallpaperImage.length > 0 ? page.backend.fileUrl(page.desk.wallpaperImage) : ""
                    deskColor: Kirigami.ColorUtils.linearInterpolation(cWindow, cAccent, known ? 0.28 : 0.18)
                    windowColor: known ? c.view : Kirigami.Theme.backgroundColor
                    headerColor: known ? c.header : Kirigami.Theme.alternateBackgroundColor
                    textColor: known ? c.text : Kirigami.Theme.textColor
                    accentColor: cAccent
                    panelColor: cWindow
                    itemColor: known ? c.text : Kirigami.Theme.textColor
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 20
                    Layout.alignment: Qt.AlignVCenter
                    spacing: Kirigami.Units.smallSpacing

                    QQC2.Label {
                        Layout.fillWidth: true
                        text: "So ist dein Desktop gerade eingestellt"
                        color: Kirigami.Theme.disabledTextColor
                        wrapMode: Text.WordWrap
                    }
                    Kirigami.Heading {
                        Layout.fillWidth: true
                        level: 2
                        text: page.desk.headline
                        wrapMode: Text.WordWrap
                    }
                    Flow {
                        Layout.fillWidth: true
                        Layout.preferredWidth: 0
                        Layout.topMargin: Kirigami.Units.smallSpacing
                        visible: page.desk.compared > 0
                        spacing: Kirigami.Units.smallSpacing

                        Chip {
                            text: page.desk.matching + " von " + page.desk.compared + " wie MikOS-Vorgabe" + (page.desk.light ? " (hell)" : "")
                        }
                        Chip {
                            visible: page.desk.differing > 0
                            tone: Kirigami.Theme.neutralTextColor
                            text: page.desk.differing === 1 ? "1 weicht ab" : page.desk.differing + " weichen ab"
                        }
                        Chip {
                            visible: page.desk.unset > 0
                            tone: Kirigami.Theme.disabledTextColor
                            text: page.desk.unset + " nicht gesetzt"
                        }
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        Layout.topMargin: Kirigami.Units.smallSpacing
                        wrapMode: Text.WordWrap
                        text: !page.studio.mikos
                            ? "Das ist kein MikOS-System (" + page.studio.systemName + "). Es gibt keine Vorgaben zum Vergleich; angezeigt wird, was eingestellt ist."
                            : page.desk.differing > 0
                                ? "Abweichungen sind erlaubt – eigene Einstellungen bleiben bei Updates erhalten."
                                : page.desk.unset > 0 ? "Was nicht gesetzt ist, folgt dem, was Plasma von sich aus nimmt."
                                                      : "Alles entspricht den Vorgaben von MikOS."
                    }
                    Flow {
                        Layout.fillWidth: true
                        Layout.preferredWidth: 0
                        Layout.topMargin: Kirigami.Units.largeSpacing
                        spacing: Kirigami.Units.smallSpacing

                        PillButton {
                            text: "Als Theme sichern …"
                            icon.name: "document-save-as"
                            enabled: !page.backend.busy
                            QQC2.ToolTip.text: "Den jetzigen Stand unter einem Namen festhalten; er steht dann auf der Seite Theme."
                            QQC2.ToolTip.visible: hovered
                            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                            onClicked: {
                                nameField.text = ""
                                saveDialog.open()
                            }
                        }
                        PillButton {
                            visible: page.studio.mikos && page.desk.differing + page.desk.unset > 0
                            text: "Zurück zur MikOS-Vorgabe …"
                            icon.name: "edit-undo"
                            enabled: !page.backend.busy
                            onClicked: resetDialog.open()
                        }
                        QQC2.BusyIndicator {
                            width: Kirigami.Units.iconSizes.medium
                            height: Kirigami.Units.iconSizes.medium
                            running: page.backend.busy
                            visible: running
                        }
                    }
                }
            }
        }

        // Die drei Teile des Desktops, jede Kachel führt zu ihrer Seite. In einem sehr breiten
        // Fenster bleiben die Kacheln handlich: Die Reihe bekommt dann mehr als drei Plätze, die
        // übrigen bleiben leer.
        GridLayout {
            id: tiles

            Layout.fillWidth: true
            columns: page.stacked ? 1 : Math.max(3, Math.floor((width + columnSpacing) / (Kirigami.Units.gridUnit * 24 + columnSpacing)))
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: true

            Tile {
                kind: "Wallpaper"
                name: page.desk.wallpaperName.length > 0 ? page.desk.wallpaperName : "Nicht erkannt"
                detail: page.desk.wallpaperName.length > 0 ? "" : "Kein einzelnes Bild als Wallpaper gesetzt."
                hint: "Wallpaper wechseln"
                target: "wallpaper"
                preview: Rectangle {
                    radius: Kirigami.Units.cornerRadius
                    color: Kirigami.Theme.alternateBackgroundColor
                    border.width: 1
                    border.color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.25)
                    clip: true

                    Kirigami.Icon {
                        anchors.centerIn: parent
                        width: Kirigami.Units.iconSizes.large
                        height: width
                        visible: page.desk.wallpaperImage.length === 0
                        source: "preferences-desktop-wallpaper"
                    }
                    Image {
                        anchors.fill: parent
                        anchors.margins: 1
                        visible: page.desk.wallpaperImage.length > 0
                        source: page.desk.wallpaperImage.length > 0 ? page.backend.fileUrl(page.desk.wallpaperImage) : ""
                        fillMode: Image.PreserveAspectCrop
                        asynchronous: true
                        sourceSize.width: 640
                    }
                }
            }
            Tile {
                kind: "Layout"
                name: page.desk.layoutName
                detail: page.desk.layoutDetail + (page.desk.layoutBackups === 1 ? " · 1 Sicherung"
                    : page.desk.layoutBackups > 1 ? " · " + page.desk.layoutBackups + " Sicherungen" : "")
                hint: "Layout wechseln"
                target: "layout"
                preview: LayoutSketch {
                    panels: page.desk.panels
                }
            }
            Tile {
                kind: "Theme"
                name: page.desk.themeName
                detail: page.rowValue("color-scheme").length > 0 ? "Farbschema " + page.rowValue("color-scheme") : ""
                hint: "Theme wechseln"
                target: "theme"
                preview: ThemeSketch {
                    colors: page.desk.colors
                }
            }
            Repeater {
                model: page.stacked ? 0 : Math.max(0, tiles.columns - 3)

                delegate: Item {
                    Layout.fillWidth: true
                    implicitHeight: 0
                }
            }
        }

        // Was von den Vorgaben abweicht – und auf Wunsch die ganze Liste
        Card {
            Layout.fillWidth: true

            contentItem: ColumnLayout {
                spacing: 0

                RowLayout {
                    Layout.fillWidth: true
                    Layout.bottomMargin: Kirigami.Units.smallSpacing
                    spacing: Kirigami.Units.smallSpacing

                    Kirigami.Icon {
                        Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                        Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                        visible: page.studio.mikos && page.open.length === 0
                        source: "emblem-ok-symbolic"
                    }
                    Kirigami.Heading {
                        Layout.fillWidth: true
                        level: 4
                        text: !page.studio.mikos ? "Was eingestellt ist"
                            : page.open.length === 0 ? "Nichts weicht von MikOS ab" : "Was von MikOS abweicht"
                    }
                }
                Repeater {
                    model: page.studio.mikos ? page.open : []

                    delegate: SettingRow {
                        withButton: true
                    }
                }
                Kirigami.Separator {
                    Layout.fillWidth: true
                    visible: page.studio.mikos
                }
                PillButton {
                    Layout.topMargin: Kirigami.Units.smallSpacing
                    Layout.bottomMargin: page.showAll ? Kirigami.Units.smallSpacing : 0
                    visible: page.studio.mikos
                    flat: true
                    text: (page.showAll ? "Die " : "Alle ") + page.rows.length + " Einstellungen " + (page.showAll ? "ausblenden" : "anzeigen")
                    icon.name: page.showAll ? "arrow-up" : "arrow-down"
                    onClicked: page.showAll = !page.showAll
                }
                // die neun Einstellungen als Kacheln, so viele nebeneinander, wie mit 12 Einheiten Breite passen
                GridLayout {
                    id: settingGrid

                    Layout.fillWidth: true
                    Layout.topMargin: Kirigami.Units.smallSpacing
                    visible: !page.studio.mikos || page.showAll
                    // Spalten nach der Breite der Seite, nicht nach der eigenen: Die hängt von den
                    // Kacheln ab, und das gäbe eine Schleife beim Anordnen.
                    columns: Math.max(1, Math.floor((page.width - Kirigami.Units.gridUnit * 3 + columnSpacing)
                                                    / (Kirigami.Units.gridUnit * 12 + columnSpacing)))
                    rowSpacing: Kirigami.Units.largeSpacing
                    columnSpacing: Kirigami.Units.largeSpacing
                    uniformCellWidths: true

                    Repeater {
                        model: page.rows

                        delegate: SettingTile {}
                    }
                    Repeater {
                        model: Math.max(0, settingGrid.columns - page.rows.length)

                        delegate: Item {
                            Layout.fillWidth: true
                            implicitHeight: 0
                        }
                    }
                }
            }
        }

        QQC2.Label {
            Layout.fillWidth: true
            visible: page.studio.mikos
            wrapMode: Text.WordWrap
            opacity: 0.7
            text: "Vorgaben von MikOS: Fassung " + (page.studio.defaultsVersion.length > 0 ? page.studio.defaultsVersion : "?")
        }
    }

    Kirigami.PromptDialog {
        id: saveDialog

        title: "Jetzigen Stand sichern"
        subtitle: "Unter welchem Namen soll das Theme auf der Seite Theme stehen? Gesichert werden Farben, Stile, Icons, Mauszeiger und Fensterrahmen – Wallpaper und Leisten nicht."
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
                    page.studio.refresh()
                }
            }
        ]
    }

    Kirigami.PromptDialog {
        id: resetDialog

        title: "Zurück zur MikOS-Vorgabe?"
        subtitle: "Stellt das Theme von MikOS wieder her – Farben, Stile, Icons, Mauszeiger und Fensterrahmen – und setzt auch das Wallpaper auf das von MikOS zurück. "
                  + "Die Leisten bleiben, wie sie sind. Der jetzige Stand wird vorher als „Stand vor dem letzten Wechsel“ unter den eigenen Themes festgehalten."
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: resetDialog.close()
            },
            Kirigami.Action {
                text: "Wiederherstellen"
                icon.name: "edit-undo"
                onTriggered: {
                    resetDialog.close()
                    page.backend.apply("mikos")
                }
            }
        ]
    }
}
