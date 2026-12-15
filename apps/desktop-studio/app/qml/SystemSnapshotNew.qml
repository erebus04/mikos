// System-Seite, Teil „einen Snapshot von Hand anlegen“. Ausgelagert aus SystemPage.qml (dort stehen Stand, Rückfrage
// und Selbsttest); `page` ist die Seite.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

SysSection {
    // die System-Seite (SystemPage.qml): ihr Stand und ihre Funktionen
    required property var page

    visible: page.part === "snapshots" && page.snaps.state === "ok" && page.can.change
    heading: "Snapshot anlegen"
    iconName: "list-add"
    iconFallback: "document-new"

    SysLine {
        color: Kirigami.Theme.disabledTextColor
        text: "Vor einem größeren Umbau von Hand: Dieser Snapshot bleibt, bis du ihn löschst."
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        QQC2.TextField {
            id: snapField

            Layout.fillWidth: true
            Layout.preferredWidth: 0
            enabled: page.changeable && page.snaps.booted === 0
            maximumLength: 80
            placeholderText: "Beschreibung, z. B. vor dem Umbau der Grafiktreiber"
            text: page.snapText
            onTextEdited: page.snapText = text
            onAccepted: if (text.trim().length > 0) page.ask("snapshot-anlegen", [text])
            Accessible.name: "Beschreibung des Snapshots"
        }
        PillButton {
            enabled: page.changeable && page.snaps.booted === 0 && page.snapText.trim().length > 0
            icon.name: "list-add"
            text: "Anlegen …"
            onClicked: page.ask("snapshot-anlegen", [page.snapText])
        }
    }
}
