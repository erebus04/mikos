//! Seite „Installieren“ (nur im Live-System des ISO): die Verbindung zur Oberfläche. Was gefragt, geprüft und
//! gestartet wird, steht in `mikos_cockpit_core::installer`. Installiert wird von `mikos-installieren` – diese
//! Seite reicht ihm die Angaben und zeigt, bei welchem Schritt er ist. Der Lauf hat einen eigenen Thread.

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
        #[qproperty(bool, available)]
        #[qproperty(bool, preview)]
        #[qproperty(bool, uefi)]
        #[qproperty(bool, busy)]
        #[qproperty(QString, disks_json, cxx_name = "disksJson")]
        #[qproperty(QString, disks_error, cxx_name = "disksError")]
        #[qproperty(bool, running)]
        #[qproperty(bool, finished)]
        #[qproperty(bool, ok)]
        #[qproperty(QString, message)]
        #[qproperty(i32, step)]
        #[qproperty(QString, last_line, cxx_name = "lastLine")]
        #[qproperty(QString, log_text, cxx_name = "logText")]
        #[qproperty(QString, checks_json, cxx_name = "checksJson")]
        #[qproperty(bool, checking)]
        #[qproperty(bool, touched)]
        #[qproperty(QString, recovery_key, cxx_name = "recoveryKey")]
        #[qproperty(QString, recovery_qr, cxx_name = "recoveryQr")]
        type Installer = super::InstallerRust;

        /// Feststellen, ob es die Seite gibt, und die Platten lesen (im Hintergrund).
        #[qinvokable]
        fn load(self: Pin<&mut Self>);

        /// Die Schritte des Installers als JSON-Liste (Namen).
        #[qinvokable]
        #[cxx_name = "stepsJson"]
        fn steps_json(self: &Self) -> QString;

        /// Ist der Rechner bereit? (im Hintergrund; Ergebnis in `checksJson`)
        #[qinvokable]
        #[cxx_name = "refreshChecks"]
        fn refresh_checks(self: Pin<&mut Self>);

        /// Die Auswahlen der Seite als JSON: Tastaturen, Zeitzonen, Farbtöne, Wallpaper, Icons, Programme.
        #[qinvokable]
        #[cxx_name = "choicesJson"]
        fn choices_json(self: &Self) -> QString;

        /// Die Tastatur des Live-Systems umstellen (damit Passwörter mit der gewählten Belegung getippt werden).
        #[qinvokable]
        #[cxx_name = "setLiveKeyboard"]
        fn set_live_keyboard(self: &Self, id: &QString);

        /// Das Protokoll des Installers an einen Ort kopieren (Adresse aus dem Dateidialog); Ergebnis: Satz dazu.
        #[qinvokable]
        #[cxx_name = "saveLog"]
        fn save_log(self: &Self, target: &QString) -> QString;

        /// Den gezeigten Wiederherstellungsschlüssel vergessen.
        #[qinvokable]
        #[cxx_name = "forgetKey"]
        fn forget_key(self: Pin<&mut Self>);

        /// Die Angaben prüfen (JSON wie `installer::Answers`); Ergebnis: JSON-Liste der Einwände.
        #[qinvokable]
        fn check(self: &Self, answers: &QString) -> QString;

        /// Installieren (im Hintergrund). Ohne Einwände gegen die Angaben, sonst geschieht nichts.
        #[qinvokable]
        fn start(self: Pin<&mut Self>, answers: &QString);

        /// Den Rechner neu starten (nach dem Installieren).
        #[qinvokable]
        fn reboot(self: &Self) -> bool;

        /// Die Adresse eines Wallpapers für die Bilder während der Installation – leer, wenn es die Datei nicht
        /// gibt (dann bleibt die Fläche einfarbig, statt dass Qt einen Fehler meldet).
        #[qinvokable]
        fn picture(self: &Self, path: &QString) -> QString;
    }

    impl cxx_qt::Threading for Installer {}
}

use core::pin::Pin;
use std::path::{Path, PathBuf};

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use mikos_cockpit_core::installer::{self, Answers, Disk};
use mikos_cockpit_core::run::SystemRunner;

/// So viele Zeilen der Ausgabe bleiben zum Nachlesen stehen.
const LOG_LINES: usize = 300;

