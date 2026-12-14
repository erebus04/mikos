//! Hardware (seit 0.18, Zweig arch): was ein MikOS-Rechner für seine Geräte zusätzlich braucht.
//!
//! Die Treiber selbst stecken im Kernel. Was darüber hinaus nötig ist – Firmware, Pakete für die
//! Programme, eingeschaltete Dienste –, steht als feste Regeln in `helper/hardware-regeln`
//! (installiert neben dem Werkzeug unter /usr/lib/mikos-cockpit). Hier wird gelesen, welche
//! Regeln auf diesen Rechner zutreffen und was davon fehlt; eingerichtet wird über das Werkzeug
//! (`system-aendern hardware-einrichten`), das dieselbe Datei liest. Unter CachyOS hat das chwd
//! erledigt.
//!
//! Gelesen wird nur: `/sys/bus/pci/devices`, `/sys/bus/usb/devices`, `/sys/module`,
//! `/sys/class/{net,bluetooth,dmi}`, `/proc/cpuinfo`, `systemctl show` für die Dienste der Regeln und
//! – wenn der Benutzer es lesen darf – das Kernel-Protokoll dieses Starts (`journalctl -k -b`) nach
//! Firmware, die sich nicht laden ließ.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;

use crate::run::Runner;
use crate::system::{read_trimmed, Package, Places};

/// Name der Regeldatei neben dem Werkzeug.
pub const RULES_FILE: &str = "hardware-regeln";

// --- Regeln ----------------------------------------------------------------------------------

/// Eine Bedingung einer Regel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cond {
    /// trifft immer zu
    Always,
    /// ein PCI-Gerät: Hersteller (leer: jeder), Anfang der Klasse (Hexziffern), Gerätenummern von–bis
    Pci { vendors: Vec<u16>, class: String, from: u16, to: u16 },
    /// eines dieser PCI-Geräte (Hersteller, Gerät)
    PciId(Vec<(u16, u16)>),
    /// ein PCI-Gerät mit diesem Treiber („name*“: Anfang)
    PciDriver(Vec<String>),
    /// eines dieser USB-Geräte (Hersteller, Produkt)
    UsbId(Vec<(u16, u16)>),
    /// geladenes Kernel-Modul
    Module(String),
    /// Prozessor-Hersteller laut /proc/cpuinfo (`GenuineIntel`, `AuthenticAMD`)
    Cpu(String),
    /// tragbares Gehäuse
    Notebook,
    /// ein Bluetooth-Adapter
    Bluetooth,
}

/// Eine Regel aus der Regeldatei.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rule {
    pub id: String,
    pub area: String,
    pub name: String,
    pub conds: Vec<Cond>,
    /// je Eintrag die Möglichkeiten („a|b“); installiert wird die erste
    pub packages: Vec<Vec<String>>,
    pub services: Vec<String>,
    pub headers: bool,
    pub action: String,
    pub hint: String,
}

/// Die festen Aktionen, die das Werkzeug kennt.
pub const ACTIONS: [&str; 3] = ["nvidia-kms", "broadcom-wl", "fprint-sudo"];

fn hex16(s: &str) -> Result<u16, String> {
    u16::from_str_radix(s.trim(), 16).map_err(|_| format!("keine Hexzahl: {s}"))
}

/// `hersteller:produkt,produkt,…`-Gruppen (USB) bzw. `hersteller:gerät,…` (PCI).
fn id_pairs(words: &[&str]) -> Result<Vec<(u16, u16)>, String> {
    let mut out = Vec::new();
    // Eine Gruppe ohne Hersteller (Fortsetzung über mehrere Zeilen) gehört zum vorigen.
    let mut vendor = None;
    for group in words.join(" ").split_whitespace() {
        for item in group.split(',').filter(|s| !s.is_empty()) {
            if let Some((v, d)) = item.split_once(':') {
                vendor = Some(hex16(v)?);
                out.push((hex16(v)?, hex16(d)?));
            } else {
                let v = vendor.ok_or_else(|| format!("Gerätenummer ohne Hersteller: {item}"))?;
                out.push((v, hex16(item)?));
            }
        }
    }
    Ok(out)
}

