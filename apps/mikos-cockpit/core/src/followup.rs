//! Nacharbeiten nach einem Update (seit 0.40): was pacman liegen lässt und was noch in alter Fassung läuft.
//!
//! - **Abgelegte Einstellungsdateien.** Hat ein Paket eine Einstellungsdatei geändert, die auf diesem
//!   Rechner angepasst wurde, legt pacman die neue Vorlage daneben (`.pacnew`); entfernt man ein Paket,
//!   bleiben geänderte Dateien als `.pacsave` liegen. [`leftovers`] sucht sie unter `/etc`, [`diff`]
//!   zeigt den Unterschied. Verwerfen oder Übernehmen geht über das Werkzeug `system-aendern`, erst nach
//!   einer Rückfrage; Dateien, in denen Einstellungen dieses Systems stehen (Benutzer, Start,
//!   Paketquellen …), lassen sich nicht einfach übernehmen ([`PROTECTED`]).
//! - **Neustart empfohlen.** Seit dem Start aktualisierte Teile, die erst nach einem Neustart in der
//!   neuen Fassung laufen (systemd, glibc, Plasma, Grafik …) – der Kernel hat seinen eigenen Hinweis.
//! - **Dienste in alter Fassung.** Dienste aus seit dem Start aktualisierten Paketen, die davor gestartet
//!   wurden. Sie lassen sich neu starten; den Anmeldebildschirm und die Dienste von systemd fasst die
//!   Seite dabei nicht an.
//!
//! Gelesen wird ohne Verwalterrechte: der Ordner `/etc` (ohne Unterordner, die nur root lesen darf),
//! das Ende des Protokolls von pacman, die Dateilisten der betroffenen Pakete und `systemctl show`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;

use crate::run::Runner;
use crate::system::Places;

/// Dateien und Ordner (mit `/` am Ende), deren neue Vorlage die Seite nicht zum Übernehmen anbietet:
/// In ihnen stehen Benutzer, Rechte, Start, Paketquellen, Sprache und Namensauflösung dieses Systems.
/// Dieselbe Liste steht im Werkzeug (`helper/system-aendern`, `VORLAGE_GESCHUETZT`); ein Test vergleicht.
pub const PROTECTED: &[&str] = &[
    "/etc/passwd",
    "/etc/group",
    "/etc/shadow",
    "/etc/gshadow",
    "/etc/sudoers",
    "/etc/sudoers.d/",
    "/etc/pam.d/",
    "/etc/security/",
    "/etc/fstab",
    "/etc/crypttab",
    "/etc/mkinitcpio.conf",
    "/etc/mkinitcpio.conf.d/",
    "/etc/mkinitcpio.d/",
    "/etc/default/limine",
    "/etc/limine-snapper-sync.conf",
    "/etc/snapper/",
    "/etc/pacman.conf",
    "/etc/pacman.d/",
    "/etc/locale.gen",
    "/etc/locale.conf",
    "/etc/vconsole.conf",
    "/etc/nsswitch.conf",
    "/etc/hosts",
    "/etc/plasmalogin.conf",
    "/etc/ssh/",
];

const MAX_LEFTOVERS: usize = 60;
const MAX_DEPTH: usize = 6;
/// So viel vom Ende des Protokolls von pacman reicht für „seit dem Start“.
const LOG_TAIL: u64 = 768 * 1024;
const MAX_UNITS: usize = 40;
/// Dateien über dieser Größe zeigt der Vergleich nicht.
const MAX_DIFF_BYTES: u64 = 256 * 1024;
const MAX_DIFF_LINES: usize = 1500;

