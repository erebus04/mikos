// Erklärtext in kurz (seit 0.42): ein Satz, und auf Wunsch der Rest – „Mehr dazu“ klappt ihn auf. Für die grauen
// Erklärungen unter den Abschnitten der System-Seite, damit sie den Blick auf den Stand nicht verdecken.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

QQC2.Label {
    id: more

    // der eine Satz, der immer steht
    property string brief
    // der Rest (leer: kein „Mehr dazu“)
    property string details
    property bool expanded: false

    function quoted(t) {
        return t.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    }

    Layout.fillWidth: true
    wrapMode: Text.WordWrap
    color: Kirigami.Theme.disabledTextColor
    textFormat: Text.StyledText
    linkColor: Kirigami.Theme.linkColor
    text: quoted(brief) + (details.length === 0 ? ""
          : expanded ? " " + quoted(details) + " <a href=\"weniger\">Weniger</a>" : " <a href=\"mehr\">Mehr dazu</a>")
    Accessible.name: brief + (expanded ? " " + details : "")
    onLinkActivated: expanded = !expanded

    HoverHandler {
        cursorShape: more.hoveredLink.length > 0 ? Qt.PointingHandCursor : Qt.ArrowCursor
    }
}