fn parse_cond(words: &[&str]) -> Result<Cond, String> {
    let (kind, rest) = words.split_first().ok_or("leere Bedingung")?;
    let one = |rest: &[&str]| -> Result<String, String> {
        match rest {
            [w] => Ok((*w).to_string()),
            _ => Err(format!("{kind}: genau ein Wert erwartet")),
        }
    };
    Ok(match *kind {
        "immer" if rest.is_empty() => Cond::Always,
        "notebook" if rest.is_empty() => Cond::Notebook,
        "bluetooth" if rest.is_empty() => Cond::Bluetooth,
        "modul" => Cond::Module(one(rest)?),
        "cpu" => Cond::Cpu(one(rest)?),
        "pci-id" => Cond::PciId(id_pairs(rest)?),
        "usb-id" => Cond::UsbId(id_pairs(rest)?),
        "pci-treiber" => Cond::PciDriver(one(rest)?.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect()),
        "pci" => {
            let (vendors, class, extra) = match rest {
                [v, c, extra @ ..] => (*v, *c, extra),
                _ => return Err("pci: Hersteller und Klasse erwartet".into()),
            };
            let vendors = if vendors == "*" { Vec::new() } else { vendors.split(',').map(hex16).collect::<Result<_, _>>()? };
            if class.is_empty() || class.len() > 4 || !class.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(format!("pci: Klasse {class}"));
            }
            let (mut from, mut to) = (0, u16::MAX);
            let mut it = extra.iter();
            while let Some(word) = it.next() {
                let value = hex16(it.next().ok_or("pci: Wert nach ab/bis fehlt")?)?;
                match *word {
                    "ab" => from = value,
                    "bis" => to = value,
                    other => return Err(format!("pci: unbekannt {other}")),
                }
            }
            Cond::Pci { vendors, class: class.to_ascii_lowercase(), from, to }
        }
        other => return Err(format!("unbekannte Bedingung {other}")),
    })
}

use crate::packages::valid_package as valid_name;

fn valid_service(name: &str) -> bool {
    name.ends_with(".service") && name.chars().all(|c| c.is_ascii_alphanumeric() || "@._-".contains(c))
}

/// Liest die Regeldatei. Fehler nennen die Zeile.
pub fn parse_rules(text: &str) -> Result<Vec<Rule>, String> {
    // Fortsetzungszeilen zusammenfügen, Kommentare weglassen
    let mut lines: Vec<(usize, String)> = Vec::new();
    let mut pending: Option<(usize, String)> = None;
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        let (joined_from, mut joined) = pending.take().unwrap_or((n + 1, String::new()));
        if joined.is_empty() && (line.is_empty() || line.starts_with('#')) {
            continue;
        }
        if !joined.is_empty() {
            joined.push(' ');
        }
        if let Some(head) = line.strip_suffix('\\') {
            joined.push_str(head.trim_end());
            pending = Some((joined_from, joined));
        } else {
            joined.push_str(line);
            lines.push((joined_from, joined));
        }
    }
    if let Some((n, _)) = pending {
        return Err(format!("Zeile {n}: endet mit \\, aber es folgt nichts"));
    }
    let mut rules: Vec<Rule> = Vec::new();
    for (n, line) in lines {
        let words: Vec<&str> = line.split_whitespace().collect();
        let (key, rest) = words.split_first().expect("Zeile nicht leer");
        let err = |e: String| format!("Zeile {n}: {e}");
        if *key == "regel" {
            let id = match rest {
                [id] if valid_name(id) => (*id).to_string(),
                _ => return Err(err("regel <kennung>".into())),
            };
            if rules.iter().any(|r| r.id == id) {
                return Err(err(format!("Regel {id} doppelt")));
            }
            rules.push(Rule { id, ..Rule::default() });
            continue;
        }
        let rule = rules.last_mut().ok_or_else(|| err(format!("{key} vor der ersten Regel")))?;
        match *key {
            "bereich" => rule.area = rest.join(" "),
            "name" => rule.name = rest.join(" "),
            "hinweis" => rule.hint = rest.join(" "),
            "wenn" => rule.conds.push(parse_cond(rest).map_err(err)?),
            "pakete" => {
                for word in rest {
                    let alts: Vec<String> = word.split('|').map(str::to_string).collect();
                    if !alts.iter().all(|a| valid_name(a)) {
                        return Err(err(format!("Paketname {word}")));
                    }
                    rule.packages.push(alts);
                }
            }
            "dienste" => {
                for word in rest {
                    if !word.split('|').all(valid_service) {
                        return Err(err(format!("Dienst {word}")));
                    }
                    rule.services.push((*word).to_string());
                }
            }
            "kopfdateien" => rule.headers = matches!(rest, ["ja"]),
            "aktion" => match rest {
                [a] if ACTIONS.contains(a) => rule.action = (*a).to_string(),
                _ => return Err(err(format!("unbekannte Aktion {}", rest.join(" ")))),
            },
            other => return Err(err(format!("unbekannt: {other}"))),
        }
    }
    for r in &rules {
        if r.area.is_empty() || r.name.is_empty() || r.conds.is_empty() {
            return Err(format!("Regel {}: bereich, name und wenn fehlen", r.id));
        }
    }
    Ok(rules)
}

// --- Rechner ---------------------------------------------------------------------------------

/// Ein PCI-Gerät, so weit die Regeln es brauchen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PciDev {
    pub class: u32,
    pub vendor: u16,
    pub device: u16,
    pub driver: String,
}

/// Was die Regeln über den Rechner wissen müssen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Machine {
    pub pci: Vec<PciDev>,
    pub usb: BTreeSet<(u16, u16)>,
    pub modules: BTreeSet<String>,
    pub cpu: String,
    pub notebook: bool,
    pub bluetooth: bool,
}

