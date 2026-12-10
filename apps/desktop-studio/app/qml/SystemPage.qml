// System: Stand der Aktualisierungen, Kernel, Grafik und Treiber, Aufräumen. Die Seite zeigt nur an
// und ändert nichts. Gelesen wird in app/src/system.rs bzw. desktop_studio_core::system.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

Kirigami.ScrollablePage {
    id: page

    // Die Verbindung zur Programmlogik (app/src/system.rs)
    readonly property SystemInfo backend: SystemInfo {}
    readonly property var info: JSON.parse(backend.stateJson.length > 0 ? backend.stateJson : "{}")
    readonly property bool loaded: backend.stateJson.length > 0
    readonly property var kernels: info.kernels ?? ({ running: "", installed: [], reboot: false, lts: false })
    readonly property var drivers: info.drivers ?? ({ chwd: "", profiles: [], gpus: [], unbound: [], nvidiaMissing: [] })
    readonly property var cleanup: info.cleanup ?? ({ orphans: [], orphansBytes: 0, cache: null, snapshots: null })
    readonly property var updates: info.updates ?? ({ lastUpgrade: 0, lastUpgradeText: "", lastUpgradePackages: 0 })
    readonly property var pending: JSON.parse(backend.updatesJson.length > 0 ? backend.updatesJson : "[]")

    property bool showAllOrphans: false
    property bool showAllPending: false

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
               + ", letzte Aktualisierung: " + (updates.lastUpgradeText.length > 0 ? updates.lastUpgradeText : "unbekannt")
    }

    // Vom Hauptfenster gerufen, wenn es wieder nach vorn kommt.
    function refreshFromSystem() {
        backend.load()
    }

    title: "System"
    Component.onCompleted: backend.load()

    actions: [
        Kirigami.Action {
            text: "Neu einlesen"
            icon.name: "view-refresh"
            enabled: !page.backend.busy
            onTriggered: page.backend.load()
        }
    ]

    // Ein Merkmal in einem abgerundeten Feld
    component Chip: Rectangle {
        id: chip

        property alias text: chipLabel.text
        property color tone: Kirigami.Theme.positiveTextColor

        implicitWidth: chipLabel.implicitWidth + Kirigami.Units.largeSpacing * 2
        implicitHeight: chipLabel.implicitHeight + Kirigami.Units.smallSpacing * 2
        radius: height / 2
        color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, tone, 0.18)

        QQC2.Label {
            id: chipLabel

            anchors.centerIn: parent
            color: chip.tone
            font.weight: Font.DemiBold
        }
    }

    // Ein Bereich als Karte: Symbol, Überschrift, darunter der Inhalt
    component Section: Kirigami.AbstractCard {
        id: section

        property string heading
        property string iconName
        // falls das Icon-Theme das Symbol nicht hat (die Namen oben bringt Colloid mit)
        property string iconFallback: "applications-system"
        default property alias content: body.data

        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.alignment: Qt.AlignTop

        contentItem: ColumnLayout {
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Kirigami.Icon {
                    Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                    Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                    source: section.iconName
                    fallback: section.iconFallback
                }
                Kirigami.Heading {
                    Layout.fillWidth: true
                    level: 3
                    text: section.heading
                    wrapMode: Text.WordWrap
                }
            }
            ColumnLayout {
                id: body

                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing
            }
            // Ist die Karte höher als ihr Inhalt (die Nachbarin in derselben Zeile ist länger),
            // bleibt der Inhalt oben.
            Item {
                Layout.fillHeight: true
            }
        }
    }

    // Ein Text in voller Breite, der umbricht
    component Line: QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: Kirigami.Theme.disabledTextColor
                text: "Der Stand des Systems: Aktualisierungen, Kernel, Treiber und was sich aufräumen ließe. "
                      + "Diese Seite zeigt nur an – sie ändert nichts."
            }
            QQC2.BusyIndicator {
                Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                running: page.backend.busy
                visible: running
            }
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
            Layout.fillWidth: true
            visible: page.loaded
            columns: page.width >= Kirigami.Units.gridUnit * 46 ? 2 : 1
            rowSpacing: Kirigami.Units.largeSpacing
            columnSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: true

            // --- Aktualisierungen ---------------------------------------------------------------
            Section {
                heading: "Aktualisierungen"
                iconName: "system-software-update"
                iconFallback: "update-none"

                Line {
                    text: page.updates.lastUpgradeText.length > 0
                        ? "Zuletzt vollständig aktualisiert am " + page.updates.lastUpgradeText + " Uhr"
                          + (page.updates.lastUpgrade > 0 ? " – " + page.ago(page.updates.lastUpgrade) : "")
                          + " (" + (page.updates.lastUpgradePackages === 1 ? "1 Paket" : page.updates.lastUpgradePackages + " Pakete") + ")."
                        : "Im Protokoll von pacman steht keine vollständige Aktualisierung."
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    QQC2.Button {
                        text: page.backend.checking ? "Suche läuft …" : "Nach Updates suchen"
                        icon.name: "system-software-update"
                        QQC2.ToolTip.text: "Die Paketlisten in einen eigenen Ordner laden und vergleichen – braucht das Netz, ändert nichts am System"
                        QQC2.ToolTip.visible: hovered
                        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                        enabled: !page.backend.checking
                        onClicked: page.backend.checkUpdates()
                    }
                    QQC2.BusyIndicator {
                        Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                        Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                        running: page.backend.checking
                        visible: running
                    }
                    Item {
                        Layout.fillWidth: true
                    }
                }
                Line {
                    visible: page.backend.checked && !page.backend.checking
                    font.weight: Font.DemiBold
                    color: page.pending.length > 0 ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.textColor
                    text: page.backend.updatesMessage
                }
                Repeater {
                    model: page.showAllPending ? page.pending : page.pending.slice(0, 8)

                    delegate: Line {
                        required property var modelData

                        text: modelData.name + "  " + modelData.from + " → " + modelData.to
                        elide: Text.ElideRight
                        wrapMode: Text.NoWrap
                    }
                }
                QQC2.Button {
                    visible: page.pending.length > 8
                    flat: true
                    text: page.showAllPending ? "Weniger zeigen" : "Alle " + page.pending.length + " zeigen"
                    onClicked: page.showAllPending = !page.showAllPending
                }
                Line {
                    color: Kirigami.Theme.disabledTextColor
                    text: "Aktualisiert wird wie bisher (etwa mit „sudo pacman -Syu“). Die Suche hier lädt die Paketlisten "
                          + "in einen eigenen Ordner und ändert nichts am System."
                }
            }

            // --- Kernel -------------------------------------------------------------------------
            Section {
                heading: "Kernel"
                iconName: "preferences-system-linux"
                iconFallback: "preferences-system"

                Line {
                    text: "Läuft: " + (page.kernels.running.length > 0 ? page.kernels.running : "unbekannt")
                }
                Repeater {
                    model: page.kernels.installed

                    delegate: RowLayout {
                        id: kernelRow

                        required property var modelData

                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        QQC2.Label {
                            // so breit wie der Text, in einer schmalen Karte gekürzt
                            Layout.fillWidth: true
                            Layout.maximumWidth: implicitWidth
                            elide: Text.ElideRight
                            text: kernelRow.modelData.name + "  "
                                  + (kernelRow.modelData.version.length > 0 ? kernelRow.modelData.version : kernelRow.modelData.release)
                        }
                        // die Merkmale gleich hinter dem Namen, nicht am rechten Rand einer breiten Karte
                        Chip {
                            visible: kernelRow.modelData.running
                            text: "läuft"
                        }
                        Chip {
                            visible: kernelRow.modelData.lts
                            tone: Kirigami.Theme.linkColor
                            text: "LTS"
                        }
                        Item {
                            Layout.fillWidth: true
                        }
                    }
                }
                Line {
                    visible: page.kernels.installed.length === 0
                    color: Kirigami.Theme.disabledTextColor
                    text: "Keine Kernel-Pakete gefunden (unter /usr/lib/modules steht keiner)."
                }
                Line {
                    visible: page.kernels.installed.length > 0 && !page.kernels.lts
                    color: Kirigami.Theme.neutralTextColor
                    text: "Kein Reserve-Kernel installiert. Ein zweiter Kernel mit Langzeitpflege (bei CachyOS linux-cachyos-lts) "
                          + "steht im Startmenü zur Wahl, falls nach einem Update der neue Kernel nicht startet."
                }
            }

            // --- Grafik und Treiber -------------------------------------------------------------
            Section {
                heading: "Grafik und Treiber"
                iconName: "cs-drivers"
                iconFallback: "video-display"

                Line {
                    visible: page.drivers.gpus.length === 0
                    color: Kirigami.Theme.disabledTextColor
                    text: "Keine Grafikkarte gefunden."
                }
                Repeater {
                    model: page.drivers.gpus

                    delegate: ColumnLayout {
                        id: gpu

                        required property var modelData

                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        Line {
                            font.weight: Font.DemiBold
                            text: gpu.modelData.vendor + " " + gpu.modelData.name
                        }
                        Line {
                            color: gpu.modelData.driver.length > 0 ? Kirigami.Theme.textColor : Kirigami.Theme.negativeTextColor
                            text: (gpu.modelData.driver.length > 0 ? "Treiber im Kernel: " + gpu.modelData.driver : "Kein Treiber geladen")
                                  + " · " + gpu.modelData.ids + (gpu.modelData.primary ? " · startet den Bildschirm" : "")
                        }
                        Flow {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            Repeater {
                                model: gpu.modelData.packages

                                delegate: Chip {
                                    required property var modelData

                                    tone: modelData.version.length > 0 ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.negativeTextColor
                                    text: modelData.name + (modelData.version.length > 0 ? " " + modelData.version : " fehlt")
                                }
                            }
                        }
                        Line {
                            color: Kirigami.Theme.disabledTextColor
                            text: page.drivers.chwd.length === 0
                                ? "Passendes Treiberprofil von CachyOS: „" + gpu.modelData.profile + "“ (chwd ist nicht installiert)"
                                : "Treiberprofil von CachyOS (chwd): „" + gpu.modelData.profile + "“ – "
                                  + (gpu.modelData.profileInstalled ? "eingerichtet" : "nicht eingerichtet")
                        }
                    }
                }
                Kirigami.InlineMessage {
                    Layout.fillWidth: true
                    visible: page.drivers.nvidiaMissing.length > 0
                    type: Kirigami.MessageType.Warning
                    text: "Zum NVIDIA-Treiber fehlt das Kernel-Modul für: " + page.drivers.nvidiaMissing.join(", ")
                          + ". Mit diesem Kernel startet die grafische Oberfläche dann ohne NVIDIA-Treiber."
                }
                Repeater {
                    model: page.drivers.unbound

                    delegate: Kirigami.InlineMessage {
                        required property var modelData

                        Layout.fillWidth: true
                        visible: true
                        type: Kirigami.MessageType.Warning
                        text: "Ohne Treiber: " + modelData.kind + " – " + modelData.name + " (" + modelData.ids + ")"
                    }
                }
                Line {
                    color: Kirigami.Theme.disabledTextColor
                    text: page.drivers.chwd.length === 0 ? ""
                        : page.drivers.profiles.length === 0 ? "chwd " + page.drivers.chwd + ": noch kein Profil eingerichtet."
                        : "chwd " + page.drivers.chwd + ", eingerichtet: " + page.drivers.profiles.map(p => p.name).join(", ")
                    visible: text.length > 0
                }
            }

            // --- Aufräumen ----------------------------------------------------------------------
            Section {
                heading: "Aufräumen"
                iconName: "user-trash-full"
                iconFallback: "edit-clear-all"

                Line {
                    font.weight: Font.DemiBold
                    text: page.cleanup.orphans.length === 0
                        ? "Keine verwaisten Pakete"
                        : (page.cleanup.orphans.length === 1 ? "1 verwaistes Paket" : page.cleanup.orphans.length + " verwaiste Pakete")
                          + " (" + page.human(page.cleanup.orphansBytes) + ")"
                }
                Line {
                    visible: page.cleanup.orphans.length > 0
                    color: Kirigami.Theme.disabledTextColor
                    text: "Als Abhängigkeit installiert, aber von keinem Paket mehr gebraucht."
                }
                Repeater {
                    model: page.showAllOrphans ? page.cleanup.orphans : page.cleanup.orphans.slice(0, 6)

                    delegate: RowLayout {
                        id: orphanRow

                        required property var modelData

                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        QQC2.Label {
                            Layout.fillWidth: true
                            elide: Text.ElideRight
                            text: orphanRow.modelData.name + "  " + orphanRow.modelData.version
                                  + (orphanRow.modelData.description.length > 0 ? " – " + orphanRow.modelData.description : "")
                        }
                        QQC2.Label {
                            color: Kirigami.Theme.disabledTextColor
                            text: page.human(orphanRow.modelData.size)
                        }
                    }
                }
                QQC2.Button {
                    visible: page.cleanup.orphans.length > 6
                    flat: true
                    text: page.showAllOrphans ? "Weniger zeigen" : "Alle " + page.cleanup.orphans.length + " zeigen"
                    onClicked: page.showAllOrphans = !page.showAllOrphans
                }
                Kirigami.Separator {
                    Layout.fillWidth: true
                }
                Line {
                    font.weight: Font.DemiBold
                    text: page.cleanup.cache
                        ? "Paket-Zwischenspeicher: " + page.human(page.cleanup.cache.bytes) + " in "
                          + (page.cleanup.cache.files === 1 ? "1 Paket" : page.cleanup.cache.files + " Paketen")
                        : ""
                }
                Line {
                    visible: !!page.cleanup.cache
                    text: !page.cleanup.cache ? "" : page.cacheText(page.cleanup.cache)
                }
                Line {
                    visible: !!page.cleanup.cache
                    color: Kirigami.Theme.disabledTextColor
                    text: !page.cleanup.cache ? ""
                        : "Wöchentliches Aufräumen (paccache.timer): " + (page.cleanup.cache.timer ? "an" : "aus")
                          + " · " + page.cleanup.cache.dirs.join(", ")
                }
                Kirigami.Separator {
                    Layout.fillWidth: true
                }
                Line {
                    readonly property var snap: page.cleanup.snapshots

                    font.weight: Font.DemiBold
                    text: !snap ? ""
                        : snap.state === "ok" ? (snap.count === 0 ? "Keine Snapshots" : snap.count + " Snapshots")
                        : snap.state === "missing" ? "Snapshots: snapper ist nicht installiert"
                        : snap.state === "denied" ? "Snapshots: nur mit Verwalterrechten lesbar"
                        : "Snapshots: nicht lesbar"
                }
                Line {
                    readonly property var snap: page.cleanup.snapshots

                    visible: text.length > 0
                    color: Kirigami.Theme.disabledTextColor
                    text: !snap ? ""
                        : snap.state === "ok" && snap.count > 0 ? "Ältester vom " + snap.oldest + " Uhr, jüngster vom " + snap.newest + " Uhr"
                        : snap.state === "denied" ? "Die Liste zeigt „sudo snapper list“; die Snapshots stehen auch im Startmenü."
                        : snap.state === "error" ? snap.note
                        : ""
                }
            }
        }
    }
}
