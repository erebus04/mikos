// Bilder lesen, zuschneiden und speichern – mit den Bildformaten von Qt (und damit allen, die
// KDE anzeigen kann). Von Rust aus aufgerufen (src/imaging.rs).
#pragma once

#include <QtCore/QSize>
#include <QtCore/QString>

namespace ds {

// Größe eines Bildes in Pixeln, so wie es angezeigt wird (gedrehte Fotos eingerechnet).
// Ungültige Größe, wenn sich die Datei nicht als Bild lesen lässt.
QSize imageSize(const QString &path);

// Schneidet aus `source` den Ausschnitt (x, y, width, height) aus, bringt ihn auf
// targetWidth × targetHeight und speichert ihn als PNG nach `output`.
// Gibt einen leeren Text zurück, wenn alles geklappt hat, sonst die Fehlermeldung.
QString renderImage(const QString &source, int x, int y, int width, int height, int targetWidth, int targetHeight,
                    const QString &output);

} // namespace ds
