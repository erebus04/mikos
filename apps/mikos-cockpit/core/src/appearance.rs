//! Hell oder dunkel: die beiden Darstellungen von MikOS.
//!
//! Die Vorgaben nennen für vier Einstellungen eine helle Fassung (`LIGHT_COLOR_SCHEME` …, siehe
//! docs/VORGABEN.md); alles andere – Globales Design, Anwendungsstil, Mauszeiger,
//! Fensterdekoration, Wallpaper und Leisten – bleibt beim Wechsel, wie es ist.
//!
//! Weitere dunkle Farbschemas („Farbton“, seit 0.37): Die Vorgaben können unter `DARK_COLOR_SCHEMES`
//! neben `COLOR_SCHEME` weitere dunkle Farbschemas nennen (MikOS Mitternacht, MikOS Fjord). Sie gehören
//! zur dunklen Darstellung – Icons, Plasma-Stil und GTK bleiben dieselben –, nur das Farbschema ist ein
//! anderes ([`variants`], [`apply_variant`]).
//!
//! Icon-Themes (seit 0.43): Neben MikOS gibt es die Icons Nordlicht, Alpenglühen und Kontur, jede als
//! `<Name>-Dark` und `<Name>-Light` ([`ICON_STYLES`]). Gilt eines davon, bleibt es beim Wechsel der
//! Darstellung – in deren Fassung ([`icon_target`]); gewählt wird es mit [`apply_icon_style`].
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

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use crate::run::Runner;
use crate::{overview, theme, Defaults, Env};

/// Was der Schalter umstellt: Kennung wie in der Übersicht, Schlüssel der Vorgaben (ohne `LIGHT_`),
/// Bezeichnung. In dieser Reihenfolge wird angewendet.
const PARTS: [(&str, &str, &str); 4] = [
    ("color-scheme", "COLOR_SCHEME", "Farbschema"),
    ("plasma-theme", "PLASMA_THEME", "Plasma-Stil"),
    ("icons", "ICON_THEME", "Icons"),
    ("gtk-theme", "GTK_THEME", "GTK-Theme"),
];

/// Schlüssel der Vorgaben: weitere dunkle Farbschemas, durch Leerzeichen getrennt.
pub const DARK_SCHEMES_KEY: &str = "DARK_COLOR_SCHEMES";

/// Ein dunkles Farbschema zur Auswahl („Farbton“).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Variant {
    /// Kennung des Farbschemas (Dateiname ohne `.colors`)
    pub id: String,
    /// Anzeigename ohne das führende „MikOS“
    pub name: String,
    /// Fensterfarbe, Inhaltsfläche und Akzent als `#rrggbb` – für das Farbfeld
    pub window: String,
    pub view: String,
    pub accent: String,
}

/// Die Icon-Themes von MikOS: Kennung, Ordnername ohne `-Dark`/`-Light`, Name, Beschreibung.
/// Das erste ist das der Vorgaben.
pub const ICON_STYLES: [(&str, &str, &str, &str); 4] = [
    ("mikos", "MikOS", "MikOS", "Papierschnitt und Eis – so wird MikOS ausgeliefert"),
    ("nordlicht", "MikOS-Nordlicht", "Nordlicht", "Dunkle Flächen mit leuchtenden Kanten"),
    ("alpengluehen", "MikOS-Alpengluehen", "Alpenglühen", "Warme Farben, der Grat als Ordnerkante, runde Programme"),
    ("kontur", "MikOS-Kontur", "Kontur", "Linien in Text- und Akzentfarbe des Farbschemas"),
];

/// Ein Icon-Theme von MikOS zur Auswahl.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IconStyle {
    pub id: String,
    pub name: String,
    pub text: String,
    /// Pfad eines Ordner-Icons aus diesem Theme (Vorschau), leer, wenn es keins gibt
    pub preview: String,
    pub current: bool,
}

/// Der Stand für die Oberfläche.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct State {
    /// Gibt es den Schalter? Nur, wenn die Vorgaben beide Darstellungen vollständig nennen.
    pub available: bool,
    /// `light`, `dark` oder leer, wenn das Farbschema zu keiner der beiden gehört
    pub current: &'static str,
    /// das eingestellte Farbschema
    pub scheme: String,
    /// die dunklen Farbschemas zur Auswahl; leer, wenn es nur das eine gibt
    pub variants: Vec<Variant>,
    /// die Icon-Themes von MikOS, die für die geltende Darstellung installiert sind; leer, wenn es nur eines gibt
    pub icons: Vec<IconStyle>,
}

