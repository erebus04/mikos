// Info: Name und Fassung der App, Lizenz, Verweise; dazu der Bericht für die Fehlersuche. Aufbau und Beschriftungen kommen von Kirigami
// (dieselbe Seite wie in anderen KDE-Programmen), die Angaben von hier.
import QtQuick
import org.kde.kirigami as Kirigami

Kirigami.AboutPage {
    id: page

    // Die Verbindung zur Programmlogik (app/src/backend.rs)
    required property var studio

    // Der Benutzer möchte den Bericht für die Fehlersuche in der Zwischenablage haben.
    signal copyRequested(string text)

    title: "Über MikOS Cockpit"
    actions: [
        Kirigami.Action {
            text: "Bericht kopieren"
            icon.name: "edit-copy"
            tooltip: "Fassung, Sitzung, erkannte Leisten und die Übersicht als Text in die Zwischenablage legen – zum Weitergeben, wenn etwas nicht stimmt"
            onTriggered: page.copyRequested(page.studio.diagnosis())
        }
    ]
    aboutData: ({
        displayName: "MikOS Cockpit",
        productName: "mikos-cockpit",
        componentName: "mikos-cockpit",
        programLogo: "preferences-desktop-theme-global",
        shortDescription: "Aussehen, Software und System von MikOS verwalten.",
        homepage: "https://github.com/erebus04/mikos",
        bugAddress: "https://github.com/erebus04/mikos/issues",
        version: page.studio.appVersion,
        otherText: "Tastenkürzel: Strg+1 bis Strg+8 wechseln die Reiter, Strg+Tab und Strg+Umschalt+Tab die Unterreiter. "
                   + "F5 liest die offene Seite neu ein, Strg+Q beendet.",
        authors: [
            { name: "erebus04 und Mitwirkende", task: "Teil von MikOS", emailAddress: "",
              webAddress: "https://github.com/erebus04", ocsUsername: "" }
        ],
        credits: [],
        translators: [],
        components: [
            { name: "cxx-qt (Verbindung von Rust und Qt)", version: "0.10" },
            { name: page.studio.mikos ? "MikOS-Vorgaben, Fassung" : "MikOS-Vorgaben:",
              version: page.studio.mikos ? page.studio.defaultsVersion : "nicht vorhanden (kein MikOS-System)" }
        ],
        licenses: [
            {
                name: "GNU General Public License, Version 3 oder neuer",
                text: "MikOS Cockpit ist freie Software: Sie darf unter den Bedingungen der GNU General Public License, "
                      + "Version 3 oder (nach Wahl) jeder neueren Version, weitergegeben und verändert werden. Sie kommt ohne "
                      + "jede Gewährleistung.\n\nDer vollständige Text und die Lizenzen der eingebauten Rust-Bausteine liegen "
                      + "auf diesem Rechner unter /usr/share/licenses/mikos-cockpit. Was in MikOS von wem stammt, "
                      + "steht unter https://github.com/erebus04/mikos/blob/main/docs/LIZENZEN.md.",
                spdx: "GPL-3.0-or-later"
            }
        ],
        copyrightStatement: "© 2026 erebus04 und Mitwirkende",
        desktopFileName: "org.mikos.cockpit"
    })
}
