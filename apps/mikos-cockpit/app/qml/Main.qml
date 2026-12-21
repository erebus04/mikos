// Die App heißt seit 0.24 „MikOS Cockpit“ (sichtbarer Name und Symbol); Befehl, Paket und Ordner
// heißen weiter mikos-cockpit.
// Hauptfenster: Reiter oben (Start, Aussehen, System, Drucker, Vela, Info), darunter die Seite.
import QtQuick
import QtQuick.Window
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ApplicationWindow {
    id: root

    // Die Verbindung zur Programmlogik in Rust (app/src/backend.rs)
    readonly property Studio studio: Studio {}
    // nur ein Fenster: hört auf weitere Starts (app/src/instance.rs)
    readonly property Instance instance: Instance {
        onRequestsChanged: {
            if (root.visibility === Window.Minimized) {
                root.showNormal()
            }
            root.raise()
            root.requestActivate()
            if (request.length > 0) {
                root.openArgument(request)
            }
        }
    }

    // Tastenkürzel (seit 0.42): Strg+1 … Strg+9 die Reiter (seit 0.45.0 neun mit den Fundstücken und dem Installieren
    // im Live-System), Strg+Tab und Strg+Umschalt+Tab die Unterreiter, F5 neu einlesen, Strg+Q beenden. Im Selbsttest
    // nicht – dort bestimmt der Ablauf, was geschieht.
    Instantiator {
        model: 9

        delegate: Shortcut {
            required property int index

            sequence: "Ctrl+" + (index + 1)
            enabled: !root.studio.selfTest && index < root.mainTabs.length
            onActivated: root.show(root.mainTabs[index].id, "")
        }
    }
    Shortcut {
        sequences: ["Ctrl+Tab", "Ctrl+PgDown"]
        enabled: !root.studio.selfTest
        onActivated: root.nextSubTab(1)
    }
    Shortcut {
        sequences: ["Ctrl+Shift+Tab", "Ctrl+Backtab", "Ctrl+PgUp"]
        enabled: !root.studio.selfTest
        onActivated: root.nextSubTab(-1)
    }
    Shortcut {
        sequences: ["F5", StandardKey.Refresh]
        enabled: !root.studio.selfTest
        onActivated: root.refreshNow()
    }
    Shortcut {
        sequence: StandardKey.Quit
        enabled: !root.studio.selfTest
        onActivated: root.close()
    }

    // den nächsten (oder vorigen) Unterreiter des offenen Reiters zeigen
    function nextSubTab(step) {
        const tabs = subTabs[mainTab] ?? []
        if (tabs.length < 2) {
            return
        }
        const at = Math.max(0, tabs.findIndex(t => t.id === subTab))
        show(mainTab, tabs[(at + step + tabs.length) % tabs.length].id)
    }

    // „Neu einlesen“ der offenen Seite – wie ihr Knopf, sonst wie das Wiederkommen ins Fenster, aber ohne Wartezeit
    function refreshNow() {
        const page = pageStack.currentItem
        if (!page) {
            return
        }
        if (typeof page.refreshNow === "function") {
            page.refreshNow()
            return
        }
        const action = (page.actions ?? []).find(a => a.enabled && (a.icon.name === "view-refresh" || a.text === "Neu einlesen" || a.text === "Neu suchen"))
        if (action) {
            action.trigger()
            return
        }
        studio.refresh()
        readAt.delete(page)
        refreshPage(page)
    }

    // Eine Seite aus einem Aufruf öffnen („system/updates“). Vom Update-Hinweis gerufen: gleich nachsehen, was ansteht.
    function openArgument(text) {
        const want = text.split("/")
        if (!mainTabs.some(t => t.id === want[0])) {
            return
        }
        const subs = subTabs[want[0]] ?? []
        show(want[0], want.length > 1 && subs.some(t => t.id === want[1]) ? want[1] : "")
        if (want[0] === "system" && want[1] === "updates" && sys && !sys.backend.checking) {
            sys.backend.checkUpdates()
        }
    }

    title: "MikOS Cockpit"
    width: studio.selfTest && studio.selfTestWidth > 0 ? studio.selfTestWidth : Kirigami.Units.gridUnit * 56
    height: studio.selfTest && studio.selfTestHeight > 0 ? studio.selfTestHeight : Kirigami.Units.gridUnit * 38
    minimumWidth: Kirigami.Units.gridUnit * 34
    minimumHeight: Kirigami.Units.gridUnit * 24

    // Die Größe vom letzten Mal (nicht im Selbsttest – dort gilt die verlangte Größe). Unter
    // Wayland legt die Fensterverwaltung die Lage fest; gemerkt wird deshalb nur die Größe.
    Component.onCompleted: {
        // gleich feststellen, ob dies das Live-System ist (zwei Blicke ins Dateisystem; die Platten liest ein Thread)
        installer.load()
        // Im Live-System füllt das Fenster den Bildschirm: Auf einem kleinen (1280 × 800) lag der Knopf
        // „MikOS installieren“ sonst am unteren Rand (seit 0.38.3).
        if (installer.available && !installer.preview && !studio.selfTest) {
            root.visibility = Window.Maximized
        }
        sys = ensurePage(systemPage)
        show("start", "")
        // aufgenommene AppImages lesen (ohne Netz); bei den Quellen wird nur gefragt, wenn es
        // welche gibt und die letzte Abfrage älter als sechs Stunden ist
        appImages.refresh(false)
        if (studio.selfTest) {
            return
        }
        // „--seite system/updates“: gleich dort öffnen (so ruft der Update-Hinweis die App auf)
        const args = Qt.application.arguments
        const at = args.indexOf("--seite")
        if (at >= 0 && at + 1 < args.length) {
            openArgument(String(args[at + 1]))
        }
        // weitere Starts geben ihre Seite an dieses Fenster weiter (nur ein Fenster je Sitzung, seit 0.42)
        instance.listen()
        if (studio.savedWidth > 0 && studio.savedHeight > 0) {
            width = Math.max(minimumWidth, Math.min(studio.savedWidth, Screen.desktopAvailableWidth))
            height = Math.max(minimumHeight, Math.min(studio.savedHeight, Screen.desktopAvailableHeight))
        }
        if (studio.savedMaximized) {
            showMaximized()
        }
    }
    onClosing: {
        if (!studio.selfTest) {
            studio.saveWindow(width, height, visibility === Window.Maximized)
        }
    }

    // Jede Seite wird einmal angelegt und bleibt bestehen: Beim Wechsel gehen Auswahl und
    // Rollposition nicht verloren, und die Seite muss sich nicht neu aufbauen. Die Seiten hängen
    // an `pageHolder` – Kirigami löscht beim Leeren der Seitenreihe nur Seiten ohne Elternteil.
    readonly property var livePages: new Map()  // Komponente → Seite
    readonly property var readAt: new Map()     // Seite → Zeitpunkt des letzten Einlesens (ms)
    // Seiten, deren Einlesen etwas kostet (Werkzeuge mit Passwortabfrage, Suche im Netz), lesen
    // beim Wiederkommen nur neu ein, wenn ihr Stand älter ist als das hier.
    readonly property int staleAfter: 30000

    Item {
        id: pageHolder

        visible: false
    }

    function refreshPage(page) {
        if (!page || typeof page.refreshFromSystem !== "function") {
            return
        }
        const now = Date.now()
        if (page.costlyRefresh === true && now - (readAt.get(page) ?? 0) < staleAfter) {
            return
        }
        readAt.set(page, now)
        page.refreshFromSystem()
    }

    function openPage(component) {
        const fresh = !livePages.has(component)
        const page = ensurePage(component)
        if (!page) {
            return
        }
        if (pageStack.currentItem === page) {
            return
        }
        pageStack.clear()
        pageStack.push(page)
        // Auf einer anderen Seite kann sich inzwischen etwas geändert haben. Im Selbsttest nicht:
        // Dort bestimmt der Ablauf, was wann geschieht.
        if (!fresh && !studio.selfTest) {
            studio.refresh()
            refreshPage(page)
        }
    }

    // Text in die Zwischenablage legen (QML kann das nur über ein Textfeld).
    function copyText(text) {
        clipboardHelper.text = text
        clipboardHelper.selectAll()
        clipboardHelper.copy()
        clipboardHelper.text = ""
    }

    // Kommt das Fenster wieder nach vorn, kann sich inzwischen etwas geändert haben – in den
    // Systemeinstellungen oder im Terminal. Dann den Stand neu lesen; auch die offene Seite, wenn
    // sie das anbietet. Im Selbsttest nicht: Dort bestimmt der Ablauf, was wann geschieht.
    onActiveChanged: {
        if (!active || studio.selfTest) {
            return
        }
        studio.refresh()
        refreshPage(pageStack.currentItem)
    }

    // Ein Vorgang im Hintergrund ist mit einem Programmfehler abgebrochen: Die Seite, die auf ihn
    // wartet, bliebe sonst still stehen. Hier steht dann, was geschehen ist und was hilft.
    property string crashText: ""

    Timer {
        interval: 2000
        repeat: true
        running: !root.studio.selfTest
        onTriggered: {
            const why = root.studio.crash()
            if (why.length > 0) {
                root.crashText = why
            }
        }
    }

    footer: Kirigami.InlineMessage {
        visible: root.crashText.length > 0
        position: Kirigami.InlineMessage.Position.Footer
        type: Kirigami.MessageType.Error
        showCloseButton: true
        text: "Ein Vorgang im Hintergrund ist mit einem Programmfehler abgebrochen – die Anzeige kann unvollständig sein. "
              + "Bitte MikOS Cockpit neu starten und den Fehler melden: " + root.crashText
        onVisibleChanged: {
            if (!visible) {
                root.crashText = ""
            }
        }
    }

    TextEdit {
        id: clipboardHelper

        visible: false
    }

    // Kopf (Entwurf F): eine schlanke Zeile mit Namen, Hauptreitern, Zustand und Updates;
    // darunter die Zeile zur Seite – Unterreiter links, die Aktionen der Seite rechts. Die Seiten
    // haben keine eigene Titelzeile mehr.
    // MikOS Cockpit stellt Plasma ein. In einer anderen Sitzung (etwa Vela) sagt es das deutlich,
    // statt Knöpfe anzubieten, die dort nichts bewirken.
    readonly property var currentPage: pageStack.currentItem
    // Ränder links und rechts: Der Inhalt wächst mit dem Fenster. Eine feste Höchstbreite ließ ihn
    // bei großem Fenster als schmale Spalte in der Mitte stehen (Mike am Ultrawide, 14.12.2026).
    // Bis zur gewohnten Fensterbreite ein kleiner Rand, darüber wächst er auf sechs Prozent der Breite.
    readonly property real sideMargin: Math.max(Kirigami.Units.largeSpacing * 2, Math.round(width * 0.06))

    pageStack.globalToolBar.style: Kirigami.ApplicationHeaderStyle.None

    header: ColumnLayout {
        id: head

        // Zustand des Systems in einem Wort – aus der Systemseite
        readonly property bool sysLoaded: root.sys !== null && root.sys.loaded
        // Hinweise aus Stand und Zustand – dieselbe Liste wie auf der Startseite (mikos_cockpit_core::issues, seit 0.42)
        readonly property var issues: sysLoaded ? root.sys.issues : []
        readonly property int sysIssues: issues.length
        readonly property bool sysBad: issues.some(i => i.level === "bad")
        // Updates des Systems (-1: noch nicht geprüft) und der AppImages
        // ohne eigene Suche: der Stand des Update-Hinweises in der Taskleiste, wenn er noch gilt
        readonly property var noticed: root.sys !== null && root.sys.loaded && !root.sys.backend.checked ? root.sys.noticed : null
        readonly property int systemPending: root.sys !== null && root.sys.backend.checked ? root.sys.pending.length
                                           : noticed ? noticed.system + noticed.flatpak : -1
        readonly property int pendingCount: systemPending < 0 && root.appImages.updateCount === 0 ? -1
                                            : Math.max(systemPending, 0) + root.appImages.updateCount
        readonly property var tabs: root.subTabs[root.mainTab] ?? []
        readonly property var pageActions: root.currentPage && root.currentPage.actions ? root.currentPage.actions : []
        readonly property int queueLength: root.currentPage && root.currentPage.queue !== undefined ? root.currentPage.queue.length : 0

        spacing: 0

        Item {
            Layout.fillWidth: true
            implicitHeight: navRow.implicitHeight + Kirigami.Units.largeSpacing * 2

            RowLayout {
                id: navRow

                anchors.fill: parent
                anchors.leftMargin: root.sideMargin
                anchors.rightMargin: root.sideMargin
                spacing: Kirigami.Units.largeSpacing

                Kirigami.Icon {
                    Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                    Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                    source: "mikos-cockpit"
                    fallback: "mikos-logo"
                }
                QQC2.Label {
                    visible: root.width >= Kirigami.Units.gridUnit * 56
                    text: "MikOS Cockpit"
                    font.weight: Font.Bold
                }
                Row {
                    Layout.leftMargin: Kirigami.Units.smallSpacing
                    spacing: 2

                    Repeater {
                        model: root.mainTabs

                        delegate: NavPill {
                            required property var modelData

                            text: modelData.text
                            current: root.mainTab === modelData.id
                            onClicked: root.show(modelData.id, "")
                        }
                    }
                }
                Item {
                    Layout.fillWidth: true
                }
                QQC2.BusyIndicator {
                    Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                    Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                    running: root.sys !== null && root.sys.backend.busy
                    visible: running
                }
                // der Zustand in einem Wort; führt zum ersten Hinweis (seit 0.42), sonst zur Startseite
                PillButton {
                    visible: head.sysLoaded && root.width >= Kirigami.Units.gridUnit * 48
                    flat: true
                    icon.name: head.sysIssues === 0 ? "emblem-ok-symbolic" : "emblem-important-symbolic"
                    tint: head.sysIssues === 0 ? Kirigami.Theme.positiveTextColor
                        : head.sysBad ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.neutralTextColor
                    text: head.sysIssues === 0 ? "In Ordnung" : head.sysIssues === 1 ? "1 Hinweis" : head.sysIssues + " Hinweise"
                    tip: head.issues.slice(0, 5).map(i => "• " + i.text).join("\n") + (head.issues.length > 5 ? "\n…" : "")
                    onClicked: head.sysIssues > 0 ? root.show(head.issues[0].main, head.issues[0].sub) : root.show("start", "")
                }
                PillButton {
                    highlighted: head.pendingCount > 0
                    icon.name: "system-software-update"
                    text: head.pendingCount > 0 ? (head.pendingCount === 1 ? "1 Update" : head.pendingCount + " Updates")
                        : head.pendingCount === 0 ? "Aktuell" : "Updates"
                    display: root.width >= Kirigami.Units.gridUnit * 42 ? QQC2.AbstractButton.TextBesideIcon : QQC2.AbstractButton.IconOnly
                    // AppImages nur dann zuerst, wenn das System nichts hat
                    onClicked: head.systemPending <= 0 && root.appImages.updateCount > 0 ? root.show("software", "appimages")
                                                                                         : root.show("system", "updates")
                }
            }
        }
        Item {
            Layout.fillWidth: true
            visible: head.tabs.length > 0 || head.pageActions.length > 0
            implicitHeight: contextRow.implicitHeight + Kirigami.Units.smallSpacing * 2

            RowLayout {
                id: contextRow

                anchors.fill: parent
                anchors.leftMargin: root.sideMargin
                anchors.rightMargin: root.sideMargin
                spacing: Kirigami.Units.smallSpacing

                Repeater {
                    model: head.tabs

                    delegate: SubTab {
                        required property var modelData

                        text: modelData.text
                        current: root.subTab === modelData.id
                        onClicked: root.show(root.mainTab, modelData.id)
                    }
                }
                Item {
                    Layout.fillWidth: true
                }
                // Reiter Software: die Warteschlange, immer im Blick
                PillButton {
                    visible: head.queueLength > 0
                    highlighted: true
                    icon.name: "download"
                    text: head.queueLength + " vorgemerkt · Installieren"
                    onClicked: root.currentPage.reviewQueue()
                }
                // die Aktionen der Seite (Neu einlesen, Zurück …)
                Repeater {
                    model: head.pageActions

                    delegate: PillButton {
                        required property var modelData

                        visible: modelData.visible
                        enabled: modelData.enabled
                        flat: true
                        icon.name: modelData.icon.name
                        text: modelData.text
                        display: root.width >= Kirigami.Units.gridUnit * 50 ? QQC2.AbstractButton.TextBesideIcon : QQC2.AbstractButton.IconOnly
                        QQC2.ToolTip.visible: hovered && display === QQC2.AbstractButton.IconOnly
                        QQC2.ToolTip.text: modelData.text
                        onClicked: modelData.trigger()
                    }
                }
            }
        }
        Kirigami.InlineMessage {
            id: sessionNote

            Layout.fillWidth: true
            visible: !root.studio.plasma
            position: Kirigami.InlineMessage.Position.Header
            type: Kirigami.MessageType.Warning
            text: "Diese Sitzung ist nicht KDE Plasma – erkannt: " + root.studio.sessionName + ". MikOS Cockpit stellt Plasma ein: "
                  + "Was hier geändert wird, gilt für die Plasma-Sitzung; manches lässt sich nur dort anwenden."
        }
    }

    // --- Navigation: Reiter oben (seit 0.21, Entwurf D) ------------------------------------------
    // Hauptreiter; „Aussehen“ und „System“ haben Unterreiter.
    // Im Live-System des ISO kommt „Installieren“ dazu (seit 0.38) – sonst gibt es den Reiter nicht.
    readonly property Installer installer: Installer {}
    readonly property var mainTabs: (installer.available ? [{ id: "installieren", text: "Installieren" }] : []).concat([
        { id: "start", text: "Start" },
        { id: "aussehen", text: "Aussehen" },
        { id: "software", text: "Software" },
        { id: "fundstuecke", text: "Fundstücke" },
        { id: "system", text: "System" },
        { id: "drucker", text: "Drucker" },
        { id: "vela", text: "Vela" },
        { id: "info", text: "Info" }
    ])
    readonly property var subTabs: ({
        "aussehen": [
            { id: "desk", text: "Mein Desktop" },
            { id: "wallpaper", text: "Wallpaper" },
            { id: "layout", text: "Layout" },
            { id: "theme", text: "Theme" },
            { id: "profile", text: "Profile" }
        ],
        "software": [
            { id: "discover", text: "Entdecken" },
            { id: "installed", text: "Installiert" },
            { id: "appimages", text: "AppImages" }
        ],
        "system": [
            { id: "zustand", text: "Zustand" },
            { id: "kernel", text: "Kernel & Start" },
            { id: "hardware", text: "Hardware" },
            { id: "updates", text: "Updates" },
            { id: "sources", text: "Paketquellen" },
            { id: "snapshots", text: "Snapshots" },
            { id: "cleanup", text: "Aufräumen" }
        ]
    })
    property string mainTab: "start"
    // der zuletzt gewählte Unterreiter je Hauptreiter
    property var subChoice: ({ "aussehen": "desk", "software": "discover", "system": "kernel" })
    readonly property string subTab: subChoice[mainTab] ?? ""
    // Die Systemseite gibt es von Anfang an: Startseite und Kopfzeile zeigen ihren Stand.
    property var sys: null
    // AppImages (seit 0.28): eine Verbindung für das ganze Fenster – die Kopfzeile zählt ihre
    // Updates mit, die Seite Software › AppImages zeigt sie.
    readonly property AppImages appImages: AppImages {}

    // Gibt es ein Programm dieses Namens auch als Paket oder Flatpak? Nur, wenn die App-Daten des
    // Reiters Software schon gelesen sind – eigens dafür werden sie nicht geladen.
    function packagedAlternative(name) {
        const software = livePages.get(softwarePage)
        if (!software || !software.backend.ready || name.trim().length < 2) {
            return ""
        }
        const wanted = name.trim().toLowerCase()
        const hit = JSON.parse(software.backend.search(name, "alle", "")).find(a => (a.name ?? "").toLowerCase() === wanted)
        return hit ? "„" + hit.name + "“ gibt es auch im Reiter Software (Entdecken) – als Paket oder Flatpak, mit Updates über das System."
                   : ""
    }

    function ensurePage(component) {
        let page = livePages.get(component)
        if (!page) {
            page = component.createObject(pageHolder)
            if (!page) {
                console.error("Seite ließ sich nicht anlegen: " + component.errorString())
                return null
            }
            livePages.set(component, page)
            readAt.set(page, Date.now())
            // Inhalt mittig mit Höchstbreite (Seiten, die ihre Ränder selbst setzen, nennen `ownMargins`)
            if (page.ownMargins !== true) {
                page.leftPadding = Qt.binding(() => root.sideMargin)
                page.rightPadding = Qt.binding(() => root.sideMargin)
            }
        }
        return page
    }

    // Einen Reiter öffnen; ohne Unterreiter den zuletzt gewählten.
    function show(main, sub) {
        if (subTabs[main]) {
            const wanted = sub && subTabs[main].some(t => t.id === sub) ? sub : subChoice[main]
            const next = Object.assign({}, subChoice)
            next[main] = wanted
            subChoice = next
        }
        mainTab = main
        const chosen = subChoice[main] ?? ""
        switch (main) {
        case "aussehen":
            openPage({ "desk": overviewPage, "wallpaper": wallpaperPage, "layout": layoutPage,
                       "theme": themePage, "profile": profilePage }[chosen])
            break
        case "software": {
            if (chosen === "appimages") {
                openPage(appImagePage)
                break
            }
            const software = ensurePage(softwarePage)
            if (software) {
                software.part = chosen
            }
            openPage(softwarePage)
            break
        }
        case "system":
            if (sys) {
                sys.part = chosen
            }
            openPage(systemPage)
            break
        case "fundstuecke":
            openPage(findsPage)
            break
        case "drucker":
            openPage(printerPage)
            break
        case "installieren":
            openPage(installer.available ? installPage : startPage)
            break
        case "vela":
            openPage(velaPage)
            break
        case "info":
            openPage(infoPage)
            break
        default:
            openPage(startPage)
        }
    }

    // Von den Fundstücken (seit 0.45.0): eine Projektadresse unter Software › AppImages nachschlagen lassen – dort
    // geht es weiter wie nach dem Einfügen von Hand (Datei wählen, Prüfsumme, bestätigen). Leer: nur die Seite öffnen.
    function takeAppImage(address) {
        show("software", "appimages")
        const target = livePages.get(appImagePage)
        if (address.length > 0 && target && target.idle && !appImages.busy) {
            target.project = address
            target.lookUp(address, "")
        }
    }

    // Von der Übersicht aus zu einer Seite springen: "wallpaper", "layout", "theme" oder "profile".
    function go(name) {
        show("aussehen", name)
    }

    // Ein Hauptreiter: abgerundetes Feld; der gewählte liegt auf einer ruhigen Fläche.
    component NavPill: QQC2.AbstractButton {
        id: pill

        property bool current: false

        implicitWidth: pillLabel.implicitWidth + Kirigami.Units.largeSpacing * 2.6
        implicitHeight: pillLabel.implicitHeight + Kirigami.Units.smallSpacing * 3.2
        Accessible.name: text
        Accessible.role: Accessible.PageTab

        background: Rectangle {
            radius: height / 2
            color: pill.current ? Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.13)
                 : pill.hovered || pill.visualFocus ? Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.07)
                 : "transparent"
            border.width: pill.visualFocus ? 2 : 0
            border.color: Kirigami.Theme.focusColor
        }
        contentItem: QQC2.Label {
            id: pillLabel

            text: pill.text
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            font.weight: pill.current ? Font.DemiBold : Font.Medium
            opacity: pill.current || pill.hovered ? 1 : 0.72
        }
    }

    // Ein Unterreiter: kleines Feld; der gewählte in der Akzentfarbe auf getönter Fläche.
    component SubTab: QQC2.AbstractButton {
        id: tab

        property bool current: false

        implicitWidth: tabLabel.implicitWidth + Kirigami.Units.largeSpacing * 2
        implicitHeight: tabLabel.implicitHeight + Kirigami.Units.smallSpacing * 2.4
        Accessible.name: text
        Accessible.role: Accessible.PageTab

        background: Rectangle {
            radius: Kirigami.Units.cornerRadius
            color: tab.current ? Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.highlightColor, 0.18)
                 : tab.hovered || tab.visualFocus ? Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.07)
                 : "transparent"
            border.width: tab.visualFocus ? 2 : 0
            border.color: Kirigami.Theme.focusColor
        }
        contentItem: QQC2.Label {
            id: tabLabel

            text: tab.text
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            font.weight: tab.current ? Font.DemiBold : Font.Normal
            color: tab.current ? Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.highlightColor, Kirigami.Theme.textColor, 0.25) : Kirigami.Theme.textColor
            opacity: tab.current || tab.hovered ? 1 : 0.72
        }
    }

    Component {
        id: startPage
        StartPage {
            studio: root.studio
            sys: root.sys
            onGoRequested: (main, sub) => root.show(main, sub)
        }
    }
    Component {
        id: overviewPage
        OverviewPage {
            studio: root.studio
            onOpenRequested: name => root.go(name)
        }
    }
    Component {
        id: wallpaperPage
        WallpaperPage {}
    }
    Component {
        id: layoutPage
        LayoutPage {}
    }
    Component {
        id: themePage
        ThemePage {}
    }
    Component {
        id: profilePage
        ProfilePage {}
    }
    Component {
        id: softwarePage
        SoftwarePage {}
    }
    Component {
        id: appImagePage
        AppImagePage {
            backend: root.appImages
            alternative: root.packagedAlternative
        }
    }
    Component {
        id: systemPage
        SystemPage {
            appImageUpdates: root.appImages.updateCount
            onOpenAppImages: root.show("software", "appimages")
            onOpenPart: part => root.show("system", part)
        }
    }
    Component {
        id: findsPage
        FindsPage {
            appImages: root.appImages
            onTakeRequested: address => root.takeAppImage(address)
        }
    }
    Component {
        id: printerPage
        PrinterPage {}
    }
    Component {
        id: installPage
        InstallPage {
            installer: root.installer
        }
    }
    Component {
        id: velaPage
        VelaPage {}
    }

    Component {
        id: infoPage
        InfoPage {
            studio: root.studio
            onCopyRequested: text => {
                root.copyText(text)
                root.showPassiveNotification("Der Bericht liegt in der Zwischenablage.")
            }
        }
    }

    // Selbsttest (mikos-cockpit --selftest): in SelfTest.qml, geladen nur im Selbsttest
    readonly property var pageComponents: ({ startPage: startPage, overviewPage: overviewPage, wallpaperPage: wallpaperPage,
                                             layoutPage: layoutPage, themePage: themePage, profilePage: profilePage,
                                             softwarePage: softwarePage, appImagePage: appImagePage, systemPage: systemPage,
                                             printerPage: printerPage, installPage: installPage, velaPage: velaPage, infoPage: infoPage,
                                             findsPage: findsPage })
    Loader {
        active: root.studio.selfTest
        source: "SelfTest.qml"
        onLoaded: item.root = root
    }
}
