//! MikOS Cockpit: Startpunkt.
//!
//! `desktop-studio`             öffnet die Oberfläche
//! `mikos-cockpit --print`     gibt die Übersicht als Text aus (ohne Oberfläche)
//! `mikos-cockpit --system`    gibt den Stand des Systems aus (Kernel, Treiber, Aufräumen, Updates)
//! `mikos-cockpit --hardware-fehlt`  nennt die Hardware-Regeln, bei denen etwas fehlt (für mikos-apply)
//! `mikos-cockpit --drucker`   gibt den Stand der Drucker aus (Druckdienst, eingerichtet, gefunden)
//! `mikos-cockpit --software [SUCHE]`  Apps: Zahlen und Empfehlungen oder die Treffer einer Suche
//! `mikos-cockpit --vela`      gibt aus, ob Vela installiert ist und ob der Rechner es tragen kann
//! `mikos-cockpit --selftest`  öffnet jede Seite einmal und beendet sich; Fehler beim Laden der
//!                              Oberfläche ergeben einen Rückgabewert ungleich 0 (für den Paketbau)

mod backend;
mod crash;
mod imaging;
mod layouts;
mod printers;
mod profiles;
mod software;
mod system;
mod vela;
mod themes;
mod wallpapers;

use cxx_qt_lib::{QCoreApplication, QGuiApplication, QQmlApplicationEngine, QQuickStyle, QString, QUrl};
use cxx_qt_lib_extras::QApplication;
use desktop_studio_core::report::{self, Session};
use desktop_studio_core::{Desk, Env, Overview, APP_ID, VERSION};

const MAIN_QML: &str = "qrc:/qt/qml/io/github/erebus04/desktopstudio/qml/Main.qml";

const HELP: &str = "MikOS Cockpit – Aussehen, Software und System von MikOS verwalten

Aufruf: mikos-cockpit [Option]

  (ohne Option)   Oberfläche öffnen
  --print         Übersicht als Text ausgeben
  --report        Bericht für die Fehlersuche ausgeben (Fassung, Sitzung, erkannte Leisten, Übersicht)
  --system        Kernel, Hardware und Treiber, Aufräumen, Stand der Aktualisierungen ausgeben (nur lesend)
  --hardware-fehlt
                  die Kennungen der Hardware-Regeln ausgeben, bei denen etwas fehlt (eine Zeile;
                  leer, wenn nichts fehlt) – für „system-aendern hardware-einrichten“
  --drucker       Druckdienst, eingerichtete und gefundene Drucker ausgeben (nur lesend, sucht
                  ein paar Sekunden im Netz)
  --software [SUCHE]
                  Apps von Arch Linux, MikOS und Flathub: Zahlen und Empfehlungen, oder die
                  Treffer einer Suche (nur lesend)
  --vela          Vela: installiert?, Voraussetzungen (Prozessor, Grafik, Kernel), was dazukäme
  --crop BILD BxH [LAGE]
                  Bild für einen Bildschirm der Größe BxH zuschneiden (z. B. 5120x1440) und im
                  eigenen Wallpaper-Ordner ablegen, ohne es zu setzen. LAGE verschiebt den
                  Ausschnitt: -100 (oben/links) bis 100 (unten/rechts), 0 = mittig
  --version       Fassung ausgeben
  --help          diese Hilfe
  --selftest      Oberfläche laden, jede Seite einmal öffnen, beenden (Prüfung im Paketbau)
";

