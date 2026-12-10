//! Desktop-Profile: der ganze Desktop unter einem Namen – die neun Einstellungen des Themes, die
//! Akzentfarbe, der Hintergrund von Desktop und Sperrbildschirm und die Leisten. Ein Profil
//! anzuwenden, stellt alles auf einmal um.
//!
//! Abgelegt in `~/.local/share/desktop-studio/profiles/<Name>/`: `profil.json` (Theme, Akzentfarbe,
//! Sperrbildschirm, zuletzt angewendetes Layout) und Kopien der beiden Dateien, in denen Plasma
//! Leisten, Widgets und Desktop-Hintergrund ablegt ([`layout::CONFIG_FILES`]).
//!
//! Vor jedem Wechsel wird der jetzige Stand als eigenes Profil „Stand vor dem letzten
//! Profilwechsel“ festgehalten; „Rückgängig“ wendet es an. Zusätzlich gibt es wie bei jedem
//! Wechsel eine Sicherung der Leisten (Layout-Seite) und den Stand vor dem letzten Theme-Wechsel
//! (Theme-Seite).
//!
//! Angewendet wird in dieser Reihenfolge: helle oder dunkle Darstellung von MikOS (wenn das
//! Farbschema des Profils eine davon ist; sie stellt auch GTK 4 und Flatpak um), die übrigen
//! Einstellungen des Themes, die Akzentfarbe, der Sperrbildschirm und zuletzt Leisten und
//! Desktop-Hintergrund – dazu startet die Arbeitsfläche kurz neu, aber nur, wenn sich daran etwas
//! ändert.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ini::Ini;
use crate::layout::{self, PanelSketch};
use crate::run::Runner;
use crate::{accent, appearance, overview, own_layout, store, theme, wallpaper, Defaults, Env};

/// Ordnername des Stands vor dem letzten Profilwechsel
pub const PREVIOUS_SLUG: &str = "vor-dem-letzten-wechsel";
const PREVIOUS_NAME: &str = "Stand vor dem letzten Profilwechsel";
/// Fassung der Beschreibungsdatei
pub const FORMAT: u32 = 1;
/// Die Beschreibungsdatei im Ordner eines Profils
const META: &str = "profil.json";
/// Längste zulässige Werte für den Sperrbildschirm und den Merkzettel des Layouts
const MAX_VALUE_CHARS: usize = 2000;

/// Was ein Profil festhält (ohne die Dateien der Leisten).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileFile {
    /// Fassung des Formats ([`FORMAT`])
    pub format: u32,
    /// Name, den der Benutzer vergeben hat
    pub name: String,
    /// Zeitpunkt des Sicherns in Sekunden seit 1970, 0 wenn unbekannt
    #[serde(default)]
    pub created: u64,
    /// Einstellung (Kennung wie in der Übersicht) → Wert, wie bei einem eigenen Theme
    #[serde(default)]
    pub components: BTreeMap<String, String>,
    /// eigene Akzentfarbe (`#rrggbb`); keine: die des Farbschemas
    #[serde(default)]
    pub accent: Option<String>,
    /// Sperrbildschirm: `plugin`, `image`, `preview`, `slides`, `interval` → Wert (fehlt ein Eintrag, war er nicht gesetzt)
    #[serde(default)]
    pub lock: BTreeMap<String, String>,
    /// Kennung des zuletzt angewendeten Layouts (Merkzettel der Layout-Seite), leer wenn unbekannt
    #[serde(default)]
    pub layout: String,
}

/// Ein Profil für die Oberfläche.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// Ordnername
    pub id: String,
    pub name: String,
    /// Zeitpunkt des Sicherns in Sekunden seit 1970, 0 wenn unbekannt
    pub created: u64,
    /// Der Desktop ist gerade so eingestellt.
    pub current: bool,
    /// Farben des Farbschemas (mit der Akzentfarbe des Profils); `None`, wenn es nicht zu finden ist
    pub colors: Option<theme::Colors>,
    /// helle (`light`) oder dunkle (`dark`) Darstellung von MikOS, sonst leer
    pub appearance: &'static str,
    /// das Theme in wenigen Worten
    pub theme_text: String,
    /// eigene Akzentfarbe, leer wenn keine
    pub accent: String,
    /// Bilddatei des Desktop-Hintergrunds für die Vorschau, leer wenn es keine gibt
    pub wallpaper: String,
    /// Name des Desktop-Hintergrunds, leer wenn keiner zu erkennen ist
    pub wallpaper_name: String,
    /// die Leisten für die Vorschau
    pub panels: Vec<PanelSketch>,
    /// Name des Layouts oder die Leisten in Worten
    pub layout_name: String,
    /// Einstellungen, deren Bestandteil hier nicht installiert ist („Icons „X““)
    pub missing: Vec<String>,
}

