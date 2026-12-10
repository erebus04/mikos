//! Wo die Einstellungen liegen. Aus der Umgebung gelesen; in Tests von Hand gesetzt.

use std::path::PathBuf;

/// Orte, an denen Desktop Studio liest.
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

    /// Ordner, in den Desktop Studio zugeschnittene Wallpaper legt. Plasma zeigt Bilder von dort
    /// auch in seiner eigenen Wallpaper-Auswahl an.
    pub fn wallpaper_output_dir(&self) -> PathBuf {
        self.data_home.join("wallpapers").join("desktop-studio")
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
