//! Theme: das Aussehen des Desktops als Ganzes – Farbschema, Plasma-Stil, Anwendungsstil,
//! GTK, Icons, Mauszeiger und Fensterdekoration, dieselben acht Einstellungen wie in der Übersicht.
//! Wallpaper und Leisten gehören nicht dazu; dafür gibt es die eigenen Seiten.
//!
//! Drei Arten von Einträgen:
//!  - **MikOS**: der Auslieferungszustand. Angewendet wird mit dem Befehl aus den Vorgaben
//!    (`APPLY_COMMAND`), nicht mit einer Kopie der Werte (docs/VORGABEN.md).
//!  - **Eigene Themes**: Stände, die der Benutzer gesichert oder importiert hat. Eine kleine
//!    JSON-Datei je Theme unter `~/.local/share/mikos-cockpit/themes`, die die neun Einstellungen
//!    beim Namen nennt. Sie enthält keine Theme-Dateien – was sie nennt, muss installiert sein.
//!  - **Installierte Designs**: die Global Themes von Plasma (`plasma/look-and-feel`).
//!
//! Vor jedem Anwenden wird der jetzige Stand als eigenes Theme „Stand vor dem letzten Wechsel“
//! festgehalten, damit der Weg zurück offen bleibt.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ini::Ini;
use crate::overview::{self, PART_SEPARATOR};
use crate::run::Runner;
use crate::{Defaults, Env};

/// Kennung des Eintrags „MikOS“.
pub const MIKOS_ID: &str = "mikos";
/// Fassung des Dateiformats eigener Themes.
pub const FORMAT: u32 = 1;
/// Dateiname (ohne Endung) des Stands, der vor jedem Anwenden festgehalten wird.
pub const PREVIOUS_SLUG: &str = "vor-dem-letzten-wechsel";
const PREVIOUS_NAME: &str = "Stand vor dem letzten Wechsel";
/// Größer darf eine Theme-Datei beim Import nicht sein.
const MAX_FILE_BYTES: u64 = 64 * 1024;
const MAX_NAME_CHARS: usize = 80;
const MAX_VALUE_CHARS: usize = 200;

/// Eine Theme-Datei, wie sie gesichert, exportiert und importiert wird.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeFile {
    /// Fassung des Formats ([`FORMAT`])
    pub format: u32,
    /// Name, den der Benutzer vergeben hat
    pub name: String,
    /// Zeitpunkt des Sicherns in Sekunden seit 1970, 0 wenn unbekannt
    #[serde(default)]
    pub created: u64,
    /// Einstellung (Kennung wie in der Übersicht) → Wert
    pub components: BTreeMap<String, String>,
}

/// Farben eines Farbschemas für die Vorschau, als `#rrggbb`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Colors {
    /// Fensterhintergrund
    pub window: String,
    /// Hintergrund von Listen und Textfeldern
    pub view: String,
    /// Text
    pub text: String,
    /// Auswahl und Akzent
    pub accent: String,
    /// Kopfbereich der Fenster
    pub header: String,
}

/// Eine der neun Einstellungen eines Themes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Component {
    /// Kennung wie in der Übersicht
    pub id: &'static str,
    /// Bezeichnung
    pub label: &'static str,
    /// Wert, leer wenn das Theme hierzu nichts sagt
    pub value: String,
    /// Ist das Genannte auf diesem Rechner installiert? (`true` auch, wenn es sich nicht prüfen lässt)
    pub installed: bool,
}

/// Ein Eintrag der Auswahl.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// `mikos`, `saved:<Dateiname>` oder `global:<Kennung des Designs>`
    pub id: String,
    /// Name
    pub name: String,
    /// `mikos`, `saved` oder `global`
    pub origin: &'static str,
    /// ein Satz zur Einordnung
    pub description: String,
    /// Zusatz, der vor dem Anwenden wichtig ist
    pub note: String,
    /// Vorschaubild (Pfad), leer wenn es keines gibt
    pub preview: String,
    /// Farben für die gezeichnete Vorschau; `None`, wenn das Farbschema nicht zu finden ist
    pub colors: Option<Colors>,
    /// die Einstellungen
    pub components: Vec<Component>,
    /// Entspricht der jetzige Stand diesem Theme?
    pub current: bool,
    /// Zahl der Einstellungen, deren Bestandteil nicht installiert ist
    pub missing: usize,
}

// --- Orte ------------------------------------------------------------------------------------

/// Ordner der eigenen Themes.
pub fn themes_dir(env: &Env) -> PathBuf {
    env.app_data().join("themes")
}

/// Daten-Ordner in der Reihenfolge ihrer Geltung: der des Benutzers zuerst.
pub(crate) fn data_roots(env: &Env) -> Vec<PathBuf> {
    std::iter::once(env.data_home.clone()).chain(env.data_dirs.iter().cloned()).collect()
}

pub(crate) fn find_in_data(env: &Env, relative: &str) -> Option<PathBuf> {
    data_roots(env).into_iter().map(|d| d.join(relative)).find(|p| p.exists())
}

/// Ein Name, der gefahrlos als Teil eines Pfads und als Argument eines Befehls dienen kann.
fn plain_name(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('-')
        && !value.starts_with('.')
        && !value.contains(['/', '\\'])
        && !value.chars().any(char::is_control)
}

// --- Farben ----------------------------------------------------------------------------------

fn rgb_hex(value: &str) -> Option<String> {
    let parts: Vec<u8> = value.split(',').map(|p| p.trim().parse::<u8>()).collect::<Result<_, _>>().ok()?;
    match parts[..] {
        [r, g, b] | [r, g, b, _] => Some(format!("#{r:02x}{g:02x}{b:02x}")),
        _ => None,
    }
}

/// Farben aus dem Text einer Farbschema-Datei (`*.colors`).
pub fn parse_colors(text: &str) -> Option<Colors> {
    let ini = Ini::parse(text);
    let get = |group: &str, key: &str| ini.get(group, key).and_then(rgb_hex);
    let window = get("Colors:Window", "BackgroundNormal")?;
    Some(Colors {
        view: get("Colors:View", "BackgroundNormal").unwrap_or_else(|| window.clone()),
        text: get("Colors:Window", "ForegroundNormal").or_else(|| get("Colors:View", "ForegroundNormal"))?,
        accent: get("Colors:Selection", "BackgroundNormal").or_else(|| get("Colors:View", "DecorationFocus"))?,
        header: get("Colors:Header", "BackgroundNormal").unwrap_or_else(|| window.clone()),
        window,
    })
}

