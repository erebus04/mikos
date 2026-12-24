//! Nur ein Fenster je Sitzung (seit 0.42). Startet MikOS Cockpit, während schon ein Fenster offen ist – über das
//! Startmenü oder den Update-Hinweis in der Taskleiste –, gibt der neue Start nur die gewünschte Seite an das offene
//! Fenster weiter und endet. So gibt es nicht zwei Fenster mit verschiedenem Stand, die beide etwas ändern könnten.
//!
//! Der Weg ist ein Unix-Socket im Laufzeitordner des Benutzers (`$XDG_RUNTIME_DIR`, nur für ihn lesbar). Über ihn
//! geht nur eine Zeile: die Seite (`system/updates`), eine Flatpak-Datei (`datei:/voller/Pfad`, seit 0.47 – Doppelklick in
//! der Dateiverwaltung) oder nichts. Was nicht so aussieht, wird verworfen.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Zeichenkette von Qt
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, request)]
        #[qproperty(i32, requests)]
        type Instance = super::InstanceRust;

        /// Auf weitere Starts hören (im Hintergrund). Jeder erhöht `requests`; `request` nennt die gewünschte Seite
        /// (leer: nur nach vorn holen).
        #[qinvokable]
        fn listen(self: Pin<&mut Self>);

        /// Die Flatpak-Datei, mit der dieses Fenster gestartet wurde (`datei:/voller/Pfad`), oder leer.
        #[qinvokable]
        #[cxx_name = "startFile"]
        fn start_file(self: &Self) -> QString;
    }

    impl cxx_qt::Threading for Instance {}
}

use core::pin::Pin;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::Mutex;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;

/// Der Socket des ersten Fensters, bis die Oberfläche ihn übernimmt (`listen`).
static LISTENER: Mutex<Option<UnixListener>> = Mutex::new(None);

/// Die Datei aus dem Aufruf dieses Fensters.
static START_FILE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Merkt sich die Datei für den Selbsttest, ohne nach einem anderen Fenster zu suchen.
pub fn remember_file(args: &[String]) {
    if let Some(file) = file_request(args) {
        let _ = START_FILE.set(file);
    }
}

/// Die Angabe für eine Flatpak-Datei aus dem Aufruf (`mikos-cockpit DATEI`), als `datei:/voller/Pfad`.
pub fn file_request(args: &[String]) -> Option<String> {
    let path = std::path::absolute(args.first().filter(|a| !a.starts_with('-'))?).ok()?;
    let text = format!("datei:{}", path.to_str()?);
    valid_request(&text).then_some(text)
}

#[derive(Default)]
pub struct InstanceRust {
    request: QString,
    requests: i32,
}

fn socket() -> Option<std::path::PathBuf> {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).filter(|p| p.is_absolute() && p.is_dir())?;
    Some(dir.join("mikos-cockpit-fenster.sock"))
}

/// Sieht eine Angabe aus wie eine Seite (`system`, `system/updates`)? Nur Kleinbuchstaben, höchstens zwei Teile.
pub fn valid_page(page: &str) -> bool {
    page.len() <= 40 && page.split('/').count() <= 2 && page.split('/').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_lowercase()))
}

/// Eine Seite oder eine Datei (Flatpak, seit 0.49 auch .exe, .msi, .deb und .rpm, seit 0.50 eine Umzugsdatei) mit vollem Pfad. Ob es sie gibt und was darin steckt, prüft erst das Ansehen.
pub fn valid_request(text: &str) -> bool {
    match text.strip_prefix("datei:") {
        Some(path) => path.len() <= 4096 && path.starts_with('/') && !path.chars().any(char::is_control)
            && (mikos_cockpit_core::flatpak_file::is_flatpak_file(std::path::Path::new(path)) || mikos_cockpit_core::foreign::is_foreign_file(std::path::Path::new(path))
                || mikos_cockpit_core::moving::is_move_file(std::path::Path::new(path))),
        None => valid_page(text),
    }
}

/// Gibt es schon ein Fenster, bekommt es die Seite (`page`, darf leer sein), und die Rückgabe ist `true`: Dieser
/// Start endet dann. Sonst übernimmt dieser Start den Socket und wird das eine Fenster.
pub fn forward_or_claim(page: &str) -> bool {
    if page.starts_with("datei:") {
        let _ = START_FILE.set(page.to_string());
    }
    let Some(path) = socket() else { return false };
    if let Ok(mut stream) = UnixStream::connect(&path) {
        let page = if valid_request(page) { page } else { "" };
        if stream.write_all(format!("{page}\n").as_bytes()).is_ok() {
            return true;
        }
    }
    // kein Fenster (oder ein übrig gebliebener Socket eines beendeten): übernehmen
    let _ = std::fs::remove_file(&path);
    if let Ok(listener) = UnixListener::bind(&path) {
        *LISTENER.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(listener);
    }
    false
}

impl qobject::Instance {
    pub fn start_file(&self) -> QString {
        START_FILE.get().map(QString::from).unwrap_or_default()
    }

    pub fn listen(self: Pin<&mut Self>) {
        let Some(listener) = LISTENER.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take() else { return };
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                let mut line = String::new();
                // höchstens ein Pfad – mehr braucht eine Angabe nicht
                if BufReader::new(std::io::Read::take(stream, 4200)).read_line(&mut line).is_err() {
                    continue;
                }
                let page = line.trim().to_string();
                let page = if valid_request(&page) { page } else { String::new() };
                let queued = qt_thread.queue(move |mut this| {
                    this.as_mut().set_request(QString::from(&page));
                    let next = this.rust().requests.wrapping_add(1);
                    this.as_mut().set_requests(next);
                });
                if queued.is_err() {
                    break;
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{file_request, valid_page, valid_request};

    #[test]
    fn nur_seiten_werden_weitergegeben() {
        for ok in ["system", "system/updates", "software/appimages"] {
            assert!(valid_page(ok), "{ok}");
        }
        for bad in ["", "/", "system/", "System", "system/updates/x", "../etc", "system updates", "a".repeat(41).as_str()] {
            assert!(!valid_page(bad), "{bad}");
        }
    }

    #[test]
    fn flatpak_dateien_werden_weitergegeben() {
        for ok in ["datei:/home/mike/Downloads/App 1.flatpak", "datei:/tmp/ä.flatpakref", "datei:/tmp/Setup.EXE", "datei:/tmp/MikOS-Umzug-pc.tar.gz", "system/updates"] {
            assert!(valid_request(ok), "{ok}");
        }
        for bad in ["datei:", "datei:App.flatpak", "datei:/etc/passwd", "datei:/a\n.flatpak", "/tmp/a.flatpak"] {
            assert!(!valid_request(bad), "{bad}");
        }
        let args = |a: &str| file_request(&[a.to_string()]);
        assert_eq!(args("/tmp/x/../a.flatpak").as_deref(), Some("datei:/tmp/x/../a.flatpak"));
        assert!(args("a.flatpak").unwrap().starts_with("datei:/"));
        assert!(args("--seite").is_none() && args("bild.png").is_none() && file_request(&[]).is_none());
    }
}
