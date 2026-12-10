//! Profil-Seite: die Verbindung zur Oberfläche. Sichern, Anwenden und Zurücknehmen stehen in
//! `desktop_studio_core::profile`. Anwenden und Zurücknehmen laufen in einem eigenen Thread,
//! damit das Fenster dabei bedienbar bleibt; Sichern und Löschen sind sofort erledigt.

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
        #[qproperty(QString, state_json, cxx_name = "stateJson")]
        #[qproperty(bool, busy)]
        #[qproperty(QString, missing_result, cxx_name = "missingResult")]
        #[qproperty(bool, looking)]
        #[qproperty(QString, message)]
        #[qproperty(bool, message_ok, cxx_name = "messageOk")]
        #[qproperty(QString, last_id, cxx_name = "lastId")]
        type Profiles = super::ProfilesRust;

        /// Die Profile einlesen.
        #[qinvokable]
        fn load(self: Pin<&mut Self>);

        /// Die Meldung des letzten Vorgangs ausblenden.
        #[qinvokable]
        #[cxx_name = "dismissMessage"]
        fn dismiss_message(self: Pin<&mut Self>);

        /// Adresse zu einem Dateipfad, für Vorschaubilder.
        #[qinvokable]
        #[cxx_name = "fileUrl"]
        fn file_url(self: &Profiles, path: &QString) -> QUrl;

        /// Den jetzigen Stand unter diesem Namen als Profil sichern.
        #[qinvokable]
        #[cxx_name = "saveCurrent"]
        fn save_current(self: Pin<&mut Self>, name: &QString);

        /// Ein Profil durch den jetzigen Stand ersetzen (der Name bleibt).
        #[qinvokable]
        fn overwrite(self: Pin<&mut Self>, id: &QString);

        /// Ein Profil löschen.
        #[qinvokable]
        fn remove(self: Pin<&mut Self>, id: &QString);

        /// Ein Profil anwenden; der jetzige Stand wird vorher festgehalten.
        #[qinvokable]
        fn apply(self: Pin<&mut Self>, id: &QString);

        /// Den Stand vor dem letzten Profilwechsel zurückholen.
        #[qinvokable]
        fn undo(self: Pin<&mut Self>);

        /// Was einem Profil hier fehlt und welche Pakete es mitbringen, als JSON.
        #[qinvokable]
        #[cxx_name = "missingJson"]
        fn missing_json(self: &Profiles, id: &QString) -> QString;

        /// Wie `missingJson`, aber im Hintergrund (die Suche in der Dateiliste der Paketquellen kann
        /// einige Sekunden dauern). Das Ergebnis steht danach in `missingResult`.
        #[qinvokable]
        #[cxx_name = "lookUpMissing"]
        fn look_up_missing(self: Pin<&mut Self>, id: &QString);

        /// Die Pakete installieren, die einem Profil fehlen (fragt nach dem Passwort).
        #[qinvokable]
        #[cxx_name = "installMissing"]
        fn install_missing(self: Pin<&mut Self>, id: &QString);
    }

    impl cxx_qt::Threading for Profiles {}
}

use core::pin::Pin;
use std::time::{SystemTime, UNIX_EPOCH};

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QString, QUrl};
use desktop_studio_core::run::SystemRunner;
use desktop_studio_core::{packages, profile, Defaults, Env};

