// System-Seite, Teil „Energie und Akku“. Ausgelagert aus SystemPage.qml (dort stehen Stand, Rückfrage
// und Selbsttest); `page` ist die Seite.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

SysSection {
    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page

    visible: page.part === "hardware" && page.power.battery
    heading: "Energie und Akku"
    iconName: "battery-good"
    iconFallback: "battery"

    Repeater {
        model: page.power.batteries

        delegate: ColumnLayout {
            id: bat

            required property var modelData

            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                QQC2.Label {
                    font.weight: Font.DemiBold
                    text: "Akku" + (page.power.batteries.length > 1 ? " " + bat.modelData.name : "")
                          + (bat.modelData.percent >= 0 ? ": " + bat.modelData.percent + " %" : "")
                }
                SysChip {
                    visible: bat.modelData.status.length > 0
                    text: bat.modelData.status
                    tone: Kirigami.Theme.disabledTextColor
                }
                Item {
                    Layout.fillWidth: true
                }
            }
            SysLine {
                visible: text.length > 0
                color: Kirigami.Theme.disabledTextColor
                text: [bat.modelData.health >= 0 ? "Zustand " + bat.modelData.health + " % der Kapazität im Neuzustand"
                           + (bat.modelData.full.length > 0 && bat.modelData.design.length > 0
                              ? " (" + bat.modelData.full + " von " + bat.modelData.design + " Wh)" : "") : "",
                       bat.modelData.cycles > 0 ? bat.modelData.cycles + " Ladezyklen" : "",
                       (bat.modelData.maker + " " + bat.modelData.model).trim()].filter(t => t.length > 0).join(" · ")
            }
        }
    }

    // Wer die Energie verwaltet
    SysItemBlock {
        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                font.weight: Font.DemiBold
                text: "Energieverwaltung"
            }
            SysChip {
                text: page.power.manager === "tlp" ? "TLP " + page.power.version
                      : page.power.manager === "standard" ? "Standard" : "keine"
                tone: page.power.manager.length > 0 ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.neutralTextColor
            }
            Item {
                Layout.fillWidth: true
            }
            PillButton {
                visible: page.can.change && (page.power.manager !== "tlp" || page.power.switcherMissing)
                enabled: page.changeable
                icon.name: "battery-profile-powersave"
                text: page.power.switcherMissing ? "TLP vervollständigen" : "Auf TLP umstellen"
                onClicked: page.ask("energie", ["tlp"])
            }
            PillButton {
                visible: page.can.change && page.power.manager === "tlp"
                enabled: page.changeable
                icon.name: "edit-undo"
                text: "Zurück zum Standard"
                onClicked: page.ask("energie", ["standard"])
            }
        }
        SysLine {
            text: page.power.manager === "tlp"
                ? "TLP spart auch im Leerlauf und wechselt je nach Netz- oder Akkubetrieb selbst das Profil. Die Energieprofile stehen weiter im Akku-Symbol."
                : page.power.manager === "standard"
                  ? "Die Energieprofile von Plasma (power-profiles-daemon): Sparsam, Ausgeglichen, Leistung – im Akku-Symbol."
                  : "Weder power-profiles-daemon noch TLP sind installiert – im Akku-Symbol fehlt die Auswahl der Energieprofile."
        }
        SysLine {
            visible: page.power.manager !== "tlp"
            color: Kirigami.Theme.disabledTextColor
            text: "Auf Wunsch: TLP. Es stellt mehr ein (auch USB und Geräte im Rechner) und kann die Ladegrenze setzen, wo das Gerät sie anbietet."
        }
        SysLine {
            visible: page.power.switcherMissing
            color: Kirigami.Theme.neutralTextColor
            text: "TLP ist installiert, aber tlp-pd fehlt – im Akku-Symbol gibt es keine Energieprofile."
        }
    }

    // Ladegrenze
    SysItemBlock {
        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                font.weight: Font.DemiBold
                text: "Ladegrenze"
            }
            SysChip {
                readonly property int stop: page.power.batteries.length > 0 ? page.power.batteries[0].stop : -1

                text: !page.power.limit ? "nicht möglich" : stop > 0 && stop < 100 ? "bis " + stop + " %" : "keine"
                tone: !page.power.limit ? Kirigami.Theme.disabledTextColor
                      : stop > 0 && stop < 100 ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.neutralTextColor
            }
            Item {
                Layout.fillWidth: true
            }
        }
        SysLine {
            visible: page.power.limitNote.length > 0
            text: page.power.limitNote
        }
        SysLine {
            visible: page.power.firmwareSetting.length > 0
            color: Kirigami.Theme.disabledTextColor
            text: "Im BIOS: " + page.power.firmwareSetting
                  + (page.power.firmwareValue.length > 0 ? " = " + page.power.firmwareValue : "")
        }
        SysLine {
            visible: page.power.limit && page.power.manager === "tlp"
            text: "Wer meist am Netz arbeitet, schont den Akku mit einer Grenze. Nicht jedes Gerät nimmt jeden Wert an."
        }
        Flow {
            Layout.fillWidth: true
            Layout.preferredWidth: 0
            visible: page.power.limit && page.power.manager === "tlp" && page.can.change
            spacing: Kirigami.Units.smallSpacing

            Repeater {
                model: [60, 80, 90, 100]

                delegate: PillButton {
                    required property int modelData
                    readonly property int saved: page.power.savedStop > 0 ? page.power.savedStop : 100

                    enabled: page.changeable && saved !== modelData
                    highlighted: saved === modelData
                    text: modelData === 100 ? "Voll laden (keine Grenze)" : "Bis " + modelData + " %"
                    onClicked: page.ask("ladegrenze", [String(modelData)])
                }
            }
            PillButton {
                visible: page.power.savedStop > 0 && page.power.savedStop < 100
                enabled: page.changeable
                icon.name: "battery-full-charging"
                text: "Einmal voll laden"
                onClicked: page.ask("vollladen", [])
            }
        }
    }
}
