//! Firmware-Updates über `fwupd` (Paket `fwupd`, kommt mit mikos-desktop): UEFI/BIOS, SSDs, Docks,
//! Eingabegeräte – was der Hersteller beim Linux Vendor Firmware Service bereitstellt.
//!
//! - Suchen: `fwupdmgr refresh` (lädt die Liste der Hersteller, braucht das Netz) und
//!   `fwupdmgr get-updates --json`. Beides läuft ohne Verwalterrechte und ändert nichts.
//! - Einspielen: `fwupdmgr update` – fester Befehl ohne Angaben von außen. Die Rechte prüft fwupd
//!   selbst (eigene Polkit-Abfrage); einen Snapshot gibt es nicht, weil Firmware nicht im
//!   Dateisystem liegt. Viele Updates werden erst beim nächsten Neustart geschrieben.
//! - Danach: `fwupdmgr get-history --json` sagt je Gerät, was daraus wurde (eingespielt, für den
//!   Neustart vorgemerkt, gescheitert). Liest nur.
//!
//! Fehlt `fwupdmgr`, wird nichts gestartet.
//!
//! Das Ergebnis der letzten gelungenen Suche wird gemerkt ([`Saved`], seit 0.38.4), damit die Startseite nach
//! einem Neustart nicht wieder „Nicht geprüft“ zeigt.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::run::Runner;
use crate::system::{first_line, Outcome, Places};

/// Ein Gerät, für das es neuere Firmware gibt.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Update {
    /// Kennung des Geräts bei fwupd (leer, wenn fwupd keine nennt)
    pub id: String,
    /// Name des Geräts („System Firmware“, „WD Blue SN580“ …)
    pub name: String,
    pub vendor: String,
    /// installierte Fassung
    pub from: String,
    /// neueste angebotene Fassung
    pub to: String,
    /// was der Hersteller dazu schreibt (eine Zeile), leer wenn nichts
    pub summary: String,
}

/// Ist `fwupdmgr` da?
pub fn available(places: &Places) -> bool {
    places.at("/usr/bin/fwupdmgr").is_file()
}

fn text_of(v: &serde_json::Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or("").trim().to_string()
}

/// Liest die Ausgabe von `fwupdmgr get-updates --json`: Geräte mit mindestens einem Release.
pub fn parse(json: &str) -> Result<Vec<Update>, String> {
    let v: serde_json::Value = serde_json::from_str(json.trim()).map_err(|e| format!("unerwartete Ausgabe von fwupdmgr ({e})"))?;
    let devices = v.get("Devices").and_then(|d| d.as_array()).cloned().unwrap_or_default();
    let mut out = Vec::new();
    for d in &devices {
        let Some(release) = d.get("Releases").and_then(|r| r.as_array()).and_then(|r| r.first()) else { continue };
        let to = text_of(release, "Version");
        if to.is_empty() {
            continue;
        }
        let name = text_of(d, "Name");
        out.push(Update {
            id: text_of(d, "DeviceId"),
            name: if name.is_empty() { "Unbenanntes Gerät".to_string() } else { name },
            vendor: text_of(d, "Vendor"),
            from: text_of(d, "Version"),
            to,
            summary: text_of(release, "Summary").lines().next().unwrap_or("").to_string(),
        });
    }
    Ok(out)
}

