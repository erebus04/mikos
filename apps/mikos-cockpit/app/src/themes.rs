//! Theme-Seite: die Verbindung zur Oberfläche. Auswahl, Sichern, Export, Import und Anwenden
//! stehen in `mikos_cockpit_core::theme`. Das Anwenden läuft in einem eigenen Thread, damit das
//! Fenster dabei bedienbar bleibt; alles andere ist sofort erledigt.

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
        #[qproperty(QString, entries_json, cxx_name = "entriesJson")]
        #[qproperty(bool, mikos)]
        #[qproperty(bool, busy)]
        #[qproperty(QString, missing_result, cxx_name = "missingResult")]
        #[qproperty(bool, looking)]
        #[qproperty(QString, message)]
        #[qproperty(bool, message_ok, cxx_name = "messageOk")]
        #[qproperty(QString, last_id, cxx_name = "lastId")]
        #[qproperty(QString, accent_json, cxx_name = "accentJson")]
        #[qproperty(QString, appearance_json, cxx_name = "appearanceJson")]
        type Themes = super::ThemesRust;

        /// Die Auswahl einlesen.
        #[qinvokable]
        fn load(self: Pin<&mut Self>);

        /// Die Meldung des letzten Vorgangs ausblenden.
        #[qinvokable]
        #[cxx_name = "dismissMessage"]
        fn dismiss_message(self: Pin<&mut Self>);

        /// Adresse zu einem Dateipfad, für Vorschaubilder.
        #[qinvokable]
        #[cxx_name = "fileUrl"]
        fn file_url(self: &Themes, path: &QString) -> QUrl;

        /// Ein Theme anwenden; der jetzige Stand wird vorher festgehalten.
        #[qinvokable]
        fn apply(self: Pin<&mut Self>, id: &QString);

        /// Die Akzentfarbe setzen (`#rrggbb`): Plasma, KDE- und Qt-Programme zeigen sie sofort.
        #[qinvokable]
        #[cxx_name = "applyAccent"]
        fn apply_accent(self: Pin<&mut Self>, color: &QString);

        /// Auf die helle (`light`) oder dunkle (`dark`) Darstellung von MikOS umstellen.
        #[qinvokable]
        #[cxx_name = "applyAppearance"]
        fn apply_appearance(self: Pin<&mut Self>, mode: &QString);

        /// Ein Icon-Theme von MikOS einstellen (Kennung, etwa `nordlicht`), passend zur Darstellung.
        #[qinvokable]
        #[cxx_name = "applyIcons"]
        fn apply_icons(self: Pin<&mut Self>, id: &QString);

        /// Die eigene Akzentfarbe zurücknehmen.
        #[qinvokable]
        #[cxx_name = "resetAccent"]
        fn reset_accent(self: Pin<&mut Self>);

        /// Eine einzelne Einstellung (Kennung wie in der Übersicht) auf die Vorgabe von MikOS setzen;
        /// der jetzige Stand wird vorher festgehalten.
        #[qinvokable]
        #[cxx_name = "applyDefault"]
        fn apply_default(self: Pin<&mut Self>, setting: &QString);

        /// Geänderte MikOS-Vorgaben übernehmen – für die Einstellungen, die noch auf der alten Vorgabe
        /// stehen (im Hintergrund, siehe `core::changes`).
        #[qinvokable]
        #[cxx_name = "applyChanges"]
        fn apply_changes(self: Pin<&mut Self>);

        /// Den jetzigen Stand unter diesem Namen als eigenes Theme sichern.
        #[qinvokable]
        #[cxx_name = "saveCurrent"]
        fn save_current(self: Pin<&mut Self>, name: &QString);

        /// Ein eigenes Theme löschen.
        #[qinvokable]
        fn remove(self: Pin<&mut Self>, id: &QString);

        /// Ein Theme als Datei exportieren; `with_files`: als Archiv samt Dateien.
        #[qinvokable]
        #[cxx_name = "exportTo"]
        fn export_to(self: Pin<&mut Self>, id: &QString, target: &QUrl, with_files: bool);

        /// Was einem Theme hier fehlt und welche Pakete es mitbringen, als JSON
        /// (`mikos_cockpit_core::packages::Missing`).
        #[qinvokable]
        #[cxx_name = "missingJson"]
        fn missing_json(self: &Themes, id: &QString) -> QString;

        /// Wie `missingJson`, aber im Hintergrund (die Suche in der Dateiliste der Paketquellen kann
        /// einige Sekunden dauern). Das Ergebnis steht danach in `missingResult`.
        #[qinvokable]
        #[cxx_name = "lookUpMissing"]
        fn look_up_missing(self: Pin<&mut Self>, id: &QString);

        /// Die Pakete installieren, die einem Theme fehlen (fragt nach dem Passwort).
        #[qinvokable]
        #[cxx_name = "installMissing"]
        fn install_missing(self: Pin<&mut Self>, id: &QString);

        /// Eine Theme-Datei in die eigenen Themes aufnehmen.
        #[qinvokable]
        #[cxx_name = "importFrom"]
        fn import_from(self: Pin<&mut Self>, source: &QUrl);
    }

    impl cxx_qt::Threading for Themes {}
}

