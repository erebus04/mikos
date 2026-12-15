//! System-Seite: die Verbindung zur Oberfläche. Was gelesen und geändert wird, steht in
//! `desktop_studio_core::system`. Einlesen, die Suche nach Aktualisierungen und Eingriffe laufen in
//! einem eigenen Thread, damit das Fenster dabei bedienbar bleibt. Eingriffe gehen nur über das
//! Werkzeug `system-aendern` (pkexec, Passwort eines Verwalters) und erst nach einer Rückfrage.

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
        #[qproperty(bool, working)]
        #[qproperty(QString, result_text, cxx_name = "resultText")]
        #[qproperty(bool, result_ok, cxx_name = "resultOk")]
        #[qproperty(QString, log_text, cxx_name = "logText")]
        type SystemInfo = super::SystemInfoRust;

        /// Den Stand einlesen (im Hintergrund).
        #[qinvokable]
        fn load(self: Pin<&mut Self>);

        /// Nach Aktualisierungen suchen (im Hintergrund, braucht das Netz).
        #[qinvokable]
        #[cxx_name = "checkUpdates"]
        fn check_updates(self: Pin<&mut Self>);

        /// Was ein Eingriff tun würde (JSON, siehe `system::plan_json`) – für die Rückfrage.
        #[qinvokable]
        #[cxx_name = "planFor"]
        fn plan_for(self: &Self, kind: &QString, items: &QString) -> QString;

        /// Einen Eingriff ausführen (im Hintergrund), danach neu einlesen.
        #[qinvokable]
        fn run(self: Pin<&mut Self>, kind: &QString, items: &QString);

        /// Die Meldung zum letzten Eingriff schließen.
        #[qinvokable]
        #[cxx_name = "dismissResult"]
        fn dismiss_result(self: Pin<&mut Self>);

        /// Das Werkzeug zum Zurückgehen auf einen Snapshot öffnen (`limine-snapper-restore`, fester
        /// Pfad; es fragt selbst nach, welcher Snapshot und ob wirklich). `false`: nicht gestartet.
        #[qinvokable]
        #[cxx_name = "openRestore"]
        fn open_restore(self: &Self) -> bool;
    }

    impl cxx_qt::Threading for SystemInfo {}
}

use core::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use desktop_studio_core::defaults::Defaults;
use desktop_studio_core::env::Env;
use desktop_studio_core::run::SystemRunner;
use desktop_studio_core::system::{self, Places, Tools};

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
    /// Läuft gerade ein Eingriff?
    working: bool,
    /// Meldung zum letzten Eingriff (leer: keine)
    result_text: QString,
    /// Hat er geklappt?
    result_ok: bool,
    /// Was das Werkzeug beim letzten Eingriff geschrieben hat (die letzten Zeilen)
    log_text: QString,
    /// dieselben Zeilen einzeln
    log_lines: Vec<String>,
    /// der zuletzt gelesene Stand – für die Pläne
    last: Option<system::State>,
    /// die Werkzeuge (beim Einlesen ermittelt)
    tools: Tools,
}

