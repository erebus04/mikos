//! Zustand (seit 0.41): Geht es dem Rechner gut? Platten, Dateisystem, Platz, gescheiterte Dienste, Sicherung.
//!
//! Alles wird ohne Verwalterrechte gelesen:
//! - **Platten** über UDisks (`udisksctl dump`, dazu je NVMe-Platte eine Abfrage über `busctl`): was die Platte
//!   über sich selbst sagt (SMART) – kritische Warnungen, verbrauchte Lebensdauer, Reserve, defekte Sektoren.
//! - **Dateisystem**: die Fehlerzähler von Btrfs aus `/sys/fs/btrfs/…/error_stats` und der Prüflauf (scrub) –
//!   sein Zeitplan aus `systemctl show`, sein letztes Ergebnis aus dem Journal.
//! - **Platz** über `df`: das System und die EFI-Partition (auf ihr liegen die Kernel, auch die der Snapshots).
//! - **Gescheiterte Dienste** über `systemctl list-units --failed`, für das System und für den Benutzer.
//! - **Sicherung der eigenen Daten** aus der Einstellungsdatei von Kup (`~/.config/kuprc`).
//!
//! Die Seite zeigt nur an. Ändern lässt sich der Zeitplan des Prüflaufs (über `system-aendern`, nach einer
//! Rückfrage); die Sicherung richtet man in den Systemeinstellungen ein.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use crate::ini::Ini;
use crate::run::Runner;
use crate::system::{Places, human};

const GIB: u64 = 1024 * 1024 * 1024;
const MAX_DISKS: usize = 12;
const MAX_FAILED: usize = 20;
/// Der Dienst und der Zeitplan des Prüflaufs für das Dateisystem des Systems (`/`).
pub const SCRUB_SERVICE: &str = "btrfs-scrub@-.service";
pub const SCRUB_TIMER: &str = "btrfs-scrub@-.timer";

/// Eine Platte und was sie über sich sagt.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disk {
    /// Modell, wie die Platte es nennt
    pub name: String,
    pub size: u64,
    /// `nvme`, `ata` oder leer (keine Selbstauskunft)
    pub kind: String,
    /// `ok`, `warn`, `bad` oder `unknown`
    pub level: String,
    /// ein Satz zum Zustand
    pub summary: String,
    /// Einzelheiten: Betriebsstunden, Temperatur, Lebensdauer
    pub details: Vec<String>,
}

/// Der Prüflauf von Btrfs (scrub): liest alle Daten und vergleicht sie mit ihren Prüfsummen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scrub {
    /// Gibt es den Dienst (btrfs-progs)?
    pub available: bool,
    /// Läuft er monatlich von selbst (Zeitplan eingeschaltet)?
    pub timer: bool,
    /// Läuft er gerade?
    pub running: bool,
    /// Ende des letzten Laufs, Sekunden seit 1970 (0: keiner bekannt)
    pub last: u64,
    /// `ok`, `errors` oder leer (unbekannt)
    pub result: String,
    /// die Zeile „Error summary“ des letzten Laufs
    pub detail: String,
    /// nächster Lauf laut Zeitplan (0: keiner)
    pub next: u64,
}

/// Ein Btrfs-Dateisystem mit seinen Fehlerzählern.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Filesystem {
    /// Bezeichnung (Label) oder die ersten Zeichen der Kennung
    pub name: String,
    /// Summe aller Fehlerzähler
    pub errors: u64,
    /// die Zähler über null, etwa „corruption_errs 2“
    pub counters: Vec<String>,
}

/// Belegung eines Dateisystems.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Space {
    pub mount: String,
    /// was dort liegt, für die Anzeige
    pub label: String,
    pub size: u64,
    pub used: u64,
    pub free: u64,
    /// `ok`, `warn` oder `bad`
    pub level: String,
    pub hint: String,
}

/// Ein gescheiterter Dienst.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Failed {
    pub unit: String,
    pub description: String,
    /// ein Dienst des Benutzers (nicht des Systems)
    pub user: bool,
}

/// Die Sicherung der eigenen Daten (Kup).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    /// Kup ist installiert.
    pub available: bool,
    /// Sicherungen sind eingeschaltet, und es gibt mindestens einen Plan.
    pub configured: bool,
    /// Zahl der Pläne
    pub plans: usize,
    /// Ende der jüngsten vollständigen Sicherung, Sekunden seit 1970 (0: noch keine)
    pub last: u64,
    /// `ok`, `warn` (lange her oder noch nie) oder `none` (nicht eingerichtet)
    pub level: String,
    pub summary: String,
}

/// Ein Befund: Stufe (`warn` oder `bad`), Bereich und ein Satz.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub level: String,
    /// `platten`, `dateisystem`, `platz`, `dienste` oder `snapshots`
    pub area: String,
    pub text: String,
}

/// Die Stufe je Bereich der Seite (`ok`, `warn`, `bad`; `unknown`: nichts Verwertbares gelesen; leer: gibt es nicht).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Areas {
    pub disks: String,
    pub filesystem: String,
    pub space: String,
    pub services: String,
    pub backup: String,
}

/// Alles zusammen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    /// das Live-System des ISO: Dort zählt nur, was Platten und Dateisysteme melden (seit 0.46.2)
    pub live: bool,
    pub disks: Vec<Disk>,
    pub filesystems: Vec<Filesystem>,
    pub scrub: Scrub,
    pub space: Vec<Space>,
    pub failed: Vec<Failed>,
    /// Snapshots von snapper: `an` (das Aufräumen läuft, jede Stunde), `aus` (eingerichtet, aber niemand räumt auf),
    /// leer (snapper ist für `/` nicht eingerichtet) – seit 0.51.1
    pub snapshot_cleanup: String,
    pub backup: Backup,
    /// `ok`, `warn` oder `bad` – das Schlechteste von allem (die Sicherung zählt nicht mit: Sie ist freiwillig);
    /// `unknown`, wenn nichts auffällt, sich aber etwas nicht lesen ließ (dann ist „In Ordnung“ nicht belegt)
    pub level: String,
    /// ein Satz für die Kachel der Startseite
    pub summary: String,
    /// was auffällt – das Wichtigste zuerst
    pub findings: Vec<Finding>,
    /// die Stufe je Bereich
    pub areas: Areas,
    /// was sich nicht lesen ließ
    pub notes: Vec<String>,
}


// ---------------------------------------------------------------------------------------------- Platten

/// Die Angaben eines Objekts aus `udisksctl dump`: Schnittstelle → Eigenschaft → Wert (die erste Zeile; bei
/// Listen kommen die weiteren Zeilen mit Leerzeichen getrennt dazu).
type Object = BTreeMap<String, BTreeMap<String, String>>;

/// Zerlegt `udisksctl dump` in seine Objekte (Pfad → Angaben). Nur die Laufwerke (`/drives/`).
pub fn parse_udisks(text: &str) -> Vec<(String, Object)> {
    let mut drives: Vec<(String, Object)> = Vec::new();
    let mut interface = String::new();
    let mut last_key = String::new();
    let mut keep = false;
    for line in text.lines() {
        if line.starts_with("/org/freedesktop/UDisks2/") && line.ends_with(':') {
            let path = line.trim_end_matches(':');
            keep = path.starts_with("/org/freedesktop/UDisks2/drives/") && path.len() <= 200 && path.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'_'));
            if keep {
                drives.push((path.to_string(), Object::new()));
            }
            interface.clear();
            last_key.clear();
            continue;
        }
        if !keep {
            continue;
        }
        let Some((_, object)) = drives.last_mut() else { continue };
        let indent = line.len() - line.trim_start().len();
        let content = line.trim();
        if indent == 2 && content.ends_with(':') {
            interface = content.trim_end_matches(':').to_string();
            last_key.clear();
        } else if indent == 4 && !interface.is_empty() {
            let (key, value) = content.split_once(':').unwrap_or((content, ""));
            last_key = key.trim().to_string();
            object.entry(interface.clone()).or_default().insert(last_key.clone(), value.trim().to_string());
        } else if indent > 4 && !last_key.is_empty() && !content.is_empty() {
            // weitere Zeile einer Liste
            if let Some(value) = object.get_mut(&interface).and_then(|i| i.get_mut(&last_key)) {
                value.push(' ');
                value.push_str(content);
            }
        }
    }
    drives
}

