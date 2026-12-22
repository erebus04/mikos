//! System, nur lesend: Kernel, Grafik und Treiber, Aufräumen, Stand der Updates.
//!
//! Gelesen wird aus `/proc`, `/sys`, `/usr/lib/modules`, dem Paket-Zwischenspeicher
//! und dem Protokoll von pacman, dazu aus der Paketdatenbank (`pacman -Q`, `-Qdtq`, `-Qi`) und – wenn
//! der Benutzer sie lesen darf – die Liste der Snapshots (`snapper list`). Nichts hier ändert das
//! System. Die Suche nach Updates (`checkupdates`) läuft nur auf Wunsch, weil sie das Netz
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

mod boot;
mod plan;
mod version;

pub use self::boot::*;
pub use self::plan::*;
pub use self::version::*;

/// Wo gelesen wird: im laufenden System unter `/`. Für Tests und Bildschirmfotos lassen sich die
/// Dateien unter einem anderen Ordner nachstellen (`MIKOS_COCKPIT_SYSTEM_ROOT`); die Befehle
/// (pacman, snapper) fragen dann trotzdem das echte System – im Paketbau stehen dafür Attrappen im Pfad.
#[derive(Debug, Clone)]
pub struct Places {
    root: PathBuf,
}

impl Places {
    /// Das laufende System (oder der nachgestellte Ordner aus `MIKOS_COCKPIT_SYSTEM_ROOT`).
    pub fn system() -> Self {
        let root = std::env::var_os("MIKOS_COCKPIT_SYSTEM_ROOT").map(PathBuf::from).filter(|p| p.is_absolute());
        Self { root: root.unwrap_or_else(|| PathBuf::from("/")) }
    }

    /// Alle Orte unter diesem Ordner.
    pub fn under(root: &Path) -> Self {
        Self { root: root.to_path_buf() }
    }

    /// Läuft das Live-System des ISO (seit 0.46.2)? Dort sagen Platz, Dienste, Kernel und Hardware-Einrichtung nichts
    /// über einen Rechner aus. Erkannt an den Ordnern, die archiso beim Start anlegt – `/run/archiso` allein genügt
    /// nicht: Den haben auch die Beispieldaten des Selbsttests, die einen Rechner *und* die Seite „Installieren“ zeigen.
    pub fn live(&self) -> bool {
        ["airootfs", "cowspace", "bootmnt"].iter().any(|d| self.at(crate::installer::LIVE_MARK).join(d).is_dir())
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

/// Stand der Updates laut Protokoll von pacman.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Updates {
    /// letztes vollständiges Update (`pacman -Syu`), Sekunden seit 1970; 0 = unbekannt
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
    /// Lassen sich die Einstellungen oben in limine.conf ändern (Wartezeit)? Nicht, wenn ihre Prüfsumme im
    /// Startprogramm eingetragen ist oder die Datei nicht gefunden wurde. (seit 0.41)
    pub adjustable: bool,
    /// So viele Snapshots trägt limine-snapper-sync höchstens ins Bootmenü ein (0: unbekannt oder kein limine-snapper-sync)
    pub snapshot_entries: u32,
    /// Die Firmware kann „beim nächsten Start in die Einstellungen (UEFI)“ (OsIndicationsSupported)
    pub firmware_setup: bool,
    /// die Wartezeiten, die die Seite anbietet ([`BOOT_TIMEOUTS`])
    pub timeouts: Vec<u32>,
}

/// Wartezeiten des Bootmenüs, die die Seite anbietet (Sekunden). Mindestens eine Sekunde: Mit 0 erschiene das
/// Menü gar nicht mehr, und die Snapshots wären beim Start nicht zu erreichen.
pub const BOOT_TIMEOUTS: [u32; 8] = [1, 2, 3, 5, 8, 10, 15, 30];
/// So viele Snapshots im Bootmenü lässt die Seite zu.
pub const SNAPSHOT_ENTRIES: std::ops::RangeInclusive<u32> = 3..=10;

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
    /// das Live-System des ISO, kein eingerichteter Rechner (seit 0.46.2)
    pub live: bool,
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
    /// Updates
    pub updates: Updates,
    /// Firewall: eingeschaltet? (nur lesend, seit 0.35)
    pub firewall: crate::firewall::Firewall,
    /// Nacharbeiten nach einem Update: abgelegte Einstellungsdateien, Neustart, Dienste in alter Fassung (seit 0.40)
    pub followup: crate::followup::Followup,
    /// Ruhezustand: eingerichtet, einrichtbar oder nicht möglich (seit 0.41)
    pub hibernate: crate::hibernate::Hibernate,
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
    /// `fwupdmgr` ist da – Firmware-Updates lassen sich suchen und einspielen (seit 0.35).
    pub firmware: bool,
    /// Der Prüflauf von Btrfs lässt sich hier starten und einplanen: Das System liegt auf Btrfs, und
    /// btrfs-progs bringt Dienst und Zeitplan mit (seit 0.41).
    pub scrub: bool,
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

/// Ein ausstehendes Update: ein Systempaket oder eine Flatpak-App.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pending {
    /// Paketname oder Kennung der Flatpak-App
    pub name: String,
    /// installierte Fassung (bei Flatpak leer – die Abfrage nennt sie nicht)
    pub from: String,
    /// neue Fassung (bei Flatpak leer, wenn die App keine nennt, etwa bei Laufzeiten)
    pub to: String,
    /// `paket`, `flatpak` (für alle Benutzer installiert) oder `flatpak-eigen` (nur für diesen Benutzer)
    pub kind: String,
    /// bei Flatpak: der Name der App; sonst leer
    pub title: String,
}

impl Default for Pending {
    fn default() -> Self {
        Self { name: String::new(), from: String::new(), to: String::new(), kind: "paket".into(), title: String::new() }
    }
}

impl Pending {
    /// So nennt die Oberfläche den Eintrag in der Rückfrage zum Aktualisieren: ein Paket nur mit seinem
    /// Namen, eine Flatpak-App mit der Art davor (`flatpak:KENNUNG`, `flatpak-eigen:KENNUNG`).
    pub fn item(&self) -> String {
        if self.kind == "paket" {
            self.name.clone()
        } else {
            format!("{}:{}", self.kind, self.name)
        }
    }
}

