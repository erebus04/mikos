//! Übersicht: das eingestellte Aussehen des Desktops, verglichen mit den Vorgaben von MikOS.
//!
//! Gelesen wird so, wie Plasma selbst liest: zuerst die Einstellung des Benutzers, dann die Werte
//! des gewählten Global Theme (`kdedefaults`), dann die systemweiten. Dieselben Stellen fragt
//! `mikos-info` ab; beide müssen dasselbe anzeigen.

use serde::Serialize;

use crate::{Defaults, Env};
use crate::ini::Ini;

/// Wie eine Einstellung zur Vorgabe steht.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// entspricht der MikOS-Vorgabe
    Match,
    /// weicht von der MikOS-Vorgabe ab
    Differs,
    /// es gibt eine Vorgabe, aber auf dem System ist nichts eingestellt
    Unset,
    /// kein Vergleich möglich (kein MikOS-System oder keine Vorgabe für diese Einstellung)
    Plain,
}

/// Eine Zeile der Übersicht.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    /// feste Kennung der Einstellung
    pub id: &'static str,
    /// Bezeichnung für die Anzeige
    pub label: &'static str,
    /// eingestellter Wert, leer wenn nichts eingestellt ist
    pub current: String,
    /// Vorgabe von MikOS, leer wenn es keine gibt
    pub expected: String,
    pub state: State,
}

/// Das Ergebnis eines Lesedurchgangs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overview {
    /// Ist das ein MikOS-System (Vorgaben-Datei lesbar)?
    pub mikos: bool,
    /// Name des Systems aus `/etc/os-release`.
    pub system_name: String,
    /// Fassung der Vorgaben-Datei.
    pub defaults_version: String,
    /// Gilt die helle Darstellung? Dann wird mit den `LIGHT_`-Werten der Vorgaben verglichen.
    pub light: bool,
    pub rows: Vec<Row>,
}

/// Vorsatz der Schlüssel für die helle Darstellung in der Vorgaben-Datei (`LIGHT_COLOR_SCHEME` …).
pub const LIGHT_PREFIX: &str = "LIGHT_";

/// Gilt die helle Darstellung von MikOS? Das ist sie, wenn das Farbschema der hellen Darstellung
/// eingestellt ist; alles andere zählt als dunkle (die Auslieferung) oder als eigene Wahl.
pub fn is_light(env: &Env, defaults: Option<&Defaults>) -> bool {
    let wanted = defaults.and_then(|d| d.get("LIGHT_COLOR_SCHEME")).filter(|v| !v.is_empty());
    wanted.is_some() && read_setting(env, "kdeglobals", "General", "ColorScheme").as_deref() == wanted
}

/// Der Wert eines Schlüssels der Vorgaben für die geltende Darstellung: in der hellen der
/// `LIGHT_`-Wert, soweit es einen gibt, sonst der gemeinsame.
pub fn expected_value<'a>(defaults: &'a Defaults, key: &str, light: bool) -> Option<&'a str> {
    let light_value = if light { defaults.get(&format!("{LIGHT_PREFIX}{key}")) } else { None };
    light_value.or_else(|| defaults.get(key))
}

/// Eine Einstellung: wo sie steht und welche Schlüssel der Vorgaben-Datei dazugehören.
struct Setting {
    id: &'static str,
    label: &'static str,
    /// Stellen, aus denen sich der Wert zusammensetzt: (Datei, Gruppe, Schlüssel)
    places: &'static [(&'static str, &'static str, &'static str)],
    /// Schlüssel der Vorgaben-Datei, in derselben Reihenfolge wie `places`
    defaults: &'static [&'static str],
}

const SETTINGS: &[Setting] = &[
    Setting { id: "look-and-feel", label: "Globales Design",
              places: &[("kdeglobals", "KDE", "LookAndFeelPackage")], defaults: &["LOOK_AND_FEEL"] },
    Setting { id: "color-scheme", label: "Farbschema",
              places: &[("kdeglobals", "General", "ColorScheme")], defaults: &["COLOR_SCHEME"] },
    Setting { id: "plasma-theme", label: "Plasma-Stil",
              places: &[("plasmarc", "Theme", "name")], defaults: &["PLASMA_THEME"] },
    Setting { id: "widget-style", label: "Anwendungsstil",
              places: &[("kdeglobals", "KDE", "widgetStyle")], defaults: &["WIDGET_STYLE"] },
    Setting { id: "gtk-theme", label: "GTK-Theme",
              places: &[("gtk-3.0/settings.ini", "Settings", "gtk-theme-name")], defaults: &["GTK_THEME"] },
    Setting { id: "icons", label: "Icons",
              places: &[("kdeglobals", "Icons", "Theme")], defaults: &["ICON_THEME"] },
    Setting { id: "cursor", label: "Mauszeiger",
              places: &[("kcminputrc", "Mouse", "cursorTheme")], defaults: &["CURSOR_THEME"] },
    Setting { id: "decoration", label: "Fensterdekoration",
              places: &[("kwinrc", "org.kde.kdecoration2", "library"), ("kwinrc", "org.kde.kdecoration2", "theme")],
              defaults: &["DECORATION_LIBRARY", "DECORATION_THEME"] },
];

