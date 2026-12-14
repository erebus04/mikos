//! Wo die Einstellungen liegen. Aus der Umgebung gelesen; in Tests von Hand gesetzt.

use std::path::PathBuf;

/// Orte, an denen MikOS Cockpit liest.
#[derive(Debug, Clone)]
pub struct Env {
    /// Einstellungen des Benutzers (`$XDG_CONFIG_HOME`, sonst `~/.config`).
    pub config_home: PathBuf,
    /// Systemweite Einstellungen in der Reihenfolge ihrer Geltung (`$XDG_CONFIG_DIRS`, sonst `/etc/xdg`).
    pub config_dirs: Vec<PathBuf>,
    /// Die Vorgaben-Datei von MikOS (docs/VORGABEN.md).
    pub defaults_file: PathBuf,
    /// `/etc/os-release` – Name des Systems.
    pub os_release: PathBuf,
    /// Daten des Benutzers (`$XDG_DATA_HOME`, sonst `~/.local/share`).
    pub data_home: PathBuf,
    /// Der Benutzerordner (`$HOME`). Für Kopien, die Programme nur dort suchen (`~/.themes`).
    pub home: PathBuf,
    /// Systemweite Daten (`$XDG_DATA_DIRS`, sonst `/usr/local/share` und `/usr/share`).
    pub data_dirs: Vec<PathBuf>,
    /// Ordner mit Hintergrundbildern, die keine Plasma-Wallpaper-Pakete sind (`/usr/share/backgrounds`).
    pub background_dirs: Vec<PathBuf>,
    /// Plasmas Hilfsprogramm zum Wechseln der Icons, wenn es installiert ist. Es liegt nicht im
    /// Suchpfad, sondern je nach Distribution an einer von mehreren festen Stellen.
    pub change_icons: Option<PathBuf>,
}

/// Wo Plasma sein Hilfsprogramm zum Wechseln der Icons ablegt.
const CHANGE_ICONS: [&str; 3] = ["/usr/lib/plasma-changeicons", "/usr/libexec/plasma-changeicons",
                                 "/usr/lib/x86_64-linux-gnu/libexec/plasma-changeicons"];

/// Name der Ordner der App unter `~/.local/share` (seit 0.25) und der frühere Name.
pub const APP_DIR: &str = "mikos-cockpit";
pub const OLD_APP_DIR: &str = "desktop-studio";

impl Env {
    /// Die Orte des laufenden Systems.
    ///
    /// `DESKTOP_STUDIO_DEFAULTS` nennt zum Testen eine andere Vorgaben-Datei,
    /// `DESKTOP_STUDIO_CHANGE_ICONS` ein anderes Programm zum Wechseln der Icons (im Paketbau eine
    /// Attrappe – das echte läge außerhalb des Suchpfads und würde wirklich umstellen).
    pub fn from_system() -> Self {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"));
        let config_home = absolute_var("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
        let mut config_dirs: Vec<PathBuf> = std::env::var_os("XDG_CONFIG_DIRS")
            .map(|v| std::env::split_paths(&v).filter(|p| p.is_absolute()).collect())
            .unwrap_or_default();
        if config_dirs.is_empty() {
            config_dirs.push(PathBuf::from("/etc/xdg"));
        }
        let mut env = Self::with_dirs(
            config_home,
            config_dirs,
            absolute_var("DESKTOP_STUDIO_DEFAULTS").unwrap_or_else(|| PathBuf::from("/usr/share/mikos/defaults.conf")),
            PathBuf::from("/etc/os-release"),
        );
        env.data_home = absolute_var("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share"));
        env.home = home;
        env.data_dirs = std::env::var_os("XDG_DATA_DIRS")
            .map(|v| std::env::split_paths(&v).filter(|p| p.is_absolute()).collect())
            .filter(|v: &Vec<PathBuf>| !v.is_empty())
            .unwrap_or_else(|| vec![PathBuf::from("/usr/local/share"), PathBuf::from("/usr/share")]);
        env.background_dirs = vec![PathBuf::from("/usr/share/backgrounds")];
        env.change_icons = match absolute_var("DESKTOP_STUDIO_CHANGE_ICONS") {
            Some(path) => Some(path).filter(|p| p.is_file()),
            None => CHANGE_ICONS.iter().map(PathBuf::from).find(|p| p.is_file()),
        };
        env
    }

    /// Orte von Hand festlegen.
    ///
    /// Plasma legt die Werte des gewählten Global Theme in `kdedefaults` im Ordner des Benutzers
    /// ab und liest sie nach dessen eigenen Einstellungen, aber vor den systemweiten. Der Ordner
    /// wird deshalb vorn in die Reihenfolge aufgenommen, wenn er dort nicht schon steht.
    pub fn with_dirs(config_home: PathBuf, mut config_dirs: Vec<PathBuf>, defaults_file: PathBuf, os_release: PathBuf) -> Self {
        let kdedefaults = config_home.join("kdedefaults");
        if !config_dirs.contains(&kdedefaults) {
            config_dirs.insert(0, kdedefaults);
        }
        // Für Tests: Daten neben den Einstellungen, keine systemweiten Ordner. `from_system` setzt die echten.
        let home = config_home.parent().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/nonexistent"));
        let data_home = home.join(".local/share");
        Self { config_home, config_dirs, defaults_file, os_release, data_home, home, data_dirs: Vec::new(), background_dirs: Vec::new(),
               change_icons: None }
    }

