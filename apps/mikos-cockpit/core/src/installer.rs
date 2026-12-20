//! Seite „Installieren“ (seit 0.38): die Oberfläche für den Installer des Live-Systems.
//!
//! Installiert wird weiterhin von `mikos-installieren` (`iso/overlay/…/usr/local/bin/mikos-installieren`). Dieses
//! Modul fragt ab, was das Skript sonst im Terminal fragt, prüft die Angaben nach denselben Regeln, schreibt sie in
//! eine Datei für `--antworten` und liest am Lauf mit, bei welchem Schritt er ist. Die Regeln des Skripts bleiben
//! maßgeblich – es prüft alles noch einmal.
//!
//! Seit 0.44 (20.12.2026) dazu: Prüfung, ob der Rechner bereit ist ([`readiness`], `--vorab`), drei Arten, die Platte
//! zu nutzen ([`MODES`]: ganz, freier Bereich, MikOS ersetzen und /home behalten), Tastatur und Zeitzone, ein
//! Wiederherstellungsschlüssel für die verschlüsselte Platte, eine zweite Platte, zusätzliche Programme und das
//! Aussehen nach der ersten Anmeldung; verständliche Fehler ([`Outcome`]).
//!
//! Wo es die Seite gibt: nur im Live-System des MikOS-ISO ([`available`]). Gestartet wird der Installer
//! mit `sudo -n` (der Benutzer des Live-Systems darf das ohne Passwort) und nur von seinem festen Pfad,
//! wenn die Datei root gehört und nur ihr Besitzer sie ändern darf.
//!
//! Die Antworten enthalten Passwörter: Die Datei liegt im Laufzeitordner des Benutzers
//! (`$XDG_RUNTIME_DIR`, Arbeitsspeicher, nur für ihn lesbar), wird mit den Rechten 0600 neu angelegt und
//! gelöscht, sobald der Installer sie gelesen hat – spätestens, wenn er endet. Ebenso der
//! Wiederherstellungsschlüssel: Der Installer legt ihn dort ab, die Seite liest ihn einmal und löscht die Datei.

use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::run::Runner;

/// Fester Pfad des Installers im Live-System.
pub const TOOL: &str = "/usr/local/bin/mikos-installieren";
/// Daran ist das Live-System des ISO zu erkennen (archiso hängt dort sein Medium ein).
pub const LIVE_MARK: &str = "/run/archiso";
/// Das Protokoll des Installers.
pub const LOG: &str = "/var/log/mikos-installieren.log";
/// Kleinste Platte, die der Installer ganz annimmt.
pub const MIN_BYTES: u64 = 30 * 1024 * 1024 * 1024;
/// Kleinster freier Bereich für „frei“ (2 GiB EFI-Partition und 30 GiB für MikOS).
pub const MIN_FREE_BYTES: u64 = 32 * 1024 * 1024 * 1024;

/// Die Schritte des Installers in ihrer Reihenfolge, wie er sie ausgibt (`==> …`). Ein Test vergleicht die
/// Liste mit dem Skript im Repo.
pub const STEPS: [&str; 14] = [
    "Voraussetzungen",
    "Platte",
    "Angaben",
    "Partitionen und Dateisysteme",
    "Grundsystem (pacstrap)",
    "Einstellungen",
    "Bootmanager (Limine)",
    "Kernel, Desktop und MikOS (pacstrap) – das dauert",
    "Benutzer",
    "Dienste",
    "Zusätzliche Programme",
    "MikOS einrichten (mikos-apply)",
    "Prüfen",
    "Fertig",
];
/// Ab diesem Schritt hat der Installer die Antworten gelesen.
pub const STEP_OF_NO_RETURN: usize = 3;
/// Mit dieser Zeile sagt der Installer, dass er die Platte jetzt verändert (vorher ist nichts geschehen).
pub const TOUCH_MARK: &str = "Ab hier wird die Platte verändert.";

/// Wohin auf der Platte: Kennung, Name.
pub const MODES: [(&str, &str); 3] = [
    ("ganz", "Die ganze Platte"),
    ("frei", "Den freien Bereich"),
    ("behalten", "MikOS neu installieren, Dateien behalten"),
];
/// Die Tastaturen: Kennung (wie im Installer), Name, XKB-Belegung, XKB-Variante.
pub const KEYBOARDS: [(&str, &str, &str, &str); 4] = [
    ("de-nodeadkeys", "Deutschland (ohne Tottasten)", "de", "nodeadkeys"),
    ("de", "Deutschland", "de", ""),
    ("at", "Österreich (ohne Tottasten)", "at", "nodeadkeys"),
    ("ch", "Schweiz (deutsch)", "ch", ""),
];
pub const DEFAULT_KEYBOARD: &str = "de-nodeadkeys";
pub const DEFAULT_TIMEZONE: &str = "Europe/Berlin";
/// Dateisysteme, die sich unverändert einbinden lassen (zweite Platte, „einbinden“).
pub const MOUNTABLE: [&str; 6] = ["ntfs", "ext4", "btrfs", "xfs", "exfat", "vfat"];
/// Programme aus der Empfehlungsliste, die MikOS ohnehin mitbringt (Installer, mikos-desktop, mikos-apply).
/// Ein Test prüft die Liste an diesen Dateien.
pub const INCLUDED: [&str; 8] = [
    "paket:okular", "paket:kate", "paket:filelight", "paket:partitionmanager", "paket:helium-browser-bin",
    "paket:freecad", "flatpak:org.onlyoffice.desktopeditors", "flatpak:com.orcaslicer.OrcaSlicer",
];

/// Gibt es die Seite? Nur im Live-System, und nur mit einem Installer, dem zu trauen ist.
pub fn available(root: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let at = |absolute: &str| root.join(absolute.trim_start_matches('/'));
    let tool = at(TOOL);
    // Im echten System muss der Installer root gehören; unter einer anderen Wurzel (Tests, Selbsttest) genügt,
    // dass nur der Besitzer ihn ändern darf.
    let owned = root != Path::new("/") || std::fs::metadata(&tool).is_ok_and(|m| m.uid() == 0);
    at(LIVE_MARK).is_dir() && owned && crate::run::trusted_tool(&tool)
}

/// Eine Partition (zum Einbinden einer zweiten Platte).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub path: String,
    pub bytes: u64,
    pub size: String,
    /// Dateisystem (`ntfs`, `ext4` …), leer, wenn keins
    pub fs: String,
    pub label: String,
    /// lässt sich unverändert einbinden
    pub mountable: bool,
}

/// Eine Platte zur Wahl.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disk {
    /// `/dev/nvme0n1`
    pub path: String,
    pub bytes: u64,
    /// „476,9 GiB“
    pub size: String,
    /// Modell, wie die Platte es nennt (kann leer sein)
    pub model: String,
    /// groß genug für „ganz“?
    pub fits: bool,
    /// Partitionstabelle: `gpt`, `dos` oder leer
    pub table: String,
    /// größter freier Bereich (nur GPT; 0, wenn unbekannt)
    pub free_bytes: u64,
    pub free_size: String,
    /// MikOS darauf: `btrfs`, `luks` (verschlüsselt) oder leer
    pub mikos: String,
    /// andere Systeme: `windows`, `linux`
    pub systems: Vec<String>,
    /// `ok`, `fehler` oder `unbekannt`
    pub smart: String,
    pub parts: Vec<Part>,
    /// was mit dieser Platte geht (Kennungen aus [`MODES`])
    pub modes: Vec<String>,
}

fn gib(bytes: u64) -> String {
    format!("{:.1} GiB", bytes as f64 / 1024.0 / 1024.0 / 1024.0).replace('.', ",")
}

fn plain_device(path: &str) -> bool {
    path.strip_prefix("/dev/").is_some_and(|name| !name.is_empty() && name.len() <= 32 && name.bytes().all(|b| b.is_ascii_alphanumeric()))
}

fn clean(text: &str, max: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_string()
}