/// Der Stand der Profile für die Oberfläche.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// die gesicherten Profile, nach Namen sortiert
    pub entries: Vec<Entry>,
    /// Zeitpunkt des festgehaltenen Stands vor dem letzten Wechsel (Sekunden), 0 wenn es keinen gibt
    pub previous_time: u64,
    /// Der Desktop entspricht schon dem festgehaltenen Stand.
    pub previous_current: bool,
}

/// Ordner der Profile.
pub fn dir(env: &Env) -> PathBuf {
    env.data_home.join("desktop-studio").join("profiles")
}

fn clean_value(value: &str) -> bool {
    value.chars().count() <= MAX_VALUE_CHARS && !value.starts_with('-') && !value.chars().any(char::is_control)
}

/// Prüft ein Profil und räumt es auf.
pub fn validate(mut file: ProfileFile) -> Result<ProfileFile, String> {
    if file.format != FORMAT {
        return Err(format!("Dieses Profil hat das Format {}; Desktop Studio kennt nur das Format {FORMAT}.", file.format));
    }
    file.name = store::clean_name(&file.name, "das Profil")?;
    if !file.components.is_empty() {
        let checked = theme::validate(theme::ThemeFile { format: theme::FORMAT, name: file.name.clone(), created: 0,
                                                         components: std::mem::take(&mut file.components) })?;
        file.components = checked.components;
    }
    if let Some(color) = &file.accent {
        let (r, g, b) = accent::parse(color).ok_or("Die Akzentfarbe des Profils ist keine Farbe.")?;
        file.accent = Some(format!("#{r:02x}{g:02x}{b:02x}"));
    }
    file.lock.retain(|k, _| wallpaper::LOCK_KEYS.iter().any(|(name, _, _)| name == k));
    if !file.lock.values().all(|v| clean_value(v)) || !clean_value(&file.layout) {
        return Err("Das Profil enthält unzulässige Werte.".to_string());
    }
    Ok(file)
}

fn load(env: &Env, slug: &str) -> Option<(PathBuf, ProfileFile)> {
    let path = store::valid_slug(slug).then(|| dir(env).join(slug))?;
    let file = validate(store::read_json(&path.join(META))?).ok()?;
    Some((path, file))
}

/// Hält den jetzigen Stand in einem Ordner fest (ein vorhandener wird ersetzt).
fn capture(env: &Env, target: &Path, name: &str, now: u64) -> Result<(), String> {
    let file = validate(ProfileFile {
        format: FORMAT,
        name: name.to_string(),
        created: now,
        components: theme::current_map(env),
        accent: accent::chosen(env),
        lock: wallpaper::lock_values(env),
        layout: std::fs::read_to_string(layout::applied_file(env)).unwrap_or_default().trim().to_string(),
    })?;
    store::create(target, |work| {
        // Hat Plasma noch keine Leisten abgelegt, hält das Profil nur den Rest fest.
        if env.config_home.join(layout::CONFIG_FILES[0]).is_file() {
            layout::copy_files_to(env, work)?;
        }
        store::write_json(&work.join(META), &file)
    })
}

/// Sichert den jetzigen Stand als Profil. Gibt die Kennung (Ordnername) zurück.
pub fn save_current(env: &Env, name: &str, now: u64) -> Result<String, String> {
    let name = store::clean_name(name, "das Profil")?;
    let slug = store::free_slug(&dir(env), &name, &[PREVIOUS_SLUG], "profil");
    capture(env, &dir(env).join(&slug), &name, now)?;
    Ok(slug)
}