/// `--crop BILD BxH [LAGE]`: zuschneiden ohne Oberfläche. Gibt den Pfad des Ergebnisses aus.
fn crop(args: &[String]) -> i32 {
    let parse_size = |s: &str| -> Option<(u32, u32)> {
        let (w, h) = s.split_once('x')?;
        Some((w.parse().ok().filter(|&v| v > 0)?, h.parse().ok().filter(|&v| v > 0)?))
    };
    let (Some(image), Some(target)) = (args.first(), args.get(1).and_then(|s| parse_size(s))) else {
        eprintln!("Aufruf: mikos-cockpit --crop BILD BxH [LAGE]   (Beispiel: --crop foto.jpg 5120x1440 -20)");
        return 2;
    };
    let offset = match args.get(2).map(|s| s.parse::<f64>()) {
        None => 0.0,
        Some(Ok(v)) if (-100.0..=100.0).contains(&v) => v / 100.0,
        Some(_) => {
            eprintln!("desktop-studio: LAGE muss eine Zahl von -100 bis 100 sein.");
            return 2;
        }
    };
    // Qt braucht ein Anwendungsobjekt, um seine Bildformate zu finden; ein Bildschirm ist nicht nötig.
    let _app = QCoreApplication::new();
    match imaging::render_wallpaper(&Env::from_system(), std::path::Path::new(image), target, offset) {
        Ok(out) => {
            println!("{}", out.display());
            0
        }
        Err(e) => {
            eprintln!("desktop-studio: {e}");
            1
        }
    }
}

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
        let env = Env::from_system();
        let overview = Overview::read(&env);
        print!("{}\n{}", overview.to_text(), Desk::read(&env, &overview).to_text());
        return;
    }

    if has("--system") {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let defaults = desktop_studio_core::defaults::Defaults::load(&Env::from_system().defaults_file);
        let tools = desktop_studio_core::system::Tools::find(defaults.as_ref());
        let state = desktop_studio_core::system::read(&mut desktop_studio_core::run::SystemRunner, &desktop_studio_core::system::Places::system(), &tools);
        println!("{}", state.text(now));
        return;
    }

    if has("--hardware-fehlt") {
        let defaults = desktop_studio_core::defaults::Defaults::load(&Env::from_system().defaults_file);
        let tools = desktop_studio_core::system::Tools::find(defaults.as_ref());
        let state = desktop_studio_core::system::read(&mut desktop_studio_core::run::SystemRunner, &desktop_studio_core::system::Places::system(), &tools);
        if !state.hardware.rules {
            eprintln!("desktop-studio: Die Hardware-Regeln fehlen (hardware-regeln neben den Werkzeugen).");
            std::process::exit(2);
        }
        println!("{}", state.hardware.missing().join(" "));
        return;
    }

    if has("--drucker") {
        let defaults = desktop_studio_core::defaults::Defaults::load(&Env::from_system().defaults_file);
        let tools = desktop_studio_core::system::Tools::find(defaults.as_ref());
        let state = desktop_studio_core::printers::read(&mut desktop_studio_core::run::SystemRunner, &desktop_studio_core::system::Places::system(), &tools);
        println!("{}", state.text());
        return;
    }

    if has("--vela") {
        let defaults = desktop_studio_core::defaults::Defaults::load(&Env::from_system().defaults_file);
        let tools = desktop_studio_core::system::Tools::find(defaults.as_ref());
        let session = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        let state = desktop_studio_core::vela::read(&mut desktop_studio_core::run::SystemRunner, &desktop_studio_core::system::Places::system(), &tools, &session);
        println!("{}", state.text());
        return;
    }

    if let Some(pos) = args.iter().position(|a| a == "--software") {
        let catalog = desktop_studio_core::software::Catalog::read(&mut desktop_studio_core::run::SystemRunner, &desktop_studio_core::system::Places::system());
        println!("{}", catalog.text(args.get(pos + 1).map(String::as_str).unwrap_or("")));
        return;
    }

    if has("--report") {
        print!("{}", report::diagnosis(&Env::from_system(), &Session::from_system()));
        return;
    }

    if let Some(pos) = args.iter().position(|a| a == "--crop") {
        std::process::exit(crop(&args[pos + 1..]));
    }
    if has("--selftest") {
        // Ohne Terminal schreibt Qt seine Meldungen ins Systemprotokoll. Im Selbsttest sollen
        // Warnungen aus QML in der Ausgabe stehen, damit der Paketbau sie sieht.
        std::env::set_var("QT_ASSUME_STDERR_HAS_CONSOLE", "1");
    }

    crash::install();

    // Ordner des Benutzers auf den neuen Namen der App umziehen (einmalig, mit Verweis am alten Ort)

    for line in desktop_studio_core::env::Env::from_system().migrate_app_dirs() {

        desktop_studio_core::run::trace(&format!("Umzug: {line}"));

    }
    let mut app = QApplication::new();
    if let Some(app) = app.as_mut() {
        app.set_application_name(&QString::from("desktop-studio"));
    }
    if let Some(app) = app.as_mut() {
        app.set_application_display_name(&QString::from("MikOS Cockpit"));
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
    // Erst die Oberfläche abbauen, dann die Anwendung, dann beenden. `process::exit` räumt lokale
    // Werte nicht ab: Ohne diese Reihenfolge liefen die Abschlussroutinen von Qt, während die
    // Oberfläche noch bestand, und das Programm stürzte beim Beenden gelegentlich ab (Rückgabe 139).
    drop(engine);
    drop(app);
    std::process::exit(code);
}
