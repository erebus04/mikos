// Installieren (seit 0.38): die Oberfläche für den Installer des Live-Systems. Es gibt die Seite nur dort.
// Installiert wird von mikos-installieren – ganze Platte, automatisch aufgeteilt, wie bisher. Die Seite fragt ab,
// was der Installer sonst im Terminal fragt, prüft die Angaben (mikos_cockpit_core::installer, dieselben Regeln
// wie das Skript) und zeigt, bei welchem Schritt er ist. Verbindung zur Programmlogik: app/src/installer.rs.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    // Das Objekt gehört dem Hauptfenster (es entscheidet auch, ob es den Reiter gibt).
    required property Installer installer

    readonly property var disks: JSON.parse(installer.disksJson.length > 0 ? installer.disksJson : "[]")
    readonly property var steps: JSON.parse(installer.stepsJson())
    readonly property var chosen: disks.find(d => d.path === page.disk) ?? null
    readonly property string chosenText: chosen ? chosen.path + " (" + chosen.size + (chosen.model.length > 0 ? ", " + chosen.model : "") + ")" : ""
    // Die Angaben
    property string disk: ""
    property bool encrypt: false
    property bool confirmed: false
    // Einwände gegen die Angaben (nach dem ersten Versuch laufend neu geprüft)
    property var objections: []
    property bool tried: false
    // nach einem gescheiterten Lauf zurück zu den Angaben
    property bool backToForm: false
    readonly property bool showProgress: (installer.running || installer.finished) && !backToForm
    property int seconds: 0
    property bool showLog: false
    property int slide: 0

    title: "MikOS installieren"

    function answers() {
        return JSON.stringify({
            disk: page.disk, hostname: hostField.text.trim(), user: userField.text.trim(), fullName: nameField.text.trim(),
            password: passField.text, passwordAgain: passAgainField.text, encrypt: page.encrypt,
            diskPassword: cryptField.text, diskPasswordAgain: cryptAgainField.text, confirmed: page.confirmed })
    }

    function recheck() {
        if (tried) {
            objections = JSON.parse(installer.check(answers()))
        }
    }

    function objectionFor(field) {
        const found = objections.find(o => o.field === field)
        return found ? found.text : ""
    }

    function begin() {
        tried = true
        objections = JSON.parse(installer.check(answers()))
        if (objections.length > 0) {
            return
        }
        backToForm = false
        seconds = 0
        slide = 0
        installer.start(answers())
    }

    // Für den Selbsttest: was die Seite gelesen hat und was sie zu leeren Angaben sagt, in einer Zeile.
    function selfTestSummary() {
        const empty = JSON.parse(installer.check(JSON.stringify({})))
        return disks.length + " Platten (" + disks.map(d => d.path + " " + d.size + (d.fits ? "" : " zu klein")).join(", ") + "), "
             + steps.length + " Schritte, UEFI " + (installer.uefi ? "ja" : "nein")
             + ", leere Angaben: " + empty.map(o => o.field).join(" ")
    }

    // Für den Selbsttest: die Angaben ausfüllen (mit einem Passwort, das auf „=“ endet) und installieren.
    function selfTestInstall() {
        disk = disks.length > 0 ? disks[0].path : ""
        hostField.text = "probe-pc"
        userField.text = "anna"
        nameField.text = "Anna Beispiel"
        passField.text = "geheim="
        passAgainField.text = "geheim="
        encrypt = true
        cryptField.text = "lang genug 1!"
        cryptAgainField.text = "lang genug 1!"
        confirmed = true
        begin()
        return objections.length === 0
    }

    Component.onCompleted: {
        if (disks.length === 0 && !installer.busy) {
            installer.load()
        }
    }
    // eine einzige passende Platte ist gleich gewählt
    onDisksChanged: {
        const fitting = disks.filter(d => d.fits)
        if (disk.length === 0 && fitting.length === 1) {
            disk = fitting[0].path
        }
        if (disk.length > 0 && !disks.some(d => d.path === disk)) {
            disk = ""
            confirmed = false
        }
    }

    // Die Schreibmarke steht gleich im ersten Feld (kurz nach dem Aufbau der Seite – vorher nimmt die Seite selbst
    // den Fokus). Danach geht es mit der Tabulatortaste durch alle Angaben bis zum Knopf.
    Timer {
        interval: 400
        running: true
        onTriggered: {
            if (!page.showProgress && !page.installer.preview) {
                nameField.forceActiveFocus()
            }
        }
    }
    // Ist die Installation gelungen, liegt der Fokus auf „Neu starten“
    Connections {
        target: page.installer

        function onFinishedChanged() {
            if (page.installer.finished && page.installer.ok) {
                restartButton.forceActiveFocus()
            }
        }
    }

    Timer {
        interval: 1000
        repeat: true
        running: page.installer.running
        onTriggered: {
            page.seconds++
            if (page.seconds % 20 === 0) {
                page.slide = (page.slide + 1) % slides.count
            }
        }
    }

    // Was MikOS ausmacht – zu sehen, während installiert wird. Die Bilder sind die Wallpaper des Live-Systems.
    ListModel {
        id: slides

        ListElement {
            title: "Snapshots vor jedem Update"
            text: "Vor jedem Paketvorgang legt MikOS einen Snapshot an. Geht etwas schief, startest du den Stand von vorher aus dem Bootmenü."
            image: "/usr/share/wallpapers/MikOS-Grat/contents/images/3840x2160.png"
        }
        ListElement {
            title: "MikOS Cockpit"
            text: "Aussehen, Software, Updates, Kernel, Treiber und Drucker an einer Stelle – ohne Terminal. Es zeigt erst, was geschieht, und tut es dann."
            image: "/usr/share/wallpapers/MikOS/contents/images/3840x2160.png"
        }
        ListElement {
            title: "Reines Arch Linux"
            text: "Die Pakete kommen direkt von Arch Linux. MikOS bringt Design, Einrichtung und Werkzeuge dazu – in einer eigenen Paketquelle."
            image: "/usr/share/wallpapers/MikOS-Hoehenlinien/contents/images_dark/3840x2160.png"
        }
        ListElement {
            title: "Hell, dunkel und dazwischen"
            text: "Zwei Darstellungen, drei dunkle Farbtöne und fünf Wallpaper findest du nach dem ersten Start unter Aussehen."
            image: "/usr/share/wallpapers/MikOS-Nordlicht/contents/images/3840x2160.png"
        }
    }

    component Field: ColumnLayout {
        id: field

        property string label: ""
        property string objection: ""
        default property alias content: slot.data

        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing / 2

        QQC2.Label {
            text: field.label
            color: Kirigami.Theme.disabledTextColor
        }
        RowLayout {
            id: slot

            Layout.fillWidth: true
        }
        QQC2.Label {
            Layout.fillWidth: true
            visible: field.objection.length > 0
            wrapMode: Text.WordWrap
            color: Kirigami.Theme.negativeTextColor
            text: field.objection
        }
    }

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.installer.preview
            type: Kirigami.MessageType.Information
            text: "Nur zur Ansicht: Diese Seite gibt es im Live-System des MikOS-ISO. Auf einem installierten Rechner lässt sich hier nichts starten."
        }
        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: !page.installer.preview && !page.installer.uefi && !page.showProgress
            type: Kirigami.MessageType.Error
            text: "Der Rechner ist nicht über UEFI gestartet. MikOS braucht UEFI (in VMware: Einstellungen → Optionen → Erweitert → Firmware-Typ UEFI)."
        }

        // ------------------------------------------------------------------------------ Angaben
        ColumnLayout {
            Layout.fillWidth: true
            visible: !page.showProgress
            spacing: Kirigami.Units.largeSpacing

            Card {
                Layout.fillWidth: true

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.smallSpacing

                    RowLayout {
                        Layout.fillWidth: true

                        Kirigami.Heading {
                            Layout.fillWidth: true
                            level: 3
                            text: "1 · Platte"
                        }
                        QQC2.BusyIndicator {
                            Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                            Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                            running: page.installer.busy
                            visible: running
                        }
                        PillButton {
                            flat: true
                            icon.name: "view-refresh"
                            text: "Neu einlesen"
                            enabled: !page.installer.busy && !page.installer.preview
                            onClicked: page.installer.load()
                        }
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        text: "MikOS nimmt die ganze Platte und teilt sie selbst auf: 2 GiB Startbereich, der Rest Btrfs mit Snapshots. "
                              + "Was auf der Platte liegt, wird gelöscht."
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        visible: page.installer.disksError.length > 0 || (page.disks.length === 0 && !page.installer.busy && !page.installer.preview)
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.negativeTextColor
                        text: page.installer.disksError.length > 0 ? page.installer.disksError
                            : "Keine Platte gefunden, auf die MikOS passt. (Das Medium, von dem das Live-System läuft, steht nicht zur Wahl.)"
                    }
                    Repeater {
                        model: page.disks

                        delegate: QQC2.RadioDelegate {
                            id: diskRow

                            required property var modelData

                            Layout.fillWidth: true
                            enabled: modelData.fits
                            checked: page.disk === modelData.path
                            text: modelData.path + "   ·   " + modelData.size + (modelData.model.length > 0 ? "   ·   " + modelData.model : "")
                                  + (modelData.fits ? "" : "   ·   zu klein (mindestens 30 GiB)")
                            onClicked: {
                                page.disk = modelData.path
                                page.confirmed = false
                                page.recheck()
                            }
                        }
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        visible: page.objectionFor("disk").length > 0
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.negativeTextColor
                        text: page.objectionFor("disk")
                    }
                }
            }

            Card {
                Layout.fillWidth: true

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.largeSpacing

                    Kirigami.Heading {
                        level: 3
                        text: "2 · Rechner und Benutzer"
                    }
                    GridLayout {
                        Layout.fillWidth: true
                        columns: page.width >= Kirigami.Units.gridUnit * 40 ? 2 : 1
                        columnSpacing: Kirigami.Units.largeSpacing * 2
                        rowSpacing: Kirigami.Units.largeSpacing

                        Field {
                            label: "Voller Name (für die Anmeldung)"
                            objection: page.objectionFor("fullName")

                            QQC2.TextField {
                                id: nameField

                                Layout.fillWidth: true
                                placeholderText: "Anna Beispiel"
                                onTextEdited: page.recheck()
                            }
                        }
                        Field {
                            label: "Benutzername (klein, ohne Leerzeichen)"
                            objection: page.objectionFor("user")

                            QQC2.TextField {
                                id: userField

                                Layout.fillWidth: true
                                placeholderText: "anna"
                                inputMethodHints: Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText
                                onTextEdited: page.recheck()
                            }
                        }
                        Field {
                            label: "Passwort"
                            objection: page.objectionFor("password")

                            QQC2.TextField {
                                id: passField

                                Layout.fillWidth: true
                                echoMode: TextInput.Password
                                onTextEdited: page.recheck()
                            }
                        }
                        Field {
                            label: "Passwort wiederholen"

                            QQC2.TextField {
                                id: passAgainField

                                Layout.fillWidth: true
                                echoMode: TextInput.Password
                                onTextEdited: page.recheck()
                            }
                        }
                        Field {
                            label: "Name des Rechners"
                            objection: page.objectionFor("hostname")

                            QQC2.TextField {
                                id: hostField

                                Layout.fillWidth: true
                                text: "mikos"
                                inputMethodHints: Qt.ImhNoPredictiveText
                                onTextEdited: page.recheck()
                            }
                        }
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.disabledTextColor
                        text: "Sprache Deutsch, Tastatur deutsch, Zeitzone Europe/Berlin. Der Benutzer darf das System verwalten (sudo); root bleibt gesperrt."
                    }
                }
            }

            Card {
                Layout.fillWidth: true

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.largeSpacing

                    RowLayout {
                        Layout.fillWidth: true

                        Kirigami.Heading {
                            Layout.fillWidth: true
                            level: 3
                            text: "3 · Verschlüsselung"
                        }
                        QQC2.Switch {
                            text: "Platte verschlüsseln"
                            checked: page.encrypt
                            onToggled: {
                                page.encrypt = checked
                                page.recheck()
                            }
                        }
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        text: page.encrypt
                            ? "Der Rechner fragt bei jedem Start nach diesem Kennwort – mit deutscher Tastatur, bevor irgendetwas anderes läuft. "
                              + "Ohne das Kennwort sind die Daten nicht mehr lesbar; es lässt sich nicht zurücksetzen."
                            : "Ohne Verschlüsselung kann jeder, der die Platte ausbaut, die Daten lesen. Für ein Notebook empfiehlt sie sich."
                    }
                    GridLayout {
                        Layout.fillWidth: true
                        visible: page.encrypt
                        columns: page.width >= Kirigami.Units.gridUnit * 40 ? 2 : 1
                        columnSpacing: Kirigami.Units.largeSpacing * 2
                        rowSpacing: Kirigami.Units.largeSpacing

                        Field {
                            label: "Kennwort für die Platte (mindestens 8 Zeichen, ohne Umlaute)"
                            objection: page.objectionFor("diskPassword")

                            QQC2.TextField {
                                id: cryptField

                                Layout.fillWidth: true
                                echoMode: TextInput.Password
                                onTextEdited: page.recheck()
                            }
                        }
                        Field {
                            label: "Kennwort wiederholen"

                            QQC2.TextField {
                                id: cryptAgainField

                                Layout.fillWidth: true
                                echoMode: TextInput.Password
                                onTextEdited: page.recheck()
                            }
                        }
                    }
                }
            }

            Card {
                Layout.fillWidth: true

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.largeSpacing

                    Kirigami.Heading {
                        level: 3
                        text: "4 · Installieren"
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        text: "Installiert werden Arch Linux mit zwei Kerneln (linux und linux-lts), KDE Plasma und die Pakete von MikOS. "
                              + "Alles wird aus dem Netz geladen; das dauert je nach Leitung 10 bis 30 Minuten."
                    }
                    QQC2.CheckBox {
                        Layout.fillWidth: true
                        enabled: page.chosen !== null
                        checked: page.confirmed
                        text: page.chosen ? "Alles auf " + page.chosenText + " darf gelöscht werden." : "Erst oben eine Platte wählen."
                        onToggled: {
                            page.confirmed = checked
                            page.recheck()
                        }
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        visible: page.tried && page.objections.length > 0
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.negativeTextColor
                        text: page.objections.length === 1 ? "Eine Angabe fehlt noch oder passt nicht – sie ist oben markiert."
                                                           : page.objections.length + " Angaben fehlen noch oder passen nicht – sie sind oben markiert."
                    }
                    RowLayout {
                        Layout.fillWidth: true

                        PillButton {
                            highlighted: true
                            icon.name: "system-software-install"
                            text: "MikOS installieren"
                            enabled: page.confirmed && !page.installer.preview && page.installer.uefi && !page.installer.running
                            onClicked: page.begin()
                            Keys.onReturnPressed: clicked()
                            Keys.onEnterPressed: clicked()
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: Kirigami.Theme.disabledTextColor
                            text: "Danach gibt es kein Zurück: Die Platte wird sofort neu aufgeteilt."
                        }
                    }
                }
            }
        }

        // ----------------------------------------------------------------------------- Fortschritt
        ColumnLayout {
            Layout.fillWidth: true
            visible: page.showProgress
            spacing: Kirigami.Units.largeSpacing

            Kirigami.InlineMessage {
                Layout.fillWidth: true
                visible: page.installer.finished
                type: page.installer.ok ? Kirigami.MessageType.Positive : Kirigami.MessageType.Error
                text: page.installer.message
            }
            RowLayout {
                Layout.fillWidth: true
                visible: page.installer.finished
                spacing: Kirigami.Units.smallSpacing

                PillButton {
                    id: restartButton

                    visible: page.installer.ok
                    highlighted: true
                    icon.name: "system-reboot"
                    text: "Neu starten"
                    onClicked: page.installer.reboot()
                    Keys.onReturnPressed: clicked()
                    Keys.onEnterPressed: clicked()
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    visible: page.installer.ok
                    wrapMode: Text.WordWrap
                    color: Kirigami.Theme.disabledTextColor
                    text: "Vorher das Installationsmedium (USB-Stick) abziehen."
                }
                PillButton {
                    visible: !page.installer.ok
                    icon.name: "go-previous"
                    text: "Zurück zu den Angaben"
                    onClicked: {
                        page.confirmed = false
                        page.backToForm = true
                        page.installer.load()
                    }
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing

                // die Schritte
                Card {
                    Layout.alignment: Qt.AlignTop
                    // breit genug für den längsten Schritt; was trotzdem nicht passt, wird gekürzt (seit 0.38.3 –
                    // vorher ragte „Kernel, Desktop und MikOS (pacstrap) – das dauert“ über die Karte hinaus)
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 23
                    Layout.maximumWidth: page.width * 0.45

                    contentItem: ColumnLayout {
                        spacing: Kirigami.Units.smallSpacing

                        Kirigami.Heading {
                            level: 3
                            text: page.installer.running ? "Installation läuft" : page.installer.ok ? "Installiert" : "Abgebrochen"
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            Layout.preferredWidth: 0
                            elide: Text.ElideMiddle
                            color: Kirigami.Theme.disabledTextColor
                            text: page.chosenText + "  ·  " + Math.floor(page.seconds / 60) + ":" + String(page.seconds % 60).padStart(2, "0") + " min"
                        }
                        Repeater {
                            model: page.steps

                            delegate: RowLayout {
                                id: stepRow

                                required property string modelData
                                required property int index
                                readonly property bool done: index < page.installer.step || (page.installer.finished && page.installer.ok)
                                readonly property bool now: index === page.installer.step && page.installer.running
                                readonly property bool failed: index === page.installer.step && page.installer.finished && !page.installer.ok

                                Layout.fillWidth: true
                                spacing: Kirigami.Units.smallSpacing

                                Kirigami.Icon {
                                    Layout.preferredWidth: Kirigami.Units.iconSizes.small
                                    Layout.preferredHeight: Kirigami.Units.iconSizes.small
                                    source: stepRow.failed ? "dialog-error" : stepRow.done ? "dialog-ok" : stepRow.now ? "go-next" : "media-record"
                                    opacity: stepRow.done || stepRow.now || stepRow.failed ? 1 : 0.3
                                }
                                QQC2.Label {
                                    Layout.fillWidth: true
                                    Layout.preferredWidth: 0
                                    elide: Text.ElideRight
                                    font.weight: stepRow.now ? Font.DemiBold : Font.Normal
                                    color: stepRow.failed ? Kirigami.Theme.negativeTextColor
                                         : stepRow.done || stepRow.now ? Kirigami.Theme.textColor : Kirigami.Theme.disabledTextColor
                                    text: stepRow.modelData
                                }
                            }
                        }
                    }
                }

                // was MikOS ausmacht. Feste Farben mit Absicht: Der Text steht auf dem (dunklen) Wallpaper, nicht auf
                // der Fläche des Farbschemas – hell auf dunkel bleibt er in jeder Darstellung lesbar.
                Rectangle {
                    Layout.fillWidth: true
                    Layout.alignment: Qt.AlignTop
                    Layout.preferredHeight: Kirigami.Units.gridUnit * 20
                    radius: Kirigami.Units.gridUnit * 0.8
                    color: "#1b1f27"
                    clip: true

                    Image {
                        // nur, wenn es das Wallpaper gibt – sonst bleibt die Fläche einfarbig; und erst, wenn
                        // installiert wird (vorher wäre das große Bild umsonst geladen)
                        readonly property string wanted: page.showProgress ? page.installer.picture(slides.get(page.slide).image) : ""

                        anchors.fill: parent
                        visible: wanted.length > 0
                        asynchronous: true
                        fillMode: Image.PreserveAspectCrop
                        sourceSize.width: 1280
                        source: wanted
                    }
                    Rectangle {
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.bottom: parent.bottom
                        height: slideText.implicitHeight + Kirigami.Units.largeSpacing * 3
                        color: Qt.rgba(0.06, 0.07, 0.09, 0.78)

                        ColumnLayout {
                            id: slideText

                            anchors.left: parent.left
                            anchors.right: parent.right
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.margins: Kirigami.Units.largeSpacing * 1.5
                            spacing: Kirigami.Units.smallSpacing / 2

                            QQC2.Label {
                                Layout.fillWidth: true
                                font.pointSize: Kirigami.Theme.defaultFont.pointSize * 1.25
                                font.weight: Font.DemiBold
                                color: "#e6eaf0"
                                text: slides.get(page.slide).title
                            }
                            QQC2.Label {
                                Layout.fillWidth: true
                                wrapMode: Text.WordWrap
                                color: "#c9d1dc"
                                text: slides.get(page.slide).text
                            }
                        }
                    }
                }
            }

            QQC2.Label {
                Layout.fillWidth: true
                visible: page.installer.running
                elide: Text.ElideMiddle
                textFormat: Text.PlainText
                color: Kirigami.Theme.disabledTextColor
                text: page.installer.lastLine
            }
            PillButton {
                flat: true
                icon.name: page.showLog ? "arrow-up" : "arrow-down"
                text: page.showLog ? "Ausgabe ausblenden" : "Ausgabe zeigen"
                onClicked: page.showLog = !page.showLog
            }
            QQC2.ScrollView {
                Layout.fillWidth: true
                Layout.preferredHeight: Kirigami.Units.gridUnit * 14
                visible: page.showLog

                QQC2.TextArea {
                    readOnly: true
                    textFormat: TextEdit.PlainText
                    wrapMode: TextEdit.NoWrap
                    font.family: "monospace"
                    text: page.installer.logText
                    onTextChanged: cursorPosition = length
                }
            }
            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: Kirigami.Theme.disabledTextColor
                text: "Das vollständige Protokoll steht in /var/log/mikos-installieren.log – im Live-System und danach im installierten System."
            }
        }
    }
}
