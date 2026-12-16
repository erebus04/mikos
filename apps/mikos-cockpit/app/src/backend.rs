//! Die Verbindung zwischen Oberfläche und Logik: ein Objekt `Studio`, das QML anlegt und dessen
//! Eigenschaften es anzeigt. Die Logik selbst steht in `mikos-cockpit-core`.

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
        #[qproperty(bool, mikos)]
        #[qproperty(QString, system_name, cxx_name = "systemName")]
        #[qproperty(QString, defaults_version, cxx_name = "defaultsVersion")]
        #[qproperty(QString, rows_json, cxx_name = "rowsJson")]
        #[qproperty(QString, changes_json, cxx_name = "changesJson")]
        #[qproperty(QString, desk_json, cxx_name = "deskJson")]
        #[qproperty(QString, sketches_json, cxx_name = "sketchesJson")]
        #[qproperty(i32, saved_width, cxx_name = "savedWidth")]
        #[qproperty(i32, saved_height, cxx_name = "savedHeight")]
        #[qproperty(bool, saved_maximized, cxx_name = "savedMaximized")]
        #[qproperty(i32, deviations)]
        #[qproperty(bool, all_match, cxx_name = "allMatch")]
        #[qproperty(QString, summary)]
        #[qproperty(QString, app_version, cxx_name = "appVersion")]
        #[qproperty(bool, plasma)]
        #[qproperty(QString, session_name, cxx_name = "sessionName")]
        #[qproperty(bool, self_test, cxx_name = "selfTest")]
        #[qproperty(QString, self_test_apply, cxx_name = "selfTestApply")]
        #[qproperty(QString, self_test_layout, cxx_name = "selfTestLayout")]
        #[qproperty(QString, self_test_theme, cxx_name = "selfTestTheme")]
        #[qproperty(QString, self_test_reset, cxx_name = "selfTestReset")]
        #[qproperty(QString, self_test_accent, cxx_name = "selfTestAccent")]
        #[qproperty(QString, self_test_appearance, cxx_name = "selfTestAppearance")]
        #[qproperty(QString, self_test_profile, cxx_name = "selfTestProfile")]
        #[qproperty(QString, self_test_missing, cxx_name = "selfTestMissing")]
        #[qproperty(bool, self_test_install, cxx_name = "selfTestInstall")]
        #[qproperty(QString, shot_dir, cxx_name = "shotDir")]
        #[qproperty(i32, self_test_width, cxx_name = "selfTestWidth")]
        #[qproperty(i32, self_test_height, cxx_name = "selfTestHeight")]
        type Studio = super::StudioRust;

        /// Den Stand des Systems neu einlesen.
        #[qinvokable]
        fn refresh(self: Pin<&mut Self>);

        /// Bericht für die Fehlersuche: was MikOS Cockpit auf diesem Rechner vorfindet, als Text.
        #[qinvokable]
        fn diagnosis(self: &Studio) -> QString;

        /// Eine Zeile auf die Standardausgabe schreiben (Meldungen des Selbsttests).
        #[qinvokable]
        fn report(self: &Studio, message: &QString);

        /// Größe des Fensters für den nächsten Start merken.
        #[qinvokable]
        #[cxx_name = "saveWindow"]
        fn save_window(self: &Studio, width: i32, height: i32, maximized: bool);

        /// Ist ein Vorgang im Hintergrund abgestürzt? Liefert die Meldung einmal (danach leer).
        #[qinvokable]
        fn crash(self: &Studio) -> QString;

        /// Die eingerichteten Drucker für die Startseite: ihre Namen, je Zeile einer (leer: keiner).
        #[qinvokable]
        #[cxx_name = "printerNames"]
        fn printer_names(self: &Studio) -> QString;

        /// Geänderte MikOS-Vorgaben so lassen: merken, ohne etwas umzustellen (siehe `core::changes`).
        #[qinvokable]
        #[cxx_name = "keepChanges"]
        fn keep_changes(self: Pin<&mut Studio>);

        /// Die Firewall-Einstellungen von Plasma öffnen (kcmshell6, sonst Systemeinstellungen). `false`: ging nicht.
        #[qinvokable]
        #[cxx_name = "openFirewall"]
        fn open_firewall(self: &Studio) -> bool;

        /// Anrede für die Startseite: der volle Name des Benutzers, sonst sein Anmeldename.
        #[qinvokable]
        #[cxx_name = "userName"]
        fn user_name(self: &Studio) -> QString;
    }
}