/// Der Wert einer Einstellung, wie ihn die Systemeinstellungen nennen. Nur lesend; was sich nicht
/// nachschlagen lässt, bleibt die Kennung.
pub fn display_name(env: &Env, id: &str, value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    let dirs = || std::iter::once(&env.data_home).chain(env.data_dirs.iter());
    let safe = !value.contains('/') && !value.starts_with('.');
    match id {
        "look-and-feel" if safe => dirs()
            .find_map(|d| {
                let text = std::fs::read_to_string(d.join("plasma/look-and-feel").join(value).join("metadata.json")).ok()?;
                let json: serde_json::Value = serde_json::from_str(&text).ok()?;
                let plugin = json.get("KPlugin")?;
                ["Name[de]", "Name"].iter().find_map(|k| plugin.get(*k).and_then(|v| v.as_str()).filter(|v| !v.is_empty()).map(str::to_string))
            })
            .unwrap_or_else(|| value.to_string()),
        "color-scheme" if safe => dirs()
            .find_map(|d| Ini::load(&d.join("color-schemes").join(format!("{value}.colors")))?.get("General", "Name").filter(|v| !v.is_empty()).map(str::to_string))
            .unwrap_or_else(|| value.to_string()),
        "decoration" => {
            let (library, theme) = value.split_once(PART_SEPARATOR).unwrap_or((value, ""));
            let theme = theme.strip_prefix("__aurorae__svg__").unwrap_or(theme);
            match (library, theme) {
                (_, t) if !t.is_empty() && t != "–" => t.to_string(),
                ("org.kde.breeze", _) => "Breeze".to_string(),
                ("org.kde.oxygen", _) => "Oxygen".to_string(),
                (l, _) => l.to_string(),
            }
        }
        _ => value.to_string(),
    }
}

/// Wirksamer Wert einer Einstellung: die erste Fundstelle gewinnt.
pub fn read_setting(env: &Env, file: &str, group: &str, key: &str) -> Option<String> {
    env.candidates(file).iter().find_map(|path| {
        Ini::load(path)?.get(group, key).filter(|v| !v.is_empty()).map(str::to_string)
    })
}

/// Trennt mehrteilige Werte in der Anzeige und in gesicherten Themes ("Bibliothek / Theme").
pub const PART_SEPARATOR: &str = " / ";

/// Die Einstellungen der Übersicht mit ihrem wirksamen Wert: (Kennung, Bezeichnung, Wert).
/// Der Wert ist leer, wenn nichts eingestellt ist.
pub fn current_values(env: &Env) -> Vec<(&'static str, &'static str, String)> {
    SETTINGS.iter().map(|s| {
        let parts: Vec<Option<String>> = s.places.iter().map(|(f, g, k)| read_setting(env, f, g, k)).collect();
        (s.id, s.label, join(&parts))
    }).collect()
}

/// Kennung, Bezeichnung und die Schlüssel der Vorgaben aller Einstellungen (für [`crate::changes`]).
pub(crate) fn setting_defaults() -> Vec<(&'static str, &'static str, &'static [&'static str])> {
    SETTINGS.iter().map(|s| (s.id, s.label, s.defaults)).collect()
}

/// Kennung und Bezeichnung aller Einstellungen, in der Reihenfolge der Übersicht.
pub fn setting_labels() -> Vec<(&'static str, &'static str)> {
    SETTINGS.iter().map(|s| (s.id, s.label)).collect()
}

/// Mehrteilige Werte (Fensterdekoration: Bibliothek und Theme) werden so zusammengesetzt angezeigt.
pub(crate) fn join(parts: &[Option<String>]) -> String {
    if parts.iter().all(Option::is_none) {
        return String::new();
    }
    parts.iter().map(|p| p.as_deref().unwrap_or("–")).collect::<Vec<_>>().join(PART_SEPARATOR)
}

