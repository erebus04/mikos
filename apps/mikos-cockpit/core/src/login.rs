//! Hintergrund des Anmeldebildschirms. Der Anmeldebildschirm ist der Plasma Login Manager von KDE
//! (seit dem 18.12.2026; davor SDDM mit eigenem Theme). Seine Einstellungen stehen in `LOGIN_CONFIG`
//! (`/etc/plasmalogin.conf`); ändern lässt sich der Hintergrund hier nur über das Werkzeug von
//! `mikos-settings` (`LOGIN_BACKGROUND_TOOL`, Aufruf über `pkexec`, siehe docs/VORGABEN.md). Das Werkzeug
//! legt das Bild unter `LOGIN_BACKGROUND_DIR` ab und trägt es in die Einstellungsdatei ein – an der Stelle, an
//! die auch das Modul „Anmeldebildschirm“ der Systemeinstellungen schreibt; gelesen wird hier nur.
//! Größe, Bildschirme, Mauszeiger und Tastaturbelegung des Anmeldebildschirms stellt jenes Modul ein
//! („Plasma-Einstellungen anwenden“) – einen eigenen Größenregler gibt es seit dem Wechsel nicht mehr.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::ini::Ini;
use crate::run::Runner;
use crate::Defaults;

/// Der Stand für die Oberfläche.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct State {
    /// Lässt sich der Hintergrund hier ändern? (MikOS-Vorgaben erlauben es, das Werkzeug ist da)
    pub available: bool,
    /// Ist ein eigenes Bild eingestellt?
    pub custom: bool,
    /// das eingestellte Bild (Pfad); leer, wenn der Anmeldebildschirm das Wallpaper aus den Vorgaben zeigt
    pub image: String,
}

/// Gruppe und Schlüssel des Bildes in der Einstellungsdatei: `[Greeter][Wallpaper][org.kde.image][General]`
/// (Plasma Login Manager 6.8.4; KDE schachtelt Gruppen so, der Leser nennt sie `"A][B"`).
const IMAGE_GROUP: &str = "Greeter][Wallpaper][org.kde.image][General";
const IMAGE_KEY: &str = "Image";

/// Das Modul der Systemeinstellungen für den Anmeldebildschirm (für `kcmshell6` und `systemsettings`).
pub const SETTINGS_MODULE: &str = "kcm_plasmalogin";

/// Das Werkzeug, wenn die Vorgaben es erlauben und es sicher aussieht: eine Datei mit absolutem
/// Pfad, die nur ihr Besitzer ändern darf (es läuft mit Verwalterrechten).
fn tool(defaults: Option<&Defaults>) -> Option<PathBuf> {
    let d = defaults?;
    (d.get("LOGIN_BACKGROUND_CHANGE") == Some("tool")).then(|| d.get("LOGIN_BACKGROUND_TOOL").map(PathBuf::from))?
        .filter(|p| crate::run::trusted_tool(p))
}

/// Das Bild aus der Einstellungsdatei: der Pfad ohne `file://`; nichts, wenn keines eingetragen ist.
fn image(conf: &Path) -> Option<String> {
    let ini = Ini::load(conf)?;
    let value = ini.get(IMAGE_GROUP, IMAGE_KEY)?.trim();
    let path = value.strip_prefix("file://").unwrap_or(value).trim();
    (!path.is_empty()).then(|| path.to_string())
}

/// Was der Anmeldebildschirm gerade zeigt.
pub fn state(defaults: Option<&Defaults>) -> State {
    let Some(d) = defaults else { return State::default() };
    let image = d.get("LOGIN_CONFIG").and_then(|conf| image(Path::new(conf))).unwrap_or_default();
    State { available: tool(defaults).is_some(), custom: !image.is_empty(), image }
}

/// Als JSON für die Oberfläche.
pub fn state_json(defaults: Option<&Defaults>) -> String {
    serde_json::to_string(&state(defaults)).unwrap_or_else(|_| "{}".to_string())
}

/// Das Werkzeug über `pkexec` aufrufen; Erfolg und ein Text für die Oberfläche.
fn run_tool(runner: &mut dyn Runner, defaults: Option<&Defaults>, args: &[&str], done: String) -> (bool, String) {
    let Some(tool) = tool(defaults) else {
        return (false, "Das Wallpaper des Anmeldebildschirms kann hier nur das Werkzeug von mikos-settings ändern – es ist nicht installiert.".to_string());
    };
    let mut call = vec![tool.to_string_lossy().into_owned()];
    call.extend(args.iter().map(|a| (*a).to_string()));
    match runner.run("pkexec", &call) {
        Err(why) => (false, format!("Das Werkzeug ließ sich nicht starten: {why}.")),
        Ok(out) if out.code == 0 => (true, done),
        Ok(out) if out.code == 126 => (false, "Abgebrochen – der Anmeldebildschirm ist unverändert.".to_string()),
        Ok(out) if out.code == 127 => (false, "Die Anmeldung als Verwalter hat nicht geklappt – der Anmeldebildschirm ist unverändert.".to_string()),
        Ok(out) => {
            let why = out.text.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("").trim_start_matches("anmeldung-hintergrund: ").to_string();
            (false, format!("Der Anmeldebildschirm ist unverändert: {}", if why.is_empty() { format!("Fehler (Code {})", out.code) } else { why }))
        }
    }
}

