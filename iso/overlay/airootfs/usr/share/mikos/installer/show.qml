/* Bilderfolge des MikOS-Installers, gezeigt während der Installation.
 * Aufbau wie die Vorlage von Calamares (calamares.slideshow, API 2): eine Presentation mit
 * mehreren Slide-Elementen, die ein Timer weiterschaltet.
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
import QtQuick 2.15;
import calamares.slideshow 1.0;

Presentation
{
    id: presentation

    // Eine Seite: Wortmarke, Überschrift, Erläuterung. Die Slide-Elemente müssen einzeln und
    // direkt in der Presentation stehen: Calamares sammelt sie beim Start aus deren Kindern ein.
    component Page: Rectangle {
        property string headline
        property string body
        anchors.fill: parent
        color: "#242932"

        Image {
            id: mark
            source: "welcome.png"
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.top: parent.top
            anchors.topMargin: parent.height * 0.06
            height: parent.height * 0.42
            fillMode: Image.PreserveAspectFit
            smooth: true
        }
        Text {
            id: title
            text: headline
            anchors.top: mark.bottom
            anchors.topMargin: parent.height * 0.04
            anchors.horizontalCenter: parent.horizontalCenter
            color: "#6CB4EE"
            font.pixelSize: Math.max(18, parent.height * 0.075)
            font.bold: true
        }
        Text {
            text: body
            anchors.top: title.bottom
            anchors.topMargin: parent.height * 0.035
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(parent.width * 0.78, 760)
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            color: "#D8DEE9"
            font.pixelSize: Math.max(13, parent.height * 0.045)
        }
    }

    function nextSlide() {
        presentation.goToNextSlide();
    }

    Timer {
        id: advanceTimer
        interval: 20000
        running: presentation.activatedInCalamares
        repeat: true
        onTriggered: nextSlide()
    }

    Slide {
        anchors.fill: parent
        anchors.verticalCenterOffset: 0
        Page {
            headline: "MikOS wird installiert"
            body: "Alle Pakete werden frisch aus dem Netz geladen. Je nach Leitung dauert das 10 bis 30 Minuten."
        }
    }

    Slide {
        anchors.fill: parent
        anchors.verticalCenterOffset: 0
        Page {
            headline: "Snapshots im Bootmenü"
            body: "Vor jedem Update entsteht ein Snapshot. Die letzten fünf stehen im Bootmenü und lassen sich direkt starten, falls einmal etwas nicht stimmt."
        }
    }

    Slide {
        anchors.fill: parent
        anchors.verticalCenterOffset: 0
        Page {
            headline: "Ein Design für alles"
            body: "Plasma, GTK- und Flatpak-Programme teilen sich Farben, Symbole und Fensterrahmen."
        }
    }

    Slide {
        anchors.fill: parent
        anchors.verticalCenterOffset: 0
        Page {
            headline: "Gleich startklar"
            body: "OnlyOffice, Helium, FreeCAD und Flatpak sind dabei. Orca Slicer wird nach dem ersten Start im Hintergrund geladen."
        }
    }

    Slide {
        anchors.fill: parent
        anchors.verticalCenterOffset: 0
        Page {
            headline: "Aktuell bleiben"
            body: "Neue Fassungen der MikOS-Pakete kommen mit der normalen Systemaktualisierung."
        }
    }
}
