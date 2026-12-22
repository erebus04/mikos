// Start: die Zentrale. Oben der Zustand des Rechners in vier Kacheln, darunter links der Desktop,
// wie er eingestellt ist, und rechts, was noch einzurichten wäre. Jede Kachel und jede Zeile führt
// zu der Seite, auf der sich die Sache ansehen oder ändern lässt. Die Zahlen stammen aus der
// Systemseite (sie liest im Hintergrund) und aus der Übersicht des Desktops.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    required property Studio studio
    // die Systemseite (SystemPage); null, solange sie nicht angelegt ist
    property var sys: null
    // nur für Adressen von Bilddateien
    readonly property Themes files: Themes {}
    readonly property var desk: JSON.parse(studio.deskJson)

    readonly property bool loaded: sys !== null && sys.loaded
    readonly property var kernels: loaded ? sys.kernels : ({ running: "", installed: [], reboot: false })
    readonly property var hardwareItems: loaded ? sys.hardware.items : []
    readonly property var hardwareMissing: loaded ? sys.hardwareMissing : []
    readonly property var cleanup: loaded ? sys.cleanup : ({ orphans: [], snapshots: null })
    readonly property var updates: loaded ? sys.updates : ({ lastUpgrade: 0, lastUpgradeText: "" })
    readonly property bool checked: sys !== null && sys.backend.checked
    readonly property int pending: checked ? sys.pending.length : -1
    // Ohne eigene Suche in diesem Fenster: der Stand des Update-Hinweises in der Taskleiste, wenn er noch gilt
    readonly property var noticed: !checked && loaded ? sys.noticed : null
    readonly property int pendingShown: pending >= 0 ? pending : noticed ? noticed.system + noticed.flatpak : -1
    readonly property string noticedTime: noticed ? new Date(noticed.when * 1000).toLocaleTimeString(Qt.locale("de_DE"), "HH:mm") : ""
    // Zustand (Platten, Dateisystem, Platz, Dienste) und Sicherung – kommen kurz nach dem Stand; null: noch nicht gelesen
    readonly property var health: sys !== null && sys.backend.healthJson.length > 0 ? sys.health : null
    // Hinweise, an einer Stelle gezählt (mikos_cockpit_core::issues, seit 0.42): dieselbe Liste wie oben im Fenster
    readonly property var systemIssues: loaded ? sys.issues.filter(i => i.area === "system") : []
    // das Live-System des ISO (seit 0.46.2): kein eingerichteter Rechner, also auch kein Urteil über ihn
    readonly property bool live: loaded && sys.info.live === true
    // die Stufe einer Kachel: 0 gut, 1 Hinweis, 2 neutral, 3 schlecht
    function levelOf(list) {
        return list.some(i => i.level === "bad") ? 3 : list.length > 0 ? 1 : 0
    }
    readonly property var firewall: loaded ? sys.firewall : ({ state: "", name: "", detail: "" })
    readonly property bool firmwareAvailable: loaded && sys.can.firmware === true
    readonly property bool firmwareChecked: sys !== null && sys.backend.firmwareChecked
    readonly property int firmwareCount: firmwareChecked ? sys.firmware.length : -1
    // > 0: das Ergebnis ist ein gemerktes (Zeitpunkt der Suche); 0: in diesem Fenster gesucht
    readonly property real firmwareWhen: firmwareChecked ? sys.backend.firmwareWhen : 0
    readonly property string firmwareSince: firmwareWhen > 0 ? "geprüft " + sys.ago(firmwareWhen) + " um "
                                                             + new Date(firmwareWhen * 1000).toLocaleTimeString(Qt.locale("de_DE"), "HH:mm") + " Uhr" : ""
    // Vorgaben, die MikOS mit einem Update geändert hat und auf denen dieser Desktop noch steht
    readonly property var changes: JSON.parse(studio.changesJson.length > 0 ? studio.changesJson : "[]")
    property string settingsError: ""
    readonly property var extraSources: loaded ? sys.sources.offers.filter(o => o.enabled) : []
    readonly property string userName: studio.userName()
    // eingerichtete Drucker (Namen); im Hintergrund gelesen, neu bei jedem Wiederkommen auf die Seite
    readonly property var printers: sys !== null && sys.backend.printersText.length > 0 ? sys.backend.printersText.split("\n") : []

    // Der Benutzer möchte zu einem Reiter: ("system", "hardware"), ("aussehen", "theme") …
    signal goRequested(string main, string sub)

    function greeting() {
        const hour = new Date().getHours()
        const hello = hour < 11 ? "Guten Morgen" : hour < 18 ? "Guten Tag" : "Guten Abend"
        // Vorname; ein kleingeschriebener Anmeldename („mike“) wird groß begonnen
        const first = userName.split(" ")[0]
        return first.length > 0 ? hello + ", " + first.charAt(0).toUpperCase() + first.slice(1) : hello
    }

    function refreshFromSystem() {
        studio.refresh()
        if (sys !== null) {
            sys.backend.loadPrinters()
        }
    }

    // „Neu einlesen“ (Knopf neben der Begrüßung, F5): auch den Stand des Systems
    function refreshNow() {
        refreshFromSystem()
        if (sys !== null && !sys.backend.busy) {
            sys.backend.load()
        }
    }

    Component.onCompleted: {
        if (sys !== null) {
            sys.backend.loadPrinters()
        }
    }
    onSysChanged: {
        if (sys !== null) {
            sys.backend.loadPrinters()
        }
    }

    title: "Start"


    // Eine Kachel: Bezeichnung, große Aussage, Zustand mit Punkt. Führt zu einer Seite.
    component Tile: Card {
        id: tile

        property string label
        property string value
        property string detail
        // 0 gut, 1 Hinweis, 2 neutral, 3 schlecht
        property int level: 0
        property string main
        property string sub
        property string iconName
        readonly property color tone: level === 0 ? Kirigami.Theme.positiveTextColor
                                    : level === 1 ? Kirigami.Theme.neutralTextColor
                                    : level === 3 ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.disabledTextColor

        Layout.fillWidth: true
        Layout.fillHeight: true
        // feste Wunschbreite: Die Breite der Karte hängt nicht von ihrem Inhalt ab (siehe SystemPage, Section)
        Layout.preferredWidth: Kirigami.Units.gridUnit * 10
        showClickFeedback: true
        Accessible.name: label + ": " + value + ". " + detail
        // ohne Reiter als Ziel (Firewall): die Kachel meldet sich selbst
        signal activated()
        onClicked: {
            if (tile.main.length > 0) {
                page.goRequested(tile.main, tile.sub)
            } else {
                tile.activated()
            }
        }

        contentItem: ColumnLayout {
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                QQC2.Label {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 0
                    elide: Text.ElideRight
                    color: Kirigami.Theme.disabledTextColor
                    text: tile.label
                }
                Rectangle {
                    implicitWidth: Kirigami.Units.iconSizes.medium
                    implicitHeight: implicitWidth
                    radius: Kirigami.Units.cornerRadius * 1.5
                    color: Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(Kirigami.Theme.textColor, 0.10))

                    Kirigami.Icon {
                        anchors.centerIn: parent
                        width: Kirigami.Units.iconSizes.small
                        height: width
                        source: tile.iconName
                        color: tile.tone
                        isMask: true
                    }
                }
            }
            Kirigami.Heading {
                Layout.fillWidth: true
                Layout.preferredWidth: 0
                level: 1
                elide: Text.ElideRight
                font.weight: Font.Bold
                text: tile.value
            }
            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Rectangle {
                    Layout.alignment: Qt.AlignTop
                    Layout.topMargin: Kirigami.Units.smallSpacing
                    implicitWidth: Kirigami.Units.smallSpacing * 2
                    implicitHeight: implicitWidth
                    radius: width / 2
                    color: tile.tone
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 0
                    wrapMode: Text.WordWrap
                    font: Kirigami.Theme.smallFont
                    color: tile.level === 2 ? Kirigami.Theme.disabledTextColor : tile.tone
                    text: tile.detail
                }
            }
            Item {
                Layout.fillHeight: true
            }
        }
    }

    // Eine Zeile der Einrichten-Liste: Zustand, Titel, Erläuterung, Knopf.
    component Step: RowLayout {
        id: step

        property string heading
        property string detail
        // 0 erledigt, 1 offen, 2 auf Wunsch
        property int level: 0
        property string button: "Öffnen"
        property string main
        property string sub

        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        Kirigami.Icon {
            Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
            Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
            source: step.level === 0 ? "emblem-ok-symbolic" : step.level === 1 ? "emblem-important-symbolic" : "list-add-symbolic"
            color: step.level === 0 ? Kirigami.Theme.positiveTextColor
                 : step.level === 1 ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.disabledTextColor
            isMask: true
        }
        ColumnLayout {
            Layout.fillWidth: true
            Layout.preferredWidth: 0
            spacing: 0

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                font.weight: Font.DemiBold
                text: step.heading
            }
            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                font: Kirigami.Theme.smallFont
                color: Kirigami.Theme.disabledTextColor
                text: step.detail
            }
        }
        PillButton {
            text: step.button
            Accessible.name: step.button + ": " + step.heading
            onClicked: page.goRequested(step.main, step.sub)
        }
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                Kirigami.Heading {
                    Layout.fillWidth: true
                    level: 1
                    wrapMode: Text.WordWrap
                    font.pointSize: Kirigami.Theme.defaultFont.pointSize * 2.2
                    font.weight: Font.Bold
                    text: page.greeting()
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    color: Kirigami.Theme.disabledTextColor
                    text: [page.studio.systemName, page.kernels.running.length > 0 ? "Kernel " + page.kernels.running : "",
                           "MikOS Cockpit " + page.studio.appVersion].filter(t => t.length > 0).join(" · ")
                }
            }
            // neben der Begrüßung statt in einer eigenen Zeile darüber (seit 0.42)
            PillButton {
                Layout.alignment: Qt.AlignVCenter
                flat: true
                icon.name: "view-refresh"
                text: "Neu einlesen"
                tip: "Den Stand des Systems und des Desktops neu lesen (F5)"
                enabled: page.sys !== null && !page.sys.backend.busy
                onClicked: page.refreshNow()
            }
        }

        // --- MikOS hat Vorgaben geändert: anbieten, nicht umstellen ----------------------------------
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.changes.length > 0
            type: Kirigami.MessageType.Information
            text: "MikOS hat mit einem Update " + (page.changes.length === 1 ? "eine Vorgabe" : page.changes.length + " Vorgaben") + " geändert; dein Desktop steht noch auf dem bisherigen Stand:\n"
                  + page.changes.map(c => "• " + c.label + ": " + c.oldName + " → " + c.newName + (c.installed ? "" : " (nicht installiert)")).join("\n")
                  + "\nÜbernehmen stellt nur diese Einstellungen um; der jetzige Stand bleibt unter den eigenen Themes als „Stand vor dem letzten Wechsel“."
            actions: [
                Kirigami.Action {
                    text: "Übernehmen"
                    icon.name: "dialog-ok-apply"
                    enabled: !page.files.busy
                    onTriggered: page.files.applyChanges()
                },
                Kirigami.Action {
                    text: "So lassen"
                    icon.name: "dialog-cancel"
                    enabled: !page.files.busy
                    onTriggered: page.studio.keepChanges()
                }
            ]
        }
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.files.message.length > 0
            type: page.files.messageOk ? Kirigami.MessageType.Positive : Kirigami.MessageType.Error
            text: page.files.message
            actions: [
                Kirigami.Action {
                    text: "Schließen"
                    onTriggered: page.files.dismissMessage()
                }
            ]
        }
        // Was ist neu (seit 0.36): nach einem Update, bis „Gelesen“ gedrückt ist – seit 0.42 eine Zeile, der Text im
        // Dialog. Auf einer frischen Installation (noch kein vollständiges Update im Protokoll von pacman) nichts: Dort
        // hat niemand etwas aktualisiert.
        Kirigami.InlineMessage {
            id: newsLine

            readonly property var fresh: page.loaded && page.updates.lastUpgrade > 0 ? page.sys.newsFresh : []

            Layout.fillWidth: true
            visible: fresh.length > 0
            type: Kirigami.MessageType.Positive
            icon.name: "mikos-cockpit"
            text: fresh.length === 1 ? "Neu in MikOS Cockpit " + fresh[0].version + " – " + fresh[0].title
                : "Neu in MikOS Cockpit " + fresh.map(e => e.version).join(", ")
            actions: [
                Kirigami.Action {
                    text: "Ansehen"
                    icon.name: "view-list-text"
                    onTriggered: newsDialog.open()
                },
                Kirigami.Action {
                    text: "Gelesen"
                    icon.name: "dialog-ok"
                    onTriggered: page.sys.backend.markNewsSeen()
                }
            ]
        }
        Kirigami.PromptDialog {
            id: newsDialog

            title: "Neu in MikOS Cockpit"
            subtitle: newsLine.fresh.map(e => e.version + " – " + e.title + "\n" + e.points.map(p => "•  " + p).join("\n")).join("\n\n")
            standardButtons: Kirigami.Dialog.NoButton
            customFooterActions: [
                Kirigami.Action {
                    text: "Verlauf"
                    icon.name: "view-history"
                    onTriggered: {
                        newsDialog.close()
                        page.goRequested("system", "updates")
                    }
                },
                Kirigami.Action {
                    text: "Gelesen"
                    icon.name: "dialog-ok"
                    onTriggered: {
                        newsDialog.close()
                        page.sys.backend.markNewsSeen()
                    }
                }
            ]
        }
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.settingsError.length > 0
            type: Kirigami.MessageType.Warning
            text: page.settingsError
            actions: [
                Kirigami.Action {
                    text: "Schließen"
                    onTriggered: page.settingsError = ""
                }
            ]
        }
        // nach dem Übernehmen den Stand neu lesen (die Meldung oben verschwindet dann)
        Connections {
            target: page.files

            function onBusyChanged() {
                if (!page.files.busy) {
                    page.studio.refresh()
                }
            }
        }

        // --- Zustand in acht Kacheln -----------------------------------------------------------
        GridLayout {
            Layout.fillWidth: true
            // acht Kacheln: vier nebeneinander, wo der Platz reicht – sonst zwei
            columns: page.width >= Kirigami.Units.gridUnit * 48 ? 4 : 2
            rowSpacing: Kirigami.Units.largeSpacing
            columnSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: true

            Tile {
                label: "Kernel & Hardware"
                iconName: "computer-symbolic"
                value: !page.loaded ? "Wird gelesen …" : page.live ? "Live-System" : page.systemIssues.length === 0 ? "In Ordnung"
                     : page.systemIssues.length === 1 ? "1 Hinweis" : page.systemIssues.length + " Hinweise"
                detail: !page.loaded ? "Kernel, Hardware, Bootmenü"
                      : page.live ? "richtet der Installer ein"
                      : page.systemIssues.length > 0 ? page.systemIssues[0].text
                      : page.kernels.installed.length + " Kernel · " + page.hardwareItems.length
                        + (page.hardwareItems.length === 1 ? " Gerätegruppe" : " Gerätegruppen") + " eingerichtet"
                level: !page.loaded || page.live ? 2 : page.levelOf(page.systemIssues)
                main: "system"
                sub: page.systemIssues.length > 0 ? page.systemIssues[0].sub : "kernel"
            }
            Tile {
                // Platten, die Auskunft gegeben haben; ohne Selbstauskunft (in einer VM) zählt eine Platte nicht als geprüft
                readonly property int checkedDisks: page.health === null ? 0 : page.health.disks.filter(d => d.level === "ok").length

                label: "Zustand"
                iconName: "emblem-ok-symbolic"
                value: page.health === null ? "…" : page.health.summary
                detail: page.health === null ? "Platten, Dateisystem, Platz, Dienste"
                      : page.health.findings.length > 0 ? page.health.findings[0].text
                      : page.health.live ? "gilt erst nach der Installation"
                      : page.health.notes.length > 0 ? page.health.notes[0]
                      : checkedDisks === 0 ? "Dateisystem und Dienste ohne Befund"
                      : (checkedDisks === 1 ? "1 Platte" : checkedDisks + " Platten") + ", Dateisystem und Dienste ohne Befund"
                level: page.health === null ? 2 : page.health.level === "ok" ? 0 : page.health.level === "warn" ? 1
                     : page.health.level === "bad" ? 3 : 2
                main: "system"
                sub: "zustand"
            }
            Tile {
                label: "Updates"
                iconName: "system-software-update-symbolic"
                value: page.pendingShown > 0 ? page.pendingShown + " bereit" : page.pendingShown === 0 ? "Aktuell"
                     : page.updates.lastUpgrade > 0 ? page.sys.ago(page.updates.lastUpgrade) : "Unbekannt"
                detail: page.pending >= 0
                      ? (page.updates.lastUpgradeText.length > 0 ? "zuletzt aktualisiert am " + page.updates.lastUpgradeText : "gerade geprüft")
                      : page.noticed ? "vom Update-Hinweis geprüft, " + page.sys.ago(page.noticed.when) + " um " + page.noticedTime + " Uhr"
                      : page.updates.lastUpgrade > 0 ? "zuletzt aktualisiert – jetzt prüfen" : "noch nicht geprüft"
                level: page.pendingShown > 0 ? 1 : page.pendingShown === 0 ? 0 : 2
                main: "system"
                sub: "updates"
            }
            Tile {
                label: "Firmware"
                iconName: "cpu-symbolic"
                value: !page.loaded ? "…" : !page.firmwareAvailable ? "Nicht verfügbar"
                     : page.firmwareCount > 0 ? page.firmwareCount + " bereit" : page.firmwareCount === 0 ? "Aktuell" : "Nicht geprüft"
                detail: !page.loaded ? "UEFI, SSD, Docks"
                      : !page.firmwareAvailable ? "fwupd ist nicht installiert"
                      : page.firmwareCount > 0 ? (page.firmwareSince.length > 0 ? page.firmwareSince : "vom Hersteller, über fwupd")
                      : page.firmwareCount === 0 ? (page.firmwareSince.length > 0 ? page.firmwareSince : "nichts vom Hersteller offen")
                      : "wird mit den Updates gesucht"
                level: page.firmwareCount > 0 ? 1 : page.firmwareCount === 0 ? 0 : 2
                main: "system"
                sub: "updates"
            }
            Tile {
                readonly property var snaps: page.cleanup.snapshots

                label: "Snapshots"
                iconName: "document-open-recent-symbolic"
                value: !page.loaded ? "…" : snaps && snaps.state === "ok" ? (snaps.count === 1 ? "1 vorhanden" : snaps.count + " vorhanden")
                     : snaps && snaps.state === "missing" ? "Nicht eingerichtet" : "Nicht lesbar"
                detail: !page.loaded ? "Sicherung vor Änderungen"
                      : snaps && snaps.state === "ok" ? (snaps.count > 0 ? "jüngster: " + snaps.newest : "noch keiner angelegt")
                      : snaps && snaps.state === "missing" ? "snapper ist nicht installiert" : "Stand ließ sich nicht lesen"
                level: !page.loaded || page.live ? 2 : snaps && snaps.state === "ok" && snaps.count > 0 ? 0 : 1
                main: "system"
                sub: "snapshots"
            }
            Tile {
                label: "Aufräumen"
                iconName: "edit-clear-all-symbolic"
                value: !page.loaded ? "…" : page.cleanup.orphans.length === 0 ? "Nichts zu tun"
                     : page.cleanup.orphans.length === 1 ? "1 Paket verwaist" : page.cleanup.orphans.length + " Pakete verwaist"
                detail: !page.loaded ? "Verwaiste Pakete, Zwischenspeicher"
                      : page.cleanup.orphans.length === 0 ? "keine verwaisten Pakete" : "lassen sich entfernen"
                level: !page.loaded || page.live ? 2 : page.cleanup.orphans.length === 0 ? 0 : 1
                main: "system"
                sub: "cleanup"
            }
            Tile {
                readonly property var backup: page.health === null ? null : page.health.backup

                label: "Sicherung"
                iconName: "document-save-symbolic"
                value: backup === null ? "…" : !backup.available ? "Nicht verfügbar"
                     : backup.level === "ok" ? "Aktuell" : backup.level === "warn" ? (backup.last > 0 ? "Überfällig" : "Noch nie gesichert")
                     : "Nicht eingerichtet"
                detail: backup === null ? "eigene Daten auf einen anderen Datenträger"
                      : !backup.available ? "Kup ist nicht installiert"
                      : backup.level === "none" ? "Snapshots schützen nicht vor einem Schaden an der Platte"
                      : backup.summary
                level: backup === null ? 2 : backup.level === "ok" ? 0 : backup.level === "warn" ? 1 : 2
                main: "system"
                sub: "zustand"
            }
            Tile {
                label: "Firewall"
                iconName: "security-high-symbolic"
                value: !page.loaded ? "…" : page.firewall.state === "on" ? "Eingeschaltet" : page.firewall.state === "off" ? "Aus"
                     : page.firewall.state === "half" ? "Unvollständig" : "Keine"
                detail: !page.loaded ? "Schutz vor Zugriffen aus dem Netz"
                      : (page.firewall.name.length > 0 ? page.firewall.name + ": " : "") + page.firewall.detail
                level: !page.loaded || page.live ? 2 : page.firewall.state === "on" ? 0 : 1
                // kein Reiter in MikOS Cockpit: Bedient wird die Firewall in den Systemeinstellungen
                onActivated: {
                    if (!page.studio.openFirewall()) {
                        page.settingsError = "Die Firewall-Einstellungen ließen sich nicht öffnen (kcmshell6 oder systemsettings fehlt)."
                    }
                }
            }
        }

        // --- Mein Desktop und Einrichten ----------------------------------------------------------
        GridLayout {
            Layout.fillWidth: true
            columns: page.width >= Kirigami.Units.gridUnit * 44 ? 2 : 1
            rowSpacing: Kirigami.Units.largeSpacing
            columnSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: true

            Card {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.alignment: Qt.AlignTop
                Layout.preferredWidth: Kirigami.Units.gridUnit * 20

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.largeSpacing

                    RowLayout {
                        Layout.fillWidth: true

                        Kirigami.Heading {
                            Layout.fillWidth: true
                            Layout.preferredWidth: 0
                            level: 3
                            text: "Mein Desktop"
                        }
                        PillButton {
                            flat: true
                            text: "Anpassen"
                            icon.name: "configure"
                            onClicked: page.goRequested("aussehen", "desk")
                        }
                    }
                    LayoutSketch {
                        readonly property var c: page.desk.colors
                        readonly property bool known: c !== null && c !== undefined
                        readonly property color cWindow: known ? c.window : Kirigami.Theme.backgroundColor
                        readonly property color cAccent: known ? c.accent : Kirigami.Theme.highlightColor

                        Layout.fillWidth: true
                        Layout.preferredWidth: 0
                        Layout.maximumWidth: Kirigami.Units.gridUnit * 26
                        Layout.alignment: Qt.AlignHCenter
                        panels: page.desk.panels
                        detailed: true
                        image: page.desk.wallpaperImage.length > 0 ? page.files.fileUrl(page.desk.wallpaperImage) : ""
                        deskColor: Qt.tint(cWindow, Qt.alpha(cAccent, known ? 0.28 : 0.18))
                        windowColor: known ? c.view : Kirigami.Theme.backgroundColor
                        headerColor: known ? c.header : Kirigami.Theme.alternateBackgroundColor
                        textColor: known ? c.text : Kirigami.Theme.textColor
                        accentColor: cAccent
                        panelColor: cWindow
                        itemColor: known ? c.text : Kirigami.Theme.textColor
                    }
                    GridLayout {
                        Layout.fillWidth: true
                        columns: 3
                        columnSpacing: Kirigami.Units.largeSpacing
                        uniformCellWidths: true

                        Repeater {
                            model: [
                                { label: "Wallpaper", value: page.desk.wallpaperName, sub: "wallpaper" },
                                { label: "Layout", value: page.desk.layoutName, sub: "layout" },
                                { label: "Theme", value: page.desk.themeName, sub: "theme" }
                            ]

                            delegate: ColumnLayout {
                                id: fact

                                required property var modelData

                                Layout.fillWidth: true
                                Layout.preferredWidth: 0
                                spacing: 0

                                QQC2.Label {
                                    Layout.fillWidth: true
                                    font: Kirigami.Theme.smallFont
                                    color: Kirigami.Theme.disabledTextColor
                                    text: fact.modelData.label
                                }
                                QQC2.Label {
                                    Layout.fillWidth: true
                                    elide: Text.ElideRight
                                    font.weight: Font.DemiBold
                                    text: (fact.modelData.value ?? "").length > 0 ? fact.modelData.value : "–"
                                }
                            }
                        }
                    }
                    Item {
                        Layout.fillHeight: true
                    }
                }
            }

            Card {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.alignment: Qt.AlignTop
                Layout.preferredWidth: Kirigami.Units.gridUnit * 20

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.largeSpacing

                    Kirigami.Heading {
                        Layout.fillWidth: true
                        Layout.preferredWidth: 0
                        level: 3
                        text: "Einrichten"
                    }
                    Step {
                        heading: !page.loaded ? "Hardware" : page.hardwareMissing.length === 0 ? "Hardware eingerichtet" : "Hardware: Es fehlt noch etwas"
                        detail: !page.loaded ? "wird gelesen …"
                              : page.hardwareMissing.length === 0 ? "Firmware, Treiberpakete und Dienste für die Geräte dieses Rechners sind da."
                              : page.hardwareMissing.map(i => i.name ?? "").filter(t => t.length > 0).join(", ")
                        level: !page.loaded ? 2 : page.hardwareMissing.length === 0 ? 0 : 1
                        button: page.loaded && page.hardwareMissing.length > 0 ? "Einrichten" : "Ansehen"
                        main: "system"
                        sub: "hardware"
                    }
                    Kirigami.Separator {
                        Layout.fillWidth: true
                    }
                    Step {
                        heading: page.studio.allMatch ? "Aussehen wie die MikOS-Vorgabe"
                               : page.studio.deviations === 0 ? "Aussehen: einiges ist nicht festgelegt"
                               : page.studio.deviations === 1 ? "Aussehen: 1 Abweichung von der Vorgabe" : "Aussehen: " + page.studio.deviations + " Abweichungen von der Vorgabe"
                        detail: page.studio.allMatch ? "Wallpaper, Layout und Theme entsprechen den Vorgaben."
                              : page.studio.deviations === 0 ? "Dort gilt, was Plasma von sich aus nimmt. „Mein Desktop“ zeigt es und setzt auf Wunsch die Vorgabe."
                              : "Gewollt oder nicht – „Mein Desktop“ zeigt jede einzelne und den Weg zurück."
                        level: page.studio.allMatch ? 0 : 2
                        button: "Ansehen"
                        main: "aussehen"
                        sub: "desk"
                    }
                    Kirigami.Separator {
                        Layout.fillWidth: true
                    }
                    Step {
                        heading: page.printers.length === 0 ? "Drucker"
                               : page.printers.length === 1 ? "Drucker eingerichtet" : page.printers.length + " Drucker eingerichtet"
                        // die Namen, wie CUPS sie führt – Unterstriche als Leerzeichen
                        detail: page.printers.length === 0 ? "Drucker im Netz oder am USB-Anschluss suchen und einrichten."
                              : page.printers.map(name => name.replace(/_/g, " ")).join(", ")
                        level: page.printers.length === 0 ? 2 : 0
                        button: page.printers.length === 0 ? "Öffnen" : "Ansehen"
                        main: "drucker"
                    }
                    Kirigami.Separator {
                        Layout.fillWidth: true
                    }
                    Step {
                        heading: "Zusätzliche Paketquellen"
                        detail: !page.loaded ? "wird gelesen …"
                              : page.extraSources.length === 0 ? "Chaotic-AUR und multilib sind nicht eingebunden – nur bei Bedarf."
                              : "Eingebunden: " + page.extraSources.map(o => o.name).join(", ")
                        level: page.extraSources.length > 0 ? 0 : 2
                        main: "system"
                        sub: "sources"
                    }
                    Item {
                        Layout.fillHeight: true
                    }
                }
            }
        }
    }
}
