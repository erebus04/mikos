//! Kleine Zeichnungen für die neun Einstellungen der Übersicht: was sich aus den installierten
//! Dateien über eine Einstellung ablesen lässt – das Vorschaubild eines Globalen Designs, die Farben
//! eines Farbschemas, Plasma-Stils, Kvantum- oder GTK-Themes, ein paar Symbole aus dem Icon-Theme.
//! Was sich nicht ablesen lässt (Anwendungsstil, Mauszeiger, Fensterrahmen), zeichnet die
//! Oberfläche schematisch in den Farben des Farbschemas.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use crate::ini::Ini;
use crate::overview::Row;
use crate::{accent, theme, Env};

/// Farben für eine Zeichnung, als `#rrggbb`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Palette {
    /// Fensterhintergrund
    pub window: String,
    /// Hintergrund von Listen und Feldern
    pub view: String,
    /// Text
    pub text: String,
    /// Auswahl und Akzent
    pub accent: String,
    /// Kopfbereich oder Knopf
    pub header: String,
}

impl From<theme::Colors> for Palette {
    fn from(c: theme::Colors) -> Self {
        Self { window: c.window, view: c.view, text: c.text, accent: c.accent, header: c.header }
    }
}

/// Die Zeichnung einer Einstellung.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sketch {
    /// Kennung der Einstellung wie in der Übersicht
    pub id: &'static str,
    /// Vorschaubild (Bilddatei), leer wenn es keines gibt
    pub image: String,
    /// Farben; `None`, wenn sich keine ablesen lassen
    pub colors: Option<Palette>,
    /// Stammen die Farben aus dem Bestandteil selbst (`true`) oder ersatzweise aus dem Farbschema?
    pub own_colors: bool,
    /// bis zu vier Symbole aus dem Icon-Theme (Bilddateien)
    pub icons: Vec<String>,
}

/// Symbole, die das Icon-Theme in der Zeichnung zeigt (in dieser Reihenfolge).
const SAMPLE_ICONS: [&str; 4] = ["folder", "user-trash", "utilities-terminal", "preferences-system"];

/// `#rrggbb` aus einer Farbangabe in CSS oder Kvantum: `#rgb`, `#rrggbb`, `#rrggbbaa`, `rgb(…)`, `rgba(…)`.
fn css_color(value: &str) -> Option<String> {
    let v = value.trim().trim_end_matches(';').trim();
    if let Some(hex) = v.strip_prefix('#') {
        if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        return match hex.len() {
            3 => Some(hex.chars().flat_map(|c| [c, c]).collect::<String>()).map(|h| format!("#{}", h.to_lowercase())),
            6 | 8 => Some(format!("#{}", hex[..6].to_lowercase())),
            _ => None,
        };
    }
    let inner = v.strip_prefix("rgba(").or_else(|| v.strip_prefix("rgb("))?.strip_suffix(')')?;
    let parts: Vec<u8> = inner.split(',').take(3).map(|p| p.trim().parse::<f64>().ok().map(|n| n.round().clamp(0.0, 255.0) as u8))
        .collect::<Option<_>>()?;
    match parts[..] {
        [r, g, b] => Some(format!("#{r:02x}{g:02x}{b:02x}")),
        _ => None,
    }
}

/// Farben eines Kvantum-Themes aus seiner `.kvconfig`.
pub fn kvantum_palette(text: &str) -> Option<Palette> {
    let ini = Ini::parse(text);
    let get = |key: &str| ini.get("GeneralColors", key).and_then(css_color);
    let window = get("window.color")?;
    Some(Palette {
        view: get("base.color").unwrap_or_else(|| window.clone()),
        text: get("text.color").or_else(|| get("window.text.color"))?,
        accent: get("highlight.color")?,
        header: get("button.color").unwrap_or_else(|| window.clone()),
        window,
    })
}

