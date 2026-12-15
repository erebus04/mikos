//! System, nur lesend: Kernel, Grafik und Treiber, Aufräumen, Stand der Aktualisierungen.
//!
//! Gelesen wird aus `/proc`, `/sys`, `/usr/lib/modules`, dem Paket-Zwischenspeicher
//! und dem Protokoll von pacman, dazu aus der Paketdatenbank (`pacman -Q`, `-Qdtq`, `-Qi`) und – wenn
//! der Benutzer sie lesen darf – die Liste der Snapshots (`snapper list`). Nichts hier ändert das
//! System. Die Suche nach Aktualisierungen (`checkupdates`) läuft nur auf Wunsch, weil sie das Netz
//! braucht und dauert.
//!
//! Seit 0.13 lassen sich von hier aus auch Dinge ändern – nur über zwei fest eingebaute Werkzeuge,
//! die die App über pkexec aufruft (`helper/` im Quelltext, installiert unter
//! `/usr/lib/mikos-cockpit`): `snapshots-lesen` (ohne Passwort, nur lesen) und `system-aendern`
//! (Passwort eines Verwalters). Jeder Eingriff wird erst als [`Plan`] gezeigt, dann ausgeführt.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{BufRead, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::defaults::Defaults;
use crate::packages::valid_package;
use crate::run::{trusted_tool, Runner};

/// Wo gelesen wird: im laufenden System unter `/`. Für Tests und Bildschirmfotos lassen sich die
/// Dateien unter einem anderen Ordner nachstellen (`DESKTOP_STUDIO_SYSTEM_ROOT`); die Befehle
/// (pacman, snapper) fragen dann trotzdem das echte System – im Paketbau stehen dafür Attrappen im Pfad.
#[derive(Debug, Clone)]
pub struct Places {
    root: PathBuf,
}

impl Places {
    /// Das laufende System (oder der nachgestellte Ordner aus `DESKTOP_STUDIO_SYSTEM_ROOT`).
    pub fn system() -> Self {
        let root = std::env::var_os("DESKTOP_STUDIO_SYSTEM_ROOT").map(PathBuf::from).filter(|p| p.is_absolute());
        Self { root: root.unwrap_or_else(|| PathBuf::from("/")) }
    }

    /// Alle Orte unter diesem Ordner.
    pub fn under(root: &Path) -> Self {
        Self { root: root.to_path_buf() }
    }

    pub(crate) fn at(&self, absolute: &str) -> PathBuf {
        self.root.join(absolute.trim_start_matches('/'))
    }
}

// --- Ergebnis --------------------------------------------------------------------------------

/// Ein installierter Kernel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Kernel {
    /// Paketname, etwa `linux` (im JSON `name`)
    #[serde(rename = "name")]
    pub package: String,
    /// Fassung laut Paketdatenbank, leer wenn unbekannt
    pub version: String,
    /// Kernel-Release (der Ordner unter `/usr/lib/modules`)
    pub release: String,
    /// Läuft gerade dieser Kernel?
    pub running: bool,
    /// Ein Kernel mit Langzeitpflege (LTS)?
    pub lts: bool,
    /// `standard` (linux), `lts` (linux-lts), `lqx` (linux-lqx) oder leer für andere Kernel
    pub kind: String,
    /// Lässt er sich hier entfernen? Nur Standard und LTS, nie der laufende, nie der letzte.
    pub removable: bool,
    /// Steht er im Bootmenü (Limine) unter dem Eintrag dieses Systems?
    pub in_boot_menu: bool,
    /// Startet Limine ihn ohne Wahl (fester Standard-Kernel)?
    pub boot_default: bool,
}

/// Die Kernel.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Kernels {
    /// Release des laufenden Kernels
    pub running: String,
    /// die installierten, der laufende zuerst
    pub installed: Vec<Kernel>,
    /// Der laufende Kernel ist nicht mehr installiert (nach einem Kernel-Update): Neustart nötig.
    pub reboot: bool,
    /// Ist ein LTS-Kernel installiert (als Reserve)?
    pub lts: bool,
    /// Was sich installieren ließe, in dieser Reihenfolge: LTS (Reserve), Standard, Liquorix
    pub offer: Vec<KernelOffer>,
    /// Steht die Paketquelle von Liquorix in /etc/pacman.conf?
    pub liquorix_source: bool,
    /// … und zwar von MikOS Cockpit eingetragen (nur dann trägt die Seite sie auch wieder aus)
    pub liquorix_ours: bool,
    /// Von MikOS Cockpit eingetragen, aber kein Liquorix-Kernel mehr da: austragen anbieten
    pub liquorix_leftover: bool,
}

/// Ein Kernel, den die Seite zum Installieren anbietet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KernelOffer {
    /// `standard`, `lts` oder `lqx`
    pub kind: String,
    /// Paketname
    pub package: String,
    /// Bezeichnung für den Knopf
    pub label: String,
    /// Was ihn ausmacht, in einem Satz
    pub hint: String,
}

/// Ein Paket und seine installierte Fassung (leer: nicht installiert).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Package {
    /// Paketname
    pub name: String,
    /// installierte Fassung, leer wenn es fehlt
    pub version: String,
}

/// Eine Grafikkarte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gpu {
    /// PCI-Adresse, etwa `0000:03:00.0`
    pub slot: String,
    /// Hersteller, kurz
    pub vendor: String,
    /// Bezeichnung laut `pci.ids`, sonst die Kennungen
    pub name: String,
    /// Hersteller- und Gerätekennung, etwa `1002:73bf`
    pub ids: String,
    /// Treiber im Kernel, leer wenn keiner geladen ist
    pub driver: String,
    /// die Karte, mit der der Rechner startet
    pub primary: bool,
    /// die Hardware-Regel, nach der sich die Pakete richten (`grafik-intel`, `grafik-nvidia`,
    /// `vm-vmware` …; leer, wenn keine passt)
    pub profile: String,
    /// Sind alle Pakete dafür installiert?
    pub profile_installed: bool,
    /// die wichtigsten Pakete für diese Karte und ob sie installiert sind
    pub packages: Vec<Package>,
}

/// Ein Gerät ohne Treiber im Kernel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// PCI-Adresse
    pub slot: String,
    /// Art: Netzwerk, Grafik, WLAN, Audio
    pub kind: String,
    /// Hersteller und Bezeichnung
    pub name: String,
    /// Kennungen
    pub ids: String,
}

/// Grafik und Treiber.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Drivers {
    /// Grafikkarten
    pub gpus: Vec<Gpu>,
    /// Netzwerk-, Grafik-, WLAN- und Audiogeräte ohne Treiber
    pub unbound: Vec<Device>,
    /// Kernel, zu denen das NVIDIA-Modul fehlt (nur, wenn das System die fertigen Module je Kernel
    /// nutzt; mit DKMS gibt es das nicht)
    pub nvidia_missing: Vec<String>,
    /// Kernel (`standard`/`lts`), zu denen sich das NVIDIA-Modul nachinstallieren ließe (für
    /// Liquorix gibt es keins – dort geht NVIDIA nur über DKMS)
    pub nvidia_fix: Vec<String>,
}

/// Ein verwaistes Paket: als Abhängigkeit installiert, aber von keinem Paket mehr gebraucht.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Orphan {
    /// Paketname
    pub name: String,
    /// Fassung
    pub version: String,
    /// belegter Platz in Bytes
    pub size: u64,
    /// Beschreibung
    pub description: String,
}

/// Der Paket-Zwischenspeicher von pacman.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cache {
    /// die Ordner (`CacheDir` in `/etc/pacman.conf`)
    pub dirs: Vec<String>,
    /// Pakete darin
    pub files: usize,
    /// belegter Platz in Bytes
    pub bytes: u64,
    /// ältere Fassungen: mehr als drei je Paket (was `paccache -rk3` entfernen würde)
    pub old_files: usize,
    /// Platz dieser älteren Fassungen
    pub old_bytes: u64,
    /// übrige Fassungen von Paketen, die nicht mehr installiert sind (`paccache -ruk0`)
    pub gone_files: usize,
    /// Platz davon
    pub gone_bytes: u64,
    /// Räumt `paccache.timer` wöchentlich auf?
    pub timer: bool,
}

/// Ein Snapshot (seit 0.30 einzeln, für den Reiter „Snapshots“).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub number: u64,
    /// `single`, `pre` oder `post`
    pub kind: String,
    /// bei `post`: Nummer des zugehörigen `pre` (sonst 0)
    pub pre_number: u64,
    /// „TT.MM.JJJJ, HH:MM“
    pub date: String,
    pub description: String,
    /// Aufräum-Regel von snapper (`number`, `timeline` …); leer: bleibt, bis man ihn löscht
    pub cleanup: String,
    /// Woher er kommt, in einem Wort für die Liste: „Paketvorgang“, „MikOS Cockpit“, „von Hand“, „Zeitplan“ …
    pub origin: String,
    /// Lässt er sich im Bootmenü starten?
    pub in_menu: bool,
    /// Läuft das System gerade aus diesem Snapshot?
    pub booted: bool,
}

/// Die Snapshots (snapper, Konfiguration `root`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshots {
    /// die einzelnen Snapshots, jüngster zuerst
    pub items: Vec<Snapshot>,
    /// Nummer des Snapshots, aus dem das System gerade läuft (0: normaler Start)
    pub booted: u64,
    /// Ist das Werkzeug zum Zurückgehen da (`limine-snapper-restore`)?
    pub restore: bool,
    /// `ok`, `missing` (snapper fehlt), `denied` (nur root darf lesen) oder `error`
    pub state: String,
    /// Zahl der Snapshots
    pub count: usize,
    /// Zeitpunkt des ältesten, wie snapper ihn angibt
    pub oldest: String,
    /// Zeitpunkt des jüngsten
    pub newest: String,
    /// Meldung bei `error`
    pub note: String,
}

/// Aufräumen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cleanup {
    /// verwaiste Pakete
    pub orphans: Vec<Orphan>,
    /// ihr Platz zusammen
    pub orphans_bytes: u64,
    /// Zwischenspeicher
    pub cache: Cache,
    /// Snapshots
    pub snapshots: Snapshots,
}

/// Stand der Aktualisierungen laut Protokoll von pacman.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Updates {
    /// letzte vollständige Aktualisierung (`pacman -Syu`), Sekunden seit 1970; 0 = unbekannt
    pub last_upgrade: u64,
    /// derselbe Zeitpunkt, wie er im Protokoll steht (Ortszeit), etwa „10.12.2026, 12:34“
    pub last_upgrade_text: String,
    /// Zahl der Pakete, die dabei aktualisiert wurden
    pub last_upgrade_packages: usize,
}

/// Das Bootmenü (Limine), so weit die Seite es braucht.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Boot {
    /// `ok` (gelesen), `kein` (kein Limine) oder `unlesbar` (die Datei ließ sich nicht lesen)
    pub state: String,
    /// Pfad der limine.conf
    pub conf: String,
    /// Name des Eintrags dieses Systems (bei MikOS „MikOS“)
    pub os: String,
    /// die Kernel unter diesem Eintrag, in der Reihenfolge des Menüs (Paketnamen)
    pub kernels: Vec<String>,
    /// Wartezeit in Sekunden, wie sie in limine.conf steht (leer: nicht gesetzt)
    pub timeout: String,
    /// Startet Limine den zuletzt gewählten Eintrag (`remember_last_entry: yes`)?
    pub remember_last: bool,
    /// der Kernel, den Limine ohne Wahl startet, wenn es sich nichts merkt (leer: unklar)
    pub default_kernel: String,
    /// Lässt sich der Standard-Kernel hier festlegen? (Aufbau wie erwartet, Werkzeuge da)
    pub settable: bool,
    /// Warum nicht – oder was sonst auffällt
    pub note: String,
    /// BOOT_ORDER aus /etc/default/limine (leer: Vorgabe der Limine-Werkzeuge)
    pub boot_order: String,
    /// Nummern der Snapshots, die sich im Bootmenü starten lassen (Einträge unter „Snapshots“)
    pub snapshots: Vec<u64>,
}

/// Eine zusätzliche Paketquelle, die sich über die Seite einbinden lässt (feste Liste, seit 0.19).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceOffer {
    /// Kennung und Name des Abschnitts in pacman.conf (`chaotic-aur`)
    pub id: String,
    /// Name für die Anzeige
    pub name: String,
    /// was die Quelle ist
    pub about: String,
    /// was man vorher wissen sollte
    pub warning: String,
    /// Seite der Quelle
    pub url: String,
    /// steht in /etc/pacman.conf
    pub enabled: bool,
    /// von MikOS Cockpit eingetragen (dann lässt sie sich hier auch wieder austragen)
    pub ours: bool,
    /// Quelle von Arch Linux selbst (multilib) – keine fremde
    pub official: bool,
}

/// Paketquellen: was pacman kennt und was sich dazunehmen lässt.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sources {
    /// die Abschnitte in /etc/pacman.conf, in der Reihenfolge der Datei (vorn gewinnt)
    pub active: Vec<String>,
    /// die Quellen, die die Seite anbietet
    pub offers: Vec<SourceOffer>,
}

/// Alles zusammen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// Kernel
    pub kernels: Kernels,
    /// Bootmenü
    pub boot: Boot,
    /// Grafik und Treiber
    pub drivers: Drivers,
    /// Hardware: was für die Geräte zusätzlich gebraucht wird (Regeln, seit 0.18)
    pub hardware: crate::hardware::Hardware,
    /// Aufräumen
    pub cleanup: Cleanup,
    /// Paketquellen
    pub sources: Sources,
    /// Energie und Akku (seit 0.27)
    pub power: crate::power::Power,
    /// Aktualisierungen
    pub updates: Updates,
    /// Was sich nicht lesen ließ
    pub notes: Vec<String>,
    /// Was die Seite ändern kann
    pub can: Abilities,
    /// installierte Pakete (Name → Fassung), für die Pläne
    #[serde(skip)]
    pub installed: BTreeMap<String, String>,
}

/// Was die Seite ändern kann.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Abilities {
    /// Das Werkzeug für Änderungen ist da (`/usr/lib/mikos-cockpit/system-aendern`).
    pub change: bool,
    /// `paccache` ist da (pacman-contrib) – für das Aufräumen des Zwischenspeichers.
    pub paccache: bool,
    /// `flatpak` ist da – „Jetzt aktualisieren“ bringt dann auch die Flatpak-Apps auf Stand.
    pub flatpak: bool,
}

/// Die beiden Werkzeuge, die über pkexec laufen. Sie gehören zum Paket mikos-cockpit;
/// zum Testen nennen die Vorgaben einen anderen Ordner (`SYSTEM_TOOL_DIR`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tools {
    /// `snapshots-lesen`
    pub read: Option<PathBuf>,
    /// `system-aendern`
    pub change: Option<PathBuf>,
    /// `bootmenue-lesen`
    pub boot: Option<PathBuf>,
    /// die Hardware-Regeln neben den Werkzeugen (`hardware-regeln`, seit 0.18)
    pub rules: Option<PathBuf>,
}

/// Wo die Werkzeuge liegen.
pub const TOOL_DIR: &str = "/usr/lib/mikos-cockpit";

impl Tools {
    /// Die Werkzeuge, wenn sie da sind und sicher aussehen (nur für ihren Besitzer schreibbar).
    pub fn find(defaults: Option<&Defaults>) -> Self {
        let dir = PathBuf::from(defaults.and_then(|d| d.get("SYSTEM_TOOL_DIR")).unwrap_or(TOOL_DIR));
        let at = |name: &str| Some(dir.join(name)).filter(|p| trusted_tool(p));
        Self { read: at("snapshots-lesen"), change: at("system-aendern"), boot: at("bootmenue-lesen"), rules: at(crate::hardware::RULES_FILE) }
    }
}

/// Eine ausstehende Aktualisierung.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pending {
    /// Paketname
    pub name: String,
    /// installierte Fassung
    pub from: String,
    /// neue Fassung
    pub to: String,
}

// --- Lesen -----------------------------------------------------------------------------------

/// Liest den ganzen Stand.
pub fn read(runner: &mut dyn Runner, places: &Places, tools: &Tools) -> State {
    let mut notes = Vec::new();
    let installed = match runner.run("pacman", &["-Q".to_string()]) {
        Ok(out) if out.code == 0 => parse_installed(&out.text),
        Ok(out) => {
            notes.push(format!("Die Paketdatenbank ließ sich nicht lesen: {}", first_line(&out.text)));
            BTreeMap::new()
        }
        Err(e) => {
            notes.push(format!("Die Paketdatenbank ließ sich nicht lesen: {e}"));
            BTreeMap::new()
        }
    };
    let mut kernels = read_kernels(places, &installed);
    let conf = std::fs::read_to_string(places.at("/etc/pacman.conf")).unwrap_or_default();
    kernels.liquorix_source = conf.lines().any(|l| l.trim() == "[liquorix]");
    kernels.liquorix_ours = conf.lines().any(|l| l.starts_with(LIQUORIX_MARK));
    let rules = match tools.rules.as_ref().map(|p| std::fs::read_to_string(p).map_err(|e| e.to_string()).and_then(|t| crate::hardware::parse_rules(&t))) {
        Some(Ok(rules)) => Some(rules),
        Some(Err(e)) => {
            notes.push(format!("Die Hardware-Regeln ließen sich nicht lesen: {e}"));
            None
        }
        None => None,
    };
    let drivers = read_drivers(places, &installed, &kernels, rules.as_deref().unwrap_or_default());
    let kernel_names: Vec<String> = kernels.installed.iter().map(|k| k.package.clone()).collect();
    let hardware = crate::hardware::read(runner, places, rules.as_deref(), &installed, &kernel_names);
    let orphans = read_orphans(runner, &mut notes);
    let cleanup = Cleanup {
        orphans_bytes: orphans.iter().map(|o| o.size).sum(),
        orphans,
        cache: read_cache(places, &installed),
        snapshots: read_snapshots(runner, tools),
    };
    let updates = read_updates(&places.at("/var/log/pacman.log"));
    let can = Abilities {
        change: tools.change.is_some(),
        paccache: places.at("/usr/bin/paccache").is_file(),
        flatpak: places.at("/usr/bin/flatpak").is_file(),
    };
    let boot = read_boot(runner, places, tools);
    let mut cleanup = cleanup;
    cleanup.snapshots.booted = booted_snapshot(&std::fs::read_to_string(places.at("/proc/cmdline")).unwrap_or_default());
    cleanup.snapshots.restore = places.at("/usr/bin/limine-snapper-restore").is_file();
    for s in &mut cleanup.snapshots.items {
        s.in_menu = boot.snapshots.binary_search(&s.number).is_ok();
        s.booted = s.number == cleanup.snapshots.booted;
    }
    let sources = read_sources(&conf);
    let power = crate::power::read(places, &installed);
    let mut state = State { kernels, boot, drivers, hardware, cleanup, sources, power, updates, notes, can, installed };
    offers(&mut state);
    state
}

// --- Bootmenü (Limine) -----------------------------------------------------------------------

/// Ein Wert aus /etc/default/limine (die letzte Zeile gilt), ohne Anführungszeichen.
fn limine_setting(text: &str, name: &str) -> Option<String> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix(name)?.strip_prefix('=').map(|v| v.trim().trim_matches('"').trim().to_string()))
        .last()
}

/// Eine Zeile des Menüs, die einen Eintrag beginnt: Tiefe (Zahl der „/“) und Name (ohne „+“).
fn menu_entry(line: &str) -> Option<(usize, String)> {
    let line = line.trim();
    let depth = line.chars().take_while(|c| *c == '/').count();
    if depth == 0 {
        return None;
    }
    let name = line[depth..].strip_prefix('+').unwrap_or(&line[depth..]).trim();
    Some((depth, name.to_string()))
}

/// Liest das Bootmenü aus dem Text der limine.conf (oder der Ausgabe von `bootmenue-lesen`).
/// `target` ist TARGET_OS_NAME aus /etc/default/limine.
pub fn parse_boot(text: &str, target: Option<&str>) -> Boot {
    // alle Einträge in der Reihenfolge der Datei: (Tiefe, Name, oberer Eintrag, Kennung des Kernels)
    let mut entries: Vec<(usize, String, String, String)> = Vec::new();
    let mut top = String::new();
    let mut timeout = String::new();
    let mut default_entry = String::new();
    let mut remember = false;
    for raw in text.lines() {
        if let Some(v) = raw.strip_prefix("timeout:") {
            timeout = v.trim().to_string();
        } else if let Some(v) = raw.strip_prefix("default_entry:") {
            default_entry = v.trim().to_string();
        } else if let Some(v) = raw.strip_prefix("remember_last_entry:") {
            remember = v.trim() == "yes";
        } else if let Some((depth, name)) = menu_entry(raw) {
            if depth == 1 {
                top = name.clone();
            }
            entries.push((depth, name, top.clone(), String::new()));
        } else if let Some(id) = raw.trim().strip_prefix("comment: kernel-id=") {
            if let Some(last) = entries.last_mut() {
                if last.0 == 2 && last.3.is_empty() {
                    last.3 = id.trim().to_string();
                }
            }
        }
    }
    let os = target
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .or_else(|| entries.iter().find(|e| e.0 == 2 && !e.3.is_empty()).map(|e| e.2.clone()))
        .unwrap_or_default();
    let kernels: Vec<String> = entries.iter().filter(|e| e.0 == 2 && e.2 == os && !e.3.is_empty()).map(|e| e.3.clone()).collect();
    // ohne Wahl: default_entry als Nummer (gezählt über alle Einträge) oder als Pfad „MikOS/linux“
    let pointed = if let Ok(n) = default_entry.parse::<usize>() {
        entries.get(n.saturating_sub(1))
    } else if let Some((dir, name)) = default_entry.split_once('/') {
        entries.iter().find(|e| e.0 == 2 && e.2 == dir && e.1 == name)
    } else if default_entry.is_empty() {
        entries.first()
    } else {
        None
    };
    let default_kernel = pointed.filter(|e| e.0 == 2 && e.2 == os && !e.3.is_empty()).map(|e| e.3.clone()).unwrap_or_default();
    // Der erste Eintrag oben muss der aufgeklappte des Systems sein: dann ist Eintrag 2 sein erster Kernel.
    let first_top = text.lines().find(|l| menu_entry(l).is_some_and(|(d, _)| d == 1)).map(str::trim).unwrap_or("");
    let mut note = String::new();
    let mut settable = false;
    if kernels.is_empty() {
        note = format!("Im Bootmenü steht unter „{os}“ kein Kernel.");
    } else if first_top != format!("/+{os}") {
        note = format!("Das Bootmenü ist anders aufgebaut als erwartet (oben steht nicht der aufgeklappte Eintrag „{os}“).");
    } else {
        settable = true;
        if !remember && default_kernel.is_empty() {
            // kein Hindernis: Festlegen behebt es
            note = format!("Ohne Wahl startet kein Kernel dieses Systems (default_entry: {default_entry}).");
        }
    }
    // Einträge der Snapshots: dritte Ebene, „<Nummer> │ <Zeitpunkt>“
    let mut snapshots: Vec<u64> = entries
        .iter()
        .filter(|e| e.0 == 3 && e.2 == os)
        .filter_map(|e| {
            let digits: String = e.1.chars().take_while(char::is_ascii_digit).collect();
            let rest = &e.1[digits.len()..];
            (rest.is_empty() || rest.starts_with([' ', '│', '|'])).then(|| digits.parse().ok()).flatten()
        })
        .collect();
    snapshots.sort_unstable();
    snapshots.dedup();
    Boot {
        state: "ok".into(),
        os,
        snapshots,
        settable,
        kernels,
        timeout,
        remember_last: remember,
        default_kernel: if remember { String::new() } else { default_kernel },
        note,
        ..Boot::default()
    }
}

