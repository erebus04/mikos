//! Vela-Seite: die Verbindung zur Oberfläche. Was gelesen und geändert wird, steht in
//! `desktop_studio_core::vela`. Einlesen und Eingriffe laufen in einem eigenen Thread; Eingriffe nur
//! über das Werkzeug `system-aendern` (pkexec, Passwort eines Verwalters) und erst nach einer Rückfrage.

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
        type VelaInfo = super::VelaInfoRust;

        /// Den Stand einlesen (im Hintergrund).
        #[qinvokable]
        fn load(self: Pin<&mut Self>);

        /// Was ein Eingriff tun würde (JSON, siehe `system::plan_json`) – für die Rückfrage.
        #[qinvokable]
        #[cxx_name = "planFor"]
        fn plan_for(self: &Self, kind: &QString) -> QString;

        /// Einen Eingriff ausführen (im Hintergrund), danach neu einlesen.
        #[qinvokable]
        fn run(self: Pin<&mut Self>, kind: &QString);

        /// Den Abmelden-Dialog von Plasma öffnen (dort bestätigt man selbst).
        #[qinvokable]
        fn logout(self: &Self) -> bool;

        /// Die Meldung zum letzten Eingriff schließen.
        #[qinvokable]
        #[cxx_name = "dismissResult"]
        fn dismiss_result(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for VelaInfo {}
}

use core::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use desktop_studio_core::defaults::Defaults;
use desktop_studio_core::env::Env;
use desktop_studio_core::run::SystemRunner;
use desktop_studio_core::system::{self, Places, Tools};
use desktop_studio_core::vela;

/// Die Daten hinter dem Objekt `VelaInfo`.
#[derive(Default)]
pub struct VelaInfoRust {
    /// der Stand als JSON (`desktop_studio_core::vela::State`), leer bis zum ersten Einlesen
    state_json: QString,
    /// Wird gerade eingelesen?
    busy: bool,
    /// Läuft gerade ein Eingriff?
    working: bool,
    /// Meldung zum letzten Eingriff (leer: keine)
    result_text: QString,
    /// Hat er geklappt?
    result_ok: bool,
    /// der zuletzt gelesene Stand – für die Pläne
    last: Option<vela::State>,
    /// die Werkzeuge (beim Einlesen ermittelt)
    tools: Tools,
}

/// Die Werkzeuge laut Vorgaben (im Paketbau zeigen sie auf Attrappen).
fn tools() -> Tools {
    Tools::find(Defaults::load(&Env::from_system().defaults_file).as_ref())
}

/// Die Sitzung, in der die App läuft.
fn session() -> String {
    std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default()
}

impl qobject::VelaInfo {
    /// Den Stand einlesen.
    pub fn load(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let tools = tools();
            let state = vela::read(&mut SystemRunner, &Places::system(), &tools, &session());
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
    pub fn plan_for(&self, kind: &QString) -> QString {
        let result = match &self.rust().last {
            Some(state) => vela::plan(state, &kind.to_string()),
            None => Err("Der Stand ist noch nicht eingelesen.".to_string()),
        };
        QString::from(&system::plan_json(&result))
    }

    /// Einen Eingriff ausführen.
    pub fn run(mut self: Pin<&mut Self>, kind: &QString) {
        if *self.working() {
            return;
        }
        let plan = match &self.rust().last {
            Some(state) => vela::plan(state, &kind.to_string()),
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
            let state = vela::read(&mut SystemRunner, &Places::system(), &tools, &session());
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

    /// Den Abmelden-Dialog von Plasma öffnen.
    pub fn logout(&self) -> bool {
        let spawned = std::process::Command::new("dbus-send")
            .args(["--session", "--type=method_call", "--dest=org.kde.LogoutPrompt", "/LogoutPrompt", "org.kde.LogoutPrompt.promptLogout"])
            .stdin(std::process::Stdio::null())
            .spawn();
        match spawned {
            Ok(mut child) => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                true
            }
            Err(_) => false,
        }
    }

    /// Die Meldung schließen.
    pub fn dismiss_result(mut self: Pin<&mut Self>) {
        self.as_mut().set_result_text(QString::default());
    }
}
