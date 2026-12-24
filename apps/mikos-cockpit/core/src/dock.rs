//! Dock-Automatik (seit 0.51): Steckt der Rechner an anderen Bildschirmen, wechselt der Desktop auf das Profil, das der
//! Benutzer dafür gewählt hat – am Dock anders als unterwegs.
//!
//! Ein „Platz“ sind die angeschlossenen äußeren Bildschirme, erkannt an ihrer Selbstauskunft ([`crate::devices::screens`]);
//! keiner heißt „unterwegs“. Der eingebaute zählt nicht mit: Ob der Deckel zu ist, ändert den Platz nicht. Gewechselt wird
//! vom Update-Hinweis in der Taskleiste (`mikos-cockpit --hinweis`), der ohnehin läuft.
//!
//! Gewechselt wird nur, wenn sich der Platz seit dem letzten Mal geändert hat. Wer danach von Hand etwas umstellt oder den
//! Wechsel zurücknimmt, behält das bis zum nächsten Umstecken. Ist der Bildschirm gesperrt, wartet die Automatik: Viele
//! Bildschirme melden sich ab, wenn sie schlafen gehen – das ist kein Abstecken.
//!
//! Zonen für Fenster (KWin, Meta+T) brauchen hier nichts: KWin merkt sie sich selbst je Bildschirm. [`zone_script`] richtet
//! eine Vorlage ein.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::devices::Screen;
use crate::run::Runner;
use crate::{profile, store, Defaults, Env};

const FORMAT: u32 = 1;
/// So viele Plätze merkt sich die Datei höchstens; der am längsten nicht besuchte fällt heraus.
const MAX_PLACES: usize = 12;

/// Ein Platz und was dort gelten soll.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// die Kennungen der äußeren Bildschirme (leer: unterwegs)
    pub key: String,
    pub label: String,
    /// Kennung des Profils (leer: nicht wechseln)
    #[serde(default)]
    pub profile: String,
    /// zuletzt dort (Sekunden seit 1970)
    #[serde(default)]
    pub seen: u64,
}

/// Die Ablage `~/.local/share/mikos-cockpit/dock.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dock {
    pub format: u32,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub places: Vec<Place>,
    /// der Platz, für den zuletzt entschieden wurde (`None`: noch keiner)
    #[serde(default)]
    pub last: Option<String>,
}

fn file(env: &Env) -> PathBuf {
    env.app_data().join("dock.json")
}

/// Liest die Ablage; fehlt sie oder passt sie nicht, ist die Automatik aus.
pub fn load(env: &Env) -> Dock {
    store::read_json::<Dock>(&file(env)).filter(|d| d.format == FORMAT).unwrap_or(Dock { format: FORMAT, ..Dock::default() })
}

/// Der Platz, an dem der Rechner gerade steht.
pub fn here(screens: &[Screen]) -> Place {
    let outer: Vec<&Screen> = screens.iter().filter(|s| !s.internal).collect();
    let mut keys: Vec<String> = outer.iter().map(|s| if s.id.is_empty() { format!("anschluss-{}", s.port) } else { s.id.clone() }).collect();
    keys.sort();
    let mut names: Vec<String> = outer.iter().map(|s| if s.name.is_empty() { s.port.clone() } else { s.name.clone() }).collect();
    names.sort();
    Place { key: keys.join("+"), label: if names.is_empty() { "Unterwegs".into() } else { names.join(" + ") }, ..Place::default() }
}

impl Dock {
    fn visit(&mut self, here: &Place, now: u64) {
        match self.places.iter_mut().find(|p| p.key == here.key) {
            Some(p) => {
                p.label.clone_from(&here.label);
                p.seen = now;
            }
            None => self.places.push(Place { seen: now, ..here.clone() }),
        }
        while self.places.len() > MAX_PLACES {
            let oldest = self.places.iter().enumerate().filter(|(_, p)| p.key != here.key).min_by_key(|(_, p)| p.seen).map_or(0, |(i, _)| i);
            self.places.remove(oldest);
        }
    }

    fn save(&self, env: &Env) -> Result<(), String> {
        store::write_json(&file(env), self)
    }
}

/// Ein- oder ausschalten. Eingeschaltet gilt der jetzige Platz als bekannt: Gewechselt wird erst beim nächsten Umstecken.
pub fn enable(env: &Env, screens: &[Screen], on: bool, now: u64) -> Result<(), String> {
    let (mut dock, here) = (load(env), here(screens));
    dock.enabled = on;
    dock.visit(&here, now);
    dock.last = Some(here.key);
    dock.save(env)
}