fn hex_file(path: &Path) -> Option<u32> {
    u32::from_str_radix(read_trimmed(path).trim_start_matches("0x"), 16).ok()
}

fn link_name(path: &Path) -> String {
    std::fs::read_link(path).ok().and_then(|l| l.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_default()
}

/// Gehäusearten laut SMBIOS, die tragbar sind (wie bei chwd: Portable, Laptop, Notebook, Sub
/// Notebook, Convertible, Detachable).
const PORTABLE: [u32; 6] = [8, 9, 10, 14, 31, 32];

impl Machine {
    pub fn read(places: &Places, modules: &[&str]) -> Self {
        let mut m = Machine::default();
        if let Ok(dir) = std::fs::read_dir(places.at("/sys/bus/pci/devices")) {
            for entry in dir.flatten() {
                let p = entry.path();
                if let (Some(class), Some(vendor), Some(device)) = (hex_file(&p.join("class")), hex_file(&p.join("vendor")), hex_file(&p.join("device"))) {
                    if let (Ok(vendor), Ok(device)) = (u16::try_from(vendor), u16::try_from(device)) {
                        m.pci.push(PciDev { class, vendor, device, driver: link_name(&p.join("driver")) });
                    }
                }
            }
        }
        if let Ok(dir) = std::fs::read_dir(places.at("/sys/bus/usb/devices")) {
            for entry in dir.flatten() {
                let p = entry.path();
                if let (Some(v), Some(d)) = (hex_file(&p.join("idVendor")), hex_file(&p.join("idProduct"))) {
                    if let (Ok(v), Ok(d)) = (u16::try_from(v), u16::try_from(d)) {
                        m.usb.insert((v, d));
                    }
                }
                // Bluetooth-Schnittstelle (Klasse e0, Unterklasse 01, Protokoll 01), auch ohne geladenen Treiber
                if read_trimmed(&p.join("bInterfaceClass")) == "e0"
                    && read_trimmed(&p.join("bInterfaceSubClass")) == "01"
                    && read_trimmed(&p.join("bInterfaceProtocol")) == "01"
                {
                    m.bluetooth = true;
                }
            }
        }
        for name in modules {
            if places.at(&format!("/sys/module/{name}")).is_dir() {
                m.modules.insert((*name).to_string());
            }
        }
        m.cpu = std::fs::read_to_string(places.at("/proc/cpuinfo"))
            .unwrap_or_default()
            .lines()
            .find_map(|l| l.strip_prefix("vendor_id").and_then(|r| r.split_once(':')).map(|(_, v)| v.trim().to_string()))
            .unwrap_or_default();
        m.notebook = read_trimmed(&places.at("/sys/class/dmi/id/chassis_type")).parse::<u32>().is_ok_and(|t| PORTABLE.contains(&t));
        if std::fs::read_dir(places.at("/sys/class/bluetooth")).is_ok_and(|mut d| d.next().is_some()) {
            m.bluetooth = true;
        }
        m
    }
}

fn pci_matches(c: &Cond, d: &PciDev) -> bool {
    match c {
        Cond::Pci { vendors, class, from, to } => {
            (vendors.is_empty() || vendors.contains(&d.vendor))
                && format!("{:04x}", d.class >> 8).starts_with(class.as_str())
                && (*from..=*to).contains(&d.device)
        }
        Cond::PciId(ids) => ids.contains(&(d.vendor, d.device)),
        Cond::PciDriver(names) => {
            !d.driver.is_empty()
                && names.iter().any(|n| n.strip_suffix('*').map_or(d.driver == *n, |prefix| d.driver.starts_with(prefix)))
        }
        _ => false,
    }
}

impl Cond {
    fn holds(&self, m: &Machine) -> bool {
        match self {
            Cond::Always => true,
            Cond::Pci { .. } | Cond::PciId(_) | Cond::PciDriver(_) => m.pci.iter().any(|d| pci_matches(self, d)),
            Cond::UsbId(ids) => ids.iter().any(|id| m.usb.contains(id)),
            Cond::Module(name) => m.modules.contains(name),
            Cond::Cpu(vendor) => m.cpu == *vendor,
            Cond::Notebook => m.notebook,
            Cond::Bluetooth => m.bluetooth,
        }
    }
}

impl Rule {
    /// Trifft die Regel auf diesen Rechner zu?
    pub fn applies(&self, m: &Machine) -> bool {
        self.conds.iter().all(|c| c.holds(m))
    }

    /// Trifft eine PCI-Bedingung der Regel auf dieses Gerät zu (für die Anzeige je Grafikkarte)?
    pub fn matches_pci(&self, vendor: u16, device: u16, class: u32, driver: &str) -> bool {
        let d = PciDev { class, vendor, device, driver: driver.to_string() };
        self.conds.iter().any(|c| matches!(c, Cond::Pci { .. } | Cond::PciId(_)) && pci_matches(c, &d))
    }
}

// --- Ergebnis --------------------------------------------------------------------------------

/// Ein Dienst einer Regel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Service {
    pub name: String,
    /// `enabled`, `disabled`, … laut systemd; leer, wenn unbekannt
    pub state: String,
    pub active: bool,
}

