//! Update-Hinweis (seit 0.29): zählt, was an Updates ansteht – Pakete des Systems,
//! Flatpaks und AppImages –, für das Symbol in der Taskleiste (`mikos-cockpit --hinweis`).
//!
//! Die Suche ändert nichts am System: `checkupdates` lädt die Paketlisten in einen eigenen Ordner,
//! `flatpak remote-ls --updates` und die Abfrage der AppImage-Quellen lesen nur. Installiert wird
//! ausschließlich in MikOS Cockpit, nach Rückfrage.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::appimage;
use crate::run::Runner;
use crate::system::check_updates;

/// Was ansteht.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Notice {
    pub system: usize,
    pub flatpak: usize,
    pub appimages: usize,
    /// Was sich nicht prüfen ließ (leer: alles geprüft) – etwa ohne Netz
    pub problem: String,
}

impl Notice {
    pub fn total(&self) -> usize {
        self.system + self.flatpak + self.appimages
    }

    /// In einem Satz, für Kurzinfo und Meldung: „12 Updates: 9 Pakete, 2 Flatpaks, 1 AppImage“.
    pub fn summary(&self) -> String {
        let part = |n: usize, one: &str, many: &str| (n > 0).then(|| format!("{n} {}", if n == 1 { one } else { many }));
        let parts: Vec<String> =
            [part(self.system, "Paket", "Pakete"), part(self.flatpak, "Flatpak", "Flatpaks"), part(self.appimages, "AppImage", "AppImages")].into_iter().flatten().collect();
        match self.total() {
            0 if self.problem.is_empty() => "Alles ist aktuell.".to_string(),
            // die Meldungen aus `check_updates` sagen selbst schon, dass die Suche scheiterte
            0 if self.problem.starts_with("Die Suche") || self.problem.starts_with("Für die Suche") => self.problem.clone(),
            0 => format!("Die Suche nach Updates ist nicht gelungen: {}", self.problem),
            1 => format!("1 Update: {}", parts.join(", ")),
            n => format!("{n} Updates: {}", parts.join(", ")),
        }
    }
}

/// Der Stand der letzten gelungenen Suche des Hinweises – für MikOS Cockpit selbst (seit 0.38.3). Der Hinweis in der
/// Taskleiste und das Fenster sind zwei Programme; ohne diese Datei wusste die Startseite nichts von der Suche des
/// Hinweises und zeigte nach einer frischen Installation „Unbekannt“, obwohl der Hinweis „aktuell“ meldete.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saved {
    /// Zeitpunkt der Suche (Sekunden seit 1970)
    pub when: u64,
    pub system: usize,
    pub flatpak: usize,
    pub appimages: usize,
}

/// So lange gilt ein gemerkter Stand höchstens.
pub const SAVED_MAX_AGE: u64 = 24 * 3600;

/// Wo der Stand liegt: bei den Daten von MikOS Cockpit im Benutzerordner.
pub fn saved_file(app_data: &Path) -> PathBuf {
    app_data.join("hinweis-stand.json")
}

/// Merkt sich den Stand einer Suche – nur, wenn sie vollständig gelungen ist. Eine gescheiterte Suche (kein Netz)
/// lässt den vorigen Stand stehen; er verfällt von selbst.
pub fn save(app_data: &Path, notice: &Notice, now: u64) -> Result<(), String> {
    if !notice.problem.is_empty() {
        return Ok(());
    }
    let saved = Saved { when: now, system: notice.system, flatpak: notice.flatpak, appimages: notice.appimages };
    std::fs::create_dir_all(app_data).map_err(|e| e.to_string())?;
    crate::store::write_json(&saved_file(app_data), &saved)
}

/// Der gemerkte Stand, wenn er noch gilt: nicht älter als ein Tag, nicht aus der Zukunft, und seitdem wurde kein
/// Paket installiert, aktualisiert oder entfernt (`changed_at`: letzte Änderung am Paketbestand, 0: unbekannt).
pub fn load_saved(app_data: &Path, now: u64, changed_at: u64) -> Option<Saved> {
    let saved: Saved = crate::store::read_json(&saved_file(app_data))?;
    let fresh = saved.when <= now + 120 && now.saturating_sub(saved.when) <= SAVED_MAX_AGE;
    (fresh && saved.when >= changed_at).then_some(saved)
}

/// Der gemerkte Stand für dieses System: gilt nur, wenn sich der Paketbestand (`/var/lib/pacman/local`) seit der
/// Suche nicht geändert hat.
pub fn saved_for(places: &crate::system::Places, app_data: &Path, now: u64) -> Option<Saved> {
    let changed_at = std::fs::metadata(places.at("/var/lib/pacman/local"))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    load_saved(app_data, now, changed_at)
}

/// Flatpaks mit neuerer Fassung, über alle Installationen (System und Benutzer). Ohne Flatpak: 0.
pub fn flatpak_updates(runner: &mut dyn Runner) -> Result<usize, String> {
    let args: Vec<String> = ["remote-ls", "--updates", "--columns=application"].iter().map(|s| s.to_string()).collect();
    match runner.run("flatpak", &args) {
        Err(_) => Ok(0),
        Ok(out) if out.code == 0 => {
            let mut ids: Vec<&str> = out.text.lines().map(str::trim).filter(|l| l.contains('.') && !l.contains(' ') && !l.contains(':')).collect();
            ids.sort_unstable();
            ids.dedup();
            Ok(ids.len())
        }
        Ok(out) => Err(out.text.lines().next().unwrap_or("flatpak antwortet nicht").trim().chars().take(160).collect()),
    }
}

