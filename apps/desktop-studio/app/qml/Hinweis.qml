// Update-Hinweis in der Taskleiste (mikos-cockpit --hinweis, seit 0.29). Ein Symbol erscheint nur,
// wenn Aktualisierungen anstehen; ein Klick öffnet MikOS Cockpit bei den Aktualisierungen. Gesucht
// wird einige Minuten nach der Anmeldung, danach alle sechs Stunden und kurz nachdem etwas
// installiert oder aktualisiert wurde. Der Hinweis installiert selbst nichts.
import QtQuick
import Qt.labs.platform as Platform

import io.github.erebus04.desktopstudio

QtObject {
    id: root

    readonly property Hinweis backend: Hinweis {
        onTotalChanged: {
            // nur melden, wenn es mehr geworden ist – nicht bei jeder Suche dieselbe Meldung
            if (total > root.told && root.tray.available && !selfTest) {
                root.tray.showMessage("Aktualisierungen für MikOS", summary + "\nAnsehen und einspielen: MikOS Cockpit.")
            }
            root.told = total
        }
    }
    // wie viele Aktualisierungen zuletzt gemeldet wurden
    property int told: 0
    // Stempel der installierten Software beim letzten Blick
    property string seen: ""

    readonly property Platform.SystemTrayIcon tray: Platform.SystemTrayIcon {
        visible: root.backend.total > 0
        icon.name: "mikos-cockpit"
        tooltip: "MikOS: " + root.backend.summary
        // Linksklick (und Doppelklick, Mittelklick): öffnen; Rechtsklick: das Menü
        onActivated: reason => {
            if (reason !== Platform.SystemTrayIcon.Context) {
                root.backend.open()
            }
        }
        menu: Platform.Menu {
            Platform.MenuItem {
                text: "Aktualisierungen ansehen"
                onTriggered: root.backend.open()
            }
            Platform.MenuItem {
                text: root.backend.busy ? "Suche läuft …" : "Jetzt nachsehen"
                enabled: !root.backend.busy
                onTriggered: root.backend.check()
            }
            Platform.MenuSeparator {}
            Platform.MenuItem {
                text: "Hinweis bis zur nächsten Anmeldung beenden"
                onTriggered: Qt.quit()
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
        }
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