/// Legt fest, welches Profil an einem Platz gilt (leer: nicht wechseln).
pub fn choose(env: &Env, screens: &[Screen], key: &str, slug: &str, now: u64) -> Result<(), String> {
    if !slug.is_empty() && (slug == profile::PREVIOUS_SLUG || profile::name(env, slug).is_none()) {
        return Err("Dieses Profil gibt es nicht (mehr).".into());
    }
    let mut dock = load(env);
    dock.visit(&here(screens), now);
    // „Unterwegs“ lässt sich auch am Dock schon festlegen
    if key.is_empty() && !dock.places.iter().any(|p| p.key.is_empty()) {
        dock.places.push(here(&[]));
    }
    dock.places.iter_mut().find(|p| p.key == key).ok_or("Diesen Platz gibt es nicht (mehr).")?.profile = slug.to_string();
    dock.save(env)
}

/// Einen Platz vergessen.
pub fn forget(env: &Env, key: &str) -> Result<(), String> {
    let mut dock = load(env);
    dock.places.retain(|p| p.key != key);
    dock.save(env)
}

/// Für die Oberfläche: `{enabled, builtIn, places: [{key, label, profile, here}]}` – der jetzige Platz zuerst, dann
/// „Unterwegs“, dann die übrigen, zuletzt besuchte vorn.
pub fn state_json(env: &Env, screens: &[Screen]) -> String {
    let mut dock = load(env);
    let current = here(screens);
    let seen = |d: &Dock, key: &str| d.places.iter().find(|p| p.key == key).map_or(0, |p| p.seen);
    let stamp = seen(&dock, &current.key);
    dock.visit(&current, stamp);
    if !dock.places.iter().any(|p| p.key.is_empty()) {
        dock.places.push(here(&[]));
    }
    dock.places.sort_by_key(|p| (p.key != current.key, !p.key.is_empty(), u64::MAX - p.seen));
    let places: Vec<serde_json::Value> = dock.places.iter()
        // ein gelöschtes Profil gilt als „nicht wechseln“
        .map(|p| serde_json::json!({ "key": p.key, "label": p.label, "here": p.key == current.key,
                                     "profile": if profile::name(env, &p.profile).is_some() { p.profile.as_str() } else { "" } }))
        .collect();
    serde_json::json!({ "enabled": dock.enabled, "builtIn": screens.iter().any(|s| s.internal), "places": places }).to_string()
}

/// Was nach einem Blick auf die Bildschirme zu tun ist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// nichts
    Stay,
    /// Es gibt etwas zu entscheiden, aber erst, wenn der Bildschirm entsperrt ist.
    Later,
    /// auf dieses Profil wechseln; der Platz dazu
    Switch(String, String),
}

/// Entscheidet und merkt sich den Platz. `locked`: Ist der Bildschirm gesperrt? Wird nur gefragt, wenn es darauf ankommt.
pub fn decide(env: &Env, screens: &[Screen], locked: impl FnOnce() -> bool, now: u64) -> Decision {
    let mut dock = load(env);
    if !dock.enabled || screens.is_empty() {
        return Decision::Stay;
    }
    let here = here(screens);
    if dock.last.as_deref() == Some(here.key.as_str()) {
        return Decision::Stay;
    }
    if locked() {
        return Decision::Later;
    }
    dock.visit(&here, now);
    dock.last = Some(here.key.clone());
    let wanted = dock.places.iter().find(|p| p.key == here.key).map(|p| p.profile.clone()).unwrap_or_default();
    // Ließe sich der Platz nicht merken, käme der Wechsel jede Minute wieder
    if dock.save(env).is_err() || wanted.is_empty() || profile::name(env, &wanted).is_none() || profile::is_current(env, &wanted) {
        return Decision::Stay;
    }
    Decision::Switch(wanted, here.label)
}

/// Ist der Bildschirm gesperrt? Antwortet niemand, gilt er als offen.
pub fn locked(runner: &mut dyn Runner) -> bool {
    let call: Vec<String> = ["--user", "call", "org.freedesktop.ScreenSaver", "/ScreenSaver", "org.freedesktop.ScreenSaver", "GetActive"].iter().map(|a| (*a).to_string()).collect();
    runner.run("busctl", &call).is_ok_and(|o| o.code == 0 && o.text.trim() == "b true")
}

