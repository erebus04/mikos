//! Dock-Automatik und Zonen für Fenster (Aussehen › Profile bzw. Layout, seit 0.51): die Verbindung zur Oberfläche. Regeln
//! und Vorlagen stehen in `mikos_cockpit_core::dock`; gewechselt wird vom Update-Hinweis (`hinweis.rs`), hier wird nur
//! festgelegt, was wo gilt.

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
        #[qproperty(QString, screens_json, cxx_name = "screensJson")]
        #[qproperty(QString, zones_json, cxx_name = "zonesJson")]
        #[qproperty(bool, busy)]
        #[qproperty(QString, message)]
        #[qproperty(bool, message_ok, cxx_name = "messageOk")]
        type Dock = super::DockRust;

        /// Die Plätze und die Bildschirme einlesen.
        #[qinvokable]
        fn load(self: Pin<&mut Self>);

        /// Die Automatik ein- oder ausschalten.
        #[qinvokable]
        fn enable(self: Pin<&mut Self>, on: bool);

        /// Das Profil für einen Platz festlegen (leer: nicht wechseln).
        #[qinvokable]
        fn choose(self: Pin<&mut Self>, key: &QString, profile: &QString);

        /// Einen Platz vergessen.
        #[qinvokable]
        fn forget(self: Pin<&mut Self>, key: &QString);

        /// Eine Vorlage für Zonen auf einem Bildschirm einrichten.
        #[qinvokable]
        #[cxx_name = "applyZones"]
        fn apply_zones(self: Pin<&mut Self>, port: &QString, zones: &QString);

        /// Die Meldung schließen.
        #[qinvokable]
        #[cxx_name = "dismissMessage"]
        fn dismiss_message(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for Dock {}
}

use core::pin::Pin;

use cxx_qt::Threading;
use cxx_qt_lib::QString;
use mikos_cockpit_core::devices::{screens, Screen};
use mikos_cockpit_core::env::Env;
use mikos_cockpit_core::run::SystemRunner;
use mikos_cockpit_core::system::Places;
use mikos_cockpit_core::dock;

/// Die Daten hinter dem Objekt `Dock`.
pub struct DockRust {
    /// `mikos_cockpit_core::dock::state_json`
    state_json: QString,
    /// die angeschlossenen Bildschirme als JSON-Liste
    screens_json: QString,
    /// die Vorlagen für Zonen
    zones_json: QString,
    busy: bool,
    message: QString,
    message_ok: bool,
}

impl Default for DockRust {
    fn default() -> Self {
        Self { state_json: QString::default(), screens_json: QString::default(), zones_json: QString::from(&dock::zones_json()), busy: false, message: QString::default(), message_ok: true }
    }
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl qobject::Dock {
    fn show(mut self: Pin<&mut Self>, list: &[Screen]) {
        self.as_mut().set_screens_json(QString::from(&serde_json::to_string(list).unwrap_or_default()));
        self.as_mut().set_state_json(QString::from(&dock::state_json(&Env::from_system(), list)));
    }

    /// Einige kleine Dateien unter `/sys` und die eigene Ablage – das ist sofort gelesen.
    pub fn load(self: Pin<&mut Self>) {
        self.show(&screens(&Places::system()));
    }

    fn finish(mut self: Pin<&mut Self>, list: &[Screen], result: Result<(), String>) {
        self.as_mut().set_message_ok(result.is_ok());
        self.as_mut().set_message(QString::from(&result.err().unwrap_or_default()));
        self.show(list);
    }

    pub fn enable(self: Pin<&mut Self>, on: bool) {
        let list = screens(&Places::system());
        let result = dock::enable(&Env::from_system(), &list, on, now());
        self.finish(&list, result);
    }

    pub fn choose(self: Pin<&mut Self>, key: &QString, profile: &QString) {
        let list = screens(&Places::system());
        let result = dock::choose(&Env::from_system(), &list, &key.to_string(), &profile.to_string(), now());
        self.finish(&list, result);
    }

    pub fn forget(self: Pin<&mut Self>, key: &QString) {
        let result = dock::forget(&Env::from_system(), &key.to_string());
        self.finish(&screens(&Places::system()), result);
    }

    pub fn apply_zones(mut self: Pin<&mut Self>, port: &QString, zones: &QString) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_message(QString::default());
        let (port, zones, qt_thread) = (port.to_string(), zones.to_string(), self.qt_thread());
        std::thread::spawn(move || {
            let (ok, text) = dock::apply_zones(&mut SystemRunner, &Env::from_system(), &port, &zones);
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_message_ok(ok);
                this.as_mut().set_message(QString::from(&text));
                this.as_mut().set_busy(false);
            });
        });
    }

    pub fn dismiss_message(self: Pin<&mut Self>) {
        self.set_message(QString::default());
    }
}
