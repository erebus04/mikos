//! Reiter „Software › AppImages“: die Verbindung zur Oberfläche. Was gelesen, geladen und geprüft
//! wird, steht in `desktop_studio_core::appimage`. Alles, was die Platte oder das Netz anfasst,
//! läuft in einem eigenen Thread – die Oberfläche wartet nie darauf. Verwalterrechte braucht hier
//! nichts: AppImages liegen im Ordner des Benutzers.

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
        #[qproperty(bool, loaded)]
        #[qproperty(bool, busy)]
        #[qproperty(bool, working)]
        #[qproperty(QString, working_text, cxx_name = "workingText")]
        #[qproperty(f64, downloaded)]
        #[qproperty(QString, rows)]
        #[qproperty(i32, update_count, cxx_name = "updateCount")]
        #[qproperty(f64, checked_at, cxx_name = "checkedAt")]
        #[qproperty(QString, inspected)]
        #[qproperty(QString, found)]
        #[qproperty(QString, result_text, cxx_name = "resultText")]
        #[qproperty(bool, result_ok, cxx_name = "resultOk")]
        type AppImages = super::AppImagesRust;

        /// Die aufgenommenen Apps lesen und – wenn die letzte Abfrage älter als sechs Stunden ist
        /// oder `force` – bei den Quellen nach neuen Fassungen fragen.
        #[qinvokable]
        fn refresh(self: Pin<&mut Self>, force: bool);

        /// Eine Datei ansehen, ohne sie zu starten. Ergebnis in `inspected` (JSON; `{"error": …}`).
        #[qinvokable]
        fn inspect(self: Pin<&mut Self>, path: &QString);

        /// Ein GitHub-Projekt nachschlagen – oder, mit `id`, die Quelle einer aufgenommenen App
        /// (samt ihrem festen Release, falls sie eines hat). Ergebnis in `found` (JSON;
        /// `{"error": …}`).
        #[qinvokable]
        fn lookup(self: Pin<&mut Self>, project: &QString, id: &QString);

        /// `inspected` und `found` leeren.
        #[qinvokable]
        fn forget(self: Pin<&mut Self>);

        /// Die angesehene Datei aufnehmen.
        #[qinvokable]
        #[cxx_name = "addFile"]
        fn add_file(self: Pin<&mut Self>, path: &QString);

        /// Eine Datei des nachgeschlagenen Releases holen und aufnehmen.
        #[qinvokable]
        fn install(self: Pin<&mut Self>, project: &QString, asset: &QString);

        /// Eine App auf den Stand ihrer Quelle bringen (`asset` leer: nach dem Muster).
        #[qinvokable]
        fn update(self: Pin<&mut Self>, id: &QString, asset: &QString);

        /// Alle Apps mit eindeutigem Update aktualisieren.
        #[qinvokable]
        #[cxx_name = "updateAll"]
        fn update_all(self: Pin<&mut Self>);

        /// Zur vorigen Fassung zurück.
        #[qinvokable]
        fn restore(self: Pin<&mut Self>, id: &QString);

        /// Eine App entfernen (Starter, Symbol, Dateien in ~/Applications).
        #[qinvokable]
        fn remove(self: Pin<&mut Self>, id: &QString);

        /// Die Quelle einer App setzen (`project` leer: keine Quelle mehr).
        #[qinvokable]
        #[cxx_name = "setSource"]
        fn set_source(self: Pin<&mut Self>, id: &QString, project: &QString);

        /// Die Meldung zum letzten Vorgang schließen.
        #[qinvokable]
        #[cxx_name = "dismissResult"]
        fn dismiss_result(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for AppImages {}
}

use core::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use cxx_qt::Threading;
use cxx_qt_lib::QString;
use desktop_studio_core::appimage::{self, Paths, Source};
use desktop_studio_core::env::Env;
use desktop_studio_core::run::{trace, SystemRunner};

/// Die Daten hinter dem Objekt `AppImages`.
pub struct AppImagesRust {
    /// einmal gelesen
    loaded: bool,
    /// liest oder fragt gerade
    busy: bool,
    /// ein Vorgang läuft (Aufnehmen, Laden, Entfernen)
    working: bool,
    /// was gerade läuft, in Worten
    working_text: QString,
    /// MiB der Datei, die gerade geladen wird (0: kein Download)
    downloaded: f64,
    /// die Zeilen der Seite als JSON (`appimage::Row`)
    rows: QString,
    /// wie viele Apps ein Update haben
    update_count: i32,
    /// wann zuletzt bei den Quellen gefragt wurde (Sekunden seit 1970; 0: nie)
    checked_at: f64,
    inspected: QString,
    found: QString,
    result_text: QString,
    result_ok: bool,
}

impl Default for AppImagesRust {
    fn default() -> Self {
        Self {
            loaded: false,
            busy: false,
            working: false,
            working_text: QString::default(),
            downloaded: 0.0,
            rows: QString::from("[]"),
            update_count: 0,
            checked_at: 0.0,
            inspected: QString::default(),
            found: QString::default(),
            result_text: QString::default(),
            result_ok: true,
        }
    }
}

