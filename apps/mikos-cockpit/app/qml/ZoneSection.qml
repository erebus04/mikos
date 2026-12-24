// Aussehen › Layout, Teil „Zonen für Fenster“ (seit 0.51): teilt einen Bildschirm in Bereiche, in die Fenster beim Ziehen mit
// der Umschalttaste einrasten. Eingerichtet werden sie in KWin (app/src/dock.rs, mikos_cockpit_core::dock); KWin merkt
// sie sich je Bildschirm.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

PageSection {
    id: part

    readonly property Dock dock: Dock {}
    readonly property var screens: JSON.parse(dock.screensJson.length > 0 ? dock.screensJson : "[]")
    readonly property var zones: JSON.parse(dock.zonesJson.length > 0 ? dock.zonesJson : "[]")
    // Voreinstellung: der breiteste Bildschirm
    property string port: ""
    readonly property var screen: screens.find(s => s.port === port) ?? widest()

    function widest() {
        const wide = s => parseInt(s.mode) || 0
        return screens.reduce((best, s) => best === null || wide(s) > wide(best) ? s : best, null)
    }
    function nameOf(s) {
        return s.internal ? "Eingebauter Bildschirm" : s.name.length > 0 ? s.name : s.port
    }

    Component.onCompleted: dock.load()

    visible: screens.length > 0
    heading: "Zonen für Fenster"
    iconName: "view-split-left-right"
    iconFallback: "view-list-icons"

    BodyText {
        text: "Teilt den Bildschirm in Bereiche. Hältst du beim Ziehen eines Fensters die Umschalttaste, füllt es den Bereich unter dem Zeiger. "
              + "Plasma merkt sich die Zonen für jeden Bildschirm; feiner einteilen kannst du sie mit Meta+T."
    }
    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: part.dock.message.length > 0
        type: part.dock.messageOk ? Kirigami.MessageType.Positive : Kirigami.MessageType.Error
        text: part.dock.message
    }
    RowLayout {
        Layout.fillWidth: true
        visible: part.screens.length > 1
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: part.screens

            delegate: PillButton {
                required property var modelData

                highlighted: part.screen !== null && part.screen.port === modelData.port
                text: part.nameOf(modelData)
                onClicked: {
                    part.port = modelData.port
                    part.dock.dismissMessage()
                }
            }
        }
        Item {
            Layout.fillWidth: true
        }
    }
    Flow {
        Layout.fillWidth: true
        Layout.preferredWidth: 0
        spacing: Kirigami.Units.largeSpacing

        Repeater {
            model: part.zones

            delegate: QQC2.AbstractButton {
                id: zone

                required property var modelData

                enabled: !part.dock.busy && part.screen !== null
                hoverEnabled: true
                text: modelData.name
                Accessible.name: "Zonen: " + modelData.name
                onClicked: part.dock.applyZones(part.screen.port, modelData.id)

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.smallSpacing

                    // der Bildschirm im Kleinen
                    Row {
                        id: sketch

                        readonly property real full: Kirigami.Units.gridUnit * 9

                        Layout.alignment: Qt.AlignHCenter
                        spacing: 3

                        Repeater {
                            model: zone.modelData.columns

                            delegate: Column {
                                id: column

                                required property var modelData

                                width: sketch.full * modelData.width / 100 - 3
                                height: Kirigami.Units.gridUnit * 3
                                spacing: 3

                                Repeater {
                                    model: column.modelData.split ? 2 : 1

                                    delegate: Rectangle {
                                        width: column.width
                                        height: column.modelData.split ? (column.height - 3) / 2 : column.height
                                        radius: 3
                                        color: Qt.alpha(Kirigami.Theme.highlightColor, zone.hovered || zone.visualFocus ? 0.45 : 0.2)
                                        border.width: 1
                                        border.color: Kirigami.Theme.highlightColor
                                    }
                                }
                            }
                        }
                    }
                    QQC2.Label {
                        Layout.alignment: Qt.AlignHCenter
                        text: zone.text
                    }
                }
            }
        }
    }
}
