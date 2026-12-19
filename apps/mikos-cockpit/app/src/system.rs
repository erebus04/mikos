//! System-Seite: die Verbindung zur Oberfläche. Was gelesen und geändert wird, steht in
//! `mikos_cockpit_core::system`. Einlesen, die Suche nach Updates und Eingriffe laufen in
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
        #[qproperty(QString, firmware_json, cxx_name = "firmwareJson")]
        #[qproperty(QString, firmware_message, cxx_name = "firmwareMessage")]
        #[qproperty(bool, firmware_checked, cxx_name = "firmwareChecked")]
        #[qproperty(f64, firmware_when, cxx_name = "firmwareWhen")]
        #[qproperty(bool, working)]
        #[qproperty(QString, result_text, cxx_name = "resultText")]
        #[qproperty(bool, result_ok, cxx_name = "resultOk")]
        #[qproperty(bool, result_partial, cxx_name = "resultPartial")]
        #[qproperty(QString, log_text, cxx_name = "logText")]
        #[qproperty(QString, news_json, cxx_name = "newsJson")]
        #[qproperty(QString, noticed_json, cxx_name = "noticedJson")]
        #[qproperty(QString, ampel_json, cxx_name = "ampelJson")]
        #[qproperty(QString, health_json, cxx_name = "healthJson")]
        #[qproperty(QString, issues_json, cxx_name = "issuesJson")]
        #[qproperty(QString, unit_log_text, cxx_name = "unitLogText")]
        #[qproperty(QString, unit_log_unit, cxx_name = "unitLogUnit")]
        #[qproperty(QString, printers_text, cxx_name = "printersText")]
        type SystemInfo = super::SystemInfoRust;

        /// Den Stand einlesen (im Hintergrund).
        #[qinvokable]
        fn load(self: Pin<&mut Self>);

        /// Nach Updates suchen (im Hintergrund, braucht das Netz).
        #[qinvokable]
        #[cxx_name = "checkUpdates"]
        fn check_updates(self: Pin<&mut Self>);

        /// Die angebotenen Firmware-Updates einspielen (`fwupdmgr update`, im Hintergrund). Die Rechte
        /// prüft fwupd selbst; die Ausgabe läuft wie bei den anderen Eingriffen mit.
        #[qinvokable]
        #[cxx_name = "updateFirmware"]
        fn update_firmware(self: Pin<&mut Self>);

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

        /// „Was ist neu“ als gelesen merken (bis zur laufenden Fassung).
        #[qinvokable]
        #[cxx_name = "markNewsSeen"]
        fn mark_news_seen(self: Pin<&mut Self>);

        /// Die letzten Zeilen aus dem Journal zu einem gescheiterten Dienst lesen (im Hintergrund; reiner Text) – nur
        /// für Dienste aus dem gelesenen Zustand. Das Ergebnis kommt in `unitLogText`, `unitLogUnit` nennt den Dienst.
        #[qinvokable]
        #[cxx_name = "loadUnitLog"]
        fn load_unit_log(self: Pin<&mut Self>, unit: &QString);

        /// Die eingerichteten Drucker lesen (im Hintergrund; `lpstat -v`) – für die Startseite. Ergebnis in
        /// `printersText`, je Zeile ein Name.
        #[qinvokable]
        #[cxx_name = "loadPrinters"]
        fn load_printers(self: Pin<&mut Self>);

        /// Ein leerer Stand als JSON, in der Form, die das Einlesen liefert: `state` (System) oder `health` (Zustand).
        /// Die Seite rechnet damit, bis der erste Stand da ist.
        #[qinvokable]
        #[cxx_name = "emptyJson"]
        fn empty_json(self: &Self, which: &QString) -> QString;

        /// Ein Modul der Systemeinstellungen öffnen: `sicherung` (Kup) oder `energie` (Energieverwaltung). Andere
        /// Namen nimmt die Funktion nicht an. `false`: nicht gestartet.
        #[qinvokable]
        #[cxx_name = "openSettings"]
        fn open_settings(self: &Self, which: &QString) -> bool;

        /// Der Unterschied zwischen einer Einstellungsdatei und ihrer abgelegten Fassung (`.pacnew`, `.pacsave`),
        /// Zeile für Zeile – oder der Satz, warum er sich nicht zeigen lässt. Nur für Dateien aus dem gelesenen Stand.
        #[qinvokable]
        #[cxx_name = "leftoverDiff"]
        fn leftover_diff(self: &Self, path: &QString) -> QString;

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
use mikos_cockpit_core::defaults::Defaults;
use mikos_cockpit_core::env::Env;
use mikos_cockpit_core::news;
use mikos_cockpit_core::run::SystemRunner;
use mikos_cockpit_core::system::{self, Places, Tools};

