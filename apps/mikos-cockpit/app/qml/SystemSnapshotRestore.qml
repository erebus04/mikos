// System-Seite, Teil „zu einem früheren Stand zurückgehen“. Ausgelagert aus SystemPage.qml (dort stehen Stand, Rückfrage
// und Selbsttest); `page` ist die Seite.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

PageSection {
    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page

    visible: page.part === "snapshots" && page.snaps.state === "ok"
    heading: "Zu einem früheren Stand zurückgehen"
    iconName: "edit-undo"
    iconFallback: "go-previous"

    BodyText {
        text: "Startet der Rechner noch: „Wiederherstellen“ öffnet das Werkzeug von Limine (limine-snapper-restore). "
              + "Es zeigt die Snapshots, fragt nach und sichert vorher den jetzigen Stand als eigenen Snapshot – "
              + "so lässt sich auch das Zurückgehen wieder zurücknehmen. Danach neu starten."
    }
    BodyText {
        readonly property int offered: (page.boot.snapshots ?? []).length

        text: "Startet er nicht mehr: im Bootmenü unter „Snapshots“ einen Stand wählen ("
              + (offered === 0 ? "zurzeit steht dort keiner" : offered === 1 ? "einer steht dort zur Wahl" : offered + " stehen dort zur Wahl")
              + "). Läuft er daraus, hier oder über die Meldung auf dem Bildschirm „Wiederherstellen“ wählen."
    }
    BodyText {
        color: Kirigami.Theme.disabledTextColor
        text: "Zurück geht das System mit seinen Programmen und den passenden Kerneln. Deine Dateien in /home bleiben, wie sie sind."
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        PillButton {
            enabled: page.snaps.restore && page.snapItems.length > 0 && !page.backend.working
            icon.name: "edit-undo"
            text: "Wiederherstellen …"
            onClicked: {
                page.planError = page.backend.openRestore() ? "" : "Das Werkzeug limine-snapper-restore ließ sich nicht starten."
            }
        }
        BodyText {
            visible: !page.snaps.restore
            color: Kirigami.Theme.disabledTextColor
            text: "Das Werkzeug fehlt (Paket limine-snapper-sync)."
        }
    }
}
