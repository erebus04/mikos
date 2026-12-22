// Software: ein Flatpak aus einer Datei (seit 0.47). Zeigt, was in der Datei steckt – Name, Fassung, Rechte außerhalb der
// Sandbox, woher Updates kommen und was das Installieren tut –, und ist zugleich die Rückfrage davor. Angesehen wird die
// Datei in mikos_cockpit_core::flatpak_file; dabei wird nichts installiert und nichts gestartet.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

Kirigami.Dialog {
    id: dialog

    // die angesehene Datei (core: FlatpakFile, dazu `updates`, `plan` und `planError`)
    property var file: ({})
    readonly property var plan: file.plan ?? ({})
    readonly property bool usable: file.plan !== undefined && file.plan !== null

    signal confirmed
    // „Bei Flathub ansehen“
    signal flathubRequested(string id)

    function tone(level) {
        return level === "bad" ? Kirigami.Theme.negativeTextColor : level === "warn" ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.positiveTextColor
    }

    function amount(bytes) {
        return bytes >= 1073741824 ? (bytes / 1073741824).toLocaleString(Qt.locale("de_DE"), "f", 1) + " GiB"
             : bytes >= 1048576 ? (bytes / 1048576).toLocaleString(Qt.locale("de_DE"), "f", bytes < 10485760 ? 1 : 0) + " MiB"
             : Math.max(1, Math.round(bytes / 1024)) + " KiB"
    }

    title: usable ? (plan.title ?? "") : "Flatpak-Datei"
    preferredWidth: Kirigami.Units.gridUnit * 32
    padding: Kirigami.Units.largeSpacing * 2
    standardButtons: Kirigami.Dialog.NoButton
    customFooterActions: [
        Kirigami.Action {
            text: "Abbrechen"
            icon.name: "dialog-cancel"
            onTriggered: dialog.close()
        },
        Kirigami.Action {
            text: "Bei Flathub ansehen"
            icon.name: "internet-services"
            visible: dialog.file.flathub === true
            onTriggered: {
                dialog.close()
                dialog.flathubRequested(dialog.file.id)
            }
        },
        Kirigami.Action {
            text: dialog.plan.confirm ?? "Installieren"
            icon.name: "dialog-ok-apply"
            enabled: dialog.usable
            onTriggered: {
                dialog.close()
                dialog.confirmed()
            }
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing * 1.5

            AppIcon {
                Layout.alignment: Qt.AlignTop
                file: dialog.file.icon ?? ""
                name: dialog.file.name ?? ""
                size: Kirigami.Units.iconSizes.large
                changing: true
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    Kirigami.Heading {
                        Layout.maximumWidth: Kirigami.Units.gridUnit * 16
                        level: 2
                        elide: Text.ElideRight
                        text: dialog.file.name ?? ""
                    }
                    Chip {
                        visible: (dialog.file.version ?? "").length > 0
                        text: dialog.file.version ?? ""
                        tone: Kirigami.Theme.disabledTextColor
                    }
                    Chip {
                        visible: dialog.file.installed === true
                        text: dialog.file.same ? "schon installiert"
                            : "installiert" + ((dialog.file.installedVersion ?? "").length > 0 ? ": " + dialog.file.installedVersion : "")
                        tone: dialog.file.older ? Kirigami.Theme.neutralTextColor : Kirigami.Theme.positiveTextColor
                    }
                    Item {
                        Layout.fillWidth: true
                    }
                }
                BodyText {
                    visible: text.length > 0
                    textFormat: Text.PlainText
                    text: dialog.file.summary ?? ""
                }
                BodyText {
                    color: Kirigami.Theme.disabledTextColor
                    textFormat: Text.PlainText
                    text: (dialog.file.fileName ?? "") + " · " + dialog.amount(dialog.file.size ?? 0) + " · " + (dialog.file.id ?? "")
                }
            }
        }
        BodyText {
            visible: (dialog.file.planError ?? "").length > 0
            color: Kirigami.Theme.neutralTextColor
            textFormat: Text.PlainText
            text: dialog.file.planError ?? ""
        }
        BodyText {
            visible: dialog.file.older === true
            color: Kirigami.Theme.neutralTextColor
            text: "Die Datei ist älter als die installierte Fassung – das wäre ein Schritt zurück."
        }

        Kirigami.Separator {
            Layout.fillWidth: true
        }
        QQC2.Label {
            font.weight: Font.DemiBold
            text: "Rechte außerhalb der Sandbox"
        }
        Repeater {
            model: dialog.file.rights ?? []

            delegate: RowLayout {
                id: rightRow

                required property var modelData

                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing

                Rectangle {
                    Layout.alignment: Qt.AlignTop
                    Layout.topMargin: Kirigami.Units.smallSpacing * 1.5
                    implicitWidth: Kirigami.Units.smallSpacing * 2
                    implicitHeight: implicitWidth
                    radius: width / 2
                    color: dialog.tone(rightRow.modelData.level)
                }
                BodyText {
                    textFormat: Text.PlainText
                    color: rightRow.modelData.level === "ok" ? Kirigami.Theme.textColor : dialog.tone(rightRow.modelData.level)
                    text: rightRow.modelData.text
                }
            }
        }
        BodyText {
            visible: (dialog.file.rights ?? []).length === 0
            color: Kirigami.Theme.disabledTextColor
            text: dialog.file.rightsKnown ? "Keine – die App bleibt ganz in ihrer Sandbox."
                                          : "Die Datei ist nur ein Verweis und nennt sie nicht. Nach dem Installieren zeigt sie „flatpak info --show-permissions“."
        }

        Kirigami.Separator {
            Layout.fillWidth: true
        }
        BodyText {
            textFormat: Text.PlainText
            text: dialog.file.updates ?? ""
        }
        BodyText {
            visible: dialog.file.flathub === true
            color: Kirigami.Theme.positiveTextColor
            text: "Diese App gibt es auch bei Flathub – von dort bekommt sie Updates von selbst."
        }
        BodyText {
            visible: dialog.usable
            color: Kirigami.Theme.disabledTextColor
            textFormat: Text.PlainText
            text: (dialog.plan.lines ?? []).map(l => "•  " + l).join("\n") + "\n\n" + (dialog.plan.note ?? "") + " Danach fragt das System nach dem Passwort eines Verwalters."
        }
        BodyText {
            visible: dialog.usable
            color: Kirigami.Theme.disabledTextColor
            text: "Nur installieren, was aus einer Quelle stammt, der du traust."
        }
    }
}