/// Sieht das aus wie die Kennung einer Flatpak-App (`org.beispiel.App`)? Nichts, was `flatpak` als
/// Option läse, und nichts mit Zeichen außerhalb von Buchstaben, Ziffern, `.`, `_` und `-`.
pub fn valid_flatpak_id(id: &str) -> bool {
    id.len() <= 255
        && id.contains('.')
        && !id.contains("..")
        && id.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
        && !id.ends_with('.')
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

// --- Lesen -----------------------------------------------------------------------------------

/// Liest den ganzen Stand.
pub fn read(runner: &mut dyn Runner, places: &Places, tools: &Tools) -> State {
    let mut notes = Vec::new();
    let installed = read_installed(runner, &mut notes);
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
        firmware: crate::firmware::available(places),
        scrub: places.at("/usr/lib/systemd/system/btrfs-scrub@.timer").is_file() && root_is_btrfs(places),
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
    let firewall = crate::firewall::read(places, &installed);
    let followup = crate::followup::read(runner, places, &installed, crate::firmware::booted_at(places));
    let hibernate = crate::hibernate::state(places);
    let mut state = State { live: places.live(), kernels, boot, drivers, hardware, cleanup, sources, power, updates, firewall, followup, hibernate, notes, can, installed };
    offers(&mut state);
    state
}

/// Liegt das System (`/`) auf Btrfs? Aus `/proc/mounts`.
pub(crate) fn root_is_btrfs(places: &Places) -> bool {
    std::fs::read_to_string(places.at("/proc/mounts")).unwrap_or_default().lines().any(|l| {
        let mut parts = l.split_whitespace();
        matches!((parts.next(), parts.next(), parts.next()), (Some(_), Some("/"), Some("btrfs")))
    })
}

/// Wo die EFI-Partition eingehängt ist: `ESP_PATH` aus `/etc/default/limine`, sonst `/boot` (so richtet MikOS es ein).
pub fn esp_path(places: &Places) -> String {
    std::fs::read_to_string(places.at("/etc/default/limine"))
        .ok()
        .and_then(|t| limine_setting(&t, "ESP_PATH"))
        .filter(|p| p.starts_with('/') && p.len() <= 64 && p.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'_' | b'-' | b'.')))
        .unwrap_or_else(|| "/boot".to_string())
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

/// Die installierten Pakete (`pacman -Q`: Name → Fassung). Ließ sich die Paketdatenbank nicht lesen, steht der Grund in
/// `notes`, und die Liste ist leer. Für System, Drucker und Vela (seit 0.42 an einer Stelle).
pub(crate) fn read_installed(runner: &mut dyn Runner, notes: &mut Vec<String>) -> BTreeMap<String, String> {
    match runner.run("pacman", &["-Q".to_string()]) {
        Ok(out) if out.code == 0 => parse_installed(&out.text),
        Ok(out) => {
            notes.push(format!("Die Paketdatenbank ließ sich nicht lesen: {}", first_line(&out.text)));
            BTreeMap::new()
        }
        Err(e) => {
            notes.push(format!("Die Paketdatenbank ließ sich nicht lesen: {e}"));
            BTreeMap::new()
        }
    }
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
    let line: String = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("ohne Meldung").chars().take(200).collect();
    match explain(&line) {
        Some(german) => format!("{german} (Meldung: {line})"),
        None => line,
    }
}

/// Häufige Meldungen fremder Werkzeuge (pacman, lpstat, systemctl, curl …) auf Deutsch. Die Meldung
/// selbst bleibt dahinter stehen – zum Nachschlagen und für Fehlerberichte.
const EXPLAINED: &[(&str, &str)] = &[
    ("failed to connect to daemon", "Der Firmware-Dienst (fwupd) ist nicht erreichbar"),
    ("system battery is not at least", "Der Akku ist zu leer – erst ans Netzteil anschließen"),
    ("system power is too low", "Der Akku ist zu leer – erst ans Netzteil anschließen"),
    ("scheduler is not running", "Der Druckdienst (CUPS) läuft nicht"),
    ("unable to use bonjour", "Der Dienst für die Suche im Netz (Avahi) läuft nicht"),
    ("has not been booted with systemd", "Die Dienste lassen sich hier nicht abfragen – das System läuft ohne systemd"),
    ("failed to connect to bus", "Die Dienste lassen sich hier nicht abfragen – der Systembus ist nicht erreichbar"),
    ("cannot fetch updates", "Die Paketlisten ließen sich nicht laden – ist das Netz da?"),
    ("failed to synchronize all databases", "Die Paketlisten ließen sich nicht laden – ist das Netz da?"),
    ("failed retrieving file", "Eine Datei ließ sich nicht laden – ist das Netz da?"),
    ("could not resolve host", "Der Server ist nicht erreichbar – ist das Netz da?"),
    ("temporary failure in name resolution", "Der Server ist nicht erreichbar – ist das Netz da?"),
    ("network is unreachable", "Kein Netz"),
    ("connection refused", "Die Verbindung wurde abgelehnt"),
    ("connection timed out", "Keine Antwort – die Zeit ist abgelaufen"),
    ("operation timed out", "Keine Antwort – die Zeit ist abgelaufen"),
    ("unable to lock database", "pacman läuft schon oder wurde unterbrochen (Sperre /var/lib/pacman/db.lck)"),
    ("no space left on device", "Der Datenträger ist voll"),
    ("read-only file system", "Das Dateisystem ist nur lesbar"),
    ("permission denied", "Keine Berechtigung"),
    ("not authorized", "Nicht berechtigt – die Passwortabfrage wurde nicht bestätigt"),
    ("no such file or directory", "Datei oder Ordner nicht gefunden"),
    ("target not found", "Das Paket gibt es in den Paketquellen nicht"),
    ("signature is unknown trust", "Die Signatur eines Pakets ist unbekannt – Schlüssel fehlen oder sind veraltet"),
    ("invalid or corrupted package", "Ein Paket ist beschädigt oder seine Signatur stimmt nicht"),
    ("conflicting files", "Dateien eines Pakets gibt es schon – von einem anderen Paket oder von Hand angelegt"),
];

pub(crate) fn explain(line: &str) -> Option<&'static str> {
    let lower = line.to_lowercase();
    EXPLAINED.iter().find(|(pattern, _)| lower.contains(pattern)).map(|(_, german)| *german)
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
pub(crate) struct Stamp {
    /// Sekunden seit 1970 (UTC), wenn eine Zeitzone angegeben war
    pub(crate) seconds: Option<u64>,
    /// „TT.MM.JJJJ, HH:MM“ in der Ortszeit des Protokolls
    pub(crate) text: String,
}

