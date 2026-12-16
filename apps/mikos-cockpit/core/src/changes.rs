//! Geänderte MikOS-Vorgaben nach einem Update. Ändert MikOS mit einem Update eine Vorgabe (etwa
//! ein neues Farbschema oder andere Icons), bleibt der Desktop auf dem alten Stand – eingestellt
//! ist eingestellt, und MikOS setzt bei Updates nichts zurück (docs/VORGABEN.md). Bisher half nur
//! `mikos-look` von Hand. Hier wird das angeboten:
//!
//! - MikOS Cockpit merkt sich je Benutzer die Vorgaben, die es zuletzt gesehen hat
//!   (`~/.local/share/mikos-cockpit/vorgaben-gesehen.conf`, nur die Schlüssel der Einstellungen).
//! - Weicht die Vorgaben-Datei davon ab, ist das eine Änderung von MikOS. Angeboten wird sie nur
//!   für Einstellungen, die **noch auf der alten Vorgabe stehen** – wer dort etwas Eigenes gewählt
//!   hat, wollte es so und wird nicht gefragt.
//! - „Übernehmen“ setzt genau diese Einstellungen auf die neue Vorgabe (derselbe Weg wie „Vorgabe
//!   übernehmen“ auf „Mein Desktop“, der vorherige Stand wird festgehalten). „So lassen“ merkt
//!   sich die neuen Vorgaben, ohne etwas zu ändern; gefragt wird je Änderung einmal.
//!
//! Beim ersten Start gibt es nichts zu vergleichen: Die Vorgaben werden gemerkt, sonst nichts.

use std::path::PathBuf;

use serde::Serialize;

use crate::overview::{self, display_name, expected_value, is_light, join, LIGHT_PREFIX};
use crate::run::Runner;
use crate::{Defaults, Env};

/// Eine Einstellung, deren Vorgabe MikOS geändert hat und die noch auf der alten steht.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub id: &'static str,
    pub label: &'static str,
    /// bisherige und neue Vorgabe (Kennungen)
    pub old: String,
    pub new: String,
    /// dieselben, wie die Systemeinstellungen sie nennen
    pub old_name: String,
    pub new_name: String,
    /// Ist die neue Vorgabe auf diesem Rechner installiert? Sonst lässt sie sich nicht übernehmen.
    pub installed: bool,
}

fn file(env: &Env) -> PathBuf {
    env.app_data().join("vorgaben-gesehen.conf")
}

/// Die Schlüssel, die gemerkt werden: die der Einstellungen, je auch für die helle Darstellung.
fn keys() -> Vec<String> {
    overview::setting_defaults().iter().flat_map(|(_, _, keys)| keys.iter()).flat_map(|k| [k.to_string(), format!("{LIGHT_PREFIX}{k}")]).collect()
}

fn snapshot(defaults: &Defaults) -> String {
    let mut out = String::from("# Von MikOS Cockpit gemerkt: die MikOS-Vorgaben, wie sie zuletzt gesehen wurden (siehe core/src/changes.rs).\n");
    for key in keys() {
        if let Some(value) = defaults.get(&key) {
            // Werte der Vorgaben sind Namen von Themes; Anführungszeichen und Zeilenumbrüche kommen darin nicht vor
            if !value.contains(['"', '\n', '\\']) {
                out += &format!("{key}=\"{value}\"\n");
            }
        }
    }
    out
}

/// Merkt sich die Vorgaben, wie sie jetzt sind. Fehler beim Schreiben werden gemeldet, sind aber
/// nicht schlimm: Dann wird beim nächsten Mal noch einmal gefragt.
pub fn acknowledge(env: &Env) -> Result<(), String> {
    let Some(defaults) = Defaults::load(&env.defaults_file) else { return Ok(()) };
    let path = file(env);
    let tmp = path.with_extension("conf.neu");
    path.parent().map(std::fs::create_dir_all).transpose().map_err(|e| e.to_string())?;
    std::fs::write(&tmp, snapshot(&defaults)).and_then(|_| std::fs::rename(&tmp, &path)).map_err(|e| format!("{}: {e}", path.display()))
}

