//! „Was ist neu“ (seit 0.36): was ein Update an MikOS ändert, in ganzen Sätzen; die Meldungen von
//! Arch Linux, die vor einem Update einen Handgriff verlangen; der Verlauf der letzten Paketvorgänge
//! mit dem Snapshot davor.
//!
//! Drei Quellen:
//! - `data/neuigkeiten.json` – von Hand gepflegt, eine Fassung von MikOS Cockpit je Eintrag. Die Datei
//!   steckt im Programm ([`LOCAL`]); für den Blick *vor* einem Update holt die Update-Suche dieselbe
//!   Datei aus dem Repo ([`REMOTE_URL`]).
//! - die Neuigkeiten von Arch Linux ([`ARCH_FEED`], RSS).
//! - das Protokoll von pacman (`/var/log/pacman.log`), nur gelesen.
//!
//! Alles aus dem Netz ist Text zum Anzeigen: Länge und Zahl sind begrenzt, Steuerzeichen fallen weg,
//! und ein Verweis wird nur angenommen, wenn er auf `https://archlinux.org/news/` zeigt. Ausgeführt
//! wird davon nichts. Abgerufen wird mit `curl` über [`Runner`], nur https.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::run::Runner;
use crate::system::{Pending, Snapshot};

/// Die Neuigkeiten, die diese Fassung des Programms mitbringt.
pub const LOCAL: &str = include_str!("../data/neuigkeiten.json");
/// Dieselbe Datei im Repo – sie kennt auch Fassungen, die auf diesem Rechner noch nicht installiert sind.
pub const REMOTE_URL: &str = "https://raw.githubusercontent.com/erebus04/mikos/main/apps/mikos-cockpit/core/data/neuigkeiten.json";
/// Die Neuigkeiten von Arch Linux (RSS).
pub const ARCH_FEED: &str = "https://archlinux.org/feeds/news/";
/// Nur Verweise, die so beginnen, werden angenommen.
const ARCH_LINK: &str = "https://archlinux.org/news/";

const MAX_ENTRIES: usize = 80;
const MAX_POINTS: usize = 8;
const MAX_TITLE: usize = 120;
const MAX_POINT: usize = 320;
/// Höchstens so viele Meldungen von Arch Linux werden gezeigt.
const MAX_ARCH: usize = 5;
/// Ohne bekanntes letztes Update: Meldungen der letzten 30 Tage.
const ARCH_FALLBACK_DAYS: u64 = 30;

/// Ein Eintrag der Neuigkeiten: eine Fassung von MikOS Cockpit und was sie bringt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// Fassung von MikOS Cockpit, etwa `0.36.0`
    pub version: String,
    /// `JJJJ-MM-TT`
    #[serde(rename(deserialize = "datum"))]
    pub date: String,
    #[serde(rename(deserialize = "titel"))]
    pub title: String,
    #[serde(rename(deserialize = "punkte"))]
    pub points: Vec<String>,
}

/// Zerlegt eine Fassung in ihre Zahlen (`0.36.0` → `[0, 36, 0]`); `None`, wenn es keine ist.
pub fn version_parts(version: &str) -> Option<Vec<u64>> {
    if version.is_empty() || version.len() > 24 {
        return None;
    }
    version.split('.').map(|p| if p.is_empty() || p.len() > 6 { None } else { p.parse().ok() }).collect()
}

/// Vergleicht zwei Fassungen; Unlesbares gilt als kleiner.
pub fn compare(a: &str, b: &str) -> Ordering {
    version_parts(a).cmp(&version_parts(b))
}

/// Text zum Anzeigen: ohne Steuerzeichen, Leerraum zusammengezogen, höchstens `max` Zeichen.
pub(crate) fn tidy(text: &str, max: usize) -> String {
    let cleaned: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let joined = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if joined.chars().count() > max {
        let mut cut: String = joined.chars().take(max.saturating_sub(1)).collect();
        cut.push('…');
        cut
    } else {
        joined
    }
}

