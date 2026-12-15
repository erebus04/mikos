//! Update-Hinweis (seit 0.29): zählt, was an Aktualisierungen ansteht – Pakete des Systems,
//! Flatpaks und AppImages –, für das Symbol in der Taskleiste (`mikos-cockpit --hinweis`).
//!
//! Die Suche ändert nichts am System: `checkupdates` lädt die Paketlisten in einen eigenen Ordner,
//! `flatpak remote-ls --updates` und die Abfrage der AppImage-Quellen lesen nur. Installiert wird
//! ausschließlich in MikOS Cockpit, nach Rückfrage.

use serde::Serialize;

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

    /// In einem Satz, für Kurzinfo und Meldung: „12 Aktualisierungen: 9 Pakete, 2 Flatpaks, 1 AppImage“.
    pub fn summary(&self) -> String {
        let part = |n: usize, one: &str, many: &str| (n > 0).then(|| format!("{n} {}", if n == 1 { one } else { many }));
        let parts: Vec<String> =
            [part(self.system, "Paket", "Pakete"), part(self.flatpak, "Flatpak", "Flatpaks"), part(self.appimages, "AppImage", "AppImages")].into_iter().flatten().collect();
        match self.total() {
            0 if self.problem.is_empty() => "Alles ist aktuell.".to_string(),
            // die Meldungen aus `check_updates` sagen selbst schon, dass die Suche scheiterte
            0 if self.problem.starts_with("Die Suche") || self.problem.starts_with("Für die Suche") => self.problem.clone(),
            0 => format!("Die Suche nach Aktualisierungen ist nicht gelungen: {}", self.problem),
            1 => format!("1 Aktualisierung: {}", parts.join(", ")),
            n => format!("{n} Aktualisierungen: {}", parts.join(", ")),
        }
    }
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
        assert_eq!(n.summary(), "4 Aktualisierungen: 2 Pakete, 2 Flatpaks");
        // nichts da
        let n = count(&mut Fixed(vec![("checkupdates", 2, ""), ("flatpak", 0, "")]), &paths);
        assert_eq!((n.total(), n.summary().as_str()), (0, "Alles ist aktuell."));
        // ohne Flatpak und ohne Netz: der Rest zählt, der Grund steht da
        let n = count(&mut Fixed(vec![("checkupdates", 1, "==> ERROR: Cannot fetch updates")]), &paths);
        assert_eq!(n.total(), 0);
        assert!(n.summary().starts_with("Die Suche nach Aktualisierungen ist ") && n.summary().matches("Die Suche").count() == 1 && n.problem.contains("Cannot fetch"), "{}", n.summary());
        let n = count(&mut Fixed(vec![("checkupdates", 0, "a 1 -> 2\n"), ("flatpak", 1, "error: Unable to load summary")]), &paths);
        assert_eq!((n.system, n.problem.as_str()), (1, "Flatpak: error: Unable to load summary"));
        assert_eq!(n.summary(), "1 Aktualisierung: 1 Paket");
        assert_eq!(Notice { appimages: 1, flatpak: 1, ..Notice::default() }.summary(), "2 Aktualisierungen: 1 Flatpak, 1 AppImage");
        // fehlen die Programme ganz, ist das für Flatpak kein Fehler, für das System schon
        let n = count(&mut RecordingRunner { missing: vec!["checkupdates".into(), "flatpak".into()], ..RecordingRunner::default() }, &paths);
        assert!(n.problem.contains("checkupdates") && n.flatpak == 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
