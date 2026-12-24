//! Eigene Layouts: die jetzige Anordnung der Leisten unter einem Namen sichern und später wieder
//! anwenden.
//!
//! Gesichert werden die beiden Dateien, in denen Plasma Leisten und Arbeitsfläche ablegt
//! ([`layout::CONFIG_FILES`]), in `~/.local/share/mikos-cockpit/layouts/<Name>/`. Darin stecken
//! auch die Widgets auf der Arbeitsfläche und der Desktop-Hintergrund. Beim Anwenden bleibt der
//! Hintergrund, wie er jetzt ist: Die Einstellungen dafür werden aus der laufenden Datei in die
//! gesicherte übernommen, bevor sie zurückgespielt wird. Vorher wird gesichert wie bei jedem
//! Layoutwechsel; „Rückgängig“ auf der Layout-Seite holt die Anordnung davor zurück.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ini::{Ini, IniDoc};
use crate::layout::{self, PanelSketch};
use crate::run::Runner;
use crate::{store, Env};

/// Vorsilbe der Kennung eigener Layouts in der Auswahl und im Merkzettel des Layouts.
pub const PREFIX: &str = "own:";
/// Fassung der Beschreibungsdatei
const FORMAT: u32 = 1;
/// Die Beschreibungsdatei im Ordner eines eigenen Layouts
pub(crate) const META: &str = "layout.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Meta {
    format: u32,
    pub name: String,
    #[serde(default)]
    created: u64,
}

/// Ein eigenes Layout für die Oberfläche.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnLayout {
    /// `own:<Ordnername>`
    pub id: String,
    /// Name, den der Benutzer vergeben hat
    pub name: String,
    /// Zeitpunkt des Sicherns in Sekunden seit 1970, 0 wenn unbekannt
    pub created: u64,
    /// die Leisten für die Vorschau
    pub panels: Vec<PanelSketch>,
    /// die Leisten in Worten
    pub description: String,
    /// Die Leisten sind gerade so eingerichtet (zuletzt angewendet und noch in dieser Form).
    pub current: bool,
}

/// Ordner der eigenen Layouts.
pub fn dir(env: &Env) -> PathBuf {
    env.app_data().join("layouts")
}

fn entry_dir(env: &Env, slug: &str) -> Option<PathBuf> {
    store::valid_slug(slug).then(|| dir(env).join(slug)).filter(|d| d.join(META).is_file())
}

pub(crate) fn read_meta(path: &Path) -> Option<Meta> {
    store::read_json::<Meta>(&path.join(META)).filter(|m| m.format == FORMAT && store::clean_name(&m.name, "").is_ok())
}

/// Die Leisten aus einem gesicherten Ordner.
fn stored_panels(path: &Path) -> Vec<PanelSketch> {
    let Some(applets) = Ini::load(&path.join(layout::CONFIG_FILES[0])) else { return Vec::new() };
    let views = Ini::load(&path.join(layout::CONFIG_FILES[1])).unwrap_or_default();
    layout::panels_from(&applets, &views)
}

/// Hat das eigene Layout dieselbe Form wie diese Leisten (siehe [`layout::matching_title`])?
pub(crate) fn fits(env: &Env, slug: &str, shape: &[(&'static str, bool, bool, &'static str)]) -> bool {
    entry_dir(env, slug).is_some_and(|d| layout::shape(&stored_panels(&d)) == shape)
}

fn memo(env: &Env) -> String {
    std::fs::read_to_string(layout::applied_file(env)).unwrap_or_default().trim().to_string()
}

/// Die eigenen Layouts, nach Namen sortiert. Unlesbare Ordner werden übergangen.
pub fn list(env: &Env) -> Vec<OwnLayout> {
    let applied = memo(env);
    let now_shape = layout::shape(&layout::current_panels(env));
    let mut out: Vec<OwnLayout> = store::entries(&dir(env)).into_iter()
        .filter_map(|(slug, path)| {
            let meta = read_meta(&path)?;
            let panels = stored_panels(&path);
            let id = format!("{PREFIX}{slug}");
            let current = applied == id && !panels.is_empty() && layout::shape(&panels) == now_shape;
            Some(OwnLayout { id, name: meta.name, created: meta.created, description: layout::describe(&panels), panels, current })
        })
        .collect();
    out.sort_by(|a, b| (a.name.to_lowercase(), &a.id).cmp(&(b.name.to_lowercase(), &b.id)));
    out
}

