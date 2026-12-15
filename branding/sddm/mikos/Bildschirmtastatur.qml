// Bildschirmtastatur (Qt Virtual Keyboard). In einer eigenen Datei, damit der Anmeldebildschirm auch ohne
// das Modul startet – er lädt sie nur auf Wunsch. Teil des Anmeldebildschirms von MikOS, GPL-3.0-or-later.
import QtQuick
import QtQuick.VirtualKeyboard

InputPanel {
    id: tastatur
    // Höhe folgt der Breite (Seitenverhältnis der Tastatur); ein-/ausgeblendet wird über den Loader in Main.qml
}