impl Overview {
    /// Den Stand des Systems lesen.
    pub fn read(env: &Env) -> Self {
        let defaults = Defaults::load(&env.defaults_file);
        let os = Defaults::load(&env.os_release).unwrap_or_default();
        let system_name = os.get("PRETTY_NAME").or_else(|| os.get("NAME")).unwrap_or("Linux").to_string();

        let light = is_light(env, defaults.as_ref());
        let rows = SETTINGS.iter().map(|s| {
            let current: Vec<Option<String>> = s.places.iter().map(|(f, g, k)| read_setting(env, f, g, k)).collect();
            let expected: Vec<Option<String>> = s.defaults.iter()
                .map(|k| defaults.as_ref().and_then(|d| expected_value(d, k, light)).map(str::to_string)).collect();
            let state = if expected.iter().all(Option::is_none) {
                State::Plain
            } else if current.iter().all(Option::is_none) {
                State::Unset
            } else if current == expected {
                State::Match
            } else {
                State::Differs
            };
            Row { id: s.id, label: s.label, current: join(&current), expected: join(&expected), state }
        })
        // Auf MikOS: was die Vorgaben nicht nennen und was auch nicht eingestellt ist, steht nicht in der Liste
        .filter(|r: &Row| !(defaults.is_some() && r.state == State::Plain && r.current.is_empty()))
        .collect();

        Self {
            mikos: defaults.is_some(),
            system_name,
            defaults_version: defaults.as_ref().and_then(Defaults::version).unwrap_or("").to_string(),
            light,
            rows,
        }
    }

    /// Zahl der Einstellungen, die von der Vorgabe abweichen.
    pub fn deviations(&self) -> usize {
        self.rows.iter().filter(|r| r.state == State::Differs).count()
    }

    /// Zahl der Einstellungen mit Vorgabe, für die auf dem System nichts gesetzt ist.
    pub fn unset(&self) -> usize {
        self.rows.iter().filter(|r| r.state == State::Unset).count()
    }

    /// Entspricht jede Einstellung der Vorgabe? Einstellungen ohne Vorgabe zählen nicht mit.
    pub fn all_match(&self) -> bool {
        self.mikos && self.rows.iter().all(|r| matches!(r.state, State::Match | State::Plain))
    }

    /// Der Stand in einem Satz – derselbe Text in der Oberfläche und in der Textausgabe.
    pub fn summary(&self) -> String {
        if !self.mikos {
            return format!("Das ist kein MikOS-System ({}). Es gibt keine Vorgaben zum Vergleich; \
                            angezeigt wird, was eingestellt ist.", self.system_name);
        }
        const ALLOWED: &str = "Abweichungen sind erlaubt – eigene Einstellungen bleiben bei Updates erhalten.";
        match (self.deviations(), self.unset()) {
            (0, 0) if self.light => "Alles entspricht den Vorgaben von MikOS für die helle Darstellung.".to_string(),
            (0, 0) => "Alles entspricht den Vorgaben von MikOS.".to_string(),
            (0, 1) => "Eine Einstellung ist auf diesem System nicht gesetzt; die übrigen entsprechen den Vorgaben von MikOS.".to_string(),
            (0, u) => format!("{u} Einstellungen sind auf diesem System nicht gesetzt; die übrigen entsprechen den Vorgaben von MikOS."),
            (d, u) => {
                let differ = if d == 1 { "Eine Einstellung weicht".to_string() } else { format!("{d} Einstellungen weichen") };
                let rest = match u {
                    0 => String::new(),
                    1 => ", eine weitere ist nicht gesetzt".to_string(),
                    u => format!(", {u} weitere sind nicht gesetzt"),
                };
                format!("{differ} von den Vorgaben von MikOS ab{rest}. {ALLOWED}")
            }
        }
    }

    /// Die Zeilen als JSON-Liste für die Oberfläche.
    pub fn rows_json(&self) -> String {
        serde_json::to_string(&self.rows).unwrap_or_else(|_| "[]".to_string())
    }

