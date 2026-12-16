//! Energie und Akku (seit 0.27): wer die Energieverwaltung macht (power-profiles-daemon ab Werk
//! oder TLP), der Stand der Akkus und – wo das Gerät es kann – die Ladegrenze.
//!
//! Gelesen wird nur aus Dateien (`/sys/class/power_supply`, `/sys/class/dmi/id`,
//! `/sys/class/firmware-attributes`, `/etc/tlp.d`); kein Befehl. Geändert wird über
//! `system-aendern energie|ladegrenze|vollladen` (Pläne in [`crate::system::plan`]).
//!
//! Die Ladegrenze gibt es nur, wo der Kernel sie für das Gerät anbietet
//! (`charge_control_end_threshold` am Akku). TLP setzt sie dann dauerhaft; welche Werte ein Gerät
//! annimmt, hängt vom Hersteller ab (<https://linrunner.de/tlp/settings/bc-vendors.html>).

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use crate::system::Places;

/// Die Datei, in die MikOS Cockpit die Ladegrenze für TLP schreibt.
pub const TLP_CONF: &str = "/etc/tlp.d/50-mikos-cockpit.conf";

/// Die Grenzen, die die Seite anbietet (obere Grenze in Prozent). 100 heißt: keine Grenze.
pub const LIMITS: [u32; 4] = [60, 80, 90, 100];

/// Ein Akku.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Battery {
    /// `BAT0`
    pub name: String,
    pub maker: String,
    pub model: String,
    /// „lädt“, „entlädt“, „voll“, „lädt nicht“ oder leer
    pub status: String,
    /// Ladestand in Prozent, -1: unbekannt
    pub percent: i32,
    /// Ladezyklen, -1: unbekannt (manche Akkus melden 0 und zählen nicht)
    pub cycles: i32,
    /// heutige volle Kapazität gegenüber neu, in Prozent; -1: unbekannt
    pub health: i32,
    /// heutige volle Kapazität und die im Neuzustand, in Wh mit einer Stelle („41,1“); leer: unbekannt
    pub full: String,
    pub design: String,
    /// Der Kernel bietet eine obere Ladegrenze an.
    pub limit: bool,
    /// … und dazu eine untere (ab der wieder geladen wird).
    pub limit_start: bool,
    /// die Grenzen, die gerade gelten; -1: unbekannt oder nicht angeboten
    pub start: i32,
    pub stop: i32,
}

/// Energieverwaltung und Akkus.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Power {
    /// Es gibt einen Akku (sonst zeigt die Seite den Abschnitt nicht).
    pub battery: bool,
    pub batteries: Vec<Battery>,
    /// `tlp`, `standard` (power-profiles-daemon) oder leer (keines von beiden installiert)
    pub manager: String,
    /// Fassung von TLP bzw. power-profiles-daemon
    pub version: String,
    /// TLP ist da, aber der Schalter für die Energieprofile (tlp-pd) fehlt.
    pub switcher_missing: bool,
    /// Der Hauptakku kann eine obere Ladegrenze.
    pub limit: bool,
    /// die Grenzen, die MikOS Cockpit für TLP eingetragen hat; -1: keine
    pub saved_start: i32,
    pub saved_stop: i32,
    /// Hersteller des Geräts laut Firmware
    pub vendor: String,
    /// warum es hier keine Ladegrenze gibt bzw. wo sie sich einstellen lässt (ein Satz; leer, wenn sie hier einstellbar ist)
    pub limit_note: String,
    /// Einstellung der Firmware zum Laden (HP: „Battery Health Manager“) und ihr Wert, soweit lesbar
    pub firmware_setting: String,
    pub firmware_value: String,
}

fn text(path: &Path) -> String {
    std::fs::read_to_string(path).map(|s| s.trim().to_string()).unwrap_or_default()
}

fn number(path: &Path) -> Option<u64> {
    text(path).parse().ok()
}

/// Wattstunden mit einer Stelle und Komma.
fn wh(micro: u64) -> String {
    let tenths = (micro + 50_000) / 100_000;
    format!("{},{}", tenths / 10, tenths % 10)
}

fn status_text(raw: &str) -> &'static str {
    match raw {
        "Charging" => "lädt",
        "Discharging" => "entlädt",
        "Full" => "voll",
        "Not charging" => "lädt nicht",
        _ => "",
    }
}