/// Wechselt auf ein Profil. Der Text ist für die Meldung in der Taskleiste.
pub fn switch(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>, slug: &str, label: &str, now: u64) -> (bool, String) {
    let name = profile::name(env, slug).unwrap_or_default();
    let (ok, text) = profile::apply(runner, env, defaults, slug, now);
    if ok {
        (true, format!("{label}: Profil „{name}“ angewendet. Zurück geht es mit einem Rechtsklick auf dieses Icon."))
    } else {
        (false, format!("{label}: {text}"))
    }
}

// --- Zonen für Fenster -----------------------------------------------------------------------------

/// Breite einer Spalte in Hundertsteln und ob sie in zwei Hälften übereinander geteilt ist.
pub type Column = (u32, bool);

/// Eine Vorlage für die Zonen eines Bildschirms: Kennung, Name, Spalten in Hundertsteln. Eine Spalte mit `true` ist
/// zusätzlich in zwei Hälften übereinander geteilt.
pub const ZONES: [(&str, &str, &[Column]); 5] = [
    ("mitte", "Große Mitte", &[(25, false), (50, false), (25, false)]),
    ("drittel", "Drei gleiche", &[(33, false), (34, false), (33, false)]),
    ("haelften", "Zwei Hälften", &[(50, false), (50, false)]),
    ("seite", "Zwei Drittel und Rand", &[(67, false), (33, true)]),
    ("vier", "Vier Spalten", &[(25, false), (25, false), (25, false), (25, false)]),
];

/// Die Vorlagen für die Oberfläche: `[{id, name, columns: [{width, split}]}]`.
pub fn zones_json() -> String {
    let list: Vec<serde_json::Value> = ZONES.iter()
        .map(|(id, name, columns)| serde_json::json!({ "id": id, "name": name, "columns": columns.iter().map(|(w, s)| serde_json::json!({ "width": w, "split": s })).collect::<Vec<_>>() }))
        .collect();
    serde_json::Value::from(list).to_string()
}

/// Ist das der Name eines Anschlusses (`DP-5`, `HDMI-A-1`, `Virtual-1`)?
fn valid_port(port: &str) -> bool {
    !port.is_empty() && port.len() <= 40 && port.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}

/// Das Skript für KWin: richtet die Vorlage auf einem Bildschirm ein, auf jeder virtuellen Arbeitsfläche. KWin speichert
/// Zonen selbst, sobald sie sich ändern. Dieselben Schritte wie die Vorlagen im Zonen-Editor von KWin (Meta+T).
pub fn zone_script(port: &str, zones: &str) -> Option<String> {
    let (_, _, columns) = ZONES.iter().find(|(id, ..)| *id == zones)?;
    if !valid_port(port) {
        return None;
    }
    let widths = columns.iter().map(|(w, _)| format!("{:.2}", f64::from(*w) / 100.0)).collect::<Vec<_>>().join(", ");
    let split = columns.iter().map(|(_, s)| s.to_string()).collect::<Vec<_>>().join(", ");
    // Geteilt wird immer die breiteste Spalte: Unter 15 % der Breite lässt KWin keine zu, und die Teilung geriete schief.
    // Richtungen (KWin::Tile::LayoutDirection): 1 nebeneinander, 2 übereinander
    Some(format!(
        "const breiten = [{widths}], geteilt = [{split}];\n\
         for (const s of workspace.screens) {{\n\
         \x20   if (s.name !== \"{port}\") continue;\n\
         \x20   for (const d of workspace.desktops) {{\n\
         \x20       const r = workspace.rootTile(s, d);\n\
         \x20       while (r.tiles.length > 0) r.tiles[0].remove();\n\
         \x20       r.split(1);\n\
         \x20       while (r.tiles.length < breiten.length) {{\n\
         \x20           let breit = 0;\n\
         \x20           for (let i = 1; i < r.tiles.length; i++) if (r.tiles[i].relativeGeometry.width > r.tiles[breit].relativeGeometry.width) breit = i;\n\
         \x20           r.tiles[breit].split(1);\n\
         \x20       }}\n\
         \x20       let x = 0;\n\
         \x20       for (let i = 0; i < breiten.length - 1; i++) {{\n\
         \x20           const rest = r.tiles[i].relativeGeometry;\n\
         \x20           r.tiles[i].relativeGeometry = {{ x: x, y: 0, width: breiten[i], height: rest.height }};\n\
         \x20           x += breiten[i];\n\
         \x20       }}\n\
         \x20       for (let i = 0; i < geteilt.length; i++) if (geteilt[i]) r.tiles[i].split(2);\n\
         \x20   }}\n\
         }}\n"
    ))
}