/// Eine Regel, die auf diesen Rechner zutrifft, mit ihrem Stand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: String,
    pub area: String,
    pub name: String,
    pub hint: String,
    /// je Paket der Name (das installierte bzw. das erste von „a|b“) und die Fassung
    pub packages: Vec<Package>,
    pub services: Vec<Service>,
    /// fehlende Kopfdateien der installierten Kernel (bei DKMS-Modulen)
    pub headers: Vec<String>,
    /// feste Aktion, die noch aussteht (leer: keine oder schon erledigt)
    pub action: String,
    /// alles da und eingeschaltet
    pub ok: bool,
    /// was noch zu tun ist, in Worten (für die Anzeige; siehe [`Item::todo`])
    pub missing: Vec<String>,
}

/// Gilt ein Dienst als eingeschaltet? (Leer: systemd nicht erreichbar – zählt nicht als fehlend.)
pub fn service_ok(state: &str) -> bool {
    state.is_empty() || matches!(state, "enabled" | "enabled-runtime" | "static" | "indirect" | "alias")
}

impl Item {
    /// Was noch zu tun ist, in kurzen Teilen („a, b installieren“, „x einschalten“, Aktion).
    pub fn todo(&self) -> Vec<String> {
        let mut parts = Vec::new();
        let packages: Vec<&str> =
            self.packages.iter().filter(|p| p.version.is_empty()).map(|p| p.name.as_str()).chain(self.headers.iter().map(String::as_str)).collect();
        if !packages.is_empty() {
            parts.push(format!("{} installieren", packages.join(", ")));
        }
        let services: Vec<&str> = self.services.iter().filter(|s| !service_ok(&s.state)).map(|s| s.name.as_str()).collect();
        if !services.is_empty() {
            parts.push(format!("{} einschalten", services.join(", ")));
        }
        if !self.action.is_empty() {
            parts.push(action_text(&self.action).to_string());
        }
        parts
    }
}

/// Ein WLAN- oder Bluetooth-Gerät.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Radio {
    /// `wlan0`, `hci0`
    pub name: String,
    /// Treiber im Kernel
    pub driver: String,
}

/// Der Stand der Hardware.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    /// Die Regeldatei ließ sich lesen.
    pub rules: bool,
    /// zutreffende Regeln, in der Reihenfolge der Datei
    pub items: Vec<Item>,
    pub wifi: Vec<Radio>,
    pub bluetooth: Vec<Radio>,
    /// Firmware-Dateien, die der Kernel bei diesem Start nicht laden konnte
    pub firmware_missing: Vec<String>,
    /// Das Kernel-Protokoll ließ sich lesen.
    pub journal: bool,
}

impl Hardware {
    /// Die Kennungen der Regeln, bei denen etwas fehlt.
    pub fn missing(&self) -> Vec<String> {
        self.items.iter().filter(|i| !i.ok).map(|i| i.id.clone()).collect()
    }
}

/// Die Datei, die eine Aktion anlegt bzw. ändert.
pub fn action_file(action: &str) -> &'static str {
    match action {
        "nvidia-kms" => "/etc/mkinitcpio.conf.d/10-mikos-nvidia.conf",
        "broadcom-wl" => "/etc/modprobe.d/10-mikos-broadcom-wl.conf",
        "fprint-sudo" => "/etc/pam.d/sudo",
        _ => "",
    }
}

/// Ist die Aktion erledigt? Die Dateien von nvidia-kms und broadcom-wl gibt es dann; bei
/// fprint-sudo steht pam_fprintd in /etc/pam.d/sudo (von MikOS Cockpit oder von Hand eingetragen).
pub fn action_done(places: &Places, action: &str) -> bool {
    let path = places.at(action_file(action));
    match action {
        "fprint-sudo" => std::fs::read_to_string(path)
            .is_ok_and(|t| t.lines().any(|l| !l.trim_start().starts_with('#') && l.contains("pam_fprintd.so"))),
        _ => path.is_file(),
    }
}

/// Was die Aktion tut, in einem Satz.
pub fn action_text(action: &str) -> &'static str {
    match action {
        "nvidia-kms" => "Initramfs ohne den freien Treiber nouveau (/etc/mkinitcpio.conf.d/10-mikos-nvidia.conf)",
        "broadcom-wl" => "die freien Broadcom-Treiber sperren (/etc/modprobe.d/10-mikos-broadcom-wl.conf)",
        "fprint-sudo" => "sudo nimmt auch den Fingerabdruck an (pam_fprintd in /etc/pam.d/sudo)",
        _ => "",
    }
}