/// Liest das Bootmenü: limine.conf direkt, wenn der Benutzer sie lesen darf, sonst über das
/// Werkzeug `bootmenue-lesen` (pkexec, ohne Passwort).
fn read_boot(runner: &mut dyn Runner, places: &Places, tools: &Tools) -> Boot {
    let defaults = std::fs::read_to_string(places.at("/etc/default/limine")).ok();
    let setting = |name: &str| defaults.as_deref().and_then(|t| limine_setting(t, name)).filter(|v| !v.is_empty());
    let mut dirs: Vec<String> = setting("ESP_PATH").into_iter().collect();
    dirs.extend(["/efi", "/boot", "/boot/efi", "/limine"].map(String::from));
    let mut found: Option<(String, String)> = None;
    let mut denied = false;
    for dir in &dirs {
        let path = format!("{}/limine.conf", dir.trim_end_matches('/'));
        match std::fs::read_to_string(places.at(&path)) {
            Ok(text) => {
                found = Some((path, text));
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => denied = true,
            Err(_) => {}
        }
    }
    if found.is_none() && (denied || defaults.is_some()) {
        if let Some(tool) = &tools.boot {
            if let Ok(out) = runner.run("pkexec", &[tool.to_string_lossy().into_owned()]) {
                match out.code {
                    0 => {
                        let path = out.text.lines().next().and_then(|l| l.strip_prefix("# ")).unwrap_or("").to_string();
                        found = Some((path, out.text));
                    }
                    3 => return Boot { state: "kein".into(), ..Boot::default() },
                    _ => {}
                }
            }
        }
    }
    let Some((conf, text)) = found else {
        return if denied || defaults.is_some() {
            Boot { state: "unlesbar".into(), note: "Das Bootmenü (limine.conf) ließ sich nicht lesen.".into(), ..Boot::default() }
        } else {
            Boot { state: "kein".into(), ..Boot::default() }
        };
    };
    let mut boot = parse_boot(&text, setting("TARGET_OS_NAME").as_deref());
    boot.conf = conf;
    boot.boot_order = setting("BOOT_ORDER").unwrap_or_default();
    // Ändern geht nur mit den Limine-Werkzeugen und ihren Einstellungen
    if boot.settable {
        let blocker = if !places.at("/usr/bin/limine-mkinitcpio").is_file() {
            "limine-mkinitcpio fehlt (Paket limine-mkinitcpio-hook)."
        } else if defaults.is_none() {
            "/etc/default/limine fehlt (Einstellungen der Limine-Werkzeuge)."
        } else if setting("ENABLE_ENROLL_LIMINE_CONFIG").as_deref() == Some("yes") {
            "Die Prüfsumme der limine.conf ist im Startprogramm eingetragen (ENABLE_ENROLL_LIMINE_CONFIG=yes) – das Bootmenü ändert die Seite dann nicht."
        } else {
            ""
        };
        if !blocker.is_empty() {
            boot.settable = false;
            boot.note = blocker.to_string();
        }
    }
    boot
}

/// Was sich ändern ließe – nach den Regeln der Seite (docs/STAND.md): nur die Kernel aus
/// [`KERNELS`]; der laufende und der letzte bleiben; nichts, solange ein Neustart aussteht.
fn offers(state: &mut State) {
    let installed = &state.installed;
    let k = &mut state.kernels;
    let count = k.installed.len();
    let reboot = k.reboot;
    let boot = &state.boot;
    for kernel in &mut k.installed {
        kernel.removable = !kernel.kind.is_empty() && !kernel.running && !reboot && count > 1;
        kernel.in_boot_menu = boot.kernels.contains(&kernel.package);
        kernel.boot_default = !boot.remember_last && boot.default_kernel == kernel.package;
    }
    // Ohne installierte Kernel (Container) oder ohne Paketdatenbank wird nichts angeboten.
    if count > 0 && !installed.is_empty() {
        k.offer = KERNELS
            .iter()
            .filter(|(_, package, _, _)| !installed.contains_key(*package))
            .map(|(kind, package, label, hint)| KernelOffer {
                kind: (*kind).to_string(),
                package: (*package).to_string(),
                label: (*label).to_string(),
                hint: (*hint).to_string(),
            })
            .collect();
    }
    k.liquorix_leftover = k.liquorix_ours && !installed.is_empty() && !installed.contains_key("linux-lqx");
    let d = &mut state.drivers;
    d.nvidia_fix = d
        .nvidia_missing
        .iter()
        .filter(|p| nvidia_module(p).is_some())
        .map(|p| kernel_kind(p))
        .filter(|k| !k.is_empty())
        .map(str::to_string)
        .collect();
}

/// `pacman -Q`: Paketname → Fassung.
pub(crate) fn parse_installed(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|l| l.split_once(' '))
        .filter(|(name, _)| valid_package(name))
        .map(|(name, version)| (name.to_string(), version.trim().to_string()))
        .collect()
}

pub(crate) fn first_line(text: &str) -> String {
    text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("ohne Meldung").chars().take(200).collect()
}

pub(crate) fn read_trimmed(path: &Path) -> String {
    std::fs::read_to_string(path).map(|s| s.trim().to_string()).unwrap_or_default()
}

/// Die Kernel, die die Seite anbietet (Mike, 12.12.: auf Arch der Kernel von Arch und der LTS-Kernel,
/// dazu Liquorix zum Installieren): Art, Paket, Bezeichnung, Beschreibung – in der Reihenfolge der Anzeige.
const KERNELS: [(&str, &str, &str, &str); 3] = [
    ("lts", "linux-lts", "Reserve-Kernel (LTS)", "Langzeitpflege, wenige Änderungen – zum Ausweichen, wenn ein neuer Kernel nicht startet."),
    ("standard", "linux", "Standard-Kernel", "Der Kernel von Arch Linux, mit dem MikOS kommt."),
    ("lqx", "linux-lqx", "Liquorix-Kernel", "Desktop-Kernel auf Zen-Basis aus der eigenen Paketquelle von Liquorix (liquorix.net)."),
];

/// Das fertige NVIDIA-Modul zu einem Kernel aus den Paketquellen von Arch (je Kernel ein Paket).
/// Für andere Kernel gibt es keins; dort geht NVIDIA nur über DKMS (`nvidia-open-dkms`, das sich
/// mit den fertigen Modulen ausschließt).
fn nvidia_module(kernel: &str) -> Option<&'static str> {
    match kernel {
        "linux" => Some("nvidia-open"),
        "linux-lts" => Some("nvidia-open-lts"),
        _ => None,
    }
}

/// Fingerabdruck des Schlüssels von Liquorix (Steven Barrett) – derselbe wie im Werkzeug.
pub const LIQUORIX_KEY: &str = "C5ADB4F3FEBBCE27A3E54D7D9AE4078033F8024D";
/// So beginnt der Abschnitt, den das Werkzeug in /etc/pacman.conf einträgt.
const LIQUORIX_MARK: &str = "# >>> Liquorix – von MikOS Cockpit eingetragen";

/// `standard`, `lts`, `lqx` oder leer.
fn kernel_kind(package: &str) -> &'static str {
    KERNELS.iter().find(|(_, p, _, _)| *p == package).map_or("", |(k, _, _, _)| k)
}

/// Ein Kernel mit Langzeitpflege?
fn is_lts(package: &str) -> bool {
    package.ends_with("-lts") || package.contains("-lts-")
}

fn read_kernels(places: &Places, installed: &BTreeMap<String, String>) -> Kernels {
    let running = read_trimmed(&places.at("/proc/sys/kernel/osrelease"));
    let mut list = Vec::new();
    if let Ok(dir) = std::fs::read_dir(places.at("/usr/lib/modules")) {
        for entry in dir.flatten() {
            let release = entry.file_name().to_string_lossy().into_owned();
            // Nur Ordner, die ein Kernel-Paket angelegt hat: Reste (etwa von DKMS) haben keine `pkgbase`.
            let package = read_trimmed(&entry.path().join("pkgbase"));
            if !valid_package(&package) {
                continue;
            }
            let version = installed.get(&package).cloned().unwrap_or_default();
            list.push(Kernel {
                lts: is_lts(&package),
                running: release == running,
                kind: kernel_kind(&package).to_string(),
                removable: false,
                in_boot_menu: false,
                boot_default: false,
                package,
                version,
                release,
            });
        }
    }
    list.sort_by(|a, b| b.running.cmp(&a.running).then_with(|| a.package.cmp(&b.package)).then_with(|| a.release.cmp(&b.release)));
    // Ohne installierte Kernel (etwa in einem Container) lässt sich nichts über einen Neustart sagen.
    let reboot = !running.is_empty() && !list.is_empty() && !list.iter().any(|k| k.running);
    let lts = list.iter().any(|k| k.lts);
    Kernels { running, installed: list, reboot, lts, ..Kernels::default() }
}

/// Eine PCI-Karte, wie sie unter `/sys/bus/pci/devices` steht.
struct PciDevice {
    slot: String,
    class: u32,
    vendor: u16,
    device: u16,
    driver: String,
    primary: bool,
}

fn read_hex(path: &Path) -> Option<u32> {
    let text = read_trimmed(path);
    u32::from_str_radix(text.trim_start_matches("0x"), 16).ok()
}

fn read_pci(places: &Places) -> Vec<PciDevice> {
    let mut out = Vec::new();
    let Ok(dir) = std::fs::read_dir(places.at("/sys/bus/pci/devices")) else { return out };
    for entry in dir.flatten() {
        let path = entry.path();
        let (Some(class), Some(vendor), Some(device)) = (read_hex(&path.join("class")), read_hex(&path.join("vendor")), read_hex(&path.join("device")))
        else {
            continue;
        };
        let (Ok(vendor), Ok(device)) = (u16::try_from(vendor), u16::try_from(device)) else { continue };
        let driver = std::fs::read_link(path.join("driver"))
            .ok()
            .and_then(|l| l.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_default();
        out.push(PciDevice {
            slot: entry.file_name().to_string_lossy().into_owned(),
            class,
            vendor,
            device,
            driver,
            primary: read_trimmed(&path.join("boot_vga")) == "1",
        });
    }
    out.sort_by(|a, b| a.slot.cmp(&b.slot));
    out
}

/// Namen aus `pci.ids` für die gesuchten Hersteller und Geräte.
fn pci_names(path: &Path, wanted: &BTreeSet<(u16, u16)>) -> (HashMap<u16, String>, HashMap<(u16, u16), String>) {
    let mut vendors = HashMap::new();
    let mut devices = HashMap::new();
    if wanted.is_empty() {
        return (vendors, devices);
    }
    let Ok(file) = std::fs::File::open(path) else { return (vendors, devices) };
    let wanted_vendors: BTreeSet<u16> = wanted.iter().map(|(v, _)| *v).collect();
    let mut current: Option<u16> = None;
    for line in std::io::BufReader::new(file).lines() {
        let Ok(line) = line else { break };
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        // Ab hier stehen die Geräteklassen, keine Hersteller mehr.
        if line.starts_with("C ") {
            break;
        }
        if let Some(rest) = line.strip_prefix('\t') {
            // Untergeräte (zwei Tabulatoren) braucht es nicht
            if rest.starts_with('\t') {
                continue;
            }
            if let (Some(vendor), Some((id, name))) = (current, rest.split_once("  ")) {
                if let Ok(id) = u16::from_str_radix(id, 16) {
                    if wanted.contains(&(vendor, id)) {
                        devices.insert((vendor, id), name.trim().to_string());
                    }
                }
            }
            continue;
        }
        current = line.split_once("  ").and_then(|(id, name)| {
            let id = u16::from_str_radix(id, 16).ok()?;
            wanted_vendors.contains(&id).then(|| {
                vendors.insert(id, name.trim().to_string());
                id
            })
        });
    }
    (vendors, devices)
}

/// Kurzer Herstellername; sonst der aus `pci.ids` oder die Kennung.
fn vendor_name(id: u16, from_ids: Option<&String>) -> String {
    let short = match id {
        0x10de => "NVIDIA",
        0x1002 => "AMD",
        0x8086 => "Intel",
        0x15ad => "VMware",
        0x80ee => "VirtualBox",
        0x1af4 | 0x1b36 => "Red Hat (virtuell)",
        0x1234 => "QEMU",
        _ => "",
    };
    if !short.is_empty() {
        return short.to_string();
    }
    from_ids.cloned().unwrap_or_else(|| format!("{id:04x}"))
}

fn read_drivers(places: &Places, installed: &BTreeMap<String, String>, kernels: &Kernels, rules: &[crate::hardware::Rule]) -> Drivers {
    let devices = read_pci(places);
    let gpu = |d: &PciDevice| d.class >> 16 == 0x03;
    let checked = |d: &PciDevice| matches!(d.class >> 16, 0x02 | 0x03 | 0x0d) || d.class >> 8 == 0x0403;
    let wanted: BTreeSet<(u16, u16)> = devices.iter().filter(|d| gpu(d) || (checked(d) && d.driver.is_empty())).map(|d| (d.vendor, d.device)).collect();
    let (vendors, names) = pci_names(&places.at("/usr/share/hwdata/pci.ids"), &wanted);
    let label = |d: &PciDevice| {
        let vendor = vendor_name(d.vendor, vendors.get(&d.vendor));
        let name = names.get(&(d.vendor, d.device)).cloned().unwrap_or_else(|| format!("Gerät {:04x}", d.device));
        (vendor, name, format!("{:04x}:{:04x}", d.vendor, d.device))
    };
    let mut gpus = Vec::new();
    let mut unbound = Vec::new();
    for d in &devices {
        if gpu(d) {
            let (vendor, name, ids) = label(d);
            // die erste Regel (Grafik oder virtuelle Maschine), die zu dieser Karte passt
            let rule = rules.iter().find(|r| r.matches_pci(d.vendor, d.device, d.class, &d.driver));
            let packages: Vec<Package> = rule
                .map(|r| {
                    r.packages
                        .iter()
                        .map(|alts| {
                            let have = alts.iter().find(|a| installed.contains_key(*a)).unwrap_or(&alts[0]);
                            Package { name: have.clone(), version: installed.get(have).cloned().unwrap_or_default() }
                        })
                        .collect()
                })
                .unwrap_or_default();
            let profile_installed = packages.iter().all(|p| !p.version.is_empty());
            gpus.push(Gpu {
                slot: d.slot.clone(),
                vendor,
                name,
                ids,
                driver: d.driver.clone(),
                primary: d.primary,
                profile: rule.map(|r| r.id.clone()).unwrap_or_default(),
                profile_installed,
                packages,
            });
        }
        if checked(d) && d.driver.is_empty() {
            let (vendor, name, ids) = label(d);
            let kind = match d.class >> 16 {
                0x02 => "Netzwerk",
                0x03 => "Grafik",
                0x0d => "WLAN/Funk",
                _ => "Audio",
            };
            unbound.push(Device { slot: d.slot.clone(), kind: kind.to_string(), name: format!("{vendor} {name}"), ids });
        }
    }
    // NVIDIA: Zu jedem Kernel gehört ein passendes Modul – mit DKMS für alle, sonst je Kernel ein
    // Paket. Ist noch gar keins da, übernimmt das die Hardware-Regel (DKMS).
    let nvidia = gpus.iter().any(|g| g.profile == "grafik-nvidia");
    let dkms = installed.keys().any(|p| p.contains("nvidia") && p.ends_with("-dkms"));
    let modules = KERNELS.iter().any(|(_, k, _, _)| nvidia_module(k).is_some_and(|m| installed.contains_key(m)));
    let nvidia_missing = if nvidia && !dkms && modules {
        kernels
            .installed
            .iter()
            .filter(|k| !nvidia_module(&k.package).is_some_and(|m| installed.contains_key(m)))
            .map(|k| k.package.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    } else {
        Vec::new()
    };
    Drivers {
        gpus,
        unbound,
        nvidia_missing,
        ..Drivers::default()
    }
}

/// Verwaiste Pakete mit Größe und Beschreibung.
fn read_orphans(runner: &mut dyn Runner, notes: &mut Vec<String>) -> Vec<Orphan> {
    let names: Vec<String> = match runner.run("pacman", &["-Qdtq".to_string()]) {
        // pacman endet mit 1, wenn es keine gibt
        Ok(out) if out.code == 0 || (out.code == 1 && out.text.trim().is_empty()) => {
            out.text.lines().map(str::trim).filter(|n| valid_package(n)).map(str::to_string).collect()
        }
        Ok(out) => {
            notes.push(format!("Verwaiste Pakete ließen sich nicht ermitteln: {}", first_line(&out.text)));
            return Vec::new();
        }
        Err(e) => {
            notes.push(format!("Verwaiste Pakete ließen sich nicht ermitteln: {e}"));
            return Vec::new();
        }
    };
    if names.is_empty() {
        return Vec::new();
    }
    // Feldnamen und Einheiten auf Englisch, unabhängig von der Sprache des Systems. Die Namen
    // sind geprüft (`valid_package`: keiner beginnt mit „-“).
    let mut call = vec!["LC_ALL=C".to_string(), "pacman".to_string(), "-Qi".to_string()];
    call.extend(names.iter().cloned());
    let info = runner.run("env", &call).map(|o| parse_info(&o.text)).unwrap_or_default();
    names
        .into_iter()
        .map(|name| {
            let (version, size, description) = info.get(&name).cloned().unwrap_or_default();
            Orphan { name, version, size, description }
        })
        .collect()
}

/// `pacman -Qi` (LC_ALL=C): Name → (Fassung, Größe, Beschreibung).
fn parse_info(text: &str) -> HashMap<String, (String, u64, String)> {
    let mut out = HashMap::new();
    let mut name = String::new();
    let mut entry = (String::new(), 0, String::new());
    for line in text.lines().chain(std::iter::once("")) {
        if line.trim().is_empty() {
            if !name.is_empty() {
                out.insert(std::mem::take(&mut name), std::mem::take(&mut entry));
            }
            continue;
        }
        let Some((key, value)) = line.split_once(" : ").or_else(|| line.split_once(':')) else { continue };
        let value = value.trim().to_string();
        match key.trim() {
            "Name" => name = value,
            "Version" => entry.0 = value,
            "Installed Size" => entry.1 = parse_size(&value),
            "Description" => entry.2 = value,
            _ => {}
        }
    }
    out
}

/// „1.50 MiB“ → Bytes.
fn parse_size(value: &str) -> u64 {
    let mut parts = value.split_whitespace();
    let number: f64 = parts.next().and_then(|n| n.replace(',', ".").parse().ok()).unwrap_or(0.0);
    let factor = match parts.next().unwrap_or("B") {
        "KiB" => 1024.0,
        "MiB" => 1024.0 * 1024.0,
        "GiB" => 1024.0 * 1024.0 * 1024.0,
        "TiB" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => 1.0,
    };
    let bytes = (number * factor).round();
    if bytes.is_finite() && bytes > 0.0 {
        // Größen in einem Bereich, den u64 sicher fasst
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        return bytes.min(1e18) as u64;
    }
    0
}

/// Die Ordner des Zwischenspeichers aus `pacman.conf` (`CacheDir`), sonst der übliche.
fn cache_dirs(conf: &str) -> Vec<String> {
    let mut dirs: Vec<String> = conf
        .lines()
        .map(str::trim)
        .filter_map(|l| l.strip_prefix("CacheDir"))
        .filter_map(|rest| rest.trim_start().strip_prefix('='))
        .flat_map(|v| v.split_whitespace().map(str::to_string).collect::<Vec<_>>())
        .filter(|d| d.starts_with('/'))
        .collect();
    if dirs.is_empty() {
        dirs.push("/var/cache/pacman/pkg/".to_string());
    }
    dirs
}

/// Name und Fassung aus einem Dateinamen wie `foo-bar-1:2.3-1-x86_64.pkg.tar.zst`.
fn split_package_file(file: &str) -> Option<(String, String)> {
    let stem = &file[..file.find(".pkg.tar")?];
    let mut parts = stem.rsplitn(4, '-');
    let _arch = parts.next()?;
    let rel = parts.next()?;
    let ver = parts.next()?;
    let name = parts.next()?;
    (!name.is_empty()).then(|| (name.to_string(), format!("{ver}-{rel}")))
}

fn read_cache(places: &Places, installed: &BTreeMap<String, String>) -> Cache {
    let dirs = cache_dirs(&std::fs::read_to_string(places.at("/etc/pacman.conf")).unwrap_or_default());
    // Paketname → Fassung → (Dateien, Bytes); die Signatur zählt zu ihrem Paket
    let mut packages: BTreeMap<String, BTreeMap<String, (usize, u64)>> = BTreeMap::new();
    let mut cache = Cache { dirs: dirs.clone(), ..Cache::default() };
    let mut seen = BTreeSet::new();
    for dir in &dirs {
        let path = places.at(dir);
        // derselbe Ordner zweimal eingetragen (mit und ohne Schrägstrich am Ende)
        if !seen.insert(std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone())) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&path) else { continue };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else { continue };
            if !meta.is_file() {
                continue;
            }
            let file = entry.file_name().to_string_lossy().into_owned();
            if !file.contains(".pkg.tar") {
                continue;
            }
            let package_file = file.strip_suffix(".sig").unwrap_or(&file);
            if file.len() == package_file.len() {
                cache.files += 1;
            }
            cache.bytes += meta.len();
            if let Some((name, version)) = split_package_file(package_file) {
                let slot = packages.entry(name).or_default().entry(version).or_default();
                slot.0 += usize::from(file.len() == package_file.len());
                slot.1 += meta.len();
            }
        }
    }
    for (name, versions) in packages {
        let mut list: Vec<(String, (usize, u64))> = versions.into_iter().collect();
        list.sort_by(|a, b| vercmp(&b.0, &a.0));
        for (index, (_, (files, bytes))) in list.into_iter().enumerate() {
            if index >= 3 {
                cache.old_files += files;
                cache.old_bytes += bytes;
            } else if !installed.contains_key(&name) && !installed.is_empty() {
                cache.gone_files += files;
                cache.gone_bytes += bytes;
            }
        }
    }
    cache.timer = places.at("/etc/systemd/system/timers.target.wants/paccache.timer").exists();
    cache
}