    /// Neuer oder alter Name eines Ordners der App: Bis 0.24 hieß sie Desktop Studio und ihre Ordner
    /// `desktop-studio`. Gibt es nur den alten (der Umzug steht noch aus oder ist gescheitert),
    /// gilt er weiter – so geht nichts verloren.
    fn named(parent: PathBuf) -> PathBuf {
        let (new, old) = (parent.join(APP_DIR), parent.join(OLD_APP_DIR));
        if !new.exists() && old.is_dir() { old } else { new }
    }

    /// Ordner mit dem, was der Benutzer in der App angelegt hat: Themes, Layouts, Profile, Sicherungen.
    pub fn app_data(&self) -> PathBuf {
        Self::named(self.data_home.clone())
    }

    /// Ordner, in den MikOS Cockpit zugeschnittene Wallpaper legt. Plasma zeigt Bilder von dort
    /// auch in seiner eigenen Wallpaper-Auswahl an.
    pub fn wallpaper_output_dir(&self) -> PathBuf {
        Self::named(self.data_home.join("wallpapers"))
    }

    /// Umzug der Ordner des Benutzers auf den neuen Namen: umbenennen und am alten Ort einen Verweis
    /// lassen – Plasma und gesicherte Layouts nennen Dateien (etwa das Wallpaper) mit vollem Pfad,
    /// die alten Pfade müssen weiter stimmen. Tut nichts, wenn es nichts umzuziehen gibt; scheitert
    /// ein Schritt, bleibt alles beim Alten (siehe `named`). Liefert, was umgezogen wurde.
    pub fn migrate_app_dirs(&self) -> Vec<String> {
        let mut moved = Vec::new();
        for parent in [self.data_home.clone(), self.data_home.join("wallpapers")] {
            let (new, old) = (parent.join(APP_DIR), parent.join(OLD_APP_DIR));
            let old_is_real_dir = std::fs::symlink_metadata(&old).map(|m| m.is_dir()).unwrap_or(false);
            if !old_is_real_dir || std::fs::symlink_metadata(&new).is_ok() {
                continue;
            }
            if std::fs::rename(&old, &new).is_err() {
                continue;
            }
            // ohne den Verweis stimmten alte Pfade nicht mehr: dann lieber zurück
            if std::os::unix::fs::symlink(APP_DIR, &old).is_err() {
                let _ = std::fs::rename(&new, &old);
                continue;
            }
            moved.push(format!("{} → {}", old.display(), new.display()));
        }
        moved
    }

    /// Alle Fundstellen einer Einstellungsdatei, die wichtigste zuerst.
    pub fn candidates(&self, file: &str) -> Vec<PathBuf> {
        let mut out = vec![self.config_home.join(file)];
        out.extend(self.config_dirs.iter().map(|d| d.join(file)));
        out
    }
}

fn absolute_var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute())
}

#[cfg(test)]
mod umzug {
    use super::*;

    #[test]
    fn ordner_ziehen_um_und_alte_pfade_stimmen_weiter() {
        let root = std::env::temp_dir().join(format!("ds-umzug-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let env = Env::with_dirs(root.join("home/.config"), Vec::new(), root.join("defaults.conf"), root.join("os-release"));
        let share = root.join("home/.local/share");
        // nichts da: neuer Name, nichts umzuziehen
        assert!(env.app_data().ends_with("mikos-cockpit") && env.wallpaper_output_dir().ends_with("wallpapers/mikos-cockpit"));
        assert!(env.migrate_app_dirs().is_empty());
        // nur der alte Ordner: gilt weiter, bis er umgezogen ist
        std::fs::create_dir_all(share.join("desktop-studio/themes")).unwrap();
        std::fs::write(share.join("desktop-studio/themes/mein.json"), "{}").unwrap();
        std::fs::create_dir_all(share.join("wallpapers/desktop-studio")).unwrap();
        std::fs::write(share.join("wallpapers/desktop-studio/bild.png"), "x").unwrap();
        assert!(env.app_data().ends_with("desktop-studio"));
        assert_eq!(env.migrate_app_dirs().len(), 2);
        assert!(env.app_data().ends_with("mikos-cockpit") && env.wallpaper_output_dir().ends_with("wallpapers/mikos-cockpit"));
        assert!(share.join("mikos-cockpit/themes/mein.json").is_file());
        // am alten Ort steht ein Verweis: Pfade, die Plasma sich gemerkt hat, stimmen weiter
        assert!(std::fs::symlink_metadata(share.join("wallpapers/desktop-studio")).unwrap().file_type().is_symlink());
        assert_eq!(std::fs::read_to_string(share.join("wallpapers/desktop-studio/bild.png")).unwrap(), "x");
        // ein zweiter Lauf tut nichts
        assert!(env.migrate_app_dirs().is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }
}
