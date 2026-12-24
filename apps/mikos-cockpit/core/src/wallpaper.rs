//! Wallpaper: was zur Auswahl steht, wie ein Bild für den Bildschirm zugeschnitten wird und wie
//! es als Desktop-Hintergrund und Sperrbildschirm gesetzt wird.
//!
//! Auf einem MikOS-System (docs/VORGABEN.md): Das Wallpaper aus der Vorgaben-Datei steht an erster
//! Stelle und ist die Vorauswahl. Gesetzt wird nur über die üblichen Plasma-Wege, als Wahl des
//! Benutzers; den Anmeldebildschirm ändert nur das Werkzeug von `mikos-settings` (siehe `login`).

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ini::{Ini, IniDoc};
use crate::run::Runner;
use crate::{Defaults, Env};

/// Dateiendungen, die als Bild gelten (was Qt mit den KDE-Bildformaten lesen kann).
const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "avif", "jxl"];

/// Art eines Eintrags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Plasma-Wallpaper-Paket: ein Ordner mit dem Bild in mehreren Größen; Plasma wählt die passende.
    Package,
    /// Einzelnes Bild; wird für den Bildschirm zugeschnitten.
    Image,
}

/// Ein Wallpaper zur Auswahl.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// feste Kennung
    pub id: String,
    pub name: String,
    pub description: String,
    pub kind: Kind,
    /// Ordner des Pakets (mit `/` am Ende) oder Bilddatei
    pub path: String,
    /// Bilddatei für die Vorschau
    pub preview: String,
    /// vorgeschlagene Lage des Ausschnitts, −1 (oben/links) … 1 (unten/rechts), 0 = mittig
    pub offset: f64,
    /// das Standard-Wallpaper von MikOS
    pub is_default: bool,
    /// passt gut zum dunklen Design
    pub recommended: bool,
    /// ist gerade als Desktop-Hintergrund gesetzt
    pub current: bool,
    /// ist gerade auf dem Sperrbildschirm zu sehen
    pub lock: bool,
}

/// Bekannte Bilder aus dem Paket `archlinux-wallpaper`, die zum dunklen Design passen:
/// (Unterordner, Dateiname ohne Endung, Beschreibung, Lage des Ausschnitts).
const HINTS: &[(&str, &str, &str, f64)] = &[
    ("archlinux", "small", "Nord-Grau, kleines Logo mittig", 0.0),
    ("archlinux", "simple", "dunkelgrau, Logo und Schriftzug mittig", 0.0),
    ("archlinux", "split", "fast schwarz, geometrische Linie", 0.0),
    ("archlinux", "geowaves", "schwarz, feine Höhenlinien, Logo links", 0.0),
    ("archlinux", "geolanes", "schwarz, feine Linien, Logo links oben", -0.45),
    ("archlinux", "archwave", "schwarz, Neon-Gitter", 0.0),
];

pub(crate) fn is_image(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str())
        .is_some_and(|e| IMAGE_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

fn sorted_children(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    out.sort();
    out
}

fn stem(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Größe aus einem Dateinamen der Form `5120x1440.png`.
fn size_from_name(path: &Path) -> Option<(u32, u32)> {
    let s = stem(path);
    let (w, h) = s.split_once('x')?;
    Some((w.parse().ok().filter(|&v| v > 0)?, h.parse().ok().filter(|&v| v > 0)?))
}

/// Das Bild eines Pakets, das am besten zum Bildschirm passt: zuerst nach Seitenverhältnis,
/// bei Gleichstand das größere.
pub fn best_package_image(package: &Path, target: (u32, u32)) -> Option<PathBuf> {
    best_package_image_in(package, target, false)
}

/// Wie [`best_package_image`], aber in einer dunklen Darstellung aus der dunklen Fassung des Pakets
/// (`contents/images_dark`), wenn es eine hat – so zeigt auch Plasma das Paket. Sonst aus `contents/images`.
pub fn best_package_image_in(package: &Path, target: (u32, u32), dark: bool) -> Option<PathBuf> {
    let from = |folder: &str| -> Vec<PathBuf> { sorted_children(&package.join(folder)).into_iter().filter(|p| is_image(p)).collect() };
    let dark_images = if dark { from("contents/images_dark") } else { Vec::new() };
    let images = if dark_images.is_empty() { from("contents/images") } else { dark_images };
    let want = target.0.max(1) as f64 / target.1.max(1) as f64;
    let score = |p: &PathBuf| -> (f64, f64) {
        match size_from_name(p) {
            Some((w, h)) => (((w as f64 / h as f64) / want).ln().abs(), -((w as f64) * (h as f64))),
            None => (f64::MAX, 0.0),
        }
    };
    images.into_iter().min_by(|a, b| score(a).partial_cmp(&score(b)).unwrap_or(std::cmp::Ordering::Equal))
}

/// Name und Autor eines Pakets aus `metadata.json` (oder dem älteren `metadata.desktop`).
fn package_metadata(package: &Path) -> (Option<String>, Option<String>) {
    if let Ok(text) = std::fs::read_to_string(package.join("metadata.json")) {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) {
            let plugin = &json["KPlugin"];
            let name = plugin["Name[de]"].as_str().or_else(|| plugin["Name"].as_str()).map(str::to_string);
            let author = plugin["Authors"][0]["Name"].as_str().map(str::to_string);
            return (name, author);
        }
    }
    if let Some(ini) = Ini::load(&package.join("metadata.desktop")) {
        let get = |k: &str| ini.get("Desktop Entry", k).map(str::to_string);
        return (get("Name[de]").or_else(|| get("Name")), get("X-KDE-PluginInfo-Author"));
    }
    (None, None)
}

/// Gilt gerade eine dunkle Darstellung? Gemessen an der Fensterfarbe des eingestellten Farbschemas; ohne lesbares
/// Farbschema gilt die Auslieferung von MikOS (dunkel).
pub fn dark_now(env: &Env) -> bool {
    let scheme = crate::overview::read_setting(env, "kdeglobals", "General", "ColorScheme").unwrap_or_default();
    let Some(colors) = crate::theme::scheme_colors(env, &scheme) else { return true };
    let channel = |at: usize| u8::from_str_radix(colors.window.get(at..at + 2).unwrap_or("00"), 16).unwrap_or(0) as u32;
    // gewichtete Helligkeit der Fensterfarbe (#rrggbb)
    (channel(1) * 299 + channel(3) * 587 + channel(5) * 114) / 1000 < 128
}

fn package_entry(dir: &Path, target: (u32, u32), dark: bool) -> Option<Entry> {
    let preview = best_package_image_in(dir, target, dark)?;
    let (name, author) = package_metadata(dir);
    let dir_name = dir.file_name()?.to_string_lossy().into_owned();
    let path = format!("{}/", dir.to_string_lossy().trim_end_matches('/'));
    Some(Entry {
        id: format!("package:{path}"),
        name: name.filter(|n| !n.trim().is_empty()).unwrap_or(dir_name),
        description: match author {
            Some(a) if !a.trim().is_empty() => format!("Wallpaper-Paket von {a}"),
            _ => "Wallpaper-Paket".to_string(),
        },
        kind: Kind::Package,
        path,
        preview: preview.to_string_lossy().into_owned(),
        offset: 0.0,
        is_default: false,
        recommended: false,
        current: false,
        lock: false,
    })
}

fn image_entry(file: &Path, group: Option<&str>) -> Entry {
    let name = stem(file);
    let hint = HINTS.iter().find(|(g, n, _, _)| Some(*g) == group && *n == name);
    let path = file.to_string_lossy().into_owned();
    Entry {
        id: format!("image:{path}"),
        description: match (hint, group) {
            (Some((_, _, text, _)), _) => (*text).to_string(),
            (None, Some("archlinux")) => "aus archlinux-wallpaper".to_string(),
            (None, Some(g)) => format!("aus {g}"),
            (None, None) => "eigenes Bild".to_string(),
        },
        name,
        kind: Kind::Image,
        preview: path.clone(),
        path,
        offset: hint.map(|h| h.3).unwrap_or(0.0),
        is_default: false,
        recommended: hint.is_some(),
        current: false,
        lock: false,
    }
}

/// Alles, was zur Auswahl steht, in der Reihenfolge der Anzeige: das MikOS-Wallpaper, die
/// empfohlenen Bilder, die installierten Wallpaper-Pakete, die übrigen Bilder.
///
/// `target` ist die Größe des Bildschirms in Pixeln; danach richtet sich, welches Bild eines
/// Pakets als Vorschau dient.
pub fn catalog(env: &Env, defaults: Option<&Defaults>, target: (u32, u32)) -> Vec<Entry> {
    // Vorschau wie auf der Arbeitsfläche: in einer dunklen Darstellung die dunkle Fassung eines Pakets
    let dark = dark_now(env);
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut first = |p: &Path| seen.insert(std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()));
    let own_output = env.wallpaper_output_dir();

    let mut default_entry: Vec<Entry> = Vec::new();
    if let Some(dir) = defaults.and_then(|d| d.get("WALLPAPER_PATH")).map(PathBuf::from) {
        if let Some(mut e) = package_entry(&dir, target, dark) {
            first(&dir);
            if let Some(name) = defaults.and_then(|d| d.get("WALLPAPER_NAME")) {
                e.name = name.to_string();
            }
            e.description = "Standard-Wallpaper von MikOS".to_string();
            e.is_default = true;
            default_entry.push(e);
        }
    }

    let mut packages: Vec<Entry> = Vec::new();
    let mut images: Vec<Entry> = Vec::new();
    let wallpaper_dirs = std::iter::once(env.data_home.join("wallpapers")).chain(env.data_dirs.iter().map(|d| d.join("wallpapers")));
    for dir in wallpaper_dirs {
        for child in sorted_children(&dir) {
            if child == own_output {
                continue; // die eigenen Zuschnitte sind keine Vorlagen
            }
            if child.is_dir() {
                if let Some(e) = package_entry(&child, target, dark).filter(|_| first(&child)) {
                    packages.push(e);
                }
            } else if is_image(&child) && first(&child) {
                images.push(image_entry(&child, None));
            }
        }
    }
    for dir in &env.background_dirs {
        for child in sorted_children(dir) {
            if child.is_dir() {
                let group = child.file_name().map(|n| n.to_string_lossy().into_owned());
                for file in sorted_children(&child).into_iter().filter(|p| p.is_file() && is_image(p)) {
                    if first(&file) {
                        images.push(image_entry(&file, group.as_deref()));
                    }
                }
            } else if is_image(&child) && first(&child) {
                images.push(image_entry(&child, None));
            }
        }
    }

    let by_name = |a: &Entry, b: &Entry| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.path.cmp(&b.path));
    packages.sort_by(by_name);
    let (mut recommended, mut others): (Vec<Entry>, Vec<Entry>) = images.into_iter().partition(|e| e.recommended);
    let rank = |e: &Entry| HINTS.iter().position(|h| h.1 == e.name).unwrap_or(usize::MAX);
    recommended.sort_by_key(rank);
    others.sort_by(by_name);

    let mut all = default_entry;
    all.extend(recommended);
    all.extend(packages);
    all.extend(others);

    let current = current_images(env);
    let lock: Vec<String> = current_lock(env).into_iter().collect();
    for e in &mut all {
        e.current = is_current(env, e, &current);
        e.lock = is_current(env, e, &lock);
    }
    all
}