/// Ein Wert aus der Antwort von `busctl call … SmartGetAttributes` (`a{sv} 14 "avail_spare" y 0 …`).
pub fn nvme_attribute(answer: &str, name: &str) -> Option<u64> {
    let mut tokens = answer.split_whitespace();
    let wanted = format!("\"{name}\"");
    while let Some(token) = tokens.next() {
        if token == wanted {
            tokens.next()?; // die Art des Werts
            return tokens.next()?.parse().ok();
        }
    }
    None
}

fn celsius(kelvin: f64) -> Option<i64> {
    (kelvin > 200.0 && kelvin < 500.0).then(|| (kelvin - 273.15).round() as i64)
}

fn hours(n: u64) -> String {
    match n {
        0 => String::new(),
        1 => "1 Betriebsstunde".into(),
        n if n >= 10_000 => format!("{} Betriebsstunden", thousands(n)),
        n => format!("{n} Betriebsstunden"),
    }
}

fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// Was die kritischen Warnungen einer NVMe-Platte bedeuten.
fn nvme_warning(name: &str) -> &'static str {
    match name {
        "spare" => "die Reserve ist aufgebraucht",
        "temperature" => "die Temperatur liegt außerhalb der Grenzen",
        "degraded" => "die Zuverlässigkeit ist eingeschränkt",
        "readonly" => "die Platte ist nur noch lesbar",
        "volatile_mem" => "die Sicherung des Zwischenspeichers ist ausgefallen",
        "pmr_readonly" => "ein Speicherbereich ist nur noch lesbar",
        _ => "die Platte meldet eine kritische Warnung",
    }
}

fn disk_from(object: &Object, attributes: Option<&str>) -> Option<Disk> {
    let drive = object.get("org.freedesktop.UDisks2.Drive")?;
    let get = |m: &BTreeMap<String, String>, k: &str| m.get(k).cloned().unwrap_or_default();
    let size: u64 = get(drive, "Size").parse().unwrap_or(0);
    if size == 0 || get(drive, "Optical") == "true" {
        return None;
    }
    let model = crate::news::tidy(&get(drive, "Model"), 60);
    let mut disk = Disk { name: if model.is_empty() { "Laufwerk".into() } else { model }, size, level: "unknown".into(), ..Disk::default() };
    if let Some(nvme) = object.get("org.freedesktop.UDisks2.NVMe.Controller") {
        disk.kind = "nvme".into();
        let warnings: Vec<&str> = nvme.get("SmartCriticalWarning").map(|v| v.split_whitespace().filter(|w| w.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')).collect()).unwrap_or_default();
        let updated: u64 = get(nvme, "SmartUpdated").parse().unwrap_or(0);
        let used = attributes.and_then(|a| nvme_attribute(a, "percent_used"));
        let spare = attributes.and_then(|a| nvme_attribute(a, "avail_spare"));
        let threshold = attributes.and_then(|a| nvme_attribute(a, "spare_thresh"));
        let media = attributes.and_then(|a| nvme_attribute(a, "media_errors")).unwrap_or(0);
        if let Some(text) = Some(hours(get(nvme, "SmartPowerOnHours").parse().unwrap_or(0))).filter(|t| !t.is_empty()) {
            disk.details.push(text);
        }
        if let Some(c) = get(nvme, "SmartTemperature").parse::<f64>().ok().and_then(celsius) {
            disk.details.push(format!("{c} °C"));
        }
        if let Some(p) = used {
            disk.details.push(format!("{p} % der Lebensdauer verbraucht"));
        }
        if !warnings.is_empty() {
            disk.level = "bad".into();
            disk.summary = format!("Kritische Warnung: {} – Daten sichern und die Platte ersetzen.", warnings.iter().map(|w| nvme_warning(w)).collect::<Vec<_>>().join(", "));
        } else if matches!((spare, threshold), (Some(s), Some(t)) if t > 0 && s < t) {
            disk.level = "bad".into();
            disk.summary = "Die Reserve liegt unter der Schwelle des Herstellers – Daten sichern und die Platte ersetzen.".into();
        } else if media > 0 {
            disk.level = "warn".into();
            disk.summary = format!("{} gezählt – im Auge behalten und die Daten sichern.", if media == 1 { "1 Medienfehler".to_string() } else { format!("{media} Medienfehler") });
        } else if used.is_some_and(|p| p >= 90) {
            disk.level = "warn".into();
            disk.summary = "Die vom Hersteller zugesagte Lebensdauer ist fast oder ganz verbraucht – Ersatz einplanen.".into();
        } else if updated == 0 && attributes.is_none() {
            disk.summary = "Die Platte hat noch keine Auskunft gegeben.".into();
        } else {
            disk.level = "ok".into();
            disk.summary = "In Ordnung – die Platte meldet keine Warnung.".into();
        }
        return Some(disk);
    }
    if let Some(ata) = object.get("org.freedesktop.UDisks2.Drive.Ata") {
        disk.kind = "ata".into();
        let flag = |k: &str| get(ata, k) == "true";
        let number = |k: &str| get(ata, k).parse::<i64>().unwrap_or(-1);
        if !flag("SmartSupported") {
            disk.summary = "Diese Platte gibt keine Selbstauskunft (SMART).".into();
            return Some(disk);
        }
        if !flag("SmartEnabled") {
            disk.summary = "Die Selbstauskunft (SMART) ist an dieser Platte ausgeschaltet.".into();
            return Some(disk);
        }
        if get(ata, "SmartUpdated").parse::<u64>().unwrap_or(0) == 0 {
            disk.summary = "Die Platte ist noch nicht ausgelesen – das geschieht von selbst im Lauf der ersten halben Stunde.".into();
            return Some(disk);
        }
        if let Some(text) = Some(hours(get(ata, "SmartPowerOnSeconds").parse::<u64>().unwrap_or(0) / 3600)).filter(|t| !t.is_empty()) {
            disk.details.push(text);
        }
        if let Some(c) = get(ata, "SmartTemperature").parse::<f64>().ok().and_then(celsius) {
            disk.details.push(format!("{c} °C"));
        }
        let bad_sectors = number("SmartNumBadSectors");
        if flag("SmartFailing") || number("SmartNumAttributesFailing") > 0 {
            disk.level = "bad".into();
            disk.summary = "Die Platte meldet: Ausfall droht – Daten sichern und die Platte ersetzen.".into();
        } else if bad_sectors > 0 {
            disk.level = "warn".into();
            disk.summary = format!("{} – im Auge behalten und die Daten sichern.", if bad_sectors == 1 { "1 defekter Sektor".to_string() } else { format!("{bad_sectors} defekte Sektoren") });
        } else {
            disk.level = "ok".into();
            disk.summary = "In Ordnung – die Platte meldet keinen Fehler.".into();
        }
        return Some(disk);
    }
    // ohne Selbstauskunft: nur fest eingebaute Platten nennen (keine Sticks und Kartenleser)
    if get(drive, "Removable") == "true" || get(drive, "MediaRemovable") == "true" || matches!(get(drive, "ConnectionBus").as_str(), "usb" | "sdio") {
        return None;
    }
    disk.summary = "Diese Platte gibt keine Selbstauskunft (SMART).".into();
    Some(disk)
}

fn read_disks(runner: &mut dyn Runner, notes: &mut Vec<String>) -> Vec<Disk> {
    let dump = match runner.run("udisksctl", &["dump".to_string()]) {
        Ok(out) if out.code == 0 => out.text,
        Ok(_) | Err(_) => {
            notes.push("Die Platten ließen sich nicht abfragen (udisks2 antwortet nicht).".into());
            return Vec::new();
        }
    };
    let mut disks = Vec::new();
    for (path, object) in parse_udisks(&dump).into_iter().take(MAX_DISKS) {
        // NVMe: verbrauchte Lebensdauer, Reserve und Medienfehler stehen nicht in den Eigenschaften
        let attributes = if object.contains_key("org.freedesktop.UDisks2.NVMe.Controller") {
            let args: Vec<String> = ["call", "org.freedesktop.UDisks2", path.as_str(), "org.freedesktop.UDisks2.NVMe.Controller", "SmartGetAttributes", "a{sv}", "0"].iter().map(|s| (*s).to_string()).collect();
            runner.run("busctl", &args).ok().filter(|o| o.code == 0).map(|o| o.text)
        } else {
            None
        };
        if let Some(disk) = disk_from(&object, attributes.as_deref()) {
            disks.push(disk);
        }
    }
    disks.sort_by(|a, b| (a.kind.is_empty(), &a.name).cmp(&(b.kind.is_empty(), &b.name)));
    disks
}

// ------------------------------------------------------------------------------------------ Dateisystem

fn read_filesystems(places: &Places) -> Vec<Filesystem> {
    let Ok(entries) = std::fs::read_dir(places.at("/sys/fs/btrfs")) else { return Vec::new() };
    let mut list = Vec::new();
    for entry in entries.flatten() {
        let Ok(uuid) = entry.file_name().into_string() else { continue };
        // nur die Kennungen (8-4-4-4-12), nicht „features“
        if uuid.len() != 36 || !uuid.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
            continue;
        }
        let label = std::fs::read_to_string(entry.path().join("label")).map(|t| crate::news::tidy(&t, 40)).unwrap_or_default();
        let mut totals: BTreeMap<String, u64> = BTreeMap::new();
        let mut devices = 0;
        if let Ok(devs) = std::fs::read_dir(entry.path().join("devinfo")) {
            for dev in devs.flatten() {
                let Ok(stats) = std::fs::read_to_string(dev.path().join("error_stats")) else { continue };
                devices += 1;
                for line in stats.lines() {
                    if let Some((name, value)) = line.split_once(' ') {
                        if name.ends_with("_errs") && name.len() <= 24 && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') {
                            *totals.entry(name.to_string()).or_default() += value.trim().parse::<u64>().unwrap_or(0);
                        }
                    }
                }
            }
        }
        if devices == 0 {
            continue;
        }
        let counters: Vec<String> = totals.iter().filter(|(_, n)| **n > 0).map(|(k, n)| format!("{} {n}", counter_name(k))).collect();
        list.push(Filesystem { name: if label.is_empty() { format!("Btrfs {}", &uuid[..8]) } else { label }, errors: totals.values().sum(), counters });
        if list.len() >= 8 {
            break;
        }
    }
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}

