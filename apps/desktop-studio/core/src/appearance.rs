//! Hell oder dunkel: die beiden Darstellungen von MikOS.
//!
//! Die Vorgaben nennen für fünf Einstellungen eine helle Fassung (`LIGHT_COLOR_SCHEME` …, siehe
//! docs/VORGABEN.md); alles andere – Globales Design, Anwendungsstil, Mauszeiger,
//! Fensterdekoration, Wallpaper und Leisten – bleibt beim Wechsel, wie es ist.
//!
//! Neben den Einstellungen von Plasma gibt es Kopien im Benutzerordner, die `mikos-look` anlegt
//! und die sonst dunkel blieben:
//!
//! - `~/.config/gtk-4.0/{gtk.css,gtk-dark.css,assets}` – libadwaita-Programme (GTK 4) lesen ihr
//!   Theme nur von dort. Ersetzt wird nur, was eine Kopie eines MikOS-Themes ist; eine eigene
//!   `gtk.css` bleibt unberührt. Ist das GTK-Theme Breeze (MikOS seit dem 15.12.2026), bleibt der
//!   Ordner ganz in Plasmas Hand: kde-gtk-config schreibt dort die Farben des Farbschemas hinein.
//! - `~/.themes/<GTK-Theme>` und die Flatpak-Vorgabe `GTK_THEME` – für Programme aus Flatpak; nicht bei
//!   Breeze (dort nimmt Flatpak die Erweiterung von Flathub, und `GTK_THEME` wird zurückgenommen).
//! - `~/.config/Kvantum/<KVANTUM_DIR>` – eine Kopie des Kvantum-Ordners, ebenfalls für Flatpak.
//!   Sie hat Vorrang vor dem System und wird für das Theme der Darstellung aufgefrischt.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use crate::run::Runner;
use crate::{accent, overview, theme, Defaults, Env};

/// Was der Schalter umstellt: Kennung wie in der Übersicht, Schlüssel der Vorgaben (ohne `LIGHT_`),
/// Bezeichnung. In dieser Reihenfolge wird angewendet.
const PARTS: [(&str, &str, &str); 5] = [
    ("color-scheme", "COLOR_SCHEME", "Farbschema"),
    ("plasma-theme", "PLASMA_THEME", "Plasma-Stil"),
    ("icons", "ICON_THEME", "Icons"),
    ("kvantum", "KVANTUM_THEME", "Kvantum-Theme"),
    ("gtk-theme", "GTK_THEME", "GTK-Theme"),
];

/// Der Stand für die Oberfläche.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct State {
    /// Gibt es den Schalter? Nur, wenn die Vorgaben beide Darstellungen vollständig nennen.
    pub available: bool,
    /// `light`, `dark` oder leer, wenn das Farbschema zu keiner der beiden gehört
    pub current: &'static str,
}

/// Gehört dieser Teil zu den Vorgaben? Kvantum ist freiwillig: MikOS zeichnet Qt-Programme seit dem
/// 15.12.2026 mit Breeze, das dem Farbschema folgt; nennen die Vorgaben kein Kvantum-Theme, bleibt es außen vor.
fn part_wanted(defaults: &Defaults, id: &str, key: &str) -> bool {
    id != "kvantum" || defaults.get(key).is_some() || defaults.get(&format!("{}{key}", overview::LIGHT_PREFIX)).is_some()
}

/// Nennen die Vorgaben beide Darstellungen vollständig?
pub fn available(defaults: Option<&Defaults>) -> bool {
    defaults.is_some_and(|d| {
        PARTS.iter().filter(|(id, key, _)| part_wanted(d, id, key))
            .all(|(_, key, _)| d.get(key).is_some() && d.get(&format!("{}{key}", overview::LIGHT_PREFIX)).is_some())
    })
}

/// Welche Darstellung gilt, erkennbar am Farbschema.
pub fn state(env: &Env, defaults: Option<&Defaults>) -> State {
    let Some(d) = defaults.filter(|d| available(Some(d))) else {
        return State { available: false, current: "" };
    };
    let scheme = overview::read_setting(env, "kdeglobals", "General", "ColorScheme").unwrap_or_default();
    let current = if Some(scheme.as_str()) == d.get("LIGHT_COLOR_SCHEME") {
        "light"
    } else if Some(scheme.as_str()) == d.get("COLOR_SCHEME") {
        "dark"
    } else {
        ""
    };
    State { available: true, current }
}

/// Was die Darstellung einstellt: Kennung → Wert (das Kvantum-Theme in der Fassung ohne Akzentfarbe).
pub(crate) fn targets(defaults: &Defaults, light: bool) -> BTreeMap<String, String> {
    PARTS.iter()
        .filter_map(|(id, key, _)| overview::expected_value(defaults, key, light).map(|v| ((*id).to_string(), v.to_string())))
        .collect()
}

