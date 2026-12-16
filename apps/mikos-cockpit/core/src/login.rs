//! Hintergrund des Anmeldebildschirms. Der Anmeldebildschirm gehört dem Paket `mikos-sddm`;
//! ändern lässt sich sein Hintergrund nur über dessen Werkzeug (`SDDM_BACKGROUND_TOOL`, Aufruf
//! über `pkexec`, siehe docs/VORGABEN.md). Das Werkzeug legt das Bild unter
//! `SDDM_BACKGROUND_DIR` ab und trägt es in `<SDDM_THEME_DIR>/configs/<SDDM_PRESET>.conf.user`
//! ein; gelesen wird hier nur.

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
    /// das Bild, das der Anmeldebildschirm zeigt (Pfad), leer wenn es sich nicht ermitteln lässt
    pub image: String,
    /// Größe der Anzeige in Prozent der von MikOS berechneten (100 = Vorgabe; 50 bis 200)
    pub scale: u32,
}

/// Grenzen der einstellbaren Größe in Prozent – dieselben wie im Werkzeug von mikos-sddm.
pub const SCALE_RANGE: std::ops::RangeInclusive<u32> = 50..=200;

/// Das Werkzeug, wenn die Vorgaben es erlauben und es sicher aussieht: eine Datei mit absolutem
/// Pfad, die nur ihr Besitzer ändern darf (es läuft mit Verwalterrechten).
fn tool(defaults: Option<&Defaults>) -> Option<PathBuf> {
    let d = defaults?;
    (d.get("SDDM_BACKGROUND_CHANGE") == Some("tool")).then(|| d.get("SDDM_BACKGROUND_TOOL").map(PathBuf::from))?
        .filter(|p| crate::run::trusted_tool(p))
}

/// Wert eines Schlüssels aus einer Datei im Format der SDDM-Themes (`key = "Wert"`).
fn value(path: &Path, group: &str, key: &str) -> Option<String> {
    let v = Ini::load(path)?.get(group, key)?.trim().trim_matches('"').trim().to_string();
    (!v.is_empty()).then_some(v)
}

/// Was der Anmeldebildschirm gerade zeigt.
pub fn state(defaults: Option<&Defaults>) -> State {
    let Some(d) = defaults else { return State::default() };
    let (Some(dir), Some(preset)) = (d.get("SDDM_THEME_DIR"), d.get("SDDM_PRESET")) else { return State::default() };
    let dir = Path::new(dir);
    let conf = dir.join("configs").join(format!("{preset}.conf"));
    let user = value(&dir.join("configs").join(format!("{preset}.conf.user")), "LoginScreen", "background");
    let (custom, image) = match user {
        Some(own) => (true, own),
        None => (false, value(&conf, "LoginScreen", "background").unwrap_or_default()),
    };
    // Namen ohne Pfad liegen im Ordner backgrounds des Themes
    let image = if image.is_empty() || image.starts_with('/') { image } else { dir.join("backgrounds").join(image).to_string_lossy().into_owned() };
    // Größe: „scale“ unter [Layout] der .user-Datei (0.5 bis 2); alles andere gilt als Vorgabe
    let scale = value(&dir.join("configs").join(format!("{preset}.conf.user")), "Layout", "scale")
        .and_then(|v| v.parse::<f64>().ok())
        .map(|v| (v * 100.0).round() as u32)
        .filter(|p| SCALE_RANGE.contains(p))
        .unwrap_or(100);
    State { available: tool(defaults).is_some(), custom, image, scale }
}

/// Als JSON für die Oberfläche.
pub fn state_json(defaults: Option<&Defaults>) -> String {
    serde_json::to_string(&state(defaults)).unwrap_or_else(|_| "{}".to_string())
}