use core::pin::Pin;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QString, QUrl};
use mikos_cockpit_core::run::SystemRunner;
use mikos_cockpit_core::{bundle, packages, theme, Defaults, Env};
use mikos_cockpit_core::{accent, appearance};

/// Die Daten hinter dem Objekt `Themes`.
#[derive(Default)]
pub struct ThemesRust {
    /// die Auswahl als JSON-Liste
    entries_json: QString,
    /// Ist das ein MikOS-System?
    mikos: bool,
    /// Ergebnis der letzten Suche nach fehlenden Paketen (JSON), leer während der Suche
    missing_result: QString,
    /// Läuft gerade eine Suche nach fehlenden Paketen?
    looking: bool,
    /// Nummer der letzten Suche; ein später eintreffendes Ergebnis einer älteren Suche zählt nicht
    lookup: u64,
    /// Läuft gerade das Anwenden?
    busy: bool,
    /// Ergebnis des letzten Vorgangs, leer wenn es nichts zu melden gibt
    message: QString,
    /// Hat der letzte Vorgang geklappt?
    message_ok: bool,
    /// Kennung des Eintrags, der zuletzt gesichert oder importiert wurde (damit die Oberfläche ihn auswählt)
    last_id: QString,
    /// Stand der Akzentfarbe als JSON (`mikos_cockpit_core::accent::Accent`)
    accent_json: QString,
    /// Hell oder dunkel als JSON (`mikos_cockpit_core::appearance::State`)
    appearance_json: QString,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn local_path(url: &QUrl) -> Option<PathBuf> {
    let path = url.to_local_file()?.to_string();
    (!path.is_empty()).then(|| PathBuf::from(path))
}

impl qobject::Themes {
    /// Die Auswahl einlesen.
    pub fn load(mut self: Pin<&mut Self>) {
        let env = Env::from_system();
        let defaults = Defaults::load(&env.defaults_file);
        let entries = theme::catalog(&env, defaults.as_ref());
        self.as_mut().set_mikos(defaults.is_some());
        self.as_mut().set_entries_json(QString::from(&theme::catalog_json(&entries)));
        self.as_mut().set_accent_json(QString::from(&accent::state_json(&env, defaults.as_ref())));
        self.as_mut().set_appearance_json(QString::from(&appearance::state_json(&env, defaults.as_ref())));
    }

    /// Meldung ausblenden.
    pub fn dismiss_message(self: Pin<&mut Self>) {
        self.set_message(QString::default());
    }

    /// Adresse zu einem Dateipfad.
    pub fn file_url(&self, path: &QString) -> QUrl {
        QUrl::from_local_file(path)
    }

    /// Ergebnis eines sofort erledigten Vorgangs zeigen und die Auswahl neu einlesen.
    fn finish(mut self: Pin<&mut Self>, result: Result<String, String>) {
        let (ok, text) = match result {
            Ok(text) => (true, text),
            Err(text) => (false, text),
        };
        self.as_mut().set_message_ok(ok);
        self.as_mut().set_message(QString::from(&text));
        self.load();
    }

