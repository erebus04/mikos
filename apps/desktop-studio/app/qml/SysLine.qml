// Eine Textzeile auf der System-Seite. Baustein von SystemPage.qml und ihren Teilen (System*.qml).
// Ein Text in voller Breite, der umbricht
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.desktopstudio

QQC2.Label {
    Layout.fillWidth: true
    wrapMode: Text.WordWrap
}
