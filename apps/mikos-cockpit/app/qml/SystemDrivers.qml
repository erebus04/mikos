// System-Seite, Teil „Grafik und Treiber“. Ausgelagert aus SystemPage.qml (dort stehen Stand, Rückfrage
// und Selbsttest); `page` ist die Seite.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

PageSection {
    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page

    visible: page.part === "hardware"
    heading: "Hardware und Treiber"
    iconName: "cs-drivers"
    iconFallback: "video-display"

    BodyText {
        visible: page.drivers.gpus.length === 0
        color: Kirigami.Theme.disabledTextColor
        text: "Keine Grafikkarte gefunden."
    }
    Repeater {
        model: page.drivers.gpus

        delegate: SysItemBlock {
            id: gpu

            required property var modelData

            BodyText {
                font.weight: Font.DemiBold
                text: gpu.modelData.vendor + " " + gpu.modelData.name
            }
            BodyText {
                color: gpu.modelData.driver.length > 0 ? Kirigami.Theme.textColor : Kirigami.Theme.negativeTextColor
                text: (gpu.modelData.driver.length > 0 ? "Treiber im Kernel: " + gpu.modelData.driver : "Kein Treiber geladen")
                      + " · " + gpu.modelData.ids + (gpu.modelData.primary ? " · startet den Bildschirm" : "")
            }
            Flow {
                Layout.fillWidth: true
                Layout.preferredWidth: 0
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
        }
    }
    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: page.drivers.nvidiaMissing.length > 0
        type: Kirigami.MessageType.Warning
        text: "Zum NVIDIA-Treiber fehlt das Kernel-Modul für: " + page.drivers.nvidiaMissing.join(", ")
              + ". Mit diesem Kernel startet die grafische Oberfläche dann ohne NVIDIA-Treiber."
              + (page.drivers.nvidiaMissing.length > page.drivers.nvidiaFix.length
                 ? " Für Kernel außer linux und linux-lts gibt es kein fertiges Modul; dort ginge NVIDIA nur über DKMS "
                   + "(nvidia-open-dkms statt nvidia-open und nvidia-open-lts)."
                 : "")
        actions: page.can.change && page.drivers.nvidiaFix.length > 0 ? [nvidiaAction] : []

        Kirigami.Action {
            id: nvidiaAction

            text: "Modul installieren"
            icon.name: "list-add"
            enabled: page.changeable
            onTriggered: page.ask("kernel-installieren", [page.drivers.nvidiaFix[0]])
        }
    }
    // WLAN und Bluetooth: die Geräte und ihr Treiber im Kernel
    BodyText {
        visible: page.loaded
        text: "WLAN: " + (page.hardware.wifi.length === 0 ? "keins gefunden"
              : page.hardware.wifi.map(r => r.name + (r.driver.length > 0 ? " (" + r.driver + ")" : "")).join(", "))
              + " · Bluetooth: " + (page.hardware.bluetooth.length === 0 ? "keins gefunden"
              : page.hardware.bluetooth.map(r => r.name + (r.driver.length > 0 ? " (" + r.driver + ")" : "")).join(", "))
    }
    // Was für die Geräte zusätzlich gebraucht wird (Hardware-Regeln): je Regel eine Zeile
    Kirigami.Separator {
        Layout.fillWidth: true
        visible: page.hardware.items.length > 0
    }
    BodyText {
        visible: page.hardware.items.length > 0
        color: Kirigami.Theme.disabledTextColor
        text: "Erkannt (Firmware, Pakete und Dienste zur Hardware):"
    }
    Repeater {
        model: page.hardware.items

        delegate: SysItemRow {
            id: hwItem

            required property var modelData

            Chip {
                tone: hwItem.modelData.ok ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.neutralTextColor
                text: hwItem.modelData.ok ? "eingerichtet" : "fehlt"
            }
            BodyText {
                Layout.fillWidth: true
                text: hwItem.modelData.area + " – " + hwItem.modelData.name
                      + (hwItem.modelData.ok ? "" : ": " + hwItem.modelData.missing.join("; "))
            }
        }
    }
    PillButton {
        visible: page.can.change && page.hardwareMissing.length > 0
        enabled: page.changeable
        icon.name: "list-add"
        text: page.hardwareMissing.length === 1 ? "Einrichten" : "Alles einrichten (" + page.hardwareMissing.length + ")"
        onClicked: page.ask("hardware-einrichten", [])
    }
    BodyText {
        visible: page.loaded && !page.hardware.rules
        color: Kirigami.Theme.neutralTextColor
        text: "Die Hardware-Regeln fehlen (/usr/lib/mikos-cockpit/hardware-regeln) – mikos-cockpit neu installieren."
    }
    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: page.hardware.firmwareMissing.length > 0
        type: Kirigami.MessageType.Warning
        text: "Der Kernel konnte diese Firmware beim Start nicht laden: " + page.hardware.firmwareMissing.join(", ")
              + ". Meist hilft „System aktualisieren“ (linux-firmware); fehlt sie danach weiter, gibt es sie in Arch nicht."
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
}