/// Farben eines GTK-Themes aus seiner `gtk.css` (die öffentlichen Farben `@define-color theme_…`).
pub fn gtk_palette(css: &str) -> Option<Palette> {
    let mut found: BTreeMap<&str, String> = BTreeMap::new();
    for line in css.lines() {
        let Some(rest) = line.trim().strip_prefix("@define-color ") else { continue };
        let Some((name, value)) = rest.split_once(char::is_whitespace) else { continue };
        if let Some(color) = css_color(value) {
            found.entry(name).or_insert(color);
        }
    }
    let window = found.get("theme_bg_color")?.clone();
    Some(Palette {
        view: found.get("theme_base_color").cloned().unwrap_or_else(|| window.clone()),
        text: found.get("theme_fg_color")?.clone(),
        accent: found.get("theme_selected_bg_color")?.clone(),
        header: found.get("theme_unfocused_bg_color").cloned().unwrap_or_else(|| window.clone()),
        window,
    })
}

/// Sucht im Ordner eines Icon-Themes Bilder für [`SAMPLE_ICONS`]: bevorzugt skalierbare, dann
/// große, zuletzt kleine und einfarbige. Verknüpfte Ordner werden mit durchsucht (Colloid verweist
/// in den dunklen Fassungen auf die hellen), höchstens vier Ebenen tief und jeder Ordner nur einmal.
pub fn sample_icons(theme_dir: &Path) -> Vec<String> {
    // Name → (Rang, Pfad); kleinerer Rang ist besser
    let mut best: BTreeMap<&str, (u32, String)> = BTreeMap::new();
    let mut seen = std::collections::HashSet::new();
    let mut stack = vec![(theme_dir.to_path_buf(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        if !seen.insert(std::fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone())) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if depth < 4 {
                    stack.push((path, depth + 1));
                }
                continue;
            }
            let (Some(stem), Some(ext)) = (path.file_stem().and_then(|s| s.to_str()), path.extension().and_then(|e| e.to_str())) else {
                continue;
            };
            let Some(name) = SAMPLE_ICONS.iter().find(|n| **n == stem) else { continue };
            if !path.is_file() {
                continue;
            }
            let dir_text = dir.to_string_lossy();
            // Größe aus dem Ordnernamen ("48", "48x48", "scalable" = keine)
            let size = dir_text.rsplit('/').find_map(|part| part.split('x').next().and_then(|n| n.parse::<u32>().ok()));
            let vector = matches!(ext, "svg" | "svgz");
            let rank = match size {
                _ if dir_text.contains("symbolic") => 900,
                Some(s) if s < 32 => 800 + (32 - s),
                None if vector => 0,
                Some(_) if vector => 10,
                Some(s) if ext == "png" => 100 + (512 - s.min(512)),
                _ => 2000,
            };
            if best.get(*name).is_none_or(|(r, _)| rank < *r) {
                best.insert(name, (rank, path.to_string_lossy().into_owned()));
            }
        }
    }
    SAMPLE_ICONS.iter().filter_map(|n| best.get(n).map(|(_, p)| p.clone())).collect()
}

/// Wie [`sample_icons`], aber je Ordner nur einmal gesucht: Die Übersicht liest sich bei jedem
/// Hervorholen des Fensters neu ein, und ein großes Icon-Theme hat Tausende Dateien. Was in der
/// Liste steht, wird beim Lesen noch einmal auf Vorhandensein geprüft.
fn cached_sample_icons(theme_dir: &Path) -> Vec<String> {
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<BTreeMap<std::path::PathBuf, Vec<String>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(BTreeMap::new()));
    let mut map = cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(found) = map.get(theme_dir).filter(|list| list.iter().all(|p| Path::new(p).is_file())) {
        return found.clone();
    }
    let found = sample_icons(theme_dir);
    map.insert(theme_dir.to_path_buf(), found.clone());
    found
}

fn kvantum_file(env: &Env, name: &str) -> Option<std::path::PathBuf> {
    let mut roots = vec![env.config_home.join("Kvantum")];
    roots.extend(theme::data_roots(env).into_iter().map(|d| d.join("Kvantum")));
    roots.iter().find_map(|root| {
        std::fs::read_dir(root).into_iter().flatten().flatten()
            .map(|dir| dir.path().join(format!("{name}.kvconfig")))
            .find(|p| p.is_file())
    })
}