/// Liest die Ausgabe von `mikos-installieren --platten`: je Platte eine Zeile (Gerät, Bytes, Modell, Tabelle, frei,
/// MikOS, Systeme, SMART – Tabulator; die Spalten ab der vierten gibt es seit dem 20.12.2026), dazu je Partition
/// eine Zeile `teil`.
pub fn parse_disks(text: &str) -> Vec<Disk> {
    let mut disks: Vec<Disk> = Vec::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.first() == Some(&"teil") {
            let (Some(disk), Some(path)) = (f.get(1), f.get(2)) else { continue };
            let Some(owner) = disks.iter_mut().find(|d| d.path == *disk) else { continue };
            if !plain_device(path) {
                continue;
            }
            let bytes = f.get(3).and_then(|b| b.trim().parse().ok()).unwrap_or(0);
            let fs = clean(f.get(4).unwrap_or(&""), 16);
            owner.parts.push(Part {
                path: (*path).to_string(),
                bytes,
                size: gib(bytes),
                mountable: MOUNTABLE.contains(&fs.as_str()),
                fs,
                label: clean(f.get(5).unwrap_or(&""), 40),
            });
            continue;
        }
        let Some(path) = f.first().map(|p| p.trim()) else { continue };
        let Some(bytes) = f.get(1).and_then(|b| b.trim().parse::<u64>().ok()) else { continue };
        if !plain_device(path) {
            continue;
        }
        let table = clean(f.get(3).unwrap_or(&""), 8);
        let free_bytes = f.get(4).and_then(|b| b.trim().parse().ok()).unwrap_or(0);
        let mikos = match f.get(5).map(|m| m.trim()) {
            Some(m @ ("btrfs" | "luks")) => m.to_string(),
            _ => String::new(),
        };
        let systems = f.get(6).map(|s| s.split(',').map(str::trim).filter(|s| matches!(*s, "windows" | "linux")).map(str::to_string).collect()).unwrap_or_default();
        let smart = match f.get(7).map(|s| s.trim()) {
            Some(s @ ("ok" | "fehler")) => s.to_string(),
            _ => "unbekannt".to_string(),
        };
        let fits = bytes >= MIN_BYTES;
        let mut modes = Vec::new();
        if fits {
            modes.push("ganz".to_string());
        }
        if table == "gpt" && free_bytes >= MIN_FREE_BYTES {
            modes.push("frei".to_string());
        }
        if !mikos.is_empty() {
            modes.push("behalten".to_string());
        }
        disks.push(Disk {
            path: path.to_string(), bytes, size: gib(bytes), model: clean(f.get(2).unwrap_or(&""), 60), fits, table,
            free_bytes, free_size: gib(free_bytes), mikos, systems, smart, parts: Vec::new(), modes,
        });
    }
    disks
}

/// Fragt den Installer, welche Platten zur Wahl stehen (ändert nichts). Erst mit `sudo -n` – nur root sieht den
/// freien Bereich und SMART –, sonst ohne.
pub fn disks(runner: &mut dyn Runner, tool: &Path) -> Result<Vec<Disk>, String> {
    let tool_s = tool.to_string_lossy().into_owned();
    if let Ok(out) = runner.run("sudo", &["-n".to_string(), tool_s.clone(), "--platten".to_string()]) {
        if out.code == 0 {
            return Ok(parse_disks(&out.text));
        }
    }
    let out = runner.run(&tool_s, &["--platten".to_string()]).map_err(|e| format!("Der Installer lässt sich nicht starten: {e}"))?;
    if out.code != 0 {
        return Err(format!("Der Installer nennt keine Platten ({}).", out.text.lines().last().unwrap_or("ohne Meldung")));
    }
    Ok(parse_disks(&out.text))
}

/// Ein Punkt der Prüfung, ob der Rechner bereit ist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Check {
    /// `ok`, `hinweis` oder `stopp`
    pub level: String,
    /// `uefi`, `secureboot`, `netz`, `strom`, `speicher`
    pub id: String,
    pub text: String,
}

/// Liest die Ausgabe von `mikos-installieren --vorab`.
pub fn parse_checks(text: &str) -> Vec<Check> {
    text.lines()
        .filter_map(|line| {
            let mut f = line.splitn(3, '\t');
            let level = f.next()?.trim();
            let id = f.next()?.trim();
            let text = clean(f.next()?, 400);
            (matches!(level, "ok" | "hinweis" | "stopp") && !id.is_empty() && id.len() <= 20 && !text.is_empty())
                .then(|| Check { level: level.to_string(), id: id.to_string(), text })
        })
        .collect()
}

/// Ist der Rechner bereit? (`mikos-installieren --vorab`, braucht kein root)
pub fn readiness(runner: &mut dyn Runner, tool: &Path) -> Result<Vec<Check>, String> {
    let out = runner.run(&tool.to_string_lossy(), &["--vorab".to_string()]).map_err(|e| format!("Der Installer lässt sich nicht starten: {e}"))?;
    if out.code != 0 {
        return Err(format!("Die Prüfung scheiterte ({}).", out.text.lines().last().unwrap_or("ohne Meldung")));
    }
    Ok(parse_checks(&out.text))
}

/// Die Zeitzonen (aus `zone1970.tab` der Zeitzonendaten), sortiert; die Vorgabe ist immer dabei.
pub fn timezones(root: &Path) -> Vec<String> {
    let base = root.join("usr/share/zoneinfo");
    let text = std::fs::read_to_string(base.join("zone1970.tab")).or_else(|_| std::fs::read_to_string(base.join("zone.tab"))).unwrap_or_default();
    let mut list: Vec<String> = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split('\t').nth(2))
        .map(str::trim)
        .filter(|z| timezone_ok(z))
        .map(str::to_string)
        .collect();
    if !list.iter().any(|z| z == DEFAULT_TIMEZONE) {
        list.push(DEFAULT_TIMEZONE.to_string());
    }
    list.sort();
    list.dedup();
    list
}

/// Form einer Zeitzone (wie im Installer): `Region/Ort` oder `Region/Teil/Ort`.
pub fn timezone_ok(zone: &str) -> bool {
    let parts: Vec<&str> = zone.split('/').collect();
    (2..=3).contains(&parts.len())
        && parts[0].bytes().all(|b| b.is_ascii_alphabetic() || b == b'_')
        && !parts[0].is_empty()
        && parts[1..].iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'+' | b'-')))
}

/// Eine Auswahl fürs Aussehen (Farbton, Wallpaper).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub id: String,
    pub name: String,
    /// Bild zur Vorschau (Pfad), leer, wenn es keins gibt
    pub preview: String,
}

/// Die dunklen Farbtöne von MikOS (Vorgaben: COLOR_SCHEME und DARK_COLOR_SCHEMES), mit ihrem Namen.
pub fn tones(root: &Path) -> Vec<Choice> {
    let defaults = crate::Defaults::load(&root.join("usr/share/mikos/defaults.conf"));
    let Some(d) = defaults else { return Vec::new() };
    let mut ids: Vec<String> = d.get("COLOR_SCHEME").map(str::to_string).into_iter().collect();
    ids.extend(d.get("DARK_COLOR_SCHEMES").unwrap_or("").split_whitespace().map(str::to_string));
    ids.into_iter()
        .filter(|id| id.starts_with("MikOS") && id.len() <= 40 && id.bytes().all(|b| b.is_ascii_alphanumeric()))
        .map(|id| {
            let file = root.join(format!("usr/share/color-schemes/{id}.colors"));
            let name = std::fs::read_to_string(&file)
                .ok()
                .and_then(|t| t.lines().find_map(|l| l.strip_prefix("Name=").map(str::trim).map(str::to_string)))
                .map(|n| n.strip_prefix("MikOS ").map(str::to_string).unwrap_or(n))
                .unwrap_or_else(|| id.trim_start_matches("MikOS").to_string());
            Choice { id, name, preview: String::new() }
        })
        .collect()
}

/// Die Wallpaper von MikOS (`/usr/share/wallpapers/MikOS*`), mit Namen und einem Bild zur Vorschau.
pub fn wallpapers(root: &Path) -> Vec<Choice> {
    let dir = root.join("usr/share/wallpapers");
    let mut list: Vec<Choice> = std::fs::read_dir(&dir)
        .map(|rd| rd.flatten().map(|e| e.path()).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|path| {
            let id = path.file_name()?.to_str()?.to_string();
            if !id.starts_with("MikOS") || id.len() > 48 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
                return None;
            }
            let meta = std::fs::read_to_string(path.join("metadata.json")).ok()?;
            let name = serde_json::from_str::<serde_json::Value>(&meta).ok()?.pointer("/KPlugin/Name")?.as_str()?.trim().to_string();
            let images = path.join("contents/images");
            let preview = std::fs::read_dir(&images)
                .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "png" || e == "jpg")).collect::<Vec<_>>())
                .unwrap_or_default()
                .into_iter()
                .min_by_key(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(u64::MAX))
                .map(|p| p.display().to_string())
                .unwrap_or_default();
            Some(Choice { name: name.strip_prefix("MikOS ").map(str::to_string).unwrap_or(name), id, preview })
        })
        .collect();
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}