    /// Ein Theme anwenden (im Hintergrund).
    pub fn apply(mut self: Pin<&mut Self>, id: &QString) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_message(QString::default());
        let id = id.to_string();
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let env = Env::from_system();
            let defaults = Defaults::load(&env.defaults_file);
            let (ok, text) = theme::apply(&mut SystemRunner, &env, defaults.as_ref(), &id, now());
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_message_ok(ok);
                this.as_mut().set_message(QString::from(&text));
                this.as_mut().set_busy(false);
                this.load();
            });
        });
    }

    /// Im Hintergrund arbeiten, danach Ergebnis zeigen und den Stand neu einlesen.
    fn work(mut self: Pin<&mut Self>, job: impl FnOnce(&Env, Option<&Defaults>) -> (bool, String) + Send + 'static) {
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

    /// Die Akzentfarbe setzen (im Hintergrund).
    pub fn apply_accent(self: Pin<&mut Self>, color: &QString) {
        let color = color.to_string();
        self.work(move |env, defaults| accent::apply(&mut SystemRunner, env, defaults, &color));
    }

    /// Die Darstellung umstellen (im Hintergrund).
    pub fn apply_appearance(self: Pin<&mut Self>, mode: &QString) {
        // „light“ und „dark“ sind die beiden Darstellungen; alles andere ist ein dunkler Farbton (Kennung eines
        // Farbschemas der Vorgaben – geprüft wird sie in appearance::apply_variant).
        let mode = mode.to_string();
        self.work(move |env, defaults| match mode.as_str() {
            "light" => appearance::apply(&mut SystemRunner, env, defaults, true, now()),
            "dark" => appearance::apply(&mut SystemRunner, env, defaults, false, now()),
            scheme => appearance::apply_variant(&mut SystemRunner, env, defaults, scheme, now()),
        });
    }

    /// Ein Icon-Theme von MikOS einstellen (im Hintergrund; geprüft wird die Kennung in appearance::apply_icon_style).
    pub fn apply_icons(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        self.work(move |env, defaults| appearance::apply_icon_style(&mut SystemRunner, env, defaults, &id, now()));
    }

    /// Die eigene Akzentfarbe zurücknehmen (im Hintergrund).
    pub fn reset_accent(self: Pin<&mut Self>) {
        self.work(|env, defaults| accent::reset(&mut SystemRunner, env, defaults));
    }

    /// Geänderte MikOS-Vorgaben übernehmen (im Hintergrund).
    pub fn apply_changes(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_message(QString::default());
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let (ok, text) = mikos_cockpit_core::changes::apply(&mut SystemRunner, &Env::from_system(), now());
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_message_ok(ok);
                this.as_mut().set_message(QString::from(&text));
                this.as_mut().set_busy(false);
                this.load();
            });
        });
    }

    /// Eine einzelne Einstellung auf die Vorgabe setzen (im Hintergrund).
    pub fn apply_default(mut self: Pin<&mut Self>, setting: &QString) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_message(QString::default());
        let setting = setting.to_string();
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let (ok, text) = theme::apply_default(&mut SystemRunner, &Env::from_system(), &setting, now());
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
        let name = name.to_string();
        let result = theme::save_current(&Env::from_system(), &name, now()).map(|id| {
            self.as_mut().set_last_id(QString::from(&id));
            format!("Der jetzige Stand ist als „{}“ gesichert.", name.split_whitespace().collect::<Vec<_>>().join(" "))
        });
        self.finish(result);
    }

    /// Ein eigenes Theme löschen.
    pub fn remove(self: Pin<&mut Self>, id: &QString) {
        let result = theme::delete(&Env::from_system(), &id.to_string()).map(|()| "Das Theme ist gelöscht.".to_string());
        self.finish(result);
    }

    /// Ein Theme exportieren.
    pub fn export_to(self: Pin<&mut Self>, id: &QString, target: &QUrl, with_files: bool) {
        if with_files {
            let (id, target) = (id.to_string(), local_path(target));
            self.work(move |env, defaults| match target {
                None => (false, "Als Ziel kommt nur eine Datei auf diesem Rechner in Frage.".to_string()),
                Some(path) => match bundle::export(&mut SystemRunner, env, defaults, &id, &path, now()) {
                    Ok((_, text)) => (true, text),
                    Err(why) => (false, why),
                },
            });
            return;
        }
        let result = match local_path(target) {
            None => Err("Als Ziel kommt nur eine Datei auf diesem Rechner in Frage.".to_string()),
            Some(path) => {
                let env = Env::from_system();
                let defaults = Defaults::load(&env.defaults_file);
                theme::export(&env, defaults.as_ref(), &id.to_string(), &path, now())
                    .map(|written| format!("Exportiert nach {}. Die Datei nennt die Bestandteile beim Namen; \
                                            die Themes selbst enthält sie nicht.", written.display()))
            }
        };
        self.finish(result);
    }

    /// Eine Theme-Datei importieren.
    pub fn import_from(mut self: Pin<&mut Self>, source: &QUrl) {
        if let Some(path) = local_path(source).filter(|p| bundle::is_bundle(p)) {
            if *self.busy() {
                return;
            }
            self.as_mut().set_busy(true);
            self.as_mut().set_message(QString::default());
            let qt_thread = self.qt_thread();
            std::thread::spawn(move || {
                let result = bundle::import(&mut SystemRunner, &Env::from_system(), &path, now());
                let _ = qt_thread.queue(move |mut this| {
                    let (ok, text) = match result {
                        Ok((id, _, text)) => {
                            this.as_mut().set_last_id(QString::from(&id));
                            (true, text)
                        }
                        Err(why) => (false, why),
                    };
                    this.as_mut().set_message_ok(ok);
                    this.as_mut().set_message(QString::from(&text));
                    this.as_mut().set_busy(false);
                    this.load();
                });
            });
            return;
        }
        let result = match local_path(source) {
            None => Err("Importieren lässt sich nur eine Datei von diesem Rechner.".to_string()),
            Some(path) => theme::import(&Env::from_system(), &path, now()).map(|(id, name)| {
                self.as_mut().set_last_id(QString::from(&id));
                format!("„{name}“ ist importiert und steht unter den eigenen Themes.")
            }),
        };
        self.finish(result);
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
            let defaults = Defaults::load(&env.defaults_file);
            let missing = components_of(&env, defaults.as_ref(), &id).map(|c| packages::missing(&mut SystemRunner, &env, &c)).unwrap_or_default();
            let json = missing.to_json();
            let _ = qt_thread.queue(move |mut this| {
                if this.rust().lookup == lookup {
                    this.as_mut().set_missing_result(QString::from(&json));
                    this.as_mut().set_looking(false);
                }
            });
        });
    }

    /// Was einem Theme fehlt, als JSON.
    pub fn missing_json(&self, id: &QString) -> QString {
        let env = Env::from_system();
        let defaults = Defaults::load(&env.defaults_file);
        let missing = components_of(&env, defaults.as_ref(), &id.to_string())
            .map(|c| packages::missing(&mut SystemRunner, &env, &c)).unwrap_or_default();
        QString::from(&missing.to_json())
    }

    /// Die fehlenden Pakete eines Themes installieren (im Hintergrund).
    pub fn install_missing(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        self.work(move |env, defaults| {
            let Some(components) = components_of(env, defaults, &id) else {
                return (false, "Dieses Theme gibt es nicht (mehr).".to_string());
            };
            let missing = packages::missing(&mut SystemRunner, env, &components);
            packages::install(&mut SystemRunner, &missing.packages)
        });
    }
}

/// Die Einstellungen eines Themes der Auswahl.
fn components_of(env: &Env, defaults: Option<&Defaults>, id: &str) -> Option<std::collections::BTreeMap<String, String>> {
    let entry = theme::catalog(env, defaults).into_iter().find(|e| e.id == id)?;
    Some(entry.components.into_iter().filter(|c| !c.value.is_empty()).map(|c| (c.id.to_string(), c.value)).collect())
}