use core::pin::Pin;
use cxx_qt_lib::QString;
use mikos_cockpit_core::report::{self, Session};
use mikos_cockpit_core::{sketch, window, Desk, Env, Overview};

/// Die Daten hinter dem Objekt `Studio`.
pub struct StudioRust {
    /// Ist das ein MikOS-System?
    mikos: bool,
    /// Name des Systems
    system_name: QString,
    /// Fassung der MikOS-Vorgaben
    defaults_version: QString,
    /// Zeilen der Übersicht als JSON-Liste
    rows_json: QString,
    /// Geänderte MikOS-Vorgaben, die diesen Desktop betreffen, als JSON-Liste (`core::changes::Change`)
    changes_json: QString,
    /// Das Gesamtbild für Vorschau und Kacheln der Übersicht als JSON (`mikos_cockpit_core::Desk`)
    desk_json: QString,
    /// Zeichnungen der neun Einstellungen als JSON (`mikos_cockpit_core::sketch::Sketch`)
    sketches_json: QString,
    /// Fenstergröße vom letzten Mal (0, wenn nichts gemerkt ist)
    saved_width: i32,
    /// siehe `saved_width`
    saved_height: i32,
    /// War das Fenster beim letzten Mal maximiert?
    saved_maximized: bool,
    /// Zahl der Abweichungen von den Vorgaben
    deviations: i32,
    /// Entspricht alles den Vorgaben?
    all_match: bool,
    /// Der Stand in einem Satz
    summary: QString,
    /// Fassung der Anwendung
    app_version: QString,
    /// Selbsttest: alle Seiten einmal öffnen, dann beenden (`--selftest`)
    self_test: bool,
    /// Im Selbsttest zusätzlich dieses Bild als „eigenes Bild“ zuschneiden und setzen
    /// (`MIKOS_COCKPIT_SELFTEST_APPLY=/pfad/bild.png`), sonst leer. Nur für den Paketbau gedacht,
    /// wo Attrappen der Plasma-Werkzeuge im Pfad stehen.
    self_test_apply: QString,
    /// Im Selbsttest zusätzlich dieses Layout anwenden und wieder zurücknehmen
    /// (`MIKOS_COCKPIT_SELFTEST_LAYOUT=fokus`), sonst leer. Ebenfalls nur für den Paketbau.
    self_test_layout: QString,
    /// Im Selbsttest zusätzlich den jetzigen Stand als Theme sichern, anwenden, in diese Datei
    /// exportieren, wieder importieren und das Importierte löschen
    /// (`MIKOS_COCKPIT_SELFTEST_THEME=/pfad/export.json`), sonst leer. Ebenfalls nur für den Paketbau.
    self_test_theme: QString,
    /// Läuft das Programm in einer Plasma-Sitzung? Wenn nicht, greifen die Knöpfe ins Leere.
    plasma: bool,
    /// Name der Sitzung für die Anzeige, zum Beispiel „KDE (wayland)“
    session_name: QString,
    /// Im Selbsttest zusätzlich diese Einstellung der Übersicht auf die Vorgabe setzen
    /// (`MIKOS_COCKPIT_SELFTEST_RESET=widget-style`), sonst leer. Ebenfalls nur für den Paketbau.
    self_test_reset: QString,
    /// Im Selbsttest auf der Theme-Seite zusätzlich diese Akzentfarbe setzen
    /// (`MIKOS_COCKPIT_SELFTEST_ACCENT=#bf616a`), sonst leer. Nur für den Paketbau.
    self_test_accent: QString,
    /// Im Selbsttest auf der Theme-Seite zusätzlich auf diese Darstellung umstellen
    /// (`MIKOS_COCKPIT_SELFTEST_APPEARANCE=light`), sonst leer. Nur für den Paketbau.
    self_test_appearance: QString,
    /// Im Selbsttest: Ordnername eines Profils, das auf der Profil-Seite angewendet und wieder
    /// zurückgenommen wird (`MIKOS_COCKPIT_SELFTEST_PROFILE=abend`), sonst leer. Nur für den Paketbau.
    self_test_profile: QString,
    /// Im Selbsttest: Kennung eines Themes, dessen fehlende Bestandteile die Theme-Seite
    /// „nachinstalliert“ (`MIKOS_COCKPIT_SELFTEST_MISSING=saved:fehlt`), sonst leer. Nur für den Paketbau.
    self_test_missing: QString,
    /// Im Selbsttest auf der Wallpaper-Seite zusätzlich „Installieren“ auslösen
    /// (`MIKOS_COCKPIT_SELFTEST_INSTALL=1`). Nur für den Paketbau, wo `pkexec` eine Attrappe ist –
    /// und nur zusammen mit `MIKOS_COCKPIT_SELFTEST_APPLY`.
    self_test_install: bool,
    /// Im Selbsttest: Ordner für Bildschirmfotos der Seiten (`MIKOS_COCKPIT_SHOTS`), sonst leer
    shot_dir: QString,
    /// Im Selbsttest: Fenstergröße in Pixeln (`MIKOS_COCKPIT_SELFTEST_SIZE=2400x1100`), sonst 0.
    /// Damit lassen sich Seiten in einem breiten Fenster fotografieren.
    self_test_width: i32,
    /// siehe `self_test_width`
    self_test_height: i32,
}

