//! MikOS Cockpit: Startpunkt.
//!
//! `mikos-cockpit`             öffnet die Oberfläche
//! `mikos-cockpit --print`     gibt die Übersicht als Text aus (ohne Oberfläche)
//! `mikos-cockpit --system`    gibt den Stand des Systems aus (Kernel, Treiber, Aufräumen, Updates)
//! `mikos-cockpit --hardware-fehlt`  nennt die Hardware-Regeln, bei denen etwas fehlt (für mikos-apply)
//! `mikos-cockpit --drucker`   gibt den Stand der Drucker aus (Druckdienst, eingerichtet, gefunden)
//! `mikos-cockpit --software [SUCHE]`  Apps: Zahlen und Empfehlungen oder die Treffer einer Suche
//! `mikos-cockpit --vela`      gibt aus, ob Vela installiert ist und ob der Rechner es tragen kann
//! `mikos-cockpit DATEI`       sieht eine Flatpak-Datei an (.flatpak, .flatpakref) und fragt, ob sie installiert werden soll;
//!                             bei .exe, .msi, .deb und .rpm nennt es die App, die man unter MikOS nimmt
//! `mikos-cockpit --selftest`  öffnet jede Seite einmal und beendet sich; Fehler beim Laden der
//!                              Oberfläche ergeben einen Rückgabewert ungleich 0 (für den Paketbau)

mod appimages;
mod hinweis;
mod backend;
mod crash;
mod devices;
mod dock;
mod finds;
mod imaging;
mod installer;
mod instance;
mod open;
mod layouts;
mod moving;
mod printers;
mod profiles;
mod software;
mod system;
mod vela;
mod themes;
mod wallpapers;

use cxx_qt_lib::{QCoreApplication, QGuiApplication, QQmlApplicationEngine, QQuickStyle, QString, QUrl};
use cxx_qt_lib_extras::QApplication;
use mikos_cockpit_core::report::{self, Session};
use mikos_cockpit_core::{Desk, Env, Overview, APP_ID, VERSION};

const MAIN_QML: &str = "qrc:/qt/qml/io/github/erebus04/mikoscockpit/qml/Main.qml";
const HINWEIS_QML: &str = "qrc:/qt/qml/io/github/erebus04/mikoscockpit/qml/Hinweis.qml";

const HELP: &str = "MikOS Cockpit – Aussehen, Software und System von MikOS verwalten