/// Als JSON für die Oberfläche.
pub fn list_json(entries: &[OwnLayout]) -> String {
    serde_json::to_string(entries).unwrap_or_else(|_| "[]".to_string())
}

/// Name des eigenen Layouts, das gerade eingerichtet ist.
pub fn current_name(env: &Env) -> Option<String> {
    list(env).into_iter().find(|l| l.current).map(|l| l.name)
}

/// Sichert die jetzige Anordnung unter einem Namen. Gibt die Kennung zurück.
pub fn save_current(env: &Env, name: &str, now: u64) -> Result<String, String> {
    let name = store::clean_name(name, "das Layout")?;
    let slug = store::free_slug(&dir(env), &name, &[], "layout");
    store::create(&dir(env).join(&slug), |work| {
        layout::copy_files_to(env, work)?;
        store::write_json(&work.join(META), &Meta { format: FORMAT, name: name.clone(), created: now })
    })?;
    // Das gerade Gesicherte ist jetzt eingerichtet.
    let memo = layout::applied_file(env);
    let _ = memo.parent().map(std::fs::create_dir_all);
    let _ = std::fs::write(&memo, format!("{PREFIX}{slug}"));
    Ok(format!("{PREFIX}{slug}"))
}

/// Löscht ein eigenes Layout.
pub fn delete(env: &Env, id: &str) -> Result<(), String> {
    let path = id.strip_prefix(PREFIX).and_then(|slug| entry_dir(env, slug)).ok_or("Nur eigene Layouts lassen sich löschen.")?;
    std::fs::remove_dir_all(&path).map_err(|e| format!("{} ließ sich nicht löschen: {e}", path.display()))
}

/// Übernimmt in eine gesicherte Datei mit den Leisten den Desktop-Hintergrund aus der laufenden:
/// je Arbeitsfläche das Modul (`wallpaperplugin`) und alle Einstellungen darunter. Zugeordnet wird
/// nach Bildschirm und Aktivität, ersatzweise nach dem Bildschirm allein.
/// Unterscheidet sich nichts, bleibt der gesicherte Text Zeichen für Zeichen, wie er ist.
pub fn keep_wallpapers(stored: &str, running: &str) -> String {
    let mut doc = IniDoc::parse(stored);
    let now = IniDoc::parse(running);
    let current = layout::desktops(&now);
    // die Einstellungen des Hintergrunds einer Arbeitsfläche: Modul und Gruppen (Name ohne Vorsilbe, Zeilen)
    let wallpaper_of = |doc: &IniDoc, id: &str| {
        let base = format!("Containments][{id}][Wallpaper");
        let below = format!("{base}][");
        let mut groups: Vec<(String, Vec<String>)> = doc.group_names().into_iter()
            .filter(|g| *g == base || g.starts_with(&below))
            .map(|g| (g[base.len()..].to_string(), doc.lines(g).unwrap_or_default().iter()
                .filter(|l| !l.trim().is_empty()).cloned().collect()))
            .collect();
        groups.sort();
        (doc.get(&format!("Containments][{id}"), "wallpaperplugin").map(str::to_string), groups)
    };
    let mut changed = false;
    for desk in layout::desktops(&doc) {
        let Some(from) = current.iter().find(|c| c.screen == desk.screen && c.activity == desk.activity)
            .or_else(|| current.iter().find(|c| c.screen == desk.screen)) else { continue };
        let (plugin, groups) = wallpaper_of(&now, &from.id);
        if (plugin.clone(), groups.clone()) == wallpaper_of(&doc, &desk.id) {
            continue;
        }
        changed = true;
        let main = format!("Containments][{}", desk.id);
        match plugin {
            Some(plugin) => doc.set(&main, "wallpaperplugin", &plugin),
            None => doc.remove_key(&main, "wallpaperplugin"),
        }
        let old = format!("{main}][Wallpaper");
        let below = format!("{old}][");
        doc.remove_groups(|g| g == old || g.starts_with(&below));
        for (rest, lines) in groups {
            doc.put_group(&format!("{old}{rest}"), lines);
        }
    }
    if changed { doc.to_text() } else { stored.to_string() }
}

