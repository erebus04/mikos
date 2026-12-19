// Die Überschrift eines Abschnitts (seit 0.42 auf allen Seiten gleich): Icon, Text und auf Wunsch ein Punkt in der
// Farbe des Zustands. Steht über einer Karte oder über einer Reihe von Karten.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

RowLayout {
    id: heading

    property string text
    // ein einfarbiges Icon (Aktionen, Geräte, Orte); leer: keins
    property string iconName
    property string iconFallback
    // „ok“, „warn“, „bad“, „unknown“ – oder leer: kein Punkt
    property string level

    // die Farbe einer Stufe – auch für andere Teile einer Seite
    function tone(level) {
        return level === "bad" ? Kirigami.Theme.negativeTextColor : level === "warn" ? Kirigami.Theme.neutralTextColor
             : level === "ok" ? Kirigami.Theme.positiveTextColor : Kirigami.Theme.disabledTextColor
    }

    Layout.fillWidth: true
    spacing: Kirigami.Units.smallSpacing

    Kirigami.Icon {
        Layout.preferredWidth: Kirigami.Units.iconSizes.small
        Layout.preferredHeight: Kirigami.Units.iconSizes.small
        visible: heading.iconName.length > 0
        source: heading.iconName
        fallback: heading.iconFallback
        color: Kirigami.Theme.textColor
        isMask: true
    }
    QQC2.Label {
        Layout.fillWidth: heading.level.length === 0
        elide: Text.ElideRight
        font.weight: Font.DemiBold
        text: heading.text
        Accessible.role: Accessible.Heading
        Accessible.name: heading.text + (heading.level === "ok" ? ", in Ordnung" : heading.level === "warn" ? ", Hinweis"
                                         : heading.level === "bad" ? ", Handeln nötig" : "")
    }
    Rectangle {
        visible: heading.level.length > 0
        implicitWidth: Kirigami.Units.smallSpacing * 2
        implicitHeight: implicitWidth
        radius: width / 2
        color: heading.tone(heading.level)
    }
    Item {
        Layout.fillWidth: heading.level.length > 0
    }
}
