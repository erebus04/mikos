// System: Stand der Updates, Kernel, Grafik und Treiber, Aufräumen. Gelesen wird in
// app/src/system.rs bzw. mikos_cockpit_core::system. Seit 0.13 lässt sich hier auch aufräumen, ein
// Kernel installieren oder entfernen und ein Treiber einrichten – jeweils erst nach einer Rückfrage,
// die zeigt, was geschieht, und nur über das Werkzeug system-aendern (Passwort eines Verwalters).
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    // Die Verbindung zur Programmlogik (app/src/system.rs)
    readonly property SystemInfo backend: SystemInfo {}
    // bis zum ersten Einlesen ein leerer Stand in derselben Form (aus dem Kern, seit 0.42) – kein Rückfall je Feld
    readonly property var info: JSON.parse(backend.stateJson.length > 0 ? backend.stateJson : backend.emptyJson("state"))
    readonly property bool loaded: backend.stateJson.length > 0
    readonly property var kernels: info.kernels
    readonly property var boot: info.boot
    // Kernel, die sich als Standard festlegen lassen (im Bootmenü, von der Seite bekannt)
    readonly property var bootChoices: kernels.installed.filter(k => k.inBootMenu && k.kind.length > 0)
                                                        .map(k => ({ text: k.name + (k.bootDefault ? " (jetzt Standard)" : ""),
                                                                     kind: k.kind, current: k.bootDefault }))
    readonly property int bootChoiceIndex: bootChoices.findIndex(c => c.current)
    readonly property var drivers: info.drivers
    readonly property var hardware: info.hardware
    readonly property var hardwareMissing: hardware.items.filter(i => !i.ok)
    readonly property var can: info.can
    // Firewall (nur lesend) und Firmware-Updates (fwupd; gefüllt nach „Nach Updates suchen“)
    readonly property var firewall: info.firewall
    readonly property var firmware: JSON.parse(backend.firmwareJson.length > 0 ? backend.firmwareJson : "[]")
    // Knöpfe, die etwas ändern: nur mit Werkzeug, nicht während etwas läuft
    readonly property bool changeable: can.change && !backend.working && !backend.busy
    // AppImages mit neuerer Fassung (Main.qml setzt die Zahl) und der Weg zu ihrer Seite
    property int appImageUpdates: 0
    signal openAppImages()
    // Was der Update-Hinweis in der Taskleiste zuletzt gefunden hat (seit 0.38.3) – null, wenn es keinen Stand gibt,
    // der noch gilt. Die Startseite und der Knopf oben zeigen ihn, solange in diesem Fenster nicht selbst gesucht wurde.
    readonly property var noticed: JSON.parse(backend.noticedJson.length > 0 ? backend.noticedJson : "null")
    // „Was ist neu“ (seit 0.36): Ungelesenes, Verlauf, und nach der Update-Suche, was das Update bringt
    readonly property var news: JSON.parse(backend.newsJson.length > 0 ? backend.newsJson : "{}")
    readonly property var newsFresh: news.fresh ?? []
    readonly property var newsUpcoming: news.upcoming ?? []
    readonly property var newsArch: news.arch ?? []
    readonly property var newsHistory: news.history ?? []
    // Zustand (seit 0.41): Platten, Dateisystem, Platz, Dienste, Sicherung – eigene Abfrage, kommt kurz nach dem Stand
    readonly property var health: JSON.parse(backend.healthJson.length > 0 ? backend.healthJson : backend.emptyJson("health"))
    // Hinweise aus Stand und Zustand, an einer Stelle gezählt (mikos_cockpit_core::issues, seit 0.42) – für die Anzeige
    // oben im Fenster und die Kacheln der Startseite
    readonly property var issues: JSON.parse(backend.issuesJson.length > 0 ? backend.issuesJson : "[]")
    // Ruhezustand: eingerichtet, einrichtbar oder nicht möglich
    readonly property var hibernate: info.hibernate
    // Nacharbeiten nach einem Update: abgelegte Einstellungsdateien, Neustart, Dienste in alter Fassung
    readonly property var followup: info.followup
    // der Text, den der Dialog gerade zeigt (Unterschied zweier Dateien, Protokoll eines Dienstes, eine Meldung)
    property string textTitle: ""
    property string textBody: ""
    // Erklärung über dem Text (leer: keine)
    property string textHint: ""

    function showDiff(left) {
        showText(left.kind === "pacsave" ? left.path : left.base + "  ↔  " + left.path.split("/").pop(),
                 "Zeilen mit „-“ stehen nur in deiner Datei, Zeilen mit „+“ nur in der abgelegten. Gezeigt werden die geänderten Stellen mit zwei Zeilen davor und danach.",
                 backend.leftoverDiff(left.path))
    }

    // Einen Text in einem Dialog zeigen (Unterschied zweier Dateien, Protokoll eines Dienstes) – reiner Text.
    function showText(title, hint, text) {
        textTitle = title
        textHint = hint
        textBody = text
        textDialog.open()
    }

    // Das Protokoll eines gescheiterten Dienstes: Der Dialog öffnet gleich, der Text kommt aus dem Hintergrund.
    function showUnitLog(unit) {
        showText(unit, "Die letzten Zeilen aus dem Journal seit dem Start.", "Wird gelesen …")
        backend.loadUnitLog(unit)
    }

    Connections {
        target: page.backend

        function onUnitLogTextChanged() {
            if (page.backend.unitLogText.length > 0 && page.textTitle === page.backend.unitLogUnit) {
                page.textBody = page.backend.unitLogText
            }
        }
    }

    // Update-Ampel zur letzten Suche (mikos_cockpit_core::ampel::Verdict); level leer: nichts zu zeigen
    readonly property var ampel: JSON.parse(backend.ampelJson.length > 0 ? backend.ampelJson : "{}")
    property bool showAllHistory: false
    // Vom Verlauf zu einem Snapshot: Die Liste der Snapshots hebt ihn hervor (gewählt wird dabei nichts).
    property int markedSnap: 0
    signal openPart(string part)

    function showSnapshot(number) {
        markedSnap = number
        showAllSnaps = true
        openPart("snapshots")
    }
    readonly property var sources: info.sources
    readonly property var power: info.power
    readonly property var cleanup: info.cleanup
    readonly property var updates: info.updates
    readonly property var pending: JSON.parse(backend.updatesJson.length > 0 ? backend.updatesJson : "[]")

    // Welcher Teil zu sehen ist – die Unterreiter des Hauptfensters setzen ihn:
    // "zustand", "kernel", "hardware", "updates", "sources", "snapshots", "cleanup" oder "umzug"
    // breit genug für zwei Abschnitte nebeneinander
    readonly property bool wide: width >= Kirigami.Units.gridUnit * 110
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
    // Geräte-Check (seit 0.49): eine eigene Abfrage, die erst läuft, wenn der Reiter Geräte aufgeht
    readonly property DeviceCheck devices: DeviceCheck {}
    onPartChanged: loadDevices()
    // MikOS-Umzug (seit 0.50); nach dem Zurückholen kann anderes installiert sein
    readonly property Mover mover: movePart.mover
    signal softwareChanged()
    function selfTestMove() {
        return movePart.selfTestText()
    }
    function loadDevices() {
        if (part === "hardware") {
            devices.load()
        }
    }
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

    // Firmware hat eine eigene Rückfrage (SystemUpdates.qml öffnet sie)
    readonly property alias firmwareDialog: firmwareDialog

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
                       ["standard-kernel", ["lts"]], ["bootmenue-eintragen", ["lts"]], ["aktualisieren", pending.map(p => p.item)],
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

    // Datum und Uhrzeit eines Zeitpunkts (Sekunden seit 1970): „18.12. um 17:41 Uhr“, mit „heute“ und „gestern“.
    function dayTime(seconds) {
        if (!(seconds > 0)) {
            return ""
        }
        const d = new Date(seconds * 1000)
        const now = new Date()
        const days = Math.round((new Date(now.getFullYear(), now.getMonth(), now.getDate()) - new Date(d.getFullYear(), d.getMonth(), d.getDate())) / 86400000)
        const day = days === 0 ? "heute" : days === 1 ? "gestern" : "am " + d.toLocaleDateString(Qt.locale("de_DE"), "dd.MM.")
        return day + " um " + d.toLocaleTimeString(Qt.locale("de_DE"), "HH:mm") + " Uhr"
    }

    // Selbsttest: die Nacharbeiten in einer Zeile – Liste, Vergleich und Rückfragen
    function selfTestFollowup() {
        const title = (kind, items) => {
            const plan = JSON.parse(backend.planFor(kind, JSON.stringify(items)))
            return plan.ok ? plan.title : "abgelehnt"
        }
        const left = followup.leftovers
        return left.length + " abgelegt (" + left.map(l => l.path.split("/").pop() + (l.adoptable ? "" : l.protected ? " geschützt" : " ohne Ziel")).join(", ") + ")"
             + "; Neustart: " + followup.restart.join(", ") + "; Dienste: " + followup.services.map(s => s.unit).join(", ")
             + (left.length > 0 ? "; Vergleich: " + backend.leftoverDiff(left[0].path).split("\n").join(" / ")
                                  + "; " + left.map(l => title("vorlage-uebernehmen", [l.path]) + " – " + title("vorlage-verwerfen", [l.path])).join(", ") : "")
             + (followup.services.length > 0 ? "; " + title("dienste-neustarten", followup.services.map(s => s.unit)) : "")
    }

    // Selbsttest: Zustand, Start-Einstellungen und Ruhezustand in einer Zeile – Stand und Rückfragen
    function selfTestHealth() {
        const title = (kind, items) => {
            const plan = JSON.parse(backend.planFor(kind, JSON.stringify(items)))
            return plan.ok ? plan.title : "abgelehnt"
        }
        return health.summary + " (" + health.level + "); Platten: " + health.disks.map(d => d.name + " " + d.level).join(", ")
             + "; Dienste: " + health.failed.map(f => f.unit).join(", ") + "; Sicherung: " + health.backup.level
             + "; Hinweise: " + health.findings.length + (health.findings.length > 0 ? " – " + health.findings[0].text : "")
             + "; Prüflauf: " + (can.scrub ? title("pruefung-timer", ["an"]) + " / " + title("pruefung-starten", []) : "nicht möglich")
             + "; Ruhezustand: " + hibernate.state + " – " + title("ruhezustand", ["an"])
             + "; Start: " + boot.timeout + " s, " + boot.snapshotEntries + " Snapshots, UEFI " + (boot.firmwareSetup ? "ja" : "nein")
             + " – " + title("bootmenue-wartezeit", ["10"]) + " / " + title("bootmenue-snapshots", ["8"]) + " / " + title("firmware-neustart", [])
    }

    // Selbsttest: die Update-Ampel in einer Zeile
    function selfTestAmpel() {
        return (ampel.level ?? "") + "; " + (ampel.summary ?? "") + " | " + (ampel.details ?? []).join(" | ") + (ampel.note ? "; Hinweis: " + ampel.note : "")
    }

    // Für den Selbsttest: der Reiter Snapshots in einer Zeile – Liste und Rückfragen.
    // Selbsttest: „Was ist neu“ in einer Zeile
    function selfTestNews() {
        const h = newsHistory.length > 0 ? newsHistory[0] : null
        return "ungelesen " + newsFresh.map(e => e.version).join(",")
             + "; das Update bringt " + newsUpcoming.map(e => e.version + " (" + e.points.length + " Punkte)").join(",")
             + "; Arch Linux: " + newsArch.map(a => a.title + " <" + a.link + ">").join(",")
             + "; Verlauf: " + newsHistory.length + (h ? " (" + (h.full ? "Update" : "Vorgang") + ", " + h.upgraded + " aktualisiert, " + h.notable.length + " genannt)" : "")
             + (news.note ? "; Hinweis: " + news.note : "")
    }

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

    // Selbsttest: der Geräte-Check in einer Zeile – Reihen, USB-Geräte und Rückfragen
    function selfTestDevices() {
        const s = JSON.parse(devices.stateJson.length > 0 ? devices.stateJson : "{}")
        const title = (kind, u) => {
            const plan = JSON.parse(devices.planFor(kind, u.id, u.path))
            return plan.ok ? plan.title : plan.error
        }
        return (s.checks ?? []).map(c => c.name + " " + c.level).join(", ")
             + "; USB: " + (s.usb ?? []).map(u => u.name + " " + u.level + " (" + u.odd + "/" + u.drops + ", Verlauf " + u.history.length + ")").join(", ")
             + ((s.usb ?? []).length > 0 ? "; " + title("verbinden", s.usb[0]) + " / " + title("wach", s.usb[0]) : "")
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
               + ", letztes Update: " + (updates.lastUpgradeText.length > 0 ? updates.lastUpgradeText : "unbekannt")
    }

    // Vom Hauptfenster gerufen, wenn es wieder nach vorn kommt.
    // Das Einlesen kostet hier etwas: Main.qml liest beim Wiederkommen nur neu ein, wenn der
    // Stand älter als eine halbe Minute ist.
    readonly property bool costlyRefresh: true

    function refreshFromSystem() {
        backend.load()
        loadDevices()
    }

    title: "System"
    Component.onCompleted: backend.load()

    actions: [
        Kirigami.Action {
            text: "Neu einlesen"
            icon.name: "view-refresh"
            enabled: !page.backend.busy
            onTriggered: page.refreshFromSystem()
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        // Ohne das Werkzeug zeigt die Seite nur an. (Dass jeder Knopf erst zeigt, was geschieht, und nach dem Passwort
        // fragt, sagt die Rückfrage selbst – seit 0.42 steht der Satz nicht mehr über jedem Reiter.)
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.loaded && !page.can.change
            type: Kirigami.MessageType.Information
            text: "Zum Ändern fehlt das Werkzeug von MikOS Cockpit (mikos-cockpit neu installieren) – die Seite zeigt nur an."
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
            // drei Ausgänge: geklappt, nur teilweise (ein Teil eines Updates ist gescheitert), gescheitert
            type: !page.backend.resultOk ? Kirigami.MessageType.Error
                  : (page.backend.resultPartial ? Kirigami.MessageType.Warning : Kirigami.MessageType.Positive)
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
            id: grid

            // die Seite, für die Teile (System*.qml) – unter anderem Namen, weil sie dort `page` heißt
            readonly property var owner: page

            Layout.fillWidth: true
            visible: page.loaded
            // Sehr breites Fenster (Ultrawide): zwei Spalten, damit Text und Knopf einer Zeile beieinander bleiben. Nur auf
            // Reitern mit mehreren Abschnitten – ein einzelner nimmt die ganze Breite.
            // (Zustand und Kernel & Start teilen sich selbst auf.)
            columns: page.wide && ["hardware", "snapshots"].includes(page.part) ? 2 : 1
            rowSpacing: Kirigami.Units.largeSpacing
            columnSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: true

            // --- Zustand (seit 0.41) --------------------------------------------------------------
            SystemHealth {
                page: grid.owner
            }

            // --- Updates ---------------------------------------------------------------
            SystemUpdates {
                page: grid.owner
            }

            // --- Kernel -------------------------------------------------------------------------
            SystemKernel {
                page: grid.owner
            }

            // --- Geräte-Check (seit 0.49) -------------------------------------------------------
            SystemDevices {
                page: grid.owner
            }

            // --- Grafik und Treiber -------------------------------------------------------------
            SystemDrivers {
                page: grid.owner
            }

            // --- Energie und Akku (seit 0.27) ---------------------------------------------------
            SystemPower {
                page: grid.owner
            }

            // --- Ruhezustand (seit 0.41, beim Reiter Geräte – nach Treibern und Energie) --------------
            SystemSleep {
                page: grid.owner
            }

            // --- Paketquellen -------------------------------------------------------------------
            SystemSources {
                page: grid.owner
            }

            // --- Snapshots (seit 0.30) ------------------------------------------------------------
            Kirigami.InlineMessage {
                Layout.fillWidth: true
                Layout.columnSpan: grid.columns
                // auf jedem Teil der Seite: In einer solchen Sitzung ändert MikOS Cockpit nichts am System
                visible: page.snaps.booted > 0
                type: Kirigami.MessageType.Warning
                text: "Das System läuft gerade aus Snapshot " + page.snaps.booted + " (über das Bootmenü gestartet). "
                      + "Was jetzt am System geändert wird, liegt nur im Arbeitsspeicher und ist nach dem Neustart weg – "
                      + "MikOS Cockpit ändert deshalb gerade nichts (kein Update, keine Pakete, keine Einstellungen des Systems). "
                      + "Soll es bei diesem Stand bleiben, unter „Snapshots“ „Wiederherstellen“ wählen – sonst neu starten und im "
                      + "Bootmenü den normalen Eintrag nehmen."
            }
            SystemSnapshots {
                page: grid.owner
            }
            SystemSnapshotNew {
                page: grid.owner
            }
            SystemSnapshotRestore {
                page: grid.owner
            }

            // --- Aufräumen ----------------------------------------------------------------------
            SystemCleanup {
                page: grid.owner
            }

            // --- Umzug (seit 0.50) --------------------------------------------------------------
            SystemMove {
                id: movePart

                page: grid.owner
                onRestored: page.softwareChanged()
            }
        }
    }

    // Ein Text zum Lesen: der Unterschied zwischen einer Einstellungsdatei und ihrer abgelegten Fassung, das Protokoll
    // eines Dienstes (reiner Text aus Dateien unter /etc bzw. aus dem Journal)
    Kirigami.Dialog {
        id: textDialog

        title: page.textTitle
        preferredWidth: Math.min(page.width - Kirigami.Units.gridUnit * 4, Kirigami.Units.gridUnit * 52)
        maximumHeight: page.height - Kirigami.Units.gridUnit * 4
        padding: Kirigami.Units.largeSpacing
        standardButtons: Kirigami.Dialog.Close

        // Der Dialog blättert selbst; lange Zeilen brechen um, damit nichts seitlich abgeschnitten wird.
        ColumnLayout {
            spacing: Kirigami.Units.largeSpacing

            QQC2.Label {
                Layout.fillWidth: true
                visible: page.textHint.length > 0
                wrapMode: Text.WordWrap
                color: Kirigami.Theme.disabledTextColor
                text: page.textHint
            }
            QQC2.Label {
                Layout.fillWidth: true
                textFormat: Text.PlainText
                wrapMode: Text.WrapAnywhere
                font.family: "monospace"
                text: page.textBody
                Accessible.name: page.textTitle
            }
        }
    }

    // Firmware: eigene Rückfrage – kein Snapshot (Firmware liegt nicht im Dateisystem), die Rechte prüft fwupd selbst
    Kirigami.PromptDialog {
        id: firmwareDialog

        title: page.firmware.length === 1 ? "Firmware-Update einspielen?" : page.firmware.length + " Firmware-Updates einspielen?"
        subtitle: page.firmware.map(f => "• " + f.name + ": " + (f.from.length > 0 ? f.from : "?") + " → " + f.to).join("\n")
                  + "\n\nNotebook ans Netzteil anschließen. Den Rechner währenddessen und beim folgenden Neustart nicht ausschalten – "
                  + "ein unterbrochenes Firmware-Update kann ein Gerät unbrauchbar machen. Viele Updates werden erst beim "
                  + "Neustart geschrieben; den Neustart machst du danach selbst. Einen Snapshot gibt es hierfür nicht: Firmware liegt "
                  + "nicht auf der Festplatte des Systems.\n\nDanach fragt das System nach dem Passwort eines Verwalters."
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: firmwareDialog.close()
            },
            Kirigami.Action {
                text: "Einspielen"
                icon.name: "dialog-ok-apply"
                onTriggered: {
                    firmwareDialog.close()
                    page.backend.updateFirmware()
                }
            }
        ]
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
