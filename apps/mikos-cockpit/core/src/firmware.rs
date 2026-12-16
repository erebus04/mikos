//! Firmware-Updates über `fwupd` (Paket `fwupd`, kommt mit mikos-desktop): UEFI/BIOS, SSDs, Docks,
//! Eingabegeräte – was der Hersteller beim Linux Vendor Firmware Service bereitstellt.
//!
//! - Suchen: `fwupdmgr refresh` (lädt die Liste der Hersteller, braucht das Netz) und
//!   `fwupdmgr get-updates --json`. Beides läuft ohne Verwalterrechte und ändert nichts.
//! - Einspielen: `fwupdmgr update` – fester Befehl ohne Angaben von außen. Die Rechte prüft fwupd
//!   selbst (eigene Polkit-Abfrage); einen Snapshot gibt es nicht, weil Firmware nicht im
//!   Dateisystem liegt. Viele Updates werden erst beim nächsten Neustart geschrieben.
//!
//! Fehlt `fwupdmgr`, wird nichts gestartet.

use serde::Serialize;

use crate::run::Runner;
use crate::system::{first_line, Places};

/// Ein Gerät, für das es neuere Firmware gibt.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Update {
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

/// Spielt alle angebotenen Firmware-Updates ein; jede Zeile der Ausgabe geht an `on_line`.
/// `--no-reboot-check`: nicht nachfragen, ob neu gestartet werden soll (es gibt keine Eingabe) –
/// den Neustart macht der Benutzer selbst.
pub fn update(runner: &mut dyn Runner, places: &Places, on_line: &mut dyn FnMut(&str)) -> Result<String, String> {
    if !available(places) {
        return Err("fwupdmgr ist nicht installiert (Paket fwupd).".to_string());
    }
    let args = ["update".to_string(), "--assume-yes".to_string(), "--no-reboot-check".to_string()];
    let mut last = String::new();
    let mut keep = |line: &str| {
        if !line.trim().is_empty() {
            last = line.trim().to_string();
        }
        on_line(line);
    };
    let out = runner.run_lines("fwupdmgr", &args, &mut keep).map_err(|e| format!("fwupdmgr ließ sich nicht starten: {e}"))?;
    match out.code {
        0 => Ok("Die Firmware-Updates sind eingespielt oder für den nächsten Neustart vorgemerkt. Starte den Rechner neu – am Netzteil – und schalte ihn dabei nicht aus.".to_string()),
        2 => Ok("Es gab nichts einzuspielen.".to_string()),
        code => Err(format!("Die Firmware ist unverändert oder nur teilweise aktualisiert: {}", if last.is_empty() { format!("fwupdmgr meldet einen Fehler (Rückgabe {code})") } else { first_line(&last) })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(update(&mut r, &places, &mut |_| {}).is_err() && r.calls.is_empty());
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
        // einspielen: fester Befehl, Zeilen kommen an, Rückgabe entscheidet
        let mut lines = Vec::new();
        let mut r = Fake { answers: vec![("fwupdmgr update", 0, "Downloading…\nSuccessfully installed firmware")], ..Default::default() };
        assert!(update(&mut r, &places, &mut |l| lines.push(l.to_string())).unwrap().contains("Starte den Rechner neu"));
        assert_eq!((r.calls, lines.len()), (vec!["fwupdmgr update --assume-yes --no-reboot-check".to_string()], 2));
        let mut r = Fake { answers: vec![("fwupdmgr update", 1, "Cannot install update when system battery is not at least 30% unless forced")], ..Default::default() };
        assert!(update(&mut r, &places, &mut |_| {}).unwrap_err().contains("Der Akku ist zu leer – erst ans Netzteil anschließen (Meldung: Cannot install"));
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
