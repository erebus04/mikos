// Software: Apps suchen, vormerken, installieren und entfernen. Eine Suche über Arch Linux, MikOS
// und Flathub (Chaotic-AUR nur, wenn eingebunden) – nach Name oder nach Aufgabe („Videoschnitt“).
// Apps werden vorgemerkt und zusammen installiert: Die Warteschlange zeigt, was geschieht, dann
// fragt das Werkzeug system-aendern einmal nach dem Passwort eines Verwalters. Gelesen und geplant
// wird in app/src/software.rs bzw. mikos_cockpit_core::software.
// Seit 0.47 auch aus einer Datei: .flatpak und .flatpakref – über den Knopf oben, auf die Seite gezogen oder per
// Doppelklick in Dolphin (Main.qml, openFile). FlatpakDialog zeigt vorher, was darin steckt.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.Page {
    id: page

    // Die Verbindung zur Programmlogik (app/src/software.rs)
    readonly property Software backend: Software {}
    // Unterreiter des Hauptfensters: "discover" oder "installed"
    property string part: "discover"
    // Suche
    property string query: ""
    property string filter: "alle"
    property string category: ""
    // die geöffnete App (Kennung), leer: Liste
    property string detailId: ""
    // die Quelle, die auf der App-Seite gewählt ist (Eintrag wie "paket:gimp")
    property string detailItem: ""
    // Warteschlange: [{ item, name, label }]
    property var queue: []
    // Rollposition der Liste, bevor eine App geöffnet wurde
    property real listY: 0
    // die Ausgabe des letzten Eingriffs zeigen
    property bool showLog: false
    // Rückfrage vor „Jetzt installieren“ und „Entfernen“
    property string askedKind: ""
    property var askedItems: []
    property var askedPlan: ({})
    property string planError: ""

    // Eine Datei ansehen (Pfad auf diesem Rechner); danach öffnet sich FlatpakDialog
    property bool fileAsked: false

    function lookAtFile(path) {
        backend.dismissResult()
        planError = ""
        if (backend.working) {
            planError = "Gerade läuft noch ein Vorgang. Die Datei danach noch einmal wählen."
            return
        }
        fileAsked = true
        backend.inspectFile(path)
    }

    function localPath(url) {
        const text = String(url)
        return text.startsWith("file://") ? decodeURIComponent(text.substring(7)) : ""
    }

    // eine AppImage-Datei wurde hierher gezogen: weiter an Software › AppImages
    signal appImageGiven(string path)

    function dropped(url) {
        const path = localPath(url)
        if (/\.appimage$/i.test(path)) {
            appImageGiven(path)
        } else if (path.length > 0) {
            lookAtFile(path)
        } else {
            planError = "Das ist keine Datei auf diesem Rechner."
        }
    }

    readonly property var home: {
        backend.revision
        const text = backend.home()
        return text.length > 0 ? JSON.parse(text) : null
    }
    // Von der Suche über alle Seiten (Strg+K): hier weitersuchen
    function searchFor(text) {
        closeApp()
        category = ""
        query = text
        searchField.text = text
    }

    readonly property bool searching: query.trim().length > 0 || category.length > 0
    readonly property var results: {
        backend.revision
        return searching ? JSON.parse(backend.search(query, filter, category)) : []
    }
    readonly property var installedApps: {
        backend.revision
        return part === "installed" ? JSON.parse(backend.installed()) : []
    }
    readonly property var detail: {
        backend.revision
        return detailId.length > 0 ? JSON.parse(backend.app(detailId)) : ({})
    }
    // Die Seite setzt ihre Ränder selbst (wie Main.qml): Der Inhalt wächst mit dem Fenster
    readonly property bool ownMargins: true
    readonly property real sideMargin: Math.max(Kirigami.Units.largeSpacing * 2, Math.round(width * 0.06))
    // Tabelle: Spaltenbreiten – sie wachsen mit dem Fenster, damit die Spalten bei großem Fenster
    // nicht alle am rechten Rand kleben; die Kategorie nur, wenn Platz ist
    readonly property real colSource: Math.max(Kirigami.Units.gridUnit * 9, Math.round(width * 0.11))
    readonly property real colVersion: Math.max(Kirigami.Units.gridUnit * 8, Math.round(width * 0.09))
    readonly property real colCategory: Math.max(Kirigami.Units.gridUnit * 9, Math.round(width * 0.11))
    readonly property real colAction: Math.max(Kirigami.Units.gridUnit * 9, Math.round(width * 0.11))
    readonly property bool showSource: width >= Kirigami.Units.gridUnit * 40
    readonly property bool showVersion: width >= Kirigami.Units.gridUnit * 46
    readonly property bool showCategory: width >= Kirigami.Units.gridUnit * 60
    // Sortierung: "" = wie geliefert (beste Treffer bzw. Reihenfolge der Empfehlungen), sonst
    // "name", "source", "version" oder "category"; ein dritter Klick auf die Spalte hebt sie auf
    property string sortKey: ""
    property bool sortDown: false
    // die Rückfrage kam aus der Warteschlange (dann bietet sie auch „Leeren“ an)
    property bool askedFromQueue: false
    readonly property var categoryInfo: home ? home.categories.find(c => c.id === category) : undefined

    readonly property var filters: {
        const list = [{ id: "alle", text: "Alle" }, { id: "arch", text: "Arch" }, { id: "mikos", text: "MikOS" }]
        if (home && home.flathub) {
            list.push({ id: "flathub", text: "Flathub" })
        }
        if (home && home.chaotic) {
            list.push({ id: "chaotic", text: "Chaotic-AUR" })
        }
        list.push({ id: "installiert", text: "Installiert" })
        return list
    }

    function sourceTone(kind) {
        return kind === "mikos" ? Kirigami.Theme.positiveTextColor
             : kind === "datei" ? Kirigami.Theme.disabledTextColor
             : kind === "chaotic" ? Kirigami.Theme.neutralTextColor
             // Arch: die Schriftfarbe für Hervorgehobenes – lesbar in jedem Farbschema (die Auswahlfarbe ist es
             // als Schrift nicht immer, etwa bei einer dunklen Akzentfarbe)
             // Flathub: die Farbe besuchter Verweise – im Farbschema ein Violett, folgt hell und dunkel (seit 0.42)
             : kind === "flathub" ? Kirigami.Theme.visitedLinkColor : Kirigami.Theme.activeTextColor
    }

    function queued(item) {
        return queue.some(q => q.item === item)
    }

    function appQueued(app) {
        return app.sources.some(s => queued(s.item))
    }

    // die Quelle, die ohne Wahl gilt: die erste verfügbare (Arch und MikOS stehen vor Flathub)
    function defaultSource(app) {
        return app.sources.find(s => s.available && !s.installed)
    }

    function enqueue(app, source) {
        if (!source || queued(source.item)) {
            return
        }
        // dieselbe App nicht aus zwei Quellen
        const rest = queue.filter(q => !app.sources.some(s => s.item === q.item))
        queue = rest.concat([{ item: source.item, name: app.name, label: source.label }])
    }

    function dequeue(item) {
        queue = queue.filter(q => q.item !== item)
    }

    function dequeueApp(app) {
        queue = queue.filter(q => !app.sources.some(s => s.item === q.item))
    }

    function openApp(id) {
        // Pakete ohne App-Daten haben keine eigene Seite
        if (id.startsWith("paket:") && JSON.parse(backend.app(id)).id === undefined) {
            return
        }
        // die Stelle in der Liste merken und die App-Seite von oben zeigen – sonst stünde der
        // Zurück-Knopf außerhalb des sichtbaren Bereichs, wenn die Liste weit unten stand
        listY = scroll.contentItem.contentY
        detailId = id
        const app = JSON.parse(backend.app(id))
        const source = (app.sources ?? []).find(s => s.installed) ?? defaultSource(app)
        detailItem = source ? source.item : ""
        scroll.contentItem.contentY = 0
    }

    // Von der App-Seite zurück zur Liste, an die Stelle von vorher.
    function closeApp() {
        if (detailId.length === 0) {
            return
        }
        const y = listY
        detailId = ""
        Qt.callLater(() => {
            scroll.contentItem.contentY = Math.max(0, Math.min(y, scroll.contentItem.contentHeight - scroll.contentItem.height))
        })
    }

    // Erst zeigen, dann tun: den Plan holen und die Rückfrage öffnen.
    function ask(kind, items) {
        const plan = JSON.parse(backend.planFor(kind, JSON.stringify(items)))
        backend.dismissResult()
        if (!plan.ok) {
            planError = plan.error
            return
        }
        planError = ""
        askedFromQueue = false
        askedKind = kind
        askedItems = items
        askedPlan = plan
        confirmDialog.open()
    }

    // Die Warteschlange ansehen: zeigt, was geschieht, und bietet Installieren oder Leeren an.
    function reviewQueue() {
        if (queue.length === 0) {
            return
        }
        ask("installieren", queue.map(q => q.item))
        askedFromQueue = planError.length === 0
    }

    // die Quelle, deren Fassung die Tabelle zeigt: die installierte, sonst die, die „Vormerken“ nähme
    function shownSource(app) {
        return app.sources.find(s => s.installed) ?? defaultSource(app) ?? (app.sources.length > 0 ? app.sources[0] : undefined)
    }

    function sortBy(key) {
        if (sortKey !== key) {
            sortKey = key
            sortDown = false
        } else if (!sortDown) {
            sortDown = true
        } else {
            sortKey = ""
            sortDown = false
        }
    }

    function sorted(list) {
        if (sortKey.length === 0) {
            return list
        }
        const value = a => {
            const source = shownSource(a)
            return sortKey === "source" ? (source ? source.label : "")
                 : sortKey === "version" ? (source ? source.version : "")
                 : sortKey === "category" ? a.category : a.name
        }
        const copy = list.slice()
        copy.sort((a, b) => {
            const order = value(a).localeCompare(value(b), "de", { numeric: true, sensitivity: "base" })
            return (order !== 0 ? order : a.name.localeCompare(b.name, "de", { sensitivity: "base" })) * (sortDown ? -1 : 1)
        })
        return copy
    }

    // Für den Selbsttest im Paketbau: Zahlen, eine Suche nach Aufgabe und ein Plan in einem Satz.
    function selfTestSummary() {
        if (!home) {
            return "nicht eingelesen"
        }
        const hits = JSON.parse(backend.search("videoschnitt", "alle", ""))
        const first = home.recommended.find(a => !a.installed && a.sources.some(s => s.available))
        let plan = "keine Empfehlung frei"
        if (first) {
            const p = JSON.parse(backend.planFor("installieren", JSON.stringify([defaultSource(first).item])))
            plan = p.ok ? p.title : "Fehler – " + p.error
        }
        return home.total + " Apps, " + home.recommended.length + " empfohlen, " + JSON.parse(backend.installed()).length + " installiert; "
             + "Arch-Daten: " + (home.archData ? "ja" : "nein") + ", Flathub: " + (home.flathub ? "ja" : "nein") + "; "
             + "Suche „videoschnitt“: " + (hits.length > 0 ? hits.map(h => h.name).slice(0, 3).join(", ") : "nichts") + "; Plan: " + plan
    }

    // Für den Selbsttest: was die Rückfrage zu einer Flatpak-Datei zeigt.
    function selfTestFile() {
        const info = backend.fileInfo.length > 0 ? JSON.parse(backend.fileInfo) : { error: "nichts angesehen" }
        const text = info.error !== undefined ? "Fehler – " + info.error
                   : (info.plan ? info.plan.title : info.planError) + " " + info.id + " " + info.version + "; Rechte: "
                     + info.rights.map(r => r.level + " " + r.text).join(", ") + "; " + info.updates
        flatpakDialog.close()
        return text
    }

    // Für den Selbsttest: eine App öffnen und vormerken, damit App-Seite und Warteschlange im Bild sind.
    function selfTestOpen() {
        const first = home ? home.recommended.find(a => !a.installed && a.sources.some(s => s.available)) : undefined
        if (!first) {
            return false
        }
        enqueue(first, defaultSource(first))
        openApp(first.id)
        return detailId.length > 0
    }

    title: "Software"
    padding: 0
    Component.onCompleted: backend.load()

    onPartChanged: {
        detailId = ""
        listY = 0
    }

    Connections {
        target: page.backend

        function onFileInfoChanged() {
            if (page.backend.fileInfo.length === 0) {
                return
            }
            const info = JSON.parse(page.backend.fileInfo)
            if (info.error !== undefined) {
                page.fileAsked = false
                page.planError = info.error
                return
            }
            // Die Angabe kommt noch einmal, sobald die App-Daten von Flathub gelesen sind – dann nur nachtragen
            flatpakDialog.file = info
            if (page.fileAsked) {
                page.fileAsked = false
                flatpakDialog.open()
            }
        }

        function onWorkingChanged() {
            // nach einem gelungenen Installieren ist die Warteschlange erledigt
            if (!page.backend.working && page.backend.resultOk && page.askedKind === "installieren") {
                page.queue = page.queue.filter(q => page.askedItems.indexOf(q.item) < 0)
            }
        }
    }

    actions: [
        // Zurück von der App-Seite: auch in der Titelzeile, damit der Weg immer zu sehen ist
        Kirigami.Action {
            text: page.part === "installed" ? "Zurück zu Installiert" : "Zurück zur Liste"
            icon.name: "go-previous"
            visible: page.detailId.length > 0
            displayHint: Kirigami.DisplayHint.KeepVisible
            shortcut: page.detailId.length > 0 ? "Esc" : ""
            onTriggered: page.closeApp()
        },
        Kirigami.Action {
            text: "Flatpak-Datei …"
            icon.name: "document-open"
            visible: page.detailId.length === 0
            enabled: !page.backend.inspecting && !page.backend.working
            onTriggered: fileDialog.open()
        },
        Kirigami.Action {
            text: "Neu einlesen"
            icon.name: "view-refresh"
            enabled: !page.backend.busy && !page.backend.working
            onTriggered: page.backend.load()
        }
    ]



    // Kopf einer Spalte: Klick sortiert (auf, ab, aus)
    component HeadCell: QQC2.AbstractButton {
        id: cell

        property string key
        readonly property bool active: page.sortKey === key

        implicitHeight: cellRow.implicitHeight
        Accessible.name: text + (active ? (page.sortDown ? ", absteigend sortiert" : ", aufsteigend sortiert") : ", sortieren")
        onClicked: page.sortBy(key)

        contentItem: RowLayout {
            id: cellRow

            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                text: cell.text
                font.pointSize: Kirigami.Theme.smallFont.pointSize
                font.capitalization: Font.AllUppercase
                font.weight: Font.DemiBold
                color: cell.active || cell.hovered ? Kirigami.Theme.textColor : Kirigami.Theme.disabledTextColor
            }
            Kirigami.Icon {
                Layout.preferredWidth: Kirigami.Units.iconSizes.small * 0.75
                Layout.preferredHeight: Kirigami.Units.iconSizes.small * 0.75
                visible: cell.active
                source: page.sortDown ? "arrow-down" : "arrow-up"
                color: Kirigami.Theme.highlightColor
                isMask: true
            }
            Item {
                Layout.fillWidth: true
            }
        }
    }

    // Kopfzeile der Tabelle – dieselben Spalten wie AppRow
    component TableHead: RowLayout {
        Layout.fillWidth: true
        Layout.leftMargin: Kirigami.Units.largeSpacing * 2
        Layout.rightMargin: Kirigami.Units.largeSpacing * 2
        Layout.topMargin: Kirigami.Units.largeSpacing
        Layout.bottomMargin: Kirigami.Units.largeSpacing
        spacing: Kirigami.Units.largeSpacing * 1.5

        HeadCell {
            Layout.fillWidth: true
            Layout.preferredWidth: 0
            text: "App"
            key: "name"
        }
        HeadCell {
            Layout.preferredWidth: page.colSource
            visible: page.showSource
            text: "Quelle"
            key: "source"
        }
        HeadCell {
            Layout.preferredWidth: page.colVersion
            visible: page.showVersion
            text: "Fassung"
            key: "version"
        }
        HeadCell {
            Layout.preferredWidth: page.colCategory
            visible: page.showCategory
            text: "Kategorie"
            key: "category"
        }
        Item {
            Layout.preferredWidth: page.colAction
        }
    }

    // Eine App als Zeile der Tabelle: Symbol und Name, Quelle, Fassung, Kategorie, Knopf
    component AppRow: QQC2.ItemDelegate {
        id: row

        required property var modelData
        // in „Installiert“: Entfernen statt Vormerken
        property bool removable: false
        readonly property var app: modelData
        readonly property bool isQueued: page.appQueued(app)
        readonly property var pick: page.defaultSource(app)
        readonly property var shown: page.shownSource(app)

        Layout.fillWidth: true
        Layout.preferredWidth: 0
        leftPadding: Kirigami.Units.largeSpacing * 2
        rightPadding: Kirigami.Units.largeSpacing * 2
        topPadding: Kirigami.Units.smallSpacing * 1.5
        bottomPadding: Kirigami.Units.smallSpacing * 1.5
        Accessible.name: app.name + ". " + app.summary + (shown !== undefined && shown.version.length > 0 ? ". Fassung " + shown.version : "")
        onClicked: page.openApp(app.id)

        background: Rectangle {
            color: row.hovered || row.visualFocus ? Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(Kirigami.Theme.textColor, 0.09)) : "transparent"

            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                height: 1
                color: Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(Kirigami.Theme.textColor, 0.12))
            }
        }
        contentItem: RowLayout {
            spacing: Kirigami.Units.largeSpacing * 1.5

            RowLayout {
                Layout.fillWidth: true
                Layout.preferredWidth: 0
                spacing: Kirigami.Units.largeSpacing

                AppIcon {
                    file: row.app.icon
                    name: row.app.name
                    size: Kirigami.Units.iconSizes.medium
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 0
                    spacing: 0

                    QQC2.Label {
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                        font.weight: Font.DemiBold
                        text: row.app.name
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                        font: Kirigami.Theme.smallFont
                        color: Kirigami.Theme.disabledTextColor
                        text: row.app.summary
                    }
                }
            }
            RowLayout {
                Layout.preferredWidth: page.colSource
                Layout.maximumWidth: page.colSource
                visible: page.showSource
                spacing: Kirigami.Units.smallSpacing

                Repeater {
                    model: row.app.sources

                    delegate: Chip {
                        required property var modelData

                        small: true
                        tone: page.sourceTone(modelData.kind)
                        text: modelData.label
                    }
                }
                Item {
                    Layout.fillWidth: true
                }
            }
            QQC2.Label {
                Layout.preferredWidth: page.colVersion
                Layout.maximumWidth: page.colVersion
                visible: page.showVersion
                elide: Text.ElideRight
                text: row.shown !== undefined && row.shown.version.length > 0 ? row.shown.version : "–"
                QQC2.ToolTip.visible: versionHover.hovered && row.app.sources.length > 1 && row.shown !== undefined
                QQC2.ToolTip.text: row.shown !== undefined ? "Fassung von " + row.shown.label : ""

                HoverHandler {
                    id: versionHover
                }
            }
            QQC2.Label {
                Layout.preferredWidth: page.colCategory
                Layout.maximumWidth: page.colCategory
                visible: page.showCategory
                elide: Text.ElideRight
                color: Kirigami.Theme.disabledTextColor
                text: row.app.category.length > 0 ? row.app.category : "–"
            }
            RowLayout {
                Layout.preferredWidth: page.colAction
                Layout.maximumWidth: page.colAction
                spacing: 0

                Item {
                    Layout.fillWidth: true
                }
                RowLayout {
                    visible: row.app.installed && !row.removable
                    spacing: Kirigami.Units.smallSpacing

                    Kirigami.Icon {
                        Layout.preferredWidth: Kirigami.Units.iconSizes.small
                        Layout.preferredHeight: Kirigami.Units.iconSizes.small
                        source: "emblem-ok-symbolic"
                        color: Kirigami.Theme.positiveTextColor
                        isMask: true
                    }
                    QQC2.Label {
                        color: Kirigami.Theme.positiveTextColor
                        font.weight: Font.DemiBold
                        text: "installiert"
                    }
                }
                PillButton {
                    visible: row.app.installed && row.removable
                    enabled: !page.backend.working
                    icon.name: "edit-delete"
                    text: "Entfernen"
                    Accessible.name: row.app.name + " entfernen"
                    onClicked: {
                        const source = row.app.sources.find(s => s.installed)
                        if (source) {
                            page.ask("entfernen", [source.item])
                        }
                    }
                }
                PillButton {
                    visible: !row.app.installed
                    enabled: (row.isQueued || row.pick !== undefined) && !page.backend.working
                    highlighted: row.isQueued
                    icon.name: row.isQueued ? "checkmark" : ""
                    text: row.isQueued ? "Vorgemerkt" : "Vormerken"
                    Accessible.name: (row.isQueued ? "Vormerkung aufheben: " : "Vormerken: ") + row.app.name
                    QQC2.ToolTip.visible: hovered && row.pick === undefined && !row.isQueued
                    QQC2.ToolTip.text: row.app.sources.length > 0 ? row.app.sources[0].note : ""
                    onClicked: row.isQueued ? page.dequeueApp(row.app) : page.enqueue(row.app, row.pick)
                }
            }
        }
    }


    Item {
        anchors.fill: parent

        QQC2.ScrollView {
            id: scroll

            anchors.fill: parent
            contentWidth: availableWidth
            QQC2.ScrollBar.horizontal.policy: QQC2.ScrollBar.AlwaysOff

            ColumnLayout {
                width: scroll.availableWidth
                spacing: 0
                // Eine ScrollView nimmt die Farben für Listen; die Karten hier sollen aussehen wie auf den anderen Seiten
                Kirigami.Theme.inherit: false
                Kirigami.Theme.colorSet: Kirigami.Theme.Window

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.leftMargin: page.sideMargin
                    // die Bildlaufleiste nimmt selbst Platz weg (wie Main.qml, rightMargin)
                    Layout.rightMargin: Math.max(Kirigami.Units.largeSpacing, page.sideMargin - (scroll.width - scroll.availableWidth))
                    Layout.topMargin: Kirigami.Units.largeSpacing
                    Layout.bottomMargin: Kirigami.Units.largeSpacing * 2
                    spacing: Kirigami.Units.largeSpacing * 1.5

                    // --- Meldungen ---------------------------------------------------------------
                    Kirigami.InlineMessage {
                        Layout.fillWidth: true
                        visible: page.backend.working
                        type: Kirigami.MessageType.Information
                        text: "Läuft: " + (page.askedPlan.title ?? "").replace(/\?$/, "") + " … Das kann einige Minuten dauern; das Fenster bleibt bedienbar."
                        actions: [
                            Kirigami.Action {
                                text: page.showLog ? "Ausgabe ausblenden" : "Ausgabe zeigen"
                                onTriggered: page.showLog = !page.showLog
                            }
                        ]
                    }
                    Kirigami.InlineMessage {
                        Layout.fillWidth: true
                        visible: !page.backend.working && page.backend.resultText.length > 0
                        type: page.backend.resultOk ? Kirigami.MessageType.Positive : Kirigami.MessageType.Error
                        text: page.backend.resultText
                        // nicht showCloseButton: Das setzte „visible“ fest und die nächste Meldung bliebe unsichtbar
                        actions: [
                            Kirigami.Action {
                                text: page.showLog ? "Ausgabe ausblenden" : "Ausgabe zeigen"
                                icon.name: "utilities-terminal"
                                visible: page.backend.logText.length > 0
                                onTriggered: page.showLog = !page.showLog
                            },
                            Kirigami.Action {
                                text: "Schließen"
                                icon.name: "dialog-close"
                                onTriggered: {
                                    page.showLog = false
                                    page.backend.dismissResult()
                                }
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
                    QQC2.TextArea {
                        Layout.fillWidth: true
                        Layout.preferredHeight: Kirigami.Units.gridUnit * 10
                        visible: (page.showLog || page.backend.working) && page.backend.logText.length > 0
                        readOnly: true
                        wrapMode: TextEdit.NoWrap
                        font.family: "monospace"
                        text: page.backend.logText
                        Accessible.name: "Ausgabe des Werkzeugs"
                    }
                    Repeater {
                        model: page.home ? page.home.notes : []

                        delegate: Kirigami.InlineMessage {
                            required property string modelData

                            Layout.fillWidth: true
                            visible: true
                            type: Kirigami.MessageType.Warning
                            text: modelData
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        visible: !page.backend.ready
                        spacing: Kirigami.Units.largeSpacing

                        QQC2.BusyIndicator {
                            running: page.backend.busy
                        }
                        BodyText {
                            Layout.preferredWidth: 0
                            color: Kirigami.Theme.disabledTextColor
                            text: "Die App-Daten von Arch Linux und Flathub werden gelesen …"
                        }
                    }

                    // --- App-Seite ---------------------------------------------------------------
                    ColumnLayout {
                        id: detailView

                        readonly property var app: page.detail
                        readonly property var chosen: (app.sources ?? []).find(s => s.item === page.detailItem)

                        Layout.fillWidth: true
                        visible: page.detailId.length > 0 && app.id !== undefined
                        spacing: Kirigami.Units.largeSpacing

                        PillButton {
                            icon.name: "go-previous"
                            text: page.part === "installed" ? "Zurück zu Installiert" : page.searching ? "Zurück zur Liste" : "Zurück"
                            onClicked: page.closeApp()
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.gridUnit

                            AppIcon {
                                file: detailView.app.icon ?? ""
                                name: detailView.app.name ?? ""
                                size: Kirigami.Units.iconSizes.huge
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                Layout.preferredWidth: 0
                                spacing: 0

                                Kirigami.Heading {
                                    Layout.fillWidth: true
                                    level: 1
                                    wrapMode: Text.WordWrap
                                    text: detailView.app.name ?? ""
                                }
                                BodyText {
                                    Layout.preferredWidth: 0
                                    color: Kirigami.Theme.disabledTextColor
                                    text: detailView.app.summary ?? ""
                                }
                            }
                        }

                        // Bildschirmfotos (aus dem Netz, erst hier geladen)
                        ListView {
                            Layout.fillWidth: true
                            Layout.preferredHeight: Kirigami.Units.gridUnit * 13
                            visible: count > 0
                            orientation: ListView.Horizontal
                            spacing: Kirigami.Units.largeSpacing
                            clip: true
                            model: page.detailId.length > 0 ? (detailView.app.screenshots ?? []) : []

                            delegate: Rectangle {
                                id: shot

                                required property string modelData

                                height: ListView.view.height
                                width: Math.round(height * 16 / 10)
                                radius: Kirigami.Units.cornerRadius
                                color: Kirigami.Theme.alternateBackgroundColor
                                border.width: 1
                                border.color: Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(Kirigami.Theme.textColor, 0.15))

                                Image {
                                    id: shotImage

                                    anchors.fill: parent
                                    anchors.margins: 1
                                    source: shot.modelData
                                    asynchronous: true
                                    fillMode: Image.PreserveAspectFit
                                    sourceSize.height: Kirigami.Units.gridUnit * 26
                                }
                                QQC2.BusyIndicator {
                                    anchors.centerIn: parent
                                    running: shotImage.status === Image.Loading
                                    visible: running
                                }
                            }
                        }

                        GridLayout {
                            Layout.fillWidth: true
                            columns: page.width >= Kirigami.Units.gridUnit * 40 ? 2 : 1
                            columnSpacing: Kirigami.Units.gridUnit * 2
                            rowSpacing: Kirigami.Units.largeSpacing

                            BodyText {
                                Layout.preferredWidth: Kirigami.Units.gridUnit * 24
                                Layout.alignment: Qt.AlignTop
                                textFormat: Text.PlainText
                                text: (detailView.app.description ?? "").length > 0 ? detailView.app.description : "Zu dieser App gibt es keine Beschreibung."
                            }
                            ColumnLayout {
                                Layout.alignment: Qt.AlignTop
                                Layout.fillWidth: true
                                Layout.preferredWidth: Kirigami.Units.gridUnit * 16
                                Layout.maximumWidth: Kirigami.Units.gridUnit * 22
                                spacing: Kirigami.Units.smallSpacing

                                QQC2.Label {
                                    font: Kirigami.Theme.smallFont
                                    color: Kirigami.Theme.disabledTextColor
                                    text: (detailView.app.sources ?? []).length > 1 ? "Quelle wählen" : "Quelle"
                                }
                                Repeater {
                                    model: detailView.app.sources ?? []

                                    delegate: QQC2.RadioDelegate {
                                        id: sourceChoice

                                        required property var modelData

                                        Layout.fillWidth: true
                                        checked: page.detailItem === modelData.item
                                        enabled: modelData.available || modelData.installed
                                        text: modelData.label + (modelData.version.length > 0 ? " · Fassung " + modelData.version : "")
                                            + (modelData.installed ? " – installiert" : "")
                                        onClicked: {
                                            page.detailItem = modelData.item
                                            checked = Qt.binding(() => page.detailItem === modelData.item)
                                        }

                                        contentItem: ColumnLayout {
                                            spacing: 0

                                            QQC2.Label {
                                                Layout.fillWidth: true
                                                Layout.rightMargin: sourceChoice.indicator.width + sourceChoice.spacing
                                                font.weight: Font.DemiBold
                                                color: page.sourceTone(sourceChoice.modelData.kind)
                                                text: sourceChoice.text
                                            }
                                            QQC2.Label {
                                                Layout.fillWidth: true
                                                Layout.rightMargin: sourceChoice.indicator.width + sourceChoice.spacing
                                                wrapMode: Text.WordWrap
                                                font: Kirigami.Theme.smallFont
                                                color: Kirigami.Theme.disabledTextColor
                                                text: sourceChoice.modelData.note.length > 0 ? sourceChoice.modelData.note
                                                    : sourceChoice.modelData.item.startsWith("flatpak:") ? "Abgeschottetes Flatpak mit eigenen Updates (" + sourceChoice.modelData.package + ")"
                                                    : "Paket „" + sourceChoice.modelData.package + "“, wird mit dem System aktualisiert"
                                            }
                                        }
                                    }
                                }
                                RowLayout {
                                    Layout.fillWidth: true
                                    Layout.topMargin: Kirigami.Units.smallSpacing
                                    spacing: Kirigami.Units.smallSpacing

                                    PillButton {
                                        Layout.fillWidth: true
                                        visible: detailView.chosen !== undefined && !detailView.chosen.installed
                                        enabled: detailView.chosen !== undefined && detailView.chosen.available && !page.backend.working
                                        readonly property bool isQueued: detailView.chosen !== undefined && page.queued(detailView.chosen.item)

                                        icon.name: isQueued ? "checkmark" : "list-add"
                                        text: isQueued ? "Vorgemerkt" : "Vormerken"
                                        onClicked: page.queued(detailView.chosen.item) ? page.dequeue(detailView.chosen.item) : page.enqueue(detailView.app, detailView.chosen)
                                    }
                                    PillButton {
                                        Layout.fillWidth: true
                                        visible: detailView.chosen !== undefined && !detailView.chosen.installed
                                        enabled: detailView.chosen !== undefined && detailView.chosen.available && !page.backend.working
                                        highlighted: true
                                        text: "Jetzt installieren"
                                        onClicked: page.ask("installieren", [detailView.chosen.item])
                                    }
                                    PillButton {
                                        Layout.fillWidth: true
                                        visible: detailView.chosen !== undefined && detailView.chosen.installed
                                        enabled: !page.backend.working
                                        icon.name: "edit-delete"
                                        text: "Entfernen"
                                        onClicked: page.ask("entfernen", [detailView.chosen.item])
                                    }
                                }
                                Kirigami.Separator {
                                    Layout.fillWidth: true
                                    Layout.topMargin: Kirigami.Units.smallSpacing
                                }
                                Repeater {
                                    model: [
                                        { label: "Lizenz", value: detailView.app.license ?? "" },
                                        { label: "Hersteller", value: detailView.app.developer ?? "" },
                                        { label: "Webseite", value: detailView.app.homepage ?? "" }
                                    ].filter(f => f.value.length > 0)

                                    delegate: RowLayout {
                                        id: fact

                                        required property var modelData

                                        Layout.fillWidth: true
                                        spacing: Kirigami.Units.largeSpacing

                                        QQC2.Label {
                                            color: Kirigami.Theme.disabledTextColor
                                            text: fact.modelData.label
                                        }
                                        QQC2.Label {
                                            Layout.fillWidth: true
                                            Layout.preferredWidth: 0
                                            horizontalAlignment: Text.AlignRight
                                            elide: Text.ElideMiddle
                                            text: fact.modelData.value
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // --- Entdecken: Suche, Kategorien, Empfohlenes ---------------------------------
                    ColumnLayout {
                        Layout.fillWidth: true
                        visible: page.part === "discover" && page.detailId.length === 0 && page.backend.ready
                        spacing: Kirigami.Units.largeSpacing

                        Kirigami.SearchField {
                            id: searchField

                            Layout.fillWidth: true
                            placeholderText: "App oder Aufgabe suchen – z. B. „Videoschnitt“ oder „Firefox“"
                            delaySearch: true
                            onAccepted: page.query = text
                            Component.onCompleted: text = page.query
                        }
                        Flow {
                            Layout.fillWidth: true
                            Layout.preferredWidth: 0
                            spacing: Kirigami.Units.smallSpacing

                            Repeater {
                                model: page.filters

                                delegate: PillButton {
                                    required property var modelData

                                    // nicht checkable: Ein Klick löste sonst die Bindung an den Filter
                                    highlighted: page.filter === modelData.id
                                    text: modelData.text
                                    onClicked: page.filter = modelData.id
                                }
                            }
                            Item {
                                width: Kirigami.Units.gridUnit
                                height: 1
                            }
                            Repeater {
                                model: page.searching ? [] : ["Firefox", "VLC", "Discord", "Steam"]

                                delegate: PillButton {
                                    required property string modelData

                                    flat: true
                                    text: modelData
                                    Accessible.name: "Suchen: " + modelData
                                    onClicked: {
                                        searchField.text = modelData
                                        page.query = modelData
                                    }
                                }
                            }
                        }

                        BodyText {
                            Layout.preferredWidth: 0
                            visible: page.home !== null && !page.home.flathub
                            font: Kirigami.Theme.smallFont
                            color: Kirigami.Theme.disabledTextColor
                            text: "Flathub ist auf diesem Rechner noch nicht als Quelle eingerichtet – „sudo mikos-apply“ holt das nach. Bis dahin zeigt die Suche Arch Linux und MikOS."
                        }

                        // Kategorien als Leiste: immer alle zu sehen. Ein Klick wählt eine, ein zweiter hebt die Wahl auf.
                        GridLayout {
                            Layout.fillWidth: true
                            columns: page.width >= Kirigami.Units.gridUnit * 62 ? 8 : page.width >= Kirigami.Units.gridUnit * 40 ? 4 : 2
                            rowSpacing: Kirigami.Units.smallSpacing
                            columnSpacing: Kirigami.Units.smallSpacing
                            uniformCellWidths: true

                            Repeater {
                                model: page.home ? page.home.categories : []

                                delegate: PillButton {
                                    id: cat

                                    required property var modelData
                                    readonly property bool active: page.category === modelData.id

                                    Layout.fillWidth: true
                                    // feste Wunschbreite: Die Breite hängt nicht vom Text ab (siehe SystemPage, Section)
                                    Layout.preferredWidth: Kirigami.Units.gridUnit * 6
                                    leftPadding: Kirigami.Units.largeSpacing
                                    highlighted: active
                                    text: modelData.name
                                    Accessible.name: modelData.name + ": " + modelData.hint + ", " + modelData.count + " Apps" + (active ? " – gewählt" : "")
                                    QQC2.ToolTip.visible: hovered
                                    QQC2.ToolTip.text: modelData.hint + " · " + modelData.count + " Apps"
                                    onClicked: page.category = active ? "" : modelData.id
                                }
                            }
                        }

                        // Treffer
                        RowLayout {
                            Layout.fillWidth: true
                            visible: page.searching

                            Kirigami.Heading {
                                Layout.fillWidth: true
                                Layout.preferredWidth: 0
                                level: 3
                                elide: Text.ElideRight
                                text: (page.categoryInfo ? page.categoryInfo.name + ": " : "")
                                    + (page.results.length === 0 ? "keine Treffer" : page.results.length === 1 ? "1 Treffer"
                                       : page.results.length + (page.results.length >= 80 ? " Treffer und mehr" : " Treffer"))
                            }
                            PillButton {
                                visible: page.category.length > 0
                                flat: true
                                icon.name: "edit-clear"
                                text: "Alle Kategorien"
                                onClicked: page.category = ""
                            }
                        }
                        BodyText {
                            Layout.preferredWidth: 0
                            visible: page.searching && page.results.length === 0
                            color: Kirigami.Theme.disabledTextColor
                            text: "Nichts gefunden. Die Suche kennt Apps von Arch Linux, MikOS und Flathub"
                                + (page.home && !page.home.flathub ? " (Flathub ist als Quelle noch nicht eingerichtet)" : "")
                                + (page.home && !page.home.chaotic ? "; Chaotic-AUR ist nicht eingebunden (System › Paketquellen)." : ".")
                        }
                        SectionHeading {
                            visible: !page.searching
                            text: "Empfohlen von MikOS"
                            iconName: "rating"
                            iconFallback: "emblem-favorite"
                        }
                        Card {
                            Layout.fillWidth: true
                            Layout.preferredWidth: 0
                            visible: discoverRows.count > 0
                            padding: 0
                            bottomPadding: Kirigami.Units.smallSpacing

                            contentItem: ColumnLayout {
                                spacing: 0

                                TableHead {}
                                Repeater {
                                    id: discoverRows

                                    model: page.part === "discover" ? page.sorted(page.searching ? page.results : (page.home ? page.home.recommended : [])) : []

                                    delegate: AppRow {}
                                }
                            }
                        }
                    }

                    // --- Installiert -------------------------------------------------------------
                    ColumnLayout {
                        Layout.fillWidth: true
                        visible: page.part === "installed" && page.detailId.length === 0 && page.backend.ready
                        spacing: Kirigami.Units.largeSpacing

                        BodyText {
                            Layout.preferredWidth: 0
                            color: Kirigami.Theme.disabledTextColor
                            text: page.installedApps.length + " installierte Apps, auch Flatpaks aus Dateien. Bausteine des Systems und Programme ohne Fenster stehen hier nicht; "
                                + "Updates laufen unter System › Updates."
                        }
                        Card {
                            Layout.fillWidth: true
                            Layout.preferredWidth: 0
                            visible: installedRows.count > 0
                            padding: 0
                            bottomPadding: Kirigami.Units.smallSpacing

                            contentItem: ColumnLayout {
                                spacing: 0

                                TableHead {}
                                Repeater {
                                    id: installedRows

                                    model: page.sorted(page.installedApps)

                                    delegate: AppRow {
                                        removable: true
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Dateien auf die Seite ziehen
    DropArea {
        id: dropZone

        anchors.fill: parent
        onDropped: drop => {
            if (drop.hasUrls && drop.urls.length > 0) {
                page.dropped(drop.urls[0])
            }
        }

        Rectangle {
            anchors.fill: parent
            anchors.margins: Kirigami.Units.largeSpacing
            visible: dropZone.containsDrag
            radius: Kirigami.Units.gridUnit * 0.5
            color: Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(Kirigami.Theme.highlightColor, 0.25))
            opacity: 0.94
            border.width: 2
            border.color: Kirigami.Theme.highlightColor

            Kirigami.Heading {
                anchors.centerIn: parent
                level: 2
                text: "Flatpak- oder AppImage-Datei hier ablegen"
            }
        }
    }

    FileDialog {
        id: fileDialog

        title: "Flatpak-Datei wählen"
        nameFilters: ["Flatpaks (*.flatpak *.flatpakref)", "Alle Dateien (*)"]
        onAccepted: page.lookAtFile(page.localPath(selectedFile))
    }

    FlatpakDialog {
        id: flatpakDialog

        onConfirmed: {
            page.askedFromQueue = false
            page.askedKind = "datei"
            page.askedItems = []
            page.askedPlan = flatpakDialog.file.plan
            page.backend.run("datei", "[]")
        }
        onFlathubRequested: id => {
            if (JSON.parse(page.backend.app(id)).id !== undefined) {
                page.openApp(id)
            } else {
                page.searchFor(id)
            }
        }
    }

    Kirigami.PromptDialog {
        id: confirmDialog

        title: page.askedPlan.title ?? ""
        subtitle: (page.askedFromQueue ? "Vorgemerkt: " + page.queue.map(q => q.name + " (" + q.label + ")").join(", ") + "\n\n" : "")
                  + (page.askedPlan.lines ?? []).map(l => "• " + l).join("\n")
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
                text: "Warteschlange leeren"
                icon.name: "edit-clear-all"
                visible: page.askedFromQueue
                onTriggered: {
                    confirmDialog.close()
                    page.queue = []
                }
            },
            Kirigami.Action {
                text: page.askedPlan.confirm ?? "Ausführen"
                icon.name: "dialog-ok-apply"
                onTriggered: {
                    confirmDialog.close()
                    page.backend.run(page.askedKind, JSON.stringify(page.askedItems))
                }
            }
        ]
    }
}