fn read_battery(dir: &Path) -> Battery {
    let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    // Energie in µWh; sonst Ladung in µAh mal Nennspannung in µV
    let volts = number(&dir.join("voltage_min_design")).filter(|v| *v > 0);
    let pair = |what: &str| -> Option<u64> {
        number(&dir.join(format!("energy_{what}")))
            .or_else(|| Some(number(&dir.join(format!("charge_{what}")))? * volts? / 1_000_000))
            .filter(|v| *v > 0)
    };
    let (full, design) = (pair("full"), pair("full_design"));
    // ohne Nennspannung bleibt das Verhältnis der Ladungen
    let ratio = match (full, design) {
        (Some(f), Some(d)) => Some((f, d)),
        _ => number(&dir.join("charge_full")).zip(number(&dir.join("charge_full_design"))).filter(|(f, d)| *f > 0 && *d > 0),
    };
    let threshold = |names: [&str; 2]| names.iter().map(|n| dir.join(n)).find(|p| p.exists());
    let stop_file = threshold(["charge_control_end_threshold", "charge_stop_threshold"]);
    let start_file = threshold(["charge_control_start_threshold", "charge_start_threshold"]);
    let value = |p: &Option<std::path::PathBuf>| p.as_ref().and_then(|p| number(p)).map_or(-1, |v| v.min(100) as i32);
    Battery {
        maker: text(&dir.join("manufacturer")),
        model: text(&dir.join("model_name")),
        status: status_text(&text(&dir.join("status"))).to_string(),
        percent: number(&dir.join("capacity")).map_or(-1, |v| v.min(100) as i32),
        cycles: number(&dir.join("cycle_count")).map_or(-1, |v| v.min(100_000) as i32),
        health: ratio.map_or(-1, |(f, d)| ((f * 100 + d / 2) / d).min(100) as i32),
        full: full.map(wh).unwrap_or_default(),
        design: design.map(wh).unwrap_or_default(),
        limit: stop_file.is_some(),
        limit_start: stop_file.is_some() && start_file.is_some(),
        start: value(&start_file),
        stop: value(&stop_file),
        name,
    }
}

/// Die Grenzen aus der Datei von MikOS Cockpit für TLP (Start, Stopp).
pub fn parse_saved(conf: &str) -> (i32, i32) {
    let get = |key: &str| {
        conf.lines()
            .filter_map(|l| l.trim().strip_prefix(key)?.strip_prefix('=')?.trim().trim_matches('"').parse::<u32>().ok())
            .next_back()
            .filter(|v| *v <= 100)
            .map_or(-1, |v| v as i32)
    };
    (get("START_CHARGE_THRESH_BAT0"), get("STOP_CHARGE_THRESH_BAT0"))
}

/// Eine Einstellung der Firmware, die das Laden regelt (Name, Wert). Der Wert bleibt leer, wenn
/// ihn nur root lesen darf.
fn firmware_setting(places: &Places) -> (String, String) {
    let Ok(drivers) = std::fs::read_dir(places.at("/sys/class/firmware-attributes")) else {
        return Default::default();
    };
    for driver in drivers.flatten() {
        let Ok(attrs) = std::fs::read_dir(driver.path().join("attributes")) else { continue };
        let mut names: Vec<_> = attrs.flatten().map(|a| a.path()).collect();
        names.sort();
        for attr in names {
            let name = attr.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let lower = name.to_lowercase();
            if lower.contains("battery health manager") || lower.contains("charge threshold") || lower == "primary battery charge configuration" {
                return (name, text(&attr.join("current_value")));
            }
        }
    }
    Default::default()
}