/// Sucht nach Firmware-Updates. `Ok(None)`: `fwupdmgr` ist nicht installiert.
pub fn check(runner: &mut dyn Runner, places: &Places) -> Result<Option<Vec<Update>>, String> {
    if !available(places) {
        return Ok(None);
    }
    // Liste der Hersteller auffrischen. Rückgabe 2 heißt bei fwupdmgr „nichts zu tun“ (die Liste ist frisch);
    // scheitert das Laden, gilt die vorhandene Liste weiter – erst die Abfrage entscheidet.
    let refreshed = runner.run("fwupdmgr", &["refresh".to_string()]);
    let out = runner.run("fwupdmgr", &["get-updates".to_string(), "--json".to_string()]).map_err(|e| format!("Die Suche nach Firmware-Updates ging nicht: {e}"))?;
    match out.code {
        0 => parse(&out.text).map(Some).map_err(|e| format!("Die Suche nach Firmware-Updates ging nicht: {e}")),
        // nichts zu tun: kein Gerät mit Update (oder gar kein Gerät, das fwupd kennt)
        2 => Ok(Some(Vec::new())),
        _ => {
            // mit --json steht die Meldung unter Error.Message; sonst gilt die erste Zeile der Ausgabe
            let message = serde_json::from_str::<serde_json::Value>(out.text.trim())
                .ok()
                .and_then(|v| v.get("Error").and_then(|e| e.get("Message")).and_then(|m| m.as_str()).map(str::to_string))
                .filter(|m| !m.trim().is_empty());
            // „Kein Gerät lässt sich aktualisieren“ ist kein Fehler der Suche (Rechner ohne unterstützte Geräte, VM)
            let nothing = |m: &str| { let m = m.to_lowercase(); m.contains("no updatable devices") || m.contains("no updates available") || m.contains("no upgrades for") };
            if message.as_deref().is_some_and(nothing) || nothing(&out.text) {
                return Ok(Some(Vec::new()));
            }
            let why = match (message, &refreshed) {
                (Some(m), _) => first_line(&m),
                (None, _) if !out.text.trim().is_empty() && !out.text.trim_start().starts_with('{') => first_line(&out.text),
                (None, Ok(r)) if r.code != 0 && r.code != 2 => first_line(&r.text),
                _ => format!("fwupdmgr meldet einen Fehler (Rückgabe {})", out.code),
            };
            Err(format!("Die Suche nach Firmware-Updates ging nicht: {why}"))
        }
    }
}

/// Das Ergebnis der letzten gelungenen Suche – für die Zeit nach dem Schließen des Fensters und nach einem
/// Neustart (seit 0.38.4). Vorher stand das Ergebnis nur im Fenster; nach jedem Start zeigte die Startseite
/// „Nicht geprüft“, obwohl kurz zuvor gesucht worden war.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saved {
    /// Zeitpunkt der Suche (Sekunden seit 1970)
    pub when: u64,
    /// was dabei offen war (leer: alles auf dem neuesten Stand)
    pub updates: Vec<Update>,
}

/// So lange gilt ein gemerktes Ergebnis höchstens. Hersteller stellen Firmware selten bereit; die Oberfläche
/// nennt den Zeitpunkt der Suche dazu.
pub const SAVED_MAX_AGE: u64 = 7 * 24 * 3600;

/// Wo das Ergebnis liegt: bei den Daten von MikOS Cockpit im Benutzerordner.
pub fn saved_file(app_data: &Path) -> PathBuf {
    app_data.join("firmware-stand.json")
}

/// Merkt sich das Ergebnis einer gelungenen Suche.
pub fn save(app_data: &Path, updates: &[Update], now: u64) -> Result<(), String> {
    std::fs::create_dir_all(app_data).map_err(|e| e.to_string())?;
    crate::store::write_json(&saved_file(app_data), &Saved { when: now, updates: updates.to_vec() })
}

/// Das gemerkte Ergebnis, wenn es noch gilt: nicht älter als [`SAVED_MAX_AGE`] und nicht aus der Zukunft. Standen
/// Updates aus und der Rechner ist seitdem neu gestartet (`booted_at`, 0: unbekannt), gilt es nicht mehr – viele
/// Firmware-Updates werden erst beim Neustart geschrieben, die Liste könnte also Erledigtes nennen.
pub fn load_saved(app_data: &Path, now: u64, booted_at: u64) -> Option<Saved> {
    let saved: Saved = crate::store::read_json(&saved_file(app_data))?;
    let fresh = saved.when <= now + 120 && now.saturating_sub(saved.when) <= SAVED_MAX_AGE;
    let overtaken = !saved.updates.is_empty() && booted_at > saved.when;
    (fresh && !overtaken).then_some(saved)
}

/// Wann der Rechner gestartet ist (Zeile `btime` in `/proc/stat`); 0, wenn es sich nicht lesen lässt.
pub fn booted_at(places: &Places) -> u64 {
    std::fs::read_to_string(places.at("/proc/stat"))
        .ok()
        .and_then(|text| text.lines().find_map(|l| l.strip_prefix("btime ").and_then(|v| v.trim().parse().ok())))
        .unwrap_or(0)
}