Aufruf: mikos-cockpit [Option | DATEI]

  (ohne Option)   Oberfläche öffnen
  DATEI           eine Umzugsdatei (MikOS-Umzug-….tar.gz) ansehen; oder eine Flatpak-Datei (.flatpak, .flatpakref) ansehen und auf Wunsch installieren;
                  bei .exe, .msi, .deb und .rpm: welche App man unter MikOS stattdessen nimmt
  --uebersicht    Übersicht als Text ausgeben (früher --print; geht weiter)
  --bericht       Bericht für die Fehlersuche ausgeben (Fassung, Sitzung, erkannte Leisten, Übersicht;
                  früher --report; geht weiter)
  --system        Kernel, Hardware und Treiber, Aufräumen, Stand der Updates ausgeben (nur lesend)
  --zustand       Platten, Dateisystem, Platz, gescheiterte Dienste, Sicherung, Ruhezustand ausgeben (nur lesend)
  --hardware-fehlt
                  die Kennungen der Hardware-Regeln ausgeben, bei denen etwas fehlt (eine Zeile;
                  leer, wenn nichts fehlt) – für „system-aendern hardware-einrichten“
  --drucker       Druckdienst, eingerichtete und gefundene Drucker ausgeben (nur lesend, sucht
                  ein paar Sekunden im Netz)
  --software [SUCHE]
                  Apps von Arch Linux, MikOS und Flathub: Zahlen und Empfehlungen, oder die
                  Treffer einer Suche (nur lesend)
  --flatpak-datei DATEI
                  eine Flatpak-Datei ansehen, ohne sie zu installieren: Name, Fassung, Rechte
                  außerhalb der Sandbox, woher Updates kommen
  --seite SEITE[/TEIL]
                  die Oberfläche gleich bei einer Seite öffnen, etwa system/updates oder
                  software/appimages
  --darstellung hell|dunkel|farbton=KENNUNG|icons=KENNUNG
                  die helle oder dunkle Darstellung von MikOS einstellen – derselbe Schalter wie
                  auf der Seite Aussehen › Theme (Farbschema, Plasma-Stil, Icons, GTK; braucht
                  eine laufende Plasma-Sitzung, keine Verwalterrechte); icons= wählt die Icons
                  (mikos, nordlicht, alpengluehen, kontur)
  --wallpaper NAME
                  ein Wallpaper von MikOS (etwa MikOS-Nordlicht) für Desktop und Sperrbildschirm setzen
                  (braucht eine laufende Plasma-Sitzung)
  --geraete       Geräte-Check: Netz, Ton, Kamera, Bildschirme und USB-Geräte mit ihren Abmeldungen (nur lesend)
  --umzug-sichern DATEI
                  Apps, Aussehen und Drucker in eine Umzugsdatei sichern (ohne Passwörter und Dokumente)
  --umzug DATEI   eine Umzugsdatei ansehen und mit diesem Rechner vergleichen (nur lesend)
  --zonen ANSCHLUSS VORLAGE
                  Zonen für Fenster auf einem Bildschirm einrichten (mitte, drittel, haelften, seite, vier),
                  etwa: --zonen DP-5 mitte
  --firmware      nach Firmware-Updates suchen (fwupd; braucht das Netz, ändert nichts)
  --hinweis       Update-Hinweis: läuft ohne Fenster und zeigt ein Icon in der Taskleiste, wenn
                  Updates anstehen (startet mit der Anmeldung von selbst)
  --hinweis-stand einmal nach Updates suchen und den Stand ausgeben (Netz)
  --appimages [prüfen]
                  die aufgenommenen AppImages mit Quelle und Stand; mit „prüfen“ vorher bei den
                  Quellen nach neuen Fassungen fragen (Netz)
  --appimage DATEI
                  ein AppImage ansehen, ohne es zu starten: Name, Fassung, eingebettete Quelle
  --appimage-aufnehmen DATEI
                  ein AppImage nach ~/Applications kopieren und ins Startmenü aufnehmen
  --appimage-entfernen KENNUNG
                  eine aufgenommene App wieder entfernen
  --appimage-projekt QUELLE
                  eine Quelle nachschlagen: neuestes Release und die AppImage-Dateien (Netz).
                  QUELLE: Adresse eines Projekts bei GitHub, GitLab oder Codeberg (eigene Server:
                  gitlab:host/gruppe/projekt, gitea:host/besitzer/projekt) oder die feste
                  https-Adresse einer .AppImage- bzw. .AppImage.zsync-Datei
  --appimage-holen QUELLE [DATEI]
                  das AppImage aus der Quelle laden, prüfen und aufnehmen (DATEI nur, wenn das
                  Release mehrere enthält)
  --vela          Vela: installiert?, Voraussetzungen (Prozessor, Grafik, Kernel), was dazukäme
  --crop BILD BxH [LAGE]
                  Bild für einen Bildschirm der Größe BxH zuschneiden (z. B. 5120x1440) und im
                  eigenen Wallpaper-Ordner ablegen, ohne es zu setzen. LAGE verschiebt den
                  Ausschnitt: -100 (oben/links) bis 100 (unten/rechts), 0 = mittig
  --zeiten        messen, wie lange das Einlesen der Seiten dauert (Millisekunden je Seite).
                  Mit MIKOS_COCKPIT_ZEITGRENZE_MS=N: Rückgabe 1, wenn eine Seite, die im
                  Vordergrund liest, länger als N ms braucht
  --version       Fassung ausgeben
  --help          diese Hilfe
  --selftest      Oberfläche laden, jede Seite einmal öffnen, beenden (Prüfung im Paketbau)
";

