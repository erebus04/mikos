// MikOS-Startbild beim Anmelden: Logo mittig, sanft einblendend.
import QtQuick

Rectangle {
    id: root
    color: "#242933"
    property int stage

    Image {
        id: logo
        anchors.centerIn: parent
        source: "images/logo.svg"
        sourceSize: Qt.size(220, 220)
        opacity: 0
        NumberAnimation on opacity { from: 0; to: 1; duration: 600; easing.type: Easing.InOutQuad }
    }

    Row {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: logo.bottom
        anchors.topMargin: 40
        spacing: 16
        Repeater {
            model: 3
            Rectangle {
                width: 12; height: 12; radius: 6; color: "#6CB4EE"
                SequentialAnimation on opacity {
                    loops: Animation.Infinite
                    PauseAnimation { duration: index * 200 }
                    NumberAnimation { from: 0.25; to: 1; duration: 500 }
                    NumberAnimation { from: 1; to: 0.25; duration: 500 }
                    PauseAnimation { duration: (2 - index) * 200 }
                }
            }
        }
    }
}
