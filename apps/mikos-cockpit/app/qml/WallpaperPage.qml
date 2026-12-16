// Wallpaper: aus den installierten Hintergründen oder einem eigenen Bild wählen, den Ausschnitt
// für den Bildschirm festlegen und als Desktop-Hintergrund (auf allen Bildschirmen oder einem)
// und Sperrbildschirm setzen – oder eine Diashow aus einem Ordner einstellen.
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami

import io.github.erebus04.mikoscockpit

Kirigami.ScrollablePage {
    id: page

    // Die Verbindung zur Programmlogik (app/src/wallpapers.rs)
    readonly property Wallpapers backend: Wallpapers {}
    // [{ id, name, description, kind, path, preview, offset, isDefault, recommended, current }]
    readonly property var entries: JSON.parse(backend.entriesJson.length > 0 ? backend.entriesJson : "[]")
    // Anmeldebildschirm: { available, custom, image }
    readonly property var login: JSON.parse(backend.loginJson.length > 0 ? backend.loginJson : "{}")

    // Die angeschlossenen Bildschirme: Größe in echten Pixeln (für den Zuschnitt), Lage in
    // logischen Pixeln (damit Plasma weiß, welcher gemeint ist); der breiteste zuerst
    readonly property var screens: {
        const list = []
        for (const s of Qt.application.screens) {
            const w = Math.round(s.width * s.devicePixelRatio)
            const h = Math.round(s.height * s.devicePixelRatio)
            if (w > 0 && h > 0) {
                list.push({ label: w + " × " + h + (s.name ? "  (" + s.name + ")" : ""), width: w, height: h,
                            x: Math.round(s.virtualX), y: Math.round(s.virtualY), name: s.name || (w + " × " + h) })
            }
        }
        list.sort((a, b) => b.width / b.height - a.width / a.height || b.width - a.width || a.x - b.x)
        return list.length > 0 ? list : [{ label: "1920 × 1080", width: 1920, height: 1080, x: 0, y: 0, name: "1920 × 1080" }]
    }
    // nur auf dem gewählten Bildschirm setzen (bei mehreren)
    readonly property bool onlyScreen: screens.length > 1 && onlyScreenBox.checked
    property int screenIndex: 0
    readonly property var screen: screens[Math.min(screenIndex, screens.length - 1)]
    readonly property real targetAspect: screen.height / screen.width

    property string selectedId: ""
    property string customPath: ""
    property real offset: 0
    property bool showAll: false

    readonly property var customEntry: customPath.length > 0 ? ({
        id: "custom", name: customPath.split("/").pop(), description: "eigenes Bild", kind: "image",
        path: customPath, preview: customPath, offset: 0, isDefault: false, recommended: false, current: false
    }) : null
    readonly property var selected: customEntry ? customEntry : (entries.find(e => e.id === selectedId) ?? null)
    readonly property var shown: showAll ? entries
        : entries.filter(e => e.isDefault || e.recommended || e.current || e.kind === "package" || e.id === selectedId)
    readonly property int hiddenCount: entries.length - shown.length
    readonly property bool hasRecommended: entries.some(e => e.recommended)

    function select(entry) {
        customPath = ""
        selectedId = entry.id
        offset = entry.offset
        backend.dismissMessage()
    }

    // Vorauswahl: was gerade gesetzt ist, sonst das Standard-Wallpaper von MikOS, sonst der erste Eintrag
    function pickInitial() {
        if (selectedId.length > 0 || customPath.length > 0 || entries.length === 0) {
            return
        }
        const first = entries.find(e => e.current) ?? entries.find(e => e.isDefault) ?? entries[0]
        selectedId = first.id
        offset = first.offset
    }

    function reload() {
        backend.load(screen.width, screen.height)
    }

    // Vom Hauptfenster gerufen, wenn es wieder nach vorn kommt.
    function refreshFromSystem() {
        if (!backend.busy) {
            reload()
        }
    }

    // Für den Selbsttest im Paketbau: `path` als eigenes Bild wählen, den Ausschnitt verschieben
    // und setzen – derselbe Weg wie über „Eigenes Bild …“ und „Anwenden“.
    function selfTestApply(path) {
        customPath = path
        offset = -0.2
        backend.apply(selected.path, selected.name, selected.kind === "package", screen.width, screen.height,
                      offset, true, true, false, screen.x, screen.y)
    }

    // Für den Selbsttest: den Dialog der Diashow einmal öffnen und schließen, dann eine Diashow
    // aus `folder` nur für den gewählten Bildschirm und den Sperrbildschirm einstellen.
    // Für den Selbsttest: das eigene Bild für den Anmeldebildschirm übernehmen (derselbe Weg wie der Knopf)
    function selfTestLogin(path) {
        customPath = path
        offset = -0.2
        backend.applyLogin(selected.path, selected.name, false, screen.width, screen.height, offset)
    }

    function selfTestSlideshow(folder) {
        slideDialog.folder = folder
        slideDialog.open()
        slideDialog.close()
        backend.slideshow(folder, 900, true, true, true, screen.x, screen.y)
    }

    title: "Wallpaper"
    onEntriesChanged: pickInitial()
    onScreenChanged: reload()
    Component.onCompleted: reload()

    actions: [
        Kirigami.Action {
            text: "Diashow …"
            icon.name: "view-presentation"
            tooltip: "Die Bilder eines Ordners nacheinander zeigen"
            enabled: !page.backend.busy
            onTriggered: slideDialog.open()
        },
        Kirigami.Action {
            text: "Rückgängig"
            icon.name: "edit-undo"
            tooltip: page.backend.undoTime > 0
                     ? "Das Wallpaper vor dem letzten Setzen zurückholen (gesetzt am "
                       + new Date(page.backend.undoTime).toLocaleString(Qt.locale(), "dd.MM.yyyy, HH:mm") + " Uhr)"
                     : "Das Wallpaper vor dem letzten Setzen zurückholen"
            enabled: !page.backend.busy && page.backend.undoTime > 0
            onTriggered: page.backend.undo()
        },
        Kirigami.Action {
            text: "Eigenes Bild …"
            icon.name: "document-open"
            enabled: !page.backend.busy
            onTriggered: fileDialog.open()
        },
        Kirigami.Action {
            text: "Anwenden"
            icon.name: "dialog-ok-apply"
            enabled: !page.backend.busy && page.selected !== null && (desktopBox.checked || lockBox.checked)
            onTriggered: page.backend.apply(page.selected.path, page.selected.name, page.selected.kind === "package",
                                            page.screen.width, page.screen.height, page.offset,
                                            desktopBox.checked, lockBox.checked, page.onlyScreen, page.screen.x, page.screen.y)
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Kirigami.InlineMessage {
            Layout.fillWidth: true
            visible: page.backend.message.length > 0
            type: page.backend.messageOk ? Kirigami.MessageType.Positive : Kirigami.MessageType.Error
            text: page.backend.message
        }

        // was jetzt zu sehen ist
        QQC2.Label {
            Layout.fillWidth: true
            visible: page.backend.currentText.length > 0
            wrapMode: Text.WordWrap
            color: Kirigami.Theme.disabledTextColor
            text: "Jetzt – " + page.backend.currentText
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                text: "Bildschirm:"
            }
            QQC2.ComboBox {
                visible: page.screens.length > 1
                model: page.screens
                textRole: "label"
                currentIndex: page.screenIndex
                onActivated: index => page.screenIndex = index
            }
            QQC2.Label {
                visible: page.screens.length === 1
                text: page.screen.label
                font.weight: Font.DemiBold
            }
            Item {
                Layout.fillWidth: true
            }
            QQC2.BusyIndicator {
                Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                running: page.backend.busy
                visible: running
            }
        }

        // Das gewählte Bild: große Vorschau, Lage des Ausschnitts, wohin setzen
        Card {
            Layout.fillWidth: true
            visible: page.selected !== null

            contentItem: ColumnLayout {
                spacing: Kirigami.Units.largeSpacing

                Kirigami.Heading {
                    Layout.fillWidth: true
                    level: 3
                    text: page.selected ? page.selected.name : ""
                    elide: Text.ElideMiddle
                }

                CropPreview {
                    id: bigPreview

                    Layout.fillWidth: true
                    // nicht höher als 14 Zeilen, damit die Auswahl darunter sichtbar bleibt
                    Layout.maximumWidth: Math.min(Kirigami.Units.gridUnit * 60, Kirigami.Units.gridUnit * 14 / page.targetAspect)
                    Layout.alignment: Qt.AlignHCenter
                    source: page.selected ? page.backend.fileUrl(page.selected.preview) : ""
                    targetAspect: page.targetAspect
                    offset: page.offset
                    decodeWidth: 1920
                }

                RowLayout {
                    Layout.fillWidth: true
                    visible: page.selected !== null && page.selected.kind === "image" && bigPreview.movable
                    spacing: Kirigami.Units.smallSpacing

                    QQC2.Label {
                        text: "Lage des Ausschnitts:"
                    }
                    QQC2.Slider {
                        Layout.fillWidth: true
                        Layout.maximumWidth: Kirigami.Units.gridUnit * 24
                        from: -1
                        to: 1
                        // ohne feste Schritte: der Plasma-Stil zeichnet sonst für jeden einen Strich
                        stepSize: 0
                        value: page.offset
                        enabled: !page.backend.busy
                        onMoved: page.offset = value
                    }
                    PillButton {
                        text: "Mittig"
                        enabled: page.offset !== 0 && !page.backend.busy
                        onClicked: page.offset = 0
                    }
                    Item {
                        Layout.fillWidth: true
                    }
                }

                QQC2.Label {
                    Layout.fillWidth: true
                    visible: page.selected !== null && page.selected.kind === "package"
                    wrapMode: Text.WordWrap
                    color: Kirigami.Theme.disabledTextColor
                    text: "Wallpaper-Paket: Plasma wählt daraus selbst die Größe, die zum jeweiligen Bildschirm passt."
                }
                QQC2.Label {
                    Layout.fillWidth: true
                    visible: page.selected !== null && page.selected.kind === "image"
                    wrapMode: Text.WordWrap
                    color: Kirigami.Theme.disabledTextColor
                    text: "Das Bild wird auf " + page.screen.width + " × " + page.screen.height
                          + " zugeschnitten und unter ~/.local/share/wallpapers/mikos-cockpit abgelegt. Das Original bleibt unverändert."
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.largeSpacing

                    QQC2.Label {
                        text: "Setzen als:"
                    }
                    QQC2.CheckBox {
                        id: desktopBox
                        text: "Desktop-Hintergrund"
                        checked: true
                        enabled: !page.backend.busy
                    }
                    QQC2.CheckBox {
                        id: onlyScreenBox
                        visible: page.screens.length > 1
                        text: "nur auf " + page.screen.name
                        checked: false
                        enabled: !page.backend.busy && desktopBox.checked
                    }
                    QQC2.CheckBox {
                        id: lockBox
                        text: "Sperrbildschirm"
                        checked: true
                        enabled: !page.backend.busy
                    }
                    Item {
                        Layout.fillWidth: true
                    }
                }

                // Anmeldebildschirm: nur über das Werkzeug von mikos-sddm, mit Passwort
                RowLayout {
                    Layout.fillWidth: true
                    visible: page.backend.mikos
                    spacing: Kirigami.Units.smallSpacing

                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.disabledTextColor
                        text: "Anmeldebildschirm: " + (page.login.custom ? "eigenes Bild" : "Wallpaper von MikOS")
                              + (page.login.available ? " – ändern fragt nach dem Passwort." : " (lässt sich hier nicht ändern).")
                    }
                    PillButton {
                        visible: page.login.available === true
                        text: "Für die Anmeldung übernehmen"
                        icon.name: "system-users"
                        enabled: !page.backend.busy && page.selected !== null
                        onClicked: page.backend.applyLogin(page.selected.path, page.selected.name, page.selected.kind === "package",
                                                           page.screen.width, page.screen.height, page.offset)
                    }
                    PillButton {
                        visible: page.login.available === true && page.login.custom === true
                        text: "Vorgabe"
                        icon.name: "edit-undo"
                        enabled: !page.backend.busy
                        onClicked: page.backend.resetLogin()
                    }
                }

                // Größe des Anmeldebildschirms: MikOS berechnet sie aus der Pixeldichte; hier lässt sie sich nachstellen
                RowLayout {
                    Layout.fillWidth: true
                    visible: page.backend.mikos && page.login.available === true
                    spacing: Kirigami.Units.smallSpacing

                    QQC2.Label {
                        color: Kirigami.Theme.disabledTextColor
                        text: "Größe der Anmeldung:"
                    }
                    QQC2.Slider {
                        id: loginScale

                        // der gespeicherte Stand; nach dem Einlesen wieder auf ihn stellen
                        readonly property int saved: page.login.scale ?? 100

                        Layout.preferredWidth: Kirigami.Units.gridUnit * 12
                        from: 50
                        to: 200
                        stepSize: 5
                        snapMode: QQC2.Slider.SnapAlways
                        enabled: !page.backend.busy
                        onSavedChanged: value = saved
                        Component.onCompleted: value = saved
                        QQC2.ToolTip.text: "100 % ist die Größe, die MikOS für den Bildschirm berechnet. Ändern fragt nach dem Passwort; zu sehen nach dem nächsten Abmelden."
                        QQC2.ToolTip.visible: hovered && !pressed
                        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                    }
                    QQC2.Label {
                        Layout.minimumWidth: Kirigami.Units.gridUnit * 3
                        text: Math.round(loginScale.value) + " %"
                    }
                    PillButton {
                        text: "Übernehmen"
                        icon.name: "dialog-ok-apply"
                        enabled: !page.backend.busy && Math.round(loginScale.value) !== loginScale.saved
                        onClicked: page.backend.setLoginScale(Math.round(loginScale.value))
                    }
                    PillButton {
                        visible: loginScale.saved !== 100
                        text: "Berechnete Größe"
                        icon.name: "edit-undo"
                        enabled: !page.backend.busy
                        onClicked: page.backend.setLoginScale(100)
                    }
                    Item {
                        Layout.fillWidth: true
                    }
                }
            }
        }

        Kirigami.Heading {
            Layout.fillWidth: true
            level: 4
            text: "Auswahl"
        }

        // Auswahl
        GridLayout {
            Layout.fillWidth: true
            columns: Math.max(1, Math.floor(page.width / (Kirigami.Units.gridUnit * 20)))
            rowSpacing: Kirigami.Units.largeSpacing
            columnSpacing: Kirigami.Units.largeSpacing

            Repeater {
                model: page.shown

                delegate: Card {
                    id: card

                    required property var modelData
                    readonly property bool isSelected: page.customPath.length === 0 && page.selectedId === modelData.id

                    Layout.fillWidth: true
                    Layout.alignment: Qt.AlignTop
                    showClickFeedback: true
                    enabled: !page.backend.busy
                    onClicked: page.select(modelData)

                    contentItem: ColumnLayout {
                        spacing: Kirigami.Units.smallSpacing

                        CropPreview {
                            Layout.fillWidth: true
                            source: page.backend.fileUrl(card.modelData.preview)
                            targetAspect: page.targetAspect
                            offset: card.isSelected ? page.offset : card.modelData.offset
                            decodeWidth: 640

                            Rectangle {
                                anchors.fill: parent
                                color: "transparent"
                                border.width: card.isSelected ? 3 : 0
                                border.color: Kirigami.Theme.highlightColor
                            }
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.smallSpacing

                            Kirigami.Heading {
                                Layout.fillWidth: true
                                level: 4
                                text: card.modelData.name
                                elide: Text.ElideRight
                            }
                            QQC2.Label {
                                visible: card.modelData.current
                                text: "gesetzt"
                                color: Kirigami.Theme.positiveTextColor
                            }
                            Kirigami.Icon {
                                visible: card.modelData.lock
                                Layout.preferredWidth: Kirigami.Units.iconSizes.small
                                Layout.preferredHeight: Kirigami.Units.iconSizes.small
                                source: "system-lock-screen"
                                QQC2.ToolTip.text: "auf dem Sperrbildschirm"
                                QQC2.ToolTip.visible: lockHover.hovered

                                HoverHandler {
                                    id: lockHover
                                }
                            }
                            QQC2.Label {
                                visible: card.modelData.isDefault && !card.modelData.current
                                text: "Vorgabe"
                                color: Kirigami.Theme.disabledTextColor
                            }
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            text: card.modelData.description
                            color: Kirigami.Theme.disabledTextColor
                            elide: Text.ElideRight
                        }
                    }
                }
            }
        }

        PillButton {
            visible: page.hiddenCount > 0 || page.showAll
            text: page.showAll ? "Nur die Auswahl zeigen" : "Alle Bilder zeigen (" + page.hiddenCount + " weitere)"
            icon.name: page.showAll ? "view-list-icons" : "view-list-details"
            onClicked: page.showAll = !page.showAll
        }

        // Mehr Auswahl: das Paket mit den dunklen Hintergründen, solange es fehlt
        Card {
            Layout.fillWidth: true
            visible: !page.hasRecommended || page.backend.installing

            contentItem: RowLayout {
                spacing: Kirigami.Units.largeSpacing

                Kirigami.Icon {
                    Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                    Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                    source: "preferences-desktop-wallpaper"
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    Kirigami.Heading {
                        Layout.fillWidth: true
                        level: 4
                        text: "Mehr Wallpaper"
                        elide: Text.ElideRight
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: Kirigami.Theme.disabledTextColor
                        text: page.backend.installing
                            ? "Wird geladen und installiert …"
                            : "Dunkle Wallpaper, die zum Theme passen (Paket „archlinux-wallpaper“, rund 36 MB). Fragt nach dem Passwort."
                    }
                }
                QQC2.BusyIndicator {
                    Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                    Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                    running: page.backend.installing
                    visible: running
                }
                PillButton {
                    text: "Installieren"
                    icon.name: "download"
                    enabled: !page.backend.busy
                    onClicked: page.backend.installExtra()
                }
            }
        }

    }

    FileDialog {
        id: fileDialog

        title: "Eigenes Bild wählen"
        nameFilters: ["Bilder (*.png *.jpg *.jpeg *.webp *.avif *.jxl)", "Alle Dateien (*)"]
        onAccepted: {
            const path = page.backend.localPath(selectedFile)
            if (path.length > 0) {
                page.customPath = path
                page.offset = 0
                page.backend.dismissMessage()
            }
        }
    }

    FolderDialog {
        id: folderDialog

        title: "Ordner für die Diashow"
        onAccepted: {
            const path = page.backend.localPath(selectedFolder)
            if (path.length > 0) {
                slideDialog.folder = path
            }
        }
    }

    Kirigami.Dialog {
        id: slideDialog

        // der gewählte Ordner; vorbelegt mit den Hintergründen aus archlinux-wallpaper, wenn es sie gibt
        property string folder: page.backend.imageCount("/usr/share/backgrounds/archlinux") > 0 ? "/usr/share/backgrounds/archlinux" : ""
        readonly property int count: folder.length > 0 ? page.backend.imageCount(folder) : 0
        readonly property var intervals: [
            { label: "jede Minute", seconds: 60 }, { label: "alle 5 Minuten", seconds: 300 },
            { label: "alle 15 Minuten", seconds: 900 }, { label: "jede halbe Stunde", seconds: 1800 },
            { label: "jede Stunde", seconds: 3600 }, { label: "einmal am Tag", seconds: 86400 }
        ]

        title: "Diashow einstellen"
        padding: Kirigami.Units.largeSpacing
        preferredWidth: Kirigami.Units.gridUnit * 26
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Abbrechen"
                icon.name: "dialog-cancel"
                onTriggered: slideDialog.close()
            },
            Kirigami.Action {
                text: "Starten"
                icon.name: "media-playback-start"
                enabled: slideDialog.count > 0 && (slideDesktop.checked || slideLock.checked)
                onTriggered: {
                    slideDialog.close()
                    page.backend.slideshow(slideDialog.folder, slideDialog.intervals[intervalBox.currentIndex].seconds,
                                           slideDesktop.checked, slideLock.checked,
                                           page.screens.length > 1 && slideOnly.checked, page.screen.x, page.screen.y)
                }
            }
        ]

        ColumnLayout {
            spacing: Kirigami.Units.largeSpacing

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: "Plasma zeigt die Bilder des Ordners nacheinander und passt sie selbst an den Bildschirm an. Die Bilder bleiben, wo sie sind."
            }
            RowLayout {
                Layout.fillWidth: true

                QQC2.Label {
                    Layout.fillWidth: true
                    elide: Text.ElideMiddle
                    text: slideDialog.folder.length > 0 ? slideDialog.folder : "Kein Ordner gewählt"
                    font.weight: Font.DemiBold
                }
                PillButton {
                    text: "Ordner …"
                    icon.name: "folder-open"
                    onClicked: folderDialog.open()
                }
            }
            QQC2.Label {
                Layout.fillWidth: true
                visible: slideDialog.folder.length > 0
                color: slideDialog.count > 0 ? Kirigami.Theme.disabledTextColor : Kirigami.Theme.negativeTextColor
                text: slideDialog.count === 1 ? "1 Bild" : slideDialog.count > 0 ? slideDialog.count + " Bilder" : "In diesem Ordner liegen keine Bilder."
            }
            RowLayout {
                QQC2.Label {
                    text: "Wechsel:"
                }
                QQC2.ComboBox {
                    id: intervalBox

                    model: slideDialog.intervals
                    textRole: "label"
                    currentIndex: 2
                }
            }
            QQC2.CheckBox {
                id: slideDesktop

                text: "Desktop-Hintergrund"
                checked: true
            }
            QQC2.CheckBox {
                id: slideOnly

                Layout.leftMargin: Kirigami.Units.gridUnit
                visible: page.screens.length > 1
                enabled: slideDesktop.checked
                text: "nur auf " + page.screen.name
            }
            QQC2.CheckBox {
                id: slideLock

                text: "Sperrbildschirm"
                checked: false
            }
        }
    }
}