/// Die Liste als JSON für die Oberfläche.
pub fn catalog_json(entries: &[Entry]) -> String {
    serde_json::to_string(entries).unwrap_or_else(|_| "[]".to_string())
}

// ---------------------------------------------------------------------------------------------
// Was ist gerade gesetzt?

/// Pfad aus einem Wert, wie Plasma ihn ablegt: mit oder ohne `file://`, Sonderzeichen als `%XX`.
pub(crate) fn normalize(value: &str) -> String {
    let raw = value.strip_prefix("file://").unwrap_or(value);
    let bytes = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok());
            if let Some(v) = hex {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    let text = String::from_utf8_lossy(&out).into_owned();
    if text.len() > 1 { text.trim_end_matches('/').to_string() } else { text }
}

/// Die Bilder, die Plasma gerade als Desktop-Hintergrund zeigt (eines je Bildschirm), als Pfade.
pub fn current_images(env: &Env) -> Vec<String> {
    let Some(ini) = Ini::load(&env.config_home.join("plasma-org.kde.plasma.desktop-appletsrc")) else {
        return Vec::new();
    };
    let mut out: Vec<String> = ini.find_all("][Wallpaper][org.kde.image][General", "Image").into_iter().map(normalize).collect();
    out.dedup();
    out
}

/// Das Modul für Einzelbilder und das für Diashows.
pub const IMAGE_PLUGIN: &str = "org.kde.image";
/// siehe [`IMAGE_PLUGIN`]
pub const SLIDESHOW_PLUGIN: &str = "org.kde.slideshow";

/// Der Hintergrund einer Arbeitsfläche, wie er jetzt eingestellt ist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentDesktop {
    /// Bildschirm (Nummer bei Plasma)
    pub screen: String,
    /// Modul: Einzelbild, Diashow oder ein anderes
    pub plugin: String,
    /// Bild (Pfad), leer wenn keines eingetragen ist
    pub image: String,
    /// Ordner der Diashow (Pfade, durch Komma getrennt), leer ohne Diashow
    pub slide_paths: String,
    /// Wechsel der Diashow in Sekunden, 0 wenn nicht eingetragen
    pub slide_interval: u64,
}

/// Die Arbeitsflächen und ihr Hintergrund, nach Bildschirm sortiert.
pub fn current_desktops(env: &Env) -> Vec<CurrentDesktop> {
    let doc = std::fs::read_to_string(env.config_home.join("plasma-org.kde.plasma.desktop-appletsrc"))
        .map(|t| IniDoc::parse(&t)).unwrap_or_default();
    let mut out: Vec<CurrentDesktop> = crate::layout::desktops(&doc).into_iter().map(|d| {
        let main = format!("Containments][{}", d.id);
        let slides = format!("{main}][Wallpaper][{SLIDESHOW_PLUGIN}][General");
        CurrentDesktop {
            screen: d.screen,
            plugin: doc.get(&main, "wallpaperplugin").unwrap_or(IMAGE_PLUGIN).to_string(),
            image: doc.get(&format!("{main}][Wallpaper][{IMAGE_PLUGIN}][General"), "Image").map(normalize).unwrap_or_default(),
            slide_paths: doc.get(&slides, "SlidePaths").unwrap_or_default().to_string(),
            slide_interval: doc.get(&slides, "SlideInterval").and_then(|v| v.parse().ok()).unwrap_or(0),
        }
    }).collect();
    out.sort_by(|a, b| (a.screen.parse::<i64>().unwrap_or(i64::MAX), &a.screen).cmp(&(b.screen.parse::<i64>().unwrap_or(i64::MAX), &b.screen)));
    out
}

/// Das Bild auf dem Sperrbildschirm (Pfad), wenn dort ein Einzelbild eingestellt ist.
pub fn current_lock(env: &Env) -> Option<String> {
    let values = lock_values(env);
    if values.get("plugin").is_some_and(|p| p != IMAGE_PLUGIN) {
        return None;
    }
    values.get("image").map(|v| normalize(v)).filter(|v| !v.is_empty())
}

