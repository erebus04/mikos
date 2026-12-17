//! Das Gesamtbild für die Übersicht: was auf dem Desktop gerade zu sehen ist – Wallpaper, Leisten
//! und Theme – in einer Form, aus der die Oberfläche eine Vorschau und drei Kacheln zeichnet.
//!
//! Hier wird nichts Neues ermittelt, nur zusammengetragen: der Vergleich mit den Vorgaben kommt
//! aus [`crate::overview`], die Farben und der Name des Themes aus [`crate::theme`], das Wallpaper
//! aus [`crate::wallpaper`], die Leisten aus [`crate::layout`].

use std::path::Path;

use serde::Serialize;

use crate::{accent, layout, own_layout, theme, wallpaper, Defaults, Env, Overview, State};

/// Bildschirmgröße, nach der das Vorschaubild eines Wallpaper-Pakets gewählt wird. Die Vorschau
/// ist klein und im Format 16:9; dafür genügt diese Größe auf jedem Bildschirm.
const PREVIEW_TARGET: (u32, u32) = (1920, 1080);

/// Der Desktop, wie er jetzt eingestellt ist.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Desk {
    /// der Stand in wenigen Worten, als Überschrift
    pub headline: String,
    /// Zahl der Einstellungen, für die es eine Vorgabe gibt (0 auf einem System ohne MikOS-Vorgaben)
    pub compared: usize,
    /// davon entsprechen der Vorgabe
    pub matching: usize,
    /// davon weichen ab
    pub differing: usize,
    /// davon sind auf dem System nicht gesetzt
    pub unset: usize,
    /// Gilt die helle Darstellung von MikOS? Verglichen wird dann mit ihren Vorgaben.
    pub light: bool,
    /// Farben des eingestellten Farbschemas; `None`, wenn es nicht zu finden ist
    pub colors: Option<theme::Colors>,
    /// Name des Themes, dem der Stand entspricht, sonst eine Umschreibung
    pub theme_name: String,
    /// Name des Wallpapers, leer wenn keines zu erkennen ist (Farbe, Diashow, anderes Modul)
    pub wallpaper_name: String,
    /// Bilddatei des Wallpapers für die Vorschau, leer wenn es keine gibt
    pub wallpaper_image: String,
    /// die eingerichteten Leisten
    pub panels: Vec<layout::PanelSketch>,
    /// Name des Layouts, dessen Form die Leisten haben, sonst eine Umschreibung
    pub layout_name: String,
    /// die Leisten in Worten
    pub layout_detail: String,
    /// Zahl der Sicherungen, die sich auf der Layout-Seite zurückholen lassen
    pub layout_backups: usize,
}

