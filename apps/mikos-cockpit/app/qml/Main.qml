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

    // Tastenkürzel (seit 0.42): Strg+1 … Strg+8 die Reiter, Strg+Tab und Strg+Umschalt+Tab die Unterreiter,
    // F5 neu einlesen, Strg+Q beenden. Im Selbsttest nicht – dort bestimmt der Ablauf, was geschieht.
    Instantiator {
        model: 8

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

    // Selbsttest (mikos-cockpit --selftest): jede Seite einmal öffnen, dann beenden. Lässt sich eine
    // Seite nicht laden, meldet QML das als Fehler und der Paketbau bemerkt es. Ist ein Ordner für
    // Bildschirmfotos genannt (MIKOS_COCKPIT_SHOTS), wird jede Seite vor dem Weiterblättern
    // festgehalten, am Ende auch der Kopf mit den Reitern.
    Timer {
        id: selfTest

        property int step: 0
        property int waiting: 0      // > 0: ein Bildschirmfoto steht aus (zählt die Wartezeit)
        property int ticket: 0       // macht verspätete Antworten auf alte Fotos unwirksam
        property bool drawerDone: false
        property int applyState: 0   // Wallpaper im Selbsttest setzen: 0 offen, 1 läuft, 2 erledigt
        property int applyTicks: 0
        property int settle: 0       // Wartezeit vor einem Bildschirmfoto, bis Vorschaubilder geladen sind
        property int layoutState: 0  // Layout im Selbsttest: 0 offen, 1 Anwenden läuft, 2 Rückgängig läuft, 3 erledigt
        property int layoutTicks: 0
        property int themeState: 0   // Theme im Selbsttest: sichern, anwenden, exportieren, importieren, löschen
        property int themeTicks: 0
        property int accentState: 0 // Akzentfarbe im Selbsttest: 0 offen, 1 wird gesetzt, 2 erledigt
        property int accentTicks: 0
        property int appearanceState: 0 // Hell/Dunkel im Selbsttest: 0 offen, 1 wird umgestellt, 2 erledigt
        property int appearanceTicks: 0
        property bool reportDone: false
        property int wallpaperShot: 0 // 0 Anfang der Seite festhalten, 1 ans Ende geblättert, 2 erledigt
        property int overviewState: 0 // Übersicht im Selbsttest: 0 offen, 1 Vorgabe wird gesetzt, 2 Foto, 3 Liste aufklappen, 4 erledigt
        property int overviewTicks: 0
        property int undoState: 0    // 0 offen, 1 Rückgängig läuft, 3 Diashow läuft, 5/6 Anmeldebildschirm setzen/zurück, 4 oder 7 erledigt
        property int profileState: 0 // Profil: 0 offen, 1 sichern, 2 anwenden läuft, 3 Rückgängig läuft, 4 erledigt
        property int profileTicks: 0
        property int systemState: 0  // System: 0 Einlesen, 1 Updates, 2 Rückfrage, 3 Ändern, 4–6 Standard-Kernel, 8 Foto, 10 erledigt
        property int systemTicks: 0
        property int printerState: 0 // Drucker: 0 Einlesen, 1 Rückfrage, 2 Einrichten, 3 Testseite, 4 Foto, 6 erledigt
        property int printerTicks: 0
        property int velaState: 0 // Vela: 0 Einlesen, 1 Rückfrage, 2 Installieren, 3 Foto, 6 erledigt
        property int velaTicks: 0
        // „Installieren“ gibt es nur im Live-System; der Selbsttest des Paketbaus stellt eines nach
        readonly property bool withInstaller: root.installer.available
        readonly property var pages: [startPage, overviewPage, wallpaperPage, layoutPage, themePage, profilePage, softwarePage, systemPage, printerPage, velaPage, infoPage, appImagePage]
                                     .concat(withInstaller ? [installPage] : [])
        readonly property var names: ["start", "uebersicht", "wallpaper", "layout", "theme", "profile", "software", "system", "drucker", "vela", "info", "appimages"]
                                     .concat(withInstaller ? ["installieren"] : [])
        property int installState: 0 // Installieren: 0 Platten abwarten, 1 Foto der Angaben, 2 Lauf abwarten, 3 Foto, 6 erledigt
        property int installTicks: 0
        property int softwareState: 0 // Software: 0 Einlesen, 1 Foto der Startansicht, 2 App-Seite mit Warteschlange, 3 erledigt
        property int softwareTicks: 0
        // der Weg zu jeder Seite: Hauptreiter, Unterreiter
        readonly property var routes: [["start", ""], ["aussehen", "desk"], ["aussehen", "wallpaper"], ["aussehen", "layout"], ["aussehen", "theme"],
                                       ["aussehen", "profile"], ["software", "discover"], ["system", "kernel"], ["drucker", ""], ["vela", ""], ["info", ""],
                                       ["software", "appimages"]].concat(withInstaller ? [["installieren", ""]] : [])

        function advance() {
            waiting = 0
            settle = 0
            if (step < pages.length) {
                root.show(routes[step][0], routes[step][1])
                step++
            } else {
                // Seiten bleiben bestehen: Ein zweiter Besuch zeigt dieselbe Seite, nicht eine neue.
                const before = root.livePages.get(systemPage)
                root.show("system", "cleanup")
                root.studio.report("Selbsttest Seiten: " + (before && root.pageStack.currentItem === before && root.livePages.size === pages.length
                    ? "bleiben erhalten (" + root.livePages.size + ")" : "FEHLER – Seite wurde neu angelegt oder fehlt"))
                root.studio.report("Selbsttest: " + pages.length + " Seiten geöffnet")
                Qt.exit(0)
            }
        }

        function shoot(item, name, then) {
            if (root.studio.shotDir.length === 0 || !item) {
                then()
                return
            }
            const mine = ++ticket
            const file = root.studio.shotDir + "/" + name + ".png"
            waiting = 1
            const started = item.grabToImage(function (result) {
                if (mine !== selfTest.ticket) {
                    return
                }
                if (!result.saveToFile(file)) {
                    console.warn("Selbsttest: " + file + " ließ sich nicht schreiben")
                }
                selfTest.waiting = 0
                then()
            })
            if (!started) {
                waiting = 0
                then()
            }
        }

        function afterPage() {
            if (step === pages.length && !drawerDone) {
                drawerDone = true
                // der Kopf mit Unterreitern: dafür einen Reiter öffnen, der welche hat
                root.show("system", "hardware")
                shoot(root.header, "0-kopf", function () {
                    // außerhalb von Plasma auch den Hinweis über den Seiten festhalten
                    selfTest.advance()
                })
            } else {
                advance()
            }
        }

        interval: 500
        repeat: true
        running: root.studio.selfTest
        onTriggered: {
            if (waiting > 0) {
                // nach einigen Versuchen ohne Foto weitermachen
                if (++waiting > 6) {
                    console.warn("Selbsttest: Bildschirmfoto kam nicht zustande")
                    ticket++
                    afterPage()
                }
                return
            }
            if (step === 0) {
                advance()
                return
            }
            const current = root.pageStack.currentItem
            if (names[step - 1] === "uebersicht" && current && current.backend && overviewState < 4) {
                // Rückfragen öffnen, eine Einstellung auf die Vorgabe setzen, dann die Seite einmal
                // mit den Abweichungen und einmal mit der ganzen Liste festhalten
                if (overviewState === 0) {
                    current.selfTestDialogs()
                    if (root.studio.selfTestReset.length > 0) {
                        current.backend.applyDefault(root.studio.selfTestReset)
                        overviewState = 1
                        return
                    }
                    overviewState = 2
                }
                if (overviewState === 1) {
                    if (current.backend.busy && ++overviewTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Vorgabe: " + (current.backend.busy ? "nicht fertig geworden" : current.backend.message))
                    overviewState = 2
                    return
                }
                if (overviewState === 2) {
                    // dem Wallpaper in der Vorschau Zeit zum Laden lassen
                    if (root.studio.shotDir.length > 0 && ++settle < 5) {
                        return
                    }
                    overviewState = 3
                    shoot(root.pageStack, "1-uebersicht", function () { current.showAll = true })
                    return
                }
                // einen Takt später steht die aufgeklappte Liste; fürs Foto ans Ende der Seite
                if (current.flickable) {
                    current.flickable.contentY = Math.max(0, current.flickable.contentHeight - current.flickable.height)
                }
                overviewState = 4
                return
            }
            if (names[step - 1] === "wallpaper" && current && current.backend) {
                if (root.studio.selfTestApply.length > 0 && applyState === 0) {
                    current.selfTestApply(root.studio.selfTestApply)
                    applyState = 1
                    return
                }
                if (applyState === 1) {
                    if (current.backend.busy && ++applyTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Wallpaper: " + (current.backend.busy ? "nicht fertig geworden" : current.backend.message))
                    applyState = 2
                    // danach das Zusatzpaket „installieren“ (im Paketbau antwortet eine Attrappe)
                    if (root.studio.selfTestInstall) {
                        current.backend.installExtra()
                        applyState = 3
                        applyTicks = 0
                    }
                    return
                }
                if (applyState === 3) {
                    if (current.backend.busy && ++applyTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Zusatzpaket: " + (current.backend.busy ? "nicht fertig geworden" : current.backend.message))
                    applyState = 2
                    return
                }
                // nach dem Setzen: „Rückgängig“ holt den Hintergrund davor zurück
                if (applyState === 2 && root.studio.selfTestApply.length > 0 && undoState < 2) {
                    if (undoState === 0) {
                        current.backend.undo()
                        undoState = 1
                        applyTicks = 0
                        return
                    }
                    if (current.backend.busy && ++applyTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Wallpaper Rückgängig: " + (current.backend.busy ? "nicht fertig geworden" : current.backend.message))
                    undoState = 2
                    // danach eine Diashow aus dem Ordner des Testbilds (nur dieser Bildschirm und Sperrbildschirm)
                    const path = root.studio.selfTestApply
                    current.selfTestSlideshow(path.substring(0, path.lastIndexOf("/")))
                    undoState = 3
                    applyTicks = 0
                    return
                }
                if (undoState === 3) {
                    if (current.backend.busy && ++applyTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Diashow: " + (current.backend.busy ? "nicht fertig geworden" : current.backend.message))
                    undoState = 4
                    // Anmeldebildschirm: übernehmen und zurücksetzen, wenn das Werkzeug da ist
                    if (current.login.available === true) {
                        current.selfTestLogin(root.studio.selfTestApply)
                        undoState = 5
                        applyTicks = 0
                    }
                    return
                }
                if (undoState === 5 || undoState === 6) {
                    if (current.backend.busy && ++applyTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Anmeldebildschirm" + (undoState === 6 ? " zurück" : "") + ": "
                                       + (current.backend.busy ? "nicht fertig geworden" : current.backend.message))
                    if (undoState === 5) {
                        current.backend.resetLogin()
                        undoState = 6
                        applyTicks = 0
                        return
                    }
                    undoState = 7
                    return
                }
                if (root.studio.shotDir.length > 0 && ++settle < 5) {
                    return
                }
                // zwei Fotos: der Anfang der Seite und ihr Ende mit dem Angebot „Mehr Hintergründe“
                if (wallpaperShot === 0) {
                    wallpaperShot = 1
                    shoot(root.pageStack, "2-wallpaper", function () {
                        if (current.flickable) {
                            current.flickable.contentY = Math.max(0, current.flickable.contentHeight - current.flickable.height)
                        }
                    })
                    return
                }
                if (wallpaperShot === 1) {
                    wallpaperShot = 2
                    return
                }
            }
            if (names[step - 1] === "software" && current && current.backend && softwareState < 3) {
                if (softwareState === 0) {
                    // die App-Daten werden im Hintergrund gelesen
                    if (!current.backend.ready && ++softwareTicks < 120) {
                        return
                    }
                    root.studio.report("Selbsttest Software: " + current.selfTestSummary())
                    softwareState = 1
                    settle = 2
                    return
                }
                if (softwareState === 1) {
                    if (settle > 0) {
                        settle--
                        return
                    }
                    softwareState = 2
                    shoot(root.pageStack, step + "-software", function () {
                        // danach: eine App vormerken und öffnen
                        if (!current.selfTestOpen()) {
                            selfTest.softwareState = 3
                        }
                    })
                    return
                }
                softwareState = 3
                settle = 2
                return
            }
            if (names[step - 1] === "system" && current && current.backend && systemState < 10) {
                // einlesen abwarten, dann nach Updates suchen (im Paketbau antwortet eine Attrappe);
                // die möglichen Rückfragen melden; ein verwaistes Paket auswählen, die Rückfrage
                // festhalten und bestätigen (pkexec ist eine Attrappe); danach den Anfang der Seite
                // festhalten und ans Ende blättern
                if (systemState === 0) {
                    if ((current.backend.busy || !current.loaded) && ++systemTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest System: " + (current.loaded ? current.selfTestSummary() : "nicht fertig geworden"))
                    current.backend.checkUpdates()
                    systemState = 1
                    systemTicks = 0
                    return
                }
                if (systemState === 1) {
                    if (current.backend.checking && ++systemTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Updates: " + (current.backend.checking ? "nicht fertig geworden" : current.backend.updatesMessage))
                    root.studio.report("Selbsttest Neuigkeiten: " + current.selfTestNews())
                    root.studio.report("Selbsttest Ampel: " + current.selfTestAmpel())
                    root.studio.report("Selbsttest Nacharbeiten: " + current.selfTestFollowup())
                    root.studio.report("Selbsttest Zustand: " + current.selfTestHealth())
                    current.backend.markNewsSeen()
                    root.studio.report("Selbsttest Neuigkeiten gelesen: noch ungelesen " + current.newsFresh.length)
                    root.studio.report("Selbsttest Rückfragen: " + current.selfTestPlans())
                    root.studio.report("Selbsttest Snapshots: " + current.selfTestSnapshots())
                    systemState = current.selfTestAskOrphan() ? 2 : 4
                    settle = 0
                    return
                }
                if (systemState === 2) {
                    // die Rückfrage, wie sie erscheint
                    if (root.studio.shotDir.length > 0 && ++settle < 3) {
                        return
                    }
                    systemState = 3
                    root.studio.report("Selbsttest Rückfrage: " + current.selfTestConfirmText())
                    // der Dialog selbst (ein Bild des ganzen Fensters samt Dialog liefert grabToImage nicht)
                    shoot(current.confirmView ?? root.pageStack, step + "-system-rueckfrage", function () {
                        current.confirmAsked()
                        systemTicks = 0
                    })
                    return
                }
                if (systemState === 3) {
                    if ((current.backend.working || current.backend.busy) && ++systemTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Ändern: " + (current.backend.working ? "nicht fertig geworden"
                                       : (current.backend.resultOk ? "geklappt – " : "Fehler – ") + current.backend.resultText))
                    systemState = 4
                    settle = 0
                    return
                }
                if (systemState === 4) {
                    // das Bootmenü, dann einen anderen Kernel als Standard festlegen (pkexec ist eine Attrappe)
                    root.studio.report("Selbsttest Bootmenü: " + current.selfTestBoot())
                    systemState = current.selfTestAskStandard() ? 5 : 8
                    settle = 0
                    return
                }
                if (systemState === 5) {
                    if (root.studio.shotDir.length > 0 && ++settle < 3) {
                        return
                    }
                    systemState = 6
                    root.studio.report("Selbsttest Standard-Rückfrage: " + current.selfTestConfirmText())
                    shoot(current.confirmView ?? root.pageStack, step + "-system-standard", function () {
                        current.confirmAsked()
                        systemTicks = 0
                    })
                    return
                }
                if (systemState === 6) {
                    if ((current.backend.working || current.backend.busy) && ++systemTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Standard-Kernel: " + (current.backend.working ? "nicht fertig geworden"
                                       : (current.backend.resultOk ? "geklappt – " : "Fehler – ") + current.backend.resultText))
                    systemState = 8
                    settle = 0
                    return
                }
                if (root.studio.shotDir.length > 0 && ++settle < 3) {
                    return
                }
                if (systemState === 8) {
                    // danach der Reiter Snapshots (seit 0.30), dann zurück
                    systemState = 9
                    settle = 0
                    shoot(root.pageStack, step + "-system", function () {
                        current.part = "snapshots"
                    })
                    return
                }
                systemState = 10
                shoot(root.pageStack, step + "-system-snapshots", function () {
                    current.part = "kernel"
                    if (current.flickable) {
                        current.flickable.contentY = Math.max(0, current.flickable.contentHeight - current.flickable.height)
                    }
                })
                return
            }
            if (names[step - 1] === "drucker" && current && current.backend && printerState < 6) {
                // einlesen abwarten (die Attrappe von ippfind antwortet sofort), die möglichen
                // Rückfragen melden, einen Drucker ohne Treiber zum Einrichten vorschlagen, die
                // Rückfrage festhalten und bestätigen (pkexec ist eine Attrappe), eine Testseite
                // schicken; danach den Anfang der Seite festhalten und ans Ende blättern
                if (printerState === 0) {
                    if ((current.backend.busy || !current.loaded) && ++printerTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Drucker: " + (current.loaded ? current.selfTestSummary() : "nicht fertig geworden"))
                    root.studio.report("Selbsttest Drucker-Rückfragen: " + current.selfTestPlans())
                    printerState = current.selfTestAskSetup() ? 1 : current.selfTestTestPage() ? 3 : 4
                    printerTicks = 0
                    settle = 0
                    return
                }
                if (printerState === 1) {
                    if (root.studio.shotDir.length > 0 && ++settle < 3) {
                        return
                    }
                    printerState = 2
                    root.studio.report("Selbsttest Drucker-Rückfrage: " + current.selfTestConfirmText())
                    shoot(current.confirmView ?? root.pageStack, step + "-drucker-rueckfrage", function () {
                        current.confirmAsked()
                        printerTicks = 0
                    })
                    return
                }
                if (printerState === 2) {
                    if ((current.backend.working || current.backend.busy) && ++printerTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Drucker einrichten: " + (current.backend.working ? "nicht fertig geworden"
                                       : (current.backend.resultOk ? "geklappt – " : "Fehler – ") + current.backend.resultText))
                    printerState = current.selfTestTestPage() ? 3 : 4
                    printerTicks = 0
                    return
                }
                if (printerState === 3) {
                    if (current.backend.working && ++printerTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Testseite: " + (current.backend.working ? "nicht fertig geworden"
                                       : (current.backend.resultOk ? "geklappt – " : "Fehler – ") + current.backend.resultText))
                    printerState = 4
                    settle = 0
                    return
                }
                if (root.studio.shotDir.length > 0 && ++settle < 3) {
                    return
                }
                printerState = 6
                shoot(root.pageStack, step + "-drucker", function () {
                    if (current.flickable) {
                        current.flickable.contentY = Math.max(0, current.flickable.contentHeight - current.flickable.height)
                    }
                })
                return
            }
            if (names[step - 1] === "vela" && current && current.backend && velaState < 6) {
                // einlesen abwarten, die Rückfragen melden, die zum Installieren (bzw. Entfernen)
                // öffnen, festhalten und bestätigen (pkexec ist eine Attrappe), dann die Seite festhalten
                if (velaState === 0) {
                    if ((current.backend.busy || !current.loaded) && ++velaTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Vela: " + (current.loaded ? current.selfTestSummary() : "nicht fertig geworden"))
                    root.studio.report("Selbsttest Vela-Rückfragen: " + current.selfTestPlans())
                    velaState = current.selfTestAskInstall() ? 1 : 3
                    velaTicks = 0
                    settle = 0
                    return
                }
                if (velaState === 1) {
                    if (root.studio.shotDir.length > 0 && ++settle < 3) {
                        return
                    }
                    velaState = 2
                    root.studio.report("Selbsttest Vela-Rückfrage: " + current.selfTestConfirmText())
                    shoot(current.confirmView ?? root.pageStack, step + "-vela-rueckfrage", function () {
                        current.confirmAsked()
                        velaTicks = 0
                    })
                    return
                }
                if (velaState === 2) {
                    if ((current.backend.working || current.backend.busy) && ++velaTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Vela ändern: " + (current.backend.working ? "nicht fertig geworden"
                                       : (current.backend.resultOk ? "geklappt – " : "Fehler – ") + current.backend.resultText))
                    velaState = 3
                    settle = 0
                    return
                }
                if (root.studio.shotDir.length > 0 && ++settle < 3) {
                    return
                }
                velaState = 6
                shoot(root.pageStack, step + "-vela", function () {
                    if (current.flickable) {
                        current.flickable.contentY = Math.max(0, current.flickable.contentHeight - current.flickable.height)
                    }
                })
                return
            }
            if (names[step - 1] === "installieren" && current && current.installer && installState < 6) {
                // Platten abwarten, melden; die Angaben ausfüllen und installieren (sudo und der Installer sind
                // Attrappen); abwarten und das Ergebnis melden
                if (installState === 0) {
                    if (current.installer.busy && ++installTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Installieren: " + current.selfTestSummary())
                    installState = 1
                    settle = 0
                    return
                }
                if (installState === 1) {
                    if (root.studio.shotDir.length > 0 && ++settle < 3) {
                        return
                    }
                    installState = 2
                    installTicks = 0
                    shoot(root.pageStack, step + "-installieren-angaben", function () {
                        if (!current.selfTestInstall()) {
                            root.studio.report("Selbsttest Installieren, Einwände: " + current.objections.map(o => o.field).join(" "))
                        }
                    })
                    return
                }
                if (installState === 2) {
                    if (!current.installer.finished && ++installTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest Installieren, Lauf: " + (!current.installer.finished ? "nicht fertig geworden"
                                       : (current.installer.ok ? "geklappt" : "Fehler") + " – " + current.installer.message
                                         + " | Schritt " + current.installer.step + " | letzte Zeile: " + current.installer.lastLine))
                    installState = 3
                    settle = 0
                    return
                }
                if (root.studio.shotDir.length > 0 && ++settle < 3) {
                    return
                }
                installState = 6
                shoot(root.pageStack, step + "-installieren", function () {})
                return
            }
            if (names[step - 1] === "info" && current && !reportDone) {
                // den Bericht erzeugen und kopieren, wie es der Knopf der Seite tut
                reportDone = true
                const text = root.studio.diagnosis()
                current.copyRequested(text)
                root.studio.report("Selbsttest Bericht: " + text.split("\n").length + " Zeilen, beginnt mit „" + text.split("\n")[0] + "“")
            }
            if (names[step - 1] === "layout" && current && current.backend && root.studio.selfTestLayout.length > 0) {
                // anwenden, dann wieder zurücknehmen – jeweils abwarten und das Ergebnis melden
                if (layoutState === 0) {
                    current.selfTestApply(root.studio.selfTestLayout)
                    layoutState = 1
                    layoutTicks = 0
                    return
                }
                if (layoutState === 1 || layoutState === 2) {
                    if (current.backend.busy && ++layoutTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest " + (layoutState === 1 ? "Layout: " : "Rückgängig: ")
                                       + (current.backend.busy ? "nicht fertig geworden" : current.backend.message))
                    if (layoutState === 1 && !current.backend.busy) {
                        current.backend.restore()
                        layoutState = 2
                        layoutTicks = 0
                        return
                    }
                    layoutState = 3
                    return
                }
                // die jetzige Anordnung als eigenes Layout sichern und es anwenden
                if (layoutState === 3) {
                    current.selfTestDialogs()
                    current.backend.saveCurrent("Selbsttest-Layout")
                    root.studio.report("Selbsttest eigenes Layout sichern: " + current.backend.message)
                    current.selfTestApply("own:selbsttest-layout")
                    layoutState = 4
                    layoutTicks = 0
                    return
                }
                if (layoutState === 4) {
                    if (current.backend.busy && ++layoutTicks < 240) {
                        return
                    }
                    root.studio.report("Selbsttest eigenes Layout: " + (current.backend.busy ? "nicht fertig geworden" : current.backend.message))
                    layoutState = 5
                    return
                }
            }
            if (names[step - 1] === "profile" && current && current.backend && root.studio.selfTestProfile.length > 0 && profileState < 4) {
                // den jetzigen Desktop als Profil sichern, dann ein vorbereitetes Profil anwenden und
                // den Wechsel wieder zurücknehmen – jeweils abwarten und das Ergebnis melden
                const profiles = current.backend
                if (profileState === 0) {
                    current.selfTestDialogs()
                    profiles.saveCurrent("Selbsttest")
                    root.studio.report("Selbsttest Profil sichern: " + profiles.message)
                    profileState = 1
                    return
                }
                if (profileState === 1) {
                    profiles.apply(root.studio.selfTestProfile)
                    profileState = 2
                    profileTicks = 0
                    return
                }
                if (profiles.busy && ++profileTicks < 240) {
                    return
                }
                root.studio.report("Selbsttest Profil " + (profileState === 2 ? "anwenden: " : "Rückgängig: ")
                                   + (profiles.busy ? "nicht fertig geworden" : profiles.message))
                if (profileState === 2 && !profiles.busy) {
                    profiles.undo()
                    profileState = 3
                    profileTicks = 0
                    return
                }
                profileState = 4
                // fürs Bildschirmfoto: das vorbereitete Profil auswählen
                current.selectedId = root.studio.selfTestProfile
                return
            }
            if (names[step - 1] === "theme" && current && current.backend && root.studio.selfTestAccent.length > 0 && accentState < 2) {
                // eine Akzentfarbe setzen, wie es ein Klick auf ein Farbfeld tut
                if (accentState === 0) {
                    current.backend.applyAccent(root.studio.selfTestAccent)
                    accentState = 1
                    return
                }
                if (current.backend.busy && ++accentTicks < 240) {
                    return
                }
                root.studio.report("Selbsttest Akzentfarbe: " + (current.backend.busy ? "nicht fertig geworden" : current.backend.message))
                accentState = 2
                return
            }
            if (names[step - 1] === "theme" && current && current.backend && root.studio.selfTestAppearance.length > 0 && appearanceState < 2) {
                // auf die andere Darstellung umstellen, wie es ein Klick auf „Hell“ oder „Dunkel“ tut
                if (appearanceState === 0) {
                    current.backend.applyAppearance(root.studio.selfTestAppearance)
                    appearanceState = 1
                    return
                }
                if (current.backend.busy && ++appearanceTicks < 240) {
                    return
                }
                root.studio.report("Selbsttest Darstellung: " + (current.backend.busy ? "nicht fertig geworden" : current.backend.message))
                appearanceState = 2
                return
            }
            if (names[step - 1] === "theme" && current && current.backend && root.studio.selfTestTheme.length > 0 && themeState < 10) {
                // den jetzigen Stand sichern, anwenden, exportieren (nur Namen und samt Dateien), beides
                // wieder importieren und das Importierte löschen; dann Fehlendes nachinstallieren
                const themes = current.backend
                const file = themes.fileUrl(root.studio.selfTestTheme)
                const archive = themes.fileUrl(root.studio.selfTestTheme.replace(/\.json$/, "") + ".tar.gz")
                const done = ["", "sichern", "anwenden", "exportieren", "samt Dateien exportieren", "importieren", "löschen",
                              "samt Dateien importieren", "löschen", "Fehlendes installieren"]
                if (themes.busy && ++themeTicks < 240) {
                    return
                }
                if (themeState > 0) {
                    root.studio.report("Selbsttest Theme " + done[themeState] + ": " + (themes.busy ? "nicht fertig geworden" : themes.message))
                }
                switch (themeState) {
                case 0:
                    current.selfTestDialogs()
                    themes.saveCurrent("Selbsttest")
                    break
                case 1:
                    current.selectedId = themes.lastId
                    themes.apply(themes.lastId)
                    break
                case 2:
                    themes.exportTo(themes.lastId, file, false)
                    break
                case 3:
                    themes.exportTo(themes.lastId, archive, true)
                    break
                case 4:
                    themes.importFrom(file)
                    break
                case 5:
                    themes.remove(themes.lastId)
                    break
                case 6:
                    themes.importFrom(archive)
                    break
                case 7:
                    themes.remove(themes.lastId)
                    break
                case 8:
                    // ein Theme, dem etwas fehlt: die Pakete dazu ermitteln und „installieren“ (im Bau eine Attrappe)
                    if (root.studio.selfTestMissing.length > 0) {
                        root.studio.report("Selbsttest Theme fehlt: " + themes.missingJson(root.studio.selfTestMissing))
                        themes.installMissing(root.studio.selfTestMissing)
                        break
                    }
                    if (current.entries.length > 0) {
                        current.selectedId = current.entries[current.entries.length - 1].id
                    }
                    themeState = 10
                    return
                case 9:
                    // fürs Bildschirmfoto: einen Eintrag auswählen, damit seine Bestandteile zu sehen sind
                    if (current.entries.length > 0) {
                        current.selectedId = current.entries[current.entries.length - 1].id
                    }
                    break
                }
                themeState++
                themeTicks = 0
                return
            }
            shoot(root.pageStack, step + "-" + names[step - 1] + (names[step - 1] === "uebersicht" ? "-alle"
                  : names[step - 1] === "wallpaper" || names[step - 1] === "software" || names[step - 1] === "system" || names[step - 1] === "drucker" || names[step - 1] === "vela" ? "-ende" : ""), afterPage)
        }
    }
}
