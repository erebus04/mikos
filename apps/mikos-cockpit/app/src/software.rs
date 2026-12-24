//! Reiter „Software“: die Verbindung zur Oberfläche. Was gelesen, gesucht und geplant wird, steht in
//! `mikos_cockpit_core::software`. Das Einlesen der App-Daten (zusammen rund 80 MB XML) und das
//! Installieren laufen in einem eigenen Thread. Eingriffe gehen nur über das Werkzeug
//! `system-aendern` (pkexec, Passwort eines Verwalters) und erst, nachdem die Seite gezeigt hat,
//! was geschieht.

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
        #[qproperty(bool, ready)]
        #[qproperty(bool, busy)]
        #[qproperty(i32, revision)]
        #[qproperty(bool, working)]
        #[qproperty(QString, result_text, cxx_name = "resultText")]
        #[qproperty(bool, result_ok, cxx_name = "resultOk")]
        #[qproperty(QString, log_text, cxx_name = "logText")]
        #[qproperty(QString, file_info, cxx_name = "fileInfo")]
        #[qproperty(bool, inspecting)]
        #[qproperty(QString, work_place, cxx_name = "workPlace")]
        #[qproperty(QString, foreign_json, cxx_name = "foreignJson")]
        type Software = super::SoftwareRust;

        /// App-Daten und Stand einlesen (im Hintergrund). Danach steigt `revision`.
        #[qinvokable]
        fn load(self: Pin<&mut Self>);

        /// Startansicht als JSON (`software::Home`); leer, solange nichts gelesen ist.
        #[qinvokable]
        fn home(self: &Self) -> QString;

        /// Treffer als JSON-Liste (`software::Brief`).
        #[qinvokable]
        fn search(self: &Self, query: &QString, filter: &QString, category: &QString) -> QString;

        /// Installierte Apps als JSON-Liste.
        #[qinvokable]
        fn installed(self: &Self) -> QString;

        /// Eine Datei für ein anderes System ansehen (`.exe`, `.msi`, `.deb`, `.rpm`; im Hintergrund). Das Ergebnis kommt in
        /// `foreignJson`: was es ist und welche Apps es stattdessen gibt (`apps`), oder `error`.
        #[qinvokable]
        #[cxx_name = "inspectForeign"]
        fn inspect_foreign(self: Pin<&mut Self>, path: &QString);

        /// Die Hilfe dazu schließen.
        #[qinvokable]
        #[cxx_name = "dismissForeign"]
        fn dismiss_foreign(self: Pin<&mut Self>);

        /// Flatpaks, die aus einer Datei installiert sind, als JSON-Liste.
        #[qinvokable]
        #[cxx_name = "fileFlatpaks"]
        fn file_flatpaks(self: &Self) -> QString;

        /// Eine App mit allem als JSON (`software::App`); `{}`, wenn unbekannt.
        #[qinvokable]
        fn app(self: &Self, id: &QString) -> QString;

        /// Was ein Eingriff tun würde (JSON wie `system::plan_json`). `kind`: `installieren`
        /// (Einträge als JSON-Liste), `entfernen` (ein Eintrag) oder `datei` (die angesehene Flatpak-Datei).
        #[qinvokable]
        #[cxx_name = "planFor"]
        fn plan_for(self: &Self, kind: &QString, items: &QString) -> QString;

        /// Einen Eingriff ausführen (im Hintergrund), danach neu einlesen.
        #[qinvokable]
        fn run(self: Pin<&mut Self>, kind: &QString, items: &QString);

        /// Eine Flatpak-Datei ansehen (im Hintergrund, installiert nichts). Das Ergebnis steht in `fileInfo` als JSON:
        /// `core::flatpak_file::FlatpakFile` mit `updates`, `plan` und `planError`, oder `{"error": …}`.
        #[qinvokable]
        #[cxx_name = "inspectFile"]
        fn inspect_file(self: Pin<&mut Self>, path: &QString);

        /// Die Meldung zum letzten Eingriff schließen.
        #[qinvokable]
        #[cxx_name = "dismissResult"]
        fn dismiss_result(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for Software {}
}

use core::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use mikos_cockpit_core::defaults::Defaults;
use mikos_cockpit_core::env::Env;
use mikos_cockpit_core::flatpak_file::{self, FlatpakFile};
use mikos_cockpit_core::foreign::{self, Foreign};
use mikos_cockpit_core::run::{trace, SystemRunner};
use mikos_cockpit_core::software::{self, Catalog};
use mikos_cockpit_core::system::{self, Places, Plan, Tools};