/// Ersetzt ein Profil durch den jetzigen Stand; Name bleibt.
pub fn overwrite(env: &Env, slug: &str, now: u64) -> Result<String, String> {
    let (path, file) = load(env, slug).filter(|_| slug != PREVIOUS_SLUG).ok_or("Dieses Profil gibt es nicht (mehr).")?;
    capture(env, &path, &file.name, now)?;
    Ok(file.name)
}

/// Löscht ein Profil.
pub fn delete(env: &Env, slug: &str) -> Result<(), String> {
    let (path, _) = load(env, slug).filter(|_| slug != PREVIOUS_SLUG).ok_or("Dieses Profil gibt es nicht (mehr).")?;
    std::fs::remove_dir_all(&path).map_err(|e| format!("{} ließ sich nicht löschen: {e}", path.display()))
}

/// Die Einstellungen des Themes eines Profils (für das Nachinstallieren fehlender Bestandteile).
pub fn components(env: &Env, slug: &str) -> Option<BTreeMap<String, String>> {
    load(env, slug).map(|(_, file)| file.components)
}

/// Die Bilder, auf die gesicherte Profile verweisen (Werte, wie Plasma sie ablegt) – sie dürfen
/// beim Aufräumen alter Zuschnitte nicht verschwinden.
pub fn images(env: &Env) -> Vec<String> {
    store::entries(&dir(env)).into_iter().flat_map(|(slug, path)| {
        let mut out: Vec<String> = Ini::load(&path.join(layout::CONFIG_FILES[0]))
            .map(|ini| ini.find_all("][Wallpaper][org.kde.image][General", "Image").into_iter().map(str::to_string).collect())
            .unwrap_or_default();
        if let Some((_, file)) = load(env, &slug) {
            out.extend(file.lock.into_values());
        }
        out
    }).collect()
}

// --- Was zeigt ein Profil? -------------------------------------------------------------------

fn desktop_images(applets: Option<&Ini>) -> Vec<String> {
    let mut out: Vec<String> = applets.map(|ini| ini.find_all("][Wallpaper][org.kde.image][General", "Image")
        .into_iter().map(wallpaper::normalize).collect()).unwrap_or_default();
    out.sort();
    out.dedup();
    out
}

/// Entspricht der Desktop dem Profil?
fn matches(env: &Env, file: &ProfileFile, path: &Path) -> bool {
    let current = theme::current_map(env);
    if !file.components.iter().all(|(id, v)| current.get(id) == Some(v)) || file.accent != accent::chosen(env)
        || file.lock != wallpaper::lock_values(env) {
        return false;
    }
    let Some(stored) = Ini::load(&path.join(layout::CONFIG_FILES[0])) else { return true };
    let views = Ini::load(&path.join(layout::CONFIG_FILES[1])).unwrap_or_default();
    let running = Ini::load(&env.config_home.join(layout::CONFIG_FILES[0]));
    desktop_images(Some(&stored)) == desktop_images(running.as_ref())
        && layout::shape(&layout::panels_from(&stored, &views)) == layout::shape(&layout::current_panels(env))
}