/// Farben des Farbschemas mit diesem Namen, wenn es installiert ist.
pub fn scheme_colors(env: &Env, scheme: &str) -> Option<Colors> {
    if !plain_name(scheme) {
        return None;
    }
    let file = find_in_data(env, &format!("color-schemes/{scheme}.colors"))?;
    parse_colors(&std::fs::read_to_string(file).ok()?)
}

// --- Was ist installiert? --------------------------------------------------------------------

/// Ist der Bestandteil, den eine Einstellung nennt, auf diesem Rechner vorhanden?
/// Was sich nicht verlässlich prüfen lässt (Anwendungsstil, Fensterdekoration), gilt als vorhanden.
pub fn is_installed(env: &Env, id: &str, value: &str) -> bool {
    if value.is_empty() {
        return true;
    }
    if !matches!(id, "widget-style" | "decoration") && !plain_name(value) {
        return false;
    }
    match id {
        "look-and-feel" => find_in_data(env, &format!("plasma/look-and-feel/{value}")).is_some(),
        "color-scheme" => find_in_data(env, &format!("color-schemes/{value}.colors")).is_some(),
        "plasma-theme" => value == "default" || find_in_data(env, &format!("plasma/desktoptheme/{value}")).is_some(),
        "gtk-theme" => find_in_data(env, &format!("themes/{value}")).is_some(),
        "icons" => find_in_data(env, &format!("icons/{value}/index.theme")).is_some(),
        "cursor" => find_in_data(env, &format!("icons/{value}/cursors")).is_some(),
        _ => true,
    }
}

fn components_from(env: &Env, values: &BTreeMap<String, String>) -> Vec<Component> {
    overview::setting_labels().into_iter().map(|(id, label)| {
        let value = values.get(id).cloned().unwrap_or_default();
        let installed = is_installed(env, id, &value);
        Component { id, label, value, installed }
    }).collect()
}

pub(crate) fn current_map(env: &Env) -> BTreeMap<String, String> {
    overview::current_values(env).into_iter()
        .filter(|(_, _, v)| !v.is_empty())
        .map(|(id, _, v)| (id.to_string(), v))
        .collect()
}

/// Stimmt der jetzige Stand in allem überein, was das Theme festlegt?
fn matches_current(values: &BTreeMap<String, String>, current: &BTreeMap<String, String>) -> bool {
    !values.is_empty() && values.iter().all(|(id, v)| current.get(id) == Some(v))
}

#[allow(clippy::too_many_arguments)]
fn entry(env: &Env, id: String, name: String, origin: &'static str, description: String, note: &str, preview: String,
         values: &BTreeMap<String, String>, current: &BTreeMap<String, String>) -> Entry {
    let components = components_from(env, values);
    Entry {
        id,
        name,
        origin,
        description,
        note: note.to_string(),
        preview,
        colors: values.get("color-scheme").and_then(|s| scheme_colors(env, s)),
        missing: components.iter().filter(|c| !c.installed).count(),
        current: matches_current(values, current),
        components,
    }
}

// --- Eigene Themes: lesen, prüfen, schreiben ---------------------------------------------------

/// Prüft eine Theme-Datei und räumt sie auf (Name gekürzt, unbekannte Einstellungen verworfen).
pub fn validate(mut file: ThemeFile) -> Result<ThemeFile, String> {
    if file.format != FORMAT {
        return Err(format!("Diese Datei hat das Format {}; MikOS Cockpit kennt nur das Format {FORMAT}.", file.format));
    }
    file.name = file.name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MAX_NAME_CHARS).collect();
    if file.name.is_empty() {
        return Err("Das Theme hat keinen Namen.".to_string());
    }
    let known: Vec<&str> = overview::setting_labels().into_iter().map(|(id, _)| id).collect();
    file.components.retain(|id, _| known.contains(&id.as_str()));
    for (id, value) in &file.components {
        // Die Werte werden später Befehlen als Argument übergeben: nichts, was wie eine Option
        // aussieht, keine Steuerzeichen, keine Romane.
        let bad = value.is_empty() || value.starts_with('-') || value.chars().count() > MAX_VALUE_CHARS
            || value.chars().any(char::is_control);
        if bad {
            return Err(format!("Der Wert für „{id}“ ist nicht zulässig."));
        }
    }
    if file.components.is_empty() {
        return Err("Das Theme legt keine Einstellung fest.".to_string());
    }
    Ok(file)
}

fn read_theme(path: &Path) -> Result<ThemeFile, String> {
    let size = std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?.len();
    if size > MAX_FILE_BYTES {
        return Err("Die Datei ist zu groß für ein Theme von MikOS Cockpit.".to_string());
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let file: ThemeFile = serde_json::from_str(&text).map_err(|_| "Das ist keine Theme-Datei von MikOS Cockpit.".to_string())?;
    validate(file)
}

fn write_theme(path: &Path, file: &ThemeFile) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("{} ließ sich nicht schreiben: {e}", path.display());
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(fail)?;
    }
    let mut text = serde_json::to_string_pretty(file).map_err(|e| e.to_string())?;
    text.push('\n');
    crate::store::write_atomic(path, text.as_bytes()).map_err(fail)
}

/// Die eigenen Themes: (Dateiname ohne Endung, Inhalt), nach Namen sortiert, der Stand vor dem
/// letzten Wechsel zuletzt. Unlesbare Dateien werden übergangen.
pub fn saved(env: &Env) -> Vec<(String, ThemeFile)> {
    let mut out: Vec<(String, ThemeFile)> = std::fs::read_dir(themes_dir(env)).into_iter().flatten().flatten()
        .filter_map(|e| {
            let path = e.path();
            if path.extension()? != "json" {
                return None;
            }
            let slug = path.file_stem()?.to_string_lossy().into_owned();
            Some((slug, read_theme(&path).ok()?))
        })
        .collect();
    out.sort_by(|a, b| (a.0 == PREVIOUS_SLUG, a.1.name.to_lowercase(), &a.0).cmp(&(b.0 == PREVIOUS_SLUG, b.1.name.to_lowercase(), &b.0)));
    out
}

fn free_slug(env: &Env, name: &str) -> String {
    let base = crate::wallpaper::slug(name).to_lowercase();
    let base = if base == PREVIOUS_SLUG || base == "bild" { "theme".to_string() } else { base };
    let dir = themes_dir(env);
    let mut slug = base.clone();
    let mut n = 2;
    while dir.join(format!("{slug}.json")).exists() {
        slug = format!("{base}-{n}");
        n += 1;
    }
    slug
}