fn valid_date(date: &str) -> bool {
    let b = date.as_bytes();
    b.len() == 10 && b[4] == b'-' && b[7] == b'-' && b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// Liest die Neuigkeiten (JSON-Liste). Unvollständige oder unlesbare Einträge fallen weg; das Ergebnis
/// ist nach Fassung geordnet, die neueste zuerst. Unlesbares JSON ergibt eine leere Liste.
pub fn parse(text: &str) -> Vec<Entry> {
    let Ok(raw) = serde_json::from_str::<Vec<Entry>>(text) else { return Vec::new() };
    let mut entries: Vec<Entry> = raw
        .into_iter()
        .take(MAX_ENTRIES)
        .filter_map(|e| {
            version_parts(&e.version)?;
            let title = tidy(&e.title, MAX_TITLE);
            let points: Vec<String> = e.points.iter().map(|p| tidy(p, MAX_POINT)).filter(|p| !p.is_empty()).take(MAX_POINTS).collect();
            (valid_date(&e.date) && !title.is_empty() && !points.is_empty()).then_some(Entry { version: e.version, date: e.date, title, points })
        })
        .collect();
    entries.sort_by(|a, b| compare(&b.version, &a.version));
    entries.dedup_by(|a, b| a.version == b.version);
    entries
}

/// Die Neuigkeiten, die das Programm mitbringt.
pub fn local() -> Vec<Entry> {
    parse(LOCAL)
}

/// Einträge über `installed` bis einschließlich `upto` – was ein anstehendes Update bringt.
pub fn between(entries: &[Entry], installed: &str, upto: &str) -> Vec<Entry> {
    entries.iter().filter(|e| compare(&e.version, installed) == Ordering::Greater && compare(&e.version, upto) != Ordering::Greater).cloned().collect()
}

/// Einträge, die der Benutzer noch nicht gesehen hat. `seen`: die Fassung, bis zu der er gelesen hat.
/// Ohne Merkzettel (erster Start, oder ein Update von einer Fassung ohne „Was ist neu“) gilt nur der
/// Eintrag der laufenden Fassung als neu – nicht die ganze Geschichte.
pub fn unseen(entries: &[Entry], seen: Option<&str>, current: &str) -> Vec<Entry> {
    entries
        .iter()
        .filter(|e| compare(&e.version, current) != Ordering::Greater)
        .filter(|e| match seen {
            Some(s) => compare(&e.version, s) == Ordering::Greater,
            None => e.version == current,
        })
        .cloned()
        .collect()
}

/// Die Fassung von MikOS Cockpit, die ein anstehendes Update bringt (`0.36.0.r150-1` → `0.36.0`).
pub fn cockpit_target(pending: &[Pending]) -> Option<String> {
    let to = &pending.iter().find(|p| p.kind == "paket" && p.name == "mikos-cockpit")?.to;
    let version = to.split(".r").next().unwrap_or(to).split('-').next().unwrap_or(to);
    version_parts(version).map(|_| version.to_string())
}

/// Steht ein Paket von MikOS unter den anstehenden Updates?
pub fn touches_mikos(pending: &[Pending]) -> bool {
    pending.iter().any(|p| p.kind == "paket" && p.name.starts_with("mikos-"))
}

fn curl_args(url: &str, max_bytes: &str) -> Vec<String> {
    ["-sS", "-f", "-L", "--max-redirs", "3", "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "8", "--max-time", "15", "--max-filesize", max_bytes, "-A", "mikos-cockpit", "--", url]
        .iter()
        .map(|s| (*s).to_string())
        .collect()
}

/// Lädt einen Text über https (höchstens `max_bytes`). Der Fehler ist der Grund in wenigen Worten – den
/// Satz darum schreibt, wer fragt (auch [`crate::ampel`]).
pub(crate) fn fetch_text(runner: &mut dyn Runner, url: &str, max_bytes: &str) -> Result<String, String> {
    let out = runner.run("curl", &curl_args(url, max_bytes)).map_err(|e| format!("curl fehlt: {e}"))?;
    if out.code != 0 {
        return Err(tidy(out.text.lines().last().unwrap_or("kein Netz?"), 120));
    }
    Ok(out.text)
}

fn fetch(runner: &mut dyn Runner, url: &str, max_bytes: &str, what: &str) -> Result<String, String> {
    fetch_text(runner, url, max_bytes).map_err(|e| if e.starts_with("curl fehlt") { e } else { format!("{what} ließen sich nicht laden ({e}).") })
}

/// Holt die Neuigkeiten aus dem Repo.
pub fn fetch_remote(runner: &mut dyn Runner) -> Result<Vec<Entry>, String> {
    let entries = parse(&fetch(runner, REMOTE_URL, "262144", "Die Neuigkeiten zu MikOS")?);
    if entries.is_empty() { Err("Die Neuigkeiten zu MikOS sind nicht lesbar.".into()) } else { Ok(entries) }
}

// ------------------------------------------------------------------------------- Merkzettel „gelesen“

/// Wo steht, bis zu welcher Fassung der Benutzer die Neuigkeiten gelesen hat.
pub fn seen_file(app_data: &Path) -> PathBuf {
    app_data.join("neuigkeiten-gelesen")
}

/// Die Fassung, bis zu der gelesen wurde (`None`: noch nie).
pub fn read_seen(app_data: &Path) -> Option<String> {
    let text = std::fs::read_to_string(seen_file(app_data)).ok()?;
    let version = text.trim();
    version_parts(version).map(|_| version.to_string())
}

/// Hält fest, dass die Neuigkeiten bis `version` gelesen sind.
pub fn mark_seen(app_data: &Path, version: &str) -> Result<(), String> {
    version_parts(version).ok_or("Das ist keine Fassung.")?;
    std::fs::create_dir_all(app_data).map_err(|e| format!("Der Ordner für die Einstellungen lässt sich nicht anlegen: {e}"))?;
    crate::store::write_atomic(&seen_file(app_data), format!("{version}\n").as_bytes()).map_err(|e| format!("Der Merkzettel lässt sich nicht schreiben: {e}"))
}

// ------------------------------------------------------------------------------------- Arch Linux

/// Eine Meldung von Arch Linux.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArchItem {
    pub title: String,
    /// `TT.MM.JJJJ`
    pub date: String,
    /// `https://archlinux.org/news/…`
    pub link: String,
    /// Sekunden seit 1970
    pub when: u64,
}

fn unescape(text: &str) -> String {
    let inner = text.trim();
    let inner = inner.strip_prefix("<![CDATA[").and_then(|t| t.strip_suffix("]]>")).unwrap_or(inner);
    inner.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&apos;", "'").replace("&amp;", "&")
}

fn tag<'a>(block: &'a str, name: &str) -> Option<&'a str> {
    let open = format!("<{name}>");
    let start = block.find(&open)? + open.len();
    let end = block[start..].find(&format!("</{name}>"))? + start;
    Some(&block[start..end])
}

