// Hauptfenster: Seitenleiste links, Seiten rechts.
import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

Kirigami.ApplicationWindow {
    id: root

    // Die Verbindung zur Programmlogik in Rust (app/src/backend.rs)
    readonly property Studio studio: Studio {}

    title: "Desktop Studio"
    width: Kirigami.Units.gridUnit * 56
    height: Kirigami.Units.gridUnit * 38
    minimumWidth: Kirigami.Units.gridUnit * 34
    minimumHeight: Kirigami.Units.gridUnit * 24

    function openPage(component) {
        pageStack.clear()
        pageStack.push(component)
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
                text: "Wallpaper"
                icon.name: "preferences-desktop-wallpaper"
                checkable: true
                QQC2.ActionGroup.group: pageGroup
                onTriggered: root.openPage(wallpaperPage)
            },
            Kirigami.Action {
                text: "Layout"
                icon.name: "preferences-desktop-plasma"
                checkable: true
                QQC2.ActionGroup.group: pageGroup
                onTriggered: root.openPage(layoutPage)
            },
            Kirigami.Action {
                text: "Theme"
                icon.name: "preferences-desktop-theme-global"
                checkable: true
                QQC2.ActionGroup.group: pageGroup
                onTriggered: root.openPage(themePage)
            }
        ]
    }

    pageStack.initialPage: overviewPage

    Component {
        id: overviewPage
        OverviewPage { studio: root.studio }
    }
    Component {
        id: wallpaperPage
        PlaceholderPage {
            title: "Wallpaper"
            iconName: "preferences-desktop-wallpaper"
            text: "Die Wallpaper-Seite folgt"
            explanation: "Auswahl mit Vorschau, zugeschnitten auf breite Bildschirme – wie in der ersten Fassung der App."
        }
    }
    Component {
        id: layoutPage
        PlaceholderPage {
            title: "Layout"
            iconName: "preferences-desktop-plasma"
            text: "Die Layout-Seite folgt"
            explanation: "Leisten-Layouts auswählen und zum MikOS-Layout zurückkehren."
        }
    }
    Component {
        id: themePage
        PlaceholderPage {
            title: "Theme"
            iconName: "preferences-desktop-theme-global"
            text: "Die Theme-Seite folgt"
            explanation: "Komplette Themes als Karten mit Vorschau, dazu sichern, exportieren und importieren."
        }
    }

    // Selbsttest (desktop-studio --selftest): jede Seite einmal öffnen, dann beenden. Lässt sich eine
    // Seite nicht laden, meldet QML das als Fehler und der Paketbau bemerkt es. Ist ein Ordner für
    // Bildschirmfotos genannt, wird jede Seite vor dem Weiterblättern festgehalten.
    Timer {
        id: selfTest

        property int step: 0
        property int waiting: 0
        readonly property var pages: [overviewPage, wallpaperPage, layoutPage, themePage]
        readonly property var names: ["uebersicht", "wallpaper", "layout", "theme"]

        function advance() {
            waiting = 0
            if (step < pages.length) {
                root.openPage(pages[step])
                step++
            } else {
                root.studio.report("Selbsttest: " + pages.length + " Seiten geöffnet")
                Qt.exit(0)
            }
        }

        interval: 500
        repeat: true
        running: root.studio.selfTest
        onTriggered: {
            if (waiting > 0) {
                // ein Bildschirmfoto steht noch aus; nach einigen Versuchen ohne weitermachen
                if (++waiting > 6) {
                    console.warn("Selbsttest: Bildschirmfoto kam nicht zustande")
                    advance()
                }
                return
            }
            if (step > 0 && root.studio.shotDir.length > 0) {
                waiting = 1
                const file = root.studio.shotDir + "/" + step + "-" + names[step - 1] + ".png"
                const ok = root.contentItem.grabToImage(function (result) {
                    if (!result.saveToFile(file)) {
                        console.warn("Selbsttest: " + file + " ließ sich nicht schreiben")
                    }
                    selfTest.advance()
                })
                if (!ok) {
                    advance()
                }
                return
            }
            advance()
        }
    }
}