/// Die dunklen Farbschemas der Vorgaben: zuerst `COLOR_SCHEME`, dann die unter `DARK_COLOR_SCHEMES`.
/// Nur schlichte Namen (Buchstaben und Ziffern), jeder einmal.
pub fn dark_schemes(defaults: &Defaults) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    let extra = defaults.get(DARK_SCHEMES_KEY).unwrap_or_default();
    for name in defaults.get("COLOR_SCHEME").into_iter().chain(extra.split_whitespace()) {
        let plain = !name.is_empty() && name.len() <= 40 && name.bytes().all(|b| b.is_ascii_alphanumeric());
        if plain && !list.iter().any(|n| n == name) && Some(name) != defaults.get("LIGHT_COLOR_SCHEME") {
            list.push(name.to_string());
        }
    }
    list
}

/// Die dunklen Farbschemas, die installiert sind, mit Namen und Farben. Leer, wenn es nur eines gibt –
/// dann gibt es nichts auszuwählen.
pub fn variants(env: &Env, defaults: &Defaults) -> Vec<Variant> {
    let list: Vec<Variant> = dark_schemes(defaults)
        .into_iter()
        .filter_map(|id| {
            let colors = theme::scheme_colors(env, &id)?;
            let file = theme::find_in_data(env, &format!("color-schemes/{id}.colors"))?;
            let shown = crate::ini::Ini::load(&file).and_then(|ini| ini.get("General", "Name").map(str::to_string)).unwrap_or_else(|| id.clone());
            let name = shown.strip_prefix("MikOS ").unwrap_or(&shown).to_string();
            Some(Variant { id, name, window: colors.window, view: colors.view, accent: colors.accent })
        })
        .collect();
    if list.len() > 1 { list } else { Vec::new() }
}

/// Nennen die Vorgaben beide Darstellungen vollständig?
pub fn available(defaults: Option<&Defaults>) -> bool {
    defaults.is_some_and(|d| {
        PARTS.iter()
            .all(|(_, key, _)| d.get(key).is_some() && d.get(&format!("{}{key}", overview::LIGHT_PREFIX)).is_some())
    })
}

/// Welche Darstellung gilt, erkennbar am Farbschema.
pub fn state(env: &Env, defaults: Option<&Defaults>) -> State {
    let Some(d) = defaults.filter(|d| available(Some(d))) else {
        return State { available: false, current: "", scheme: String::new(), variants: Vec::new(), icons: Vec::new() };
    };
    let scheme = overview::read_setting(env, "kdeglobals", "General", "ColorScheme").unwrap_or_default();
    let current = if Some(scheme.as_str()) == d.get("LIGHT_COLOR_SCHEME") {
        "light"
    } else if dark_schemes(d).contains(&scheme) {
        "dark"
    } else {
        ""
    };
    State { available: true, current, scheme, variants: variants(env, d), icons: icon_styles(env, d, current == "light") }
}

/// Der Name eines Icon-Themes von MikOS in der Fassung für eine Darstellung.
fn icon_variant(stem: &str, light: bool) -> String {
    format!("{stem}-{}", if light { "Light" } else { "Dark" })
}

/// Zu welchem Icon-Theme von MikOS gehört dieser Wert (gleich welche Fassung)?
fn icon_style_of(value: &str) -> Option<&'static (&'static str, &'static str, &'static str, &'static str)> {
    ICON_STYLES.iter().find(|(_, stem, _, _)| value == icon_variant(stem, false) || value == icon_variant(stem, true))
}

/// Die Icons, die zu einer Darstellung gehören: die der Vorgaben – oder, gilt gerade ein anderes Icon-Theme
/// von MikOS, dessen Fassung für diese Darstellung, sofern sie installiert ist. Nennen die Vorgaben keine
/// Icons von MikOS, gilt einfach die Vorgabe.
pub(crate) fn icon_target(env: &Env, defaults: &Defaults, light: bool) -> Option<String> {
    let expected = overview::expected_value(defaults, "ICON_THEME", light)?;
    if icon_style_of(expected).is_some() {
        let current = overview::read_setting(env, "kdeglobals", "Icons", "Theme");
        if let Some((_, stem, _, _)) = current.as_deref().and_then(icon_style_of) {
            let wanted = icon_variant(stem, light);
            if theme::is_installed(env, "icons", &wanted) {
                return Some(wanted);
            }
        }
    }
    Some(expected.to_string())
}