/// `Sat, 12 Dec 2026 08:15:22 +0000` → Sekunden seit 1970 und `12.12.2026`.
fn rfc822(date: &str) -> Option<(u64, String)> {
    let rest = date.split_once(',').map_or(date, |(_, r)| r);
    let mut parts = rest.split_whitespace();
    let day: i64 = parts.next()?.parse().ok()?;
    let month = 1 + ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"].iter().position(|m| parts.clone().next().is_some_and(|p| p.to_ascii_lowercase().starts_with(m)))? as i64;
    parts.next()?;
    let year: i64 = parts.next()?.parse().ok()?;
    if !(1..=31).contains(&day) || !(2000..=2200).contains(&year) {
        return None;
    }
    let mut clock = parts.next().unwrap_or("00:00:00").split(':').map(|p| p.parse::<i64>().unwrap_or(0));
    let (h, m, s) = (clock.next().unwrap_or(0), clock.next().unwrap_or(0), clock.next().unwrap_or(0));
    let zone = parts.next().unwrap_or("+0000");
    let offset = match (zone.get(0..1), zone.get(1..3).and_then(|v| v.parse::<i64>().ok()), zone.get(3..5).and_then(|v| v.parse::<i64>().ok())) {
        (Some("+"), Some(hh), Some(mm)) => hh * 3600 + mm * 60,
        (Some("-"), Some(hh), Some(mm)) => -(hh * 3600 + mm * 60),
        _ => 0,
    };
    let seconds = crate::layout::days_from_civil(year, month, day) * 86_400 + h * 3600 + m * 60 + s - offset;
    Some((u64::try_from(seconds).ok()?, format!("{day:02}.{month:02}.{year:04}")))
}

/// Liest die Meldungen aus dem RSS von Arch Linux, die neueste zuerst. Eine Meldung ohne Titel, ohne
/// lesbares Datum oder mit einem Verweis, der nicht auf die Neuigkeiten von archlinux.org zeigt, fällt weg.
pub fn parse_feed(xml: &str) -> Vec<ArchItem> {
    let mut items: Vec<ArchItem> = xml
        .split("<item>")
        .skip(1)
        .take(40)
        .filter_map(|chunk| {
            let block = &chunk[..chunk.find("</item>")?];
            let title = tidy(&unescape(tag(block, "title")?), MAX_TITLE);
            let link = unescape(tag(block, "link")?);
            let (when, date) = rfc822(tag(block, "pubDate")?)?;
            let path = link.strip_prefix(ARCH_LINK)?;
            let plain = !path.is_empty() && path.len() <= 160 && path.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'/' | b'.')) && !path.contains("..");
            (plain && !title.is_empty()).then_some(ArchItem { title, date, link, when })
        })
        .collect();
    items.sort_by_key(|i| std::cmp::Reverse(i.when));
    items
}

/// Die Meldungen seit dem letzten vollständigen Update (`last_upgrade`, Sekunden seit 1970; 0: unbekannt –
/// dann die der letzten 30 Tage). Höchstens fünf.
pub fn since(items: &[ArchItem], last_upgrade: u64, now: u64) -> Vec<ArchItem> {
    let from = if last_upgrade > 0 { last_upgrade } else { now.saturating_sub(ARCH_FALLBACK_DAYS * 86_400) };
    items.iter().filter(|i| i.when > from).take(MAX_ARCH).cloned().collect()
}

