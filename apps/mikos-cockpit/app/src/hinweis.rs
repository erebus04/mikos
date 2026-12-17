//! Update-Hinweis in der Taskleiste (`mikos-cockpit --hinweis`, seit 0.29): die Verbindung zur
//! kleinen Oberfläche in `qml/Hinweis.qml`. Gezählt wird in `mikos_cockpit_core::notice`, immer
//! in einem eigenen Thread. Der Hinweis installiert nichts – er öffnet MikOS Cockpit.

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
        type Hinweis = super::HinweisRust;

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
}

impl Default for HinweisRust {
    fn default() -> Self {
        Self { total: 0, summary: QString::from("Noch nicht nach Updates gesucht."), busy: false, checked: false, self_test: std::env::args().any(|a| a == "--selftest") }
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
        let exe = std::env::current_exe().unwrap_or_else(|_| "/usr/bin/mikos-cockpit".into());
        match std::process::Command::new(exe).args(["--seite", "system/updates"]).spawn() {
            // auf das Ende warten, sonst bliebe nach dem Schließen ein toter Eintrag in der Prozessliste
            Ok(mut child) => drop(std::thread::spawn(move || drop(child.wait()))),
            Err(e) => trace(&format!("Hinweis: MikOS Cockpit ließ sich nicht starten: {e}")),
        }
    }
}