/// Die Icon-Themes von MikOS, die für die Darstellung installiert sind. Leer, wenn die Vorgaben keine Icons
/// von MikOS nennen oder es nur eines gibt.
fn icon_styles(env: &Env, defaults: &Defaults, light: bool) -> Vec<IconStyle> {
    if !overview::expected_value(defaults, "ICON_THEME", light).is_some_and(|v| icon_style_of(v).is_some()) {
        return Vec::new();
    }
    let current = overview::read_setting(env, "kdeglobals", "Icons", "Theme").unwrap_or_default();
    let list: Vec<IconStyle> = ICON_STYLES.iter()
        .filter_map(|(id, stem, name, text)| {
            let theme = icon_variant(stem, light);
            let index = theme::find_in_data(env, &format!("icons/{theme}/index.theme"))?;
            let preview = index.parent().map(|dir| dir.join("scalable/places/folder-downloads.svg")).filter(|p| p.is_file());
            Some(IconStyle { id: (*id).to_string(), name: (*name).to_string(), text: (*text).to_string(),
                             preview: preview.map(|p| p.display().to_string()).unwrap_or_default(), current: current == theme })
        })
        .collect();
    if list.len() > 1 { list } else { Vec::new() }
}

/// Stellt ein Icon-Theme von MikOS ein (Kennung aus [`ICON_STYLES`]), in der Fassung für die geltende
/// Darstellung. Der Stand davor wird festgehalten („Zurücknehmen“ auf der Theme-Seite).
pub fn apply_icon_style(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>, id: &str, now: u64) -> (bool, String) {
    let Some(d) = defaults.filter(|d| available(Some(d))) else {
        return (false, "Die Vorgaben nennen keine helle und dunkle Darstellung; nichts geändert.".to_string());
    };
    let Some((_, stem, name, _)) = ICON_STYLES.iter().find(|(i, ..)| *i == id) else {
        return (false, "Diese Icons gehören nicht zu MikOS; nichts geändert.".to_string());
    };
    let wanted = icon_variant(stem, overview::is_light(env, Some(d)));
    if !theme::is_installed(env, "icons", &wanted) {
        return (false, format!("Die Icons „{name}“ sind auf diesem Rechner nicht installiert. Nichts geändert – bitte zuerst das System aktualisieren (sudo pacman -Syu)."));
    }
    if overview::read_setting(env, "kdeglobals", "Icons", "Theme").as_deref() == Some(wanted.as_str()) {
        return (true, format!("Die Icons „{name}“ sind schon eingestellt."));
    }
    let mut target = theme::current_map(env);
    target.insert("icons".to_string(), wanted.clone());
    theme::remember_previous(env, &target, now);
    if let Some(why) = theme::apply_component(runner, env, "icons", &wanted) {
        return (false, format!("Die Icons „{name}“ ließen sich nicht einstellen: {why}"));
    }
    // manche GTK-Programme lesen die Icons aus den GNOME-Einstellungen; ohne gsettings nichts zu tun
    let _ = runner.run("gsettings", &args(&["set", "org.gnome.desktop.interface", "icon-theme", &wanted]));
    (true, format!("Die Icons „{name}“ sind eingestellt. {}", theme::RESTART_HINT))
}

/// Was die Darstellung einstellt: Kennung → Wert.
pub(crate) fn targets(env: &Env, defaults: &Defaults, light: bool) -> BTreeMap<String, String> {
    PARTS.iter()
        .filter_map(|(id, key, _)| target_value(env, defaults, id, key, light).map(|v| ((*id).to_string(), v)))
        .collect()
}

/// Der Wert eines Teils für eine Darstellung: die Vorgabe, bei den Icons das geltende Icon-Theme von MikOS.
fn target_value(env: &Env, defaults: &Defaults, id: &str, key: &str, light: bool) -> Option<String> {
    if id == "icons" {
        icon_target(env, defaults, light)
    } else {
        overview::expected_value(defaults, key, light).map(str::to_string)
    }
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
    } else if dark_schemes(d).contains(scheme) {
        Some(false)
    } else {
        None
    }
}

