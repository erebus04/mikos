// Die Suche über alle Seiten (Strg+K, seit 0.46): tippen, mit den Pfeiltasten wählen, Enter springt dorthin. Die Ziele
// stehen in core/data/suche.txt, gesucht wird im Speicher (mikos_cockpit_core::search). Programme sucht der Reiter
// Software – dorthin führt die letzte Zeile.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

QQC2.Popup {
    id: panel

    required property Studio studio

    signal chosen(string main, string sub, string section)
    signal softwareRequested(string text)

    readonly property string text: field.text.trim()
    readonly property var hits: opened || visible ? JSON.parse(studio.searchTargets(text)) : []
    // die Treffer, dahinter der Weg zu den Programmen
    readonly property var rows: hits.concat(text.length > 0 ? [{ title: "Im Reiter Software nach „" + text + "“ suchen", main: "", sub: "", section: "" }] : [])

    function place(hit) {
        const mains = { "start": "Start", "aussehen": "Aussehen", "software": "Software", "fundstuecke": "Fundstücke",
                        "system": "System", "drucker": "Drucker", "info": "Info" }
        const subs = { "desk": "Mein Desktop", "wallpaper": "Wallpaper", "layout": "Layout", "theme": "Theme", "profile": "Profile", "vela": "Vela",
                       "discover": "Entdecken", "installed": "Installiert", "appimages": "Aus Datei",
                       "zustand": "Zustand", "kernel": "Kernel & Start", "hardware": "Geräte", "updates": "Updates",
                       "sources": "Paketquellen", "snapshots": "Snapshots", "cleanup": "Aufräumen", "umzug": "Umzug" }
        return hit.main.length === 0 ? "Programme" : mains[hit.main] + (hit.sub.length > 0 ? " › " + subs[hit.sub] : "")
    }

    function choose(row) {
        const wanted = text
        close()
        if (row.main.length === 0) {
            softwareRequested(wanted)
        } else {
            chosen(row.main, row.sub, row.section)
        }
    }

    // Für den Selbsttest: tippen und den ersten Treffer wählen, wie von Hand.
    function selfTestPick(query) {
        field.text = query
        const row = rows[0]
        choose(row)
        return "„" + query + "“ → " + row.title + " (" + place(row) + (row.section.length > 0 ? ", Abschnitt " + row.section : "") + ")"
    }

    parent: QQC2.Overlay.overlay
    x: Math.round((parent.width - width) / 2)
    y: Math.round(Math.min(parent.height * 0.14, Kirigami.Units.gridUnit * 7))
    width: Math.min(parent.width - Kirigami.Units.gridUnit * 2, Kirigami.Units.gridUnit * 32)
    padding: Kirigami.Units.largeSpacing
    modal: true
    dim: true
    focus: true
    closePolicy: QQC2.Popup.CloseOnEscape | QQC2.Popup.CloseOnPressOutside
    onAboutToShow: {
        field.text = ""
        list.currentIndex = 0
        field.forceActiveFocus()
    }

    background: Rectangle {
        radius: Kirigami.Units.gridUnit * 0.8
        color: Kirigami.Theme.backgroundColor
        border.width: 1
        border.color: Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(Kirigami.Theme.textColor, 0.2))
    }

    contentItem: ColumnLayout {
        spacing: Kirigami.Units.smallSpacing

        Kirigami.SearchField {
            id: field

            Layout.fillWidth: true
            placeholderText: "Einstellung oder Seite suchen – z. B. „Wartezeit“ oder „Hintergrund“"
            // das Kürzel gehört dem Hauptfenster
            focusSequence: ""
            autoAccept: false
            onTextChanged: list.currentIndex = 0
            onAccepted: {
                if (list.currentIndex >= 0 && list.currentIndex < panel.rows.length) {
                    panel.choose(panel.rows[list.currentIndex])
                }
            }
            Keys.onDownPressed: list.incrementCurrentIndex()
            Keys.onUpPressed: list.decrementCurrentIndex()
        }
        QQC2.Label {
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.topMargin: Kirigami.Units.smallSpacing
            font: Kirigami.Theme.smallFont
            color: Kirigami.Theme.disabledTextColor
            text: panel.text.length === 0 ? "Oft gebraucht" : panel.hits.length === 0 ? "Keine Einstellung mit diesem Namen" : "Einstellungen und Seiten"
        }
        ListView {
            id: list

            Layout.fillWidth: true
            Layout.preferredHeight: contentHeight
            Layout.maximumHeight: Math.max(Kirigami.Units.gridUnit * 6, panel.parent.height - panel.y - Kirigami.Units.gridUnit * 9)
            clip: true
            model: panel.rows
            boundsBehavior: Flickable.StopAtBounds
            keyNavigationWraps: true
            highlightMoveDuration: 0

            delegate: QQC2.AbstractButton {
                id: hit

                required property var modelData
                required property int index
                readonly property bool current: ListView.isCurrentItem

                width: ListView.view.width
                leftPadding: Kirigami.Units.largeSpacing
                rightPadding: Kirigami.Units.largeSpacing
                topPadding: Kirigami.Units.smallSpacing * 1.6
                bottomPadding: topPadding
                focusPolicy: Qt.NoFocus
                hoverEnabled: true
                text: modelData.title
                Accessible.name: modelData.title + ", " + panel.place(modelData)
                onHoveredChanged: {
                    if (hovered) {
                        list.currentIndex = index
                    }
                }
                onClicked: panel.choose(modelData)

                background: Rectangle {
                    radius: Kirigami.Units.cornerRadius
                    color: hit.current ? Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(Kirigami.Theme.highlightColor, 0.22)) : "transparent"
                }
                contentItem: RowLayout {
                    spacing: Kirigami.Units.largeSpacing

                    Kirigami.Icon {
                        Layout.preferredWidth: Kirigami.Units.iconSizes.small
                        Layout.preferredHeight: Kirigami.Units.iconSizes.small
                        source: hit.modelData.main.length === 0 ? "search" : "go-next"
                        color: hit.current ? Kirigami.Theme.textColor : Kirigami.Theme.disabledTextColor
                        isMask: true
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                        font.weight: Font.Medium
                        text: hit.modelData.title
                    }
                    QQC2.Label {
                        color: Kirigami.Theme.disabledTextColor
                        text: panel.place(hit.modelData)
                    }
                }
            }
        }
    }
}