fn counter_name(key: &str) -> &'static str {
    match key {
        "write_errs" => "Schreibfehler",
        "read_errs" => "Lesefehler",
        "flush_errs" => "Fehler beim Sichern auf die Platte",
        "corruption_errs" => "beschädigte Daten (Prüfsumme falsch)",
        "generation_errs" => "veraltete Blöcke",
        _ => "Fehler",
    }
}

/// `@1797613404` (so schreibt `systemctl show --timestamp=unix` einen Zeitpunkt) → Sekunden; alles andere 0.
fn unix_stamp(value: &str) -> u64 {
    value.trim().strip_prefix('@').and_then(|v| v.split('.').next()).and_then(|v| v.parse().ok()).unwrap_or(0)
}

/// Liest aus `systemctl show` für Zeitplan und Dienst des Prüflaufs, was sich ohne Journal sagen lässt.
pub fn parse_scrub_units(text: &str) -> Scrub {
    let mut scrub = Scrub::default();
    for block in text.split("\n\n") {
        let value = |key: &str| block.lines().find_map(|l| l.strip_prefix(key)).unwrap_or("");
        match value("Id=") {
            SCRUB_TIMER => {
                scrub.available = value("LoadState=") == "loaded";
                scrub.timer = value("UnitFileState=") == "enabled" || value("ActiveState=") == "active";
                scrub.next = unix_stamp(value("NextElapseUSecRealtime="));
            }
            SCRUB_SERVICE => {
                scrub.running = matches!(value("ActiveState="), "active" | "activating");
            }
            _ => {}
        }
    }
    scrub
}

/// Das Ergebnis des letzten Prüflaufs aus dem Journal (`journalctl -o short-unix`): die jüngste Zeile
/// „Error summary: …“ mit ihrem Zeitpunkt.
pub fn parse_scrub_journal(text: &str) -> (u64, String, String) {
    for line in text.lines().rev() {
        let Some((stamp, rest)) = line.trim().split_once(' ') else { continue };
        let Some(position) = rest.find("Error summary:") else { continue };
        let summary = crate::news::tidy(&rest[position + "Error summary:".len()..], 120);
        let when = stamp.split('.').next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let result = if summary == "no errors found" { "ok" } else { "errors" };
        return (when, result.to_string(), summary);
    }
    (0, String::new(), String::new())
}

fn read_scrub(runner: &mut dyn Runner, places: &Places) -> Scrub {
    if !places.at("/usr/lib/systemd/system/btrfs-scrub@.service").is_file() {
        return Scrub::default();
    }
    let args: Vec<String> = ["show", "--timestamp=unix", "--property=Id", "--property=LoadState", "--property=UnitFileState", "--property=ActiveState", "--property=NextElapseUSecRealtime", "--", SCRUB_TIMER, SCRUB_SERVICE]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    let mut scrub = runner.run("systemctl", &args).ok().map(|o| parse_scrub_units(&o.text)).unwrap_or_default();
    scrub.available = true;
    let args: Vec<String> = ["--unit", SCRUB_SERVICE, "--output=short-unix", "--no-pager", "--quiet", "--grep", "Error summary:", "--lines", "5"].iter().map(|s| (*s).to_string()).collect();
    if let Ok(out) = runner.run("journalctl", &args) {
        let (last, result, detail) = parse_scrub_journal(&out.text);
        scrub.last = last;
        scrub.result = result;
        scrub.detail = detail;
    }
    scrub
}

// ------------------------------------------------------------------------------------------------ Platz

/// Liest `df -B1 --output=size,used,avail,target` (ohne die Kopfzeile).
pub fn parse_df(text: &str) -> Vec<(u64, u64, u64, String)> {
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let (size, used, free) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
            Some((size, used, free, parts.next()?.to_string()))
        })
        .collect()
}

fn read_space(runner: &mut dyn Runner, esp: &str) -> Vec<Space> {
    let mut args: Vec<String> = ["-B1", "--output=size,used,avail,target", "/"].iter().map(|s| (*s).to_string()).collect();
    if esp != "/" {
        args.push(esp.to_string());
    }
    let Ok(out) = runner.run("df", &args) else { return Vec::new() };
    let mut list = Vec::new();
    for (size, used, free, mount) in parse_df(&out.text) {
        if size == 0 || list.iter().any(|s: &Space| s.mount == mount) {
            continue;
        }
        let mut space = Space { mount: mount.clone(), size, used, free, level: "ok".into(), ..Space::default() };
        if mount == "/" {
            space.label = "System und eigene Dateien".into();
            // feste Grenzen, kein Anteil: Auf einer großen Platte sind zehn Prozent frei kein Mangel
            if free < 3 * GIB {
                space.level = "bad".into();
                space.hint = "Fast voll – Updates und Snapshots können scheitern. Unter System › Aufräumen und System › Snapshots Platz schaffen.".into();
            } else if free < 10 * GIB {
                space.level = "warn".into();
                space.hint = "Der Platz wird knapp. Unter System › Aufräumen und System › Snapshots lässt sich welcher schaffen.".into();
            }
        } else {
            space.label = "EFI-Partition mit den Kerneln".into();
            let percent_used = used * 100 / size;
            if percent_used >= 95 {
                space.level = "bad".into();
                space.hint = "Fast voll – ein Kernel-Update kann scheitern. Einen Kernel entfernen, den du nicht brauchst, oder weniger Snapshots ins Bootmenü nehmen (System › Kernel & Start).".into();
            } else if percent_used >= 85 {
                space.level = "warn".into();
                space.hint = "Über 85 % belegt – ab hier trägt MikOS keine weiteren Snapshots ins Bootmenü ein. Weniger Snapshots im Bootmenü oder ein Kernel weniger schaffen Platz (System › Kernel & Start).".into();
            }
        }
        list.push(space);
    }
    list
}

