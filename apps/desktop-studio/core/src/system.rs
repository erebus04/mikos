//! System, nur lesend: Kernel, Grafik und Treiber, Aufräumen, Stand der Aktualisierungen.
//!
//! Gelesen wird aus `/proc`, `/sys`, `/usr/lib/modules`, `/var/lib/chwd`, dem Paket-Zwischenspeicher
//! und dem Protokoll von pacman, dazu aus der Paketdatenbank (`pacman -Q`, `-Qdtq`, `-Qi`) und – wenn
//! der Benutzer sie lesen darf – die Liste der Snapshots (`snapper list`). Nichts hier ändert das
//! System. Die Suche nach Aktualisierungen (`checkupdates`) läuft nur auf Wunsch, weil sie das Netz
//! braucht und dauert.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{BufRead, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::packages::valid_package;
use crate::run::Runner;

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

    fn at(&self, absolute: &str) -> PathBuf {
        self.root.join(absolute.trim_start_matches('/'))
    }
}

// --- Ergebnis --------------------------------------------------------------------------------

/// Ein installierter Kernel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Kernel {
    /// Paketname, etwa `linux-cachyos` (im JSON `name`)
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
    /// das Treiberprofil von CachyOS (chwd), das zu ihr passt
    pub profile: String,
    /// Ist dieses Profil eingerichtet?
    pub profile_installed: bool,
    /// die wichtigsten Pakete des Profils und ob sie installiert sind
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

/// Ein eingerichtetes Treiberprofil von chwd.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    /// Name des Profils
    pub name: String,
    /// Beschreibung (englisch, wie chwd sie mitbringt)
    pub description: String,
}

/// Grafik und Treiber.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Drivers {
    /// Fassung von chwd, leer wenn nicht installiert
    pub chwd: String,
    /// eingerichtete Treiberprofile
    pub profiles: Vec<Profile>,
    /// Grafikkarten
    pub gpus: Vec<Gpu>,
    /// Netzwerk-, Grafik-, WLAN- und Audiogeräte ohne Treiber
    pub unbound: Vec<Device>,
    /// Kernel, zu denen das NVIDIA-Modul fehlt
    pub nvidia_missing: Vec<String>,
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

/// Die Snapshots (snapper, Konfiguration `root`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshots {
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

/// Alles zusammen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// Kernel
    pub kernels: Kernels,
    /// Grafik und Treiber
    pub drivers: Drivers,
    /// Aufräumen
    pub cleanup: Cleanup,
    /// Aktualisierungen
    pub updates: Updates,
    /// Was sich nicht lesen ließ
    pub notes: Vec<String>,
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
pub fn read(runner: &mut dyn Runner, places: &Places) -> State {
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
    let kernels = read_kernels(places, &installed);
    let drivers = read_drivers(places, &installed, &kernels);
    let orphans = read_orphans(runner, &mut notes);
    let cleanup = Cleanup {
        orphans_bytes: orphans.iter().map(|o| o.size).sum(),
        orphans,
        cache: read_cache(places, &installed),
        snapshots: read_snapshots(runner),
    };
    let updates = read_updates(&places.at("/var/log/pacman.log"));
    State { kernels, drivers, cleanup, updates, notes }
}

/// `pacman -Q`: Paketname → Fassung.
fn parse_installed(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|l| l.split_once(' '))
        .filter(|(name, _)| valid_package(name))
        .map(|(name, version)| (name.to_string(), version.trim().to_string()))
        .collect()
}

fn first_line(text: &str) -> String {
    text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("ohne Meldung").chars().take(200).collect()
}

fn read_trimmed(path: &Path) -> String {
    std::fs::read_to_string(path).map(|s| s.trim().to_string()).unwrap_or_default()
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
            list.push(Kernel { lts: is_lts(&package), running: release == running, package, version, release });
        }
    }
    list.sort_by(|a, b| b.running.cmp(&a.running).then_with(|| a.package.cmp(&b.package)).then_with(|| a.release.cmp(&b.release)));
    // Ohne installierte Kernel (etwa in einem Container) lässt sich nichts über einen Neustart sagen.
    let reboot = !running.is_empty() && !list.is_empty() && !list.iter().any(|k| k.running);
    let lts = list.iter().any(|k| k.lts);
    Kernels { running, installed: list, reboot, lts }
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