/// Das Werkzeug über `pkexec` aufrufen; Erfolg und ein Text für die Oberfläche.
fn run_tool(runner: &mut dyn Runner, defaults: Option<&Defaults>, args: &[&str], done: String) -> (bool, String) {
    let Some(tool) = tool(defaults) else {
        return (false, "Das Wallpaper des Anmeldebildschirms kann hier nur das Werkzeug von mikos-sddm ändern – es ist nicht installiert.".to_string());
    };
    let mut call = vec![tool.to_string_lossy().into_owned()];
    call.extend(args.iter().map(|a| (*a).to_string()));
    match runner.run("pkexec", &call) {
        Err(why) => (false, format!("Das Werkzeug ließ sich nicht starten: {why}.")),
        Ok(out) if out.code == 0 => (true, done),
        Ok(out) if out.code == 126 => (false, "Abgebrochen – der Anmeldebildschirm ist unverändert.".to_string()),
        Ok(out) if out.code == 127 => (false, "Die Anmeldung als Verwalter hat nicht geklappt – der Anmeldebildschirm ist unverändert.".to_string()),
        Ok(out) => {
            let why = out.text.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("").trim_start_matches("sddm-hintergrund: ").to_string();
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

/// Stellt die Größe der Anzeige ein, in Prozent der von MikOS berechneten (fragt nach dem Passwort).
/// 100 hebt eine eigene Größe auf.
pub fn set_scale(runner: &mut dyn Runner, defaults: Option<&Defaults>, percent: u32) -> (bool, String) {
    if !SCALE_RANGE.contains(&percent) {
        return (false, format!("Die Größe muss zwischen {} und {} % liegen.", SCALE_RANGE.start(), SCALE_RANGE.end()));
    }
    if percent == 100 {
        return run_tool(runner, defaults, &["groesse", "standard"], "Der Anmeldebildschirm hat wieder die Größe, die MikOS für den Bildschirm berechnet.".to_string());
    }
    let value = format!("{}.{:02}", percent / 100, percent % 100);
    run_tool(runner, defaults, &["groesse", &value], format!("Der Anmeldebildschirm wird jetzt in {percent} % der berechneten Größe gezeigt – zu sehen nach dem nächsten Abmelden."))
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
        let theme = root.join("sddm/mikos");
        fs::create_dir_all(theme.join("configs")).unwrap();
        fs::write(theme.join("configs/mikos.conf"), "[LoginScreen]\nbackground = \"mikos.png\"\n").unwrap();
        let tool_path = root.join("sddm-hintergrund");
        let text = |change: &str| format!("SDDM_THEME_DIR=\"{}\"\nSDDM_PRESET=\"mikos\"\nSDDM_BACKGROUND_CHANGE=\"{change}\"\n\
                                           SDDM_BACKGROUND_TOOL=\"{}\"\n", theme.display(), tool_path.display());
        // ohne Werkzeug: nicht verfügbar, aber der Stand ist lesbar
        let d = Defaults::parse(&text("tool"));
        let s = state(Some(&d));
        assert!(!s.available && !s.custom);
        assert_eq!(s.image, theme.join("backgrounds/mikos.png").to_string_lossy());
        assert!(!apply(&mut RecordingRunner::default(), Some(&d), &theme.join("configs/mikos.conf"), "x").0);
        fs::write(&tool_path, "#!/bin/sh\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tool_path, fs::Permissions::from_mode(0o777)).unwrap();
        assert!(!state(Some(&d)).available, "ein Werkzeug, das jeder ändern darf, wird nicht benutzt");
        fs::set_permissions(&tool_path, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(state(Some(&d)).available);
        assert!(!state(Some(&Defaults::parse(&text("no")))).available, "nur wenn die Vorgaben es erlauben");
        // ein eigenes Bild ist eingetragen
        fs::write(theme.join("configs/mikos.conf.user"), "; x\n[LoginScreen]\nbackground = \"/var/lib/mikos-sddm/hintergrund.png\"\n").unwrap();
        let s = state(Some(&d));
        assert!(s.custom);
        assert_eq!(s.image, "/var/lib/mikos-sddm/hintergrund.png");

        let bild = root.join("Mein Bild.png");
        fs::write(&bild, "png").unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, Some(&d), &bild, "Mein Bild.png");
        assert!(ok && text.contains("„Mein Bild.png“"), "{text}");
        let (ok, _) = reset(&mut r, Some(&d));
        assert!(ok);
        // Größe: 125 % und zurück zur Vorgabe; außerhalb der Grenzen wird das Werkzeug nicht aufgerufen
        let (ok, text) = set_scale(&mut r, Some(&d), 125);
        assert!(ok && text.contains("125 %"), "{text}");
        assert!(set_scale(&mut r, Some(&d), 100).0 && set_scale(&mut r, Some(&d), 50).0 && set_scale(&mut r, Some(&d), 200).0);
        assert!(!set_scale(&mut r, Some(&d), 49).0 && !set_scale(&mut r, Some(&d), 201).0);
        let call = |args: &[&str]| std::iter::once("pkexec".to_string()).chain(std::iter::once(tool_path.to_string_lossy().into_owned())).chain(args.iter().map(|a| a.to_string())).collect::<Vec<_>>();
        assert_eq!(r.calls, [
            call(&["setzen", &bild.to_string_lossy()]),
            call(&["zuruecksetzen"]),
            call(&["groesse", "1.25"]),
            call(&["groesse", "standard"]),
            call(&["groesse", "0.50"]),
            call(&["groesse", "2.00"]),
        ]);
        // gelesen wird die Größe aus der .user-Datei; Unsinn gilt als Vorgabe
        assert_eq!(state(Some(&d)).scale, 100);
        fs::write(theme.join("configs/mikos.conf.user"), "[Layout]\nscale = 1.25\n").unwrap();
        let s = state(Some(&d));
        assert_eq!((s.scale, s.custom), (125, false), "nur die Größe ist eigen, das Bild nicht");
        fs::write(theme.join("configs/mikos.conf.user"), "[Layout]\nscale = 7\n").unwrap();
        assert_eq!(state(Some(&d)).scale, 100);
        let mut r = RecordingRunner { failing: vec![("pkexec".into(), "sddm-hintergrund: Nur Bilder im Format PNG, JPEG oder WebP.".into())], ..Default::default() };
        let (ok, text) = apply(&mut r, Some(&d), &bild, "x");
        assert!(!ok && text.ends_with("Nur Bilder im Format PNG, JPEG oder WebP."), "{text}");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn die_vorgaben_aus_dem_repo_erlauben_das_werkzeug() {
        let d = Defaults::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../branding/defaults.conf")).unwrap();
        assert_eq!(d.get("SDDM_BACKGROUND_CHANGE"), Some("tool"));
        assert_eq!(d.get("SDDM_BACKGROUND_TOOL"), Some("/usr/lib/mikos/sddm-hintergrund"));
    }
}