// ---------------------------------------------------------------------------------------------- Dienste

/// Liest `systemctl list-units --failed --output=json`.
pub fn parse_failed(text: &str, user: bool) -> Vec<Failed> {
    #[derive(serde::Deserialize)]
    struct Unit {
        #[serde(default)]
        unit: String,
        #[serde(default)]
        description: String,
    }
    let Ok(units) = serde_json::from_str::<Vec<Unit>>(text.trim()) else { return Vec::new() };
    units
        .into_iter()
        .filter(|u| !u.unit.is_empty() && u.unit.len() <= 160 && u.unit.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'@' | b':' | b'\\')))
        .take(MAX_FAILED)
        .map(|u| Failed { description: crate::news::tidy(&u.description, 120), unit: u.unit, user })
        .collect()
}

/// Der Dienst, mit dem DrKonqi nach der Anmeldung auf liegengebliebene Abstürze wartet. KDE gibt ihm eine
/// Zeitgrenze von 30 Minuten; kommt bis dahin kein Absturz, beendet systemd ihn als „gescheitert“ (Ergebnis
/// `timeout`). Das ist kein Befund – auf Mikes Rechner stand deshalb jeden Tag „1 Hinweis“ (26.12.2026).
const CRASH_PICKUP: &str = "drkonqi-coredump-pickup.service";

/// Ist dieser gescheiterte Dienst nur in seine Zeitgrenze gelaufen? Gefragt wird allein für [`CRASH_PICKUP`];
/// jedes andere Ergebnis (Absturz, Rückgabewert) und jeder andere Dienst zählt weiter.
fn only_timed_out(runner: &mut dyn Runner, failed: &Failed) -> bool {
    if !failed.user || failed.unit != CRASH_PICKUP {
        return false;
    }
    let args: Vec<String> = ["--user", "show", "--property=Result", "--value", "--", CRASH_PICKUP].iter().map(|s| (*s).to_string()).collect();
    runner.run("systemctl", &args).is_ok_and(|out| out.code == 0 && out.text.trim() == "timeout")
}

fn read_failed(runner: &mut dyn Runner) -> Vec<Failed> {
    let mut list = Vec::new();
    for user in [false, true] {
        let mut args: Vec<String> = Vec::new();
        if user {
            args.push("--user".into());
        }
        args.extend(["list-units", "--failed", "--output=json", "--no-pager"].iter().map(|s| (*s).to_string()));
        if let Ok(out) = runner.run("systemctl", &args) {
            if out.code == 0 {
                list.extend(parse_failed(&out.text, user));
            }
        }
    }
    if let Some(at) = list.iter().position(|f| f.user && f.unit == CRASH_PICKUP) {
        if only_timed_out(runner, &list[at]) {
            list.remove(at);
        }
    }
    list
}

// -------------------------------------------------------------------------------------------- Snapshots

/// Räumt snapper auf? Ohne `snapper-cleanup.timer` gelten die Grenzen in `/etc/snapper/configs/root` nicht, und
/// die Snapshots werden immer mehr. Gelesen wird nur, ob der Zeitplan eingeschaltet ist (der Verweis, den
/// `systemctl enable` anlegt) – ohne Aufruf.
fn read_snapshot_cleanup(places: &Places) -> String {
    if !places.at("/etc/snapper/configs/root").is_file() {
        return String::new();
    }
    let link = places.at("/etc/systemd/system/timers.target.wants/snapper-cleanup.timer");
    if link.symlink_metadata().is_ok() { "an".into() } else { "aus".into() }
}

// -------------------------------------------------------------------------------------------- Sicherung

/// `2026,12,18,17,5,0,0` oder `2026-12-18T17:05:00` (so schreibt KConfig einen Zeitpunkt) → Sekunden seit 1970,
/// als wäre es Weltzeit. Für „vor wie vielen Tagen“ ist die Abweichung um die Zeitzone ohne Belang.
pub fn kconfig_time(value: &str) -> u64 {
    let numbers: Vec<i64> = value.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).take(6).filter_map(|p| p.parse().ok()).collect();
    let [year, month, day, rest @ ..] = numbers.as_slice() else { return 0 };
    if !(2000..=2200).contains(year) || !(1..=12).contains(month) || !(1..=31).contains(day) {
        return 0;
    }
    let (h, m, s) = (rest.first().copied().unwrap_or(0), rest.get(1).copied().unwrap_or(0), rest.get(2).copied().unwrap_or(0));
    u64::try_from(crate::layout::days_from_civil(*year, *month, *day) * 86_400 + h * 3600 + m * 60 + s).unwrap_or(0)
}

/// Liest den Stand der Sicherung aus `kuprc`.
pub fn parse_backup(text: &str, now: u64) -> Backup {
    let ini = Ini::parse(text);
    let enabled = ini.get("Kup settings", "Backups enabled").is_some_and(|v| v.trim() == "true");
    // Wie viele Pläne es gibt, steht unter „Number of backups“ (so heißt der Schlüssel in kup-daemon und im Modul der
    // Systemeinstellungen, Kup 6.8.4); fehlt die Angabe, zählen die vorhandenen Abschnitte [Plan/N].
    let groups: Vec<usize> = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("[Plan/")?.strip_suffix(']')?.parse().ok())
        .filter(|n| (1..=20).contains(n))
        .collect();
    let counted: Option<usize> = ini.get("Kup settings", "Number of backups").and_then(|v| v.trim().parse().ok());
    let numbers: Vec<usize> = match counted {
        Some(count) => (1..=count.min(20)).collect(),
        None => groups,
    };
    let plans = numbers.len();
    let mut backup = Backup { available: true, plans, ..Backup::default() };
    if !enabled || plans == 0 {
        backup.level = "none".into();
        backup.summary = "Nicht eingerichtet.".into();
        return backup;
    }
    backup.configured = true;
    backup.last = numbers.iter().filter_map(|n| ini.get(&format!("Plan/{n}"), "Last complete backup")).map(kconfig_time).max().unwrap_or(0);
    if backup.last == 0 {
        backup.level = "warn".into();
        backup.summary = "Eingerichtet, aber noch keine Sicherung gelaufen.".into();
    } else {
        // nach Kalendertagen, nicht nach vollen 24 Stunden: gestern Abend ist „gestern“
        let days = (now / 86_400).saturating_sub(backup.last / 86_400);
        let ago = match days {
            0 => "heute".to_string(),
            1 => "gestern".to_string(),
            n => format!("vor {n} Tagen"),
        };
        if days > 30 {
            backup.level = "warn".into();
            backup.summary = format!("Letzte Sicherung {ago} – das ist lange her.");
        } else {
            backup.level = "ok".into();
            backup.summary = format!("Letzte Sicherung {ago}.");
        }
    }
    backup
}

fn read_backup(places: &Places, config: &Path, now: u64) -> Backup {
    if !places.at("/usr/bin/kup-daemon").is_file() {
        return Backup::default();
    }
    parse_backup(&std::fs::read_to_string(config.join("kuprc")).unwrap_or_default(), now)
}

// ---------------------------------------------------------------------------------------------- Zusammen

fn rank(level: &str) -> u8 {
    match level {
        "bad" => 2,
        "warn" => 1,
        _ => 0,
    }
}

fn worst_of<'a>(levels: impl IntoIterator<Item = &'a str>) -> String {
    let mut seen = false;
    let mut known = false;
    let mut worst = 0u8;
    for level in levels {
        seen = true;
        known |= matches!(level, "ok" | "warn" | "bad");
        worst = worst.max(rank(level));
    }
    match (seen, known, worst) {
        (false, _, _) => String::new(),
        (_, false, _) => "unknown".into(),
        (_, _, w) => ["ok", "warn", "bad"][w as usize].into(),
    }
}