/// `--zeiten`: liest ein, was die Seiten beim Öffnen einlesen, und nennt die Dauer. Die ersten fünf
/// lesen im Vordergrund (das Fenster wartet darauf) – für sie gilt die Grenze aus
/// `MIKOS_COCKPIT_ZEITGRENZE_MS`. Die übrigen lesen im Hintergrund und stehen zum Vergleich dabei.
fn zeiten() -> i32 {
    use mikos_cockpit_core::run::SystemRunner;
    use mikos_cockpit_core::system::{Places, Tools};
    use mikos_cockpit_core::{accent, appearance, layout, login, own_layout, profile, sketch, software, theme, wallpaper, Defaults};
    use std::time::Instant;

    let limit: Option<u128> = std::env::var("MIKOS_COCKPIT_ZEITGRENZE_MS").ok().and_then(|v| v.parse().ok());
    let env = Env::from_system();
    let defaults = Defaults::load(&env.defaults_file);
    let d = defaults.as_ref();
    let mut rows: Vec<(&str, bool, u128, String)> = Vec::new();
    let mut take = |name: &'static str, front: bool, job: &mut dyn FnMut() -> String| {
        let t = Instant::now();
        let note = job();
        rows.push((name, front, t.elapsed().as_millis(), note));
    };
    take("Mein Desktop", true, &mut || {
        let overview = Overview::read(&env);
        let _ = Desk::read(&env, &overview).to_json();
        let _ = sketch::json(&sketch::for_rows(&env, &overview.rows));
        format!("{} Einstellungen", overview.rows.len())
    });
    take("Wallpaper", true, &mut || {
        let entries = wallpaper::catalog(&env, d, (1920, 1080));
        let _ = (wallpaper::describe_current(&env, &entries), login::state_json(d), wallpaper::catalog_json(&entries));
        format!("{} Bilder", entries.len())
    });
    take("Theme", true, &mut || {
        let entries = theme::catalog(&env, d);
        let _ = (theme::catalog_json(&entries), accent::state_json(&env, d), appearance::state_json(&env, d));
        format!("{} Themes", entries.len())
    });
    take("Profile", true, &mut || {
        let _ = profile::state_json(&env, d);
        String::new()
    });
    take("Layout", true, &mut || {
        let mut entries = layout::catalog(d);
        layout::mark_current(&mut entries, &env, d);
        let _ = (layout::catalog_json(&entries), own_layout::list_json(&own_layout::list(&env)), layout::backups(&env).len());
        format!("{} Layouts", entries.len())
    });
    let tools = Tools::find(d);
    take("System", false, &mut || {
        let _ = mikos_cockpit_core::system::read(&mut SystemRunner, &Places::system(), &tools);
        String::new()
    });
    take("Drucker", false, &mut || {
        let _ = mikos_cockpit_core::printers::read(&mut SystemRunner, &Places::system(), &tools);
        String::new()
    });
    take("Software (frisch gelesen)", false, &mut || format!("{} Apps", software::Catalog::read(&mut SystemRunner, &Places::system()).len()));
    let cache = software::cache_dir();
    let _ = software::Catalog::read_with_cache(&mut SystemRunner, &Places::system(), cache.as_deref());
    take("Software (Zwischenspeicher)", false, &mut || format!("{} Apps", software::Catalog::read_with_cache(&mut SystemRunner, &Places::system(), cache.as_deref()).len()));

    let mut code = 0;
    for (name, front, ms, note) in &rows {
        let over = *front && limit.is_some_and(|l| *ms > l);
        if over {
            code = 1;
        }
        println!(
            "{:<28} {:>6} ms  {}{}{}",
            name,
            ms,
            if *front { "Vordergrund" } else { "Hintergrund" },
            if note.is_empty() { String::new() } else { format!(", {note}") },
            if over { "  ← über der Grenze" } else { "" }
        );
    }
    code
}

/// Hält fest, dass der Update-Hinweis in dieser Sitzung läuft: ein Socket im Laufzeit-Ordner des
/// Benutzers. `None`: Es läuft schon einer. (Ein liegengebliebener Socket ohne Programm dahinter
/// wird ersetzt.)
fn only_instance() -> Option<std::os::unix::net::UnixListener> {
    use std::os::unix::net::{UnixListener, UnixStream};
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).filter(|p| p.is_absolute())?;
    let path = dir.join("mikos-cockpit-hinweis.sock");
    match UnixListener::bind(&path) {
        Ok(l) => Some(l),
        Err(_) if UnixStream::connect(&path).is_ok() => None,
        Err(_) => {
            let _ = std::fs::remove_file(&path);
            UnixListener::bind(&path).ok()
        }
    }
}

