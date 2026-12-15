// Software › AppImages (seit 0.28): AppImage-Dateien ins Startmenü aufnehmen, ihre Quelle
// festhalten und neuere Fassungen anbieten. Gelesen, geladen und geprüft wird in
// app/src/appimages.rs bzw. desktop_studio_core::appimage – immer im Hintergrund. Eine Datei wird
// zum Ansehen nicht gestartet. Verwalterrechte braucht hier nichts.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

Kirigami.ScrollablePage {
    id: page

    // Die Verbindung zur Programmlogik – eine für das ganze Fenster (Main.qml), damit auch die
    // Kopfzeile die Zahl der Updates kennt.
    required property AppImages backend
    // Sagt, ob es eine App dieses Namens auch als Paket oder Flatpak gibt (Main.qml; leer: nein
    // oder unbekannt).
    property var alternative: (name => "")

    readonly property var rows: JSON.parse(backend.rows.length > 0 ? backend.rows : "[]")
    readonly property var inspected: backend.inspected.length > 0 ? JSON.parse(backend.inspected) : null
    readonly property var found: backend.found.length > 0 ? JSON.parse(backend.found) : null
    readonly property bool idle: !backend.working
    // die Adresse im Feld „Aus einer Quelle“ (Projekt bei GitHub, GitLab, Codeberg oder feste Adresse)
    property string project: ""
    // die Datei, die aus dem nachgeschlagenen Release gewählt ist
    property string chosenAsset: ""
    // Nachschlagen für eine schon aufgenommene App (mehrere Dateien im Release): ihre Kennung
    property string updateTarget: ""
    // Rückfragen
    property var asked: ({})
    // Meldung der Seite selbst (etwa: keine Datei)
    property string note: ""

    function mib(bytes) {
        return bytes > 0 ? (bytes / 1048576).toFixed(bytes < 10485760 ? 1 : 0).replace(".", ",") + " MiB" : ""
    }

    function localPath(url) {
        const text = String(url)
        return text.startsWith("file://") ? decodeURIComponent(text.substring(7)) : ""
    }

    function look(path) {
        note = ""
        updateTarget = ""
        if (path.length === 0) {
            note = "Das ist keine Datei auf diesem Rechner."
            return
        }
        backend.dismissResult()
        backend.inspect(path)
    }

    function lookUp(text, target) {
        note = ""
        updateTarget = target
        chosenAsset = ""
        backend.dismissResult()
        backend.lookup(text, target)
    }

    function checkedText() {
        if (backend.checkedAt <= 0) {
            return "Bei den Quellen wurde noch nicht gefragt."
        }
        return "Zuletzt bei den Quellen gefragt: " + Qt.formatDateTime(new Date(backend.checkedAt * 1000), "dd.MM. HH:mm")
               + " Uhr (von selbst höchstens alle sechs Stunden)."
    }

    // Beim Öffnen der Seite: neu lesen. Das Netz wird nur gefragt, wenn die letzte Abfrage alt ist.
    function refreshFromSystem() {
        backend.refresh(false)
    }

    title: "AppImages"

    actions: [
        Kirigami.Action {
            text: "Nach Updates suchen"
            icon.name: "view-refresh"
            enabled: !page.backend.busy && page.idle
            onTriggered: page.backend.refresh(true)
        }
    ]

    onFoundChanged: chosenAsset = found && !found.error ? found.chosen : ""

    component Section: Card {
        id: section

        property string heading
        default property alias content: body.data
        property alias trailing: extra.data

        Layout.fillWidth: true
        // feste Wunschbreite: siehe SystemPage (Karte und Flow schaukeln sich sonst auf)
        Layout.preferredWidth: Kirigami.Units.gridUnit * 20

        contentItem: ColumnLayout {
            spacing: Kirigami.Units.largeSpacing

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Kirigami.Heading {
                    Layout.fillWidth: true
                    level: 3
                    text: section.heading
                    elide: Text.ElideRight
                }
                RowLayout {
                    id: extra

                    spacing: Kirigami.Units.smallSpacing
                }
            }
            ColumnLayout {
                id: body

                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing
            }
        }
    }

    component Line: QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
    }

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

    component AppIcon: Item {
        property string file

        implicitWidth: Kirigami.Units.iconSizes.large
        implicitHeight: Kirigami.Units.iconSizes.large

        Image {
            id: picture

            anchors.fill: parent
            visible: status === Image.Ready
            source: parent.file.length > 0 ? "file://" + encodeURI(parent.file) : ""
            sourceSize: Qt.size(128, 128)
            fillMode: Image.PreserveAspectFit
            asynchronous: true
            cache: false
        }
        Kirigami.Icon {
            anchors.fill: parent
            visible: !picture.visible
            source: "application-x-executable"
        }
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Line {
                color: Kirigami.Theme.disabledTextColor
                text: "AppImages sind einzelne Dateien, die ein Programm samt Zubehör enthalten. Hier kommen sie nach ~/Applications und ins Startmenü; "
                      + "mit einer Quelle bietet MikOS Cockpit neuere Fassungen an. Ein AppImage läuft ohne Sandbox mit den eigenen Rechten – "
                      + "nur aufnehmen, was aus einer Quelle stammt, der man traut. Gibt es ein Programm als Paket oder Flatpak, ist das der bessere Weg."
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
            text: page.backend.workingText + (page.backend.downloaded > 0 ? " " + page.backend.downloaded.toFixed(0) + " MiB geladen" : "")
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
            visible: page.note.length > 0
            type: Kirigami.MessageType.Warning
            text: page.note
            actions: [
                Kirigami.Action {
                    text: "Schließen"
                    icon.name: "dialog-close"
                    onTriggered: page.note = ""
                }
            ]
        }

        // --- Hinzufügen ---------------------------------------------------------------------------
        Section {
            heading: "Hinzufügen"

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                PillButton {
                    enabled: page.idle
                    icon.name: "document-open"
                    text: "Datei wählen …"
                    onClicked: fileDialog.open()
                }
                QQC2.Label {
                    color: Kirigami.Theme.disabledTextColor
                    text: "oder"
                }
                QQC2.TextField {
                    id: projectField

                    Layout.fillWidth: true
                    Layout.maximumWidth: Kirigami.Units.gridUnit * 28
                    enabled: page.idle
                    placeholderText: "Adresse eines Projekts (GitHub, GitLab, Codeberg) oder einer .AppImage-Datei, z. B. https://github.com/localsend/localsend"
                    text: page.project
                    onTextEdited: page.project = text
                    onAccepted: lookButton.clicked()
                }
                PillButton {
                    id: lookButton

                    enabled: page.idle && !page.backend.busy && page.project.trim().length > 0
                    icon.name: "search"
                    text: "Nachschlagen"
                    onClicked: page.lookUp(page.project, "")
                }
                Item {
                    Layout.fillWidth: true
                }
            }

            // Ablegen statt wählen
            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: Kirigami.Units.gridUnit * 2.5
                visible: page.inspected === null && page.found === null
                radius: Kirigami.Units.gridUnit * 0.5
                color: dropZone.containsDrag ? Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.highlightColor, 0.25) : "transparent"
                border.width: 1
                border.color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, dropZone.containsDrag ? 0.5 : 0.2)

                QQC2.Label {
                    anchors.centerIn: parent
                    color: Kirigami.Theme.disabledTextColor
                    text: "… oder eine AppImage-Datei hierher ziehen"
                }
                DropArea {
                    id: dropZone

                    anchors.fill: parent
                    onDropped: drop => {
                        if (drop.hasUrls && drop.urls.length > 0 && page.idle) {
                            page.look(page.localPath(drop.urls[0]))
                        }
                    }
                }
            }

            // Eine Datei wurde angesehen
            ColumnLayout {
                Layout.fillWidth: true
                visible: page.inspected !== null
                spacing: Kirigami.Units.smallSpacing

                Kirigami.Separator {
                    Layout.fillWidth: true
                }
                Line {
                    visible: page.inspected !== null && page.inspected.error !== undefined
                    color: Kirigami.Theme.negativeTextColor
                    text: page.inspected && page.inspected.error ? page.inspected.error : ""
                }
                RowLayout {
                    Layout.fillWidth: true
                    visible: page.inspected !== null && page.inspected.error === undefined
                    spacing: Kirigami.Units.largeSpacing

                    AppIcon {
                        Layout.alignment: Qt.AlignTop
                        file: page.inspected && page.inspected.icon ? page.inspected.icon : ""
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            QQC2.Label {
                                font.weight: Font.DemiBold
                                text: page.inspected ? (page.inspected.name ?? "") : ""
                            }
                            Chip {
                                visible: page.inspected !== null && (page.inspected.version ?? "").length > 0
                                text: page.inspected ? (page.inspected.version ?? "") : ""
                                tone: Kirigami.Theme.disabledTextColor
                            }
                            Chip {
                                visible: page.inspected !== null && page.inspected.replaces === true
                                text: "ersetzt die aufgenommene Fassung"
                                tone: Kirigami.Theme.neutralTextColor
                            }
                            Item {
                                Layout.fillWidth: true
                            }
                        }
                        Line {
                            visible: text.length > 0
                            text: page.inspected ? (page.inspected.comment ?? "") : ""
                        }
                        Line {
                            color: Kirigami.Theme.disabledTextColor
                            text: !page.inspected || page.inspected.error !== undefined ? ""
                                : (page.inspected.fileName + " · " + page.mib(page.inspected.size) + " · "
                                   + (page.inspected.read ? "Name und Symbol aus der Datei gelesen, ohne sie zu starten"
                                                          : "Inhalt nicht lesbar – der Name stammt aus dem Dateinamen"))
                        }
                        Line {
                            text: !page.inspected || page.inspected.error !== undefined ? ""
                                : page.inspected.source ? "Quelle für Updates (im AppImage eingetragen): " + page.inspected.source.label
                                : page.inspected.sourceNote.length > 0 ? page.inspected.sourceNote + " Eine Quelle lässt sich nach dem Aufnehmen nachtragen."
                                : "Das AppImage nennt keine Quelle – ohne gibt es keine Updates. Sie lässt sich nach dem Aufnehmen nachtragen."
                        }
                        Line {
                            readonly property string other: page.inspected && page.inspected.name ? page.alternative(page.inspected.name) : ""

                            visible: other.length > 0
                            color: Kirigami.Theme.neutralTextColor
                            text: other
                        }
                        RowLayout {
                            spacing: Kirigami.Units.smallSpacing

                            PillButton {
                                highlighted: true
                                enabled: page.idle
                                icon.name: "list-add"
                                text: page.inspected && page.inspected.replaces ? "Aufnehmen und ersetzen" : "Aufnehmen"
                                onClicked: page.backend.addFile(page.inspected.path)
                            }
                            PillButton {
                                flat: true
                                enabled: page.idle
                                text: "Verwerfen"
                                onClicked: page.backend.forget()
                            }
                        }
                    }
                }
            }

            // Ein Projekt wurde nachgeschlagen
            ColumnLayout {
                Layout.fillWidth: true
                visible: page.found !== null
                spacing: Kirigami.Units.smallSpacing

                Kirigami.Separator {
                    Layout.fillWidth: true
                }
                Line {
                    visible: page.found !== null && page.found.error !== undefined
                    color: Kirigami.Theme.negativeTextColor
                    text: page.found && page.found.error ? page.found.error : ""
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    visible: page.found !== null && page.found.error === undefined
                    spacing: Kirigami.Units.smallSpacing

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        QQC2.Label {
                            font.weight: Font.DemiBold
                            text: page.found && page.found.source ? page.found.source.label : ""
                        }
                        Chip {
                            text: page.found ? "Release " + (page.found.tag ?? "") : ""
                            tone: Kirigami.Theme.positiveTextColor
                        }
                        Item {
                            Layout.fillWidth: true
                        }
                    }
                    Line {
                        visible: page.found !== null && (page.found.assets ?? []).length > 1
                        text: "Das Release enthält mehrere AppImage-Dateien für diesen Rechner – bitte eine wählen. MikOS Cockpit merkt sich die Wahl für Updates."
                    }
                    Flow {
                        Layout.fillWidth: true
                        Layout.preferredWidth: 0
                        spacing: Kirigami.Units.smallSpacing

                        Repeater {
                            model: page.found && page.found.assets ? page.found.assets : []

                            delegate: PillButton {
                                required property var modelData

                                highlighted: page.chosenAsset === modelData.name
                                enabled: page.idle
                                text: modelData.name + (modelData.size > 0 ? " · " + page.mib(modelData.size) : "")
                                onClicked: page.chosenAsset = modelData.name
                            }
                        }
                    }
                    Line {
                        readonly property var asset: page.found && page.found.assets ? page.found.assets.find(a => a.name === page.chosenAsset) : undefined

                        visible: asset !== undefined
                        color: Kirigami.Theme.disabledTextColor
                        text: asset === undefined ? ""
                            : asset.digest.length === 64 ? "Nach dem Laden werden Größe und SHA-256-Prüfsumme mit den Angaben von " + page.found.source.service + " verglichen."
                            : asset.digest.length === 40 ? "Nach dem Laden werden Größe und SHA-1-Prüfsumme mit den Angaben der .zsync-Datei verglichen."
                            : asset.size > 0 ? page.found.source.service + " nennt für diese Datei keine Prüfsumme – geprüft wird nur die Größe."
                            : page.found.source.service + " nennt für diese Datei weder Größe noch Prüfsumme – sie wird ungeprüft geladen. Nur von Quellen laden, denen du traust."
                    }
                    Line {
                        readonly property string other: page.updateTarget.length === 0 && page.found && page.found.source ? page.alternative(page.found.source.repo.length > 0 ? page.found.source.repo : page.found.chosen) : ""

                        visible: other.length > 0
                        color: Kirigami.Theme.neutralTextColor
                        text: other
                    }
                    RowLayout {
                        spacing: Kirigami.Units.smallSpacing

                        PillButton {
                            highlighted: true
                            enabled: page.idle && page.chosenAsset.length > 0
                            icon.name: "download"
                            text: page.updateTarget.length > 0 ? "Laden und aktualisieren" : "Laden und aufnehmen"
                            onClicked: {
                                if (page.updateTarget.length > 0) {
                                    page.backend.update(page.updateTarget, page.chosenAsset)
                                } else {
                                    page.backend.install(page.found.source.label, page.chosenAsset)
                                }
                            }
                        }
                        PillButton {
                            flat: true
                            enabled: page.idle
                            text: "Verwerfen"
                            onClicked: page.backend.forget()
                        }
                    }
                }
            }
        }

        // --- Aufgenommen ----------------------------------------------------------------------------
        Section {
            heading: page.rows.length === 0 ? "Aufgenommen" : "Aufgenommen (" + page.rows.length + ")"
            trailing: PillButton {
                visible: page.backend.updateCount > 0
                highlighted: true
                enabled: page.idle
                icon.name: "system-software-update"
                text: page.backend.updateCount === 1 ? "1 Update einspielen" : page.backend.updateCount + " Updates einspielen"
                onClicked: page.backend.updateAll()
            }

            Line {
                visible: page.rows.length === 0
                color: Kirigami.Theme.disabledTextColor
                text: page.backend.loaded ? "Noch kein AppImage aufgenommen. Eine Datei wählen, auf die Seite ziehen oder eine Quelle nachschlagen (Projekt bei GitHub, GitLab, Codeberg – oder die Adresse der Datei)."
                                          : "Wird gelesen …"
            }

            Repeater {
                model: page.rows

                delegate: ColumnLayout {
                    id: row

                    required property var modelData
                    required property int index

                    Layout.fillWidth: true
                    spacing: Kirigami.Units.largeSpacing

                    Kirigami.Separator {
                        Layout.fillWidth: true
                        visible: row.index > 0
                    }
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.largeSpacing

                        AppIcon {
                            Layout.alignment: Qt.AlignTop
                            file: row.modelData.icon
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            RowLayout {
                                Layout.fillWidth: true
                                spacing: Kirigami.Units.smallSpacing

                                QQC2.Label {
                                    Layout.maximumWidth: row.width * 0.5
                                    elide: Text.ElideRight
                                    font.weight: Font.DemiBold
                                    text: row.modelData.name
                                }
                                Chip {
                                    readonly property string shown: row.modelData.releaseTag.length > 0 ? row.modelData.releaseTag : row.modelData.version

                                    visible: shown.length > 0
                                    text: shown
                                    tone: Kirigami.Theme.disabledTextColor
                                }
                                Chip {
                                    visible: row.modelData.update && row.modelData.present
                                    text: row.modelData.ambiguous ? "neue Fassung – Datei wählen" : "Update: " + row.modelData.available
                                    tone: Kirigami.Theme.positiveTextColor
                                }
                                Chip {
                                    visible: !row.modelData.present
                                    text: "Datei fehlt"
                                    tone: Kirigami.Theme.negativeTextColor
                                }
                                Item {
                                    Layout.fillWidth: true
                                }
                            }
                            Line {
                                visible: text.length > 0
                                text: row.modelData.comment
                                elide: Text.ElideRight
                                maximumLineCount: 2
                            }
                            Line {
                                color: Kirigami.Theme.disabledTextColor
                                textFormat: Text.PlainText
                                text: (row.modelData.sourceLabel.length > 0
                                       ? "Quelle: " + row.modelData.sourceLabel + (row.modelData.embedded ? " (aus dem AppImage)" : "")
                                       : "Ohne Quelle – keine Updates")
                                      + " · " + row.modelData.path.replace(/^\/home\/[^\/]+\//, "~/")
                                      + (row.modelData.size > 0 ? " · " + page.mib(row.modelData.size) : "")
                            }
                            Line {
                                visible: row.modelData.error.length > 0
                                color: Kirigami.Theme.neutralTextColor
                                text: "Abfrage der Quelle: " + row.modelData.error
                            }
                            Flow {
                                Layout.fillWidth: true
                                Layout.preferredWidth: 0
                                spacing: Kirigami.Units.smallSpacing

                                PillButton {
                                    visible: row.modelData.update && row.modelData.present && !row.modelData.ambiguous
                                    highlighted: true
                                    enabled: page.idle
                                    icon.name: "system-software-update"
                                    text: "Aktualisieren" + (row.modelData.availableSize > 0 ? " (" + page.mib(row.modelData.availableSize) + ")" : "")
                                    onClicked: page.backend.update(row.modelData.id, "")
                                }
                                PillButton {
                                    visible: (row.modelData.update && row.modelData.ambiguous) || (!row.modelData.present && row.modelData.sourceLabel.length > 0)
                                    highlighted: true
                                    enabled: page.idle && !page.backend.busy
                                    icon.name: "download"
                                    text: row.modelData.present ? "Datei wählen …" : "Neu laden …"
                                    onClicked: page.lookUp("", row.modelData.id)
                                }
                                PillButton {
                                    enabled: page.idle
                                    icon.name: "link"
                                    text: row.modelData.sourceLabel.length > 0 ? "Quelle ändern …" : "Quelle nachtragen …"
                                    onClicked: {
                                        page.asked = row.modelData
                                        // GitHub als Adresse der Seite (gewohnt), alles andere in der eigenen Schreibweise – die liest sich sicher wieder ein
                                        sourceField.text = row.modelData.sourceLabel.startsWith("github:") || row.modelData.sourceLabel.length === 0
                                                           ? row.modelData.sourcePage : row.modelData.sourceLabel
                                        sourceDialog.open()
                                    }
                                }
                                PillButton {
                                    visible: row.modelData.previous.length > 0
                                    enabled: page.idle
                                    icon.name: "edit-undo"
                                    text: "Vorige Fassung" + (row.modelData.previousTag.length > 0 ? " (" + row.modelData.previousTag + ")" : "")
                                    onClicked: page.backend.restore(row.modelData.id)
                                }
                                PillButton {
                                    enabled: page.idle
                                    icon.name: "edit-delete"
                                    text: "Entfernen"
                                    onClicked: {
                                        page.asked = row.modelData
                                        removeDialog.open()
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Line {
                visible: page.rows.some(r => r.sourceLabel.length > 0)
                color: Kirigami.Theme.disabledTextColor
                text: page.checkedText()
            }
        }
    }

    FileDialog {
        id: fileDialog

        title: "AppImage wählen"
        nameFilters: ["AppImages (*.AppImage *.appimage)", "Alle Dateien (*)"]
        onAccepted: page.look(page.localPath(selectedFile))
    }

    Kirigami.PromptDialog {
        id: removeDialog

        title: (page.asked.name ?? "") + " entfernen?"
        subtitle: "• Eintrag im Startmenü und Symbol\n• " + (page.asked.path ?? "")
                  + ((page.asked.previous ?? "").length > 0 ? "\n• die aufgehobene vorige Fassung" : "")
                  + "\n\nDateien außerhalb von ~/Applications bleiben liegen. Einstellungen des Programms im eigenen Ordner bleiben ebenfalls."
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: removeDialog.close()
            },
            Kirigami.Action {
                text: "Entfernen"
                icon.name: "edit-delete"
                onTriggered: {
                    removeDialog.close()
                    page.backend.remove(page.asked.id)
                }
            }
        ]
    }

    Kirigami.PromptDialog {
        id: sourceDialog

        title: "Quelle für " + (page.asked.name ?? "")
        subtitle: "Die Adresse des Projekts, das dieses AppImage veröffentlicht (GitHub, GitLab, Codeberg; eigene Server als gitlab:host/gruppe/projekt oder gitea:host/besitzer/projekt) – oder die feste https-Adresse der .AppImage- bzw. .zsync-Datei. MikOS Cockpit fragt dort nach dem neuesten Stand. Leer: keine Updates."
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: sourceDialog.close()
            },
            Kirigami.Action {
                text: "Übernehmen"
                icon.name: "dialog-ok-apply"
                onTriggered: {
                    sourceDialog.close()
                    page.backend.setSource(page.asked.id, sourceField.text)
                }
            }
        ]

        QQC2.TextField {
            id: sourceField

            placeholderText: "https://github.com/besitzer/projekt"
        }
    }
}