fn entry(env: &Env, defaults: Option<&Defaults>, slug: String, path: &Path, file: ProfileFile) -> Entry {
    let stored = Ini::load(&path.join(layout::CONFIG_FILES[0]));
    let views = Ini::load(&path.join(layout::CONFIG_FILES[1])).unwrap_or_default();
    let panels = stored.as_ref().map(|a| layout::panels_from(a, &views)).unwrap_or_default();
    let mode = appearance::mode_of(defaults, &file.components);

    let scheme = file.components.get("color-scheme").cloned().unwrap_or_default();
    let colors = theme::scheme_colors(env, &scheme).map(|mut c| {
        if let Some(accent) = &file.accent {
            c.accent = accent.clone();
        }
        c
    });
    let mut theme_text = match mode {
        Some(true) => "MikOS, hell".to_string(),
        Some(false) => "MikOS, dunkel".to_string(),
        None if scheme.is_empty() => "Theme unverändert".to_string(),
        None => format!("Farbschema {scheme}"),
    };
    if let (None, Some(icons)) = (mode, file.components.get("icons")) {
        theme_text.push_str(&format!(" · Icons {icons}"));
    }

    // Desktop-Hintergrund: das erste Bild der gesicherten Datei
    let first = desktop_images(stored.as_ref()).into_iter().next().unwrap_or_default();
    let first_path = Path::new(&first);
    let wallpaper = if first_path.is_dir() {
        wallpaper::best_package_image(first_path, (1920, 1080)).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
    } else if first_path.is_file() {
        first.clone()
    } else {
        String::new()
    };
    let wallpaper_name = first_path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();

    let layout_name = if let Some(own) = file.layout.strip_prefix(own_layout::PREFIX) {
        own_layout::list(env).into_iter().find(|l| l.id == format!("{}{own}", own_layout::PREFIX)).map(|l| l.name)
    } else {
        layout::catalog(defaults).into_iter().find(|l| l.id == file.layout && layout::shape(&l.panels) == layout::shape(&panels))
            .map(|l| l.title.to_string())
    }
    .or_else(|| layout::matching_title(&panels, defaults).map(str::to_string))
    .unwrap_or_else(|| if stored.is_some() { layout::describe(&panels) } else { "Leisten unverändert".to_string() });

    let labels = overview::setting_labels();
    let missing = file.components.iter()
        .filter(|(id, v)| !(id.as_str() == "kvantum" && v.starts_with(accent::GENERATED)) && !theme::is_installed(env, id, v))
        .map(|(id, v)| format!("{} „{v}“", labels.iter().find(|(i, _)| *i == id.as_str()).map_or(id.as_str(), |(_, l)| *l)))
        .collect();

    Entry {
        current: matches(env, &file, path),
        id: slug,
        name: file.name,
        created: file.created,
        colors,
        appearance: match mode { Some(true) => "light", Some(false) => "dark", None => "" },
        theme_text,
        accent: file.accent.unwrap_or_default(),
        wallpaper,
        wallpaper_name,
        panels,
        layout_name,
        missing,
    }
}

/// Die Profile und der Stand vor dem letzten Wechsel.
pub fn state(env: &Env, defaults: Option<&Defaults>) -> State {
    let mut entries = Vec::new();
    let (mut previous_time, mut previous_current) = (0, false);
    for (slug, path) in store::entries(&dir(env)) {
        let Some((_, file)) = load(env, &slug) else { continue };
        if slug == PREVIOUS_SLUG {
            previous_time = file.created.max(1);
            previous_current = matches(env, &file, &path);
        } else {
            entries.push(entry(env, defaults, slug, &path, file));
        }
    }
    entries.sort_by(|a, b| (a.name.to_lowercase(), &a.id).cmp(&(b.name.to_lowercase(), &b.id)));
    State { entries, previous_time, previous_current }
}

/// Als JSON für die Oberfläche.
pub fn state_json(env: &Env, defaults: Option<&Defaults>) -> String {
    serde_json::to_string(&state(env, defaults)).unwrap_or_else(|_| "{}".to_string())
}

// --- Anwenden --------------------------------------------------------------------------------