/// Name und Bilddatei des Wallpapers, das Plasma gerade zeigt.
fn current_wallpaper(env: &Env, defaults: Option<&Defaults>) -> (String, String) {
    // eine Diashow: als Vorschau das erste Bild ihres Ordners
    if let Some(show) = wallpaper::current_desktops(env).into_iter().next().filter(|d| d.plugin == wallpaper::SLIDESHOW_PLUGIN) {
        let folder = show.slide_paths.split(',').next().map(|f| wallpaper::normalize(f.trim())).unwrap_or_default();
        let image = wallpaper::first_image(Path::new(&folder)).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        return ("Diashow".to_string(), image);
    }
    let Some(first) = wallpaper::current_images(env).into_iter().next() else {
        return (String::new(), String::new());
    };
    let path = Path::new(&first);
    let image = if path.is_dir() {
        wallpaper::best_package_image_in(path, PREVIEW_TARGET, wallpaper::dark_now(env)).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
    } else if path.is_file() {
        first.clone()
    } else {
        String::new()
    };
    let name = wallpaper::catalog(env, defaults, PREVIEW_TARGET).into_iter().find(|e| e.current).map(|e| e.name)
        .or_else(|| path.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .unwrap_or_default();
    (name, image)
}

impl Desk {
    /// Den Stand zusammentragen. `overview` ist der Vergleich mit den Vorgaben für dasselbe System.
    pub fn read(env: &Env, overview: &Overview) -> Self {
        let defaults = Defaults::load(&env.defaults_file);
        let count = |state: State| overview.rows.iter().filter(|r| r.state == state).count();
        let (matching, differing, unset) = (count(State::Match), count(State::Differs), count(State::Unset));
        let row = |id: &str| overview.rows.iter().find(|r| r.id == id);

        let named = theme::current_name(env, defaults.as_ref());
        let mikos_design = overview.mikos && row("look-and-feel").is_some_and(|r| r.state == State::Match);
        let compared = matching + differing + unset;
        let as_shipped = overview.mikos && compared > 0 && matching == compared;
        let headline = match (&named, overview.mikos) {
            _ if as_shipped && overview.light => "MikOS, helle Darstellung".to_string(),
            _ if as_shipped => "MikOS, wie ausgeliefert".to_string(),
            (Some(name), _) => format!("Theme „{name}“"),
            (None, true) if differing == 1 => "MikOS, mit einer eigenen Änderung".to_string(),
            (None, true) if differing > 1 => format!("MikOS, mit {differing} eigenen Änderungen"),
            (None, true) => "MikOS".to_string(),
            (None, false) => "Eigene Zusammenstellung".to_string(),
        };
        let theme_name = named.unwrap_or_else(|| match (mikos_design, differing) {
            (true, 0) if overview.light => "MikOS hell",
            (true, 0) => "MikOS",
            (true, _) => "MikOS (angepasst)",
            (false, _) => "Eigene Zusammenstellung",
        }.to_string());

        let (wallpaper_name, wallpaper_image) = current_wallpaper(env, defaults.as_ref());
        let panels = layout::current_panels(env);
        let current = layout::current_id(env, &panels, defaults.as_ref());
        let layout_name = match layout::catalog(defaults.as_ref()).into_iter().find(|l| Some(l.id) == current) {
            Some(entry) => entry.title.to_string(),
            None => match own_layout::current_name(env) {
                Some(name) => name,
                None if panels.is_empty() => "Nicht erkannt".to_string(),
                None => "Eigene Anordnung".to_string(),
            },
        };

        Self {
            headline,
            compared,
            matching,
            differing,
            unset,
            light: overview.light,
            // die Farben des Farbschemas, mit der Akzentfarbe, die wirklich gilt
            colors: row("color-scheme").and_then(|r| theme::scheme_colors(env, &r.current)).map(|mut colors| {
                if let Some(accent) = accent::current(env) {
                    colors.accent = accent;
                }
                colors
            }),
            theme_name,
            wallpaper_name,
            wallpaper_image,
            layout_detail: layout::describe(&panels),
            layout_name,
            layout_backups: layout::backups(env).len(),
            panels,
        }
    }

    /// Als Text (für `mikos-cockpit --print`): was die Vorschau und die Kacheln der Übersicht zeigen.
    pub fn to_text(&self) -> String {
        let or = |text: &str, fallback: &str| if text.is_empty() { fallback.to_string() } else { text.to_string() };
        let backups = match self.layout_backups {
            0 => String::new(),
            1 => ", 1 Sicherung".to_string(),
            n => format!(", {n} Sicherungen"),
        };
        format!("Stand:     {}
Theme:     {}
Wallpaper: {}
Layout:    {} ({}{backups})
",
                self.headline, self.theme_name, or(&self.wallpaper_name, "nicht erkannt"), self.layout_name, self.layout_detail)
    }

    /// Für die Oberfläche als JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    const DEFAULTS: &str = "APPLY_COMMAND=\"mikos-look\"\nLAYOUT_COMMAND=\"mikos-look --layout\"\nLOOK_AND_FEEL=\"org.mikos.desktop\"\n\
                            COLOR_SCHEME=\"Nordlicht\"\nICON_THEME=\"Eiszapfen\"\nGTK_THEME=\"Frost-Gtk\"\n\
                            WALLPAPER_NAME=\"MikOS Gipfel\"\nWALLPAPER_PATH=\"@SHARE@/wallpapers/MikOS\"\n";
    const SCHEME: &str = "[Colors:Window]\nBackgroundNormal=36,41,50\nForegroundNormal=216,222,233\n\
                          [Colors:Selection]\nBackgroundNormal=108,180,238\n";

    /// Ein MikOS im Auslieferungszustand bis auf das GTK-Theme, das nicht gesetzt ist.
    fn scratch(name: &str) -> (Env, PathBuf) {
        let root = std::env::temp_dir().join(format!("mikos-cockpit-desk-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home/anna/.config");
        let share = root.join("usr/share");
        fs::create_dir_all(&config).unwrap();
        for dir in ["color-schemes", "icons/Eiszapfen", "icons/Anders", "plasma/look-and-feel/org.mikos.desktop", "wallpapers/MikOS/contents/images"] {
            fs::create_dir_all(share.join(dir)).unwrap();
        }
        fs::write(root.join("defaults.conf"), DEFAULTS.replace("@SHARE@", &share.to_string_lossy())).unwrap();
        let mut env = Env::with_dirs(config.clone(), Vec::new(), root.join("defaults.conf"), root.join("os-release"));
        env.data_dirs = vec![share.clone()];
        fs::write(config.join("kdeglobals"), "[General]\nColorScheme=Nordlicht\n[Icons]\nTheme=Eiszapfen\n[KDE]\nLookAndFeelPackage=org.mikos.desktop\n").unwrap();
        fs::write(share.join("color-schemes/Nordlicht.colors"), SCHEME).unwrap();
        fs::write(share.join("icons/Eiszapfen/index.theme"), "").unwrap();
        fs::write(share.join("icons/Anders/index.theme"), "").unwrap();
        fs::write(share.join("plasma/look-and-feel/org.mikos.desktop/metadata.json"), r#"{"KPlugin":{"Name":"MikOS"}}"#).unwrap();
        fs::write(share.join("wallpapers/MikOS/contents/images/1920x1080.png"), "bild").unwrap();
        (env, root)
    }

    fn read(env: &Env) -> Desk {
        Desk::read(env, &Overview::read(env))
    }

    #[test]
    fn ohne_plasma_dateien_bleibt_das_bild_leer_aber_gueltig() {
        let (env, root) = scratch("leer");
        let d = read(&env);
        assert_eq!((d.compared, d.matching, d.differing, d.unset), (4, 3, 0, 1));
        assert_eq!(d.headline, "MikOS", "ein fehlender Wert ist kein Auslieferungszustand");
        assert_eq!(d.theme_name, "MikOS");
        assert_eq!(d.colors.as_ref().unwrap().accent, "#6cb4ee");
        assert_eq!((d.wallpaper_name.as_str(), d.wallpaper_image.as_str()), ("", ""));
        assert!(d.panels.is_empty());
        assert_eq!((d.layout_name.as_str(), d.layout_detail.as_str(), d.layout_backups), ("Nicht erkannt", "Keine Leiste gefunden", 0));
        let json: serde_json::Value = serde_json::from_str(&d.to_json()).unwrap();
        assert_eq!(json["themeName"], "MikOS");
        assert_eq!(json["layoutBackups"], 0);
        assert!(json["panels"].as_array().unwrap().is_empty());
        assert!(d.to_text().ends_with("Wallpaper: nicht erkannt\nLayout:    Nicht erkannt (Keine Leiste gefunden)\n"), "{}", d.to_text());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn wallpaper_leisten_und_abweichungen() {
        let (env, root) = scratch("voll");
        let share = root.join("usr/share");
        fs::create_dir_all(env.config_home.join("gtk-3.0")).unwrap();
        fs::write(env.config_home.join("gtk-3.0/settings.ini"), "[Settings]\ngtk-theme-name=Frost-Gtk\n").unwrap();
        // alles wie ausgeliefert
        let package = share.join("wallpapers/MikOS");
        fs::write(env.config_home.join("plasma-org.kde.plasma.desktop-appletsrc"), format!(
            "[Containments][1]\nplugin=org.kde.plasma.folder\nlocation=0\n\
             [Containments][1][Wallpaper][org.kde.image][General]\nImage=file://{}/\n\
             [Containments][2]\nplugin=org.kde.panel\nlocation=4\n\
             [Containments][2][Applets][3]\nplugin=org.kde.plasma.kickoff\n", package.display())).unwrap();
        fs::create_dir_all(layout::backup_dir(&env).join("20261209-170500")).unwrap();
        let d = read(&env);
        assert_eq!(d.headline, "MikOS, wie ausgeliefert");
        assert_eq!((d.compared, d.matching), (4, 4));
        assert_eq!(d.wallpaper_name, "MikOS Gipfel");
        assert!(d.wallpaper_image.ends_with("wallpapers/MikOS/contents/images/1920x1080.png"), "{}", d.wallpaper_image);
        assert_eq!((d.layout_name.as_str(), d.layout_detail.as_str(), d.layout_backups), ("MikOS-Standard", "Leiste unten, schwebend", 1));
        assert_eq!(d.panels.len(), 1);
        assert_eq!(d.to_text(), "Stand:     MikOS, wie ausgeliefert\nTheme:     MikOS\nWallpaper: MikOS Gipfel\n\
                                 Layout:    MikOS-Standard (Leiste unten, schwebend, 1 Sicherung)\n");

        // andere Icons, eigenes Bild, Leiste oben und fest
        let globals = fs::read_to_string(env.config_home.join("kdeglobals")).unwrap().replace("Theme=Eiszapfen", "Theme=Anders");
        fs::write(env.config_home.join("kdeglobals"), globals).unwrap();
        let own = root.join("home/anna/Bilder/Mein See.jpg");
        fs::create_dir_all(own.parent().unwrap()).unwrap();
        fs::write(&own, "bild").unwrap();
        fs::write(env.config_home.join("plasma-org.kde.plasma.desktop-appletsrc"), format!(
            "[Containments][1][Wallpaper][org.kde.image][General]\nImage=file://{}\n\
             [Containments][2]\nplugin=org.kde.panel\nlocation=3\n", own.to_string_lossy().replace(' ', "%20"))).unwrap();
        fs::write(env.config_home.join("plasmashellrc"), "[PlasmaViews][Panel 2]\nfloating=0\n").unwrap();
        let d = read(&env);
        assert_eq!(d.headline, "MikOS, mit einer eigenen Änderung");
        assert_eq!(d.theme_name, "MikOS (angepasst)");
        assert_eq!((d.differing, d.matching), (1, 3));
        assert_eq!((d.wallpaper_name.as_str(), d.wallpaper_image.as_str()), ("Mein See", own.to_string_lossy().as_ref()));
        assert_eq!((d.layout_name.as_str(), d.layout_detail.as_str()), ("Eigene Anordnung", "Leiste oben"));

        // eine eigene Akzentfarbe zeigt sich in den Farben der Vorschau
        fs::write(env.config_home.join("kdeglobals"), fs::read_to_string(env.config_home.join("kdeglobals")).unwrap().replace("[General]", "[General]\nAccentColor=191,97,106")).unwrap();
        assert_eq!(read(&env).colors.unwrap().accent, "#bf616a");

        // ein gesichertes Theme, das zum Stand passt, gibt ihm seinen Namen
        theme::save_current(&env, "Sommer", 1).unwrap();
        let d = read(&env);
        assert_eq!((d.headline.as_str(), d.theme_name.as_str()), ("Theme „Sommer“", "Sommer"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn ohne_vorgaben_gibt_es_keinen_vergleich() {
        let (env, root) = scratch("fremd");
        fs::remove_file(&env.defaults_file).unwrap();
        fs::write(env.config_home.join("kdeglobals"), "[General]\nColorScheme=GibtEsNicht\n").unwrap();
        let d = read(&env);
        assert_eq!((d.compared, d.matching, d.differing, d.unset), (0, 0, 0, 0));
        assert_eq!((d.headline.as_str(), d.theme_name.as_str()), ("Eigene Zusammenstellung", "Eigene Zusammenstellung"));
        assert_eq!(d.colors, None);
        fs::remove_dir_all(root).unwrap();
    }
}