fn read_snapshots(runner: &mut dyn Runner, tools: &Tools) -> Snapshots {
    let call: Vec<String> = ["--jsonout", "-c", "root", "list"].iter().map(|s| (*s).to_string()).collect();
    let mut out = match runner.run("snapper", &call) {
        Ok(out) => out,
        Err(_) => return Snapshots { state: "missing".into(), ..Snapshots::default() },
    };
    if out.code != 0 {
        // snapper meldet in der Sprache des Systems: „No permissions.“ / „Keine Berechtigungen.“
        let lower = out.text.to_lowercase();
        let denied = lower.contains("permission") || lower.contains("berechtigung");
        // Die Liste darf nur root lesen: dafür gibt es das Werkzeug „snapshots-lesen“ (pkexec,
        // ohne Passwort für den angemeldeten Benutzer, weil es nur liest).
        let via_tool = match (&tools.read, denied) {
            (Some(tool), true) => runner.run("pkexec", &[tool.to_string_lossy().into_owned()]).ok().filter(|o| o.code == 0),
            _ => None,
        };
        match via_tool {
            Some(o) => out = o,
            None => {
                let state = if denied { "denied" } else { "error" };
                return Snapshots { state: state.into(), note: first_line(&out.text), ..Snapshots::default() };
            }
        }
    }
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&out.text) else {
        return Snapshots { state: "error".into(), note: "Die Ausgabe von snapper ließ sich nicht lesen.".into(), ..Snapshots::default() };
    };
    // Nummer 0 ist der laufende Stand, kein Snapshot.
    let text = |v: &serde_json::Value, key: &str| v.get(key).and_then(serde_json::Value::as_str).unwrap_or("").trim().to_string();
    let mut items: Vec<Snapshot> = json
        .get("root")
        .and_then(serde_json::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|s| {
                    let number = s.get("number")?.as_u64()?;
                    let (kind, cleanup, description) = (text(s, "type"), text(s, "cleanup"), text(s, "description"));
                    Some(Snapshot {
                        number,
                        pre_number: s.get("pre-number").and_then(serde_json::Value::as_u64).unwrap_or(0),
                        date: format_snapper_date(&text(s, "date")),
                        origin: snapshot_origin(&kind, &cleanup, &description).to_string(),
                        kind,
                        cleanup,
                        // was hier steht, kommt aus Paketnamen und Eingaben – auf eine Zeile begrenzen
                        description: description.chars().filter(|c| !c.is_control()).take(160).collect(),
                        ..Snapshot::default()
                    })
                })
                .filter(|s| s.number > 0)
                .collect()
        })
        .unwrap_or_default();
    items.sort_by_key(|s| std::cmp::Reverse(s.number));
    Snapshots {
        state: "ok".into(),
        count: items.len(),
        oldest: items.last().map(|s| s.date.clone()).unwrap_or_default(),
        newest: items.first().map(|s| s.date.clone()).unwrap_or_default(),
        note: String::new(),
        items,
        ..Snapshots::default()
    }
}

/// Woher ein Snapshot kommt, für die Liste.
fn snapshot_origin(kind: &str, cleanup: &str, description: &str) -> &'static str {
    if description.starts_with("MikOS Cockpit: vor ") {
        "MikOS Cockpit"
    } else if description.to_lowercase().contains("backup before restore") {
        "Sicherung vor dem Zurückgehen"
    } else if kind == "pre" || kind == "post" {
        "Paketvorgang"
    } else if cleanup == "timeline" {
        "Zeitplan"
    } else if cleanup.is_empty() {
        "von Hand"
    } else {
        "einzeln"
    }
}

/// Nummer des Snapshots, aus dem das System gestartet wurde – aus der Kernel-Zeile
/// (`rootflags=subvol=…/<Nummer>/snapshot`, so trägt limine-snapper-sync sie ein). 0: normaler Start.
pub fn booted_snapshot(cmdline: &str) -> u64 {
    cmdline
        .split_whitespace()
        .filter_map(|p| p.strip_prefix("rootflags="))
        .flat_map(|flags| flags.split(','))
        .filter_map(|f| f.strip_prefix("subvol="))
        .filter_map(|v| v.strip_suffix("/snapshot")?.rsplit('/').next()?.parse().ok())
        .next_back()
        .unwrap_or(0)
}

/// „2026-12-10 12:34:56“ → „10.12.2026, 12:34“.
fn format_snapper_date(date: &str) -> String {
    parse_stamp(date).map_or_else(|| date.to_string(), |s| s.text)
}

/// Ein Zeitpunkt aus einem Protokoll.
struct Stamp {
    /// Sekunden seit 1970 (UTC), wenn eine Zeitzone angegeben war
    seconds: Option<u64>,
    /// „TT.MM.JJJJ, HH:MM“ in der Ortszeit des Protokolls
    text: String,
}

/// `2026-12-10T12:34:56+0100` oder `2026-12-10 12:34:56`.
fn parse_stamp(stamp: &str) -> Option<Stamp> {
    let s = stamp.trim();
    let num = |from: usize, len: usize| -> Option<i64> {
        let part = s.get(from..from + len)?;
        part.bytes().all(|b| b.is_ascii_digit()).then(|| part.parse().ok())?
    };
    let (year, month, day) = (num(0, 4)?, num(5, 2)?, num(8, 2)?);
    let (hour, minute) = (num(11, 2)?, num(14, 2)?);
    if !(s.as_bytes().get(4) == Some(&b'-') && s.as_bytes().get(7) == Some(&b'-') && matches!(s.as_bytes().get(10), Some(b'T' | b' '))) {
        return None;
    }
    let second = num(17, 2).unwrap_or(0);
    let text = format!("{day:02}.{month:02}.{year:04}, {hour:02}:{minute:02}");
    // Zeitzone: +HHMM oder -HHMM nach den Sekunden
    let seconds = s.get(19..24).and_then(|zone| {
        let sign = match zone.as_bytes().first()? {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        let hh: i64 = zone.get(1..3)?.parse().ok()?;
        let mm: i64 = zone.get(3..5)?.parse().ok()?;
        let local = crate::layout::days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second;
        u64::try_from(local - sign * (hh * 3600 + mm * 60)).ok()
    });
    Some(Stamp { seconds, text })
}

/// Höchstens so viel vom Ende des Protokolls lesen.
const LOG_TAIL: u64 = 8 * 1024 * 1024;

fn read_updates(log: &Path) -> Updates {
    let Ok(mut file) = std::fs::File::open(log) else { return Updates::default() };
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    if len > LOG_TAIL && file.seek(SeekFrom::Start(len - LOG_TAIL)).is_err() {
        return Updates::default();
    }
    let mut bytes = Vec::new();
    if file.take(LOG_TAIL).read_to_end(&mut bytes).is_err() {
        return Updates::default();
    }
    parse_log(&String::from_utf8_lossy(&bytes))
}

/// Die letzte vollständige Aktualisierung und die Zahl der dabei aktualisierten Pakete.
fn parse_log(text: &str) -> Updates {
    let mut result = Updates::default();
    let mut counting = false;
    for line in text.lines() {
        let Some(rest) = line.strip_prefix('[') else { continue };
        let Some((stamp, message)) = rest.split_once("] ") else { continue };
        if message.ends_with("starting full system upgrade") && message.starts_with("[PACMAN]") {
            if let Some(s) = parse_stamp(stamp) {
                result = Updates { last_upgrade: s.seconds.unwrap_or(0), last_upgrade_text: s.text, last_upgrade_packages: 0 };
                counting = true;
            }
        } else if counting && message.starts_with("[ALPM] upgraded ") {
            result.last_upgrade_packages += 1;
        } else if counting && message.starts_with("[PACMAN] Running ") {
            // der nächste pacman-Aufruf: Was danach kommt, gehört nicht mehr dazu
            counting = false;
        }
    }
    result
}

/// Sucht nach Aktualisierungen (`checkupdates` aus pacman-contrib; braucht das Netz und ändert
/// nichts am System: Es lädt die Paketlisten in einen eigenen Ordner).
pub fn check_updates(runner: &mut dyn Runner) -> Result<Vec<Pending>, String> {
    match runner.run("checkupdates", &[]) {
        Err(_) => Err("Für die Suche fehlt das Programm „checkupdates“ (Paket pacman-contrib).".to_string()),
        // 2: keine Aktualisierungen
        Ok(out) if out.code == 2 => Ok(Vec::new()),
        Ok(out) if out.code == 0 => Ok(out
            .text
            .lines()
            .filter_map(|l| {
                let mut words = l.split_whitespace();
                let (name, from, arrow, to) = (words.next()?, words.next()?, words.next()?, words.next()?);
                (arrow == "->" && valid_package(name)).then(|| Pending { name: name.into(), from: from.into(), to: to.into() })
            })
            .collect()),
        Ok(out) => Err(format!("Die Suche nach Aktualisierungen ist fehlgeschlagen: {}", first_line(&out.text))),
    }
}

/// Eine Liste von Namen aus JSON (`["a","b"]`), wie die Oberfläche sie schickt; sonst leer.
pub fn items_from_json(text: &str) -> Vec<String> {
    serde_json::from_str(text).unwrap_or_default()
}

/// Ein Plan (oder warum es keinen gibt) als JSON für die Oberfläche:
/// `{"ok":true,"title":…,"lines":[…],"note":…,"confirm":…}` bzw. `{"ok":false,"error":…}`.
pub fn plan_json(result: &Result<Plan, String>) -> String {
    match result {
        Ok(plan) => {
            let mut value = serde_json::to_value(plan).unwrap_or_default();
            if let Some(map) = value.as_object_mut() {
                map.insert("ok".into(), true.into());
            }
            value.to_string()
        }
        Err(e) => serde_json::json!({ "ok": false, "error": e }).to_string(),
    }
}

/// Ausstehende Aktualisierungen als JSON-Liste für die Oberfläche.
pub fn pending_json(list: &[Pending]) -> String {
    serde_json::to_string(list).unwrap_or_else(|_| "[]".to_string())
}

// --- Ändern: erst zeigen, dann tun -----------------------------------------------------------

// --- Zusätzliche Paketquellen ------------------------------------------------------------------

/// Primärschlüssel von Chaotic-AUR (Pedro Henrique Lara Campos), wie ihn aur.chaotic.cx nennt
/// (3056513887B78AEB); mit ihm sind chaotic-keyring und chaotic-mirrorlist signiert.
pub const CHAOTIC_KEY: &str = "EF925EA60F33D0CB85C44AD13056513887B78AEB";

/// Die Quellen, die die Seite anbietet: Kennung, Name, Beschreibung, Hinweis, Seite, Anfang der
/// Markierung in pacman.conf (dieselbe wie im Werkzeug `helper/system-aendern`). Quellen von
/// Arch Linux selbst stehen in `OFFICIAL`.
const SOURCES: [(&str, &str, &str, &str, &str, &str); 2] = [(
    "chaotic-aur",
    "Chaotic-AUR",
    "Fertig gebaute Pakete aus dem AUR (dem Sammelbecken der Arch-Nutzer) – vieles, was es bei Arch Linux nicht gibt, ohne selbst zu bauen.",
    "Inoffizielle Quelle: Die Pakete baut ein Automat aus Bauanleitungen von Nutzern; weder Arch Linux noch MikOS prüfen sie. \
     Wer die Quelle kontrolliert, kann Programme auf diesen Rechner bringen – nur einbinden, wenn daraus wirklich etwas gebraucht wird.",
    "https://aur.chaotic.cx",
    "# >>> Chaotic-AUR – von MikOS Cockpit eingetragen",
), (
    "multilib",
    "multilib",
    "32-Bit-Programme und -Bibliotheken von Arch Linux – gebraucht vor allem für Steam, Wine und ältere Spiele.",
    "Offizielle Quelle von Arch Linux, mit denselben Schlüsseln geprüft wie core und extra.",
    "https://wiki.archlinux.org/title/Official_repositories#multilib",
    "# >>> multilib – von MikOS Cockpit eingetragen",
)];

/// Quellen aus `SOURCES`, die von Arch Linux selbst stammen.
const OFFICIAL: [&str; 1] = ["multilib"];

/// Die Paketquellen aus dem Text von /etc/pacman.conf.
fn read_sources(conf: &str) -> Sources {
    let active: Vec<String> = conf
        .lines()
        .filter_map(|l| l.trim().strip_prefix('[')?.strip_suffix(']').map(str::to_string))
        .filter(|name| name != "options")
        .collect();
    let offers = SOURCES
        .iter()
        .map(|(id, name, about, warning, url, mark)| SourceOffer {
            id: id.to_string(),
            name: name.to_string(),
            about: about.to_string(),
            warning: warning.to_string(),
            url: url.to_string(),
            enabled: active.iter().any(|a| a == id),
            ours: conf.lines().any(|l| l.starts_with(mark)),
            official: OFFICIAL.contains(id),
        })
        .collect();
    Sources { active, offers }
}

/// Was ein Eingriff tun würde, in Worten – für die Rückfrage vor dem Ausführen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    /// Frage als Überschrift
    pub title: String,
    /// was im Einzelnen geschieht (eine Zeile je Paket oder Schritt)
    pub lines: Vec<String>,
    /// was man vorher wissen sollte (Snapshot, Rückweg)
    pub note: String,
    /// Beschriftung des Knopfs
    pub confirm: String,
    /// Meldung danach, wenn es geklappt hat
    pub done: String,
    /// die Argumente für `system-aendern`
    #[serde(skip)]
    pub args: Vec<String>,
}

pub(crate) const SNAPSHOT_NOTE: &str = "Vorher entsteht ein Snapshot (snap-pac); über das Bootmenü lässt sich zu ihm zurückkehren.";

/// Die Pakete, die beim Installieren eines Kernels dazukommen – dieselbe Regel wie im Werkzeug
/// (`helper/system-aendern`): Kopfdateien, wenn schon welche da sind oder ein DKMS-Modul sie braucht;
/// bei NVIDIA das Modul in derselben Art wie beim vorhandenen Kernel.
/// Für linux-lqx gibt es kein fertiges NVIDIA-Modul: Nutzt das System die fertigen Module von Arch
/// (`nvidia-open`, `nvidia-open-lts`) statt DKMS, ist das ein Fehler.
fn kernel_packages(kernel: &str, installed: &BTreeMap<String, String>) -> Result<Vec<String>, String> {
    let mut list = vec![kernel.to_string()];
    let has = |p: &str| installed.contains_key(p);
    let headers = KERNELS.iter().any(|(_, k, _, _)| has(&format!("{k}-headers"))) || installed.keys().any(|p| p.ends_with("-dkms"));
    if headers {
        list.push(format!("{kernel}-headers"));
    }
    let modules = KERNELS.iter().any(|(_, k, _, _)| nvidia_module(k).is_some_and(has));
    if modules {
        let Some(module) = nvidia_module(kernel) else {
            return Err(format!(
                "Für {kernel} gibt es kein fertiges NVIDIA-Modul – mit diesem Kernel liefe die Grafik nicht. Das ginge nur, \
                 wenn der NVIDIA-Treiber auf DKMS umgestellt wird (nvidia-open-dkms statt nvidia-open und nvidia-open-lts)."
            ));
        };
        list.push(module.to_string());
    }
    Ok(list)
}