/// Richtet eine Vorlage ein: Skript ablegen, von KWin ausführen lassen, wieder entfernen.
pub fn apply_zones(runner: &mut dyn Runner, env: &Env, port: &str, zones: &str) -> (bool, String) {
    let Some(script) = zone_script(port, zones) else { return (false, "Diese Vorlage gibt es nicht.".into()) };
    let path = env.app_data().join("kwin-zonen.js");
    let _ = std::fs::create_dir_all(env.app_data());
    if let Err(e) = store::write_atomic(&path, script.as_bytes()) {
        return (false, format!("{}: {e}", path.display()));
    }
    const NAME: &str = "mikos-zonen";
    let mut call = |object: &str, rest: &[&str]| -> Result<String, String> {
        let mut args: Vec<String> = ["--user", "call", "org.kde.KWin", object].iter().map(|a| (*a).to_string()).collect();
        args.extend(rest.iter().map(|a| (*a).to_string()));
        match runner.run("busctl", &args) {
            Ok(o) if o.code == 0 => Ok(o.text.trim().to_string()),
            Ok(o) => Err(o.text.lines().next().unwrap_or("").trim().to_string()),
            Err(e) => Err(e),
        }
    };
    // ein Rest von einem früheren Lauf hielte das neue Skript auf
    let _ = call("/Scripting", &["org.kde.kwin.Scripting", "unloadScript", "s", NAME]);
    let result = call("/Scripting", &["org.kde.kwin.Scripting", "loadScript", "ss", &path.to_string_lossy(), NAME])
        .and_then(|reply| reply.strip_prefix("i ").and_then(|n| n.trim().parse::<i32>().ok()).filter(|n| *n >= 0).ok_or("KWin hat das Skript nicht angenommen.".to_string()))
        .and_then(|number| call(&format!("/Scripting/Script{number}"), &["org.kde.kwin.Script", "run"]));
    let _ = call("/Scripting", &["org.kde.kwin.Scripting", "unloadScript", "s", NAME]);
    let _ = std::fs::remove_file(&path);
    match result {
        Ok(_) => (true, "Die Zonen sind eingerichtet. Halte beim Ziehen eines Fensters die Umschalttaste, dann rastet es in einer Zone ein; ändern kannst du sie mit Meta+T.".into()),
        Err(e) => (false, format!("KWin hat die Zonen nicht eingerichtet: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::{Output, RecordingRunner};
    use std::fs;

    fn screen(port: &str, id: &str, name: &str) -> Screen {
        Screen { port: port.into(), id: id.into(), name: name.into(), internal: port.starts_with("eDP"), ..Screen::default() }
    }

    fn scratch(name: &str) -> (Env, PathBuf) {
        let root = std::env::temp_dir().join(format!("mikos-dock-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home/anna/.config");
        fs::create_dir_all(&config).unwrap();
        fs::write(config.join("kdeglobals"), "[Icons]\nTheme=A\n").unwrap();
        (Env::with_dirs(config, Vec::new(), root.join("d"), root.join("o")), root)
    }

    #[test]
    fn places() {
        let inner = screen("eDP-1", "aa", "");
        let dell = screen("DP-5", "10ac", "DELL U4919DW");
        assert_eq!(here(std::slice::from_ref(&inner)), Place { label: "Unterwegs".into(), ..Place::default() });
        // derselbe Platz, gleich an welchem Anschluss und ob der Deckel zu ist
        let a = here(&[inner, dell.clone(), screen("HDMI-A-1", "02", "Beamer")]);
        assert_eq!((a.key.as_str(), a.label.as_str()), ("02+10ac", "Beamer + DELL U4919DW"));
        assert_eq!(here(&[screen("DP-1", "02", "Beamer"), Screen { port: "DP-9".into(), ..dell }]), a);
        assert_eq!(here(&[screen("VGA-1", "", "")]).key, "anschluss-VGA-1");
    }

    #[test]
    fn switches_only_on_change() {
        let (env, root) = scratch("wechsel");
        let away = [screen("eDP-1", "aa", "")];
        let docked = [screen("eDP-1", "aa", ""), screen("DP-5", "10ac", "DELL")];
        let road = profile::save_current(&env, "Unterwegs", 1).unwrap();
        fs::write(env.config_home.join("kdeglobals"), "[Icons]\nTheme=B\n").unwrap();
        let desk = profile::save_current(&env, "Schreibtisch", 1).unwrap();
        // aus: nie
        assert_eq!(decide(&env, &docked, || false, 2), Decision::Stay);
        choose(&env, &docked, "10ac", &desk, 2).unwrap();
        choose(&env, &docked, "", &road, 2).unwrap();
        assert!(choose(&env, &docked, "", "gibtsnicht", 2).is_err() && choose(&env, &docked, "ff", &road, 2).is_err());
        enable(&env, &docked, true, 3).unwrap();
        // eingeschaltet am Dock: nichts tun, bis umgesteckt wird
        assert_eq!(decide(&env, &docked, || panic!("nicht fragen"), 4), Decision::Stay);
        // abgesteckt oder nur schlafen gegangen? Gesperrt wartet es, und zurück am Dock ist nichts geschehen
        assert_eq!(decide(&env, &away, || true, 5), Decision::Later);
        assert_eq!(decide(&env, &docked, || true, 6), Decision::Stay);
        assert_eq!(decide(&env, &away, || false, 7), Decision::Switch(road.clone(), "Unterwegs".into()));
        // einmal je Umstecken – auch wenn der Benutzer den Wechsel zurücknimmt
        assert_eq!(decide(&env, &away, || false, 8), Decision::Stay);
        // Das passende Profil gilt schon: nichts tun (der Desktop ist noch „Schreibtisch“)
        assert_eq!(decide(&env, &docked, || false, 9), Decision::Stay);
        // ein gelöschtes Profil
        assert_eq!(decide(&env, &[], || false, 9), Decision::Stay, "gar kein Bildschirm: gerade im Umbau");
        profile::delete(&env, &road).unwrap();
        assert_eq!(decide(&env, &away, || false, 10), Decision::Stay);
        let state: serde_json::Value = serde_json::from_str(&state_json(&env, &docked)).unwrap();
        assert_eq!((state["places"][0]["label"].as_str(), state["places"][0]["profile"].as_str(), state["places"][0]["here"].as_bool()), (Some("DELL"), Some(desk.as_str()), Some(true)));
        assert_eq!((state["places"][1]["label"].as_str(), state["places"][1]["profile"].as_str(), state["builtIn"].as_bool()), (Some("Unterwegs"), Some(""), Some(true)));
        forget(&env, "").unwrap();
        for i in 0..20 {
            enable(&env, &[screen("DP-1", &format!("b{i}"), "X")], true, 100 + i).unwrap();
        }
        assert_eq!(load(&env).places.len(), MAX_PLACES);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn zones() {
        for (id, _, columns) in ZONES {
            assert_eq!(columns.iter().map(|(w, _)| w).sum::<u32>(), 100, "{id}");
        }
        let script = zone_script("DP-5", "mitte").unwrap();
        assert!(script.contains("const breiten = [0.25, 0.50, 0.25], geteilt = [false, false, false];") && script.contains("if (s.name !== \"DP-5\") continue;"), "{script}");
        assert!(zone_script("DP-5\" || true", "mitte").is_none() && zone_script("DP-5", "neun").is_none());
        struct Kwin(Vec<String>);
        impl Runner for Kwin {
            fn run(&mut self, _: &str, args: &[String]) -> Result<Output, String> {
                self.0.push(args[3..].join(" "));
                Ok(Output { code: 0, text: if args.iter().any(|a| a == "loadScript") { "i 3\n".into() } else { String::new() } })
            }
        }
        let (env, root) = scratch("zonen");
        let mut kwin = Kwin(Vec::new());
        assert!(apply_zones(&mut kwin, &env, "DP-5", "drittel").0);
        assert!(kwin.0.contains(&"/Scripting/Script3 org.kde.kwin.Script run".to_string()), "{:?}", kwin.0);
        assert!(!env.app_data().join("kwin-zonen.js").exists());
        // KWin antwortet nicht
        assert!(!apply_zones(&mut RecordingRunner { failing: vec![("busctl".into(), "Failed".into())], ..RecordingRunner::default() }, &env, "DP-5", "drittel").0);
        let _ = fs::remove_dir_all(root);
    }
}