    /// Wie `rows_json`, dazu je Zeile `currentName` und `expectedName`: der Wert, wie ihn die
    /// Systemeinstellungen nennen („MikOS“ statt „org.mikos.desktop“, „Breeze“ statt
    /// „org.kde.breeze / Breeze“). Die Kennung bleibt in `current`/`expected` (Kurzinfo, Anwenden).
    pub fn rows_json_named(&self, env: &Env) -> String {
        let rows: Vec<serde_json::Value> = self.rows.iter().map(|r| {
            let mut v = serde_json::to_value(r).unwrap_or_default();
            if let Some(o) = v.as_object_mut() {
                o.insert("currentName".into(), display_name(env, r.id, &r.current).into());
                o.insert("expectedName".into(), display_name(env, r.id, &r.expected).into());
            }
            v
        }).collect();
        serde_json::to_string(&rows).unwrap_or_else(|_| "[]".to_string())
    }

    /// Die Übersicht als Text (für `mikos-cockpit --print`).
    pub fn to_text(&self) -> String {
        let mut out = format!("System: {}\n", self.system_name);
        if self.mikos {
            out += &format!("MikOS-Vorgaben: Fassung {}{}\n", if self.defaults_version.is_empty() { "?" } else { &self.defaults_version },
                            if self.light { ", helle Darstellung" } else { "" });
        }
        out.push('\n');
        for r in &self.rows {
            let current = if r.current.is_empty() { "nicht eingestellt" } else { &r.current };
            let note = match r.state {
                State::Match => "  ✔ Vorgabe".to_string(),
                State::Differs => format!("  ≠ Vorgabe: {}", r.expected),
                State::Unset => format!("  Vorgabe: {}", r.expected),
                State::Plain => String::new(),
            };
            out += &format!("{:<18} {}{}\n", r.label, current, note);
        }
        out += &format!("\n{}\n", self.summary());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};