/// Der Plan für einen Eingriff. `kind` und `items` kommen von der Oberfläche; geprüft wird gegen
/// den gelesenen Stand (und im Werkzeug noch einmal gegen das System).
pub fn plan(state: &State, kind: &str, items: &[String]) -> Result<Plan, String> {
    if !state.can.change {
        return Err("Das Werkzeug für Änderungen fehlt (/usr/lib/mikos-cockpit/system-aendern) – mikos-cockpit neu installieren.".into());
    }
    let one = || items.first().map(String::as_str).unwrap_or("");
    match kind {
        "verwaiste" => {
            if items.is_empty() {
                return Err("Keine Pakete ausgewählt.".into());
            }
            let mut lines = Vec::new();
            let mut bytes = 0;
            for name in items {
                let o = state.cleanup.orphans.iter().find(|o| &o.name == name).ok_or_else(|| format!("{name} ist kein verwaistes Paket."))?;
                bytes += o.size;
                lines.push(format!("{} {} ({})", o.name, o.version, human(o.size)));
            }
            let n = items.len();
            Ok(Plan {
                title: if n == 1 { "Verwaistes Paket entfernen?".into() } else { format!("{n} verwaiste Pakete entfernen?") },
                lines,
                note: format!(
                    "Frei werden etwa {}. {SNAPSHOT_NOTE} Geänderte Einstellungsdateien bleiben als .pacsave liegen. \
                     Hängt danach ein weiteres Paket an nichts mehr, erscheint es beim nächsten Einlesen.",
                    human(bytes)
                ),
                confirm: "Entfernen".into(),
                done: format!("Entfernt: {}.", items.join(", ")),
                args: std::iter::once("verwaiste".to_string()).chain(items.iter().cloned()).collect(),
            })
        }
        "zwischenspeicher" => {
            let c = &state.cleanup.cache;
            if !state.can.paccache {
                return Err("Dafür fehlt paccache (Paket pacman-contrib).".into());
            }
            if c.old_bytes + c.gone_bytes == 0 {
                return Err("Im Zwischenspeicher ist nichts frei zu machen.".into());
            }
            let mut lines = Vec::new();
            if c.old_files > 0 {
                lines.push(format!("ältere Fassungen (mehr als drei je Paket): {} in {} Dateien", human(c.old_bytes), c.old_files));
            }
            if c.gone_files > 0 {
                lines.push(format!("Pakete, die nicht mehr installiert sind: {} in {} Dateien", human(c.gone_bytes), c.gone_files));
            }
            Ok(Plan {
                title: "Paket-Zwischenspeicher aufräumen?".into(),
                lines,
                note: "Gelöscht werden nur heruntergeladene Paketdateien (paccache -rk3 und -ruk0); installiert bleibt alles, \
                       und pacman lädt sie bei Bedarf neu. Einen Snapshot gibt es dafür nicht – er hielte die Dateien fest \
                       und machte keinen Platz frei."
                    .into(),
                confirm: "Aufräumen".into(),
                done: "Der Zwischenspeicher ist aufgeräumt.".into(),
                args: vec!["zwischenspeicher".into()],
            })
        }
        "timer" => {
            let on = match one() {
                "an" => true,
                "aus" => false,
                _ => return Err("an oder aus?".into()),
            };
            if !state.can.paccache {
                return Err("Dafür fehlt paccache (Paket pacman-contrib).".into());
            }
            Ok(Plan {
                title: if on { "Wöchentlich aufräumen einschalten?".into() } else { "Wöchentliches Aufräumen ausschalten?".into() },
                lines: vec![if on {
                    "paccache.timer: einmal pro Woche behält er je Paket die drei neuesten Fassungen im Zwischenspeicher.".into()
                } else {
                    "paccache.timer wird ausgeschaltet; der Zwischenspeicher wächst dann wieder.".into()
                }],
                note: "Rückgängig machen geht hier mit demselben Knopf.".into(),
                confirm: if on { "Einschalten".into() } else { "Ausschalten".into() },
                done: if on { "Wöchentliches Aufräumen ist eingeschaltet.".into() } else { "Wöchentliches Aufräumen ist ausgeschaltet.".into() },
                args: vec!["aufraeumen-timer".into(), one().to_string()],
            })
        }
        "kernel-installieren" => {
            let k = one();
            let (_, package, label, _) = KERNELS.iter().find(|(kind, _, _, _)| *kind == k).ok_or("Diesen Kernel bietet die Seite nicht an.")?;
            let nvidia_only = state.installed.contains_key(*package);
            if !state.kernels.offer.iter().any(|o| o.kind == k) && !state.drivers.nvidia_fix.iter().any(|o| o == k) {
                return Err(if nvidia_only {
                    format!("{package} ist schon installiert.")
                } else {
                    "Hier wird kein Kernel angeboten (keiner unter /usr/lib/modules gefunden).".to_string()
                });
            }
            let packages: Vec<String> =
                kernel_packages(package, &state.installed)?.into_iter().filter(|p| !state.installed.contains_key(p)).collect();
            let title = if nvidia_only { format!("NVIDIA-Modul für {package} installieren?") } else { format!("{label} installieren?") };
            let lqx = k == "lqx";
            let mut lines = Vec::new();
            if lqx && !state.kernels.liquorix_source {
                lines.push("Paketquelle liquorix.net am Ende von /etc/pacman.conf eintragen".to_string());
                lines.push(format!("ihrem Schlüssel vertrauen: {} (Steven Barrett, Liquorix)", spaced(LIQUORIX_KEY)));
            }
            let from = if lqx { "aus der Paketquelle von Liquorix" } else { "aus den Paketquellen von Arch Linux" };
            lines.extend(packages.iter().map(|p| format!("{p} ({from})")));
            Ok(Plan {
                title,
                lines,
                note: format!(
                    "{}{}{SNAPSHOT_NOTE} Ist das System nicht aktuell, lädt pacman die Pakete nicht – dann erst aktualisieren \
                     (sudo pacman -Syu) und noch einmal versuchen.",
                    if lqx && !state.kernels.liquorix_source {
                        "Der Schlüssel gilt danach für Pakete aus allen Quellen, nicht nur für Liquorix; mit dem Kernel \
                         entfernt die Seite Quelle und Schlüssel wieder. Liquorix wird danach mit „pacman -Syu“ aktualisiert. "
                    } else {
                        ""
                    },
                    if nvidia_only {
                        String::new()
                    } else if state.boot.state == "ok" && !state.boot.remember_last && !state.boot.default_kernel.is_empty() {
                        format!("Limine trägt ihn ins Bootmenü ein; ohne Wahl startet weiter {}. ", state.boot.default_kernel)
                    } else {
                        "Limine trägt ihn ins Bootmenü ein; gestartet wird weiter der bisherige, bis du ihn dort wählst. ".to_string()
                    }
                ),
                confirm: "Installieren".into(),
                done: format!("Installiert: {}.", packages.join(", ")),
                args: vec!["kernel-installieren".into(), k.to_string()],
            })
        }
        "kernel-entfernen" => {
            let k = one();
            let kernel = state.kernels.installed.iter().find(|x| x.kind == k).ok_or("Diesen Kernel gibt es hier nicht.")?;
            if !kernel.removable {
                return Err(if kernel.running {
                    format!("{} läuft gerade und bleibt.", kernel.package)
                } else if state.kernels.reboot {
                    "Erst neu starten – der laufende Kernel wurde aktualisiert.".to_string()
                } else {
                    format!("{} ist der letzte Kernel und bleibt.", kernel.package)
                });
            }
            let packages: Vec<String> = [kernel.package.clone(), format!("{}-headers", kernel.package)]
                .into_iter()
                .chain(nvidia_module(&kernel.package).map(str::to_string))
                .filter(|p| state.installed.contains_key(p))
                .collect();
            let mut lines: Vec<String> = packages.iter().map(|p| format!("{p} {}", state.installed.get(p).map_or("", String::as_str))).collect();
            if k == "lqx" && state.kernels.liquorix_ours {
                lines.push("danach: Paketquelle liquorix.net und ihren Schlüssel wieder austragen".to_string());
            }
            // War er der feste Standard, startet danach der nächste im Bootmenü.
            let next = state.boot.kernels.iter().find(|p| **p != kernel.package);
            let default_note = match next {
                Some(next) if kernel.boot_default => format!("Er ist der Standard-Kernel; danach startet {next} ohne Wahl. "),
                _ => String::new(),
            };
            Ok(Plan {
                title: format!("{} entfernen?", kernel.package),
                lines,
                note: format!("Limine nimmt ihn aus dem Bootmenü. {default_note}{SNAPSHOT_NOTE}"),
                confirm: "Entfernen".into(),
                done: format!("Entfernt: {}.", packages.join(", ")),
                args: vec!["kernel-entfernen".into(), k.to_string()],
            })
        }
        "liquorix-entfernen" => {
            if !state.kernels.liquorix_source {
                return Err("Die Paketquelle von Liquorix ist nicht eingetragen.".into());
            }
            if state.installed.contains_key("linux-lqx") {
                return Err("linux-lqx ist noch installiert – erst den Kernel entfernen.".into());
            }
            if !state.kernels.liquorix_ours {
                return Err("Die Paketquelle von Liquorix wurde nicht von MikOS Cockpit eingetragen – sie bleibt, wie sie ist.".into());
            }
            Ok(Plan {
                title: "Paketquelle von Liquorix austragen?".into(),
                lines: vec![
                    "Abschnitt [liquorix] aus /etc/pacman.conf entfernen".into(),
                    format!("Schlüssel {} wieder herausnehmen (wenn die Seite ihn eingetragen hat)", spaced(LIQUORIX_KEY)),
                ],
                note: "Es ist kein Liquorix-Kernel installiert; die Quelle wird nicht mehr gebraucht.".into(),
                confirm: "Austragen".into(),
                done: "Die Paketquelle von Liquorix ist ausgetragen.".into(),
                args: vec!["liquorix-entfernen".into()],
            })
        }
        "quelle-einbinden" | "quelle-entfernen" => {
            let offer = state.sources.offers.iter().find(|o| o.id == one()).ok_or_else(|| format!("Unbekannte Paketquelle: {}", one()))?;
            let (id, name) = (&offer.id, &offer.name);
            if kind == "quelle-einbinden" {
                if offer.enabled {
                    return Err(format!("{name} ist schon eingebunden."));
                }
                if offer.official {
                    return Ok(Plan {
                        title: format!("Paketquelle {name} einbinden?"),
                        lines: vec![
                            format!("Paketliste von [{id}] laden (Server wie bei core und extra)"),
                            format!("Abschnitt [{id}] am Ende von /etc/pacman.conf eintragen"),
                        ],
                        note: format!("{} Vorher entsteht ein Snapshot.", offer.warning),
                        confirm: "Einbinden".into(),
                        done: format!(
                            "{name} ist eingebunden. Vor dem ersten Installieren daraus bitte das System aktualisieren, \
                             damit 32-Bit- und 64-Bit-Pakete zueinander passen."
                        ),
                        args: vec!["quelle-einbinden".into(), id.clone()],
                    });
                }
                return Ok(Plan {
                    title: format!("Paketquelle {name} einbinden?"),
                    lines: vec![
                        format!("dem Schlüssel von {name} vertrauen: {}", spaced(CHAOTIC_KEY)),
                        "chaotic-keyring und chaotic-mirrorlist installieren (weitere Schlüssel der Quelle, Liste ihrer Server)".into(),
                        format!("Abschnitt [{id}] am Ende von /etc/pacman.conf eintragen"),
                    ],
                    note: format!(
                        "{} Die Quelle steht am Ende: Gibt es ein Paket auch bei Arch Linux oder MikOS, gilt weiter deren Fassung. \
                         Vorher entsteht ein Snapshot.",
                        offer.warning
                    ),
                    confirm: "Einbinden".into(),
                    done: format!("{name} ist eingebunden. Pakete daraus installiert „sudo pacman -S <Name>“; sie werden mit dem System aktualisiert."),
                    args: vec!["quelle-einbinden".into(), id.clone()],
                });
            }
            if !offer.enabled {
                return Err(format!("{name} ist nicht eingebunden."));
            }
            if !offer.ours {
                return Err(format!("{name} wurde nicht von MikOS Cockpit eingetragen – die Quelle bleibt, wie sie ist."));
            }
            if offer.official {
                return Ok(Plan {
                    title: format!("Paketquelle {name} austragen?"),
                    lines: vec![format!("Abschnitt [{id}] aus /etc/pacman.conf entfernen")],
                    note: "Pakete, die aus dieser Quelle installiert sind, bleiben – sie bekommen dann aber keine Aktualisierungen mehr. \
                           Das Werkzeug nennt sie am Ende."
                        .into(),
                    confirm: "Austragen".into(),
                    done: format!("{name} ist ausgetragen."),
                    args: vec!["quelle-entfernen".into(), id.clone()],
                });
            }
            Ok(Plan {
                title: format!("Paketquelle {name} austragen?"),
                lines: vec![
                    format!("Abschnitt [{id}] aus /etc/pacman.conf entfernen"),
                    "chaotic-keyring und chaotic-mirrorlist entfernen".into(),
                    format!("Schlüssel {} wieder herausnehmen (wenn die Seite ihn eingetragen hat)", spaced(CHAOTIC_KEY)),
                ],
                note: "Pakete, die aus dieser Quelle installiert sind, bleiben – sie bekommen dann aber keine Aktualisierungen mehr. \
                       Das Werkzeug nennt sie am Ende."
                    .into(),
                confirm: "Austragen".into(),
                done: format!("{name} ist ausgetragen."),
                args: vec!["quelle-entfernen".into(), id.clone()],
            })
        }
        "hardware-einrichten" => {
            let hw = &state.hardware;
            if !hw.rules {
                return Err("Die Hardware-Regeln fehlen (/usr/lib/mikos-cockpit/hardware-regeln) – mikos-cockpit neu installieren.".into());
            }
            // ohne Auswahl: alles, was fehlt
            let wanted: Vec<&crate::hardware::Item> = if items.is_empty() {
                hw.items.iter().filter(|i| !i.ok).collect()
            } else {
                let mut out = Vec::new();
                for id in items {
                    let item = hw.items.iter().find(|i| i.id == *id).ok_or_else(|| format!("„{id}“ trifft auf diesen Rechner nicht zu."))?;
                    if item.ok {
                        return Err(format!("{} ist schon eingerichtet.", item.name));
                    }
                    out.push(item);
                }
                out
            };
            if wanted.is_empty() {
                return Err("Für die Hardware fehlt nichts.".into());
            }
            let mut lines = Vec::new();
            let mut hints = Vec::new();
            for item in &wanted {
                let parts = item.todo();
                lines.push(format!("{} – {}: {}", item.area, item.name, parts.join("; ")));
                if !item.hint.is_empty() {
                    hints.push(item.hint.clone());
                }
            }
            hints.dedup();
            Ok(Plan {
                title: if wanted.len() == 1 { format!("{} einrichten?", wanted[0].name) } else { format!("Hardware einrichten ({} Punkte)?", wanted.len()) },
                lines,
                note: format!(
                    "Die Pakete kommen aus den Paketquellen von Arch Linux. {}{SNAPSHOT_NOTE} Ist das System nicht aktuell, lädt pacman die \
                     Pakete nicht – dann erst aktualisieren (sudo pacman -Syu) und noch einmal versuchen.",
                    hints.iter().map(|h| format!("{h} ")).collect::<String>()
                ),
                confirm: "Einrichten".into(),
                done: format!("Eingerichtet: {}.", wanted.iter().map(|i| i.name.as_str()).collect::<Vec<_>>().join(", ")),
                args: std::iter::once("hardware-einrichten".to_string()).chain(wanted.iter().map(|i| i.id.clone())).collect(),
            })
        }
        "standard-kernel" => {
            let k = one();
            let kernel = state.kernels.installed.iter().find(|x| x.kind == k && !k.is_empty()).ok_or("Diesen Kernel gibt es hier nicht.")?;
            let boot = &state.boot;
            if boot.state != "ok" {
                return Err("Das Bootmenü (Limine) ließ sich nicht lesen.".into());
            }
            if !boot.settable {
                return Err(boot.note.clone());
            }
            if !kernel.in_boot_menu {
                return Err(format!("{} steht nicht im Bootmenü – erst „Ins Bootmenü“ eintragen.", kernel.package));
            }
            if kernel.boot_default {
                return Err(format!("{} ist schon der Standard-Kernel.", kernel.package));
            }
            let order: Vec<&str> =
                std::iter::once(kernel.package.as_str()).chain(boot.kernels.iter().map(String::as_str).filter(|p| *p != kernel.package)).collect();
            let wait = if boot.timeout.is_empty() { String::new() } else { format!(" nach {} Sekunden", boot.timeout) };
            let mut lines = vec![format!("Limine startet ohne Wahl{wait}: {}", kernel.package)];
            lines.push(if boot.remember_last {
                "bisher: der zuletzt gewählte Eintrag – das Bootmenü merkt sich die Wahl danach nicht mehr".to_string()
            } else {
                format!("bisher: {}", if boot.default_kernel.is_empty() { "unklar" } else { &boot.default_kernel })
            });
            lines.push(format!("Reihenfolge im Bootmenü danach: {}", order.join(", ")));
            lines.push(format!("dafür: BOOT_ORDER in /etc/default/limine nennt {} zuerst; limine-mkinitcpio trägt ihn neu ein", kernel.package));
            Ok(Plan {
                title: format!("{} als Standard-Kernel?", kernel.package),
                lines,
                note: "Die anderen Kernel bleiben im Bootmenü zur Wahl – die Wahl gilt dann nur für diesen Start. Das Eintragen \
                       dauert etwa zehn Sekunden. Vorher entsteht ein Snapshot (für /etc/default/limine); die limine.conf liegt auf \
                       der EFI-Partition, die kein Snapshot erfasst – eine Kopie kommt nach /var/lib/desktop-studio. Stimmt das \
                       Ergebnis nicht, stellt das Werkzeug den vorherigen Stand wieder her."
                    .into(),
                confirm: "Festlegen".into(),
                done: format!("{} startet jetzt ohne Wahl.", kernel.package),
                args: vec!["standard-kernel".into(), k.to_string()],
            })
        }
        "bootmenue-eintragen" => {
            let k = one();
            let kernel = state.kernels.installed.iter().find(|x| x.kind == k && !k.is_empty()).ok_or("Diesen Kernel gibt es hier nicht.")?;
            let boot = &state.boot;
            if boot.state != "ok" {
                return Err("Das Bootmenü (Limine) ließ sich nicht lesen.".into());
            }
            if kernel.in_boot_menu {
                return Err(format!("{} steht schon im Bootmenü.", kernel.package));
            }
            Ok(Plan {
                title: format!("{} ins Bootmenü eintragen?", kernel.package),
                lines: vec![format!("limine-mkinitcpio {}: Initramfs bauen und den Eintrag unter „{}“ schreiben", kernel.package, boot.os)],
                note: "Das erledigen sonst die Limine-Werkzeuge beim Installieren eines Kernels. Kein Snapshot: Es ändert sich nur \
                       das Bootmenü auf der EFI-Partition; die Limine-Werkzeuge legen selbst eine Kopie an (limine.conf.old)."
                    .into(),
                confirm: "Eintragen".into(),
                done: format!("{} steht im Bootmenü.", kernel.package),
                args: vec!["bootmenue-eintragen".into(), k.to_string()],
            })
        }
        "aktualisieren" => {
            if items.is_empty() {
                return Err("Erst nach Updates suchen – es steht keine Aktualisierung aus.".into());
            }
            if let Some(bad) = items.iter().find(|n| !valid_package(n)) {
                return Err(format!("Unerwarteter Paketname: {bad}"));
            }
            let n = items.len();
            let shown: Vec<&str> = items.iter().take(6).map(String::as_str).collect();
            let rest = if n > shown.len() { format!(" und {} weitere", n - shown.len()) } else { String::new() };
            let mut lines = vec![format!(
                "{} aus den Paketquellen (pacman -Syu): {}{rest}",
                if n == 1 { "1 Paket".to_string() } else { format!("{n} Pakete") },
                shown.join(", ")
            )];
            if state.can.flatpak {
                lines.push("danach die Flatpak-Apps (flatpak update)".into());
            }
            // Ein neuer Kernel (oder ein neues Modul dazu) wird erst nach einem Neustart benutzt.
            let kernel = items.iter().any(|name| {
                KERNELS.iter().any(|(_, k, _, _)| name == k || name.starts_with(&format!("{k}-")))
                    || state.kernels.installed.iter().any(|k| name == &k.package)
            });
            Ok(Plan {
                title: "System aktualisieren?".into(),
                lines,
                note: format!(
                    "{SNAPSHOT_NOTE} {}Das kann einige Minuten dauern; die App zeigt laufend, was geschieht. Was in der Zwischenzeit \
                     dazugekommen ist, wird mit aktualisiert. Stellt pacman eine Frage, die sich nicht von selbst beantworten lässt \
                     (etwa bei einem Paketkonflikt), bricht es ab, ohne etwas zu ändern – dann im Terminal „sudo pacman -Syu“.",
                    if kernel { "Ein neuer Kernel ist dabei: danach neu starten. " } else { "" }
                ),
                confirm: "Aktualisieren".into(),
                done: if kernel {
                    "Das System ist aktualisiert. Bitte neu starten – ein neuer Kernel ist dabei.".into()
                } else {
                    "Das System ist aktualisiert.".into()
                },
                args: vec!["aktualisieren".into()],
            })
        }
        // --- Energie und Akku (seit 0.27) ---
        "energie" => {
            let p = &state.power;
            if !p.battery {
                return Err("Dieser Rechner hat keinen Akku – die Energieverwaltung bleibt, wie sie ist.".into());
            }
            match one() {
                "tlp" => {
                    if p.manager == "tlp" && !p.switcher_missing {
                        return Err("TLP ist schon eingerichtet.".into());
                    }
                    let mut lines = Vec::new();
                    if state.installed.contains_key("power-profiles-daemon") {
                        lines.push("power-profiles-daemon ausschalten und entfernen (beide zugleich vertragen sich nicht)".into());
                    }
                    lines.push("tlp und tlp-pd installieren".into());
                    lines.push("tlp.service und tlp-pd.service einschalten".into());
                    Ok(Plan {
                        title: "Energieverwaltung auf TLP umstellen?".into(),
                        lines,
                        note: format!(
                            "{SNAPSHOT_NOTE} TLP spart auch im Leerlauf und wechselt je nach Netz- oder Akkubetrieb selbst das Profil; \
                             die Auswahl im Akku-Symbol von Plasma bleibt (über tlp-pd). TLP schaltet USB-Geräte und Geräte im Rechner \
                             sparsamer – zeigt sich danach etwas Ungewohntes (Dock, Ruhezustand), führt „Zurück zum Standard“ hierher zurück."
                        ),
                        confirm: "Umstellen".into(),
                        done: "TLP verwaltet jetzt die Energie. Die Energieprofile stehen weiter im Akku-Symbol.".into(),
                        args: vec!["energie".into(), "tlp".into()],
                    })
                }
                "standard" => {
                    if p.manager != "tlp" {
                        return Err("TLP ist nicht installiert – es gilt schon der Standard.".into());
                    }
                    let mut lines = Vec::new();
                    if p.limit {
                        lines.push("Ladegrenze aufheben".into());
                    }
                    lines.push("tlp.service und tlp-pd.service ausschalten, tlp und tlp-pd entfernen".into());
                    lines.push("power-profiles-daemon installieren und einschalten".into());
                    Ok(Plan {
                        title: "Zurück zu den Energieprofilen von Plasma?".into(),
                        lines,
                        note: SNAPSHOT_NOTE.into(),
                        confirm: "Zurückstellen".into(),
                        done: "Die Energieprofile von Plasma (power-profiles-daemon) verwalten wieder die Energie.".into(),
                        args: vec!["energie".into(), "standard".into()],
                    })
                }
                other => Err(format!("Unbekannte Energieverwaltung: {other}")),
            }
        }
        "ladegrenze" => {
            let p = &state.power;
            let Some(bat) = p.batteries.first().filter(|b| b.limit) else {
                return Err(if p.limit_note.is_empty() { "Dieser Rechner hat keinen Akku.".to_string() } else { p.limit_note.clone() });
            };
            if p.manager != "tlp" {
                return Err("Die Ladegrenze setzt TLP – erst die Energieverwaltung auf TLP umstellen.".into());
            }
            let stop: u32 = one().parse().map_err(|_| format!("Unerwartete Ladegrenze: {}", one()))?;
            if !crate::power::LIMITS.contains(&stop) {
                return Err(format!("Unerwartete Ladegrenze: {stop}"));
            }
            if stop == 100 {
                return Ok(Plan {
                    title: "Ladegrenze aufheben?".into(),
                    lines: vec![format!("{} entfernen", crate::power::TLP_CONF), "den Akku wieder bis 100 % laden".into()],
                    note: "Vorher entsteht ein Snapshot.".into(),
                    confirm: "Aufheben".into(),
                    done: "Der Akku lädt wieder voll.".into(),
                    args: vec!["ladegrenze".into(), "aus".into()],
                });
            }
            let start = crate::power::start_for(stop, bat.limit_start);
            let mut lines = vec![format!("Laden endet bei {stop} %")];
            if start > 0 {
                lines.push(format!("geladen wird erst wieder unter {start} %"));
            }
            lines.push(format!("eingetragen in {} – TLP setzt die Grenze bei jedem Start neu", crate::power::TLP_CONF));
            Ok(Plan {
                title: format!("Akku nur bis {stop} % laden?"),
                lines,
                note: "Das schont den Akku, wenn das Notebook meist am Netz hängt. Nicht jedes Gerät nimmt jeden Wert an – \
                       das Werkzeug zeigt am Ende, was nun gilt. Für unterwegs: „Einmal voll laden“. Vorher entsteht ein Snapshot."
                    .into(),
                confirm: "Einstellen".into(),
                done: format!("Die Ladegrenze steht auf {stop} %."),
                args: vec!["ladegrenze".into(), start.to_string(), stop.to_string()],
            })
        }
        "vollladen" => {
            let p = &state.power;
            if !p.limit || p.manager != "tlp" {
                return Err("Einmal voll laden gibt es nur mit TLP und einer Ladegrenze.".into());
            }
            Ok(Plan {
                title: "Den Akku einmal voll laden?".into(),
                lines: vec!["Die Ladegrenze wird ausgesetzt, bis das Notebook neu startet oder vom Netz geht (tlp fullcharge)".into()],
                note: "Das Netzteil muss angeschlossen sein. Auf der Platte ändert sich nichts.".into(),
                confirm: "Voll laden".into(),
                done: "Der Akku lädt jetzt bis 100 %.".into(),
                args: vec!["vollladen".into()],
            })
        }
        "snapshot-anlegen" | "snapshots-loeschen" | "snapshots-aufraeumen" => {
            let snaps = &state.cleanup.snapshots;
            if snaps.state != "ok" {
                return Err("Die Snapshots lassen sich hier nicht lesen – ohne Liste ändere ich nichts.".into());
            }
            if snaps.booted > 0 {
                return Err(format!(
                    "Das System läuft gerade aus Snapshot {} (über das Bootmenü gestartet). Erst entscheiden: diesen Stand wiederherstellen oder normal neu starten.",
                    snaps.booted
                ));
            }
            match kind {
                "snapshot-anlegen" => {
                    let description = snapshot_description(one())?;
                    Ok(Plan {
                        title: "Snapshot anlegen?".into(),
                        lines: vec![format!("Beschreibung: {description}"), "hält den jetzigen Stand des Systems fest (ohne /home)".into()],
                        note: "Ein Snapshot von Hand bleibt, bis du ihn löschst – das Aufräumen von snapper lässt ihn stehen. \
                               Er erscheint auch im Bootmenü unter „Snapshots“, solange dort Platz ist."
                            .into(),
                        confirm: "Anlegen".into(),
                        done: "Der Snapshot ist angelegt.".into(),
                        args: vec!["snapshot-anlegen".into(), description],
                    })
                }
                "snapshots-loeschen" => {
                    if items.is_empty() {
                        return Err("Nichts ausgewählt.".into());
                    }
                    let mut numbers = BTreeSet::new();
                    for item in items {
                        let n: u64 = item.parse().map_err(|_| format!("Keine Snapshot-Nummer: {item}"))?;
                        let snap = snaps.items.iter().find(|s| s.number == n).ok_or_else(|| format!("Snapshot {n} gibt es nicht (mehr) – Liste neu laden."))?;
                        numbers.insert(n);
                        // „vorher“ und „nachher“ eines Paketvorgangs gehören zusammen
                        let partner = match snap.kind.as_str() {
                            "post" => snaps.items.iter().find(|s| s.kind == "pre" && s.number == snap.pre_number),
                            "pre" => snaps.items.iter().find(|s| s.kind == "post" && s.pre_number == n),
                            _ => None,
                        };
                        numbers.extend(partner.map(|s| s.number));
                    }
                    if numbers.len() > 100 {
                        return Err("Höchstens 100 Snapshots auf einmal.".into());
                    }
                    let lines: Vec<String> = snaps
                        .items
                        .iter()
                        .filter(|s| numbers.contains(&s.number))
                        .map(|s| {
                            let what = if s.description.is_empty() { s.origin.clone() } else { s.description.clone() };
                            let pair = if items.contains(&s.number.to_string()) { "" } else { " (gehört zum gewählten Paketvorgang)" };
                            format!("{} · {} · {}{}", s.number, s.date, what, pair)
                        })
                        .collect();
                    let all = numbers.len() == snaps.items.len();
                    Ok(Plan {
                        title: if numbers.len() == 1 { "Diesen Snapshot löschen?".into() } else { format!("{} Snapshots löschen?", numbers.len()) },
                        lines,
                        note: format!(
                            "Gelöschte Snapshots lassen sich nicht zurückholen; zu diesen Ständen kann der Rechner dann nicht mehr zurückgehen. \
                             Das laufende System ändert sich nicht. Die Einträge im Bootmenü verschwinden mit.{}",
                            if all { " Achtung: Danach gibt es keinen Snapshot mehr." } else { "" }
                        ),
                        confirm: "Löschen".into(),
                        done: if numbers.len() == 1 { "Der Snapshot ist gelöscht.".into() } else { format!("{} Snapshots sind gelöscht.", numbers.len()) },
                        args: std::iter::once("snapshots-loeschen".to_string()).chain(numbers.iter().map(u64::to_string)).collect(),
                    })
                }
                _ => {
                    let by_rule = snaps.items.iter().filter(|s| !s.cleanup.is_empty()).count();
                    if by_rule == 0 {
                        return Err("Es gibt keine Snapshots, die das Aufräumen erfassen würde.".into());
                    }
                    Ok(Plan {
                        title: "Snapshots jetzt aufräumen?".into(),
                        lines: vec![
                            format!("{by_rule} von {} Snapshots unterliegen einer Aufräum-Regel", snaps.items.len()),
                            "gelöscht werden davon die ältesten, soweit sie über den Grenzen von snapper liegen (snapper cleanup)".into(),
                        ],
                        note: "Das ist derselbe Lauf, den snapper sonst täglich selbst macht (Grenzen in /etc/snapper/configs/root). \
                               Snapshots von Hand bleiben stehen. Liegt nichts über den Grenzen, wird nichts gelöscht."
                            .into(),
                        confirm: "Aufräumen".into(),
                        done: "Die Snapshots sind aufgeräumt.".into(),
                        args: vec!["snapshots-aufraeumen".into()],
                    })
                }
            }
        }
        _ => Err(format!("Unbekannter Eingriff: {kind}")),
    }
}

