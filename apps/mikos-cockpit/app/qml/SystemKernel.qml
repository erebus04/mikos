// System-Seite, Teil „Kernel & Start“ (seit 0.42 in zwei Abschnitten): die Kernel, und wie das Bootmenü startet.
// Ausgelagert aus SystemPage.qml (dort stehen Stand, Rückfrage und Selbsttest); `page` ist die Seite.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

// sehr breites Fenster: die Abschnitte zu zweit nebeneinander (SystemPage: wide)
GridLayout {
    id: part

    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page

    Layout.fillWidth: true
    Layout.alignment: Qt.AlignTop
    visible: page.part === "kernel"
    columns: page.wide ? 2 : 1
    rowSpacing: Kirigami.Units.largeSpacing
    columnSpacing: Kirigami.Units.largeSpacing
    uniformCellWidths: true

    // --- Kernel --------------------------------------------------------------------------------
    PageSection {
        fill: part.columns > 1
        heading: "Kernel"
        iconName: "run-build"
        iconFallback: "system-run"

        Repeater {
            model: page.kernels.installed

            delegate: RowLayout {
                id: kernelRow

                required property var modelData

                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                QQC2.Label {
                    // so breit wie der Text, in einer schmalen Karte gekürzt. Aufgerundet: Die Textbreite ist selten
                    // eine ganze Zahl, die Anordnung vergibt ganze Pixel – ohne das Aufrunden fehlte dem Text ein
                    // Bruchteil, und er wurde trotz freiem Platz gekürzt („6.18.68…“, gesehen am 17.12.2026).
                    Layout.fillWidth: true
                    Layout.maximumWidth: Math.ceil(implicitWidth)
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
                Chip {
                    visible: kernelRow.modelData.bootDefault
                    tone: Kirigami.Theme.linkColor
                    text: "Standard"
                }
                Chip {
                    visible: page.boot.state === "ok" && !kernelRow.modelData.inBootMenu
                    tone: Kirigami.Theme.negativeTextColor
                    text: "fehlt im Bootmenü"
                }
                Item {
                    Layout.fillWidth: true
                }
                PillButton {
                    visible: page.boot.state === "ok" && !kernelRow.modelData.inBootMenu && kernelRow.modelData.kind.length > 0
                             && page.can.change
                    enabled: page.changeable
                    flat: true
                    icon.name: "list-add"
                    text: "Ins Bootmenü"
                    onClicked: page.ask("bootmenue-eintragen", [kernelRow.modelData.kind])
                }
                PillButton {
                    visible: kernelRow.modelData.removable && page.can.change
                    enabled: page.changeable
                    flat: true
                    icon.name: "edit-delete-remove"
                    text: "Entfernen"
                    onClicked: page.ask("kernel-entfernen", [kernelRow.modelData.kind])
                }
            }
        }
        BodyText {
            visible: page.kernels.installed.length === 0
            color: Kirigami.Theme.disabledTextColor
            text: "Keine Kernel-Pakete gefunden (unter /usr/lib/modules steht keiner)."
        }
        BodyText {
            visible: page.kernels.installed.length > 0 && !page.kernels.lts
            color: Kirigami.Theme.neutralTextColor
            text: "Kein Reserve-Kernel installiert. Ein zweiter Kernel mit Langzeitpflege (linux-lts) "
                  + "steht im Bootmenü zur Wahl, falls nach einem Update der neue Kernel nicht startet."
        }
        BodyText {
            visible: page.kernels.installed.some(k => k.removable)
            color: Kirigami.Theme.disabledTextColor
            text: "Der laufende Kernel und der letzte bleiben immer."
        }
        // Weitere Kernel: je eine Zeile mit Bezeichnung, einem Satz dazu und dem Knopf
        Repeater {
            model: page.can.change ? page.kernels.offer : []

            delegate: SysItemRow {
                id: offerRow

                required property var modelData

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    QQC2.Label {
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                        font.weight: Font.DemiBold
                        text: "Weiterer Kernel: " + offerRow.modelData.label + "  ·  " + offerRow.modelData.package
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.disabledTextColor
                        text: offerRow.modelData.hint + " Steht danach im Bootmenü zur Wahl."
                    }
                }
                PillButton {
                    Layout.alignment: Qt.AlignVCenter
                    enabled: page.changeable
                    icon.name: "list-add"
                    text: "Installieren"
                    onClicked: page.ask("kernel-installieren", [offerRow.modelData.kind])
                }
            }
        }
        // eine Paketquelle von Liquorix, die niemand mehr braucht
        RowLayout {
            Layout.fillWidth: true
            visible: page.can.change && page.kernels.liquorixLeftover

            BodyText {
                color: Kirigami.Theme.neutralTextColor
                text: "Die Paketquelle von Liquorix ist noch eingetragen, aber kein Liquorix-Kernel installiert."
            }
            PillButton {
                enabled: page.changeable
                icon.name: "edit-delete-remove"
                text: "Austragen"
                onClicked: page.ask("liquorix-entfernen", [])
            }
        }
    }

    // --- Start: Bootmenü und Firmware ------------------------------------------------------------
    PageSection {
        fill: part.columns > 1
        heading: "Start"
        iconName: "system-reboot"

        BodyText {
            visible: page.boot.state === "ok"
            text: "Ohne Wahl startet "
                  + (page.boot.rememberLast ? "der zuletzt gewählte Eintrag"
                     : (page.boot.defaultKernel.length > 0 ? page.boot.defaultKernel : "kein Kernel dieses Systems"))
                  + (page.boot.timeout.length > 0 && page.boot.timeout !== "0" ? " – nach " + page.boot.timeout + " Sekunden" : "") + "."
        }
        BodyText {
            visible: page.boot.state !== "" && page.boot.state !== "kein" && page.boot.note.length > 0
            color: Kirigami.Theme.neutralTextColor
            text: page.boot.note
        }
        // die Einstellungen in einem Raster: links die Bezeichnung, daneben Feld und Knopf – in einer Flucht
        GridLayout {
            Layout.fillWidth: true
            columns: 4
            columnSpacing: Kirigami.Units.smallSpacing
            rowSpacing: Kirigami.Units.smallSpacing

            // Standard-Kernel
            QQC2.Label {
                visible: defaultBox.visible
                text: "Standard-Kernel:"
            }
            QQC2.ComboBox {
                id: defaultBox

                Layout.fillWidth: true
                Layout.maximumWidth: Kirigami.Units.gridUnit * 16
                visible: page.boot.state === "ok" && page.boot.settable && page.can.change && page.bootChoices.length > 0
                model: page.bootChoices
                textRole: "text"
                currentIndex: page.bootChoiceIndex
                displayText: currentIndex < 0 ? "zuletzt gewählter Eintrag" : currentText
                Accessible.name: "Standard-Kernel"

                // nach jedem Einlesen wieder den tatsächlichen Stand zeigen
                Connections {
                    target: page.backend

                    function onStateJsonChanged() {
                        defaultBox.currentIndex = Qt.binding(() => page.bootChoiceIndex)
                    }
                }
            }
            PillButton {
                visible: defaultBox.visible
                enabled: page.changeable && defaultBox.currentIndex >= 0 && !page.bootChoices[defaultBox.currentIndex].current
                icon.name: "dialog-ok-apply"
                text: "Übernehmen"
                tip: "Diesen Kernel startet Limine, wenn im Bootmenü niemand etwas wählt"
                onClicked: page.ask("standard-kernel", [page.bootChoices[defaultBox.currentIndex].kind])
            }
            Item {
                visible: defaultBox.visible
                Layout.fillWidth: true
            }

            // Wartezeit (seit 0.41)
            QQC2.Label {
                visible: timeoutBox.visible
                text: "Wartezeit im Bootmenü:"
            }
            QQC2.ComboBox {
                id: timeoutBox

                readonly property int current: page.boot.timeouts.indexOf(parseInt(page.boot.timeout))

                Layout.fillWidth: true
                Layout.maximumWidth: Kirigami.Units.gridUnit * 16
                visible: page.boot.state === "ok" && page.boot.adjustable && page.can.change && page.boot.timeouts.length > 0
                model: page.boot.timeouts.map(t => t === 1 ? "1 Sekunde" : t + " Sekunden")
                currentIndex: current
                displayText: currentIndex < 0 ? (page.boot.timeout.length > 0 ? page.boot.timeout + " Sekunden" : "nicht gesetzt") : currentText
                Accessible.name: "Wartezeit im Bootmenü"

                Connections {
                    target: page.backend

                    function onStateJsonChanged() {
                        timeoutBox.currentIndex = Qt.binding(() => timeoutBox.current)
                    }
                }
            }
            PillButton {
                visible: timeoutBox.visible
                enabled: page.changeable && timeoutBox.currentIndex >= 0 && timeoutBox.currentIndex !== timeoutBox.current
                icon.name: "dialog-ok-apply"
                text: "Übernehmen"
                tip: "So lange zeigt Limine bei jedem Start das Bootmenü, bevor der Standard-Eintrag startet"
                onClicked: page.ask("bootmenue-wartezeit", [String(page.boot.timeouts[timeoutBox.currentIndex])])
            }
            Item {
                visible: timeoutBox.visible
                Layout.fillWidth: true
            }

            // Snapshots im Bootmenü (seit 0.41)
            QQC2.Label {
                visible: snapEntriesBox.visible
                text: "Snapshots im Bootmenü, höchstens:"
            }
            QQC2.SpinBox {
                id: snapEntriesBox

                visible: page.boot.snapshotEntries > 0 && page.can.change
                from: 3
                to: 10
                value: page.boot.snapshotEntries
                Accessible.name: "Höchstzahl der Snapshots im Bootmenü"

                Connections {
                    target: page.backend

                    function onStateJsonChanged() {
                        snapEntriesBox.value = page.boot.snapshotEntries
                    }
                }
            }
            PillButton {
                visible: snapEntriesBox.visible
                enabled: page.changeable && snapEntriesBox.value !== page.boot.snapshotEntries
                icon.name: "dialog-ok-apply"
                text: "Übernehmen"
                tip: "Wie viele der jüngsten Snapshots sich beim Start wählen lassen – nicht, wie viele es gibt"
                onClicked: page.ask("bootmenue-snapshots", [String(snapEntriesBox.value)])
            }
            Item {
                visible: snapEntriesBox.visible
                Layout.fillWidth: true
            }
        }
        // Neustart in die Firmware-Einstellungen (seit 0.41)
        RowLayout {
            Layout.fillWidth: true
            visible: page.boot.firmwareSetup && page.can.change
            spacing: Kirigami.Units.smallSpacing

            BodyText {
                text: "Einstellungen der Firmware (BIOS/UEFI): Der Rechner startet neu und öffnet sie einmalig – ohne die richtige Taste "
                      + "beim Einschalten treffen zu müssen."
            }
            PillButton {
                enabled: page.changeable
                icon.name: "system-reboot"
                text: "Neu starten ins UEFI"
                onClicked: page.ask("firmware-neustart", [])
            }
        }
    }
}