/// Sichert den jetzigen Stand als eigenes Theme. Gibt die Kennung des neuen Eintrags zurück.
pub fn save_current(env: &Env, name: &str, now: u64) -> Result<String, String> {
    let file = validate(ThemeFile { format: FORMAT, name: name.to_string(), created: now, components: current_map(env) })
        .map_err(|e| if e.contains("keine Einstellung") { "Auf diesem System ist nichts eingestellt, das sich sichern ließe.".to_string() } else { e })?;
    let slug = free_slug(env, &file.name);
    write_theme(&themes_dir(env).join(format!("{slug}.json")), &file)?;
    Ok(format!("saved:{slug}"))
}

fn saved_path(env: &Env, id: &str) -> Option<PathBuf> {
    let slug = id.strip_prefix("saved:")?;
    plain_name(slug).then(|| themes_dir(env).join(format!("{slug}.json")))
}

/// Löscht ein eigenes Theme.
pub fn delete(env: &Env, id: &str) -> Result<(), String> {
    let path = saved_path(env, id).filter(|p| p.is_file()).ok_or("Nur eigene Themes lassen sich löschen.")?;
    std::fs::remove_file(&path).map_err(|e| format!("{} ließ sich nicht löschen: {e}", path.display()))
}

/// Importiert eine Theme-Datei in die eigenen Themes. Gibt Kennung und Namen zurück.
pub fn import(env: &Env, source: &Path, now: u64) -> Result<(String, String), String> {
    let mut file = read_theme(source)?;
    if file.created == 0 {
        file.created = now;
    }
    let slug = free_slug(env, &file.name);
    write_theme(&themes_dir(env).join(format!("{slug}.json")), &file)?;
    Ok((format!("saved:{slug}"), file.name))
}

// --- Installierte Designs (Global Themes) ------------------------------------------------------

/// Die Einstellungen, die ein Global Theme in seiner Datei `contents/defaults` festlegt.
fn global_values(defaults: &Ini) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut set = |id: &str, value: Option<&str>| {
        if let Some(v) = value.filter(|v| !v.is_empty()) {
            out.insert(id.to_string(), v.to_string());
        }
    };
    set("color-scheme", defaults.get("kdeglobals][General", "ColorScheme"));
    set("plasma-theme", defaults.get("plasmarc][Theme", "name"));
    set("widget-style", defaults.get("kdeglobals][KDE", "widgetStyle"));
    set("icons", defaults.get("kdeglobals][Icons", "Theme"));
    set("cursor", defaults.get("kcminputrc][Mouse", "cursorTheme"));
    let library = defaults.get("kwinrc][org.kde.kdecoration2", "library").filter(|v| !v.is_empty());
    let theme = defaults.get("kwinrc][org.kde.kdecoration2", "theme").filter(|v| !v.is_empty());
    if library.is_some() || theme.is_some() {
        out.insert("decoration".to_string(), format!("{}{PART_SEPARATOR}{}", library.unwrap_or("–"), theme.unwrap_or("–")));
    }
    out
}

/// Name und Beschreibung eines Global Theme aus `metadata.json` (oder dem älteren `metadata.desktop`).
fn global_meta(dir: &Path) -> Option<(String, String)> {
    if let Ok(text) = std::fs::read_to_string(dir.join("metadata.json")) {
        let json: serde_json::Value = serde_json::from_str(&text).ok()?;
        let plugin = json.get("KPlugin")?;
        let pick = |key: &str| {
            [format!("{key}[de]"), key.to_string()].iter()
                .find_map(|k| plugin.get(k).and_then(|v| v.as_str()).filter(|v| !v.is_empty()).map(str::to_string))
        };
        return Some((pick("Name")?, pick("Description").unwrap_or_default()));
    }
    let ini = Ini::load(&dir.join("metadata.desktop"))?;
    let pick = |key: &str| {
        [format!("{key}[de]"), key.to_string()].iter()
            .find_map(|k| ini.get("Desktop Entry", k).filter(|v| !v.is_empty()).map(str::to_string))
    };
    Some((pick("Name")?, pick("Comment").unwrap_or_default()))
}

pub(crate) fn global_preview(dir: &Path) -> String {
    ["contents/previews/preview.png", "contents/previews/preview.jpg", "contents/previews/fullscreenpreview.jpg",
     "contents/previews/fullscreenpreview.png"]
        .iter().map(|f| dir.join(f)).find(|p| p.is_file())
        .map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Die installierten Global Themes: (Kennung, Ordner). Ein Design im Ordner des Benutzers
/// verdeckt ein gleichnamiges des Systems.
fn global_dirs(env: &Env) -> Vec<(String, PathBuf)> {
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for root in data_roots(env) {
        let mut here: Vec<(String, PathBuf)> = std::fs::read_dir(root.join("plasma/look-and-feel")).into_iter().flatten().flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()))
            .filter(|(id, _)| plain_name(id))
            .collect();
        here.sort();
        for (id, dir) in here {
            if !seen.contains(&id) {
                seen.push(id.clone());
                out.push((id, dir));
            }
        }
    }
    out
}

// --- Auswahl ---------------------------------------------------------------------------------

/// Alle Einträge: MikOS, die eigenen Themes, die installierten Designs.
pub fn catalog(env: &Env, defaults: Option<&Defaults>) -> Vec<Entry> {
    let current = current_map(env);
    let mut out = Vec::new();

    let mikos_laf = defaults.and_then(|d| d.get("LOOK_AND_FEEL")).map(str::to_string);
    if defaults.is_some_and(|d| d.get("APPLY_COMMAND").is_some()) {
        let values: BTreeMap<String, String> = overview::Overview::read(env).rows.into_iter()
            .filter(|r| !r.expected.is_empty())
            .map(|r| (r.id.to_string(), r.expected))
            .collect();
        let preview = mikos_laf.as_deref().filter(|id| plain_name(id))
            .and_then(|id| find_in_data(env, &format!("plasma/look-and-feel/{id}")))
            .map(|dir| global_preview(&dir)).unwrap_or_default();
        out.push(entry(env, MIKOS_ID.to_string(), "MikOS".to_string(), "mikos",
                       "Das Theme, mit dem MikOS ausgeliefert wird.".to_string(),
                       "Setzt auch das Wallpaper auf das von MikOS zurück.", preview, &values, &current));
    }

    for (slug, file) in saved(env) {
        let previous = slug == PREVIOUS_SLUG;
        let description = if previous {
            "Automatisch festgehalten, bevor zuletzt ein Theme angewendet wurde.".to_string()
        } else {
            "Eigenes Theme".to_string()
        };
        out.push(entry(env, format!("saved:{slug}"), file.name, "saved", description, "", String::new(), &file.components, &current));
    }

    for (id, dir) in global_dirs(env) {
        if mikos_laf.as_deref() == Some(id.as_str()) && out.first().is_some_and(|e| e.id == MIKOS_ID) {
            continue; // steht schon als „MikOS“ in der Auswahl
        }
        let Some((name, description)) = global_meta(&dir) else { continue };
        let mut values = Ini::load(&dir.join("contents/defaults")).map(|d| global_values(&d)).unwrap_or_default();
        values.insert("look-and-feel".to_string(), id.clone());
        let description = if description.is_empty() { "Globales Design von Plasma".to_string() } else { description };
        out.push(entry(env, format!("global:{id}"), name, "global", description, "", global_preview(&dir), &values, &current));
    }
    out
}