fn judge(health: &mut Health) {
    let mut findings: Vec<(u8, &str, String)> = Vec::new();
    let mut note = |level: &str, area: &'static str, text: String| {
        if rank(level) > 0 {
            findings.push((rank(level), area, text));
        }
    };
    for d in &health.disks {
        note(&d.level, "platten", format!("{}: {}", d.name, d.summary));
    }
    for f in &health.filesystems {
        if f.errors > 0 {
            note("bad", "dateisystem", format!("Das Dateisystem „{}“ hat Fehler gezählt ({}) – Daten sichern und die Platte prüfen.", f.name, f.counters.join(", ")));
        }
    }
    if health.scrub.result == "errors" {
        note("bad", "dateisystem", format!("Der letzte Prüflauf des Dateisystems hat Fehler gefunden ({}).", health.scrub.detail));
    }
    // Im Live-System liegt „/“ im Arbeitsspeicher, und gescheiterte Dienste (etwa für das virtuelle CD-Laufwerk einer
    // VM) betreffen den Rechner nicht. Eine Platte, die ausfällt, ist dagegen gerade vor dem Installieren wichtig.
    for s in &health.space {
        note(&s.level, "platz", format!("{}: {}", s.label, s.hint));
    }
    match health.failed.len() {
        _ if health.live => {}
        0 => {}
        1 => note("warn", "dienste", format!("Ein Dienst ist gescheitert: {}.", health.failed[0].unit)),
        n => note("warn", "dienste", format!("{n} Dienste sind gescheitert: {}.", health.failed.iter().take(4).map(|f| f.unit.as_str()).collect::<Vec<_>>().join(", "))),
    }
    if health.snapshot_cleanup == "aus" && !health.live {
        note("warn", "snapshots", "Die Snapshots werden nicht von selbst aufgeräumt – „sudo mikos-apply“ in der Konsole schaltet das Aufräumen ein.".into());
    }
    findings.sort_by_key(|f| std::cmp::Reverse(f.0));
    // je Bereich
    let disks: Vec<&str> = health.disks.iter().map(|d| d.level.as_str()).collect();
    health.areas.disks = if disks.is_empty() && !health.notes.is_empty() { "unknown".into() } else { worst_of(disks) };
    let fs_bad = health.filesystems.iter().any(|f| f.errors > 0) || health.scrub.result == "errors";
    health.areas.filesystem = if fs_bad {
        "bad".into()
    } else if health.filesystems.is_empty() && !health.scrub.available {
        String::new()
    } else {
        "ok".into()
    };
    health.areas.space = worst_of(health.space.iter().map(|s| s.level.as_str()));
    health.areas.services = if health.failed.is_empty() { "ok".into() } else if health.live { "unknown".into() } else { "warn".into() };
    health.areas.backup = match health.backup.level.as_str() {
        _ if !health.backup.available => String::new(),
        "none" => "unknown".into(),
        level => level.into(),
    };
    let worst = findings.first().map_or(0, |f| f.0);
    // Nichts fällt auf, aber etwas ließ sich nicht lesen: Dann ist „In Ordnung“ nicht belegt.
    let unread = !health.notes.is_empty();
    health.level = if worst == 0 && (unread || health.live) { "unknown".into() } else { ["ok", "warn", "bad"][worst as usize].to_string() };
    health.summary = match (worst, findings.len()) {
        (0, _) if health.live => "Live-System".into(),
        (0, _) if unread => "Nicht alles lesbar".into(),
        (0, _) => "In Ordnung".into(),
        (2, _) => "Handeln nötig".into(),
        (_, 1) => "1 Hinweis".into(),
        (_, n) => format!("{n} Hinweise"),
    };
    health.findings = findings
        .into_iter()
        .map(|(rank, area, text)| Finding { level: if rank == 2 { "bad" } else { "warn" }.into(), area: area.into(), text })
        .collect();
}

/// Liest alles. `esp`: wo die EFI-Partition eingehängt ist (bei MikOS `/boot`); `config`: der Ordner mit den
/// Einstellungen des Benutzers (`~/.config`).
pub fn read(runner: &mut dyn Runner, places: &Places, esp: &str, config: &Path, now: u64) -> Health {
    let mut notes = Vec::new();
    let live = places.live();
    let mut health = Health {
        live,
        disks: read_disks(runner, &mut notes),
        filesystems: read_filesystems(places),
        scrub: read_scrub(runner, places),
        space: if live { Vec::new() } else { read_space(runner, esp) },
        failed: read_failed(runner),
        snapshot_cleanup: read_snapshot_cleanup(places),
        backup: read_backup(places, config, now),
        ..Health::default()
    };
    health.notes = notes;
    judge(&mut health);
    health
}

impl Health {
    /// Was der Update-Hinweis in der Taskleiste meldet (seit 0.42): das Schwerste an Platten, Dateisystem und Platz.
    /// Gescheiterte Dienste nicht – sie sind oft harmlos und stehen in MikOS Cockpit.
    pub fn alarm(&self) -> Option<&Finding> {
        self.findings.iter().find(|f| f.area != "dienste" && f.area != "snapshots")
    }

