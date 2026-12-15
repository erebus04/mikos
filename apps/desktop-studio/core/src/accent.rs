//! Akzentfarbe: die Farbe für Auswahl, Markierungen und Knöpfe – unabhängig vom Theme wählbar.
//!
//! Drei Stellen tragen die Akzentfarbe:
//!
//! 1. **Plasma und KDE-Programme** nehmen sie aus dem Farbschema. Plasma rechnet eine gewählte
//!    Akzentfarbe selbst hinein (`plasma-apply-colorscheme --accent-color`); damit sie einen
//!    späteren Wechsel des Farbschemas übersteht, steht sie zusätzlich in `kdeglobals`
//!    (`[General] AccentColor`) – dort liest Plasma sie beim nächsten Anwenden.
//! 2. **Qt-Programme** zeichnet auf MikOS Breeze, das dem Farbschema folgt – dafür ist nichts weiter
//!    zu tun. Nennen die Vorgaben dagegen ein Kvantum-Theme (`KVANTUM_DIR`; bis zum 15.12.2026 war das
//!    bei MikOS so), hat dieses seine Farben fest eingebaut: Dann entsteht daraus eine Kopie im
//!    Benutzerordner ([`GENERATED`]), in der die Akzentfarbe ersetzt ist.
//! 3. **GTK-Programme und die Ordner der Icons** haben die Farbe der Vorgaben fest eingebaut und
//!    bleiben, wie sie sind.

use std::path::PathBuf;

use serde::Serialize;

use crate::ini::Ini;
use crate::run::Runner;
use crate::{theme, Defaults, Env};

/// Name des erzeugten Kvantum-Themes (helle Fassung); die dunkle heißt `…Dark`, wie Kvantum es erwartet.
pub const GENERATED: &str = "MikOSAkzent";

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