/// Die Zeichnungen für die Zeilen der Übersicht (dieselbe Reihenfolge).
pub fn for_rows(env: &Env, rows: &[Row]) -> Vec<Sketch> {
    let value = |id: &str| rows.iter().find(|r| r.id == id).map(|r| r.current.clone()).unwrap_or_default();
    // die Farben des Farbschemas mit der geltenden Akzentfarbe – Ersatz für alles ohne eigene Farben
    let scheme: Option<Palette> = theme::scheme_colors(env, &value("color-scheme")).map(|mut c| {
        if let Some(a) = accent::current(env) {
            c.accent = a;
        }
        c.into()
    });
    let plain = |v: &str| !v.is_empty() && !v.contains(['/', '\\']) && !v.starts_with('.');
    rows.iter().map(|row| {
        let v = row.current.as_str();
        let mut sketch = Sketch { id: row.id, image: String::new(), colors: None, own_colors: false, icons: Vec::new() };
        let own: Option<Palette> = match row.id {
            "look-and-feel" if plain(v) => {
                sketch.image = theme::find_in_data(env, &format!("plasma/look-and-feel/{v}"))
                    .map(|dir| theme::global_preview(&dir)).unwrap_or_default();
                None
            }
            "color-scheme" => scheme.clone(),
            // ein Plasma-Stil ohne eigene Farben folgt dem Farbschema
            "plasma-theme" if plain(v) => theme::find_in_data(env, &format!("plasma/desktoptheme/{v}/colors"))
                .and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| theme::parse_colors(&t)).map(Palette::from),
            "kvantum" if plain(v) => kvantum_file(env, v).and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| kvantum_palette(&t)),
            "gtk-theme" if plain(v) => ["gtk-3.0/gtk.css", "gtk-4.0/gtk.css"].iter()
                .find_map(|f| theme::find_in_data(env, &format!("themes/{v}/{f}")))
                .and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| gtk_palette(&t)),
            "icons" if plain(v) => {
                sketch.icons = theme::find_in_data(env, &format!("icons/{v}/index.theme"))
                    .and_then(|f| f.parent().map(cached_sample_icons)).unwrap_or_default();
                None
            }
            _ => None,
        };
        sketch.own_colors = own.is_some() && row.id != "color-scheme";
        sketch.colors = own.or_else(|| scheme.clone());
        sketch
    }).collect()
}