/// Der Hintergrund von Desktop und Sperrbildschirm in Worten, für den Kopf der Wallpaper-Seite:
/// „Desktop: MikOS Gipfel · Sperrbildschirm: small“. `entries` liefert die Namen bekannter Bilder.
pub fn describe_current(env: &Env, entries: &[Entry]) -> String {
    let name_of = |path: &str| -> String {
        let p = Path::new(path);
        entries.iter().find(|e| normalize(&e.path) == path).map(|e| e.name.clone())
            .or_else(|| {
                // ein Zuschnitt aus dem eigenen Ordner: der Name des Originals
                p.file_name().and_then(|n| parse_output_name(&n.to_string_lossy())).map(|(slug, _, _)| slug)
            })
            .or_else(|| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_else(|| path.to_string())
    };
    let slideshow = |paths: &str, secs: u64| {
        let folder = paths.split(',').next().map(|f| normalize(f.trim())).unwrap_or_default();
        let every = match secs {
            0 => String::new(),
            s if s % 86_400 == 0 => format!(", alle {} Tag(e)", s / 86_400),
            s if s % 3600 == 0 => format!(", alle {} Std.", s / 3600),
            s if s % 60 == 0 => format!(", alle {} Min.", s / 60),
            s => format!(", alle {s} s"),
        };
        format!("Diashow aus {}{every}", if folder.is_empty() { "?".to_string() } else { folder })
    };
    let desk_text = |d: &CurrentDesktop| match d.plugin.as_str() {
        IMAGE_PLUGIN if !d.image.is_empty() => name_of(&d.image),
        IMAGE_PLUGIN => "Vorgabe von Plasma".to_string(),
        SLIDESHOW_PLUGIN => slideshow(&d.slide_paths, d.slide_interval),
        other => format!("Modul „{other}“"),
    };
    let desktops = current_desktops(env);
    let mut texts: Vec<String> = desktops.iter().map(desk_text).collect();
    texts.dedup();
    let desk = match (texts.len(), desktops.len()) {
        (0, _) => "nicht erkannt".to_string(),
        (1, _) => texts.remove(0),
        _ => desktops.iter().enumerate().map(|(i, d)| format!("Bildschirm {} {}", i + 1, desk_text(d))).collect::<Vec<_>>().join(", "),
    };
    let values = lock_values(env);
    let lock = match values.get("plugin").map(String::as_str) {
        Some(SLIDESHOW_PLUGIN) => slideshow(values.get("slides").map(String::as_str).unwrap_or(""),
                                            values.get("interval").and_then(|v| v.parse().ok()).unwrap_or(0)),
        Some(p) if p != IMAGE_PLUGIN => format!("Modul „{p}“"),
        _ => current_lock(env).map(|i| name_of(&i)).unwrap_or_else(|| "Vorgabe von Plasma".to_string()),
    };
    format!("Desktop: {desk} · Sperrbildschirm: {lock}")
}

fn is_current(env: &Env, entry: &Entry, current: &[String]) -> bool {
    let own = normalize(&entry.path);
    let output_dir = env.wallpaper_output_dir();
    let slug = slug(&stem(Path::new(&entry.path)));
    current.iter().any(|c| {
        if *c == own {
            return true;
        }
        // ein Zuschnitt dieses Bildes aus dem eigenen Ordner
        let p = Path::new(c);
        entry.kind == Kind::Image
            && p.parent() == Some(output_dir.as_path())
            && p.file_name().and_then(|n| parse_output_name(&n.to_string_lossy())).is_some_and(|(s, _, _)| s == slug)
    })
}

// ---------------------------------------------------------------------------------------------
// Zuschnitt

/// Ausschnitt in Pixeln des Quellbilds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crop {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Der größte Ausschnitt des Quellbilds im Seitenverhältnis des Ziels.
///
/// Ist das Bild höher als nötig, bleibt die volle Breite und `offset` schiebt den Ausschnitt
/// zwischen oben (−1) und unten (1); ist es breiter, entsprechend zwischen links und rechts.
/// 0 ist die Mitte. Die Vorschau in der Oberfläche rechnet genauso.
pub fn crop_rect(source: (u32, u32), target: (u32, u32), offset: f64) -> Crop {
    let (sw, sh) = (source.0.max(1) as u64, source.1.max(1) as u64);
    let (tw, th) = (target.0.max(1) as u64, target.1.max(1) as u64);
    let offset = if offset.is_finite() { offset.clamp(-1.0, 1.0) } else { 0.0 };
    let place = |free: u64| -> u32 { ((free as f64) / 2.0 * (1.0 + offset)).round().clamp(0.0, free as f64) as u32 };
    if sh * tw >= sw * th {
        // höher als das Ziel: volle Breite
        let height = ((sw * th + tw / 2) / tw).clamp(1, sh);
        Crop { x: 0, y: place(sh - height), width: sw as u32, height: height as u32 }
    } else {
        let width = ((sh * tw + th / 2) / th).clamp(1, sw);
        Crop { x: place(sw - width), y: 0, width: width as u32, height: sh as u32 }
    }
}

/// Macht aus einem Namen einen Dateinamen-Teil: Buchstaben, Ziffern, `_` bleiben, alles andere wird `-`.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_alphanumeric() || c == '_' {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() { "bild".to_string() } else { out }
}

/// Datei für einen Zuschnitt: `<Name>-<Breite>x<Höhe>-<Lage>.png` im eigenen Wallpaper-Ordner.
///
/// Die Lage steht im Namen, weil Plasma ein Bild nicht neu lädt, wenn sich nur sein Inhalt ändert.
pub fn output_file(env: &Env, source: &Path, target: (u32, u32), offset: f64) -> PathBuf {
    let pct = (offset.clamp(-1.0, 1.0) * 100.0).round() as i32;
    let lage = format!("{}{:03}", if pct < 0 { 'm' } else { 'p' }, pct.abs());
    env.wallpaper_output_dir().join(format!("{}-{}x{}-{}.png", slug(&stem(source)), target.0, target.1, lage))
}

/// Zerlegt einen Dateinamen aus [`output_file`] in Name, Breite, Höhe.
fn parse_output_name(name: &str) -> Option<(String, u32, u32)> {
    let base = name.strip_suffix(".png")?;
    let (rest, lage) = base.rsplit_once('-')?;
    let mut chars = lage.chars();
    if !(lage.len() == 4 && matches!(chars.next(), Some('m' | 'p')) && chars.all(|c| c.is_ascii_digit())) {
        return None;
    }
    let (slug, size) = rest.rsplit_once('-')?;
    let (w, h) = size.split_once('x')?;
    Some((slug.to_string(), w.parse().ok()?, h.parse().ok()?))
}

/// Ältere Zuschnitte desselben Bildes, die nach dem Setzen von `keep` nicht mehr gebraucht werden.
/// Was „Rückgängig“ oder ein Profil noch braucht, bleibt.
pub fn stale_outputs(env: &Env, keep: &Path) -> Vec<PathBuf> {
    let Some((slug, _, _)) = keep.file_name().and_then(|n| parse_output_name(&n.to_string_lossy())) else {
        return Vec::new();
    };
    let used = in_use(env);
    sorted_children(&env.wallpaper_output_dir()).into_iter()
        .filter(|p| p != keep && p.is_file() && !used.contains(&p.to_string_lossy().into_owned()))
        .filter(|p| p.file_name().and_then(|n| parse_output_name(&n.to_string_lossy())).is_some_and(|(s, _, _)| s == slug))
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Setzen

/// Ein Schritt beim Setzen und sein Ergebnis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub label: &'static str,
    pub ok: bool,
    /// Fehlermeldung, leer bei Erfolg
    pub detail: String,
}

fn run_step(runner: &mut dyn Runner, label: &'static str, program: &str, args: &[&str], hint: &str) -> Step {
    let args: Vec<String> = args.iter().map(|a| (*a).to_string()).collect();
    match runner.run(program, &args) {
        Ok(out) if out.code == 0 => Step { label, ok: true, detail: String::new() },
        Ok(out) => {
            let last = out.text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
            let detail = match (last.is_empty(), hint.is_empty()) {
                (true, true) => format!("{program} meldet einen Fehler (Code {})", out.code),
                (true, false) => hint.to_string(),
                (false, true) => last,
                (false, false) => format!("{last} – {hint}"),
            };
            Step { label, ok: false, detail }
        }
        Err(e) => Step { label, ok: false, detail: e },
    }
}

/// Das Paket mit den dunklen Hintergründen, die zum Design passen (siehe [`HINTS`]).
pub const EXTRA_PACKAGE: &str = "archlinux-wallpaper";

/// Installiert [`EXTRA_PACKAGE`]. Dazu braucht es Verwalterrechte: `pkexec` fragt in einem eigenen
/// Fenster nach dem Passwort und startet dann `pacman`. Das Paket steht fest im Aufruf; von außen
/// kommt nichts hinein. Gibt Erfolg und einen Text für die Oberfläche zurück.
///
/// Bewusst ohne `-y`: Die Paketlisten nur für ein einzelnes Paket aufzufrischen, kann ein System
/// in einen halb aktualisierten Zustand bringen. Sind die Listen veraltet, schlägt das Laden fehl,
/// und die Meldung rät zum Aktualisieren.
pub fn install_extra(runner: &mut dyn Runner) -> (bool, String) {
    let args: Vec<String> = ["/usr/bin/pacman", "-S", "--needed", "--noconfirm", "--noprogressbar", EXTRA_PACKAGE]
        .iter().map(|a| (*a).to_string()).collect();
    match runner.run("pkexec", &args) {
        Err(why) => (false, format!("Das Installieren ließ sich nicht starten: {why}.")),
        Ok(out) if out.code == 0 => (true, format!("„{EXTRA_PACKAGE}“ ist installiert. Die neuen Wallpaper stehen jetzt in der Auswahl.")),
        // pkexec: 126 = Passwortabfrage geschlossen, 127 = Anmeldung nicht möglich oder abgelehnt
        Ok(out) if out.code == 126 => (false, "Abgebrochen – es wurde nichts installiert.".to_string()),
        Ok(out) if out.code == 127 => (false, "Die Anmeldung als Verwalter hat nicht geklappt – es wurde nichts installiert.".to_string()),
        Ok(out) => {
            let lines: Vec<&str> = out.text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
            let why = lines.iter().rev().find(|l| l.starts_with("error:") || l.starts_with("Fehler:")).or(lines.last())
                .map_or_else(|| format!("pacman meldet einen Fehler (Code {})", out.code), |l| (*l).to_string());
            (false, format!("„{EXTRA_PACKAGE}“ ließ sich nicht installieren: {why} – oft hilft es, zuerst das System zu aktualisieren (im Terminal: sudo pacman -Syu) und es dann noch einmal zu versuchen."))
        }
    }
}