/// Die Daten hinter dem Objekt `Installer`.
pub struct InstallerRust {
    /// Gibt es die Seite (Live-System mit Installer)?
    available: bool,
    /// nur zum Ansehen (`MIKOS_COCKPIT_INSTALLER_ANSICHT=1` auf einem installierten System): Start ist gesperrt
    preview: bool,
    /// über UEFI gestartet?
    uefi: bool,
    /// Werden die Platten gerade gelesen?
    busy: bool,
    /// die Platten zur Wahl (`installer::Disk`)
    disks_json: QString,
    /// warum sich keine lesen ließen
    disks_error: QString,
    /// Läuft die Installation?
    running: bool,
    /// Ist sie zu Ende (gelungen oder nicht)?
    finished: bool,
    /// gelungen?
    ok: bool,
    /// der Satz zum Ergebnis
    message: QString,
    /// der laufende Schritt (Stelle in `installer::STEPS`), -1: noch keiner
    step: i32,
    /// die letzte Zeile der Ausgabe, die etwas sagt
    last_line: QString,
    /// das Ende der Ausgabe zum Nachlesen
    log_text: QString,
    /// die Prüfung, ob der Rechner bereit ist (`installer::Check`)
    checks_json: QString,
    /// läuft die Prüfung?
    checking: bool,
    /// hat der Installer die Platte schon verändert?
    touched: bool,
    /// der Wiederherstellungsschlüssel nach der Installation (bis „notiert“)
    recovery_key: QString,
    /// … als QR-Code (Adresse eines SVG)
    recovery_qr: QString,
    log_lines: Vec<String>,
    disks: Vec<Disk>,
}

impl Default for InstallerRust {
    fn default() -> Self {
        Self {
            available: false,
            preview: false,
            uefi: false,
            busy: false,
            disks_json: QString::from("[]"),
            disks_error: QString::default(),
            running: false,
            finished: false,
            ok: false,
            message: QString::default(),
            step: -1,
            last_line: QString::default(),
            log_text: QString::default(),
            checks_json: QString::from("[]"),
            checking: false,
            touched: false,
            recovery_key: QString::default(),
            recovery_qr: QString::default(),
            log_lines: Vec::new(),
            disks: Vec::new(),
        }
    }
}

/// Die Wurzel des Systems; für den Selbsttest des Paketbaus ein Ordner mit nachgestelltem Live-System.
fn root() -> PathBuf {
    std::env::var_os("MIKOS_COCKPIT_SYSTEM_ROOT").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| PathBuf::from("/"))
}

fn tool() -> PathBuf {
    root().join(installer::TOOL.trim_start_matches('/'))
}