/// Die Befehle rund um AppImages (ohne Oberfläche). `None`: keiner davon war gemeint.
fn appimage_command(args: &[String]) -> Option<i32> {
    use mikos_cockpit_core::appimage::{self, Paths};
    use mikos_cockpit_core::run::SystemRunner;
    let value = |name: &str| args.iter().position(|a| a == name).map(|p| args.get(p + 1).cloned().unwrap_or_default());
    let paths = Paths::from_env(&Env::from_system());
    let done = |r: Result<String, String>| match r {
        Ok(text) => {
            println!("{text}");
            Some(0)
        }
        Err(text) => {
            eprintln!("{text}");
            Some(1)
        }
    };
    if let Some(mode) = value("--appimages") {
        let state = if mode == "prüfen" { appimage::check(&mut SystemRunner, &paths, true) } else { appimage::read_state(&paths) };
        print!("{}", appimage::text(&appimage::rows(&paths, &state)));
        return Some(0);
    }
    if let Some(file) = value("--umzug-sichern") {
        return done(if file.is_empty() { Err("Aufruf: mikos-cockpit --umzug-sichern DATEI".into()) } else { moving::save_to(std::path::Path::new(&file)).map(|(_, text)| text) });
    }
    if let Some(port) = value("--zonen") {
        let zones = args.iter().position(|a| a == "--zonen").and_then(|p| args.get(p + 2)).cloned().unwrap_or_default();
        let (ok, text) = mikos_cockpit_core::dock::apply_zones(&mut SystemRunner, &Env::from_system(), &port, &zones);
        return done(if ok { Ok(text) } else { Err(text) });
    }
    if let Some(file) = value("--umzug") {
        return done(moving::look_at(std::path::Path::new(&file)).map(|o| o.text().trim_end().to_string()));
    }
    if let Some(file) = value("--appimage") {
        return done(appimage::inspect(&mut SystemRunner, &paths, std::path::Path::new(&file)).map(|s| {
            format!(
                "Name:      {}\nKennung:   {}\nFassung:   {}\nTyp:       {}\nGelesen:   {}\nIcon:      {}\nQuelle:    {}\nEingebettet: {}",
                s.name,
                s.id,
                if s.version.is_empty() { "–" } else { &s.version },
                s.kind,
                if s.read { "aus dem AppImage (nicht gestartet)" } else { "nur der Dateiname (Inhalt nicht lesbar)" },
                if s.icon.is_empty() { "–" } else { "ja" },
                match (&s.source, s.source_note.is_empty()) {
                    (Some(src), _) => format!("{}{}", src.label(), if src.channel.is_empty() { String::new() } else { format!(" (Release {})", src.channel) }),
                    (None, false) => s.source_note.clone(),
                    (None, true) => "keine".to_string(),
                },
                if s.update_info.is_empty() { "–" } else { &s.update_info },
            )
        }));
    }
    if let Some(file) = value("--appimage-aufnehmen") {
        return done(appimage::add_file(&mut SystemRunner, &paths, std::path::Path::new(&file)).map(|e| format!("{} [{}] aufgenommen: {}", e.name, e.id, e.path)));
    }
    if let Some(id) = value("--appimage-entfernen") {
        return done(appimage::remove(&paths, &id));
    }
    if let Some(pos) = args.iter().position(|a| a == "--appimage-holen") {
        let project = args.get(pos + 1).cloned().unwrap_or_default();
        let wanted = args.get(pos + 2).cloned().unwrap_or_default();
        return done(appimage::lookup(&mut SystemRunner, &project).and_then(|f| {
            let asset = if wanted.is_empty() { f.chosen.clone() } else { wanted.clone() };
            if asset.is_empty() {
                return Err(format!("Das Release {} enthält mehrere AppImage-Dateien – bitte eine nennen: {}", f.tag, f.assets.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", ")));
            }
            let (e, checked) = appimage::install(&mut SystemRunner, &paths, &f.source, &asset)?;
            Ok(format!("{} [{}] {} aufgenommen: {}\n{checked}", e.name, e.id, e.release_tag, e.path))
        }));
    }
    if let Some(project) = value("--appimage-projekt") {
        return done(appimage::lookup(&mut SystemRunner, &project).map(|f| {
            let files: Vec<String> = f.assets.iter().map(|a| format!("  {} ({}{})", a.name, if a.size > 0 { format!("{} MiB", a.size / 1_048_576) } else { "Größe unbekannt".to_string() }, match a.digest.len() { 64 => ", mit SHA-256", 40 => ", mit SHA-1", _ => ", ohne Prüfsumme" })).collect();
            format!("{} – {} {}\n{}", f.source.label(), if f.source.is_project() { "Release" } else { "Stand" }, f.tag, files.join("\n"))
        }));
    }
    None
}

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
            eprintln!("mikos-cockpit: LAGE muss eine Zahl von -100 bis 100 sein.");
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
            eprintln!("mikos-cockpit: {e}");
            1
        }
    }
}