/// Was MikOS seit dem letzten Mal geändert hat und was davon diesen Desktop betrifft. Liest nur –
/// außer beim ersten Mal und wenn eine Änderung niemanden betrifft: dann wird sie gleich gemerkt.
pub fn pending(env: &Env) -> Vec<Change> {
    let Some(defaults) = Defaults::load(&env.defaults_file) else { return Vec::new() };
    let Some(seen) = Defaults::load(&file(env)) else {
        let _ = acknowledge(env);
        return Vec::new();
    };
    // die Darstellung nach dem Stand von vorher oder von jetzt: Auch der Name des hellen Farbschemas kann sich ändern
    let light = is_light(env, Some(&seen)) || is_light(env, Some(&defaults));
    let value = |d: &Defaults, keys: &[&str]| join(&keys.iter().map(|k| expected_value(d, k, light).map(str::to_string)).collect::<Vec<_>>());
    let current_values = overview::current_values(env);
    let mut changed = false;
    let mut out = Vec::new();
    for (id, label, keys) in overview::setting_defaults() {
        let (old, new) = (value(&seen, keys), value(&defaults, keys));
        if old == new {
            continue;
        }
        changed = true;
        let current = current_values.iter().find(|(i, ..)| *i == id).map(|(_, _, v)| v.as_str()).unwrap_or("");
        if old.is_empty() || new.is_empty() || current != old {
            continue;
        }
        out.push(Change {
            id,
            label,
            old_name: display_name(env, id, &old),
            new_name: display_name(env, id, &new),
            installed: crate::theme::is_installed(env, id, &new),
            old,
            new,
        });
    }
    if changed && out.is_empty() {
        let _ = acknowledge(env);
    }
    out
}

/// Als JSON für die Oberfläche.
pub fn pending_json(env: &Env) -> String {
    serde_json::to_string(&pending(env)).unwrap_or_else(|_| "[]".to_string())
}

