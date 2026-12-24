// Aussehen › Profile, Teil „Dock-Automatik“ (seit 0.51): welches Profil an welchen Bildschirmen gilt. Festgelegt wird über
// app/src/dock.rs; gewechselt wird vom Update-Hinweis in der Taskleiste (Hinweis.qml), auch ohne offenes Fenster.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

PageSection {
    id: part

    // die gesicherten Profile (ProfilePage.qml): [{ id, name }]
    required property var profiles
    readonly property Dock dock: Dock {}
    readonly property var stand: JSON.parse(dock.stateJson.length > 0 ? dock.stateJson : "{}")
    readonly property var places: stand.places ?? []
    readonly property bool on: stand.enabled === true
    readonly property var choices: [{ id: "", name: "nicht wechseln" }].concat(profiles.map(p => ({ id: p.id, name: p.name })))

    function placeText(place) {
        return place.key.length === 0 ? "Unterwegs – ohne weiteren Bildschirm" : "Am Bildschirm " + place.label
    }

    // Für den Selbsttest: die Plätze in einer Zeile
    function selfTestText() {
        return (on ? "an" : "aus") + "; " + places.map(p => p.label + (p.here ? " (hier)" : "") + " → " + (choices.find(c => c.id === p.profile)?.name ?? "?")).join(", ")
    }

    Component.onCompleted: dock.load()
    // ein gesichertes oder gelöschtes Profil ändert die Auswahl
    onProfilesChanged: dock.load()

    heading: "Dock-Automatik"
    iconName: "video-display"
    trailing: QQC2.Switch {
        text: part.on ? "An" : "Aus"
        enabled: part.profiles.length > 0
        checked: part.on
        onToggled: part.dock.enable(checked)
        Accessible.name: "Dock-Automatik"
    }

    BodyText {
        text: "Beim An- und Abstecken wechselt der Desktop von selbst auf das Profil, das du für diesen Platz wählst: Leisten, Farben, Icons und Hintergrund."
              + (part.profiles.length === 0 ? " Sichere dafür zuerst ein Profil fürs Dock und eins für unterwegs." : "")
    }
    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: part.dock.message.length > 0
        type: Kirigami.MessageType.Error
        text: part.dock.message
    }
    Repeater {
        model: part.profiles.length > 0 ? part.places : []

        delegate: SysItemRow {
            id: row

            required property var modelData

            Kirigami.Icon {
                Layout.rightMargin: Kirigami.Units.smallSpacing
                implicitWidth: Kirigami.Units.iconSizes.smallMedium
                implicitHeight: Kirigami.Units.iconSizes.smallMedium
                source: row.modelData.key.length === 0 ? "computer-laptop" : "video-display"
                fallback: "computer"
                isMask: true
                color: Kirigami.Theme.textColor
            }
            BodyText {
                textFormat: Text.PlainText
                text: part.placeText(row.modelData)
            }
            Chip {
                visible: row.modelData.here
                text: "jetzt"
                tone: Kirigami.Theme.positiveTextColor
            }
            QQC2.ComboBox {
                Layout.preferredWidth: Kirigami.Units.gridUnit * 12
                model: part.choices
                textRole: "name"
                valueRole: "id"
                currentIndex: Math.max(0, part.choices.findIndex(c => c.id === row.modelData.profile))
                onActivated: part.dock.choose(row.modelData.key, currentValue)
                Accessible.name: "Profil: " + part.placeText(row.modelData)
            }
            QQC2.ToolButton {
                icon.name: "edit-delete"
                display: QQC2.AbstractButton.IconOnly
                // der jetzige Platz und „Unterwegs“ bleiben immer stehen
                opacity: row.modelData.here || row.modelData.key.length === 0 ? 0 : 1
                enabled: opacity > 0
                text: "Diesen Bildschirm vergessen"
                QQC2.ToolTip.text: text
                QQC2.ToolTip.visible: hovered
                onClicked: part.dock.forget(row.modelData.key)
            }
        }
    }
    BodyText {
        visible: part.profiles.length > 0
        color: Kirigami.Theme.disabledTextColor
        text: "Gewechselt wird erst beim nächsten Umstecken und nie bei gesperrtem Bildschirm. Zurück geht es mit einem Rechtsklick auf das Icon von MikOS in der Taskleiste oder oben mit „Rückgängig“. "
              + "Änderst du später etwas am Desktop, überschreibe das Profil, damit es beim nächsten Mal so bleibt."
    }
}
