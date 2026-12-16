// Anmeldebildschirm von MikOS (SDDM, Qt 6).
//
// Zuerst ein Sperrbild mit Uhr und Datum auf dem Gipfel-Hintergrund; eine Taste oder ein Klick öffnet die
// Anmeldung: Benutzerbild, Name, Passwort. Unten Sitzung, Tastaturbelegung, Bildschirmtastatur und Ein/Aus.
// Einstellungen in configs/mikos.conf, eigene Werte in configs/mikos.conf.user (dort trägt MikOS Cockpit den
// gewählten Hintergrund ein). Eigene Arbeit von MikOS, GPL-3.0-or-later.
import QtQuick
import QtQuick.Controls
import QtQuick.Window

Rectangle {
    id: root
    width: 1280
    height: 800
    color: farben.background

    // --- Einstellungen ------------------------------------------------------------------------------
    // Werte aus configs/mikos.conf (und .user), mit Vorgabe, falls ein Schlüssel fehlt
    function wert(schluessel, vorgabe) {
        let v
        try { if (typeof config.stringValue === "function") v = config.stringValue(schluessel) } catch (e) {}
        if (v === undefined || v === null || v === "") v = config[schluessel]
        return (v === undefined || v === null || String(v) === "") ? vorgabe : String(v)
    }
    // Bild unter backgrounds/ oder mit absolutem Pfad (vom Benutzer gewählt)
    function bildUrl(name) {
        if (name.startsWith("/")) return "file://" + name
        return Qt.resolvedUrl("backgrounds/" + name)
    }

    // Größe: nach der echten Pixeldichte des Bildschirms, damit alles überall etwa gleich groß aussieht (110 dpi =
    // Faktor 1; ein 49-Zoll mit 5120×1440 bleibt bei 1, ein 14-Zoll-Notebook mit 1920×1200 kommt auf rund 1,5).
    // Meldet der Bildschirm keine glaubhafte Größe (virtuelle Maschine), zählt die Höhe (1080 Pixel = 1).
    // Layout/scale in mikos.conf(.user) vergrößert oder verkleinert zusätzlich. Höchstens so groß, dass alles passt.
    readonly property real dpi: Screen.pixelDensity * 25.4
    readonly property real s: {
        var f = (dpi >= 60 && dpi <= 400) ? dpi / 110 : height / 1080
        var extra = Number(wert("Layout/scale", "1"))
        if (!(extra > 0)) extra = 1
        return Math.max(0.7, Math.min(f * extra, height / 700, width / 1000))
    }
    readonly property string schrift: wert("Font/family", "Inter")
    readonly property QtObject farben: QtObject {
        readonly property color background: root.wert("Colors/background", "#1f232b")
        readonly property color surface: root.wert("Colors/surface", "#242933")
        readonly property color surfaceHover: root.wert("Colors/surface-hover", "#2b303b")
        readonly property color text: root.wert("Colors/text", "#d8dee9")
        readonly property color accent: root.wert("Colors/accent", "#6cb4ee")
        readonly property color accentText: root.wert("Colors/accent-text", "#1f232b")
        readonly property color warning: root.wert("Colors/warning", "#ebcb8b")
        readonly property color error: root.wert("Colors/error", "#bf616a")
    }
    readonly property var sprache: Qt.locale(wert("LockScreen/locale", "de_DE"))

    // Zeichen (Raster 64, wie die Symbole von MikOS)
    readonly property var zeichen: ({
        aus: "M20 18A20 20 0 1 0 44 18 M32 8v22",
        neustart: "M46 18A20 20 0 1 0 52 32 M48 6v13H35",
        bereitschaft: "M46 40A20 20 0 0 1 24 13a22 22 0 1 0 27 27 20 20 0 0 1-5 0z",
        pfeil: "M12 32h38 M36 16l16 16-16 16",
        eingabe: "M50 14v18a6 6 0 0 1-6 6H14 M24 28 14 38l10 10",
        tastatur: "M10 18h44a4 4 0 0 1 4 4v20a4 4 0 0 1-4 4H10a4 4 0 0 1-4-4V22a4 4 0 0 1 4-4z M16 28h2 M26 28h2 M36 28h2 M46 28h2 M20 38h24",
        sprache: "M32 8a24 24 0 1 0 0 48a24 24 0 1 0 0-48z M8 32h48 M32 8c-9 8-9 40 0 48 M32 8c9 8 9 40 0 48",
        sitzung: "M12 12h40a4 4 0 0 1 4 4v32a4 4 0 0 1-4 4H12a4 4 0 0 1-4-4V16a4 4 0 0 1 4-4z M8 24h48",
        zurueck: "M52 32H14 M28 16 12 32l16 16"
    })

    // --- Zustand ------------------------------------------------------------------------------------
    property bool gesperrt: true
    property bool beschaeftigt: false
    property string meldung: ""
    property bool meldungIstFehler: false
    property int benutzerIndex: userModel.lastIndex >= 0 ? userModel.lastIndex : 0
    property int sitzungIndex: sessionModel.lastIndex >= 0 ? sessionModel.lastIndex : 0
    property bool tastaturAn: false
    property bool tastaturFehlt: false   // Qt Virtual Keyboard nicht installiert: Knopf ausblenden
    property Item aktuell: null          // der gewählte Benutzer (Eintrag der Liste unten)

    function entsperren() {
        if (!gesperrt) return
        gesperrt = false
        passwort.forceActiveFocus()
        ruhe.restart()
    }
    function sperren() {
        if (beschaeftigt) return
        gesperrt = true
        passwort.text = ""
        meldung = ""
        tastaturAn = false
        sperrbild.forceActiveFocus()
    }
    function anmelden() {
        if (beschaeftigt || !aktuell) return
        meldung = ""
        beschaeftigt = true
        sddm.login(aktuell.name, passwort.text, sitzungIndex)
    }

    Connections {
        id: sddmVerbindung
        target: sddm
        function onLoginFailed() {
            root.beschaeftigt = false
            passwort.text = ""
            root.meldung = "Anmeldung fehlgeschlagen – bitte Passwort prüfen"
            root.meldungIstFehler = true
            wackeln.restart()
            passwort.forceActiveFocus()
        }
        function onLoginSucceeded() {
            root.meldung = ""
        }
        function onInformationMessage(nachricht) {
            root.meldung = nachricht
            root.meldungIstFehler = false
        }
    }

    // Nach einer Minute ohne Eingabe zurück zum Sperrbild
    Timer {
        id: ruhe
        interval: 60000
        onTriggered: if (!root.gesperrt && passwort.text === "" && !root.beschaeftigt) root.sperren()
    }

    // --- Hintergrund ----------------------------------------------------------------------------------
    Image {
        id: hintergrund
        anchors.fill: parent
        source: root.bildUrl(root.gesperrt ? root.wert("LockScreen/background", "mikos.png") : root.wert("LoginScreen/background", "mikos.png"))
        fillMode: Image.PreserveAspectCrop
        sourceSize: Qt.size(root.width, root.height)
        asynchronous: false
        cache: true
        onStatusChanged: if (status === Image.Error) source = Qt.resolvedUrl("backgrounds/mikos.png")
    }
    Rectangle {
        anchors.fill: parent
        color: "black"
        opacity: root.gesperrt ? 0 : Number(root.wert("LoginScreen/dim", "0.25"))
        Behavior on opacity { NumberAnimation { duration: 250 } }
    }

    // Jede Bewegung oder Eingabe hält die Anmeldung offen
    MouseArea {
        anchors.fill: parent
        hoverEnabled: true
        acceptedButtons: Qt.NoButton
        onPositionChanged: ruhe.restart()
    }

    // --- Sperrbild ------------------------------------------------------------------------------------
    FocusScope {
        id: sperrbild
        anchors.fill: parent
        visible: opacity > 0
        opacity: root.gesperrt ? 1 : 0
        focus: root.gesperrt
        Behavior on opacity { NumberAnimation { duration: 250 } }

        property date jetzt: new Date()
        Timer { interval: 1000; running: true; repeat: true; onTriggered: sperrbild.jetzt = new Date() }

        Column {
            anchors.centerIn: parent
            anchors.verticalCenterOffset: -20 * root.s
            spacing: -6 * root.s
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: root.sprache.toString(sperrbild.jetzt, root.wert("LockScreen/clock-format", "hh:mm"))
                color: root.farben.text
                font.family: root.schrift
                font.pixelSize: 92 * root.s
                font.weight: Font.Black
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: root.sprache.toString(sperrbild.jetzt, root.wert("LockScreen/date-format", "dddd, d. MMMM yyyy"))
                color: root.farben.text
                font.family: root.schrift
                font.pixelSize: 17 * root.s
                font.weight: Font.DemiBold
            }
        }
        Column {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 72 * root.s
            spacing: 6 * root.s
            Zeichen {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 18 * root.s; height: width
                pfad: root.zeichen.eingabe
                farbe: root.farben.text
            }
            Text {
                text: root.wert("LockScreen/message", "Beliebige Taste drücken")
                color: root.farben.text
                font.family: root.schrift
                font.pixelSize: 14 * root.s
            }
        }

        MouseArea { anchors.fill: parent; onClicked: root.entsperren() }
        Keys.onPressed: (ereignis) => {
            // Umschalt-, Strg- und ähnliche Tasten allein entsperren nicht
            if (ereignis.text !== "" || ereignis.key === Qt.Key_Return || ereignis.key === Qt.Key_Enter
                    || ereignis.key === Qt.Key_Space || ereignis.key === Qt.Key_Escape) {
                root.entsperren()
                ereignis.accepted = true
            }
        }
    }

    // --- Anmeldung ------------------------------------------------------------------------------------
    FocusScope {
        id: anmeldung
        anchors.fill: parent
        visible: opacity > 0
        opacity: root.gesperrt ? 0 : 1
        enabled: !root.gesperrt
        Behavior on opacity { NumberAnimation { duration: 250 } }
        Keys.onEscapePressed: root.sperren()
        Keys.onPressed: ruhe.restart()

        Column {
            id: mitte
            anchors.centerIn: parent
            anchors.verticalCenterOffset: (root.tastaturAn ? -150 : (userModel.count > 1 ? 0 : -30)) * root.s
            spacing: 14 * root.s
            Behavior on anchors.verticalCenterOffset { NumberAnimation { duration: 200 } }

            // Der gewählte Benutzer groß in der Mitte; weitere Benutzer klein unter der Anmeldung (siehe unten)
            Benutzerbild {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 120 * root.s; height: width
                quelle: root.aktuell ? root.aktuell.icon : ""
                name: root.aktuell ? root.aktuell.anzeige : ""
                farben: root.farben
                schrift: root.schrift
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: root.aktuell ? root.aktuell.anzeige : ""
                color: root.farben.text
                font.family: root.schrift
                font.pixelSize: 19 * root.s
                font.weight: Font.Bold
            }

            // Passwort und Anmelden
            Row {
                id: eingabe
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: 6 * root.s
                // links so viel Platz wie der Knopf rechts braucht: dann steht das Passwortfeld genau unter dem Namen
                leftPadding: passwort.visible ? spacing + anmeldeKnopf.width : 0
                visible: !root.beschaeftigt
                transform: Translate { id: verschiebung }

                TextField {
                    id: passwort
                    visible: !root.aktuell || root.aktuell.needsPassword
                    width: 230 * root.s
                    height: 38 * root.s
                    echoMode: TextInput.Password
                    passwordCharacter: "●"
                    placeholderText: "Passwort"
                    placeholderTextColor: Qt.rgba(root.farben.text.r, root.farben.text.g, root.farben.text.b, 0.55)
                    color: root.farben.text
                    selectionColor: root.farben.accent
                    selectedTextColor: root.farben.accentText
                    font.family: root.schrift
                    font.pixelSize: 15 * root.s
                    leftPadding: 14 * root.s
                    rightPadding: 14 * root.s
                    focus: !root.gesperrt
                    background: Rectangle {
                        radius: 11 * root.s
                        color: root.farben.surface
                        border.width: passwort.activeFocus ? Math.max(1, 1.5 * root.s) : 0
                        border.color: root.farben.accent
                    }
                    onAccepted: root.anmelden()
                    onTextChanged: { ruhe.restart(); if (root.meldungIstFehler) root.meldung = "" }
                    Keys.onEscapePressed: root.sperren()
                }
                Button {
                    id: anmeldeKnopf
                    width: (root.aktuell && !root.aktuell.needsPassword ? 150 : 38) * root.s
                    height: 38 * root.s
                    focusPolicy: Qt.TabFocus
                    Accessible.name: "Anmelden"
                    readonly property bool hervor: hovered || visualFocus || passwort.text !== "" || (root.aktuell && !root.aktuell.needsPassword)
                    background: Rectangle {
                        radius: 11 * root.s
                        color: anmeldeKnopf.hervor ? root.farben.accent : root.farben.surface
                        Behavior on color { ColorAnimation { duration: 120 } }
                    }
                    contentItem: Item {
                        Row {
                            anchors.centerIn: parent
                            spacing: 8 * root.s
                            Text {
                                visible: root.aktuell !== null && !root.aktuell.needsPassword
                                anchors.verticalCenter: parent.verticalCenter
                                text: "Anmelden"
                                color: root.farben.accentText
                                font.family: root.schrift
                                font.pixelSize: 14 * root.s
                                font.weight: Font.DemiBold
                            }
                            Zeichen {
                                anchors.verticalCenter: parent.verticalCenter
                                width: 18 * root.s; height: width
                                pfad: root.zeichen.pfeil
                                farbe: anmeldeKnopf.hervor ? root.farben.accentText : root.farben.accent
                            }
                        }
                    }
                    onClicked: root.anmelden()
                    ToolTip {
                        visible: anmeldeKnopf.hovered && !(root.aktuell && !root.aktuell.needsPassword)
                        delay: 600
                        text: "Anmelden"
                        y: -implicitHeight - 8
                        x: (anmeldeKnopf.width - implicitWidth) / 2
                        padding: 7
                        contentItem: Text { text: "Anmelden"; color: root.farben.text; font.family: root.schrift; font.pixelSize: 12 }
                        background: Rectangle { radius: 7; color: root.farben.surface; border.width: 1; border.color: Qt.rgba(1, 1, 1, 0.08) }
                    }
                }
            }

            // Während der Anmeldung: drehender Bogen in den Farben des Logos
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: 10 * root.s
                visible: root.beschaeftigt
                height: 38 * root.s
                Item {
                    anchors.verticalCenter: parent.verticalCenter
                    width: 26 * root.s; height: width
                    Zeichen {
                        anchors.fill: parent
                        pfad: "M32 9a23 23 0 0 1 23 23"
                        farbe: root.farben.accent
                        staerke: 7
                        RotationAnimation on rotation { from: 0; to: 360; duration: 900; loops: Animation.Infinite; running: root.beschaeftigt }
                    }
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: "Anmeldung läuft …"
                    color: root.farben.text
                    font.family: root.schrift
                    font.pixelSize: 15 * root.s
                    font.weight: Font.DemiBold
                }
            }

            // Meldungen: Feststelltaste, Fehler, Hinweise von SDDM
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 360 * root.s
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
                text: root.meldung !== "" ? root.meldung : (keyboard.capsLock ? "Die Feststelltaste ist eingeschaltet" : " ")
                color: root.meldung !== "" ? (root.meldungIstFehler ? root.farben.error : root.farben.text) : root.farben.warning
                font.family: root.schrift
                font.pixelSize: 13 * root.s
            }

            // Weitere Benutzer: klein, mit Namen; ein Klick wählt. Die Liste enthält alle, der gewählte ist
            // ausgeblendet (er steht oben groß). Bei vielen Benutzern nur die Nachbarn des gewählten.
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                topPadding: 18 * root.s
                spacing: 18 * root.s
                visible: userModel.count > 1 && !root.beschaeftigt
                Repeater {
                    id: benutzerListe
                    model: userModel
                    delegate: Item {
                        id: eintrag
                        required property int index
                        required property string name
                        required property string realName
                        required property string icon
                        required property bool needsPassword
                        readonly property bool gewaehlt: index === root.benutzerIndex
                        readonly property string anzeige: realName !== "" ? realName : name
                        onGewaehltChanged: if (gewaehlt) root.aktuell = eintrag
                        Component.onCompleted: if (gewaehlt) root.aktuell = eintrag
                        visible: !gewaehlt && Math.abs(index - root.benutzerIndex) <= 3
                        width: 76 * root.s
                        height: 76 * root.s
                        opacity: bildMaus.containsMouse || bildMaus.activeFocus ? 1 : 0.7
                        Behavior on opacity { NumberAnimation { duration: 120 } }
                        Benutzerbild {
                            id: kleinesBild
                            anchors.horizontalCenter: parent.horizontalCenter
                            width: 48 * root.s; height: width
                            quelle: eintrag.icon
                            name: eintrag.anzeige
                            farben: root.farben
                            schrift: root.schrift
                        }
                        Text {
                            anchors.top: kleinesBild.bottom
                            anchors.topMargin: 6 * root.s
                            anchors.horizontalCenter: parent.horizontalCenter
                            width: parent.width + 14 * root.s
                            horizontalAlignment: Text.AlignHCenter
                            elide: Text.ElideRight
                            text: eintrag.anzeige
                            color: root.farben.text
                            font.family: root.schrift
                            font.pixelSize: 12 * root.s
                        }
                        MouseArea {
                            id: bildMaus
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            Accessible.role: Accessible.Button
                            Accessible.name: eintrag.anzeige
                            onClicked: { root.benutzerIndex = eintrag.index; passwort.text = ""; root.meldung = ""; passwort.forceActiveFocus() }
                        }
                    }
                }
            }
        }

        SequentialAnimation {
            id: wackeln
            NumberAnimation { target: verschiebung; property: "x"; to: -10 * root.s; duration: 50 }
            NumberAnimation { target: verschiebung; property: "x"; to: 10 * root.s; duration: 70 }
            NumberAnimation { target: verschiebung; property: "x"; to: -6 * root.s; duration: 60 }
            NumberAnimation { target: verschiebung; property: "x"; to: 0; duration: 50 }
        }

        // --- Leiste unten: Sitzung, Tastaturbelegung, Bildschirmtastatur, Ein/Aus -------------------------
        Row {
            id: leiste
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: tastaturLader.visible ? tastaturLader.top : parent.bottom
            anchors.bottomMargin: (tastaturLader.visible ? 16 : 64) * root.s
            spacing: 14 * root.s

            // Sitzungen (Plasma unter Wayland, Plasma unter X11 …)
            Repeater { id: sitzungen; model: sessionModel; delegate: Item { required property string name; visible: false } }
            Knopf {
                id: sitzungKnopf
                visible: sitzungen.count > 1
                groesse: 38 * root.s
                farben: root.farben
                schrift: root.schrift
                pfad: root.zeichen.sitzung
                hinweis: "Sitzung: " + (sitzungen.count > 0 && sitzungen.itemAt(root.sitzungIndex) ? sitzungen.itemAt(root.sitzungIndex).name : "")
                aktiv: sitzungWahl.opened
                onClicked: sitzungWahl.opened ? sitzungWahl.close() : sitzungWahl.open()
                Auswahl {
                    id: sitzungWahl
                    onClosed: if (!root.gesperrt && !root.beschaeftigt) passwort.forceActiveFocus()
                    farben: root.farben; schrift: root.schrift; s: root.s
                    x: (parent.width - width) / 2
                    y: -height - 8 * root.s
                    onAboutToShow: {
                        const liste = []
                        for (let i = 0; i < sitzungen.count; i++)
                            liste.push({ text: sitzungen.itemAt(i) ? sitzungen.itemAt(i).name : "", gewaehlt: i === root.sitzungIndex })
                        eintraege = liste
                    }
                    onGewaehlt: (i) => { root.sitzungIndex = i; passwort.forceActiveFocus() }
                }
            }

            // Tastaturbelegung
            Knopf {
                id: belegungKnopf
                visible: keyboard.layouts.length > 1
                groesse: 38 * root.s
                farben: root.farben
                schrift: root.schrift
                pfad: root.zeichen.sprache
                hinweis: "Tastaturbelegung: " + (keyboard.layouts.length > 0 ? keyboard.layouts[keyboard.currentLayout].longName : "")
                aktiv: belegungWahl.opened
                onClicked: belegungWahl.opened ? belegungWahl.close() : belegungWahl.open()
                Auswahl {
                    id: belegungWahl
                    onClosed: if (!root.gesperrt && !root.beschaeftigt) passwort.forceActiveFocus()
                    farben: root.farben; schrift: root.schrift; s: root.s
                    x: (parent.width - width) / 2
                    y: -height - 8 * root.s
                    onAboutToShow: {
                        const liste = []
                        for (let i = 0; i < keyboard.layouts.length; i++)
                            liste.push({ text: keyboard.layouts[i].longName, gewaehlt: i === keyboard.currentLayout })
                        eintraege = liste
                    }
                    onGewaehlt: (i) => { keyboard.currentLayout = i; passwort.forceActiveFocus() }
                }
            }

            // Bildschirmtastatur
            Knopf {
                visible: !root.tastaturFehlt
                groesse: 38 * root.s
                farben: root.farben
                schrift: root.schrift
                pfad: root.zeichen.tastatur
                hinweis: root.tastaturAn ? "Bildschirmtastatur ausblenden" : "Bildschirmtastatur einblenden"
                aktiv: root.tastaturAn
                onClicked: { root.tastaturAn = !root.tastaturAn; passwort.forceActiveFocus() }
            }

            // Ein/Aus
            Knopf {
                id: ausKnopf
                visible: sddm.canPowerOff || sddm.canReboot || sddm.canSuspend
                groesse: 38 * root.s
                farben: root.farben
                schrift: root.schrift
                pfad: root.zeichen.aus
                hinweis: "Ausschalten, Neu starten, Bereitschaft"
                aktiv: ausWahl.opened
                onClicked: ausWahl.opened ? ausWahl.close() : ausWahl.open()
                Auswahl {
                    id: ausWahl
                    onClosed: if (!root.gesperrt && !root.beschaeftigt) passwort.forceActiveFocus()
                    farben: root.farben; schrift: root.schrift; s: root.s
                    x: (parent.width - width) / 2
                    y: -height - 8 * root.s
                    property var aktionen: []
                    onAboutToShow: {
                        const a = []
                        if (sddm.canSuspend) a.push({ text: "Bereitschaft", gewaehlt: false, tun: () => sddm.suspend() })
                        if (sddm.canHibernate) a.push({ text: "Ruhezustand", gewaehlt: false, tun: () => sddm.hibernate() })
                        if (sddm.canReboot) a.push({ text: "Neu starten", gewaehlt: false, tun: () => sddm.reboot() })
                        if (sddm.canPowerOff) a.push({ text: "Ausschalten", gewaehlt: false, tun: () => sddm.powerOff() })
                        aktionen = a
                        eintraege = a
                    }
                    onGewaehlt: (i) => aktionen[i].tun()
                }
            }
        }

        // Die Bildschirmtastatur liegt immer im Fenster, sichtbar nur auf Wunsch. Fehlt sie im Fenster, blendet Qt
        // eine eigene ein, sobald das Passwortfeld den Fokus hat (gesehen in der Probe am 15.12.2026).
        Loader {
            id: tastaturLader
            active: true
            source: "Bildschirmtastatur.qml"
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            width: Math.min(parent.width, 960 * root.s)
            visible: root.tastaturAn && status === Loader.Ready
            onStatusChanged: if (status === Loader.Error) root.tastaturFehlt = true
        }
    }

    Component.onCompleted: sperrbild.forceActiveFocus()
}
