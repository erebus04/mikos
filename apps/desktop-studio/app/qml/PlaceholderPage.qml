// Platzhalter für Seiten, die noch nicht umgesetzt sind.
import QtQuick
import org.kde.kirigami as Kirigami

Kirigami.Page {
    id: page

    property string iconName
    property string text
    property string explanation

    Kirigami.PlaceholderMessage {
        anchors.centerIn: parent
        width: parent.width - Kirigami.Units.gridUnit * 4
        icon.name: page.iconName
        text: page.text
        explanation: page.explanation
    }
}