/// Holt die Meldungen von Arch Linux.
pub fn fetch_arch(runner: &mut dyn Runner) -> Result<Vec<ArchItem>, String> {
    let xml = fetch(runner, ARCH_FEED, "1048576", "Die Meldungen von Arch Linux")?;
    if !xml.contains("<rss") && !xml.contains("<channel>") {
        return Err("Die Meldungen von Arch Linux sind nicht lesbar.".into());
    }
    Ok(parse_feed(&xml))
}

// ------------------------------------------------------------------------------------------ Verlauf

/// Ein Paketvorgang aus dem Protokoll von pacman.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Past {
    /// Sekunden seit 1970 (0: das Protokoll nennt keine Zeitzone)
    pub when: u64,
    /// „TT.MM.JJJJ, HH:MM“
    pub date: String,
    /// vollständiges Update (`pacman -Syu`)?
    pub full: bool,
    pub upgraded: usize,
    pub installed: usize,
    pub removed: usize,
    /// die Pakete, die man am ehesten wiedererkennt: MikOS, Kernel, Plasma – höchstens vier, mit Fassungen
    pub notable: Vec<String>,
    /// Nummer des Snapshots davor (0: keiner gefunden)
    pub snapshot: u64,
}

fn notable_rank(name: &str) -> Option<u8> {
    match name {
        "mikos-cockpit" => Some(0),
        n if n.starts_with("mikos-") => Some(1),
        "linux" | "linux-lts" | "linux-lqx" => Some(2),
        "plasma-desktop" | "plasma-workspace" | "mesa" | "limine" | "systemd" | "linux-firmware" => Some(3),
        _ => None,
    }
}

/// Liest die letzten Paketvorgänge aus dem Protokoll, den jüngsten zuerst, höchstens `limit`.
/// Ein Vorgang ohne ein einziges geändertes Paket zählt nicht.
pub fn history(log: &str, limit: usize) -> Vec<Past> {
    let mut all: Vec<Past> = Vec::new();
    let mut open: Option<(Past, Vec<(u8, String)>)> = None;
    let mut full = false;
    for line in log.lines() {
        let Some(rest) = line.strip_prefix('[') else { continue };
        let Some((stamp, message)) = rest.split_once("] ") else { continue };
        if message.starts_with("[PACMAN] Running ") {
            full = false;
        } else if message == "[PACMAN] starting full system upgrade" {
            full = true;
        } else if message == "[ALPM] transaction started" {
            if let Some(s) = crate::system::parse_stamp(stamp) {
                open = Some((Past { when: s.seconds.unwrap_or(0), date: s.text, full, ..Past::default() }, Vec::new()));
            }
        } else if let Some((past, notable)) = open.as_mut() {
            if message == "[ALPM] transaction completed" {
                if let Some((mut past, mut notable)) = open.take() {
                    notable.sort();
                    past.notable = notable.into_iter().take(4).map(|(_, text)| text).collect();
                    if past.upgraded + past.installed + past.removed > 0 {
                        all.push(past);
                    }
                }
            } else if let Some(detail) = message.strip_prefix("[ALPM] upgraded ") {
                past.upgraded += 1;
                if let Some((name, versions)) = detail.split_once(" (") {
                    if let (Some(rank), Some((from, to))) = (notable_rank(name), versions.trim_end_matches(')').split_once(" -> ")) {
                        notable.push((rank, format!("{} {} → {}", tidy(name, 60), tidy(from, 40), tidy(to, 40))));
                    }
                }
            } else if message.starts_with("[ALPM] installed ") {
                past.installed += 1;
            } else if message.starts_with("[ALPM] removed ") {
                past.removed += 1;
            }
        }
    }
    all.reverse();
    all.truncate(limit);
    all
}

/// Liest das Ende des Protokolls von pacman (wie die Update-Seite) und daraus den Verlauf.
pub fn read_history(log: &Path, limit: usize) -> Vec<Past> {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut file) = std::fs::File::open(log) else { return Vec::new() };
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    let tail = crate::system::LOG_TAIL;
    if len > tail && file.seek(SeekFrom::Start(len - tail)).is_err() {
        return Vec::new();
    }
    let mut bytes = Vec::new();
    if file.take(tail).read_to_end(&mut bytes).is_err() {
        return Vec::new();
    }
    history(&String::from_utf8_lossy(&bytes), limit)
}

/// „TT.MM.JJJJ, HH:MM“ → Minuten seit einem festen Tag (zum Vergleichen innerhalb derselben Ortszeit).
fn minutes(date: &str) -> Option<i64> {
    let num = |from: usize, len: usize| date.get(from..from + len)?.parse::<i64>().ok();
    Some(crate::layout::days_from_civil(num(6, 4)?, num(3, 2)?, num(0, 2)?) * 1440 + num(12, 2)? * 60 + num(15, 2)?)
}