/// Die laufende Fassung von MikOS Cockpit.
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Die Daten hinter dem Objekt `SystemInfo`.
#[derive(Default)]
pub struct SystemInfoRust {
    /// der Stand als JSON (`mikos_cockpit_core::system::State`), leer bis zum ersten Einlesen
    state_json: QString,
    /// Wird gerade eingelesen?
    busy: bool,
    /// ausstehende Updates als JSON-Liste
    updates_json: QString,
    /// Läuft die Suche nach Updates?
    checking: bool,
    /// Wurde schon gesucht (seit dem Öffnen)?
    checked: bool,
    /// Ergebnis der Suche in Worten, oder warum sie nicht ging
    updates_message: QString,
    /// Firmware-Updates als JSON-Liste (`mikos_cockpit_core::firmware::Update`)
    firmware_json: QString,
    /// Ergebnis der Firmware-Suche in Worten, oder warum sie nicht ging (leer: fwupdmgr fehlt)
    firmware_message: QString,
    /// Gibt es ein Ergebnis der Firmware-Suche – aus diesem Fenster oder ein gemerktes, das noch gilt?
    firmware_checked: bool,
    /// Zeitpunkt der Suche, wenn das Ergebnis ein gemerktes ist (Sekunden seit 1970); 0: in diesem Fenster gesucht
    firmware_when: f64,
    /// In diesem Fenster wurde nach Firmware gesucht (auch vergeblich) – das Einlesen lässt das Ergebnis dann stehen
    firmware_searched: bool,
    /// Läuft gerade ein Eingriff?
    working: bool,
    /// Meldung zum letzten Eingriff (leer: keine)
    result_text: QString,
    /// Hat er geklappt?
    result_ok: bool,
    /// der letzte Eingriff ist nur teilweise gelungen (ein Update, bei dem ein Teil gescheitert ist);
    /// `result_ok` ist dann wahr, weil der erste Teil getan ist – die Seite zeigt es als Warnung
    result_partial: bool,
    /// Was das Werkzeug beim letzten Eingriff geschrieben hat (die letzten Zeilen)
    log_text: QString,
    /// dieselben Zeilen einzeln
    log_lines: Vec<String>,
    /// der Stand der letzten Suche des Update-Hinweises in der Taskleiste (`notice::Saved`), „null“: keiner, der gilt
    noticed_json: QString,
    /// der Zustand als JSON (`mikos_cockpit_core::health::Health`); leer bis zum ersten Einlesen
    health_json: QString,
    /// der zuletzt gelesene Zustand – für die Hinweise und `load_unit_log`
    health: Option<mikos_cockpit_core::health::Health>,
    /// die Hinweise als JSON (`mikos_cockpit_core::issues::Issue`), aus Stand und Zustand
    issues_json: QString,
    /// das Protokoll eines Dienstes (`load_unit_log`) und welcher Dienst es ist
    unit_log_text: QString,
    unit_log_unit: QString,
    /// die eingerichteten Drucker, je Zeile ein Name
    printers_text: QString,
    /// die Update-Ampel zur letzten Suche als JSON (`mikos_cockpit_core::ampel::Verdict`); leer: nicht gefragt
    ampel_json: QString,
    /// „Was ist neu“ als JSON (`mikos_cockpit_core::news::View`)
    news_json: QString,
    /// dasselbe als Daten
    news: news::View,
    /// der zuletzt gelesene Stand – für die Pläne
    last: Option<system::State>,
    /// die Werkzeuge (beim Einlesen ermittelt)
    tools: Tools,
}

/// Die Werkzeuge laut Vorgaben (im Paketbau zeigen sie auf Attrappen).
fn tools() -> Tools {
    Tools::find(Defaults::load(&Env::from_system().defaults_file).as_ref())
}