/// Setzt ein Bild als Hintergrund des Anmeldebildschirms (fragt nach dem Passwort).
pub fn apply(runner: &mut dyn Runner, defaults: Option<&Defaults>, image: &Path, name: &str) -> (bool, String) {
    if !image.is_file() {
        return (false, format!("Das Bild gibt es nicht: {}", image.display()));
    }
    run_tool(runner, defaults, &["setzen", &image.to_string_lossy()],
             format!("Der Anmeldebildschirm zeigt jetzt „{name}“ – zu sehen nach dem nächsten Abmelden."))
}

/// Stellt den Hintergrund von MikOS wieder her (fragt nach dem Passwort).
pub fn reset(runner: &mut dyn Runner, defaults: Option<&Defaults>) -> (bool, String) {
    run_tool(runner, defaults, &["zuruecksetzen"], "Der Anmeldebildschirm zeigt wieder das Wallpaper von MikOS.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::RecordingRunner;
    use std::fs;

    #[test]
    fn stand_setzen_zuruecksetzen() {
        let root = std::env::temp_dir().join(format!("mikos-cockpit-login-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let conf = root.join("plasmalogin.conf");
        let tool_path = root.join("anmeldung-hintergrund");
        let text = |change: &str| format!("LOGIN_CONFIG=\"{}\"\nLOGIN_BACKGROUND_CHANGE=\"{change}\"\nLOGIN_BACKGROUND_TOOL=\"{}\"\n",
                                          conf.display(), tool_path.display());
        // ohne Werkzeug und ohne Einstellungsdatei: nicht verfügbar, nichts Eigenes
        let d = Defaults::parse(&text("tool"));
        assert_eq!(state(Some(&d)), State::default());
        assert_eq!(state(None), State::default());
        assert!(!apply(&mut RecordingRunner::default(), Some(&d), &conf, "x").0);
        fs::write(&tool_path, "#!/bin/sh\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tool_path, fs::Permissions::from_mode(0o777)).unwrap();
        assert!(!state(Some(&d)).available, "ein Werkzeug, das jeder ändern darf, wird nicht benutzt");
        fs::set_permissions(&tool_path, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(state(Some(&d)).available);
        assert!(!state(Some(&Defaults::parse(&text("no")))).available, "nur wenn die Vorgaben es erlauben");
        // die Einstellungsdatei ohne Bild: automatische Anmeldung und anderes zählen nicht als eigenes Bild
        fs::write(&conf, "[Autologin]\nUser=mike\nSession=plasma\n\n[Greeter]\nShowClock=true\nWallpaperPluginId=org.kde.image\n").unwrap();
        let s = state(Some(&d));
        assert!(s.available && !s.custom && s.image.is_empty());
        // ein eigenes Bild ist eingetragen – so, wie es das Werkzeug und die Systemeinstellungen schreiben
        fs::write(&conf, "[Autologin]\nUser=mike\n\n[Greeter]\nWallpaperPluginId=org.kde.image\n\n\
                          [Greeter][Wallpaper][org.kde.image][General]\nImage=file:///var/lib/mikos/anmeldung/hintergrund.png\n").unwrap();
        let s = state(Some(&d));
        assert!(s.custom);
        assert_eq!(s.image, "/var/lib/mikos/anmeldung/hintergrund.png");
        // ein Pfad ohne „file://“ und ein leerer Eintrag
        fs::write(&conf, "[Greeter][Wallpaper][org.kde.image][General]\nImage=/usr/share/wallpapers/x.png\n").unwrap();
        assert_eq!(state(Some(&d)).image, "/usr/share/wallpapers/x.png");
        fs::write(&conf, "[Greeter][Wallpaper][org.kde.image][General]\nImage=\n").unwrap();
        assert!(!state(Some(&d)).custom);
        // dasselbe in einer anderen Gruppe ist nicht das Bild des Anmeldebildschirms
        fs::write(&conf, "[Greeter][Wallpaper][org.kde.slideshow][General]\nImage=file:///x.png\n").unwrap();
        assert!(!state(Some(&d)).custom);

        let bild = root.join("Mein Bild.png");
        fs::write(&bild, "png").unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, Some(&d), &bild, "Mein Bild.png");
        assert!(ok && text.contains("„Mein Bild.png“"), "{text}");
        let (ok, _) = reset(&mut r, Some(&d));
        assert!(ok);
        let call = |args: &[&str]| std::iter::once("pkexec".to_string()).chain(std::iter::once(tool_path.to_string_lossy().into_owned())).chain(args.iter().map(|a| a.to_string())).collect::<Vec<_>>();
        assert_eq!(r.calls, [call(&["setzen", &bild.to_string_lossy()]), call(&["zuruecksetzen"])]);
        let mut r = RecordingRunner { failing: vec![("pkexec".into(), "anmeldung-hintergrund: Nur Bilder im Format PNG, JPEG oder WebP.".into())], ..Default::default() };
        let (ok, text) = apply(&mut r, Some(&d), &bild, "x");
        assert!(!ok && text.ends_with("Nur Bilder im Format PNG, JPEG oder WebP."), "{text}");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn die_vorgaben_aus_dem_repo_erlauben_das_werkzeug() {
        let d = Defaults::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../branding/defaults.conf")).unwrap();
        assert_eq!(d.get("LOGIN_BACKGROUND_CHANGE"), Some("tool"));
        assert_eq!(d.get("LOGIN_BACKGROUND_TOOL"), Some("/usr/lib/mikos/anmeldung-hintergrund"));
        assert_eq!(d.get("LOGIN_CONFIG"), Some("/etc/plasmalogin.conf"));
        // die alten Schlüssel für SDDM sind weg
        assert_eq!(d.get("SDDM_BACKGROUND_TOOL"), None);
    }
}