/// Stellt ein dunkles Farbschema der Vorgaben ein („Farbton“). Gilt gerade die helle Darstellung (oder
/// keine von beiden), wird zuerst auf die dunkle umgestellt – Icons, Plasma-Stil und GTK gehören dazu.
/// Der Stand davor wird festgehalten („Zurücknehmen“ auf der Theme-Seite).
pub fn apply_variant(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>, scheme: &str, now: u64) -> (bool, String) {
    let Some(d) = defaults.filter(|d| available(Some(d))) else {
        return (false, "Die Vorgaben nennen keine helle und dunkle Darstellung; nichts geändert.".to_string());
    };
    if !dark_schemes(d).iter().any(|s| s == scheme) {
        return (false, "Dieses Farbschema gehört nicht zu den dunklen Farbschemas von MikOS; nichts geändert.".to_string());
    }
    if !theme::is_installed(env, "color-scheme", scheme) {
        return (false, format!("Das Farbschema „{scheme}“ ist auf diesem Rechner nicht installiert. Nichts geändert – bitte zuerst das System aktualisieren (sudo pacman -Syu)."));
    }
    let before = state(env, defaults);
    if before.current == "dark" && before.scheme == scheme {
        return (true, "Dieser Farbton ist schon eingestellt.".to_string());
    }
    // den Stand vor allem anderen festhalten: das Ziel ist die dunkle Darstellung mit diesem Farbschema
    let mut target = theme::current_map(env);
    target.extend(targets(env, d, false));
    target.insert("color-scheme".to_string(), scheme.to_string());
    theme::remember_previous(env, &target, now);
    if before.current != "dark" {
        let (ok, why) = switch(runner, env, defaults, false, now, false);
        if !ok {
            return (false, why);
        }
    }
    let shown = variants(env, d).into_iter().find(|v| v.id == scheme).map_or_else(|| scheme.to_string(), |v| v.name);
    if d.get("COLOR_SCHEME") == Some(scheme) && before.current != "dark" {
        // die Umstellung hat es schon gesetzt
        return (true, format!("Der Farbton „{shown}“ ist eingestellt. {}", theme::RESTART_HINT));
    }
    match theme::apply_component(runner, env, "color-scheme", scheme) {
        None => (true, format!("Der Farbton „{shown}“ ist eingestellt. {}", theme::RESTART_HINT)),
        Some(why) => (false, format!("Der Farbton „{shown}“ ließ sich nicht einstellen. Farbschema: {why}")),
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
        (true, _) => Ok(targets(env, d, light)),
        (false, why) => Err(why),
    }
}

