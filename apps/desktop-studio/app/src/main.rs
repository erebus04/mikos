//! Desktop Studio: Startpunkt.
//!
//! `desktop-studio`             öffnet die Oberfläche
//! `desktop-studio --print`     gibt die Übersicht als Text aus (ohne Oberfläche)
//! `desktop-studio --selftest`  öffnet jede Seite einmal und beendet sich; Fehler beim Laden der
//!                              Oberfläche ergeben einen Rückgabewert ungleich 0 (für den Paketbau)

mod backend;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QQuickStyle, QString, QUrl};
use cxx_qt_lib_extras::QApplication;
use desktop_studio_core::{Env, Overview, APP_ID, VERSION};

const MAIN_QML: &str = "qrc:/qt/qml/io/github/erebus04/desktopstudio/qml/Main.qml";

const HELP: &str = "Desktop Studio – Aussehen des Plasma-Desktops verwalten

Aufruf: desktop-studio [Option]

  (ohne Option)   Oberfläche öffnen
  --print         Übersicht als Text ausgeben
  --version       Fassung ausgeben
  --help          diese Hilfe
  --selftest      Oberfläche laden, jede Seite einmal öffnen, beenden (Prüfung im Paketbau)
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| args.iter().any(|a| a == name);
    if has("--help") || has("-h") {
        print!("{HELP}");
        return;
    }
    if has("--version") {
        println!("desktop-studio {VERSION}");
        return;
    }
    if has("--print") {
        print!("{}", Overview::read(&Env::from_system()).to_text());
        return;
    }

    if has("--selftest") {
        // Ohne Terminal schreibt Qt seine Meldungen ins Systemprotokoll. Im Selbsttest sollen
        // Warnungen aus QML in der Ausgabe stehen, damit der Paketbau sie sieht.
        std::env::set_var("QT_ASSUME_STDERR_HAS_CONSOLE", "1");
    }

    let mut app = QApplication::new();
    if let Some(app) = app.as_mut() {
        app.set_application_name(&QString::from("desktop-studio"));
    }
    if let Some(app) = app.as_mut() {
        app.set_application_display_name(&QString::from("Desktop Studio"));
    }
    if let Some(app) = app.as_mut() {
        app.set_application_version(&QString::from(VERSION));
    }
    // Über diese Kennung findet Plasma Symbol und Namen des Fensters (Desktop-Datei).
    QGuiApplication::set_desktop_file_name(&QString::from(APP_ID));
    // Der Plasma-Stil: sieht aus wie die übrigen KDE-Programme und folgt dem Farbschema.
    if std::env::var_os("QT_QUICK_CONTROLS_STYLE").is_none() {
        QQuickStyle::set_style(&QString::from("org.kde.desktop"));
    }

    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine
            .on_object_creation_failed(|_, url| {
                eprintln!(
                    "desktop-studio: Die Oberfläche ließ sich nicht laden ({url}). \
                     Sind die Pakete kirigami und qqc2-desktop-style installiert?"
                );
                std::process::exit(1);
            })
            .release();
    }
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from(MAIN_QML));
    }

    let code = app.as_mut().map(|app| app.exec()).unwrap_or(1);
    std::process::exit(code);
}