/// Wendet ein eigenes Layout an (Kennung ohne Vorsilbe). Gibt Erfolg und einen Satz zurück.
pub fn apply(runner: &mut dyn Runner, env: &Env, slug: &str, now: u64) -> (bool, String) {
    let Some((path, meta)) = entry_dir(env, slug).and_then(|p| read_meta(&p).map(|m| (p, m))) else {
        return (false, "Dieses eigene Layout gibt es nicht (mehr).".to_string());
    };
    let name = &meta.name;
    let mut files = match layout::read_files(&path) {
        Ok(files) => files,
        Err(why) => return (false, format!("Das Layout „{name}“ ist beschädigt ({why}). Nichts geändert.")),
    };
    if let Ok(running) = std::fs::read_to_string(env.config_home.join(layout::CONFIG_FILES[0])) {
        let stored = String::from_utf8_lossy(&files[0].1).into_owned();
        files[0].1 = keep_wallpapers(&stored, &running).into_bytes();
    }
    let backup = match layout::backup(env, now) {
        Ok(b) => b,
        Err(e) => return (false, format!("{e} Das Layout wurde nicht geändert.")),
    };
    match layout::put_files(runner, env, &files) {
        Err(why) => {
            // nichts geändert: dann ist auch die Sicherung überflüssig
            if let (layout::PutError::Unchanged(_), Some(b)) = (&why, &backup) {
                let _ = std::fs::remove_dir_all(&b.dir);
            }
            (false, format!("Das Layout „{name}“ ließ sich nicht anwenden. {}", why.text()))
        }
        Ok(start_error) => {
            let memo = layout::applied_file(env);
            let _ = memo.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(&memo, format!("{PREFIX}{slug}"));
            match start_error {
                None => (true, format!("Das Layout „{name}“ ist angewendet; der Desktop-Hintergrund ist geblieben. \
                                        Die vorherige Anordnung ist gesichert; „Rückgängig“ holt sie zurück.")),
                Some(why) => (false, format!("Das Layout „{name}“ ist eingespielt, aber die Arbeitsfläche startet nicht ({why}). \
                                              Bitte ab- und wieder anmelden.")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::RecordingRunner;
    use std::fs;

    const APPLETS: &str = "[Containments][1]\nactivityId=akt\nlastScreen=0\nplugin=org.kde.plasma.folder\nwallpaperplugin=org.kde.image\n\n\
                           [Containments][1][Wallpaper][org.kde.image][General]\nImage=file:///alt.png\n\n\
                           [Containments][2]\nactivityId=\nformfactor=2\nlastScreen=0\nlocation=4\nplugin=org.kde.panel\n\n\
                           [Containments][2][Applets][3]\nplugin=org.kde.plasma.kickoff\n";
    const VIEWS: &str = "[PlasmaViews][Panel 2][Defaults]\nthickness=44\n";

    fn scratch(name: &str) -> (Env, PathBuf) {
        let root = std::env::temp_dir().join(format!("mikos-cockpit-own-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home/anna/.config");
        fs::create_dir_all(&config).unwrap();
        let env = Env::with_dirs(config, Vec::new(), root.join("defaults.conf"), root.join("os-release"));
        fs::write(env.config_home.join(layout::CONFIG_FILES[0]), APPLETS).unwrap();
        fs::write(env.config_home.join(layout::CONFIG_FILES[1]), VIEWS).unwrap();
        (env, root)
    }

    #[test]
    fn hintergrund_der_laufenden_datei_wird_uebernommen() {
        let running = "[Containments][7]\nactivityId=akt\nlastScreen=0\nplugin=org.kde.plasma.folder\nwallpaperplugin=org.kde.slideshow\n\n\
                       [Containments][7][Wallpaper][org.kde.slideshow][General]\nSlidePaths=/bilder\n\n\
                       [Containments][7][Wallpaper][org.kde.image][General]\nImage[$e]=file:///neu.png\n";
        let out = keep_wallpapers(APPLETS, running);
        let ini = Ini::parse(&out);
        assert_eq!(ini.get("Containments][1", "wallpaperplugin"), Some("org.kde.slideshow"));
        assert_eq!(ini.get("Containments][1][Wallpaper][org.kde.image][General", "Image"), Some("file:///neu.png"));
        assert_eq!(ini.get("Containments][1][Wallpaper][org.kde.slideshow][General", "SlidePaths"), Some("/bilder"));
        assert!(out.contains("Image[$e]=file:///neu.png"), "Kennzeichen bleiben erhalten");
        assert!(!out.contains("alt.png"));
        // die Leiste bleibt, wie sie gesichert war
        assert_eq!(ini.get("Containments][2][Applets][3", "plugin"), Some("org.kde.plasma.kickoff"));
        // ohne passende Arbeitsfläche oder mit demselben Hintergrund bleibt der Text, wie er ist
        assert_eq!(keep_wallpapers(APPLETS, "[Containments][9]\nactivityId=x\nlastScreen=3\n"), APPLETS);
        let same = APPLETS.replace("[Containments][1]", "[Containments][4]").replace("Containments][1][Wallpaper", "Containments][4][Wallpaper");
        assert_eq!(keep_wallpapers(APPLETS, &same), APPLETS);
    }

    #[test]
    fn sichern_auflisten_anwenden_loeschen() {
        let (env, root) = scratch("ablauf");
        assert!(save_current(&env, "  ", 0).is_err());
        let id = save_current(&env, "Mein Dock", 1_700_000_000).unwrap();
        assert_eq!(id, "own:mein-dock");
        let saved = list(&env);
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].name, "Mein Dock");
        assert_eq!(saved[0].panels.len(), 1);
        assert!(saved[0].current, "das gerade Gesicherte gilt als eingerichtet");
        assert_eq!(current_name(&env).as_deref(), Some("Mein Dock"));
        // keine Vorlage gilt als aktiv, solange das eigene Layout passt
        assert_eq!(layout::current_id(&env, &layout::current_panels(&env), None), None);

        // Hintergrund inzwischen gewechselt: Anwenden spielt die Leisten zurück, der Hintergrund bleibt
        let running = APPLETS.replace("alt.png", "neu.png").replace("plugin=org.kde.plasma.kickoff", "plugin=org.kde.plasma.kicker");
        fs::write(env.config_home.join(layout::CONFIG_FILES[0]), &running).unwrap();
        let mut runner = RecordingRunner::default();
        let (ok, text) = layout::apply(&mut runner, &env, None, &id, 1_700_000_100);
        assert!(ok, "{text}");
        assert!(text.contains("„Mein Dock“"));
        assert_eq!(runner.calls.iter().map(|c| c.join(" ")).collect::<Vec<_>>(), vec![
            "systemctl --user is-active --quiet plasma-plasmashell.service",
            "systemctl --user stop plasma-plasmashell.service",
            "systemctl --user start plasma-plasmashell.service",
        ]);
        let now = Ini::load(&env.config_home.join(layout::CONFIG_FILES[0])).unwrap();
        assert_eq!(now.get("Containments][2][Applets][3", "plugin"), Some("org.kde.plasma.kickoff"));
        assert_eq!(now.get("Containments][1][Wallpaper][org.kde.image][General", "Image"), Some("file:///neu.png"));
        assert_eq!(layout::backups(&env).len(), 1, "vorher gesichert");

        assert!(delete(&env, "own:../x").is_err());
        delete(&env, &id).unwrap();
        assert!(list(&env).is_empty());
        let (ok, _) = layout::apply(&mut runner, &env, None, &id, 0);
        assert!(!ok);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn ohne_plasma_dienst_bleibt_alles_wie_es_ist() {
        let (env, root) = scratch("ohne-dienst");
        let id = save_current(&env, "Test", 0).unwrap();
        let mut runner = RecordingRunner::default();
        runner.failing.push(("systemctl".to_string(), String::new()));
        let (ok, text) = layout::apply(&mut runner, &env, None, &id, 5);
        assert!(!ok);
        assert!(text.contains("Nichts geändert"), "{text}");
        assert!(layout::backups(&env).is_empty(), "überflüssige Sicherung entfernt");
        let _ = fs::remove_dir_all(root);
    }
}