impl Default for StudioRust {
    fn default() -> Self {
        let env = Env::from_system();
        let overview = Overview::read(&env);
        let session = Session::from_system();
        let (self_test_width, self_test_height) = std::env::var("MIKOS_COCKPIT_SELFTEST_SIZE")
            .ok()
            .and_then(|v| {
                let (w, h) = v.split_once('x')?;
                Some((w.parse::<i32>().ok().filter(|v| (200..=16_000).contains(v))?, h.parse::<i32>().ok().filter(|v| (200..=16_000).contains(v))?))
            })
            .unwrap_or((0, 0));
        let saved = window::load(&env);
        Self {
            sketches_json: QString::from(&sketch::json(&sketch::for_rows(&env, &overview.rows))),
            saved_width: saved.width,
            saved_height: saved.height,
            saved_maximized: saved.maximized,
            mikos: overview.mikos,
            system_name: QString::from(&overview.system_name),
            defaults_version: QString::from(&overview.defaults_version),
            rows_json: QString::from(&overview.rows_json_named(&env)),
            changes_json: QString::from(&mikos_cockpit_core::changes::pending_json(&env)),
            desk_json: QString::from(&Desk::read(&env, &overview).to_json()),
            deviations: overview.deviations() as i32,
            all_match: overview.all_match(),
            summary: QString::from(&overview.summary()),
            app_version: QString::from(mikos_cockpit_core::VERSION),
            self_test: std::env::args().any(|a| a == "--selftest"),
            self_test_apply: QString::from(&std::env::var("MIKOS_COCKPIT_SELFTEST_APPLY").unwrap_or_default()),
            self_test_layout: QString::from(&std::env::var("MIKOS_COCKPIT_SELFTEST_LAYOUT").unwrap_or_default()),
            self_test_theme: QString::from(&std::env::var("MIKOS_COCKPIT_SELFTEST_THEME").unwrap_or_default()),
            plasma: session.is_plasma(),
            session_name: QString::from(&session.label()),
            self_test_reset: QString::from(&std::env::var("MIKOS_COCKPIT_SELFTEST_RESET").unwrap_or_default()),
            self_test_accent: QString::from(&std::env::var("MIKOS_COCKPIT_SELFTEST_ACCENT").unwrap_or_default()),
            self_test_appearance: QString::from(&std::env::var("MIKOS_COCKPIT_SELFTEST_APPEARANCE").unwrap_or_default()),
            self_test_profile: QString::from(&std::env::var("MIKOS_COCKPIT_SELFTEST_PROFILE").unwrap_or_default()),
            self_test_missing: QString::from(&std::env::var("MIKOS_COCKPIT_SELFTEST_MISSING").unwrap_or_default()),
            self_test_install: std::env::var("MIKOS_COCKPIT_SELFTEST_INSTALL").is_ok_and(|v| v == "1"),
            shot_dir: QString::from(&std::env::var("MIKOS_COCKPIT_SHOTS").unwrap_or_default()),
            self_test_width,
            self_test_height,
        }
    }
}