/// Liest den Stand. `installed`: die installierten Pakete (Name → Fassung).
pub fn read(places: &Places, installed: &BTreeMap<String, String>) -> Power {
    let mut batteries: Vec<Battery> = std::fs::read_dir(places.at("/sys/class/power_supply"))
        .map(|d| d.flatten().map(|e| e.path()).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter(|p| text(&p.join("type")) == "Battery" && text(&p.join("present")) != "0" && !p.join("scope").exists())
        .map(|p| read_battery(&p))
        .collect();
    batteries.sort_by(|a, b| a.name.cmp(&b.name));

    let (manager, version) = if let Some(v) = installed.get("tlp") {
        ("tlp", v.clone())
    } else if let Some(v) = installed.get("power-profiles-daemon") {
        ("standard", v.clone())
    } else {
        ("", String::new())
    };
    let (saved_start, saved_stop) = parse_saved(&std::fs::read_to_string(places.at(TLP_CONF)).unwrap_or_default());
    let vendor = text(&places.at("/sys/class/dmi/id/sys_vendor"));
    let (firmware_setting, firmware_value) = firmware_setting(places);
    let limit = batteries.first().is_some_and(|b| b.limit);
    let limit_note = if batteries.is_empty() || (limit && manager == "tlp") {
        String::new()
    } else if limit {
        "Dieses Gerät kann eine Ladegrenze. Hier lässt sie sich einstellen, sobald TLP die Energieverwaltung übernimmt.".to_string()
    } else if matches!(vendor.as_str(), "HP" | "Hewlett-Packard") {
        "Für dieses Gerät bietet der Kernel keine Ladegrenze an – weder TLP noch Plasma können sie setzen. Bei HP regelt das die Firmware: \
         im BIOS (F10) unter Advanced › Power Management Options › Battery Health Manager."
            .to_string()
    } else {
        "Für dieses Gerät bietet der Kernel keine Ladegrenze an – weder TLP noch Plasma können sie setzen. Manche Hersteller haben dafür eine Einstellung im BIOS."
            .to_string()
    };
    Power {
        battery: !batteries.is_empty(),
        switcher_missing: manager == "tlp" && !installed.contains_key("tlp-pd"),
        manager: manager.to_string(),
        version,
        limit,
        saved_start,
        saved_stop,
        vendor,
        limit_note,
        firmware_setting,
        firmware_value,
        batteries,
    }
}

/// Die untere Grenze zu einer oberen: fünf Punkte darunter, wenn das Gerät eine untere kennt
/// (Dell verlangt mindestens diesen Abstand), sonst 0 (für TLP: nicht gesetzt).
pub fn start_for(stop: u32, with_start: bool) -> u32 {
    if with_start && stop < 100 {
        stop.saturating_sub(5)
    } else {
        0
    }
}

impl Power {
    /// Zeilen für die Textausgabe (`mikos-cockpit --system`).
    pub fn text(&self) -> Vec<String> {
        if !self.battery {
            return vec!["  kein Akku".to_string()];
        }
        let mut out = Vec::new();
        out.push(format!(
            "  Verwaltung:    {}",
            match self.manager.as_str() {
                "tlp" => format!("TLP {}{}", self.version, if self.switcher_missing { " (tlp-pd fehlt)" } else { "" }),
                "standard" => format!("Energieprofile von Plasma (power-profiles-daemon {})", self.version),
                _ => "keine".to_string(),
            }
        ));
        for b in &self.batteries {
            let mut parts = Vec::new();
            if b.percent >= 0 {
                parts.push(format!("{} %", b.percent));
            }
            if !b.status.is_empty() {
                parts.push(b.status.clone());
            }
            if b.health >= 0 {
                parts.push(format!("Zustand {} %", b.health));
            }
            if b.cycles > 0 {
                parts.push(format!("{} Ladezyklen", b.cycles));
            }
            out.push(format!("  {}:          {}", b.name, parts.join(", ")));
        }
        out.push(format!(
            "  Ladegrenze:    {}",
            if !self.limit {
                "bietet das Gerät nicht an".to_string()
            } else if self.manager != "tlp" {
                "möglich (mit TLP einstellbar)".to_string()
            } else if self.saved_stop > 0 && self.saved_stop < 100 {
                format!("{} %", self.saved_stop)
            } else {
                "keine".to_string()
            }
        ));
        if !self.firmware_setting.is_empty() {
            out.push(format!("  Firmware:      {}{}", self.firmware_setting, if self.firmware_value.is_empty() { String::new() } else { format!(" = {}", self.firmware_value) }));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(std::path::PathBuf);
    impl Scratch {
        fn new(name: &str) -> Self {
            let p = std::env::temp_dir().join(format!("mikos-cockpit-power-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            Self(p)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn put(root: &Path, file: &str, content: &str) {
        let p = root.join(file.trim_start_matches('/'));
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, content).unwrap();
    }

    fn pkgs(list: &[&str]) -> BTreeMap<String, String> {
        list.iter().map(|p| (p.to_string(), "1-1".to_string())).collect()
    }

    /// Wie Mikes HP EliteBook: Ladung statt Energie, keine Grenze im Kernel.
    #[test]
    fn hp_ohne_ladegrenze() {
        let dir = Scratch::new("hp");
        let bat = "/sys/class/power_supply/BAT0";
        for (f, c) in [
            ("type", "Battery"),
            ("present", "1"),
            ("status", "Not charging"),
            ("capacity", "99"),
            ("cycle_count", "212"),
            ("charge_full", "5343000"),
            ("charge_full_design", "7030000"),
            ("voltage_min_design", "7700000"),
            ("manufacturer", "333-AC-13-A"),
            ("model_name", "HK04054XL"),
        ] {
            put(dir.path(), &format!("{bat}/{f}"), &format!("{c}\n"));
        }
        put(dir.path(), "/sys/class/power_supply/AC/type", "Mains\n");
        put(dir.path(), "/sys/class/dmi/id/sys_vendor", "HP\n");
        put(dir.path(), "/sys/class/firmware-attributes/hp-bioscfg/attributes/Battery Health Manager/current_value", "Let HP manage my battery charging\n");
        let p = read(&Places::under(dir.path()), &pkgs(&["power-profiles-daemon"]));
        assert!(p.battery && !p.limit);
        assert_eq!(p.manager, "standard");
        let b = &p.batteries[0];
        assert_eq!((b.name.as_str(), b.percent, b.cycles, b.health), ("BAT0", 99, 212, 76));
        assert_eq!((b.full.as_str(), b.design.as_str(), b.status.as_str()), ("41,1", "54,1", "lädt nicht"));
        assert_eq!((b.start, b.stop, b.limit), (-1, -1, false));
        assert!(p.limit_note.contains("Battery Health Manager"));
        assert_eq!((p.firmware_setting.as_str(), p.firmware_value.as_str()), ("Battery Health Manager", "Let HP manage my battery charging"));
        assert!(p.text().iter().any(|l| l == "  Ladegrenze:    bietet das Gerät nicht an"));
    }

    /// Wie ein ThinkPad: Energie, beide Grenzen, TLP mit eingetragener Grenze.
    #[test]
    fn thinkpad_mit_tlp() {
        let dir = Scratch::new("thinkpad");
        let bat = "/sys/class/power_supply/BAT0";
        for (f, c) in [
            ("type", "Battery"),
            ("status", "Charging"),
            ("capacity", "71"),
            ("energy_full", "48200000"),
            ("energy_full_design", "57000000"),
            ("charge_control_start_threshold", "75"),
            ("charge_control_end_threshold", "80"),
        ] {
            put(dir.path(), &format!("{bat}/{f}"), c);
        }
        // Mäuse und Tastaturen mit Akku zählen nicht
        put(dir.path(), "/sys/class/power_supply/hidpp_battery_0/type", "Battery");
        put(dir.path(), "/sys/class/power_supply/hidpp_battery_0/scope", "Device");
        put(dir.path(), TLP_CONF, "# MikOS Cockpit: Ladegrenze\nSTART_CHARGE_THRESH_BAT0=75\nSTOP_CHARGE_THRESH_BAT0=80\n");
        let p = read(&Places::under(dir.path()), &pkgs(&["tlp", "tlp-pd"]));
        assert_eq!(p.batteries.len(), 1);
        assert!(p.limit && p.batteries[0].limit_start && !p.switcher_missing);
        assert_eq!((p.manager.as_str(), p.saved_start, p.saved_stop), ("tlp", 75, 80));
        assert_eq!((p.batteries[0].start, p.batteries[0].stop, p.batteries[0].health, p.batteries[0].cycles), (75, 80, 85, -1));
        assert!(p.limit_note.is_empty());
        assert!(p.text().iter().any(|l| l == "  Ladegrenze:    80 %"));
        // dasselbe Gerät ohne TLP: Grenze möglich, aber nicht hier
        let p = read(&Places::under(dir.path()), &pkgs(&["power-profiles-daemon"]));
        assert!(p.limit && p.limit_note.contains("sobald TLP"));
        // TLP ohne den Schalter
        assert!(read(&Places::under(dir.path()), &pkgs(&["tlp"])).switcher_missing);
    }

    #[test]
    fn ohne_akku_und_grenzen() {
        let dir = Scratch::new("leer");
        std::fs::create_dir_all(dir.path()).unwrap();
        let p = read(&Places::under(dir.path()), &pkgs(&[]));
        assert!(!p.battery && p.manager.is_empty() && p.limit_note.is_empty());
        assert_eq!(p.text(), ["  kein Akku"]);
        assert_eq!(parse_saved(""), (-1, -1));
        assert_eq!(parse_saved("STOP_CHARGE_THRESH_BAT0=\"80\"\nSTART_CHARGE_THRESH_BAT0=0\n"), (0, 80));
        assert_eq!(parse_saved("STOP_CHARGE_THRESH_BAT0=180\n"), (-1, -1));
        assert_eq!((start_for(80, true), start_for(80, false), start_for(100, true)), (75, 0, 0));
    }
}
