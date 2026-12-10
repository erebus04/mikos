//! Bericht für die Fehlersuche: was Desktop Studio auf diesem Rechner vorfindet, als Text zum
//! Weitergeben. Enthält Namen von Einstellungen, Themes und des Wallpapers, aber keine Pfade aus
//! dem Benutzerordner und nichts, was über das Aussehen des Desktops hinausgeht.

use crate::{layout, theme, wallpaper, Defaults, Desk, Env, Overview, VERSION};

/// Die Sitzung, in der das Programm läuft.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Session {
    /// `$XDG_CURRENT_DESKTOP`, zum Beispiel `KDE`; leer, wenn nicht gesetzt
    pub desktop: String,
    /// `$XDG_SESSION_TYPE`, zum Beispiel `wayland`; leer, wenn nicht gesetzt
    pub kind: String,
}

impl Session {
    /// Die Sitzung des laufenden Programms.
    pub fn from_system() -> Self {
        let var = |name: &str| std::env::var(name).unwrap_or_default().trim().to_string();
        Self { desktop: var("XDG_CURRENT_DESKTOP"), kind: var("XDG_SESSION_TYPE") }
    }

    /// Läuft das Programm in einer Plasma-Sitzung? `$XDG_CURRENT_DESKTOP` kann mehrere Namen
    /// nennen, durch Doppelpunkte getrennt.
    pub fn is_plasma(&self) -> bool {
        self.desktop.split(':').any(|name| name.trim().eq_ignore_ascii_case("KDE"))
    }

    /// Der Name der Sitzung für die Anzeige.
    pub fn label(&self) -> String {
        match (self.desktop.is_empty(), self.kind.is_empty()) {
            (true, true) => "nicht erkannt".to_string(),
            (true, false) => format!("nicht erkannt ({})", self.kind),
            (false, true) => self.desktop.clone(),
            (false, false) => format!("{} ({})", self.desktop, self.kind),
        }
    }
}

/// Der Bericht.
pub fn diagnosis(env: &Env, session: &Session) -> String {
    let defaults = Defaults::load(&env.defaults_file);
    let overview = Overview::read(env);
    let desk = Desk::read(env, &overview);
    let system = if overview.mikos {
        format!("{} (MikOS-Vorgaben, Fassung {})", overview.system_name, if overview.defaults_version.is_empty() { "?" } else { &overview.defaults_version })
    } else {
        format!("{} (keine MikOS-Vorgaben)", overview.system_name)
    };
    let panels = if desk.panels.is_empty() {
        "keine gefunden".to_string()
    } else {
        desk.panels.iter().map(|p| {
            format!("{} · {} · Höhe {} · {} · Ausblenden: {} · Inhalt {}/{}/{}", p.edge, if p.fill { "volle Breite" } else { "so breit wie der Inhalt" },
                    p.height, if p.floating { "schwebend" } else { "fest" }, p.hiding, p.left, p.center, p.right)
        }).collect::<Vec<_>>().join("\n           ")
    };
    let own_themes = theme::saved(env).len();
    let extra = wallpaper::catalog(env, defaults.as_ref(), (1920, 1080)).iter().any(|e| e.recommended);
    format!("Desktop Studio {VERSION}\n\
             System:    {system}\n\
             Sitzung:   {}{}\n\
             Leisten:   {panels}\n\
             Sicherungen der Leisten: {} · eigene Themes (mit dem Stand vor dem letzten Wechsel): {own_themes} · \
             Paket {}: {}\n\n{}\n{}",
            session.label(), if session.is_plasma() { "" } else { " – keine Plasma-Sitzung" },
            layout::backups(env).len(), wallpaper::EXTRA_PACKAGE, if extra { "installiert" } else { "fehlt" },
            overview.to_text(), desk.to_text())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn plasma_erkennen() {
        let session = |desktop: &str| Session { desktop: desktop.to_string(), kind: "wayland".to_string() };
        assert!(session("KDE").is_plasma());
        assert!(session("ubuntu:kde").is_plasma());
        assert!(!session("GNOME").is_plasma());
        assert!(!session("").is_plasma());
        assert_eq!(session("KDE").label(), "KDE (wayland)");
        assert_eq!(Session::default().label(), "nicht erkannt");
    }

    #[test]
    fn bericht_nennt_stand_und_sitzung_aber_keine_pfade() {
        let root = std::env::temp_dir().join(format!("desktop-studio-report-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home/anna/.config");
        fs::create_dir_all(&config).unwrap();
        fs::write(root.join("defaults.conf"), "MIKOS_DEFAULTS_VERSION=\"1\"\nCOLOR_SCHEME=\"Nordlicht\"\n").unwrap();
        fs::write(root.join("os-release"), "NAME=\"MikOS\"\n").unwrap();
        fs::write(config.join("kdeglobals"), "[General]\nColorScheme=Anders\n").unwrap();
        fs::write(config.join("plasma-org.kde.plasma.desktop-appletsrc"), "[Containments][2]\nplugin=org.kde.panel\nlocation=3\n").unwrap();
        let env = Env::with_dirs(config, Vec::new(), root.join("defaults.conf"), root.join("os-release"));
        let text = diagnosis(&env, &Session { desktop: "Vela".into(), kind: "wayland".into() });
        assert!(text.starts_with(&format!("Desktop Studio {VERSION}\nSystem:    MikOS (MikOS-Vorgaben, Fassung 1)\nSitzung:   Vela (wayland) – keine Plasma-Sitzung\n")), "{text}");
        assert!(text.contains("Leisten:   top · volle Breite · Höhe 44 · schwebend · Ausblenden: none · Inhalt 0/0/0"), "{text}");
        assert!(text.contains("Paket archlinux-wallpaper: fehlt"), "{text}");
        assert!(text.contains("Farbschema") && text.contains("Anders") && text.contains("Nordlicht"), "{text}");
        assert!(text.ends_with("Layout:    Eigene Anordnung (Leiste oben, schwebend)\n"), "{text}");
        assert!(!text.contains("anna") && !text.contains(&root.to_string_lossy().into_owned()), "{text}");
        fs::remove_dir_all(root).unwrap();
    }
}
