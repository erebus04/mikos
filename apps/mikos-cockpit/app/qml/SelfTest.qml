// Selbsttest (mikos-cockpit --selftest; seit 0.42 in einer eigenen Datei, Main.qml lädt ihn nur dann): jede Seite einmal öffnen, dann beenden. Lässt sich eine
// Seite nicht laden, meldet QML das als Fehler und der Paketbau bemerkt es. Ist ein Ordner für
// Bildschirmfotos genannt (MIKOS_COCKPIT_SHOTS), wird jede Seite vor dem Weiterblättern
// festgehalten, am Ende auch der Kopf mit den Reitern.
import QtCore
import QtQuick

Timer {
    id: selfTest

    // das Hauptfenster (Main.qml); setzt der Loader dort
    property var root: null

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
    property int findsState: 0 // Fundstücke: 0 Liste, 1 Releases abwarten, 2 Aufnehmen, 3 abwarten, 4 erledigt
    property int findsTicks: 0
    property int searchState: 0 // Suche (Strg+K): 0 offen, 1 gesprungen, 2 erledigt
    property int searchTicks: 0
    // Zum Schluss: Passt der Kopf in jede Breite? Jede Breite mit jeder dieser Seiten.
    readonly property var widths: [612, 720, 864, 1008, 1280, 2560]
    readonly property var wideRoutes: [["system", "hardware"], ["aussehen", "theme"], ["software", "discover"], ["fundstuecke", ""]]
    property int measureAt: -1
    property bool measured: false
    property var tooWide: []
    // Gemessen wird erst, wenn das Fenster nach der Änderung wirklich zweimal gezeichnet hat – vorher haben die Zeilen
    // ihre neue Breite noch nicht verteilt.
    property int frames: 0
    property int frameTicks: 0
    readonly property Connections drawn: Connections {
        target: selfTest.root

        function onFrameSwapped() {
            selfTest.frames++
        }
    }

    function measure() {
        if (measureAt >= 0 && frames < 2 && ++frameTicks < 40) {
            root.requestUpdate()
            return
        }
        if (measureAt >= 0) {
            const w = widths[Math.floor(measureAt / wideRoutes.length)]
            const over = root.headOverflow()
            if (over > 0) {
                tooWide = tooWide.concat([w + " (Fenster " + root.width + "), " + wideRoutes[measureAt % wideRoutes.length].join("/") + ": " + over + " zu breit (" + frames + " Bilder; " + root.headState() + ")"])
            }
        }
        measureAt++
        if (measureAt >= widths.length * wideRoutes.length) {
            measured = true
            interval = 500
            root.studio.report("Selbsttest Breiten: " + (tooWide.length === 0 ? "der Kopf passt bei " + widths.join(", ") : "FEHLER – " + tooWide.join("; ")))
            advance()
            return
        }
        interval = 60
        root.width = widths[Math.floor(measureAt / wideRoutes.length)]
        const route = wideRoutes[measureAt % wideRoutes.length]
        root.show(route[0], route[1])
        frames = 0
        frameTicks = 0
        root.requestUpdate()
    }
    // „Installieren“ gibt es nur im Live-System; der Selbsttest des Paketbaus stellt eines nach
    readonly property bool withInstaller: root.installer.available
    readonly property var pages: [root.pageComponents.startPage, root.pageComponents.overviewPage, root.pageComponents.wallpaperPage, root.pageComponents.layoutPage, root.pageComponents.themePage, root.pageComponents.profilePage, root.pageComponents.softwarePage, root.pageComponents.systemPage, root.pageComponents.printerPage, root.pageComponents.velaPage, root.pageComponents.infoPage, root.pageComponents.appImagePage, root.pageComponents.findsPage]
                                 .concat(withInstaller ? [root.pageComponents.installPage] : [])
    readonly property var names: ["start", "uebersicht", "wallpaper", "layout", "theme", "profile", "software", "system", "drucker", "vela", "info", "appimages", "fundstuecke"]
                                 .concat(withInstaller ? ["installieren"] : [])
    property int installState: 0 // Installieren: 0 Platten abwarten, 1 Foto der Angaben, 2 Lauf abwarten, 3 Foto, 6 erledigt
    property int installTicks: 0
    property int softwareState: 0 // Software: 0 Einlesen, 1 Foto der Startansicht, 2 App-Seite mit Warteschlange, 3 Flatpak-Datei, 4 angesehen, 5 installiert, 6 Windows-Programm angesehen, 7 erledigt
    property int softwareTicks: 0
    // der Weg zu jeder Seite: Hauptreiter, Unterreiter
    readonly property var routes: [["start", ""], ["aussehen", "desk"], ["aussehen", "wallpaper"], ["aussehen", "layout"], ["aussehen", "theme"],
                                   ["aussehen", "profile"], ["software", "discover"], ["system", "kernel"], ["drucker", ""], ["aussehen", "vela"], ["info", ""],
                                   ["software", "appimages"], ["fundstuecke", ""]].concat(withInstaller ? [["installieren", ""]] : [])

    function advance() {
        waiting = 0
        settle = 0
        if (step < pages.length) {
            root.show(routes[step][0], routes[step][1])
            step++
        } else if (!measured) {
            measure()
        } else {
            // Seiten bleiben bestehen: Ein zweiter Besuch zeigt dieselbe Seite, nicht eine neue.
            const before = root.livePages.get(root.pageComponents.systemPage)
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
    running: root !== null && root.studio.selfTest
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
        if (measureAt >= 0 && !measured) {
            measure()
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
        if (names[step - 1] === "software" && current && current.backend && softwareState < 7) {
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
            if (softwareState === 2) {
                softwareState = 3
                return
            }
            // eine Flatpak-Datei (mikos-cockpit --selftest DATEI): ansehen, die Rückfrage melden, installieren (pkexec ist
            // im Paketbau eine Attrappe)
            if (softwareState === 3) {
                const file = root.instance.startFile().substring(6)
                softwareState = file.length > 0 ? 4 : 7
                softwareTicks = 0
                if (file.length > 0) {
                    current.closeApp()
                    // wie von der Seite Software weitergegeben: Es geht unter Software › Aus Datei auf
                    current.fileGiven(file)
                }
                return
            }
            const filePage = root.livePages.get(root.pageComponents.appImagePage)
            if (softwareState === 4) {
                if ((root.software.inspecting || root.software.fileInfo.length === 0) && ++softwareTicks < 120) {
                    return
                }
                root.studio.report("Selbsttest Flatpak-Datei: " + (current === filePage ? filePage.selfTestFile() : "FEHLER – nicht unter Aus Datei"))
                filePage.runFlatpak("datei", [], JSON.parse(root.software.fileInfo).plan ?? ({}))
                softwareState = 5
                return
            }
            if (root.software.working && ++softwareTicks < 240) {
                return
            }
            if (softwareState === 5) {
                root.studio.report("Selbsttest Flatpak-Datei installieren: " + (root.software.resultOk ? "geklappt – " : "Fehler – ") + root.software.resultText)
                root.software.dismissResult()
                // ein Windows-Programm (seit 0.49): Was nimmt man stattdessen?
                filePage.look(root.instance.startFile().substring(6).replace(/flatpak\/[^\/]+$/, "windows/vlc-3.0.21-win64.exe"))
                softwareState = 6
                softwareTicks = 0
                return
            }
            if (filePage.foreign === null && ++softwareTicks < 120) {
                return
            }
            root.studio.report("Selbsttest Windows-Programm: " + filePage.selfTestForeign())
            root.software.dismissForeign()
            root.show("software", "discover")
            softwareState = 7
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
                    // Geräte-Check (seit 0.49): liest erst, wenn der Reiter aufgeht
                    current.part = "hardware"
                    systemTicks = 0
                })
                return
            }
            if (systemState === 9 && current.part === "hardware") {
                if ((current.devices.busy || current.devices.stateJson.length === 0) && ++systemTicks < 240) {
                    return
                }
                root.studio.report("Selbsttest Geräte: " + current.selfTestDevices())
                settle = 0
                shoot(root.pageStack, step + "-system-geraete", function () {
                    // Umzug (seit 0.50): die Datei hat der Paketbau vorher gesichert
                    current.part = "umzug"
                    systemTicks = 0
                    current.mover.look(String(StandardPaths.writableLocation(StandardPaths.HomeLocation)).replace("file://", "") + "/MikOS-Umzug-werkstatt.tar.gz")
                })
                return
            }
            if (systemState === 9 && current.part === "umzug") {
                if (current.mover.busy && ++systemTicks < 240) {
                    return
                }
                root.studio.report("Selbsttest Umzug: " + current.selfTestMove())
                settle = 0
                shoot(root.pageStack, step + "-system-umzug", function () {
                    current.mover.forget()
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
        if (names[step - 1] === "fundstuecke" && current && findsState < 4) {
            // was die Liste hergibt, dazu Suche und Kategorie wie mit der Hand; die Releases (eine Attrappe antwortet);
            // dann „Aufnehmen“, während Software › Aus Datei gerade liest – so, wie es beim zweiten Mal immer ist
            if (findsState === 0) {
                root.studio.report("Selbsttest Fundstücke: " + current.selfTestSummary())
                root.studio.report("Selbsttest Fundstücke-Suche: kalender → " + current.selfTestFilter("kalender", "")
                                   + " | 3D-Druck und CAD → " + current.selfTestFilter("", "3D-Druck und CAD"))
                findsState = 1
                settle = 0
                return
            }
            if (findsState === 1) {
                const dated = current.everything.filter(f => f.releaseDate.length > 0)
                if (dated.length === 0 && ++findsTicks < 40) {
                    return
                }
                root.studio.report("Selbsttest Fundstücke-Stand: " + dated.map(f => f.name + " " + f.release + " vom " + f.releaseDate + " " + f.fresh).join(", ")
                                   + "; neu: " + current.everything.filter(f => f.fresh === "neu").length)
                findsState = 2
                findsTicks = 0
                return
            }
            const target = root.livePages.get(root.pageComponents.appImagePage)
            if (findsState === 2) {
                root.appImages.refresh(true)
                root.takeAppImage("https://github.com/beispiel/projekt")
                findsState = 3
                return
            }
            if (target.found === null && ++findsTicks < 40) {
                return
            }
            root.studio.report("Selbsttest Aufnehmen: " + target.selfTestTaken())
            findsState = 4
            root.show("fundstuecke", "")
            return
        }
        if (names[step - 1] === "info" && searchState < 2) {
            // die Suche: tippen, den ersten Treffer wählen, zum Abschnitt springen
            if (searchState === 0) {
                root.studio.report("Selbsttest Suche: " + root.selfTestSearch("wartezeit"))
                searchState = 1
                return
            }
            if (root.selfTestJump() === "sucht" && ++searchTicks < 12) {
                return
            }
            root.studio.report("Selbsttest Suche, Sprung: " + root.selfTestJump())
            searchState = 2
            root.show("info", "")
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
                if ((current.installer.busy || current.installer.checking) && ++installTicks < 240) {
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
                                     + " | Schritt " + current.installer.step + " | letzte Zeile: " + current.installer.lastLine
                                     + " | Schlüssel: " + (current.installer.recoveryKey.length > 0
                                                           ? current.installer.recoveryKey + (current.installer.recoveryQr.startsWith("data:image/svg+xml;base64,") ? " mit QR-Code" : " ohne QR-Code")
                                                           : "keiner")))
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
                root.studio.report("Selbsttest Dock: " + current.selfTestDock())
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
