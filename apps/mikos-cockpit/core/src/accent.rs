//! Akzentfarbe: die Farbe für Auswahl, Markierungen und Knöpfe – unabhängig vom Theme wählbar.
//!
//! Drei Stellen tragen die Akzentfarbe:
//!
//! 1. **Plasma und KDE-Programme** nehmen sie aus dem Farbschema. Plasma rechnet eine gewählte
//!    Akzentfarbe selbst hinein (`plasma-apply-colorscheme --accent-color`); damit sie einen
//!    späteren Wechsel des Farbschemas übersteht, steht sie zusätzlich in `kdeglobals`
//!    (`[General] AccentColor`) – dort liest Plasma sie beim nächsten Anwenden.
//! 2. **Qt-Programme** zeichnet Breeze, das dem Farbschema folgt – dafür ist nichts weiter zu tun.
//!    (Bis 0.32 erzeugte MikOS Cockpit für Vorgaben mit Kvantum ein eigenes Kvantum-Theme; seit 0.33 gibt
//!    es Kvantum in der App nicht mehr.)
//! 3. **GTK-Programme und die Ordner der Icons** haben die Farbe der Vorgaben fest eingebaut und
//!    bleiben, wie sie sind.

use serde::Serialize;

use crate::ini::Ini;
use crate::run::Runner;
use crate::{theme, Defaults, Env};

/// Vorschläge: die beiden MikOS-Blau (Eisblau der dunklen, Dunkelblau der hellen Darstellung)
/// und Farben der Nord-Palette. Die Farbe der Vorgaben steht in der Auswahl vorn.
const PRESETS: [(&str, &str); 9] = [
    ("Eisblau", "#6cb4ee"), ("Dunkelblau", "#3f6fb5"), ("Frost", "#88c0d0"), ("Tiefblau", "#5e81ac"), ("Rot", "#bf616a"),
    ("Orange", "#d08770"), ("Gelb", "#ebcb8b"), ("Grün", "#a3be8c"), ("Violett", "#b48ead"),
];

/// Ein Vorschlag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Preset {
    pub name: String,
    /// `#rrggbb`
    pub color: String,
}

/// Der Stand für die Oberfläche.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Accent {
    /// die geltende Akzentfarbe als `#rrggbb`; leer, wenn sie sich nicht ermitteln lässt
    pub current: String,
    /// die Farbe ohne eigene Wahl: die der MikOS-Vorgaben, sonst die des Farbschemas
    pub default: String,
    /// Ist eine eigene Farbe gewählt?
    pub custom: bool,
    /// die Farbe der Vorgaben und die Vorschläge
    pub presets: Vec<Preset>,
}

/// `#rrggbb` (auch mit Großbuchstaben) als Rot, Grün, Blau.
pub fn parse(color: &str) -> Option<(u8, u8, u8)> {
    let hex = color.strip_prefix('#').filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let part = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some((part(0)?, part(2)?, part(4)?))
}

fn hex((r, g, b): (u8, u8, u8)) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Farbwert, wie KDE ihn ablegt (`r,g,b`), als `#rrggbb`.
fn from_kde(value: &str) -> Option<String> {
    let mut parts = value.split(',').map(|p| p.trim().parse::<u8>());
    let rgb = (parts.next()?.ok()?, parts.next()?.ok()?, parts.next()?.ok()?);
    Some(hex(rgb))
}

/// Die eigene Akzentfarbe aus `kdeglobals`, wenn eine gewählt ist.
pub(crate) fn chosen(env: &Env) -> Option<String> {
    Ini::load(&env.config_home.join("kdeglobals")).and_then(|ini| ini.get("General", "AccentColor").and_then(from_kde))
}

fn current_scheme(env: &Env) -> String {
    crate::Overview::read(env).rows.into_iter().find(|r| r.id == "color-scheme").map(|r| r.current).unwrap_or_default()
}

/// Die Farbe ohne eigene Wahl: die der Vorgaben für die geltende Darstellung.
fn default_color(env: &Env, defaults: Option<&Defaults>) -> String {
    let light = crate::overview::is_light(env, defaults);
    defaults.and_then(|d| crate::overview::expected_value(d, "ACCENT_COLOR", light)).and_then(parse).map(hex)
        .or_else(|| theme::scheme_colors(env, &current_scheme(env)).map(|c| c.accent))
        .unwrap_or_default()
}

/// Die geltende Akzentfarbe: die eigene, sonst die des eingestellten Farbschemas.
pub fn current(env: &Env) -> Option<String> {
    chosen(env).or_else(|| theme::scheme_colors(env, &current_scheme(env)).map(|c| c.accent))
}

