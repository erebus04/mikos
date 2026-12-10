//! System-Seite: die Verbindung zur Oberfläche. Was gelesen wird, steht in
//! `desktop_studio_core::system`. Einlesen und die Suche nach Aktualisierungen laufen in einem
//! eigenen Thread, damit das Fenster dabei bedienbar bleibt. Die Seite ändert nichts am System.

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
        #[qproperty(QString, state_json, cxx_name = "stateJson")]
        #[qproperty(bool, busy)]
        #[qproperty(QString, updates_json, cxx_name = "updatesJson")]
        #[qproperty(bool, checking)]
        #[qproperty(bool, checked)]
        #[qproperty(QString, updates_message, cxx_name = "updatesMessage")]
        type SystemInfo = super::SystemInfoRust;

        /// Den Stand einlesen (im Hintergrund).
        #[qinvokable]
        fn load(self: Pin<&mut Self>);

        /// Nach Aktualisierungen suchen (im Hintergrund, braucht das Netz).
        #[qinvokable]
        #[cxx_name = "checkUpdates"]
        fn check_updates(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for SystemInfo {}
}

use core::pin::Pin;

use cxx_qt::Threading;
use cxx_qt_lib::QString;
use desktop_studio_core::run::SystemRunner;
use desktop_studio_core::system::{self, Places};

/// Die Daten hinter dem Objekt `SystemInfo`.
#[derive(Default)]
pub struct SystemInfoRust {
    /// der Stand als JSON (`desktop_studio_core::system::State`), leer bis zum ersten Einlesen
    state_json: QString,
    /// Wird gerade eingelesen?
    busy: bool,
    /// ausstehende Aktualisierungen als JSON-Liste
    updates_json: QString,
    /// Läuft die Suche nach Aktualisierungen?
    checking: bool,
    /// Wurde schon gesucht (seit dem Öffnen)?
    checked: bool,
    /// Ergebnis der Suche in Worten, oder warum sie nicht ging
    updates_message: QString,
}

impl qobject::SystemInfo {
    /// Den Stand einlesen.
    pub fn load(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let json = system::read(&mut SystemRunner, &Places::system()).to_json();
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_state_json(QString::from(&json));
                this.as_mut().set_busy(false);
            });
        });
    }

    /// Nach Aktualisierungen suchen.
    pub fn check_updates(mut self: Pin<&mut Self>) {
        if *self.checking() {
            return;
        }
        self.as_mut().set_checking(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let (json, text) = match system::check_updates(&mut SystemRunner) {
                Ok(list) => {
                    let text = match list.len() {
                        0 => "Das System ist auf dem neuesten Stand.".to_string(),
                        1 => "Eine Aktualisierung steht aus.".to_string(),
                        n => format!("{n} Aktualisierungen stehen aus."),
                    };
                    (system::pending_json(&list), text)
                }
                Err(e) => ("[]".to_string(), e),
            };
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_updates_json(QString::from(&json));
                this.as_mut().set_updates_message(QString::from(&text));
                this.as_mut().set_checked(true);
                this.as_mut().set_checking(false);
            });
        });
    }
}
