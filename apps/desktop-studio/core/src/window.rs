//! Fenstergröße merken: Breite, Höhe und ob das Fenster maximiert war, in
//! `~/.config/desktop-studiorc` (Gruppe `[Fenster]`). Die Lage auf dem Bildschirm bestimmt unter
//! Wayland die Fensterverwaltung, nicht das Programm; sie wird deshalb nicht gemerkt.

use crate::ini::{Ini, IniDoc};
use crate::Env;

/// Kleinste und größte Abmessung, die übernommen wird (Pixel).
const LIMITS: (i32, i32) = (200, 16_384);

/// Der gemerkte Zustand des Fensters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WindowState {
    /// Breite in Pixeln, 0 wenn nichts gemerkt ist
    pub width: i32,
    /// Höhe in Pixeln, 0 wenn nichts gemerkt ist
    pub height: i32,
    /// war maximiert
    pub maximized: bool,
}

fn file(env: &Env) -> std::path::PathBuf {
    env.config_home.join("desktop-studiorc")
}

/// Liest den gemerkten Zustand; Unbrauchbares gilt als nicht gemerkt.
pub fn load(env: &Env) -> WindowState {
    let Some(ini) = Ini::load(&file(env)) else { return WindowState::default() };
    let size = |key: &str| ini.get("Fenster", key).and_then(|v| v.parse::<i32>().ok()).filter(|v| (LIMITS.0..=LIMITS.1).contains(v));
    match (size("Breite"), size("Hoehe")) {
        (Some(width), Some(height)) => WindowState { width, height, maximized: ini.get("Fenster", "Maximiert") == Some("true") },
        _ => WindowState { maximized: ini.get("Fenster", "Maximiert") == Some("true"), ..WindowState::default() },
    }
}

/// Merkt den Zustand. Ist das Fenster maximiert, bleibt die zuletzt gemerkte Größe stehen – sie
/// gilt, wenn es wieder verkleinert wird. Andere Einträge der Datei bleiben erhalten.
pub fn save(env: &Env, width: i32, height: i32, maximized: bool) -> Result<(), String> {
    let path = file(env);
    let mut doc = std::fs::read_to_string(&path).map(|t| IniDoc::parse(&t)).unwrap_or_default();
    if !maximized && (LIMITS.0..=LIMITS.1).contains(&width) && (LIMITS.0..=LIMITS.1).contains(&height) {
        doc.set("Fenster", "Breite", &width.to_string());
        doc.set("Fenster", "Hoehe", &height.to_string());
    }
    doc.set("Fenster", "Maximiert", if maximized { "true" } else { "false" });
    std::fs::create_dir_all(&env.config_home).map_err(|e| e.to_string())?;
    std::fs::write(&path, doc.to_text()).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merken_und_wieder_lesen() {
        let root = std::env::temp_dir().join(format!("desktop-studio-window-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let env = Env::with_dirs(root.join("home/anna/.config"), Vec::new(), root.join("d"), root.join("o"));
        assert_eq!(load(&env), WindowState::default());
        save(&env, 1800, 1000, false).unwrap();
        assert_eq!(load(&env), WindowState { width: 1800, height: 1000, maximized: false });
        // maximiert: die Größe davor bleibt gemerkt
        save(&env, 5120, 1400, true).unwrap();
        assert_eq!(load(&env), WindowState { width: 1800, height: 1000, maximized: true });
        // Unsinn wird nicht übernommen
        save(&env, 50, 1000, false).unwrap();
        assert_eq!(load(&env), WindowState { width: 1800, height: 1000, maximized: false });
        std::fs::write(file(&env), "[Fenster]\nBreite=abc\nHoehe=900\n").unwrap();
        assert_eq!(load(&env), WindowState::default());
        let _ = std::fs::remove_dir_all(root);
    }
}