impl qobject::Studio {
    /// Bericht für die Fehlersuche.
    pub fn diagnosis(&self) -> QString {
        QString::from(&report::diagnosis(&Env::from_system(), &Session::from_system()))
    }

    /// Eine Zeile auf die Standardausgabe schreiben. Der Selbsttest meldet sich so, weil Qt eigene
    /// Meldungen ohne Terminal ins Systemprotokoll statt in die Ausgabe schreibt.
    pub fn report(&self, message: &QString) {
        println!("{message}");
    }

    /// Geänderte Vorgaben so lassen.
    pub fn keep_changes(mut self: Pin<&mut Self>) {
        let env = Env::from_system();
        let _ = mikos_cockpit_core::changes::acknowledge(&env);
        self.as_mut().set_changes_json(QString::from(&mikos_cockpit_core::changes::pending_json(&env)));
    }

    /// Die Firewall-Einstellungen öffnen.
    pub fn open_firewall(&self) -> bool {
        for (program, args) in [("kcmshell6", ["kcm_firewall"]), ("systemsettings", ["kcm_firewall"])] {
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

    /// Die Meldung eines abgestürzten Hintergrundvorgangs (siehe `crate::crash`), einmal.
    pub fn crash(&self) -> QString {
        QString::from(&crate::crash::take().unwrap_or_default())
    }

    /// Namen der eingerichteten Drucker (`lpstat -v`), je Zeile einer.
    pub fn printer_names(&self) -> QString {
        QString::from(&mikos_cockpit_core::printers::queue_names(&mut mikos_cockpit_core::run::SystemRunner).join("\n"))
    }

    /// Voller Name aus /etc/passwd (erstes Feld der Beschreibung), sonst der Anmeldename.
    pub fn user_name(&self) -> QString {
        let login = std::env::var("USER").or_else(|_| std::env::var("LOGNAME")).unwrap_or_default();
        let full = std::fs::read_to_string("/etc/passwd").ok().and_then(|text| {
            text.lines().find_map(|line| {
                let mut fields = line.split(':');
                (fields.next() == Some(login.as_str())).then(|| fields.nth(3).unwrap_or("").split(',').next().unwrap_or("").trim().to_string())
            })
        });
        QString::from(&full.filter(|name| !name.is_empty()).unwrap_or(login))
    }

    /// Fenstergröße merken. Scheitert das, startet das Fenster beim nächsten Mal in der Grundgröße.
    pub fn save_window(&self, width: i32, height: i32, maximized: bool) {
        let _ = window::save(&Env::from_system(), width, height, maximized);
    }

    /// Den Stand des Systems neu einlesen und die Eigenschaften aktualisieren.
    pub fn refresh(mut self: Pin<&mut Self>) {
        let env = Env::from_system();
        let overview = Overview::read(&env);
        self.as_mut().set_mikos(overview.mikos);
        self.as_mut().set_system_name(QString::from(&overview.system_name));
        self.as_mut().set_defaults_version(QString::from(&overview.defaults_version));
        self.as_mut().set_rows_json(QString::from(&overview.rows_json_named(&env)));
        let changes = mikos_cockpit_core::changes::pending_json(&env);
        if self.changes_json().to_string() != changes {
            self.as_mut().set_changes_json(QString::from(&changes));
        }
        self.as_mut().set_desk_json(QString::from(&Desk::read(&env, &overview).to_json()));
        self.as_mut().set_sketches_json(QString::from(&sketch::json(&sketch::for_rows(&env, &overview.rows))));
        self.as_mut().set_deviations(overview.deviations() as i32);
        self.as_mut().set_all_match(overview.all_match());
        self.as_mut().set_summary(QString::from(&overview.summary()));
    }
}
