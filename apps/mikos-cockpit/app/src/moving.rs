//! MikOS-Umzug (System › Umzug, seit 0.50): die Verbindung zur Oberfläche. Was in die Datei kommt, wie sie geprüft und mit
//! diesem Rechner verglichen wird, steht in `mikos_cockpit_core::moving`. Alles läuft im Hintergrund; Apps und Drucker gehen
//! über `system-aendern` (Passwort eines Verwalters), das Aussehen über die Profile.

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
        #[qproperty(QString, offer_json, cxx_name = "offerJson")]
        #[qproperty(bool, busy)]
        #[qproperty(bool, working)]
        #[qproperty(QString, step_text, cxx_name = "stepText")]
        #[qproperty(QString, line_text, cxx_name = "lineText")]
        #[qproperty(QString, results_json, cxx_name = "resultsJson")]
        #[qproperty(QString, result_text, cxx_name = "resultText")]
        #[qproperty(bool, result_ok, cxx_name = "resultOk")]
        type Mover = super::MoverRust;

        /// Vorschlag für den Dateinamen beim Sichern.
        #[qinvokable]
        #[cxx_name = "suggestedName"]
        fn suggested_name(self: &Self) -> QString;

        /// Diesen Rechner in eine Datei sichern.
        #[qinvokable]
        fn save(self: Pin<&mut Self>, path: &QString);

        /// Eine Umzugsdatei ansehen und mit diesem Rechner vergleichen: `offerJson`.
        #[qinvokable]
        fn look(self: Pin<&mut Self>, path: &QString);

        /// Was das Zurückholen dieser Auswahl tun würde (JSON) – für die Rückfrage.
        #[qinvokable]
        #[cxx_name = "planFor"]
        fn plan_for(self: &Self, choice: &QString) -> QString;

        /// Die Auswahl zurückholen: Apps, Drucker, dann das Aussehen. Ergebnis je Schritt in `resultsJson`.
        #[qinvokable]
        fn restore(self: Pin<&mut Self>, choice: &QString);

        /// Die Datei schließen.
        #[qinvokable]
        fn forget(self: Pin<&mut Self>);

        /// Die Meldung schließen.
        #[qinvokable]
        #[cxx_name = "dismissResult"]
        fn dismiss_result(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for Mover {}
}

use core::pin::Pin;
use std::path::{Path, PathBuf};

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use mikos_cockpit_core::defaults::Defaults;
use mikos_cockpit_core::env::Env;
use mikos_cockpit_core::moving::{self, Choice, Offer};
use mikos_cockpit_core::run::SystemRunner;
use mikos_cockpit_core::software::{self, Catalog};
use mikos_cockpit_core::system::{self, Places, Tools};
use mikos_cockpit_core::printers;

/// Die Daten hinter dem Objekt `Mover`.
#[derive(Default)]
pub struct MoverRust {
    /// die angesehene Datei, verglichen mit diesem Rechner (`moving::Offer`); leer: keine
    offer_json: QString,
    /// Wird gelesen oder gesichert?
    busy: bool,
    /// Wird gerade zurückgeholt?
    working: bool,
    /// was gerade geschieht, und die letzte Zeile des Werkzeugs dazu
    step_text: QString,
    line_text: QString,
    /// was beim Zurückholen herauskam, je Schritt `{ok, text}`
    results_json: QString,
    result_text: QString,
    result_ok: bool,
    offer: Option<Offer>,
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Sichert diesen Rechner (auch für `mikos-cockpit --umzug-sichern`).
pub fn save_to(target: &Path) -> Result<(PathBuf, String), String> {
    let (env, places, mut run) = (Env::from_system(), Places::system(), SystemRunner);
    let catalog = Catalog::read_with_cache(&mut run, &places, software::cache_dir().as_deref());
    let tools = Tools::find(Defaults::load(&env.defaults_file).as_ref());
    let state = printers::read(&mut run, &places, &tools);
    let file = moving::collect(&mut run, &env, &places, &catalog, &state, now());
    moving::save(&mut run, &env, file, target)
}

/// Sieht eine Umzugsdatei an (auch für `mikos-cockpit --umzug`).
pub fn look_at(path: &Path) -> Result<Offer, String> {
    let (env, places, mut run) = (Env::from_system(), Places::system(), SystemRunner);
    let file = moving::read(&mut run, &env, path)?;
    let catalog = Catalog::read_with_cache(&mut run, &places, software::cache_dir().as_deref());
    let tools = Tools::find(Defaults::load(&env.defaults_file).as_ref());
    // Drucker im Netz zu suchen dauert ein paar Sekunden – nur, wenn die Datei welche nennt
    let state = if file.printers.is_empty() { printers::State::default() } else { printers::read(&mut run, &places, &tools) };
    Ok(moving::compare(&mut run, file, path, &catalog, &state))
}

fn parse(choice: &QString) -> Result<Choice, String> {
    serde_json::from_str(&choice.to_string()).map_err(|_| "Die Auswahl ist unlesbar.".to_string())
}

impl qobject::Mover {
    pub fn suggested_name(&self) -> QString {
        let host = std::fs::read_to_string("/etc/hostname").unwrap_or_default();
        let host: String = host.trim().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(40).collect();
        QString::from(&format!("MikOS-Umzug{}{host}.tar.gz", if host.is_empty() { "" } else { "-" }))
    }

