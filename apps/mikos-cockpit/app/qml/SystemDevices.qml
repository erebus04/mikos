// System-Seite, Teil „Geräte-Check“ (seit 0.49): Funktionieren Netz, Ton, Mikrofon, Kamera und Bildschirme, und welches
// USB-Gerät meldet sich ab? Gelesen wird in app/src/devices.rs bzw. mikos_cockpit_core::devices; `page` ist die Seite.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

ColumnLayout {
    id: part

    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page
    readonly property DeviceCheck check: page.devices
    readonly property bool loaded: check.stateJson.length > 0
    readonly property var stand: JSON.parse(loaded ? check.stateJson : "{\"checks\":[],\"usb\":[],\"journal\":true,\"controllerDied\":0}")
    // der Verlauf dieses Geräts ist aufgeklappt (Kennung und Anschluss)
    property string open: ""
    property string askedKind
    property var askedDevice: ({})
    property var askedPlan: ({})

    readonly property var icons: ({ "wlan": "network-wireless", "lan": "network-wired", "bluetooth": "network-bluetooth", "ton": "audio-volume-high",
                                    "mikrofon": "audio-input-microphone", "kamera": "camera-web", "bildschirm": "video-display", "dock": "computer" })

    function tone(level) {
        return level === "gut" ? Kirigami.Theme.positiveTextColor : level === "hinweis" ? Kirigami.Theme.neutralTextColor
             : level === "fehlt" ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.disabledTextColor
    }
    function word(level) {
        return level === "gut" ? "in Ordnung" : level === "hinweis" ? "prüfen" : level === "fehlt" ? "fehlt" : ""
    }

    // Erst zeigen, dann tun
    function ask(kind, device) {
        const plan = JSON.parse(check.planFor(kind, device.id, device.path))
        check.dismissResult()
        askedKind = kind
        askedDevice = device
        askedPlan = plan.ok ? plan : { title: "Das geht gerade nicht", lines: [], note: plan.error, confirm: "" }
        usbDialog.open()
    }

    visible: page.part === "hardware"
    Layout.fillWidth: true
    Layout.alignment: Qt.AlignTop
    spacing: Kirigami.Units.largeSpacing

    PageSection {
        heading: "Geräte-Check"
        iconName: "computer"
        iconFallback: "video-display"

        BodyText {
            visible: !part.loaded
            color: Kirigami.Theme.disabledTextColor
            text: "Wird gelesen …"
        }
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: part.check.working
            type: Kirigami.MessageType.Information
            text: (part.askedPlan.title ?? "").replace(/\?$/, "") + " …"
        }
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: !part.check.working && part.check.resultText.length > 0
            type: part.check.resultOk ? Kirigami.MessageType.Positive : Kirigami.MessageType.Error
            text: part.check.resultText
            showCloseButton: true
            onVisibleChanged: {
                if (!visible && !part.check.working) {
                    part.check.dismissResult()
                }
            }
        }
        Repeater {
            model: part.stand.checks

            delegate: SysItemRow {
                id: row

                required property var modelData

                Kirigami.Icon {
                    Layout.rightMargin: Kirigami.Units.smallSpacing
                    implicitWidth: Kirigami.Units.iconSizes.smallMedium
                    implicitHeight: Kirigami.Units.iconSizes.smallMedium
                    source: part.icons[row.modelData.kind] ?? "computer"
                    isMask: true
                    color: Kirigami.Theme.textColor
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    BodyText {
                        font.weight: Font.DemiBold
                        text: row.modelData.name
                    }
                    BodyText {
                        color: Kirigami.Theme.disabledTextColor
                        textFormat: Text.PlainText
                        text: row.modelData.detail
                    }
                    // der Pegel während der Probe
                    RowLayout {
                        Layout.fillWidth: true
                        Layout.topMargin: Kirigami.Units.smallSpacing
                        visible: row.modelData.kind === "mikrofon" && (part.check.micRunning || part.check.micPeak > 0)
                        spacing: Kirigami.Units.largeSpacing

                        QQC2.ProgressBar {
                            Layout.fillWidth: true
                            Layout.maximumWidth: Kirigami.Units.gridUnit * 14
                            value: part.check.micRunning ? part.check.micLevel : part.check.micPeak
                            Accessible.name: "Pegel des Mikrofons"
                        }
                        QQC2.Label {
                            text: part.check.micRunning ? "Sprich jetzt …" : part.check.micPeak > 0.35 ? "Dein Mikrofon hört dich." : "Kaum etwas zu hören – Lautstärke der Aufnahme prüfen."
                        }
                    }
                }
                Chip {
                    text: part.word(row.modelData.level)
                    tone: part.tone(row.modelData.level)
                }
                PillButton {
                    visible: ["ton", "mikrofon", "kamera"].includes(row.modelData.kind) && row.modelData.level !== "fehlt" && row.modelData.level !== "info"
                    enabled: row.modelData.kind === "ton" ? !part.check.tonePlaying : row.modelData.kind === "mikrofon" ? !part.check.micRunning : true
                    text: row.modelData.kind === "ton" ? "Testton" : row.modelData.kind === "mikrofon" ? "Pegel testen" : "Bild zeigen"
                    tip: row.modelData.kind === "ton" ? "Spielt einen Ton, erst links, dann rechts" : row.modelData.kind === "mikrofon" ? "Misst acht Sekunden lang, wie laut es ist; gespeichert wird nichts" : "Zeigt das Bild der Kamera; aufgenommen wird nichts"
                    onClicked: {
                        if (row.modelData.kind === "ton") {
                            part.check.playTone()
                        } else if (row.modelData.kind === "mikrofon") {
                            part.check.testMic()
                        } else {
                            cameraDialog.open()
                        }
                    }
                }
            }
        }
    }

    PageSection {
        visible: part.loaded
        heading: "USB-Geräte"
        iconName: "drive-removable-media-usb"
        iconFallback: "computer"

        BodyText {
            visible: part.stand.usb.length === 0
            color: Kirigami.Theme.disabledTextColor
            text: "Kein USB-Gerät angeschlossen."
        }
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: part.stand.controllerDied > 0
            type: Kirigami.MessageType.Warning
            text: "Der USB-Baustein des Rechners selbst ist " + part.page.dayTime(part.stand.controllerDied) + " ausgefallen. Dann sind alle USB-Geräte auf einmal weg. "
                  + "Hilft ein Neustart nur vorübergehend, vergleiche mit dem anderen Kernel (linux-lts im Bootmenü) und sieh nach Firmware-Updates."
        }
        BodyText {
            visible: !part.stand.journal
            color: Kirigami.Theme.disabledTextColor
            text: "Das Protokoll des Kernels ist für dich nicht lesbar – ob sich ein Gerät abgemeldet hat, lässt sich deshalb nicht sagen."
        }
        Repeater {
            model: part.stand.usb

            delegate: SysItemBlock {
                id: usb

                required property var modelData
                readonly property string key: modelData.id + " " + modelData.path
                readonly property bool opened: part.open === key

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        BodyText {
                            font.weight: Font.DemiBold
                            textFormat: Text.PlainText
                            text: usb.modelData.name
                        }
                        BodyText {
                            color: Kirigami.Theme.disabledTextColor
                            textFormat: Text.PlainText
                            text: usb.modelData.via + (usb.modelData.drops === 0 ? "" : " · in 7 Tagen " + usb.modelData.drops + "-mal abgemeldet")
                                  + (usb.modelData.saving ? " · Stromsparen an" : usb.modelData.awake ? " · Stromsparen aus" : "")
                        }
                    }
                    Chip {
                        visible: usb.modelData.level !== "gut"
                        text: usb.modelData.level === "fehlt" ? "fehlt" : usb.modelData.present ? "auffällig" : "abgezogen"
                        tone: part.tone(usb.modelData.level)
                    }
                    PillButton {
                        visible: usb.modelData.history.length > 0
                        text: usb.opened ? "Verlauf schließen" : "Verlauf"
                        onClicked: part.open = usb.opened ? "" : usb.key
                    }
                }
                BodyText {
                    visible: usb.modelData.advice.length > 0
                    text: usb.modelData.advice
                }
                Flow {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 0
                    visible: part.page.can.change && (usb.modelData.level !== "gut" || usb.opened || usb.modelData.awake)
                    spacing: Kirigami.Units.smallSpacing

                    PillButton {
                        // nicht für ein abgezogenes Gerät, das nur wegen seiner Übertragungsfehler noch hier steht
                        visible: (usb.modelData.level !== "gut" || usb.opened) && (usb.modelData.present || usb.modelData.level === "fehlt")
                        enabled: !part.check.working && !part.check.busy
                        icon.name: "view-refresh"
                        text: "Neu verbinden …"
                        onClicked: part.ask("verbinden", usb.modelData)
                    }
                    PillButton {
                        visible: usb.modelData.saving && !usb.modelData.awake
                        enabled: !part.check.working && !part.check.busy
                        text: "Stromsparen ausschalten …"
                        onClicked: part.ask("wach", usb.modelData)
                    }
                    PillButton {
                        visible: usb.modelData.awake
                        enabled: !part.check.working && !part.check.busy
                        text: "Stromsparen erlauben …"
                        onClicked: part.ask("schlafen", usb.modelData)
                    }
                }
                Repeater {
                    // das Neueste zuerst
                    model: usb.opened ? usb.modelData.history.slice().reverse() : []

                    delegate: RowLayout {
                        id: entry

                        required property var modelData

                        Layout.fillWidth: true
                        Layout.leftMargin: Kirigami.Units.largeSpacing
                        spacing: Kirigami.Units.largeSpacing

                        QQC2.Label {
                            Layout.preferredWidth: Kirigami.Units.gridUnit * 9
                            color: Kirigami.Theme.disabledTextColor
                            text: part.page.dayTime(entry.modelData.when)
                        }
                        BodyText {
                            color: entry.modelData.kind === "weg" || entry.modelData.kind === "fehler" ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.textColor
                            text: entry.modelData.text
                        }
                    }
                }
            }
        }
    }

    Kirigami.PromptDialog {
        id: usbDialog

        title: part.askedPlan.title ?? ""
        subtitle: (part.askedPlan.lines ?? []).map(l => "• " + l).join("\n") + ((part.askedPlan.note ?? "").length > 0 ? "\n\n" + part.askedPlan.note : "")
                  + ((part.askedPlan.confirm ?? "").length > 0 ? "\n\nDanach fragt das System nach dem Passwort eines Verwalters." : "")
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: usbDialog.close()
            },
            Kirigami.Action {
                visible: (part.askedPlan.confirm ?? "").length > 0
                text: part.askedPlan.confirm ?? ""
                icon.name: "dialog-ok-apply"
                onTriggered: {
                    usbDialog.close()
                    part.check.run(part.askedKind, part.askedDevice.id, part.askedDevice.path)
                }
            }
        ]
    }

    Kirigami.Dialog {
        id: cameraDialog

        title: "Bild der Kamera"
        padding: Kirigami.Units.largeSpacing
        standardButtons: Kirigami.Dialog.Close

        // Nur solange der Dialog offen ist: Danach ist die Kamera wieder aus
        Item {
            implicitWidth: Kirigami.Units.gridUnit * 32
            implicitHeight: Kirigami.Units.gridUnit * 18

            Loader {
                id: cameraLoader

                anchors.fill: parent
                active: cameraDialog.visible
                source: "CameraView.qml"
            }
            QQC2.Label {
                anchors.centerIn: parent
                visible: cameraLoader.status === Loader.Error
                text: "Das Kamerabild lässt sich nicht zeigen (Paket qt6-multimedia)."
            }
        }
    }
}