/// Prüft die Beschreibung für einen Snapshot von Hand: eine Zeile, 1 bis 80 Zeichen, nur
/// Buchstaben, Ziffern, Leerzeichen und übliche Satzzeichen (dieselbe Regel wie im Werkzeug).
pub fn snapshot_description(text: &str) -> Result<String, String> {
    let d = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if d.is_empty() {
        return Err("Bitte eine kurze Beschreibung eingeben – daran erkennst du den Snapshot später wieder.".into());
    }
    if d.chars().count() > 80 {
        return Err("Die Beschreibung ist zu lang (höchstens 80 Zeichen).".into());
    }
    if let Some(bad) = d.chars().find(|c| !(c.is_alphanumeric() || " .,:;()_+-/#!?".contains(*c))) {
        return Err(format!("Das Zeichen „{bad}“ geht in der Beschreibung nicht (erlaubt: Buchstaben, Ziffern und . , : ; ( ) _ + - / # ! ?)."));
    }
    if d.starts_with('-') {
        return Err("Die Beschreibung darf nicht mit „-“ beginnen.".into());
    }
    Ok(d)
}

/// Fingerabdruck in Vierergruppen, wie gpg ihn zeigt.
fn spaced(fingerprint: &str) -> String {
    fingerprint.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join(" ")
}

/// „==> finished: 3 packages removed (disk space saved: 120.50 MiB)“ (paccache) auf Deutsch.
fn paccache_done(line: &str) -> Option<String> {
    let rest = line.strip_prefix("==> finished: ")?;
    let (count, rest) = rest.split_once(" packages removed")?;
    let saved = rest.split_once("disk space saved: ").and_then(|(_, r)| r.strip_suffix(')')).unwrap_or("");
    let saved = if saved.is_empty() { String::new() } else { format!(", {} frei geworden", saved.replace('.', ",")) };
    Some(format!("{count} Paketdateien gelöscht{saved}."))
}

/// Führt einen Plan aus: `pkexec system-aendern …`. Ergebnis: die Meldung für die Oberfläche.
pub fn apply(runner: &mut dyn Runner, tools: &Tools, plan: &Plan) -> Result<String, String> {
    apply_lines(runner, tools, plan, &mut |_| {})
}

/// Wie [`apply`]; jede Zeile, die das Werkzeug schreibt, geht schon während des Laufs an `on_line`.
pub fn apply_lines(runner: &mut dyn Runner, tools: &Tools, plan: &Plan, on_line: &mut dyn FnMut(&str)) -> Result<String, String> {
    let tool = tools.change.as_ref().ok_or("Das Werkzeug für Änderungen fehlt – mikos-cockpit neu installieren.")?;
    let mut args = vec![tool.to_string_lossy().into_owned()];
    args.extend(plan.args.iter().cloned());
    match runner.run_lines("pkexec", &args, on_line) {
        Err(e) => Err(format!("pkexec ließ sich nicht starten: {e}")),
        Ok(out) if out.code == 0 => {
            let mut text = plan.done.clone();
            for line in out.text.lines().map(str::trim) {
                if let Some(numbers) = line.strip_prefix("Neue Snapshots:") {
                    text.push_str(&format!(" Snapshots dazu: {}.", numbers.trim().replace(' ', ", ")));
                } else if let Some(n) = line.strip_prefix("Snapshot ").and_then(|r| r.strip_suffix(" angelegt.")) {
                    text.push_str(&format!(" Snapshot {n} davor."));
                } else if line.starts_with("Hinweis:") || line.starts_with("Aufgeräumt:") {
                    text.push(' ');
                    text.push_str(line);
                } else if let Some(done) = paccache_done(line) {
                    text.push(' ');
                    text.push_str(&done);
                }
            }
            Ok(text)
        }
        // pkexec: 126 – Anmeldung abgebrochen, 127 – nicht erlaubt; das Werkzeug lief dann nicht
        Ok(out) if out.code == 126 => Err("Abgebrochen – es wurde kein Passwort eingegeben. Nichts geändert.".into()),
        Ok(out) if out.code == 127 => Err("Nicht erlaubt – die Anmeldung als Verwalter hat nicht geklappt. Nichts geändert.".into()),
        Ok(out) => {
            let lines: Vec<&str> = out.text.lines().filter(|l| !l.trim().is_empty()).collect();
            let tail = lines[lines.len().saturating_sub(12)..].join("\n");
            Err(format!("Das hat nicht geklappt (Rückgabewert {}):\n{tail}", out.code))
        }
    }
}

/// Die Flatpak-Apps des Benutzers aktualisieren (die des Systems erledigt `system-aendern
/// aktualisieren`). Braucht keine Verwalterrechte. `None`, wenn der Benutzer keine eigenen hat.
pub fn update_user_flatpaks(runner: &mut dyn Runner, on_line: &mut dyn FnMut(&str)) -> Option<Result<String, String>> {
    let list = ["--user", "list", "--app", "--columns=application"].map(String::from);
    let apps = runner.run("flatpak", &list).ok().filter(|o| o.code == 0)?;
    if apps.text.trim().is_empty() {
        return None;
    }
    on_line("==> Flatpak-Apps des Benutzers (flatpak update --user)");
    let args = ["--user", "update", "--noninteractive"].map(String::from);
    Some(match runner.run_lines("flatpak", &args, on_line) {
        Ok(out) if out.code == 0 => Ok("Die eigenen Flatpak-Apps sind ebenfalls aktuell.".into()),
        Ok(out) => Err(format!("Die eigenen Flatpak-Apps ließen sich nicht aktualisieren: {}", first_line(&out.text))),
        Err(e) => Err(format!("Die eigenen Flatpak-Apps ließen sich nicht aktualisieren: {e}")),
    })
}

// --- Fassungen vergleichen -------------------------------------------------------------------

/// Vergleicht zwei Paketfassungen wie pacman (`vercmp`): Epoche, Fassung, dann – wenn beide eine
/// haben – das Release.
pub fn vercmp(a: &str, b: &str) -> Ordering {
    if a == b {
        return Ordering::Equal;
    }
    let (ea, va, ra) = split_evr(a);
    let (eb, vb, rb) = split_evr(b);
    rpmvercmp(ea, eb).then_with(|| rpmvercmp(va, vb)).then_with(|| match (ra, rb) {
        (Some(x), Some(y)) => rpmvercmp(x, y),
        _ => Ordering::Equal,
    })
}

fn split_evr(s: &str) -> (&str, &str, Option<&str>) {
    let digits = s.bytes().take_while(u8::is_ascii_digit).count();
    let (epoch, rest) = if s.as_bytes().get(digits) == Some(&b':') { (if digits == 0 { "0" } else { &s[..digits] }, &s[digits + 1..]) } else { ("0", s) };
    match rest.rfind('-') {
        Some(i) => (epoch, &rest[..i], Some(&rest[i + 1..])),
        None => (epoch, rest, None),
    }
}

/// Der Vergleich von Fassungsteilen aus RPM, wie ihn pacman übernommen hat.
fn rpmvercmp(a: &str, b: &str) -> Ordering {
    if a == b {
        return Ordering::Equal;
    }
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let (mut one, mut two, mut end1, mut end2) = (0, 0, 0, 0);
    while one < a.len() && two < b.len() {
        while one < a.len() && !a[one].is_ascii_alphanumeric() {
            one += 1;
        }
        while two < b.len() && !b[two].is_ascii_alphanumeric() {
            two += 1;
        }
        if one >= a.len() || two >= b.len() {
            break;
        }
        // verschieden lange Trenner: die mit dem kürzeren ist älter
        if one - end1 != two - end2 {
            return (one - end1).cmp(&(two - end2));
        }
        end1 = one;
        end2 = two;
        let numeric = a[one].is_ascii_digit();
        let same = |c: u8| if numeric { c.is_ascii_digit() } else { c.is_ascii_alphabetic() };
        while end1 < a.len() && same(a[end1]) {
            end1 += 1;
        }
        while end2 < b.len() && same(b[end2]) {
            end2 += 1;
        }
        // verschiedene Arten (Zahl gegen Buchstaben): Zahlen sind neuer
        if end2 == two {
            return if numeric { Ordering::Greater } else { Ordering::Less };
        }
        let (mut s1, mut s2) = (&a[one..end1], &b[two..end2]);
        if numeric {
            while s1.first() == Some(&b'0') {
                s1 = &s1[1..];
            }
            while s2.first() == Some(&b'0') {
                s2 = &s2[1..];
            }
            if s1.len() != s2.len() {
                return s1.len().cmp(&s2.len());
            }
        }
        match s1.cmp(s2) {
            Ordering::Equal => {}
            other => return other,
        }
        one = end1;
        two = end2;
    }
    if one >= a.len() && two >= b.len() {
        return Ordering::Equal;
    }
    // Ein übrig gebliebener Buchstabenteil ist nie neuer als nichts.
    let one_alpha = one < a.len() && a[one].is_ascii_alphabetic();
    let two_alpha = two < b.len() && b[two].is_ascii_alphabetic();
    if (one >= a.len() && !two_alpha) || one_alpha {
        Ordering::Less
    } else {
        Ordering::Greater
    }
}

// --- Ausgabe ---------------------------------------------------------------------------------

/// Bytes lesbar, wie KDE sie zeigt: „15,3 MiB“.
pub fn human(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    #[allow(clippy::cast_precision_loss)]
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit]).replace('.', ",")
    }
}

impl State {
    /// Als JSON für die Oberfläche.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    /// Als Text (`mikos-cockpit --system`). `now`: Sekunden seit 1970.
    pub fn text(&self, now: u64) -> String {
        let mut out = vec!["System (nur gelesen, nichts geändert)".to_string()];
        let k = &self.kernels;
        let kernels: Vec<String> = k
            .installed
            .iter()
            .map(|x| {
                let mut flags = Vec::new();
                if x.running {
                    flags.push("läuft");
                }
                if x.lts {
                    flags.push("LTS");
                }
                let flags = if flags.is_empty() { String::new() } else { format!(" ({})", flags.join(", ")) };
                format!("{} {}{flags}", x.package, if x.version.is_empty() { &x.release } else { &x.version })
            })
            .collect();
        out.push(format!("Kernel:          {}", if kernels.is_empty() { "keiner gefunden".to_string() } else { kernels.join(" · ") }));
        out.push(format!("Läuft:           {}", if k.running.is_empty() { "unbekannt" } else { &k.running }));
        out.push(format!("Neustart nötig:  {}", if k.reboot { "ja – der laufende Kernel ist nicht mehr installiert" } else { "nein" }));
        if !k.installed.is_empty() && !k.lts {
            out.push("Reserve-Kernel:  keiner (kein LTS-Kernel installiert)".to_string());
        }
        if k.liquorix_source {
            out.push(format!("Liquorix-Quelle: eingetragen ({})", if k.liquorix_ours { "von MikOS Cockpit" } else { "von Hand" }));
        }
        let b = &self.boot;
        match b.state.as_str() {
            "ok" => {
                out.push(format!("Bootmenü:        {} ({}): {}", b.os, b.conf, if b.kernels.is_empty() { "kein Kernel".to_string() } else { b.kernels.join(", ") }));
                let start = if b.remember_last {
                    "der zuletzt gewählte Eintrag".to_string()
                } else if b.default_kernel.is_empty() {
                    "unklar".to_string()
                } else {
                    b.default_kernel.clone()
                };
                let wait = if b.timeout.is_empty() { String::new() } else { format!(" (nach {} s)", b.timeout) };
                out.push(format!("  ohne Wahl:     {start}{wait}"));
                let missing: Vec<&str> = k.installed.iter().filter(|x| !x.in_boot_menu).map(|x| x.package.as_str()).collect();
                if !missing.is_empty() {
                    out.push(format!("  fehlt:         {}", missing.join(", ")));
                }
                if !b.note.is_empty() {
                    out.push(format!("  Hinweis:       {}", b.note));
                }
            }
            "unlesbar" => out.push(format!("Bootmenü:        {}", b.note)),
            _ => out.push("Bootmenü:        kein Limine gefunden".to_string()),
        }
        let d = &self.drivers;
        if d.gpus.is_empty() {
            out.push("Grafik:          keine Grafikkarte gefunden".to_string());
        }
        for g in &d.gpus {
            let driver = if g.driver.is_empty() { "kein Treiber geladen".to_string() } else { format!("Treiber {}", g.driver) };
            out.push(format!("Grafik:          {} {} ({}) · {driver}", g.vendor, g.name, g.ids));
            let packages: Vec<String> =
                g.packages.iter().map(|p| if p.version.is_empty() { format!("{} fehlt", p.name) } else { format!("{} {}", p.name, p.version) }).collect();
            out.push(format!("  Pakete:        {}", packages.join(", ")));
            if !g.profile.is_empty() {
                out.push(format!("  Regel:         {} – {}", g.profile, if g.profile_installed { "Pakete vollständig" } else { "Pakete fehlen" }));
            }
        }
        if !d.nvidia_missing.is_empty() {
            out.push(format!("NVIDIA-Modul fehlt für: {}", d.nvidia_missing.join(", ")));
        }
        for u in &d.unbound {
            out.push(format!("Ohne Treiber:    {} – {} ({}, {})", u.kind, u.name, u.ids, u.slot));
        }
        let h = &self.hardware;
        if !h.rules {
            out.push("Hardware:        keine Regeln (hardware-regeln fehlt)".to_string());
        }
        for i in &h.items {
            out.push(format!(
                "Hardware:        {} – {}: {}",
                i.area,
                i.name,
                if i.ok { "eingerichtet".to_string() } else { format!("fehlt ({})", i.todo().join("; ")) }
            ));
        }
        let radios = |list: &[crate::hardware::Radio]| {
            list.iter().map(|r| if r.driver.is_empty() { r.name.clone() } else { format!("{} ({})", r.name, r.driver) }).collect::<Vec<_>>().join(", ")
        };
        out.push(format!("WLAN:            {}", if h.wifi.is_empty() { "keins gefunden".to_string() } else { radios(&h.wifi) }));
        out.push(format!("Bluetooth:       {}", if h.bluetooth.is_empty() { "keins gefunden".to_string() } else { radios(&h.bluetooth) }));
        if !h.journal {
            out.push("Firmware:        Kernel-Protokoll nicht lesbar".to_string());
        } else if h.firmware_missing.is_empty() {
            out.push("Firmware:        alles geladen".to_string());
        } else {
            out.push(format!("Firmware fehlt:  {}", h.firmware_missing.join(", ")));
        }
        out.push("Energie und Akku:".to_string());
        out.extend(self.power.text());
        out.push(format!("Paketquellen:    {}", if self.sources.active.is_empty() { "keine gefunden".to_string() } else { self.sources.active.join(", ") }));
        for o in &self.sources.offers {
            let state = match (o.enabled, o.ours) {
                (true, true) => "eingebunden (von MikOS Cockpit)",
                (true, false) => "eingebunden (von Hand)",
                _ => "nicht eingebunden",
            };
            out.push(format!("  zusätzlich:    {} – {state}", o.name));
        }
        let c = &self.cleanup;
        out.push(format!(
            "Verwaist:        {}",
            if c.orphans.is_empty() {
                "keine Pakete".to_string()
            } else {
                format!("{} Pakete, {} ({})", c.orphans.len(), human(c.orphans_bytes), c.orphans.iter().map(|o| o.name.as_str()).collect::<Vec<_>>().join(", "))
            }
        ));
        let cache = &c.cache;
        out.push(format!(
            "Zwischenspeicher: {} in {} Paketen; ältere Fassungen {} ({}), nicht mehr installiert {} ({}); wöchentlich aufräumen: {}",
            human(cache.bytes),
            cache.files,
            human(cache.old_bytes),
            cache.old_files,
            human(cache.gone_bytes),
            cache.gone_files,
            if cache.timer { "an" } else { "aus" }
        ));
        let s = &c.snapshots;
        out.push(format!(
            "Snapshots:       {}",
            match s.state.as_str() {
                "ok" if s.count == 0 => "keine".to_string(),
                "ok" => format!("{} (ältester {}, jüngster {})", s.count, s.oldest, s.newest),
                "missing" => "snapper ist nicht installiert".to_string(),
                "denied" => "nur mit Verwalterrechten lesbar".to_string(),
                _ => format!("nicht lesbar: {}", s.note),
            }
        ));
        let u = &self.updates;
        out.push(format!(
            "Letzte Aktualisierung: {}",
            if u.last_upgrade_text.is_empty() {
                "unbekannt".to_string()
            } else {
                let days = if u.last_upgrade > 0 && now >= u.last_upgrade { format!(", vor {} Tagen", (now - u.last_upgrade) / 86_400) } else { String::new() };
                format!("{} Uhr ({} Pakete{days})", u.last_upgrade_text, u.last_upgrade_packages)
            }
        ));
        for n in &self.notes {
            out.push(format!("Hinweis:         {n}"));
        }
        out.join("\n")
    }
}

#[cfg(test)]
mod energie {
    use super::*;
    use crate::power::{Battery, Power};

    fn state(manager: &str, limit: bool, start: bool) -> State {
        let mut s = State { can: Abilities { change: true, ..Abilities::default() }, ..State::default() };
        s.power = Power {
            battery: true,
            manager: manager.into(),
            limit,
            batteries: vec![Battery { name: "BAT0".into(), limit, limit_start: start, ..Battery::default() }],
            limit_note: if limit { String::new() } else { "Für dieses Gerät bietet der Kernel keine Ladegrenze an.".into() },
            ..Power::default()
        };
        if manager == "standard" {
            s.installed.insert("power-profiles-daemon".into(), "0.30-1".into());
        }
        s
    }
    fn one(v: &str) -> Vec<String> {
        vec![v.to_string()]
    }