/// Eine abgelegte Einstellungsdatei.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Leftover {
    /// die abgelegte Datei, etwa `/etc/pacman.d/mirrorlist.pacnew`
    pub path: String,
    /// `pacnew` (neue Vorlage neben einer geänderten Datei) oder `pacsave` (Rest eines entfernten Pakets)
    pub kind: String,
    /// die Datei ohne die Endung
    pub base: String,
    /// letzte Änderung, Sekunden seit 1970
    pub when: u64,
    /// Die Vorlage lässt sich nicht einfach übernehmen (siehe [`PROTECTED`]).
    pub protected: bool,
    /// Lässt sich übernehmen: eine `.pacnew`, nicht geschützt, und die Datei daneben gibt es.
    pub adoptable: bool,
    /// was die Datei ist und was man mit ihr tun kann, in einem Satz
    pub hint: String,
}

/// Ein Dienst, der noch in der Fassung von vor dem Update läuft.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StaleService {
    /// `cups.service`
    pub unit: String,
    /// das Paket, zu dem er gehört
    pub package: String,
}

/// Alles zusammen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Followup {
    pub leftovers: Vec<Leftover>,
    /// seit dem Start aktualisiert und erst nach einem Neustart neu: Namen zum Anzeigen (ohne den Kernel)
    pub restart: Vec<String>,
    pub services: Vec<StaleService>,
}

/// Ist die Datei geschützt?
pub fn protected(base: &str) -> bool {
    PROTECTED.iter().any(|p| if p.ends_with('/') { base.starts_with(p) } else { base == *p })
}

fn hint(kind: &str, base: &str, protected: bool, base_exists: bool) -> String {
    if kind == "pacsave" {
        return "Einstellungen eines entfernten Pakets, von pacman aufgehoben. Bleibt das Paket weg, wird die Datei nicht mehr gebraucht.".into();
    }
    if base == "/etc/pacman.d/mirrorlist" {
        return "Neue Liste der Spiegelserver von Arch Linux. Deine Liste gilt weiter; die neue brauchst du nur, wenn Downloads haken.".into();
    }
    if !base_exists {
        return "Neue Vorlage eines Pakets; die Datei, zu der sie gehört, gibt es nicht mehr.".into();
    }
    if protected {
        return "Neue Vorlage des Pakets. In deiner Datei stehen Einstellungen dieses Systems – die Vorlage nicht einfach übernehmen, sondern vergleichen und nur von Hand zusammenführen.".into();
    }
    "Neue Vorlage des Pakets. Deine angepasste Datei gilt weiter; die Vorlage zeigt, was das Paket jetzt mitbringt.".into()
}

fn walk(dir: &Path, shown: &str, depth: usize, out: &mut Vec<Leftover>) {
    if depth > MAX_DEPTH || out.len() >= MAX_LEFTOVERS {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut names: Vec<(String, std::fs::FileType)> = entries.flatten().filter_map(|e| Some((e.file_name().into_string().ok()?, e.file_type().ok()?))).collect();
    names.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, kind) in names {
        if out.len() >= MAX_LEFTOVERS {
            return;
        }
        let path = format!("{shown}/{name}");
        if kind.is_dir() {
            walk(&dir.join(&name), &path, depth + 1, out);
        } else if kind.is_file() {
            let (base, ending) = match (path.strip_suffix(".pacnew"), path.strip_suffix(".pacsave")) {
                (Some(b), _) => (b, "pacnew"),
                (_, Some(b)) => (b, "pacsave"),
                _ => continue,
            };
            // nur Pfade, die das Werkzeug auch annimmt
            if !valid_path(&path) {
                continue;
            }
            let base_file = dir.join(name.strip_suffix(&format!(".{ending}")).unwrap_or(&name));
            let base_exists = std::fs::symlink_metadata(&base_file).is_ok_and(|m| m.is_file());
            let when = std::fs::metadata(dir.join(&name)).ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
            let protected = protected(base);
            out.push(Leftover {
                kind: ending.into(),
                base: base.to_string(),
                when,
                protected,
                adoptable: ending == "pacnew" && !protected && base_exists,
                hint: hint(ending, base, protected, base_exists),
                path,
            });
        }
    }
}

