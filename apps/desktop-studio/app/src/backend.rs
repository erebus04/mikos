//! Die Verbindung zwischen Oberfläche und Logik: ein Objekt `Studio`, das QML anlegt und dessen
//! Eigenschaften es anzeigt. Die Logik selbst steht in `desktop-studio-core`.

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
        #[qproperty(i32, deviations)]
        #[qproperty(bool, all_match, cxx_name = "allMatch")]
        #[qproperty(QString, summary)]
        #[qproperty(QString, app_version, cxx_name = "appVersion")]
        #[qproperty(bool, self_test, cxx_name = "selfTest")]
        #[qproperty(QString, self_test_apply, cxx_name = "selfTestApply")]
        #[qproperty(QString, self_test_layout, cxx_name = "selfTestLayout")]
        #[qproperty(QString, shot_dir, cxx_name = "shotDir")]
        type Studio = super::StudioRust;

        /// Den Stand des Systems neu einlesen.
        #[qinvokable]
        fn refresh(self: Pin<&mut Self>);

        /// Eine Zeile auf die Standardausgabe schreiben (Meldungen des Selbsttests).
        #[qinvokable]
        fn report(self: &Studio, message: &QString);
    }
}

use core::pin::Pin;
use cxx_qt_lib::QString;
use desktop_studio_core::{Env, Overview};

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
    /// (`DESKTOP_STUDIO_SELFTEST_APPLY=/pfad/bild.png`), sonst leer. Nur für den Paketbau gedacht,
    /// wo Attrappen der Plasma-Werkzeuge im Pfad stehen.
    self_test_apply: QString,
    /// Im Selbsttest zusätzlich dieses Layout anwenden und wieder zurücknehmen
    /// (`DESKTOP_STUDIO_SELFTEST_LAYOUT=fokus`), sonst leer. Ebenfalls nur für den Paketbau.
    self_test_layout: QString,
    /// Im Selbsttest: Ordner für Bildschirmfotos der Seiten (`DESKTOP_STUDIO_SHOTS`), sonst leer
    shot_dir: QString,
}

impl Default for StudioRust {
    fn default() -> Self {
        let overview = Overview::read(&Env::from_system());
        Self {
            mikos: overview.mikos,
            system_name: QString::from(&overview.system_name),
            defaults_version: QString::from(&overview.defaults_version),
            rows_json: QString::from(&overview.rows_json()),
            deviations: overview.deviations() as i32,
            all_match: overview.all_match(),
            summary: QString::from(&overview.summary()),
            app_version: QString::from(desktop_studio_core::VERSION),
            self_test: std::env::args().any(|a| a == "--selftest"),
            self_test_apply: QString::from(&std::env::var("DESKTOP_STUDIO_SELFTEST_APPLY").unwrap_or_default()),
            self_test_layout: QString::from(&std::env::var("DESKTOP_STUDIO_SELFTEST_LAYOUT").unwrap_or_default()),
            shot_dir: QString::from(&std::env::var("DESKTOP_STUDIO_SHOTS").unwrap_or_default()),
        }
    }
}

impl qobject::Studio {
    /// Eine Zeile auf die Standardausgabe schreiben. Der Selbsttest meldet sich so, weil Qt eigene
    /// Meldungen ohne Terminal ins Systemprotokoll statt in die Ausgabe schreibt.
    pub fn report(&self, message: &QString) {
        println!("{message}");
    }

    /// Den Stand des Systems neu einlesen und die Eigenschaften aktualisieren.
    pub fn refresh(mut self: Pin<&mut Self>) {
        let overview = Overview::read(&Env::from_system());
        self.as_mut().set_mikos(overview.mikos);
        self.as_mut().set_system_name(QString::from(&overview.system_name));
        self.as_mut().set_defaults_version(QString::from(&overview.defaults_version));
        self.as_mut().set_rows_json(QString::from(&overview.rows_json()));
        self.as_mut().set_deviations(overview.deviations() as i32);
        self.as_mut().set_all_match(overview.all_match());
        self.as_mut().set_summary(QString::from(&overview.summary()));
    }
}
