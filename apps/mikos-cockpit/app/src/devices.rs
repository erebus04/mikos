//! Geräte-Check (System › Geräte, seit 0.49): die Verbindung zur Oberfläche. Was gelesen und bewertet wird, steht in
//! `mikos_cockpit_core::devices`. Gelesen wird im Hintergrund und erst, wenn der Reiter aufgeht. Eingriffe an USB-Geräten
//! gehen über `system-aendern` (Passwort eines Verwalters) und erst nach einer Rückfrage; die Proben für Ton und Mikrofon
//! ändern nichts, und vom Mikrofon wird nichts gespeichert.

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
        #[qproperty(bool, tone_playing, cxx_name = "tonePlaying")]
        #[qproperty(bool, mic_running, cxx_name = "micRunning")]
        #[qproperty(f64, mic_level, cxx_name = "micLevel")]
        #[qproperty(f64, mic_peak, cxx_name = "micPeak")]
        type DeviceCheck = super::DeviceCheckRust;

        /// Den Stand einlesen (im Hintergrund).
        #[qinvokable]
        fn load(self: Pin<&mut Self>);

        /// Was ein Eingriff an einem USB-Gerät tun würde (JSON) – für die Rückfrage. `kind`: `verbinden`, `wach`, `schlafen`.
        #[qinvokable]
        #[cxx_name = "planFor"]
        fn plan_for(self: &Self, kind: &QString, id: &QString, path: &QString) -> QString;

        /// Den Eingriff ausführen (im Hintergrund), danach neu einlesen.
        #[qinvokable]
        fn run(self: Pin<&mut Self>, kind: &QString, id: &QString, path: &QString);

        /// Die Meldung schließen.
        #[qinvokable]
        #[cxx_name = "dismissResult"]
        fn dismiss_result(self: Pin<&mut Self>);

        /// Einen Testton spielen: erst links, dann rechts.
        #[qinvokable]
        #[cxx_name = "playTone"]
        fn play_tone(self: Pin<&mut Self>);

        /// Einige Sekunden lang den Pegel des Mikrofons messen (`micLevel`, `micPeak`: 0 bis 1).
        #[qinvokable]
        #[cxx_name = "testMic"]
        fn test_mic(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for DeviceCheck {}
}

use core::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use mikos_cockpit_core::defaults::Defaults;
use mikos_cockpit_core::devices::{self, Devices};
use mikos_cockpit_core::env::Env;
use mikos_cockpit_core::run::{Runner, SystemRunner};
use mikos_cockpit_core::system::{self, Places, Tools};

/// So lange misst eine Probe des Mikrofons.
const MIC_SECONDS: u64 = 8;

/// Die Daten hinter dem Objekt `DeviceCheck`.
#[derive(Default)]
pub struct DeviceCheckRust {
    /// der Stand als JSON (`mikos_cockpit_core::devices::Devices`), leer bis zum ersten Einlesen
    state_json: QString,
    busy: bool,
    /// Läuft gerade ein Eingriff?
    working: bool,
    result_text: QString,
    result_ok: bool,
    tone_playing: bool,
    mic_running: bool,
    /// der Pegel gerade und der höchste dieser Probe
    mic_level: f64,
    mic_peak: f64,
    last: Option<Devices>,
}