/// Sieht der Pfad aus wie eine abgelegte Einstellungsdatei unter `/etc`? Dieselbe Regel wie im Werkzeug.
pub fn valid_path(path: &str) -> bool {
    path.len() <= 240
        && path.starts_with("/etc/")
        && (path.ends_with(".pacnew") || path.ends_with(".pacsave"))
        && !path.contains("//")
        && !path.split('/').any(|part| part == "." || part == "..")
        && path.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'+' | b'@' | b'-'))
}

/// Die abgelegten Einstellungsdateien unter `/etc`, nach Pfad geordnet.
pub fn leftovers(places: &Places) -> Vec<Leftover> {
    let mut out = Vec::new();
    walk(&places.at("/etc"), "/etc", 0, &mut out);
    out
}

/// Der Name, unter dem die Seite ein Paket nennt, das erst nach einem Neustart in der neuen Fassung läuft.
fn restart_label(package: &str) -> Option<&'static str> {
    Some(match package {
        "systemd" | "systemd-libs" => "systemd",
        "glibc" => "glibc (Grundbibliothek)",
        "dbus" | "dbus-broker" | "dbus-broker-units" => "D-Bus",
        "linux-firmware" | "intel-ucode" | "amd-ucode" => "Firmware und Microcode",
        "mesa" | "vulkan-intel" | "vulkan-radeon" => "Mesa (Grafik)",
        "plasma-workspace" | "plasma-desktop" | "kwin" => "Plasma",
        "qt6-base" | "qt6-declarative" | "qt6-wayland" => "Qt",
        "plasma-login-manager" => "Anmeldebildschirm",
        "pipewire" | "wireplumber" => "PipeWire (Ton)",
        "networkmanager" => "NetworkManager",
        n if n.starts_with("linux-firmware-") => "Firmware und Microcode",
        n if n.starts_with("nvidia") => "NVIDIA-Treiber",
        _ => return None,
    })
}

/// Dienste, die die Seite nie zum Neustarten anbietet: Mit ihnen endete die Sitzung oder das Netz.
fn never_restart(unit: &str) -> bool {
    unit.contains('@') || ["systemd-", "dbus", "plasmalogin", "display-manager", "getty", "user", "NetworkManager", "polkit"].iter().any(|p| unit.starts_with(p))
}

/// Die seit `booted` aktualisierten Pakete (Name → Zeitpunkt des letzten Updates), aus dem Protokoll von pacman.
pub fn upgraded_since(log: &str, booted: u64) -> BTreeMap<String, u64> {
    let mut found = BTreeMap::new();
    if booted == 0 {
        return found;
    }
    for line in log.lines() {
        let Some(rest) = line.strip_prefix('[') else { continue };
        let Some((stamp, message)) = rest.split_once("] ") else { continue };
        let Some(detail) = message.strip_prefix("[ALPM] upgraded ").or_else(|| message.strip_prefix("[ALPM] reinstalled ")) else { continue };
        let Some(when) = crate::system::parse_stamp(stamp).and_then(|s| s.seconds) else { continue };
        if when <= booted {
            continue;
        }
        let name = detail.split_once(" (").map_or(detail, |(n, _)| n);
        if !name.is_empty() && name.len() <= 128 && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'@' | b'.' | b'_' | b'+' | b'-')) {
            found.insert(name.to_string(), when);
        }
    }
    found
}

fn read_tail(path: &Path, tail: u64) -> String {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut file) = std::fs::File::open(path) else { return String::new() };
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    if len > tail && file.seek(SeekFrom::Start(len - tail)).is_err() {
        return String::new();
    }
    let mut bytes = Vec::new();
    if file.take(tail).read_to_end(&mut bytes).is_err() {
        return String::new();
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Die Dienste eines Pakets laut seiner Dateiliste (`usr/lib/systemd/system/NAME.service`, ohne Vorlagen mit `@`).
fn package_services(places: &Places, package: &str, version: &str) -> Vec<String> {
    let Ok(files) = std::fs::read_to_string(places.at(&format!("/var/lib/pacman/local/{package}-{version}/files"))) else { return Vec::new() };
    files
        .lines()
        .filter_map(|l| l.strip_prefix("usr/lib/systemd/system/"))
        .filter(|n| n.ends_with(".service") && !n.contains('/') && !n.contains('@'))
        .filter(|n| n.len() <= 120 && n.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b':')))
        .map(str::to_string)
        .collect()
}

