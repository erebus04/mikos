// Update-Hinweis in der Taskleiste (mikos-cockpit --hinweis, seit 0.29). Das Symbol steht seit 0.32.3
// immer in der Taskleiste: zwei Pfeile, wenn alles aktuell ist, mit Punkt, wenn Updates
// anstehen – dazu eine Meldung, sobald es mehr werden. Ein Klick öffnet MikOS Cockpit bei den Updates. Gesucht
// wird einige Minuten nach der Anmeldung, danach alle sechs Stunden und kurz nachdem etwas
// installiert oder aktualisiert wurde. Der Hinweis installiert selbst nichts. Seit 0.42 meldet er auch einen schlechten
// Zustand (Platte warnt, Dateisystem zählt Fehler, Platz fast aus) – gelesen mit der ersten Suche und dann einmal am Tag.
import QtQuick
import Qt.labs.platform as Platform

import io.github.erebus04.mikoscockpit

QtObject {
    id: root

    readonly property Hinweis backend: Hinweis {
        onTotalChanged: {
            // nur melden, wenn es mehr geworden ist – nicht bei jeder Suche dieselbe Meldung
            if (total > root.told && root.tray.available && !selfTest) {
                root.tray.showMessage("Updates für MikOS", summary + "\nAnsehen und einspielen: MikOS Cockpit.")
            }
            root.told = total
        }
        onAlarmTextChanged: {
            // jeden Befund einmal melden, nicht bei jedem Lesen
            if (alarmText.length > 0 && alarmText !== root.toldAlarm && root.tray.available && !selfTest) {
                root.tray.showMessage(alarmLevel === "bad" ? "MikOS: Handeln nötig" : "MikOS: ein Hinweis zum Zustand",
                                      alarmText + "\nAnsehen: MikOS Cockpit › System › Zustand.")
            }
            root.toldAlarm = alarmText
        }
        onDockTold: (ok, text) => {
            if (root.tray.available && !selfTest) {
                root.tray.showMessage(ok ? "Dock-Automatik" : "Dock-Automatik: nicht ganz geklappt", text)
            }
        }
    }
    // --- Dock-Automatik (seit 0.51) ---
    // Beim An- und Abstecken ändern sich die Bildschirme oft mehrmals kurz nacheinander: erst entscheiden, wenn es ruhig ist
    readonly property Timer dockSettle: Timer {
        interval: 5000
        onTriggered: root.backend.checkDock()
    }
    readonly property Connections screenWatch: Connections {
        target: Qt.application

        function onScreensChanged() {
            root.dockSettle.restart()
        }
    }
    // gesperrt: nachsehen, bis entsperrt ist; sonst einmal in der Minute, falls ein Wechsel unbemerkt blieb
    readonly property Timer dockRegular: Timer {
        interval: root.backend.dockWaiting ? 5000 : 60 * 1000
        repeat: true
        running: !root.backend.selfTest
        onTriggered: root.backend.checkDock()
    }
    readonly property Timer dockFirst: Timer {
        interval: 8000
        running: !root.backend.selfTest
        onTriggered: root.backend.checkDock()
    }
    // der zuletzt gemeldete Befund des Zustands
    property string toldAlarm: ""
    readonly property bool alarm: backend.alarmText.length > 0
    // wie viele Updates zuletzt gemeldet wurden
    property int told: 0
    // Stempel der installierten Software beim letzten Blick
    property string seen: ""

    readonly property Platform.SystemTrayIcon tray: Platform.SystemTrayIcon {
        visible: true
        // Namen wie bei Plasma; MikOS zeichnet sie selbst (mikos-symbole), sonst kommen sie von Breeze
        icon.name: root.alarm ? "dialog-warning" : root.backend.total > 0 ? "update-high" : "update-none"
        tooltip: (root.backend.busy && !root.backend.checked ? "MikOS: Sucht nach Updates …"
                  : !root.backend.checked ? "MikOS: Sucht in wenigen Minuten nach Updates."
                  : root.backend.total > 0 ? "MikOS: " + root.backend.summary + " – Klick zum Ansehen"
                  : "MikOS: " + root.backend.summary)
                 + (root.alarm ? "\nZustand: " + root.backend.alarmText : "")
        // Linksklick (und Doppelklick, Mittelklick): öffnen; Rechtsklick: das Menü
        onActivated: reason => {
            if (reason !== Platform.SystemTrayIcon.Context) {
                // ein schlechter Zustand geht vor, solange keine Updates anstehen
                if (root.alarm && root.backend.total === 0) {
                    root.backend.openHealth()
                } else {
                    root.backend.open()
                }
            }
        }
        menu: Platform.Menu {
            Platform.MenuItem {
                text: "Updates ansehen"
                onTriggered: root.backend.open()
            }
            Platform.MenuItem {
                visible: root.alarm
                text: "Zustand ansehen"
                onTriggered: root.backend.openHealth()
            }
            Platform.MenuItem {
                text: root.backend.busy ? "Suche läuft …" : "Jetzt nachsehen"
                enabled: !root.backend.busy
                onTriggered: root.backend.check()
            }
            Platform.MenuItem {
                visible: root.backend.dockUndo
                enabled: !root.backend.dockBusy
                text: "Profilwechsel zurücknehmen"
                onTriggered: root.backend.undoDock()
            }
            Platform.MenuSeparator {}
            Platform.MenuItem {
                text: "Bis zur nächsten Anmeldung ausblenden"
                // Die Dock-Automatik läuft ohne Icon weiter
                onTriggered: {
                    if (root.backend.dockOn) {
                        root.tray.visible = false
                    } else {
                        Qt.quit()
                    }
                }
            }
        }
    }

    // erste Suche: nicht in den Start der Sitzung hinein
    readonly property Timer first: Timer {
        interval: root.backend.selfTest ? 500 : 3 * 60 * 1000
        running: true
        onTriggered: {
            if (root.backend.selfTest) {
                console.log("Selbsttest Hinweis: geladen; Taskleiste " + (root.tray.available ? "vorhanden" : "nicht vorhanden") + "; Stempel " + (root.backend.stamp().length > 0 ? "lesbar" : "leer"))
                Qt.quit()
                return
            }
            root.seen = root.backend.stamp()
            root.backend.check()
            root.backend.checkHealth()
        }
    }
    // der Zustand: einmal am Tag
    readonly property Timer daily: Timer {
        interval: 24 * 60 * 60 * 1000
        repeat: true
        running: !root.backend.selfTest
        onTriggered: root.backend.checkHealth()
    }
    readonly property Timer regular: Timer {
        interval: 6 * 60 * 60 * 1000
        repeat: true
        running: !root.backend.selfTest
        onTriggered: root.backend.check()
    }
    // Wurde etwas installiert oder aktualisiert? Dann stimmt die Zahl nicht mehr – neu suchen,
    // sobald es eine Minute ruhig war. (Ein Blick auf fünf Zeitstempel, kein Netz.)
    readonly property Timer watch: Timer {
        interval: 60 * 1000
        repeat: true
        running: !root.backend.selfTest && root.backend.checked
        onTriggered: {
            const now = root.backend.stamp()
            if (now !== root.seen) {
                root.seen = now
                root.changed = true
            } else if (root.changed) {
                root.changed = false
                root.backend.check()
            }
        }
    }
    property bool changed: false
}