    #[test]
    fn umstellen_und_zurueck() {
        let p = plan(&state("standard", false, false), "energie", &one("tlp")).unwrap();
        assert_eq!(p.args, ["energie", "tlp"]);
        assert_eq!(p.lines.len(), 3);
        assert!(p.lines[0].starts_with("power-profiles-daemon ausschalten") && p.note.contains("Snapshot"));
        assert_eq!(plan(&state("tlp", false, false), "energie", &one("tlp")).unwrap_err(), "TLP ist schon eingerichtet.");
        // TLP von Hand ohne tlp-pd: der Plan ergänzt den Schalter
        let mut half = state("tlp", false, false);
        half.power.switcher_missing = true;
        assert_eq!(plan(&half, "energie", &one("tlp")).unwrap().lines.len(), 2);
        assert_eq!(plan(&state("tlp", true, true), "energie", &one("standard")).unwrap().lines[0], "Ladegrenze aufheben");
        assert!(plan(&state("standard", false, false), "energie", &one("standard")).is_err());
        assert!(plan(&state("standard", false, false), "energie", &one("tuned")).is_err());
        let mut desk = state("standard", false, false);
        desk.power.battery = false;
        assert!(plan(&desk, "energie", &one("tlp")).unwrap_err().contains("keinen Akku"));
    }

    #[test]
    fn ladegrenze() {
        let p = plan(&state("tlp", true, true), "ladegrenze", &one("80")).unwrap();
        assert_eq!((p.title.as_str(), p.args.as_slice()), ("Akku nur bis 80 % laden?", ["ladegrenze".to_string(), "75".into(), "80".into()].as_slice()));
        // nur obere Grenze (ASUS, MSI): Start 0
        assert_eq!(plan(&state("tlp", true, false), "ladegrenze", &one("60")).unwrap().args, ["ladegrenze", "0", "60"]);
        assert_eq!(plan(&state("tlp", true, true), "ladegrenze", &one("100")).unwrap().args, ["ladegrenze", "aus"]);
        assert!(plan(&state("tlp", true, true), "ladegrenze", &one("85")).is_err());
        assert!(plan(&state("tlp", true, true), "ladegrenze", &one("80; rm")).is_err());
        assert!(plan(&state("standard", true, true), "ladegrenze", &one("80")).unwrap_err().contains("erst die Energieverwaltung"));
        // Gerät ohne Grenze (HP): der Satz, warum
        assert!(plan(&state("tlp", false, false), "ladegrenze", &one("80")).unwrap_err().contains("keine Ladegrenze"));
        assert_eq!(plan(&state("tlp", true, true), "vollladen", &[]).unwrap().args, ["vollladen"]);
        assert!(plan(&state("tlp", false, false), "vollladen", &[]).is_err());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Output;
    use std::fs;

    /// Antwortet je Programm und erstem Argument mit einer festen Ausgabe.
    #[derive(Default)]
    struct Scripted {
        answers: Vec<(String, Output)>,
        calls: Vec<Vec<String>>,
    }

    impl Scripted {
        fn answer(mut self, start: &str, code: i32, text: &str) -> Self {
            self.answers.push((start.to_string(), Output { code, text: text.to_string() }));
            self
        }
    }

    impl Runner for Scripted {
        fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
            let mut call = vec![program.to_string()];
            call.extend(args.iter().cloned());
            let line = call.join(" ");
            self.calls.push(call);
            self.answers
                .iter()
                .find(|(start, _)| line.starts_with(start.as_str()))
                .map(|(_, out)| out.clone())
                .ok_or_else(|| format!("„{program}“ ist nicht installiert"))
        }
    }

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ds-system-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn pci(root: &Path, slot: &str, class: &str, vendor: &str, device: &str, driver: Option<&str>, boot_vga: bool) {
        let dir = format!("sys/bus/pci/devices/{slot}");
        write(root, &format!("{dir}/class"), &format!("{class}\n"));
        write(root, &format!("{dir}/vendor"), &format!("{vendor}\n"));
        write(root, &format!("{dir}/device"), &format!("{device}\n"));
        if boot_vga {
            write(root, &format!("{dir}/boot_vga"), "1\n");
        }
        if let Some(d) = driver {
            std::os::unix::fs::symlink(format!("../../../bus/pci/drivers/{d}"), root.join(format!("{dir}/driver"))).unwrap();
        }
    }

    #[test]
    fn vercmp_like_pacman() {
        // Reihenfolge aus der Handbuchseite von vercmp
        let order = ["1.0a", "1.0alpha", "1.0b", "1.0beta", "1.0p", "1.0pre", "1.0rc", "1.0", "1.0.a", "1.0.1"];
        for pair in order.windows(2) {
            assert_eq!(vercmp(pair[0], pair[1]), Ordering::Less, "{} < {}", pair[0], pair[1]);
            assert_eq!(vercmp(pair[1], pair[0]), Ordering::Greater, "{} > {}", pair[1], pair[0]);
        }
        let order = ["1", "1.0", "1.1", "1.1.1", "1.2", "2.0", "3.0.0"];
        for pair in order.windows(2) {
            assert_eq!(vercmp(pair[0], pair[1]), Ordering::Less, "{} < {}", pair[0], pair[1]);
        }
        assert_eq!(vercmp("1:1.0-1", "2.0-1"), Ordering::Greater, "Epoche geht vor");
        assert_eq!(vercmp("6.18.1-2", "6.18.1-10"), Ordering::Less, "Release als Zahl");
        assert_eq!(vercmp("1.0", "1.0-5"), Ordering::Equal, "Release nur, wenn beide eins haben");
        assert_eq!(vercmp("25.3.1-1", "25.3.10-1"), Ordering::Less);
        assert_eq!(vercmp("1.010", "1.9"), Ordering::Greater, "führende Nullen zählen nicht");
    }

    #[test]
    fn package_files_and_sizes() {
        assert_eq!(split_package_file("linux-lts-6.12.60-1-x86_64.pkg.tar.zst"), Some(("linux-lts".into(), "6.12.60-1".into())));
        assert_eq!(split_package_file("python-foo-1:2.3-1-any.pkg.tar.zst"), Some(("python-foo".into(), "1:2.3-1".into())));
        assert_eq!(split_package_file("kaputt.pkg.tar.zst"), None);
        assert_eq!(parse_size("1.50 MiB"), 1_572_864);
        assert_eq!(parse_size("512.00 KiB"), 524_288);
        assert_eq!(parse_size("0.00 B"), 0);
        assert_eq!(human(1_572_864), "1,5 MiB");
        assert_eq!(human(999), "999 B");
        assert_eq!(cache_dirs("[options]\n#CacheDir = /alt/\nCacheDir = /var/cache/pacman/pkg/ /zweit/\n"), ["/var/cache/pacman/pkg/", "/zweit/"]);
        assert_eq!(cache_dirs("[options]\n"), ["/var/cache/pacman/pkg/"]);
    }

    #[test]
    fn log_and_stamps() {
        let log = "[2026-12-01T09:00:00+0100] [PACMAN] Running 'pacman -Syu'\n\
                   [2026-12-01T09:00:00+0100] [PACMAN] synchronizing package lists\n\
                   [2026-12-01T09:00:02+0100] [PACMAN] starting full system upgrade\n\
                   [2026-12-01T09:01:00+0100] [ALPM] upgraded mesa (25.3.0-1 -> 25.3.1-1)\n\
                   [2026-12-01T09:01:00+0100] [ALPM] transaction completed\n\
                   [2026-12-09T20:15:30+0100] [PACMAN] Running 'pacman -Syu'\n\
                   [2026-12-09T20:15:31+0100] [PACMAN] starting full system upgrade\n\
                   [2026-12-09T20:16:00+0100] [ALPM] upgraded linux (6.18.0-1 -> 6.18.1-2)\n\
                   [2026-12-09T20:16:01+0100] [ALPM] upgraded mesa (25.3.1-1 -> 25.3.2-1)\n\
                   [2026-12-09T20:17:00+0100] [ALPM] transaction completed\n\
                   [2026-12-10T08:00:00+0100] [PACMAN] Running 'pacman -S foo'\n\
                   [2026-12-10T08:00:01+0100] [ALPM] upgraded foo (1-1 -> 2-1)\n";
        let u = parse_log(log);
        assert_eq!(u.last_upgrade_text, "09.12.2026, 20:15");
        assert_eq!(u.last_upgrade_packages, 2, "nur die Pakete dieser Aktualisierung");
        // 2026-12-09 19:15:31 UTC
        assert_eq!(u.last_upgrade, 1_796_843_731);
        assert_eq!(format_snapper_date("2026-12-10 12:34:56"), "10.12.2026, 12:34");
        assert!(parse_stamp("kein Datum").is_none());
        assert_eq!(parse_log("").last_upgrade, 0);
    }

    #[test]
    fn reads_a_system() {
        let root = tmp("lesen");
        write(&root, "proc/sys/kernel/osrelease", "6.18.1-arch1-2\n");
        write(&root, "usr/lib/modules/6.18.1-arch1-2/pkgbase", "linux\n");
        write(&root, "usr/lib/modules/6.12.60-1-lts/pkgbase", "linux-lts\n");
        fs::create_dir_all(root.join("usr/lib/modules/6.17.9-arch1-1/updates")).unwrap(); // Rest von DKMS
        pci(&root, "0000:03:00.0", "0x030000", "0x1002", "0x73bf", Some("amdgpu"), true);
        pci(&root, "0000:05:00.0", "0x028000", "0x8086", "0x2725", None, false);
        pci(&root, "0000:00:1f.3", "0x040300", "0x8086", "0x7a50", Some("snd_hda_intel"), false);
        pci(&root, "0000:00:00.0", "0x060000", "0x8086", "0x4660", None, false); // Brücke: nicht geprüft
        write(&root, "usr/share/hwdata/pci.ids", "# Kommentar\n1002  Advanced Micro Devices, Inc. [AMD/ATI]\n\t73bf  Navi 21 [Radeon RX 6800/6800 XT / 6900 XT]\n\t\t1002 0e3a  Untergerät\n8086  Intel Corporation\n\t2725  Wi-Fi 6E(802.11ax) AX210/AX1675* 2x2 [Typhoon Peak]\nC 00  Unclassified device\n");
        write(&root, "etc/pacman.conf", "[options]\nCacheDir = /var/cache/pacman/pkg/\n");
        for (file, size) in [
            ("mesa-25.3.2-1-x86_64.pkg.tar.zst", 100),
            ("mesa-25.3.2-1-x86_64.pkg.tar.zst.sig", 1),
            ("mesa-25.3.1-1-x86_64.pkg.tar.zst", 100),
            ("mesa-25.3.0-1-x86_64.pkg.tar.zst", 100),
            ("mesa-25.2.9-1-x86_64.pkg.tar.zst", 100),
            ("mesa-25.10.0-1-x86_64.pkg.tar.zst", 100),
            ("weg-1.0-1-x86_64.pkg.tar.zst", 50),
        ] {
            write(&root, &format!("var/cache/pacman/pkg/{file}"), &"x".repeat(size));
        }
        fs::create_dir_all(root.join("var/cache/pacman/pkg/download-abc")).unwrap();
        write(&root, "var/log/pacman.log", "[2026-12-09T20:15:31+0100] [PACMAN] starting full system upgrade\n[2026-12-09T20:16:00+0100] [ALPM] upgraded mesa (1 -> 2)\n");
        let mut runner = Scripted::default()
            .answer("pacman -Q", 0, "linux 6.18.1-2\nlinux-lts 6.12.60-1\nmesa 25.10.0-1\n")
            .answer("pacman -Qdtq", 0, "alt-lib\nnoch-eins\n")
            .answer("env LC_ALL=C pacman -Qi alt-lib noch-eins", 0, "Name            : alt-lib\nVersion         : 1.2-3\nDescription     : Eine alte Bibliothek\nInstalled Size  : 1.50 MiB\n\nName            : noch-eins\nVersion         : 0.1-1\nDescription     : Noch eins\nInstalled Size  : 512.00 KiB\n")
            .answer("snapper", 1, "No permissions.");
        // pacman -Q und pacman -Qdtq beginnen gleich: das längere zuerst prüfen
        runner.answers.sort_by_key(|(start, _)| std::cmp::Reverse(start.len()));
        let state = read(&mut runner, &Places::under(&root), &with_rules(&root));

        let k = &state.kernels;
        assert_eq!(k.running, "6.18.1-arch1-2");
        assert_eq!(k.installed.iter().map(|x| (x.package.as_str(), x.running, x.lts)).collect::<Vec<_>>(),
                   [("linux", true, false), ("linux-lts", false, true)]);
        assert_eq!(k.installed[1].version, "6.12.60-1");
        assert!(!k.reboot && k.lts);

        let d = &state.drivers;
        assert_eq!(d.gpus.len(), 1);
        let g = &d.gpus[0];
        assert_eq!((g.vendor.as_str(), g.name.as_str(), g.ids.as_str(), g.driver.as_str()), ("AMD", "Navi 21 [Radeon RX 6800/6800 XT / 6900 XT]", "1002:73bf", "amdgpu"));
        assert!(g.primary && !g.profile_installed, "vulkan-radeon fehlt");
        assert_eq!(g.profile, "grafik-amd");
        assert_eq!(g.packages, [
            Package { name: "mesa".into(), version: "25.10.0-1".into() },
            Package { name: "vulkan-radeon".into(), version: String::new() },
            Package { name: "gst-plugin-va".into(), version: String::new() },
        ]);
        assert_eq!(state.hardware.missing(), ["firmware", "grafik-amd", "wlan-funkregeln"], "linux-firmware fehlt hier auch");
        assert_eq!(d.unbound.len(), 1, "nur das WLAN-Gerät, nicht die Brücke");
        assert_eq!((d.unbound[0].kind.as_str(), d.unbound[0].name.as_str()), ("Netzwerk", "Intel Wi-Fi 6E(802.11ax) AX210/AX1675* 2x2 [Typhoon Peak]"));
        assert!(d.nvidia_missing.is_empty());

        let c = &state.cleanup;
        assert_eq!(c.orphans.iter().map(|o| (o.name.as_str(), o.size)).collect::<Vec<_>>(), [("alt-lib", 1_572_864), ("noch-eins", 524_288)]);
        assert_eq!(c.orphans_bytes, 2_097_152);
        assert_eq!(c.orphans[0].description, "Eine alte Bibliothek");
        // fünf Fassungen von mesa: die beiden ältesten (25.2.9, 25.3.0) wären überzählig; „weg“ ist nicht installiert
        assert_eq!((c.cache.files, c.cache.bytes), (6, 551));
        assert_eq!((c.cache.old_files, c.cache.old_bytes), (2, 200));
        assert_eq!((c.cache.gone_files, c.cache.gone_bytes), (1, 50));
        assert!(!c.cache.timer);
        assert_eq!(c.snapshots.state, "denied");
        assert_eq!(state.updates.last_upgrade_text, "09.12.2026, 20:15");
        assert!(state.notes.is_empty(), "{:?}", state.notes);

        let text = state.text(1_796_843_731 + 3 * 86_400);
        assert!(text.contains("Kernel:          linux 6.18.1-2 (läuft) · linux-lts 6.12.60-1 (LTS)"), "{text}");
        assert!(text.contains("  Pakete:        mesa 25.10.0-1, vulkan-radeon fehlt, gst-plugin-va fehlt"), "{text}");
        assert!(text.contains("Hardware:        Grafik – AMD-Grafik: Vulkan und Videobeschleunigung: fehlt (vulkan-radeon, gst-plugin-va installieren)"), "{text}");
        assert!(text.contains("WLAN:            keins gefunden") && text.contains("Firmware:        Kernel-Protokoll nicht lesbar"), "{text}");
        assert!(text.contains("Verwaist:        2 Pakete, 2,0 MiB (alt-lib, noch-eins)"), "{text}");
        assert!(text.contains("Letzte Aktualisierung: 09.12.2026, 20:15 Uhr (1 Pakete, vor 3 Tagen)"), "{text}");
        assert!(text.contains("Snapshots:       nur mit Verwalterrechten lesbar"), "{text}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reboot_nvidia_and_snapshots() {
        let root = tmp("neustart");
        write(&root, "proc/sys/kernel/osrelease", "6.18.0-arch1-1\n");
        write(&root, "usr/lib/modules/6.18.1-arch1-2/pkgbase", "linux\n");
        write(&root, "usr/lib/modules/6.12.60-1-lts/pkgbase", "linux-lts\n");
        pci(&root, "0000:01:00.0", "0x030000", "0x10de", "0x2684", Some("nvidia"), true);
        write(&root, "etc/systemd/system/timers.target.wants/paccache.timer", "");
        let mut runner = Scripted::default()
            .answer("pacman -Qdtq", 1, "")
            .answer("pacman -Q", 0, "linux 6.18.1-2\nlinux-lts 6.12.60-1\nnvidia-open 6.18.1-2\nnvidia-utils 580.1-1\n")
            .answer("snapper", 0, r#"{"root":[{"number":0,"date":"","description":"current"},{"number":12,"date":"2026-12-09 20:15:30","description":"pacman"},{"number":3,"date":"2026-12-01 09:00:00","description":"pacman"}]}"#);
        let state = read(&mut runner, &Places::under(&root), &with_rules(&root));
        assert!(state.kernels.reboot, "der laufende Kernel ist nicht mehr installiert");
        assert!(state.kernels.installed.iter().all(|k| !k.running));
        let g = &state.drivers.gpus[0];
        assert_eq!((g.vendor.as_str(), g.name.as_str(), g.profile.as_str()), ("NVIDIA", "Gerät 2684", "grafik-nvidia"));
        assert!(!g.profile_installed, "nvidia-settings, libva-nvidia-driver und egl-wayland fehlen");
        assert_eq!(g.packages[0], Package { name: "nvidia-open".into(), version: "6.18.1-2".into() }, "fertiges Modul statt DKMS genügt");
        assert_eq!(state.drivers.nvidia_missing, ["linux-lts"], "dem LTS-Kernel fehlt das Modul (nvidia-open-lts)");
        assert_eq!(state.drivers.nvidia_fix, ["lts"]);
        assert!(state.cleanup.orphans.is_empty() && state.notes.is_empty(), "{:?}", state.notes);
        assert!(state.cleanup.cache.timer);
        let s = &state.cleanup.snapshots;
        assert_eq!((s.state.as_str(), s.count, s.oldest.as_str(), s.newest.as_str()), ("ok", 2, "01.12.2026, 09:00", "09.12.2026, 20:15"));
        assert!(!runner.calls.iter().any(|c| c[0] == "env"), "ohne verwaiste Pakete kein pacman -Qi");
        let text = state.text(0);
        assert!(text.contains("Neustart nötig:  ja"), "{text}");
        assert!(text.contains("NVIDIA-Modul fehlt für: linux-lts"), "{text}");
        let _ = fs::remove_dir_all(&root);
    }

    /// Ein Werkzeug zum Testen: ausführbare Datei, nur für den Besitzer schreibbar.
    /// Nur die Hardware-Regeln (die Datei aus helper/) – für Tests, die nichts ändern.
    fn with_rules(root: &Path) -> Tools {
        let path = root.join("werkzeuge/hardware-regeln");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, include_str!("../../helper/hardware-regeln")).unwrap();
        Tools { rules: Some(path), ..Tools::default() }
    }

    fn tool_dir(root: &Path) -> Tools {
        use std::os::unix::fs::PermissionsExt;
        let dir = root.join("werkzeuge");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(crate::hardware::RULES_FILE), include_str!("../../helper/hardware-regeln")).unwrap();
        fs::set_permissions(dir.join(crate::hardware::RULES_FILE), fs::Permissions::from_mode(0o644)).unwrap();
        for name in ["snapshots-lesen", "system-aendern", "bootmenue-lesen"] {
            fs::write(dir.join(name), "#!/bin/sh\n").unwrap();
            fs::set_permissions(dir.join(name), fs::Permissions::from_mode(0o755)).unwrap();
        }
        let defaults = Defaults::parse(&format!("SYSTEM_TOOL_DIR=\"{}\"\n", dir.display()));
        let tools = Tools::find(Some(&defaults));
        assert!(tools.read.is_some() && tools.change.is_some() && tools.rules.is_some());
        // für andere schreibbar: wird nicht genommen
        fs::set_permissions(dir.join("system-aendern"), fs::Permissions::from_mode(0o777)).unwrap();
        assert!(Tools::find(Some(&defaults)).change.is_none());
        fs::set_permissions(dir.join("system-aendern"), fs::Permissions::from_mode(0o755)).unwrap();
        tools
    }