/// Das gemerkte Ergebnis für dieses System; nichts, wenn `fwupdmgr` fehlt.
pub fn saved_for(places: &Places, app_data: &Path, now: u64) -> Option<Saved> {
    if !available(places) {
        return None;
    }
    load_saved(app_data, now, booted_at(places))
}

/// Als JSON für die Oberfläche.
pub fn to_json(list: &[Update]) -> String {
    serde_json::to_string(list).unwrap_or_else(|_| "[]".to_string())
}

/// Text für die Konsole (`mikos-cockpit --firmware`).
pub fn text(found: &Result<Option<Vec<Update>>, String>) -> String {
    match found {
        Err(e) => e.clone(),
        Ok(None) => "Firmware: fwupdmgr ist nicht installiert (Paket fwupd).".to_string(),
        Ok(Some(list)) if list.is_empty() => "Firmware: auf dem neuesten Stand (oder kein Gerät, das der Hersteller über fwupd versorgt).".to_string(),
        Ok(Some(list)) => {
            let mut out = format!("Firmware: {} {}\n", list.len(), if list.len() == 1 { "Update" } else { "Updates" });
            for u in list {
                out += &format!("  {}  {} → {}\n", u.name, if u.from.is_empty() { "?" } else { &u.from }, u.to);
            }
            out.trim_end().to_string()
        }
    }
}

/// Was aus einem angebotenen Update geworden ist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fate {
    /// geschrieben
    Installed,
    /// vorgemerkt; geschrieben wird beim nächsten Neustart
    AfterReboot,
    Failed,
    /// fwupd nennt zu diesem Gerät und dieser Fassung kein Ergebnis
    Unknown,
}

/// Ein Gerät nach dem Einspielen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    pub update: Update,
    pub fate: Fate,
    /// bei `Failed`: der Grund, den fwupd nennt (eine Zeile; leer, wenn keiner)
    pub error: String,
}

/// Der Zustand eines Updates im Verlauf von fwupd: heute ein Wort, in älteren Fassungen eine Zahl
/// (1 pending, 2 success, 3 failed, 4 needs-reboot, 5 failed-transient).
fn fate_of(device: &serde_json::Value) -> Fate {
    let state = device.get("UpdateState");
    let word = state.and_then(|s| s.as_str()).unwrap_or("");
    let number = state.and_then(|s| s.as_u64()).unwrap_or(0);
    match (word, number) {
        ("success", _) | (_, 2) => Fate::Installed,
        ("pending" | "needs-reboot", _) | (_, 1 | 4) => Fate::AfterReboot,
        ("failed" | "failed-transient", _) | (_, 3 | 5) => Fate::Failed,
        _ => Fate::Unknown,
    }
}

/// Ordnet den angebotenen Updates zu, was der Verlauf (`fwupdmgr get-history --json`) über sie sagt.
/// Es zählt nur ein Eintrag zum selben Gerät **und** zur angebotenen Fassung – ein älterer Eintrag
/// (ein früherer Versuch, eine frühere Fassung) sagt über diesen Vorgang nichts. `None`: Der Verlauf
/// ist nicht lesbar.
pub fn results(offered: &[Update], history_json: &str) -> Option<Vec<Applied>> {
    let v: serde_json::Value = serde_json::from_str(history_json.trim()).ok()?;
    let devices = v.get("Devices").and_then(|d| d.as_array())?;
    Some(
        offered
            .iter()
            .map(|u| {
                let entry = devices.iter().rev().find(|d| {
                    let same_device = if u.id.is_empty() { text_of(d, "Name") == u.name } else { text_of(d, "DeviceId") == u.id };
                    let version = d.get("Releases").and_then(|r| r.as_array()).and_then(|r| r.first()).map(|r| text_of(r, "Version")).unwrap_or_default();
                    same_device && version == u.to
                });
                match entry {
                    Some(d) => Applied { update: u.clone(), fate: fate_of(d), error: first_line(&text_of(d, "UpdateError")) },
                    None => Applied { update: u.clone(), fate: Fate::Unknown, error: String::new() },
                }
            })
            .collect(),
    )
}