/// `2026-12-10T12:34:56+0100` oder `2026-12-10 12:34:56`.
pub(crate) fn parse_stamp(stamp: &str) -> Option<Stamp> {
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
pub(crate) const LOG_TAIL: u64 = 8 * 1024 * 1024;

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

/// Die letztes vollständiges Update und die Zahl der dabei aktualisierten Pakete.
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

/// Sucht nach Updates (`checkupdates` aus pacman-contrib; braucht das Netz und ändert
/// nichts am System: Es lädt die Paketlisten in einen eigenen Ordner).
pub fn check_updates(runner: &mut dyn Runner) -> Result<Vec<Pending>, String> {
    match runner.run("checkupdates", &[]) {
        Err(_) => Err("Für die Suche fehlt das Programm „checkupdates“ (Paket pacman-contrib).".to_string()),
        // 2: keine Updates
        Ok(out) if out.code == 2 => Ok(Vec::new()),
        Ok(out) if out.code == 0 => Ok(out
            .text
            .lines()
            .filter_map(|l| {
                let mut words = l.split_whitespace();
                let (name, from, arrow, to) = (words.next()?, words.next()?, words.next()?, words.next()?);
                (arrow == "->" && valid_package(name)).then(|| Pending { name: name.into(), from: from.into(), to: to.into(), ..Pending::default() })
            })
            .collect()),
        Ok(out) => Err(format!("Die Suche nach Updates ist fehlgeschlagen: {}", first_line(&out.text))),
    }
}

/// Flatpak-Apps (und ihre Laufzeiten) mit neuerer Fassung – je Installation eine Abfrage: für alle
/// Benutzer (`--system`, aktualisiert das Werkzeug mit Verwalterrechten) und die eigenen (`--user`, ohne).
/// Liest nur (`flatpak remote-ls --updates`). Ohne Flatpak: nichts, kein Fehler.
pub fn check_flatpak_updates(runner: &mut dyn Runner) -> Result<Vec<Pending>, String> {
    let mut found = Vec::new();
    for (scope, kind) in [("--system", "flatpak"), ("--user", "flatpak-eigen")] {
        let args = ["remote-ls", "--updates", scope, "--columns=application,name,version"].map(String::from);
        let out = match runner.run("flatpak", &args) {
            Err(_) => return Ok(Vec::new()),
            Ok(out) if out.code == 0 => out,
            Ok(out) => return Err(out.text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("flatpak antwortet nicht").chars().take(160).collect()),
        };
        // Spalten durch Tabulator getrennt; alles, was keine Kennung ist (Leerzeilen, „Looking for updates…“), fällt weg
        let mut part: Vec<Pending> = out
            .text
            .lines()
            .filter_map(|line| {
                let mut columns = line.split('\t').map(str::trim);
                let id = columns.next().filter(|id| valid_flatpak_id(id))?;
                let title = columns.next().unwrap_or("");
                let to = columns.next().unwrap_or("");
                // Ohne App-Daten der Quelle nennt flatpak als Namen nur das letzte Stück der Kennung („default“,
                // „Breeze“) und keine Fassung – dann sagt die Kennung mehr (Probe 49992960319 vom 17.12.2026).
                // Mit Fassung ist es ein echter Name, auch wenn er so lautet wie das letzte Stück („VLC“).
                let title = if to.is_empty() && id.rsplit('.').next() == Some(title) { "" } else { title };
                Some(Pending { name: id.into(), from: String::new(), to: to.into(), kind: kind.into(), title: title.into() })
            })
            .collect();
        part.sort_by(|a, b| a.name.cmp(&b.name));
        part.dedup_by(|a, b| a.name == b.name);
        found.extend(part);
    }
    Ok(found)
}

/// Fasst die Suche nach Paket- und Flatpak-Updates zu einer Liste und einem Satz zusammen. Scheitert
/// ein Teil, zählt der andere trotzdem, und der Satz nennt, was sich nicht prüfen ließ.
pub fn updates_summary(system: Result<Vec<Pending>, String>, flatpak: Result<Vec<Pending>, String>) -> (Vec<Pending>, String) {
    let count = |n: usize, one: &str, many: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {many}") };
    match (system, flatpak) {
        (Ok(mut list), Ok(flat)) => {
            let (packages, flats) = (list.len(), flat.len());
            list.extend(flat);
            let text = match (packages + flats, flats) {
                (0, _) => "Das System ist auf dem neuesten Stand.".to_string(),
                (1, 0) => "Ein Update steht aus.".to_string(),
                (n, 0) => format!("{n} Updates stehen aus."),
                (1, _) => "Ein Update steht aus: 1 Flatpak.".to_string(),
                (n, _) if packages == 0 => format!("{n} Updates stehen aus: {}.", count(flats, "Flatpak", "Flatpaks")),
                (n, _) => format!("{n} Updates stehen aus: {}, {}.", count(packages, "Paket", "Pakete"), count(flats, "Flatpak", "Flatpaks")),
            };
            (list, text)
        }
        (Ok(list), Err(e)) => {
            let text = match list.len() {
                0 => "Bei den Systempaketen steht nichts aus.".to_string(),
                1 => "Ein Update steht aus.".to_string(),
                n => format!("{n} Updates stehen aus."),
            };
            (list, format!("{text} Die Flatpak-Apps ließen sich nicht prüfen: {e}"))
        }
        (Err(e), Ok(flat)) => {
            let text = match flat.len() {
                0 => e,
                1 => format!("{e} Bei Flatpak steht 1 Update aus."),
                n => format!("{e} Bei Flatpak stehen {n} Updates aus."),
            };
            (flat, text)
        }
        (Err(e), Err(more)) => (Vec::new(), format!("{e} Die Flatpak-Apps ließen sich nicht prüfen: {more}")),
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

/// Ausstehende Updates als JSON-Liste für die Oberfläche.
pub fn pending_json(list: &[Pending]) -> String {
    // `item`: so nennt die Oberfläche den Eintrag in der Rückfrage (siehe `Pending::item`)
    let rows: Vec<serde_json::Value> = list
        .iter()
        .map(|p| serde_json::json!({ "name": p.name, "from": p.from, "to": p.to, "kind": p.kind, "title": p.title, "item": p.item() }))
        .collect();
    serde_json::Value::Array(rows).to_string()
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
            "Letztes Update: {}",
            if u.last_upgrade_text.is_empty() {
                "unbekannt".to_string()
            } else {
                let days = if u.last_upgrade > 0 && now >= u.last_upgrade { format!(", vor {} Tagen", (now - u.last_upgrade) / 86_400) } else { String::new() };
                format!("{} Uhr ({} Pakete{days})", u.last_upgrade_text, u.last_upgrade_packages)
            }
        ));
        out.push(self.firewall.text());
        let f = &self.followup;
        let mut open = Vec::new();
        if !f.restart.is_empty() {
            open.push(format!("Neustart empfohlen ({})", f.restart.join(", ")));
        }
        if !f.services.is_empty() {
            open.push(format!("Dienste in alter Fassung: {}", f.services.iter().map(|s| s.unit.as_str()).collect::<Vec<_>>().join(", ")));
        }
        if !f.leftovers.is_empty() {
            open.push(format!("abgelegte Einstellungsdateien: {}", f.leftovers.iter().map(|l| l.path.as_str()).collect::<Vec<_>>().join(", ")));
        }
        out.push(format!("Nach dem Update: {}", if open.is_empty() { "nichts offen".to_string() } else { open.join("; ") }));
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
        assert_eq!(u.last_upgrade_packages, 2, "nur die Pakete dieses Updates");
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
        assert!(text.contains("Letztes Update: 09.12.2026, 20:15 Uhr (1 Pakete, vor 3 Tagen)"), "{text}");
        assert!(text.contains("Snapshots:       nur mit Verwalterrechten lesbar"), "{text}");
        assert!(text.contains("Firewall:        keine – weder ufw noch firewalld ist installiert"), "{text}");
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
        fs::write(&path, include_str!("../../../helper/hardware-regeln")).unwrap();
        Tools { rules: Some(path), ..Tools::default() }
    }

    fn tool_dir(root: &Path) -> Tools {
        use std::os::unix::fs::PermissionsExt;
        let dir = root.join("werkzeuge");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(crate::hardware::RULES_FILE), include_str!("../../../helper/hardware-regeln")).unwrap();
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
    fn start_einstellungen_wartezeit_snapshots_und_firmware() {
        let (root, _, tools) = sample("starteinstellungen", "");
        write(&root, "boot/limine.conf", LIMINE);
        write(&root, "etc/default/limine", "ESP_PATH=\"/boot\"\nTARGET_OS_NAME=\"MikOS\"\n");
        write(&root, "usr/bin/limine-mkinitcpio", "");
        let places = Places::under(&root);
        let mut runner = Scripted::default().answer("pacman -Q", 0, "linux 6.18.1-2\nlinux-lts 6.12.60-1\n");
        // ohne limine-snapper-sync und ohne UEFI-Variable: Nur die Wartezeit lässt sich setzen
        let state = read(&mut runner, &places, &tools);
        let b = &state.boot;
        assert_eq!((b.timeout.as_str(), b.adjustable, b.snapshot_entries, b.firmware_setup), ("5", true, 0, false));
        assert_eq!(b.timeouts, BOOT_TIMEOUTS);
        let p = plan(&state, "bootmenue-wartezeit", &["10".into()]).unwrap();
        assert_eq!((p.title.as_str(), p.args.as_slice()), ("Wartezeit im Bootmenü auf 10 Sekunden setzen?", &["bootmenue-wartezeit".to_string(), "10".to_string()][..]));
        assert_eq!(p.lines, ["jetzt: 5 Sekunden", "/boot/limine.conf: timeout: 10"]);
        assert!(p.note.contains("EFI-Partition"));
        assert_eq!(plan(&state, "bootmenue-wartezeit", &["1".into()]).unwrap().title, "Wartezeit im Bootmenü auf 1 Sekunde setzen?");
        assert_eq!(plan(&state, "bootmenue-wartezeit", &["5".into()]).unwrap_err(), "Die Wartezeit steht schon auf 5 Sekunden.");
        for bad in ["0", "4", "31", "-1", "zehn", "", "10; reboot"] {
            assert_eq!(plan(&state, "bootmenue-wartezeit", &[bad.into()]).unwrap_err(), "Diese Wartezeit bietet die Seite nicht an.", "{bad}");
        }
        assert!(plan(&state, "bootmenue-snapshots", &["7".into()]).unwrap_err().contains("limine-snapper-sync"));
        assert!(plan(&state, "firmware-neustart", &[]).unwrap_err().contains("bietet den Neustart in ihre Einstellungen nicht an"));
        // mit limine-snapper-sync (die Zahl steht in seiner Datei) und einer Firmware, die es kann
        write(&root, "usr/bin/limine-snapper-sync", "");
        write(&root, "etc/limine-snapper-sync.conf", "LIMIT_USAGE_PERCENT=85\n# MikOS Cockpit: MAX_SNAPSHOT_ENTRIES von Hand gewählt\nMAX_SNAPSHOT_ENTRIES=5\n");
        let var = root.join("sys/firmware/efi/efivars/OsIndicationsSupported-8be4df61-93ca-11d2-aa0d-00e098032b8c");
        fs::create_dir_all(var.parent().unwrap()).unwrap();
        fs::write(&var, [6u8, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]).unwrap();
        let state = read(&mut runner, &places, &tools);
        assert_eq!((state.boot.snapshot_entries, state.boot.firmware_setup), (5, true));
        let p = plan(&state, "bootmenue-snapshots", &["8".into()]).unwrap();
        assert_eq!((p.title.as_str(), p.args.as_slice()), ("Höchstens 8 Snapshots im Bootmenü?", &["bootmenue-snapshots".to_string(), "8".to_string()][..]));
        assert!(p.lines[0] == "jetzt: höchstens 5" && p.note.contains("mehr Platz auf der EFI-Partition"));
        assert!(!plan(&state, "bootmenue-snapshots", &["3".into()]).unwrap().note.contains("mehr Platz"));
        assert_eq!(plan(&state, "bootmenue-snapshots", &["5".into()]).unwrap_err(), "Im Bootmenü stehen schon höchstens 5 Snapshots.");
        for bad in ["2", "11", "0", "", "acht"] {
            assert_eq!(plan(&state, "bootmenue-snapshots", &[bad.into()]).unwrap_err(), "Diese Zahl bietet die Seite nicht an.", "{bad}");
        }
        let p = plan(&state, "firmware-neustart", &[]).unwrap();
        assert!(p.args.is_empty() && p.title.contains("Firmware-Einstellungen (UEFI)") && p.note.contains("Offene Dokumente vorher speichern"));
        // die Firmware kann es nicht (unterstes Bit nicht gesetzt)
        fs::write(&var, [6u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]).unwrap();
        assert!(!read(&mut runner, &places, &tools).boot.firmware_setup);
        // Prüfsumme der limine.conf eingetragen: Die Wartezeit bleibt, wie sie ist
        write(&root, "etc/default/limine", "ESP_PATH=\"/boot\"\nENABLE_ENROLL_LIMINE_CONFIG=yes\n");
        let state = read(&mut runner, &places, &tools);
        assert!(!state.boot.adjustable);
        assert!(plan(&state, "bootmenue-wartezeit", &["10".into()]).unwrap_err().contains("Prüfsumme"));
        // dieselben Werte nimmt das Werkzeug an
        let tool = include_str!("../../../helper/system-aendern");
        assert!(tool.contains(&format!("case $n in {}) ;;", BOOT_TIMEOUTS.map(|t| t.to_string()).join("|"))), "Wartezeiten im Werkzeug");
        assert!(tool.contains("[[ $n =~ ^([3-9]|10)$ ]]") && *SNAPSHOT_ENTRIES.start() == 3 && *SNAPSHOT_ENTRIES.end() == 10);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prueflauf_und_ruhezustand_nur_wo_sie_gehen() {
        let (root, state, tools) = sample("pruefung", "");
        // ohne Btrfs: weder Prüflauf noch Ruhezustand
        assert!(!state.can.scrub);
        assert!(plan(&state, "pruefung-starten", &[]).unwrap_err().contains("nicht auf Btrfs"));
        assert!(plan(&state, "ruhezustand", &["an".into()]).unwrap_err().contains("nicht auf Btrfs"));
        // MikOS ab Werk: Btrfs, UEFI, Initramfs mit systemd, btrfs-progs
        write(&root, "proc/mounts", "/dev/vda2 / btrfs rw,noatime 0 0\n");
        write(&root, "usr/lib/systemd/system/btrfs-scrub@.timer", "");
        write(&root, "proc/meminfo", "MemTotal:       16303412 kB\n");
        write(&root, "proc/swaps", "Filename Type Size Used Priority\n/dev/zram0 partition 8151704 0 100\n");
        write(&root, "sys/power/state", "freeze mem disk\n");
        write(&root, "etc/mkinitcpio.conf", "HOOKS=(base systemd block filesystems)\n");
        fs::create_dir_all(root.join("sys/firmware/efi/efivars")).unwrap();
        let places = Places::under(&root);
        let mut runner = Scripted::default().answer("pacman -Q", 0, "linux 6.18.1-2\n");
        let state = read(&mut runner, &places, &tools);
        assert!(state.can.scrub);
        let p = plan(&state, "pruefung-timer", &["an".into()]).unwrap();
        assert_eq!((p.title.as_str(), p.confirm.as_str(), p.args.as_slice()), ("Dateisystem monatlich prüfen?", "Einschalten", &["pruefung-timer".to_string(), "an".to_string()][..]));
        assert_eq!(plan(&state, "pruefung-timer", &["aus".into()]).unwrap().title, "Monatliche Prüfung ausschalten?");
        assert_eq!(plan(&state, "pruefung-timer", &["vielleicht".into()]).unwrap_err(), "an oder aus?");
        let p = plan(&state, "pruefung-starten", &[]).unwrap();
        assert!(p.args == ["pruefung-starten"] && p.note.contains("Geändert wird nichts"));
        // Ruhezustand: einrichtbar, die Rückfrage nennt die Größe
        assert_eq!((state.hibernate.state.as_str(), state.hibernate.ram_gib), ("aus", 16));
        let p = plan(&state, "ruhezustand", &["an".into()]).unwrap();
        assert_eq!((p.title.as_str(), p.args.as_slice()), ("Ruhezustand einrichten?", &["ruhezustand".to_string(), "an".to_string()][..]));
        assert_eq!(p.lines[0], "Auslagerungsdatei /swap/swapfile anlegen: 16 GiB, so groß wie der Arbeitsspeicher");
        assert!(p.note.contains("Gebraucht werden 16 GiB und 10 GiB Luft") && p.note.contains("Snapshot"));
        assert_eq!(plan(&state, "ruhezustand", &["aus".into()]).unwrap_err(), "Der Ruhezustand ist nicht eingerichtet.");
        assert_eq!(plan(&state, "ruhezustand", &["vielleicht".into()]).unwrap_err(), "an oder aus?");
        // eingerichtet: Entfernen nennt, was frei wird
        write(&root, "etc/fstab", "UUID=x / btrfs rw 0 0\n# >>> MikOS Cockpit: Ruhezustand (Auslagerungsdatei) – entfernen über MikOS Cockpit (System › Hardware)\n/swap/swapfile none swap defaults,pri=1 0 0\n# <<< MikOS Cockpit: Ruhezustand\n");
        write(&root, "proc/swaps", "Filename Type Size Used Priority\n/dev/zram0 partition 8151704 0 100\n/swap/swapfile file 16777212 0 1\n");
        let state = read(&mut runner, &places, &tools);
        let p = plan(&state, "ruhezustand", &["aus".into()]).unwrap();
        assert_eq!((p.title.as_str(), p.lines[0].as_str()), ("Ruhezustand wieder entfernen?", "Auslagerungsdatei /swap/swapfile löschen (16,0 GiB werden frei)"));
        assert_eq!(plan(&state, "ruhezustand", &["an".into()]).unwrap_err(), "Der Ruhezustand ist schon eingerichtet.");
        // dieselben Befehle kennt das Werkzeug
        let tool = include_str!("../../../helper/system-aendern");
        for command in ["pruefung-timer)", "pruefung-starten)", "ruhezustand)", "bootmenue-wartezeit)", "bootmenue-snapshots)", "vorlage-verwerfen)", "vorlage-uebernehmen)", "dienste-neustarten)"] {
            assert!(tool.contains(&format!("\n  {command}")), "{command} fehlt im Werkzeug");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn neustart_in_die_firmware_ohne_werkzeug() {
        let mut lines = Vec::new();
        let mut runner = Scripted::default().answer("systemctl reboot --firmware-setup", 0, "");
        assert_eq!(firmware_restart(&mut runner, &mut |l: &str| lines.push(l.to_string())), Outcome::Done("Der Neustart ist angefordert.".into()));
        assert_eq!(runner.calls, [["systemctl", "reboot", "--firmware-setup"].map(String::from).to_vec()]);
        let mut runner = Scripted::default().answer("systemctl reboot --firmware-setup", 1, "Failed to set reboot-to-firmware flag: Access denied\n");
        assert_eq!(
            firmware_restart(&mut runner, &mut |_: &str| {}),
            Outcome::Failed("Der Neustart in die Firmware-Einstellungen ließ sich nicht anfordern: Failed to set reboot-to-firmware flag: Access denied".into())
        );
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
        assert!(json.contains("\"can\":{\"change\":true,\"paccache\":true,\"flatpak\":false,\"firmware\":false,\"scrub\":false}") && !json.contains("installed\":{"), "{json}");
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
        let mut runner = Scripted::default().answer("pkexec", 0, "==> Systempakete (pacman -Syu)\n(1/1) upgrading mesa\nHinweis: Ein Dienst wurde neu gestartet.\nNeue Snapshots: 60 61");
        let mut seen = Vec::new();
        let text = apply_lines(&mut runner, &tools, &p, &mut |l| seen.push(l.to_string())).unwrap();
        assert_eq!(seen.len(), 4);
        assert_eq!(text, "Das System ist aktualisiert. Hinweis: Ein Dienst wurde neu gestartet. Snapshots dazu: 60, 61.");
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

    /// Flatpak-Updates gehören auf die Seite System › Updates (17.12.2026): Bis 0.35.2 zählte sie nur
    /// Systempakete – stand nur ein Flatpak-Update an, meldete es der Update-Hinweis, aber die Seite bot
    /// nichts zum Aktualisieren an.
    #[test]
    fn flatpak_updates_stehen_in_der_liste_und_lassen_sich_einspielen() {
        // --- suchen: je Installation (für alle Benutzer, eigene) eine Abfrage; Laufzeiten zählen mit
        let system = "org.onlyoffice.desktopeditors\tONLYOFFICE Desktopeditoren\t9.2.0\norg.freedesktop.Platform.GL.default\tMesa\t\norg.onlyoffice.desktopeditors\tONLYOFFICE Desktopeditoren\t9.2.0\n\nLooking for updates…\n";
        let mut runner = Scripted::default().answer("flatpak remote-ls --updates --system", 0, system).answer("flatpak remote-ls --updates --user", 0, "com.example.Spiel\tSpiel\t1.4\n");
        let found = check_flatpak_updates(&mut runner).unwrap();
        assert_eq!(runner.calls[0], ["flatpak", "remote-ls", "--updates", "--system", "--columns=application,name,version"]);
        let short: Vec<(&str, &str, &str, &str)> = found.iter().map(|p| (p.kind.as_str(), p.name.as_str(), p.title.as_str(), p.to.as_str())).collect();
        assert_eq!(short, [
            ("flatpak", "org.freedesktop.Platform.GL.default", "Mesa", ""),
            ("flatpak", "org.onlyoffice.desktopeditors", "ONLYOFFICE Desktopeditoren", "9.2.0"),
            ("flatpak-eigen", "com.example.Spiel", "Spiel", "1.4"),
        ]);
        // so antwortet flatpak 1.18 ohne App-Daten der Quelle: Name = letztes Stück der Kennung, keine dritte Spalte
        let mut runner = Scripted::default().answer("flatpak remote-ls --updates --system", 0, "").answer("flatpak remote-ls --updates --user", 0, "org.gtk.Gtk3theme.Breeze\tBreeze\n");
        assert_eq!(check_flatpak_updates(&mut runner).unwrap(), [Pending { name: "org.gtk.Gtk3theme.Breeze".into(), kind: "flatpak-eigen".into(), ..Pending::default() }]);
        // ohne Flatpak: nichts, kein Fehler; ohne Netz: Fehler mit der ersten Zeile
        assert_eq!(check_flatpak_updates(&mut Scripted::default()), Ok(Vec::new()));
        let mut runner = Scripted::default().answer("flatpak remote-ls --updates --system", 1, "error: Unable to load summary from remote flathub\nmehr");
        assert_eq!(check_flatpak_updates(&mut runner).unwrap_err(), "error: Unable to load summary from remote flathub");
        // Unsinn in der Ausgabe wird keine Kennung
        let mut runner = Scripted::default().answer("flatpak remote-ls --updates --system", 0, "ohne-punkt\tX\t1\n-böse.option\tY\t1\na.b c\tZ\t1\n").answer("flatpak remote-ls --updates --user", 0, "");
        assert_eq!(check_flatpak_updates(&mut runner), Ok(Vec::new()));

        // --- zusammenfassen: eine Liste, ein Satz
        let pk = |name: &str| Pending { name: name.into(), from: "1".into(), to: "2".into(), ..Pending::default() };
        let (list, text) = updates_summary(Ok(vec![pk("mesa"), pk("linux")]), Ok(found.clone()));
        assert_eq!((list.len(), text.as_str()), (5, "5 Updates stehen aus: 2 Pakete, 3 Flatpaks."));
        let (list, text) = updates_summary(Ok(Vec::new()), Ok(found[2..].to_vec()));
        assert_eq!((list.len(), text.as_str()), (1, "Ein Update steht aus: 1 Flatpak."), "nur ein Flatpak-Update: Es steht in der Liste");
        assert_eq!(updates_summary(Ok(vec![pk("mesa")]), Ok(Vec::new())).1, "Ein Update steht aus.");
        assert_eq!(updates_summary(Ok(Vec::new()), Ok(Vec::new())), (Vec::new(), "Das System ist auf dem neuesten Stand.".to_string()));
        // ein Teil ließ sich nicht prüfen: der andere zählt, und der Satz sagt es
        let (list, text) = updates_summary(Ok(vec![pk("mesa")]), Err("error: no network".into()));
        assert_eq!((list.len(), text.as_str()), (1, "Ein Update steht aus. Die Flatpak-Apps ließen sich nicht prüfen: error: no network"));
        let (list, text) = updates_summary(Ok(Vec::new()), Err("error: no network".into()));
        assert!(list.is_empty() && text.starts_with("Bei den Systempaketen steht nichts aus. Die Flatpak-Apps ließen sich nicht prüfen"), "{text}");
        let (list, text) = updates_summary(Err("Die Suche nach Updates ist fehlgeschlagen: kein Netz".into()), Ok(found.clone()));
        assert_eq!((list.len(), text.as_str()), (3, "Die Suche nach Updates ist fehlgeschlagen: kein Netz Bei Flatpak stehen 3 Updates aus."));

        // --- Rückfrage: was die Oberfläche schickt („paket“ nur der Name, Flatpak mit Art davor)
        let state = State { can: Abilities { change: true, flatpak: true, ..Abilities::default() }, ..State::default() };
        let items = |list: &[Pending]| -> Vec<String> { list.iter().map(Pending::item).collect() };
        assert_eq!(items(&found), ["flatpak:org.freedesktop.Platform.GL.default", "flatpak:org.onlyoffice.desktopeditors", "flatpak-eigen:com.example.Spiel"]);
        assert_eq!(pk("mesa").item(), "mesa");
        let json: serde_json::Value = serde_json::from_str(&pending_json(&[pk("mesa"), found[2].clone()])).unwrap();
        assert_eq!((json[0]["item"].as_str(), json[0]["kind"].as_str()), (Some("mesa"), Some("paket")));
        assert_eq!((json[1]["item"].as_str(), json[1]["title"].as_str()), (Some("flatpak-eigen:com.example.Spiel"), Some("Spiel")));
        // alles zusammen: über das Werkzeug; jede Gruppe hat ihre Zeile
        let mut all = vec!["mesa".to_string()];
        all.extend(items(&found));
        let p = plan(&state, "aktualisieren", &all).unwrap();
        assert_eq!(p.args, ["aktualisieren"]);
        assert!(p.lines[0].starts_with("1 Paket aus den Paketquellen (pacman -Syu): mesa"), "{:?}", p.lines);
        assert!(p.lines[1].starts_with("2 Flatpak-Apps für alle Benutzer") && p.lines[1].contains("org.onlyoffice.desktopeditors"), "{:?}", p.lines);
        assert!(p.lines[2].starts_with("1 eigene Flatpak-App") && p.lines[2].contains("com.example.Spiel"), "{:?}", p.lines);
        // nur Flatpak-Apps für alle Benutzer: auch über das Werkzeug (Verwalterrechte); pacman läuft dabei mit
        let p = plan(&state, "aktualisieren", &items(&found[..2])).unwrap();
        assert_eq!(p.args, ["aktualisieren"]);
        assert!(p.lines.iter().any(|l| l.contains("pacman -Syu") && l.contains("kein Update gefunden")), "{:?}", p.lines);
        // nur eigene: ohne Werkzeug, ohne Passwort, ohne Snapshot
        let p = plan(&state, "aktualisieren", &items(&found[2..])).unwrap();
        assert!(p.args.is_empty(), "ohne Verwalterrechte: {:?}", p.args);
        assert!(p.title.contains("Eigene Flatpak-Apps") && p.note.contains("kein Passwort"), "{} / {}", p.title, p.note);
        // wie bisher: nur Pakete; nichts; Unsinn
        let p = plan(&state, "aktualisieren", &["mesa".into()]).unwrap();
        assert_eq!((p.args, p.lines.len()), (vec!["aktualisieren".to_string()], 2));
        assert!(plan(&state, "aktualisieren", &[]).unwrap_err().contains("es steht kein Update aus"));
        for bad in ["flatpak:-x.y", "flatpak:ohnepunkt", "flatpak-eigen:a.b;rm", "flatpak:", "Flatpak:a.b", "-mesa"] {
            assert!(plan(&state, "aktualisieren", &[bad.to_string()]).is_err(), "{bad}");
        }

        // --- einspielen: Auch eine Laufzeit allein (ohne App) zählt als „es gibt etwas“ – sonst bliebe ihr Update stehen
        let mut runner = Scripted::default().answer("flatpak --user list", 0, "org.freedesktop.Platform\n").answer("flatpak --user update", 0, "");
        assert!(matches!(update_user_flatpaks(&mut runner, &mut |_| {}), Some(Ok(_))));
        assert_eq!(runner.calls[0], ["flatpak", "--user", "list", "--columns=application"]);

        // --- Ausgang, wenn nur die eigenen dran waren
        assert_eq!(update_user_only(Some(Ok("egal".into()))), Outcome::Done("Die eigenen Flatpak-Apps sind aktualisiert.".into()));
        assert!(matches!(update_user_only(Some(Err("Die eigenen Flatpak-Apps ließen sich nicht aktualisieren: x".into()))), Outcome::Failed(t) if t.ends_with(": x")));
        assert_eq!(update_user_only(None), Outcome::Done("Es gab nichts zu aktualisieren.".into()));
    }

    /// CODE-003: Ein Update, bei dem ein Teil scheitert, ist nicht „geklappt“. Die Systempakete, die
    /// Flatpak-Apps des Systems und die eigenen Flatpak-Apps werden je für sich bewertet.
    #[test]
    fn teilweise_gescheitertes_update_ist_kein_erfolg() {
        let tools = Tools { change: Some(PathBuf::from("/usr/lib/mikos-cockpit/system-aendern")), ..Tools::default() };
        let p = Plan {
            title: "Aktualisieren".into(),
            lines: Vec::new(),
            note: String::new(),
            confirm: String::new(),
            done: "Das System ist aktualisiert.".into(),
            args: vec!["aktualisieren".into()],
        };
        let gut = "==> Systempakete (pacman -Syu)\n(1/1) upgrading mesa\n==> Flatpak-Apps (flatpak update)\nNothing to do.\nUpdate abgeschlossen.\nNeue Snapshots: 60 61";
        let halb = "==> Systempakete (pacman -Syu)\n(1/1) upgrading mesa\n==> Flatpak-Apps (flatpak update)\nerror: Unable to load summary from remote flathub\nTeilweise: Die Flatpak-Apps des Systems ließen sich nicht aktualisieren; die Systempakete sind aktuell.\nNeue Snapshots: 60 61";

        // alles gelungen
        let done = apply_outcome(&mut Scripted::default().answer("pkexec", 0, gut), &tools, &p, &mut |_| {});
        assert_eq!(done, Outcome::Done("Das System ist aktualisiert. Snapshots dazu: 60, 61.".into()));
        // die Flatpak-Apps des Systems sind gescheitert: das Werkzeug endet mit 0, meldet es aber
        let partial = apply_outcome(&mut Scripted::default().answer("pkexec", 0, halb), &tools, &p, &mut |_| {});
        let Outcome::Partial(text) = &partial else { panic!("erwartet: teilweise – bekommen: {partial:?}") };
        assert!(text.contains("Die Flatpak-Apps des Systems ließen sich nicht aktualisieren") && text.contains("Snapshots dazu: 60, 61."), "{text}");
        assert!(!text.contains("Teilweise:"), "die Kennung gehört nicht in die Meldung: {text}");
        // ganz gescheitert (pacman bricht ab)
        let failed = apply_outcome(&mut Scripted::default().answer("pkexec", 1, "error: failed to synchronize all databases"), &tools, &p, &mut |_| {});
        assert!(matches!(&failed, Outcome::Failed(t) if t.contains("Rückgabewert 1")), "{failed:?}");
        // wer nur „geklappt oder nicht“ wissen will, bekommt für „teilweise“ kein Scheitern – aber den Satz dazu
        assert!(apply_lines(&mut Scripted::default().answer("pkexec", 0, halb), &tools, &p, &mut |_| {}).unwrap().contains("ließen sich nicht aktualisieren"));

        // dazu die eigenen Flatpak-Apps
        let user_ok = || Some(Ok::<String, String>("Die eigenen Flatpak-Apps sind ebenfalls aktuell.".into()));
        let user_bad = || Some(Err::<String, String>("Die eigenen Flatpak-Apps ließen sich nicht aktualisieren: error: no network".into()));
        assert_eq!(update_outcome(done.clone(), None), done, "keine eigenen Flatpak-Apps");
        assert_eq!(update_outcome(done.clone(), user_ok()), Outcome::Done("Das System ist aktualisiert. Snapshots dazu: 60, 61. Die eigenen Flatpak-Apps sind ebenfalls aktuell.".into()));
        let mixed = update_outcome(done.clone(), user_bad());
        assert!(matches!(&mixed, Outcome::Partial(t) if t.starts_with("Nicht alles ist aktualisiert.") && t.contains("Das System ist aktualisiert.") && t.contains("eigenen Flatpak-Apps ließen sich nicht")), "{mixed:?}");
        let both = update_outcome(partial.clone(), user_bad());
        assert!(matches!(&both, Outcome::Partial(t) if t.matches("Nicht alles ist aktualisiert.").count() == 1 && t.contains("des Systems ließen") && t.contains("eigenen Flatpak-Apps ließen")), "{both:?}");
        assert!(matches!(update_outcome(partial, user_ok()), Outcome::Partial(t) if t.starts_with("Nicht alles ist aktualisiert.")));
        // ist schon das Update des Systems gescheitert, bleibt es dabei
        assert_eq!(update_outcome(failed.clone(), user_ok()), failed);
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
    fn fremde_meldungen_werden_erklaert() {
        assert_eq!(first_line("\nlpstat: Scheduler is not running\n"), "Der Druckdienst (CUPS) läuft nicht (Meldung: lpstat: Scheduler is not running)");
        assert_eq!(first_line("error: unable to lock database"), "pacman läuft schon oder wurde unterbrochen (Sperre /var/lib/pacman/db.lck) (Meldung: error: unable to lock database)");
        assert_eq!(first_line("etwas ganz anderes"), "etwas ganz anderes");
        assert_eq!(first_line(""), "ohne Meldung");
        // jede Erklärung ist ein Satzteil ohne Punkt am Ende, die Muster sind klein geschrieben
        for (pattern, german) in EXPLAINED {
            assert_eq!(*pattern, pattern.to_lowercase());
            assert!(!german.ends_with('.'), "{german}");
        }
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
            Pending { name: "mesa".into(), from: "25.3.1-1".into(), to: "25.3.2-1".into(), ..Pending::default() },
            Pending { name: "linux".into(), from: "6.18.1-2".into(), to: "6.18.2-1".into(), ..Pending::default() },
        ]);
        let mut runner = Scripted::default().answer("checkupdates", 2, "");
        assert_eq!(check_updates(&mut runner), Ok(Vec::new()));
        let mut runner = Scripted::default().answer("checkupdates", 1, "==> ERROR: Cannot fetch updates");
        assert_eq!(check_updates(&mut runner), Err("Die Suche nach Updates ist fehlgeschlagen: Die Paketlisten ließen sich nicht laden – ist das Netz da? (Meldung: ==> ERROR: Cannot fetch updates)".to_string()));
        let _ = fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod snapshot_tests {

    /// Die Seite rechnet bis zum ersten Einlesen mit dem leeren Stand (`SystemInfo.emptyJson`, seit 0.42) – darin
    /// muss alles stehen, was sie liest.
    #[test]
    fn leerer_stand_hat_alle_felder_der_seite() {
        let v: serde_json::Value = serde_json::from_str(&State::default().to_json()).expect("JSON");
        let wanted: &[(&str, &[&str])] = &[
            ("kernels", &["running", "installed", "reboot", "lts", "offer", "liquorixSource", "liquorixOurs", "liquorixLeftover"]),
            ("boot", &["state", "conf", "os", "kernels", "timeout", "rememberLast", "defaultKernel", "settable", "note", "bootOrder", "adjustable", "snapshotEntries", "firmwareSetup", "timeouts"]),
            ("drivers", &["gpus", "unbound", "nvidiaMissing", "nvidiaFix"]),
            ("hardware", &["rules", "items", "wifi", "bluetooth", "firmwareMissing", "journal"]),
            ("can", &["change", "paccache", "flatpak", "firmware", "scrub"]),
            ("firewall", &["state", "name", "detail"]),
            ("hibernate", &["state", "note", "ramGib", "swapBytes"]),
            ("followup", &["leftovers", "restart", "services"]),
            ("sources", &["active", "offers"]),
            ("power", &["battery", "batteries", "manager", "version", "switcherMissing", "limit", "savedStart", "savedStop", "vendor", "limitNote", "firmwareSetting", "firmwareValue"]),
            ("cleanup", &["orphans", "orphansBytes", "cache", "snapshots"]),
            ("updates", &["lastUpgrade", "lastUpgradeText", "lastUpgradePackages"]),
        ];
        for (part, keys) in wanted {
            for key in *keys {
                assert!(v[part].get(key).is_some(), "{part}.{key} fehlt im leeren Stand");
            }
        }
        assert!(v["notes"].is_array());
        let h: serde_json::Value = serde_json::from_str(&crate::health::Health::default().to_json()).expect("JSON");
        for key in ["disks", "filesystems", "scrub", "space", "failed", "backup", "level", "summary", "findings", "notes", "areas"] {
            assert!(h.get(key).is_some(), "health.{key} fehlt");
        }
        for key in ["available", "timer", "running", "last", "result", "detail", "next"] {
            assert!(h["scrub"].get(key).is_some(), "health.scrub.{key} fehlt");
        }
    }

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
        // REV-001: Das gilt für jeden Eingriff – was in einer solchen Sitzung am System geändert wird, landet
        // im Arbeitsspeicher und ist nach dem Neustart weg; ein Update schriebe zudem in den Startbereich des
        // eigentlichen Systems. Abgelehnt wird schon bei der Rückfrage, vor jeder Passwortabfrage.
        for (kind, item) in [
            ("aktualisieren", "mesa"), ("verwaiste", "mesa"), ("zwischenspeicher", ""), ("kernel-installieren", "lts"), ("kernel-entfernen", "lts"),
            ("standard-kernel", "lts"), ("bootmenue-eintragen", "lts"), ("energie", "tlp"), ("ladegrenze", "aus"), ("quelle-einbinden", "multilib"),
        ] {
            let e = plan(&booted, kind, &[item.to_string()]).unwrap_err();
            assert!(e.contains("läuft gerade aus Snapshot 8") && e.contains("normal neu starten"), "{kind}: {e}");
        }
        // Liste nicht lesbar: nichts ändern
        let mut denied = st;
        denied.cleanup.snapshots.state = "denied".into();
        assert!(plan(&denied, "snapshots-loeschen", &["3".into()]).is_err());
    }
}