/// Die Daten hinter dem Objekt `Software`.
#[derive(Default)]
pub struct SoftwareRust {
    /// App-Daten sind gelesen
    ready: bool,
    /// Wird gerade eingelesen?
    busy: bool,
    /// steigt mit jedem neuen Stand – die Seite fragt dann neu ab
    revision: i32,
    /// Läuft gerade ein Eingriff?
    working: bool,
    /// Meldung zum letzten Eingriff (leer: keine)
    result_text: QString,
    /// Hat er geklappt?
    result_ok: bool,
    /// Was das Werkzeug geschrieben hat (die letzten Zeilen)
    log_text: QString,
    /// die angesehene Flatpak-Datei als JSON (leer: keine)
    file_info: QString,
    /// Wird gerade eine Datei angesehen?
    inspecting: bool,
    /// Von welcher Seite der letzte Eingriff kam (`software` oder `datei`; setzt die Oberfläche): Nur dort steht das Ergebnis
    work_place: QString,
    /// die angesehene Datei für ein anderes System als JSON (leer: keine)
    foreign_json: QString,
    foreign: Option<Foreign>,
    file: Option<FlatpakFile>,
    log_lines: Vec<String>,
    catalog: Option<Catalog>,
}

/// Die angesehene Datei für die Oberfläche.
fn file_json(found: &FlatpakFile) -> String {
    let mut value = serde_json::to_value(found).unwrap_or_default();
    value["updates"] = found.updates().into();
    match found.plan() {
        Ok(plan) => value["plan"] = serde_json::to_value(&plan).unwrap_or_default(),
        Err(e) => value["planError"] = e.into(),
    }
    value.to_string()
}

fn tools() -> Tools {
    Tools::find(Defaults::load(&Env::from_system().defaults_file).as_ref())
}