/// Als JSON für die Oberfläche.
pub fn state_json(env: &Env, defaults: Option<&Defaults>) -> String {
    serde_json::to_string(&state(env, defaults)).unwrap_or_else(|_| "{}".to_string())
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| (*a).to_string()).collect()
}

/// Kopiert einen Ordner samt Inhalt. Verknüpfungen werden als Verknüpfungen übernommen.
fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            let link = std::fs::read_link(&source)?;
            let _ = std::fs::remove_file(&target);
            std::os::unix::fs::symlink(link, &target)?;
        } else if kind.is_dir() {
            copy_dir(&source, &target)?;
        } else {
            std::fs::copy(&source, &target)?;
        }
    }
    Ok(())
}

/// Frischt in der Kopie des Kvantum-Ordners im Benutzerordner (von `mikos-look`) das Theme der
/// Darstellung auf. Nach einem Update des Theme-Pakets stünde dort sonst der alte Stand – und die
/// Kopie hat Vorrang vor dem System.
fn refresh_kvantum_copy(env: &Env, defaults: &Defaults, theme_name: &str) {
    let Some((source, dir)) = accent::kvantum_source(env, Some(defaults)) else { return };
    let copy = env.config_home.join("Kvantum").join(dir);
    if !copy.is_dir() {
        return;
    }
    for ext in ["kvconfig", "svg"] {
        let file = format!("{theme_name}.{ext}");
        if let Ok(content) = std::fs::read(source.join(&file)) {
            if std::fs::read(copy.join(&file)).ok().as_deref() != Some(content.as_slice()) {
                let _ = std::fs::write(copy.join(&file), content);
            }
        }
    }
}

/// Ersetzt die Kopie für libadwaita-Programme (`~/.config/gtk-4.0`) durch die des Themes der
/// Darstellung – aber nur, wenn dort keine oder die Kopie eines MikOS-Themes liegt.
/// Gibt einen Hinweis zurück, wenn eine eigene Datei im Weg ist.
fn replace_gtk4_copy(env: &Env, defaults: &Defaults, target: &Path) -> Option<String> {
    // Breeze folgt dem Farbschema über die Dateien, die Plasma dort anlegt – eine Kopie würde sie überdecken
    if target.file_name().and_then(|n| n.to_str()).is_some_and(|n| n == "Breeze" || n == "Breeze-Dark") {
        return None;
    }
    let dir = env.config_home.join("gtk-4.0");
    let css = dir.join("gtk.css");
    if let Ok(present) = std::fs::read(&css) {
        let ours = [false, true].iter()
            .filter_map(|light| overview::expected_value(defaults, "GTK_THEME", *light))
            .filter_map(|name| theme::find_in_data(env, &format!("themes/{name}/gtk-4.0/gtk.css")))
            .any(|file| std::fs::read(file).ok().as_deref() == Some(present.as_slice()));
        if !ours {
            return Some(" In ~/.config/gtk-4.0 liegt eine eigene gtk.css; sie ist unverändert geblieben, \
                          GTK-4-Programme folgen der Darstellung deshalb nicht.".to_string());
        }
    }
    let source = target.join("gtk-4.0");
    if !source.join("gtk.css").is_file() {
        return None;
    }
    let result = (|| -> std::io::Result<()> {
        std::fs::create_dir_all(&dir)?;
        for file in ["gtk.css", "gtk-dark.css"] {
            if source.join(file).is_file() {
                std::fs::copy(source.join(file), dir.join(file))?;
            }
        }
        if source.join("assets").is_dir() {
            let _ = std::fs::remove_dir_all(dir.join("assets"));
            copy_dir(&source.join("assets"), &dir.join("assets"))?;
        }
        Ok(())
    })();
    result.err().map(|e| format!(" Die Kopie für GTK-4-Programme ließ sich nicht ersetzen ({e})."))
}

/// Stellt die Darstellung um. Gibt Erfolg und einen Text für die Oberfläche zurück.
pub fn apply(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>, light: bool, now: u64) -> (bool, String) {
    switch(runner, env, defaults, light, now, true)
}

/// Gehört das Farbschema dieser Einstellungen zur hellen (`Some(true)`) oder dunklen
/// (`Some(false)`) Darstellung von MikOS?
pub(crate) fn mode_of(defaults: Option<&Defaults>, components: &BTreeMap<String, String>) -> Option<bool> {
    let d = defaults.filter(|d| available(Some(d)))?;
    let scheme = components.get("color-scheme")?;
    if Some(scheme.as_str()) == d.get("LIGHT_COLOR_SCHEME") {
        Some(true)
    } else if Some(scheme.as_str()) == d.get("COLOR_SCHEME") {
        Some(false)
    } else {
        None
    }
}