/// Ein Programm zur Wahl.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Program {
    /// `paket:NAME` oder `flatpak:KENNUNG`
    pub item: String,
    pub name: String,
    pub summary: String,
    /// bringt MikOS ohnehin mit
    pub included: bool,
}

/// Programme einer Kategorie.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProgramGroup {
    pub category: String,
    pub items: Vec<Program>,
}

/// Namen für Einträge der Empfehlungsliste, die selbst keinen nennen (dort gilt der Name aus den App-Daten, die
/// es im Live-System nicht gibt). Ein Test prüft, dass jeder Eintrag einen Namen hat.
const NAMES: [(&str, &str); 47] = [
    ("flatpak:org.onlyoffice.desktopeditors", "OnlyOffice"), ("paket:okular", "Okular"), ("paket:firefox", "Firefox"),
    ("paket:thunderbird", "Thunderbird"), ("paket:signal-desktop", "Signal"), ("paket:telegram-desktop", "Telegram"),
    ("paket:discord", "Discord"), ("paket:element-desktop", "Element"), ("paket:qbittorrent", "qBittorrent"),
    ("paket:remmina", "Remmina"), ("paket:gimp", "GIMP"), ("paket:krita", "Krita"), ("paket:inkscape", "Inkscape"),
    ("paket:darktable", "darktable"), ("paket:digikam", "digiKam"), ("paket:vlc", "VLC"), ("paket:mpv", "mpv"),
    ("paket:kdenlive", "Kdenlive"), ("paket:obs-studio", "OBS Studio"), ("paket:audacity", "Audacity"),
    ("paket:handbrake", "HandBrake"), ("paket:elisa", "Elisa"), ("paket:freecad", "FreeCAD"),
    ("flatpak:com.orcaslicer.OrcaSlicer", "Orca Slicer"), ("paket:prusa-slicer", "PrusaSlicer"), ("paket:blender", "Blender"),
    ("paket:kicad", "KiCad"), ("paket:openscad", "OpenSCAD"), ("paket:steam", "Steam"), ("paket:lutris", "Lutris"),
    ("flatpak:com.heroicgameslauncher.hgl", "Heroic Games Launcher"), ("flatpak:com.usebottles.bottles", "Bottles"),
    ("paket:prismlauncher", "Prism Launcher"), ("paket:code", "Code – OSS"), ("paket:kate", "Kate"), ("paket:zed", "Zed"),
    ("paket:meld", "Meld"), ("paket:virt-manager", "Virtual Machine Manager"), ("flatpak:io.podman_desktop.PodmanDesktop", "Podman Desktop"),
    ("paket:btrfs-assistant", "Btrfs Assistant"), ("paket:partitionmanager", "KDE Partitionsverwaltung"), ("paket:gparted", "GParted"),
    ("paket:filelight", "Filelight"), ("paket:keepassxc", "KeePassXC"), ("paket:bitwarden", "Bitwarden"),
    ("paket:kdeconnect", "KDE Connect"), ("paket:yakuake", "Yakuake"),
];

/// Die Programme zur Wahl: die Empfehlungsliste der Seite Software, nach Kategorien.
pub fn programs() -> Vec<ProgramGroup> {
    let mut groups: Vec<ProgramGroup> = Vec::new();
    for line in crate::software::RECOMMENDED.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = line.split('|').map(str::trim).collect();
        let (Some(category), Some(item)) = (f.first(), f.get(1)) else { continue };
        let name = f.get(2).filter(|n| !n.is_empty()).map(|n| (*n).to_string())
            .or_else(|| NAMES.iter().find(|(i, _)| i == item).map(|(_, n)| (*n).to_string()))
            .unwrap_or_else(|| item.split_once(':').map_or(*item, |(_, p)| p).to_string());
        let program = Program { item: (*item).to_string(), name, summary: f.get(3).unwrap_or(&"").to_string(), included: INCLUDED.contains(item) };
        match groups.iter_mut().find(|g| g.category == *category) {
            Some(g) => g.items.push(program),
            None => groups.push(ProgramGroup { category: (*category).to_string(), items: vec![program] }),
        }
    }
    groups
}

fn program_ok(item: &str) -> bool {
    match item.split_once(':') {
        Some(("paket", p)) => (1..=64).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"@._+-".contains(&b)),
        Some(("flatpak", id)) => (3..=128).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)),
        _ => false,
    }
}

/// Was die Seite abfragt.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Answers {
    pub disk: String,
    /// `ganz` (leer heißt auch ganz), `frei`, `behalten`
    pub mode: String,
    pub hostname: String,
    pub user: String,
    pub full_name: String,
    pub password: String,
    pub password_again: String,
    /// Kennung aus [`KEYBOARDS`] (leer: Vorgabe)
    pub keyboard: String,
    /// leer: Vorgabe
    pub timezone: String,
    pub encrypt: bool,
    /// bei „behalten“: das bisherige Kennwort der verschlüsselten Platte
    pub disk_password: String,
    pub disk_password_again: String,
    /// Wiederherstellungsschlüssel anlegen (nur verschlüsselt)
    pub recovery: bool,
    /// beim Behalten: Einstellungen zurücksetzen
    pub reset_settings: bool,
    /// zweite Platte (leer: keine)
    pub second: String,
    /// `home`, `daten`, `einbinden`
    pub second_kind: String,
    pub second_part: String,
    pub programs: Vec<String>,
    /// `hell`, `dunkel` oder leer
    pub appearance: String,
    pub tone: String,
    pub icons: String,
    pub wallpaper: String,
    /// „Alles auf dieser Platte wird gelöscht“ (bzw. das Passende zur Art) ist angekreuzt
    pub confirmed: bool,
}

impl Answers {
    /// Die Art, die Platte zu nutzen (leer heißt `ganz`).
    pub fn mode(&self) -> &str {
        if self.mode.is_empty() { "ganz" } else { &self.mode }
    }
}

/// Ein Einwand gegen eine Angabe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Objection {
    /// Feld wie in [`Answers`] (camelCase): `disk`, `mode`, `hostname`, `user`, `fullName`, `password`, `keyboard`,
    /// `timezone`, `diskPassword`, `second`, `programs`, `look`, `confirmed`
    pub field: &'static str,
    pub text: String,
}

fn objection(field: &'static str, text: &str) -> Objection {
    Objection { field, text: text.to_string() }
}

/// Das Kennwort für die Platte wird beim Start getippt, bevor irgendetwas anderes läuft: mindestens 8 Zeichen, nur
/// druckbare ASCII-Zeichen (keine Umlaute, kein ß) – die Regel des Installers.
pub fn disk_password_ok(password: &str) -> bool {
    password.chars().count() >= 8 && password.bytes().all(|b| (0x20..=0x7e).contains(&b))
}

