// Ein Text in voller Breite, der umbricht – die gewöhnliche Zeile in Karten und Abschnitten (seit 0.46 für alle Seiten).
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2

QQC2.Label {
    Layout.fillWidth: true
    wrapMode: Text.WordWrap
}
