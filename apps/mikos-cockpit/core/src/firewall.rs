//! Stand der Firewall – nur lesend, aus Dateien (kein Programm wird gestartet): ob `ufw` oder
//! `firewalld` installiert, eingerichtet und für den Systemstart eingeschaltet sind. MikOS liefert
//! `ufw` mit und schaltet es einmal ein (`mikos-apply`); bedient wird die Firewall in den
//! Systemeinstellungen (plasma-firewall). Ob gerade Regeln geladen sind, ließe sich nur mit
//! Verwalterrechten fragen (`ufw status`) – gezeigt wird deshalb, was beim Start des Systems gilt.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::system::Places;

/// Wie es um die Firewall steht.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Firewall {
    /// `on` eingeschaltet · `off` installiert, aber aus · `half` eingerichtet, startet aber nicht mit
    /// dem System (oder umgekehrt) · `none` keine installiert
    pub state: &'static str,
    /// „ufw“ oder „firewalld“, leer wenn keine installiert ist
    pub name: &'static str,
    /// ein Satz für die Anzeige
    pub detail: String,
}

fn starts_with_system(places: &Places, unit: &str) -> bool {
    ["multi-user.target.wants", "basic.target.wants"].iter().any(|dir| {
        // die Verknüpfung zählt, auch wenn ihr Ziel im nachgestellten Ordner fehlt
        places.at("/etc/systemd/system").join(dir).join(unit).symlink_metadata().is_ok()
    })
}

/// Liest den Stand. `installed`: installierte Pakete (Name → Fassung).
pub fn read(places: &Places, installed: &BTreeMap<String, String>) -> Firewall {
    if installed.contains_key("firewalld") && starts_with_system(places, "firewalld.service") {
        return Firewall { state: "on", name: "firewalld", detail: "firewalld startet mit dem System".into() };
    }
    if installed.contains_key("ufw") {
        let conf = std::fs::read_to_string(places.at("/etc/ufw/ufw.conf")).unwrap_or_default();
        let enabled = conf.lines().map(str::trim).any(|l| l.eq_ignore_ascii_case("ENABLED=yes"));
        let unit = starts_with_system(places, "ufw.service");
        return match (enabled, unit) {
            (true, true) => Firewall { state: "on", name: "ufw", detail: "eingehend gesperrt, ausgehend erlaubt – sofern nicht umgestellt".into() },
            (true, false) => Firewall { state: "half", name: "ufw", detail: "eingerichtet, startet aber nicht mit dem System".into() },
            (false, true) => Firewall { state: "half", name: "ufw", detail: "startet mit dem System, ist aber ausgeschaltet".into() },
            (false, false) => Firewall { state: "off", name: "ufw", detail: "installiert, aber ausgeschaltet".into() },
        };
    }
    if installed.contains_key("firewalld") {
        return Firewall { state: "off", name: "firewalld", detail: "installiert, startet aber nicht mit dem System".into() };
    }
    Firewall { state: "none", name: "", detail: "weder ufw noch firewalld ist installiert".into() }
}

impl Firewall {
    /// Eine Zeile für die Textausgabe (`mikos-cockpit --system`).
    pub fn text(&self) -> String {
        let word = match self.state {
            "on" => "eingeschaltet",
            "off" => "aus",
            "half" => "unvollständig",
            _ => "keine",
        };
        format!("Firewall:        {word}{} – {}", if self.name.is_empty() { String::new() } else { format!(" ({})", self.name) }, self.detail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn packages(names: &[&str]) -> BTreeMap<String, String> {
        names.iter().map(|n| (n.to_string(), "1-1".to_string())).collect()
    }

    #[test]
    fn stand_aus_dateien() {
        let root = std::env::temp_dir().join(format!("mikos-cockpit-firewall-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let places = Places::under(&root);
        assert_eq!(read(&places, &packages(&[])).state, "none");
        // installiert, nichts eingerichtet
        let f = read(&places, &packages(&["ufw"]));
        assert_eq!((f.state, f.name), ("off", "ufw"));
        fs::create_dir_all(root.join("etc/ufw")).unwrap();
        fs::write(root.join("etc/ufw/ufw.conf"), "# Kommentar\nENABLED=yes\nLOGLEVEL=low\n").unwrap();
        assert_eq!(read(&places, &packages(&["ufw"])).state, "half", "eingerichtet, aber der Dienst startet nicht mit");
        let wants = root.join("etc/systemd/system/multi-user.target.wants");
        fs::create_dir_all(&wants).unwrap();
        std::os::unix::fs::symlink("/usr/lib/systemd/system/ufw.service", wants.join("ufw.service")).unwrap();
        let f = read(&places, &packages(&["ufw"]));
        assert_eq!((f.state, f.name), ("on", "ufw"));
        assert!(f.text().starts_with("Firewall:        eingeschaltet (ufw) – "), "{}", f.text());
        fs::write(root.join("etc/ufw/ufw.conf"), "ENABLED=no\n").unwrap();
        assert_eq!(read(&places, &packages(&["ufw"])).state, "half");
        // firewalld geht vor, wenn es mit dem System startet (so hält es auch mikos-apply)
        std::os::unix::fs::symlink("/usr/lib/systemd/system/firewalld.service", wants.join("firewalld.service")).unwrap();
        let f = read(&places, &packages(&["ufw", "firewalld"]));
        assert_eq!((f.state, f.name), ("on", "firewalld"));
        let _ = fs::remove_dir_all(&root);
    }
}