/// Die Daten hinter dem Objekt `Profiles`.
#[derive(Default)]
pub struct ProfilesRust {
    /// die Profile und der Stand vor dem letzten Wechsel als JSON (`desktop_studio_core::profile::State`)
    state_json: QString,
    /// Ergebnis der letzten Suche nach fehlenden Paketen (JSON), leer während der Suche
    missing_result: QString,
    /// Läuft gerade eine Suche nach fehlenden Paketen?
    looking: bool,
    /// Nummer der letzten Suche; ein später eintreffendes Ergebnis einer älteren Suche zählt nicht
    lookup: u64,
    /// Läuft gerade ein Wechsel?
    busy: bool,
    /// Ergebnis des letzten Vorgangs, leer wenn es nichts zu melden gibt
    message: QString,
    /// Hat der letzte Vorgang geklappt?
    message_ok: bool,
    /// Kennung des zuletzt gesicherten Profils (damit die Oberfläche es auswählt)
    last_id: QString,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl qobject::Profiles {
    /// Die Profile einlesen.
    pub fn load(mut self: Pin<&mut Self>) {
        let env = Env::from_system();
        let defaults = Defaults::load(&env.defaults_file);
        self.as_mut().set_state_json(QString::from(&profile::state_json(&env, defaults.as_ref())));
    }

    /// Meldung ausblenden.
    pub fn dismiss_message(self: Pin<&mut Self>) {
        self.set_message(QString::default());
    }

    /// Adresse zu einem Dateipfad.
    pub fn file_url(&self, path: &QString) -> QUrl {
        QUrl::from_local_file(path)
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

    /// Im Hintergrund wechseln, danach Ergebnis zeigen und neu einlesen.
    fn work(self: Pin<&mut Self>, slug: String) {
        self.run(move |env, defaults| profile::apply(&mut SystemRunner, env, defaults, &slug, now()));
    }

    /// Im Hintergrund arbeiten, danach Ergebnis zeigen und neu einlesen.
    fn run(mut self: Pin<&mut Self>, job: impl FnOnce(&Env, Option<&Defaults>) -> (bool, String) + Send + 'static) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_message(QString::default());
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let env = Env::from_system();
            let defaults = Defaults::load(&env.defaults_file);
            let (ok, text) = job(&env, defaults.as_ref());
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_message_ok(ok);
                this.as_mut().set_message(QString::from(&text));
                this.as_mut().set_busy(false);
                this.load();
            });
        });
    }

    /// Den jetzigen Stand sichern.
    pub fn save_current(mut self: Pin<&mut Self>, name: &QString) {
        if *self.busy() {
            return;
        }
        let name = name.to_string();
        let result = profile::save_current(&Env::from_system(), &name, now()).map(|id| {
            self.as_mut().set_last_id(QString::from(&id));
            format!("Der jetzige Desktop ist als Profil „{}“ gesichert.", name.trim())
        });
        self.finish(result);
    }

    /// Ein Profil mit dem jetzigen Stand überschreiben.
    pub fn overwrite(self: Pin<&mut Self>, id: &QString) {
        if *self.busy() {
            return;
        }
        let result = profile::overwrite(&Env::from_system(), &id.to_string(), now())
            .map(|name| format!("Das Profil „{name}“ hält jetzt den jetzigen Desktop fest."));
        self.finish(result);
    }

    /// Ein Profil löschen.
    pub fn remove(self: Pin<&mut Self>, id: &QString) {
        if *self.busy() {
            return;
        }
        let result = profile::delete(&Env::from_system(), &id.to_string()).map(|()| "Das Profil ist gelöscht.".to_string());
        self.finish(result);
    }

    /// Ein Profil anwenden.
    pub fn apply(self: Pin<&mut Self>, id: &QString) {
        self.work(id.to_string());
    }

    /// Den Stand vor dem letzten Wechsel zurückholen.
    pub fn undo(self: Pin<&mut Self>) {
        self.work(profile::PREVIOUS_SLUG.to_string());
    }

    /// Fehlende Pakete im Hintergrund suchen.
    pub fn look_up_missing(mut self: Pin<&mut Self>, id: &QString) {
        let lookup = self.rust().lookup.wrapping_add(1);
        self.as_mut().rust_mut().lookup = lookup;
        self.as_mut().set_looking(true);
        self.as_mut().set_missing_result(QString::default());
        let id = id.to_string();
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let env = Env::from_system();
            let missing = profile::components(&env, &id).map(|c| packages::missing(&mut SystemRunner, &env, &c)).unwrap_or_default();
            let json = missing.to_json();
            let _ = qt_thread.queue(move |mut this| {
                if this.rust().lookup == lookup {
                    this.as_mut().set_missing_result(QString::from(&json));
                    this.as_mut().set_looking(false);
                }
            });
        });
    }

    /// Was einem Profil fehlt, als JSON.
    pub fn missing_json(&self, id: &QString) -> QString {
        let env = Env::from_system();
        let missing = profile::components(&env, &id.to_string())
            .map(|c| packages::missing(&mut SystemRunner, &env, &c)).unwrap_or_default();
        QString::from(&missing.to_json())
    }

    /// Die fehlenden Pakete eines Profils installieren (im Hintergrund).
    pub fn install_missing(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        self.run(move |env, _| {
            let Some(components) = profile::components(env, &id) else {
                return (false, "Dieses Profil gibt es nicht (mehr).".to_string());
            };
            let missing = packages::missing(&mut SystemRunner, env, &components);
            packages::install(&mut SystemRunner, &missing.packages)
        });
    }
}