/// Den Zustand lesen (Platten, Dateisystem, Platz, Dienste, Sicherung) – im Hintergrund aufzurufen.
fn read_health() -> mikos_cockpit_core::health::Health {
    let places = Places::system();
    let env = Env::from_system();
    mikos_cockpit_core::health::read(&mut SystemRunner, &places, &system::esp_path(&places), &env.config_home, now())
}

/// Sammelt die Ausgabe eines Eingriffs und gibt sie gebündelt an die Oberfläche – höchstens zehnmal je Sekunde,
/// statt mit jeder Zeile den ganzen Text neu zu setzen. `flush` gibt den Rest am Ende.
struct LogSink {
    qt_thread: cxx_qt::CxxQtThread<qobject::SystemInfo>,
    pending: Vec<String>,
    sent: std::time::Instant,
}

impl LogSink {
    fn new(qt_thread: cxx_qt::CxxQtThread<qobject::SystemInfo>) -> Self {
        Self { qt_thread, pending: Vec::new(), sent: std::time::Instant::now() }
    }

    fn push(&mut self, line: &str) {
        self.pending.push(line.to_string());
        if self.sent.elapsed() >= std::time::Duration::from_millis(100) {
            self.flush();
        }
    }

    fn flush(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let lines = std::mem::take(&mut self.pending);
        self.sent = std::time::Instant::now();
        let _ = self.qt_thread.queue(move |mut this| this.as_mut().append_log(lines));
    }
}

impl qobject::SystemInfo {
    /// Den Zustand übernehmen; die Eigenschaft ändert sich nur, wenn sich der Inhalt ändert.
    fn apply_health(mut self: Pin<&mut Self>, health: mikos_cockpit_core::health::Health) {
        let json = health.to_json();
        self.as_mut().rust_mut().health = Some(health);
        if self.health_json().to_string() != json {
            self.as_mut().set_health_json(QString::from(&json));
        }
        self.as_mut().refresh_issues();
    }

    /// Die Hinweise aus Stand und Zustand neu zusammenstellen.
    fn refresh_issues(mut self: Pin<&mut Self>) {
        let Some(state) = self.rust().last.as_ref() else { return };
        let json = mikos_cockpit_core::issues::to_json(&mikos_cockpit_core::issues::collect(state, self.rust().health.as_ref()));
        if self.issues_json().to_string() != json {
            self.as_mut().set_issues_json(QString::from(&json));
        }
    }

