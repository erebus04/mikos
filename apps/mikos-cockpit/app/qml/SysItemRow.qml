// Eine Zeile einer Liste auf der System-Seite. Baustein von SystemPage.qml und ihren Teilen (System*.qml).
// Eine Zeile einer Liste: feine Linie darüber, etwas Luft, der Inhalt nebeneinander
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

ColumnLayout {
    id: item

    // steht der Eintrag zuoberst in seiner Karte? Repeater und andere Teile ohne Höhe zählen nicht mit
    function firstInCard() {
        if (item.parent === null)
            return false;
        for (const other of item.parent.visibleChildren) {
            if (other === item)
                return true;
            if (other.implicitHeight > 0 || other.height > 0)
                return false;
        }
        return false;
    }

    default property alias content: rowBody.data

    Layout.fillWidth: true
    spacing: 0

    // dieselbe Trennlinie wie überall (seit 0.42) – nur zwischen Einträgen, nicht über dem ersten einer Karte
    Kirigami.Separator {
        Layout.fillWidth: true
        visible: !item.firstInCard()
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