impl qobject::Software {
    pub fn load(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            trace("Software: Einlesen beginnt");
            let catalog = Catalog::read_with_cache(&mut SystemRunner, &Places::system(), software::cache_dir().as_deref());
            trace(&format!("Software: {} Apps gelesen", catalog.len()));
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().rust_mut().catalog = Some(catalog);
                this.as_mut().complete_file();
                this.as_mut().show_foreign();
                this.as_mut().set_ready(true);
                this.as_mut().set_busy(false);
                let next = this.revision().wrapping_add(1);
                this.as_mut().set_revision(next);
            });
        });
    }

    pub fn home(&self) -> QString {
        self.rust().catalog.as_ref().map(|c| QString::from(&software::to_json(&c.home()))).unwrap_or_default()
    }

    pub fn search(&self, query: &QString, filter: &QString, category: &QString) -> QString {
        match &self.rust().catalog {
            Some(c) => QString::from(&software::to_json(&c.search(&query.to_string(), &filter.to_string(), &category.to_string(), 80))),
            None => QString::from("[]"),
        }
    }

    pub fn installed(&self) -> QString {
        match &self.rust().catalog {
            Some(c) => QString::from(&software::to_json(&c.installed())),
            None => QString::from("[]"),
        }
    }

    pub fn file_flatpaks(&self) -> QString {
        match &self.rust().catalog {
            Some(c) => QString::from(&software::to_json(&c.file_flatpaks())),
            None => QString::from("[]"),
        }
    }

    pub fn app(&self, id: &QString) -> QString {
        match self.rust().catalog.as_ref().and_then(|c| c.app(&id.to_string())) {
            Some(app) => QString::from(&software::to_json(app)),
            None => QString::from("{}"),
        }
    }

    pub fn inspect_file(mut self: Pin<&mut Self>, path: &QString) {
        if *self.inspecting() || *self.working() {
            return;
        }
        let path = std::path::PathBuf::from(path.to_string());
        self.as_mut().rust_mut().file = None;
        self.as_mut().set_file_info(QString::default());
        self.as_mut().set_inspecting(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let found = flatpak_file::inspect(&mut SystemRunner, &path, flatpak_file::cache_dir().as_deref());
            let _ = qt_thread.queue(move |mut this| {
                let json = match found {
                    Ok(mut found) => {
                        found.flathub = this.rust().catalog.as_ref().is_some_and(|c| c.on_flathub(&found.id));
                        let json = file_json(&found);
                        this.as_mut().rust_mut().file = Some(found);
                        json
                    }
                    Err(e) => serde_json::json!({ "error": e }).to_string(),
                };
                this.as_mut().set_inspecting(false);
                this.as_mut().set_file_info(QString::from(&json));
            });
        });
    }

    pub fn inspect_foreign(self: Pin<&mut Self>, path: &QString) {
        let path = std::path::PathBuf::from(path.to_string());
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let found = foreign::inspect(&path);
            let _ = qt_thread.queue(move |mut this| match found {
                Ok(found) => {
                    this.as_mut().rust_mut().foreign = Some(found);
                    this.as_mut().show_foreign();
                }
                Err(e) => {
                    this.as_mut().rust_mut().foreign = None;
                    this.as_mut().set_foreign_json(QString::from(&serde_json::json!({ "error": e }).to_string()));
                }
            });
        });
    }

    pub fn dismiss_foreign(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().foreign = None;
        self.as_mut().set_foreign_json(QString::default());
    }

    /// Die Datei samt den Apps, die es stattdessen gibt – noch einmal, sobald die App-Daten gelesen sind.
    fn show_foreign(mut self: Pin<&mut Self>) {
        let state = self.rust();
        let Some(found) = state.foreign.as_ref() else { return };
        let mut value = serde_json::to_value(found).unwrap_or_default();
        if let Some(c) = &state.catalog {
            let mut apps = c.by_packages(&found.packages);
            // Nicht in der Liste: Gibt es etwas, das genauso heißt?
            if found.name.is_empty() && found.query.len() >= 3 {
                apps = c.search(&found.query, "", "", 20).into_iter().filter(|a| a.name.to_lowercase().split(' ').any(|w| w == found.query) || a.name.to_lowercase() == found.query).take(3).collect();
            }
            value["apps"] = serde_json::to_value(&apps).unwrap_or_default();
        }
        self.as_mut().set_foreign_json(QString::from(&value.to_string()));
    }

    /// Bei einem Start mit einer Datei ist sie meist vor den App-Daten gelesen: nachtragen, ob es die App bei Flathub gibt.
    fn complete_file(mut self: Pin<&mut Self>) {
        let state = self.rust();
        let Some(mut found) = state.file.clone() else { return };
        let flathub = state.catalog.as_ref().is_some_and(|c| c.on_flathub(&found.id));
        if found.flathub == flathub {
            return;
        }
        found.flathub = flathub;
        let json = file_json(&found);
        self.as_mut().rust_mut().file = Some(found);
        self.as_mut().set_file_info(QString::from(&json));
    }

    fn plan(&self, kind: &str, items: &str) -> Result<Plan, String> {
        // eine Datei braucht die App-Daten nicht
        if kind == "datei" {
            return self.rust().file.as_ref().ok_or("Es ist keine Datei gewählt.")?.plan();
        }
        let catalog = self.rust().catalog.as_ref().ok_or("Die App-Daten sind noch nicht eingelesen.")?;
        let items = system::items_from_json(items);
        match kind {
            "installieren" => catalog.plan_install(&items),
            "entfernen" => catalog.plan_remove(items.first().map(String::as_str).unwrap_or("")),
            other => Err(format!("Unbekannter Eingriff: {other}")),
        }
    }

    pub fn plan_for(&self, kind: &QString, items: &QString) -> QString {
        QString::from(&system::plan_json(&self.plan(&kind.to_string(), &items.to_string())))
    }

    pub fn run(mut self: Pin<&mut Self>, kind: &QString, items: &QString) {
        if *self.working() {
            return;
        }
        let plan = match self.plan(&kind.to_string(), &items.to_string()) {
            Ok(plan) => plan,
            Err(e) => {
                self.as_mut().set_result_ok(false);
                self.as_mut().set_result_text(QString::from(&e));
                return;
            }
        };
        self.as_mut().set_result_text(QString::default());
        self.as_mut().rust_mut().log_lines.clear();
        self.as_mut().set_log_text(QString::default());
        self.as_mut().set_working(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let lines_thread = qt_thread.clone();
            let mut on_line = move |line: &str| {
                let line = line.to_string();
                let _ = lines_thread.queue(move |mut this| this.as_mut().append_log(line));
            };
            let result = system::apply_lines(&mut SystemRunner, &tools(), &plan, &mut on_line);
            // danach den neuen Stand lesen: Was installiert ist, hat sich geändert
            let catalog = Catalog::read_with_cache(&mut SystemRunner, &Places::system(), software::cache_dir().as_deref());
            let _ = qt_thread.queue(move |mut this| {
                let (ok, text) = match result {
                    Ok(text) => (true, text),
                    Err(text) => (false, text),
                };
                this.as_mut().rust_mut().catalog = Some(catalog);
                let next = this.revision().wrapping_add(1);
                this.as_mut().set_revision(next);
                this.as_mut().set_result_ok(ok);
                this.as_mut().set_result_text(QString::from(&text));
                this.as_mut().set_working(false);
            });
        });
    }

    /// Eine Zeile an die Ausgabe des laufenden Eingriffs hängen (höchstens die letzten 400).
    fn append_log(mut self: Pin<&mut Self>, line: String) {
        let lines = &mut self.as_mut().rust_mut().log_lines;
        lines.push(line);
        if lines.len() > 400 {
            let extra = lines.len() - 400;
            lines.drain(..extra);
        }
        let text = self.rust().log_lines.join("\n");
        self.as_mut().set_log_text(QString::from(&text));
    }

    pub fn dismiss_result(mut self: Pin<&mut Self>) {
        self.as_mut().set_result_text(QString::default());
    }
}