fn paths() -> Paths {
    Paths::from_env(&Env::from_system())
}

/// Der Stand für die Seite: Zeilen, Zahl der Updates, Zeitpunkt der letzten Abfrage.
fn snapshot(paths: &Paths, state: &appimage::State) -> (String, i32, f64) {
    let rows = appimage::rows(paths, state);
    let updates = rows.iter().filter(|r| r.update).count() as i32;
    (serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into()), updates, state.checked as f64)
}

fn error_json(text: &str) -> String {
    serde_json::json!({ "error": text }).to_string()
}

impl qobject::AppImages {
    fn publish(mut self: Pin<&mut Self>, snap: (String, i32, f64)) {
        self.as_mut().set_rows(QString::from(&snap.0));
        self.as_mut().set_update_count(snap.1);
        self.as_mut().set_checked_at(snap.2);
        self.as_mut().set_loaded(true);
    }

    pub fn refresh(mut self: Pin<&mut Self>, force: bool) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let paths = paths();
            // erst zeigen, was da ist (ohne Netz) …
            let first = snapshot(&paths, &appimage::read_state(&paths));
            let _ = qt_thread.queue(move |this| this.publish(first));
            // … dann, wenn fällig, bei den Quellen fragen
            let state = appimage::check(&mut SystemRunner, &paths, force);
            let snap = snapshot(&paths, &state);
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().publish(snap);
                this.as_mut().set_busy(false);
            });
        });
    }

    pub fn inspect(mut self: Pin<&mut Self>, path: &QString) {
        let path = std::path::PathBuf::from(path.to_string());
        self.as_mut().set_inspected(QString::default());
        self.as_mut().set_found(QString::default());
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let text = match appimage::inspect(&mut SystemRunner, &paths(), &path) {
                Ok(seen) => serde_json::to_string(&seen).unwrap_or_else(|_| error_json("nicht lesbar")),
                Err(e) => error_json(&e),
            };
            let _ = qt_thread.queue(move |mut this| this.as_mut().set_inspected(QString::from(&text)));
        });
    }

    pub fn lookup(mut self: Pin<&mut Self>, project: &QString, id: &QString) {
        let (project, id) = (project.to_string(), id.to_string());
        self.as_mut().set_found(QString::default());
        self.as_mut().set_inspected(QString::default());
        self.as_mut().set_busy(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let result = if id.is_empty() {
                appimage::lookup(&mut SystemRunner, &project)
            } else {
                appimage::find(&paths(), &id).and_then(|e| e.source.ok_or_else(|| "Diese App hat keine Quelle.".to_string())).and_then(|s| appimage::lookup_source(&mut SystemRunner, s))
            };
            let text = match result {
                Ok(found) => serde_json::to_string(&found).unwrap_or_else(|_| error_json("nicht lesbar")),
                Err(e) => error_json(&e),
            };
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_found(QString::from(&text));
                this.as_mut().set_busy(false);
            });
        });
    }

    pub fn forget(mut self: Pin<&mut Self>) {
        self.as_mut().set_inspected(QString::default());
        self.as_mut().set_found(QString::default());
    }

    /// Einen Vorgang im Hintergrund ausführen; danach den Stand neu zeigen. Währenddessen meldet
    /// ein zweiter Thread, wie viel von einem Download schon da ist.
    fn work(mut self: Pin<&mut Self>, label: &str, job: impl FnOnce(&Paths) -> Result<String, String> + Send + 'static) {
        if *self.working() {
            return;
        }
        self.as_mut().set_working(true);
        self.as_mut().set_working_text(QString::from(label));
        self.as_mut().set_result_text(QString::default());
        self.as_mut().set_downloaded(0.0);
        let qt_thread = self.qt_thread();
        let running = Arc::new(AtomicBool::new(true));
        let (watch_flag, watch_thread) = (running.clone(), qt_thread.clone());
        std::thread::spawn(move || {
            let part = appimage::part_file(&paths());
            let mut last = 0u64;
            while watch_flag.load(Ordering::Relaxed) {
                std::thread::sleep(std::time::Duration::from_millis(400));
                let size = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
                if size != last {
                    last = size;
                    let mib = size as f64 / 1_048_576.0;
                    let _ = watch_thread.queue(move |mut this| {
                        if *this.working() {
                            this.as_mut().set_downloaded(mib);
                        }
                    });
                }
            }
        });
        std::thread::spawn(move || {
            let paths = paths();
            let result = job(&paths);
            running.store(false, Ordering::Relaxed);
            trace(&format!("AppImages: {}", match &result { Ok(t) | Err(t) => t.as_str() }));
            let snap = snapshot(&paths, &appimage::read_state(&paths));
            let _ = qt_thread.queue(move |mut this| {
                let (ok, text) = match result {
                    Ok(text) => (true, text),
                    Err(text) => (false, text),
                };
                this.as_mut().publish(snap);
                this.as_mut().set_inspected(QString::default());
                this.as_mut().set_found(QString::default());
                this.as_mut().set_result_ok(ok);
                this.as_mut().set_result_text(QString::from(&text));
                this.as_mut().set_downloaded(0.0);
                this.as_mut().set_working(false);
            });
        });
    }

    pub fn add_file(self: Pin<&mut Self>, path: &QString) {
        let path = std::path::PathBuf::from(path.to_string());
        self.work("Wird aufgenommen …", move |paths| {
            let e = appimage::add_file(&mut SystemRunner, paths, &path)?;
            // gleich fragen, ob die Quelle Neueres hat (und den Stand an der Prüfsumme erkennen)
            if e.source.is_some() {
                appimage::check(&mut SystemRunner, paths, true);
            }
            Ok(match &e.source {
                Some(s) => format!("{} ist aufgenommen und steht im Startmenü. Quelle für Updates: {} (aus dem AppImage gelesen).", e.name, s.label()),
                None => format!("{} ist aufgenommen und steht im Startmenü. Ohne Quelle gibt es keine Updates – sie lässt sich in der Zeile nachtragen.", e.name),
            })
        });
    }

    pub fn install(self: Pin<&mut Self>, project: &QString, asset: &QString) {
        let (project, asset) = (project.to_string(), asset.to_string());
        self.work("Wird geladen …", move |paths| {
            let (owner, repo) = appimage::parse_project(&project)?;
            let source = Source { owner, repo, ..Source::default() };
            let (e, checked) = appimage::install(&mut SystemRunner, paths, &source, &asset)?;
            Ok(format!("{} {} ist aufgenommen und steht im Startmenü. {checked}.", e.name, e.release_tag))
        });
    }

    pub fn update(self: Pin<&mut Self>, id: &QString, asset: &QString) {
        let (id, asset) = (id.to_string(), asset.to_string());
        self.work("Wird aktualisiert …", move |paths| {
            let (e, checked) = appimage::update(&mut SystemRunner, paths, &id, &asset)?;
            Ok(format!("{} ist jetzt auf dem Stand {}. {checked}. Die vorige Fassung bleibt liegen, bis das nächste Update kommt.", e.name, e.release_tag))
        });
    }

    pub fn update_all(self: Pin<&mut Self>) {
        self.work("Wird aktualisiert …", move |paths| {
            let due: Vec<_> = appimage::rows(paths, &appimage::read_state(paths)).into_iter().filter(|r| r.update && !r.ambiguous).collect();
            if due.is_empty() {
                return Err("Es gibt nichts zu aktualisieren.".into());
            }
            let (mut done, mut failed) = (Vec::new(), Vec::new());
            for r in due {
                match appimage::update(&mut SystemRunner, paths, &r.entry.id, "") {
                    Ok((e, _)) => done.push(format!("{} {}", e.name, e.release_tag)),
                    Err(e) => failed.push(format!("{}: {e}", r.entry.name)),
                }
            }
            if failed.is_empty() {
                Ok(format!("Aktualisiert: {}.", done.join(", ")))
            } else {
                Err(format!("{}Nicht aktualisiert – {}", if done.is_empty() { String::new() } else { format!("Aktualisiert: {}. ", done.join(", ")) }, failed.join("; ")))
            }
        });
    }

    pub fn restore(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        self.work("Wird zurückgestellt …", move |paths| {
            let e = appimage::restore(&mut SystemRunner, paths, &id)?;
            Ok(format!("{} läuft wieder in der vorigen Fassung{}.", e.name, if e.release_tag.is_empty() { String::new() } else { format!(" ({})", e.release_tag) }))
        });
    }

    pub fn remove(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        self.work("Wird entfernt …", move |paths| appimage::remove(paths, &id));
    }

    pub fn set_source(self: Pin<&mut Self>, id: &QString, project: &QString) {
        let (id, project) = (id.to_string(), project.to_string());
        self.work("Quelle wird geprüft …", move |paths| {
            if project.trim().is_empty() {
                let e = appimage::set_source(paths, &id, None)?;
                return Ok(format!("{} hat keine Quelle mehr – es gibt keine Updates.", e.name));
            }
            let (owner, repo) = appimage::parse_project(&project)?;
            let source = Source { owner, repo, ..Source::default() };
            // nur eintragen, was es gibt und was ein AppImage für diesen Rechner anbietet
            let release = appimage::fetch_release(&mut SystemRunner, &source)?;
            if release.assets.is_empty() {
                return Err(format!("Das Release {} von {} enthält kein AppImage für x86-64.", release.tag, source.label()));
            }
            let e = appimage::set_source(paths, &id, Some(source.clone()))?;
            appimage::check(&mut SystemRunner, paths, true);
            Ok(format!("Quelle für {}: {} (neuestes Release: {}).", e.name, source.label(), release.tag))
        });
    }

    pub fn dismiss_result(mut self: Pin<&mut Self>) {
        self.as_mut().set_result_text(QString::default());
    }
}
