//! Drucker-Seite: die Verbindung zur Oberfläche. Was gelesen und geändert wird, steht in
//! `desktop_studio_core::printers`. Einlesen (mit der Suche im Netz), Eingriffe und die Testseite
//! laufen in einem eigenen Thread, damit das Fenster bedienbar bleibt. Eingriffe gehen nur über das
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
        #[qproperty(bool, working)]
        #[qproperty(QString, result_text, cxx_name = "resultText")]
        #[qproperty(bool, result_ok, cxx_name = "resultOk")]
        type PrinterInfo = super::PrinterInfoRust;

        /// Den Stand einlesen und im Netz suchen (im Hintergrund, ein paar Sekunden).
        #[qinvokable]
        fn load(self: Pin<&mut Self>);

        /// Was ein Eingriff tun würde (JSON, siehe `system::plan_json`) – für die Rückfrage.
        #[qinvokable]
        #[cxx_name = "planFor"]
        fn plan_for(self: &Self, kind: &QString, items: &QString) -> QString;

        /// Einen Eingriff ausführen (im Hintergrund), danach neu einlesen.
        #[qinvokable]
        fn run(self: Pin<&mut Self>, kind: &QString, items: &QString);

        /// Eine Testseite an einen eingerichteten Drucker schicken (im Hintergrund).
        #[qinvokable]
        #[cxx_name = "testPage"]
        fn test_page(self: Pin<&mut Self>, name: &QString);

        /// Die Druckereinstellungen von KDE öffnen.
        #[qinvokable]
        #[cxx_name = "openSettings"]
        fn open_settings(self: &Self) -> bool;

        /// Die Meldung zum letzten Eingriff schließen.
        #[qinvokable]
        #[cxx_name = "dismissResult"]
        fn dismiss_result(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for PrinterInfo {}
}

use core::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use desktop_studio_core::defaults::Defaults;
use desktop_studio_core::env::Env;
use desktop_studio_core::printers;
use desktop_studio_core::run::SystemRunner;
use desktop_studio_core::system::{self, Places, Tools};

/// Die Daten hinter dem Objekt `PrinterInfo`.
#[derive(Default)]
pub struct PrinterInfoRust {
    /// der Stand als JSON (`desktop_studio_core::printers::State`), leer bis zum ersten Einlesen
    state_json: QString,
    /// Wird gerade eingelesen?
    busy: bool,
    /// Läuft gerade ein Eingriff oder die Testseite?
    working: bool,
    /// Meldung zum letzten Eingriff (leer: keine)
    result_text: QString,
    /// Hat er geklappt?
    result_ok: bool,
    /// der zuletzt gelesene Stand – für die Pläne
    last: Option<printers::State>,
    /// die Werkzeuge (beim Einlesen ermittelt)
    tools: Tools,
}

/// Die Werkzeuge laut Vorgaben (im Paketbau zeigen sie auf Attrappen).
fn tools() -> Tools {
    Tools::find(Defaults::load(&Env::from_system().defaults_file).as_ref())
}

impl qobject::PrinterInfo {
    /// Den Stand einlesen.
    pub fn load(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let tools = tools();
            let state = printers::read(&mut SystemRunner, &Places::system(), &tools);
            let _ = qt_thread.queue(move |mut this| {
                let json = state.to_json();
                this.as_mut().rust_mut().last = Some(state);
                this.as_mut().rust_mut().tools = tools;
                this.as_mut().set_state_json(QString::from(&json));
                this.as_mut().set_busy(false);
            });
        });
    }

    /// Was ein Eingriff tun würde.
    pub fn plan_for(&self, kind: &QString, items: &QString) -> QString {
        let result = match &self.rust().last {
            Some(state) => printers::plan(state, &kind.to_string(), &system::items_from_json(&items.to_string())),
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
            Some(state) => printers::plan(state, &kind.to_string(), &system::items_from_json(&items.to_string())),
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
        self.as_mut().set_result_text(QString::default());
        self.as_mut().set_working(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let result = system::apply(&mut SystemRunner, &tools, &plan);
            // danach den neuen Stand lesen, damit die Seite ihn gleich zeigt
            let state = printers::read(&mut SystemRunner, &Places::system(), &tools);
            let _ = qt_thread.queue(move |mut this| {
                let (ok, text) = match result {
                    Ok(text) => (true, text),
                    Err(text) => (false, text),
                };
                let json = state.to_json();
                this.as_mut().rust_mut().last = Some(state);
                this.as_mut().set_state_json(QString::from(&json));
                this.as_mut().set_result_ok(ok);
                this.as_mut().set_result_text(QString::from(&text));
                this.as_mut().set_working(false);
            });
        });
    }

    /// Eine Testseite schicken.
    pub fn test_page(mut self: Pin<&mut Self>, name: &QString) {
        if *self.working() {
            return;
        }
        let Some(state) = self.rust().last.clone() else { return };
        let name = name.to_string();
        self.as_mut().set_result_text(QString::default());
        self.as_mut().set_working(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let result = printers::test_page(&mut SystemRunner, &state, &name);
            let _ = qt_thread.queue(move |mut this| {
                let (ok, text) = match result {
                    Ok(text) => (true, text),
                    Err(text) => (false, text),
                };
                this.as_mut().set_result_ok(ok);
                this.as_mut().set_result_text(QString::from(&text));
                this.as_mut().set_working(false);
            });
        });
    }

    /// Die Druckereinstellungen öffnen: als eigenes Fenster (kcmshell6), sonst in den Systemeinstellungen.
    pub fn open_settings(&self) -> bool {
        for (program, args) in [("kcmshell6", ["kcm_printer_manager"]), ("systemsettings", ["kcm_printer_manager"])] {
            if let Ok(mut child) = std::process::Command::new(program).args(args).stdin(std::process::Stdio::null()).spawn() {
                // auf das Ende warten, damit kein Zombie zurückbleibt – ohne das Fenster aufzuhalten
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                return true;
            }
        }
        false
    }

    /// Die Meldung schließen.
    pub fn dismiss_result(mut self: Pin<&mut Self>) {
        self.as_mut().set_result_text(QString::default());
    }
}