/// Ordnet jedem Vorgang den Snapshot zu, der unmittelbar davor entstand: einen „pre“-Snapshot (snap-pac)
/// oder einen einzelnen von MikOS Cockpit, höchstens zwei Minuten vor Beginn des Vorgangs.
pub fn attach_snapshots(history: &mut [Past], snapshots: &[Snapshot]) {
    let candidates: Vec<(i64, u64)> = snapshots.iter().filter(|s| s.kind == "pre" || s.kind == "single").filter_map(|s| Some((minutes(&s.date)?, s.number))).collect();
    for past in history.iter_mut() {
        let Some(at) = minutes(&past.date) else { continue };
        past.snapshot = candidates.iter().filter(|(m, _)| (0..=2).contains(&(at - m))).max_by_key(|(m, n)| (*m, *n)).map_or(0, |(_, n)| *n);
    }
}

// ------------------------------------------------------------------------------- für die Oberfläche

/// Alles, was die Oberfläche zu „Was ist neu“ zeigt.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    /// die laufende Fassung von MikOS Cockpit
    pub current: String,
    /// Einträge, die noch nicht als gelesen gelten (aus dem Programm selbst)
    pub fresh: Vec<Entry>,
    /// die letzten Paketvorgänge, jüngster zuerst
    pub history: Vec<Past>,
    /// was ein anstehendes Update an MikOS bringt (nach der Update-Suche)
    pub upcoming: Vec<Entry>,
    /// Meldungen von Arch Linux seit dem letzten vollständigen Update (nach der Update-Suche)
    pub arch: Vec<ArchItem>,
    /// wurde gesucht?
    pub searched: bool,
    /// warum ein Teil der Suche nichts ergab (leer: alles gelesen)
    pub note: String,
}

/// So viele Vorgänge zeigt der Verlauf.
pub const HISTORY: usize = 12;

/// Der Teil, der ohne Netz auskommt: Ungelesenes und der Verlauf.
pub fn local_view(places: &crate::system::Places, app_data: &Path, snapshots: &[Snapshot], current: &str) -> View {
    let mut history = read_history(&places.at("/var/log/pacman.log"), HISTORY);
    attach_snapshots(&mut history, snapshots);
    View { current: current.to_string(), fresh: unseen(&local(), read_seen(app_data).as_deref(), current), history, ..View::default() }
}

/// Das Ergebnis der Suche im Netz: was das anstehende Update bringt und was Arch Linux meldet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    pub upcoming: Vec<Entry>,
    pub arch: Vec<ArchItem>,
    pub note: String,
}

