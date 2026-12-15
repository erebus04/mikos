// Bildschirmtastatur (Qt Virtual Keyboard) mit deutscher Belegung, Englisch als zweite. In einer eigenen Datei,
// damit der Anmeldebildschirm auch ohne das Modul startet. Teil des Anmeldebildschirms von MikOS, GPL-3.0-or-later.
import QtQuick
import QtQuick.VirtualKeyboard
import QtQuick.VirtualKeyboard.Settings

InputPanel {
    id: tastatur
    // Höhe folgt der Breite (Seitenverhältnis der Tastatur); ein-/ausgeblendet wird über den Loader in Main.qml
    Component.onCompleted: {
        VirtualKeyboardSettings.activeLocales = ["de_DE", "en_US"]
        VirtualKeyboardSettings.locale = "de_DE"
    }
}
