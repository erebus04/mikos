// Das Icon eines Programms aus einer Bilddatei; fehlt sie oder lässt sie sich nicht laden, der Anfangsbuchstabe auf einer
// Kachel (seit 0.46 gemeinsam für Software und AppImages).
import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

Item {
    id: appIcon

    property string file
    property string name
    property int size: Kirigami.Units.iconSizes.large
    // Die Datei kann sich unter demselben Namen ändern (AppImages nach einem Update): nicht zwischenspeichern
    property bool changing: false

    implicitWidth: size
    implicitHeight: size

    Rectangle {
        anchors.fill: parent
        visible: picture.status !== Image.Ready
        radius: width / 4
        color: Qt.tint(Kirigami.Theme.backgroundColor, Qt.alpha(Kirigami.Theme.highlightColor, 0.35))

        QQC2.Label {
            anchors.centerIn: parent
            text: appIcon.name.length > 0 ? appIcon.name[0].toUpperCase() : "?"
            font.pixelSize: Math.round(appIcon.size / 2)
            font.weight: Font.Bold
        }
    }
    Image {
        id: picture

        anchors.fill: parent
        // jedes Stück des Pfads für sich: Zeichen wie „#“ und „?“ gehören zum Dateinamen
        source: appIcon.file.length > 0 ? "file://" + appIcon.file.split("/").map(encodeURIComponent).join("/") : ""
        sourceSize: Qt.size(appIcon.size * 2, appIcon.size * 2)
        fillMode: Image.PreserveAspectFit
        asynchronous: true
        cache: !appIcon.changing
        visible: status === Image.Ready
    }
}
