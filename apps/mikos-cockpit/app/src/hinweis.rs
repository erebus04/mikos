//! Update-Hinweis in der Taskleiste (`mikos-cockpit --hinweis`, seit 0.29): die Verbindung zur
//! kleinen Oberfläche in `qml/Hinweis.qml`. Gezählt wird in `mikos_cockpit_core::notice`, immer
//! in einem eigenen Thread. Der Hinweis installiert nichts – er öffnet MikOS Cockpit. Seit 0.42 meldet er auch
//! einen schlechten Zustand (Platte warnt, Dateisystem zählt Fehler, Platz fast aus), einmal am Tag gelesen.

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
        #[qproperty(i32, total)]
        #[qproperty(QString, summary)]
        #[qproperty(bool, busy)]
        #[qproperty(bool, checked)]
        #[qproperty(bool, self_test, cxx_name = "selfTest")]
        #[qproperty(QString, alarm_level, cxx_name = "alarmLevel")]
        #[qproperty(QString, alarm_text, cxx_name = "alarmText")]
        type Hinweis = super::HinweisRust;

        /// Den Zustand lesen (kein Netz, im Hintergrund): Meldet etwas an Platten, Dateisystem oder Platz, stehen
        /// Stufe und Satz in `alarmLevel` und `alarmText` (sonst leer).
        #[qinvokable]
        #[cxx_name = "checkHealth"]
        fn check_health(self: Pin<&mut Self>);

        /// MikOS Cockpit beim Zustand öffnen.
        #[qinvokable]
        #[cxx_name = "openHealth"]
        fn open_health(self: &Hinweis);

        /// Nach Updates suchen (Netz). Läuft schon eine Suche, geschieht nichts.
        #[qinvokable]
        fn check(self: Pin<&mut Self>);

        /// Ein Stempel, der sich ändert, wenn Pakete, Flatpaks oder AppImages installiert,
        /// aktualisiert oder entfernt wurden (nur Zeitstempel von Ordnern, kein Netz).
        #[qinvokable]
        fn stamp(self: &Hinweis) -> QString;

        /// MikOS Cockpit bei den Updates öffnen.
        #[qinvokable]
        fn open(self: &Hinweis);
    }

    impl cxx_qt::Threading for Hinweis {}
}

use core::pin::Pin;
use std::time::UNIX_EPOCH;

use cxx_qt::Threading;
use cxx_qt_lib::QString;
use mikos_cockpit_core::appimage::Paths;
use mikos_cockpit_core::env::Env;
use mikos_cockpit_core::notice;
use mikos_cockpit_core::run::{trace, SystemRunner};

/// Die Daten hinter dem Objekt `Hinweis`.
pub struct HinweisRust {
    /// wie viele Updates anstehen
    total: i32,
    /// der Stand in einem Satz
    summary: QString,
    busy: bool,
    /// Es wurde mindestens einmal gesucht.
    checked: bool,
    /// `--selftest`: laden, melden, beenden
    self_test: bool,
    /// was der Zustand meldet (`warn` oder `bad`; leer: nichts) und der Satz dazu
    alarm_level: QString,
    alarm_text: QString,
}

impl Default for HinweisRust {
    fn default() -> Self {
        Self {
            total: 0,
            summary: QString::from("Noch nicht nach Updates gesucht."),
            busy: false,
            checked: false,
            self_test: std::env::args().any(|a| a == "--selftest"),
            alarm_level: QString::default(),
            alarm_text: QString::default(),
        }
    }
}

impl qobject::Hinweis {
    pub fn check(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let env = Env::from_system();
            let found = notice::count(&mut SystemRunner, &Paths::from_env(&env));
            trace(&format!("Hinweis: {}", found.summary()));
            // für die Startseite von MikOS Cockpit merken (nur eine gelungene Suche)
            let now = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            if let Err(e) = notice::save(&env.app_data(), &found, now) {
                trace(&format!("Hinweis: Der Stand ließ sich nicht merken: {e}"));
            }
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_total(found.total() as i32);
                this.as_mut().set_summary(QString::from(&found.summary()));
                this.as_mut().set_checked(true);
                this.as_mut().set_busy(false);
            });
        });
    }

    pub fn check_health(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let places = mikos_cockpit_core::system::Places::system();
            let env = Env::from_system();
            let now = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            let health = mikos_cockpit_core::health::read(&mut SystemRunner, &places, &mikos_cockpit_core::system::esp_path(&places), &env.config_home, now);
            let (level, text) = health.alarm().map(|f| (f.level.clone(), f.text.clone())).unwrap_or_default();
            trace(&format!("Hinweis: Zustand {}{}", health.level, if text.is_empty() { String::new() } else { format!(" – {text}") }));
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_alarm_level(QString::from(&level));
                this.as_mut().set_alarm_text(QString::from(&text));
            });
        });
    }

    pub fn open_health(&self) {
        let exe = std::env::current_exe().unwrap_or_else(|_| "/usr/bin/mikos-cockpit".into());
        crate::open::detached(&exe.to_string_lossy(), &["--seite", "system/zustand"]);
    }

    pub fn stamp(&self) -> QString {
        let env = Env::from_system();
        let apps = Paths::from_env(&env);
        let stamp: Vec<String> = [std::path::PathBuf::from("/var/lib/pacman/local"), "/var/lib/flatpak/app".into(), env.data_home.join("flatpak/app"), apps.entries, apps.apps]
            .iter()
            .map(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs()).to_string())
            .collect();
        QString::from(&stamp.join("-"))
    }

    pub fn open(&self) {
        // dieselbe Programmdatei, als eigenes Programm – der Hinweis läuft unabhängig davon weiter
        // ist schon ein Fenster offen, gibt dieser Start die Seite nur weiter (crate::instance)
        let exe = std::env::current_exe().unwrap_or_else(|_| "/usr/bin/mikos-cockpit".into());
        crate::open::detached(&exe.to_string_lossy(), &["--seite", "system/updates"]);
    }
}