/// Helligkeit einer Farbe, wie das Auge sie wahrnimmt: 0 (schwarz) bis 1 (weiß).
fn luminance((r, g, b): (u8, u8, u8)) -> f64 {
    let channel = |v: u8| {
        let c = f64::from(v) / 255.0;
        if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

/// Ersetzt eine Farbe in einem Text, gleich in welcher Schreibweise sie dort steht.
fn replace_color(text: &str, from: &str, to: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let from = from.to_ascii_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for (at, _) in lower.match_indices(&from) {
        out.push_str(&text[last..at]);
        out.push_str(to);
        last = at + from.len();
    }
    out.push_str(&text[last..]);
    out
}

/// Der Ordner des Kvantum-Themes der Vorgaben, so wie das System ihn mitbringt.
pub(crate) fn kvantum_source(env: &Env, defaults: Option<&Defaults>) -> Option<(PathBuf, String)> {
    let dir = defaults?.get("KVANTUM_DIR").filter(|d| !d.is_empty() && !d.contains('/') && !d.starts_with('.'))?;
    env.data_dirs.iter().map(|d| d.join("Kvantum").join(dir)).find(|p| p.is_dir()).map(|p| (p, dir.to_string()))
}

/// Erzeugt aus dem Kvantum-Theme der Vorgaben die Fassung in der gewählten Farbe (hell und dunkel,
/// soweit vorhanden) im Benutzerordner. Gibt die Namen der erzeugten Themes zurück, zugeordnet zu
/// den Namen ihrer Vorlagen.
pub(crate) fn generate_kvantum(env: &Env, defaults: Option<&Defaults>, color: &str) -> Result<Vec<(String, String)>, String> {
    let Some((source, base)) = kvantum_source(env, defaults) else {
        return Ok(Vec::new());
    };
    let rgb = parse(color).ok_or("ungültige Farbe")?;
    // dunkle Schrift auf heller Farbe, weiße auf dunkler
    let text_color = if luminance(rgb) > 0.36 { "#1e222a" } else { "#ffffff" };
    let target = env.config_home.join("Kvantum").join(GENERATED);
    let mut made = Vec::new();
    for suffix in ["", "Dark"] {
        let (config, svg) = (source.join(format!("{base}{suffix}.kvconfig")), source.join(format!("{base}{suffix}.svg")));
        let (Ok(config), Ok(svg)) = (std::fs::read_to_string(&config), std::fs::read_to_string(&svg)) else { continue };
        // die Akzentfarbe der Vorlage: ihre Farbe für Markierungen
        let Some(old) = config.lines().find_map(|l| l.trim().strip_prefix("highlight.color=")).map(str::trim).filter(|c| parse(c).is_some()) else {
            continue;
        };
        let config: String = replace_color(&config, old, color).lines().map(|line| {
            if line.trim_start().starts_with("highlight.text.color=") { format!("highlight.text.color={text_color}") } else { line.to_string() }
        }).collect::<Vec<_>>().join("\n") + "\n";
        let svg = replace_color(&svg, old, color);
        std::fs::create_dir_all(&target).map_err(|e| format!("{}: {e}", target.display()))?;
        for (name, content) in [(format!("{GENERATED}{suffix}.kvconfig"), config), (format!("{GENERATED}{suffix}.svg"), svg)] {
            std::fs::write(target.join(&name), content).map_err(|e| format!("{name}: {e}"))?;
        }
        made.push((format!("{base}{suffix}"), format!("{GENERATED}{suffix}")));
    }
    Ok(made)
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

/// Das eingestellte Kvantum-Theme.
fn kvantum_theme(env: &Env) -> String {
    Ini::load(&env.config_home.join("Kvantum/kvantum.kvconfig")).and_then(|ini| ini.get("General", "theme").map(str::to_string)).unwrap_or_default()
}

const KVANTUM_FILE: [&str; 5] = ["--file", "Kvantum/kvantum.kvconfig", "--group", "General", "--key"];

/// Setzt die Akzentfarbe. Gibt Erfolg und einen Text für die Oberfläche zurück.
pub fn apply(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>, color: &str) -> (bool, String) {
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
    // 2. Qt-Programme: das Kvantum-Theme der Vorgaben in dieser Farbe
    let current = kvantum_theme(env);
    let qt = match generate_kvantum(env, defaults, &color) {
        Err(why) => format!(" Für Qt-Programme ließ sich kein passendes Kvantum-Theme erzeugen ({why}); sie behalten ihre Farbe."),
        Ok(made) => {
            // umstellen, wenn gerade die Vorlage oder schon die erzeugte Fassung eingestellt ist
            match made.iter().find(|(from, to)| *from == current || *to == current) {
                Some((_, to)) => match run(runner, "kwriteconfig6", &[&KVANTUM_FILE[..], &["theme", to]].concat()) {
                    None => " Qt-Programme übernehmen sie nach einem Neustart des Programms.".to_string(),
                    Some(why) => format!(" Das Kvantum-Theme für Qt-Programme ließ sich nicht einstellen ({why})."),
                },
                // ohne Kvantum in den Vorgaben folgen Qt-Programme dem Farbschema – dazu ist nichts zu sagen
                None if made.is_empty() && defaults.is_none_or(|d| d.get("KVANTUM_DIR").is_none()) => String::new(),
                None if made.is_empty() => " Qt-Programme behalten ihre Farbe (kein Kvantum-Theme der MikOS-Vorgaben gefunden).".to_string(),
                None => format!(" Qt-Programme behalten ihre Farbe: Eingestellt ist das Kvantum-Theme „{current}“, nicht das der MikOS-Vorgaben."),
            }
        }
    };
    (true, format!("Die Akzentfarbe ist jetzt {color}. Plasma und KDE-Programme zeigen sie sofort.{qt} GTK-Programme und die Ordner-Icons bleiben, wie sie sind."))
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
    // Kvantum: von der erzeugten Fassung zurück zur Vorlage
    if let (Some(suffix), Some((_, base))) = (kvantum_theme(env).strip_prefix(GENERATED), kvantum_source(env, defaults)) {
        if suffix.is_empty() || suffix == "Dark" {
            if let Some(why) = run(runner, "kwriteconfig6", &[&KVANTUM_FILE[..], &["theme", &format!("{base}{suffix}")]].concat()) {
                return (false, format!("Die Akzentfarbe von Plasma ist zurückgenommen, das Kvantum-Theme für Qt-Programme aber nicht ({why})."));
            }
        }
    }
    (true, "Es gilt wieder die Akzentfarbe der Vorgaben. Qt-Programme übernehmen das nach einem Neustart des Programms.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::RecordingRunner;
    use std::fs;

    const DEFAULTS: &str = "ACCENT_COLOR=\"#6CB4EE\"\nCOLOR_SCHEME=\"Nordlicht\"\nKVANTUM_DIR=\"Frost\"\nKVANTUM_THEME=\"FrostDark\"\n";

    fn scratch(name: &str) -> (Env, PathBuf) {
        let root = std::env::temp_dir().join(format!("desktop-studio-accent-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home/anna/.config");
        let share = root.join("usr/share");
        fs::create_dir_all(config.join("Kvantum")).unwrap();
        fs::create_dir_all(share.join("Kvantum/Frost")).unwrap();
        fs::create_dir_all(share.join("color-schemes")).unwrap();
        fs::write(root.join("defaults.conf"), DEFAULTS).unwrap();
        let mut env = Env::with_dirs(config.clone(), Vec::new(), root.join("defaults.conf"), root.join("os-release"));
        env.data_dirs = vec![share.clone()];
        fs::write(config.join("kdeglobals"), "[General]\nColorScheme=Nordlicht\n").unwrap();
        fs::write(config.join("Kvantum/kvantum.kvconfig"), "[General]\ntheme=FrostDark\n").unwrap();
        fs::write(share.join("color-schemes/Nordlicht.colors"), "[Colors:Window]\nBackgroundNormal=36,41,50\nForegroundNormal=216,222,233\n[Colors:Selection]\nBackgroundNormal=108,180,238\n").unwrap();
        fs::write(share.join("Kvantum/Frost/FrostDark.kvconfig"), "[GeneralColors]\nwindow.color=#242932\nhighlight.color=#6CB4EE\ninactive.highlight.color=#6cb4ee\nhighlight.text.color=#1e222a\n").unwrap();
        fs::write(share.join("Kvantum/Frost/FrostDark.svg"), "<svg><rect style=\"fill:#6cb4ee\"/><rect style=\"fill:#6CB4EE;stroke:#242932\"/></svg>").unwrap();
        fs::write(share.join("Kvantum/Frost/Frost.kvconfig"), "[GeneralColors]\nhighlight.color=#5e81ac\nhighlight.text.color=#ffffff\n").unwrap();
        fs::write(share.join("Kvantum/Frost/Frost.svg"), "<svg><rect style=\"fill:#5e81ac\"/></svg>").unwrap();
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
        assert_eq!(replace_color("a #6CB4EE b #6cb4ee c", "#6cb4EE", "#bf616a"), "a #bf616a b #bf616a c");
        assert!(luminance((235, 203, 139)) > 0.36 && luminance((94, 129, 172)) < 0.36);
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
    fn setzen_erzeugt_das_kvantum_theme_und_stellt_um() {
        let (env, root) = scratch("setzen");
        let d = Defaults::load(&env.defaults_file).unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, Some(&d), "#5E81AC");
        assert!(ok, "{text}");
        assert!(text.starts_with("Die Akzentfarbe ist jetzt #5e81ac.") && text.contains("Qt-Programme übernehmen sie nach einem Neustart") && text.contains("GTK-Programme"), "{text}");
        assert_eq!(r.calls, [
            vec!["kwriteconfig6", "--file", "kdeglobals", "--group", "General", "--key", "AccentColor", "94,129,172"],
            vec!["plasma-apply-colorscheme", "--accent-color", "#5e81ac"],
            vec!["kwriteconfig6", "--file", "Kvantum/kvantum.kvconfig", "--group", "General", "--key", "theme", "MikOSAkzentDark"],
        ]);
        let made = env.config_home.join("Kvantum/MikOSAkzent");
        let config = fs::read_to_string(made.join("MikOSAkzentDark.kvconfig")).unwrap();
        // überall die neue Farbe, auf der dunklen Farbe weiße Schrift, alles andere unverändert
        assert_eq!(config, "[GeneralColors]\nwindow.color=#242932\nhighlight.color=#5e81ac\ninactive.highlight.color=#5e81ac\nhighlight.text.color=#ffffff\n");
        assert_eq!(fs::read_to_string(made.join("MikOSAkzentDark.svg")).unwrap(), "<svg><rect style=\"fill:#5e81ac\"/><rect style=\"fill:#5e81ac;stroke:#242932\"/></svg>");
        // auch die helle Fassung entsteht, aus ihrer eigenen Vorlagenfarbe
        assert_eq!(fs::read_to_string(made.join("MikOSAkzent.svg")).unwrap(), "<svg><rect style=\"fill:#5e81ac\"/></svg>");
        // das erzeugte Theme gilt als installiert (für gesicherte Themes)
        assert!(theme::is_installed(&env, "kvantum", "MikOSAkzentDark"));

        // eine helle Farbe bekommt dunkle Schrift; ist schon die erzeugte Fassung eingestellt, bleibt sie es
        fs::write(env.config_home.join("Kvantum/kvantum.kvconfig"), "[General]\ntheme=MikOSAkzentDark\n").unwrap();
        let mut r = RecordingRunner::default();
        assert!(apply(&mut r, &env, Some(&d), "#ebcb8b").0);
        assert_eq!(r.calls.last().unwrap().last().unwrap(), "MikOSAkzentDark");
        assert!(fs::read_to_string(made.join("MikOSAkzentDark.kvconfig")).unwrap().contains("highlight.color=#ebcb8b\ninactive.highlight.color=#ebcb8b\nhighlight.text.color=#1e222a\n"));
        // die Vorlage im System bleibt unberührt
        assert!(fs::read_to_string(root.join("usr/share/Kvantum/Frost/FrostDark.kvconfig")).unwrap().contains("#6CB4EE"));

        // ein fremdes Kvantum-Theme wird nicht umgestellt; ungültige Farben lösen nichts aus
        fs::write(env.config_home.join("Kvantum/kvantum.kvconfig"), "[General]\ntheme=Anderes\n").unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, Some(&d), "#a3be8c");
        assert!(ok && text.contains("Kvantum-Theme „Anderes“"), "{text}");
        assert_eq!(r.calls.len(), 2);
        let mut r = RecordingRunner::default();
        assert!(!apply(&mut r, &env, Some(&d), "rot; rm -rf").0);
        assert!(r.calls.is_empty());
        // scheitert Plasma, entsteht kein Theme und die Meldung nennt den Grund
        let mut r = RecordingRunner { failing: vec![("plasma-apply-colorscheme".into(), "geht nicht".into())], ..Default::default() };
        assert_eq!(apply(&mut r, &env, Some(&d), "#a3be8c"), (false, "Die Akzentfarbe ließ sich nicht setzen: geht nicht".to_string()));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn zuruecknehmen() {
        let (env, root) = scratch("zurueck");
        let d = Defaults::load(&env.defaults_file).unwrap();
        fs::write(env.config_home.join("Kvantum/kvantum.kvconfig"), "[General]\ntheme=MikOSAkzentDark\n").unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = reset(&mut r, &env, Some(&d));
        assert!(ok, "{text}");
        assert_eq!(r.calls, [
            vec!["kwriteconfig6", "--file", "kdeglobals", "--group", "General", "--key", "AccentColor", "--delete"],
            vec!["plasma-apply-colorscheme", "--accent-color", "#6cb4ee"],
            vec!["kwriteconfig6", "--file", "Kvantum/kvantum.kvconfig", "--group", "General", "--key", "theme", "FrostDark"],
        ]);
        // ist die Vorlage eingestellt, bleibt Kvantum unberührt
        fs::write(env.config_home.join("Kvantum/kvantum.kvconfig"), "[General]\ntheme=FrostDark\n").unwrap();
        let mut r = RecordingRunner::default();
        assert!(reset(&mut r, &env, Some(&d)).0);
        assert_eq!(r.calls.len(), 2);
        fs::remove_dir_all(root).unwrap();
    }

    /// Ohne Kvantum in den Vorgaben (MikOS seit dem 15.12.2026): Die Farbe geht an Plasma, es entsteht
    /// kein Kvantum-Theme, und der Text sagt nichts über Qt-Programme, die angeblich ihre Farbe behalten.
    #[test]
    fn ohne_kvantum_in_den_vorgaben() {
        let (env, root) = scratch("breeze");
        fs::write(&env.defaults_file, "ACCENT_COLOR=\"#6CB4EE\"\nCOLOR_SCHEME=\"Nordlicht\"\nWIDGET_STYLE=\"Breeze\"\n").unwrap();
        let d = Defaults::load(&env.defaults_file).unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, Some(&d), "#bf616a");
        assert!(ok, "{text}");
        assert!(!text.contains("Kvantum") && !text.contains("behalten ihre Farbe"), "{text}");
        assert!(r.calls.iter().all(|c| !c.join(" ").contains("Kvantum")), "{:?}", r.calls);
        assert!(!env.config_home.join("Kvantum").join(GENERATED).exists());
        fs::remove_dir_all(root).unwrap();
    }
}
