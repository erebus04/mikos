//! Wallpaper-Seite: die Verbindung zur Oberfläche. Die Auswahl und das Setzen stehen in
//! `mikos_cockpit_core::wallpaper`, das Zuschneiden in `imaging`. Zuschneiden und Setzen laufen
//! in einem eigenen Thread, damit das Fenster dabei bedienbar bleibt.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Zeichenkette von Qt
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qurl.h");
        /// Adresse von Qt
        type QUrl = cxx_qt_lib::QUrl;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, entries_json, cxx_name = "entriesJson")]
        #[qproperty(bool, mikos)]
        #[qproperty(bool, busy)]
        #[qproperty(bool, installing)]
        #[qproperty(QString, message)]
        #[qproperty(bool, message_ok, cxx_name = "messageOk")]
        #[qproperty(f64, undo_time, cxx_name = "undoTime")]
        #[qproperty(QString, current_text, cxx_name = "currentText")]
        #[qproperty(QString, login_json, cxx_name = "loginJson")]
        type Wallpapers = super::WallpapersRust;

        /// Die Auswahl für einen Bildschirm dieser Größe (in Pixeln) einlesen.
        #[qinvokable]
        fn load(self: Pin<&mut Self>, target_width: i32, target_height: i32);

        /// Dateipfad zu einer Adresse aus dem Dateidialog.
        #[qinvokable]
        #[cxx_name = "localPath"]
        fn local_path(self: &Wallpapers, url: &QUrl) -> QString;

        /// Adresse zu einem Dateipfad, für die Vorschau.
        #[qinvokable]
        #[cxx_name = "fileUrl"]
        fn file_url(self: &Wallpapers, path: &QString) -> QUrl;

        /// Die Meldung des letzten Setzens ausblenden.
        #[qinvokable]
        #[cxx_name = "dismissMessage"]
        fn dismiss_message(self: Pin<&mut Self>);

        /// Das Paket mit den zum Design passenden Hintergründen installieren. Fragt über das
        /// System nach dem Verwalter-Passwort; danach wird die Auswahl neu eingelesen.
        #[qinvokable]
        #[cxx_name = "installExtra"]
        fn install_extra(self: Pin<&mut Self>);

        /// Den Hintergrund vor dem letzten Setzen zurückholen (Desktop und Sperrbildschirm).
        #[qinvokable]
        fn undo(self: Pin<&mut Self>);

        /// Ein Wallpaper setzen. `path` ist der Ordner eines Pakets oder eine Bilddatei; Bilder
        /// werden vorher für den Bildschirm zugeschnitten.
        #[qinvokable]
        fn apply(
            self: Pin<&mut Self>,
            path: &QString,
            name: &QString,
            is_package: bool,
            target_width: i32,
            target_height: i32,
            offset: f64,
            desktop: bool,
            lock: bool,
            only_screen: bool,
            screen_x: i32,
            screen_y: i32,
        );

        /// Eine Diashow aus den Bildern eines Ordners einstellen; `interval` in Sekunden.
        #[qinvokable]
        fn slideshow(
            self: Pin<&mut Self>,
            folder: &QString,
            interval: i32,
            desktop: bool,
            lock: bool,
            only_screen: bool,
            screen_x: i32,
            screen_y: i32,
        );

        /// Das Bild als Hintergrund des Anmeldebildschirms setzen (über das Werkzeug von mikos-settings,
        /// fragt nach dem Passwort). Bilder werden wie beim Setzen zugeschnitten.
        #[qinvokable]
        #[cxx_name = "applyLogin"]
        fn apply_login(
            self: Pin<&mut Self>,
            path: &QString,
            name: &QString,
            is_package: bool,
            target_width: i32,
            target_height: i32,
            offset: f64,
        );

        /// Den Hintergrund des Anmeldebildschirms auf den von MikOS zurücksetzen.
        #[qinvokable]
        #[cxx_name = "resetLogin"]
        fn reset_login(self: Pin<&mut Self>);

        /// Das Modul „Anmeldebildschirm“ der Systemeinstellungen öffnen (kcmshell6, sonst Systemeinstellungen) –
        /// dort stehen Größe, Bildschirme, Tastatur und die automatische Anmeldung. `false`: ging nicht.
        #[qinvokable]
        #[cxx_name = "openLoginSettings"]
        fn open_login_settings(self: &Self) -> bool;

        /// Zahl der Bilder in einem Ordner (für den Dialog der Diashow).
        #[qinvokable]
        #[cxx_name = "imageCount"]
        fn image_count(self: &Wallpapers, folder: &QString) -> i32;
    }

    impl cxx_qt::Threading for Wallpapers {}
}