fn radios(places: &Places, class: &str, wanted: impl Fn(&Path) -> bool) -> Vec<Radio> {
    let mut out = Vec::new();
    if let Ok(dir) = std::fs::read_dir(places.at(class)) {
        for entry in dir.flatten() {
            let p = entry.path();
            if wanted(&p) {
                out.push(Radio { name: entry.file_name().to_string_lossy().into_owned(), driver: link_name(&p.join("device/driver")) });
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// Firmware, die sich nicht laden ließ: „Direct firmware load for X failed“, „failed to load X“.
pub fn parse_firmware_failures(log: &str) -> Vec<String> {
    let mut out = BTreeSet::new();
    for line in log.lines() {
        let file = if let Some(rest) = line.split("Direct firmware load for ").nth(1) {
            rest.split_whitespace().next()
        } else if line.contains("firmware") {
            line.split("failed to load ").nth(1).and_then(|r| r.split_whitespace().next())
        } else {
            None
        };
        if let Some(f) = file.map(|f| f.trim_end_matches([',', '.', ':', ')'])) {
            if !f.is_empty() && f.chars().all(|c| c.is_ascii_graphic()) {
                out.insert(f.to_string());
            }
        }
    }
    out.into_iter().take(12).collect()
}

/// Liest den Stand. `rules`: die Regeln aus der Regeldatei (None: keine Datei); `kernels`: die
/// Paketnamen der installierten Kernel (für Kopfdateien).
pub fn read(runner: &mut dyn Runner, places: &Places, rules: Option<&[Rule]>, installed: &BTreeMap<String, String>, kernels: &[String]) -> Hardware {
    let mut hw = Hardware { rules: rules.is_some(), ..Hardware::default() };
    let rules = rules.unwrap_or_default();
    let modules: Vec<&str> = rules
        .iter()
        .flat_map(|r| r.conds.iter())
        .filter_map(|c| if let Cond::Module(m) = c { Some(m.as_str()) } else { None })
        .collect();
    let machine = Machine::read(places, &modules);
    let applying: Vec<&Rule> = rules.iter().filter(|r| r.applies(&machine)).collect();

    // Dienste der zutreffenden Regeln auf einmal abfragen
    let services: BTreeSet<&str> = applying.iter().flat_map(|r| r.services.iter().flat_map(|s| s.split('|'))).collect();
    let mut units: BTreeMap<String, (String, bool)> = BTreeMap::new();
    if !services.is_empty() {
        let mut args = vec!["show".to_string(), "-p".into(), "Id".into(), "-p".into(), "UnitFileState".into(), "-p".into(), "ActiveState".into()];
        args.extend(services.iter().map(|s| (*s).to_string()));
        if let Ok(out) = runner.run("systemctl", &args) {
            if out.code == 0 {
                for block in out.text.split("\n\n") {
                    let get = |k: &str| block.lines().find_map(|l| l.strip_prefix(k).and_then(|r| r.strip_prefix('='))).unwrap_or("").trim().to_string();
                    let id = get("Id");
                    if !id.is_empty() {
                        units.insert(id, (get("UnitFileState"), get("ActiveState") == "active"));
                    }
                }
            }
        }
    }

    for rule in applying {
        let packages: Vec<Package> = rule
            .packages
            .iter()
            .map(|alts| {
                let have = alts.iter().find(|a| installed.contains_key(*a)).unwrap_or(&alts[0]);
                Package { name: have.clone(), version: installed.get(have).cloned().unwrap_or_default() }
            })
            .collect();
        let services: Vec<Service> = rule
            .services
            .iter()
            .map(|s| {
                // „a|b“: einer genügt – der eingeschaltete, sonst der vorhandene, sonst der erste
                let alts: Vec<&str> = s.split('|').collect();
                let state_of = |a: &str| units.get(a).map(|u| u.0.as_str()).unwrap_or("");
                let name = alts
                    .iter()
                    .find(|a| !state_of(a).is_empty() && service_ok(state_of(a)))
                    .or_else(|| alts.iter().find(|a| !state_of(a).is_empty()))
                    .unwrap_or(&alts[0]);
                let (state, active) = units.get(*name).cloned().unwrap_or_default();
                Service { name: (*name).to_string(), state, active }
            })
            .collect();
        let headers: Vec<String> = if rule.headers {
            kernels.iter().map(|k| format!("{k}-headers")).filter(|h| !installed.contains_key(h)).collect()
        } else {
            Vec::new()
        };
        let action = if !rule.action.is_empty() && !action_done(places, &rule.action) { rule.action.clone() } else { String::new() };
        // Ein Dienst zählt als fehlend nur, wenn systemd ihn als ausgeschaltet meldet (ohne systemd: unbekannt).
        let ok = packages.iter().all(|p| !p.version.is_empty())
            && services.iter().all(|s| service_ok(&s.state))
            && headers.is_empty()
            && action.is_empty();
        hw.items.push(Item {
            id: rule.id.clone(),
            area: rule.area.clone(),
            name: rule.name.clone(),
            hint: rule.hint.clone(),
            packages,
            services,
            headers,
            action,
            ok,
            missing: Vec::new(),
        });
        let last = hw.items.last_mut().expect("eben angefügt");
        last.missing = last.todo();
    }

    hw.wifi = radios(places, "/sys/class/net", |p| p.join("wireless").is_dir() || p.join("phy80211").exists());
    hw.bluetooth = radios(places, "/sys/class/bluetooth", |p| !p.file_name().is_some_and(|n| n.to_string_lossy().contains(':')));
    match runner.run("journalctl", &["-k", "-b", "-q", "-o", "cat", "--no-pager"].map(String::from)) {
        Ok(out) if out.code == 0 => {
            hw.journal = true;
            hw.firmware_missing = parse_firmware_failures(&out.text);
        }
        _ => {}
    }
    hw
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Output;
    use std::fs;
    use std::path::PathBuf;

    /// Antwortet je Befehlsanfang mit einer festen Ausgabe.
    #[derive(Default)]
    struct Scripted {
        answers: Vec<(String, Output)>,
    }
    impl Scripted {
        fn answer(mut self, start: &str, code: i32, text: &str) -> Self {
            self.answers.push((start.to_string(), Output { code, text: text.to_string() }));
            self
        }
    }
    impl Runner for Scripted {
        fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
            let line = std::iter::once(program.to_string()).chain(args.iter().cloned()).collect::<Vec<_>>().join(" ");
            self.answers.iter().find(|(s, _)| line.starts_with(s.as_str())).map(|(_, o)| o.clone()).ok_or_else(|| format!("{program} fehlt"))
        }
    }

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ds-hw-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }
    fn write(root: &Path, rel: &str, text: &str) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }
    fn pci(root: &Path, slot: &str, class: &str, vendor: &str, device: &str, driver: Option<&str>) {
        let d = format!("sys/bus/pci/devices/{slot}");
        write(root, &format!("{d}/class"), class);
        write(root, &format!("{d}/vendor"), vendor);
        write(root, &format!("{d}/device"), device);
        if let Some(drv) = driver {
            fs::create_dir_all(root.join(format!("sys/bus/pci/drivers/{drv}"))).unwrap();
            std::os::unix::fs::symlink(root.join(format!("sys/bus/pci/drivers/{drv}")), root.join(format!("{d}/driver"))).unwrap();
        }
    }
    fn rules() -> Vec<Rule> {
        parse_rules(include_str!("../../helper/hardware-regeln")).expect("Regeldatei")
    }

    #[test]
    fn regeldatei_ist_gueltig() {
        let r = rules();
        let ids: Vec<&str> = r.iter().map(|r| r.id.as_str()).collect();
        for id in ["firmware", "grafik-intel", "grafik-nvidia", "ton-sof", "bluetooth", "fingerabdruck", "mobilfunk", "vm-vmware"] {
            assert!(ids.contains(&id), "{id}");
        }
        let nvidia = r.iter().find(|r| r.id == "grafik-nvidia").unwrap();
        assert_eq!(nvidia.packages[0], ["nvidia-open-dkms", "nvidia-open"]);
        assert!(nvidia.headers && nvidia.action == "nvidia-kms");
        let fp = r.iter().find(|r| r.id == "fingerabdruck").unwrap();
        let Cond::UsbId(ids) = &fp.conds[0] else { panic!("usb-id") };
        assert!(ids.contains(&(0x06cb, 0x00f0)) && ids.contains(&(0x27c6, 0x6a94)) && ids.contains(&(0x04f3, 0x0c1f)));
        assert_eq!(ids.len(), 261, "so viele Geräte nennt die Liste von chwd");
        let bcm = r.iter().find(|r| r.id == "wlan-broadcom-wl").unwrap();
        assert!(matches!(&bcm.conds[0], Cond::PciId(v) if v.len() == 20 && v.contains(&(0x14e4, 0x4360))));
    }

    #[test]
    fn fehler_in_regeln() {
        assert!(parse_rules("pakete a\n").unwrap_err().contains("vor der ersten Regel"));
        assert!(parse_rules("regel a\n bereich B\n name N\n wenn quatsch\n").unwrap_err().contains("unbekannte Bedingung"));
        assert!(parse_rules("regel a\n bereich B\n name N\n wenn immer\n pakete -Syu\n").unwrap_err().contains("Paketname"));
        assert!(parse_rules("regel a\n bereich B\n name N\n wenn immer\n dienste x.timer\n").unwrap_err().contains("Dienst"));
        assert!(parse_rules("regel a\n bereich B\n name N\n wenn immer\n aktion rm-rf\n").unwrap_err().contains("Aktion"));
        assert!(parse_rules("regel a\n bereich B\n wenn immer\n").unwrap_err().contains("fehlen"));
        assert!(parse_rules("regel a\n bereich B\n name N\n wenn pci-id 14e4:4311, \\\n").unwrap_err().contains("endet mit"));
        let r = parse_rules("regel a\n bereich B\n name N\n wenn pci 10de,1002 03 ab 1e00 bis 2fff\n").unwrap();
        assert_eq!(r[0].conds[0], Cond::Pci { vendors: vec![0x10de, 0x1002], class: "03".into(), from: 0x1e00, to: 0x2fff });
    }

    #[test]
    fn hp_notebook_mit_intel() {
        // wie Mikes Notebook: Iris Xe, Wi-Fi 6 AX201, Audio mit SOF, Thunderbolt, Sensor-Hub, LTE-Modem,
        // Bluetooth am USB, Fingerabdruck-Leser von Synaptics
        let root = tmp("hp");
        pci(&root, "0000:00:02.0", "0x030000", "0x8086", "0x9a49", Some("i915"));
        pci(&root, "0000:00:14.3", "0x028000", "0x8086", "0xa0f0", Some("iwlwifi"));
        pci(&root, "0000:00:1f.3", "0x040100", "0x8086", "0xa0c8", Some("sof-audio-pci-intel-tgl"));
        pci(&root, "0000:00:0d.2", "0x0c0340", "0x8086", "0x9a1b", Some("thunderbolt"));
        pci(&root, "0000:00:12.0", "0x070000", "0x8086", "0xa0fc", Some("intel_ish_ipc"));
        pci(&root, "0000:55:00.0", "0x0d4000", "0x8086", "0x7360", Some("iosm"));
        write(&root, "sys/bus/usb/devices/3-10/idVendor", "8087\n");
        write(&root, "sys/bus/usb/devices/3-10/idProduct", "0026\n");
        write(&root, "sys/bus/usb/devices/3-10:1.0/bInterfaceClass", "e0\n");
        write(&root, "sys/bus/usb/devices/3-10:1.0/bInterfaceSubClass", "01\n");
        write(&root, "sys/bus/usb/devices/3-10:1.0/bInterfaceProtocol", "01\n");
        write(&root, "sys/bus/usb/devices/3-9/idVendor", "06cb\n");
        write(&root, "sys/bus/usb/devices/3-9/idProduct", "00f0\n");
        fs::create_dir_all(root.join("sys/module/snd_sof")).unwrap();
        write(&root, "proc/cpuinfo", "processor\t: 0\nvendor_id\t: GenuineIntel\n");
        write(&root, "sys/class/dmi/id/chassis_type", "10\n");
        fs::create_dir_all(root.join("sys/class/net/wlan0/wireless")).unwrap();
        fs::create_dir_all(root.join("sys/class/net/lo")).unwrap();
        std::os::unix::fs::symlink(root.join("sys/bus/pci/devices/0000:00:14.3"), root.join("sys/class/net/wlan0/device")).unwrap();
        fs::create_dir_all(root.join("sys/class/bluetooth/hci0")).unwrap();
        fs::create_dir_all(root.join("sys/class/bluetooth/hci0:1")).unwrap();

        let installed: BTreeMap<String, String> =
            ["linux-firmware 1", "mesa 1", "vulkan-intel 1", "intel-media-driver 1", "vpl-gpu-rt 1", "gst-plugin-va 1", "bluez 1", "bluez-utils 1", "bolt 1", "linux 1"]
                .iter()
                .map(|l| l.split_once(' ').map(|(a, b)| (a.to_string(), b.to_string())).unwrap())
                .collect();
        let rules = rules();
        let mut runner = Scripted::default()
            .answer("systemctl show", 0, "Id=ModemManager.service\nUnitFileState=disabled\nActiveState=inactive\n\nId=bluetooth.service\nUnitFileState=enabled\nActiveState=active\n")
            .answer("journalctl", 0, "iwlwifi 0000:00:14.3: Direct firmware load for iwlwifi-QuZ-a0-hr-b0-93.ucode failed with error -2\nsof-audio-pci-intel-tgl 0000:00:1f.3: SOF firmware and/or topology file not found.\nbluetooth hci0: firmware: failed to load intel/ibt-19-0-4.sfi (-2)\n");
        let hw = read(&mut runner, &Places::under(&root), Some(&rules), &installed, &["linux".to_string()]);
        assert!(hw.rules && hw.journal);
        let ids: Vec<(&str, bool)> = hw.items.iter().map(|i| (i.id.as_str(), i.ok)).collect();
        assert_eq!(ids, [
            ("firmware", true),
            ("microcode-intel", false),
            ("grafik-intel", true),
            ("ton-sof", false),
            ("bluetooth", true),
            ("wlan-funkregeln", false),
            ("mobilfunk", false),
            ("fingerabdruck", false),
            ("sensoren", false),
            ("thunderbolt", true),
            ("notebook-energie", false),
        ]);
        assert_eq!(hw.missing(), ["microcode-intel", "ton-sof", "wlan-funkregeln", "mobilfunk", "fingerabdruck", "sensoren", "notebook-energie"]);
        let fp = hw.items.iter().find(|i| i.id == "fingerabdruck").unwrap();
        assert_eq!(fp.missing, ["fprintd installieren", "sudo nimmt auch den Fingerabdruck an (pam_fprintd in /etc/pam.d/sudo)"]);
        // eingetragen (auch von Hand, mit anderen Zeilen davor): erledigt; nur als Kommentar: nicht
        write(&root, "etc/pam.d/sudo", "#%PAM-1.0\n#auth sufficient pam_fprintd.so\nauth include system-auth\n");
        assert!(!action_done(&Places::under(&root), "fprint-sudo"));
        write(&root, "etc/pam.d/sudo", "#%PAM-1.0\nauth\t\tsufficient\tpam_fprintd.so\nauth include system-auth\n");
        assert!(action_done(&Places::under(&root), "fprint-sudo"));
        let modem = hw.items.iter().find(|i| i.id == "mobilfunk").unwrap();
        assert_eq!(modem.services, [Service { name: "ModemManager.service".into(), state: "disabled".into(), active: false }]);
        assert_eq!(hw.wifi, [Radio { name: "wlan0".into(), driver: "iwlwifi".into() }]);
        assert_eq!(hw.bluetooth.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["hci0"]);
        assert_eq!(hw.firmware_missing, ["intel/ibt-19-0-4.sfi", "iwlwifi-QuZ-a0-hr-b0-93.ucode"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn nvidia_im_notebook_und_aeltere_karte() {
        let root = tmp("nvidia");
        pci(&root, "0000:00:02.0", "0x030000", "0x8086", "0x9a49", Some("i915"));
        pci(&root, "0000:01:00.0", "0x030200", "0x10de", "0x2520", Some("nouveau"));
        write(&root, "sys/class/dmi/id/chassis_type", "10\n");
        let installed: BTreeMap<String, String> =
            [("linux", "1"), ("linux-lts", "1"), ("linux-headers", "1"), ("nvidia-open", "1")].iter().map(|(a, b)| ((*a).to_string(), (*b).to_string())).collect();
        let mut runner = Scripted::default().answer("systemctl", 1, "System has not been booted with systemd").answer("journalctl", 1, "No journal files were opened due to insufficient permissions.");
        let kernels = ["linux".to_string(), "linux-lts".to_string()];
        let rules = rules();
        let hw = read(&mut runner, &Places::under(&root), Some(&rules), &installed, &kernels);
        assert!(!hw.journal && hw.firmware_missing.is_empty());
        let nv = hw.items.iter().find(|i| i.id == "grafik-nvidia").unwrap();
        assert_eq!(nv.packages[0], Package { name: "nvidia-open".into(), version: "1".into() }, "ein fertiges Modul genügt");
        assert_eq!(nv.headers, ["linux-lts-headers"]);
        assert_eq!(nv.action, "nvidia-kms");
        assert!(!nv.ok);
        let nb = hw.items.iter().find(|i| i.id == "grafik-nvidia-notebook").unwrap();
        assert_eq!(nb.services[0].state, "", "ohne systemd: unbekannt, zählt nicht als fehlend");
        assert!(!hw.items.iter().any(|i| i.id == "grafik-nouveau"));
        // die Datei der Aktion ist da: erledigt
        write(&root, "etc/mkinitcpio.conf.d/10-mikos-nvidia.conf", "HOOKS=(${HOOKS[@]/kms/})\n");
        let hw = read(&mut runner, &Places::under(&root), Some(&rules), &installed, &kernels);
        assert_eq!(hw.items.iter().find(|i| i.id == "grafik-nvidia").unwrap().action, "");
        // ältere Karte (Pascal): nouveau, nicht das offene Modul
        let r = rules;
        let old = Machine { pci: vec![PciDev { class: 0x030000, vendor: 0x10de, device: 0x1c82, driver: "nouveau".into() }], ..Machine::default() };
        let applying: Vec<&str> = r.iter().filter(|x| x.applies(&old)).map(|x| x.id.as_str()).collect();
        assert_eq!(applying, ["firmware", "grafik-nouveau"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn firmware_meldungen() {
        let log = "amdgpu 0000:03:00.0: firmware: failed to load amdgpu/psp_13_0_0_sos.bin (-2)\n\
                   amdgpu 0000:03:00.0: Direct firmware load for amdgpu/psp_13_0_0_sos.bin failed with error -2\n\
                   r8169 0000:05:00.0: firmware: direct-loading firmware rtl_nic/rtl8125b-2.fw\n";
        assert_eq!(parse_firmware_failures(log), ["amdgpu/psp_13_0_0_sos.bin"]);
        assert!(parse_firmware_failures("").is_empty());
    }
}
