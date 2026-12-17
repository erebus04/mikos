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
        type Installer = super::InstallerRust;

        /// Feststellen, ob es die Seite gibt, und die Platten lesen (im Hintergrund).
        #[qinvokable]
        fn load(self: Pin<&mut Self>);

        /// Die Schritte des Installers als JSON-Liste (Namen).
        #[qinvokable]
        #[cxx_name = "stepsJson"]
        fn steps_json(self: &Self) -> QString;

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
        let file = match installer::write_answers(&runtime, &answers, now()) {
            Ok(file) => file,
            Err(e) => return self.fail(&e),
        };
        drop(answers);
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
            let (ok, text) = installer::run(&mut SystemRunner, &tool(), Path::new(&file), &mut |line| {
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
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_ok(ok);
                this.as_mut().set_message(QString::from(&text));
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