/// Zählt alles. Scheitert ein Teil (kein Netz), zählen die übrigen trotzdem; `problem` nennt den
/// ersten Grund. Die AppImage-Quellen werden dabei höchstens alle sechs Stunden gefragt.
pub fn count(runner: &mut dyn Runner, appimages: &appimage::Paths) -> Notice {
    let mut notice = Notice::default();
    let mut problem = |text: String| {
        if notice.problem.is_empty() {
            notice.problem = text;
        }
    };
    match check_updates(runner) {
        Ok(list) => notice.system = list.len(),
        Err(e) => problem(e),
    }
    match flatpak_updates(runner) {
        Ok(n) => notice.flatpak = n,
        Err(e) => problem(format!("Flatpak: {e}")),
    }
    let state = appimage::check(runner, appimages, false);
    notice.appimages = appimage::rows(appimages, &state).iter().filter(|r| r.update && r.entry.present).count();
    notice
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn der_gemerkte_stand_gilt_einen_tag_und_nur_bis_zur_naechsten_aenderung() {
        let dir = std::env::temp_dir().join(format!("mikos-hinweis-stand-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(load_saved(&dir, 1000, 0), None, "ohne Datei nichts");
        let found = Notice { system: 3, flatpak: 1, appimages: 2, problem: String::new() };
        save(&dir, &found, 10_000).unwrap();
        let saved = load_saved(&dir, 10_500, 0).unwrap();
        assert_eq!((saved.when, saved.system, saved.flatpak, saved.appimages), (10_000, 3, 1, 2));
        // seitdem geänderter Paketbestand: gilt nicht mehr; davor geändert: gilt
        assert_eq!(load_saved(&dir, 10_500, 10_001), None);
        assert!(load_saved(&dir, 10_500, 9_999).is_some());
        // älter als ein Tag, oder aus der Zukunft (verstellte Uhr): gilt nicht
        assert_eq!(load_saved(&dir, 10_000 + SAVED_MAX_AGE + 1, 0), None);
        assert!(load_saved(&dir, 10_000 + SAVED_MAX_AGE, 0).is_some());
        assert_eq!(load_saved(&dir, 9_000, 0), None);
        // eine gescheiterte Suche überschreibt den Stand nicht
        save(&dir, &Notice { problem: "kein Netz".into(), ..Notice::default() }, 20_000).unwrap();
        assert_eq!(load_saved(&dir, 10_500, 0).map(|s| s.when), Some(10_000));
        std::fs::write(saved_file(&dir), "kaputt").unwrap();
        assert_eq!(load_saved(&dir, 10_500, 0), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
    use crate::run::{Output, RecordingRunner};

    struct Fixed(Vec<(&'static str, i32, &'static str)>);
    impl Runner for Fixed {
        fn run(&mut self, program: &str, _: &[String]) -> Result<Output, String> {
            self.0.iter().find(|(p, _, _)| *p == program).map(|(_, code, text)| Output { code: *code, text: text.to_string() }).ok_or_else(|| "fehlt".to_string())
        }
    }

    #[test]
    fn zaehlen_und_saetze() {
        let dir = std::env::temp_dir().join(format!("mikos-cockpit-notice-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let paths = appimage::Paths::under(&dir);
        let mut r = Fixed(vec![
            ("checkupdates", 0, "mesa 1-1 -> 1-2\nlinux 6.1-1 -> 6.2-1\n"),
            ("flatpak", 0, "org.onlyoffice.desktopeditors\norg.freedesktop.Platform.GL.default\norg.onlyoffice.desktopeditors\n\nLooking for updates…\n"),
        ]);
        let n = count(&mut r, &paths);
        assert_eq!((n.system, n.flatpak, n.appimages, n.problem.as_str()), (2, 2, 0, ""));
        assert_eq!(n.summary(), "4 Updates: 2 Pakete, 2 Flatpaks");
        // nichts da
        let n = count(&mut Fixed(vec![("checkupdates", 2, ""), ("flatpak", 0, "")]), &paths);
        assert_eq!((n.total(), n.summary().as_str()), (0, "Alles ist aktuell."));
        // ohne Flatpak und ohne Netz: der Rest zählt, der Grund steht da
        let n = count(&mut Fixed(vec![("checkupdates", 1, "==> ERROR: Cannot fetch updates")]), &paths);
        assert_eq!(n.total(), 0);
        assert!(n.summary().starts_with("Die Suche nach Updates ist ") && n.summary().matches("Die Suche").count() == 1 && n.problem.contains("Cannot fetch"), "{}", n.summary());
        let n = count(&mut Fixed(vec![("checkupdates", 0, "a 1 -> 2\n"), ("flatpak", 1, "error: Unable to load summary")]), &paths);
        assert_eq!((n.system, n.problem.as_str()), (1, "Flatpak: error: Unable to load summary"));
        assert_eq!(n.summary(), "1 Update: 1 Paket");
        assert_eq!(Notice { appimages: 1, flatpak: 1, ..Notice::default() }.summary(), "2 Updates: 1 Flatpak, 1 AppImage");
        // fehlen die Programme ganz, ist das für Flatpak kein Fehler, für das System schon
        let n = count(&mut RecordingRunner { missing: vec!["checkupdates".into(), "flatpak".into()], ..RecordingRunner::default() }, &paths);
        assert!(n.problem.contains("checkupdates") && n.flatpak == 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