    /// Ein Wegwerf-Ordner je Test.
    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Self {
            let p = std::env::temp_dir().join(format!("mikos-cockpit-test-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            Self(p)
        }
        fn write(&self, rel: &str, text: &str) {
            let p = self.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
        fn env(&self) -> Env {
            Env::with_dirs(self.0.join("home/.config"), vec![self.0.join("etc/xdg")],
                           self.0.join("usr/share/mikos/defaults.conf"), self.0.join("etc/os-release"))
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    fn repo_defaults() -> String {
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../branding/defaults.conf")).unwrap()
    }
    fn repo_lookandfeel() -> String {
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../branding/look-and-feel/org.mikos.desktop/contents/defaults")).unwrap()
    }

    /// Ein System, wie es nach `mikos-look` aussieht: Plasma hat die Werte des Global Theme in
    /// kdedefaults abgelegt, GTK ist gesetzt.
    fn mikos_system(name: &str) -> Dir {
        let d = Dir::new(name);
        d.write("usr/share/mikos/defaults.conf", &repo_defaults());
        d.write("etc/os-release", "NAME=\"MikOS\"\nPRETTY_NAME=\"MikOS\"\nID=mikos\n");
        d.write("home/.config/kdeglobals", "[KDE]\nLookAndFeelPackage=org.mikos.desktop\n");
        d.write("home/.config/kdedefaults/kdeglobals",
                "[General]\nColorScheme=MikOSDark\n[Icons]\nTheme=MikOS-Dark\n[KDE]\nwidgetStyle=Breeze\n");
        d.write("home/.config/kdedefaults/plasmarc", "[Theme]\nname=MikOS\n");
        d.write("home/.config/kdedefaults/kcminputrc", "[Mouse]\ncursorTheme=MikOS-Schnee\n");
        d.write("home/.config/kdedefaults/kwinrc",
                "[org.kde.kdecoration2]\nlibrary=org.kde.breeze\ntheme=Breeze\n");
        d.write("home/.config/gtk-3.0/settings.ini", "[Settings]\ngtk-theme-name=Breeze\n");
        d
    }

    #[test]
    fn mikos_im_auslieferungszustand_hat_keine_abweichung() {
        let d = mikos_system("frisch");
        let o = Overview::read(&d.env());
        assert!(o.mikos);
        assert_eq!(o.system_name, "MikOS");
        assert_eq!(o.defaults_version, "1");
        for r in &o.rows {
            assert_eq!(r.state, State::Match, "{}: eingestellt {:?}, Vorgabe {:?}", r.label, r.current, r.expected);
        }
        assert_eq!(o.deviations(), 0);
        assert!(o.all_match());
        assert_eq!(o.summary(), "Alles entspricht den Vorgaben von MikOS.");
        assert!(o.to_text().ends_with("Alles entspricht den Vorgaben von MikOS.\n"));
    }

    #[test]
    fn eigene_wahl_des_benutzers_geht_vor_und_wird_als_abweichung_gezeigt() {
        let d = mikos_system("eigen");
        d.write("home/.config/kdeglobals", "[General]\nColorScheme=BreezeLight\n[KDE]\nLookAndFeelPackage=org.mikos.desktop\n");
        d.write("home/.config/kwinrc", "[org.kde.kdecoration2]\ntheme=Oxygen\n");
        let o = Overview::read(&d.env());
        let row = |id: &str| o.rows.iter().find(|r| r.id == id).unwrap().clone();
        assert_eq!(row("color-scheme").state, State::Differs);
        assert_eq!(row("color-scheme").current, "BreezeLight");
        assert_eq!(row("color-scheme").expected, "MikOSDark");
        // Bibliothek kommt weiter aus dem Global Theme, das Theme vom Benutzer
        assert_eq!(row("decoration").current, "org.kde.breeze / Oxygen");
        assert_eq!(row("decoration").state, State::Differs);
        assert_eq!(row("icons").state, State::Match);
        assert_eq!(o.deviations(), 2);
        assert!(!o.all_match());
        assert!(o.summary().starts_with("2 Einstellungen weichen von den Vorgaben von MikOS ab. Abweichungen sind erlaubt"));
    }

    #[test]
    fn systemweite_werte_gelten_wenn_der_benutzer_nichts_gesetzt_hat() {
        let d = Dir::new("systemweit");
        d.write("usr/share/mikos/defaults.conf", &repo_defaults());
        d.write("etc/xdg/kdeglobals", "[KDE]\nLookAndFeelPackage=org.mikos.desktop\n");
        let o = Overview::read(&d.env());
        let row = |id: &str| o.rows.iter().find(|r| r.id == id).unwrap().clone();
        assert_eq!(row("look-and-feel").state, State::Match);
        assert_eq!(row("icons").state, State::Unset);
        assert_eq!(row("icons").current, "");
        assert_eq!(o.system_name, "Linux");
        // Nicht gesetzte Werte sind keine Abweichung, aber auch kein „alles entspricht“
        assert_eq!((o.deviations(), o.unset()), (0, 7));
        assert!(!o.all_match());
        assert!(o.summary().starts_with("7 Einstellungen sind auf diesem System nicht gesetzt"));
    }

    #[test]
    fn ohne_vorgaben_datei_ist_es_kein_mikos_und_nichts_wird_verglichen() {
        let d = Dir::new("fremd");
        d.write("etc/os-release", "NAME=\"CachyOS Linux\"\nPRETTY_NAME=\"CachyOS\"\n");
        d.write("home/.config/kdeglobals", "[General]\nColorScheme=BreezeDark\n");
        let o = Overview::read(&d.env());
        assert!(!o.mikos);
        assert_eq!(o.system_name, "CachyOS");
        assert!(o.rows.iter().all(|r| r.state == State::Plain && r.expected.is_empty()));
        assert_eq!(o.rows.iter().find(|r| r.id == "color-scheme").unwrap().current, "BreezeDark");
        assert!(!o.all_match());
        assert!(o.summary().starts_with("Das ist kein MikOS-System (CachyOS)."));
        assert!(!o.to_text().contains("MikOS-Vorgaben:"));
    }

    #[test]
    fn satz_zum_stand_bei_abweichung_und_fehlendem_wert() {
        let d = mikos_system("gemischt");
        d.write("home/.config/kdeglobals", "[General]\nColorScheme=BreezeLight\n[KDE]\nLookAndFeelPackage=org.mikos.desktop\n");
        std::fs::remove_file(d.0.join("home/.config/gtk-3.0/settings.ini")).unwrap();
        let o = Overview::read(&d.env());
        assert_eq!((o.deviations(), o.unset()), (1, 1));
        assert_eq!(o.summary(), "Eine Einstellung weicht von den Vorgaben von MikOS ab, eine weitere ist nicht gesetzt. \
                                 Abweichungen sind erlaubt – eigene Einstellungen bleiben bei Updates erhalten.");
    }

    #[test]
    fn namen_wie_in_den_systemeinstellungen() {
        let d = mikos_system("namen");
        let mut env = d.env();
        let share = d.0.join("usr/share");
        env.data_dirs = vec![share.clone()];
        fs::create_dir_all(share.join("plasma/look-and-feel/org.mikos.desktop")).unwrap();
        fs::write(share.join("plasma/look-and-feel/org.mikos.desktop/metadata.json"), r#"{"KPlugin":{"Id":"org.mikos.desktop","Name":"MikOS"}}"#).unwrap();
        fs::create_dir_all(share.join("color-schemes")).unwrap();
        fs::write(share.join("color-schemes/MikOSDark.colors"), "[General]\nName=MikOS Dunkel\n").unwrap();
        assert_eq!(display_name(&env, "look-and-feel", "org.mikos.desktop"), "MikOS");
        assert_eq!(display_name(&env, "look-and-feel", "org.fremd.nichtda"), "org.fremd.nichtda");
        assert_eq!(display_name(&env, "look-and-feel", "../../etc"), "../../etc", "kein Nachschlagen außerhalb");
        assert_eq!(display_name(&env, "color-scheme", "MikOSDark"), "MikOS Dunkel");
        assert_eq!(display_name(&env, "decoration", "org.kde.breeze / Breeze"), "Breeze");
        assert_eq!(display_name(&env, "decoration", "org.kde.breeze / –"), "Breeze");
        assert_eq!(display_name(&env, "decoration", "org.kde.kwin.aurorae / __aurorae__svg__Nordic"), "Nordic");
        assert_eq!(display_name(&env, "icons", "MikOS-Dark"), "MikOS-Dark");
        assert_eq!(display_name(&env, "icons", ""), "");
        let v: serde_json::Value = serde_json::from_str(&Overview::read(&env).rows_json_named(&env)).unwrap();
        assert_eq!((v[0]["current"].as_str(), v[0]["currentName"].as_str(), v[0]["expectedName"].as_str()), (Some("org.mikos.desktop"), Some("MikOS"), Some("MikOS")));
    }

    #[test]
    fn json_fuer_die_oberflaeche() {
        let d = mikos_system("json");
        let json = Overview::read(&d.env()).rows_json();
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        let first = &v.as_array().unwrap()[0];
        assert_eq!(first["id"], "look-and-feel");
        assert_eq!(first["label"], "Globales Design");
        assert_eq!(first["current"], "org.mikos.desktop");
        assert_eq!(first["state"], "match");
        assert_eq!(v.as_array().unwrap().len(), SETTINGS.len());
    }

    /// Die Vorgaben-Datei und das Global Theme im Repo müssen zu dem passen, was die Übersicht
    /// vergleicht: Jede Vorgabe, die hier abgefragt wird, steht in der Datei, und die Werte des
    /// Global Theme ergeben auf einem frischen System keine Abweichung.
    #[test]
    fn passt_zu_vorgaben_datei_und_global_theme_im_repo() {
        let defaults = Defaults::parse(&repo_defaults());
        for s in SETTINGS {
            for key in s.defaults {
                assert!(defaults.get(key).is_some(), "{}: Schlüssel {key} fehlt in branding/defaults.conf", s.label);
            }
        }
        // Plasma legt die Datei "defaults" des Global Theme nach kdedefaults um: Gruppen der Form
        // [kdeglobals][General] werden zu [General] in kdedefaults/kdeglobals.
        let d = Dir::new("lookandfeel");
        d.write("usr/share/mikos/defaults.conf", &repo_defaults());
        let mut files: std::collections::BTreeMap<String, String> = Default::default();
        let mut target: Option<String> = None;
        for line in repo_lookandfeel().lines() {
            let l = line.trim();
            if l.starts_with('[') && l.ends_with(']') {
                let inner = &l[1..l.len() - 1];
                target = inner.split_once("][").map(|(file, group)| {
                    files.entry(file.to_string()).or_default().push_str(&format!("[{group}]\n"));
                    file.to_string()
                });
            } else if let Some(file) = &target {
                files.get_mut(file).unwrap().push_str(&format!("{l}\n"));
            }
        }
        for (file, text) in &files {
            d.write(&format!("home/.config/kdedefaults/{file}"), text);
        }
        let o = Overview::read(&d.env());
        for id in ["color-scheme", "plasma-theme", "widget-style", "icons", "cursor", "decoration"] {
            let r = o.rows.iter().find(|r| r.id == id).unwrap();
            assert_eq!(r.state, State::Match, "{}: Global Theme setzt {:?}, die Vorgaben-Datei nennt {:?}", r.label, r.current, r.expected);
        }
    }
}
