//! Nur ein Fenster je Sitzung (seit 0.42). Startet MikOS Cockpit, während schon ein Fenster offen ist – über das
//! Startmenü oder den Update-Hinweis in der Taskleiste –, gibt der neue Start nur die gewünschte Seite an das offene
//! Fenster weiter und endet. So gibt es nicht zwei Fenster mit verschiedenem Stand, die beide etwas ändern könnten.
//!
//! Der Weg ist ein Unix-Socket im Laufzeitordner des Benutzers (`$XDG_RUNTIME_DIR`, nur für ihn lesbar). Über ihn
//! geht nur eine Zeile: die Seite (`system/updates`) oder nichts. Was nicht so aussieht, wird verworfen.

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

/// Gibt es schon ein Fenster, bekommt es die Seite (`page`, darf leer sein), und die Rückgabe ist `true`: Dieser
/// Start endet dann. Sonst übernimmt dieser Start den Socket und wird das eine Fenster.
pub fn forward_or_claim(page: &str) -> bool {
    let Some(path) = socket() else { return false };
    if let Ok(mut stream) = UnixStream::connect(&path) {
        let page = if valid_page(page) { page } else { "" };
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
    pub fn listen(self: Pin<&mut Self>) {
        let Some(listener) = LISTENER.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take() else { return };
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                let mut line = String::new();
                // höchstens 128 Bytes – mehr braucht eine Seite nicht
                if BufReader::new(std::io::Read::take(stream, 128)).read_line(&mut line).is_err() {
                    continue;
                }
                let page = line.trim().to_string();
                let page = if valid_page(&page) { page } else { String::new() };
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
    use super::valid_page;

    #[test]
    fn nur_seiten_werden_weitergegeben() {
        for ok in ["system", "system/updates", "software/appimages"] {
            assert!(valid_page(ok), "{ok}");
        }
        for bad in ["", "/", "system/", "System", "system/updates/x", "../etc", "system updates", "a".repeat(41).as_str()] {
            assert!(!valid_page(bad), "{bad}");
        }
    }
}