/// `systemctl show` mit Zeitpunkten als Sekunden: je Dienst „aktiv seit“ (nur für laufende Dienste).
fn active_since(runner: &mut dyn Runner, units: &[String]) -> BTreeMap<String, u64> {
    let mut args: Vec<String> = ["show", "--timestamp=unix", "--property=Id", "--property=ActiveState", "--property=ActiveEnterTimestamp", "--"].iter().map(|s| (*s).to_string()).collect();
    args.extend(units.iter().cloned());
    let Ok(out) = runner.run("systemctl", &args) else { return BTreeMap::new() };
    let mut found = BTreeMap::new();
    for block in out.text.split("\n\n") {
        let value = |key: &str| block.lines().find_map(|l| l.strip_prefix(key));
        let (Some(id), Some("active"), Some(since)) = (value("Id="), value("ActiveState="), value("ActiveEnterTimestamp=")) else { continue };
        // „@1797613404“ – jedes andere Format (ältere Fassung von systemd) bleibt unberücksichtigt
        if let Some(seconds) = since.strip_prefix('@').and_then(|v| v.split('.').next()).and_then(|v| v.parse::<u64>().ok()) {
            found.insert(id.to_string(), seconds);
        }
    }
    found
}

/// Liest alles. `installed`: die installierten Pakete (Name → Fassung); `booted`: Start des Rechners.
pub fn read(runner: &mut dyn Runner, places: &Places, installed: &BTreeMap<String, String>, booted: u64) -> Followup {
    let mut result = Followup { leftovers: leftovers(places), ..Followup::default() };
    let upgraded = upgraded_since(&read_tail(&places.at("/var/log/pacman.log"), LOG_TAIL), booted);
    let mut labels = BTreeSet::new();
    let mut candidates: Vec<(String, String, u64)> = Vec::new();
    for (package, when) in &upgraded {
        if let Some(label) = restart_label(package) {
            labels.insert(label);
            continue;
        }
        let Some(version) = installed.get(package) else { continue };
        for unit in package_services(places, package, version) {
            if !never_restart(&unit) && candidates.len() < MAX_UNITS {
                candidates.push((unit, package.clone(), *when));
            }
        }
    }
    result.restart = labels.into_iter().map(str::to_string).collect();
    if !candidates.is_empty() {
        let units: Vec<String> = candidates.iter().map(|(u, _, _)| u.clone()).collect();
        let since = active_since(runner, &units);
        for (unit, package, when) in candidates {
            if since.get(&unit).is_some_and(|started| *started < when) {
                result.services.push(StaleService { unit, package });
            }
        }
        result.services.sort_by(|a, b| a.unit.cmp(&b.unit));
    }
    result
}