impl qobject::DeviceCheck {
    pub fn load(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_busy(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let state = devices::read_all(&mut SystemRunner, &Places::system());
            let _ = qt_thread.queue(move |mut this| {
                let json = state.to_json();
                this.as_mut().rust_mut().last = Some(state);
                if this.state_json().to_string() != json {
                    this.as_mut().set_state_json(QString::from(&json));
                }
                this.as_mut().set_busy(false);
            });
        });
    }

    fn plan(&self, kind: &QString, id: &QString, path: &QString) -> Result<system::Plan, String> {
        let state = self.rust().last.as_ref().ok_or("Die Geräte sind noch nicht eingelesen.")?;
        devices::plan(state, &kind.to_string(), &id.to_string(), &path.to_string())
    }

    pub fn plan_for(&self, kind: &QString, id: &QString, path: &QString) -> QString {
        QString::from(&system::plan_json(&self.plan(kind, id, path)))
    }

    pub fn run(mut self: Pin<&mut Self>, kind: &QString, id: &QString, path: &QString) {
        if *self.working() {
            return;
        }
        let plan = match self.plan(kind, id, path) {
            Ok(plan) => plan,
            Err(e) => {
                self.as_mut().set_result_ok(false);
                self.as_mut().set_result_text(QString::from(&e));
                return;
            }
        };
        self.as_mut().set_result_text(QString::default());
        self.as_mut().set_working(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let tools = Tools::find(Defaults::load(&Env::from_system().defaults_file).as_ref());
            let result = system::apply_lines(&mut SystemRunner, &tools, &plan, &mut |_: &str| {});
            // dem Gerät einen Augenblick lassen, sich wieder anzumelden
            std::thread::sleep(std::time::Duration::from_millis(1500));
            let _ = qt_thread.queue(move |mut this| {
                let (ok, text) = match result {
                    Ok(text) => (true, text),
                    Err(text) => (false, text),
                };
                this.as_mut().set_result_ok(ok);
                this.as_mut().set_result_text(QString::from(&text));
                this.as_mut().set_working(false);
                this.as_mut().load();
            });
        });
    }

    pub fn dismiss_result(self: Pin<&mut Self>) {
        self.set_result_text(QString::default());
    }

    pub fn play_tone(mut self: Pin<&mut Self>) {
        if *self.tone_playing() {
            return;
        }
        self.as_mut().set_tone_playing(true);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let dir = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).filter(|p| p.is_absolute() && p.is_dir()).unwrap_or_else(std::env::temp_dir);
            let file = dir.join(format!("mikos-cockpit-testton-{}.wav", std::process::id()));
            let error = std::fs::write(&file, devices::test_tone())
                .map_err(|e| e.to_string())
                .and_then(|()| SystemRunner.run("paplay", &[file.to_string_lossy().into_owned()]))
                .and_then(|out| if out.code == 0 { Ok(()) } else { Err(out.text.trim().to_string()) })
                .err();
            let _ = std::fs::remove_file(&file);
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_tone_playing(false);
                if let Some(e) = error {
                    this.as_mut().set_result_ok(false);
                    this.as_mut().set_result_text(QString::from(&format!("Der Testton ließ sich nicht abspielen: {e}")));
                }
            });
        });
    }

    pub fn test_mic(mut self: Pin<&mut Self>) {
        if *self.mic_running() {
            return;
        }
        self.as_mut().set_mic_running(true);
        self.as_mut().set_mic_level(0.0);
        self.as_mut().set_mic_peak(0.0);
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            use std::io::Read;
            use std::process::{Command, Stdio};
            let started = std::time::Instant::now();
            let mut error = None;
            match Command::new("parec")
                .args(["--format=s16le", "--rate=16000", "--channels=1", "--latency-msec=60", "--client-name=MikOS Cockpit"])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
            {
                Err(e) => error = Some(format!("Das Mikrofon ließ sich nicht öffnen: {e}")),
                Ok(mut child) => {
                    // Kommt nichts (kein Mikrofon, Dienst weg), hielte das Lesen sonst für immer an: Nach der Frist endet
                    // das Programm, und das Lesen mit ihm.
                    let pid = child.id().to_string();
                    let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                    let ended = std::sync::Arc::clone(&done);
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_secs(MIC_SECONDS + 1));
                        if ended.load(std::sync::atomic::Ordering::Acquire) {
                            return;
                        }
                        let _ = Command::new("kill").args(["--", &pid]).stderr(Stdio::null()).status();
                    });
                    // je 100 ms ein Wert
                    let mut buf = [0u8; 3200];
                    let mut out = child.stdout.take();
                    while started.elapsed().as_secs() < MIC_SECONDS && out.as_mut().is_some_and(|o| o.read_exact(&mut buf).is_ok()) {
                        let level = devices::loudness(&buf);
                        let queued = qt_thread.queue(move |mut this| {
                            this.as_mut().set_mic_level(level);
                            if level > *this.mic_peak() {
                                this.as_mut().set_mic_peak(level);
                            }
                        });
                        if queued.is_err() {
                            break;
                        }
                    }
                    done.store(true, std::sync::atomic::Ordering::Release);
                    let _ = child.kill();
                    let _ = child.wait();
                }
            }
            let _ = qt_thread.queue(move |mut this| {
                this.as_mut().set_mic_running(false);
                this.as_mut().set_mic_level(0.0);
                if let Some(e) = error {
                    this.as_mut().set_result_ok(false);
                    this.as_mut().set_result_text(QString::from(&e));
                }
            });
        });
    }
}