    /// Als JSON für die Oberfläche.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    /// Als Text (`mikos-cockpit --zustand`).
    pub fn text(&self) -> String {
        let mut out = vec![format!("Zustand:         {}", self.summary)];
        for d in &self.disks {
            out.push(format!("Platte:          {} ({}) – {}{}", d.name, human(d.size), d.summary, if d.details.is_empty() { String::new() } else { format!(" [{}]", d.details.join(", ")) }));
        }
        for f in &self.filesystems {
            out.push(format!("Dateisystem:     {} – {}", f.name, if f.errors == 0 { "keine Fehler gezählt".to_string() } else { f.counters.join(", ") }));
        }
        if self.scrub.available {
            out.push(format!(
                "Prüflauf:        {}{}",
                if self.scrub.timer { "monatlich" } else { "kein Zeitplan" },
                match self.scrub.result.as_str() {
                    "ok" => ", zuletzt ohne Fehler".to_string(),
                    "errors" => format!(", zuletzt mit Fehlern ({})", self.scrub.detail),
                    _ => ", noch kein Ergebnis im Journal".to_string(),
                }
            ));
        }
        for s in &self.space {
            out.push(format!("Platz:           {} – {} frei von {}", s.mount, human(s.free), human(s.size)));
        }
        out.push(format!("Dienste:         {}", if self.failed.is_empty() { "keiner gescheitert".to_string() } else { self.failed.iter().map(|f| f.unit.as_str()).collect::<Vec<_>>().join(", ") }));
        match self.snapshot_cleanup.as_str() {
            "an" => out.push("Snapshots:       werden von selbst aufgeräumt".to_string()),
            "aus" => out.push("Snapshots:       werden nicht aufgeräumt (snapper-cleanup.timer ist aus)".to_string()),
            _ => {}
        }
        if self.backup.available {
            out.push(format!("Sicherung:       {}", self.backup.summary));
        }
        for n in &self.notes {
            out.push(format!("Nicht lesbar:    {n}"));
        }
        out.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Output;
    use std::path::PathBuf;

    /// `udisksctl dump` aus der Probe in QEMU (18.12.2026, udisks 2.12.1), gekürzt: eine SATA-Platte, die noch
    /// nicht ausgelesen ist, eine NVMe-Platte und die Platte des Systems ohne Selbstauskunft.
    const DUMP: &str = "/org/freedesktop/UDisks2/Manager:
  org.freedesktop.UDisks2.Manager:
    SupportedFilesystems:       ext2
                                ext3
    Version:                    2.12.1

/org/freedesktop/UDisks2/block_devices/nvme0n1:
  org.freedesktop.UDisks2.Block:
    Device:                     /dev/nvme0n1
    Size:                       1073741824

/org/freedesktop/UDisks2/drives/QEMU_HARDDISK_QM00003:
  org.freedesktop.UDisks2.Drive:
    ConnectionBus:              
    MediaRemovable:             false
    Model:                      QEMU HARDDISK
    Optical:                    false
    Removable:                  false
    Size:                       1073741824
  org.freedesktop.UDisks2.Drive.Ata:
    SmartEnabled:                               true
    SmartFailing:                               false
    SmartNumAttributesFailing:                  -1
    SmartNumBadSectors:                         -1
    SmartPowerOnSeconds:                        0
    SmartSupported:                             true
    SmartTemperature:                           0.0
    SmartUpdated:                               0

/org/freedesktop/UDisks2/drives/QEMU_NVMe_Ctrl_MIKOS0001:
  org.freedesktop.UDisks2.Drive:
    Model:                      QEMU NVMe Ctrl
    Optical:                    false
    Removable:                  false
    Size:                       1073741824
  org.freedesktop.UDisks2.NVMe.Controller:
    SmartCriticalWarning:               
    SmartPowerOnHours:                  12345
    SmartTemperature:                   323
    SmartUpdated:                       1797613570
    State:                              live

/org/freedesktop/UDisks2/drives/VirtIO_Disk:
  org.freedesktop.UDisks2.Drive:
    ConnectionBus:              
    MediaRemovable:             false
    Model:                      VirtIO Disk
    Optical:                    false
    Removable:                  false
    Size:                       42949672960
";
    const ATTRIBUTES: &str = "a{sv} 14 \"avail_spare\" y 100 \"spare_thresh\" y 10 \"percent_used\" y 3 \"total_data_read\" t 2560000 \"media_errors\" t 0 \"temp_sensors\" aq 8 0 0 0 0 0 0 0 0 \"wctemp\" q 343\n";

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mikos-health-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("Ordner");
        dir
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel.trim_start_matches('/'));
        std::fs::create_dir_all(path.parent().expect("Ordner")).expect("Ordner");
        std::fs::write(path, text).expect("Datei");
    }

    /// Antwortet je nach Anfang des Aufrufs; alles andere ist „nicht installiert“.
    #[derive(Default)]
    struct Answers(Vec<(&'static str, i32, String)>, Vec<String>);
    impl Runner for Answers {
        fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
            let call = format!("{program} {}", args.join(" "));
            self.1.push(call.clone());
            match self.0.iter().find(|(start, _, _)| call.starts_with(start)) {
                Some((_, code, text)) => Ok(Output { code: *code, text: text.clone() }),
                None => Err(format!("„{program}“ ist nicht installiert")),
            }
        }
    }

    #[test]
    fn platten_aus_udisks() {
        let drives = parse_udisks(DUMP);
        assert_eq!(drives.iter().map(|(p, _)| p.rsplit('/').next().unwrap()).collect::<Vec<_>>(), ["QEMU_HARDDISK_QM00003", "QEMU_NVMe_Ctrl_MIKOS0001", "VirtIO_Disk"]);
        let nvme = disk_from(&drives[1].1, Some(ATTRIBUTES)).unwrap();
        assert_eq!((nvme.name.as_str(), nvme.kind.as_str(), nvme.level.as_str(), nvme.size), ("QEMU NVMe Ctrl", "nvme", "ok", 1_073_741_824));
        assert_eq!(nvme.details, ["12.345 Betriebsstunden", "50 °C", "3 % der Lebensdauer verbraucht"]);
        // SATA, noch nicht ausgelesen: keine Aussage, kein Alarm
        let ata = disk_from(&drives[0].1, None).unwrap();
        assert_eq!((ata.kind.as_str(), ata.level.as_str()), ("ata", "unknown"));
        assert!(ata.summary.contains("noch nicht ausgelesen"));
        // ohne Selbstauskunft, fest eingebaut: genannt, aber ohne Wertung
        let plain = disk_from(&drives[2].1, None).unwrap();
        assert_eq!((plain.kind.as_str(), plain.level.as_str(), plain.summary.as_str()), ("", "unknown", "Diese Platte gibt keine Selbstauskunft (SMART)."));
        assert_eq!(nvme_attribute(ATTRIBUTES, "percent_used"), Some(3));
        assert_eq!(nvme_attribute(ATTRIBUTES, "media_errors"), Some(0));
        assert_eq!(nvme_attribute(ATTRIBUTES, "gibt_es_nicht"), None);
    }

    #[test]
    fn platten_mit_warnungen() {
        let object = |extra: &str| parse_udisks(&DUMP.replace("    SmartCriticalWarning:               \n", extra)).remove(1).1;
        // kritische Warnung (auch über mehrere Zeilen)
        let d = disk_from(&object("    SmartCriticalWarning:               spare\n                                        readonly\n"), Some(ATTRIBUTES)).unwrap();
        assert_eq!(d.level, "bad");
        assert_eq!(d.summary, "Kritische Warnung: die Reserve ist aufgebraucht, die Platte ist nur noch lesbar – Daten sichern und die Platte ersetzen.");
        // Reserve unter der Schwelle, Medienfehler, Lebensdauer
        let plain = object("    SmartCriticalWarning:               \n");
        assert_eq!(disk_from(&plain, Some(&ATTRIBUTES.replace("\"avail_spare\" y 100", "\"avail_spare\" y 5"))).unwrap().level, "bad");
        let d = disk_from(&plain, Some(&ATTRIBUTES.replace("\"media_errors\" t 0", "\"media_errors\" t 4"))).unwrap();
        assert_eq!((d.level.as_str(), d.summary.as_str()), ("warn", "4 Medienfehler gezählt – im Auge behalten und die Daten sichern."));
        assert_eq!(disk_from(&plain, Some(&ATTRIBUTES.replace("\"percent_used\" y 3", "\"percent_used\" y 97"))).unwrap().level, "warn");
        // SATA: ausgelesen und in Ordnung, defekte Sektoren, Ausfall droht
        let ata = |changes: &[(&str, &str)]| {
            let mut text = DUMP.replace("SmartUpdated:                               0", "SmartUpdated:                               1797613570").replace("SmartPowerOnSeconds:                        0", "SmartPowerOnSeconds:                        7200").replace("SmartTemperature:                           0.0", "SmartTemperature:                           308.15");
            for (from, to) in changes {
                text = text.replace(from, to);
            }
            disk_from(&parse_udisks(&text).remove(0).1, None).unwrap()
        };
        let d = ata(&[]);
        assert_eq!((d.level.as_str(), d.details.as_slice()), ("ok", &["2 Betriebsstunden".to_string(), "35 °C".to_string()][..]));
        let d = ata(&[("SmartNumBadSectors:                         -1", "SmartNumBadSectors:                         8")]);
        assert_eq!((d.level.as_str(), d.summary.as_str()), ("warn", "8 defekte Sektoren – im Auge behalten und die Daten sichern."));
        assert_eq!(ata(&[("SmartFailing:                               false", "SmartFailing:                               true")]).level, "bad");
        // ein USB-Stick ohne Selbstauskunft erscheint nicht, ein leerer Kartenleser auch nicht
        let stick = DUMP.replace("    Model:                      VirtIO Disk\n    Optical:                    false\n    Removable:                  false", "    Model:                      Stick\n    Optical:                    false\n    Removable:                  true");
        assert!(disk_from(&parse_udisks(&stick).remove(2).1, None).is_none());
        let leer = DUMP.replace("    Size:                       42949672960", "    Size:                       0");
        assert!(disk_from(&parse_udisks(&leer).remove(2).1, None).is_none());
    }

    #[test]
    fn pruef_lauf_zeitplan_und_ergebnis() {
        let units = format!("Id={SCRUB_TIMER}\nLoadState=loaded\nUnitFileState=enabled\nActiveState=active\nNextElapseUSecRealtime=@1799000000\n\nId={SCRUB_SERVICE}\nLoadState=loaded\nUnitFileState=static\nActiveState=inactive\nNextElapseUSecRealtime=\n");
        let s = parse_scrub_units(&units);
        assert_eq!((s.timer, s.running, s.next), (true, false, 1_799_000_000));
        let s = parse_scrub_units(&units.replace("UnitFileState=enabled\nActiveState=active", "UnitFileState=disabled\nActiveState=inactive").replace("ActiveState=inactive\nNextElapseUSecRealtime=\n", "ActiveState=activating\nNextElapseUSecRealtime=\n"));
        assert_eq!((s.timer, s.running), (false, true));
        let journal = "1797613572.123456 mikos btrfs[812]: Error summary:    no errors found\n1797700000.000001 mikos btrfs[900]: Error summary:    csum=2\n";
        assert_eq!(parse_scrub_journal(journal), (1_797_700_000, "errors".to_string(), "csum=2".to_string()));
        assert_eq!(parse_scrub_journal("1797613572.123456 mikos btrfs[812]: Error summary:    no errors found\n"), (1_797_613_572, "ok".to_string(), "no errors found".to_string()));
        assert_eq!(parse_scrub_journal("-- No entries --\n"), (0, String::new(), String::new()));
    }

    #[test]
    fn platz_dienste_und_sicherung() {
        let df = parse_df("   1B-blocks       Used       Avail Mounted on\n40801120256 7853854720 32375386112 /\n 2143272960 1356214272   787058688 /boot\n");
        assert_eq!(df, [(40_801_120_256, 7_853_854_720, 32_375_386_112, "/".to_string()), (2_143_272_960, 1_356_214_272, 787_058_688, "/boot".to_string())]);
        let failed = parse_failed(r#"[{"unit":"mikos-probe-scheitert.service","load":"loaded","active":"failed","sub":"failed","description":"/usr/bin/false"},{"unit":"böse name.service","description":"x"}]"#, false);
        assert_eq!(failed, [Failed { unit: "mikos-probe-scheitert.service".into(), description: "/usr/bin/false".into(), user: false }]);
        assert!(parse_failed("[]", true).is_empty() && parse_failed("kein JSON", true).is_empty());
        // Sicherung: nicht eingerichtet, eingerichtet ohne Lauf, frisch, lange her
        let now = 1_797_613_404; // 18.12.2026
        let none = parse_backup("", now);
        assert_eq!((none.level.as_str(), none.configured), ("none", false));
        let rc = |last: &str| format!("[Kup settings]\nBackups enabled=true\nNumber of backups=2\n\n[Plan/1]\nDescription=Dokumente\n{last}\n[Plan/2]\nDescription=Bilder\nLast complete backup=2026,11,1,8,0,0,0\n");
        let fresh = parse_backup(&rc("Last complete backup=2026,12,17,20,15,0,0"), now);
        assert_eq!((fresh.level.as_str(), fresh.plans, fresh.summary.as_str()), ("ok", 2, "Letzte Sicherung gestern."));
        let old = parse_backup(&rc("").replace("2026,11,1", "2026,10,1"), now);
        assert_eq!((old.level.as_str(), old.summary.as_str()), ("warn", "Letzte Sicherung vor 78 Tagen – das ist lange her."));
        let never = parse_backup("[Kup settings]\nBackups enabled=true\nNumber of backups=1\n", now);
        assert_eq!((never.level.as_str(), never.summary.as_str()), ("warn", "Eingerichtet, aber noch keine Sicherung gelaufen."));
        assert_eq!(parse_backup("[Kup settings]\nBackups enabled=false\nNumber of backups=1\n", now).level, "none");
        // ohne Angabe der Zahl zählen die Abschnitte; eine genannte Zahl geht vor (ein übrig gebliebener Abschnitt zählt nicht)
        let by_groups = parse_backup("[Kup settings]\nBackups enabled=true\n\n[Plan/1]\nLast complete backup=2026,12,17,20,15,0,0\n\n[Plan/2]\nDescription=Bilder\n", now);
        assert_eq!((by_groups.plans, by_groups.level.as_str()), (2, "ok"));
        let stale = parse_backup("[Kup settings]\nBackups enabled=true\nNumber of backups=1\n\n[Plan/1]\nDescription=A\n\n[Plan/2]\nLast complete backup=2026,12,17,20,15,0,0\n", now);
        assert_eq!((stale.plans, stale.last), (1, 0));
        assert_eq!(parse_backup("[Kup settings]\nBackups enabled=true\n", now).level, "none");
        assert_eq!(kconfig_time("2026-12-18T17:03:24"), 1_797_613_404);
        assert_eq!(kconfig_time("2026,12,18,17,3,24,0"), 1_797_613_404);
        assert_eq!((kconfig_time(""), kconfig_time("gestern"), kconfig_time("1999,1,1")), (0, 0, 0));
    }

    #[test]
    fn liest_alles_und_urteilt() {
        let root = tmp("alles");
        let uuid = "32c9ee1e-c616-4061-b5cb-7c251aa2243f";
        write(&root, &format!("sys/fs/btrfs/{uuid}/label"), "\n");
        write(&root, &format!("sys/fs/btrfs/{uuid}/devinfo/1/error_stats"), "write_errs 0\nread_errs 0\nflush_errs 0\ncorruption_errs 0\ngeneration_errs 0\n");
        write(&root, "sys/fs/btrfs/features/placeholder", "");
        write(&root, "usr/lib/systemd/system/btrfs-scrub@.service", "");
        write(&root, "usr/bin/kup-daemon", "");
        let config = root.join("home/.config");
        std::fs::create_dir_all(&config).unwrap();
        let places = Places::under(&root);
        let answers = || {
            Answers(
                vec![
                    ("udisksctl dump", 0, DUMP.to_string()),
                    ("busctl call org.freedesktop.UDisks2 /org/freedesktop/UDisks2/drives/QEMU_NVMe_Ctrl_MIKOS0001 org.freedesktop.UDisks2.NVMe.Controller SmartGetAttributes a{sv} 0", 0, ATTRIBUTES.to_string()),
                    ("systemctl show --timestamp=unix", 0, format!("Id={SCRUB_TIMER}\nLoadState=loaded\nUnitFileState=disabled\nActiveState=inactive\nNextElapseUSecRealtime=\n\nId={SCRUB_SERVICE}\nActiveState=inactive\n")),
                    ("journalctl --unit btrfs-scrub@-.service", 0, "1797613572.123456 mikos btrfs[812]: Error summary:    no errors found\n".to_string()),
                    ("df -B1 --output=size,used,avail,target / /boot", 0, "1B-blocks Used Avail Mounted on\n40801120256 7853854720 32375386112 /\n2143272960 1356214272 787058688 /boot\n".to_string()),
                    ("systemctl list-units --failed", 0, "[]".to_string()),
                    ("systemctl --user list-units --failed", 0, "[]".to_string()),
                ],
                Vec::new(),
            )
        };
        let mut runner = answers();
        let h = read(&mut runner, &places, "/boot", &config, 1_797_613_404);
        assert_eq!((h.level.as_str(), h.summary.as_str()), ("ok", "In Ordnung"));
        assert!(h.findings.is_empty() && h.notes.is_empty());
        assert_eq!(h.disks.iter().map(|d| (d.name.as_str(), d.level.as_str())).collect::<Vec<_>>(), [("QEMU HARDDISK", "unknown"), ("QEMU NVMe Ctrl", "ok"), ("VirtIO Disk", "unknown")]);
        assert_eq!(h.filesystems, [Filesystem { name: "Btrfs 32c9ee1e".into(), errors: 0, counters: Vec::new() }]);
        assert_eq!((h.scrub.available, h.scrub.timer, h.scrub.last, h.scrub.result.as_str()), (true, false, 1_797_613_572, "ok"));
        assert_eq!(h.space.iter().map(|s| (s.mount.as_str(), s.level.as_str())).collect::<Vec<_>>(), [("/", "ok"), ("/boot", "ok")]);
        assert_eq!((h.backup.available, h.backup.level.as_str()), (true, "none"));
        // nur eine Abfrage über busctl (für die NVMe-Platte), alles ohne pkexec
        assert_eq!(runner.1.iter().filter(|c| c.starts_with("busctl ")).count(), 1);
        assert!(runner.1.iter().all(|c| !c.starts_with("pkexec")));
        let text = h.text();
        assert!(text.contains("Zustand:         In Ordnung") && text.contains("Prüflauf:        kein Zeitplan, zuletzt ohne Fehler") && text.contains("Dienste:         keiner gescheitert"), "{text}");
        // im Live-System des ISO: kein Urteil über Platz und Dienste; `/run/archiso` allein macht noch keines
        std::fs::create_dir_all(root.join("run/archiso")).unwrap();
        assert!(!places.live());
        std::fs::create_dir_all(root.join("run/archiso/cowspace")).unwrap();
        let mut runner = answers();
        runner.0.retain(|(start, _, _)| *start != "systemctl list-units --failed");
        runner.0.push(("systemctl list-units --failed", 0, r#"[{"unit":"systemd-loop@sr0.service","description":"Loop"}]"#.to_string()));
        let h = read(&mut runner, &places, "/", &config, 1_797_613_404);
        assert_eq!((h.live, h.level.as_str(), h.summary.as_str(), h.areas.services.as_str()), (true, "unknown", "Live-System", "unknown"));
        assert!(h.findings.is_empty() && h.space.is_empty() && h.failed.len() == 1);
        assert!(runner.1.iter().all(|c| !c.starts_with("df ")));
        // eine Platte mit Fehlern meldet sich auch dort
        let mut sick = Health { live: true, disks: vec![Disk { name: "Alt".into(), level: "bad".into(), summary: "Ausfall droht".into(), ..Disk::default() }], ..Health::default() };
        judge(&mut sick);
        assert_eq!((sick.level.as_str(), sick.findings.len()), ("bad", 1));
        std::fs::remove_dir_all(root.join("run/archiso")).unwrap();
        // Fehler im Dateisystem, volle EFI-Partition, ein gescheiterter Dienst: das Schlimmste zuerst
        write(&root, &format!("sys/fs/btrfs/{uuid}/devinfo/1/error_stats"), "write_errs 0\nread_errs 1\nflush_errs 0\ncorruption_errs 2\ngeneration_errs 0\n");
        let mut runner = answers();
        runner.0.retain(|(start, _, _)| !start.starts_with("df ") && *start != "systemctl list-units --failed");
        runner.0.push(("df -B1", 0, "x\n40801120256 7853854720 32375386112 /\n2143272960 1900000000 243272960 /boot\n".to_string()));
        runner.0.push(("systemctl list-units --failed", 0, r#"[{"unit":"cups.service","description":"CUPS Scheduler"}]"#.to_string()));
        let h = read(&mut runner, &places, "/boot", &config, 1_797_613_404);
        assert_eq!((h.level.as_str(), h.summary.as_str()), ("bad", "Handeln nötig"));
        assert_eq!(h.findings.len(), 3);
        assert_eq!(h.findings[0].text, "Das Dateisystem „Btrfs 32c9ee1e“ hat Fehler gezählt (beschädigte Daten (Prüfsumme falsch) 2, Lesefehler 1) – Daten sichern und die Platte prüfen.");
        assert!(h.findings[1].text.starts_with("EFI-Partition") && h.findings[1].text.contains("Über 85 % belegt") && h.findings[1].level == "warn");
        assert_eq!(h.findings[2].text, "Ein Dienst ist gescheitert: cups.service.");
        assert_eq!((h.findings[0].level.as_str(), h.areas.filesystem.as_str(), h.areas.space.as_str(), h.areas.services.as_str()), ("bad", "bad", "warn", "warn"));
        // ohne udisks (und ohne die Fehler oben): ein Hinweis, kein Absturz
        write(&root, &format!("sys/fs/btrfs/{uuid}/devinfo/1/error_stats"), "write_errs 0\nread_errs 0\nflush_errs 0\ncorruption_errs 0\ngeneration_errs 0\n");
        let mut runner = Answers::default();
        let h = read(&mut runner, &places, "/boot", &config, 1_797_613_404);
        assert!(h.disks.is_empty() && h.notes == ["Die Platten ließen sich nicht abfragen (udisks2 antwortet nicht)."]);
        // dann ist „In Ordnung“ nicht belegt
        assert_eq!((h.level.as_str(), h.summary.as_str(), h.areas.disks.as_str()), ("unknown", "Nicht alles lesbar", "unknown"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn drkonqi_in_der_zeitgrenze_ist_kein_befund() {
        const PICKUP: &str = r#"[{"unit":"drkonqi-coredump-pickup.service","description":"Consume pending crashes using DrKonqi"}]"#;
        let answers = |user: &str, result: &str| {
            Answers(
                vec![
                    ("systemctl list-units --failed", 0, "[]".to_string()),
                    ("systemctl --user list-units --failed", 0, user.to_string()),
                    ("systemctl --user show --property=Result --value -- drkonqi-coredump-pickup.service", 0, format!("{result}\n")),
                ],
                Vec::new(),
            )
        };
        // in die Zeitgrenze gelaufen (so stand es am 26.12.2026 auf Mikes Rechner): kein gescheiterter Dienst
        let mut runner = answers(PICKUP, "timeout");
        assert!(read_failed(&mut runner).is_empty());
        // wirklich gescheitert: bleibt stehen
        for result in ["exit-code", "signal", "core-dump", ""] {
            let mut runner = answers(PICKUP, result);
            assert_eq!(read_failed(&mut runner).len(), 1, "{result}");
        }
        // die Frage ließ sich nicht stellen: bleibt stehen
        let mut runner = answers(PICKUP, "timeout");
        runner.0.pop();
        assert_eq!(read_failed(&mut runner).len(), 1);
        // ein anderer Dienst der Sitzung daneben zählt weiter, und gefragt wird nur nach diesem einen
        let both = r#"[{"unit":"drkonqi-coredump-pickup.service","description":"x"},{"unit":"kup-daemon.service","description":"y"}]"#;
        let mut runner = answers(both, "timeout");
        assert_eq!(read_failed(&mut runner).iter().map(|f| f.unit.as_str()).collect::<Vec<_>>(), ["kup-daemon.service"]);
        assert_eq!(runner.1.iter().filter(|c| c.contains(" show ")).count(), 1);
        // derselbe Name unter den Diensten des Systems: zählt, ohne Nachfrage
        let mut runner = Answers(vec![("systemctl list-units --failed", 0, PICKUP.to_string()), ("systemctl --user list-units --failed", 0, "[]".to_string())], Vec::new());
        assert_eq!(read_failed(&mut runner).len(), 1);
        assert!(runner.1.iter().all(|c| !c.contains(" show ")));
        // nichts gescheitert: keine Nachfrage
        let mut runner = answers("[]", "timeout");
        assert!(read_failed(&mut runner).is_empty() && runner.1.len() == 2);
    }

    #[test]
    fn snapshots_ohne_aufraeumen_fallen_auf() {
        let root = tmp("snapshots");
        let places = Places::under(&root);
        // snapper nicht eingerichtet: keine Aussage
        assert_eq!(read_snapshot_cleanup(&places), "");
        write(&root, "etc/snapper/configs/root", "TIMELINE_CREATE=\"no\"\n");
        assert_eq!(read_snapshot_cleanup(&places), "aus");
        let mut health = Health { snapshot_cleanup: "aus".into(), ..Health::default() };
        judge(&mut health);
        assert_eq!((health.level.as_str(), health.summary.as_str()), ("warn", "1 Hinweis"));
        assert_eq!(health.findings[0].area, "snapshots");
        assert!(health.findings[0].text.contains("nicht von selbst aufgeräumt") && health.text().contains("Snapshots:       werden nicht aufgeräumt"));
        // nichts für die Taskleiste
        assert!(health.alarm().is_none());
        // im Live-System des ISO kein Hinweis
        let mut live = Health { live: true, snapshot_cleanup: "aus".into(), ..Health::default() };
        judge(&mut live);
        assert!(live.findings.is_empty());
        // eingeschaltet (der Verweis von „systemctl enable“; wohin er zeigt, spielt keine Rolle)
        std::fs::create_dir_all(root.join("etc/systemd/system/timers.target.wants")).unwrap();
        std::os::unix::fs::symlink("/usr/lib/systemd/system/snapper-cleanup.timer", root.join("etc/systemd/system/timers.target.wants/snapper-cleanup.timer")).unwrap();
        assert_eq!(read_snapshot_cleanup(&places), "an");
        let mut health = Health { snapshot_cleanup: "an".into(), ..Health::default() };
        judge(&mut health);
        assert!(health.findings.is_empty() && health.text().contains("Snapshots:       werden von selbst aufgeräumt"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