/// Das Treiberprofil von chwd, das zu einer Grafikkarte passt, und seine wichtigsten Pakete.
fn gpu_profile(vendor: u16, driver: &str, installed: &BTreeMap<String, String>) -> (&'static str, &'static [&'static str]) {
    match vendor {
        0x1002 => ("amd", &["mesa", "vulkan-radeon"]),
        0x8086 => ("intel", &["mesa", "vulkan-intel"]),
        0x10de if driver == "nvidia" || (driver != "nouveau" && installed.contains_key("nvidia-utils")) => ("nvidia", &["nvidia-utils"]),
        0x10de => ("nouveau", &["mesa"]),
        0x80ee => ("virtualbox", &["virtualbox-guest-utils"]),
        0x15ad => ("vmware", &["open-vm-tools"]),
        0x1af4 | 0x1b36 | 0x1013 | 0x1234 => ("qemu", &["vulkan-virtio", "spice-vdagent", "qemu-guest-agent"]),
        _ => ("fallback", &["mesa", "vulkan-swrast"]),
    }
}

/// Eingerichtete Profile: `/var/lib/chwd/local/{pci,usb}/<ordner>/profiles.toml`.
fn read_chwd_profiles(places: &Places) -> Vec<Profile> {
    let mut out = Vec::new();
    for bus in ["pci", "usb"] {
        let Ok(dir) = std::fs::read_dir(places.at(&format!("/var/lib/chwd/local/{bus}"))) else { continue };
        let mut files: Vec<PathBuf> = dir.flatten().map(|e| e.path().join("profiles.toml")).filter(|p| p.is_file()).collect();
        files.sort();
        for file in files {
            out.extend(parse_profiles(&std::fs::read_to_string(&file).unwrap_or_default()));
        }
    }
    out
}

/// Abschnitte (`[name]`) und ihre Beschreibung (`desc = …`) aus einer Profildatei von chwd.
/// Mehrzeilige Zeichenketten (`"""…"""`, darin Shell-Code) werden übersprungen.
fn parse_profiles(text: &str) -> Vec<Profile> {
    let mut out: Vec<Profile> = Vec::new();
    let mut in_block = false;
    for line in text.lines() {
        let quotes = line.matches("\"\"\"").count() + line.matches("'''").count();
        if in_block {
            in_block = quotes % 2 == 0;
            continue;
        }
        let t = line.trim();
        if t.starts_with('[') && !t.starts_with("[[") && t.ends_with(']') {
            let name = t[1..t.len() - 1].trim().trim_matches(|c| c == '"' || c == '\'').to_string();
            out.push(Profile { name, description: String::new() });
        } else if let Some(value) = t.strip_prefix("desc").map(str::trim_start).and_then(|v| v.strip_prefix('=')) {
            if let Some(last) = out.last_mut() {
                last.description = value.trim().trim_matches(|c| c == '"' || c == '\'').to_string();
            }
        }
        if quotes % 2 == 1 {
            in_block = true;
        }
    }
    out.retain(|p| !p.name.is_empty());
    out
}

fn read_drivers(places: &Places, installed: &BTreeMap<String, String>, kernels: &Kernels) -> Drivers {
    let devices = read_pci(places);
    let gpu = |d: &PciDevice| d.class >> 16 == 0x03;
    let checked = |d: &PciDevice| matches!(d.class >> 16, 0x02 | 0x03 | 0x0d) || d.class >> 8 == 0x0403;
    let wanted: BTreeSet<(u16, u16)> = devices.iter().filter(|d| gpu(d) || (checked(d) && d.driver.is_empty())).map(|d| (d.vendor, d.device)).collect();
    let (vendors, names) = pci_names(&places.at("/usr/share/hwdata/pci.ids"), &wanted);
    let profiles = read_chwd_profiles(places);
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
            let (profile, packages) = gpu_profile(d.vendor, &d.driver, installed);
            let profile_installed = profiles.iter().any(|p| if profile == "nvidia" { p.name.starts_with("nvidia") } else { p.name == profile });
            gpus.push(Gpu {
                slot: d.slot.clone(),
                vendor,
                name,
                ids,
                driver: d.driver.clone(),
                primary: d.primary,
                profile: profile.to_string(),
                profile_installed,
                packages: packages
                    .iter()
                    .map(|p| Package { name: (*p).to_string(), version: installed.get(*p).cloned().unwrap_or_default() })
                    .collect(),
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
    // NVIDIA: Zu jedem Kernel gehört ein passendes Modul (bei CachyOS je Kernel ein Paket, sonst DKMS).
    let nvidia = gpus.iter().any(|g| g.profile == "nvidia");
    let dkms = installed.keys().any(|p| p.contains("nvidia") && p.ends_with("-dkms"));
    let nvidia_missing = if nvidia && !dkms {
        kernels
            .installed
            .iter()
            .filter(|k| !installed.contains_key(&format!("{}-nvidia-open", k.package)) && !installed.contains_key(&format!("{}-nvidia", k.package)))
            .map(|k| k.package.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    } else {
        Vec::new()
    };
    Drivers { chwd: installed.get("chwd").cloned().unwrap_or_default(), profiles, gpus, unbound, nvidia_missing }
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

fn read_snapshots(runner: &mut dyn Runner) -> Snapshots {
    let call: Vec<String> = ["--jsonout", "-c", "root", "list"].iter().map(|s| (*s).to_string()).collect();
    let out = match runner.run("snapper", &call) {
        Ok(out) => out,
        Err(_) => return Snapshots { state: "missing".into(), ..Snapshots::default() },
    };
    if out.code != 0 {
        // snapper meldet in der Sprache des Systems: „No permissions.“ / „Keine Berechtigungen.“
        let lower = out.text.to_lowercase();
        let state = if lower.contains("permission") || lower.contains("berechtigung") { "denied" } else { "error" };
        return Snapshots { state: state.into(), note: first_line(&out.text), ..Snapshots::default() };
    }
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&out.text) else {
        return Snapshots { state: "error".into(), note: "Die Ausgabe von snapper ließ sich nicht lesen.".into(), ..Snapshots::default() };
    };
    // Nummer 0 ist der laufende Stand, kein Snapshot.
    let mut list: Vec<(u64, String)> = json
        .get("root")
        .and_then(serde_json::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|s| Some((s.get("number")?.as_u64()?, s.get("date").and_then(serde_json::Value::as_str).unwrap_or("").to_string())))
                .filter(|(n, _)| *n > 0)
                .collect()
        })
        .unwrap_or_default();
    list.sort_by_key(|(n, _)| *n);
    Snapshots {
        state: "ok".into(),
        count: list.len(),
        oldest: list.first().map(|(_, d)| format_snapper_date(d)).unwrap_or_default(),
        newest: list.last().map(|(_, d)| format_snapper_date(d)).unwrap_or_default(),
        note: String::new(),
    }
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

/// Ausstehende Aktualisierungen als JSON-Liste für die Oberfläche.
pub fn pending_json(list: &[Pending]) -> String {
    serde_json::to_string(list).unwrap_or_else(|_| "[]".to_string())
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

    /// Als Text (`desktop-studio --system`). `now`: Sekunden seit 1970.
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
            out.push(format!("  Profil (chwd): {} – {}", g.profile, if g.profile_installed { "eingerichtet" } else { "nicht eingerichtet" }));
        }
        if !d.nvidia_missing.is_empty() {
            out.push(format!("NVIDIA-Modul fehlt für: {}", d.nvidia_missing.join(", ")));
        }
        out.push(format!(
            "chwd:            {}",
            if d.chwd.is_empty() {
                "nicht installiert".to_string()
            } else if d.profiles.is_empty() {
                format!("{}, kein Profil eingerichtet", d.chwd)
            } else {
                format!("{}, Profile: {}", d.chwd, d.profiles.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", "))
            }
        ));
        for u in &d.unbound {
            out.push(format!("Ohne Treiber:    {} – {} ({}, {})", u.kind, u.name, u.ids, u.slot));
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
        assert_eq!(split_package_file("linux-cachyos-lts-6.12.60-1-x86_64.pkg.tar.zst"), Some(("linux-cachyos-lts".into(), "6.12.60-1".into())));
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
    fn chwd_profiles_skip_shell_code() {
        let text = "[nvidia-open-dkms]\ndesc = 'Open NVIDIA'\nconditional_packages = \"\"\"\n    [ -z \"$m\" ] && m=x\n    [kein-abschnitt]\n\"\"\"\n[\"nvidia-open-dkms.prime\"]\ndesc = \"Prime\"\n";
        let p = parse_profiles(text);
        assert_eq!(p.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), ["nvidia-open-dkms", "nvidia-open-dkms.prime"]);
        assert_eq!(p[0].description, "Open NVIDIA");
        assert_eq!(p[1].description, "Prime");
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
                   [2026-12-09T20:16:00+0100] [ALPM] upgraded linux-cachyos (6.18.0-1 -> 6.18.1-2)\n\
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
        write(&root, "proc/sys/kernel/osrelease", "6.18.1-2-cachyos\n");
        write(&root, "usr/lib/modules/6.18.1-2-cachyos/pkgbase", "linux-cachyos\n");
        write(&root, "usr/lib/modules/6.12.60-1-cachyos-lts/pkgbase", "linux-cachyos-lts\n");
        fs::create_dir_all(root.join("usr/lib/modules/6.17.9-1-cachyos/updates")).unwrap(); // Rest von DKMS
        pci(&root, "0000:03:00.0", "0x030000", "0x1002", "0x73bf", Some("amdgpu"), true);
        pci(&root, "0000:05:00.0", "0x028000", "0x8086", "0x2725", None, false);
        pci(&root, "0000:00:1f.3", "0x040300", "0x8086", "0x7a50", Some("snd_hda_intel"), false);
        pci(&root, "0000:00:00.0", "0x060000", "0x8086", "0x4660", None, false); // Brücke: nicht geprüft
        write(&root, "usr/share/hwdata/pci.ids", "# Kommentar\n1002  Advanced Micro Devices, Inc. [AMD/ATI]\n\t73bf  Navi 21 [Radeon RX 6800/6800 XT / 6900 XT]\n\t\t1002 0e3a  Untergerät\n8086  Intel Corporation\n\t2725  Wi-Fi 6E(802.11ax) AX210/AX1675* 2x2 [Typhoon Peak]\nC 00  Unclassified device\n");
        write(&root, "var/lib/chwd/local/pci/graphic_drivers/profiles.toml", "[amd]\ndesc = \"Mesa open source driver for AMD\"\npackages = 'mesa'\n");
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
            .answer("pacman -Q", 0, "linux-cachyos 6.18.1-2\nlinux-cachyos-lts 6.12.60-1\nmesa 25.10.0-1\nchwd 1.17.0-1\n")
            .answer("pacman -Qdtq", 0, "alt-lib\nnoch-eins\n")
            .answer("env LC_ALL=C pacman -Qi alt-lib noch-eins", 0, "Name            : alt-lib\nVersion         : 1.2-3\nDescription     : Eine alte Bibliothek\nInstalled Size  : 1.50 MiB\n\nName            : noch-eins\nVersion         : 0.1-1\nDescription     : Noch eins\nInstalled Size  : 512.00 KiB\n")
            .answer("snapper", 1, "No permissions.");
        // pacman -Q und pacman -Qdtq beginnen gleich: das längere zuerst prüfen
        runner.answers.sort_by_key(|(start, _)| std::cmp::Reverse(start.len()));
        let state = read(&mut runner, &Places::under(&root));

        let k = &state.kernels;
        assert_eq!(k.running, "6.18.1-2-cachyos");
        assert_eq!(k.installed.iter().map(|x| (x.package.as_str(), x.running, x.lts)).collect::<Vec<_>>(),
                   [("linux-cachyos", true, false), ("linux-cachyos-lts", false, true)]);
        assert_eq!(k.installed[1].version, "6.12.60-1");
        assert!(!k.reboot && k.lts);

        let d = &state.drivers;
        assert_eq!(d.chwd, "1.17.0-1");
        assert_eq!(d.profiles, [Profile { name: "amd".into(), description: "Mesa open source driver for AMD".into() }]);
        assert_eq!(d.gpus.len(), 1);
        let g = &d.gpus[0];
        assert_eq!((g.vendor.as_str(), g.name.as_str(), g.ids.as_str(), g.driver.as_str()), ("AMD", "Navi 21 [Radeon RX 6800/6800 XT / 6900 XT]", "1002:73bf", "amdgpu"));
        assert!(g.primary && g.profile_installed);
        assert_eq!(g.packages, [Package { name: "mesa".into(), version: "25.10.0-1".into() }, Package { name: "vulkan-radeon".into(), version: String::new() }]);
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
        assert!(text.contains("Kernel:          linux-cachyos 6.18.1-2 (läuft) · linux-cachyos-lts 6.12.60-1 (LTS)"), "{text}");
        assert!(text.contains("  Pakete:        mesa 25.10.0-1, vulkan-radeon fehlt"), "{text}");
        assert!(text.contains("Verwaist:        2 Pakete, 2,0 MiB (alt-lib, noch-eins)"), "{text}");
        assert!(text.contains("Letzte Aktualisierung: 09.12.2026, 20:15 Uhr (1 Pakete, vor 3 Tagen)"), "{text}");
        assert!(text.contains("Snapshots:       nur mit Verwalterrechten lesbar"), "{text}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reboot_nvidia_and_snapshots() {
        let root = tmp("neustart");
        write(&root, "proc/sys/kernel/osrelease", "6.18.0-1-cachyos\n");
        write(&root, "usr/lib/modules/6.18.1-2-cachyos/pkgbase", "linux-cachyos\n");
        write(&root, "usr/lib/modules/6.12.60-1-cachyos-lts/pkgbase", "linux-cachyos-lts\n");
        pci(&root, "0000:01:00.0", "0x030000", "0x10de", "0x2684", Some("nvidia"), true);
        write(&root, "etc/systemd/system/timers.target.wants/paccache.timer", "");
        let mut runner = Scripted::default()
            .answer("pacman -Qdtq", 1, "")
            .answer("pacman -Q", 0, "linux-cachyos 6.18.1-2\nlinux-cachyos-lts 6.12.60-1\nlinux-cachyos-nvidia-open 6.18.1-2\nnvidia-utils 580.1-1\n")
            .answer("snapper", 0, r#"{"root":[{"number":0,"date":"","description":"current"},{"number":12,"date":"2026-12-09 20:15:30","description":"pacman"},{"number":3,"date":"2026-12-01 09:00:00","description":"pacman"}]}"#);
        let state = read(&mut runner, &Places::under(&root));
        assert!(state.kernels.reboot, "der laufende Kernel ist nicht mehr installiert");
        assert!(state.kernels.installed.iter().all(|k| !k.running));
        let g = &state.drivers.gpus[0];
        assert_eq!((g.vendor.as_str(), g.name.as_str(), g.profile.as_str()), ("NVIDIA", "Gerät 2684", "nvidia"));
        assert!(!g.profile_installed);
        assert_eq!(state.drivers.nvidia_missing, ["linux-cachyos-lts"], "dem LTS-Kernel fehlt das Modul");
        assert!(state.cleanup.orphans.is_empty() && state.notes.is_empty(), "{:?}", state.notes);
        assert!(state.cleanup.cache.timer);
        let s = &state.cleanup.snapshots;
        assert_eq!((s.state.as_str(), s.count, s.oldest.as_str(), s.newest.as_str()), ("ok", 2, "01.12.2026, 09:00", "09.12.2026, 20:15"));
        assert!(!runner.calls.iter().any(|c| c[0] == "env"), "ohne verwaiste Pakete kein pacman -Qi");
        let text = state.text(0);
        assert!(text.contains("Neustart nötig:  ja"), "{text}");
        assert!(text.contains("NVIDIA-Modul fehlt für: linux-cachyos-lts"), "{text}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn snapper_denied_in_any_language() {
        for text in ["No permissions.", "Keine Berechtigungen."] {
            let mut runner = Scripted::default().answer("snapper", 1, text);
            assert_eq!(read_snapshots(&mut runner).state, "denied", "{text}");
        }
        let mut runner = Scripted::default().answer("snapper", 1, "Unknown config.");
        let s = read_snapshots(&mut runner);
        assert_eq!((s.state.as_str(), s.note.as_str()), ("error", "Unknown config."));
    }

    #[test]
    fn empty_container_and_missing_tools() {
        let root = tmp("leer");
        write(&root, "proc/sys/kernel/osrelease", "6.8.0-1017-azure\n");
        let mut runner = Scripted::default();
        let state = read(&mut runner, &Places::under(&root));
        assert!(!state.kernels.reboot, "ohne installierte Kernel kein Neustart-Hinweis");
        assert_eq!(state.cleanup.snapshots.state, "missing");
        assert_eq!(state.notes.len(), 2, "{:?}", state.notes);
        assert_eq!(check_updates(&mut runner), Err("Für die Suche fehlt das Programm „checkupdates“ (Paket pacman-contrib).".to_string()));
        let mut runner = Scripted::default().answer("checkupdates", 0, "mesa 25.3.1-1 -> 25.3.2-1\nlinux-cachyos 6.18.1-2 -> 6.18.2-1 [ignored]\nMüll\n");
        assert_eq!(check_updates(&mut runner).unwrap(), [
            Pending { name: "mesa".into(), from: "25.3.1-1".into(), to: "25.3.2-1".into() },
            Pending { name: "linux-cachyos".into(), from: "6.18.1-2".into(), to: "6.18.2-1".into() },
        ]);
        let mut runner = Scripted::default().answer("checkupdates", 2, "");
        assert_eq!(check_updates(&mut runner), Ok(Vec::new()));
        let mut runner = Scripted::default().answer("checkupdates", 1, "==> ERROR: Cannot fetch updates");
        assert_eq!(check_updates(&mut runner), Err("Die Suche nach Aktualisierungen ist fehlgeschlagen: ==> ERROR: Cannot fetch updates".to_string()));
        let _ = fs::remove_dir_all(&root);
    }
}