    /// Die eingerichteten Drucker lesen (siehe die Erklärung oben).
    pub fn load_printers(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let names = mikos_cockpit_core::printers::queue_names(&mut SystemRunner).join("\n");
            let _ = qt_thread.queue(move |mut this| {
                if this.printers_text().to_string() != names {
                    this.as_mut().set_printers_text(QString::from(&names));
                }
            });
        });
    }

    /// Ein leerer Stand als JSON (siehe die Erklärung oben).
    pub fn empty_json(&self, which: &QString) -> QString {
        QString::from(&match which.to_string().as_str() {
            "state" => system::State::default().to_json(),
            "health" => mikos_cockpit_core::health::Health::default().to_json(),
            _ => "{}".to_string(),
        })
    }

    /// Den Stand einlesen.
    pub fn load(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            use mikos_cockpit_core::run::trace;
            trace("System: Einlesen beginnt");
            let tools = tools();
            let state = system::read(&mut SystemRunner, &Places::system(), &tools);
            // „Was ist neu“, der Teil ohne Netz: Ungelesenes und der Verlauf aus dem Protokoll von pacman
            let app_data = Env::from_system().app_data();
            let local = news::local_view(&Places::system(), &app_data, &state.cleanup.snapshots.items, VERSION);
            // was der Update-Hinweis in der Taskleiste zuletzt gefunden hat (eine kleine Datei, kein Netz)
            let noticed = mikos_cockpit_core::notice::saved_for(&Places::system(), &app_data, now());
            let noticed = serde_json::to_string(&noticed).unwrap_or_else(|_| "null".to_string());
            // was die letzte Firmware-Suche ergab (ebenfalls eine kleine Datei)
            let firmware_saved = mikos_cockpit_core::firmware::saved_for(&Places::system(), &app_data, now());
            trace("System: eingelesen, Übergabe an die Oberfläche");
            let queued = qt_thread.queue(move |mut this| {
                // was die letzte Suche im Netz ergab, bleibt stehen
                let old = this.rust().news.clone();
                let view = news::View { upcoming: old.upcoming, arch: old.arch, searched: old.searched, note: old.note, ..local };
                this.as_mut().apply_news(view);
                if this.noticed_json().to_string() != noticed {
                    this.as_mut().set_noticed_json(QString::from(&noticed));
                }
                if !this.rust().firmware_searched {
                    this.as_mut().apply_firmware_saved(firmware_saved);
                }
                let json = state.to_json();
                trace(&format!("System: Oberfläche übernimmt den Stand ({} Zeichen)", json.len()));
                this.as_mut().rust_mut().last = Some(state);
                this.as_mut().rust_mut().tools = tools;
                // Nur bei geändertem Stand: Die Seite liest neu, sobald das Fenster nach vorn kommt;
                // derselbe Stand soll sie dann nicht neu aufbauen (Flackern, Sprung beim Blättern).
                if this.state_json().to_string() != json {
                    this.as_mut().set_state_json(QString::from(&json));
                }
                this.as_mut().refresh_issues();
                trace("System: Seite aufgebaut");
            });
            if queued.is_err() {
                trace("System: Übergabe an die Oberfläche gescheitert");
            }
            // Danach der Zustand (Platten, Dateisystem, Platz, Dienste, Sicherung): eigene Abfragen, die die Seite
            // nicht aufhalten sollen – der Stand oben ist schon zu sehen.
            let health = read_health();
            trace("System: Zustand gelesen");
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().apply_health(health);
                this.as_mut().set_busy(false);
            });
        });
    }

    /// „Was ist neu“ übernehmen; die Eigenschaft ändert sich nur, wenn sich der Inhalt ändert.
    fn apply_news(mut self: Pin<&mut Self>, view: news::View) {
        let json = serde_json::to_string(&view).unwrap_or_else(|_| "{}".to_string());
        self.as_mut().rust_mut().news = view;
        if self.news_json().to_string() != json {
            self.as_mut().set_news_json(QString::from(&json));
        }
    }

    /// „Was ist neu“ als gelesen merken.
    pub fn mark_news_seen(mut self: Pin<&mut Self>) {
        if let Err(e) = news::mark_seen(&Env::from_system().app_data(), VERSION) {
            mikos_cockpit_core::run::trace(&format!("Was ist neu: {e}"));
        }
        let mut view = self.rust().news.clone();
        view.fresh.clear();
        self.as_mut().apply_news(view);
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
                self.as_mut().set_result_partial(false);
                self.as_mut().set_result_text(QString::from(&e));
                return;
            }
        };
        let tools = self.rust().tools.clone();
        let update = kind.to_string() == "aktualisieren";
        // nur eigene Flatpak-Apps: kein Werkzeug, keine Passwortabfrage (der Plan hat dann keinen Befehl)
        let user_only = update && plan.args.is_empty();
        // Neustart in die Firmware-Einstellungen: ebenfalls ohne Werkzeug – systemd fragt selbst nach dem Passwort
        let firmware_restart = kind.to_string() == "firmware-neustart";
        self.as_mut().set_result_text(QString::default());
        self.as_mut().rust_mut().log_lines.clear();
        self.as_mut().set_log_text(QString::default());
        self.as_mut().set_working(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            // die Zeilen gebündelt an die Oberfläche
            let mut sink = LogSink::new(qt_thread.clone());
            let mut on_line = |line: &str| sink.push(line);
            let result = if firmware_restart {
                system::firmware_restart(&mut SystemRunner, &mut on_line)
            } else if user_only {
                system::update_user_only(system::update_user_flatpaks(&mut SystemRunner, &mut on_line))
            } else {
                let mut result = system::apply_outcome(&mut SystemRunner, &tools, &plan, &mut on_line);
                // Beim Aktualisieren danach die eigenen Flatpak-Apps (ohne Verwalterrechte) – auch wenn die
                // Flatpak-Apps des Systems gescheitert sind: Die Teile hängen nicht voneinander ab, und jeder
                // wird für sich bewertet.
                if update && !matches!(result, system::Outcome::Failed(_)) {
                    let user = system::update_user_flatpaks(&mut SystemRunner, &mut on_line);
                    result = system::update_outcome(result, user);
                }
                result
            };
            sink.flush();
            // danach den neuen Stand lesen, damit die Seite ihn gleich zeigt – auch den Zustand: Ein Eingriff kann ihn
            // ändern (Prüflauf eingeplant, Dienst neu gestartet, Platz frei geworden)
            let state = system::read(&mut SystemRunner, &Places::system(), &tools);
            let health = read_health();
            let _ = qt_thread.queue(move |mut this| {
                let (ok, partial, text) = match result {
                    system::Outcome::Done(text) => (true, false, text),
                    system::Outcome::Partial(text) => (true, true, text),
                    system::Outcome::Failed(text) => (false, false, text),
                };
                let json = state.to_json();
                this.as_mut().rust_mut().last = Some(state);
                this.as_mut().set_state_json(QString::from(&json));
                this.as_mut().apply_health(health);
                if update && ok {
                    // Die Liste ist damit überholt. Bei „teilweise“ sind die Systempakete eingespielt und
                    // ein Flatpak-Teil ist gescheitert: Die nächste Suche zeigt ihn wieder, und
                    // „Jetzt aktualisieren“ lässt sich dann noch einmal drücken.
                    this.as_mut().set_updates_json(QString::from("[]"));
                    this.as_mut().set_ampel_json(QString::default());
                    this.as_mut().set_updates_message(QString::default());
                    this.as_mut().set_checked(false);
                }
                this.as_mut().set_result_ok(ok);
                this.as_mut().set_result_partial(partial);
                this.as_mut().set_result_text(QString::from(&text));
                this.as_mut().set_working(false);
            });
        });
    }

    /// Zeilen an die Ausgabe des laufenden Eingriffs hängen (höchstens die letzten 400).
    fn append_log(mut self: Pin<&mut Self>, new: Vec<String>) {
        let lines = &mut self.as_mut().rust_mut().log_lines;
        lines.extend(new);
        if lines.len() > 400 {
            let extra = lines.len() - 400;
            lines.drain(..extra);
        }
        let text = self.rust().log_lines.join("\n");
        self.as_mut().set_log_text(QString::from(&text));
    }

    /// Der Unterschied zu einer abgelegten Einstellungsdatei. Gelesen werden zwei kleine Textdateien unter /etc
    /// (höchstens 256 KiB) – das geht im Faden der Oberfläche.
    pub fn leftover_diff(&self, path: &QString) -> QString {
        let path = path.to_string();
        let text = match self.rust().last.as_ref().and_then(|s| s.followup.leftovers.iter().find(|l| l.path == path)) {
            Some(left) => mikos_cockpit_core::followup::diff(&Places::system(), left).unwrap_or_else(|e| e),
            None => "Diese Datei steht nicht mehr in der Liste – bitte neu einlesen.".to_string(),
        };
        QString::from(&text)
    }

    /// Die letzten Zeilen aus dem Journal zu einem gescheiterten Dienst, im Hintergrund. Ohne Verwalterrechte (Mitglieder
    /// der Gruppe wheel dürfen das Journal lesen); der Name muss aus dem gelesenen Zustand stammen.
    pub fn load_unit_log(mut self: Pin<&mut Self>, unit: &QString) {
        let unit = unit.to_string();
        let user = self.rust().health.as_ref().and_then(|h| h.failed.iter().find(|f| f.unit == unit)).map(|f| f.user);
        self.as_mut().set_unit_log_unit(QString::from(&unit));
        // erst leeren: So meldet sich auch ein Ergebnis, das dem vorigen gleicht
        self.as_mut().set_unit_log_text(QString::default());
        let Some(user) = user else {
            self.as_mut().set_unit_log_text(QString::from("Dieser Dienst steht nicht mehr in der Liste – bitte neu einlesen."));
            return;
        };
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let mut args: Vec<String> = Vec::new();
            if user {
                args.push("--user".into());
            }
            args.extend(["--unit", unit.as_str(), "--boot", "--lines", "40", "--no-pager", "--output", "short"].iter().map(|s| (*s).to_string()));
            use mikos_cockpit_core::run::Runner;
            let text = match SystemRunner.run("journalctl", &args) {
                Ok(out) if out.code == 124 => out.text,
                Ok(out) if !out.text.trim().is_empty() => out
                    .text
                    .lines()
                    .map(|l| l.chars().filter(|c| !c.is_control() || *c == '\t').take(300).collect::<String>())
                    .collect::<Vec<_>>()
                    .join("\n"),
                Ok(_) => "Das Journal nennt zu diesem Dienst seit dem Start nichts.".to_string(),
                Err(e) => format!("Das Journal ließ sich nicht lesen: {e}"),
            };
            let _ = qt_thread.queue(move |mut this| {
                // nur, wenn inzwischen nicht nach einem anderen Dienst gefragt wurde
                if this.unit_log_unit().to_string() == unit {
                    this.as_mut().set_unit_log_text(QString::from(&text));
                }
            });
        });
    }

    /// Ein Modul der Systemeinstellungen öffnen (feste Auswahl).
    pub fn open_settings(&self, which: &QString) -> bool {
        let module = match which.to_string().as_str() {
            "sicherung" => "kcm_kup",
            "energie" => "kcm_powerdevilprofilesconfig",
            _ => return false,
        };
        for program in ["kcmshell6", "systemsettings"] {
            if let Ok(mut child) = std::process::Command::new(program).arg(module).stdin(std::process::Stdio::null()).spawn() {
                // auf das Ende warten, damit kein Zombie zurückbleibt – ohne das Fenster aufzuhalten
                std::thread::spawn(move || drop(child.wait()));
                return true;
            }
        }
        false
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

    /// Der Satz zu einer Liste offener Firmware-Updates.
    fn firmware_sentence(count: usize) -> String {
        match count {
            0 => "Die Firmware ist auf dem neuesten Stand.".to_string(),
            1 => "Ein Firmware-Update steht aus.".to_string(),
            n => format!("{n} Firmware-Updates stehen aus."),
        }
    }

    /// Das Ergebnis einer Firmware-Suche in diesem Fenster in die Eigenschaften übernehmen.
    fn apply_firmware(mut self: Pin<&mut Self>, found: Result<Option<Vec<mikos_cockpit_core::firmware::Update>>, String>) {
        let (json, text, checked) = match found {
            Ok(None) => ("[]".to_string(), String::new(), false),
            Ok(Some(list)) => (mikos_cockpit_core::firmware::to_json(&list), Self::firmware_sentence(list.len()), true),
            Err(e) => ("[]".to_string(), e, false),
        };
        self.as_mut().rust_mut().firmware_searched = true;
        self.as_mut().set_firmware_json(QString::from(&json));
        self.as_mut().set_firmware_message(QString::from(&text));
        self.as_mut().set_firmware_when(0.0);
        self.as_mut().set_firmware_checked(checked);
    }

    /// Das gemerkte Ergebnis der letzten Firmware-Suche übernehmen (beim Einlesen, solange in diesem Fenster nicht
    /// gesucht wurde); gilt keines mehr, steht die Seite wieder auf „nicht geprüft“. Eigenschaften ändern sich nur,
    /// wenn sich der Inhalt ändert – das Einlesen läuft bei jedem Wiederkommen ins Fenster.
    fn apply_firmware_saved(mut self: Pin<&mut Self>, saved: Option<mikos_cockpit_core::firmware::Saved>) {
        let (json, text, when) = match &saved {
            Some(s) => (mikos_cockpit_core::firmware::to_json(&s.updates), Self::firmware_sentence(s.updates.len()), s.when as f64),
            None => ("[]".to_string(), String::new(), 0.0),
        };
        if self.firmware_json().to_string() != json {
            self.as_mut().set_firmware_json(QString::from(&json));
        }
        if self.firmware_message().to_string() != text {
            self.as_mut().set_firmware_message(QString::from(&text));
        }
        if *self.firmware_when() != when {
            self.as_mut().set_firmware_when(when);
        }
        if *self.firmware_checked() != saved.is_some() {
            self.as_mut().set_firmware_checked(saved.is_some());
        }
    }

    /// Ein gelungenes Suchergebnis merken (läuft im Hintergrund, nicht im Faden der Oberfläche).
    fn remember_firmware(found: &Result<Option<Vec<mikos_cockpit_core::firmware::Update>>, String>) {
        if let Ok(Some(list)) = found {
            if let Err(e) = mikos_cockpit_core::firmware::save(&Env::from_system().app_data(), list, now()) {
                mikos_cockpit_core::run::trace(&format!("System: Firmware-Stand nicht gemerkt: {e}"));
            }
        }
    }

    /// Firmware-Updates einspielen.
    pub fn update_firmware(mut self: Pin<&mut Self>) {
        if *self.working() {
            return;
        }
        self.as_mut().set_result_text(QString::default());
        self.as_mut().rust_mut().log_lines.clear();
        self.as_mut().set_log_text(QString::default());
        self.as_mut().set_working(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let mut sink = LogSink::new(qt_thread.clone());
            let mut on_line = |line: &str| sink.push(line);
            let result = mikos_cockpit_core::firmware::update(&mut SystemRunner, &Places::system(), &mut on_line);
            sink.flush();
            // danach neu fragen, was noch aussteht (ohne die Liste der Hersteller neu zu laden, wäre es dasselbe –
            // die Abfrage ist schnell und zeigt, was erst nach dem Neustart erledigt ist)
            let after = mikos_cockpit_core::firmware::check(&mut SystemRunner, &Places::system());
            Self::remember_firmware(&after);
            let _ = qt_thread.queue(move |mut this| {
                let (ok, partial, text) = match result {
                    system::Outcome::Done(text) => (true, false, text),
                    system::Outcome::Partial(text) => (true, true, text),
                    system::Outcome::Failed(text) => (false, false, text),
                };
                this.as_mut().apply_firmware(after);
                this.as_mut().set_result_ok(ok);
                this.as_mut().set_result_partial(partial);
                this.as_mut().set_result_text(QString::from(&text));
                this.as_mut().set_working(false);
            });
        });
    }

    /// Die Meldung schließen.
    pub fn dismiss_result(mut self: Pin<&mut Self>) {
        self.as_mut().set_result_partial(false);
        self.as_mut().set_result_text(QString::default());
    }

    /// Nach Updates suchen.
    pub fn check_updates(mut self: Pin<&mut Self>) {
        if *self.checking() {
            return;
        }
        self.as_mut().set_checking(true);
        let last_upgrade = self.rust().last.as_ref().map_or(0, |s| s.updates.last_upgrade);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            // Flatpak nebenher fragen, damit die Suche nicht länger dauert als bisher
            let flatpak = std::thread::spawn(|| system::check_flatpak_updates(&mut SystemRunner));
            let packages = system::check_updates(&mut SystemRunner);
            let flatpak = flatpak.join().unwrap_or_else(|_| Err("die Abfrage ist abgebrochen".to_string()));
            let (list, text) = system::updates_summary(packages, flatpak);
            let json = system::pending_json(&list);
            // „Was ist neu“: nur wenn Pakete anstehen – was das Update an MikOS bringt und was Arch Linux meldet.
            // Läuft neben der Firmware-Suche her.
            let found = {
                let list = list.clone();
                std::thread::spawn(move || news::search(&mut SystemRunner, &list, VERSION, last_upgrade, now()))
            };
            // Update-Ampel: nur wenn Systempakete anstehen – was sagt die Probe zu genau diesen Fassungen?
            let ampel = {
                let list = list.clone();
                std::thread::spawn(move || mikos_cockpit_core::ampel::check(&mut SystemRunner, &list))
            };
            // Firmware: dieselbe Suche fragt auch fwupd (wenn installiert); ein Fehler dort ist ein eigener Satz
            let firmware = mikos_cockpit_core::firmware::check(&mut SystemRunner, &Places::system());
            Self::remember_firmware(&firmware);
            let found = found.join().unwrap_or_default();
            let ampel = serde_json::to_string(&ampel.join().unwrap_or_default()).unwrap_or_default();
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_ampel_json(QString::from(&ampel));
                let old = this.rust().news.clone();
                this.as_mut().apply_news(news::View { upcoming: found.upcoming, arch: found.arch, note: found.note, searched: true, ..old });
                this.as_mut().apply_firmware(firmware);
                this.as_mut().set_updates_json(QString::from(&json));
                this.as_mut().set_updates_message(QString::from(&text));
                this.as_mut().set_checked(true);
                this.as_mut().set_checking(false);
            });
        });
    }
}
