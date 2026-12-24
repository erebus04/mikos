// Das Bild der Kamera (System › Geräte, seit 0.49). Eigene Datei, weil sie als einzige QtMultimedia braucht und erst
// geladen wird, wenn man „Bild zeigen“ drückt: Fehlt dort etwas, bleibt der Rest der Seite heil. Aufgenommen wird nichts.
import QtQuick
import QtMultimedia
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

Rectangle {
    id: view

    property string problem: devices.videoInputs.length === 0 ? "Keine Kamera gefunden." : ""

    radius: Kirigami.Units.smallSpacing
    color: "black"

    MediaDevices {
        id: devices
    }
    CaptureSession {
        camera: Camera {
            active: devices.videoInputs.length > 0
            onErrorOccurred: (error, text) => view.problem = "Die Kamera lässt sich nicht öffnen – vielleicht nutzt sie gerade ein anderes Programm. " + text
        }
        videoOutput: output
    }
    VideoOutput {
        id: output

        anchors.fill: parent
    }
    QQC2.Label {
        anchors.centerIn: parent
        width: parent.width - Kirigami.Units.gridUnit * 2
        visible: view.problem.length > 0
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.WordWrap
        color: "white"
        text: view.problem
    }
}