/// Die Werkzeuge laut Vorgaben (im Paketbau zeigen sie auf Attrappen).
fn tools() -> Tools {
    Tools::find(Defaults::load(&Env::from_system().defaults_file).as_ref())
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
            use desktop_studio_core::run::trace;
            trace("System: Einlesen beginnt");
            let tools = tools();
            let state = system::read(&mut SystemRunner, &Places::system(), &tools);
            trace("System: eingelesen, Übergabe an die Oberfläche");
            let queued = qt_thread.queue(move |mut this| {
                let json = state.to_json();
                trace(&format!("System: Oberfläche übernimmt den Stand ({} Zeichen)", json.len()));
                this.as_mut().rust_mut().last = Some(state);
                this.as_mut().rust_mut().tools = tools;
                // Nur bei geändertem Stand: Die Seite liest neu, sobald das Fenster nach vorn kommt;
                // derselbe Stand soll sie dann nicht neu aufbauen (Flackern, Sprung beim Blättern).
                if this.state_json().to_string() != json {
                    this.as_mut().set_state_json(QString::from(&json));
                }
                this.as_mut().set_busy(false);
                trace("System: Seite aufgebaut");
            });
            if queued.is_err() {
                trace("System: Übergabe an die Oberfläche gescheitert");
            }
        });
    }

    /// Was ein Eingriff tun würde.
    pub fn plan_for(&self, kind: &QString, items: &QString) -> QString {
        let result = match &self.rust().last {
            Some(state) => system::plan(state, &kind.to_string(), &system::items_from_json(&items.to_string())),
            None => Err("Der Stand ist noch nicht eingelesen.".to_string()),
        };
        QString::from(&system::plan_json(&result))
    }

    /// Einen Eingriff ausführen.
    pub fn run(mut self: Pin<&mut Self>, kind: &QString, items: &QString) {
        if *self.working() {
            return;
        }
        let plan = match &self.rust().last {
            Some(state) => system::plan(state, &kind.to_string(), &system::items_from_json(&items.to_string())),
            None => Err("Der Stand ist noch nicht eingelesen.".to_string()),
        };
        let plan = match plan {
            Ok(plan) => plan,
            Err(e) => {
                self.as_mut().set_result_ok(false);
                self.as_mut().set_result_text(QString::from(&e));
                return;
            }
        };
        let tools = self.rust().tools.clone();
        let update = plan.args.first().is_some_and(|a| a == "aktualisieren");
        self.as_mut().set_result_text(QString::default());
        self.as_mut().rust_mut().log_lines.clear();
        self.as_mut().set_log_text(QString::default());
        self.as_mut().set_working(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            // jede Zeile gleich an die Oberfläche
            let lines_thread = qt_thread.clone();
            let mut on_line = move |line: &str| {
                let line = line.to_string();
                let _ = lines_thread.queue(move |mut this| this.as_mut().append_log(line));
            };
            let mut result = system::apply_lines(&mut SystemRunner, &tools, &plan, &mut on_line);
            // Beim Aktualisieren danach die eigenen Flatpak-Apps (ohne Verwalterrechte)
            if update {
                if let Ok(text) = &mut result {
                    match system::update_user_flatpaks(&mut SystemRunner, &mut on_line) {
                        Some(Ok(more)) | Some(Err(more)) => {
                            text.push(' ');
                            text.push_str(&more);
                        }
                        None => {}
                    }
                }
            }
            // danach den neuen Stand lesen, damit die Seite ihn gleich zeigt
            let state = system::read(&mut SystemRunner, &Places::system(), &tools);
            let _ = qt_thread.queue(move |mut this| {
                let (ok, text) = match result {
                    Ok(text) => (true, text),
                    Err(text) => (false, text),
                };
                let json = state.to_json();
                this.as_mut().rust_mut().last = Some(state);
                this.as_mut().set_state_json(QString::from(&json));
                if update && ok {
                    // die Liste der ausstehenden Aktualisierungen ist erledigt
                    this.as_mut().set_updates_json(QString::from("[]"));
                    this.as_mut().set_updates_message(QString::default());
                    this.as_mut().set_checked(false);
                }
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

    /// Das Werkzeug zum Zurückgehen öffnen. Es öffnet selbst ein Konsolenfenster, zeigt die
    /// Snapshots, fragt nach und verlangt dort das Passwort – MikOS Cockpit übergibt ihm nichts.
    pub fn open_restore(&self) -> bool {
        const TOOL: &str = "/usr/bin/limine-snapper-restore";
        if !std::path::Path::new(TOOL).is_file() {
            return false;
        }
        match std::process::Command::new(TOOL).stdin(std::process::Stdio::null()).spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || drop(child.wait()));
                true
            }
            Err(_) => false,
        }
    }

    /// Die Meldung schließen.
    pub fn dismiss_result(mut self: Pin<&mut Self>) {
        self.as_mut().set_result_text(QString::default());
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