/// Der Unterschied zwischen der Datei und ihrer abgelegten Fassung, Zeile für Zeile: `-` steht nur in
/// deiner Datei, `+` nur in der abgelegten. Nur für Pfade, die [`leftovers`] kennt.
pub fn diff(places: &Places, leftover: &Leftover) -> Result<String, String> {
    if !valid_path(&leftover.path) {
        return Err("Das ist keine abgelegte Einstellungsdatei.".into());
    }
    let read = |shown: &str| -> Result<String, String> {
        let path = places.at(shown);
        let meta = std::fs::symlink_metadata(&path).map_err(|_| format!("{shown} gibt es nicht."))?;
        if !meta.is_file() {
            return Err(format!("{shown} ist keine gewöhnliche Datei."));
        }
        if meta.len() > MAX_DIFF_BYTES {
            return Err(format!("{shown} ist zu groß zum Anzeigen."));
        }
        let bytes = std::fs::read(&path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::PermissionDenied { format!("{shown} lässt sich nur mit Verwalterrechten lesen – im Terminal: sudo diff {} {}", leftover.base, leftover.path) } else { format!("{shown} lässt sich nicht lesen: {e}") }
        })?;
        String::from_utf8(bytes).map_err(|_| format!("{shown} ist keine Textdatei."))
    };
    let new = read(&leftover.path)?;
    if leftover.kind == "pacsave" {
        let old = read(&leftover.base);
        return Ok(match old {
            Ok(old) => line_diff(&old, &new),
            Err(_) => new.lines().take(MAX_DIFF_LINES).map(|l| format!("  {}", clean(l))).collect::<Vec<_>>().join("\n"),
        });
    }
    Ok(line_diff(&read(&leftover.base)?, &new))
}

fn clean(line: &str) -> String {
    line.chars().map(|c| if c.is_control() && c != '\t' { ' ' } else { c }).take(400).collect()
}