/// Der Stand für die Oberfläche.
pub fn state(env: &Env, defaults: Option<&Defaults>) -> Accent {
    let default = default_color(env, defaults);
    let chosen = chosen(env);
    let mut presets = Vec::new();
    if !default.is_empty() {
        let name = match (defaults.is_some(), PRESETS.iter().find(|(_, c)| *c == default)) {
            (true, Some((name, _))) => format!("{name} (Vorgabe)"),
            (true, None) => "Vorgabe".to_string(),
            (false, _) => "Farbschema".to_string(),
        };
        presets.push(Preset { name, color: default.clone() });
    }
    presets.extend(PRESETS.iter().filter(|(_, c)| *c != default).map(|(n, c)| Preset { name: (*n).to_string(), color: (*c).to_string() }));
    Accent {
        custom: chosen.as_ref().is_some_and(|c| *c != default),
        current: chosen.or_else(|| current(env)).unwrap_or_default(),
        default,
        presets,
    }
}

/// Als JSON für die Oberfläche.
pub fn state_json(env: &Env, defaults: Option<&Defaults>) -> String {
    serde_json::to_string(&state(env, defaults)).unwrap_or_else(|_| "{}".to_string())
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| (*a).to_string()).collect()
}

fn run(runner: &mut dyn Runner, program: &str, list: &[&str]) -> Option<String> {
    match runner.run(program, &args(list)) {
        Err(e) => Some(e),
        Ok(out) if out.code != 0 => {
            let line = out.text.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("");
            Some(if line.is_empty() { format!("„{program}“ meldet den Rückgabewert {}", out.code) } else { line.to_string() })
        }
        Ok(_) => None,
    }
}

/// Setzt die Akzentfarbe. Gibt Erfolg und einen Text für die Oberfläche zurück.
pub fn apply(runner: &mut dyn Runner, _env: &Env, _defaults: Option<&Defaults>, color: &str) -> (bool, String) {
    let Some(rgb) = parse(color) else {
        return (false, "Das ist keine Farbe in der Form #rrggbb.".to_string());
    };
    let color = hex(rgb);
    // 1. für Plasma festhalten und sofort einrechnen
    let kde = format!("{},{},{}", rgb.0, rgb.1, rgb.2);
    if let Some(why) = run(runner, "kwriteconfig6", &["--file", "kdeglobals", "--group", "General", "--key", "AccentColor", &kde])
        .or_else(|| run(runner, "plasma-apply-colorscheme", &["--accent-color", &color]))
    {
        return (false, format!("Die Akzentfarbe ließ sich nicht setzen: {why}"));
    }
    (true, format!("Die Akzentfarbe ist jetzt {color}. Plasma, KDE- und Qt-Programme zeigen sie sofort. GTK-Programme und die Ordner-Icons bleiben, wie sie sind."))
}