/// `--darstellung hell|dunkel|farbton=KENNUNG|icons=KENNUNG`: der Schalter Hell/Dunkel und die Auswahl
/// „Farbton“ und „Icons“ der Seite Aussehen › Theme, ohne Oberfläche. Dieselben Funktionen des Kerns wie die
/// Knöpfe (`appearance::apply`, `appearance::apply_variant`, `appearance::apply_icon_style`), also auch
/// dieselben Prüfungen (sind alle Teile installiert? gehört das Farbschema zu den dunklen von MikOS?) und
/// dieselbe Meldung.
fn darstellung(wahl: Option<&String>) -> i32 {
    use mikos_cockpit_core::run::SystemRunner;
    use mikos_cockpit_core::{appearance, Defaults};
    enum Wahl<'a> {
        Hell,
        Dunkel,
        Farbton(&'a str),
        Icons(&'a str),
    }
    let wahl = match wahl.map(String::as_str) {
        Some("hell") => Wahl::Hell,
        Some("dunkel") => Wahl::Dunkel,
        Some(other) if other.strip_prefix("farbton=").is_some_and(|k| !k.is_empty()) => Wahl::Farbton(&other["farbton=".len()..]),
        Some(other) if other.strip_prefix("icons=").is_some_and(|k| !k.is_empty()) => Wahl::Icons(&other["icons=".len()..]),
        _ => {
            eprintln!("Aufruf: mikos-cockpit --darstellung hell|dunkel|farbton=KENNUNG|icons=KENNUNG \
                       (etwa farbton=MikOSMitternacht oder icons=nordlicht; Icons: mikos, nordlicht, alpengluehen, kontur)");
            return 2;
        }
    };
    let env = Env::from_system();
    let defaults = Defaults::load(&env.defaults_file);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (ok, text) = match wahl {
        Wahl::Hell => appearance::apply(&mut SystemRunner, &env, defaults.as_ref(), true, now),
        Wahl::Dunkel => appearance::apply(&mut SystemRunner, &env, defaults.as_ref(), false, now),
        Wahl::Farbton(scheme) => appearance::apply_variant(&mut SystemRunner, &env, defaults.as_ref(), scheme, now),
        Wahl::Icons(id) => appearance::apply_icon_style(&mut SystemRunner, &env, defaults.as_ref(), id, now),
    };
    if ok {
        println!("{text}");
        0
    } else {
        eprintln!("mikos-cockpit: {text}");
        1
    }
}

/// `--wallpaper NAME`: ein Wallpaper von MikOS (Ordner unter /usr/share/wallpapers, etwa `MikOS-Nordlicht`) für den
/// Desktop und den Sperrbildschirm – wie die Knöpfe der Seite Aussehen › Wallpaper (`wallpaper::apply`). Für das
/// beim Installieren gewählte Wallpaper (mikos-look beim ersten Anmelden, seit 0.44).
fn set_wallpaper(name: Option<&String>) -> i32 {
    use mikos_cockpit_core::run::SystemRunner;
    use mikos_cockpit_core::wallpaper::{self, Kind};
    let Some(name) = name.filter(|n| n.starts_with("MikOS") && n.len() <= 48 && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')) else {
        eprintln!("Aufruf: mikos-cockpit --wallpaper NAME (ein Wallpaper von MikOS, etwa MikOS-Nordlicht)");
        return 2;
    };
    let folder = format!("/usr/share/wallpapers/{name}");
    if !std::path::Path::new(&folder).join("metadata.json").is_file() && !std::path::Path::new(&folder).join("contents").is_dir() {
        eprintln!("mikos-cockpit: Das Wallpaper {name} ist nicht installiert.");
        return 1;
    }
    let steps = wallpaper::apply(&mut SystemRunner, &folder, Kind::Package, true, true, None);
    let mut ok = true;
    for step in &steps {
        if step.ok {
            println!("{}: {name}", step.label);
        } else {
            ok = false;
            eprintln!("mikos-cockpit: {}: {}", step.label, step.detail);
        }
    }
    if ok { 0 } else { 1 }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| args.iter().any(|a| a == name);
    if has("--help") || has("-h") {
        print!("{HELP}");
        return;
    }
    if has("--version") {
        println!("mikos-cockpit {VERSION}");
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--darstellung") {
        std::process::exit(darstellung(args.get(pos + 1)));
    }
    if let Some(pos) = args.iter().position(|a| a == "--wallpaper") {
        std::process::exit(set_wallpaper(args.get(pos + 1)));
    }
    if has("--uebersicht") || has("--print") {
        let env = Env::from_system();
        let overview = Overview::read(&env);
        print!("{}\n{}", overview.to_text(), Desk::read(&env, &overview).to_text());
        return;
    }

    if has("--system") {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let defaults = mikos_cockpit_core::defaults::Defaults::load(&Env::from_system().defaults_file);
        let tools = mikos_cockpit_core::system::Tools::find(defaults.as_ref());
        let state = mikos_cockpit_core::system::read(&mut mikos_cockpit_core::run::SystemRunner, &mikos_cockpit_core::system::Places::system(), &tools);
        println!("{}", state.text(now));
        return;
    }

    if has("--zustand") {
        use mikos_cockpit_core::system::Places;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let places = Places::system();
        let health = mikos_cockpit_core::health::read(&mut mikos_cockpit_core::run::SystemRunner, &places, &mikos_cockpit_core::system::esp_path(&places), &Env::from_system().config_home, now);
        println!("{}", health.text());
        let sleep = mikos_cockpit_core::hibernate::state(&places);
        println!(
            "Ruhezustand:     {}",
            match sleep.state.as_str() {
                "an" => "eingerichtet".to_string(),
                "aus" => format!("nicht eingerichtet (ließe sich einrichten, Auslagerungsdatei {} GiB)", sleep.ram_gib),
                _ => sleep.note.clone(),
            }
        );
        // Rückgabewert: 0 in Ordnung, 1 Hinweise, 2 Handeln nötig
        std::process::exit(match health.level.as_str() {
            "bad" => 2,
            "warn" => 1,
            _ => 0,
        });
    }

    if let Some(pos) = args.iter().position(|a| a == "--flatpak-datei") {
        let Some(path) = args.get(pos + 1).and_then(|p| std::path::absolute(p).ok()) else {
            eprintln!("Aufruf: mikos-cockpit --flatpak-datei DATEI");
            std::process::exit(2);
        };
        match mikos_cockpit_core::flatpak_file::inspect(&mut mikos_cockpit_core::run::SystemRunner, &path, None) {
            Ok(found) => println!("{}", found.text()),
            Err(e) => {
                eprintln!("mikos-cockpit: {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    if has("--firmware") {
        let found = mikos_cockpit_core::firmware::check(&mut mikos_cockpit_core::run::SystemRunner, &mikos_cockpit_core::system::Places::system());
        println!("{}", mikos_cockpit_core::firmware::text(&found));
        std::process::exit(if found.is_ok() { 0 } else { 1 });
    }

    if has("--hardware-fehlt") {
        let defaults = mikos_cockpit_core::defaults::Defaults::load(&Env::from_system().defaults_file);
        let tools = mikos_cockpit_core::system::Tools::find(defaults.as_ref());
        let state = mikos_cockpit_core::system::read(&mut mikos_cockpit_core::run::SystemRunner, &mikos_cockpit_core::system::Places::system(), &tools);
        if !state.hardware.rules {
            eprintln!("mikos-cockpit: Die Hardware-Regeln fehlen (hardware-regeln neben den Werkzeugen).");
            std::process::exit(2);
        }
        println!("{}", state.hardware.missing().join(" "));
        return;
    }

    if has("--geraete") {
        let found = mikos_cockpit_core::devices::read_all(&mut mikos_cockpit_core::run::SystemRunner, &mikos_cockpit_core::system::Places::system());
        print!("{}", found.text());
        return;
    }

    if has("--drucker") {
        let defaults = mikos_cockpit_core::defaults::Defaults::load(&Env::from_system().defaults_file);
        let tools = mikos_cockpit_core::system::Tools::find(defaults.as_ref());
        let state = mikos_cockpit_core::printers::read(&mut mikos_cockpit_core::run::SystemRunner, &mikos_cockpit_core::system::Places::system(), &tools);
        println!("{}", state.text());
        return;
    }

    if has("--vela") {
        let defaults = mikos_cockpit_core::defaults::Defaults::load(&Env::from_system().defaults_file);
        let tools = mikos_cockpit_core::system::Tools::find(defaults.as_ref());
        let session = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        let state = mikos_cockpit_core::vela::read(&mut mikos_cockpit_core::run::SystemRunner, &mikos_cockpit_core::system::Places::system(), &tools, &session);
        println!("{}", state.text());
        return;
    }

    if let Some(code) = appimage_command(&args) {
        std::process::exit(code);
    }

    if let Some(pos) = args.iter().position(|a| a == "--software") {
        let catalog = mikos_cockpit_core::software::Catalog::read_with_cache(&mut mikos_cockpit_core::run::SystemRunner, &mikos_cockpit_core::system::Places::system(), mikos_cockpit_core::software::cache_dir().as_deref());
        println!("{}", catalog.text(args.get(pos + 1).map(String::as_str).unwrap_or("")));
        return;
    }

    if has("--zeiten") {
        std::process::exit(zeiten());
    }

    if has("--hinweis-stand") {
        use mikos_cockpit_core::{appimage::Paths, notice, run::SystemRunner};
        let found = notice::count(&mut SystemRunner, &Paths::from_env(&Env::from_system()));
        println!("{}", found.summary());
        println!("System: {}, Flatpak: {}, AppImages: {}", found.system, found.flatpak, found.appimages);
        std::process::exit(if found.problem.is_empty() { 0 } else { 1 });
    }
    // Der Hinweis läuft höchstens einmal je Sitzung.
    let hinweis = has("--hinweis");
    let _einmal = if hinweis && !has("--selftest") {
        match only_instance() {
            Some(lock) => Some(lock),
            None => return,
        }
    } else {
        None
    };

    if has("--bericht") || has("--report") {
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
        // „--selftest DATEI“: mit dieser Flatpak-Datei auch das Ansehen und Installieren durchspielen
        instance::remember_file(&args[1..]);
    }

    // Nur ein Fenster je Sitzung (seit 0.42): Ist schon eines offen, bekommt es die gewünschte Seite, und dieser Start
    // endet. Nicht für den Update-Hinweis (eigenes Programm in der Taskleiste) und nicht im Selbsttest.
    if !hinweis && !has("--selftest") {
        let page = args.iter().position(|a| a == "--seite").and_then(|p| args.get(p + 1)).cloned().or_else(|| instance::file_request(&args)).unwrap_or_default();
        if instance::forward_or_claim(&page) {
            println!("MikOS Cockpit ist schon geöffnet – das Fenster kommt nach vorn.");
            return;
        }
    }

    crash::install();

    // Ordner des Benutzers auf den neuen Namen der App umziehen (einmalig, mit Verweis am alten Ort)
    for line in mikos_cockpit_core::env::Env::from_system().migrate_app_dirs() {
        mikos_cockpit_core::run::trace(&format!("Umzug: {line}"));
    }
    let mut app = QApplication::new();
    if let Some(app) = app.as_mut() {
        app.set_application_name(&QString::from("mikos-cockpit"));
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
                    "mikos-cockpit: Die Oberfläche ließ sich nicht laden ({url}). \
                     Sind die Pakete kirigami und qqc2-desktop-style installiert?"
                );
                std::process::exit(1);
            })
            .release();
    }
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from(if hinweis { HINWEIS_QML } else { MAIN_QML }));
    }

    let code = app.as_mut().map(|app| app.exec()).unwrap_or(1);
    // Erst die Oberfläche abbauen, dann die Anwendung, dann beenden. `process::exit` räumt lokale
    // Werte nicht ab: Ohne diese Reihenfolge liefen die Abschlussroutinen von Qt, während die
    // Oberfläche noch bestand, und das Programm stürzte beim Beenden gelegentlich ab (Rückgabe 139).
    drop(engine);
    drop(app);
    std::process::exit(code);
}
