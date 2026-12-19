//! Bildverarbeitung über Qt (cpp/imaging.cpp): Größe lesen, zuschneiden, speichern. Qt liest alle
//! Formate, die auch die Vorschau in der Oberfläche anzeigen kann.
// Die Aufrufe aus QML und C++ übergeben ihre Angaben einzeln (so ruft die Seite sie); eine Struktur ginge an dieser
// Schnittstelle nur über JSON. Deshalb hier ohne die Grenze von clippy für die Zahl der Argumente.
#![allow(clippy::too_many_arguments)]

use std::path::{Path, PathBuf};

use cxx_qt_lib::QString;
use mikos_cockpit_core::wallpaper::{crop_rect, output_file};
use mikos_cockpit_core::Env;

#[cxx::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qsize.h");
        type QSize = cxx_qt_lib::QSize;

        include!("imaging.h");

        #[namespace = "ds"]
        #[rust_name = "image_size"]
        fn imageSize(path: &QString) -> QSize;

        #[namespace = "ds"]
        #[rust_name = "render_image"]
        fn renderImage(
            source: &QString,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            target_width: i32,
            target_height: i32,
            output: &QString,
        ) -> QString;
    }
}

/// Größe eines Bildes in Pixeln; `None`, wenn es sich nicht lesen lässt.
pub fn image_size(path: &Path) -> Option<(u32, u32)> {
    let size = ffi::image_size(&QString::from(&*path.to_string_lossy()));
    (size.is_valid() && size.width() > 0 && size.height() > 0).then(|| (size.width() as u32, size.height() as u32))
}

/// Schneidet `source` für einen Bildschirm der Größe `target` zu und legt das Ergebnis im eigenen
/// Wallpaper-Ordner ab. `offset` ist die Lage des Ausschnitts (−1 … 1, 0 = mittig).
///
/// Passt das Bild schon genau, wird nichts kopiert und der Pfad des Originals zurückgegeben.
pub fn render_wallpaper(env: &Env, source: &Path, target: (u32, u32), offset: f64) -> Result<PathBuf, String> {
    let name = source.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if !source.is_file() {
        return Err(format!("Die Datei „{}“ gibt es nicht.", source.display()));
    }
    let size = image_size(source).ok_or_else(|| format!("„{name}“ lässt sich nicht als Bild lesen."))?;
    if size == target {
        return Ok(source.to_path_buf());
    }
    let crop = crop_rect(size, target, offset);
    let out = output_file(env, source, target, offset);
    let dir = out.parent().ok_or("Der Wallpaper-Ordner ist ungültig.")?;
    std::fs::create_dir_all(dir).map_err(|e| format!("Der Ordner {} lässt sich nicht anlegen: {e}", dir.display()))?;
    // erst daneben schreiben, dann umbenennen: Plasma sieht nie eine halbfertige Datei
    let part = out.with_extension("png.part");
    let error = ffi::render_image(
        &QString::from(&*source.to_string_lossy()),
        crop.x as i32,
        crop.y as i32,
        crop.width as i32,
        crop.height as i32,
        target.0 as i32,
        target.1 as i32,
        &QString::from(&*part.to_string_lossy()),
    )
    .to_string();
    if !error.is_empty() {
        let _ = std::fs::remove_file(&part);
        return Err(error);
    }
    std::fs::rename(&part, &out).map_err(|e| format!("Die Datei {} lässt sich nicht schreiben: {e}", out.display()))?;
    Ok(out)
}