/// Fragt nach den Meldungen von Arch Linux; die Neuigkeiten zu MikOS nur, wenn ein Paket von MikOS
/// unter den anstehenden Updates ist. Ein Fehler ist ein Satz in `note`, kein Abbruch.
pub fn search(runner: &mut dyn Runner, pending: &[Pending], current: &str, last_upgrade: u64, now: u64) -> Found {
    let mut found = Found::default();
    let mut notes = Vec::new();
    if pending.iter().any(|p| p.kind == "paket") {
        match fetch_arch(runner) {
            Ok(items) => found.arch = since(&items, last_upgrade, now),
            Err(e) => notes.push(e),
        }
    }
    if touches_mikos(pending) {
        match (cockpit_target(pending), fetch_remote(runner)) {
            (Some(upto), Ok(entries)) => found.upcoming = between(&entries, current, &upto),
            (None, Ok(_)) => {}
            (_, Err(e)) => notes.push(e),
        }
    }
    found.note = notes.join(" ");
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::{Output, RecordingRunner};

    fn entry(version: &str) -> Entry {
        Entry { version: version.into(), date: "2026-12-17".into(), title: format!("Fassung {version}"), points: vec!["Punkt".into()] }
    }

    #[test]
    fn die_mitgelieferten_neuigkeiten_sind_lesbar_und_nennen_die_laufende_fassung() {
        let entries = local();
        assert!(!entries.is_empty());
        // „Prüfen“ verlässt sich darauf: Zu jeder Fassung gehört ein Eintrag.
        assert_eq!(entries[0].version, env!("CARGO_PKG_VERSION"), "data/neuigkeiten.json braucht einen Eintrag für die laufende Fassung");
        assert_eq!(serde_json::from_str::<Vec<Entry>>(LOCAL).map(|v| v.len()).ok(), Some(entries.len()), "kein Eintrag der Datei fällt beim Lesen weg");
        for pair in entries.windows(2) {
            assert_eq!(compare(&pair[0].version, &pair[1].version), Ordering::Greater);
        }
    }

    #[test]
    fn fassungen_werden_als_zahlen_verglichen() {
        assert_eq!(compare("0.36.0", "0.35.10"), Ordering::Greater);
        assert_eq!(compare("0.35.10", "0.35.9"), Ordering::Greater);
        assert_eq!(compare("0.35.6", "0.35.6"), Ordering::Equal);
        assert_eq!(version_parts("0.36.0-1"), None);
        assert_eq!(version_parts(""), None);
        assert_eq!(version_parts("1..2"), None);
    }

    #[test]
    fn unlesbares_und_uebergrosses_faellt_weg() {
        assert!(parse("kein json").is_empty());
        let long = "x".repeat(900);
        let text = format!(
            r#"[{{"version":"1.2","datum":"2026-01-02","titel":"  Gut\n\u0007 so ","punkte":["a","","{long}"]}},
                {{"version":"böse","datum":"2026-01-02","titel":"t","punkte":["a"]}},
                {{"version":"1.3","datum":"morgen","titel":"t","punkte":["a"]}},
                {{"version":"1.4","datum":"2026-01-02","titel":"","punkte":["a"]}},
                {{"version":"1.5","datum":"2026-01-02","titel":"t","punkte":[]}},
                {{"version":"1.2","datum":"2026-01-03","titel":"doppelt","punkte":["a"]}}]"#
        );
        let entries = parse(&text);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].title, "Gut so");
        assert_eq!(entries[0].points.len(), 2, "der leere Punkt fällt weg");
        assert_eq!(entries[0].points[1].chars().count(), MAX_POINT);
        assert!(entries[0].points[1].ends_with('…'));
    }

    #[test]
    fn was_ein_update_bringt_und_was_noch_ungelesen_ist() {
        let entries = vec![entry("0.37.0"), entry("0.36.1"), entry("0.36.0"), entry("0.35.6")];
        let v = |list: Vec<Entry>| list.into_iter().map(|e| e.version).collect::<Vec<_>>();
        assert_eq!(v(between(&entries, "0.35.6", "0.36.1")), ["0.36.1", "0.36.0"]);
        assert!(between(&entries, "0.37.0", "0.37.0").is_empty());
        // gelesen bis 0.35.6, es läuft 0.36.1: zwei neue; 0.37.0 ist noch nicht installiert
        assert_eq!(v(unseen(&entries, Some("0.35.6"), "0.36.1")), ["0.36.1", "0.36.0"]);
        assert!(unseen(&entries, Some("0.36.1"), "0.36.1").is_empty());
        // ohne Merkzettel nur der Eintrag der laufenden Fassung
        assert_eq!(v(unseen(&entries, None, "0.36.0")), ["0.36.0"]);
        assert!(unseen(&entries, None, "0.36.5").is_empty());
    }

    #[test]
    fn die_fassung_eines_anstehenden_cockpit_updates() {
        let p = |name: &str, to: &str, kind: &str| Pending { name: name.into(), to: to.into(), kind: kind.into(), ..Pending::default() };
        assert_eq!(cockpit_target(&[p("mesa", "2-1", "paket"), p("mikos-cockpit", "0.36.0.r150-1", "paket")]).as_deref(), Some("0.36.0"));
        assert_eq!(cockpit_target(&[p("mikos-cockpit", "0.36.0-2", "paket")]).as_deref(), Some("0.36.0"));
        assert_eq!(cockpit_target(&[p("mikos-cockpit", "x", "paket")]), None);
        assert_eq!(cockpit_target(&[p("mikos-cockpit", "0.36.0", "flatpak")]), None);
        assert!(touches_mikos(&[p("mikos-symbole", "r14-1", "paket")]));
        assert!(!touches_mikos(&[p("mesa", "2-1", "paket")]));
    }

    #[test]
    fn merkzettel_gelesen() {
        let dir = std::env::temp_dir().join(format!("mikos-news-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(read_seen(&dir), None);
        mark_seen(&dir, "0.36.0").unwrap();
        assert_eq!(read_seen(&dir).as_deref(), Some("0.36.0"));
        assert!(mark_seen(&dir, "../x").is_err());
        std::fs::write(seen_file(&dir), "kaputt\n").unwrap();
        assert_eq!(read_seen(&dir), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    const FEED: &str = r#"<?xml version="1.0"?><rss version="2.0"><channel><title>Arch Linux: Recent news updates</title>
<item><title>Plasma 6.6 needs manual intervention &amp; a reboot</title><link>https://archlinux.org/news/plasma-66-manual-intervention/</link>
<description>&lt;p&gt;Text&lt;/p&gt;</description><pubDate>Sat, 12 Dec 2026 08:15:22 +0000</pubDate></item>
<item><title><![CDATA[linux-firmware: split packages]]></title><link>https://archlinux.org/news/linux-firmware-split/</link><pubDate>Tue, 01 Dec 2026 10:00:00 +0100</pubDate></item>
<item><title>Fremder Verweis</title><link>https://example.org/news/x/</link><pubDate>Mon, 14 Dec 2026 10:00:00 +0000</pubDate></item>
<item><title>Punkte im Pfad</title><link>https://archlinux.org/news/../admin/</link><pubDate>Mon, 14 Dec 2026 10:00:00 +0000</pubDate></item>
<item><title>Ohne Datum</title><link>https://archlinux.org/news/ohne/</link><pubDate>irgendwann</pubDate></item>
</channel></rss>"#;

    #[test]
    fn meldungen_von_arch_linux() {
        let items = parse_feed(FEED);
        assert_eq!(items.len(), 2, "fremde Verweise und Unlesbares fallen weg: {items:?}");
        assert_eq!(items[0].title, "Plasma 6.6 needs manual intervention & a reboot");
        assert_eq!(items[0].date, "12.12.2026");
        assert_eq!(items[0].link, "https://archlinux.org/news/plasma-66-manual-intervention/");
        assert_eq!(items[0].when, 1_797_063_322);
        assert_eq!(items[1].title, "linux-firmware: split packages");
        assert_eq!(items[1].when, 1_796_115_600, "Zeitzone +0100 wird abgezogen");
        // seit dem letzten Update am 05.12.: nur die vom 12.12.
        let last = 1_796_500_000;
        assert_eq!(since(&items, last, 1_797_500_000).len(), 1);
        assert_eq!(since(&items, items[0].when, 1_797_500_000).len(), 0);
        // ohne bekanntes Update: die der letzten 30 Tage
        assert_eq!(since(&items, 0, 1_797_500_000).len(), 2);
        assert_eq!(since(&items, 0, items[0].when + 40 * 86_400).len(), 0);
    }

    /// Antwortet auf jeden Aufruf mit derselben Ausgabe und merkt sich den letzten Aufruf.
    struct Antwort {
        code: i32,
        text: String,
        letzter: String,
    }

    impl Runner for Antwort {
        fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
            self.letzter = format!("{program} {}", args.join(" "));
            Ok(Output { code: self.code, text: self.text.clone() })
        }
    }

    fn antwort(code: i32, text: &str) -> Antwort {
        Antwort { code, text: text.into(), letzter: String::new() }
    }

    #[test]
    fn abrufe_gehen_nur_ueber_https_und_melden_fehler_in_worten() {
        let mut runner = antwort(0, FEED);
        assert_eq!(fetch_arch(&mut runner).unwrap().len(), 2);
        let call = &runner.letzter;
        assert!(call.starts_with("curl ") && call.contains("--proto =https") && call.contains("--proto-redir =https") && call.ends_with(&format!("-- {ARCH_FEED}")), "{call}");
        let error = fetch_arch(&mut antwort(6, "curl: (6) Could not resolve host: archlinux.org")).unwrap_err();
        assert!(error.starts_with("Die Meldungen von Arch Linux ließen sich nicht laden") && error.contains("Could not resolve host"), "{error}");
        assert!(fetch_arch(&mut antwort(0, "<html>Wartung</html>")).is_err());
        let mut runner = antwort(0, LOCAL);
        assert_eq!(fetch_remote(&mut runner).unwrap().len(), local().len());
        assert!(runner.letzter.ends_with(&format!("-- {REMOTE_URL}")));
        assert!(fetch_remote(&mut antwort(0, "404: Not Found")).is_err());
        let mut fehlt = RecordingRunner { missing: vec!["curl".into()], ..RecordingRunner::default() };
        assert!(fetch_remote(&mut fehlt).unwrap_err().starts_with("curl fehlt"));
    }

    #[test]
    fn die_suche_fragt_nur_wenn_es_etwas_zu_aktualisieren_gibt() {
        let p = |name: &str, to: &str, kind: &str| Pending { name: name.into(), to: to.into(), kind: kind.into(), ..Pending::default() };
        // nichts steht aus, oder nur Flatpak: kein Abruf
        let mut runner = RecordingRunner::default();
        assert_eq!(search(&mut runner, &[], "0.36.0", 0, 0), Found::default());
        assert_eq!(search(&mut runner, &[p("org.x.App", "", "flatpak")], "0.36.0", 0, 0), Found::default());
        assert!(runner.calls.is_empty());
        // Pakete ohne MikOS: nur Arch wird gefragt
        let mut runner = RecordingRunner::default();
        search(&mut runner, &[p("mesa", "2-1", "paket")], "0.36.0", 0, 0);
        assert_eq!(runner.calls.len(), 1);
        assert_eq!(runner.calls[0].last().map(String::as_str), Some(ARCH_FEED));
        // mit MikOS: beide; kein Netz ist ein Satz, kein Abbruch
        let mut runner = RecordingRunner { failing: vec![("curl".into(), "curl: (6) Could not resolve host".into())], ..RecordingRunner::default() };
        let found = search(&mut runner, &[p("mikos-cockpit", "0.37.0.r160-1", "paket")], "0.36.0", 0, 0);
        assert_eq!(runner.calls.len(), 2);
        assert!(found.note.contains("Arch Linux") && found.note.contains("MikOS"), "{}", found.note);
    }

    const LOG: &str = "[2026-12-09T20:15:30+0100] [PACMAN] Running 'pacman --noconfirm --noprogressbar -Syu'
[2026-12-09T20:15:31+0100] [PACMAN] starting full system upgrade
[2026-12-09T20:15:40+0100] [ALPM] running '00-snapper-pre.hook'...
[2026-12-09T20:15:41+0100] [ALPM] transaction started
[2026-12-09T20:15:50+0100] [ALPM] upgraded mesa (1:25.3.1-1 -> 1:25.3.2-1)
[2026-12-09T20:15:51+0100] [ALPM] upgraded mikos-cockpit (0.35.5.r146-1 -> 0.35.6.r148-1)
[2026-12-09T20:15:52+0100] [ALPM] upgraded linux (6.18.1.arch1-1 -> 6.18.2.arch1-1)
[2026-12-09T20:15:53+0100] [ALPM] upgraded zlib (1-1 -> 2-1)
[2026-12-09T20:15:54+0100] [ALPM] installed neu (1-1)
[2026-12-09T20:16:00+0100] [ALPM] transaction completed
[2026-12-10T09:00:00+0100] [PACMAN] Running 'pacman --noconfirm -S --needed gimp'
[2026-12-10T09:00:02+0100] [ALPM] transaction started
[2026-12-10T09:00:05+0100] [ALPM] installed gimp (3.0-1)
[2026-12-10T09:00:06+0100] [ALPM] installed babl (0.1-1)
[2026-12-10T09:00:09+0100] [ALPM] transaction completed
[2026-12-10T10:00:00+0100] [PACMAN] Running 'pacman -Rns babl'
[2026-12-10T10:00:01+0100] [ALPM] transaction started
[2026-12-10T10:00:02+0100] [ALPM] removed babl (0.1-1)
[2026-12-10T10:00:03+0100] [ALPM] transaction completed
[2026-12-10T11:00:01+0100] [ALPM] transaction started
[2026-12-10T11:00:03+0100] [ALPM] transaction completed
[2026-12-10T12:00:01+0100] [ALPM] transaction started
[2026-12-10T12:00:02+0100] [ALPM] upgraded abgebrochen (1 -> 2)
";

    #[test]
    fn verlauf_aus_dem_protokoll() {
        let all = history(LOG, 10);
        assert_eq!(all.len(), 3, "der leere und der nicht abgeschlossene Vorgang zählen nicht: {all:?}");
        assert_eq!((all[0].date.as_str(), all[0].removed, all[0].full), ("10.12.2026, 10:00", 1, false));
        assert_eq!((all[1].date.as_str(), all[1].installed, all[1].full), ("10.12.2026, 09:00", 2, false));
        let update = &all[2];
        assert_eq!((update.date.as_str(), update.full, update.upgraded, update.installed), ("09.12.2026, 20:15", true, 4, 1));
        assert_eq!(update.when, 1_796_843_741);
        assert_eq!(update.notable, ["mikos-cockpit 0.35.5.r146-1 → 0.35.6.r148-1", "linux 6.18.1.arch1-1 → 6.18.2.arch1-1", "mesa 1:25.3.1-1 → 1:25.3.2-1"]);
        assert_eq!(history(LOG, 1).len(), 1);
        assert!(history("", 5).is_empty());
    }

    #[test]
    fn snapshot_davor() {
        let snap = |number: u64, kind: &str, date: &str| Snapshot { number, kind: kind.into(), date: date.into(), ..Snapshot::default() };
        let snapshots = [
            snap(40, "post", "09.12.2026, 20:16"),
            snap(39, "pre", "09.12.2026, 20:15"),
            snap(38, "single", "09.12.2026, 20:14"),
            snap(37, "pre", "09.12.2026, 19:00"),
            snap(50, "single", "10.12.2026, 09:01"),
        ];
        let mut all = history(LOG, 10);
        attach_snapshots(&mut all, &snapshots);
        assert_eq!(all[2].snapshot, 39, "der jüngste Snapshot kurz vor dem Update");
        assert_eq!(all[1].snapshot, 0, "ein Snapshot danach zählt nicht");
        assert_eq!(all[0].snapshot, 0);
    }
}