/// Die Auswahl als JSON-Liste für die Oberfläche.
pub fn catalog_json(entries: &[Entry]) -> String {
    serde_json::to_string(entries).unwrap_or_else(|_| "[]".to_string())
}

/// Name des Eintrags der Auswahl, dem der jetzige Stand entspricht: MikOS, ein eigenes Theme oder
/// ein installiertes Design – in dieser Reihenfolge. Der automatisch festgehaltene „Stand vor dem
/// letzten Wechsel“ zählt nicht. `None`, wenn der Stand zu keinem Eintrag passt.
pub fn current_name(env: &Env, defaults: Option<&Defaults>) -> Option<String> {
    let previous = format!("saved:{PREVIOUS_SLUG}");
    catalog(env, defaults).into_iter().find(|e| e.current && e.id != previous).map(|e| e.name)
}

/// Exportiert einen Eintrag als Theme-Datei. Fehlt die Endung `.json`, wird sie ergänzt.
/// Gibt den geschriebenen Pfad zurück.
pub fn export(env: &Env, defaults: Option<&Defaults>, id: &str, target: &Path, now: u64) -> Result<PathBuf, String> {
    let file = match saved_path(env, id).filter(|p| p.is_file()) {
        Some(path) => read_theme(&path)?,
        None => {
            let found = catalog(env, defaults).into_iter().find(|e| e.id == id).ok_or("Dieses Theme gibt es nicht.")?;
            let components = found.components.into_iter().filter(|c| !c.value.is_empty()).map(|c| (c.id.to_string(), c.value)).collect();
            validate(ThemeFile { format: FORMAT, name: found.name, created: now, components })?
        }
    };
    let target = if target.extension().is_some_and(|e| e.eq_ignore_ascii_case("json")) {
        target.to_path_buf()
    } else {
        let mut name = target.file_name().ok_or("Kein Dateiname angegeben.")?.to_os_string();
        name.push(".json");
        target.with_file_name(name)
    };
    write_theme(&target, &file)?;
    Ok(target)
}

// --- Anwenden --------------------------------------------------------------------------------

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

/// Führt einen Befehl aus; `None` bei Erfolg, sonst der Grund in einem Halbsatz.
fn run_ok(runner: &mut dyn Runner, program: &str, list: &[&str]) -> Option<String> {
    match runner.run(program, &args(list)) {
        Err(e) => Some(e),
        Ok(out) if out.code != 0 => {
            let line = out.text.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("");
            Some(if line.is_empty() { format!("„{program}“ meldet den Rückgabewert {}", out.code) } else { line.to_string() })
        }
        Ok(_) => None,
    }
}

/// Setzt eine einzelne Einstellung auf dem Weg, den Plasma dafür vorsieht.
pub(crate) fn apply_component(runner: &mut dyn Runner, env: &Env, id: &str, value: &str) -> Option<String> {
    let kwrite = |runner: &mut dyn Runner, file: &str, group: &str, key: &str, value: &str| {
        run_ok(runner, "kwriteconfig6", &["--file", file, "--group", group, "--key", key, value])
    };
    match id {
        // Nur der Name: Die Bestandteile folgen einzeln. Das Design selbst anzuwenden, würde sie überschreiben.
        "look-and-feel" => kwrite(runner, "kdeglobals", "KDE", "LookAndFeelPackage", value),
        "color-scheme" => run_ok(runner, "plasma-apply-colorscheme", &[value]),
        "plasma-theme" => run_ok(runner, "plasma-apply-desktoptheme", &[value]),
        "cursor" => run_ok(runner, "plasma-apply-cursortheme", &[value]),
        // Plasmas Hilfsprogramm stellt auch laufende Programme um; ohne es bleibt der Eintrag in der Datei.
        "icons" => match &env.change_icons {
            Some(tool) => run_ok(runner, &tool.to_string_lossy(), &[value]),
            None => kwrite(runner, "kdeglobals", "Icons", "Theme", value),
        },
        "widget-style" => kwrite(runner, "kdeglobals", "KDE", "widgetStyle", value),
        "gtk-theme" => {
            // Der Dienst von KDE stellt GTK 3 und 4 gemeinsam um; ohne ihn bleibt die Datei für GTK 3.
            let via_service = run_ok(runner, "busctl", &["--user", "call", "org.kde.GtkConfig", "/GtkConfig", "org.kde.GtkConfig",
                                                         "setGtkTheme", "s", value]);
            via_service.and_then(|_| kwrite(runner, "gtk-3.0/settings.ini", "Settings", "gtk-theme-name", value))
        }
        "decoration" => {
            let (library, theme) = value.split_once(PART_SEPARATOR).unwrap_or((value, "–"));
            let mut failure = None;
            for (key, part) in [("library", library), ("theme", theme)] {
                if part != "–" && failure.is_none() {
                    failure = kwrite(runner, "kwinrc", "org.kde.kdecoration2", key, part);
                }
            }
            // Die Fensterverwaltung liest ihre Einstellungen neu. Klappt das nicht, gilt die
            // Dekoration ab der nächsten Anmeldung – kein Grund, den Schritt als gescheitert zu melden.
            let _ = runner.run("busctl", &args(&["--user", "call", "org.kde.KWin", "/KWin", "org.kde.KWin", "reconfigure"]));
            failure
        }
        _ => None,
    }
}

/// Reihenfolge beim Anwenden eines eigenen Themes.
pub(crate) const APPLY_ORDER: [&str; 8] = ["look-and-feel", "color-scheme", "plasma-theme", "icons", "cursor", "widget-style",
                                "gtk-theme", "decoration"];

