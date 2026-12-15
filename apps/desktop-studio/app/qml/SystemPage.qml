// System: Stand der Aktualisierungen, Kernel, Grafik und Treiber, Aufräumen. Gelesen wird in
// app/src/system.rs bzw. desktop_studio_core::system. Seit 0.13 lässt sich hier auch aufräumen, ein
// Kernel installieren oder entfernen und ein Treiber einrichten – jeweils erst nach einer Rückfrage,
// die zeigt, was geschieht, und nur über das Werkzeug system-aendern (Passwort eines Verwalters).
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

Kirigami.ScrollablePage {
    id: page

    // Die Verbindung zur Programmlogik (app/src/system.rs)
    readonly property SystemInfo backend: SystemInfo {}
    readonly property var info: JSON.parse(backend.stateJson.length > 0 ? backend.stateJson : "{}")
    readonly property bool loaded: backend.stateJson.length > 0
    readonly property var kernels: info.kernels ?? ({ running: "", installed: [], reboot: false, lts: false, offer: [],
                                                     liquorixSource: false, liquorixOurs: false, liquorixLeftover: false })
    readonly property var boot: info.boot ?? ({ state: "", conf: "", os: "", kernels: [], timeout: "", rememberLast: false,
                                               defaultKernel: "", settable: false, note: "", bootOrder: "" })
    // Kernel, die sich als Standard festlegen lassen (im Bootmenü, von der Seite bekannt)
    readonly property var bootChoices: kernels.installed.filter(k => k.inBootMenu && k.kind.length > 0)
                                                        .map(k => ({ text: k.name + (k.bootDefault ? " (jetzt Standard)" : ""),
                                                                     kind: k.kind, current: k.bootDefault }))
    readonly property int bootChoiceIndex: bootChoices.findIndex(c => c.current)
    readonly property var drivers: info.drivers ?? ({ gpus: [], unbound: [], nvidiaMissing: [], nvidiaFix: [] })
    readonly property var hardware: info.hardware ?? ({ rules: false, items: [], wifi: [], bluetooth: [], firmwareMissing: [], journal: false })
    readonly property var hardwareMissing: hardware.items.filter(i => !i.ok)
    readonly property var can: info.can ?? ({ change: false, paccache: false, flatpak: false })
    // Knöpfe, die etwas ändern: nur mit Werkzeug, nicht während etwas läuft
    readonly property bool changeable: can.change && !backend.working && !backend.busy
    // AppImages mit neuerer Fassung (Main.qml setzt die Zahl) und der Weg zu ihrer Seite
    property int appImageUpdates: 0
    signal openAppImages()
    readonly property var sources: info.sources ?? ({ active: [], offers: [] })
    readonly property var power: info.power ?? ({ battery: false, batteries: [], manager: "", version: "", switcherMissing: false, limit: false,
                                                   savedStart: -1, savedStop: -1, vendor: "", limitNote: "", firmwareSetting: "", firmwareValue: "" })
    readonly property var cleanup: info.cleanup ?? ({ orphans: [], orphansBytes: 0, cache: null, snapshots: null })
    readonly property var updates: info.updates ?? ({ lastUpgrade: 0, lastUpgradeText: "", lastUpgradePackages: 0 })
    readonly property var pending: JSON.parse(backend.updatesJson.length > 0 ? backend.updatesJson : "[]")

    // Welcher Teil zu sehen ist – die Unterreiter des Hauptfensters setzen ihn:
    // "kernel", "hardware", "updates", "sources", "snapshots" oder "cleanup"
    property string part: "kernel"

    property bool showAllOrphans: false
    // Reiter Snapshots: die Liste, die Auswahl (Nummern) und die Beschreibung für einen neuen
    readonly property var snaps: cleanup.snapshots ?? ({ state: "", count: 0, items: [], booted: 0, restore: false, note: "" })
    readonly property var snapItems: snaps.items ?? []
    property var selectedSnaps: []
    property bool showAllSnaps: false
    property string snapText: ""
    property bool showAllPending: false
    // ausgewählte verwaiste Pakete (Namen); nach jedem Einlesen leer
    property var selectedOrphans: []
    // der Eingriff, nach dem die Rückfrage gerade fragt
    property string askedKind: ""
    property var askedItems: []
    property var askedPlan: ({})
    // Fehler beim Vorbereiten einer Rückfrage
    property string planError: ""
    // die Ausgabe des letzten Eingriffs zeigen (während er läuft, immer)
    property bool showLog: false

    Connections {
        target: page.backend

        function onStateJsonChanged() {
            page.selectedOrphans = []
            page.selectedSnaps = []
        }
    }

    function isSelected(name) {
        return selectedOrphans.indexOf(name) >= 0
    }

    function select(name, on) {
        const rest = selectedOrphans.filter(n => n !== name)
        selectedOrphans = on ? rest.concat([name]) : rest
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
        askedKind = kind
        askedItems = items
        askedPlan = plan
        confirmDialog.open()
    }

    function confirmAsked() {
        confirmDialog.close()
        showLog = false
        backend.run(askedKind, JSON.stringify(askedItems))
        // die Auswahl ist erledigt (auch wenn der Stand danach gleich aussieht)
        if (askedKind === "verwaiste") {
            selectedOrphans = []
        }
        if (askedKind === "snapshots-loeschen") {
            selectedSnaps = []
        }
        if (askedKind === "snapshot-anlegen") {
            snapText = ""
        }
    }

    // Für den Selbsttest: die Rückfragen, die es auf dieser Seite geben kann, in einer Zeile –
    // Überschrift oder warum es keine gibt.
    function selfTestPlans() {
        const kinds = [["zwischenspeicher", []], ["timer", [cleanup.cache && cleanup.cache.timer ? "aus" : "an"]],
                       ["kernel-installieren", ["lts"]], ["kernel-installieren", ["lqx"]],
                       ["kernel-entfernen", ["lts"]], ["kernel-entfernen", ["standard"]], ["liquorix-entfernen", []],
                       ["hardware-einrichten", []],
                       ["standard-kernel", ["lts"]], ["bootmenue-eintragen", ["lts"]], ["aktualisieren", pending.map(p => p.name)],
                       ["quelle-einbinden", ["chaotic-aur"]], ["quelle-entfernen", ["chaotic-aur"]]]
        return kinds.map(k => {
            const plan = JSON.parse(backend.planFor(k[0], JSON.stringify(k[1])))
            return k[0] + (k[1].length > 0 ? " " + k[1][0] : "") + ": " + (plan.ok ? plan.title : plan.error)
        }).join(" | ")
    }

    function selectSnap(number, on) {
        const rest = selectedSnaps.filter(n => n !== number)
        selectedSnaps = on ? rest.concat([number]) : rest
    }

    // Für den Selbsttest: der Reiter Snapshots in einer Zeile – Liste und Rückfragen.
    function selfTestSnapshots() {
        const title = (kind, items) => {
            const plan = JSON.parse(backend.planFor(kind, JSON.stringify(items)))
            return plan.ok ? plan.title + " [" + plan.lines.length + "]" : plan.error
        }
        const first = snapItems.length > 0 ? snapItems[0] : null
        return snapItems.length + " in der Liste" + (first ? ", jüngster " + first.number + " (" + first.origin + (first.inMenu ? ", im Bootmenü" : "") + ")" : "")
             + "; gestartet aus: " + (snaps.booted > 0 ? snaps.booted : "normal")
             + " | anlegen: " + title("snapshot-anlegen", ["vor dem Umbau"])
             + " | ohne Text: " + title("snapshot-anlegen", [""])
             + " | löschen: " + title("snapshots-loeschen", first ? [String(first.number)] : [])
             + " | aufräumen: " + title("snapshots-aufraeumen", [])
    }

    // Für den Selbsttest: die offene Rückfrage als Bild (das Element des Dialogs) und in Worten.
    readonly property Item confirmView: confirmDialog.contentItem ? confirmDialog.contentItem.parent : null
    function selfTestConfirmText() {
        return confirmDialog.title + " / " + confirmDialog.subtitle.replace(/\n+/g, " / ")
    }

    // Für den Selbsttest: einen anderen Kernel als Standard wählen und die Rückfrage öffnen.
    function selfTestAskStandard() {
        // am liebsten LTS (der übliche Reserve-Kernel), sonst der erste, der es noch nicht ist
        const choice = bootChoices.find(c => !c.current && c.kind === "lts") ?? bootChoices.find(c => !c.current)
        if (!can.change || !boot.settable || !choice) {
            return false
        }
        ask("standard-kernel", [choice.kind])
        return confirmDialog.opened || confirmDialog.visible
    }

    // Für den Selbsttest: das Bootmenü in einer Zeile.
    function selfTestBoot() {
        if (boot.state !== "ok") {
            return boot.state + (boot.note.length > 0 ? " – " + boot.note : "")
        }
        return boot.os + ": " + boot.kernels.join(", ") + "; ohne Wahl: "
               + (boot.rememberLast ? "zuletzt gewählter" : (boot.defaultKernel.length > 0 ? boot.defaultKernel : "unklar"))
               + "; festlegbar: " + (boot.settable ? "ja" : "nein")
    }

    // Für den Selbsttest: das erste verwaiste Paket auswählen und die Rückfrage öffnen.
    function selfTestAskOrphan() {
        if (cleanup.orphans.length === 0) {
            return false
        }
        selectedOrphans = [cleanup.orphans[0].name]
        ask("verwaiste", selectedOrphans)
        return confirmDialog.opened || confirmDialog.visible
    }

    // Bytes wie KDE: „15,3 MiB“
    function human(bytes) {
        const units = ["B", "KiB", "MiB", "GiB", "TiB"]
        let value = bytes
        let unit = 0
        while (value >= 1024 && unit < units.length - 1) {
            value /= 1024
            unit++
        }
        return unit === 0 ? bytes + " B" : value.toFixed(1).replace(".", ",") + " " + units[unit]
    }

    // „heute“, „gestern“, „vor 5 Tagen“
    function ago(seconds) {
        if (!(seconds > 0)) {
            return ""
        }
        const days = Math.floor((Date.now() / 1000 - seconds) / 86400)
        return days <= 0 ? "heute" : days === 1 ? "gestern" : "vor " + days + " Tagen"
    }

    // Was sich im Paket-Zwischenspeicher frei machen ließe – ohne „0 B“-Teile.
    function cacheText(cache) {
        const parts = []
        if (cache.oldBytes > 0) {
            parts.push(human(cache.oldBytes) + " ältere Fassungen (mehr als drei je Paket)")
        }
        if (cache.goneBytes > 0) {
            parts.push(human(cache.goneBytes) + " von Paketen, die nicht mehr installiert sind")
        }
        if (parts.length === 0) {
            return "Nichts frei zu machen: höchstens drei Fassungen je Paket, alle noch installiert."
        }
        return "Frei zu machen: " + parts.join(" und ") + "."
               + (cache.oldBytes === 0 ? " Mehr als drei Fassungen hat kein Paket." : "")
    }

    // Für den Selbsttest: was die Seite gelesen hat, in einer Zeile.
    function selfTestSummary() {
        return kernels.installed.length + " Kernel" + (kernels.reboot ? " (Neustart nötig)" : "")
               + ", " + drivers.gpus.length + " Grafikkarte(n)"
               + (drivers.gpus.length > 0 ? " (" + drivers.gpus.map(g => g.vendor + "/" + (g.driver.length > 0 ? g.driver : "ohne Treiber")).join(", ") + ")" : "")
               + ", " + cleanup.orphans.length + " verwaiste Pakete"
               + ", Snapshots: " + (cleanup.snapshots ? cleanup.snapshots.state : "?")
               + ", letzte Aktualisierung: " + (updates.lastUpgradeText.length > 0 ? updates.lastUpgradeText : "unbekannt")
    }

    // Vom Hauptfenster gerufen, wenn es wieder nach vorn kommt.
    // Das Einlesen kostet hier etwas: Main.qml liest beim Wiederkommen nur neu ein, wenn der
    // Stand älter als eine halbe Minute ist.
    readonly property bool costlyRefresh: true

    function refreshFromSystem() {
        backend.load()
    }

    title: "System"
    Component.onCompleted: backend.load()

    actions: [
        Kirigami.Action {
            text: "Neu einlesen"
            icon.name: "view-refresh"
            enabled: !page.backend.busy
            onTriggered: page.backend.load()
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

    // Ein Bereich (Entwurf F): die Überschrift klein über der Karte, darin der Inhalt in Zeilen
    component Section: ColumnLayout {
        id: section

        property string heading
        // früher das Symbol neben der Überschrift; die Bereiche nennen es weiter, gezeigt wird es nicht mehr
        property string iconName
        property string iconFallback
        default property alias content: body.data

        Layout.fillWidth: true
        Layout.alignment: Qt.AlignTop
        // Feste Wunschbreite: Die Breite des Bereichs darf nicht von seinem Inhalt abhängen. Ein Flow
        // meldet als Wunschbreite, was er bei seiner jetzigen Breite belegt – hinge der Bereich
        // daran, schaukelten sich beide auf (breit → eine Zeile → breiter Wunsch → …), und die
        // Seite fror beim Anordnen ein (Mikes Notebook, 12.12.2026: fünf Paket-Felder).
        Layout.preferredWidth: Kirigami.Units.gridUnit * 20
        spacing: Kirigami.Units.smallSpacing

        QQC2.Label {
            Layout.fillWidth: true
            Layout.preferredWidth: 0
            Layout.leftMargin: Kirigami.Units.smallSpacing
            elide: Text.ElideRight
            font.pointSize: Kirigami.Theme.smallFont.pointSize
            font.capitalization: Font.AllUppercase
            font.weight: Font.DemiBold
            font.letterSpacing: 0.5
            color: Kirigami.Theme.disabledTextColor
            text: section.heading
            Accessible.role: Accessible.Heading
        }
        Card {
            Layout.fillWidth: true
            Layout.preferredWidth: 0

            contentItem: ColumnLayout {
                id: body

                spacing: Kirigami.Units.smallSpacing * 1.5
            }
        }
    }

    // Eine Zeile einer Liste: feine Linie darüber, etwas Luft, der Inhalt nebeneinander
    component ItemRow: ColumnLayout {
        default property alias content: rowBody.data

        Layout.fillWidth: true
        spacing: 0

        Rectangle {
            Layout.fillWidth: true
            implicitHeight: 1
            color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.12)
        }
        RowLayout {
            id: rowBody

            Layout.fillWidth: true
            Layout.preferredWidth: 0
            Layout.topMargin: Kirigami.Units.smallSpacing * 1.5
            Layout.bottomMargin: Kirigami.Units.smallSpacing * 0.5
            spacing: Kirigami.Units.smallSpacing
        }
    }

    // Dasselbe für einen Eintrag aus mehreren Zeilen untereinander
    component ItemBlock: ColumnLayout {
        default property alias content: blockBody.data

        Layout.fillWidth: true
        spacing: 0

        Rectangle {
            Layout.fillWidth: true
            implicitHeight: 1
            color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.12)
        }
        ColumnLayout {
            id: blockBody

            Layout.fillWidth: true
            Layout.preferredWidth: 0
            Layout.topMargin: Kirigami.Units.smallSpacing * 1.5
            Layout.bottomMargin: Kirigami.Units.smallSpacing * 0.5
            spacing: Kirigami.Units.smallSpacing
        }
    }

    // Ein Text in voller Breite, der umbricht
    component Line: QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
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
                text: "Der Stand des Systems: Aktualisierungen, Kernel, Treiber und was sich aufräumen ließe. "
                      + (page.can.change
                         ? "Jeder Knopf, der etwas ändert, zeigt vorher, was geschieht, und fragt nach dem Passwort eines Verwalters."
                         : "Zum Ändern fehlt das Werkzeug von MikOS Cockpit (mikos-cockpit neu installieren) – die Seite zeigt nur an.")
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
            visible: page.backend.working
            type: Kirigami.MessageType.Information
            text: "Läuft: " + (page.askedPlan.title ?? "").replace(/\?$/, "") + " … Das kann einige Minuten dauern; "
                  + "das Fenster bleibt bedienbar."
        }
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.backend.resultText.length > 0 && !page.backend.working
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
        // Was das Werkzeug schreibt (pacman, flatpak …): während des Laufs immer, danach auf Wunsch
        QQC2.ScrollView {
            id: logView

            Layout.fillWidth: true
            Layout.preferredHeight: Kirigami.Units.gridUnit * 12
            visible: page.backend.logText.length > 0 && (page.backend.working || page.showLog)
            QQC2.ScrollBar.horizontal.policy: QQC2.ScrollBar.AlwaysOff

            QQC2.TextArea {
                id: logArea

                readOnly: true
                wrapMode: TextEdit.Wrap
                font.family: "monospace"
                font.pointSize: Kirigami.Theme.smallFont.pointSize
                text: page.backend.logText
                // immer das Ende zeigen, solange es läuft
                onTextChanged: {
                    if (page.backend.working) {
                        cursorPosition = length
                        Qt.callLater(() => {
                            const f = logView.contentItem
                            if (f && f.contentHeight > f.height) {
                                f.contentY = f.contentHeight - f.height
                            }
                        })
                    }
                }
            }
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

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.kernels.reboot
            type: Kirigami.MessageType.Warning
            text: "Neustart nötig: Der laufende Kernel (" + page.kernels.running + ") ist nicht mehr installiert – "
                  + "er wurde aktualisiert. Bis zum Neustart lassen sich manche Treiber und Module nicht laden."
        }

        Repeater {
            model: page.info.notes ?? []

            delegate: Kirigami.InlineMessage {
                required property string modelData

                Layout.fillWidth: true
                visible: true
                type: Kirigami.MessageType.Warning
                text: modelData
            }
        }

        GridLayout {
            Layout.fillWidth: true
            visible: page.loaded
            columns: 1
            rowSpacing: Kirigami.Units.largeSpacing
            columnSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: true

            // --- Aktualisierungen ---------------------------------------------------------------
            Section {
                visible: page.part === "updates"
                heading: "Aktualisierungen"
                iconName: "system-software-update"
                iconFallback: "update-none"

                // AppImages aktualisieren sich nicht mit dem System – der Weg dorthin
                RowLayout {
                    Layout.fillWidth: true
                    visible: page.appImageUpdates > 0
                    spacing: Kirigami.Units.smallSpacing

                    Line {
                        text: (page.appImageUpdates === 1 ? "Für 1 AppImage gibt es eine neuere Fassung" : "Für " + page.appImageUpdates + " AppImages gibt es neuere Fassungen")
                              + " – sie werden unter Software › AppImages eingespielt."
                    }
                    PillButton {
                        icon.name: "go-next"
                        text: "AppImages öffnen"
                        onClicked: page.openAppImages()
                    }
                }

                Line {
                    text: page.updates.lastUpgradeText.length > 0
                        ? "Zuletzt vollständig aktualisiert am " + page.updates.lastUpgradeText + " Uhr"
                          + (page.updates.lastUpgrade > 0 ? " – " + page.ago(page.updates.lastUpgrade) : "")
                          + " (" + (page.updates.lastUpgradePackages === 1 ? "1 Paket" : page.updates.lastUpgradePackages + " Pakete") + ")."
                        : "Im Protokoll von pacman steht keine vollständige Aktualisierung."
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    PillButton {
                        text: page.backend.checking ? "Suche läuft …" : "Nach Updates suchen"
                        icon.name: "system-software-update"
                        QQC2.ToolTip.text: "Die Paketlisten in einen eigenen Ordner laden und vergleichen – braucht das Netz, ändert nichts am System"
                        QQC2.ToolTip.visible: hovered
                        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                        enabled: !page.backend.checking
                        onClicked: page.backend.checkUpdates()
                    }
                    QQC2.BusyIndicator {
                        Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                        Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                        running: page.backend.checking
                        visible: running
                    }
                    Item {
                        Layout.fillWidth: true
                    }
                }
                Line {
                    visible: page.backend.checked && !page.backend.checking
                    font.weight: Font.DemiBold
                    color: page.pending.length > 0 ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.textColor
                    text: page.backend.updatesMessage
                }
                Repeater {
                    model: page.showAllPending ? page.pending : page.pending.slice(0, 8)

                    delegate: Line {
                        required property var modelData

                        text: modelData.name + "  " + modelData.from + " → " + modelData.to
                        elide: Text.ElideRight
                        wrapMode: Text.NoWrap
                    }
                }
                PillButton {
                    visible: page.pending.length > 8
                    flat: true
                    text: page.showAllPending ? "Weniger zeigen" : "Alle " + page.pending.length + " zeigen"
                    onClicked: page.showAllPending = !page.showAllPending
                }
                PillButton {
                    visible: page.pending.length > 0 && page.can.change
                    enabled: page.changeable
                    icon.name: "system-software-update"
                    text: "Jetzt aktualisieren"
                    onClicked: page.ask("aktualisieren", page.pending.map(p => p.name))
                }
                Line {
                    color: Kirigami.Theme.disabledTextColor
                    text: "Die Suche lädt die Paketlisten in einen eigenen Ordner und ändert nichts am System. "
                          + "„Jetzt aktualisieren“ tut dasselbe wie „sudo pacman -Syu“ – mit Snapshot davor"
                          + (page.can.flatpak ? " –, danach kommen die Flatpak-Apps dran." : ".")
                }
            }

            // --- Kernel -------------------------------------------------------------------------
            Section {
                visible: page.part === "kernel"
                heading: "Kernel"
                iconName: "preferences-system-linux"
                iconFallback: "preferences-system"

                Line {
                    text: "Läuft: " + (page.kernels.running.length > 0 ? page.kernels.running : "unbekannt")
                }
                Repeater {
                    model: page.kernels.installed

                    delegate: ItemRow {
                        id: kernelRow

                        required property var modelData

                        QQC2.Label {
                            // so breit wie der Text, in einer schmalen Karte gekürzt
                            Layout.fillWidth: true
                            Layout.maximumWidth: implicitWidth
                            elide: Text.ElideRight
                            text: kernelRow.modelData.name + "  "
                                  + (kernelRow.modelData.version.length > 0 ? kernelRow.modelData.version : kernelRow.modelData.release)
                        }
                        // die Merkmale gleich hinter dem Namen, nicht am rechten Rand einer breiten Karte
                        Chip {
                            visible: kernelRow.modelData.running
                            text: "läuft"
                        }
                        Chip {
                            visible: kernelRow.modelData.lts
                            tone: Kirigami.Theme.linkColor
                            text: "LTS"
                        }
                        Chip {
                            visible: kernelRow.modelData.bootDefault
                            tone: Kirigami.Theme.linkColor
                            text: "Standard"
                        }
                        Chip {
                            visible: page.boot.state === "ok" && !kernelRow.modelData.inBootMenu
                            tone: Kirigami.Theme.negativeTextColor
                            text: "fehlt im Bootmenü"
                        }
                        Item {
                            Layout.fillWidth: true
                        }
                        PillButton {
                            visible: page.boot.state === "ok" && !kernelRow.modelData.inBootMenu && kernelRow.modelData.kind.length > 0
                                     && page.can.change
                            enabled: page.changeable
                            flat: true
                            icon.name: "list-add"
                            text: "Ins Bootmenü"
                            onClicked: page.ask("bootmenue-eintragen", [kernelRow.modelData.kind])
                        }
                        PillButton {
                            visible: kernelRow.modelData.removable && page.can.change
                            enabled: page.changeable
                            flat: true
                            icon.name: "edit-delete-remove"
                            text: "Entfernen"
                            onClicked: page.ask("kernel-entfernen", [kernelRow.modelData.kind])
                        }
                    }
                }
                Line {
                    visible: page.kernels.installed.length === 0
                    color: Kirigami.Theme.disabledTextColor
                    text: "Keine Kernel-Pakete gefunden (unter /usr/lib/modules steht keiner)."
                }
                // Bootmenü (Limine): was ohne Wahl startet; den Standard-Kernel festlegen
                Line {
                    visible: page.boot.state === "ok"
                    text: "Bootmenü: Ohne Wahl startet "
                          + (page.boot.rememberLast ? "der zuletzt gewählte Eintrag"
                             : (page.boot.defaultKernel.length > 0 ? page.boot.defaultKernel : "kein Kernel dieses Systems"))
                          + (page.boot.timeout.length > 0 && page.boot.timeout !== "0" ? " – nach " + page.boot.timeout + " Sekunden" : "") + "."
                }
                RowLayout {
                    Layout.fillWidth: true
                    visible: page.boot.state === "ok" && page.boot.settable && page.can.change && page.bootChoices.length > 0
                    spacing: Kirigami.Units.smallSpacing

                    QQC2.Label {
                        text: "Standard-Kernel:"
                    }
                    QQC2.ComboBox {
                        id: defaultBox

                        Layout.fillWidth: true
                        Layout.maximumWidth: Kirigami.Units.gridUnit * 16
                        model: page.bootChoices
                        textRole: "text"
                        currentIndex: page.bootChoiceIndex
                        displayText: currentIndex < 0 ? "zuletzt gewählter Eintrag" : currentText

                        // nach jedem Einlesen wieder den tatsächlichen Stand zeigen
                        Connections {
                            target: page.backend

                            function onStateJsonChanged() {
                                defaultBox.currentIndex = Qt.binding(() => page.bootChoiceIndex)
                            }
                        }
                    }
                    PillButton {
                        enabled: page.changeable && defaultBox.currentIndex >= 0
                                 && !page.bootChoices[defaultBox.currentIndex].current
                        icon.name: "dialog-ok-apply"
                        text: "Festlegen"
                        QQC2.ToolTip.text: "Diesen Kernel startet Limine, wenn im Bootmenü niemand etwas wählt"
                        QQC2.ToolTip.visible: hovered
                        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                        onClicked: page.ask("standard-kernel", [page.bootChoices[defaultBox.currentIndex].kind])
                    }
                }
                Line {
                    visible: page.boot.state !== "" && page.boot.state !== "kein" && page.boot.note.length > 0
                    color: Kirigami.Theme.neutralTextColor
                    text: page.boot.note
                }
                Line {
                    visible: page.kernels.installed.length > 0 && !page.kernels.lts
                    color: Kirigami.Theme.neutralTextColor
                    text: "Kein Reserve-Kernel installiert. Ein zweiter Kernel mit Langzeitpflege (linux-lts) "
                          + "steht im Bootmenü zur Wahl, falls nach einem Update der neue Kernel nicht startet."
                }
                // Weitere Kernel: je eine Zeile mit Bezeichnung, einem Satz dazu und dem Knopf
                Kirigami.Separator {
                    Layout.fillWidth: true
                    visible: page.can.change && page.kernels.offer.length > 0
                }
                Line {
                    visible: page.can.change && page.kernels.offer.length > 0
                    color: Kirigami.Theme.disabledTextColor
                    text: "Weitere Kernel (stehen danach im Bootmenü zur Wahl):"
                }
                Repeater {
                    model: page.can.change ? page.kernels.offer : []

                    delegate: ItemRow {
                        id: offerRow

                        required property var modelData

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 0

                            QQC2.Label {
                                Layout.fillWidth: true
                                elide: Text.ElideRight
                                font.weight: Font.DemiBold
                                text: offerRow.modelData.label + "  ·  " + offerRow.modelData.package
                            }
                            QQC2.Label {
                                Layout.fillWidth: true
                                wrapMode: Text.WordWrap
                                color: Kirigami.Theme.disabledTextColor
                                text: offerRow.modelData.hint
                            }
                        }
                        PillButton {
                            Layout.alignment: Qt.AlignVCenter
                            enabled: page.changeable
                            icon.name: "list-add"
                            text: "Installieren"
                            onClicked: page.ask("kernel-installieren", [offerRow.modelData.kind])
                        }
                    }
                }
                // eine Paketquelle von Liquorix, die niemand mehr braucht
                RowLayout {
                    Layout.fillWidth: true
                    visible: page.can.change && page.kernels.liquorixLeftover

                    Line {
                        color: Kirigami.Theme.neutralTextColor
                        text: "Die Paketquelle von Liquorix ist noch eingetragen, aber kein Liquorix-Kernel installiert."
                    }
                    PillButton {
                        enabled: page.changeable
                        icon.name: "edit-delete-remove"
                        text: "Austragen"
                        onClicked: page.ask("liquorix-entfernen", [])
                    }
                }
                Line {
                    visible: page.kernels.installed.some(k => k.removable)
                    color: Kirigami.Theme.disabledTextColor
                    text: "Der laufende Kernel und der letzte bleiben immer."
                }
            }

            // --- Grafik und Treiber -------------------------------------------------------------
            Section {
                visible: page.part === "hardware"
                heading: "Hardware und Treiber"
                iconName: "cs-drivers"
                iconFallback: "video-display"

                Line {
                    visible: page.drivers.gpus.length === 0
                    color: Kirigami.Theme.disabledTextColor
                    text: "Keine Grafikkarte gefunden."
                }
                Repeater {
                    model: page.drivers.gpus

                    delegate: ItemBlock {
                        id: gpu

                        required property var modelData

                        Line {
                            font.weight: Font.DemiBold
                            text: gpu.modelData.vendor + " " + gpu.modelData.name
                        }
                        Line {
                            color: gpu.modelData.driver.length > 0 ? Kirigami.Theme.textColor : Kirigami.Theme.negativeTextColor
                            text: (gpu.modelData.driver.length > 0 ? "Treiber im Kernel: " + gpu.modelData.driver : "Kein Treiber geladen")
                                  + " · " + gpu.modelData.ids + (gpu.modelData.primary ? " · startet den Bildschirm" : "")
                        }
                        Flow {
                            Layout.fillWidth: true
                            Layout.preferredWidth: 0
                            spacing: Kirigami.Units.smallSpacing

                            Repeater {
                                model: gpu.modelData.packages

                                delegate: Chip {
                                    required property var modelData

                                    tone: modelData.version.length > 0 ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.negativeTextColor
                                    text: modelData.name + (modelData.version.length > 0 ? " " + modelData.version : " fehlt")
                                }
                            }
                        }
                    }
                }
                Kirigami.InlineMessage {
                    Layout.fillWidth: true
                    visible: page.drivers.nvidiaMissing.length > 0
                    type: Kirigami.MessageType.Warning
                    text: "Zum NVIDIA-Treiber fehlt das Kernel-Modul für: " + page.drivers.nvidiaMissing.join(", ")
                          + ". Mit diesem Kernel startet die grafische Oberfläche dann ohne NVIDIA-Treiber."
                          + (page.drivers.nvidiaMissing.length > page.drivers.nvidiaFix.length
                             ? " Für Kernel außer linux und linux-lts gibt es kein fertiges Modul; dort ginge NVIDIA nur über DKMS "
                               + "(nvidia-open-dkms statt nvidia-open und nvidia-open-lts)."
                             : "")
                    actions: page.can.change && page.drivers.nvidiaFix.length > 0 ? [nvidiaAction] : []

                    Kirigami.Action {
                        id: nvidiaAction

                        text: "Modul installieren"
                        icon.name: "list-add"
                        enabled: page.changeable
                        onTriggered: page.ask("kernel-installieren", [page.drivers.nvidiaFix[0]])
                    }
                }
                // WLAN und Bluetooth: die Geräte und ihr Treiber im Kernel
                Line {
                    visible: page.loaded
                    text: "WLAN: " + (page.hardware.wifi.length === 0 ? "keins gefunden"
                          : page.hardware.wifi.map(r => r.name + (r.driver.length > 0 ? " (" + r.driver + ")" : "")).join(", "))
                          + " · Bluetooth: " + (page.hardware.bluetooth.length === 0 ? "keins gefunden"
                          : page.hardware.bluetooth.map(r => r.name + (r.driver.length > 0 ? " (" + r.driver + ")" : "")).join(", "))
                }
                // Was für die Geräte zusätzlich gebraucht wird (Hardware-Regeln): je Regel eine Zeile
                Kirigami.Separator {
                    Layout.fillWidth: true
                    visible: page.hardware.items.length > 0
                }
                Line {
                    visible: page.hardware.items.length > 0
                    color: Kirigami.Theme.disabledTextColor
                    text: "Erkannt (Firmware, Pakete und Dienste zur Hardware):"
                }
                Repeater {
                    model: page.hardware.items

                    delegate: ItemRow {
                        id: hwItem

                        required property var modelData

                        Chip {
                            tone: hwItem.modelData.ok ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.neutralTextColor
                            text: hwItem.modelData.ok ? "eingerichtet" : "fehlt"
                        }
                        Line {
                            Layout.fillWidth: true
                            text: hwItem.modelData.area + " – " + hwItem.modelData.name
                                  + (hwItem.modelData.ok ? "" : ": " + hwItem.modelData.missing.join("; "))
                        }
                    }
                }
                PillButton {
                    visible: page.can.change && page.hardwareMissing.length > 0
                    enabled: page.changeable
                    icon.name: "list-add"
                    text: page.hardwareMissing.length === 1 ? "Einrichten" : "Alles einrichten (" + page.hardwareMissing.length + ")"
                    onClicked: page.ask("hardware-einrichten", [])
                }
                Line {
                    visible: page.loaded && !page.hardware.rules
                    color: Kirigami.Theme.neutralTextColor
                    text: "Die Hardware-Regeln fehlen (/usr/lib/mikos-cockpit/hardware-regeln) – mikos-cockpit neu installieren."
                }
                Kirigami.InlineMessage {
                    Layout.fillWidth: true
                    visible: page.hardware.firmwareMissing.length > 0
                    type: Kirigami.MessageType.Warning
                    text: "Der Kernel konnte diese Firmware beim Start nicht laden: " + page.hardware.firmwareMissing.join(", ")
                          + ". Meist hilft „System aktualisieren“ (linux-firmware); fehlt sie danach weiter, gibt es sie in Arch nicht."
                }
                Repeater {
                    model: page.drivers.unbound

                    delegate: Kirigami.InlineMessage {
                        required property var modelData

                        Layout.fillWidth: true
                        visible: true
                        type: Kirigami.MessageType.Warning
                        text: "Ohne Treiber: " + modelData.kind + " – " + modelData.name + " (" + modelData.ids + ")"
                    }
                }
            }

            // --- Energie und Akku (seit 0.27) ---------------------------------------------------
            Section {
                visible: page.part === "hardware" && page.power.battery
                heading: "Energie und Akku"
                iconName: "battery-good"
                iconFallback: "battery"

                Repeater {
                    model: page.power.batteries

                    delegate: ColumnLayout {
                        id: bat

                        required property var modelData

                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            QQC2.Label {
                                font.weight: Font.DemiBold
                                text: "Akku" + (page.power.batteries.length > 1 ? " " + bat.modelData.name : "")
                                      + (bat.modelData.percent >= 0 ? ": " + bat.modelData.percent + " %" : "")
                            }
                            Chip {
                                visible: bat.modelData.status.length > 0
                                text: bat.modelData.status
                                tone: Kirigami.Theme.disabledTextColor
                            }
                            Item {
                                Layout.fillWidth: true
                            }
                        }
                        Line {
                            visible: text.length > 0
                            color: Kirigami.Theme.disabledTextColor
                            text: [bat.modelData.health >= 0 ? "Zustand " + bat.modelData.health + " % der Kapazität im Neuzustand"
                                       + (bat.modelData.full.length > 0 && bat.modelData.design.length > 0
                                          ? " (" + bat.modelData.full + " von " + bat.modelData.design + " Wh)" : "") : "",
                                   bat.modelData.cycles > 0 ? bat.modelData.cycles + " Ladezyklen" : "",
                                   (bat.modelData.maker + " " + bat.modelData.model).trim()].filter(t => t.length > 0).join(" · ")
                        }
                    }
                }

                // Wer die Energie verwaltet
                ItemBlock {
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        QQC2.Label {
                            font.weight: Font.DemiBold
                            text: "Energieverwaltung"
                        }
                        Chip {
                            text: page.power.manager === "tlp" ? "TLP " + page.power.version
                                  : page.power.manager === "standard" ? "Standard" : "keine"
                            tone: page.power.manager.length > 0 ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.neutralTextColor
                        }
                        Item {
                            Layout.fillWidth: true
                        }
                        PillButton {
                            visible: page.can.change && (page.power.manager !== "tlp" || page.power.switcherMissing)
                            enabled: page.changeable
                            icon.name: "battery-profile-powersave"
                            text: page.power.switcherMissing ? "TLP vervollständigen" : "Auf TLP umstellen"
                            onClicked: page.ask("energie", ["tlp"])
                        }
                        PillButton {
                            visible: page.can.change && page.power.manager === "tlp"
                            enabled: page.changeable
                            icon.name: "edit-undo"
                            text: "Zurück zum Standard"
                            onClicked: page.ask("energie", ["standard"])
                        }
                    }
                    Line {
                        text: page.power.manager === "tlp"
                            ? "TLP spart auch im Leerlauf und wechselt je nach Netz- oder Akkubetrieb selbst das Profil. Die Energieprofile stehen weiter im Akku-Symbol."
                            : page.power.manager === "standard"
                              ? "Die Energieprofile von Plasma (power-profiles-daemon): Sparsam, Ausgeglichen, Leistung – im Akku-Symbol."
                              : "Weder power-profiles-daemon noch TLP sind installiert – im Akku-Symbol fehlt die Auswahl der Energieprofile."
                    }
                    Line {
                        visible: page.power.manager !== "tlp"
                        color: Kirigami.Theme.disabledTextColor
                        text: "Auf Wunsch: TLP. Es stellt mehr ein (auch USB und Geräte im Rechner) und kann die Ladegrenze setzen, wo das Gerät sie anbietet."
                    }
                    Line {
                        visible: page.power.switcherMissing
                        color: Kirigami.Theme.neutralTextColor
                        text: "TLP ist installiert, aber tlp-pd fehlt – im Akku-Symbol gibt es keine Energieprofile."
                    }
                }

                // Ladegrenze
                ItemBlock {
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        QQC2.Label {
                            font.weight: Font.DemiBold
                            text: "Ladegrenze"
                        }
                        Chip {
                            readonly property int stop: page.power.batteries.length > 0 ? page.power.batteries[0].stop : -1

                            text: !page.power.limit ? "nicht möglich" : stop > 0 && stop < 100 ? "bis " + stop + " %" : "keine"
                            tone: !page.power.limit ? Kirigami.Theme.disabledTextColor
                                  : stop > 0 && stop < 100 ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.neutralTextColor
                        }
                        Item {
                            Layout.fillWidth: true
                        }
                    }
                    Line {
                        visible: page.power.limitNote.length > 0
                        text: page.power.limitNote
                    }
                    Line {
                        visible: page.power.firmwareSetting.length > 0
                        color: Kirigami.Theme.disabledTextColor
                        text: "Im BIOS: " + page.power.firmwareSetting
                              + (page.power.firmwareValue.length > 0 ? " = " + page.power.firmwareValue : "")
                    }
                    Line {
                        visible: page.power.limit && page.power.manager === "tlp"
                        text: "Wer meist am Netz arbeitet, schont den Akku mit einer Grenze. Nicht jedes Gerät nimmt jeden Wert an."
                    }
                    Flow {
                        Layout.fillWidth: true
                        Layout.preferredWidth: 0
                        visible: page.power.limit && page.power.manager === "tlp" && page.can.change
                        spacing: Kirigami.Units.smallSpacing

                        Repeater {
                            model: [60, 80, 90, 100]

                            delegate: PillButton {
                                required property int modelData
                                readonly property int saved: page.power.savedStop > 0 ? page.power.savedStop : 100

                                enabled: page.changeable && saved !== modelData
                                highlighted: saved === modelData
                                text: modelData === 100 ? "Voll laden (keine Grenze)" : "Bis " + modelData + " %"
                                onClicked: page.ask("ladegrenze", [String(modelData)])
                            }
                        }
                        PillButton {
                            visible: page.power.savedStop > 0 && page.power.savedStop < 100
                            enabled: page.changeable
                            icon.name: "battery-full-charging"
                            text: "Einmal voll laden"
                            onClicked: page.ask("vollladen", [])
                        }
                    }
                }
            }

            // --- Paketquellen -------------------------------------------------------------------
            Section {
                visible: page.part === "sources"
                heading: "Paketquellen"
                iconName: "folder-download"
                iconFallback: "package-x-generic"

                Line {
                    font.weight: Font.DemiBold
                    text: page.sources.active.length === 0 ? "Keine Paketquellen gefunden" : "Woher pacman Pakete holt"
                }
                Flow {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 0
                    visible: page.sources.active.length > 0
                    spacing: Kirigami.Units.smallSpacing

                    Repeater {
                        model: page.sources.active

                        delegate: Chip {
                            required property string modelData

                            text: modelData
                            tone: page.sources.offers.some(o => o.id === modelData && !o.official) ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.positiveTextColor
                        }
                    }
                }
                Line {
                    visible: page.sources.active.length > 1
                    color: Kirigami.Theme.disabledTextColor
                    text: "In dieser Reihenfolge: Gibt es ein Paket in mehreren Quellen, gilt die Fassung der vorderen."
                }
                Kirigami.Separator {
                    Layout.fillWidth: true
                    visible: page.sources.offers.length > 0
                }
                Line {
                    visible: page.sources.offers.length > 0
                    color: Kirigami.Theme.disabledTextColor
                    text: "Zusätzliche Quellen (auf Wunsch):"
                }
                Repeater {
                    model: page.sources.offers

                    delegate: ItemBlock {
                        id: offer

                        required property var modelData

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            QQC2.Label {
                                font.weight: Font.DemiBold
                                text: offer.modelData.name
                            }
                            Chip {
                                text: offer.modelData.enabled ? "eingebunden" : "aus"
                                tone: offer.modelData.enabled ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.disabledTextColor
                            }
                            Item {
                                Layout.fillWidth: true
                            }
                            PillButton {
                                visible: page.can.change && !offer.modelData.enabled
                                enabled: page.changeable
                                icon.name: "list-add"
                                text: "Einbinden"
                                onClicked: page.ask("quelle-einbinden", [offer.modelData.id])
                            }
                            PillButton {
                                visible: page.can.change && offer.modelData.enabled && offer.modelData.ours
                                enabled: page.changeable
                                icon.name: "list-remove"
                                text: "Austragen"
                                onClicked: page.ask("quelle-entfernen", [offer.modelData.id])
                            }
                        }
                        Line {
                            text: offer.modelData.about
                        }
                        Line {
                            color: Kirigami.Theme.disabledTextColor
                            text: offer.modelData.enabled && !offer.modelData.ours
                                ? "Von Hand in /etc/pacman.conf eingetragen – das bleibt, wie es ist."
                                : offer.modelData.warning
                        }
                    }
                }
            }

            // --- Snapshots (seit 0.30) ------------------------------------------------------------
            Kirigami.InlineMessage {
                Layout.fillWidth: true
                visible: page.part === "snapshots" && page.snaps.booted > 0
                type: Kirigami.MessageType.Warning
                text: "Das System läuft gerade aus Snapshot " + page.snaps.booted + " (über das Bootmenü gestartet). "
                      + "Soll es bei diesem Stand bleiben, jetzt „Wiederherstellen“ wählen – sonst neu starten und im Bootmenü den normalen Eintrag nehmen. "
                      + "Bis dahin besser nichts installieren oder ändern."
            }
            Section {
                visible: page.part === "snapshots"
                heading: "Snapshots"
                iconName: "document-open-recent"
                iconFallback: "view-history"

                Line {
                    font.weight: Font.DemiBold
                    text: page.snaps.state === "ok" ? (page.snaps.count === 0 ? "Noch keine Snapshots"
                                                      : page.snaps.count === 1 ? "1 Snapshot" : page.snaps.count + " Snapshots")
                        : page.snaps.state === "missing" ? "snapper ist nicht installiert"
                        : page.snaps.state === "denied" ? "Die Liste ist nur mit Verwalterrechten lesbar"
                        : page.snaps.state === "" ? "" : "Die Liste ließ sich nicht lesen"
                }
                Line {
                    color: Kirigami.Theme.disabledTextColor
                    text: page.snaps.state === "ok"
                        ? "Ein Snapshot hält den Stand des Systems fest (Programme und Einstellungen des Systems, nicht /home). "
                          + "Vor und nach jedem Paketvorgang entsteht von selbst einer; snapper räumt die ältesten wieder ab."
                        : page.snaps.state === "error" ? page.snaps.note
                        : page.snaps.state === "denied" ? "Mit dem Werkzeug von MikOS Cockpit (Paket mikos-cockpit) zeigt sie auch diese Seite."
                        : ""
                }
                Repeater {
                    model: page.showAllSnaps ? page.snapItems : page.snapItems.slice(0, 12)

                    delegate: ItemRow {
                        id: snapRow

                        required property var modelData

                        QQC2.CheckBox {
                            visible: page.can.change
                            enabled: page.changeable && page.snaps.booted === 0
                            checked: page.selectedSnaps.indexOf(snapRow.modelData.number) >= 0
                            onToggled: page.selectSnap(snapRow.modelData.number, checked)
                            Accessible.name: "Snapshot " + snapRow.modelData.number + " auswählen"
                        }
                        QQC2.Label {
                            Layout.preferredWidth: Kirigami.Units.gridUnit * 2.5
                            horizontalAlignment: Text.AlignRight
                            color: Kirigami.Theme.disabledTextColor
                            text: snapRow.modelData.number
                        }
                        QQC2.Label {
                            Layout.preferredWidth: Kirigami.Units.gridUnit * 9
                            text: snapRow.modelData.date
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            Layout.preferredWidth: 0
                            elide: Text.ElideRight
                            text: (snapRow.modelData.kind === "pre" ? "vorher: " : snapRow.modelData.kind === "post" ? "nachher: " : "")
                                  + (snapRow.modelData.description.length > 0 ? snapRow.modelData.description : snapRow.modelData.origin)
                            QQC2.ToolTip.text: text
                            QQC2.ToolTip.visible: truncated && snapHover.hovered
                            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay

                            HoverHandler {
                                id: snapHover
                            }
                        }
                        Chip {
                            visible: snapRow.modelData.booted
                            tone: Kirigami.Theme.neutralTextColor
                            text: "läuft gerade"
                        }
                        Chip {
                            visible: snapRow.modelData.cleanup.length === 0
                            tone: Kirigami.Theme.linkColor
                            text: "bleibt"
                        }
                        Chip {
                            visible: snapRow.modelData.inMenu
                            text: "im Bootmenü"
                        }
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    visible: page.snapItems.length > 0
                    spacing: Kirigami.Units.smallSpacing

                    PillButton {
                        visible: page.can.change
                        enabled: page.changeable && page.selectedSnaps.length > 0
                        icon.name: "edit-delete-remove"
                        text: page.selectedSnaps.length === 0 ? "Ausgewählte löschen" : "Ausgewählte löschen (" + page.selectedSnaps.length + ")"
                        onClicked: page.ask("snapshots-loeschen", page.selectedSnaps.map(n => String(n)))
                    }
                    PillButton {
                        visible: page.can.change
                        enabled: page.changeable && page.snaps.booted === 0
                        flat: true
                        text: "Jetzt aufräumen"
                        onClicked: page.ask("snapshots-aufraeumen", [])
                    }
                    Item {
                        Layout.fillWidth: true
                    }
                    PillButton {
                        visible: page.snapItems.length > 12
                        flat: true
                        text: page.showAllSnaps ? "Weniger zeigen" : "Alle " + page.snapItems.length + " zeigen"
                        onClicked: page.showAllSnaps = !page.showAllSnaps
                    }
                }
            }
            Section {
                visible: page.part === "snapshots" && page.snaps.state === "ok" && page.can.change
                heading: "Snapshot anlegen"
                iconName: "list-add"
                iconFallback: "document-new"

                Line {
                    color: Kirigami.Theme.disabledTextColor
                    text: "Vor einem größeren Umbau von Hand: Dieser Snapshot bleibt, bis du ihn löschst."
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    QQC2.TextField {
                        id: snapField

                        Layout.fillWidth: true
                        Layout.preferredWidth: 0
                        enabled: page.changeable && page.snaps.booted === 0
                        maximumLength: 80
                        placeholderText: "Beschreibung, z. B. vor dem Umbau der Grafiktreiber"
                        text: page.snapText
                        onTextEdited: page.snapText = text
                        onAccepted: if (text.trim().length > 0) page.ask("snapshot-anlegen", [text])
                        Accessible.name: "Beschreibung des Snapshots"
                    }
                    PillButton {
                        enabled: page.changeable && page.snaps.booted === 0 && page.snapText.trim().length > 0
                        icon.name: "list-add"
                        text: "Anlegen …"
                        onClicked: page.ask("snapshot-anlegen", [page.snapText])
                    }
                }
            }
            Section {
                visible: page.part === "snapshots" && page.snaps.state === "ok"
                heading: "Zu einem früheren Stand zurückgehen"
                iconName: "edit-undo"
                iconFallback: "go-previous"

                Line {
                    text: "Startet der Rechner noch: „Wiederherstellen“ öffnet das Werkzeug von Limine (limine-snapper-restore). "
                          + "Es zeigt die Snapshots, fragt nach und sichert vorher den jetzigen Stand als eigenen Snapshot – "
                          + "so lässt sich auch das Zurückgehen wieder zurücknehmen. Danach neu starten."
                }
                Line {
                    text: "Startet er nicht mehr: im Bootmenü unter „Snapshots“ einen Stand wählen (" + (page.boot.snapshots ?? []).length
                          + " stehen dort zur Wahl). Läuft er daraus, hier oder über die Meldung auf dem Bildschirm „Wiederherstellen“ wählen."
                }
                Line {
                    color: Kirigami.Theme.disabledTextColor
                    text: "Zurück geht das System mit seinen Programmen und den passenden Kerneln. Deine Dateien in /home bleiben, wie sie sind."
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    PillButton {
                        enabled: page.snaps.restore && page.snapItems.length > 0 && !page.backend.working
                        icon.name: "edit-undo"
                        text: "Wiederherstellen …"
                        onClicked: {
                            page.planError = page.backend.openRestore() ? "" : "Das Werkzeug limine-snapper-restore ließ sich nicht starten."
                        }
                    }
                    Line {
                        visible: !page.snaps.restore
                        color: Kirigami.Theme.disabledTextColor
                        text: "Das Werkzeug fehlt (Paket limine-snapper-sync)."
                    }
                }
            }

            // --- Aufräumen ----------------------------------------------------------------------
            Section {
                visible: page.part === "cleanup"
                heading: "Aufräumen"
                iconName: "user-trash-full"
                iconFallback: "edit-clear-all"

                Line {
                    font.weight: Font.DemiBold
                    text: page.cleanup.orphans.length === 0
                        ? "Keine verwaisten Pakete"
                        : (page.cleanup.orphans.length === 1 ? "1 verwaistes Paket" : page.cleanup.orphans.length + " verwaiste Pakete")
                          + " (" + page.human(page.cleanup.orphansBytes) + ")"
                }
                Line {
                    visible: page.cleanup.orphans.length > 0
                    color: Kirigami.Theme.disabledTextColor
                    text: "Als Abhängigkeit installiert, aber von keinem Paket mehr gebraucht."
                }
                Repeater {
                    model: page.showAllOrphans ? page.cleanup.orphans : page.cleanup.orphans.slice(0, 6)

                    delegate: ItemRow {
                        id: orphanRow

                        required property var modelData

                        QQC2.CheckBox {
                            visible: page.can.change
                            enabled: page.changeable
                            checked: page.isSelected(orphanRow.modelData.name)
                            onToggled: page.select(orphanRow.modelData.name, checked)
                            QQC2.ToolTip.text: "Zum Entfernen auswählen"
                            QQC2.ToolTip.visible: hovered
                            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            elide: Text.ElideRight
                            text: orphanRow.modelData.name + "  " + orphanRow.modelData.version
                                  + (orphanRow.modelData.description.length > 0 ? " – " + orphanRow.modelData.description : "")
                        }
                        QQC2.Label {
                            color: Kirigami.Theme.disabledTextColor
                            text: page.human(orphanRow.modelData.size)
                        }
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    visible: page.cleanup.orphans.length > 0
                    spacing: Kirigami.Units.smallSpacing

                    PillButton {
                        visible: page.can.change
                        enabled: page.changeable && page.selectedOrphans.length > 0
                        icon.name: "edit-delete-remove"
                        text: page.selectedOrphans.length === 0 ? "Ausgewählte entfernen"
                            : "Ausgewählte entfernen (" + page.selectedOrphans.length + ")"
                        onClicked: page.ask("verwaiste", page.selectedOrphans)
                    }
                    PillButton {
                        visible: page.can.change
                        enabled: page.changeable
                        flat: true
                        text: page.selectedOrphans.length === page.cleanup.orphans.length ? "Keine auswählen" : "Alle auswählen"
                        onClicked: page.selectedOrphans = page.selectedOrphans.length === page.cleanup.orphans.length
                                   ? [] : page.cleanup.orphans.map(o => o.name)
                    }
                    Item {
                        Layout.fillWidth: true
                    }
                    PillButton {
                        visible: page.cleanup.orphans.length > 6
                        flat: true
                        text: page.showAllOrphans ? "Weniger zeigen" : "Alle " + page.cleanup.orphans.length + " zeigen"
                        onClicked: page.showAllOrphans = !page.showAllOrphans
                    }
                }
                Kirigami.Separator {
                    Layout.fillWidth: true
                }
                Line {
                    font.weight: Font.DemiBold
                    text: page.cleanup.cache
                        ? "Paket-Zwischenspeicher: " + page.human(page.cleanup.cache.bytes) + " in "
                          + (page.cleanup.cache.files === 1 ? "1 Paket" : page.cleanup.cache.files + " Paketen")
                        : ""
                }
                Line {
                    visible: !!page.cleanup.cache
                    text: !page.cleanup.cache ? "" : page.cacheText(page.cleanup.cache)
                }
                Line {
                    visible: !!page.cleanup.cache
                    color: Kirigami.Theme.disabledTextColor
                    text: !page.cleanup.cache ? ""
                        : "Wöchentliches Aufräumen (paccache.timer): " + (page.cleanup.cache.timer ? "an" : "aus")
                          + " · " + page.cleanup.cache.dirs.join(", ")
                }
                Flow {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 0
                    visible: page.can.change && !!page.cleanup.cache
                    spacing: Kirigami.Units.smallSpacing

                    PillButton {
                        enabled: page.changeable && page.can.paccache && !!page.cleanup.cache
                                 && page.cleanup.cache.oldBytes + page.cleanup.cache.goneBytes > 0
                        icon.name: "edit-clear-all"
                        text: "Zwischenspeicher aufräumen"
                        onClicked: page.ask("zwischenspeicher", [])
                    }
                    PillButton {
                        enabled: page.changeable && page.can.paccache
                        flat: true
                        icon.name: "chronometer"
                        text: page.cleanup.cache && page.cleanup.cache.timer ? "Wöchentlich: ausschalten" : "Wöchentlich aufräumen einschalten"
                        onClicked: page.ask("timer", [page.cleanup.cache && page.cleanup.cache.timer ? "aus" : "an"])
                    }
                }
                Kirigami.Separator {
                    Layout.fillWidth: true
                }
                Line {
                    readonly property var snap: page.cleanup.snapshots

                    font.weight: Font.DemiBold
                    text: !snap ? ""
                        : snap.state === "ok" ? (snap.count === 0 ? "Keine Snapshots" : snap.count + " Snapshots")
                        : snap.state === "missing" ? "Snapshots: snapper ist nicht installiert"
                        : snap.state === "denied" ? "Snapshots: nur mit Verwalterrechten lesbar"
                        : "Snapshots: nicht lesbar"
                }
                Line {
                    readonly property var snap: page.cleanup.snapshots

                    visible: text.length > 0
                    color: Kirigami.Theme.disabledTextColor
                    text: !snap ? ""
                        : snap.state === "ok" && snap.count > 0 ? "Ältester vom " + snap.oldest + " Uhr, jüngster vom " + snap.newest + " Uhr"
                        : snap.state === "denied" ? "Die Liste zeigt „sudo snapper list“; die Snapshots stehen auch im Bootmenü."
                          + (page.can.change ? "" : " Mit dem Werkzeug von MikOS Cockpit zeigt sie auch diese Seite.")
                        : snap.state === "error" ? snap.note
                        : ""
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