/// Als JSON für die Oberfläche.
pub fn json(sketches: &[Sketch]) -> String {
    serde_json::to_string(sketches).unwrap_or_else(|_| "[]".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Overview;
    use std::fs;

    #[test]
    fn farben_aus_css_und_kvantum() {
        assert_eq!(css_color("#ABC").as_deref(), Some("#aabbcc"));
        assert_eq!(css_color("#242932ff").as_deref(), Some("#242932"));
        assert_eq!(css_color(" rgba(36, 41, 50, 0.9);").as_deref(), Some("#242932"));
        assert_eq!(css_color("mix(#fff, #000, 0.5)"), None);
        let kv = kvantum_palette("[GeneralColors]\nwindow.color=#242932\nbase.color=#1e222a\ntext.color=#d8dee9\nhighlight.color=#6cb4ee\nbutton.color=#2e3440\n").unwrap();
        assert_eq!((kv.window.as_str(), kv.view.as_str(), kv.accent.as_str(), kv.header.as_str()), ("#242932", "#1e222a", "#6cb4ee", "#2e3440"));
        let gtk = gtk_palette("/* x */\n@define-color theme_fg_color #D8DEE9;\n@define-color theme_bg_color rgb(36,41,50);\n\
                               @define-color theme_selected_bg_color #6cb4ee;\n@define-color theme_bg_color #ffffff;\n").unwrap();
        assert_eq!((gtk.window.as_str(), gtk.text.as_str(), gtk.accent.as_str()), ("#242932", "#d8dee9", "#6cb4ee"), "die erste Angabe gilt");
        assert!(gtk_palette("body { color: red; }").is_none());
    }

    #[test]
    fn zeichnungen_aus_den_installierten_dateien() {
        let root = std::env::temp_dir().join(format!("desktop-studio-sketch-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home/anna/.config");
        let share = root.join("usr/share");
        fs::create_dir_all(&config).unwrap();
        let mut env = Env::with_dirs(config.clone(), Vec::new(), root.join("defaults.conf"), root.join("os-release"));
        env.data_dirs = vec![share.clone()];
        let write = |rel: &str, text: &str| {
            let p = share.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        };
        write("color-schemes/Nacht.colors", "[Colors:Window]\nBackgroundNormal=36,41,50\nForegroundNormal=216,222,233\n[Colors:Selection]\nBackgroundNormal=108,180,238\n");
        write("plasma/look-and-feel/org.mikos.desktop/contents/previews/preview.png", "bild");
        write("plasma/desktoptheme/Frost/metadata.json", "{}");
        write("Kvantum/Frost/FrostDark.kvconfig", "[GeneralColors]\nwindow.color=#1e222a\ntext.color=#eceff4\nhighlight.color=#88c0d0\n");
        write("themes/Gtk-Nacht/gtk-3.0/gtk.css", "@define-color theme_bg_color #111111;\n@define-color theme_fg_color #eeeeee;\n@define-color theme_selected_bg_color #222222;\n");
        write("icons/Eis/index.theme", "");
        write("icons/Eis/places/16/folder.svg", "klein");
        write("icons/Eis/places/scalable/folder.svg", "gross");
        write("icons/Eis/places/scalable/folder-symbolic.svg", "nein");
        write("icons/Eis/apps/48/utilities-terminal.png", "png");
        write("icons/Eis/apps/128/utilities-terminal.png", "png");
        write("icons/Eis/apps/22/preferences-system.svg", "klein");
        // wie bei Colloid: die skalierbaren Symbole liegen in einem verknüpften Ordner
        write("icons/Eis-Hell/apps/scalable/preferences-system.svg", "gross");
        std::os::unix::fs::symlink(share.join("icons/Eis-Hell/apps/scalable"), share.join("icons/Eis/apps/scalable")).unwrap();
        fs::write(config.join("kdeglobals"), "[General]\nColorScheme=Nacht\nAccentColor=191,97,106\n[Icons]\nTheme=Eis\n\
                                              [KDE]\nLookAndFeelPackage=org.mikos.desktop\nwidgetStyle=kvantum\n").unwrap();
        fs::write(config.join("plasmarc"), "[Theme]\nname=Frost\n").unwrap();
        fs::create_dir_all(config.join("Kvantum")).unwrap();
        fs::write(config.join("Kvantum/kvantum.kvconfig"), "[General]\ntheme=FrostDark\n").unwrap();
        fs::create_dir_all(config.join("gtk-3.0")).unwrap();
        fs::write(config.join("gtk-3.0/settings.ini"), "[Settings]\ngtk-theme-name=Gtk-Nacht\n").unwrap();

        let overview = Overview::read(&env);
        let sketches = for_rows(&env, &overview.rows);
        assert_eq!(sketches.len(), overview.rows.len());
        let get = |id: &str| sketches.iter().find(|s| s.id == id).unwrap();
        assert!(get("look-and-feel").image.ends_with("org.mikos.desktop/contents/previews/preview.png"));
        let scheme = get("color-scheme").colors.as_ref().unwrap();
        assert_eq!((scheme.window.as_str(), scheme.accent.as_str()), ("#242932", "#bf616a"), "mit der eigenen Akzentfarbe");
        // ein Plasma-Stil ohne eigene Farben folgt dem Farbschema
        assert!(!get("plasma-theme").own_colors);
        assert_eq!(get("plasma-theme").colors.as_ref().unwrap().window, "#242932");
        assert!(get("kvantum").own_colors);
        assert_eq!(get("kvantum").colors.as_ref().unwrap().accent, "#88c0d0");
        assert_eq!(get("gtk-theme").colors.as_ref().unwrap().window, "#111111");
        let icons = &get("icons").icons;
        assert_eq!(icons.len(), 3, "{icons:?}");
        assert!(icons[0].ends_with("places/scalable/folder.svg"));
        assert!(icons[1].ends_with("apps/128/utilities-terminal.png"));
        assert!(icons[2].ends_with("Eis/apps/scalable/preferences-system.svg"), "{icons:?}");
        // ohne eigene Daten: die Farben des Farbschemas
        assert_eq!(get("cursor").colors.as_ref().unwrap().window, "#242932");
        assert!(get("cursor").image.is_empty() && get("cursor").icons.is_empty());
        let _ = fs::remove_dir_all(root);
    }
}
