// Fundstücke (seit 0.45.0, Mike am 21.12.2026: eigener Reiter, „dann bleibt Software übersichtlicher“): Projekte, die
// noch nicht fertig sind – nach Kategorien, Sammlungen zum Aufklappen. Die Liste kommt mit dem Programm
// (core/data/fundstuecke.txt). Seit 0.46 steht dabei, von wann das neueste Release ist und was seit dem letzten Besuch neu
// ist; dafür lädt die Seite höchstens einmal am Tag eine Datei aus dem Repo von MikOS (core/src/finds.rs). „Aufnehmen“ übergibt die Adresse an Software ›
// AppImages – dort wird nachgeschlagen, die Prüfsumme verglichen und später aktualisiert; diese Seite selbst
// installiert nichts. Links öffnen im Browser.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    // die AppImages des Fensters (Main.qml) – nur gelesen: Was schon aufgenommen ist, zeigt „aufgenommen“
    property var appImages: null
    // Eine Adresse an Software › AppImages übergeben (Main.qml öffnet die Seite und schlägt nach)
    signal takeRequested(string address)

    readonly property Finds backend: Finds {}
    readonly property var data: JSON.parse(backend.json.length > 0 ? backend.json : "{}")
    readonly property var items: data.items ?? []
    // Einträge ohne Sammlung und alle Mitglieder – für Suche und Kategorien
    readonly property var everything: items.filter(f => !f.collection)
                                           .concat(items.filter(f => f.collection).reduce((all, c) => all.concat(c.members), []))
    readonly property var collections: items.filter(f => f.collection)
    // Quellen der aufgenommenen AppImages (`github:a/b` …)
    readonly property var taken: {
        const rows = appImages && appImages.rows.length > 0 ? JSON.parse(appImages.rows) : []
        const seen = {}
        rows.forEach(r => {
            if ((r.sourceLabel ?? "").length > 0) {
                seen[r.sourceLabel.toLowerCase()] = true
            }
        })
        return seen
    }

    property string query: ""
    // eine Kategorie, „Sammlungen“ oder leer (alle)
    property string category: ""
    readonly property bool filtered: query.trim().length > 0 || (category.length > 0 && category !== "Sammlungen")
    readonly property var results: {
        if (!filtered) {
            return []
        }
        const words = query.trim().toLowerCase().split(/\s+/).filter(w => w.length > 0)
        return everything.filter(f => (category.length === 0 || f.category === category)
                                      && words.every(w => (f.name + " " + f.text + " " + f.group + " " + f.category).toLowerCase().includes(w)))
    }
    // Ohne Suche: die Kategorien mit Einträgen außerhalb von Sammlungen, in der Reihenfolge der Liste
    readonly property var sections: (data.categories ?? []).map(c => c[0])
                                        .filter(name => items.some(f => !f.collection && f.category === name))

    // Sehr breites Fenster: zwei Einträge nebeneinander, damit Text und Knöpfe beieinander bleiben
    readonly property int across: width >= Kirigami.Units.gridUnit * 96 ? 2 : 1
    readonly property int freshCount: everything.filter(f => (f.fresh ?? "").length > 0).length

    Component.onCompleted: backend.visit()

    // Gesehen am TT.MM.JJJJ
    function day(iso) {
        const p = (iso ?? "").split("-")
        return p.length === 3 ? p[2] + "." + p[1] + "." + p[0] : iso
    }

    function isTaken(find) {
        return find.appimage.length > 0 && taken[find.appimage.toLowerCase()] === true
    }

    function iconFor(category) {
        return ({ "Büro": "applications-office", "Internet": "applications-internet", "Bild und Foto": "applications-graphics",
                  "Video und Ton": "applications-multimedia", "3D-Druck und CAD": "applications-engineering",
                  "Spiele": "applications-games", "Entwicklung": "applications-development", "System": "applications-system",
                  "KI": "applications-science" })[category] ?? "applications-other"
    }

    // Für den Selbsttest: was die Seite zeigt, in einer Zeile.
    function selfTestSummary() {
        const members = collections.reduce((n, c) => n + c.members.length, 0)
        return everything.length + " Einträge, davon " + members + " in " + collections.length + (collections.length === 1 ? " Sammlung" : " Sammlungen")
               + ", " + everything.filter(f => f.appimage.length > 0).length + " mit AppImage, Kategorien: "
               + (data.categories ?? []).map(c => c[0] + " " + c[1]).join(", ") + ", geprüft am " + day(data.checked)
    }

    // Für den Selbsttest: Suche und Kategorie wie mit der Hand, Zahl der Treffer.
    function selfTestFilter(text, wanted) {
        query = text
        category = wanted
        const n = results.length
        const names = results.map(f => f.name).join(", ")
        query = ""
        category = ""
        return n + " (" + names + ")"
    }

    title: "Fundstücke"

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing * 1.5

        // --- Kopf -----------------------------------------------------------------------------------
        ColumnLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: "Projekte, die noch nicht fertig sind – zum Ansehen und Ausprobieren. Was ein AppImage hat, lässt sich "
                    + "aufnehmen: Es landet unter Software › AppImages und bekommt Updates wie die anderen."
            }
            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                font: Kirigami.Theme.smallFont
                color: Kirigami.Theme.disabledTextColor
                text: "Stand der Liste: geprüft am " + page.day(page.data.checked)
                    + " (Repos, neueste Releases, Lizenzen). Alles hier ist Software von anderen, oft im Alpha- oder Beta-Stand – "
                    + "für wichtige Arbeit lieber die Programme unter Software nehmen."
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Kirigami.SearchField {
                id: searchField

                Layout.fillWidth: true
                Layout.maximumWidth: Kirigami.Units.gridUnit * 22
                placeholderText: "Fundstücke durchsuchen …"
                text: page.query
                onTextChanged: page.query = text
            }
            QQC2.Label {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignRight
                color: Kirigami.Theme.disabledTextColor
                text: page.everything.length + " Einträge" + (page.freshCount > 0 ? ", " + page.freshCount + " mit Neuem seit dem letzten Besuch" : "")
            }
        }

        // Kategorien wie im Reiter Software: ein Klick wählt, ein zweiter hebt die Wahl auf.
        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Repeater {
                model: (page.data.categories ?? []).concat(page.collections.length > 0 ? [["Sammlungen", page.collections.length]] : [])

                delegate: PillButton {
                    required property var modelData
                    readonly property bool active: page.category === modelData[0]

                    highlighted: active
                    text: modelData[0] + " · " + modelData[1]
                    Accessible.name: modelData[0] + ", " + modelData[1] + (active ? " – gewählt" : "")
                    onClicked: page.category = active ? "" : modelData[0]
                }
            }
        }

        // --- Treffer (Suche oder Kategorie) -----------------------------------------------------------
        ColumnLayout {
            Layout.fillWidth: true
            visible: page.filtered
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                Layout.fillWidth: true

                Kirigami.Heading {
                    Layout.fillWidth: true
                    level: 3
                    text: (page.category.length > 0 ? page.category + ": " : "")
                        + (page.results.length === 0 ? "keine Treffer" : page.results.length === 1 ? "1 Treffer" : page.results.length + " Treffer")
                }
                PillButton {
                    flat: true
                    icon.name: "edit-clear"
                    text: "Alle zeigen"
                    onClicked: {
                        page.category = ""
                        searchField.text = ""
                    }
                }
            }
            Card {
                Layout.fillWidth: true
                visible: page.results.length > 0
                padding: 0

                contentItem: FindGrid {
                    Repeater {
                        model: page.results

                        delegate: FindRow {
                            required property var modelData
                            required property int index

                            Layout.fillWidth: true
                            find: modelData
                            divider: index >= page.across
                            showGroup: true
                        }
                    }
                }
            }
        }

        // --- Übersicht: je Kategorie die Einträge ohne Sammlung, darunter die Sammlungen -----------------
        Repeater {
            model: page.filtered || page.category === "Sammlungen" ? [] : page.sections

            delegate: ColumnLayout {
                id: section

                required property string modelData

                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                SectionHeading {
                    text: section.modelData
                    iconName: page.iconFor(section.modelData)
                }
                Card {
                    Layout.fillWidth: true
                    padding: 0

                    contentItem: FindGrid {
                        Repeater {
                            model: page.items.filter(f => !f.collection && f.category === section.modelData)

                            delegate: FindRow {
                                required property var modelData
                                required property int index

                                Layout.fillWidth: true
                                find: modelData
                                divider: index >= page.across
                            }
                        }
                    }
                }
            }
        }

        Repeater {
            model: page.filtered ? [] : page.collections

            delegate: ColumnLayout {
                id: group

                required property var modelData
                property bool open: false
                // zugeklappt: die ersten vier
                readonly property var shown: open ? modelData.members : modelData.members.slice(0, 4)
                readonly property int images: modelData.members.filter(m => m.appimage.length > 0).length

                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                SectionHeading {
                    text: "Sammlung: " + group.modelData.name
                    iconName: "view-grid"
                }
                Card {
                    Layout.fillWidth: true
                    padding: 0

                    contentItem: FindGrid {
                        FindRow {
                            Layout.fillWidth: true
                            Layout.columnSpan: page.across
                            find: group.modelData
                            count: "· " + group.modelData.members.length + " Programme, " + group.images + " mit AppImage"
                        }
                        Repeater {
                            model: group.shown

                            delegate: FindRow {
                                required property var modelData

                                Layout.fillWidth: true
                                find: modelData
                                divider: true
                                inset: true
                            }
                        }
                        PillButton {
                            Layout.margins: Kirigami.Units.smallSpacing
                            Layout.columnSpan: page.across
                            visible: group.modelData.members.length > 4
                            flat: true
                            icon.name: group.open ? "go-up" : "go-down"
                            text: group.open ? "Weniger zeigen" : (group.modelData.members.length - 4) + " weitere zeigen"
                            onClicked: group.open = !group.open
                        }
                    }
                }
            }
        }
    }

    // Die Einträge einer Karte: untereinander, im sehr breiten Fenster zu zweit nebeneinander
    component FindGrid: GridLayout {
        columns: page.across
        rowSpacing: 0
        columnSpacing: Kirigami.Units.gridUnit
        uniformCellWidths: true
    }

    // Eine Zeile: Icon, Name, Text, Stand und Lizenz, dahinter ein Knopf und bis zu zwei kleine (Webseite, Quelltext).
    component FindRow: QQC2.Control {
        id: row

        property var find: ({})
        // Linie darüber
        property bool divider: false
        // Mitglied einer Sammlung: etwas eingerückt
        property bool inset: false
        // in den Treffern: die Sammlung nennen
        property bool showGroup: false
        readonly property bool hasImage: (find.appimage ?? "").length > 0
        readonly property bool done: hasImage && page.isTaken(find)
        // hinter dem Namen einer Sammlung
        property string count: ""
        readonly property string source: find.source ?? ""
        // die Webseite ist das Repo selbst: Dann genügt der Knopf zum Quelltext
        readonly property bool ownSite: (find.website ?? "").length > 0 && find.website !== source
        readonly property string releaseText: (find.releaseDate ?? "").length > 0 ? "Release vom " + find.releaseDate + " (" + find.release + ")" : ""

        leftPadding: Kirigami.Units.largeSpacing * (inset ? 3 : 1.6)
        rightPadding: Kirigami.Units.largeSpacing * 1.6
        topPadding: Kirigami.Units.largeSpacing
        bottomPadding: Kirigami.Units.largeSpacing
        Accessible.name: (find.name ?? "") + ": " + (find.text ?? "")
        Layout.alignment: Qt.AlignTop
        Layout.preferredWidth: 0

        background: Rectangle {
            color: "transparent"

            Rectangle {
                visible: row.divider
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.leftMargin: row.leftPadding
                height: 1
                color: Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(Kirigami.Theme.textColor, 0.1))
            }
        }

        contentItem: GridLayout {
            columns: page.width >= Kirigami.Units.gridUnit * 40 ? 3 : 2
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.smallSpacing

            Kirigami.Icon {
                Layout.alignment: Qt.AlignTop
                Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                source: row.find.collection ? "folder-open" : page.iconFor(row.find.category)
                fallback: "applications-other"
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    QQC2.Label {
                        font.weight: Font.DemiBold
                        text: row.find.name ?? ""
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                        color: Kirigami.Theme.disabledTextColor
                        // in den Treffern: woher der Eintrag kommt (Sammlung oder Kategorie)
                        text: row.find.collection ? row.count
                            : !row.showGroup ? ""
                            : (row.find.group ?? "").length > 0 ? "· aus " + row.find.group : "· " + row.find.category
                    }
                    // seit dem letzten Besuch dazugekommen, oder ein neues Release
                    Chip {
                        small: true
                        tone: Kirigami.Theme.highlightColor
                        text: row.find.fresh === "neu" ? "neu" : row.find.fresh === "fassung" ? "neue Fassung" : ""
                    }
                    // wie das Projekt sich selbst einordnet; „Alpha“ und „früh“ in der Farbe für Hinweise
                    Chip {
                        readonly property bool early: row.find.stage === "Alpha" || row.find.stage === "früh"

                        small: true
                        tone: early ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.disabledTextColor
                        text: row.find.stage ?? ""
                    }
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    text: row.find.text ?? ""
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    font: Kirigami.Theme.smallFont
                    color: Kirigami.Theme.disabledTextColor
                    text: [(row.find.license ?? "").length > 0 ? "Lizenz: " + row.find.license : "",
                           row.hasImage ? (row.done ? "als AppImage aufgenommen" : "AppImage im Release") : row.find.collection ? "" : "kein AppImage",
                           row.releaseText]
                          .filter(s => s.length > 0).join(" · ")
                }
            }
            RowLayout {
                Layout.columnSpan: page.width >= Kirigami.Units.gridUnit * 40 ? 1 : 2
                Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                spacing: 0

                PillButton {
                    visible: row.hasImage && !row.done
                    icon.name: "list-add"
                    text: "Aufnehmen"
                    tip: "Unter Software › AppImages nachschlagen (" + (row.find.appimage ?? "") + ") – installiert wird erst nach dem Bestätigen dort."
                    onClicked: page.takeRequested(row.find.source)
                }
                PillButton {
                    visible: row.done
                    flat: true
                    icon.name: "checkmark"
                    text: "Aufgenommen"
                    tip: "Steht unter Software › AppImages."
                    onClicked: page.takeRequested("")
                }
                // kein AppImage: Die Webseite ist der Weg zum Programm
                PillButton {
                    visible: !row.hasImage
                    icon.name: "internet-services"
                    text: "Öffnen"
                    tip: row.find.website ?? ""
                    Accessible.name: "Webseite öffnen: " + (row.find.name ?? "")
                    onClicked: Qt.openUrlExternally(row.find.website)
                }
                // Die beiden kleinen behalten ihren Platz, auch wenn einer fehlt: So stehen die Knöpfe aller Zeilen untereinander.
                PillButton {
                    readonly property bool wanted: row.source.length > 0 && (row.hasImage || row.ownSite)

                    Layout.leftMargin: Kirigami.Units.smallSpacing
                    enabled: wanted
                    opacity: wanted ? 1 : 0
                    flat: true
                    icon.name: "code-context"
                    display: QQC2.AbstractButton.IconOnly
                    text: "Quelltext"
                    tip: "Quelltext: " + row.source
                    Accessible.name: "Quelltext: " + (row.find.name ?? "")
                    Accessible.ignored: !wanted
                    onClicked: Qt.openUrlExternally(row.source)
                }
                PillButton {
                    readonly property bool wanted: row.hasImage && row.ownSite

                    enabled: wanted
                    opacity: wanted ? 1 : 0
                    flat: true
                    icon.name: "internet-services"
                    display: QQC2.AbstractButton.IconOnly
                    text: "Webseite"
                    tip: "Webseite: " + (row.find.website ?? "")
                    Accessible.name: "Webseite: " + (row.find.name ?? "")
                    Accessible.ignored: !wanted
                    onClicked: Qt.openUrlExternally(row.find.website)
                }
            }
        }
    }
}
