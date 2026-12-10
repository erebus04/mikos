//! Ablage für Gesichertes unter einem Namen (eigene Layouts, Profile): je Eintrag ein Ordner unter
//! `~/.local/share/desktop-studio/<Art>/`, darin eine kleine JSON-Datei und Kopien von Dateien.

use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::Serialize;

/// So lang darf ein Name höchstens sein (Zeichen).
pub const MAX_NAME_CHARS: usize = 80;
/// So groß darf die JSON-Datei eines Eintrags höchstens sein.
const MAX_JSON_BYTES: u64 = 256 * 1024;

/// Prüft einen Namen, den der Benutzer vergeben hat, und gibt ihn bereinigt zurück.
pub fn clean_name(name: &str, what: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(format!("Bitte einen Namen für {what} angeben."));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(format!("Der Name ist zu lang (höchstens {MAX_NAME_CHARS} Zeichen)."));
    }
    if name.chars().any(char::is_control) {
        return Err("Der Name enthält Steuerzeichen.".to_string());
    }
    Ok(name.to_string())
}

/// Ist das ein Ordnername, wie [`free_slug`] ihn vergibt? Schützt vor Pfaden wie `../x`.
pub fn valid_slug(slug: &str) -> bool {
    !slug.is_empty() && slug.len() <= 200 && !slug.starts_with('.')
        && slug.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

/// Ein freier Ordnername für einen Namen; `reserved` sind Namen, die nicht vergeben werden.
pub fn free_slug(base_dir: &Path, name: &str, reserved: &[&str], fallback: &str) -> String {
    let base = crate::wallpaper::slug(name).to_lowercase();
    let base = if reserved.contains(&base.as_str()) || base == "bild" { fallback.to_string() } else { base };
    let mut slug = base.clone();
    let mut n = 2;
    while base_dir.join(&slug).exists() || reserved.contains(&slug.as_str()) {
        slug = format!("{base}-{n}");
        n += 1;
    }
    slug
}

/// Liest eine JSON-Datei; `None`, wenn sie fehlt, zu groß oder unlesbar ist.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    if std::fs::metadata(path).ok()?.len() > MAX_JSON_BYTES {
        return None;
    }
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

/// Schreibt eine JSON-Datei (der Ordner wird bei Bedarf angelegt).
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("{} ließ sich nicht schreiben: {e}", path.display());
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(fail)?;
    }
    let mut text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    text.push('\n');
    std::fs::write(path, text).map_err(fail)
}

/// Die Ordner der Einträge (Name, Pfad), nach Namen sortiert.
pub fn entries(base_dir: &Path) -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = std::fs::read_dir(base_dir).into_iter().flatten().flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let slug = e.file_name().to_string_lossy().into_owned();
            valid_slug(&slug).then(|| (slug, e.path()))
        })
        .collect();
    out.sort();
    out
}

/// Legt einen Eintrag an: erst in einem Arbeitsordner, dann unter seinem Namen. Scheitert etwas,
/// bleibt nichts Halbes liegen. Ein vorhandener Eintrag gleichen Namens wird ersetzt.
pub fn create(target: &Path, fill: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    let name = target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let work = target.with_file_name(format!(".{name}.neu"));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    if let Err(e) = fill(&work) {
        let _ = std::fs::remove_dir_all(&work);
        return Err(e);
    }
    let _ = std::fs::remove_dir_all(target);
    std::fs::rename(&work, target).map_err(|e| {
        let _ = std::fs::remove_dir_all(&work);
        format!("{}: {e}", target.display())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen_und_ordnernamen() {
        assert_eq!(clean_name("  Abends  ", "das Profil"), Ok("Abends".to_string()));
        assert!(clean_name(" ", "das Profil").unwrap_err().contains("Profil"));
        assert!(clean_name(&"x".repeat(81), "das Profil").is_err());
        assert!(clean_name("a\nb", "das Profil").is_err());
        assert!(valid_slug("abends-2"));
        assert!(!valid_slug("../x"));
        assert!(!valid_slug(".versteckt"));
        assert!(!valid_slug(""));
    }

    #[test]
    fn freie_namen_und_anlegen() {
        let dir = std::env::temp_dir().join(format!("desktop-studio-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("abends")).unwrap();
        assert_eq!(free_slug(&dir, "Abends", &[], "profil"), "abends-2");
        assert_eq!(free_slug(&dir, "Vor dem letzten Wechsel", &["vor-dem-letzten-wechsel"], "profil"), "profil");
        assert!(create(&dir.join("neu"), |_| Err("geht nicht".to_string())).is_err());
        assert!(!dir.join("neu").exists());
        create(&dir.join("neu"), |w| std::fs::write(w.join("a"), "1").map_err(|e| e.to_string())).unwrap();
        assert!(dir.join("neu/a").is_file());
        assert_eq!(entries(&dir).iter().map(|e| e.0.as_str()).collect::<Vec<_>>(), vec!["abends", "neu"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
