// System-Seite, Teil „Hardware“: Ruhezustand (seit 0.41). Ausgelagert aus SystemPage.qml; `page` ist die Seite.
// Gelesen wird in mikos_cockpit_core::hibernate; eingerichtet über system-aendern (ruhezustand an|aus).
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

SysSection {
    id: section

    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page
    readonly property var sleep: page.hibernate

    visible: page.part === "hardware" && sleep.state.length > 0
    heading: "Ruhezustand"
    iconName: "system-suspend-hibernate"
    iconFallback: "system-suspend"

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        SysLine {
            font.weight: Font.DemiBold
            text: section.sleep.state === "an" ? "Eingerichtet" + (section.sleep.swapBytes > 0 ? " – Auslagerungsdatei mit " + page.human(section.sleep.swapBytes) : "")
                : section.sleep.state === "aus" ? "Nicht eingerichtet"
                : section.sleep.state === "fremd" ? "Nicht über MikOS Cockpit eingerichtet" : "Hier nicht möglich"
        }
        PillButton {
            visible: page.can.change && section.sleep.state === "aus"
            enabled: page.changeable
            icon.name: "list-add"
            text: "Einrichten …"
            onClicked: page.ask("ruhezustand", ["an"])
        }
        PillButton {
            visible: page.can.change && section.sleep.state === "an"
            enabled: page.changeable
            flat: true
            icon.name: "edit-delete-remove"
            text: "Entfernen …"
            onClicked: page.ask("ruhezustand", ["aus"])
        }
    }
    SysLine {
        visible: section.sleep.note.length > 0
        color: section.sleep.state === "nein" ? Kirigami.Theme.disabledTextColor : Kirigami.Theme.neutralTextColor
        text: section.sleep.note
    }
    SysLine {
        visible: section.sleep.state === "aus"
        text: "Im Ruhezustand schreibt der Rechner die laufende Sitzung auf die Platte und schaltet ganz aus – er braucht dann keinen Strom, und beim "
              + "Einschalten ist alles wieder da. Dafür legt MikOS Cockpit eine Auslagerungsdatei mit " + section.sleep.ramGib + " GiB an (so groß wie der Arbeitsspeicher)."
    }
    RowLayout {
        Layout.fillWidth: true
        visible: section.sleep.state === "an" || section.sleep.state === "fremd"
        spacing: Kirigami.Units.smallSpacing

        SysLine {
            text: "„Ruhezustand“ steht im Menü zum Ausschalten. Ob das Notebook beim Zuklappen oder nach einer Weile im Standby von selbst in den Ruhezustand geht, "
                  + "stellst du in den Systemeinstellungen unter Energieverwaltung ein („Beim Schlafen: Standby, dann Ruhezustand“)."
        }
        PillButton {
            icon.name: "preferences-system-power-management"
            text: "Energieverwaltung öffnen"
            onClicked: {
                if (!page.backend.openSettings("energie")) {
                    page.showText("Energieverwaltung", "", "Die Systemeinstellungen ließen sich nicht öffnen. Die Einstellung steht dort unter „Energieverwaltung“.")
                }
            }
        }
    }
    SysLine {
        visible: section.sleep.state === "an" || section.sleep.state === "aus"
        color: Kirigami.Theme.disabledTextColor
        text: "Das Aufwachen dauert länger als aus dem Standby (so lange wie ein Start, plus das Einlesen). Mit verschlüsselter Platte fragt der Start wie immer "
              + "nach dem Kennwort. Mit Secure Boot sperrt der Kernel den Ruhezustand."
    }
}