    fn tell(mut self: Pin<&mut Self>, ok: bool, text: &str) {
        self.as_mut().set_result_ok(ok);
        self.as_mut().set_result_text(QString::from(text));
    }

    pub fn save(mut self: Pin<&mut Self>, path: &QString) {
        if *self.busy() || *self.working() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().tell(true, "");
        let (path, qt_thread) = (PathBuf::from(path.to_string()), self.qt_thread());
        std::thread::spawn(move || {
            let result = save_to(&path);
            let _ = qt_thread.queue(move |mut this| {
                match result {
                    Ok((_, text)) => this.as_mut().tell(true, &text),
                    Err(e) => this.as_mut().tell(false, &e),
                }
                this.as_mut().set_busy(false);
            });
        });
    }

    pub fn look(mut self: Pin<&mut Self>, path: &QString) {
        if *self.busy() || *self.working() {
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().tell(true, "");
        self.as_mut().set_results_json(QString::default());
        let (path, qt_thread) = (PathBuf::from(path.to_string()), self.qt_thread());
        std::thread::spawn(move || {
            let result = look_at(&path);
            let _ = qt_thread.queue(move |mut this| {
                match result {
                    Ok(offer) => this.as_mut().take(offer),
                    Err(e) => this.as_mut().tell(false, &e),
                }
                this.as_mut().set_busy(false);
            });
        });
    }

    fn take(mut self: Pin<&mut Self>, offer: Offer) {
        let json = offer.to_json();
        self.as_mut().rust_mut().offer = Some(offer);
        self.as_mut().set_offer_json(QString::from(&json));
    }

    pub fn plan_for(&self, choice: &QString) -> QString {
        let plan = self.rust().offer.as_ref().ok_or("Es ist keine Umzugsdatei offen.".to_string()).and_then(|o| moving::overview(o, &parse(choice)?));
        QString::from(&system::plan_json(&plan))
    }

    pub fn restore(mut self: Pin<&mut Self>, choice: &QString) {
        if *self.busy() || *self.working() {
            return;
        }
        let Some(offer) = self.rust().offer.clone() else { return };
        let (choice, plans) = match parse(choice).and_then(|c| moving::plans(&offer, &c).map(|p| (c, p))) {
            Ok(found) => found,
            Err(e) => return self.tell(false, &e),
        };
        self.as_mut().tell(true, "");
        self.as_mut().set_results_json(QString::default());
        self.as_mut().set_working(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let step = |text: &str| {
                let text = QString::from(text);
                let _ = qt_thread.queue(move |mut this| {
                    this.as_mut().set_line_text(QString::default());
                    this.as_mut().set_step_text(text);
                });
            };
            let env = Env::from_system();
            let defaults = Defaults::load(&env.defaults_file);
            let tools = Tools::find(defaults.as_ref());
            let mut results: Vec<(bool, String)> = Vec::new();
            for plan in &plans {
                step(&format!("{} …", plan.title));
                let lines_thread = qt_thread.clone();
                let mut on_line = move |line: &str| {
                    let line = QString::from(line);
                    let _ = lines_thread.queue(move |mut this| this.as_mut().set_line_text(line));
                };
                match system::apply_lines(&mut SystemRunner, &tools, plan, &mut on_line) {
                    Ok(text) => results.push((true, text)),
                    Err(e) => results.push((false, format!("{}: {e}", plan.title))),
                }
            }
            if choice.look {
                step("Aussehen übernehmen …");
                results.push(moving::restore_look(&mut SystemRunner, &env, defaults.as_ref(), Path::new(&offer.path), now()));
            }
            step("Vergleichen …");
            let again = look_at(Path::new(&offer.path));
            let json = serde_json::to_string(&results.iter().map(|(ok, text)| serde_json::json!({ "ok": ok, "text": text })).collect::<Vec<_>>()).unwrap_or_default();
            let _ = qt_thread.queue(move |mut this| {
                if let Ok(offer) = again {
                    this.as_mut().take(offer);
                }
                this.as_mut().set_results_json(QString::from(&json));
                this.as_mut().set_step_text(QString::default());
                this.as_mut().set_line_text(QString::default());
                this.as_mut().set_working(false);
            });
        });
    }

    pub fn forget(mut self: Pin<&mut Self>) {
        if *self.working() {
            return;
        }
        self.as_mut().rust_mut().offer = None;
        self.as_mut().set_offer_json(QString::default());
        self.as_mut().set_results_json(QString::default());
    }

    pub fn dismiss_result(self: Pin<&mut Self>) {
        self.tell(true, "");
    }
}