fn parse(answers: &QString) -> Answers {
    serde_json::from_str(&answers.to_string()).unwrap_or_default()
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl qobject::Installer {
    /// Feststellen, ob es die Seite gibt, und die Platten lesen.
    pub fn load(mut self: Pin<&mut Self>) {
        if *self.busy() || *self.running() {
            return;
        }
        let root = root();
        let live = installer::available(&root);
        // Nur zum Ansehen der Seite auf einem installierten System (für Bilder): Der Start bleibt gesperrt.
        let preview = !live && std::env::var_os("MIKOS_COCKPIT_INSTALLER_ANSICHT").is_some_and(|v| v == "1");
        self.as_mut().set_available(live || preview);
        self.as_mut().set_preview(preview);
        self.as_mut().set_uefi(root.join("sys/firmware/efi").is_dir());
        if !live {
            return;
        }
        self.as_mut().refresh_checks();
        self.as_mut().set_busy(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let result = installer::disks(&mut SystemRunner, &tool());
            let _ = qt_thread.queue(move |mut this| {
                match result {
                    Ok(disks) => {
                        this.as_mut().set_disks_json(QString::from(&serde_json::to_string(&disks).unwrap_or_else(|_| "[]".into())));
                        this.as_mut().set_disks_error(QString::default());
                        this.as_mut().rust_mut().disks = disks;
                    }
                    Err(e) => this.as_mut().set_disks_error(QString::from(&e)),
                }
                this.as_mut().set_busy(false);
            });
        });
    }

    /// Die Schritte des Installers.
    pub fn steps_json(&self) -> QString {
        QString::from(&serde_json::to_string(&installer::STEPS).unwrap_or_else(|_| "[]".into()))
    }

    /// Ist der Rechner bereit?
    pub fn refresh_checks(mut self: Pin<&mut Self>) {
        if *self.checking() || !installer::available(&root()) {
            return;
        }
        self.as_mut().set_checking(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let checks = installer::readiness(&mut SystemRunner, &tool()).unwrap_or_else(|e| {
                vec![installer::Check { level: "hinweis".into(), id: "pruefung".into(), text: e }]
            });
            let json = serde_json::to_string(&checks).unwrap_or_else(|_| "[]".into());
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_checks_json(QString::from(&json));
                this.as_mut().set_checking(false);
            });
        });
    }

    /// Die Auswahlen der Seite.
    pub fn choices_json(&self) -> QString {
        let root = root();
        let keyboards: Vec<serde_json::Value> = installer::KEYBOARDS.iter().map(|(id, name, ..)| serde_json::json!({ "id": id, "name": name })).collect();
        let icons: Vec<serde_json::Value> = mikos_cockpit_core::appearance::ICON_STYLES
            .iter()
            .map(|(id, stem, name, text)| {
                let preview = root.join(format!("usr/share/icons/{stem}-Dark/scalable/places/folder-downloads.svg"));
                serde_json::json!({ "id": id, "name": name, "text": text, "preview": if preview.is_file() { preview.display().to_string() } else { String::new() } })
            })
            .collect();
        let value = serde_json::json!({
            "keyboards": keyboards,
            "defaultKeyboard": installer::DEFAULT_KEYBOARD,
            "timezones": installer::timezones(&root),
            "defaultTimezone": installer::DEFAULT_TIMEZONE,
            "tones": installer::tones(&root),
            "wallpapers": installer::wallpapers(&root),
            "icons": icons,
            "programs": installer::programs(),
        });
        QString::from(&value.to_string())
    }

    /// Die Tastatur des Live-Systems umstellen (Plasma liest kxkbrc neu, wenn es das Signal bekommt).
    pub fn set_live_keyboard(&self, id: &QString) {
        let id = id.to_string();
        if !*self.available() || *self.preview() {
            return;
        }
        let Some((_, _, layout, variant)) = installer::KEYBOARDS.iter().find(|(k, ..)| *k == id) else { return };
        let (layout, variant) = (layout.to_string(), variant.to_string());
        std::thread::spawn(move || {
            let write = |key: &str, value: &str| {
                std::process::Command::new("kwriteconfig6")
                    .args(["--file", "kxkbrc", "--group", "Layout", "--key", key, value])
                    .stdin(std::process::Stdio::null())
                    .status()
            };
            let _ = write("Use", "true");
            let _ = write("LayoutList", &layout);
            let _ = write("VariantList", &variant);
            let _ = std::process::Command::new("dbus-send")
                .args(["--session", "--type=signal", "/Layouts", "org.kde.keyboard.reloadConfig"])
                .stdin(std::process::Stdio::null())
                .status();
        });
    }

    /// Das Protokoll sichern.
    pub fn save_log(&self, target: &QString) -> QString {
        let target = target.to_string();
        let path = target.strip_prefix("file://").unwrap_or(&target);
        let path = PathBuf::from(percent_decode(path));
        if !path.is_absolute() || path.file_name().is_none() {
            return QString::from("Dort lässt sich das Protokoll nicht ablegen.");
        }
        match std::fs::copy(root().join(installer::LOG.trim_start_matches('/')), &path) {
            Ok(_) => QString::from(&format!("Protokoll gesichert: {}", path.display())),
            Err(e) => QString::from(&format!("Das Protokoll ließ sich nicht sichern: {e}")),
        }
    }

    /// Den Schlüssel vergessen.
    pub fn forget_key(mut self: Pin<&mut Self>) {
        self.as_mut().set_recovery_key(QString::default());
        self.as_mut().set_recovery_qr(QString::default());
    }

    /// Die Angaben prüfen.
    pub fn check(&self, answers: &QString) -> QString {
        let list = installer::check(&parse(answers), &self.rust().disks);
        QString::from(&serde_json::to_string(&list).unwrap_or_else(|_| "[]".into()))
    }

    fn fail(mut self: Pin<&mut Self>, text: &str) {
        self.as_mut().set_ok(false);
        self.as_mut().set_message(QString::from(text));
        self.as_mut().set_finished(true);
    }

    /// Installieren.
    pub fn start(mut self: Pin<&mut Self>, answers: &QString) {
        if *self.running() {
            return;
        }
        let answers = parse(answers);
        if *self.preview() || !installer::available(&root()) {
            return self.fail("Installieren geht nur im Live-System des MikOS-ISO.");
        }
        if !installer::check(&answers, &self.rust().disks).is_empty() {
            return self.fail("Die Angaben sind nicht vollständig – nichts geändert.");
        }
        // Die Antworten enthalten Passwörter: nur in den Laufzeitordner des Benutzers (Arbeitsspeicher, 0700)
        let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute() && p.is_dir()) else {
            return self.fail("Es gibt keinen Laufzeitordner für die Angaben (XDG_RUNTIME_DIR) – nichts geändert.");
        };
        let now = now();
        let key_file = installer::key_file_path(&runtime, now);
        let file = match installer::write_answers(&runtime, &answers, Some(&key_file), now) {
            Ok(file) => file,
            Err(e) => return self.fail(&e),
        };
        drop(answers);
        self.as_mut().set_recovery_key(QString::default());
        self.as_mut().set_recovery_qr(QString::default());
        self.as_mut().set_touched(false);
        self.as_mut().rust_mut().log_lines.clear();
        self.as_mut().set_log_text(QString::default());
        self.as_mut().set_last_line(QString::default());
        self.as_mut().set_message(QString::default());
        self.as_mut().set_finished(false);
        self.as_mut().set_step(-1);
        self.as_mut().set_running(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let lines = qt_thread.clone();
            let outcome = installer::run(&mut SystemRunner, &tool(), Path::new(&file), &mut |line| {
                let line = mikos_cockpit_core::run::strip_ansi(line);
                let step = installer::step_of(&line);
                let _ = lines.queue(move |mut this| {
                    if let Some(step) = step {
                        this.as_mut().set_step(i32::try_from(step).unwrap_or(-1));
                    }
                    let shown = line.trim();
                    if !shown.is_empty() {
                        this.as_mut().set_last_line(QString::from(shown));
                        let log = &mut this.as_mut().rust_mut().log_lines;
                        log.push(line.clone());
                        if log.len() > LOG_LINES {
                            let extra = log.len() - LOG_LINES;
                            log.drain(..extra);
                        }
                        let text = this.rust().log_lines.join("\n");
                        this.as_mut().set_log_text(QString::from(&text));
                    }
                });
            });
            // Den Schlüssel legt der Installer erst am Ende ab; gelesen wird er einmal, die Datei ist danach weg
            let key = installer::take_key(&key_file);
            let qr = key.as_deref().map(installer::qr_svg).filter(|svg| !svg.is_empty())
                .map(|svg| format!("data:image/svg+xml;base64,{}", base64(svg.as_bytes()))).unwrap_or_default();
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_recovery_key(QString::from(key.as_deref().unwrap_or("")));
                this.as_mut().set_recovery_qr(QString::from(&qr));
                this.as_mut().set_ok(outcome.ok);
                this.as_mut().set_touched(outcome.touched);
                this.as_mut().set_step(i32::try_from(outcome.step).unwrap_or(-1));
                this.as_mut().set_message(QString::from(&outcome.text));
                this.as_mut().set_running(false);
                this.as_mut().set_finished(true);
            });
        });
    }

    /// Die Adresse eines Wallpapers, wenn es die Datei gibt.
    pub fn picture(&self, path: &QString) -> QString {
        let path = path.to_string();
        let plain = path.starts_with("/usr/share/wallpapers/") && !path.contains("..") && path.ends_with(".png");
        if plain && Path::new(&path).is_file() { QString::from(&format!("file://{path}")) } else { QString::default() }
    }

    /// Neu starten.
    pub fn reboot(&self) -> bool {
        match std::process::Command::new("systemctl").arg("reboot").stdin(std::process::Stdio::null()).spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                true
            }
            Err(_) => false,
        }
    }
}

/// Base64 für eine data:-Adresse (das Bild des QR-Codes).
fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16) | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8) | u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(ABC[(n >> 18) as usize & 63] as char);
        out.push(ABC[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { ABC[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { ABC[n as usize & 63] as char } else { '=' });
    }
    out
}

/// Eine Adresse aus dem Dateidialog (%20 usw.) als Pfad.
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Some(b) = std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adressen_umwandeln() {
        assert_eq!(percent_decode("/home/live/Mein%20Ordner/x.log"), "/home/live/Mein Ordner/x.log");
        assert_eq!(percent_decode("/a%2"), "/a%2");
        assert_eq!(percent_decode("/%C3%A4"), "/ä");
        assert_eq!(base64(b"MikOS"), "TWlrT1M=");
        assert_eq!(base64(b"ab"), "YWI=");
        assert_eq!(base64(b"abc"), "YWJj");
    }
}