/// Ein einfacher Zeilenvergleich (längste gemeinsame Folge) mit zwei Zeilen Umgebung.
pub fn line_diff(old: &str, new: &str) -> String {
    let a: Vec<&str> = old.lines().take(MAX_DIFF_LINES).collect();
    let b: Vec<&str> = new.lines().take(MAX_DIFF_LINES).collect();
    if a == b {
        return "Kein Unterschied – beide Dateien sind gleich.".into();
    }
    let (n, m) = (a.len(), b.len());
    // lcs[i][j]: Länge der längsten gemeinsamen Folge von a[i..] und b[j..]
    let mut lcs = vec![0u16; (n + 1) * (m + 1)];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i * (m + 1) + j] = if a[i] == b[j] { lcs[(i + 1) * (m + 1) + j + 1] + 1 } else { lcs[(i + 1) * (m + 1) + j].max(lcs[i * (m + 1) + j + 1]) };
        }
    }
    let mut rows: Vec<(char, &str)> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if a[i] == b[j] {
            rows.push((' ', a[i]));
            i += 1;
            j += 1;
        } else if lcs[(i + 1) * (m + 1) + j] >= lcs[i * (m + 1) + j + 1] {
            rows.push(('-', a[i]));
            i += 1;
        } else {
            rows.push(('+', b[j]));
            j += 1;
        }
    }
    rows.extend(a[i..].iter().map(|l| ('-', *l)));
    rows.extend(b[j..].iter().map(|l| ('+', *l)));
    // nur die geänderten Stellen mit zwei Zeilen davor und danach
    let keep: Vec<bool> = (0..rows.len()).map(|k| rows[k.saturating_sub(2)..(k + 3).min(rows.len())].iter().any(|(c, _)| *c != ' ')).collect();
    let mut out = Vec::new();
    let mut gap = false;
    for (k, (mark, line)) in rows.iter().enumerate() {
        if keep[k] {
            if gap && !out.is_empty() {
                out.push("…".to_string());
            }
            gap = false;
            out.push(format!("{mark} {}", clean(line)));
        } else {
            gap = true;
        }
    }
    if old.lines().count() > MAX_DIFF_LINES || new.lines().count() > MAX_DIFF_LINES {
        out.push(format!("… (nur die ersten {MAX_DIFF_LINES} Zeilen verglichen)"));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Output;
    use std::path::PathBuf;

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mikos-followup-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("Ordner");
        dir
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel.trim_start_matches('/'));
        std::fs::create_dir_all(path.parent().expect("Ordner")).expect("Ordner");
        std::fs::write(path, text).expect("Datei");
    }

    #[test]
    fn findet_abgelegte_dateien_und_ordnet_sie_ein() {
        let root = tmp("ablage");
        write(&root, "/etc/pacman.d/mirrorlist", "Server = a\n");
        write(&root, "/etc/pacman.d/mirrorlist.pacnew", "#Server = b\n");
        write(&root, "/etc/pacman.conf", "[options]\n");
        write(&root, "/etc/pacman.conf.pacnew", "[options]\nColor\n");
        write(&root, "/etc/cups/cups-files.conf", "alt\n");
        write(&root, "/etc/cups/cups-files.conf.pacnew", "neu\n");
        write(&root, "/etc/alt/dienst.conf.pacsave", "rest\n");
        write(&root, "/etc/verwaist.conf.pacnew", "neu\n");
        write(&root, "/etc/mit leerzeichen.pacnew", "x\n");
        write(&root, "/etc/keine-ablage.conf", "x\n");
        let found = leftovers(&Places::under(&root));
        let paths: Vec<&str> = found.iter().map(|l| l.path.as_str()).collect();
        assert_eq!(paths, ["/etc/alt/dienst.conf.pacsave", "/etc/cups/cups-files.conf.pacnew", "/etc/pacman.conf.pacnew", "/etc/pacman.d/mirrorlist.pacnew", "/etc/verwaist.conf.pacnew"]);
        let by = |p: &str| found.iter().find(|l| l.path == p).expect(p);
        let cups = by("/etc/cups/cups-files.conf.pacnew");
        assert_eq!((cups.kind.as_str(), cups.base.as_str(), cups.protected, cups.adoptable), ("pacnew", "/etc/cups/cups-files.conf", false, true));
        assert!(cups.when > 0);
        // Paketquellen sind geschützt: vergleichen ja, übernehmen nein
        let conf = by("/etc/pacman.conf.pacnew");
        assert!(conf.protected && !conf.adoptable && conf.hint.contains("nicht einfach übernehmen"));
        let mirrors = by("/etc/pacman.d/mirrorlist.pacnew");
        assert!(mirrors.protected && !mirrors.adoptable && mirrors.hint.starts_with("Neue Liste der Spiegelserver"));
        let rest = by("/etc/alt/dienst.conf.pacsave");
        assert!(rest.kind == "pacsave" && !rest.adoptable && rest.hint.contains("entfernten Pakets"));
        // ohne die Datei daneben gibt es nichts zu übernehmen
        assert!(!by("/etc/verwaist.conf.pacnew").adoptable);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn pfade_wie_das_werkzeug_sie_annimmt() {
        assert!(valid_path("/etc/pacman.d/mirrorlist.pacnew"));
        assert!(valid_path("/etc/a+b@c_d-e.conf.pacsave"));
        for bad in ["/etc/x.conf", "/usr/etc/x.pacnew", "/etc/../etc/x.pacnew", "/etc//x.pacnew", "/etc/x y.pacnew", "/etc/./x.pacnew", "etc/x.pacnew", "/etc/x.pacnew\n", "/etc/ä.pacnew", "/etc/$(id).pacnew"] {
            assert!(!valid_path(bad), "{bad}");
        }
    }

    #[test]
    fn die_geschuetzten_dateien_stehen_auch_im_werkzeug() {
        let tool = include_str!("../../helper/system-aendern");
        let marker = "readonly VORLAGE_GESCHUETZT=(";
        let start = tool.find(marker).expect("Liste im Werkzeug") + marker.len();
        let list = &tool[start..start + tool[start..].find(')').expect("Ende der Liste")];
        let in_tool: BTreeSet<&str> = list.split_whitespace().filter(|w| w.starts_with("/etc/")).collect();
        let here: BTreeSet<&str> = PROTECTED.iter().copied().collect();
        assert_eq!(in_tool, here, "PROTECTED und VORLAGE_GESCHUETZT müssen übereinstimmen");
        assert!(protected("/etc/pam.d/sudo") && protected("/etc/shadow") && !protected("/etc/shadow2") && !protected("/etc/cups/cupsd.conf"));
    }

    #[test]
    fn unterschied_zeile_fuer_zeile() {
        let old = "eins\nzwei\ndrei\nvier\nfünf\nsechs\nsieben\nacht\n";
        let new = "eins\nzwei\ndrei\nVIER\nfünf\nsechs\nsieben\nacht\nneun\n";
        assert_eq!(line_diff(old, new), "  zwei\n  drei\n- vier\n+ VIER\n  fünf\n  sechs\n  sieben\n  acht\n+ neun");
        assert_eq!(line_diff("a\nb\n", "a\nb\n"), "Kein Unterschied – beide Dateien sind gleich.");
        // weit auseinanderliegende Änderungen: dazwischen eine Lücke
        let long_old: String = (1..=20).map(|i| format!("z{i}\n")).collect();
        let long_new = long_old.replace("z2\n", "Z2\n").replace("z19\n", "Z19\n");
        let text = line_diff(&long_old, &long_new);
        assert!(text.contains("\n…\n") && text.contains("- z2\n+ Z2") && text.contains("- z19\n+ Z19") && !text.contains("z10"), "{text}");
        // Steuerzeichen aus der Datei landen nicht in der Anzeige
        assert_eq!(line_diff("a\n", "a\u{1b}[31m\n"), "- a\n+ a [31m");
    }

    #[test]
    fn unterschied_nur_fuer_lesbare_textdateien() {
        let root = tmp("diff");
        write(&root, "/etc/a.conf", "x=1\n");
        write(&root, "/etc/a.conf.pacnew", "x=2\n");
        write(&root, "/etc/rest.conf.pacsave", "y=1\n");
        std::fs::write(root.join("etc/bin.conf"), [0xff, 0xfe, 0x00]).expect("Datei");
        write(&root, "/etc/bin.conf.pacnew", "x\n");
        let places = Places::under(&root);
        let found = leftovers(&places);
        let by = |p: &str| found.iter().find(|l| l.path == p).expect(p).clone();
        assert_eq!(diff(&places, &by("/etc/a.conf.pacnew")).as_deref(), Ok("- x=1\n+ x=2"));
        // der Rest eines entfernten Pakets: ohne Datei daneben einfach der Inhalt
        assert_eq!(diff(&places, &by("/etc/rest.conf.pacsave")).as_deref(), Ok("  y=1"));
        assert_eq!(diff(&places, &by("/etc/bin.conf.pacnew")), Err("/etc/bin.conf ist keine Textdatei.".into()));
        let fremd = Leftover { path: "/etc/../home/x.pacnew".into(), kind: "pacnew".into(), base: "/home/x".into(), ..Leftover::default() };
        assert_eq!(diff(&places, &fremd), Err("Das ist keine abgelegte Einstellungsdatei.".into()));
        let _ = std::fs::remove_dir_all(&root);
    }

    struct Systemctl(&'static str, Vec<Vec<String>>);
    impl Runner for Systemctl {
        fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
            assert_eq!(program, "systemctl");
            self.1.push(args.to_vec());
            Ok(Output { code: 0, text: self.0.to_string() })
        }
    }

    #[test]
    fn neustart_und_dienste_seit_dem_start() {
        let root = tmp("dienste");
        // Start um 12:00 Uhr (UTC); davor ein Update von mesa, danach systemd, cups, bluez, plasma-login-manager und ein Paket ohne Dienst
        let booted = 1_797_595_200; // 2026-12-18T12:00:00+0000
        write(
            &root,
            "/var/log/pacman.log",
            "[2026-12-18T11:00:00+0000] [ALPM] upgraded mesa (1:26.3.0-1 -> 1:26.3.1-1)\n\
             [2026-12-18T13:00:00+0000] [PACMAN] starting full system upgrade\n\
             [2026-12-18T13:00:05+0000] [ALPM] upgraded systemd (259.1-1 -> 259.2-1)\n\
             [2026-12-18T13:00:06+0000] [ALPM] upgraded cups (2:2.4.14-1 -> 2:2.4.15-1)\n\
             [2026-12-18T13:00:07+0000] [ALPM] upgraded bluez (5.85-1 -> 5.86-1)\n\
             [2026-12-18T13:00:08+0000] [ALPM] upgraded plasma-login-manager (6.8.4-1 -> 6.8.5-1)\n\
             [2026-12-18T13:00:09+0000] [ALPM] upgraded networkmanager (1.56.0-1 -> 1.56.1-1)\n\
             [2026-12-18T13:00:10+0000] [ALPM] upgraded nano (8.7-1 -> 8.8-1)\n\
             [2026-12-18T13:00:11+0000] [ALPM] installed neu (1-1)\n",
        );
        write(&root, "/var/lib/pacman/local/cups-2:2.4.15-1/files", "%FILES%\nusr/\nusr/lib/systemd/system/cups.service\nusr/lib/systemd/system/cups.socket\nusr/lib/systemd/system/cups-lpd@.service\n");
        write(&root, "/var/lib/pacman/local/bluez-5.86-1/files", "%FILES%\nusr/lib/systemd/system/bluetooth.service\n");
        write(&root, "/var/lib/pacman/local/nano-8.8-1/files", "%FILES%\nusr/bin/nano\n");
        let installed: BTreeMap<String, String> =
            [("cups", "2:2.4.15-1"), ("bluez", "5.86-1"), ("nano", "8.8-1"), ("systemd", "259.2-1"), ("mesa", "1:26.3.1-1")].iter().map(|(n, v)| (n.to_string(), v.to_string())).collect();
        // cups läuft seit vor dem Update, bluetooth wurde danach gestartet
        let answer = "Id=cups.service\nActiveState=active\nActiveEnterTimestamp=@1797595260\n\nId=bluetooth.service\nActiveState=active\nActiveEnterTimestamp=@1797598900\n";
        let mut runner = Systemctl(answer, Vec::new());
        let result = read(&mut runner, &Places::under(&root), &installed, booted);
        assert_eq!(result.restart, ["Anmeldebildschirm", "NetworkManager", "systemd"]);
        assert_eq!(result.services, [StaleService { unit: "cups.service".into(), package: "cups".into() }]);
        assert_eq!(runner.1.len(), 1);
        assert_eq!(runner.1[0][..6], ["show", "--timestamp=unix", "--property=Id", "--property=ActiveState", "--property=ActiveEnterTimestamp", "--"]);
        assert_eq!(runner.1[0][6..], ["bluetooth.service", "cups.service"]);
        // Zeitpunkte in einem anderen Format (ältere Fassung von systemd): lieber nichts melden als falsch
        let mut runner = Systemctl("Id=cups.service\nActiveState=active\nActiveEnterTimestamp=Fri 2026-12-18 12:01:00 UTC\n", Vec::new());
        assert!(read(&mut runner, &Places::under(&root), &installed, booted).services.is_empty());
        // ein gestoppter Dienst läuft nicht in alter Fassung
        let mut runner = Systemctl("Id=cups.service\nActiveState=inactive\nActiveEnterTimestamp=@1797595260\n", Vec::new());
        assert!(read(&mut runner, &Places::under(&root), &installed, booted).services.is_empty());
        // ohne bekannte Startzeit keine Aussage – und kein Aufruf
        let mut runner = Systemctl("", Vec::new());
        let none = read(&mut runner, &Places::under(&root), &installed, 0);
        assert!(none.restart.is_empty() && none.services.is_empty() && runner.1.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn manche_dienste_startet_die_seite_nie_neu() {
        for unit in ["systemd-logind.service", "dbus-broker.service", "plasmalogin.service", "getty@tty1.service", "user@1000.service", "NetworkManager.service", "polkit.service"] {
            assert!(never_restart(unit), "{unit}");
        }
        assert!(!never_restart("cups.service") && !never_restart("bluetooth.service") && !never_restart("sshd.service"));
    }
}