/// Der Satz zu einem Gerät.
fn line_of(a: &Applied) -> String {
    let what = match a.fate {
        Fate::Installed => "eingespielt".to_string(),
        Fate::AfterReboot => "für den nächsten Neustart vorgemerkt".to_string(),
        Fate::Failed if a.error.is_empty() => "gescheitert".to_string(),
        Fate::Failed => format!("gescheitert: {}", a.error),
        Fate::Unknown => "kein Ergebnis gemeldet".to_string(),
    };
    format!("• {}: {} → {} – {what}", a.update.name, if a.update.from.is_empty() { "?" } else { &a.update.from }, a.update.to)
}

const REBOOT: &str = "Starte den Rechner neu – am Netzteil – und schalte ihn dabei nicht aus.";

/// Spielt alle angebotenen Firmware-Updates ein; jede Zeile der Ausgabe geht an `on_line`.
/// `--no-reboot-check`: nicht nachfragen, ob neu gestartet werden soll (es gibt keine Eingabe) –
/// den Neustart macht der Benutzer selbst.
///
/// Das Ergebnis nennt je Gerät, was daraus wurde: Vorher merkt sich die Funktion, was angeboten ist
/// (`get-updates`, ohne das Netz), danach liest sie den Verlauf von fwupd (`get-history`). Ist ein Teil
/// gelungen und ein anderer nicht, ist das „teilweise“ – weder geklappt noch gescheitert. Gibt fwupd
/// keine Auskunft (alte Fassung, unlesbare Ausgabe), entscheidet wie früher die Rückgabe von `fwupdmgr`.
pub fn update(runner: &mut dyn Runner, places: &Places, on_line: &mut dyn FnMut(&str)) -> Outcome {
    if !available(places) {
        return Outcome::Failed("fwupdmgr ist nicht installiert (Paket fwupd).".to_string());
    }
    let json = "--json".to_string();
    let offered = match runner.run("fwupdmgr", &["get-updates".to_string(), json.clone()]) {
        Ok(out) if out.code == 0 => parse(&out.text).unwrap_or_default(),
        _ => Vec::new(),
    };
    let args = ["update".to_string(), "--assume-yes".to_string(), "--no-reboot-check".to_string()];
    let mut last = String::new();
    let mut keep = |line: &str| {
        if !line.trim().is_empty() {
            last = line.trim().to_string();
        }
        on_line(line);
    };
    let out = match runner.run_lines("fwupdmgr", &args, &mut keep) {
        Ok(out) => out,
        Err(e) => return Outcome::Failed(format!("fwupdmgr ließ sich nicht starten: {e}")),
    };
    let why = if last.is_empty() { format!("fwupdmgr meldet einen Fehler (Rückgabe {})", out.code) } else { first_line(&last) };
    let applied = match runner.run("fwupdmgr", &["get-history".to_string(), json]) {
        Ok(h) if h.code == 0 => results(&offered, &h.text).unwrap_or_default(),
        _ => Vec::new(),
    };
    // Ohne Auskunft je Gerät – oder wenn fwupd zu keinem der Geräte etwas weiß – bleibt nur die Rückgabe.
    if applied.iter().all(|a| a.fate == Fate::Unknown) {
        return match out.code {
            0 => Outcome::Done(format!("Die Firmware-Updates sind eingespielt oder für den nächsten Neustart vorgemerkt. {REBOOT}")),
            2 => Outcome::Done("Es gab nichts einzuspielen.".to_string()),
            _ => Outcome::Failed(format!("Die Firmware ist unverändert oder nur teilweise aktualisiert: {why}")),
        };
    }
    let lines = applied.iter().map(line_of).collect::<Vec<_>>().join("\n");
    let good = applied.iter().filter(|a| matches!(a.fate, Fate::Installed | Fate::AfterReboot)).count();
    let reboot = if applied.iter().any(|a| a.fate == Fate::AfterReboot) { format!("\n{REBOOT}") } else { String::new() };
    if good == applied.len() {
        Outcome::Done(format!("Firmware aktualisiert:\n{lines}{reboot}"))
    } else if good > 0 {
        Outcome::Partial(format!("Nicht alle Firmware-Updates sind eingespielt:\n{lines}{reboot}"))
    } else {
        // nichts gelungen: dazu, woran fwupdmgr zuletzt gescheitert ist (wenn es etwas gesagt hat)
        let more = if out.code != 0 && out.code != 2 { format!("\n{why}") } else { String::new() };
        Outcome::Failed(format!("Die Firmware ist unverändert:\n{lines}{more}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn das_gemerkte_ergebnis_gilt_eine_woche_und_offenes_nur_bis_zum_neustart() {
        let dir = std::env::temp_dir().join(format!("mikos-firmware-stand-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(load_saved(&dir, 1000, 0), None, "ohne Datei nichts");
        // nichts offen: gilt auch nach einem Neustart
        save(&dir, &[], 10_000).unwrap();
        assert_eq!(load_saved(&dir, 10_500, 0), Some(Saved { when: 10_000, updates: vec![] }));
        assert!(load_saved(&dir, 10_500, 10_400).is_some(), "Neustart nach der Suche, nichts offen");
        assert!(load_saved(&dir, 10_000 + SAVED_MAX_AGE, 0).is_some());
        assert_eq!(load_saved(&dir, 10_000 + SAVED_MAX_AGE + 1, 0), None, "zu alt");
        assert_eq!(load_saved(&dir, 9_000, 0), None, "aus der Zukunft");
        // etwas offen: nur, solange der Rechner seitdem nicht neu gestartet ist
        let offen = vec![Update { id: "a".into(), name: "System Firmware".into(), vendor: "HP".into(), from: "1".into(), to: "2".into(), summary: String::new() }];
        save(&dir, &offen, 20_000).unwrap();
        assert_eq!(load_saved(&dir, 20_500, 15_000).map(|s| s.updates), Some(offen.clone()), "vor der Suche gestartet");
        assert_eq!(load_saved(&dir, 20_500, 0).map(|s| s.updates.len()), Some(1), "Startzeit unbekannt");
        assert_eq!(load_saved(&dir, 20_500, 20_100), None, "seit der Suche neu gestartet");
        // eine Datei mit unbekannten oder fehlenden Feldern ist lesbar, Unlesbares zählt nicht
        std::fs::write(saved_file(&dir), r#"{"when":30000,"updates":[{"name":"Dock","to":"7","neu":true}],"mehr":1}"#).unwrap();
        assert_eq!(load_saved(&dir, 30_100, 0).map(|s| (s.updates[0].name.clone(), s.updates[0].from.clone())), Some(("Dock".to_string(), String::new())));
        std::fs::write(saved_file(&dir), "kaputt").unwrap();
        assert_eq!(load_saved(&dir, 30_100, 0), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn startzeit_und_ohne_fwupdmgr_nichts() {
        let root = std::env::temp_dir().join(format!("mikos-firmware-start-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("proc")).unwrap();
        let places = Places::under(&root);
        assert_eq!(booted_at(&places), 0, "ohne Datei");
        std::fs::write(root.join("proc/stat"), "cpu  1 2 3\nintr 5\nbtime 1765990000\nprocesses 7\n").unwrap();
        assert_eq!(booted_at(&places), 1_765_990_000);
        let data = root.join("daten");
        save(&data, &[], 1_765_995_000).unwrap();
        assert_eq!(saved_for(&places, &data, 1_765_996_000), None, "fwupdmgr fehlt");
        std::fs::create_dir_all(root.join("usr/bin")).unwrap();
        std::fs::write(root.join("usr/bin/fwupdmgr"), "").unwrap();
        assert_eq!(saved_for(&places, &data, 1_765_996_000).map(|s| s.when), Some(1_765_995_000));
        let _ = std::fs::remove_dir_all(&root);
    }

    const SAMPLE: &str = r#"{
  "Devices" : [
    {
      "Name" : "System Firmware",
      "DeviceId" : "a45df35ac0e948ee180fe216a5f703f32dda163f",
      "Vendor" : "HP",
      "Version" : "01.05.02",
      "Releases" : [
        { "Version" : "01.06.00", "Summary" : "Firmware for HP EliteBook\nzweite Zeile", "Urgency" : "high" },
        { "Version" : "01.05.03" }
      ]
    },
    { "Name" : "Ohne Angebot", "Version" : "1", "Releases" : [] },
    { "Version" : "3", "Releases" : [ { "Version" : "4" } ] }
  ]
}"#;

    /// Antwortet je Befehl (Anfang der Zeile) mit Rückgabe und Ausgabe; merkt sich die Aufrufe.
    #[derive(Default)]
    struct Fake {
        answers: Vec<(&'static str, i32, &'static str)>,
        calls: Vec<String>,
    }
    impl Runner for Fake {
        fn run(&mut self, program: &str, args: &[String]) -> Result<crate::run::Output, String> {
            let call = std::iter::once(program.to_string()).chain(args.iter().cloned()).collect::<Vec<_>>().join(" ");
            self.calls.push(call.clone());
            match self.answers.iter().find(|(p, ..)| call.starts_with(p)) {
                Some((_, code, text)) => Ok(crate::run::Output { code: *code, text: text.to_string() }),
                None => Err(format!("„{program}“ ist nicht installiert")),
            }
        }
    }

    #[test]
    fn suchen_und_einspielen() {
        let root = std::env::temp_dir().join(format!("mikos-cockpit-firmware-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let places = Places::under(&root);
        // ohne fwupdmgr wird nichts gestartet
        let mut r = Fake::default();
        assert_eq!(check(&mut r, &places), Ok(None));
        assert!(matches!(update(&mut r, &places, &mut |_| {}), Outcome::Failed(_)) && r.calls.is_empty());
        std::fs::create_dir_all(root.join("usr/bin")).unwrap();
        std::fs::write(root.join("usr/bin/fwupdmgr"), "").unwrap();
        // Updates da; die Liste war schon frisch (Rückgabe 2 beim Auffrischen)
        let mut r = Fake { answers: vec![("fwupdmgr refresh", 2, "Metadata is up to date"), ("fwupdmgr get-updates", 0, SAMPLE)], ..Default::default() };
        assert_eq!(check(&mut r, &places).unwrap().unwrap().len(), 2);
        assert_eq!(r.calls, ["fwupdmgr refresh", "fwupdmgr get-updates --json"]);
        // nichts zu tun
        let mut r = Fake { answers: vec![("fwupdmgr refresh", 0, ""), ("fwupdmgr get-updates", 2, "{\"Devices\":[]}")], ..Default::default() };
        assert_eq!(check(&mut r, &places), Ok(Some(Vec::new())));
        // Fehler als JSON, als Text, und ohne Ausgabe (dann zählt, woran das Auffrischen scheiterte)
        let mut r = Fake { answers: vec![("fwupdmgr refresh", 0, ""), ("fwupdmgr get-updates", 1, r#"{ "Error" : { "Domain" : "FwupdError", "Code" : 9, "Message" : "No updatable devices" } }"#)], ..Default::default() };
        assert_eq!(check(&mut r, &places), Ok(Some(Vec::new())), "kein unterstütztes Gerät: nichts zu tun, kein Fehler");
        let mut r = Fake { answers: vec![("fwupdmgr refresh", 0, ""), ("fwupdmgr get-updates", 1, r#"{ "Error" : { "Message" : "Etwas Unerwartetes" } }"#)], ..Default::default() };
        assert_eq!(check(&mut r, &places).unwrap_err(), "Die Suche nach Firmware-Updates ging nicht: Etwas Unerwartetes");
        let mut r = Fake { answers: vec![("fwupdmgr refresh", 1, "x"), ("fwupdmgr get-updates", 1, "Failed to connect to daemon: Could not connect: No such file or directory")], ..Default::default() };
        assert!(check(&mut r, &places).unwrap_err().contains("Der Firmware-Dienst (fwupd) ist nicht erreichbar (Meldung: Failed to connect to daemon"));
        let mut r = Fake { answers: vec![("fwupdmgr refresh", 1, "failed to download: could not resolve host"), ("fwupdmgr get-updates", 1, "")], ..Default::default() };
        assert!(check(&mut r, &places).unwrap_err().contains("ist das Netz da?"));
        // einspielen: fester Befehl, Zeilen kommen an. Ohne Auskunft von fwupd, was aus den Geräten wurde
        // (keine Liste davor, kein Verlauf danach), entscheidet die Rückgabe.
        let mut lines = Vec::new();
        let mut r = Fake { answers: vec![("fwupdmgr update", 0, "Downloading…\nSuccessfully installed firmware")], ..Default::default() };
        assert!(matches!(update(&mut r, &places, &mut |l| lines.push(l.to_string())), Outcome::Done(t) if t.contains("Starte den Rechner neu")));
        assert_eq!(r.calls, ["fwupdmgr get-updates --json", "fwupdmgr update --assume-yes --no-reboot-check", "fwupdmgr get-history --json"]);
        assert_eq!(lines.len(), 2, "nur die Zeilen des Einspielens laufen mit");
        let mut r = Fake { answers: vec![("fwupdmgr update", 1, "Cannot install update when system battery is not at least 30% unless forced")], ..Default::default() };
        assert!(matches!(update(&mut r, &places, &mut |_| {}), Outcome::Failed(t) if t.contains("Der Akku ist zu leer – erst ans Netzteil anschließen (Meldung: Cannot install")));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// FIRMWARE-001: Nach dem Einspielen steht je Gerät da, was daraus wurde – eingespielt, für den
    /// Neustart vorgemerkt oder gescheitert –, und ein teilweise gelungener Vorgang ist weder „geklappt“
    /// noch „gescheitert“.
    #[test]
    fn ergebnis_je_geraet_nach_dem_einspielen() {
        const OFFERED: &str = r#"{ "Devices" : [
            { "Name" : "System Firmware", "DeviceId" : "aaa", "Version" : "01.05.02", "Releases" : [ { "Version" : "01.06.00" } ] },
            { "Name" : "WD Blue SN580", "DeviceId" : "bbb", "Version" : "281010WD", "Releases" : [ { "Version" : "281040WD" } ] },
            { "Name" : "USB-C Dock", "DeviceId" : "ccc", "Version" : "5", "Releases" : [ { "Version" : "6" } ] } ] }"#;
        // der Verlauf von fwupd: Zustand als Wort (heute) oder als Zahl (ältere Fassungen); dazu ein alter Eintrag
        let history = |system: &str, ssd: &str, dock: &str| {
            format!(
                r#"{{ "Devices" : [
                {{ "Name" : "Maus", "DeviceId" : "zzz", "UpdateState" : "failed", "UpdateError" : "von früher", "Releases" : [ {{ "Version" : "9" }} ] }},
                {{ "Name" : "System Firmware", "DeviceId" : "aaa", "Version" : "01.05.02", {system}, "Releases" : [ {{ "Version" : "01.06.00" }} ] }},
                {{ "Name" : "WD Blue SN580", "DeviceId" : "bbb", "Version" : "281010WD", {ssd}, "Releases" : [ {{ "Version" : "281040WD" }} ] }},
                {{ "Name" : "USB-C Dock", "DeviceId" : "ccc", "Version" : "5", {dock}, "Releases" : [ {{ "Version" : "6" }} ] }} ] }}"#
            )
        };
        let root = std::env::temp_dir().join(format!("mikos-cockpit-firmware-je-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("usr/bin")).unwrap();
        std::fs::write(root.join("usr/bin/fwupdmgr"), "").unwrap();
        let places = Places::under(&root);
        let run = |code: i32, hist: String| {
            let hist: &'static str = Box::leak(hist.into_boxed_str());
            let mut r = Fake { answers: vec![("fwupdmgr get-updates", 0, OFFERED), ("fwupdmgr update", code, "Updating…\nfertig"), ("fwupdmgr get-history", 0, hist)], ..Default::default() };
            update(&mut r, &places, &mut |_| {})
        };

        // alles gelungen: eines sofort eingespielt, zwei warten auf den Neustart (als Wort und als Zahl gemeldet)
        let done = run(0, history(r#""UpdateState" : "needs-reboot""#, r#""UpdateState" : "success""#, r#""UpdateState" : 1"#));
        let Outcome::Done(text) = &done else { panic!("erwartet: gelungen – bekommen: {done:?}") };
        assert!(text.contains("System Firmware: 01.05.02 → 01.06.00 – für den nächsten Neustart vorgemerkt"), "{text}");
        assert!(text.contains("WD Blue SN580: 281010WD → 281040WD – eingespielt"), "{text}");
        assert!(text.contains("USB-C Dock: 5 → 6 – für den nächsten Neustart vorgemerkt"), "{text}");
        assert!(text.contains("Starte den Rechner neu") && !text.contains("Maus"), "{text}");
        // nichts wartet auf einen Neustart: dann auch keine Aufforderung dazu
        let done = run(0, history(r#""UpdateState" : "success""#, r#""UpdateState" : 2"#, r#""UpdateState" : "success""#));
        assert!(matches!(&done, Outcome::Done(t) if !t.contains("Starte den Rechner neu") && t.matches("– eingespielt").count() == 3), "{done:?}");

        // teilweise: eines gescheitert (mit dem Grund von fwupd), die anderen nicht – auch wenn fwupdmgr mit 0 endet
        for code in [0, 1] {
            let partial = run(code, history(r#""UpdateState" : "needs-reboot""#, r#""UpdateState" : "failed", "UpdateError" : "failed to write: device busy""#, r#""UpdateState" : "success""#));
            let Outcome::Partial(text) = &partial else { panic!("Rückgabe {code}: erwartet teilweise – bekommen: {partial:?}") };
            assert!(text.starts_with("Nicht alle Firmware-Updates sind eingespielt"), "{text}");
            assert!(text.contains("WD Blue SN580: 281010WD → 281040WD – gescheitert: failed to write: device busy"), "{text}");
            assert!(text.contains("System Firmware: 01.05.02 → 01.06.00 – für den nächsten Neustart vorgemerkt") && text.contains("USB-C Dock: 5 → 6 – eingespielt"), "{text}");
        }
        // ein Gerät fehlt im Verlauf: Darüber ist nichts bekannt – das ist kein Erfolg
        let unknown = run(0, history(r#""UpdateState" : "success""#, r#""UpdateState" : "success""#, r#""Ohne" : "Zustand""#));
        assert!(matches!(&unknown, Outcome::Partial(t) if t.contains("USB-C Dock: 5 → 6 – kein Ergebnis gemeldet")), "{unknown:?}");

        // alles gescheitert (vorübergehend zählt als gescheitert)
        let failed = run(1, history(r#""UpdateState" : "failed""#, r#""UpdateState" : "failed-transient", "UpdateError" : "AC power required""#, r#""UpdateState" : 3"#));
        let Outcome::Failed(text) = &failed else { panic!("erwartet: gescheitert – bekommen: {failed:?}") };
        assert!(text.starts_with("Die Firmware ist unverändert") && text.matches("– gescheitert").count() == 3 && text.contains("AC power required"), "{text}");

        // ein Verlauf zu einer anderen Fassung (ein früherer Versuch) sagt nichts über diesen
        let old = OFFERED.replace("01.06.00", "01.07.00");
        let mut r = Fake {
            answers: vec![("fwupdmgr get-updates", 0, Box::leak(old.into_boxed_str())), ("fwupdmgr update", 0, ""), ("fwupdmgr get-history", 0, Box::leak(history(r#""UpdateState" : "success""#, r#""UpdateState" : "success""#, r#""UpdateState" : "success""#).into_boxed_str()))],
            ..Default::default()
        };
        assert!(matches!(update(&mut r, &places, &mut |_| {}), Outcome::Partial(t) if t.contains("System Firmware: 01.05.02 → 01.07.00 – kein Ergebnis gemeldet")));
        // unlesbarer Verlauf: zurück zur Rückgabe
        let mut r = Fake { answers: vec![("fwupdmgr get-updates", 0, OFFERED), ("fwupdmgr update", 0, ""), ("fwupdmgr get-history", 0, "kein JSON")], ..Default::default() };
        assert!(matches!(update(&mut r, &places, &mut |_| {}), Outcome::Done(t) if t.contains("eingespielt oder für den nächsten Neustart vorgemerkt")));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn ausgabe_von_fwupdmgr_lesen() {
        let list = parse(SAMPLE).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!((list[0].name.as_str(), list[0].vendor.as_str(), list[0].from.as_str(), list[0].to.as_str(), list[0].summary.as_str()),
                   ("System Firmware", "HP", "01.05.02", "01.06.00", "Firmware for HP EliteBook"));
        assert_eq!((list[1].name.as_str(), list[1].to.as_str()), ("Unbenanntes Gerät", "4"));
        assert_eq!(parse("{}").unwrap(), Vec::new());
        assert!(parse("No updates available").is_err());
        assert!(text(&Ok(Some(list))).starts_with("Firmware: 2 Updates\n  System Firmware  01.05.02 → 01.06.00"));
        assert!(text(&Ok(None)).contains("nicht installiert"));
    }
}
