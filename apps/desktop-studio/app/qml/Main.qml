// Hauptfenster: Seitenleiste links, Seiten rechts.
import QtQuick
import QtQuick.Window
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

Kirigami.ApplicationWindow {
    id: root

    // Die Verbindung zur Programmlogik in Rust (app/src/backend.rs)
    readonly property Studio studio: Studio {}

    title: "Desktop Studio"
    width: studio.selfTest && studio.selfTestWidth > 0 ? studio.selfTestWidth : Kirigami.Units.gridUnit * 56
    height: studio.selfTest && studio.selfTestHeight > 0 ? studio.selfTestHeight : Kirigami.Units.gridUnit * 38
    minimumWidth: Kirigami.Units.gridUnit * 34
    minimumHeight: Kirigami.Units.gridUnit * 24

    // Die Größe vom letzten Mal (nicht im Selbsttest – dort gilt die verlangte Größe). Unter
    // Wayland legt die Fensterverwaltung die Lage fest; gemerkt wird deshalb nur die Größe.
    Component.onCompleted: {
        openPage(overviewPage)
        if (studio.selfTest) {
            return
        }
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
        let page = livePages.get(component)
        const fresh = !page
        if (fresh) {
            page = component.createObject(pageHolder)
            if (!page) {
                console.error("Seite ließ sich nicht anlegen: " + component.errorString())
                return
            }
            livePages.set(component, page)
            readAt.set(page, Date.now())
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
              + "Bitte Desktop Studio neu starten und den Fehler melden: " + root.crashText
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

    // Desktop Studio stellt Plasma ein. In einer anderen Sitzung (etwa Vela) sagt es das deutlich,
    // statt Knöpfe anzubieten, die dort nichts bewirken.
    header: Kirigami.InlineMessage {
        visible: !root.studio.plasma
        position: Kirigami.InlineMessage.Position.Header
        type: Kirigami.MessageType.Warning
        text: "Diese Sitzung ist nicht KDE Plasma – erkannt: " + root.studio.sessionName + ". Desktop Studio stellt Plasma ein: "
              + "Was hier geändert wird, gilt für die Plasma-Sitzung; manches lässt sich nur dort anwenden."
    }

    // Von der Übersicht aus zu einer Seite springen; die Seitenleiste zieht mit.
    function go(name) {
        const targets = {
            "wallpaper": [wallpaperAction, wallpaperPage],
            "layout": [layoutAction, layoutPage],
            "theme": [themeAction, themePage],
            "profile": [profileAction, profilePage]
        }
        const target = targets[name]
        if (target) {
            target[0].checked = true
            openPage(target[1])
        }
    }

    QQC2.ActionGroup { id: pageGroup }

    globalDrawer: Kirigami.GlobalDrawer {
        isMenu: false
        modal: false
        collapsible: true
        title: "Desktop Studio"
        titleIcon: "preferences-desktop-theme-global"

        actions: [
            Kirigami.Action {
                text: "Übersicht"
                icon.name: "view-list-details"
                checkable: true
                checked: true
                QQC2.ActionGroup.group: pageGroup
                onTriggered: root.openPage(overviewPage)
            },
            Kirigami.Action {
                id: wallpaperAction

                text: "Wallpaper"
                icon.name: "preferences-desktop-wallpaper"
                checkable: true
                QQC2.ActionGroup.group: pageGroup
                onTriggered: root.openPage(wallpaperPage)
            },
            Kirigami.Action {
                id: layoutAction

                text: "Layout"
                icon.name: "preferences-desktop-plasma"
                checkable: true
                QQC2.ActionGroup.group: pageGroup
                onTriggered: root.openPage(layoutPage)
            },
            Kirigami.Action {
                id: themeAction

                text: "Theme"
                icon.name: "preferences-desktop-theme-global"
                checkable: true
                QQC2.ActionGroup.group: pageGroup
                onTriggered: root.openPage(themePage)
            },
            Kirigami.Action {
                id: profileAction

                text: "Profile"
                icon.name: "preferences-desktop-activities"
                checkable: true
                QQC2.ActionGroup.group: pageGroup
                onTriggered: root.openPage(profilePage)
            },
            Kirigami.Action {
                separator: true
            },
            Kirigami.Action {
                id: systemAction

                text: "System"
                icon.name: "computer"
                checkable: true
                QQC2.ActionGroup.group: pageGroup
                onTriggered: root.openPage(systemPage)
            },
            Kirigami.Action {
                text: "Drucker"
                icon.name: "printer"
                checkable: true
                QQC2.ActionGroup.group: pageGroup
                onTriggered: root.openPage(printerPage)
            },
            Kirigami.Action {
                text: "Vela"
                icon.name: "preferences-desktop-display"
                checkable: true
                QQC2.ActionGroup.group: pageGroup
                onTriggered: root.openPage(velaPage)
            },
            Kirigami.Action {
                text: "Info"
                icon.name: "help-about"
                checkable: true
                QQC2.ActionGroup.group: pageGroup
                onTriggered: root.openPage(infoPage)
            }
        ]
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
        id: systemPage
        SystemPage {}
    }
    Component {
        id: printerPage
        PrinterPage {}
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

    // Selbsttest (desktop-studio --selftest): jede Seite einmal öffnen, dann beenden. Lässt sich eine
    // Seite nicht laden, meldet QML das als Fehler und der Paketbau bemerkt es. Ist ein Ordner für
    // Bildschirmfotos genannt (DESKTOP_STUDIO_SHOTS), wird jede Seite vor dem Weiterblättern
    // festgehalten, am Ende auch die Seitenleiste.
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
        readonly property var pages: [overviewPage, wallpaperPage, layoutPage, themePage, profilePage, systemPage, printerPage, velaPage, infoPage]
        readonly property var names: ["uebersicht", "wallpaper", "layout", "theme", "profile", "system", "drucker", "vela", "info"]

        function advance() {
            waiting = 0
            settle = 0
            if (step < pages.length) {
                root.openPage(pages[step])
                step++
            } else {
                // Seiten bleiben bestehen: Ein zweiter Besuch zeigt dieselbe Seite, nicht eine neue.
                const before = root.livePages.get(systemPage)
                root.openPage(systemPage)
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
                shoot(root.globalDrawer.contentItem, "0-seitenleiste", function () {
                    // außerhalb von Plasma auch den Hinweis über den Seiten festhalten
                    if (!root.studio.plasma && root.header) {
                        selfTest.shoot(root.header, "0-hinweis", selfTest.advance)
                    } else {
                        selfTest.advance()
                    }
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
                    root.studio.report("Selbsttest Rückfragen: " + current.selfTestPlans())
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
                systemState = 10
                shoot(root.pageStack, step + "-system", function () {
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
                  : names[step - 1] === "wallpaper" || names[step - 1] === "system" || names[step - 1] === "drucker" || names[step - 1] === "vela" ? "-ende" : ""), afterPage)
        }
    }
}