fn plain_word(text: &str, max: usize) -> bool {
    !text.is_empty() && text.len() <= max && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// Prüft die Angaben nach den Regeln des Installers. Leer: nichts einzuwenden.
pub fn check(answers: &Answers, disks: &[Disk]) -> Vec<Objection> {
    let mut list = Vec::new();
    let mode = answers.mode();
    let disk = disks.iter().find(|d| d.path == answers.disk);
    match disk {
        None if answers.disk.is_empty() => list.push(objection("disk", "Bitte eine Platte wählen.")),
        None => list.push(objection("disk", "Diese Platte steht nicht zur Wahl.")),
        Some(_) if !MODES.iter().any(|(m, _)| *m == mode) => list.push(objection("mode", "Unbekannte Art, die Platte zu nutzen.")),
        Some(d) if !d.modes.iter().any(|m| m == mode) => list.push(objection(
            if mode == "ganz" { "disk" } else { "mode" },
            match mode {
                "ganz" => "Die Platte ist zu klein – gebraucht werden mindestens 30 GiB.",
                "frei" => "Auf dieser Platte gibt es keinen freien Bereich von mindestens 32 GiB (oder sie hat keine GPT-Partitionstabelle).",
                _ => "Auf dieser Platte ist kein MikOS zu finden.",
            },
        )),
        Some(_) => {}
    }
    let host = answers.hostname.as_bytes();
    let host_ok = !host.is_empty() && host.len() <= 63 && host[0].is_ascii_alphanumeric() && host.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'-');
    if !host_ok {
        list.push(objection("hostname", "Der Name des Rechners darf nur Buchstaben (ohne Umlaute), Ziffern und - enthalten und muss mit einem Buchstaben oder einer Ziffer beginnen."));
    }
    let user = answers.user.as_bytes();
    let user_ok = !user.is_empty()
        && user.len() <= 32
        && (user[0].is_ascii_lowercase() || user[0] == b'_')
        && user.iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'))
        && answers.user != "root";
    if !user_ok {
        list.push(objection("user", "Der Benutzername: Kleinbuchstaben (ohne Umlaute), Ziffern, - und _, beginnend mit einem Buchstaben; nicht „root“."));
    }
    if answers.full_name.contains(':') || answers.full_name.chars().any(char::is_control) || answers.full_name.chars().count() > 80 {
        list.push(objection("fullName", "Der volle Name darf keinen Doppelpunkt enthalten und höchstens 80 Zeichen lang sein."));
    }
    if answers.password.is_empty() {
        list.push(objection("password", "Bitte ein Passwort eingeben."));
    } else if answers.password.chars().any(char::is_control) {
        list.push(objection("password", "Das Passwort enthält ein Zeichen, das sich nicht tippen lässt."));
    } else if answers.password != answers.password_again {
        list.push(objection("password", "Die beiden Passwörter sind verschieden."));
    }
    if !answers.keyboard.is_empty() && !KEYBOARDS.iter().any(|(k, ..)| *k == answers.keyboard) {
        list.push(objection("keyboard", "Unbekannte Tastatur."));
    }
    if !answers.timezone.is_empty() && !timezone_ok(&answers.timezone) {
        list.push(objection("timezone", "Unbekannte Zeitzone."));
    }
    if mode == "behalten" {
        // Verschlüsselt bleibt, was verschlüsselt war: dann das bisherige Kennwort
        if disk.is_some_and(|d| d.mikos == "luks") && answers.disk_password.is_empty() {
            list.push(objection("diskPassword", "Die Platte ist verschlüsselt: Bitte das bisherige Kennwort eingeben."));
        }
    } else if answers.encrypt {
        if !disk_password_ok(&answers.disk_password) {
            list.push(objection("diskPassword", "Das Kennwort für die Platte: mindestens 8 Zeichen; Buchstaben ohne Umlaute, Ziffern, Satzzeichen."));
        } else if answers.disk_password != answers.disk_password_again {
            list.push(objection("diskPassword", "Die beiden Kennwörter für die Platte sind verschieden."));
        }
    }
    if !answers.second.is_empty() {
        match disks.iter().find(|d| d.path == answers.second) {
            None => list.push(objection("second", "Die zweite Platte steht nicht zur Wahl.")),
            Some(_) if answers.second == answers.disk => list.push(objection("second", "Die zweite Platte muss eine andere sein als die für MikOS.")),
            Some(second) => match answers.second_kind.as_str() {
                "home" if mode == "behalten" => list.push(objection("second", "Beim Behalten bleibt /home, wo es ist – die zweite Platte geht dann nur als Datenplatte.")),
                "home" | "daten" => {}
                "einbinden" => {
                    if !second.parts.iter().any(|p| p.path == answers.second_part && p.mountable) {
                        list.push(objection("second", "Bitte eine Partition wählen, die sich einbinden lässt (NTFS, ext4, Btrfs, XFS, exFAT, FAT)."));
                    }
                }
                _ => list.push(objection("second", "Bitte wählen, wie die zweite Platte genutzt wird.")),
            },
        }
    }
    if answers.programs.iter().any(|p| !program_ok(p)) || answers.programs.len() > 60 {
        list.push(objection("programs", "Unter den Programmen ist eine ungültige Angabe."));
    }
    let look_ok = matches!(answers.appearance.as_str(), "" | "hell" | "dunkel")
        && (answers.tone.is_empty() || (answers.tone.starts_with("MikOS") && plain_word(&answers.tone, 40)))
        && (answers.icons.is_empty() || crate::appearance::ICON_STYLES.iter().any(|(id, ..)| *id == answers.icons))
        && (answers.wallpaper.is_empty() || (answers.wallpaper.starts_with("MikOS") && plain_word(&answers.wallpaper, 48)));
    if !look_ok {
        list.push(objection("look", "Unter den Angaben zum Aussehen ist eine ungültige."));
    }
    if !answers.confirmed {
        list.push(objection("confirmed", match mode {
            "frei" => "Bitte bestätigen, dass im freien Bereich installiert wird.",
            "behalten" => "Bitte bestätigen, dass das bisherige MikOS ersetzt wird.",
            _ => "Bitte bestätigen, dass die Platte gelöscht werden darf.",
        }));
    }
    list
}

/// Der Inhalt der Datei für `mikos-installieren --antworten`. Nur nach [`check`] ohne Einwand aufrufen.
/// `key_file`: wohin der Installer den Wiederherstellungsschlüssel legt.
pub fn answers_text(answers: &Answers, key_file: Option<&Path>) -> String {
    let full_name = if answers.full_name.trim().is_empty() { answers.user.as_str() } else { answers.full_name.trim() };
    let mode = answers.mode();
    let mut text = format!("ZIEL={}\nMODUS={mode}\nRECHNER={}\nBENUTZER={}\nNAME={}\nPASSWORT={}\n", answers.disk, answers.hostname, answers.user, full_name, answers.password);
    let keyboard = if answers.keyboard.is_empty() { DEFAULT_KEYBOARD } else { &answers.keyboard };
    let timezone = if answers.timezone.is_empty() { DEFAULT_TIMEZONE } else { &answers.timezone };
    text.push_str(&format!("TASTATUR={keyboard}\nZEITZONE={timezone}\n"));
    let encrypted = if mode == "behalten" { !answers.disk_password.is_empty() } else { answers.encrypt };
    if mode == "behalten" {
        if encrypted {
            text.push_str(&format!("PLATTENKENNWORT={}\n", answers.disk_password));
        }
        text.push_str(if answers.reset_settings { "EINSTELLUNGEN=zuruecksetzen\n" } else { "EINSTELLUNGEN=behalten\n" });
    } else if answers.encrypt {
        text.push_str(&format!("VERSCHLUESSELN=j\nPLATTENKENNWORT={}\n", answers.disk_password));
    } else {
        text.push_str("VERSCHLUESSELN=n\n");
    }
    if encrypted {
        text.push_str(if answers.recovery { "WIEDERHERSTELLUNG=j\n" } else { "WIEDERHERSTELLUNG=n\n" });
        if let (true, Some(path)) = (answers.recovery, key_file) {
            text.push_str(&format!("SCHLUESSELDATEI={}\n", path.display()));
        }
    }
    if !answers.second.is_empty() {
        text.push_str(&format!("ZWEITE={}\nZWEITE_ART={}\n", answers.second, answers.second_kind));
        if answers.second_kind == "einbinden" {
            text.push_str(&format!("ZWEITE_PARTITION={}\n", answers.second_part));
        }
    }
    if !answers.programs.is_empty() {
        text.push_str(&format!("PROGRAMME={}\n", answers.programs.join(" ")));
    }
    // Das Aussehen gilt nicht, wenn beim Behalten die bisherigen Einstellungen bleiben
    if mode != "behalten" || answers.reset_settings {
        for (key, value) in [("DARSTELLUNG", &answers.appearance), ("FARBTON", &answers.tone), ("ICONS", &answers.icons), ("WALLPAPER", &answers.wallpaper)] {
            if !value.is_empty() && !(key == "FARBTON" && answers.appearance == "hell") {
                text.push_str(&format!("{key}={value}\n"));
            }
        }
    }
    text.push_str("LOESCHEN=JA\n");
    text
}