pub(crate) const RESTART_HINT: &str = "Bereits geöffnete Programme übernehmen es zum Teil erst nach einem Neustart des Programms.";

/// Hält den jetzigen Stand als „Stand vor dem letzten Wechsel“ fest – außer er entspricht schon
/// dem Theme, das gleich angewendet wird, oder es ist nichts eingestellt.
pub(crate) fn remember_previous(env: &Env, target: &BTreeMap<String, String>, now: u64) {
    let current = current_map(env);
    if current.is_empty() || matches_current(target, &current) {
        return;
    }
    if let Ok(file) = validate(ThemeFile { format: FORMAT, name: PREVIOUS_NAME.to_string(), created: now, components: current }) {
        let _ = write_theme(&themes_dir(env).join(format!("{PREVIOUS_SLUG}.json")), &file);
    }
}

/// Wendet ein Theme an. Gibt Erfolg und einen Text für die Oberfläche zurück.
pub fn apply(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>, id: &str, now: u64) -> (bool, String) {
    let Some(found) = catalog(env, defaults).into_iter().find(|e| e.id == id) else {
        return (false, "Dieses Theme gibt es nicht (mehr).".to_string());
    };
    let values: BTreeMap<String, String> = found.components.iter()
        .filter(|c| !c.value.is_empty()).map(|c| (c.id.to_string(), c.value.clone())).collect();
    // Das festgehaltene Theme selbst anwenden heißt zurückgehen: dann nicht überschreiben.
    if id != format!("saved:{PREVIOUS_SLUG}") {
        remember_previous(env, &values, now);
    }
    let name = &found.name;
    match found.origin {
        "mikos" => {
            let command = defaults.and_then(|d| d.get("APPLY_COMMAND")).unwrap_or_default();
            let mut words = command.split_whitespace();
            let Some(program) = words.next() else {
                return (false, "In den MikOS-Vorgaben steht kein Befehl für das Theme.".to_string());
            };
            let rest: Vec<&str> = words.collect();
            match run_ok(runner, program, &rest) {
                None => (true, format!("Das Theme von MikOS ist wiederhergestellt. {RESTART_HINT}")),
                Some(why) => (false, format!("Das Theme von MikOS ließ sich nicht wiederherstellen: {why}")),
            }
        }
        "global" => {
            let laf = id.strip_prefix("global:").unwrap_or_default();
            match run_ok(runner, "plasma-apply-lookandfeel", &["--apply", laf]) {
                None => (true, format!("Das Globale Design „{name}“ ist angewendet. {RESTART_HINT}")),
                Some(why) => (false, format!("Das Globale Design „{name}“ ließ sich nicht anwenden: {why}")),
            }
        }
        _ => {
            let (mut done, mut skipped, mut failed) = (0, Vec::new(), Vec::new());
            // helle oder dunkle Darstellung von MikOS: zuerst den Schalter, der auch GTK 4 und Flatpak mitnimmt
            let by_appearance = match crate::appearance::follow(runner, env, defaults, &values, now) {
                Ok(set) => {
                    done += set.len();
                    set
                }
                Err(why) => {
                    failed.push(format!("Darstellung ({why})"));
                    BTreeMap::new()
                }
            };
            for step in APPLY_ORDER {
                let Some(c) = found.components.iter().find(|c| c.id == step && !c.value.is_empty()) else { continue };
                if by_appearance.get(c.id) == Some(&c.value) {
                    continue;
                }
                if !c.installed {
                    skipped.push(format!("{} „{}“", c.label, c.value));
                    continue;
                }
                match apply_component(runner, env, c.id, &c.value) {
                    None => done += 1,
                    Some(why) => failed.push(format!("{} ({why})", c.label)),
                }
            }
            let mut text = match (done, failed.is_empty()) {
                (0, _) => format!("Vom Theme „{name}“ ließ sich nichts anwenden."),
                (_, true) => format!("Das Theme „{name}“ ist angewendet."),
                (_, false) => format!("Das Theme „{name}“ ist nur zum Teil angewendet."),
            };
            if !skipped.is_empty() {
                text.push_str(&format!(" Übersprungen, weil nicht installiert: {}.", skipped.join(", ")));
            }
            if !failed.is_empty() {
                text.push_str(&format!(" Nicht geklappt: {}.", failed.join("; ")));
            }
            if done > 0 {
                text.push_str(&format!(" {RESTART_HINT}"));
            }
            (done > 0 && failed.is_empty(), text)
        }
    }
}

/// Setzt eine einzelne Einstellung auf die Vorgabe von MikOS zurück (Kennung wie in der
/// Übersicht). Der jetzige Stand wird vorher festgehalten wie beim Anwenden eines Themes.
/// Gibt Erfolg und einen Text für die Oberfläche zurück.
pub fn apply_default(runner: &mut dyn Runner, env: &Env, id: &str, now: u64) -> (bool, String) {
    let Some(row) = overview::Overview::read(env).rows.into_iter().find(|r| r.id == id) else {
        return (false, "Diese Einstellung gibt es nicht.".to_string());
    };
    let label = row.label;
    if row.expected.is_empty() {
        return (false, format!("Für „{label}“ gibt es keine Vorgabe von MikOS."));
    }
    if row.current == row.expected {
        return (true, format!("„{label}“ entspricht schon der Vorgabe."));
    }
    let expected = &row.expected;
    if !is_installed(env, row.id, expected) {
        return (false, format!("Die Vorgabe für „{label}“ („{expected}“) ist auf diesem Rechner nicht installiert. Nichts geändert."));
    }
    let mut target = current_map(env);
    target.insert(row.id.to_string(), expected.clone());
    remember_previous(env, &target, now);
    match apply_component(runner, env, row.id, expected) {
        None => (true, format!("„{label}“ steht wieder auf der Vorgabe „{expected}“. {RESTART_HINT}")),
        Some(why) => (false, format!("„{label}“ ließ sich nicht auf die Vorgabe setzen: {why}")),
    }
}