/// Ein Bildschirm, ausgewählt über seine Lage (linke obere Ecke in logischen Pixeln, wie Qt und
/// Plasma sie angeben). Die Nummern, unter denen Plasma Bildschirme führt, kennt die Oberfläche
/// nicht; die Lage ist bei beiden dieselbe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenAt {
    pub x: i32,
    pub y: i32,
}

/// Skript für Plasma: setzt auf den Arbeitsflächen eines Bildschirms (oder allen) ein Modul und
/// dessen Einstellungen. `EINSTELLUNGEN` wird durch eine JSON-Liste aus [Gruppe, Schlüssel, Wert]
/// ersetzt, `MODUL` durch den Namen des Moduls, `LAGE` durch `{x, y}` oder `null` (alle).
const DESKTOP_SCRIPT: &str = r#"var modul = MODUL;
var werte = EINSTELLUNGEN;
var lage = LAGE;
var gesetzt = 0;
var alle = desktops();
for (var i = 0; i < alle.length; i++) {
    var d = alle[i];
    if (lage !== null) {
        var g = screenGeometry(d.screen);
        if (Math.abs(g.x - lage.x) > 2 || Math.abs(g.y - lage.y) > 2) { continue; }
    }
    d.wallpaperPlugin = modul;
    for (var j = 0; j < werte.length; j++) {
        d.currentConfigGroup = ["Wallpaper", modul, "General"];
        d.writeConfig(werte[j][0], werte[j][1]);
    }
    gesetzt++;
}
if (gesetzt === 0) { print("Kein Bildschirm an dieser Stelle gefunden."); }
"#;

fn desktop_script(plugin: &str, values: &[(&str, &str)], screen: Option<ScreenAt>) -> String {
    let list: Vec<[&str; 2]> = values.iter().map(|(k, v)| [*k, *v]).collect();
    let at = screen.map_or_else(|| "null".to_string(), |s| format!("{{\"x\": {}, \"y\": {}}}", s.x, s.y));
    // Die Werte (Pfade von Bildern und Ordnern) zuletzt einsetzen: Stünde in einem Pfad „LAGE“
    // oder „MODUL“, würde ein späteres Ersetzen sonst mitten in der Zeichenkette wirken.
    DESKTOP_SCRIPT.replace("MODUL", &serde_json::to_string(plugin).unwrap_or_default())
        .replace("LAGE", &at)
        .replace("EINSTELLUNGEN", &serde_json::to_string(&list).unwrap_or_default())
}

fn script_step(runner: &mut dyn Runner, label: &'static str, script: &str) -> Step {
    match crate::layout::evaluate_script(runner, script) {
        None => Step { label, ok: true, detail: String::new() },
        Some(detail) => Step { label, ok: false, detail },
    }
}

/// Setzt die Werte des Sperrbildschirms (Modul und dessen Einstellungen) mit `kwriteconfig6`.
fn lock_step(runner: &mut dyn Runner, plugin: &str, values: &[(&str, &str)]) -> Step {
    let mut calls: Vec<Vec<String>> = values.iter().map(|(key, value)| {
        ["--file", "kscreenlockerrc", "--group", "Greeter", "--group", "Wallpaper", "--group", plugin, "--group", "General",
         "--key", key, value].iter().map(|a| (*a).to_string()).collect()
    }).collect();
    calls.push(["--file", "kscreenlockerrc", "--group", "Greeter", "--key", "WallpaperPlugin", plugin].iter().map(|a| (*a).to_string()).collect());
    for args in &calls {
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let s = run_step(runner, "Sperrbildschirm", "kwriteconfig6", &refs, "");
        if !s.ok {
            return s;
        }
    }
    Step { label: "Sperrbildschirm", ok: true, detail: String::new() }
}

/// Setzt ein Wallpaper als Desktop-Hintergrund und/oder Sperrbildschirm.
///
/// `path` ist eine Bilddatei oder der Ordner eines Wallpaper-Pakets. Ohne `screen` gilt der
/// Hintergrund für alle Bildschirme (`plasma-apply-wallpaperimage`), sonst nur für den an dieser
/// Stelle (Skript-Schnittstelle von Plasma). Beides sind Einstellungen des Benutzers und brauchen
/// keine Systemrechte.
pub fn apply(runner: &mut dyn Runner, path: &str, kind: Kind, desktop: bool, lock: bool, screen: Option<ScreenAt>) -> Vec<Step> {
    let mut steps = Vec::new();
    let target = match kind {
        Kind::Package => format!("{}/", path.trim_end_matches('/')),
        Kind::Image => path.to_string(),
    };
    let value = match kind {
        Kind::Package => target.clone(),
        Kind::Image => format!("file://{target}"),
    };
    if desktop {
        steps.push(match screen {
            None => run_step(runner, "Desktop-Hintergrund", "plasma-apply-wallpaperimage", &[&target], "läuft eine Plasma-Sitzung?"),
            Some(at) => script_step(runner, "Desktop-Hintergrund", &desktop_script(IMAGE_PLUGIN, &[("Image", &value)], Some(at))),
        });
    }
    if lock {
        steps.push(lock_step(runner, IMAGE_PLUGIN, &[("Image", &value), ("PreviewImage", &value)]));
    }
    steps
}

/// Kürzester und längster Wechsel einer Diashow (Sekunden).
pub const SLIDE_INTERVALS: (u64, u64) = (10, 7 * 86_400);

/// Das erste Bild in einem Ordner (nach Namen), etwa als Vorschau einer Diashow.
pub fn first_image(folder: &Path) -> Option<PathBuf> {
    sorted_children(folder).into_iter().find(|p| p.is_file() && is_image(p))
}

/// Zahl der Bilder in einem Ordner (ohne Unterordner).
pub fn image_count(folder: &Path) -> usize {
    sorted_children(folder).into_iter().filter(|p| p.is_file() && is_image(p)).count()
}

/// Stellt eine Diashow ein: alle `interval` Sekunden ein anderes Bild aus `folder`, auf dem
/// Desktop (allen Bildschirmen oder dem an `screen`) und/oder dem Sperrbildschirm.
pub fn apply_slideshow(runner: &mut dyn Runner, folder: &Path, interval: u64, desktop: bool, lock: bool,
                       screen: Option<ScreenAt>) -> Result<Vec<Step>, String> {
    if !folder.is_dir() {
        return Err(format!("Den Ordner {} gibt es nicht.", folder.display()));
    }
    if image_count(folder) == 0 {
        return Err(format!("In {} liegen keine Bilder.", folder.display()));
    }
    let interval = interval.clamp(SLIDE_INTERVALS.0, SLIDE_INTERVALS.1).to_string();
    let dir = format!("{}/", folder.to_string_lossy().trim_end_matches('/'));
    let values = [("SlidePaths", dir.as_str()), ("SlideInterval", interval.as_str())];
    let mut steps = Vec::new();
    if desktop {
        steps.push(script_step(runner, "Desktop-Hintergrund", &desktop_script(SLIDESHOW_PLUGIN, &values, screen)));
    }
    if lock {
        steps.push(lock_step(runner, SLIDESHOW_PLUGIN, &values));
    }
    Ok(steps)
}

// ---------------------------------------------------------------------------------------------
// Rückgängig

/// Der Hintergrund vor dem letzten Setzen, für „Rückgängig“.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Previous {
    /// Zeitpunkt in Sekunden seit 1970
    pub time: u64,
    /// je Arbeitsfläche, wie sie war
    pub desktops: Vec<PreviousDesktop>,
    /// Sperrbildschirm: `plugin`, `image`, `preview`, `slides`, `interval` → Wert, wie er in der Datei stand
    /// (fehlt ein Eintrag, war der Wert nicht gesetzt)
    pub lock: BTreeMap<String, String>,
}

/// Eine Arbeitsfläche vor dem letzten Setzen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviousDesktop {
    /// Bildschirm
    pub screen: String,
    /// Modul des Hintergrunds (Bild, Diashow, Farbe …)
    pub plugin: String,
    /// Wert `Image` des Bild-Moduls, leer wenn keiner gesetzt war
    pub image: String,
    /// Ordner der Diashow (`SlidePaths`), leer wenn keiner eingetragen war
    #[serde(default)]
    pub slide_paths: String,
    /// Wechsel der Diashow in Sekunden (`SlideInterval`), leer wenn nicht eingetragen
    #[serde(default)]
    pub slide_interval: String,
}

/// Die Werte des Sperrbildschirms: Name, Gruppen in `kscreenlockerrc`, Schlüssel.
pub(crate) const LOCK_KEYS: [(&str, &[&str], &str); 5] = [
    ("plugin", &["Greeter"], "WallpaperPlugin"),
    ("image", &["Greeter", "Wallpaper", "org.kde.image", "General"], "Image"),
    ("preview", &["Greeter", "Wallpaper", "org.kde.image", "General"], "PreviewImage"),
    ("slides", &["Greeter", "Wallpaper", "org.kde.slideshow", "General"], "SlidePaths"),
    ("interval", &["Greeter", "Wallpaper", "org.kde.slideshow", "General"], "SlideInterval"),
];

