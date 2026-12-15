// Eine Zeile einer Liste auf der System-Seite. Baustein von SystemPage.qml und ihren Teilen (System*.qml).
// Eine Zeile einer Liste: feine Linie darüber, etwas Luft, der Inhalt nebeneinander
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

ColumnLayout {
    default property alias content: rowBody.data

    Layout.fillWidth: true
    spacing: 0

    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 1
        color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.12)
    }
    RowLayout {
        id: rowBody

        Layout.fillWidth: true
        Layout.preferredWidth: 0
        Layout.topMargin: Kirigami.Units.smallSpacing * 1.5
        Layout.bottomMargin: Kirigami.Units.smallSpacing * 0.5
        spacing: Kirigami.Units.smallSpacing
    }
}