/// Wohin der Installer den Wiederherstellungsschlüssel legen soll (im Laufzeitordner; die Datei gibt es noch nicht).
pub fn key_file_path(runtime_dir: &Path, now: u64) -> PathBuf {
    runtime_dir.join(format!("mikos-cockpit-schluessel-{}-{now}", std::process::id()))
}

/// Legt die Datei mit den Antworten an: im Laufzeitordner des Benutzers, neu, nur für ihn lesbar.
pub fn write_answers(runtime_dir: &Path, answers: &Answers, key_file: Option<&Path>, now: u64) -> Result<PathBuf, String> {
    let path = runtime_dir.join(format!("mikos-cockpit-installieren-{}-{now}.antworten", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .map_err(|e| format!("Die Angaben lassen sich nicht ablegen ({}): {e}", path.display()))?;
    file.write_all(answers_text(answers, key_file).as_bytes()).map_err(|e| format!("Die Angaben lassen sich nicht schreiben: {e}"))?;
    Ok(path)
}

/// Löscht die Datei mit den Antworten (fehlt sie schon, ist das recht).
pub fn remove_answers(path: &Path) {
    let _ = std::fs::remove_file(path);
}

/// Liest den Wiederherstellungsschlüssel, den der Installer abgelegt hat, und löscht die Datei. Nur ein Schlüssel in
/// der Form von systemd (acht Gruppen aus acht Zeichen) gilt.
pub fn take_key(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok();
    let _ = std::fs::remove_file(path);
    let key = text?.trim().to_string();
    let groups: Vec<&str> = key.split('-').collect();
    (groups.len() == 8 && groups.iter().all(|g| g.len() == 8 && g.bytes().all(|b| b"cbdefghijklnrtuv".contains(&b)))).then_some(key)
}

/// Der Schlüssel als QR-Code (SVG, schwarz auf weiß, mit Rand) – zum Abfotografieren.
pub fn qr_svg(text: &str) -> String {
    use qrcodegen::{QrCode, QrCodeEcc};
    let Ok(code) = QrCode::encode_text(text, QrCodeEcc::Medium) else { return String::new() };
    let border = 3;
    let size = code.size() + border * 2;
    let mut path = String::new();
    for y in 0..code.size() {
        for x in 0..code.size() {
            if code.get_module(x, y) {
                path.push_str(&format!("M{},{}h1v1h-1z", x + border, y + border));
            }
        }
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {size} {size}\" shape-rendering=\"crispEdges\">\
         <rect width=\"{size}\" height=\"{size}\" fill=\"#ffffff\"/><path d=\"{path}\" fill=\"#000000\"/></svg>"
    )
}

/// Welcher Schritt beginnt mit dieser Zeile der Ausgabe? (`==> Platte` → 1)
pub fn step_of(line: &str) -> Option<usize> {
    let name = crate::run::strip_ansi(line);
    let name = name.trim().strip_prefix("==> ")?;
    STEPS.iter().position(|s| *s == name)
}

/// Die Fehlermeldung des Installers in einer Zeile der Ausgabe (`FEHLER: …`).
pub fn error_of(line: &str) -> Option<String> {
    let text = crate::run::strip_ansi(line);
    text.trim().strip_prefix("FEHLER: ").map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Die Aufrufzeile: `sudo -n systemd-inhibit … <Installer> --antworten <Datei>`. systemd-inhibit hält den Rechner
/// während der Installation wach (kein Bildschirm-aus, keine Bereitschaft, auch nicht beim Zuklappen) – wie die
/// Begrüßung im Terminal es bisher tat.
pub fn command(tool: &Path, answers: &Path) -> (String, Vec<String>) {
    let args = ["-n", "systemd-inhibit", "--what=idle:sleep:handle-lid-switch", "--who=MikOS", "--why=Installation läuft"];
    let mut args: Vec<String> = args.iter().map(|a| (*a).to_string()).collect();
    args.extend([tool.to_string_lossy().into_owned(), "--antworten".to_string(), answers.to_string_lossy().into_owned()]);
    ("sudo".to_string(), args)
}

/// Wie ein Lauf ausging.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub ok: bool,
    /// der Satz zum Ergebnis (bei einem Fehler: der Grund und ob die Platte schon verändert war)
    pub text: String,
    /// hat der Installer die Platte schon verändert?
    pub touched: bool,
    /// der Schritt, bei dem er endete (Stelle in [`STEPS`])
    pub step: usize,
}

/// Startet den Installer und gibt jede Zeile seiner Ausgabe weiter. Die Datei mit den Antworten wird gelöscht,
/// sobald der Installer sie gelesen hat (er ist dann bei der Platte), und in jedem Fall am Ende.
pub fn run(runner: &mut dyn Runner, tool: &Path, answers_file: &Path, on_line: &mut dyn FnMut(&str)) -> Outcome {
    let (program, args) = command(tool, answers_file);
    let mut failure: Option<String> = None;
    let mut reached = 0usize;
    let mut touched = false;
    let result = runner.run_lines(&program, &args, &mut |line| {
        if let Some(step) = step_of(line) {
            reached = step;
            if step >= STEP_OF_NO_RETURN {
                remove_answers(answers_file);
            }
        }
        if line.contains(TOUCH_MARK) {
            touched = true;
            remove_answers(answers_file);
        }
        if let Some(text) = error_of(line) {
            failure = Some(text);
        }
        on_line(line);
    });
    remove_answers(answers_file);
    match result {
        Err(e) => Outcome { ok: false, text: format!("Der Installer ließ sich nicht starten: {e}"), touched: false, step: 0 },
        Ok(out) if out.code == 0 && reached == STEPS.len() - 1 => {
            Outcome { ok: true, text: "MikOS ist installiert. Das Medium entfernen und neu starten.".to_string(), touched: true, step: reached }
        }
        Ok(out) => {
            let why = failure.unwrap_or_else(|| format!("Der Installer endete mit Rückgabe {} beim Schritt „{}“.", out.code, STEPS[reached]));
            let state = if touched { " Die Platte ist bereits verändert." } else { " An der Platte wurde nichts geändert." };
            Outcome { ok: false, text: format!("{why}{state}"), touched, step: reached }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::{Output, RecordingRunner};
    use std::os::unix::fs::PermissionsExt as _;

    fn repo(path: &str) -> String {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").join(path)).unwrap_or_else(|_| panic!("{path} fehlt im Repo"))
    }

    fn good() -> Answers {
        Answers {
            disk: "/dev/nvme0n1".into(),
            hostname: "mikos".into(),
            user: "anna".into(),
            full_name: "Anna Beispiel".into(),
            password: "geheim=".into(),
            password_again: "geheim=".into(),
            confirmed: true,
            ..Answers::default()
        }
    }

    const PLATTEN: &str = "/dev/nvme0n1\t512110190592\tSamsung SSD 980\tgpt\t214748364800\tleer\twindows\tok\n\
        teil\t/dev/nvme0n1\t/dev/nvme0n1p1\t104857600\tvfat\t\n\
        teil\t/dev/nvme0n1\t/dev/nvme0n1p3\t297000000000\tntfs\tWindows\n\
        /dev/sda\t16000000000\tUSB Stick\n\
        /dev/sdb\t1000204886016\tWD Blue\tgpt\t0\tluks\t\tfehler\n\
        teil\t/dev/sdb\t/dev/sdb1\t2147483648\tvfat\tEFI\n\
        teil\t/dev/sdb\t/dev/sdb2\t998000000000\tcrypto_LUKS\tMikOS-LUKS\n\
        /dev/sdc\t2000398934016\tDaten\tgpt\t0\tleer\twindows\tunbekannt\n\
        teil\t/dev/sdc\t/dev/sdc1\t2000397000000\tntfs\tArchiv\n";

    fn disks4() -> Vec<Disk> {
        parse_disks(PLATTEN)
    }

    #[test]
    fn die_schritte_sind_die_des_installers_im_repo() {
        let script = repo("iso/overlay/airootfs/usr/local/bin/mikos-installieren");
        let in_script: Vec<&str> = script.lines().filter_map(|l| l.strip_prefix("step \"")).filter_map(|l| l.strip_suffix('"')).collect();
        assert_eq!(in_script, STEPS, "STEPS und die Schritte von mikos-installieren weichen ab");
        assert_eq!(STEPS[STEP_OF_NO_RETURN], "Partitionen und Dateisysteme");
        // der feste Pfad und die Schalter, auf die sich die Seite verlässt
        assert!(script.contains("--platten) ONLY_DISKS=1") && script.contains("--vorab) ONLY_CHECK=1") && script.contains("--antworten) ANSWERS="));
        assert!(script.contains(&format!("TOUCH_MARK=\"{TOUCH_MARK}\"")));
        for key in ["ZIEL", "MODUS", "RECHNER", "BENUTZER", "NAME", "PASSWORT", "TASTATUR", "ZEITZONE", "VERSCHLUESSELN", "PLATTENKENNWORT",
                    "WIEDERHERSTELLUNG", "SCHLUESSELDATEI", "EINSTELLUNGEN", "ZWEITE", "ZWEITE_ART", "ZWEITE_PARTITION", "PROGRAMME",
                    "DARSTELLUNG", "FARBTON", "ICONS", "WALLPAPER", "LOESCHEN"] {
            assert!(script.contains(&format!("A[{key}]")) || script.contains(&format!("ask {key} ")), "der Installer kennt {key} nicht");
        }
        for (id, ..) in KEYBOARDS {
            assert!(script.contains(&format!("[{id}]=\"")), "der Installer kennt die Tastatur {id} nicht");
        }
        assert!(script.contains("ICONS]} =~ ^(mikos|nordlicht|alpengluehen|kontur)$"));
        assert_eq!(crate::appearance::ICON_STYLES.map(|(id, ..)| id), ["mikos", "nordlicht", "alpengluehen", "kontur"]);
    }

    #[test]
    fn platten_lesen() {
        let disks = parse_disks("/dev/nvme0n1\t512110190592\tSamsung SSD 980\n/dev/sda\t16000000000\t\n/dev/../x\t1\tböse\nkaputt\n/dev/vda\tviel\tx\nteil\t/dev/sda\t/dev/../y\t1\text4\tx\n");
        assert_eq!(disks.len(), 2);
        assert_eq!((disks[0].path.as_str(), disks[0].size.as_str(), disks[0].model.as_str(), disks[0].fits), ("/dev/nvme0n1", "476,9 GiB", "Samsung SSD 980", true));
        assert_eq!(disks[0].modes, ["ganz"], "alte Ausgabe: nur ganz");
        assert_eq!((disks[1].path.as_str(), disks[1].model.as_str(), disks[1].fits, disks[1].parts.len()), ("/dev/sda", "", false, 0));
        let d = disks4();
        assert_eq!(d.len(), 4);
        assert_eq!((d[0].modes.clone(), d[0].systems.clone(), d[0].smart.as_str(), d[0].free_size.as_str()), (vec!["ganz".to_string(), "frei".to_string()], vec!["windows".to_string()], "ok", "200,0 GiB"));
        assert_eq!(d[0].parts.iter().map(|p| (p.path.as_str(), p.fs.as_str(), p.mountable)).collect::<Vec<_>>(), [("/dev/nvme0n1p1", "vfat", true), ("/dev/nvme0n1p3", "ntfs", true)]);
        assert_eq!((d[2].mikos.as_str(), d[2].modes.clone(), d[2].smart.as_str()), ("luks", vec!["ganz".to_string(), "behalten".to_string()], "fehler"));
        assert!(!d[2].parts[1].mountable, "ein verschlüsselter Behälter lässt sich nicht einfach einbinden");
        // erst mit sudo; scheitert das, ohne
        let mut runner = RecordingRunner::default();
        assert!(super::disks(&mut runner, Path::new("/x/mikos-installieren")).unwrap().is_empty());
        assert_eq!(runner.calls, [["sudo", "-n", "/x/mikos-installieren", "--platten"]]);
        let mut no_sudo = RecordingRunner { failing: vec![("sudo".into(), "kein sudo".into())], ..RecordingRunner::default() };
        assert!(super::disks(&mut no_sudo, Path::new("/x/mikos-installieren")).unwrap().is_empty());
        assert_eq!(no_sudo.calls[1], ["/x/mikos-installieren", "--platten"]);
        let mut failing = RecordingRunner { failing: vec![("sudo".into(), "x".into()), ("/x/mikos-installieren".into(), "lsblk: nicht gefunden".into())], ..RecordingRunner::default() };
        assert!(super::disks(&mut failing, Path::new("/x/mikos-installieren")).unwrap_err().contains("lsblk"));
    }

    #[test]
    fn bereit_pruefen() {
        let checks = parse_checks("ok\tuefi\tGestartet über UEFI.\nhinweis\tsecureboot\tSecure Boot ist eingeschaltet.\nstopp\tnetz\tKein Netz.\nkaputt\nwas\tx\ty\n");
        assert_eq!(checks.iter().map(|c| (c.level.as_str(), c.id.as_str())).collect::<Vec<_>>(), [("ok", "uefi"), ("hinweis", "secureboot"), ("stopp", "netz")]);
        let mut runner = RecordingRunner::default();
        assert!(readiness(&mut runner, Path::new("/x/mikos-installieren")).unwrap().is_empty());
        assert_eq!(runner.calls, [["/x/mikos-installieren", "--vorab"]]);
    }

    #[test]
    fn angaben_pruefen_wie_der_installer() {
        let disks = disks4();
        assert!(check(&good(), &disks).is_empty());
        let fields = |a: &Answers| check(a, &disks).into_iter().map(|o| o.field).collect::<Vec<_>>();
        assert_eq!(fields(&Answers::default()), ["disk", "hostname", "user", "password", "confirmed"]);
        assert_eq!(fields(&Answers { disk: "/dev/sda".into(), ..good() }), ["disk"], "zu klein");
        assert_eq!(fields(&Answers { disk: "/dev/sdz".into(), ..good() }), ["disk"], "steht nicht zur Wahl");
        for host in ["", "-vorn", "mit leer", "büro", &"a".repeat(64)] {
            assert_eq!(fields(&Answers { hostname: host.into(), ..good() }), ["hostname"], "{host}");
        }
        assert!(fields(&Answers { hostname: "PC-7".into(), ..good() }).is_empty());
        for user in ["", "Anna", "1anna", "root", "an na", "jörg", &"a".repeat(33)] {
            assert_eq!(fields(&Answers { user: user.into(), ..good() }), ["user"], "{user}");
        }
        assert!(fields(&Answers { user: "_a-1".into(), ..good() }).is_empty());
        assert_eq!(fields(&Answers { full_name: "A:B".into(), ..good() }), ["fullName"]);
        assert_eq!(fields(&Answers { password_again: "anders".into(), ..good() }), ["password"]);
        assert_eq!(fields(&Answers { password: "a\nb".into(), password_again: "a\nb".into(), ..good() }), ["password"]);
        // Verschlüsselung: Regel des Installers
        let crypt = |p: &str, again: &str| Answers { encrypt: true, disk_password: p.into(), disk_password_again: again.into(), ..good() };
        assert_eq!(fields(&crypt("kurz", "kurz")), ["diskPassword"]);
        assert_eq!(fields(&crypt("mit-ümlaut-lang", "mit-ümlaut-lang")), ["diskPassword"]);
        assert_eq!(fields(&crypt("lang genug 1!", "lang genug 2!")), ["diskPassword"]);
        assert!(fields(&crypt("lang genug 1!", "lang genug 1!")).is_empty());
        assert_eq!(fields(&Answers { confirmed: false, ..good() }), ["confirmed"]);
        // Tastatur und Zeitzone
        assert!(fields(&Answers { keyboard: "ch".into(), timezone: "America/Argentina/Buenos_Aires".into(), ..good() }).is_empty());
        assert_eq!(fields(&Answers { keyboard: "us".into(), timezone: "../etc/passwd".into(), ..good() }), ["keyboard", "timezone"]);
        // Arten: frei nur mit Platz auf GPT, behalten nur mit MikOS
        assert!(fields(&Answers { mode: "frei".into(), ..good() }).is_empty());
        assert_eq!(fields(&Answers { mode: "behalten".into(), ..good() }), ["mode"]);
        assert_eq!(fields(&Answers { disk: "/dev/sdb".into(), mode: "frei".into(), ..good() }), ["mode"]);
        assert_eq!(fields(&Answers { mode: "irgendwie".into(), ..good() }), ["mode"]);
        // behalten auf der verschlüsselten Platte: das bisherige Kennwort, ohne die Regeln für ein neues
        let keep = Answers { disk: "/dev/sdb".into(), mode: "behalten".into(), ..good() };
        assert_eq!(fields(&keep), ["diskPassword"]);
        assert!(fields(&Answers { disk_password: "ä".into(), ..keep.clone() }).is_empty());
        // zweite Platte
        let second = |disk: &str, kind: &str, part: &str| Answers { second: disk.into(), second_kind: kind.into(), second_part: part.into(), ..good() };
        assert!(fields(&second("/dev/sdc", "einbinden", "/dev/sdc1")).is_empty());
        assert!(fields(&second("/dev/sdc", "home", "")).is_empty());
        assert_eq!(fields(&second("/dev/nvme0n1", "daten", "")), ["second"]);
        assert_eq!(fields(&second("/dev/sdc", "einbinden", "/dev/sdb2")), ["second"]);
        assert_eq!(fields(&second("/dev/sdc", "", "")), ["second"]);
        assert_eq!(fields(&Answers { second: "/dev/sdc".into(), second_kind: "home".into(), ..keep.clone() }), ["diskPassword", "second"]);
        // Programme und Aussehen
        assert!(fields(&Answers { programs: vec!["paket:gimp".into(), "flatpak:com.usebottles.bottles".into()], ..good() }).is_empty());
        assert_eq!(fields(&Answers { programs: vec!["paket:gimp; rm -rf /".into()], ..good() }), ["programs"]);
        assert!(fields(&Answers { appearance: "hell".into(), icons: "kontur".into(), wallpaper: "MikOS-Nordlicht".into(), ..good() }).is_empty());
        assert_eq!(fields(&Answers { icons: "papirus".into(), ..good() }), ["look"]);
        assert_eq!(fields(&Answers { wallpaper: "../x".into(), ..good() }), ["look"]);
    }

    #[test]
    fn die_datei_fuer_den_installer() {
        assert_eq!(answers_text(&good(), None),
            "ZIEL=/dev/nvme0n1\nMODUS=ganz\nRECHNER=mikos\nBENUTZER=anna\nNAME=Anna Beispiel\nPASSWORT=geheim=\nTASTATUR=de-nodeadkeys\nZEITZONE=Europe/Berlin\nVERSCHLUESSELN=n\nLOESCHEN=JA\n");
        let key = Path::new("/run/user/1000/k");
        let crypt = Answers { encrypt: true, recovery: true, disk_password: "lang genug 1!".into(), disk_password_again: "lang genug 1!".into(), full_name: "  ".into(), ..good() };
        let text = answers_text(&crypt, Some(key));
        assert!(text.contains("NAME=anna\n") && text.contains("VERSCHLUESSELN=j\nPLATTENKENNWORT=lang genug 1!\nWIEDERHERSTELLUNG=j\nSCHLUESSELDATEI=/run/user/1000/k\n"), "{text}");
        // behalten: bisheriges Kennwort, Einstellungen; das Aussehen nur, wenn sie zurückgesetzt werden
        let keep = Answers { mode: "behalten".into(), disk_password: "alt".into(), icons: "nordlicht".into(), ..good() };
        let text = answers_text(&keep, Some(key));
        assert!(text.contains("MODUS=behalten\n") && text.contains("PLATTENKENNWORT=alt\nEINSTELLUNGEN=behalten\nWIEDERHERSTELLUNG=n\n") && !text.contains("ICONS"), "{text}");
        assert!(!text.contains("VERSCHLUESSELN") && !text.contains("SCHLUESSELDATEI"), "{text}");
        let text = answers_text(&Answers { reset_settings: true, ..keep }, None);
        assert!(text.contains("EINSTELLUNGEN=zuruecksetzen\n") && text.contains("ICONS=nordlicht\n"), "{text}");
        // Zweite Platte, Programme, Aussehen (der Farbton gilt nur dunkel)
        let all = Answers {
            second: "/dev/sdc".into(), second_kind: "einbinden".into(), second_part: "/dev/sdc1".into(),
            programs: vec!["paket:gimp".into(), "flatpak:com.usebottles.bottles".into()],
            appearance: "hell".into(), tone: "MikOSFjord".into(), icons: "kontur".into(), wallpaper: "MikOS-Grat".into(),
            keyboard: "ch".into(), timezone: "Europe/Zurich".into(), ..good()
        };
        let text = answers_text(&all, None);
        assert!(text.contains("TASTATUR=ch\nZEITZONE=Europe/Zurich\n"), "{text}");
        assert!(text.contains("ZWEITE=/dev/sdc\nZWEITE_ART=einbinden\nZWEITE_PARTITION=/dev/sdc1\nPROGRAMME=paket:gimp flatpak:com.usebottles.bottles\n"), "{text}");
        assert!(text.contains("DARSTELLUNG=hell\nICONS=kontur\nWALLPAPER=MikOS-Grat\nLOESCHEN=JA\n") && !text.contains("FARBTON"), "{text}");
        // angelegt wird sie neu, nur für den Benutzer lesbar
        let dir = std::env::temp_dir().join(format!("mikos-installer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = write_answers(&dir, &good(), None, 7).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), answers_text(&good(), None));
        assert!(write_answers(&dir, &good(), None, 7).is_err(), "eine vorhandene Datei wird nicht überschrieben");
        remove_answers(&path);
        remove_answers(&path);
        assert!(!path.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn der_wiederherstellungsschluessel() {
        let dir = std::env::temp_dir().join(format!("mikos-installer-schluessel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = key_file_path(&dir, 9);
        assert!(!path.exists());
        let key = "cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv";
        std::fs::write(&path, format!("{key}\n")).unwrap();
        assert_eq!(take_key(&path).as_deref(), Some(key));
        assert!(!path.exists(), "einmal gelesen, dann gelöscht");
        std::fs::write(&path, "kein-schluessel").unwrap();
        assert_eq!(take_key(&path), None);
        assert!(!path.exists());
        assert_eq!(take_key(&path), None);
        let svg = qr_svg(key);
        assert!(svg.starts_with("<svg") && svg.contains("fill=\"#000000\"") && svg.matches('M').count() > 100, "{svg}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn programme_zur_wahl() {
        let groups = programs();
        assert_eq!(groups.len(), crate::software::CATEGORIES.len());
        for g in &groups {
            for p in &g.items {
                assert!(program_ok(&p.item), "{}", p.item);
                assert!(!p.name.contains(':') && !p.name.is_empty(), "ohne Namen: {}", p.item);
            }
        }
        let all: Vec<&Program> = groups.iter().flat_map(|g| g.items.iter()).collect();
        assert_eq!(all.iter().filter(|p| p.included).count(), INCLUDED.len(), "jedes „schon dabei“ steht in der Empfehlungsliste");
        // „schon dabei“ stimmt: im Installer, in mikos-desktop oder in mikos-apply
        let sources = repo("iso/overlay/airootfs/usr/local/bin/mikos-installieren") + &repo("packages/mikos-desktop/PKGBUILD") + &repo("bin/mikos-apply");
        for item in INCLUDED {
            let name = item.split_once(':').unwrap().1;
            assert!(sources.contains(&format!(" {name}")) || sources.contains(&format!("'{name}'")) || sources.contains(&format!("\"{name}:")), "{item} ist nicht dabei");
        }
        // jeder Name aus NAMES gehört zu einem Eintrag
        for (item, _) in NAMES {
            assert!(all.iter().any(|p| p.item == item), "{item} steht nicht in der Empfehlungsliste");
        }
    }

    #[test]
    fn auswahl_fuer_das_aussehen() {
        let root = std::env::temp_dir().join(format!("mikos-installer-aussehen-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("usr/share/mikos")).unwrap();
        std::fs::create_dir_all(root.join("usr/share/color-schemes")).unwrap();
        std::fs::write(root.join("usr/share/mikos/defaults.conf"), "COLOR_SCHEME=\"MikOSDark\"\nDARK_COLOR_SCHEMES=\"MikOSMitternacht MikOSFjord ../x\"\n").unwrap();
        std::fs::write(root.join("usr/share/color-schemes/MikOSMitternacht.colors"), "[General]\nName=MikOS Mitternacht\n").unwrap();
        assert_eq!(tones(&root).iter().map(|c| (c.id.as_str(), c.name.as_str())).collect::<Vec<_>>(), [("MikOSDark", "Dark"), ("MikOSMitternacht", "Mitternacht"), ("MikOSFjord", "Fjord")]);
        for (id, name) in [("MikOS-Nordlicht", "MikOS Nordlicht"), ("MikOS-Grat", "MikOS Grat"), ("Fremd", "Fremd")] {
            std::fs::create_dir_all(root.join(format!("usr/share/wallpapers/{id}/contents/images"))).unwrap();
            std::fs::write(root.join(format!("usr/share/wallpapers/{id}/metadata.json")), format!("{{\"KPlugin\": {{\"Name\": \"{name}\"}}}}")).unwrap();
            std::fs::write(root.join(format!("usr/share/wallpapers/{id}/contents/images/3840x2160.png")), "groß").unwrap();
            std::fs::write(root.join(format!("usr/share/wallpapers/{id}/contents/images/1920x1080.png")), "k").unwrap();
        }
        let w = wallpapers(&root);
        assert_eq!(w.iter().map(|c| (c.id.as_str(), c.name.as_str())).collect::<Vec<_>>(), [("MikOS-Grat", "Grat"), ("MikOS-Nordlicht", "Nordlicht")]);
        assert!(w[0].preview.ends_with("1920x1080.png"), "die kleinste Datei als Vorschau");
        // Zeitzonen
        std::fs::create_dir_all(root.join("usr/share/zoneinfo")).unwrap();
        std::fs::write(root.join("usr/share/zoneinfo/zone1970.tab"), "# Kommentar\nAT\t+4813+01620\tEurope/Vienna\nCH,DE\t+4723+00832\tEurope/Zurich\nX\t+0\t../böse\n").unwrap();
        assert_eq!(timezones(&root), ["Europe/Berlin", "Europe/Vienna", "Europe/Zurich"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// Spielt die Ausgabe eines Laufs ab.
    struct Ablauf {
        zeilen: Vec<&'static str>,
        code: i32,
        aufruf: Vec<String>,
        datei_bei_zeile: Vec<bool>,
        datei: PathBuf,
    }

    impl Runner for Ablauf {
        fn run(&mut self, _: &str, _: &[String]) -> Result<Output, String> {
            unreachable!("der Installer läuft zeilenweise")
        }

        fn run_lines(&mut self, program: &str, args: &[String], on_line: &mut dyn FnMut(&str)) -> Result<Output, String> {
            self.aufruf = std::iter::once(program.to_string()).chain(args.iter().cloned()).collect();
            for line in &self.zeilen {
                on_line(line);
                self.datei_bei_zeile.push(self.datei.exists());
            }
            Ok(Output { code: self.code, text: String::new() })
        }
    }

    fn lauf(zeilen: Vec<&'static str>, code: i32, name: &str) -> (Outcome, Ablauf, Vec<String>) {
        let datei = std::env::temp_dir().join(format!("mikos-installer-lauf-{}-{name}", std::process::id()));
        std::fs::write(&datei, "PASSWORT=x\n").unwrap();
        let mut ablauf = Ablauf { zeilen, code, aufruf: Vec::new(), datei_bei_zeile: Vec::new(), datei: datei.clone() };
        let mut gesehen = Vec::new();
        let ergebnis = run(&mut ablauf, Path::new(TOOL), &datei, &mut |l| gesehen.push(l.to_string()));
        assert!(!datei.exists(), "die Antworten sind am Ende in jedem Fall gelöscht");
        (ergebnis, ablauf, gesehen)
    }

    #[test]
    fn ein_lauf_der_gelingt() {
        let mut zeilen: Vec<&'static str> = vec!["\u{1b}[38;2;108;180;238m\u{1b}[1m==> Voraussetzungen\u{1b}[0m", "    Gestartet über UEFI."];
        zeilen.extend(["==> Platte", "==> Angaben", "==> Partitionen und Dateisysteme", "    Ab hier wird die Platte verändert."]);
        zeilen.extend(STEPS[4..].iter().map(|s| -> &'static str { Box::leak(format!("==> {s}").into_boxed_str()) }));
        let (out, ablauf, gesehen) = lauf(zeilen, 0, "gut");
        assert!(out.ok && out.touched && out.text.starts_with("MikOS ist installiert."), "{out:?}");
        assert_eq!(ablauf.aufruf[..8], ["sudo", "-n", "systemd-inhibit", "--what=idle:sleep:handle-lid-switch", "--who=MikOS", "--why=Installation läuft", TOOL, "--antworten"]);
        assert_eq!(gesehen.len(), 16);
        // die Antworten liegen bis „Angaben“ bereit und sind ab „Partitionen und Dateisysteme“ gelöscht
        assert_eq!(ablauf.datei_bei_zeile[..5], [true, true, true, true, false]);
        assert_eq!(step_of("==> Unbekannt"), None);
        assert_eq!(step_of("    ==> Platte"), Some(1));
    }

    #[test]
    fn ein_lauf_der_scheitert() {
        // vor der Platte: nichts geändert
        let (out, _, _) = lauf(vec!["==> Voraussetzungen", "\u{1b}[31m\u{1b}[1mFEHLER: Der Rechner ist noch nicht bereit (siehe oben) – nichts geändert.\u{1b}[0m"], 1, "netz");
        assert!(!out.ok && !out.touched && out.step == 0 && out.text.starts_with("Der Rechner ist noch nicht bereit") && out.text.contains("An der Platte wurde nichts geändert."), "{out:?}");
        // beim Schritt „Partitionen“, aber vor der Marke: nichts geändert (etwa: falsches bisheriges Kennwort)
        let (out, _, _) = lauf(vec!["==> Voraussetzungen", "==> Platte", "==> Angaben", "==> Partitionen und Dateisysteme", "FEHLER: Das bisherige Kennwort öffnet die Platte nicht – nichts geändert."], 1, "kennwort");
        assert!(!out.ok && !out.touched && out.step == 3 && out.text.contains("An der Platte wurde nichts geändert."), "{out:?}");
        // danach: die Platte ist verändert; ohne FEHLER-Zeile nennt der Satz Schritt und Rückgabe
        let (out, _, _) = lauf(vec!["==> Voraussetzungen", "==> Platte", "==> Angaben", "==> Partitionen und Dateisysteme", "    Ab hier wird die Platte verändert.", "==> Grundsystem (pacstrap)"], 1, "pacstrap");
        assert!(!out.ok && out.touched && out.step == 4 && out.text.contains("Rückgabe 1 beim Schritt „Grundsystem (pacstrap)“") && out.text.contains("Die Platte ist bereits verändert."), "{out:?}");
        // Rückgabe 0, aber „Fertig“ nie erreicht: gilt nicht als gelungen
        let (out, _, _) = lauf(vec!["==> Voraussetzungen"], 0, "halb");
        assert!(!out.ok);
    }

    #[test]
    fn nur_im_live_system_und_nur_mit_geschuetztem_installer() {
        let root = std::env::temp_dir().join(format!("mikos-installer-ort-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        assert!(!available(&root));
        std::fs::create_dir_all(root.join("usr/local/bin")).unwrap();
        std::fs::write(root.join("usr/local/bin/mikos-installieren"), "#!/bin/sh\n").unwrap();
        assert!(!available(&root), "ohne /run/archiso ist es kein Live-System");
        std::fs::create_dir_all(root.join("run/archiso")).unwrap();
        // Die Datei gehört hier dem Benutzer, der die Tests ausführt: Als root (Paketbau im Container) gilt sie als
        // geschützt, sonst nicht – in beiden Fällen entscheidet trusted_tool.
        assert_eq!(available(&root), crate::run::trusted_tool(&root.join("usr/local/bin/mikos-installieren")));
        std::fs::set_permissions(root.join("usr/local/bin/mikos-installieren"), std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(!available(&root), "für alle schreibbar: nicht vertrauenswürdig");
        std::fs::remove_dir_all(&root).unwrap();
    }
}
