// Software › Aus Datei (seit 0.48; davor „AppImages“, die Kennung des Reiters heißt weiter so): Apps aus einer Datei,
// Flatpaks und AppImages an einem Ort.
// AppImages (seit 0.28): ins Startmenü aufnehmen, ihre Quelle festhalten und neuere Fassungen anbieten. Gelesen, geladen
// und geprüft wird in app/src/appimages.rs bzw. mikos_cockpit_core::appimage, ohne Verwalterrechte.
// Flatpaks (seit 0.47, bis dahin auf der Seite Software): .flatpak und .flatpakref – FlatpakDialog zeigt vorher, was darin
// steckt; installiert und entfernt wird über app/src/software.rs (Passwort eines Verwalters).
// Dateien für andere Systeme (seit 0.49): .exe, .msi, .deb, .rpm – die Seite nennt die App, die man unter MikOS nimmt.
// Alles läuft im Hintergrund; eine Datei wird zum Ansehen nicht gestartet.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Shapes
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    // Die Verbindung zur Programmlogik – eine für das ganze Fenster (Main.qml), damit auch die
    // Kopfzeile die Zahl der Updates kennt.
    required property AppImages backend
    // Pakete und Flatpaks (app/src/software.rs), geteilt mit der Seite Software
    required property Software software
    // Flatpaks, die aus einer Datei installiert sind
    readonly property var flatpaks: {
        software.revision
        return JSON.parse(software.fileFlatpaks())
    }
    // Läuft oder endete der letzte Eingriff an Flatpaks auf dieser Seite?
    readonly property bool ownWork: software.workPlace === "datei"
    readonly property bool flatpakIdle: !software.working && !software.inspecting
    // eine Datei für ein anderes System (.exe, .msi, .deb, .rpm) und was man stattdessen nimmt
    readonly property var foreign: software.foreignJson.length > 0 ? JSON.parse(software.foreignJson) : null
    // die Rückfrage zum laufenden Eingriff (für „Läuft: …“)
    property var flatpakPlan: ({})
    // eine Datei wird angesehen, danach öffnet sich FlatpakDialog
    property bool fileAsked: false
    // die Ausgabe des letzten Eingriffs zeigen
    property bool showLog: false
    // „Bei Flathub ansehen“ in der Rückfrage (Main.qml öffnet die App unter Entdecken)
    signal flathubRequested(string id)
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

    // Eine Datei ansehen (Pfad auf diesem Rechner), gleich welcher Art
    function look(path) {
        if (/\.flatpak(ref)?$/i.test(path)) {
            lookAtFlatpak(path)
            return
        }
        if (/\.(exe|msi|deb|rpm)$/i.test(path)) {
            note = ""
            software.inspectForeign(path)
            // die Antwort steht oben
            flickable.contentY = -flickable.topMargin
            return
        }
        note = ""
        updateTarget = ""
        if (path.length === 0) {
            note = "Das ist keine Datei auf diesem Rechner."
            return
        }
        if (!idle) {
            note = "Gerade läuft noch ein Download. Die Datei danach noch einmal wählen."
            return
        }
        backend.dismissResult()
        backend.inspect(path)
    }

    function lookAtFlatpak(path) {
        note = ""
        if (!flatpakIdle) {
            note = "Gerade läuft noch ein Vorgang. Die Datei danach noch einmal wählen."
            return
        }
        software.dismissResult()
        fileAsked = true
        software.inspectFile(path)
    }

    // Einen Eingriff an Flatpaks ausführen, nachdem die Rückfrage ihn gezeigt hat
    function runFlatpak(kind, items, plan) {
        flatpakPlan = plan
        showLog = false
        software.workPlace = "datei"
        software.run(kind, JSON.stringify(items))
    }

    // Erst zeigen, dann tun: was das Entfernen eines Flatpaks bedeutet
    function askRemove(app) {
        const source = app.sources.find(s => s.installed && s.fromFile)
        const plan = JSON.parse(software.planFor("entfernen", JSON.stringify([source.item])))
        software.dismissResult()
        if (!plan.ok) {
            note = plan.error
            return
        }
        note = ""
        flatpakRemoveDialog.item = source.item
        flatpakRemoveDialog.plan = plan
        flatpakRemoveDialog.open()
    }

    // Für den Selbsttest: was die Hilfe zu einer Windows-Datei zeigt
    function selfTestForeign() {
        const f = foreign ?? ({ error: "nichts angesehen" })
        return f.error !== undefined ? "Fehler – " + f.error : f.kind + " " + f.name + ": " + (f.apps ?? []).map(a => a.name + (a.installed ? " (installiert)" : "")).join(", ")
    }

    // Für den Selbsttest: was die Rückfrage zu einer Flatpak-Datei zeigt.
    function selfTestFile() {
        const info = software.fileInfo.length > 0 ? JSON.parse(software.fileInfo) : { error: "nichts angesehen" }
        const text = info.error !== undefined ? "Fehler – " + info.error
                   : (info.plan ? info.plan.title : info.planError) + " " + info.id + " " + info.version + "; Rechte: "
                     + info.rights.map(r => r.level + " " + r.text).join(", ") + "; " + info.updates
        flatpakDialog.close()
        return text
    }

    Connections {
        target: page.software

        function onFileInfoChanged() {
            if (page.software.fileInfo.length === 0) {
                return
            }
            const info = JSON.parse(page.software.fileInfo)
            if (info.error !== undefined) {
                page.fileAsked = false
                page.note = info.error
                return
            }
            // Die Angabe kommt noch einmal, sobald die App-Daten von Flathub gelesen sind – dann nur nachtragen
            flatpakDialog.file = info
            if (page.fileAsked) {
                page.fileAsked = false
                flatpakDialog.open()
            }
        }
    }

    function lookUp(text, target) {
        note = ""
        updateTarget = target
        chosenAsset = ""
        backend.dismissResult()
        backend.lookup(text, target)
    }

    // Eine Adresse von den Fundstücken nachschlagen, wie von Hand eingegeben. Liest die Seite gerade (beim Öffnen immer
    // ein Augenblick), wartet die Adresse – bis 0.45 ging sie dann verloren, und das Feld blieb leer.
    property string waiting: ""

    function take(address) {
        project = address
        waiting = address
        takeWaiting()
    }

    function takeWaiting() {
        if (waiting.length === 0 || backend.busy) {
            return
        }
        const address = waiting
        waiting = ""
        if (!idle) {
            note = "Gerade läuft noch ein Download. Die Adresse steht im Feld – danach „Nachschlagen“ wählen."
            return
        }
        lookUp(address, "")
    }

    Connections {
        target: page.backend

        function onBusyChanged() {
            page.takeWaiting()
        }
    }

    // Für den Selbsttest: was nach „Aufnehmen“ im Feld steht und ob nachgeschlagen wurde.
    function selfTestTaken() {
        return "Feld „" + project + "“, " + (waiting.length > 0 ? "wartet" : found !== null ? "nachgeschlagen" : backend.busy ? "fragt" : "nichts geschehen")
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

    title: "Aus Datei"
    // Was aus einer Datei installiert ist, steht in denselben Daten wie die Seite Software
    Component.onCompleted: {
        if (!software.ready) {
            software.load()
        }
    }

    actions: [
        Kirigami.Action {
            text: "AppImages auf Updates prüfen"
            icon.name: "view-refresh"
            enabled: !page.backend.busy && page.idle
            onTriggered: page.backend.refresh(true)
        }
    ]

    onFoundChanged: chosenAsset = found && !found.error ? found.chosen : ""





    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            BodyText {
                color: Kirigami.Theme.disabledTextColor
                text: "Für Apps, die du als Datei heruntergeladen hast. Ein Flatpak wird für alle Benutzer installiert und läuft in einer Sandbox. "
                      + "Ein AppImage kommt nach ~/Applications und ins Startmenü und läuft ohne Sandbox mit deinen Rechten. "
                      + "Nimm nur Dateien aus Quellen, denen du traust – steht die App auch unter Entdecken, ist das der bessere Weg."
            }
            QQC2.BusyIndicator {
                Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                running: page.backend.busy || page.software.inspecting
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
        // Flatpaks: installieren und entfernen
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.software.working
            type: Kirigami.MessageType.Information
            text: "Läuft: " + (page.ownWork ? (page.flatpakPlan.title ?? "").replace(/\?$/, "") : "Vorgang unter Software") + " … Das kann einige Minuten dauern; das Fenster bleibt bedienbar."
        }
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.ownWork && !page.software.working && page.software.resultText.length > 0
            type: page.software.resultOk ? Kirigami.MessageType.Positive : Kirigami.MessageType.Error
            text: page.software.resultText
            actions: [
                Kirigami.Action {
                    text: page.showLog ? "Ausgabe ausblenden" : "Ausgabe zeigen"
                    icon.name: "utilities-terminal"
                    visible: page.software.logText.length > 0
                    onTriggered: page.showLog = !page.showLog
                },
                Kirigami.Action {
                    text: "Schließen"
                    icon.name: "dialog-close"
                    onTriggered: {
                        page.showLog = false
                        page.software.dismissResult()
                    }
                }
            ]
        }
        QQC2.TextArea {
            Layout.fillWidth: true
            Layout.preferredHeight: Kirigami.Units.gridUnit * 10
            visible: page.ownWork && (page.showLog || page.software.working) && page.software.logText.length > 0
            readOnly: true
            wrapMode: TextEdit.NoWrap
            font.family: "monospace"
            text: page.software.logText
            Accessible.name: "Ausgabe des Werkzeugs"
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

        // --- Eine Datei für ein anderes System (seit 0.49) --------------------------------------------------
        PageSection {
            id: foreignCard

            readonly property var info: page.foreign ?? ({})
            readonly property bool known: (info.name ?? "").length > 0
            readonly property var apps: info.apps ?? []

            visible: page.foreign !== null
            heading: info.error !== undefined ? "Datei nicht erkannt"
                   : info.kind === "windows" ? "Das ist ein Windows-Programm" : "Das ist ein Paket für " + (info.kind === "deb" ? "Debian und Ubuntu" : "Fedora und openSUSE")
            iconName: "help-about"
            trailing: PillButton {
                flat: true
                icon.name: "dialog-close"
                text: "Schließen"
                onClicked: page.software.dismissForeign()
            }

            BodyText {
                textFormat: Text.PlainText
                text: foreignCard.info.error !== undefined ? foreignCard.info.error
                    : "„" + (foreignCard.info.file ?? "") + "“ " + (foreignCard.info.kind === "windows" ? "läuft unter Linux nicht." : "passt nicht zu MikOS, das auf Arch Linux aufbaut.") + " "
                      + (foreignCard.known && foreignCard.info.same && foreignCard.apps.length > 0 ? foreignCard.info.name + " gibt es aber auch für MikOS – die Datei brauchst du dafür nicht:"
                         : foreignCard.known && foreignCard.apps.length > 0 ? "Für " + foreignCard.info.name + " nimmt man unter MikOS:"
                         : foreignCard.apps.length > 0 ? "Unter Entdecken gibt es etwas mit diesem Namen:"
                         : foreignCard.known ? foreignCard.info.name + ":"
                         : !page.software.ready ? "Es wird nachgesehen, was es unter MikOS dafür gibt …"
                         : "Eine passende App ist nicht bekannt. Sieh unter Entdecken nach, was es für denselben Zweck gibt.")
            }
            Repeater {
                model: foreignCard.apps

                delegate: SysItemRow {
                    id: offer

                    required property var modelData

                    AppIcon {
                        file: offer.modelData.icon
                        name: offer.modelData.name
                        changing: true
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        BodyText {
                            font.weight: Font.DemiBold
                            textFormat: Text.PlainText
                            text: offer.modelData.name
                        }
                        BodyText {
                            color: Kirigami.Theme.disabledTextColor
                            textFormat: Text.PlainText
                            text: offer.modelData.summary
                        }
                    }
                    Chip {
                        visible: offer.modelData.installed
                        text: "installiert"
                        tone: Kirigami.Theme.positiveTextColor
                    }
                    PillButton {
                        highlighted: !offer.modelData.installed
                        text: "Ansehen"
                        Accessible.name: offer.modelData.name + " unter Entdecken ansehen"
                        onClicked: page.flathubRequested(offer.modelData.id)
                    }
                }
            }
            BodyText {
                visible: text.length > 0
                textFormat: Text.PlainText
                text: foreignCard.info.hint ?? ""
            }
            RowLayout {
                Layout.fillWidth: true
                visible: foreignCard.info.kind === "windows" && !(foreignCard.known && foreignCard.info.same)
                spacing: Kirigami.Units.largeSpacing

                BodyText {
                    color: Kirigami.Theme.disabledTextColor
                    text: "Geht es gar nicht ohne dieses Programm: Bottles kann manche Windows-Programme ausführen, aber nicht alle."
                }
                PillButton {
                    text: "Bottles ansehen"
                    onClicked: page.flathubRequested("com.usebottles.bottles")
                }
            }
        }

        // --- Datei installieren ---------------------------------------------------------------------------
        PageSection {
            heading: "Datei installieren"
            iconName: "document-import"

            // Ablegen oder wählen. Solange ein AppImage zum Aufnehmen bereitsteht, steht hier nur dieses.
            Rectangle {
                id: zone

                Layout.fillWidth: true
                implicitHeight: zoneContent.implicitHeight + Kirigami.Units.gridUnit * 2
                visible: (page.inspected === null || page.inspected.error !== undefined) && (page.found === null || page.found.error !== undefined)
                radius: Kirigami.Units.gridUnit * 0.5
                color: Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(Kirigami.Theme.highlightColor, dropZone.containsDrag ? 0.25 : 0.06))

                Shape {
                    anchors.fill: parent
                    preferredRendererType: Shape.CurveRenderer

                    ShapePath {
                        strokeColor: Kirigami.Theme.highlightColor
                        strokeWidth: dropZone.containsDrag ? 2.5 : 1.5
                        strokeStyle: ShapePath.DashLine
                        dashPattern: [5, 4]
                        fillColor: "transparent"

                        PathRectangle {
                            x: 1.5
                            y: 1.5
                            width: zone.width - 3
                            height: zone.height - 3
                            radius: zone.radius
                        }
                    }
                }
                ColumnLayout {
                    id: zoneContent

                    anchors.centerIn: parent
                    width: parent.width - Kirigami.Units.gridUnit * 2
                    spacing: Kirigami.Units.smallSpacing

                    Kirigami.Icon {
                        Layout.alignment: Qt.AlignHCenter
                        implicitWidth: Kirigami.Units.iconSizes.medium
                        implicitHeight: Kirigami.Units.iconSizes.medium
                        source: "document-import"
                        color: Kirigami.Theme.activeTextColor
                        isMask: true
                    }
                    Kirigami.Heading {
                        Layout.fillWidth: true
                        horizontalAlignment: Text.AlignHCenter
                        wrapMode: Text.WordWrap
                        level: 2
                        text: "Flatpak oder AppImage hierher ziehen"
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        horizontalAlignment: Text.AlignHCenter
                        color: Kirigami.Theme.disabledTextColor
                        wrapMode: Text.WordWrap
                        text: ".flatpak · .flatpakref · .AppImage – bei .exe, .msi, .deb und .rpm steht hier, was du stattdessen nimmst"
                    }
                    PillButton {
                        Layout.alignment: Qt.AlignHCenter
                        Layout.topMargin: Kirigami.Units.largeSpacing
                        highlighted: true
                        enabled: page.idle && page.flatpakIdle
                        icon.name: "document-open"
                        text: "Datei wählen …"
                        onClicked: fileDialog.open()
                    }
                }
                DropArea {
                    id: dropZone

                    anchors.fill: parent
                    onDropped: drop => {
                        if (drop.hasUrls && drop.urls.length > 0) {
                            page.look(page.localPath(drop.urls[0]))
                        }
                    }
                }
            }
            BodyText {
                Layout.topMargin: Kirigami.Units.smallSpacing
                color: Kirigami.Theme.disabledTextColor
                text: "Oder ein AppImage über seine Adresse – ein Projekt bei GitHub, GitLab oder Codeberg oder die Datei selbst (nicht für Flatpaks):"
            }
            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                QQC2.TextField {
                    id: projectField

                    Layout.fillWidth: true
                    enabled: page.idle
                    placeholderText: "https://github.com/localsend/localsend"
                    text: page.project
                    onTextEdited: page.project = text
                    onAccepted: lookButton.clicked()
                    Accessible.name: "Adresse eines AppImages"
                }
                PillButton {
                    id: lookButton

                    enabled: page.idle && !page.backend.busy && page.project.trim().length > 0
                    icon.name: "search"
                    text: "Nachschlagen"
                    onClicked: page.lookUp(page.project, "")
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
                BodyText {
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
                        name: page.inspected && page.inspected.name ? page.inspected.name : ""
                        changing: true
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
                        BodyText {
                            visible: text.length > 0
                            text: page.inspected ? (page.inspected.comment ?? "") : ""
                        }
                        BodyText {
                            color: Kirigami.Theme.disabledTextColor
                            text: !page.inspected || page.inspected.error !== undefined ? ""
                                : (page.inspected.fileName + " · " + page.mib(page.inspected.size) + " · "
                                   + (page.inspected.read ? "Name und Icon aus der Datei gelesen, ohne sie zu starten"
                                                          : "Inhalt nicht lesbar – der Name stammt aus dem Dateinamen"))
                        }
                        BodyText {
                            text: !page.inspected || page.inspected.error !== undefined ? ""
                                : page.inspected.source ? "Quelle für Updates (im AppImage eingetragen): " + page.inspected.source.label
                                : page.inspected.sourceNote.length > 0 ? page.inspected.sourceNote + " Eine Quelle lässt sich nach dem Aufnehmen nachtragen."
                                : "Das AppImage nennt keine Quelle – ohne gibt es keine Updates. Sie lässt sich nach dem Aufnehmen nachtragen."
                        }
                        BodyText {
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
                BodyText {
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
                    BodyText {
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
                    BodyText {
                        readonly property var asset: page.found && page.found.assets ? page.found.assets.find(a => a.name === page.chosenAsset) : undefined

                        visible: asset !== undefined
                        color: Kirigami.Theme.disabledTextColor
                        text: asset === undefined ? ""
                            : asset.digest.length === 64 ? "Nach dem Laden werden Größe und SHA-256-Prüfsumme mit den Angaben von " + page.found.source.service + " verglichen."
                            : asset.digest.length === 40 ? "Nach dem Laden werden Größe und SHA-1-Prüfsumme mit den Angaben der .zsync-Datei verglichen."
                            : asset.size > 0 ? page.found.source.service + " nennt für diese Datei keine Prüfsumme – geprüft wird nur die Größe."
                            : page.found.source.service + " nennt für diese Datei weder Größe noch Prüfsumme – sie wird ungeprüft geladen. Nur von Quellen laden, denen du traust."
                    }
                    BodyText {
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

        // --- Aus Dateien installiert ----------------------------------------------------------------------------
        PageSection {
            heading: "Aus Dateien installiert" + (page.rows.length + page.flatpaks.length > 0 ? " (" + (page.rows.length + page.flatpaks.length) + ")" : "")
            iconName: "view-list-icons"
            trailing: PillButton {
                visible: page.backend.updateCount > 0
                highlighted: true
                enabled: page.idle
                icon.name: "system-software-update"
                text: page.backend.updateCount === 1 ? "1 AppImage aktualisieren" : page.backend.updateCount + " AppImages aktualisieren"
                onClicked: page.backend.updateAll()
            }

            BodyText {
                visible: page.rows.length === 0 && page.flatpaks.length === 0
                color: Kirigami.Theme.disabledTextColor
                text: page.backend.loaded && page.software.ready ? "Noch nichts. Was du hier aus einer Datei installierst, steht danach in dieser Liste." : "Wird gelesen …"
            }

            // Flatpaks aus Dateien; sie stehen auch unter „Installiert“
            Repeater {
                model: page.flatpaks

                delegate: ColumnLayout {
                    id: flatRow

                    required property var modelData
                    required property int index
                    readonly property var source: modelData.sources.find(s => s.installed && s.fromFile)

                    Layout.fillWidth: true
                    spacing: Kirigami.Units.largeSpacing

                    Kirigami.Separator {
                        Layout.fillWidth: true
                        visible: flatRow.index > 0
                    }
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.largeSpacing

                        AppIcon {
                            file: flatRow.modelData.icon
                            name: flatRow.modelData.name
                            changing: true
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            RowLayout {
                                Layout.fillWidth: true
                                spacing: Kirigami.Units.smallSpacing

                                QQC2.Label {
                                    Layout.maximumWidth: flatRow.width * 0.4
                                    elide: Text.ElideRight
                                    font.weight: Font.DemiBold
                                    textFormat: Text.PlainText
                                    text: flatRow.modelData.name
                                }
                                Chip {
                                    text: "Flatpak"
                                    tone: Kirigami.Theme.activeTextColor
                                }
                                Chip {
                                    text: flatRow.source.version
                                    tone: Kirigami.Theme.disabledTextColor
                                }
                                Item {
                                    Layout.fillWidth: true
                                }
                            }
                            BodyText {
                                color: Kirigami.Theme.disabledTextColor
                                textFormat: Text.PlainText
                                text: flatRow.source.package + " · für alle Benutzer installiert"
                            }
                        }
                        PillButton {
                            enabled: page.flatpakIdle
                            icon.name: "edit-delete"
                            text: "Entfernen"
                            Accessible.name: flatRow.modelData.name + " entfernen"
                            onClicked: page.askRemove(flatRow.modelData)
                        }
                    }
                }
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
                        visible: row.index > 0 || page.flatpaks.length > 0
                    }
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.largeSpacing

                        AppIcon {
                            Layout.alignment: Qt.AlignTop
                            file: row.modelData.icon
                            name: row.modelData.name ?? ""
                            changing: true
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            RowLayout {
                                Layout.fillWidth: true
                                spacing: Kirigami.Units.smallSpacing

                                QQC2.Label {
                                    Layout.maximumWidth: row.width * 0.4
                                    elide: Text.ElideRight
                                    font.weight: Font.DemiBold
                                    text: row.modelData.name
                                }
                                Chip {
                                    text: "AppImage"
                                    tone: Kirigami.Theme.positiveTextColor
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
                            BodyText {
                                visible: text.length > 0
                                text: row.modelData.comment
                                elide: Text.ElideRight
                                maximumLineCount: 2
                            }
                            BodyText {
                                color: Kirigami.Theme.disabledTextColor
                                textFormat: Text.PlainText
                                text: (row.modelData.sourceLabel.length > 0
                                       ? "Quelle: " + row.modelData.sourceLabel + (row.modelData.embedded ? " (aus dem AppImage)" : "")
                                       : "Ohne Quelle – keine Updates")
                                      + " · " + row.modelData.path.replace(/^\/home\/[^\/]+\//, "~/")
                                      + (row.modelData.size > 0 ? " · " + page.mib(row.modelData.size) : "")
                            }
                            BodyText {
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

            BodyText {
                visible: page.rows.some(r => r.sourceLabel.length > 0)
                color: Kirigami.Theme.disabledTextColor
                text: page.checkedText()
            }
        }
    }

    FileDialog {
        id: fileDialog

        title: "Flatpak oder AppImage wählen"
        nameFilters: ["Flatpaks und AppImages (*.flatpak *.flatpakref *.AppImage *.appimage)", "Windows-Programme und andere Pakete (*.exe *.msi *.deb *.rpm)", "Alle Dateien (*)"]
        onAccepted: page.look(page.localPath(selectedFile))
    }

    FlatpakDialog {
        id: flatpakDialog

        onConfirmed: page.runFlatpak("datei", [], flatpakDialog.file.plan)
        onFlathubRequested: id => page.flathubRequested(id)
    }

    Kirigami.PromptDialog {
        id: flatpakRemoveDialog

        property string item
        property var plan: ({})

        title: plan.title ?? ""
        subtitle: (plan.lines ?? []).map(l => "• " + l).join("\n") + ((plan.note ?? "").length > 0 ? "\n\n" + plan.note : "")
                  + "\n\nDanach fragt das System nach dem Passwort eines Verwalters."
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: flatpakRemoveDialog.close()
            },
            Kirigami.Action {
                text: flatpakRemoveDialog.plan.confirm ?? "Entfernen"
                icon.name: "edit-delete"
                onTriggered: {
                    flatpakRemoveDialog.close()
                    page.runFlatpak("entfernen", [flatpakRemoveDialog.item], flatpakRemoveDialog.plan)
                }
            }
        ]
    }

    Kirigami.PromptDialog {
        id: removeDialog

        title: (page.asked.name ?? "") + " entfernen?"
        subtitle: "• Eintrag im Startmenü und Icon\n• " + (page.asked.path ?? "")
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