use core::pin::Pin;
use std::path::Path;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QString, QUrl};
use mikos_cockpit_core::run::SystemRunner;
use mikos_cockpit_core::login;
use mikos_cockpit_core::wallpaper::{self, Kind, ScreenAt};
use mikos_cockpit_core::{Defaults, Env};

use crate::imaging;

/// Die Daten hinter dem Objekt `Wallpapers`.
#[derive(Default)]
pub struct WallpapersRust {
    /// die Auswahl als JSON-Liste
    entries_json: QString,
    /// Ist das ein MikOS-System?
    mikos: bool,
    /// Läuft gerade ein Zuschnitt, das Setzen oder eine Installation?
    busy: bool,
    /// Wird gerade das Zusatzpaket installiert?
    installing: bool,
    /// Ergebnis des letzten Setzens, leer wenn es nichts zu melden gibt
    message: QString,
    /// Hat das letzte Setzen geklappt?
    message_ok: bool,
    /// Zeitpunkt des festgehaltenen Hintergrunds in Millisekunden seit 1970, 0 wenn es keinen gibt
    undo_time: f64,
    /// was auf Desktop und Sperrbildschirm zu sehen ist, in Worten
    current_text: QString,
    /// Stand des Anmeldebildschirms als JSON (`mikos_cockpit_core::login::State`)
    login_json: QString,
    /// Bildschirmgröße des letzten Einlesens
    target: (u32, u32),
}

fn size(width: i32, height: i32) -> (u32, u32) {
    (width.clamp(1, 32_768) as u32, height.clamp(1, 32_768) as u32)
}

/// Zuschneiden (bei Bildern) und Setzen. Läuft im Hintergrund-Thread.
#[allow(clippy::too_many_arguments)]
pub fn apply_wallpaper(path: &str, name: &str, kind: Kind, target: (u32, u32), offset: f64, desktop: bool, lock: bool,
                       screen: Option<ScreenAt>) -> (bool, String) {
    if !desktop && !lock {
        return wallpaper::summarize(name, &[]);
    }
    let env = Env::from_system();
    let mut final_path = path.to_string();
    let mut rendered = None;
    if kind == Kind::Image {
        match imaging::render_wallpaper(&env, Path::new(path), target, offset) {
            Ok(out) => {
                final_path = out.to_string_lossy().into_owned();
                rendered = Some(out).filter(|o| o.as_path() != Path::new(path));
            }
            Err(e) => return (false, e),
        }
    }
    // für „Rückgängig“ festhalten, was jetzt gesetzt ist
    wallpaper::remember(&env, std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0));
    let steps = wallpaper::apply(&mut SystemRunner, &final_path, kind, desktop, lock, screen);
    let mut result = wallpaper::summarize(name, &steps);
    if result.0 && desktop && screen.is_some() {
        result.1 = result.1.replacen("als Desktop-Hintergrund", "als Desktop-Hintergrund dieses Bildschirms", 1);
    }
    // ältere Zuschnitte desselben Bildes aufräumen – nur wenn der neue wirklich überall gesetzt ist
    if let (true, true, true, None, Some(out)) = (result.0, desktop, lock, screen, &rendered) {
        for old in wallpaper::stale_outputs(&env, out) {
            let _ = std::fs::remove_file(old);
        }
    }
    result
}