/// Wendet ein Profil an (Ordnername; [`PREVIOUS_SLUG`] heißt „Rückgängig“). Gibt Erfolg und einen
/// Text für die Oberfläche zurück.
pub fn apply(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>, slug: &str, now: u64) -> (bool, String) {
    let undo = slug == PREVIOUS_SLUG;
    let Some((path, file)) = load(env, slug) else {
        return (false, if undo { "Es gibt keinen festgehaltenen Stand, der sich zurückholen ließe." }
                       else { "Dieses Profil gibt es nicht (mehr)." }.to_string());
    };
    let name = &file.name;
    let files = if path.join(layout::CONFIG_FILES[0]).is_file() {
        match layout::read_files(&path) {
            Ok(files) => Some(files),
            Err(why) => return (false, format!("Das Profil „{name}“ ist beschädigt ({why}). Nichts geändert.")),
        }
    } else {
        None
    };

    // Der Weg zurück: ohne ihn kein Wechsel.
    if !undo {
        if let Err(why) = capture(env, &dir(env).join(PREVIOUS_SLUG), PREVIOUS_NAME, now) {
            return (false, format!("Der jetzige Stand ließ sich nicht festhalten ({why}). Nichts geändert."));
        }
    }
    let panels_change = files.as_ref().is_some_and(|files| {
        files.iter().any(|(f, content)| std::fs::read(env.config_home.join(f)).ok().as_deref() != Some(content.as_slice()))
    });
    if panels_change {
        if let Err(e) = layout::backup(env, now) {
            return (false, format!("{e} Nichts geändert."));
        }
    }
    theme::remember_previous(env, &file.components, now);

    let labels = overview::setting_labels();
    let label = |id: &str| labels.iter().find(|(i, _)| *i == id).map_or(id.to_string(), |(_, l)| (*l).to_string());
    let (mut skipped, mut failed): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());

    // 1. helle oder dunkle Darstellung von MikOS
    let by_appearance = appearance::follow(runner, env, defaults, &file.components, now).unwrap_or_else(|why| {
        failed.push(format!("Darstellung ({why})"));
        BTreeMap::new()
    });

    // 2. die übrigen Einstellungen des Themes
    let current = theme::current_map(env);
    for step in theme::APPLY_ORDER {
        let Some(value) = file.components.get(step) else { continue };
        if current.get(step) == Some(value) || by_appearance.get(step) == Some(value) {
            continue;
        }
        // die Kvantum-Fassung in der Akzentfarbe entsteht im nächsten Schritt
        if step == "kvantum" && value.starts_with(accent::GENERATED) && file.accent.is_some() {
            continue;
        }
        if !theme::is_installed(env, step, value) {
            skipped.push(format!("{} „{value}“", label(step)));
            continue;
        }
        if let Some(why) = theme::apply_component(runner, env, step, value) {
            failed.push(format!("{} ({why})", label(step)));
        }
    }

    // 3. Akzentfarbe – nicht noch einmal, wenn sie schon gilt und sich an Darstellung und Kvantum nichts geändert hat
    let kvantum_now = theme::current_map(env).get("kvantum").cloned();
    let accent_result = match (&file.accent, accent::chosen(env)) {
        (Some(color), Some(cur)) if *color == cur && by_appearance.is_empty()
            && file.components.get("kvantum").is_none_or(|k| Some(k) == kvantum_now.as_ref()) => None,
        (Some(color), _) => Some(accent::apply(runner, env, defaults, color)),
        (None, Some(_)) => Some(accent::reset(runner, env, defaults)),
        (None, None) => None,
    };
    if let Some((false, why)) = accent_result {
        failed.push(format!("Akzentfarbe ({why})"));
    }

    // 4. Sperrbildschirm
    if file.lock != wallpaper::lock_values(env) {
        let broken = wallpaper::lock_calls(&file.lock, &wallpaper::lock_values(env)).into_iter().any(|call| !matches!(runner.run("kwriteconfig6", &call), Ok(out) if out.code == 0));
        if broken {
            failed.push("Sperrbildschirm (kwriteconfig6 meldet einen Fehler)".to_string());
        }
    }

    // 5. Leisten und Desktop-Hintergrund – nur, wenn sich daran etwas ändert
    if let (true, Some(files)) = (panels_change, &files) {
        match layout::put_files(runner, env, files) {
            Err(why) => failed.push(format!("Leisten und Hintergrund ({})", why.text())),
            Ok(start_error) => {
                let memo = layout::applied_file(env);
                if file.layout.is_empty() {
                    let _ = std::fs::remove_file(&memo);
                } else {
                    let _ = memo.parent().map(std::fs::create_dir_all);
                    let _ = std::fs::write(&memo, &file.layout);
                }
                if let Some(why) = start_error {
                    failed.push(format!("Neustart der Arbeitsfläche ({why}) – bitte ab- und wieder anmelden"));
                }
            }
        }
    }

    let mut text = match (undo, failed.is_empty()) {
        (true, true) => "Der Stand vor dem letzten Profilwechsel ist wiederhergestellt.".to_string(),
        (true, false) => "Der Stand vor dem letzten Profilwechsel ist nur zum Teil wiederhergestellt.".to_string(),
        (false, true) => format!("Das Profil „{name}“ ist angewendet."),
        (false, false) => format!("Das Profil „{name}“ ist nur zum Teil angewendet."),
    };
    if !skipped.is_empty() {
        text.push_str(&format!(" Übersprungen, weil nicht installiert: {}.", skipped.join(", ")));
    }
    if !failed.is_empty() {
        text.push_str(&format!(" Nicht geklappt: {}.", failed.join("; ")));
    }
    text.push_str(&format!(" {}", theme::RESTART_HINT));
    if !undo {
        text.push_str(" „Rückgängig“ holt den Stand davor zurück.");
    }
    (failed.is_empty(), text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::RecordingRunner;
    use std::fs;

    const SCHEME: &str = "[Colors:Window]\nBackgroundNormal=36,41,50\nForegroundNormal=216,222,233\n\
                          [Colors:View]\nBackgroundNormal=46,52,64\n[Colors:Selection]\nBackgroundNormal=108,180,238\n\
                          [Colors:Header]\nBackgroundNormal=30,34,42\n";

    fn applets(location: &str, image: &str) -> String {
        format!("[Containments][1]\nactivityId=akt\nlastScreen=0\nplugin=org.kde.plasma.folder\nwallpaperplugin=org.kde.image\n\n\
                 [Containments][1][Wallpaper][org.kde.image][General]\nImage={image}\n\n\
                 [Containments][2]\nactivityId=\nlastScreen=0\nlocation={location}\nplugin=org.kde.panel\n")
    }

    fn lock(image: &str) -> String {
        format!("[Greeter]\nWallpaperPlugin=org.kde.image\n\n[Greeter][Wallpaper][org.kde.image][General]\nImage={image}\n")
    }

    /// Ein nachgestelltes System mit Theme, Akzentfarbe, Leisten und Sperrbildschirm.
    fn scratch(name: &str) -> (Env, PathBuf) {
        let root = std::env::temp_dir().join(format!("desktop-studio-profile-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home/anna/.config");
        fs::create_dir_all(&config).unwrap();
        let mut env = Env::with_dirs(config.clone(), Vec::new(), root.join("defaults.conf"), root.join("os-release"));
        let share = root.join("usr/share");
        env.data_dirs = vec![share.clone()];
        for dir in ["color-schemes", "plasma/desktoptheme/Frost", "plasma/desktoptheme/Sonne", "icons/Eiszapfen"] {
            fs::create_dir_all(share.join(dir)).unwrap();
        }
        fs::write(share.join("color-schemes/Nordlicht.colors"), SCHEME).unwrap();
        fs::write(share.join("color-schemes/Hell.colors"), SCHEME.replace("36,41,50", "250,250,250")).unwrap();
        fs::write(share.join("icons/Eiszapfen/index.theme"), "").unwrap();
        fs::write(root.join("winter.png"), "bild").unwrap();
        fs::write(config.join("kdeglobals"), "[General]\nColorScheme=Nordlicht\n[Icons]\nTheme=Eiszapfen\n").unwrap();
        fs::write(config.join("plasmarc"), "[Theme]\nname=Frost\n").unwrap();
        fs::write(config.join(layout::CONFIG_FILES[0]), applets("4", &format!("file://{}/winter.png", root.display()))).unwrap();
        fs::write(config.join(layout::CONFIG_FILES[1]), "[PlasmaViews][Panel 2][Defaults]\nthickness=44\n").unwrap();
        fs::write(config.join("kscreenlockerrc"), lock("file:///winter-sperre.png")).unwrap();
        (env, root)
    }

    fn calls(r: &RecordingRunner) -> Vec<String> {
        r.calls.iter().map(|c| c.join(" ")).collect()
    }

    #[test]
    fn sichern_und_anzeigen() {
        let (env, root) = scratch("anzeigen");
        assert!(save_current(&env, " ", 1).is_err());
        let slug = save_current(&env, "Winter", 1_700_000_000).unwrap();
        assert_eq!(slug, "winter");
        assert_eq!(save_current(&env, "Winter", 1).unwrap(), "winter-2");
        delete(&env, "winter-2").unwrap();
        assert!(delete(&env, PREVIOUS_SLUG).is_err());
        assert!(delete(&env, "../winter").is_err());

        let state = state(&env, None);
        assert_eq!(state.previous_time, 0);
        assert_eq!(state.entries.len(), 1);
        let e = &state.entries[0];
        assert_eq!((e.id.as_str(), e.name.as_str(), e.created), ("winter", "Winter", 1_700_000_000));
        assert!(e.current, "gerade gesichert");
        assert_eq!(e.theme_text, "Farbschema Nordlicht · Icons Eiszapfen");
        assert_eq!(e.colors.as_ref().map(|c| c.accent.as_str()), Some("#6cb4ee"));
        assert_eq!(e.wallpaper, root.join("winter.png").to_string_lossy());
        assert_eq!(e.wallpaper_name, "winter");
        assert_eq!(e.panels.len(), 1);
        assert_eq!(e.layout_name, "Klassisch", "Form einer Vorlage");
        assert!(e.missing.is_empty(), "{:?}", e.missing);
        // die Bilder des Profils überstehen das Aufräumen alter Zuschnitte
        assert!(images(&env).contains(&format!("file://{}/winter.png", root.display())));
        assert!(images(&env).contains(&"file:///winter-sperre.png".to_string()));

        // gleich wieder anwenden ändert nichts – und ruft nichts auf
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, None, "winter", 5);
        assert!(ok, "{text}");
        assert!(r.calls.is_empty(), "{:?}", calls(&r));
        // auch nicht mit eigener Akzentfarbe, die schon gilt
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Nordlicht\nAccentColor=191,97,106\n[Icons]\nTheme=Eiszapfen\n").unwrap();
        save_current(&env, "Rot", 6).unwrap();
        let mut r = RecordingRunner::default();
        assert!(apply(&mut r, &env, None, "rot", 7).0);
        assert!(r.calls.is_empty(), "{:?}", calls(&r));
        delete(&env, "rot").unwrap();
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Nordlicht\n[Icons]\nTheme=Eiszapfen\n").unwrap();
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn anwenden_und_rueckgaengig() {
        let (env, root) = scratch("anwenden");
        save_current(&env, "Winter", 100).unwrap();
        // inzwischen: anderes Farbschema und eigene Akzentfarbe, Leiste oben, anderes Bild, anderer Sperrbildschirm
        let c = &env.config_home;
        fs::write(c.join("kdeglobals"), "[General]\nColorScheme=Hell\nAccentColor=191,97,106\n[Icons]\nTheme=Eiszapfen\n").unwrap();
        fs::write(c.join("plasmarc"), "[Theme]\nname=Sonne\n").unwrap();
        let sommer = applets("3", "file:///sommer.png");
        fs::write(c.join(layout::CONFIG_FILES[0]), &sommer).unwrap();
        fs::write(c.join("kscreenlockerrc"), lock("file:///sommer-sperre.png")).unwrap();
        assert!(!state(&env, None).entries[0].current);

        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, None, "winter", 200);
        assert!(ok, "{text}");
        assert!(text.starts_with("Das Profil „Winter“ ist angewendet."), "{text}");
        assert!(text.ends_with("„Rückgängig“ holt den Stand davor zurück."), "{text}");
        assert_eq!(calls(&r), [
            "plasma-apply-colorscheme Nordlicht",
            "plasma-apply-desktoptheme Frost",
            "kwriteconfig6 --file kdeglobals --group General --key AccentColor --delete",
            "plasma-apply-colorscheme --accent-color #6cb4ee",
            // nur was sich am Sperrbildschirm unterscheidet
            "kwriteconfig6 --file kscreenlockerrc --group Greeter --group Wallpaper --group org.kde.image --group General --key Image file:///winter-sperre.png",
            "systemctl --user is-active --quiet plasma-plasmashell.service",
            "systemctl --user stop plasma-plasmashell.service",
            "systemctl --user start plasma-plasmashell.service",
        ].map(String::from));
        // Leisten und Hintergrund sind zurückgespielt, der Stand davor ist dreifach festgehalten
        assert!(fs::read_to_string(c.join(layout::CONFIG_FILES[0])).unwrap().contains("winter.png"));
        assert_eq!(layout::backups(&env).len(), 1);
        assert_eq!(theme::saved(&env).last().map(|(s, _)| s.as_str()), Some(theme::PREVIOUS_SLUG));
        let state = state(&env, None);
        assert_eq!(state.previous_time, 200);
        assert_eq!(state.entries.len(), 1, "der festgehaltene Stand ist kein Eintrag der Auswahl");
        let (_, previous) = load(&env, PREVIOUS_SLUG).unwrap();
        assert_eq!(previous.accent.as_deref(), Some("#bf616a"));
        assert_eq!(previous.components.get("color-scheme").map(String::as_str), Some("Hell"));

        // Rückgängig: der festgehaltene Stand, ohne ihn dabei zu überschreiben (vorher so, wie Plasma
        // die Datei nach dem Wechsel hinterlässt – die Attrappe schreibt nichts)
        fs::write(c.join("kdeglobals"), "[General]\nColorScheme=Nordlicht\n[Icons]\nTheme=Eiszapfen\n").unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, None, PREVIOUS_SLUG, 300);
        assert!(ok, "{text}");
        assert!(text.starts_with("Der Stand vor dem letzten Profilwechsel ist wiederhergestellt."), "{text}");
        assert!(calls(&r).contains(&"plasma-apply-colorscheme --accent-color #bf616a".to_string()), "{:?}", calls(&r));
        assert_eq!(fs::read_to_string(c.join(layout::CONFIG_FILES[0])).unwrap(), sommer);
        assert_eq!(load(&env, PREVIOUS_SLUG).unwrap().1.created, 200);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn fehlendes_wird_uebersprungen_und_fehler_genannt() {
        let (env, root) = scratch("fehlt");
        save_current(&env, "Winter", 100).unwrap();
        // das Profil nennt Icons, die es hier nicht mehr gibt
        fs::remove_dir_all(root.join("usr/share/icons/Eiszapfen")).unwrap();
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Hell\n[Icons]\nTheme=breeze\n").unwrap();
        assert_eq!(state(&env, None).entries[0].missing, ["Icons „Eiszapfen“"]);
        let mut r = RecordingRunner { failing: vec![("plasma-apply-colorscheme".into(), "kaputt".into())], ..Default::default() };
        let (ok, text) = apply(&mut r, &env, None, "winter", 200);
        assert!(!ok);
        assert!(text.contains("nur zum Teil"), "{text}");
        assert!(text.contains("Übersprungen, weil nicht installiert: Icons „Eiszapfen“."), "{text}");
        assert!(text.contains("Farbschema (kaputt)"), "{text}");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn unzulaessiges_wird_abgewiesen() {
        let base = ProfileFile { format: FORMAT, name: "Test".into(), created: 0, components: BTreeMap::new(), accent: None,
                                 lock: BTreeMap::new(), layout: String::new() };
        assert!(validate(base.clone()).is_ok());
        assert!(validate(ProfileFile { format: 2, ..base.clone() }).is_err());
        assert!(validate(ProfileFile { accent: Some("rot".into()), ..base.clone() }).is_err());
        assert_eq!(validate(ProfileFile { accent: Some("#BF616A".into()), ..base.clone() }).unwrap().accent.as_deref(), Some("#bf616a"));
        let lock = BTreeMap::from([("image".to_string(), "--delete".to_string())]);
        assert!(validate(ProfileFile { lock, ..base.clone() }).is_err());
        let components = BTreeMap::from([("icons".to_string(), "-x".to_string())]);
        assert!(validate(ProfileFile { components, ..base.clone() }).is_err());
        let lock = BTreeMap::from([("fremd".to_string(), "x".to_string())]);
        assert!(validate(ProfileFile { lock, ..base }).unwrap().lock.is_empty());
    }

    #[test]
    fn helle_und_dunkle_darstellung_erkennen() {
        let d = Defaults::parse("COLOR_SCHEME=\"Nacht\"\nPLASMA_THEME=\"a\"\nICON_THEME=\"b\"\nKVANTUM_THEME=\"c\"\nGTK_THEME=\"d\"\n\
                                 LIGHT_COLOR_SCHEME=\"Tag\"\nLIGHT_PLASMA_THEME=\"e\"\nLIGHT_ICON_THEME=\"f\"\nLIGHT_KVANTUM_THEME=\"g\"\nLIGHT_GTK_THEME=\"h\"\n");
        let with = |s: &str| BTreeMap::from([("color-scheme".to_string(), s.to_string())]);
        assert_eq!(appearance::mode_of(Some(&d), &with("Tag")), Some(true));
        assert_eq!(appearance::mode_of(Some(&d), &with("Nacht")), Some(false));
        assert_eq!(appearance::mode_of(Some(&d), &with("Anders")), None);
        assert_eq!(appearance::mode_of(None, &with("Tag")), None);
    }
}