fn previous_file(env: &Env) -> PathBuf {
    env.app_data().join("wallpaper-vorher.json")
}

/// Die Werte des Sperrbildschirms, wie sie jetzt in `kscreenlockerrc` stehen.
pub(crate) fn lock_values(env: &Env) -> BTreeMap<String, String> {
    let ini = Ini::load(&env.config_home.join("kscreenlockerrc")).unwrap_or_default();
    LOCK_KEYS.iter()
        .filter_map(|(name, groups, key)| ini.get(&groups.join("]["), key).map(|v| ((*name).to_string(), v.to_string())))
        .collect()
}

/// Die Aufrufe von `kwriteconfig6`, die den Sperrbildschirm von `current` auf `values` umstellen;
/// was in `values` fehlt, wird entfernt. Werte, die schon stimmen, bleiben unberührt.
pub(crate) fn lock_calls(values: &BTreeMap<String, String>, current: &BTreeMap<String, String>) -> Vec<Vec<String>> {
    LOCK_KEYS.iter().filter(|(name, _, _)| values.get(*name) != current.get(*name)).map(|(name, groups, key)| {
        let mut call = vec!["--file".to_string(), "kscreenlockerrc".to_string()];
        for g in *groups {
            call.extend(["--group".to_string(), (*g).to_string()]);
        }
        call.extend(["--key".to_string(), (*key).to_string()]);
        match values.get(*name) {
            Some(value) => call.push(value.clone()),
            None => call.push("--delete".to_string()),
        }
        call
    }).collect()
}

/// Hält den jetzigen Hintergrund für „Rückgängig“ fest. Scheitert das, wird trotzdem gesetzt.
pub fn remember(env: &Env, now: u64) {
    let doc = std::fs::read_to_string(env.config_home.join("plasma-org.kde.plasma.desktop-appletsrc"))
        .map(|t| IniDoc::parse(&t)).unwrap_or_default();
    let desktops = crate::layout::desktops(&doc).into_iter().map(|d| {
        let main = format!("Containments][{}", d.id);
        let slides = format!("{main}][Wallpaper][{SLIDESHOW_PLUGIN}][General");
        PreviousDesktop {
            screen: d.screen,
            plugin: doc.get(&main, "wallpaperplugin").unwrap_or(IMAGE_PLUGIN).to_string(),
            image: doc.get(&format!("{main}][Wallpaper][{IMAGE_PLUGIN}][General"), "Image").unwrap_or_default().to_string(),
            slide_paths: doc.get(&slides, "SlidePaths").unwrap_or_default().to_string(),
            slide_interval: doc.get(&slides, "SlideInterval").unwrap_or_default().to_string(),
        }
    }).collect();
    let _ = crate::store::write_json(&previous_file(env), &Previous { time: now, desktops, lock: lock_values(env) });
}

/// Der festgehaltene Hintergrund, falls es einen gibt.
pub fn previous(env: &Env) -> Option<Previous> {
    crate::store::read_json(&previous_file(env))
}

/// Die Bilder, die noch gebraucht werden: für „Rückgängig“ und in gesicherten Profilen.
fn in_use(env: &Env) -> HashSet<String> {
    let mut out: HashSet<String> = previous(env).into_iter()
        .flat_map(|p| p.desktops.into_iter().map(|d| d.image).chain(p.lock.into_values()))
        .map(|v| normalize(&v))
        .collect();
    out.extend(crate::profile::images(env).into_iter().map(|v| normalize(&v)));
    out
}

/// Skript für Plasma: je Arbeitsfläche das Bild wieder eintragen und das Modul zurückstellen. Die
/// Einstellungen anderer Module (etwa einer Diashow) hat das Setzen nicht angefasst; sie gelten
/// dann wieder. `VORHER` wird durch die Liste aus [`Previous::desktops`] ersetzt (als JSON).
const UNDO_SCRIPT: &str = r#"var vorher = VORHER;
var alle = desktops();
for (var i = 0; i < alle.length; i++) {
    var d = alle[i];
    for (var j = 0; j < vorher.length; j++) {
        var v = vorher[j];
        if (String(d.screen) !== v.screen) { continue; }
        if (v.image.length > 0) {
            d.currentConfigGroup = ["Wallpaper", "org.kde.image", "General"];
            d.writeConfig("Image", v.image);
        }
        if (v.slide_paths && v.slide_paths.length > 0) {
            d.currentConfigGroup = ["Wallpaper", "org.kde.slideshow", "General"];
            d.writeConfig("SlidePaths", v.slide_paths);
            if (v.slide_interval && v.slide_interval.length > 0) {
                d.writeConfig("SlideInterval", v.slide_interval);
            }
        }
        d.wallpaperPlugin = v.plugin;
        break;
    }
}
"#;

/// Holt den festgehaltenen Hintergrund zurück – Desktop und Sperrbildschirm – und verwirft ihn
/// danach. Gibt Erfolg und einen Text für die Oberfläche zurück.
pub fn undo(runner: &mut dyn Runner, env: &Env) -> (bool, String) {
    let Some(previous) = previous(env) else {
        return (false, "Es gibt kein vorheriges Wallpaper, das sich zurückholen ließe.".to_string());
    };
    if !previous.desktops.is_empty() {
        let list = serde_json::to_string(&previous.desktops).unwrap_or_else(|_| "[]".to_string());
        let script = UNDO_SCRIPT.replace("VORHER", &list);
        if let Some(why) = crate::layout::evaluate_script(runner, &script) {
            return (false, format!("Das vorherige Wallpaper ließ sich nicht zurückholen: {why}"));
        }
    }
    for call in lock_calls(&previous.lock, &lock_values(env)) {
        if let Ok(out) = runner.run("kwriteconfig6", &call) {
            if out.code != 0 {
                return (false, "Der Desktop-Hintergrund ist zurückgeholt, der Sperrbildschirm nicht (kwriteconfig6 meldet einen Fehler).".to_string());
            }
        } else {
            return (false, "Der Desktop-Hintergrund ist zurückgeholt, der Sperrbildschirm nicht (kwriteconfig6 fehlt).".to_string());
        }
    }
    let _ = std::fs::remove_file(previous_file(env));
    (true, "Das vorherige Wallpaper ist wieder gesetzt – auf dem Desktop und auf dem Sperrbildschirm.".to_string())
}

/// Das Ergebnis in einem Satz: ob alles geklappt hat, und der Text für die Anzeige.
pub fn summarize(name: &str, steps: &[Step]) -> (bool, String) {
    let done: Vec<&str> = steps.iter().filter(|s| s.ok).map(|s| s.label).collect();
    let failed: Vec<String> = steps.iter().filter(|s| !s.ok).map(|s| format!("{}: {}", s.label, s.detail)).collect();
    let mut text = String::new();
    if !done.is_empty() {
        text = format!("„{name}“ ist gesetzt als {}.", done.join(" und "));
    }
    if !failed.is_empty() {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&format!("Nicht geklappt – {}.", failed.join("; ")));
    }
    if steps.is_empty() {
        text = "Nichts ausgewählt: weder Desktop-Hintergrund noch Sperrbildschirm.".to_string();
    }
    (failed.is_empty() && !steps.is_empty(), text)
}

#[cfg(test)]
mod tests {
    #[test]
    fn script_keeps_paths_with_placeholder_words() {
        let path = "/home/anna/Bilder/LAGEPLAN MODUL EINSTELLUNGEN/\"x\".png";
        let script = super::desktop_script(super::IMAGE_PLUGIN, &[("Image", path)], Some(super::ScreenAt { x: 0, y: 0 }));
        let werte = script.lines().find(|l| l.starts_with("var werte = ")).unwrap();
        let json = werte.trim_start_matches("var werte = ").trim_end_matches(';');
        let parsed: Vec<[String; 2]> = serde_json::from_str(json).unwrap();
        assert_eq!(parsed[0][1], path, "der Pfad steht unverändert im Skript");
        assert!(script.contains("var lage = {\"x\": 0, \"y\": 0};"));
    }