/// Einstellungen auf genannte Werte setzen – für [`crate::changes`], das die neuen Vorgaben selbst
/// bestimmt (nach einer Umbenennung des hellen Farbschemas erkennt die Übersicht die Darstellung
/// erst wieder, wenn das Farbschema umgestellt ist). Der jetzige Stand wird vorher einmal
/// festgehalten. Je Einstellung: Bezeichnung und, wenn es nicht klappte, der Grund.
pub(crate) fn apply_values(runner: &mut dyn Runner, env: &Env, items: &[(&str, &str, &str)], now: u64) -> Vec<(String, Option<String>)> {
    let mut target = current_map(env);
    for (id, _, value) in items {
        target.insert((*id).to_string(), (*value).to_string());
    }
    remember_previous(env, &target, now);
    items.iter().map(|(id, label, value)| {
        let failed = if is_installed(env, id, value) {
            apply_component(runner, env, id, value).map(|why| format!("„{label}“ ließ sich nicht auf „{value}“ setzen: {why}"))
        } else {
            Some(format!("Die neue Vorgabe für „{label}“ („{value}“) ist auf diesem Rechner nicht installiert."))
        };
        ((*label).to_string(), failed)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::RecordingRunner;
    use std::fs;

    const DEFAULTS: &str = "APPLY_COMMAND=\"mikos-look\"\nLOOK_AND_FEEL=\"org.mikos.desktop\"\nCOLOR_SCHEME=\"Nordlicht\"\nICON_THEME=\"Eiszapfen\"\n";
    const SCHEME: &str = "[Colors:Window]\nBackgroundNormal=36,41,50\nForegroundNormal=216,222,233\n\
                          [Colors:View]\nBackgroundNormal=46,52,64\n[Colors:Selection]\nBackgroundNormal=108,180,238\n\
                          [Colors:Header]\nBackgroundNormal=30,34,42\n";

    /// Ein nachgestelltes System: Einstellungen des Benutzers und installierte Bestandteile.
    fn scratch(name: &str) -> (Env, PathBuf) {
        let root = std::env::temp_dir().join(format!("mikos-cockpit-theme-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home/anna/.config");
        fs::create_dir_all(&config).unwrap();
        fs::write(root.join("defaults.conf"), DEFAULTS).unwrap();
        let mut env = Env::with_dirs(config.clone(), Vec::new(), root.join("defaults.conf"), root.join("os-release"));
        let share = root.join("usr/share");
        env.data_dirs = vec![share.clone()];
        fs::write(config.join("kdeglobals"), "[General]\nColorScheme=Nordlicht\n[Icons]\nTheme=Eiszapfen\n[KDE]\nLookAndFeelPackage=org.mikos.desktop\nwidgetStyle=Breeze\n").unwrap();
        fs::write(config.join("plasmarc"), "[Theme]\nname=Frost\n").unwrap();
        fs::write(config.join("kcminputrc"), "[Mouse]\ncursorTheme=Zeiger\n").unwrap();
        fs::write(config.join("kwinrc"), "[org.kde.kdecoration2]\nlibrary=org.kde.kwin.aurorae\ntheme=Rahmen\n").unwrap();
        for dir in ["color-schemes", "plasma/desktoptheme/Frost", "icons/Eiszapfen", "icons/Zeiger/cursors",
                    "plasma/look-and-feel/org.mikos.desktop/contents/previews", "plasma/look-and-feel/org.beispiel.hell/contents"] {
            fs::create_dir_all(share.join(dir)).unwrap();
        }
        fs::write(share.join("color-schemes/Nordlicht.colors"), SCHEME).unwrap();
        fs::write(share.join("color-schemes/Hell.colors"), SCHEME.replace("36,41,50", "250,250,250")).unwrap();
        fs::write(share.join("icons/Eiszapfen/index.theme"), "[Icon Theme]\nName=Eiszapfen\n").unwrap();
        fs::write(share.join("plasma/look-and-feel/org.mikos.desktop/metadata.json"), r#"{"KPlugin":{"Id":"org.mikos.desktop","Name":"MikOS"}}"#).unwrap();
        fs::write(share.join("plasma/look-and-feel/org.mikos.desktop/contents/previews/preview.png"), "bild").unwrap();
        fs::write(share.join("plasma/look-and-feel/org.beispiel.hell/metadata.json"),
                  r#"{"KPlugin":{"Id":"org.beispiel.hell","Name":"Bright","Name[de]":"Hell","Description[de]":"Ein helles Design"}}"#).unwrap();
        fs::write(share.join("plasma/look-and-feel/org.beispiel.hell/contents/defaults"),
                  "[kdeglobals][General]\nColorScheme=Hell\n[kdeglobals][Icons]\nTheme=GibtEsNicht\n[plasmarc][Theme]\nname=default\n\
                   [kwinrc][org.kde.kdecoration2]\nlibrary=org.kde.breeze\n").unwrap();
        (env, root)
    }

    #[test]
    fn farben_aus_dem_farbschema() {
        let c = parse_colors(SCHEME).unwrap();
        assert_eq!((c.window.as_str(), c.view.as_str(), c.text.as_str(), c.accent.as_str(), c.header.as_str()),
                   ("#242932", "#2e3440", "#d8dee9", "#6cb4ee", "#1e222a"));
        assert_eq!(parse_colors("[Colors:Window]\nBackgroundNormal=1,2\n"), None);
        assert_eq!(rgb_hex("255, 0, 16"), Some("#ff0010".to_string()));
        assert_eq!(rgb_hex("300,0,0"), None);
    }

    #[test]
    fn auswahl_mikos_eigene_installierte() {
        let (env, root) = scratch("auswahl");
        let d = Defaults::load(&env.defaults_file).unwrap();
        save_current(&env, "  Mein   Winter ", 100).unwrap();
        let entries = catalog(&env, Some(&d));
        let ids: Vec<&str> = entries.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ["mikos", "saved:mein-winter", "global:org.beispiel.hell"]);

        let mikos = &entries[0];
        assert!(mikos.current, "der nachgestellte Stand entspricht den Vorgaben");
        assert!(mikos.preview.ends_with("org.mikos.desktop/contents/previews/preview.png"));
        assert_eq!(mikos.colors.as_ref().unwrap().accent, "#6cb4ee");
        assert_eq!(mikos.components.iter().filter(|c| !c.value.is_empty()).count(), 3, "nur was die Vorgaben nennen");

        let own = &entries[1];
        assert_eq!((own.name.as_str(), own.origin, own.missing, own.current), ("Mein Winter", "saved", 0, true));
        let value = |id: &str| own.components.iter().find(|c| c.id == id).unwrap().value.clone();
        assert_eq!(value("decoration"), "org.kde.kwin.aurorae / Rahmen");
        assert_eq!(value("widget-style"), "Breeze");
        assert_eq!(value("gtk-theme"), "", "nicht eingestellt, also nicht gesichert");

        let global = &entries[2];
        assert_eq!((global.name.as_str(), global.description.as_str(), global.current), ("Hell", "Ein helles Design", false));
        assert_eq!(global.missing, 1, "das Icon-Thema des Designs ist nicht installiert");
        assert_eq!(global.colors.as_ref().unwrap().window, "#fafafa");
        let json = catalog_json(&entries);
        assert!(json.contains("\"origin\":\"global\"") && json.contains("\"installed\":false"), "{json}");

        // ohne Vorgaben: kein MikOS-Eintrag, das MikOS-Design erscheint als gewöhnliches Design
        let plain: Vec<String> = catalog(&env, None).into_iter().map(|e| e.id).collect();
        assert_eq!(plain, ["saved:mein-winter", "global:org.beispiel.hell", "global:org.mikos.desktop"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn sichern_exportieren_importieren_loeschen() {
        let (env, root) = scratch("dateien");
        let id = save_current(&env, "Winter", 100).unwrap();
        assert_eq!(id, "saved:winter");
        assert_eq!(save_current(&env, "Winter", 101).unwrap(), "saved:winter-2", "gleicher Name, eigene Datei");
        assert!(save_current(&env, "   ", 102).unwrap_err().contains("keinen Namen"));

        let out = export(&env, None, &id, &root.join("export/mein winter"), 103).unwrap();
        assert!(out.ends_with("export/mein winter.json"));
        let text = fs::read_to_string(&out).unwrap();
        assert!(text.contains("\"format\": 1") && text.contains("\"color-scheme\": \"Nordlicht\""), "{text}");

        let (imported, name) = import(&env, &out, 104).unwrap();
        assert_eq!((imported.as_str(), name.as_str()), ("saved:winter-3", "Winter"));
        // ein installiertes Design lässt sich ebenfalls exportieren
        let out = export(&env, None, "global:org.beispiel.hell", &root.join("hell.JSON"), 105).unwrap();
        assert!(fs::read_to_string(out).unwrap().contains("\"look-and-feel\": \"org.beispiel.hell\""));

        delete(&env, &imported).unwrap();
        assert!(delete(&env, &imported).is_err());
        assert!(delete(&env, "global:org.beispiel.hell").is_err());
        assert!(delete(&env, "saved:../../../etwas").is_err());
        assert_eq!(saved(&env).len(), 2);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn import_weist_fremdes_und_gefaehrliches_ab() {
        let (env, root) = scratch("import");
        let try_import = |text: &str| {
            let file = root.join("eingang.json");
            fs::write(&file, text).unwrap();
            import(&env, &file, 1)
        };
        assert!(try_import("kein json").unwrap_err().contains("keine Theme-Datei"));
        assert!(try_import(r#"{"format":2,"name":"x","components":{"icons":"a"}}"#).unwrap_err().contains("Format 2"));
        assert!(try_import(r#"{"format":1,"name":"x","components":{}}"#).unwrap_err().contains("keine Einstellung"));
        assert!(try_import(r#"{"format":1,"name":"x","components":{"icons":"--help"}}"#).unwrap_err().contains("nicht zulässig"));
        assert!(try_import(r#"{"format":1,"name":"x","components":{"icons":"a\nb"}}"#).unwrap_err().contains("nicht zulässig"));
        assert!(try_import(&format!(r#"{{"format":1,"name":"x","components":{{"icons":"{}"}}}}"#, "a".repeat(70_000))).unwrap_err().contains("zu groß"));
        // Unbekannte Einstellungen werden verworfen, der Rest übernommen.
        let (id, _) = try_import(r#"{"format":1,"name":"Gemischt","components":{"icons":"Eiszapfen","unbekannt":"x"}}"#).unwrap();
        let theme = saved(&env).into_iter().find(|(slug, _)| id.ends_with(slug.as_str())).unwrap().1;
        assert_eq!(theme.components.keys().collect::<Vec<_>>(), ["icons"]);
        // Ein Pfad statt eines Namens gilt als nicht installiert und wird beim Anwenden übersprungen.
        try_import(r#"{"format":1,"name":"Pfad","components":{"icons":"../../etc"}}"#).unwrap();
        let entries = catalog(&env, None);
        assert_eq!(entries.iter().find(|e| e.name == "Pfad").unwrap().missing, 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn eigenes_theme_anwenden() {
        let (env, root) = scratch("anwenden");
        let id = save_current(&env, "Winter", 100).unwrap();
        // danach etwas anderes einstellen, damit das Anwenden einen Unterschied macht
        fs::write(env.config_home.join("plasmarc"), "[Theme]\nname=default\n").unwrap();
        let mut r = RecordingRunner { failing: vec![("busctl".into(), "Call failed".into())], ..Default::default() };
        let (ok, text) = apply(&mut r, &env, None, &id, 200);
        assert!(ok, "{text}");
        assert!(text.starts_with("Das Theme „Winter“ ist angewendet."), "{text}");
        let calls: Vec<String> = r.calls.iter().map(|c| c.join(" ")).collect();
        assert_eq!(calls, [
            "kwriteconfig6 --file kdeglobals --group KDE --key LookAndFeelPackage org.mikos.desktop",
            "plasma-apply-colorscheme Nordlicht",
            "plasma-apply-desktoptheme Frost",
            "kwriteconfig6 --file kdeglobals --group Icons --key Theme Eiszapfen",
            "plasma-apply-cursortheme Zeiger",
            "kwriteconfig6 --file kdeglobals --group KDE --key widgetStyle Breeze",
            "kwriteconfig6 --file kwinrc --group org.kde.kdecoration2 --key library org.kde.kwin.aurorae",
            "kwriteconfig6 --file kwinrc --group org.kde.kdecoration2 --key theme Rahmen",
            "busctl --user call org.kde.KWin /KWin org.kde.KWin reconfigure",
        ]);
        // Mit Plasmas Hilfsprogramm für Icons wird dieses gerufen statt der Datei geschrieben.
        let mut with_tool = env.clone();
        with_tool.change_icons = Some(PathBuf::from("/usr/lib/plasma-changeicons"));
        let mut r = RecordingRunner::default();
        apply(&mut r, &with_tool, None, &id, 201);
        assert!(r.calls.contains(&vec!["/usr/lib/plasma-changeicons".to_string(), "Eiszapfen".to_string()]));
        assert!(!r.calls.iter().any(|c| c.contains(&"Icons".to_string())));
        // Der Stand davor ist festgehalten und steht in der Auswahl zuletzt unter den eigenen.
        let own: Vec<(String, String)> = saved(&env).into_iter().map(|(s, f)| (s, f.name)).collect();
        assert_eq!(own, [("winter".to_string(), "Winter".to_string()), (PREVIOUS_SLUG.to_string(), PREVIOUS_NAME.to_string())]);
        let previous = saved(&env).pop().unwrap().1;
        assert_eq!(previous.components.get("plasma-theme").map(String::as_str), Some("default"));
        // Zurückgehen überschreibt den festgehaltenen Stand nicht.
        let (ok, _) = apply(&mut RecordingRunner::default(), &env, None, &format!("saved:{PREVIOUS_SLUG}"), 300);
        assert!(ok);
        assert_eq!(saved(&env).pop().unwrap().1.created, 201, "zuletzt festgehalten beim Anwenden davor");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn fehlendes_wird_uebersprungen_und_fehler_gemeldet() {
        let (env, root) = scratch("luecken");
        let file = root.join("fremd.json");
        fs::write(&file, r#"{"format":1,"name":"Fremd","components":{"color-scheme":"Hell","icons":"GibtEsNicht","gtk-theme":"AuchNicht","cursor":"Zeiger"}}"#).unwrap();
        let (id, _) = import(&env, &file, 1).unwrap();
        let mut r = RecordingRunner { failing: vec![("plasma-apply-cursortheme".into(), "Cursor theme not found".into())], ..Default::default() };
        let (ok, text) = apply(&mut r, &env, None, &id, 2);
        assert!(!ok, "{text}");
        assert!(text.contains("nur zum Teil angewendet") && text.contains("Übersprungen, weil nicht installiert: Icons „GibtEsNicht“, GTK-Theme „AuchNicht“")
                && text.contains("Nicht geklappt: Mauszeiger (Cursor theme not found)"), "{text}");
        assert_eq!(r.calls.len(), 2, "Farbschema und Mauszeiger, sonst nichts");

        // nichts davon installiert
        fs::write(&file, r#"{"format":1,"name":"Leer","components":{"icons":"GibtEsNicht"}}"#).unwrap();
        let (id, _) = import(&env, &file, 3).unwrap();
        let (ok, text) = apply(&mut RecordingRunner::default(), &env, None, &id, 4);
        assert!(!ok && text.contains("ließ sich nichts anwenden"), "{text}");
        assert!(!apply(&mut RecordingRunner::default(), &env, None, "saved:gibt-es-nicht", 5).0);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn mikos_und_installierte_designs_anwenden() {
        let (env, root) = scratch("befehle");
        let d = Defaults::load(&env.defaults_file).unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, Some(&d), MIKOS_ID, 1);
        assert!(ok && text.contains("Theme von MikOS ist wiederhergestellt"), "{text}");
        assert_eq!(r.calls, [["mikos-look"]]);
        assert!(saved(&env).is_empty(), "der Stand entsprach schon MikOS: nichts festzuhalten");

        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, Some(&d), "global:org.beispiel.hell", 2);
        assert!(ok && text.contains("„Hell“ ist angewendet"), "{text}");
        assert_eq!(r.calls, [["plasma-apply-lookandfeel", "--apply", "org.beispiel.hell"]]);
        assert_eq!(saved(&env).len(), 1, "der Stand davor ist festgehalten");

        let mut r = RecordingRunner { missing: vec!["plasma-apply-lookandfeel".into()], ..Default::default() };
        let (ok, text) = apply(&mut r, &env, Some(&d), "global:org.beispiel.hell", 3);
        assert!(!ok && text.contains("nicht installiert"), "{text}");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn einzelne_einstellung_auf_die_vorgabe_setzen() {
        let (env, root) = scratch("vorgabe");
        let d = Defaults::load(&env.defaults_file).unwrap();
        assert_eq!(current_name(&env, Some(&d)).as_deref(), Some("MikOS"));
        // der Benutzer hat andere Icons gewählt
        fs::create_dir_all(root.join("usr/share/icons/Anders")).unwrap();
        fs::write(root.join("usr/share/icons/Anders/index.theme"), "[Icon Theme]\nName=Anders\n").unwrap();
        let globals = fs::read_to_string(env.config_home.join("kdeglobals")).unwrap().replace("Theme=Eiszapfen", "Theme=Anders");
        fs::write(env.config_home.join("kdeglobals"), &globals).unwrap();
        assert_eq!(current_name(&env, Some(&d)), None, "passt zu keinem Eintrag mehr");

        let mut r = RecordingRunner::default();
        let (ok, text) = apply_default(&mut r, &env, "icons", 500);
        assert!(ok, "{text}");
        assert!(text.starts_with("„Icons“ steht wieder auf der Vorgabe „Eiszapfen“."), "{text}");
        assert_eq!(r.calls, [["kwriteconfig6", "--file", "kdeglobals", "--group", "Icons", "--key", "Theme", "Eiszapfen"]]);
        // der Stand davor ist festgehalten
        let previous = saved(&env).pop().unwrap();
        assert_eq!((previous.0.as_str(), previous.1.components.get("icons").map(String::as_str)), (PREVIOUS_SLUG, Some("Anders")));
        // … und zählt nicht als der Name des jetzigen Stands
        assert_eq!(current_name(&env, Some(&d)), None);

        // was schon passt, bleibt unberührt; ohne Vorgabe und bei unbekannter Kennung geschieht nichts
        let mut r = RecordingRunner::default();
        assert_eq!(apply_default(&mut r, &env, "color-scheme", 501), (true, "„Farbschema“ entspricht schon der Vorgabe.".to_string()));
        assert!(!apply_default(&mut r, &env, "cursor", 502).0);
        assert!(apply_default(&mut r, &env, "cursor", 502).1.contains("keine Vorgabe"));
        assert!(!apply_default(&mut r, &env, "gibt-es-nicht", 503).0);
        assert!(r.calls.is_empty());

        // eine Vorgabe, die nicht installiert ist, wird nicht gesetzt
        fs::write(&env.defaults_file, DEFAULTS.replace("Eiszapfen", "Fehlt")).unwrap();
        let (ok, text) = apply_default(&mut r, &env, "icons", 504);
        assert!(!ok && text.contains("„Fehlt“") && text.contains("nicht installiert"), "{text}");
        assert!(r.calls.is_empty());
        // scheitert das Werkzeug, steht der Grund in der Meldung
        fs::write(&env.defaults_file, DEFAULTS).unwrap();
        let mut r = RecordingRunner { failing: vec![("kwriteconfig6".into(), "geht nicht".into())], ..Default::default() };
        assert_eq!(apply_default(&mut r, &env, "icons", 505), (false, "„Icons“ ließ sich nicht auf die Vorgabe setzen: geht nicht".to_string()));
        fs::remove_dir_all(root).unwrap();
    }
}