impl qobject::Wallpapers {
    /// Die Auswahl einlesen.
    pub fn load(mut self: Pin<&mut Self>, target_width: i32, target_height: i32) {
        let target = size(target_width, target_height);
        self.as_mut().rust_mut().target = target;
        let env = Env::from_system();
        let defaults = Defaults::load(&env.defaults_file);
        let entries = wallpaper::catalog(&env, defaults.as_ref(), target);
        self.as_mut().set_current_text(QString::from(&wallpaper::describe_current(&env, &entries)));
        self.as_mut().set_login_json(QString::from(&login::state_json(defaults.as_ref())));
        self.as_mut().set_mikos(defaults.is_some());
        self.as_mut().set_undo_time(wallpaper::previous(&env).map_or(0.0, |p| p.time.max(1) as f64 * 1000.0));
        self.as_mut().set_entries_json(QString::from(&wallpaper::catalog_json(&entries)));
    }

    /// Dateipfad zu einer Adresse.
    pub fn local_path(&self, url: &QUrl) -> QString {
        url.to_local_file().unwrap_or_default()
    }

    /// Adresse zu einem Dateipfad.
    pub fn file_url(&self, path: &QString) -> QUrl {
        QUrl::from_local_file(path)
    }

    /// Meldung ausblenden.
    pub fn dismiss_message(self: Pin<&mut Self>) {
        self.set_message(QString::default());
    }