/// Für ein Theme oder Profil, das gleich angewendet wird: Ist sein Farbschema eine der beiden
/// Darstellungen von MikOS und gilt gerade die andere (oder keine), wird zuerst umgestellt – sonst
/// blieben die Kopien für GTK 4 und Flatpak und die GNOME-Einstellungen in der alten Darstellung.
/// Den Stand davor hält der Aufrufer selbst fest. Gibt zurück, was die Umstellung schon gesetzt
/// hat (Kennung → Wert), oder den Grund, warum sie scheiterte.
pub(crate) fn follow(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>, components: &BTreeMap<String, String>,
                     now: u64) -> Result<BTreeMap<String, String>, String> {
    let (Some(light), Some(d)) = (mode_of(defaults, components), defaults) else { return Ok(BTreeMap::new()) };
    if state(env, defaults).current == if light { "light" } else { "dark" } {
        return Ok(BTreeMap::new());
    }
    match switch(runner, env, defaults, light, now, false) {
        (true, _) => Ok(targets(d, light)),
        (false, why) => Err(why),
    }
}

fn switch(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>, light: bool, now: u64, remember: bool) -> (bool, String) {
    let Some(d) = defaults.filter(|d| available(Some(d))) else {
        return (false, "Die Vorgaben nennen keine helle und dunkle Darstellung; nichts geändert.".to_string());
    };
    let name = if light { "helle" } else { "dunkle" };
    let mut targets: Vec<(&str, &str, String)> = PARTS.iter()
        .filter(|(id, key, _)| part_wanted(d, id, key))
        .map(|(id, key, label)| (*id, *label, overview::expected_value(d, key, light).unwrap_or_default().to_string()))
        .collect();

    // Erst prüfen, dann ändern: Fehlt ein Teil, bleibt alles, wie es ist.
    let missing: Vec<String> = targets.iter()
        .filter(|(id, _, value)| !theme::is_installed(env, id, value))
        .map(|(_, label, value)| format!("{label} „{value}“"))
        .collect();
    if !missing.is_empty() {
        return (false, format!("Die {name} Darstellung ist auf diesem Rechner nicht vollständig installiert (es fehlt: {}). \
                                Nichts geändert – bitte zuerst das System aktualisieren (sudo pacman -Syu).", missing.join(", ")));
    }

    // Mit eigener Akzentfarbe: das Kvantum-Theme in dieser Farbe, frisch aus der Vorlage der Darstellung
    if let Some(kvantum) = targets.iter().position(|(id, _, _)| *id == "kvantum") {
        refresh_kvantum_copy(env, d, &targets[kvantum].2);
        if let Some(color) = accent::chosen(env) {
            if let Ok(made) = accent::generate_kvantum(env, Some(d), &color) {
                if let Some((_, generated)) = made.into_iter().find(|(from, _)| *from == targets[kvantum].2) {
                    targets[kvantum].2 = generated;
                }
            }
        }
    }

    let mut target_map: BTreeMap<String, String> = theme::current_map(env);
    for (id, _, value) in &targets {
        target_map.insert((*id).to_string(), value.clone());
    }
    if remember {
        theme::remember_previous(env, &target_map, now);
    }

    // Was in beiden Darstellungen dasselbe ist und schon gilt (der Plasma-Stil von MikOS folgt dem Farbschema),
    // wird nicht noch einmal gesetzt: Plasmas Werkzeuge lehnen es teils ab, den geltenden Wert erneut anzuwenden.
    let now_set = theme::current_map(env);
    let same_in_both = |id: &str| PARTS.iter().find(|(i, _, _)| *i == id)
        .is_some_and(|(_, key, _)| d.get(key).is_some() && d.get(key) == d.get(&format!("{}{key}", overview::LIGHT_PREFIX)));
    let mut failures = Vec::new();
    for (id, label, value) in &targets {
        if same_in_both(id) && now_set.get(*id) == Some(value) {
            continue;
        }
        if let Some(why) = theme::apply_component(runner, env, id, value) {
            failures.push(format!("{label}: {why}"));
        }
    }

    // Was GTK-Programme außerhalb von Plasmas Einstellungen lesen
    let gtk = &targets.iter().find(|(id, _, _)| *id == "gtk-theme").expect("GTK gehört dazu").2;
    let icons = &targets.iter().find(|(id, _, _)| *id == "icons").expect("Icons gehören dazu").2;
    let mut notes = String::new();
    if let Some(dir) = theme::find_in_data(env, &format!("themes/{gtk}")) {
        if let Some(note) = replace_gtk4_copy(env, d, &dir) {
            notes.push_str(&note);
        }
        // Flatpak: nur, wenn es Flatpak gibt; dann auch die Kopie, die Flatpak-Programme sehen.
        // Nicht bei Breeze: Es folgt dem Farbschema über ~/.config, Flatpak holt das Theme als Erweiterung von
        // Flathub – und eine Kopie in ~/.themes hätte Vorrang vor dem System. Die dunkle Fassung von Breeze
        // verweist dazu auf ../../Breeze-Dark; als einzelne Kopie zeigten GTK-Programme nur noch Text (15.12.2026).
        let breeze = gtk == "Breeze" || gtk == "Breeze-Dark";
        if breeze {
            let _ = runner.run("flatpak", &args(&["override", "--user", "--unset-env=GTK_THEME"]));
        } else if matches!(runner.run("flatpak", &args(&["override", "--user", &format!("--env=GTK_THEME={gtk}")])), Ok(out) if out.code == 0) {
            let copy = env.home.join(".themes").join(gtk);
            if !copy.exists() {
                if let Err(e) = copy_dir(&dir, &copy) {
                    notes.push_str(&format!(" Die Kopie des GTK-Themes für Flatpak-Programme ließ sich nicht anlegen ({e})."));
                }
            }
        }
    }
    // GNOME-Einstellungen, die manche GTK-Programme direkt lesen; ohne gsettings nichts zu tun
    let scheme = if light { "default" } else { "prefer-dark" };
    for (key, value) in [("color-scheme", scheme), ("gtk-theme", gtk.as_str()), ("icon-theme", icons.as_str())] {
        let _ = runner.run("gsettings", &args(&["set", "org.gnome.desktop.interface", key, value]));
    }

    if failures.is_empty() {
        (true, format!("Die {name} Darstellung ist eingestellt. {}{notes}", theme::RESTART_HINT))
    } else {
        (false, format!("Die {name} Darstellung ist nur zum Teil eingestellt. {}{notes}", failures.join("; ")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::RecordingRunner;
    use std::fs;
    use std::path::PathBuf;

    const DEFAULTS: &str = "COLOR_SCHEME=\"Nacht\"\nPLASMA_THEME=\"Stil-dunkel\"\nICON_THEME=\"Symbole-Dunkel\"\n\
                            KVANTUM_DIR=\"Frost\"\nKVANTUM_THEME=\"FrostDark\"\nGTK_THEME=\"Gtk-Dunkel\"\nWIDGET_STYLE=\"kvantum\"\n\
                            ACCENT_COLOR=\"#6cb4ee\"\n\
                            LIGHT_COLOR_SCHEME=\"Tag\"\nLIGHT_PLASMA_THEME=\"Stil-hell\"\nLIGHT_ICON_THEME=\"Symbole-Hell\"\n\
                            LIGHT_KVANTUM_THEME=\"Frost\"\nLIGHT_GTK_THEME=\"Gtk-Hell\"\nLIGHT_ACCENT_COLOR=\"#3f6fb5\"\n";

    /// Ein MikOS im Auslieferungszustand (dunkel), beide Darstellungen installiert, die Kopien
    /// von `mikos-look` im Benutzerordner – der Kvantum-Ordner dort im alten Stand.
    fn scratch(name: &str) -> (Env, PathBuf) {
        let root = std::env::temp_dir().join(format!("desktop-studio-appearance-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home/anna/.config");
        let share = root.join("usr/share");
        for dir in ["color-schemes", "plasma/desktoptheme/Stil-dunkel", "plasma/desktoptheme/Stil-hell", "Kvantum/Frost",
                    "themes/Gtk-Dunkel/gtk-4.0/assets", "themes/Gtk-Hell/gtk-4.0/assets", "themes/Gtk-Hell/gtk-3.0",
                    "icons/Symbole-Dunkel", "icons/Symbole-Hell"] {
            fs::create_dir_all(share.join(dir)).unwrap();
        }
        fs::create_dir_all(config.join("Kvantum/Frost")).unwrap();
        fs::write(root.join("defaults.conf"), DEFAULTS).unwrap();
        let mut env = Env::with_dirs(config.clone(), Vec::new(), root.join("defaults.conf"), root.join("os-release"));
        env.data_dirs = vec![share.clone()];
        for (scheme, accent) in [("Nacht", "108,180,238"), ("Tag", "63,111,181")] {
            fs::write(share.join(format!("color-schemes/{scheme}.colors")),
                      format!("[Colors:Window]\nBackgroundNormal=36,41,50\n[Colors:Selection]\nBackgroundNormal={accent}\n")).unwrap();
        }
        for icons in ["Symbole-Dunkel", "Symbole-Hell"] {
            fs::write(share.join(format!("icons/{icons}/index.theme")), "").unwrap();
        }
        fs::write(share.join("Kvantum/Frost/FrostDark.kvconfig"), "highlight.color=#6cb4ee\n").unwrap();
        fs::write(share.join("Kvantum/Frost/FrostDark.svg"), "<svg fill=\"#6cb4ee\"/>").unwrap();
        fs::write(share.join("Kvantum/Frost/Frost.kvconfig"), "highlight.color=#3f6fb5\n").unwrap();
        fs::write(share.join("Kvantum/Frost/Frost.svg"), "<svg fill=\"#3f6fb5\"/>").unwrap();
        for (theme, css) in [("Gtk-Dunkel", "dunkel"), ("Gtk-Hell", "hell")] {
            fs::write(share.join(format!("themes/{theme}/gtk-4.0/gtk.css")), format!("/* {css} */")).unwrap();
            fs::write(share.join(format!("themes/{theme}/gtk-4.0/gtk-dark.css")), format!("/* {css}, dunkel */")).unwrap();
            fs::write(share.join(format!("themes/{theme}/gtk-4.0/assets/knopf.png")), css).unwrap();
        }
        fs::write(share.join("themes/Gtk-Hell/gtk-3.0/gtk.css"), "/* hell 3 */").unwrap();
        // Kopien von mikos-look: Kvantum im alten Stand, GTK 4 dunkel
        fs::write(config.join("Kvantum/Frost/Frost.kvconfig"), "highlight.color=#5e81ac\n").unwrap();
        fs::write(config.join("Kvantum/Frost/FrostDark.kvconfig"), "highlight.color=#6cb4ee\n").unwrap();
        fs::create_dir_all(config.join("gtk-4.0/assets")).unwrap();
        fs::write(config.join("gtk-4.0/gtk.css"), "/* dunkel */").unwrap();
        fs::write(config.join("gtk-4.0/assets/knopf.png"), "dunkel").unwrap();
        fs::write(config.join("gtk-4.0/assets/alt.png"), "von früher").unwrap();
        fs::write(config.join("kdeglobals"), "[General]\nColorScheme=Nacht\n[Icons]\nTheme=Symbole-Dunkel\n").unwrap();
        fs::write(config.join("Kvantum/kvantum.kvconfig"), "[General]\ntheme=FrostDark\n").unwrap();
        (env, root)
    }

    fn calls(r: &RecordingRunner) -> Vec<String> {
        r.calls.iter().map(|c| c.join(" ")).collect()
    }

    #[test]
    fn stand_erkennen() {
        let (env, root) = scratch("stand");
        let d = Defaults::load(&env.defaults_file).unwrap();
        assert_eq!(state(&env, Some(&d)), State { available: true, current: "dark" });
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Tag\n").unwrap();
        assert_eq!(state(&env, Some(&d)).current, "light");
        assert!(overview::is_light(&env, Some(&d)));
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=BreezeLight\n").unwrap();
        assert_eq!(state(&env, Some(&d)).current, "");
        assert!(state_json(&env, Some(&d)).contains("\"available\":true"));
        // ohne vollständige helle Vorgaben gibt es den Schalter nicht
        let partial = Defaults::parse(&DEFAULTS.replace("LIGHT_GTK_THEME=\"Gtk-Hell\"\n", ""));
        assert_eq!(state(&env, Some(&partial)), State { available: false, current: "" });
        assert_eq!(state(&env, None), State { available: false, current: "" });
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn auf_hell_und_zurueck() {
        let (env, root) = scratch("wechsel");
        let d = Defaults::load(&env.defaults_file).unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, Some(&d), true, 1000);
        assert!(ok, "{text}");
        assert!(text.starts_with("Die helle Darstellung ist eingestellt."), "{text}");
        assert_eq!(calls(&r), [
            "plasma-apply-colorscheme Tag",
            "plasma-apply-desktoptheme Stil-hell",
            "kwriteconfig6 --file kdeglobals --group Icons --key Theme Symbole-Hell",
            "kwriteconfig6 --file Kvantum/kvantum.kvconfig --group General --key theme Frost",
            "busctl --user call org.kde.GtkConfig /GtkConfig org.kde.GtkConfig setGtkTheme s Gtk-Hell",
            "flatpak override --user --env=GTK_THEME=Gtk-Hell",
            "gsettings set org.gnome.desktop.interface color-scheme default",
            "gsettings set org.gnome.desktop.interface gtk-theme Gtk-Hell",
            "gsettings set org.gnome.desktop.interface icon-theme Symbole-Hell",
        ]);
        let config = &env.config_home;
        // GTK 4: die Kopie des hellen Themes, alte Grafiken weg
        assert_eq!(fs::read_to_string(config.join("gtk-4.0/gtk.css")).unwrap(), "/* hell */");
        assert_eq!(fs::read_to_string(config.join("gtk-4.0/gtk-dark.css")).unwrap(), "/* hell, dunkel */");
        assert_eq!(fs::read_to_string(config.join("gtk-4.0/assets/knopf.png")).unwrap(), "hell");
        assert!(!config.join("gtk-4.0/assets/alt.png").exists());
        // Flatpak: Kopie des GTK-Themes in ~/.themes
        assert_eq!(fs::read_to_string(env.home.join(".themes/Gtk-Hell/gtk-3.0/gtk.css")).unwrap(), "/* hell 3 */");
        // Kvantum: die Kopie im Benutzerordner hat jetzt den Stand des Systems
        assert_eq!(fs::read_to_string(config.join("Kvantum/Frost/Frost.kvconfig")).unwrap(), "highlight.color=#3f6fb5\n");
        assert_eq!(fs::read_to_string(config.join("Kvantum/Frost/Frost.svg")).unwrap(), "<svg fill=\"#3f6fb5\"/>");
        // der Stand davor ist festgehalten, das Wallpaper ist nicht angefasst
        let previous = theme::saved(&env).into_iter().find(|(slug, _)| slug == "vor-dem-letzten-wechsel").unwrap();
        assert_eq!(previous.1.components.get("color-scheme").map(String::as_str), Some("Nacht"));
        assert!(!calls(&r).iter().any(|c| c.contains("wallpaper")));

        // zurück auf dunkel (die Attrappe ändert die Dateien von Plasma nicht; hier von Hand)
        fs::write(config.join("kdeglobals"), "[General]\nColorScheme=Tag\n").unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, Some(&d), false, 1001);
        assert!(ok && text.starts_with("Die dunkle Darstellung ist eingestellt."), "{text}");
        assert_eq!(&calls(&r)[..2], ["plasma-apply-colorscheme Nacht", "plasma-apply-desktoptheme Stil-dunkel"]);
        assert!(calls(&r).contains(&"gsettings set org.gnome.desktop.interface color-scheme prefer-dark".to_string()));
        assert_eq!(fs::read_to_string(config.join("gtk-4.0/gtk.css")).unwrap(), "/* dunkel */");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn mit_eigener_akzentfarbe_und_eigener_gtk_css() {
        let (env, root) = scratch("eigen");
        let d = Defaults::load(&env.defaults_file).unwrap();
        fs::write(env.config_home.join("kdeglobals"), "[General]\nAccentColor=191,97,106\nColorScheme=Nacht\n").unwrap();
        fs::write(env.config_home.join("gtk-4.0/gtk.css"), "/* meine eigene */").unwrap();
        let mut r = RecordingRunner { missing: vec!["flatpak".into(), "gsettings".into()], ..Default::default() };
        let (ok, text) = apply(&mut r, &env, Some(&d), true, 1000);
        assert!(ok, "{text}");
        // Qt-Programme: das Kvantum-Theme in der eigenen Farbe, aus der hellen Vorlage
        assert!(calls(&r).contains(&"kwriteconfig6 --file Kvantum/kvantum.kvconfig --group General --key theme MikOSAkzent".to_string()), "{:?}", calls(&r));
        assert_eq!(fs::read_to_string(env.config_home.join("Kvantum/MikOSAkzent/MikOSAkzent.kvconfig")).unwrap(),
                   "highlight.color=#bf616a\n");
        // die eigene gtk.css bleibt, und die Meldung sagt es; ohne Flatpak keine Kopie in ~/.themes
        assert_eq!(fs::read_to_string(env.config_home.join("gtk-4.0/gtk.css")).unwrap(), "/* meine eigene */");
        assert!(text.contains("eigene gtk.css"), "{text}");
        assert!(!env.home.join(".themes").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn fehlt_ein_teil_bleibt_alles_wie_es_ist() {
        let (env, root) = scratch("fehlt");
        let d = Defaults::load(&env.defaults_file).unwrap();
        fs::remove_dir_all(root.join("usr/share/plasma/desktoptheme/Stil-hell")).unwrap();
        fs::remove_file(root.join("usr/share/color-schemes/Tag.colors")).unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, Some(&d), true, 1000);
        assert!(!ok && text.contains("Farbschema „Tag“, Plasma-Stil „Stil-hell“") && text.contains("sudo pacman -Syu"), "{text}");
        assert!(r.calls.is_empty());
        assert_eq!(fs::read_to_string(env.config_home.join("gtk-4.0/gtk.css")).unwrap(), "/* dunkel */");
        assert!(theme::saved(&env).is_empty(), "nichts festgehalten, weil nichts geändert wurde");
        // ohne helle Vorgaben: nichts
        let mut r = RecordingRunner::default();
        assert!(!apply(&mut r, &env, Some(&Defaults::parse("COLOR_SCHEME=\"Nacht\"\n")), true, 1000).0);
        assert!(r.calls.is_empty());
        // scheitert ein Schritt, sagt die Meldung welcher
        fs::write(root.join("usr/share/color-schemes/Tag.colors"), "").unwrap();
        fs::create_dir_all(root.join("usr/share/plasma/desktoptheme/Stil-hell")).unwrap();
        let mut r = RecordingRunner { failing: vec![("plasma-apply-desktoptheme".into(), "kaputt".into())], ..Default::default() };
        let (ok, text) = apply(&mut r, &env, Some(&d), true, 1000);
        assert!(!ok && text.starts_with("Die helle Darstellung ist nur zum Teil eingestellt.") && text.contains("Plasma-Stil: kaputt"), "{text}");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn uebersicht_vergleicht_mit_der_geltenden_darstellung() {
        let (env, root) = scratch("uebersicht");
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Tag\n[Icons]\nTheme=Symbole-Hell\n").unwrap();
        let o = crate::Overview::read(&env);
        assert!(o.light);
        let row = |id: &str| o.rows.iter().find(|r| r.id == id).unwrap().clone();
        assert_eq!((row("color-scheme").expected.as_str(), row("color-scheme").state), ("Tag", crate::State::Match));
        assert_eq!((row("icons").expected.as_str(), row("icons").state), ("Symbole-Hell", crate::State::Match));
        // was keinen hellen Wert hat, wird mit dem gemeinsamen verglichen
        assert_eq!(row("widget-style").expected, "kvantum");
        // Kvantum steht noch auf dunkel: das ist in der hellen Darstellung eine Abweichung
        assert_eq!((row("kvantum").expected.as_str(), row("kvantum").state), ("Frost", crate::State::Differs));
        assert!(o.to_text().contains(", helle Darstellung"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rueckgaengig_auf_der_theme_seite_nimmt_die_darstellung_mit() {
        let (env, root) = scratch("rueckgaengig");
        let d = Defaults::load(&env.defaults_file).unwrap();
        assert!(apply(&mut RecordingRunner::default(), &env, Some(&d), true, 1000).0);
        let config = &env.config_home;
        assert_eq!(fs::read_to_string(config.join("gtk-4.0/gtk.css")).unwrap(), "/* hell */");
        // so, wie Plasma die Dateien nach dem Umstellen hinterlässt
        fs::write(config.join("kdeglobals"), "[General]\nColorScheme=Tag\n[Icons]\nTheme=Symbole-Hell\n").unwrap();
        fs::write(config.join("Kvantum/kvantum.kvconfig"), "[General]\ntheme=Frost\n").unwrap();

        // „Rückgängig“ auf der Theme-Seite: der Stand davor, mit dem Schalter für GTK 4 und Flatpak
        let mut r = RecordingRunner::default();
        let (ok, text) = theme::apply(&mut r, &env, Some(&d), &format!("saved:{}", theme::PREVIOUS_SLUG), 2000);
        assert!(ok, "{text}");
        let calls = calls(&r);
        assert!(calls.contains(&"gsettings set org.gnome.desktop.interface color-scheme prefer-dark".to_string()), "{calls:?}");
        assert_eq!(calls.iter().filter(|c| c.as_str() == "plasma-apply-colorscheme Nacht").count(), 1, "nicht doppelt: {calls:?}");
        assert_eq!(fs::read_to_string(config.join("gtk-4.0/gtk.css")).unwrap(), "/* dunkel */");
        // der festgehaltene Stand bleibt, wie er war
        let previous = theme::saved(&env).into_iter().find(|(slug, _)| slug == theme::PREVIOUS_SLUG).unwrap();
        assert_eq!(previous.1.created, 1000);
        fs::remove_dir_all(root).unwrap();
    }

    /// Wie MikOS seit dem 15.12.2026: kein Kvantum in den Vorgaben, der Plasma-Stil ist in beiden
    /// Darstellungen derselbe. Der Schalter gibt es trotzdem, Kvantum bleibt unberührt, und der schon
    /// geltende Plasma-Stil wird nicht noch einmal gesetzt.
    #[test]
    fn ohne_kvantum_und_mit_einem_plasma_stil_fuer_beide() {
        let (env, root) = scratch("breeze");
        let text = "COLOR_SCHEME=\"Nacht\"\nPLASMA_THEME=\"Stil-dunkel\"\nICON_THEME=\"Symbole-Dunkel\"\nGTK_THEME=\"Gtk-Dunkel\"\n\
                    WIDGET_STYLE=\"Breeze\"\nLIGHT_COLOR_SCHEME=\"Tag\"\nLIGHT_PLASMA_THEME=\"Stil-dunkel\"\n\
                    LIGHT_ICON_THEME=\"Symbole-Hell\"\nLIGHT_GTK_THEME=\"Gtk-Hell\"\n";
        fs::write(&env.defaults_file, text).unwrap();
        let d = Defaults::load(&env.defaults_file).unwrap();
        fs::write(env.config_home.join("plasmarc"), "[Theme]\nname=Stil-dunkel\n").unwrap();
        assert_eq!(state(&env, Some(&d)), State { available: true, current: "dark" });
        assert!(!targets(&d, true).contains_key("kvantum"));
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, Some(&d), true, 1000);
        assert!(ok, "{text}");
        let made = calls(&r);
        assert_eq!(&made[..3], [
            "plasma-apply-colorscheme Tag",
            "kwriteconfig6 --file kdeglobals --group Icons --key Theme Symbole-Hell",
            "busctl --user call org.kde.GtkConfig /GtkConfig org.kde.GtkConfig setGtkTheme s Gtk-Hell",
        ]);
        assert!(made.iter().all(|c| !c.contains("Kvantum") && !c.contains("desktoptheme")), "{made:?}");
        // die Kvantum-Einstellung des Benutzers bleibt, wie sie war
        assert_eq!(fs::read_to_string(env.config_home.join("Kvantum/kvantum.kvconfig")).unwrap(), "[General]\ntheme=FrostDark\n");
        // ein anderer Plasma-Stil als der der Vorgaben wird dagegen umgestellt
        fs::write(env.config_home.join("plasmarc"), "[Theme]\nname=Fremd\n").unwrap();
        let mut r = RecordingRunner::default();
        assert!(apply(&mut r, &env, Some(&d), false, 1001).0);
        assert!(calls(&r).contains(&"plasma-apply-desktoptheme Stil-dunkel".to_string()));
        fs::remove_dir_all(root).unwrap();
    }

    /// GTK-Theme Breeze (MikOS seit dem 15.12.2026): Die Dateien, die Plasma in ~/.config/gtk-4.0 anlegt,
    /// bleiben unberührt, auch beim Wechsel der Darstellung; in ~/.themes entsteht keine Kopie.
    #[test]
    fn mit_breeze_bleibt_gtk4_in_plasmas_hand() {
        let (env, root) = scratch("breeze-gtk");
        let text = "COLOR_SCHEME=\"Nacht\"\nPLASMA_THEME=\"Stil-dunkel\"\nICON_THEME=\"Symbole-Dunkel\"\nGTK_THEME=\"Breeze\"\n\
                    WIDGET_STYLE=\"Breeze\"\nLIGHT_COLOR_SCHEME=\"Tag\"\nLIGHT_PLASMA_THEME=\"Stil-hell\"\n\
                    LIGHT_ICON_THEME=\"Symbole-Hell\"\nLIGHT_GTK_THEME=\"Breeze\"\n";
        fs::write(&env.defaults_file, text).unwrap();
        let share = env.data_dirs[0].clone();
        fs::create_dir_all(share.join("themes/Breeze/gtk-4.0/assets")).unwrap();
        fs::write(share.join("themes/Breeze/gtk-4.0/gtk.css"), "/* breeze */").unwrap();
        let plasma = "@import 'colors.css';\n";
        fs::write(env.config_home.join("gtk-4.0/gtk.css"), plasma).unwrap();
        let _ = fs::remove_dir_all(env.config_home.join("gtk-4.0/assets"));
        let d = Defaults::load(&env.defaults_file).unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, Some(&d), true, 1000);
        assert!(ok, "{text}");
        assert!(!text.contains("eigene gtk.css"), "{text}");
        assert_eq!(fs::read_to_string(env.config_home.join("gtk-4.0/gtk.css")).unwrap(), plasma);
        assert!(!env.config_home.join("gtk-4.0/assets").exists());
        assert!(!env.home.join(".themes/Breeze").exists(), "keine Kopie in ~/.themes: sie hätte Vorrang vor dem System");
        assert!(calls(&r).contains(&"flatpak override --user --unset-env=GTK_THEME".to_string()));
        assert!(calls(&r).contains(&"gsettings set org.gnome.desktop.interface color-scheme default".to_string()));
        fs::remove_dir_all(root).unwrap();
    }
}