fn switch(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>, light: bool, now: u64, remember: bool) -> (bool, String) {
    let Some(d) = defaults.filter(|d| available(Some(d))) else {
        return (false, "Die Vorgaben nennen keine helle und dunkle Darstellung; nichts geändert.".to_string());
    };
    let name = if light { "helle" } else { "dunkle" };
    let targets: Vec<(&str, &str, String)> = PARTS.iter()
        .map(|(id, key, label)| (*id, *label, target_value(env, d, id, key, light).unwrap_or_default()))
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
                            GTK_THEME=\"Gtk-Dunkel\"\nWIDGET_STYLE=\"Breeze\"\n\
                            ACCENT_COLOR=\"#6cb4ee\"\n\
                            LIGHT_COLOR_SCHEME=\"Tag\"\nLIGHT_PLASMA_THEME=\"Stil-hell\"\nLIGHT_ICON_THEME=\"Symbole-Hell\"\n\
                            LIGHT_GTK_THEME=\"Gtk-Hell\"\nLIGHT_ACCENT_COLOR=\"#3f6fb5\"\n";

    /// Ein MikOS im Auslieferungszustand (dunkel), beide Darstellungen installiert, die Kopien
    /// von `mikos-look` im Benutzerordner.
    fn scratch(name: &str) -> (Env, PathBuf) {
        let root = std::env::temp_dir().join(format!("mikos-cockpit-appearance-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home/anna/.config");
        let share = root.join("usr/share");
        for dir in ["color-schemes", "plasma/desktoptheme/Stil-dunkel", "plasma/desktoptheme/Stil-hell",
                    "themes/Gtk-Dunkel/gtk-4.0/assets", "themes/Gtk-Hell/gtk-4.0/assets", "themes/Gtk-Hell/gtk-3.0",
                    "icons/Symbole-Dunkel", "icons/Symbole-Hell"] {
            fs::create_dir_all(share.join(dir)).unwrap();
        }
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
        for (theme, css) in [("Gtk-Dunkel", "dunkel"), ("Gtk-Hell", "hell")] {
            fs::write(share.join(format!("themes/{theme}/gtk-4.0/gtk.css")), format!("/* {css} */")).unwrap();
            fs::write(share.join(format!("themes/{theme}/gtk-4.0/gtk-dark.css")), format!("/* {css}, dunkel */")).unwrap();
            fs::write(share.join(format!("themes/{theme}/gtk-4.0/assets/knopf.png")), css).unwrap();
        }
        fs::write(share.join("themes/Gtk-Hell/gtk-3.0/gtk.css"), "/* hell 3 */").unwrap();
        // Kopie von mikos-look: GTK 4 dunkel
        fs::create_dir_all(config.join("gtk-4.0/assets")).unwrap();
        fs::write(config.join("gtk-4.0/gtk.css"), "/* dunkel */").unwrap();
        fs::write(config.join("gtk-4.0/assets/knopf.png"), "dunkel").unwrap();
        fs::write(config.join("gtk-4.0/assets/alt.png"), "von früher").unwrap();
        fs::write(config.join("kdeglobals"), "[General]\nColorScheme=Nacht\n[Icons]\nTheme=Symbole-Dunkel\n").unwrap();
        (env, root)
    }

    fn calls(r: &RecordingRunner) -> Vec<String> {
        r.calls.iter().map(|c| c.join(" ")).collect()
    }

    #[test]
    fn stand_erkennen() {
        let (env, root) = scratch("stand");
        let d = Defaults::load(&env.defaults_file).unwrap();
        assert_eq!((state(&env, Some(&d)).available, state(&env, Some(&d)).current, state(&env, Some(&d)).variants.len()), (true, "dark", 0));
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Tag\n").unwrap();
        assert_eq!(state(&env, Some(&d)).current, "light");
        assert!(overview::is_light(&env, Some(&d)));
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=BreezeLight\n").unwrap();
        assert_eq!(state(&env, Some(&d)).current, "");
        assert!(state_json(&env, Some(&d)).contains("\"available\":true"));
        // ohne vollständige helle Vorgaben gibt es den Schalter nicht
        let partial = Defaults::parse(&DEFAULTS.replace("LIGHT_GTK_THEME=\"Gtk-Hell\"\n", ""));
        assert!(!state(&env, Some(&partial)).available && state(&env, Some(&partial)).current.is_empty());
        assert!(!state(&env, None).available);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn dunkle_farbtoene() {
        let (env, root) = scratch("farbton");
        let share = env.data_dirs[0].clone();
        // vollständige Farbschemas (mit Schriftfarbe); „Nacht“ nennt innen keinen Namen
        for (scheme, name) in [("Nacht", ""), ("Mitternacht", "Name=MikOS Mitternacht\n"), ("Fjord", "Name=MikOS Fjord\n")] {
            fs::write(share.join(format!("color-schemes/{scheme}.colors")),
                      format!("[Colors:Window]\nBackgroundNormal=15,18,23\nForegroundNormal=230,234,240\n[Colors:Selection]\nBackgroundNormal=95,207,192\n[General]\nColorScheme={scheme}\n{name}")).unwrap();
        }
        // „Tag“ ist das helle, „../x“ kein schlichter Name, „Fehlt“ ist nicht installiert
        let d = Defaults::parse(&format!("{DEFAULTS}DARK_COLOR_SCHEMES=\"Mitternacht Fjord Tag ../x Nacht Fehlt\"\n"));
        assert_eq!(dark_schemes(&d), ["Nacht", "Mitternacht", "Fjord", "Fehlt"]);
        let shown = variants(&env, &d);
        assert_eq!(shown.iter().map(|v| (v.id.as_str(), v.name.as_str())).collect::<Vec<_>>(), [("Nacht", "Nacht"), ("Mitternacht", "Mitternacht"), ("Fjord", "Fjord")]);
        assert_eq!((shown[2].window.as_str(), shown[2].accent.as_str()), ("#0f1217", "#5fcfc0"));

        // aus der dunklen Darstellung: nur das Farbschema wird gesetzt, der Stand davor ist festgehalten
        let mut r = RecordingRunner::default();
        let (ok, text) = apply_variant(&mut r, &env, Some(&d), "Fjord", 2000);
        assert!(ok && text.starts_with("Der Farbton „Fjord“ ist eingestellt."), "{text}");
        assert_eq!(calls(&r), ["plasma-apply-colorscheme Fjord"]);
        let previous = theme::saved(&env).into_iter().find(|(slug, _)| slug == "vor-dem-letzten-wechsel").unwrap();
        assert_eq!(previous.1.components.get("color-scheme").map(String::as_str), Some("Nacht"));
        // ein Farbton zählt als dunkle Darstellung
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Fjord\n[Icons]\nTheme=Symbole-Dunkel\n").unwrap();
        let now = state(&env, Some(&d));
        assert_eq!((now.current, now.scheme.as_str(), now.variants.len()), ("dark", "Fjord", 3));
        assert!(!overview::is_light(&env, Some(&d)));
        let mut r = RecordingRunner::default();
        assert_eq!(apply_variant(&mut r, &env, Some(&d), "Fjord", 2001), (true, "Dieser Farbton ist schon eingestellt.".to_string()));
        assert!(r.calls.is_empty());

        // aus der hellen: erst die dunkle Darstellung (Icons, GTK …), dann der Farbton
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Tag\n[Icons]\nTheme=Symbole-Hell\n").unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply_variant(&mut r, &env, Some(&d), "Mitternacht", 2002);
        assert!(ok, "{text}");
        let made = calls(&r);
        assert_eq!(made.first().map(String::as_str), Some("plasma-apply-colorscheme Nacht"));
        assert!(made.contains(&"kwriteconfig6 --file kdeglobals --group Icons --key Theme Symbole-Dunkel".to_string()));
        assert_eq!(made.last().map(String::as_str), Some("plasma-apply-colorscheme Mitternacht"));

        // abgelehnt, ohne etwas zu tun: das helle, ein fremdes, ein nicht installiertes
        for (scheme, part) in [("Tag", "gehört nicht"), ("BreezeDark", "gehört nicht"), ("Fehlt", "nicht installiert")] {
            let mut r = RecordingRunner::default();
            let (ok, text) = apply_variant(&mut r, &env, Some(&d), scheme, 2003);
            assert!(!ok && text.contains(part) && r.calls.is_empty(), "{scheme}: {text}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn die_farbtoene_der_echten_vorgaben_gibt_es_im_repo() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../branding");
        let d = Defaults::load(&repo.join("defaults.conf")).expect("branding/defaults.conf fehlt");
        let schemes = dark_schemes(&d);
        assert_eq!(schemes, ["MikOSDark", "MikOSMitternacht", "MikOSFjord"]);
        for scheme in schemes {
            let text = fs::read_to_string(repo.join(format!("color-schemes/{scheme}.colors"))).unwrap_or_else(|_| panic!("{scheme}.colors fehlt"));
            assert!(theme::parse_colors(&text).is_some() && text.contains(&format!("ColorScheme={scheme}\n")), "{scheme}");
        }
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
        // Qt-Programme zeichnet Breeze mit dem Farbschema: nichts mit Kvantum
        assert!(calls(&r).iter().all(|c| !c.contains("Kvantum")), "{:?}", calls(&r));
        assert!(!env.config_home.join("Kvantum").exists());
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
        assert_eq!(row("widget-style").expected, "Breeze");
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

    /// Wie MikOS seit dem 15.12.2026: Der Plasma-Stil ist in beiden Darstellungen derselbe. Den Schalter
    /// gibt es trotzdem, und der schon geltende Plasma-Stil wird nicht noch einmal gesetzt.
    #[test]
    fn mit_einem_plasma_stil_fuer_beide() {
        let (env, root) = scratch("breeze");
        let text = "COLOR_SCHEME=\"Nacht\"\nPLASMA_THEME=\"Stil-dunkel\"\nICON_THEME=\"Symbole-Dunkel\"\nGTK_THEME=\"Gtk-Dunkel\"\n\
                    WIDGET_STYLE=\"Breeze\"\nLIGHT_COLOR_SCHEME=\"Tag\"\nLIGHT_PLASMA_THEME=\"Stil-dunkel\"\n\
                    LIGHT_ICON_THEME=\"Symbole-Hell\"\nLIGHT_GTK_THEME=\"Gtk-Hell\"\n";
        fs::write(&env.defaults_file, text).unwrap();
        let d = Defaults::load(&env.defaults_file).unwrap();
        fs::write(env.config_home.join("plasmarc"), "[Theme]\nname=Stil-dunkel\n").unwrap();
        assert_eq!((state(&env, Some(&d)).available, state(&env, Some(&d)).current, state(&env, Some(&d)).variants.len()), (true, "dark", 0));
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

    #[test]
    fn icon_themes_bleiben_beim_wechsel_der_darstellung() {
        let (env, root) = scratch("icons");
        let text = DEFAULTS.replace("Symbole-Dunkel", "MikOS-Dark").replace("Symbole-Hell", "MikOS-Light");
        fs::write(&env.defaults_file, &text).unwrap();
        let d = Defaults::parse(&text);
        let share = &env.data_dirs[0];
        // Alpenglühen ist nicht installiert, Kontur nur dunkel
        for theme in ["MikOS-Dark", "MikOS-Light", "MikOS-Nordlicht-Dark", "MikOS-Nordlicht-Light", "MikOS-Kontur-Dark"] {
            fs::create_dir_all(share.join(format!("icons/{theme}/scalable/places"))).unwrap();
            fs::write(share.join(format!("icons/{theme}/index.theme")), "").unwrap();
        }
        fs::write(share.join("icons/MikOS-Nordlicht-Dark/scalable/places/folder-downloads.svg"), "<svg/>").unwrap();
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Nacht\n[Icons]\nTheme=MikOS-Dark\n").unwrap();

        let shown = state(&env, Some(&d)).icons;
        assert_eq!(shown.iter().map(|s| (s.id.as_str(), s.current)).collect::<Vec<_>>(), [("mikos", true), ("nordlicht", false), ("kontur", false)]);
        assert!(shown[1].preview.ends_with("icons/MikOS-Nordlicht-Dark/scalable/places/folder-downloads.svg") && shown[0].preview.is_empty());

        // wählen: die dunkle Fassung, dazu GNOME; der Stand davor ist festgehalten
        let mut r = RecordingRunner::default();
        let (ok, text) = apply_icon_style(&mut r, &env, Some(&d), "nordlicht", 3000);
        assert!(ok && text.starts_with("Die Icons „Nordlicht“ sind eingestellt."), "{text}");
        assert_eq!(calls(&r), ["kwriteconfig6 --file kdeglobals --group Icons --key Theme MikOS-Nordlicht-Dark",
                               "gsettings set org.gnome.desktop.interface icon-theme MikOS-Nordlicht-Dark"]);
        let previous = theme::saved(&env).into_iter().find(|(slug, _)| slug == "vor-dem-letzten-wechsel").unwrap();
        assert_eq!(previous.1.components.get("icons").map(String::as_str), Some("MikOS-Dark"));
        assert!(!apply_icon_style(&mut r, &env, Some(&d), "alpengluehen", 3001).0);
        assert!(!apply_icon_style(&mut r, &env, Some(&d), "../x", 3001).0);

        // auf hell: Nordlicht bleibt, in der hellen Fassung
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Nacht\n[Icons]\nTheme=MikOS-Nordlicht-Dark\n").unwrap();
        assert_eq!(apply_icon_style(&mut r, &env, Some(&d), "nordlicht", 3002), (true, "Die Icons „Nordlicht“ sind schon eingestellt.".to_string()));
        let mut r = RecordingRunner::default();
        assert!(apply(&mut r, &env, Some(&d), true, 3003).0);
        assert!(calls(&r).contains(&"kwriteconfig6 --file kdeglobals --group Icons --key Theme MikOS-Nordlicht-Light".to_string()), "{:?}", calls(&r));
        assert!(calls(&r).contains(&"gsettings set org.gnome.desktop.interface icon-theme MikOS-Nordlicht-Light".to_string()));

        // Kontur gibt es nur dunkel: auf hell gilt die Vorgabe
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Nacht\n[Icons]\nTheme=MikOS-Kontur-Dark\n").unwrap();
        assert_eq!(icon_target(&env, &d, true).as_deref(), Some("MikOS-Light"));
        assert_eq!(icon_target(&env, &d, false).as_deref(), Some("MikOS-Kontur-Dark"));
        // ein fremdes Icon-Theme: beim Wechsel gilt die Vorgabe
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=Nacht\n[Icons]\nTheme=Papirus\n").unwrap();
        assert_eq!(icon_target(&env, &d, true).as_deref(), Some("MikOS-Light"));
        fs::remove_dir_all(root).unwrap();
    }
}