    use super::*;
    use crate::run::RecordingRunner;
    use std::fs;

    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Self {
            let p = std::env::temp_dir().join(format!("mikos-cockpit-wp-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            Self(p)
        }
        fn write(&self, rel: &str, text: &str) -> PathBuf {
            let p = self.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, text).unwrap();
            p
        }
        fn env(&self) -> Env {
            let mut env = Env::with_dirs(self.0.join("home/.config"), vec![self.0.join("etc/xdg")],
                                         self.0.join("usr/share/mikos/defaults.conf"), self.0.join("etc/os-release"));
            env.data_dirs = vec![self.0.join("usr/share")];
            env.background_dirs = vec![self.0.join("usr/share/backgrounds")];
            env
        }
        fn s(&self, rel: &str) -> String { self.0.join(rel).to_string_lossy().into_owned() }
    }
    impl Drop for Dir {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    /// Ein MikOS-System mit dem Gipfel-Wallpaper, einem weiteren Paket und archlinux-wallpaper.
    fn system(name: &str) -> (Dir, Defaults) {
        let d = Dir::new(name);
        for size in ["3440x1440", "5120x1440", "3840x2160"] {
            d.write(&format!("usr/share/wallpapers/MikOS/contents/images/{size}.png"), "x");
        }
        d.write("usr/share/wallpapers/MikOS/metadata.json", r#"{"KPlugin":{"Authors":[{"Name":"MikOS"}],"Id":"MikOS","Name":"MikOS Gipfel"}}"#);
        d.write("usr/share/wallpapers/Next/contents/images/1920x1080.png", "x");
        d.write("usr/share/wallpapers/Next/contents/images/5120x2880.png", "x");
        d.write("usr/share/wallpapers/Next/metadata.json", r#"{"KPlugin":{"Authors":[{"Name":"KDE"}],"Name":"Next","Name[de]":"Nächstes"}}"#);
        d.write("usr/share/wallpapers/leer/metadata.json", "{}");
        for n in ["small", "geolanes", "awesome", "split"] {
            d.write(&format!("usr/share/backgrounds/archlinux/{n}.png"), "x");
        }
        d.write("usr/share/backgrounds/archlinux/liesmich.txt", "x");
        d.write("home/.local/share/wallpapers/Urlaub am See.jpg", "x");
        d.write("home/.local/share/wallpapers/mikos-cockpit/small-5120x1440-p000.png", "x");
        let defaults = Defaults::parse(&format!("WALLPAPER_NAME=\"MikOS Gipfel\"\nWALLPAPER_PATH=\"{}\"\n", d.s("usr/share/wallpapers/MikOS")));
        (d, defaults)
    }

    #[test]
    fn katalog_auf_mikos_gipfel_zuerst_dann_empfohlene_pakete_bilder() {
        let (d, defaults) = system("katalog");
        let c = catalog(&d.env(), Some(&defaults), (5120, 1440));
        let names: Vec<&str> = c.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["MikOS Gipfel", "small", "split", "geolanes", "Nächstes", "awesome", "Urlaub am See"]);
        let gipfel = &c[0];
        assert!(gipfel.is_default && gipfel.kind == Kind::Package);
        assert_eq!(gipfel.path, format!("{}/", d.s("usr/share/wallpapers/MikOS")));
        assert_eq!(gipfel.preview, d.s("usr/share/wallpapers/MikOS/contents/images/5120x1440.png"));
        assert_eq!(gipfel.description, "Standard-Wallpaper von MikOS");
        // nur einmal, obwohl der Ordner auch unter den Paketen liegt
        assert_eq!(c.iter().filter(|e| e.path.contains("/MikOS/")).count(), 1);
        let geolanes = c.iter().find(|e| e.name == "geolanes").unwrap();
        assert!(geolanes.recommended && geolanes.offset < 0.0 && geolanes.kind == Kind::Image);
        assert_eq!(c.iter().find(|e| e.name == "awesome").unwrap().description, "aus archlinux-wallpaper");
        assert_eq!(c.iter().find(|e| e.name == "Nächstes").unwrap().description, "Wallpaper-Paket von KDE");
        assert_eq!(c.iter().find(|e| e.name == "Urlaub am See").unwrap().description, "eigenes Bild");
        // eigene Zuschnitte und Ordner ohne Bilder tauchen nicht auf
        assert!(!c.iter().any(|e| e.path.contains("/wallpapers/mikos-cockpit/") || e.name == "leer"));
    }

    #[test]
    fn vorschau_eines_pakets_richtet_sich_nach_dem_bildschirm() {
        let (d, _) = system("vorschau");
        let pkg = d.0.join("usr/share/wallpapers/MikOS");
        let name = |t| best_package_image(&pkg, t).unwrap().file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(name((5120, 1440)), "5120x1440.png");
        assert_eq!(name((3440, 1440)), "3440x1440.png");
        assert_eq!(name((1920, 1080)), "3840x2160.png");
        assert_eq!(name((2560, 1600)), "3840x2160.png");
        // gleiches Seitenverhältnis: das größere
        assert_eq!(best_package_image(&d.0.join("usr/share/wallpapers/Next"), (2560, 1440)).unwrap().file_name().unwrap(), "5120x2880.png");
        assert!(best_package_image(&d.0.join("usr/share/wallpapers/leer"), (1, 1)).is_none());
        // ein Paket mit dunkler Fassung: in der dunklen Darstellung kommt das Bild von dort, sonst nicht
        d.write("usr/share/wallpapers/Next/contents/images_dark/1920x1080.png", "x");
        let next = d.0.join("usr/share/wallpapers/Next");
        assert!(best_package_image_in(&next, (1920, 1080), true).unwrap().ends_with("contents/images_dark/1920x1080.png"));
        assert!(best_package_image_in(&next, (1920, 1080), false).unwrap().ends_with("contents/images/5120x2880.png"));
        // ohne dunkle Fassung bleibt es bei der einen
        assert!(best_package_image_in(&pkg, (3840, 2160), true).unwrap().to_string_lossy().contains("/contents/images/"));
    }

    #[test]
    fn ohne_mikos_gibt_es_keinen_standard_eintrag() {
        let (d, _) = system("fremd");
        let c = catalog(&d.env(), None, (1920, 1080));
        assert!(!c.iter().any(|e| e.is_default));
        assert_eq!(c[0].name, "small");
        assert_eq!(c.iter().find(|e| e.path.contains("/MikOS/")).unwrap().description, "Wallpaper-Paket von MikOS");
    }

    #[test]
    fn erkennt_das_gesetzte_wallpaper() {
        let (d, defaults) = system("aktuell");
        let env = d.env();
        let current = |image: &str| {
            d.write("home/.config/plasma-org.kde.plasma.desktop-appletsrc",
                    &format!("[Containments][1][Wallpaper][org.kde.image][General]\nImage={image}\n[Containments][7][Wallpaper][org.kde.image][General]\nImage={image}\n"));
            catalog(&env, Some(&defaults), (5120, 1440)).into_iter().filter(|e| e.current).map(|e| e.name).collect::<Vec<_>>()
        };
        assert_eq!(current(&d.s("usr/share/wallpapers/MikOS/")), ["MikOS Gipfel"]);
        assert_eq!(current(&format!("file://{}", d.s("usr/share/wallpapers/Next"))), ["Nächstes"]);
        assert_eq!(current(&format!("file://{}", d.s("home/.local/share/wallpapers/Urlaub%20am%20See.jpg"))), ["Urlaub am See"]);
        // ein Zuschnitt aus dem eigenen Ordner gehört zu seinem Quellbild
        assert_eq!(current(&format!("file://{}", d.s("home/.local/share/wallpapers/mikos-cockpit/small-5120x1440-p000.png"))), ["small"]);
        assert_eq!(current(&d.s("home/.local/share/wallpapers/mikos-cockpit/geolanes-5120x1440-m045.png")), ["geolanes"]);
        assert!(current("/irgendwo/anders.png").is_empty());
    }

    #[test]
    fn pfade_wie_plasma_sie_ablegt() {
        assert_eq!(normalize("file:///a/b%20c/d.png"), "/a/b c/d.png");
        assert_eq!(normalize("/usr/share/wallpapers/MikOS/"), "/usr/share/wallpapers/MikOS");
        assert_eq!(normalize("/a/100%.png"), "/a/100%.png");
        assert_eq!(normalize("/a/%zz/ä%"), "/a/%zz/ä%");
        assert_eq!(normalize("file:///a/J%C3%B6rg.png"), "/a/Jörg.png");
    }

    #[test]
    fn ausschnitt_fuer_hohe_und_breite_bilder() {
        // 16:9 auf 32:9: volle Breite, halbe Höhe
        assert_eq!(crop_rect((5120, 2880), (5120, 1440), 0.0), Crop { x: 0, y: 720, width: 5120, height: 1440 });
        assert_eq!(crop_rect((5120, 2880), (5120, 1440), -1.0), Crop { x: 0, y: 0, width: 5120, height: 1440 });
        assert_eq!(crop_rect((5120, 2880), (5120, 1440), 1.0), Crop { x: 0, y: 1440, width: 5120, height: 1440 });
        // die Verschiebung des alten Skripts für „geolanes“: 320 Pixel nach oben bei 5120 Breite
        assert_eq!(crop_rect((5120, 2880), (5120, 1440), -0.45).y, 396);
        // kleineres Quellbild, gleiches Verhältnis: der Ausschnitt bleibt im Bild
        assert_eq!(crop_rect((3840, 2160), (5120, 1440), 0.0), Crop { x: 0, y: 540, width: 3840, height: 1080 });
        // breiter als das Ziel: volle Höhe, seitlich schieben
        assert_eq!(crop_rect((5120, 1440), (1920, 1080), 0.0), Crop { x: 1280, y: 0, width: 2560, height: 1440 });
        assert_eq!(crop_rect((5120, 1440), (1920, 1080), 1.0).x, 2560);
        // passt genau
        assert_eq!(crop_rect((1920, 1080), (3840, 2160), 0.7), Crop { x: 0, y: 0, width: 1920, height: 1080 });
        // unsinnige Eingaben
        assert_eq!(crop_rect((100, 100), (0, 0), f64::NAN), Crop { x: 0, y: 0, width: 100, height: 100 });
        assert_eq!(crop_rect((100, 50), (100, 50), 5.0), Crop { x: 0, y: 0, width: 100, height: 50 });
    }

    #[test]
    fn dateinamen_der_zuschnitte() {
        let (d, _) = system("namen");
        let env = d.env();
        let out = output_file(&env, Path::new("/x/Urlaub am See.jpg"), (5120, 1440), -0.444);
        assert_eq!(out, d.0.join("home/.local/share/wallpapers/mikos-cockpit/Urlaub-am-See-5120x1440-m044.png"));
        assert_eq!(output_file(&env, Path::new("/x/small.png"), (5120, 1440), 0.0).file_name().unwrap(), "small-5120x1440-p000.png");
        assert_eq!(output_file(&env, Path::new("/x/!!!.png"), (10, 20), 1.0).file_name().unwrap(), "bild-10x20-p100.png");
        assert_eq!(parse_output_name("Urlaub-am-See-5120x1440-m044.png"), Some(("Urlaub-am-See".to_string(), 5120, 1440)));
        assert_eq!(parse_output_name("small-5120x1440.png"), None);
        assert_eq!(parse_output_name("fremd.png"), None);
        // ältere Zuschnitte desselben Bildes werden gefunden, andere Bilder und fremde Dateien nicht
        d.write("home/.local/share/wallpapers/mikos-cockpit/small-3440x1440-p020.png", "x");
        d.write("home/.local/share/wallpapers/mikos-cockpit/small-2-5120x1440-p000.png", "x");
        d.write("home/.local/share/wallpapers/mikos-cockpit/notiz.txt", "x");
        let keep = d.0.join("home/.local/share/wallpapers/mikos-cockpit/small-5120x1440-m010.png");
        let stale: Vec<String> = stale_outputs(&env, &keep).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert_eq!(stale, ["small-3440x1440-p020.png", "small-5120x1440-p000.png"]);
    }

    #[test]
    fn setzen_ruft_die_plasma_werkzeuge_und_sonst_nichts() {
        let mut r = RecordingRunner::default();
        let steps = apply(&mut r, "/home/anna/.local/share/wallpapers/mikos-cockpit/small-5120x1440-p000.png", Kind::Image, true, true, None);
        assert!(steps.iter().all(|s| s.ok));
        assert_eq!(r.calls.len(), 4);
        assert_eq!(r.calls[0], ["plasma-apply-wallpaperimage", "/home/anna/.local/share/wallpapers/mikos-cockpit/small-5120x1440-p000.png"]);
        assert_eq!(r.calls[1].join(" "), "kwriteconfig6 --file kscreenlockerrc --group Greeter --group Wallpaper --group org.kde.image --group General --key Image file:///home/anna/.local/share/wallpapers/mikos-cockpit/small-5120x1440-p000.png");
        assert!(r.calls[2].join(" ").contains("--key PreviewImage file:///home/anna/"));
        assert_eq!(r.calls[3].join(" "), "kwriteconfig6 --file kscreenlockerrc --group Greeter --key WallpaperPlugin org.kde.image");
        // kein sudo, nichts am Anmeldebildschirm
        assert!(!r.calls.iter().flatten().any(|a| a.contains("sudo") || a.contains("pkexec") || a.contains("plasmalogin")));
        assert_eq!(summarize("small", &steps), (true, "„small“ ist gesetzt als Desktop-Hintergrund und Sperrbildschirm.".to_string()));
    }

    #[test]
    fn pakete_werden_als_ordner_gesetzt_und_nur_das_gewaehlte() {
        let mut r = RecordingRunner::default();
        let steps = apply(&mut r, "/usr/share/wallpapers/MikOS", Kind::Package, true, false, None);
        assert_eq!(r.calls, [vec!["plasma-apply-wallpaperimage".to_string(), "/usr/share/wallpapers/MikOS/".to_string()]]);
        assert_eq!(summarize("MikOS Gipfel", &steps).1, "„MikOS Gipfel“ ist gesetzt als Desktop-Hintergrund.");
        let mut r = RecordingRunner::default();
        apply(&mut r, "/usr/share/wallpapers/MikOS/", Kind::Package, false, true, None);
        assert_eq!(r.calls.len(), 3);
        assert!(r.calls[0].ends_with(&["Image".to_string(), "/usr/share/wallpapers/MikOS/".to_string()]));
        assert_eq!(summarize("x", &apply(&mut RecordingRunner::default(), "/x", Kind::Image, false, false, None)),
                   (false, "Nichts ausgewählt: weder Desktop-Hintergrund noch Sperrbildschirm.".to_string()));
    }

    #[test]
    fn fehler_werden_benannt() {
        let mut r = RecordingRunner { failing: vec![("plasma-apply-wallpaperimage".into(), "Fehler A\nAn error occurred\n\n".into())], ..Default::default() };
        let steps = apply(&mut r, "/x.png", Kind::Image, true, true, None);
        assert!(!steps[0].ok && steps[1].ok);
        let (ok, text) = summarize("x", &steps);
        assert!(!ok);
        assert_eq!(text, "„x“ ist gesetzt als Sperrbildschirm. Nicht geklappt – Desktop-Hintergrund: An error occurred – läuft eine Plasma-Sitzung?.");
        let mut r = RecordingRunner { missing: vec!["kwriteconfig6".into()], ..Default::default() };
        let steps = apply(&mut r, "/x.png", Kind::Image, false, true, None);
        assert_eq!(steps[0].detail, "„kwriteconfig6“ ist nicht installiert");
        assert_eq!(r.calls.len(), 1, "nach dem ersten Fehler keine weiteren Aufrufe");
    }

    #[test]
    fn zusatzpaket_installieren() {
        // genau ein Aufruf, mit festem Paketnamen und ohne Auffrischen der Paketlisten
        let mut r = RecordingRunner::default();
        let (ok, text) = install_extra(&mut r);
        assert!(ok && text.starts_with("„archlinux-wallpaper“ ist installiert."), "{text}");
        assert_eq!(r.calls, [["pkexec", "/usr/bin/pacman", "-S", "--needed", "--noconfirm", "--noprogressbar", "archlinux-wallpaper"]]);

        // pacman scheitert: die Fehlerzeile steht in der Meldung, nicht die letzte Zeile der Ausgabe
        let mut r = RecordingRunner { failing: vec![("pkexec".into(), "resolving dependencies...\nerror: failed retrieving file 'x.pkg.tar.zst' from mirror : 404\nwarning: failed to retrieve some files\n".into())], ..Default::default() };
        let (ok, text) = install_extra(&mut r);
        assert!(!ok && text.contains("error: failed retrieving file") && text.contains("sudo pacman -Syu"), "{text}");
        // pkexec fehlt
        let mut r = RecordingRunner { missing: vec!["pkexec".into()], ..Default::default() };
        assert_eq!(install_extra(&mut r), (false, "Das Installieren ließ sich nicht starten: „pkexec“ ist nicht installiert.".to_string()));

        // Passwortabfrage geschlossen oder Anmeldung abgelehnt: keine Fehlermeldung von pacman
        struct Code(i32);
        impl Runner for Code {
            fn run(&mut self, _: &str, _: &[String]) -> Result<crate::run::Output, String> {
                Ok(crate::run::Output { code: self.0, text: "Error executing command as another user: Request dismissed".into() })
            }
        }
        assert_eq!(install_extra(&mut Code(126)), (false, "Abgebrochen – es wurde nichts installiert.".to_string()));
        assert!(install_extra(&mut Code(127)).1.starts_with("Die Anmeldung als Verwalter"));
        assert!(install_extra(&mut Code(1)).1.contains("Request dismissed"));
    }

    #[test]
    fn rueckgaengig_holt_den_vorherigen_hintergrund() {
        let (d, _) = system("rueckgaengig");
        let env = d.env();
        let dir = "home/.local/share/wallpapers/mikos-cockpit";
        let old = d.write(&format!("{dir}/See-5120x1440-p000.png"), "x");
        d.write("home/.config/plasma-org.kde.plasma.desktop-appletsrc", &format!(
            "[Containments][1]\nactivityId=a\nlastScreen=0\nwallpaperplugin=org.kde.image\n\
             [Containments][1][Wallpaper][org.kde.image][General]\nImage=file://{}\n\
             [Containments][5]\nactivityId=a\nlastScreen=1\nwallpaperplugin=org.kde.slideshow\n\
             [Containments][9]\nlastScreen=0\nlocation=4\nplugin=org.kde.panel\n", old.display()));
        d.write("home/.config/kscreenlockerrc", "[Greeter]\nWallpaperPlugin=org.kde.image\n");
        assert!(previous(&env).is_none());
        let mut r = RecordingRunner::default();
        assert!(!undo(&mut r, &env).0, "ohne Festgehaltenes nichts zu tun");

        remember(&env, 42);
        let p = previous(&env).unwrap();
        assert_eq!(p.time, 42);
        assert_eq!(p.desktops, [
            PreviousDesktop { screen: "0".into(), plugin: "org.kde.image".into(), image: format!("file://{}", old.display()),
                              slide_paths: String::new(), slide_interval: String::new() },
            PreviousDesktop { screen: "1".into(), plugin: "org.kde.slideshow".into(), image: String::new(),
                              slide_paths: String::new(), slide_interval: String::new() },
        ]);
        assert_eq!(p.lock, BTreeMap::from([("plugin".to_string(), "org.kde.image".to_string())]));

        // ein neuer Zuschnitt desselben Bildes räumt den alten nicht weg, solange „Rückgängig“ ihn braucht
        let keep = d.0.join(format!("{dir}/See-5120x1440-m050.png"));
        assert!(stale_outputs(&env, &keep).is_empty());

        // inzwischen hat der Sperrbildschirm ein Bild bekommen
        d.write("home/.config/kscreenlockerrc", "[Greeter]\nWallpaperPlugin=org.kde.image\n[Greeter][Wallpaper][org.kde.image][General]\nImage=file:///neu.png\n");
        let (ok, text) = undo(&mut r, &env);
        assert!(ok, "{text}");
        let calls: Vec<String> = r.calls.iter().map(|c| c.join(" ")).collect();
        assert_eq!(calls.len(), 2, "{calls:?}");
        assert!(calls[0].starts_with("busctl --user call org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell evaluateScript s var vorher = [{"));
        assert!(calls[0].contains(&format!("\"image\":\"file://{}\"", old.display())));
        assert!(calls[0].contains("d.wallpaperPlugin = v.plugin;"));
        assert!(calls[1].ends_with("--key Image --delete"), "nur was sich geändert hat: {calls:?}");
        assert!(previous(&env).is_none(), "nach dem Zurückholen verbraucht");
        assert_eq!(stale_outputs(&env, &keep), [old]);

        // antwortet Plasma nicht, bleibt das Festgehaltene
        remember(&env, 43);
        let mut r = RecordingRunner { failing: vec![("busctl".into(), "keine Sitzung".into())], ..Default::default() };
        assert!(!undo(&mut r, &env).0);
        assert!(previous(&env).is_some());
    }

    #[test]
    fn einzelner_bildschirm_und_diashow() {
        let (d, _) = system("diashow");
        // ein Bild nur für den Bildschirm rechts oben: Skript an Plasma, mit der Lage
        let mut r = RecordingRunner::default();
        let steps = apply(&mut r, "/x/See.png", Kind::Image, true, false, Some(ScreenAt { x: 5120, y: 0 }));
        assert!(summarize("See", &steps).0);
        let call = r.calls[0].join(" ");
        assert!(call.starts_with("busctl --user call org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell evaluateScript s var modul = \"org.kde.image\";"), "{call}");
        assert!(call.contains("var werte = [[\"Image\",\"file:///x/See.png\"]];"), "{call}");
        assert!(call.contains("var lage = {\"x\": 5120, \"y\": 0};"), "{call}");
        assert_eq!(r.calls.len(), 1);
        // meldet Plasma, dass es dort keinen Bildschirm gibt, ist es ein Fehler
        let mut r = RecordingRunner::default();
        struct Antwort;
        impl Runner for Antwort {
            fn run(&mut self, _: &str, _: &[String]) -> Result<crate::run::Output, String> {
                Ok(crate::run::Output { code: 0, text: "s \"Kein Bildschirm an dieser Stelle gefunden.\"".into() })
            }
        }
        let steps = apply(&mut Antwort, "/x/See.png", Kind::Image, true, false, Some(ScreenAt { x: 1, y: 1 }));
        let (ok, text) = summarize("See", &steps);
        assert!(!ok && text.contains("Kein Bildschirm an dieser Stelle"), "{text}");

        // Diashow: Ordner prüfen, dann Desktop (alle) und Sperrbildschirm
        assert!(apply_slideshow(&mut r, &d.0.join("gibt-es-nicht"), 900, true, true, None).is_err());
        std::fs::create_dir_all(d.0.join("leer")).unwrap();
        assert!(apply_slideshow(&mut r, &d.0.join("leer"), 900, true, true, None).unwrap_err().contains("keine Bilder"));
        d.write("bilder/a.jpg", "x");
        d.write("bilder/notiz.txt", "x");
        assert_eq!(image_count(&d.0.join("bilder")), 1);
        let steps = apply_slideshow(&mut r, &d.0.join("bilder"), 5, true, true, None).unwrap();
        assert!(summarize("Diashow", &steps).0);
        let calls: Vec<String> = r.calls.iter().map(|c| c.join(" ")).collect();
        let folder = format!("{}/", d.0.join("bilder").display());
        assert!(calls[0].contains("var modul = \"org.kde.slideshow\";") && calls[0].contains("var lage = null;"), "{}", calls[0]);
        assert!(calls[0].contains(&format!("[\"SlidePaths\",\"{folder}\"],[\"SlideInterval\",\"10\"]")), "kürzester Wechsel 10 s: {}", calls[0]);
        assert_eq!(&calls[1..], [
            format!("kwriteconfig6 --file kscreenlockerrc --group Greeter --group Wallpaper --group org.kde.slideshow --group General --key SlidePaths {folder}"),
            "kwriteconfig6 --file kscreenlockerrc --group Greeter --group Wallpaper --group org.kde.slideshow --group General --key SlideInterval 10".to_string(),
            "kwriteconfig6 --file kscreenlockerrc --group Greeter --key WallpaperPlugin org.kde.slideshow".to_string(),
        ]);
    }

    #[test]
    fn stand_von_desktop_und_sperrbildschirm_in_worten() {
        let (d, defaults) = system("worte");
        let env = d.env();
        let gipfel = d.s("usr/share/wallpapers/MikOS");
        d.write("home/.config/plasma-org.kde.plasma.desktop-appletsrc", &format!(
                "[Containments][1]\nactivityId=a\nlastScreen=0\nwallpaperplugin=org.kde.image\n\
                 [Containments][1][Wallpaper][org.kde.image][General]\nImage={gipfel}/\n\
                 [Containments][2]\nactivityId=a\nlastScreen=1\nwallpaperplugin=org.kde.slideshow\n\
                 [Containments][2][Wallpaper][org.kde.slideshow][General]\nSlidePaths=/home/anna/Bilder/\nSlideInterval=900\n"));
        let desks = current_desktops(&env);
        assert_eq!(desks.len(), 2);
        assert_eq!((desks[1].plugin.as_str(), desks[1].slide_paths.as_str(), desks[1].slide_interval), ("org.kde.slideshow", "/home/anna/Bilder/", 900));
        let entries = catalog(&env, Some(&defaults), (1920, 1080));
        assert_eq!(describe_current(&env, &entries),
                   "Desktop: Bildschirm 1 MikOS Gipfel, Bildschirm 2 Diashow aus /home/anna/Bilder, alle 15 Min. · Sperrbildschirm: Vorgabe von Plasma");
        d.write("home/.config/kscreenlockerrc", &format!("[Greeter][Wallpaper][org.kde.image][General]\nImage=file://{gipfel}/\n"));
        let entries = catalog(&env, Some(&defaults), (1920, 1080));
        let gipfel_entry = entries.iter().find(|e| e.is_default).unwrap();
        assert!(gipfel_entry.lock, "auf dem Sperrbildschirm erkannt");
        assert!(describe_current(&env, &entries).ends_with("Sperrbildschirm: MikOS Gipfel"), "{}", describe_current(&env, &entries));
    }
}