/// Übernimmt die neuen Vorgaben für die betroffenen Einstellungen und merkt sich die Vorgaben.
pub fn apply(runner: &mut dyn Runner, env: &Env, now: u64) -> (bool, String) {
    let list = pending(env);
    if list.is_empty() {
        return (true, "Es gibt keine geänderten Vorgaben zu übernehmen.".to_string());
    }
    let items: Vec<(&str, &str, &str)> = list.iter().map(|c| (c.id, c.label, c.new.as_str())).collect();
    let (mut done, mut failed) = (Vec::new(), Vec::new());
    for (label, why) in crate::theme::apply_values(runner, env, &items, now) {
        match why {
            None => done.push(label),
            Some(why) => failed.push(why),
        }
    }
    if failed.is_empty() {
        let _ = acknowledge(env);
        (true, format!("Übernommen: {}. Bereits geöffnete Programme zeigen es nach ihrem Neustart.", done.join(", ")))
    } else {
        let head = if done.is_empty() { String::new() } else { format!("Übernommen: {}. ", done.join(", ")) };
        (false, format!("{head}Nicht geklappt: {}", failed.join(" ")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::RecordingRunner;
    use std::fs;

    const OLD: &str = "COLOR_SCHEME=\"Nacht\"\nLIGHT_COLOR_SCHEME=\"Tag\"\nICON_THEME=\"Eis-Dunkel\"\nLIGHT_ICON_THEME=\"Eis-Hell\"\nCURSOR_THEME=\"Schnee\"\n";

    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Self {
            let d = std::env::temp_dir().join(format!("mikos-cockpit-changes-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(d.join("home/.config")).unwrap();
            fs::create_dir_all(d.join("usr/share/mikos")).unwrap();
            Dir(d)
        }
        fn env(&self) -> Env {
            let mut env = Env::with_dirs(self.0.join("home/.config"), vec![], self.0.join("usr/share/mikos/defaults.conf"), self.0.join("etc/os-release"));
            env.data_home = self.0.join("home/.local/share");
            env.data_dirs = vec![self.0.join("usr/share")];
            env
        }
        fn defaults(&self, text: &str) {
            fs::write(self.0.join("usr/share/mikos/defaults.conf"), text).unwrap();
        }
        fn settings(&self, scheme: &str, icons: &str, cursor: &str) {
            fs::write(self.0.join("home/.config/kdeglobals"), format!("[General]\nColorScheme={scheme}\n[Icons]\nTheme={icons}\n")).unwrap();
            fs::write(self.0.join("home/.config/kcminputrc"), format!("[Mouse]\ncursorTheme={cursor}\n")).unwrap();
        }
        fn install(&self, scheme: &str, icons: &str) {
            fs::create_dir_all(self.0.join("usr/share/color-schemes")).unwrap();
            fs::write(self.0.join(format!("usr/share/color-schemes/{scheme}.colors")), format!("[General]\nName={scheme} (schön)\n")).unwrap();
            fs::create_dir_all(self.0.join(format!("usr/share/icons/{icons}"))).unwrap();
            fs::write(self.0.join(format!("usr/share/icons/{icons}/index.theme")), "[Icon Theme]\nName=x\n").unwrap();
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn erster_start_merkt_nur() {
        let d = Dir::new("erster");
        d.defaults(OLD);
        d.settings("Nacht", "Eis-Dunkel", "Schnee");
        let env = d.env();
        assert!(pending(&env).is_empty());
        let seen = fs::read_to_string(file(&env)).unwrap();
        assert!(seen.contains("COLOR_SCHEME=\"Nacht\"\n") && seen.contains("LIGHT_ICON_THEME=\"Eis-Hell\"\n") && !seen.contains("LOOK_AND_FEEL"), "{seen}");
        // unverändert: weiter nichts
        assert!(pending(&env).is_empty());
        // ohne Vorgaben-Datei (kein MikOS): nichts, und nichts wird geschrieben
        let fremd = Dir::new("fremd");
        assert!(pending(&fremd.env()).is_empty() && !file(&fremd.env()).exists());
    }

    #[test]
    fn nur_was_noch_auf_der_alten_vorgabe_steht() {
        let d = Dir::new("angebot");
        d.defaults(OLD);
        // Farbschema wie MikOS, Icons selbst gewählt, Mauszeiger wie MikOS
        d.settings("Nacht", "Papirus", "Schnee");
        let env = d.env();
        assert!(pending(&env).is_empty());
        // Update: neues Farbschema, neue Icons; der Mauszeiger bleibt
        d.defaults(&OLD.replace("\"Nacht\"", "\"Polarnacht\"").replace("Eis-Dunkel", "Frost-Dunkel"));
        d.install("Polarnacht", "Frost-Dunkel");
        let list = pending(&env);
        assert_eq!(list.len(), 1, "{list:?}");
        let c = &list[0];
        assert_eq!((c.id, c.label, c.old.as_str(), c.new.as_str(), c.new_name.as_str(), c.installed), ("color-scheme", "Farbschema", "Nacht", "Polarnacht", "Polarnacht (schön)", true));
        // Lesen allein merkt nichts: Die Frage bleibt, bis sie beantwortet ist
        assert_eq!(pending(&env).len(), 1);
        // „So lassen“
        acknowledge(&env).unwrap();
        assert!(pending(&env).is_empty());
    }

    #[test]
    fn uebernehmen_und_helle_darstellung() {
        let d = Dir::new("hell");
        d.defaults(OLD);
        d.settings("Tag", "Eis-Hell", "Schnee");
        let env = d.env();
        assert!(pending(&env).is_empty());
        // Das helle Farbschema wird umbenannt: Die Darstellung gilt trotzdem als hell (nach dem Stand von vorher)
        d.defaults(&OLD.replace("\"Tag\"", "\"Mittag\"").replace("Eis-Hell", "Frost-Hell"));
        d.install("Mittag", "Frost-Hell");
        let list = pending(&env);
        assert_eq!(list.iter().map(|c| (c.id, c.old.as_str(), c.new.as_str())).collect::<Vec<_>>(), [("color-scheme", "Tag", "Mittag"), ("icons", "Eis-Hell", "Frost-Hell")]);
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, 1);
        assert!(ok && text.starts_with("Übernommen: Farbschema, Icons."), "{text}");
        assert!(r.calls.iter().any(|c| c.join(" ") == "plasma-apply-colorscheme Mittag"), "{:?}", r.calls);
        // gemerkt – auch wenn die Attrappe die Einstellungen nicht wirklich umstellt, wird nicht noch einmal gefragt
        assert!(pending(&env).is_empty());
        assert_eq!(apply(&mut r, &env, 2).1, "Es gibt keine geänderten Vorgaben zu übernehmen.");
    }

    #[test]
    fn aenderung_die_niemanden_betrifft_wird_gemerkt() {
        let d = Dir::new("egal");
        d.defaults(OLD);
        d.settings("Eigenes", "Papirus", "Anderer");
        let env = d.env();
        assert!(pending(&env).is_empty());
        d.defaults(&OLD.replace("\"Nacht\"", "\"Polarnacht\""));
        assert!(pending(&env).is_empty());
        assert!(fs::read_to_string(file(&env)).unwrap().contains("COLOR_SCHEME=\"Polarnacht\""));
    }
}
