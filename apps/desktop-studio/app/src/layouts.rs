//! Layout-Seite: die Verbindung zur Oberfläche. Auswahl, Sicherung, Anwenden und Zurücknehmen
//! stehen in `desktop_studio_core::layout`. Anwenden und Zurücknehmen laufen in einem eigenen
//! Thread, damit das Fenster dabei bedienbar bleibt.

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
        #[qproperty(QString, entries_json, cxx_name = "entriesJson")]
        #[qproperty(QString, own_json, cxx_name = "ownJson")]
        #[qproperty(bool, mikos)]
        #[qproperty(bool, busy)]
        #[qproperty(QString, message)]
        #[qproperty(bool, message_ok, cxx_name = "messageOk")]
        #[qproperty(i32, undo_count, cxx_name = "undoCount")]
        #[qproperty(f64, undo_time, cxx_name = "undoTime")]
        type Layouts = super::LayoutsRust;

        /// Auswahl und Stand der Sicherungen einlesen.
        #[qinvokable]
        fn load(self: Pin<&mut Self>);

        /// Die Meldung des letzten Vorgangs ausblenden.
        #[qinvokable]
        #[cxx_name = "dismissMessage"]
        fn dismiss_message(self: Pin<&mut Self>);

        /// Ein Layout anwenden (auch ein eigenes, `own:…`); die jetzige Anordnung wird vorher gesichert.
        #[qinvokable]
        fn apply(self: Pin<&mut Self>, id: &QString);

        /// Die jetzige Anordnung unter diesem Namen als eigenes Layout sichern.
        #[qinvokable]
        #[cxx_name = "saveCurrent"]
        fn save_current(self: Pin<&mut Self>, name: &QString);

        /// Ein eigenes Layout löschen.
        #[qinvokable]
        #[cxx_name = "removeOwn"]
        fn remove_own(self: Pin<&mut Self>, id: &QString);

        /// Die jüngste Sicherung zurückspielen.
        #[qinvokable]
        fn restore(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for Layouts {}
}

use core::pin::Pin;
use std::time::{SystemTime, UNIX_EPOCH};

use cxx_qt::Threading;
use cxx_qt_lib::QString;
use desktop_studio_core::run::SystemRunner;
use desktop_studio_core::{layout, own_layout, Defaults, Env};

/// Die Daten hinter dem Objekt `Layouts`.
#[derive(Default)]
pub struct LayoutsRust {
    /// die Auswahl als JSON-Liste
    entries_json: QString,
    /// die eigenen Layouts als JSON-Liste
    own_json: QString,
    /// Ist das ein MikOS-System?
    mikos: bool,
    /// Läuft gerade ein Wechsel oder das Zurückspielen?
    busy: bool,
    /// Ergebnis des letzten Vorgangs, leer wenn es nichts zu melden gibt
    message: QString,
    /// Hat der letzte Vorgang geklappt?
    message_ok: bool,
    /// Zahl der Sicherungen, die sich zurückspielen lassen
    undo_count: i32,
    /// Zeitpunkt der jüngsten Sicherung in Millisekunden seit 1970 (für `new Date(…)`), 0 ohne Sicherung
    undo_time: f64,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl qobject::Layouts {
    /// Auswahl und Stand der Sicherungen einlesen.
    pub fn load(mut self: Pin<&mut Self>) {
        let env = Env::from_system();
        let defaults = Defaults::load(&env.defaults_file);
        let mut entries = layout::catalog(defaults.as_ref());
        layout::mark_current(&mut entries, &env, defaults.as_ref());
        let backups = layout::backups(&env);
        self.as_mut().set_mikos(defaults.is_some());
        self.as_mut().set_entries_json(QString::from(&layout::catalog_json(&entries)));
        self.as_mut().set_own_json(QString::from(&own_layout::list_json(&own_layout::list(&env))));
        self.as_mut().set_undo_count(backups.len() as i32);
        self.as_mut().set_undo_time(backups.first().map(|b| b.time as f64 * 1000.0).unwrap_or(0.0));
    }

    /// Meldung ausblenden.
    pub fn dismiss_message(self: Pin<&mut Self>) {
        self.set_message(QString::default());
    }

    /// Im Hintergrund arbeiten und danach Ergebnis und Stand der Sicherungen zeigen.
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
                this.load();
            });
        });
    }

    /// Ein Layout anwenden.
    pub fn apply(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        self.work(move || {
            let env = Env::from_system();
            let defaults = Defaults::load(&env.defaults_file);
            layout::apply(&mut SystemRunner, &env, defaults.as_ref(), &id, now())
        });
    }

    /// Die jüngste Sicherung zurückspielen.
    pub fn restore(self: Pin<&mut Self>) {
        self.work(|| layout::restore(&mut SystemRunner, &Env::from_system()));
    }

    /// Ergebnis eines sofort erledigten Vorgangs zeigen und neu einlesen.
    fn finish(mut self: Pin<&mut Self>, result: Result<String, String>) {
        let (ok, text) = match result {
            Ok(text) => (true, text),
            Err(text) => (false, text),
        };
        self.as_mut().set_message_ok(ok);
        self.as_mut().set_message(QString::from(&text));
        self.load();
    }

    /// Die jetzige Anordnung als eigenes Layout sichern.
    pub fn save_current(self: Pin<&mut Self>, name: &QString) {
        if *self.busy() {
            return;
        }
        let name = name.to_string();
        let result = own_layout::save_current(&Env::from_system(), &name, now())
            .map(|_| format!("Die jetzige Anordnung ist als Layout „{}“ gesichert.", name.trim()));
        self.finish(result);
    }

    /// Ein eigenes Layout löschen.
    pub fn remove_own(self: Pin<&mut Self>, id: &QString) {
        if *self.busy() {
            return;
        }
        let result = own_layout::delete(&Env::from_system(), &id.to_string()).map(|()| "Das Layout ist gelöscht.".to_string());
        self.finish(result);
    }
}
