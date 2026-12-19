// System-Seite, Teil „die Liste der Snapshots“. Ausgelagert aus SystemPage.qml (dort stehen Stand, Rückfrage
// und Selbsttest); `page` ist die Seite.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

SysSection {
    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page

    visible: page.part === "snapshots"
    heading: "Snapshots"
    iconName: "document-open-recent"
    iconFallback: "view-history"

    SysLine {
        font.weight: Font.DemiBold
        text: page.snaps.state === "ok" ? (page.snaps.count === 0 ? "Noch keine Snapshots"
                                          : page.snaps.count === 1 ? "1 Snapshot" : page.snaps.count + " Snapshots")
            : page.snaps.state === "missing" ? "snapper ist nicht installiert"
            : page.snaps.state === "denied" ? "Die Liste ist nur mit Verwalterrechten lesbar"
            : page.snaps.state === "" ? "" : "Die Liste ließ sich nicht lesen"
    }
    SysMore {
        visible: page.snaps.state === "ok"
        brief: "Vor und nach jedem Paketvorgang entsteht von selbst ein Snapshot."
        details: "Er hält den Stand des Systems fest – Programme und Einstellungen des Systems, nicht /home. snapper räumt die ältesten wieder ab."
    }
    SysLine {
        visible: page.snaps.state !== "ok"
        color: Kirigami.Theme.disabledTextColor
        text: page.snaps.state === "error" ? page.snaps.note
            : page.snaps.state === "denied" ? "Mit dem Werkzeug von MikOS Cockpit (Paket mikos-cockpit) zeigt sie auch diese Seite."
            : ""
    }
    Repeater {
        model: page.showAllSnaps ? page.snapItems : page.snapItems.slice(0, 12)

        delegate: SysItemRow {
            id: snapRow

            required property var modelData

            QQC2.CheckBox {
                visible: page.can.change
                enabled: page.changeable && page.snaps.booted === 0
                checked: page.selectedSnaps.indexOf(snapRow.modelData.number) >= 0
                onToggled: page.selectSnap(snapRow.modelData.number, checked)
                Accessible.name: "Snapshot " + snapRow.modelData.number + " auswählen"
            }
            QQC2.Label {
                Layout.preferredWidth: Kirigami.Units.gridUnit * 2.5
                horizontalAlignment: Text.AlignRight
                // vom Verlauf der Updates aus angesteuert: hervorgehoben
                color: snapRow.modelData.number === page.markedSnap ? Kirigami.Theme.highlightColor : Kirigami.Theme.disabledTextColor
                font.weight: snapRow.modelData.number === page.markedSnap ? Font.Bold : Font.Normal
                text: snapRow.modelData.number
            }
            QQC2.Label {
                Layout.preferredWidth: Kirigami.Units.gridUnit * 9
                font.weight: snapRow.modelData.number === page.markedSnap ? Font.DemiBold : Font.Normal
                text: snapRow.modelData.date
            }
            QQC2.Label {
                Layout.fillWidth: true
                Layout.preferredWidth: 0
                elide: Text.ElideRight
                text: (snapRow.modelData.kind === "pre" ? "vorher: " : snapRow.modelData.kind === "post" ? "nachher: " : "")
                      + (snapRow.modelData.description.length > 0 ? snapRow.modelData.description : snapRow.modelData.origin)
                QQC2.ToolTip.text: text
                QQC2.ToolTip.visible: truncated && snapHover.hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay

                HoverHandler {
                    id: snapHover
                }
            }
            SysChip {
                visible: snapRow.modelData.booted
                tone: Kirigami.Theme.neutralTextColor
                text: "läuft gerade"
            }
            SysChip {
                visible: snapRow.modelData.cleanup.length === 0
                tone: Kirigami.Theme.linkColor
                text: "bleibt"
            }
            SysChip {
                visible: snapRow.modelData.inMenu
                text: "im Bootmenü"
            }
        }
    }
    RowLayout {
        Layout.fillWidth: true
        visible: page.snapItems.length > 0
        spacing: Kirigami.Units.smallSpacing

        PillButton {
            visible: page.can.change
            enabled: page.changeable && page.selectedSnaps.length > 0
            icon.name: "edit-delete-remove"
            text: page.selectedSnaps.length === 0 ? "Ausgewählte löschen" : "Ausgewählte löschen (" + page.selectedSnaps.length + ")"
            onClicked: page.ask("snapshots-loeschen", page.selectedSnaps.map(n => String(n)))
        }
        PillButton {
            visible: page.can.change
            enabled: page.changeable && page.snaps.booted === 0
            flat: true
            text: "Jetzt aufräumen"
            onClicked: page.ask("snapshots-aufraeumen", [])
        }
        Item {
            Layout.fillWidth: true
        }
        PillButton {
            visible: page.snapItems.length > 12
            flat: true
            text: page.showAllSnaps ? "Weniger zeigen" : "Alle " + page.snapItems.length + " zeigen"
            onClicked: page.showAllSnaps = !page.showAllSnaps
        }
    }
}
