// Installieren (seit 0.38): die Oberfläche für den Installer des Live-Systems. Es gibt die Seite nur dort.
// Installiert wird von mikos-installieren. Die Seite fragt ab, was der Installer sonst im Terminal fragt, prüft die
// Angaben (mikos_cockpit_core::installer, dieselben Regeln wie das Skript) und zeigt, bei welchem Schritt er ist.
// Seit 0.44: Prüfung, ob der Rechner bereit ist; ganze Platte, freier Bereich oder MikOS ersetzen und /home
// behalten; Tastatur und Zeitzone; Wiederherstellungsschlüssel (mit QR-Code); Aussehen und Programme; zweite
// Platte; verständliche Fehler mit „Protokoll speichern“ und „Nochmal versuchen“.
// Verbindung zur Programmlogik: app/src/installer.rs.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    // Das Objekt gehört dem Hauptfenster (es entscheidet auch, ob es den Reiter gibt).
    required property Installer installer

    readonly property var disks: JSON.parse(installer.disksJson.length > 0 ? installer.disksJson : "[]")
    readonly property var steps: JSON.parse(installer.stepsJson())
    readonly property var checks: JSON.parse(installer.checksJson.length > 0 ? installer.checksJson : "[]")
    readonly property bool blocked: checks.some(c => c.level === "stopp")
    // Auswahlen: Tastaturen, Zeitzonen, Farbtöne, Wallpaper, Icons, Programme (einmal gelesen)
    readonly property var choices: JSON.parse(installer.choicesJson())
    readonly property var chosen: disks.find(d => d.path === page.disk) ?? null
    readonly property string chosenText: chosen ? chosen.path + " (" + chosen.size + (chosen.model.length > 0 ? ", " + chosen.model : "") + ")" : ""
    readonly property bool windowsFound: disks.some(d => d.systems.indexOf("windows") >= 0)
    readonly property var otherDisks: disks.filter(d => d.path !== page.disk)
    readonly property var secondDisk: otherDisks.find(d => d.path === page.second) ?? null
    // Die Angaben
    property string disk: ""
    property string mode: "ganz"
    property bool resetSettings: false
    property string keyboard: choices.defaultKeyboard
    property string timezone: choices.defaultTimezone
    property bool encrypt: false
    property bool recovery: true
    property string second: ""
    property string secondKind: "daten"
    property string secondPart: ""
    property var programs: []
    // Aussehen: leer heißt „wie ausgeliefert“
    property string look: ""
    property string tone: ""
    property string icons: ""
    property string wallpaper: ""
    property bool confirmed: false
    readonly property bool keep: mode === "behalten"
    readonly property bool keepEncrypted: keep && chosen !== null && chosen.mikos === "luks"
    readonly property bool lookShown: !keep || resetSettings
    // Einwände gegen die Angaben (nach dem ersten Versuch laufend neu geprüft)
    property var objections: []
    property bool tried: false
    // nach einem gescheiterten Lauf zurück zu den Angaben
    property bool backToForm: false
    readonly property bool showProgress: (installer.running || installer.finished) && !backToForm
    property int seconds: 0
    property bool showLog: false
    property int slide: 0
    property bool keyNoted: false
    property bool showPrograms: false
    property string logMessage: ""

    title: "MikOS installieren"

    function answers() {
        return JSON.stringify({
            disk: page.disk, mode: page.mode, hostname: hostField.text.trim(), user: userField.text.trim(), fullName: nameField.text.trim(),
            password: passField.text, passwordAgain: passAgainField.text, keyboard: page.keyboard, timezone: page.timezone,
            encrypt: page.keep ? page.keepEncrypted : page.encrypt, diskPassword: cryptField.text, diskPasswordAgain: cryptAgainField.text,
            recovery: (page.keep ? page.keepEncrypted : page.encrypt) && page.recovery, resetSettings: page.keep && page.resetSettings,
            second: page.second, secondKind: page.second.length > 0 ? page.secondKind : "", secondPart: page.secondKind === "einbinden" ? page.secondPart : "",
            programs: page.programs, appearance: page.lookShown ? page.look : "", tone: page.lookShown && page.look !== "hell" ? page.tone : "",
            icons: page.lookShown ? page.icons : "", wallpaper: page.lookShown ? page.wallpaper : "", confirmed: page.confirmed })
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
        keyNoted = false
        logMessage = ""
        installer.start(answers())
    }

    function toggleProgram(item, on) {
        const list = page.programs.filter(p => p !== item)
        if (on) {
            list.push(item)
        }
        page.programs = list
        page.recheck()
    }

    function modeText(m, d) {
        if (m === "ganz") {
            return "Die ganze Platte – alles darauf wird gelöscht"
        }
        if (m === "frei") {
            return "Den freien Bereich (" + d.freeSize + ") – die übrigen Partitionen bleiben unberührt"
        }
        return "MikOS neu installieren und die Dateien in /home behalten – davor wird ein Snapshot angelegt"
    }

    function diskDetails(d) {
        const parts = []
        if (d.mikos === "luks") {
            parts.push("MikOS (verschlüsselt)")
        } else if (d.mikos === "btrfs") {
            parts.push("MikOS")
        }
        if (d.systems.indexOf("windows") >= 0) {
            parts.push("Windows")
        }
        if (d.systems.indexOf("linux") >= 0) {
            parts.push("anderes Linux")
        }
        let text = parts.length > 0 ? "Darauf: " + parts.join(", ") : ""
        if (d.smart === "fehler") {
            text += (text.length > 0 ? "  ·  " : "") + "SMART meldet einen Fehler – die Platte könnte bald ausfallen"
        }
        return text
    }

    function confirmText() {
        if (!page.chosen) {
            return "Erst oben eine Platte wählen."
        }
        let text = page.mode === "frei" ? "Im freien Bereich von " + page.chosenText + " werden zwei Partitionen angelegt; die übrigen bleiben unberührt."
                 : page.keep ? "Das bisherige MikOS auf " + page.chosenText + " wird ersetzt; /home bleibt."
                 : "Alles auf " + page.chosenText + " darf gelöscht werden."
        if (page.second.length > 0 && page.secondKind !== "einbinden") {
            text += " Auch alles auf " + page.second + " wird gelöscht."
        }
        return text
    }

    // Für den Selbsttest: was die Seite gelesen hat und was sie zu leeren Angaben sagt, in einer Zeile.
    function selfTestSummary() {
        const empty = JSON.parse(installer.check(JSON.stringify({})))
        return disks.length + " Platten (" + disks.map(d => d.path + " " + d.size + (d.fits ? "" : " zu klein")).join(", ") + "), "
             + steps.length + " Schritte, UEFI " + (installer.uefi ? "ja" : "nein")
             + ", Prüfung: " + checks.map(c => c.level + " " + c.id).join(", ")
             + ", Programme: " + choices.programs.length + " Gruppen"
             + ", leere Angaben: " + empty.map(o => o.field).join(" ")
    }

    // Für den Selbsttest: die Angaben ausfüllen (mit einem Passwort, das auf „=“ endet) und installieren.
    function selfTestInstall() {
        disk = disks.length > 0 ? disks[0].path : ""
        mode = "ganz"
        hostField.text = "probe-pc"
        userField.text = "anna"
        nameField.text = "Anna Beispiel"
        passField.text = "geheim="
        passAgainField.text = "geheim="
        encrypt = true
        recovery = true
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
        const fitting = disks.filter(d => d.modes.length > 0)
        if (disk.length === 0 && fitting.length === 1) {
            disk = fitting[0].path
        }
        if (disk.length > 0 && !disks.some(d => d.path === disk)) {
            disk = ""
            confirmed = false
        }
        if (chosen && chosen.modes.indexOf(mode) < 0) {
            mode = chosen.modes.length > 0 ? chosen.modes[0] : "ganz"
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
                if (page.installer.recoveryKey.length > 0) {
                    notedBox.forceActiveFocus()
                } else {
                    restartButton.forceActiveFocus()
                }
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

        // ------------------------------------------------------------------------------ Angaben
        ColumnLayout {
            Layout.fillWidth: true
            visible: !page.showProgress
            spacing: Kirigami.Units.largeSpacing

            // Ist der Rechner bereit? (seit 0.44)
            Card {
                Layout.fillWidth: true
                visible: !page.installer.preview

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.smallSpacing

                    RowLayout {
                        Layout.fillWidth: true

                        Kirigami.Heading {
                            Layout.fillWidth: true
                            level: 3
                            text: page.blocked ? "Der Rechner ist noch nicht bereit" : "Ist der Rechner bereit?"
                        }
                        QQC2.BusyIndicator {
                            Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                            Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                            running: page.installer.checking
                            visible: running
                        }
                        PillButton {
                            flat: true
                            icon.name: "view-refresh"
                            text: "Erneut prüfen"
                            enabled: !page.installer.checking
                            onClicked: page.installer.refreshChecks()
                        }
                    }
                    Repeater {
                        model: page.checks

                        delegate: RowLayout {
                            id: checkRow

                            required property var modelData

                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            Kirigami.Icon {
                                Layout.alignment: Qt.AlignTop
                                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                                Layout.preferredHeight: Kirigami.Units.iconSizes.small
                                source: checkRow.modelData.level === "ok" ? "dialog-ok" : checkRow.modelData.level === "stopp" ? "dialog-error" : "dialog-warning"
                            }
                            QQC2.Label {
                                Layout.fillWidth: true
                                wrapMode: Text.WordWrap
                                color: checkRow.modelData.level === "stopp" ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
                                text: checkRow.modelData.text
                            }
                        }
                    }
                }
            }

            Card {
                Layout.fillWidth: true

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.smallSpacing

                    RowLayout {
                        Layout.fillWidth: true

                        Kirigami.Heading {
                            Layout.fillWidth: true
                            level: 3
                            text: "Platte"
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
                        text: "MikOS teilt seinen Bereich selbst auf: 2 GiB Startbereich, der Rest Btrfs mit Snapshots."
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

                        delegate: ColumnLayout {
                            id: diskRow

                            required property var modelData
                            readonly property string details: page.diskDetails(modelData)

                            Layout.fillWidth: true
                            spacing: 0

                            QQC2.RadioDelegate {
                                Layout.fillWidth: true
                                enabled: diskRow.modelData.modes.length > 0
                                checked: page.disk === diskRow.modelData.path
                                text: diskRow.modelData.path + "   ·   " + diskRow.modelData.size + (diskRow.modelData.model.length > 0 ? "   ·   " + diskRow.modelData.model : "")
                                      + (diskRow.modelData.modes.length > 0 ? "" : "   ·   zu klein (mindestens 30 GiB)")
                                onClicked: {
                                    page.disk = diskRow.modelData.path
                                    page.mode = diskRow.modelData.modes.length > 0 ? diskRow.modelData.modes[0] : "ganz"
                                    page.confirmed = false
                                    if (page.second === page.disk) {
                                        page.second = ""
                                    }
                                    page.recheck()
                                }
                            }
                            QQC2.Label {
                                Layout.fillWidth: true
                                Layout.leftMargin: Kirigami.Units.gridUnit * 2
                                visible: diskRow.details.length > 0
                                wrapMode: Text.WordWrap
                                color: diskRow.modelData.smart === "fehler" ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.disabledTextColor
                                text: diskRow.details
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

                    // Wohin auf der Platte (seit 0.44)
                    ColumnLayout {
                        Layout.fillWidth: true
                        Layout.topMargin: Kirigami.Units.largeSpacing
                        visible: page.chosen !== null && page.chosen.modes.length > 1
                        spacing: 0

                        QQC2.Label {
                            text: "Wie soll MikOS auf diese Platte?"
                            color: Kirigami.Theme.disabledTextColor
                        }
                        Repeater {
                            model: page.chosen ? page.chosen.modes : []

                            delegate: QQC2.RadioDelegate {
                                id: modeRow

                                required property string modelData

                                Layout.fillWidth: true
                                checked: page.mode === modelData
                                text: page.chosen ? page.modeText(modelData, page.chosen) : ""
                                onClicked: {
                                    page.mode = modeRow.modelData
                                    page.confirmed = false
                                    page.recheck()
                                }
                            }
                        }
                    }
                    QQC2.CheckBox {
                        Layout.fillWidth: true
                        Layout.leftMargin: Kirigami.Units.gridUnit * 2
                        visible: page.keep
                        checked: page.resetSettings
                        text: "Einstellungen zurücksetzen (Plasma und Programme) – die bisherigen kommen in einen Ordner im Persönlichen Ordner"
                        onToggled: page.resetSettings = checked
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        visible: page.objectionFor("mode").length > 0
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.negativeTextColor
                        text: page.objectionFor("mode")
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        visible: page.windowsFound
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.disabledTextColor
                        text: "Windows ist auf diesem Rechner: Es kommt ins Bootmenü von MikOS. Ist es mit BitLocker verschlüsselt, den Wiederherstellungsschlüssel bereitlegen – Windows fragt beim nächsten Start einmal danach."
                    }
                }
            }

            // Reihenfolge (seit 0.44): erst, was installiert wird und wohin (Platten, Aussehen, Programme), dann die
            // persönlichen Angaben und das Kennwort, zuletzt „Installieren“. Vom Feld „Voller Name“ (dort steht die
            // Schreibmarke) führt die Tabulatortaste so ohne Umweg bis zum Knopf – darauf verlässt sich die
            // ISO-Prüfung (mikos-repo: scripts/iso-probe.sh).
            // Zweite Platte (seit 0.44): nur, wenn es eine gibt
            Card {
                Layout.fillWidth: true
                visible: page.otherDisks.length > 0

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.smallSpacing

                    Kirigami.Heading {
                        level: 3
                        text: "Zweite Platte"
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        visible: page.keep
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.disabledTextColor
                        text: "Hatte das bisherige MikOS schon eine zweite Platte (Datenplatte oder /home), kommt sie von selbst wieder dazu – hier nichts wählen. Darauf wird nichts gelöscht."
                    }
                    QQC2.ComboBox {
                        Layout.fillWidth: true
                        model: [{ path: "", label: page.keep ? "Keine neue" : "Keine – nur die Platte für MikOS" }].concat(page.otherDisks.map(d => ({ path: d.path, label: d.path + " · " + d.size + (d.model.length > 0 ? " · " + d.model : "") })))
                        textRole: "label"
                        valueRole: "path"
                        currentIndex: Math.max(0, model.findIndex(o => o.path === page.second))
                        onActivated: {
                            page.second = currentValue
                            page.secondPart = ""
                            page.recheck()
                        }
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        visible: page.secondDisk !== null
                        spacing: 0

                        QQC2.RadioDelegate {
                            Layout.fillWidth: true
                            visible: !page.keep
                            checked: page.secondKind === "home"
                            text: "Als Persönlicher Ordner (/home) – alles darauf wird gelöscht"
                            onClicked: {
                                page.secondKind = "home"
                                page.recheck()
                            }
                        }
                        QQC2.RadioDelegate {
                            Layout.fillWidth: true
                            checked: page.secondKind === "daten"
                            text: "Als Datenplatte (/daten, im Persönlichen Ordner „Daten“) – alles darauf wird gelöscht"
                            onClicked: {
                                page.secondKind = "daten"
                                page.recheck()
                            }
                        }
                        QQC2.RadioDelegate {
                            Layout.fillWidth: true
                            enabled: page.secondDisk !== null && page.secondDisk.parts.some(p => p.mountable)
                            checked: page.secondKind === "einbinden"
                            text: "Vorhandene Daten einbinden, ohne etwas zu löschen (NTFS, ext4, Btrfs, XFS, exFAT, FAT)"
                            onClicked: {
                                page.secondKind = "einbinden"
                                const first = page.secondDisk.parts.find(p => p.mountable)
                                page.secondPart = first ? first.path : ""
                                page.recheck()
                            }
                        }
                        QQC2.ComboBox {
                            Layout.fillWidth: true
                            Layout.leftMargin: Kirigami.Units.gridUnit * 2
                            visible: page.secondKind === "einbinden"
                            model: page.secondDisk ? page.secondDisk.parts.filter(p => p.mountable).map(p => ({ path: p.path, label: p.path + " · " + p.size + " · " + p.fs + (p.label.length > 0 ? " · " + p.label : "") })) : []
                            textRole: "label"
                            valueRole: "path"
                            currentIndex: Math.max(0, model.findIndex(o => o.path === page.secondPart))
                            onActivated: {
                                page.secondPart = currentValue
                                page.recheck()
                            }
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            visible: page.secondKind !== "einbinden" && (page.keep ? page.keepEncrypted : page.encrypt)
                            wrapMode: Text.WordWrap
                            color: Kirigami.Theme.disabledTextColor
                            text: "Sie wird wie die erste verschlüsselt und beim Start mit entsperrt – kein zweites Kennwort."
                        }
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        visible: page.objectionFor("second").length > 0
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.negativeTextColor
                        text: page.objectionFor("second")
                    }
                }
            }

            // Aussehen (seit 0.44): gilt beim ersten Anmelden. Leer heißt: wie ausgeliefert.
            Card {
                Layout.fillWidth: true
                visible: page.lookShown

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.largeSpacing

                    Kirigami.Heading {
                        level: 3
                        text: "Aussehen"
                    }
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        QQC2.Label {
                            Layout.preferredWidth: Kirigami.Units.gridUnit * 7
                            text: "Darstellung"
                        }
                        PillButton {
                            text: "Dunkel"
                            checkable: true
                            checked: page.look !== "hell"
                            onClicked: page.look = ""
                        }
                        PillButton {
                            text: "Hell"
                            checkable: true
                            checked: page.look === "hell"
                            onClicked: page.look = "hell"
                        }
                        Item {
                            Layout.fillWidth: true
                        }
                    }
                    RowLayout {
                        Layout.fillWidth: true
                        visible: page.look !== "hell" && page.choices.tones.length > 1
                        spacing: Kirigami.Units.smallSpacing

                        QQC2.Label {
                            Layout.preferredWidth: Kirigami.Units.gridUnit * 7
                            text: "Farbton"
                        }
                        Repeater {
                            model: page.choices.tones

                            delegate: PillButton {
                                id: toneButton

                                required property var modelData
                                required property int index

                                text: modelData.name
                                checkable: true
                                checked: page.tone === modelData.id || (page.tone.length === 0 && index === 0)
                                onClicked: page.tone = index === 0 ? "" : toneButton.modelData.id
                            }
                        }
                        Item {
                            Layout.fillWidth: true
                        }
                    }
                    Flow {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        QQC2.Label {
                            width: Kirigami.Units.gridUnit * 7
                            height: Kirigami.Units.gridUnit * 2
                            verticalAlignment: Text.AlignVCenter
                            text: "Icons"
                        }
                        Repeater {
                            model: page.choices.icons

                            delegate: PillButton {
                                id: iconButton

                                required property var modelData
                                required property int index

                                text: modelData.name
                                tip: modelData.text
                                checkable: true
                                checked: page.icons === modelData.id || (page.icons.length === 0 && index === 0)
                                leftPadding: iconPreview.visible ? iconPreview.width + Kirigami.Units.largeSpacing * 1.4 : Kirigami.Units.largeSpacing * 1.6
                                onClicked: page.icons = index === 0 ? "" : iconButton.modelData.id

                                Image {
                                    id: iconPreview

                                    x: Kirigami.Units.largeSpacing * 0.8
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: Kirigami.Units.iconSizes.small
                                    height: width
                                    visible: iconButton.modelData.preview.length > 0
                                    source: visible ? "file://" + iconButton.modelData.preview : ""
                                    sourceSize.width: width * 2
                                    sourceSize.height: height * 2
                                    asynchronous: true
                                }
                            }
                        }
                    }
                    QQC2.Label {
                        text: "Wallpaper"
                        visible: page.choices.wallpapers.length > 0
                    }
                    Flow {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.largeSpacing
                        visible: page.choices.wallpapers.length > 0

                        Repeater {
                            model: page.choices.wallpapers

                            delegate: QQC2.ItemDelegate {
                                id: paperTile

                                required property var modelData
                                readonly property bool picked: page.wallpaper === modelData.id
                                                               || (page.wallpaper.length === 0 && modelData.id === "MikOS-Gipfel-Tag-und-Nacht")

                                width: Kirigami.Units.gridUnit * 9
                                height: Kirigami.Units.gridUnit * 6.6
                                padding: Kirigami.Units.smallSpacing
                                onClicked: page.wallpaper = modelData.id === "MikOS-Gipfel-Tag-und-Nacht" ? "" : modelData.id

                                background: Rectangle {
                                    radius: Kirigami.Units.gridUnit * 0.5
                                    color: paperTile.picked ? Kirigami.Theme.highlightColor : (paperTile.hovered ? Kirigami.Theme.hoverColor : "transparent")
                                }
                                contentItem: ColumnLayout {
                                    spacing: Kirigami.Units.smallSpacing / 2

                                    Image {
                                        Layout.fillWidth: true
                                        Layout.fillHeight: true
                                        fillMode: Image.PreserveAspectCrop
                                        asynchronous: true
                                        sourceSize.width: 320
                                        source: paperTile.modelData.preview.length > 0 ? "file://" + paperTile.modelData.preview : ""
                                    }
                                    QQC2.Label {
                                        Layout.fillWidth: true
                                        horizontalAlignment: Text.AlignHCenter
                                        elide: Text.ElideRight
                                        color: paperTile.picked ? Kirigami.Theme.highlightedTextColor : Kirigami.Theme.textColor
                                        text: paperTile.modelData.name
                                    }
                                }
                            }
                        }
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.disabledTextColor
                        text: "Gilt ab der ersten Anmeldung; alles lässt sich danach unter Aussehen ändern."
                    }
                }
            }

            // Programme (seit 0.44): Pakete gleich beim Installieren, Flatpaks beim ersten Start
            Card {
                Layout.fillWidth: true

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.largeSpacing

                    RowLayout {
                        Layout.fillWidth: true

                        Kirigami.Heading {
                            Layout.fillWidth: true
                            level: 3
                            text: "Programme" + (page.programs.length > 0 ? " (" + page.programs.length + " gewählt)" : "")
                        }
                        PillButton {
                            flat: true
                            icon.name: page.showPrograms ? "arrow-up" : "arrow-down"
                            text: page.showPrograms ? "Ausblenden" : "Auswählen"
                            onClicked: page.showPrograms = !page.showPrograms
                        }
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.disabledTextColor
                        text: "Dazu, was MikOS ohnehin mitbringt. Pakete von Arch kommen gleich mit, Flatpaks beim ersten Start. Alles lässt sich später unter Software ändern."
                    }
                    Repeater {
                        model: page.showPrograms ? page.choices.programs : []

                        delegate: ColumnLayout {
                            id: group

                            required property var modelData

                            Layout.fillWidth: true
                            spacing: 0

                            QQC2.Label {
                                font.weight: Font.DemiBold
                                text: group.modelData.category
                            }
                            Flow {
                                Layout.fillWidth: true
                                spacing: Kirigami.Units.smallSpacing

                                Repeater {
                                    model: group.modelData.items

                                    delegate: QQC2.CheckBox {
                                        id: programBox

                                        required property var modelData

                                        width: Kirigami.Units.gridUnit * 13
                                        enabled: !modelData.included
                                        checked: modelData.included || page.programs.indexOf(modelData.item) >= 0
                                        text: modelData.name + (modelData.included ? " (ist dabei)" : "")
                                        onToggled: page.toggleProgram(programBox.modelData.item, checked)
                                        QQC2.ToolTip.visible: hovered
                                        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                                        QQC2.ToolTip.text: modelData.summary
                                    }
                                }
                            }
                        }
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        visible: page.objectionFor("programs").length > 0
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.negativeTextColor
                        text: page.objectionFor("programs")
                    }
                }
            }

            Card {
                Layout.fillWidth: true

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.largeSpacing

                    Kirigami.Heading {
                        level: 3
                        text: "Rechner und Benutzer"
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
                            label: page.keep ? "Benutzername (wie im bisherigen MikOS)" : "Benutzername (klein, ohne Leerzeichen)"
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
                        Field {
                            label: "Tastatur (gilt gleich auch hier im Live-System)"
                            objection: page.objectionFor("keyboard")

                            QQC2.ComboBox {
                                Layout.fillWidth: true
                                model: page.choices.keyboards
                                textRole: "name"
                                valueRole: "id"
                                currentIndex: Math.max(0, page.choices.keyboards.findIndex(k => k.id === page.keyboard))
                                // Nur auf Wahl des Benutzers auch die Belegung der Sitzung umstellen – nicht schon, wenn beim
                                // Laden die Vorgabe eintrifft (das wären drei Programme und ein Signal ohne Nutzen).
                                onActivated: {
                                    if (page.keyboard !== currentValue) {
                                        page.keyboard = currentValue
                                        page.installer.setLiveKeyboard(currentValue)
                                    }
                                    page.recheck()
                                }
                            }
                        }
                        Field {
                            label: "Zeitzone"
                            objection: page.objectionFor("timezone")

                            QQC2.ComboBox {
                                Layout.fillWidth: true
                                model: page.choices.timezones
                                currentIndex: Math.max(0, page.choices.timezones.indexOf(page.timezone))
                                onActivated: {
                                    page.timezone = currentText
                                    page.recheck()
                                }
                            }
                        }
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.disabledTextColor
                        text: "Sprache Deutsch. Der Benutzer darf das System verwalten (sudo); root bleibt gesperrt."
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
                            text: "Verschlüsselung"
                        }
                        QQC2.Switch {
                            visible: !page.keep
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
                        text: page.keep ? (page.keepEncrypted ? "Die Platte bleibt verschlüsselt, mit dem bisherigen Kennwort. Zum Öffnen braucht der Installer es einmal."
                                                              : "Die Platte bleibt unverschlüsselt (wie bisher).")
                            : page.encrypt
                            ? "Der Rechner fragt bei jedem Start nach diesem Kennwort – mit der gewählten Tastatur, bevor irgendetwas anderes läuft."
                            : "Ohne Verschlüsselung kann jeder, der die Platte ausbaut, die Daten lesen. Für ein Notebook empfiehlt sie sich."
                    }
                    GridLayout {
                        Layout.fillWidth: true
                        visible: page.keep ? page.keepEncrypted : page.encrypt
                        columns: page.width >= Kirigami.Units.gridUnit * 40 ? 2 : 1
                        columnSpacing: Kirigami.Units.largeSpacing * 2
                        rowSpacing: Kirigami.Units.largeSpacing

                        Field {
                            label: page.keep ? "Bisheriges Kennwort der Platte" : "Kennwort für die Platte (mindestens 8 Zeichen, ohne Umlaute)"
                            objection: page.objectionFor("diskPassword")

                            QQC2.TextField {
                                id: cryptField

                                Layout.fillWidth: true
                                echoMode: TextInput.Password
                                onTextEdited: page.recheck()
                            }
                        }
                        Field {
                            visible: !page.keep
                            label: "Kennwort wiederholen"

                            QQC2.TextField {
                                id: cryptAgainField

                                Layout.fillWidth: true
                                echoMode: TextInput.Password
                                onTextEdited: page.recheck()
                            }
                        }
                    }
                    QQC2.CheckBox {
                        Layout.fillWidth: true
                        visible: page.keep ? page.keepEncrypted : page.encrypt
                        checked: page.recovery
                        text: page.keep ? "Einen neuen Wiederherstellungsschlüssel anlegen" : "Wiederherstellungsschlüssel anlegen (empfohlen)"
                        onToggled: page.recovery = checked
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        visible: (page.keep ? page.keepEncrypted : page.encrypt) && page.recovery
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.disabledTextColor
                        text: "Ein zweiter, langer Schlüssel für den Fall, dass das Kennwort vergessen ist. Er wird am Ende einmal gezeigt (auch als QR-Code zum Abfotografieren) und steht nirgends sonst – auch nicht im Protokoll."
                    }
                }
            }

            Card {
                Layout.fillWidth: true

                contentItem: ColumnLayout {
                    spacing: Kirigami.Units.largeSpacing

                    Kirigami.Heading {
                        level: 3
                        text: "Installieren"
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
                        text: page.confirmText()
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
                            enabled: page.confirmed && !page.installer.preview && page.installer.uefi && !page.blocked && !page.installer.running
                            onClicked: page.begin()
                            Keys.onReturnPressed: clicked()
                            Keys.onEnterPressed: clicked()
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: page.blocked ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.disabledTextColor
                            text: page.blocked ? "Erst oben beheben, was rot markiert ist."
                                : page.keep ? "Danach gibt es kein Zurück: Das bisherige System wird ersetzt (/home bleibt)."
                                : "Danach gibt es kein Zurück: Die Platte wird sofort neu aufgeteilt."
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
            // Der Wiederherstellungsschlüssel (seit 0.44): einmal gezeigt, nirgends gespeichert
            Card {
                Layout.fillWidth: true
                visible: page.installer.finished && page.installer.ok && page.installer.recoveryKey.length > 0

                contentItem: RowLayout {
                    spacing: Kirigami.Units.largeSpacing * 2

                    ColumnLayout {
                        Layout.fillWidth: true
                        Layout.alignment: Qt.AlignTop
                        spacing: Kirigami.Units.largeSpacing

                        Kirigami.Heading {
                            level: 3
                            text: "Wiederherstellungsschlüssel – jetzt aufschreiben"
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            text: "Ist das Kennwort der Platte vergessen, öffnet dieser Schlüssel sie: beim Start statt des Kennworts eingeben. "
                                  + "Er steht nirgends sonst – auch nicht im Protokoll. Aufschreiben oder den QR-Code abfotografieren und sicher aufbewahren."
                        }
                        QQC2.TextField {
                            Layout.fillWidth: true
                            readOnly: true
                            font.family: "monospace"
                            font.pointSize: Kirigami.Theme.defaultFont.pointSize * 1.15
                            text: page.installer.recoveryKey
                        }
                        QQC2.CheckBox {
                            id: notedBox

                            checked: page.keyNoted
                            text: "Ich habe den Schlüssel aufgeschrieben oder abfotografiert."
                            onToggled: page.keyNoted = checked
                        }
                    }
                    Image {
                        Layout.alignment: Qt.AlignTop
                        Layout.preferredWidth: Kirigami.Units.gridUnit * 9
                        Layout.preferredHeight: Kirigami.Units.gridUnit * 9
                        visible: page.installer.recoveryQr.length > 0
                        source: page.installer.recoveryQr
                        sourceSize.width: 360
                        sourceSize.height: 360
                        smooth: false
                    }
                }
            }
            RowLayout {
                Layout.fillWidth: true
                visible: page.installer.finished
                spacing: Kirigami.Units.smallSpacing

                PillButton {
                    id: restartButton

                    visible: page.installer.ok
                    enabled: page.installer.recoveryKey.length === 0 || page.keyNoted
                    highlighted: true
                    icon.name: "system-reboot"
                    text: "Neu starten"
                    onClicked: {
                        page.installer.forgetKey()
                        page.installer.reboot()
                    }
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
                    highlighted: true
                    icon.name: "view-refresh"
                    text: "Nochmal versuchen"
                    onClicked: page.begin()
                }
                PillButton {
                    visible: !page.installer.ok
                    icon.name: "document-save"
                    text: "Protokoll speichern …"
                    onClicked: logDialog.open()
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
                Item {
                    Layout.fillWidth: true
                    visible: !page.installer.ok
                }
            }
            QQC2.Label {
                Layout.fillWidth: true
                visible: page.installer.finished && !page.installer.ok
                wrapMode: Text.WordWrap
                color: Kirigami.Theme.disabledTextColor
                text: page.logMessage.length > 0 ? page.logMessage
                    : page.installer.touched ? "„Nochmal versuchen“ beginnt von vorn. Wurde im freien Bereich installiert, ist der Bereich jetzt belegt – dann unter „Zurück zu den Angaben“ eine andere Art wählen."
                    : "Das Protokoll hilft bei der Suche nach dem Grund – etwa auf einem USB-Stick sichern."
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

    FileDialog {
        id: logDialog

        title: "Protokoll der Installation speichern"
        fileMode: FileDialog.SaveFile
        defaultSuffix: "log"
        // Kein Vorschlag für den Namen: currentFile/selectedFile verlangen eine vorhandene Datei – sonst meldet Qt
        // eine Warnung, und der Selbsttest im Paketbau scheitert daran (20.12.2026).
        nameFilters: ["Protokoll (*.log)", "Alle Dateien (*)"]
        onAccepted: page.logMessage = page.installer.saveLog(selectedFile.toString())
    }
}