    /// Das Zusatzpaket installieren (im Hintergrund).
    pub fn install_extra(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_installing(true);
        self.as_mut().set_message(QString::default());
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let (ok, text) = wallpaper::install_extra(&mut SystemRunner);
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_message_ok(ok);
                this.as_mut().set_message(QString::from(&text));
                this.as_mut().set_installing(false);
                this.as_mut().set_busy(false);
                let (w, h) = this.rust().target;
                this.load(w as i32, h as i32);
            });
        });
    }

    /// Den vorherigen Hintergrund zurückholen (im Hintergrund).
    pub fn undo(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_message(QString::default());
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let (ok, text) = wallpaper::undo(&mut SystemRunner, &Env::from_system());
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_message_ok(ok);
                this.as_mut().set_message(QString::from(&text));
                this.as_mut().set_busy(false);
                let (w, h) = this.rust().target;
                this.load(w as i32, h as i32);
            });
        });
    }

    /// Ein Wallpaper setzen (im Hintergrund).
    #[allow(clippy::too_many_arguments)]
    pub fn apply(
        mut self: Pin<&mut Self>,
        path: &QString,
        name: &QString,
        is_package: bool,
        target_width: i32,
        target_height: i32,
        offset: f64,
        desktop: bool,
        lock: bool,
        only_screen: bool,
        screen_x: i32,
        screen_y: i32,
    ) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_message(QString::default());

        let (path, name) = (path.to_string(), name.to_string());
        let kind = if is_package { Kind::Package } else { Kind::Image };
        let target = size(target_width, target_height);
        let screen = only_screen.then_some(ScreenAt { x: screen_x, y: screen_y });
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let (ok, text) = apply_wallpaper(&path, &name, kind, target, offset, desktop, lock, screen);
            // zurück im Thread der Oberfläche: Ergebnis zeigen und die Auswahl neu einlesen
            // (das gesetzte Wallpaper ist jetzt ein anderes)
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_message_ok(ok);
                this.as_mut().set_message(QString::from(&text));
                this.as_mut().set_busy(false);
                let (w, h) = this.rust().target;
                this.load(w as i32, h as i32);
            });
        });
    }

    /// Eine Diashow einstellen (im Hintergrund).
    #[allow(clippy::too_many_arguments)]
    pub fn slideshow(
        mut self: Pin<&mut Self>,
        folder: &QString,
        interval: i32,
        desktop: bool,
        lock: bool,
        only_screen: bool,
        screen_x: i32,
        screen_y: i32,
    ) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_message(QString::default());
        let folder = std::path::PathBuf::from(folder.to_string());
        let screen = only_screen.then_some(ScreenAt { x: screen_x, y: screen_y });
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let env = Env::from_system();
            wallpaper::remember(&env, std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0));
            let (ok, text) = match wallpaper::apply_slideshow(&mut SystemRunner, &folder, u64::try_from(interval).unwrap_or(0), desktop, lock, screen) {
                Err(why) => (false, why),
                Ok(steps) => {
                    let (ok, text) = wallpaper::summarize("Die Diashow", &steps);
                    (ok, text.replacen("„Die Diashow“ ist gesetzt als", "Die Diashow läuft jetzt als", 1))
                }
            };
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_message_ok(ok);
                this.as_mut().set_message(QString::from(&text));
                this.as_mut().set_busy(false);
                let (w, h) = this.rust().target;
                this.load(w as i32, h as i32);
            });
        });
    }

    /// Zahl der Bilder in einem Ordner.
    pub fn image_count(&self, folder: &QString) -> i32 {
        i32::try_from(wallpaper::image_count(std::path::Path::new(&folder.to_string()))).unwrap_or(i32::MAX)
    }

    /// Im Hintergrund arbeiten, danach Ergebnis zeigen und neu einlesen.
    fn work(mut self: Pin<&mut Self>, job: impl FnOnce() -> (bool, String) + Send + 'static) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_message(QString::default());
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let (ok, text) = job();
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_message_ok(ok);
                this.as_mut().set_message(QString::from(&text));
                this.as_mut().set_busy(false);
                let (w, h) = this.rust().target;
                this.load(w as i32, h as i32);
            });
        });
    }

    /// Hintergrund des Anmeldebildschirms setzen (im Hintergrund).
    pub fn apply_login(self: Pin<&mut Self>, path: &QString, name: &QString, is_package: bool, target_width: i32,
                       target_height: i32, offset: f64) {
        let (path, name) = (path.to_string(), name.to_string());
        let target = size(target_width, target_height);
        self.work(move || {
            let env = Env::from_system();
            let defaults = Defaults::load(&env.defaults_file);
            // Pakete: das Bild in der passenden Größe; Einzelbilder: zugeschnitten wie beim Setzen
            let image = if is_package {
                // der Anmeldebildschirm ist dunkel: aus einem Paket mit heller und dunkler Fassung die dunkle
                match wallpaper::best_package_image_in(Path::new(&path), target, true) {
                    Some(p) => p,
                    None => return (false, "In diesem Wallpaper-Paket fand sich kein Bild.".to_string()),
                }
            } else {
                match imaging::render_wallpaper(&env, Path::new(&path), target, offset) {
                    Ok(out) => out,
                    Err(e) => return (false, e),
                }
            };
            login::apply(&mut SystemRunner, defaults.as_ref(), &image, &name)
        });
    }

    /// Das Modul „Anmeldebildschirm“ öffnen: als eigenes Fenster (kcmshell6), sonst in den Systemeinstellungen.
    pub fn open_login_settings(&self) -> bool {
        for program in ["kcmshell6", "systemsettings"] {
            if let Ok(mut child) = std::process::Command::new(program).arg(login::SETTINGS_MODULE).stdin(std::process::Stdio::null()).spawn() {
                // auf das Ende warten, damit kein Zombie zurückbleibt – ohne das Fenster aufzuhalten
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                return true;
            }
        }
        false
    }

    /// Hintergrund des Anmeldebildschirms zurücksetzen (im Hintergrund).
    pub fn reset_login(self: Pin<&mut Self>) {
        self.work(|| {
            let env = Env::from_system();
            login::reset(&mut SystemRunner, Defaults::load(&env.defaults_file).as_ref())
        });
    }
}