    /// Ein System mit zwei Kerneln (Standard läuft, LTS als Reserve), einer AMD-Karte ohne
    /// vulkan-radeon, zwei verwaisten Paketen und Altem im Zwischenspeicher.
    fn sample(name: &str, extra_installed: &str) -> (PathBuf, State, Tools) {
        let root = tmp(name);
        write(&root, "proc/sys/kernel/osrelease", "6.18.1-arch1-2\n");
        write(&root, "usr/lib/modules/6.18.1-arch1-2/pkgbase", "linux\n");
        write(&root, "usr/lib/modules/6.12.60-1-lts/pkgbase", "linux-lts\n");
        pci(&root, "0000:03:00.0", "0x030000", "0x1002", "0x73bf", Some("amdgpu"), true);
        write(&root, "usr/bin/paccache", "");
        for (file, size) in [("a-1-1-x86_64.pkg.tar.zst", 10), ("a-2-1-x86_64.pkg.tar.zst", 10), ("a-3-1-x86_64.pkg.tar.zst", 10), ("a-4-1-x86_64.pkg.tar.zst", 10)] {
            write(&root, &format!("var/cache/pacman/pkg/{file}"), &"x".repeat(size));
        }
        let tools = tool_dir(&root);
        let mut runner = Scripted::default()
            .answer("pacman -Qdtq", 0, "alt\nnoch\n")
            .answer("env LC_ALL=C pacman -Qi alt noch", 0, "Name : alt\nVersion : 1-1\nInstalled Size : 2.00 MiB\n\nName : noch\nVersion : 2-1\nInstalled Size : 1.00 MiB\n")
            .answer("pacman -Q", 0, &format!("a 4-1\nlinux 6.18.1-2\nlinux-lts 6.12.60-1\nlinux-headers 6.18.1-2\nmesa 25.3-1\nalt 1-1\nnoch 2-1\n{extra_installed}"))
            .answer("snapper", 1, "Keine Berechtigungen.")
            .answer(&format!("pkexec {}", tools.read.as_ref().unwrap().display()), 0, r#"{"root":[{"number":0},{"number":7,"date":"2026-12-10 17:03:00"}]}"#);
        let state = read(&mut runner, &Places::under(&root), &tools);
        (root, state, tools)
    }

    /// limine.conf wie auf Mikes Rechner (gekürzt): drei Kernel, darunter die Snapshots, unten EFI fallback.
    const LIMINE: &str = "timeout: 5\ndefault_entry: 2\nremember_last_entry: yes\nwallpaper: boot():/mikos-splash.png\n\n\
comment: machine-id=8dc5990bcfe94cd7bab5f429b72c9dd2\n/+MikOS\n  //linux\n  comment: Kernel version: 7.3.8-arch1-1\n\
  comment: kernel-id=linux \n  protocol: linux\n  cmdline: quiet root=UUID=1\n\n  //linux-lqx\n  comment: kernel-id=linux-lqx \n\
  //linux-lts\n  comment: kernel-id=linux-lts \n    //Snapshots\n    comment: 5 / 5 snapshots\n\
    ///15 | 2026-12-11 16:41:14\n    ////linux\n    comment: kernel-id=linux\n\
/EFI fallback\ncomment: Default EFI loader\ncomment: order-priority=10\n";

    #[test]
    fn boot_menu_of_limine() {
        let b = parse_boot(LIMINE, Some("MikOS"));
        assert_eq!(b.kernels, ["linux", "linux-lqx", "linux-lts"]);
        assert_eq!((b.os.as_str(), b.timeout.as_str(), b.remember_last, b.default_kernel.as_str(), b.settable), ("MikOS", "5", true, "", true));
        assert!(b.note.is_empty(), "{}", b.note);
        // ohne TARGET_OS_NAME: der Eintrag oben mit Kerneln darunter
        assert_eq!(parse_boot(LIMINE, None).os, "MikOS");
        // fester Standard: Eintrag 2 ist der erste Kernel, 4 (gezählt über alle Einträge) der dritte, ein Pfad geht auch
        let fixed = LIMINE.replace("remember_last_entry: yes", "remember_last_entry: no");
        assert_eq!(parse_boot(&fixed, Some("MikOS")).default_kernel, "linux");
        assert_eq!(parse_boot(&fixed.replace("default_entry: 2", "default_entry: 4"), Some("MikOS")).default_kernel, "linux-lts");
        assert_eq!(parse_boot(&fixed.replace("default_entry: 2", "default_entry: MikOS/linux-lqx"), Some("MikOS")).default_kernel, "linux-lqx");
        // Eintrag 1 ist das Verzeichnis: kein Kernel startet von selbst – Festlegen geht trotzdem
        let b = parse_boot(&fixed.replace("default_entry: 2", "default_entry: 1"), Some("MikOS"));
        assert!(b.default_kernel.is_empty() && b.settable && b.note.contains("default_entry: 1"), "{b:?}");
        // zugeklappt oder nicht oben: dann zählt default_entry anders – nicht festlegen
        let b = parse_boot(&LIMINE.replace("/+MikOS", "/MikOS"), Some("MikOS"));
        assert!(!b.settable && b.note.contains("anders aufgebaut"), "{b:?}");
        let b = parse_boot(&format!("timeout: 5\n/Windows\nprotocol: efi\n{}", LIMINE.replace("timeout: 5\n", "")), Some("MikOS"));
        assert!(!b.settable);
        assert!(!parse_boot("timeout: 5\n", Some("MikOS")).settable);
    }

    #[test]
    fn boot_menu_read_and_plans() {
        let (root, _, tools) = sample("bootmenue", "");
        write(&root, "boot/limine.conf", &LIMINE.replace("  //linux-lqx\n  comment: kernel-id=linux-lqx \n", ""));
        write(&root, "etc/default/limine", "ESP_PATH=\"/boot\"\nBOOT_ORDER=\"*, *lts, *fallback, Snapshots\"\nTARGET_OS_NAME=\"MikOS\"\n");
        write(&root, "usr/bin/limine-mkinitcpio", "");
        let places = Places::under(&root);
        let read_with = |runner: &mut Scripted| read(runner, &places, &tools);
        let mut runner = Scripted::default().answer("pacman -Q", 0, "linux 6.18.1-2\nlinux-lts 6.12.60-1\n");
        let state = read_with(&mut runner);
        let b = &state.boot;
        assert_eq!((b.state.as_str(), b.conf.as_str(), b.settable, b.boot_order.as_str()), ("ok", "/boot/limine.conf", true, "*, *lts, *fallback, Snapshots"));
        assert!(state.kernels.installed.iter().all(|k| k.in_boot_menu && !k.boot_default));
        // Standard festlegen: LTS
        let p = plan(&state, "standard-kernel", &["lts".into()]).unwrap();
        assert_eq!((p.title.as_str(), p.args.as_slice()), ("linux-lts als Standard-Kernel?", &["standard-kernel".to_string(), "lts".to_string()][..]));
        assert_eq!(p.lines[0], "Limine startet ohne Wahl nach 5 Sekunden: linux-lts");
        assert!(p.lines[1].contains("zuletzt gewählte") && p.lines[2] == "Reihenfolge im Bootmenü danach: linux-lts, linux");
        assert!(p.note.contains("Snapshot") && p.note.contains("EFI-Partition"));
        assert!(plan(&state, "standard-kernel", &["bore".into()]).is_err());
        assert_eq!(plan(&state, "bootmenue-eintragen", &["lts".into()]).unwrap_err(), "linux-lts steht schon im Bootmenü.");
        // fester Standard LTS: schon gesetzt; Entfernen nennt den Nachfolger; neuer Kernel: „weiter LTS“
        write(&root, "boot/limine.conf", "timeout: 5\ndefault_entry: 2\nremember_last_entry: no\n/+MikOS\n  //linux-lts\n  comment: kernel-id=linux-lts\n  //linux\n  comment: kernel-id=linux\n  //linux-lqx\n  comment: kernel-id=linux-lqx\n    //Snapshots\n/EFI fallback\n");
        let state = read_with(&mut runner);
        assert_eq!(state.boot.kernels, ["linux-lts", "linux", "linux-lqx"]);
        assert_eq!(state.boot.default_kernel, "linux-lts");
        assert!(state.kernels.installed.iter().find(|k| k.kind == "lts").unwrap().boot_default);
        assert_eq!(plan(&state, "standard-kernel", &["lts".into()]).unwrap_err(), "linux-lts ist schon der Standard-Kernel.");
        assert!(plan(&state, "kernel-entfernen", &["lts".into()]).unwrap().note.contains("Er ist der Standard-Kernel; danach startet linux ohne Wahl."));
        assert!(plan(&state, "kernel-installieren", &["lqx".into()]).unwrap().note.contains("ohne Wahl startet weiter linux-lts"));
        // ein Kernel fehlt im Bootmenü
        write(&root, "boot/limine.conf", "timeout: 5\ndefault_entry: 2\nremember_last_entry: no\n/+MikOS\n  //linux\n  comment: kernel-id=linux\n");
        let state = read_with(&mut runner);
        assert!(!state.kernels.installed.iter().find(|k| k.kind == "lts").unwrap().in_boot_menu);
        assert_eq!(plan(&state, "standard-kernel", &["lts".into()]).unwrap_err(), "linux-lts steht nicht im Bootmenü – erst „Ins Bootmenü“ eintragen.");
        let p = plan(&state, "bootmenue-eintragen", &["lts".into()]).unwrap();
        assert_eq!((p.title.as_str(), p.args.as_slice()), ("linux-lts ins Bootmenü eintragen?", &["bootmenue-eintragen".to_string(), "lts".to_string()][..]));
        // Prüfsumme eingetragen oder Werkzeuge fehlen: nicht festlegen
        write(&root, "etc/default/limine", "ESP_PATH=\"/boot\"\nENABLE_ENROLL_LIMINE_CONFIG=yes\n");
        let state = read_with(&mut runner);
        assert!(!state.boot.settable && state.boot.note.contains("ENABLE_ENROLL_LIMINE_CONFIG"));
        assert!(plan(&state, "standard-kernel", &["standard".into()]).unwrap_err().contains("Prüfsumme"));
        write(&root, "etc/default/limine", "ESP_PATH=\"/boot\"\n");
        fs::remove_file(root.join("usr/bin/limine-mkinitcpio")).unwrap();
        assert!(read_with(&mut runner).boot.note.contains("limine-mkinitcpio fehlt"));
        // nicht lesbar: über das Werkzeug (Ausgabe wie bootmenue-lesen), oder kein Limine
        fs::remove_file(root.join("boot/limine.conf")).unwrap();
        let tool = format!("pkexec {}", tools.boot.as_ref().unwrap().display());
        let mut runner = Scripted::default().answer(&tool, 0, &format!("# /boot/limine.conf\n{LIMINE}"));
        let b = read_with(&mut runner).boot;
        assert_eq!((b.state.as_str(), b.conf.as_str(), b.kernels.len()), ("ok", "/boot/limine.conf", 3));
        let mut runner = Scripted::default().answer(&tool, 3, "bootmenue-lesen: keine limine.conf gefunden.");
        assert_eq!(read_with(&mut runner).boot.state, "kein");
        let mut runner = Scripted::default().answer(&tool, 127, "");
        assert_eq!(read_with(&mut runner).boot.state, "unlesbar");
        // ganz ohne Limine: nichts lesen, nichts fragen
        fs::remove_file(root.join("etc/default/limine")).unwrap();
        let mut runner = Scripted::default();
        assert_eq!(read_with(&mut runner).boot.state, "kein");
        assert!(runner.calls.iter().all(|c| c[0] != "pkexec" || !c[1].ends_with("bootmenue-lesen")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn snapshots_via_the_read_tool() {
        let (root, state, _) = sample("lesewerkzeug", "");
        let s = &state.cleanup.snapshots;
        assert_eq!((s.state.as_str(), s.count, s.newest.as_str()), ("ok", 1, "10.12.2026, 17:03"));
        // ohne Werkzeug bleibt es bei „nur mit Verwalterrechten“
        let mut runner = Scripted::default().answer("snapper", 1, "Keine Berechtigungen.");
        assert_eq!(read_snapshots(&mut runner, &Tools::default()).state, "denied");
        // das Werkzeug verweigert (etwa in einer entfernten Sitzung): ebenso
        let tools = Tools { read: Some(PathBuf::from("/x/snapshots-lesen")), change: None, boot: None, rules: None };
        let mut runner = Scripted::default().answer("snapper", 1, "No permissions.").answer("pkexec", 127, "Not authorized");
        assert_eq!(read_snapshots(&mut runner, &tools).state, "denied");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn offers_follow_the_rules() {
        let (root, state, _) = sample("angebote", "");
        let k = &state.kernels;
        assert!(state.can.change && state.can.paccache);
        assert_eq!(k.offer.iter().map(|o| o.kind.as_str()).collect::<Vec<_>>(), ["lqx"], "Standard und LTS sind da");
        assert_eq!(k.offer[0].package, "linux-lqx");
        assert!(!k.liquorix_source && !k.liquorix_leftover);
        assert_eq!(k.installed.iter().map(|x| (x.kind.as_str(), x.running, x.removable)).collect::<Vec<_>>(),
                   [("standard", true, false), ("lts", false, true)], "nie der laufende");
        // vulkan-radeon fehlt: die Hardware-Regel bietet Einrichten an
        assert_eq!(state.hardware.missing(), ["firmware", "grafik-amd"]);
        let json = state.to_json();
        assert!(json.contains("\"can\":{\"change\":true,\"paccache\":true,\"flatpak\":false}") && !json.contains("installed\":{"), "{json}");
        let _ = fs::remove_dir_all(&root);

        // nur ein Kernel: Er bleibt, LTS wird angeboten; die Intel-Grafikpakete fehlen
        let root = tmp("angebote-eins");
        write(&root, "proc/sys/kernel/osrelease", "6.18.1-arch1-2\n");
        write(&root, "usr/lib/modules/6.18.1-arch1-2/pkgbase", "linux\n");
        pci(&root, "0000:03:00.0", "0x030000", "0x8086", "0x9a49", Some("i915"), true);
        let mut runner = Scripted::default().answer("pacman -Qdtq", 1, "").answer("pacman -Q", 0, "linux 6.18.1-2\n");
        let state = read(&mut runner, &Places::under(&root), &with_rules(&root));
        assert_eq!(state.kernels.offer.iter().map(|o| o.kind.as_str()).collect::<Vec<_>>(), ["lts", "lqx"]);
        assert!(!state.kernels.installed[0].removable, "der letzte bleibt");
        assert_eq!(state.drivers.gpus[0].profile, "grafik-intel");
        assert!(state.hardware.missing().contains(&"grafik-intel".to_string()));
        assert!(!state.can.change);
        assert!(plan(&state, "kernel-installieren", &["lts".into()]).unwrap_err().contains("Werkzeug"), "ohne Werkzeug kein Plan");
        let mut with_tool = state.clone();
        with_tool.can.change = true;
        assert_eq!(plan(&with_tool, "kernel-installieren", &["lts".into()]).unwrap().title, "Reserve-Kernel (LTS) installieren?");
        with_tool.kernels.offer.clear();
        assert!(plan(&with_tool, "kernel-installieren", &["lts".into()]).unwrap_err().starts_with("Hier wird kein Kernel angeboten"));
        let _ = fs::remove_dir_all(&root);

        // Neustart ausstehend: nichts entfernen
        let root = tmp("angebote-neustart");
        write(&root, "proc/sys/kernel/osrelease", "6.18.0-arch1-1\n");
        write(&root, "usr/lib/modules/6.18.1-arch1-2/pkgbase", "linux\n");
        write(&root, "usr/lib/modules/6.12.60-1-lts/pkgbase", "linux-lts\n");
        let mut runner = Scripted::default().answer("pacman -Qdtq", 1, "").answer("pacman -Q", 0, "linux 6.18.1-2\nlinux-lts 6.12.60-1\n");
        let state = read(&mut runner, &Places::under(&root), &with_rules(&root));
        assert!(state.kernels.reboot && state.kernels.installed.iter().all(|k| !k.removable));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn plans_show_first() {
        let (root, state, _) = sample("plaene", "nvidia-open-dkms 580-1\n");
        // verwaiste Pakete: nur, was wirklich verwaist ist
        let p = plan(&state, "verwaiste", &["noch".into()]).unwrap();
        assert_eq!((p.title.as_str(), p.lines.as_slice(), p.args.as_slice()), ("Verwaistes Paket entfernen?", &["noch 2-1 (1,0 MiB)".to_string()][..], &["verwaiste".to_string(), "noch".to_string()][..]));
        assert!(p.note.contains("Snapshot"));
        assert_eq!(plan(&state, "verwaiste", &["bash".into()]).unwrap_err(), "bash ist kein verwaistes Paket.");
        assert!(plan(&state, "verwaiste", &[]).is_err());
        // Zwischenspeicher: vier Fassungen von a, eine überzählig
        let p = plan(&state, "zwischenspeicher", &[]).unwrap();
        assert_eq!(p.lines, ["ältere Fassungen (mehr als drei je Paket): 10 B in 1 Dateien"]);
        assert!(p.note.contains("kein") || p.note.contains("Einen Snapshot gibt es dafür nicht"));
        assert_eq!(plan(&state, "timer", &["an".into()]).unwrap().args, ["aufraeumen-timer", "an"]);
        assert!(plan(&state, "timer", &["vielleicht".into()]).is_err());
        // Kernel: LTS ist da – nichts zu installieren; entfernen samt Kopfdateien? (hier keine für LTS)
        assert_eq!(plan(&state, "kernel-installieren", &["lts".into()]).unwrap_err(), "linux-lts ist schon installiert.");
        let p = plan(&state, "kernel-entfernen", &["lts".into()]).unwrap();
        assert_eq!((p.title.as_str(), p.lines.as_slice()), ("linux-lts entfernen?", &["linux-lts 6.12.60-1".to_string()][..]));
        assert_eq!(plan(&state, "kernel-entfernen", &["standard".into()]).unwrap_err(), "linux läuft gerade und bleibt.");
        assert!(plan(&state, "kernel-entfernen", &["bore".into()]).is_err());
        // Pakete fürs Installieren: Kopfdateien (vorhanden bzw. DKMS), NVIDIA-Modul nur, wenn es eins gibt
        let installed: BTreeMap<String, String> = [("linux", "1"), ("linux-headers", "1"), ("nvidia-open", "1")]
            .iter().map(|(a, b)| ((*a).to_string(), (*b).to_string())).collect();
        assert_eq!(kernel_packages("linux-lts", &installed).unwrap(), ["linux-lts", "linux-lts-headers", "nvidia-open-lts"]);
        assert_eq!(kernel_packages("linux", &installed).unwrap(), ["linux", "linux-headers", "nvidia-open"]);
        assert!(kernel_packages("linux-lqx", &installed).unwrap_err().contains("kein fertiges NVIDIA-Modul"), "lqx mit Modul-Paketen");
        assert_eq!(kernel_packages("linux-lts", &BTreeMap::new()).unwrap(), ["linux-lts"]);
        // mit DKMS: Kopfdateien, kein Modul-Paket – auch für lqx
        let dkms: BTreeMap<String, String> = [("nvidia-open-dkms", "1")].iter().map(|(a, b)| ((*a).to_string(), (*b).to_string())).collect();
        assert_eq!(kernel_packages("linux-lqx", &dkms).unwrap(), ["linux-lqx", "linux-lqx-headers"]);
        // Grafik: die fehlenden Pakete
        let p = plan(&state, "hardware-einrichten", &[]).unwrap();
        assert_eq!(p.args, ["hardware-einrichten", "firmware", "grafik-amd"]);
        assert_eq!(p.title, "Hardware einrichten (2 Punkte)?");
        assert_eq!(p.lines, [
            "Firmware – Firmware für Grafik, WLAN, Bluetooth und Ton: linux-firmware installieren",
            "Grafik – AMD-Grafik: Vulkan und Videobeschleunigung: vulkan-radeon, gst-plugin-va installieren",
        ]);
        assert!(p.note.contains("Paketquellen von Arch") && p.note.contains("Snapshot"));
        let p = plan(&state, "hardware-einrichten", &["grafik-amd".into()]).unwrap();
        assert_eq!((p.title.as_str(), p.args.as_slice()), ("AMD-Grafik: Vulkan und Videobeschleunigung einrichten?", &["hardware-einrichten".to_string(), "grafik-amd".to_string()][..]));
        assert_eq!(plan(&state, "hardware-einrichten", &["grafik-nvidia".into()]).unwrap_err(), "„grafik-nvidia“ trifft auf diesen Rechner nicht zu.");
        assert!(plan(&state, "treiber-pakete", &[]).is_err(), "abgelöst durch hardware-einrichten");
        assert!(plan(&state, "treiber", &[]).is_err(), "Treiberprofile (chwd) gibt es auf Arch nicht");
        assert!(plan(&state, "quatsch", &[]).is_err());
        // Aktualisieren: nur nach einer Suche; Liste gekürzt; Kernel dabei → Neustart
        assert!(plan(&state, "aktualisieren", &[]).unwrap_err().starts_with("Erst nach Updates suchen"));
        assert!(plan(&state, "aktualisieren", &["--dbonly".into()]).is_err());
        let names: Vec<String> = ["mesa", "firefox", "a", "b", "c", "d", "e", "f"].iter().map(|n| (*n).to_string()).collect();
        let p = plan(&state, "aktualisieren", &names).unwrap();
        assert_eq!((p.title.as_str(), p.args.as_slice()), ("System aktualisieren?", &["aktualisieren".to_string()][..]));
        assert_eq!(p.lines[0], "8 Pakete aus den Paketquellen (pacman -Syu): mesa, firefox, a, b, c, d und 2 weitere");
        assert!(!p.note.contains("neu starten") && p.done == "Das System ist aktualisiert.");
        let p = plan(&state, "aktualisieren", &["linux".into()]).unwrap();
        assert!(p.lines[0].starts_with("1 Paket aus") && p.note.contains("danach neu starten") && p.done.contains("neu starten"));
        assert!(plan(&state, "aktualisieren", &["linux-lts-headers".into()]).unwrap().note.contains("danach neu starten"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn zusaetzliche_paketquellen() {
        // nicht eingebunden: Angebot mit Plan; Austragen geht nicht
        let (root, state, _) = sample("quellen", "");
        assert!(state.sources.active.is_empty());
        let o = &state.sources.offers[0];
        assert_eq!((o.id.as_str(), o.enabled, o.ours), ("chaotic-aur", false, false));
        let p = plan(&state, "quelle-einbinden", &["chaotic-aur".into()]).unwrap();
        assert_eq!(p.title, "Paketquelle Chaotic-AUR einbinden?");
        assert_eq!(p.args, ["quelle-einbinden", "chaotic-aur"]);
        assert!(p.lines[0].ends_with("EF92 5EA6 0F33 D0CB 85C4 4AD1 3056 5138 87B7 8AEB"), "{:?}", p.lines);
        assert!(p.note.starts_with("Inoffizielle Quelle") && p.note.ends_with("Vorher entsteht ein Snapshot."), "{}", p.note);
        assert_eq!(plan(&state, "quelle-entfernen", &["chaotic-aur".into()]).unwrap_err(), "Chaotic-AUR ist nicht eingebunden.");
        assert_eq!(plan(&state, "quelle-einbinden", &["irgendwas".into()]).unwrap_err(), "Unbekannte Paketquelle: irgendwas");
        assert_eq!(plan(&state, "quelle-einbinden", &[]).unwrap_err(), "Unbekannte Paketquelle: ");
        assert!(state.text(0).contains("  zusätzlich:    Chaotic-AUR – nicht eingebunden"));
        let _ = fs::remove_dir_all(&root);

        // von MikOS Cockpit eingetragen: Austragen geht, Einbinden nicht; auskommentierte Abschnitte zählen nicht
        let conf = "[options]\nArchitecture = auto\n#[core-testing]\n[core]\nInclude = /etc/pacman.d/mirrorlist\n[extra]\nInclude = /etc/pacman.d/mirrorlist\n\n[mikos]\nServer = x\n";
        let ours = format!("{conf}\n# >>> Chaotic-AUR – von MikOS Cockpit eingetragen; entfernen über MikOS Cockpit (Seite System)\n[chaotic-aur]\nInclude = /etc/pacman.d/chaotic-mirrorlist\n# <<< Chaotic-AUR\n");
        let s = read_sources(&ours);
        assert_eq!(s.active, ["core", "extra", "mikos", "chaotic-aur"]);
        assert!(s.offers[0].enabled && s.offers[0].ours);
        let mut with = state.clone();
        with.sources = s;
        assert_eq!(plan(&with, "quelle-einbinden", &["chaotic-aur".into()]).unwrap_err(), "Chaotic-AUR ist schon eingebunden.");
        let p = plan(&with, "quelle-entfernen", &["chaotic-aur".into()]).unwrap();
        assert_eq!((p.title.as_str(), p.confirm.as_str()), ("Paketquelle Chaotic-AUR austragen?", "Austragen"));
        assert_eq!(p.args, ["quelle-entfernen", "chaotic-aur"]);
        assert!(with.text(0).contains("Paketquellen:    core, extra, mikos, chaotic-aur\n  zusätzlich:    Chaotic-AUR – eingebunden (von MikOS Cockpit)"));

        // von Hand eingetragen: bleibt, wie es ist
        let by_hand = read_sources(&format!("{conf}[chaotic-aur]\nInclude = /etc/pacman.d/chaotic-mirrorlist\n"));
        assert!(by_hand.offers[0].enabled && !by_hand.offers[0].ours);
        with.sources = by_hand;
        assert!(plan(&with, "quelle-entfernen", &["chaotic-aur".into()]).unwrap_err().starts_with("Chaotic-AUR wurde nicht von MikOS Cockpit eingetragen"));

        // multilib: Quelle von Arch selbst – kein Schlüssel, keine Zusatzpakete
        let m = &state.sources.offers[1];
        assert_eq!((m.id.as_str(), m.enabled, m.official), ("multilib", false, true));
        assert!(!state.sources.offers[0].official);
        let p = plan(&state, "quelle-einbinden", &["multilib".into()]).unwrap();
        assert_eq!(p.lines, ["Paketliste von [multilib] laden (Server wie bei core und extra)", "Abschnitt [multilib] am Ende von /etc/pacman.conf eintragen"]);
        assert_eq!(p.args, ["quelle-einbinden", "multilib"]);
        assert!(state.text(0).contains("  zusätzlich:    multilib – nicht eingebunden"));
        // auskommentiert (wie Arch es ausliefert) zählt nicht; von MikOS Cockpit eingetragen lässt sich austragen
        let stock = format!("{conf}#[multilib]\n#Include = /etc/pacman.d/mirrorlist\n");
        assert!(!read_sources(&stock).offers[1].enabled);
        let s = read_sources(&format!("{stock}\n# >>> multilib – von MikOS Cockpit eingetragen; entfernen über MikOS Cockpit (Seite System)\n[multilib]\nInclude = /etc/pacman.d/mirrorlist\n# <<< multilib\n"));
        assert!(s.offers[1].enabled && s.offers[1].ours && !s.offers[0].enabled);
        with.sources = s;
        let p = plan(&with, "quelle-entfernen", &["multilib".into()]).unwrap();
        assert_eq!(p.lines, ["Abschnitt [multilib] aus /etc/pacman.conf entfernen"]);
    }

    #[test]
    fn liquorix_source_and_kernel() {
        // ohne Quelle: der Plan nennt Quelle und Schlüssel
        let (root, state, _) = sample("liquorix", "");
        let p = plan(&state, "kernel-installieren", &["lqx".into()]).unwrap();
        assert_eq!(p.title, "Liquorix-Kernel installieren?");
        assert_eq!(p.lines, [
            "Paketquelle liquorix.net am Ende von /etc/pacman.conf eintragen",
            "ihrem Schlüssel vertrauen: C5AD B4F3 FEBB CE27 A3E5 4D7D 9AE4 0780 33F8 024D (Steven Barrett, Liquorix)",
            "linux-lqx (aus der Paketquelle von Liquorix)",
            "linux-lqx-headers (aus der Paketquelle von Liquorix)",
        ]);
        assert!(p.note.contains("für Pakete aus allen Quellen"));
        assert_eq!(p.args, ["kernel-installieren", "lqx"]);
        assert!(plan(&state, "kernel-installieren", &["bore".into()]).is_err(), "BORE gibt es auf Arch nicht");
        assert!(plan(&state, "kernel-installieren", &["mainline".into()]).is_err());
        assert_eq!(plan(&state, "liquorix-entfernen", &[]).unwrap_err(), "Die Paketquelle von Liquorix ist nicht eingetragen.");
        let _ = fs::remove_dir_all(&root);

        // von MikOS Cockpit eingetragen, Kernel installiert: Entfernen nimmt die Quelle mit
        let root = tmp("liquorix-da");
        write(&root, "proc/sys/kernel/osrelease", "6.18.1-arch1-2\n");
        write(&root, "usr/lib/modules/6.18.1-arch1-2/pkgbase", "linux\n");
        write(&root, "usr/lib/modules/6.18.9-lqx1-1-lqx/pkgbase", "linux-lqx\n");
        write(&root, "etc/pacman.conf", &format!("[options]\n\n[mikos]\nServer = x\n\n{LIQUORIX_MARK}; entfernen über MikOS Cockpit (Seite System)\n[liquorix]\nServer = y\n# <<< Liquorix\n"));
        let tools = tool_dir(&root);
        let mut runner = Scripted::default().answer("pacman -Qdtq", 1, "").answer("pacman -Q", 0, "linux 6.18.1-2\nlinux-lqx 6.18.9.lqx1-1\n");
        let state = read(&mut runner, &Places::under(&root), &tools);
        assert!(state.kernels.liquorix_source && state.kernels.liquorix_ours && !state.kernels.liquorix_leftover);
        let lqx = state.kernels.installed.iter().find(|k| k.kind == "lqx").unwrap();
        assert!(lqx.removable && !lqx.lts);
        let p = plan(&state, "kernel-entfernen", &["lqx".into()]).unwrap();
        assert_eq!(p.lines.last().unwrap(), "danach: Paketquelle liquorix.net und ihren Schlüssel wieder austragen");
        assert!(plan(&state, "liquorix-entfernen", &[]).unwrap_err().starts_with("linux-lqx ist noch installiert"));
        assert!(!state.kernels.offer.iter().any(|o| o.kind == "lqx"));
        // ohne den Kernel: austragen anbieten
        let mut runner = Scripted::default().answer("pacman -Qdtq", 1, "").answer("pacman -Q", 0, "linux 6.18.1-2\n");
        fs::remove_dir_all(root.join("usr/lib/modules/6.18.9-lqx1-1-lqx")).unwrap();
        let state = read(&mut runner, &Places::under(&root), &tools);
        assert!(state.kernels.liquorix_leftover);
        assert_eq!(plan(&state, "liquorix-entfernen", &[]).unwrap().args, ["liquorix-entfernen"]);
        // eine Quelle, die nicht von uns stammt, bleibt
        write(&root, "etc/pacman.conf", "[options]\n[liquorix]\nServer = y\n");
        let mut runner = Scripted::default().answer("pacman -Qdtq", 1, "").answer("pacman -Q", 0, "linux 6.18.1-2\n");
        let state = read(&mut runner, &Places::under(&root), &tools);
        assert!(state.kernels.liquorix_source && !state.kernels.liquorix_ours && !state.kernels.liquorix_leftover);
        assert!(plan(&state, "liquorix-entfernen", &[]).unwrap_err().contains("nicht von MikOS Cockpit"));
        // mit Quelle (fremd) braucht lqx keine neue Quelle
        let p = plan(&state, "kernel-installieren", &["lqx".into()]).unwrap();
        assert_eq!(p.lines, ["linux-lqx (aus der Paketquelle von Liquorix)"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn json_for_the_page() {
        assert_eq!(items_from_json(r#"["a","b"]"#), ["a", "b"]);
        assert!(items_from_json("kaputt").is_empty());
        let ok = plan_json(&Ok(Plan { title: "T".into(), confirm: "Los".into(), args: vec!["geheim".into()], ..Plan::default() }));
        assert!(ok.contains("\"ok\":true") && ok.contains("\"title\":\"T\"") && !ok.contains("geheim"), "{ok}");
        assert_eq!(plan_json(&Err("nein".into())), r#"{"error":"nein","ok":false}"#);
    }

    #[test]
    fn apply_runs_the_tool_and_reports() {
        let (root, state, tools) = sample("ausfuehren", "");
        let p = plan(&state, "verwaiste", &["alt".into(), "noch".into()]).unwrap();
        let tool = tools.change.as_ref().unwrap().display().to_string();
        let mut runner = Scripted::default().answer("pkexec", 0, "checking dependencies...\nNeue Snapshots: 57 58\n");
        assert_eq!(apply(&mut runner, &tools, &p).unwrap(), "Entfernt: alt, noch. Snapshots dazu: 57, 58.");
        assert_eq!(runner.calls[0], ["pkexec".to_string(), tool.clone(), "verwaiste".into(), "alt".into(), "noch".into()]);
        let mut runner = Scripted::default().answer("pkexec", 126, "");
        assert!(apply(&mut runner, &tools, &p).unwrap_err().starts_with("Abgebrochen"));
        let mut runner = Scripted::default().answer("pkexec", 127, "");
        assert!(apply(&mut runner, &tools, &p).unwrap_err().starts_with("Nicht erlaubt"));
        let mut runner = Scripted::default().answer("pkexec", 1, "error: failed to prepare transaction\nsystem-aendern: kaputt");
        let e = apply(&mut runner, &tools, &p).unwrap_err();
        assert!(e.contains("Rückgabewert 1") && e.ends_with("system-aendern: kaputt"), "{e}");
        let p = plan(&state, "zwischenspeicher", &[]).unwrap();
        let mut runner = Scripted::default().answer("pkexec", 0, "==> finished: 1 packages removed (disk space saved: 10 B)\n==> no candidate packages found for pruning");
        assert_eq!(apply(&mut runner, &tools, &p).unwrap(), "Der Zwischenspeicher ist aufgeräumt. 1 Paketdateien gelöscht, 10 B frei geworden.");
        assert_eq!(paccache_done("==> finished: 12 packages removed (disk space saved: 1.20 GiB)").unwrap(), "12 Paketdateien gelöscht, 1,20 GiB frei geworden.");
        assert!(apply(&mut Scripted::default(), &Tools::default(), &p).is_err(), "ohne Werkzeug");
        // Aktualisieren: die Zeilen kommen einzeln an; „Hinweis:“ wandert in die Meldung
        let p = plan(&state, "aktualisieren", &["mesa".into()]).unwrap();
        let mut runner = Scripted::default().answer("pkexec", 0, "==> Systempakete (pacman -Syu)\n(1/1) upgrading mesa\nHinweis: Die Flatpak-Apps ließen sich nicht aktualisieren.\nNeue Snapshots: 60 61");
        let mut seen = Vec::new();
        let text = apply_lines(&mut runner, &tools, &p, &mut |l| seen.push(l.to_string())).unwrap();
        assert_eq!(seen.len(), 4);
        assert_eq!(text, "Das System ist aktualisiert. Hinweis: Die Flatpak-Apps ließen sich nicht aktualisieren. Snapshots dazu: 60, 61.");
        assert_eq!(runner.calls[0][2], "aktualisieren");
        // die eigenen Flatpak-Apps: nur, wenn es welche gibt
        let mut runner = Scripted::default().answer("flatpak --user list", 0, "");
        assert!(update_user_flatpaks(&mut runner, &mut |_| {}).is_none());
        assert!(update_user_flatpaks(&mut Scripted::default(), &mut |_| {}).is_none(), "ohne flatpak");
        let mut runner = Scripted::default().answer("flatpak --user list", 0, "org.example.App\n").answer("flatpak --user update", 0, "Nothing to do.");
        assert_eq!(update_user_flatpaks(&mut runner, &mut |_| {}).unwrap().unwrap(), "Die eigenen Flatpak-Apps sind ebenfalls aktuell.");
        assert_eq!(runner.calls[1], ["flatpak", "--user", "update", "--noninteractive"]);
        let mut runner = Scripted::default().answer("flatpak --user list", 0, "org.example.App\n").answer("flatpak --user update", 1, "error: no network");
        assert!(update_user_flatpaks(&mut runner, &mut |_| {}).unwrap().unwrap_err().ends_with("error: no network"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn snapper_denied_in_any_language() {
        for text in ["No permissions.", "Keine Berechtigungen."] {
            let mut runner = Scripted::default().answer("snapper", 1, text);
            assert_eq!(read_snapshots(&mut runner, &Tools::default()).state, "denied", "{text}");
        }
        let mut runner = Scripted::default().answer("snapper", 1, "Unknown config.");
        let s = read_snapshots(&mut runner, &Tools::default());
        assert_eq!((s.state.as_str(), s.note.as_str()), ("error", "Unknown config."));
    }

    #[test]
    fn empty_container_and_missing_tools() {
        let root = tmp("leer");
        write(&root, "proc/sys/kernel/osrelease", "6.8.0-1017-azure\n");
        let mut runner = Scripted::default();
        let state = read(&mut runner, &Places::under(&root), &with_rules(&root));
        assert!(!state.kernels.reboot, "ohne installierte Kernel kein Neustart-Hinweis");
        assert_eq!(state.cleanup.snapshots.state, "missing");
        assert_eq!(state.notes.len(), 2, "{:?}", state.notes);
        assert_eq!(check_updates(&mut runner), Err("Für die Suche fehlt das Programm „checkupdates“ (Paket pacman-contrib).".to_string()));
        let mut runner = Scripted::default().answer("checkupdates", 0, "mesa 25.3.1-1 -> 25.3.2-1\nlinux 6.18.1-2 -> 6.18.2-1 [ignored]\nMüll\n");
        assert_eq!(check_updates(&mut runner).unwrap(), [
            Pending { name: "mesa".into(), from: "25.3.1-1".into(), to: "25.3.2-1".into() },
            Pending { name: "linux".into(), from: "6.18.1-2".into(), to: "6.18.2-1".into() },
        ]);
        let mut runner = Scripted::default().answer("checkupdates", 2, "");
        assert_eq!(check_updates(&mut runner), Ok(Vec::new()));
        let mut runner = Scripted::default().answer("checkupdates", 1, "==> ERROR: Cannot fetch updates");
        assert_eq!(check_updates(&mut runner), Err("Die Suche nach Aktualisierungen ist fehlgeschlagen: ==> ERROR: Cannot fetch updates".to_string()));
        let _ = fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;
    use crate::run::Output;

    struct Snapper(&'static str);
    impl Runner for Snapper {
        fn run(&mut self, program: &str, _: &[String]) -> Result<Output, String> {
            if program == "snapper" {
                Ok(Output { code: 0, text: self.0.to_string() })
            } else {
                Err("fehlt".into())
            }
        }
    }

    const LIST: &str = r#"{"root":[
      {"subvolume":"/","number":0,"default":false,"active":true,"type":"single","pre-number":null,"date":"","user":"root","cleanup":"","description":"current","userdata":null},
      {"subvolume":"/","number":3,"type":"single","pre-number":null,"date":"2026-12-10 08:00:00","cleanup":"","description":"vor dem Umbau","userdata":{"mikos":"von-hand"}},
      {"subvolume":"/","number":7,"type":"pre","pre-number":null,"date":"2026-12-14 14:38:10","cleanup":"number","description":"pacman -Syu","userdata":null},
      {"subvolume":"/","number":8,"type":"post","pre-number":7,"date":"2026-12-14 14:39:02","cleanup":"number","description":"mesa linux","userdata":null},
      {"subvolume":"/","number":9,"type":"single","pre-number":null,"date":"2026-12-15 06:00:00","cleanup":"number","description":"MikOS Cockpit: vor Kernel entfernen","userdata":null},
      {"subvolume":"/","number":10,"type":"single","pre-number":null,"date":"2026-12-15 07:00:00","cleanup":"timeline","description":"timeline\nzweite Zeile","userdata":null}
    ]}"#;

    fn state() -> State {
        let mut snaps = read_snapshots(&mut Snapper(LIST), &Tools::default());
        for s in &mut snaps.items {
            s.in_menu = [8, 9].contains(&s.number);
        }
        let mut state = State { can: Abilities { change: true, ..Abilities::default() }, ..State::default() };
        state.cleanup.snapshots = snaps;
        state
    }

    #[test]
    fn list_and_origin() {
        let s = state().cleanup.snapshots;
        assert_eq!((s.state.as_str(), s.count, s.newest.as_str(), s.oldest.as_str()), ("ok", 5, "15.12.2026, 07:00", "10.12.2026, 08:00"));
        assert_eq!(s.items.iter().map(|i| i.number).collect::<Vec<_>>(), [10, 9, 8, 7, 3]);
        let origin = |n: u64| s.items.iter().find(|i| i.number == n).unwrap().origin.clone();
        assert_eq!((origin(3).as_str(), origin(7).as_str(), origin(8).as_str(), origin(9).as_str(), origin(10).as_str()), ("von Hand", "Paketvorgang", "Paketvorgang", "MikOS Cockpit", "Zeitplan"));
        assert_eq!(s.items[2].pre_number, 7);
        // keine Zeilenumbrüche in die Liste
        assert_eq!(s.items[0].description, "timelinezweite Zeile");
        assert_eq!(snapshot_origin("single", "number", "backup before restore #16"), "Sicherung vor dem Zurückgehen");
    }

    #[test]
    fn booted_from_the_kernel_line() {
        assert_eq!(booted_snapshot("root=UUID=1 rootflags=subvol=/@ rw quiet"), 0);
        assert_eq!(booted_snapshot("quiet root=UUID=1 rw rootflags=subvol=/@/.snapshots/15/snapshot splash"), 15);
        assert_eq!(booted_snapshot("rootflags=compress=zstd,subvol=@/.snapshots/7/snapshot"), 7);
        assert_eq!(booted_snapshot("rootflags=subvol=/@/snapshot"), 0);
        assert_eq!(booted_snapshot(""), 0);
    }

    #[test]
    fn entries_in_the_boot_menu() {
        let conf = "/+MikOS\n  //linux\n  comment: kernel-id=linux\n    //Snapshots\n    ///15 | 2026-12-11 16:41:14\n    ////linux\n    ///3 │ 2026-12-14 14:38:10\n    ////linux\n    ///x9 kein Snapshot\n/+Anderes\n  //linux\n  ///99 | fremd\n";
        assert_eq!(parse_boot(conf, Some("MikOS")).snapshots, [3, 15]);
    }

    #[test]
    fn plans() {
        let st = state();
        let p = plan(&st, "snapshot-anlegen", &["  vor dem   Test (1) ".into()]).unwrap();
        assert_eq!(p.args, ["snapshot-anlegen", "vor dem Test (1)"]);
        for bad in ["", "   ", "-x", "a\"b", "a$(b)", "a`b", "a'b", "a\\b", "x|y", "a&b", &"x".repeat(81)] {
            assert!(plan(&st, "snapshot-anlegen", &[bad.to_string()]).is_err(), "{bad}");
        }
        assert!(snapshot_description("Größe ändern: Schritt 2/3!").is_ok());
        // Löschen: „vorher“ und „nachher“ gehören zusammen, aufsteigend, Unbekanntes wird abgelehnt
        let p = plan(&st, "snapshots-loeschen", &["8".into(), "3".into()]).unwrap();
        assert_eq!(p.args, ["snapshots-loeschen", "3", "7", "8"]);
        assert_eq!(p.title, "3 Snapshots löschen?");
        assert!(p.lines.iter().any(|l| l.starts_with("7 · ") && l.ends_with("(gehört zum gewählten Paketvorgang)")), "{:?}", p.lines);
        assert!(!p.note.contains("keinen Snapshot mehr"));
        assert_eq!(plan(&st, "snapshots-loeschen", &["7".into()]).unwrap().args, ["snapshots-loeschen", "7", "8"]);
        assert_eq!(plan(&st, "snapshots-loeschen", &["10".into()]).unwrap().title, "Diesen Snapshot löschen?");
        for bad in [vec![], vec!["0".to_string()], vec!["99".to_string()], vec!["3; rm".to_string()], vec!["-1".to_string()]] {
            assert!(plan(&st, "snapshots-loeschen", &bad).is_err(), "{bad:?}");
        }
        let all: Vec<String> = [3, 7, 8, 9, 10].iter().map(u64::to_string).collect();
        assert!(plan(&st, "snapshots-loeschen", &all).unwrap().note.contains("keinen Snapshot mehr"));
        let p = plan(&st, "snapshots-aufraeumen", &[]).unwrap();
        assert_eq!(p.args, ["snapshots-aufraeumen"]);
        assert!(p.lines[0].starts_with("4 von 5 "), "{:?}", p.lines);
        // aus einem Snapshot gestartet: nichts davon
        let mut booted = st.clone();
        booted.cleanup.snapshots.booted = 8;
        for kind in ["snapshot-anlegen", "snapshots-loeschen", "snapshots-aufraeumen"] {
            assert!(plan(&booted, kind, &["3".into()]).unwrap_err().contains("läuft gerade aus Snapshot 8"), "{kind}");
        }
        // Liste nicht lesbar: nichts ändern
        let mut denied = st;
        denied.cleanup.snapshots.state = "denied".into();
        assert!(plan(&denied, "snapshots-loeschen", &["3".into()]).is_err());
    }
}