/// Nimmt die eigene Akzentfarbe zurück: Es gilt wieder die Farbe der Vorgaben oder des Farbschemas.
pub fn reset(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>) -> (bool, String) {
    let default = default_color(env, defaults);
    let mut failure = run(runner, "kwriteconfig6", &["--file", "kdeglobals", "--group", "General", "--key", "AccentColor", "--delete"]);
    if failure.is_none() && !default.is_empty() {
        // Dasselbe Farbschema noch einmal anzuwenden, lehnt Plasma ab; die Farbe der Vorgaben
        // einzurechnen, färbt sofort zurück.
        failure = run(runner, "plasma-apply-colorscheme", &["--accent-color", &default]);
    }
    if let Some(why) = failure {
        return (false, format!("Die Akzentfarbe ließ sich nicht zurücknehmen: {why}"));
    }
    (true, "Es gilt wieder die Akzentfarbe der Vorgaben.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::RecordingRunner;
    use std::fs;
    use std::path::PathBuf;

    const DEFAULTS: &str = "ACCENT_COLOR=\"#6CB4EE\"\nCOLOR_SCHEME=\"Nordlicht\"\nWIDGET_STYLE=\"Breeze\"\n";

    fn scratch(name: &str) -> (Env, PathBuf) {
        let root = std::env::temp_dir().join(format!("mikos-cockpit-accent-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home/anna/.config");
        let share = root.join("usr/share");
        fs::create_dir_all(share.join("color-schemes")).unwrap();
        fs::create_dir_all(&config).unwrap();
        fs::write(root.join("defaults.conf"), DEFAULTS).unwrap();
        let mut env = Env::with_dirs(config.clone(), Vec::new(), root.join("defaults.conf"), root.join("os-release"));
        env.data_dirs = vec![share.clone()];
        fs::write(config.join("kdeglobals"), "[General]\nColorScheme=Nordlicht\n").unwrap();
        fs::write(share.join("color-schemes/Nordlicht.colors"), "[Colors:Window]\nBackgroundNormal=36,41,50\nForegroundNormal=216,222,233\n[Colors:Selection]\nBackgroundNormal=108,180,238\n").unwrap();
        (env, root)
    }

    #[test]
    fn farben_lesen_und_schreiben() {
        assert_eq!(parse("#6CB4EE"), Some((108, 180, 238)));
        assert_eq!(parse("6cb4ee"), None);
        assert_eq!(parse("#6cb4e"), None);
        assert_eq!(parse("#6cb4eg"), None);
        assert_eq!(parse("--accent"), None);
        assert_eq!(from_kde("108, 180,238").as_deref(), Some("#6cb4ee"));
        assert_eq!(from_kde("108,180"), None);
    }

    #[test]
    fn stand_ohne_und_mit_eigener_farbe() {
        let (env, root) = scratch("stand");
        let d = Defaults::load(&env.defaults_file).unwrap();
        let s = state(&env, Some(&d));
        assert_eq!((s.current.as_str(), s.default.as_str(), s.custom), ("#6cb4ee", "#6cb4ee", false));
        assert_eq!(s.presets.len(), 9);
        assert_eq!((s.presets[0].name.as_str(), s.presets[0].color.as_str()), ("Eisblau (Vorgabe)", "#6cb4ee"));
        assert_eq!(s.presets.iter().filter(|p| p.color == "#6cb4ee").count(), 1, "die Vorgabe steht nicht doppelt da");
        // in der hellen Darstellung ist das dunklere Blau die Vorgabe
        fs::write(&env.defaults_file, format!("{DEFAULTS}LIGHT_COLOR_SCHEME=\"Taglicht\"\nLIGHT_ACCENT_COLOR=\"#3F6FB5\"\n")).unwrap();
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Taglicht\n").unwrap();
        let light = Defaults::load(&env.defaults_file).unwrap();
        let s = state(&env, Some(&light));
        assert_eq!((s.default.as_str(), s.presets[0].name.as_str(), s.presets[1].name.as_str()), ("#3f6fb5", "Dunkelblau (Vorgabe)", "Eisblau"));
        fs::write(&env.defaults_file, DEFAULTS).unwrap();
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Nordlicht\n").unwrap();
        // ohne MikOS-Vorgaben gilt die Farbe des Farbschemas
        let s = state(&env, None);
        assert_eq!((s.default.as_str(), s.presets[0].name.as_str()), ("#6cb4ee", "Farbschema"));
        // eine eigene Farbe steht in kdeglobals
        fs::write(env.config_home.join("kdeglobals"), "[General]\nAccentColor=191,97,106\nColorScheme=Nordlicht\n").unwrap();
        let s = state(&env, Some(&d));
        assert_eq!((s.current.as_str(), s.custom), ("#bf616a", true));
        assert_eq!(current(&env).as_deref(), Some("#bf616a"));
        assert!(state_json(&env, Some(&d)).contains("\"custom\":true"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn setzen_geht_an_plasma_und_sonst_nirgendwohin() {
        let (env, root) = scratch("setzen");
        let d = Defaults::load(&env.defaults_file).unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, Some(&d), "#5E81AC");
        assert!(ok, "{text}");
        assert_eq!(text, "Die Akzentfarbe ist jetzt #5e81ac. Plasma, KDE- und Qt-Programme zeigen sie sofort. GTK-Programme und die Ordner-Icons bleiben, wie sie sind.");
        assert_eq!(r.calls, [
            vec!["kwriteconfig6", "--file", "kdeglobals", "--group", "General", "--key", "AccentColor", "94,129,172"],
            vec!["plasma-apply-colorscheme", "--accent-color", "#5e81ac"],
        ]);
        // nichts unter ~/.config/Kvantum (bis 0.32 entstand dort ein Theme in der Akzentfarbe)
        assert!(!env.config_home.join("Kvantum").exists());
        // ungültige Farben lösen nichts aus
        let mut r = RecordingRunner::default();
        assert!(!apply(&mut r, &env, Some(&d), "rot; rm -rf").0);
        assert!(r.calls.is_empty());
        // scheitert Plasma, nennt die Meldung den Grund
        let mut r = RecordingRunner { failing: vec![("plasma-apply-colorscheme".into(), "geht nicht".into())], ..Default::default() };
        assert_eq!(apply(&mut r, &env, Some(&d), "#a3be8c"), (false, "Die Akzentfarbe ließ sich nicht setzen: geht nicht".to_string()));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn zuruecknehmen() {
        let (env, root) = scratch("zurueck");
        let d = Defaults::load(&env.defaults_file).unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = reset(&mut r, &env, Some(&d));
        assert!(ok, "{text}");
        assert_eq!(r.calls, [
            vec!["kwriteconfig6", "--file", "kdeglobals", "--group", "General", "--key", "AccentColor", "--delete"],
            vec!["plasma-apply-colorscheme", "--accent-color", "#6cb4ee"],
        ]);
        fs::remove_dir_all(root).unwrap();
    }
}
