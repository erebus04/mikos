// Ein Knopf im Stil von MikOS (Entwurf F): abgerundet, ruhig; nur mit `highlighted` in der
// Akzentfarbe – das ist die wichtigste Aktion einer Ansicht. `flat`: ohne Fläche, bis der Zeiger
// darüber steht. Ersetzt QQC2.Button mit denselben Eigenschaften (text, icon.name, display, flat,
// highlighted, checkable, checked, enabled).
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

QQC2.Button {
    id: control

    readonly property bool strong: highlighted || checked
    readonly property bool iconOnly: display === QQC2.AbstractButton.IconOnly || text.length === 0
    // Farbe für Text und Icon, wenn der Knopf nicht hervorgehoben ist (transparent: die übliche Textfarbe) – etwa für
    // die Anzeige des Zustands oben im Fenster
    property color tint: "transparent"
    // Hinweis unter dem Mauszeiger (leer: keiner)
    property string tip
    // Gesperrt blendet das Farbschema die Farben schon ab; zusammen mit `opacity` war der Text kaum zu lesen. Deshalb
    // kommt die Textfarbe dann vom Element darüber, das nicht gesperrt ist.
    readonly property color plainInk: enabled || !parent ? Kirigami.Theme.textColor : parent.Kirigami.Theme.textColor
    readonly property color ink: strong ? Kirigami.Theme.highlightedTextColor : tint.a > 0 ? tint : plainInk

    QQC2.ToolTip.text: tip
    QQC2.ToolTip.visible: tip.length > 0 && hovered
    QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay

    leftPadding: iconOnly ? Kirigami.Units.smallSpacing * 2 : Kirigami.Units.largeSpacing * 1.6
    rightPadding: leftPadding
    topPadding: Kirigami.Units.smallSpacing * 1.6
    bottomPadding: topPadding
    implicitWidth: Math.max(implicitContentWidth + leftPadding + rightPadding, implicitHeight)
    implicitHeight: implicitContentHeight + topPadding + bottomPadding
    // gesperrt: zurückgenommen, aber noch zu lesen (bis 0.45 0,45 – Kontrast nur rund 2 : 1)
    opacity: enabled ? 1 : 0.62
    Accessible.name: text

    background: Rectangle {
        radius: height / 2
        color: {
            const base = Kirigami.Theme.backgroundColor
            const text = control.plainInk
            if (control.strong) {
                return control.down ? Qt.darker(Kirigami.Theme.highlightColor, 1.15)
                     : control.hovered ? Qt.lighter(Kirigami.Theme.highlightColor, 1.08) : Kirigami.Theme.highlightColor
            }
            if (control.flat) {
                return control.down ? Qt.tint(base, Qt.alpha(text, 0.16))
                     : control.hovered ? Qt.tint(base, Qt.alpha(text, 0.10)) : "transparent"
            }
            return Qt.tint(base, Qt.alpha(text, control.down ? 0.24 : control.hovered ? 0.18 : 0.12))
        }
        border.width: control.visualFocus ? 2 : 0
        border.color: Kirigami.Theme.focusColor
    }
    contentItem: RowLayout {
        spacing: Kirigami.Units.smallSpacing

        Item {
            Layout.fillWidth: true
        }
        Kirigami.Icon {
            Layout.preferredWidth: Kirigami.Units.iconSizes.small
            Layout.preferredHeight: Kirigami.Units.iconSizes.small
            visible: control.icon.name.length > 0 && control.display !== QQC2.AbstractButton.TextOnly
            source: control.icon.name
            color: control.ink
            isMask: true
        }
        QQC2.Label {
            visible: !control.iconOnly
            text: control.text.replace(/&(?!&)/g, "")
            color: control.ink
            font.weight: control.strong ? Font.DemiBold : Font.Medium
            elide: Text.ElideRight
        }
        Item {
            Layout.fillWidth: true
        }
    }
}
