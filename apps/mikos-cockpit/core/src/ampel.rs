//! Update-Ampel (seit 0.40): Was sagt die Probe zu dem Update, das gerade ansteht?
//!
//! Der Ablauf „Update-Ampel“ im Repo `mikos-repo` installiert MikOS mehrmals am Tag mit dem aktuellen
//! Stand von Arch Linux in eine VM, startet sie und meldet sich über die Tastatur an. Das Ergebnis liegt
//! als kleine Datei im Zweig `ampel` ([`URL`]): bestanden oder gescheitert, wann, und mit welchen
//! Fassungen der Pakete. Die Update-Suche lädt sie und vergleicht ([`verdict`]):
//!
//! - **grün** – jedes anstehende Paket, das zur Probe gehört, steht in genau der geprüften Fassung an;
//! - **gelb** – die Probe hat bestanden, aber ein Teil der anstehenden Pakete weicht von ihr ab (meist
//!   neuer: Arch hat seit der Probe nachgelegt);
//! - **rot** – die letzte Probe ist gescheitert;
//! - ohne Farbe – keines der anstehenden Pakete gehört zur Probe.
//!
//! Die Ampel ist eine Auskunft. Sie sperrt nichts und löst nichts aus; geprüft wird eine frische
//! Installation in einer VM, nicht dieser Rechner. Anlass war der 16.12.2026: Arch brachte einen
//! X-Server ohne passenden Eingabetreiber, und nach dem Update nahm der Anmeldebildschirm weder Maus
//! noch Tastatur an.
//!
//! Alles aus dem Netz ist Text zum Anzeigen: Paketnamen und Fassungen müssen dem üblichen Muster folgen,
//! Meldungen werden gekürzt und von Steuerzeichen befreit, die Größe ist begrenzt. Abgerufen wird mit
//! `curl` über [`Runner`], nur https.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::run::Runner;
use crate::system::{Pending, vercmp};

/// Der Stand der letzten Probe.
pub const URL: &str = "https://raw.githubusercontent.com/erebus04/mikos-repo/ampel/stand.json";
/// Nur diese Fassung des Formats wird gelesen.
const FORMAT: u64 = 1;
const MAX_BYTES: &str = "786432";
const MAX_PACKAGES: usize = 6000;
const MAX_CHANGED: usize = 80;
/// So viele Pakete nennt eine Zeile höchstens beim Namen.
const SHOWN: usize = 6;

#[derive(Deserialize)]
struct RawGood {
    #[serde(default)]
    zeit: u64,
}

#[derive(Deserialize)]
struct RawChange {
    #[serde(default)]
    name: String,
    #[serde(default)]
    von: String,
    #[serde(default)]
    nach: String,
}

#[derive(Deserialize)]
struct Raw {
    format: u64,
    zeit: u64,
    ergebnis: String,
    #[serde(default)]
    schritt: String,
    #[serde(default)]
    fehler: String,
    #[serde(default)]
    lauf: u64,
    #[serde(default)]
    pakete: BTreeMap<String, String>,
    #[serde(default)]
    gut: Option<RawGood>,
    #[serde(default)]
    geaendert: Vec<RawChange>,
}

/// Ein Paket, das sich seit der letzten bestandenen Probe geändert hat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub name: String,
    /// leer: neu dazugekommen
    pub from: String,
    /// leer: weggefallen
    pub to: String,
}

/// Der gelesene Stand der Probe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stand {
    /// Ende der Probe, Sekunden seit 1970
    pub when: u64,
    pub passed: bool,
    /// bei einer gescheiterten Probe: der Schritt, in dem sie abbrach
    pub step: String,
    /// … und die Meldung dazu
    pub error: String,
    /// Nummer des Laufs bei GitHub (0: unbekannt)
    pub run: u64,
    /// die Pakete des geprüften Systems mit ihren Fassungen
    pub packages: BTreeMap<String, String>,
    /// bei einer gescheiterten Probe: Ende der letzten bestandenen (0: keine bekannt)
    pub good_when: u64,
    /// … und was sich seither geändert hat
    pub changed: Vec<Change>,
}

fn valid_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 128
        && !matches!(bytes[0], b'-' | b'.')
        && bytes.iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'@' | b'.' | b'_' | b'+' | b'-'))
}

fn valid_version(version: &str) -> bool {
    !version.is_empty() && version.len() <= 96 && version.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b':' | b'_' | b'+' | b'~' | b'-'))
}

/// Text zum Anzeigen: ohne Steuerzeichen, Leerraum zusammengezogen, höchstens `max` Zeichen.
fn tidy(text: &str, max: usize) -> String {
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

/// Liest den Stand. `None`: nicht lesbar, anderes Format oder ohne brauchbaren Inhalt.
pub fn parse(text: &str) -> Option<Stand> {
    let raw: Raw = serde_json::from_str(text).ok()?;
    if raw.format != FORMAT || raw.zeit == 0 {
        return None;
    }
    let passed = match raw.ergebnis.as_str() {
        "bestanden" => true,
        "gescheitert" => false,
        _ => return None,
    };
    let packages: BTreeMap<String, String> = raw.pakete.into_iter().filter(|(n, v)| valid_name(n) && valid_version(v)).take(MAX_PACKAGES).collect();
    // Eine bestandene Probe ohne Paketliste sagt nichts über das anstehende Update.
    if passed && packages.is_empty() {
        return None;
    }
    let changed = raw
        .geaendert
        .into_iter()
        .filter(|c| valid_name(&c.name) && (c.von.is_empty() || valid_version(&c.von)) && (c.nach.is_empty() || valid_version(&c.nach)) && c.von != c.nach)
        .take(MAX_CHANGED)
        .map(|c| Change { name: c.name, from: c.von, to: c.nach })
        .collect();
    Some(Stand {
        when: raw.zeit,
        passed,
        step: tidy(&raw.schritt, 120),
        error: tidy(&raw.fehler, 400),
        run: raw.lauf,
        packages,
        good_when: raw.gut.map_or(0, |g| g.zeit),
        changed: if passed { Vec::new() } else { changed },
    })
}

/// Holt den Stand der letzten Probe.
pub fn fetch(runner: &mut dyn Runner) -> Result<Stand, String> {
    let text = crate::news::fetch_text(runner, URL, MAX_BYTES).map_err(|e| format!("Die Update-Ampel ließ sich nicht laden ({e})."))?;
    parse(&text).ok_or_else(|| "Der Stand der Update-Ampel ist nicht lesbar.".to_string())
}

/// Was die Ampel zum anstehenden Update sagt – für die Oberfläche.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Verdict {
    /// `gruen`, `gelb`, `rot`, `grau` (die Probe sagt zu diesen Paketen nichts) oder leer (nichts zu zeigen)
    pub level: String,
    /// der Satz neben der Farbe
    pub summary: String,
    /// was im Einzelnen dahintersteht
    pub details: Vec<String>,
    /// Ende der Probe, Sekunden seit 1970 (die Oberfläche schreibt Datum und Uhrzeit)
    pub when: u64,
    /// bei Rot: Ende der letzten bestandenen Probe (0: keine bekannt)
    pub good_when: u64,
    /// warum es keine Auskunft gibt (kein Netz, Stand nicht lesbar); sonst leer
    pub note: String,
}

fn names(list: &[&str]) -> String {
    let mut text = list.iter().take(SHOWN).copied().collect::<Vec<_>>().join(", ");
    if list.len() > SHOWN {
        text.push_str(" …");
    }
    text
}

fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

/// Pakete, die man am ehesten wiedererkennt und die am ehesten den Start berühren, zuerst.
fn rank(name: &str) -> u8 {
    match name {
        "linux" | "linux-lts" | "linux-lqx" | "systemd" | "mesa" | "limine" | "mkinitcpio" | "glibc" => 0,
        n if n.starts_with("plasma-") || n.starts_with("kwin") || n.starts_with("qt6-base") || n.starts_with("xorg-") || n.starts_with("wayland") => 1,
        n if n.starts_with("mikos-") || n.starts_with("nvidia") || n.starts_with("linux-firmware") => 2,
        _ => 3,
    }
}

/// Vergleicht die anstehenden Updates mit dem Stand der Probe. Flatpak-Apps gehören nicht zur Probe;
/// stehen keine Systempakete an, gibt es nichts zu zeigen.
pub fn verdict(stand: &Stand, pending: &[Pending]) -> Verdict {
    let packages: Vec<&Pending> = pending.iter().filter(|p| p.kind == "paket").collect();
    if packages.is_empty() {
        return Verdict::default();
    }
    let mut same: Vec<&str> = Vec::new();
    let mut newer: Vec<&Pending> = Vec::new();
    let mut older: Vec<&Pending> = Vec::new();
    let mut outside: Vec<&str> = Vec::new();
    for p in &packages {
        match stand.packages.get(&p.name) {
            None => outside.push(&p.name),
            Some(tested) => match vercmp(&p.to, tested) {
                Ordering::Equal => same.push(&p.name),
                Ordering::Greater => newer.push(p),
                Ordering::Less => older.push(p),
            },
        }
    }
    let mut v = Verdict { when: stand.when, ..Verdict::default() };
    let outside_line = |details: &mut Vec<String>| {
        if !outside.is_empty() {
            let mut sorted = outside.clone();
            sorted.sort_by_key(|n| (rank(n), *n));
            details.push(format!(
                "{} nicht zur Probe ({}) – dazu sagt die Ampel nichts.",
                if outside.len() == 1 { "1 Paket gehört".to_string() } else { format!("{} Pakete gehören", outside.len()) },
                names(&sorted)
            ));
        }
    };
    if same.is_empty() && newer.is_empty() && older.is_empty() {
        v.level = "grau".into();
        v.summary = "Die anstehenden Pakete gehören nicht zum Umfang der Probe – dazu sagt die Update-Ampel nichts.".into();
        return v;
    }
    if !stand.passed {
        v.level = "rot".into();
        v.good_when = stand.good_when;
        v.summary = match (stand.step.is_empty(), stand.error.is_empty()) {
            (_, false) => format!("Rot – die Probe mit dem aktuellen Stand von Arch Linux ist gescheitert: {}", stand.error),
            (false, true) => format!("Rot – die Probe mit dem aktuellen Stand von Arch Linux ist gescheitert (Schritt „{}“).", stand.step),
            (true, true) => "Rot – die Probe mit dem aktuellen Stand von Arch Linux ist gescheitert.".to_string(),
        };
        // Was sich seit der letzten bestandenen Probe geändert hat – zuerst, was auch hier ansteht.
        let pending_names: Vec<&str> = packages.iter().map(|p| p.name.as_str()).collect();
        let mut changed: Vec<&Change> = stand.changed.iter().collect();
        changed.sort_by_key(|c| (!pending_names.contains(&c.name.as_str()), rank(&c.name), c.name.clone()));
        if !changed.is_empty() {
            let shown: Vec<String> = changed
                .iter()
                .take(SHOWN)
                .map(|c| match (c.from.is_empty(), c.to.is_empty()) {
                    (true, _) => format!("{} {} (neu)", c.name, c.to),
                    (_, true) => format!("{} (entfällt)", c.name),
                    _ => format!("{} {} → {}", c.name, c.from, c.to),
                })
                .collect();
            v.details.push(format!(
                "Seit der letzten bestandenen Probe geändert: {}{}.",
                shown.join(", "),
                if changed.len() > SHOWN { format!(" und {} weitere", changed.len() - SHOWN) } else { String::new() }
            ));
        }
        if !newer.is_empty() {
            let mut list: Vec<&str> = newer.iter().map(|p| p.name.as_str()).collect();
            list.sort_by_key(|n| (rank(n), *n));
            v.details.push(format!(
                "{} inzwischen neuer als bei der gescheiterten Probe ({}) – ob es damit wieder läuft, zeigt die nächste Probe.",
                if newer.len() == 1 { "1 Paket ist".to_string() } else { format!("{} Pakete sind", newer.len()) },
                names(&list)
            ));
        }
        v.details.push("Besser mit dem Update warten und später noch einmal suchen. Wer trotzdem aktualisiert: Der Snapshot davor bleibt der Rückweg.".into());
        return v;
    }
    if newer.is_empty() && older.is_empty() {
        v.level = "gruen".into();
        v.summary = format!(
            "Grün – genau dieser Stand ist geprüft: Mit {} lief MikOS in der Probe bis zur Arbeitsfläche.",
            if same.len() == 1 { "dieser Fassung des anstehenden Pakets".to_string() } else { format!("diesen Fassungen der {} anstehenden Pakete", same.len()) }
        );
        outside_line(&mut v.details);
        return v;
    }
    v.level = "gelb".into();
    let differing = newer.len() + older.len();
    v.summary = format!(
        "Gelb – die letzte Probe hat bestanden, aber {} {} vom geprüften Stand ab.",
        count(differing, "anstehendes Paket", "anstehende Pakete"),
        if differing == 1 { "weicht" } else { "weichen" }
    );
    let line = |list: &[&Pending]| {
        let mut sorted: Vec<&&Pending> = list.iter().collect();
        sorted.sort_by_key(|p| (rank(&p.name), p.name.clone()));
        let mut text = sorted.iter().take(SHOWN).map(|p| format!("{} {} (geprüft: {})", p.name, p.to, stand.packages[&p.name])).collect::<Vec<_>>().join(", ");
        if list.len() > SHOWN {
            text.push_str(&format!(" und {} weitere", list.len() - SHOWN));
        }
        text
    };
    if !newer.is_empty() {
        v.details.push(format!("Neuer als geprüft – Arch Linux hat seit der Probe nachgelegt: {}.", line(&newer)));
    }
    if !older.is_empty() {
        v.details.push(format!("Älter als geprüft – dein Spiegelserver ist noch nicht so weit: {}.", line(&older)));
    }
    if !same.is_empty() {
        v.details.push(format!("{} in genau der geprüften Fassung an.", if same.len() == 1 { "1 Paket steht".to_string() } else { format!("{} Pakete stehen", same.len()) }));
    }
    outside_line(&mut v.details);
    v.details.push("Die Probe läuft mehrmals am Tag. Wer sichergehen will, sucht später noch einmal; sonst bleibt der Snapshot vor dem Update der Rückweg.".into());
    v
}

/// Lädt den Stand und vergleicht – für die Update-Suche. Ohne anstehende Systempakete wird nichts geladen.
pub fn check(runner: &mut dyn Runner, pending: &[Pending]) -> Verdict {
    if !pending.iter().any(|p| p.kind == "paket") {
        return Verdict::default();
    }
    match fetch(runner) {
        Ok(stand) => verdict(&stand, pending),
        Err(e) => Verdict { note: e, ..Verdict::default() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Output;

    fn paket(name: &str, from: &str, to: &str) -> Pending {
        Pending { name: name.into(), from: from.into(), to: to.into(), ..Pending::default() }
    }

    const GUT: &str = r#"{"format":1,"zeit":1797600000,"bestaetigt":1797620000,"ergebnis":"bestanden","lauf":77,"anlaeufe":1,
        "pakete":{"linux":"7.3.9.arch1-1","mesa":"1:26.3.1-1","plasma-workspace":"6.8.4-1","xorg-xwayland":"24.1.9-1","mikos-cockpit":"0.40.0.r160-1"}}"#;
    const ROT: &str = r#"{"format":1,"zeit":1797650000,"ergebnis":"gescheitert","lauf":78,"anlaeufe":2,
        "schritt":"Start in QEMU (UEFI)","fehler":"Die Anmeldung über die Tastatur ist nicht gelungen – nimmt der Anmeldebildschirm Eingaben an?",
        "pakete":{"linux":"7.3.9.arch1-1","mesa":"1:26.3.1-1","xorg-server":"26.1.0-1","xf86-input-libinput":"1.5.0-2"},
        "gut":{"zeit":1797600000,"lauf":77},"geaendertAnzahl":2,
        "geaendert":[{"name":"aaa-neu","von":"","nach":"1-1"},{"name":"xorg-server","von":"21.1.26-1","nach":"26.1.0-1"}]}"#;

    #[test]
    fn gruen_wenn_genau_der_gepruefte_stand_ansteht() {
        let stand = parse(GUT).expect("lesbar");
        assert!(stand.passed && stand.packages.len() == 5 && stand.changed.is_empty());
        let v = verdict(&stand, &[paket("linux", "7.3.8.arch1-1", "7.3.9.arch1-1"), paket("mesa", "1:26.3.0-1", "1:26.3.1-1")]);
        assert_eq!(v.level, "gruen");
        assert_eq!(v.summary, "Grün – genau dieser Stand ist geprüft: Mit diesen Fassungen der 2 anstehenden Pakete lief MikOS in der Probe bis zur Arbeitsfläche.");
        assert!(v.details.is_empty());
        assert_eq!((v.when, v.good_when), (1_797_600_000, 0));
        // Pakete, die es nur auf diesem Rechner gibt, ändern die Farbe nicht – sie stehen dabei
        let v = verdict(&stand, &[paket("linux", "7.3.8.arch1-1", "7.3.9.arch1-1"), paket("freecad", "1.0-1", "1.1-1")]);
        assert_eq!(v.level, "gruen");
        assert_eq!(v.details, ["1 Paket gehört nicht zur Probe (freecad) – dazu sagt die Ampel nichts."]);
    }

    #[test]
    fn gelb_wenn_arch_seit_der_probe_nachgelegt_hat() {
        let stand = parse(GUT).expect("lesbar");
        let v = verdict(&stand, &[paket("xorg-xwayland", "24.1.8-1", "24.1.10-1"), paket("linux", "7.3.8.arch1-1", "7.3.9.arch1-1"), paket("mesa", "1:26.3.0-1", "1:26.3.0-2")]);
        assert_eq!(v.level, "gelb");
        assert_eq!(v.summary, "Gelb – die letzte Probe hat bestanden, aber 2 anstehende Pakete weichen vom geprüften Stand ab.");
        assert_eq!(v.details[0], "Neuer als geprüft – Arch Linux hat seit der Probe nachgelegt: xorg-xwayland 24.1.10-1 (geprüft: 24.1.9-1).");
        assert_eq!(v.details[1], "Älter als geprüft – dein Spiegelserver ist noch nicht so weit: mesa 1:26.3.0-2 (geprüft: 1:26.3.1-1).");
        assert_eq!(v.details[2], "1 Paket steht in genau der geprüften Fassung an.");
        assert_eq!(v.details.len(), 4);
    }

    #[test]
    fn rot_wenn_die_probe_gescheitert_ist() {
        let stand = parse(ROT).expect("lesbar");
        assert!(!stand.passed);
        assert_eq!(stand.changed.len(), 2);
        let v = verdict(&stand, &[paket("xorg-server", "21.1.26-1", "26.1.0-1"), paket("mesa", "1:26.3.0-1", "1:26.3.1-1")]);
        assert_eq!(v.level, "rot");
        assert_eq!(
            v.summary,
            "Rot – die Probe mit dem aktuellen Stand von Arch Linux ist gescheitert: Die Anmeldung über die Tastatur ist nicht gelungen – nimmt der Anmeldebildschirm Eingaben an?"
        );
        // was hier ansteht, zuerst
        assert_eq!(v.details[0], "Seit der letzten bestandenen Probe geändert: xorg-server 21.1.26-1 → 26.1.0-1, aaa-neu 1-1 (neu).");
        assert!(v.details[1].starts_with("Besser mit dem Update warten"));
        assert_eq!(v.good_when, 1_797_600_000);
        // Arch hat schon nachgebessert, die nächste Probe steht noch aus
        let v = verdict(&stand, &[paket("xorg-server", "21.1.26-1", "26.1.0-4")]);
        assert_eq!(v.level, "rot");
        assert_eq!(v.details[1], "1 Paket ist inzwischen neuer als bei der gescheiterten Probe (xorg-server) – ob es damit wieder läuft, zeigt die nächste Probe.");
    }

    #[test]
    fn ohne_pakete_der_probe_keine_farbe_und_ohne_systempakete_nichts() {
        let stand = parse(GUT).expect("lesbar");
        let v = verdict(&stand, &[paket("freecad", "1.0-1", "1.1-1")]);
        assert_eq!(v.level, "grau");
        assert!(v.summary.contains("nicht zum Umfang der Probe"));
        let flatpak = Pending { name: "org.beispiel.App".into(), kind: "flatpak".into(), ..Pending::default() };
        assert_eq!(verdict(&stand, std::slice::from_ref(&flatpak)), Verdict::default());
        assert_eq!(verdict(&stand, &[]), Verdict::default());
        // … und dann wird auch nichts geladen
        let mut runner = crate::run::RecordingRunner::default();
        assert_eq!(check(&mut runner, &[flatpak]), Verdict::default());
        assert!(runner.calls.is_empty());
    }

    #[test]
    fn unlesbares_und_fremdes_wird_nicht_angezeigt() {
        assert!(parse("").is_none());
        assert!(parse("<html>404</html>").is_none());
        assert!(parse(r#"{"format":2,"zeit":1,"ergebnis":"bestanden","pakete":{"a":"1-1"}}"#).is_none());
        assert!(parse(r#"{"format":1,"zeit":1,"ergebnis":"vielleicht","pakete":{"a":"1-1"}}"#).is_none());
        assert!(parse(r#"{"format":1,"zeit":0,"ergebnis":"bestanden","pakete":{"a":"1-1"}}"#).is_none());
        // bestanden ohne Pakete sagt nichts
        assert!(parse(r#"{"format":1,"zeit":1,"ergebnis":"bestanden","pakete":{}}"#).is_none());
        // Namen und Fassungen außerhalb des Musters fallen weg, Meldungen werden gesäubert
        let stand = parse(
            "{\"format\":1,\"zeit\":5,\"ergebnis\":\"gescheitert\",\"schritt\":\"Start\\u0007 in\\n QEMU\",\"fehler\":\"\",\
             \"pakete\":{\"gut\":\"1.0-1\",\"-böse\":\"1\",\"schlecht\":\"1 ; rm\",\"Gross\":\"1\"},\
             \"geaendert\":[{\"name\":\"gut\",\"von\":\"1\",\"nach\":\"1\"},{\"name\":\"gut\",\"von\":\"0.9-1\",\"nach\":\"1.0-1\"},{\"name\":\"x y\",\"von\":\"1\",\"nach\":\"2\"}]}",
        )
        .expect("lesbar");
        assert_eq!(stand.packages.keys().collect::<Vec<_>>(), ["gut"]);
        assert_eq!(stand.step, "Start in QEMU");
        assert_eq!(stand.changed, [Change { name: "gut".into(), from: "0.9-1".into(), to: "1.0-1".into() }]);
        let v = verdict(&stand, &[paket("gut", "0.9-1", "1.0-1")]);
        assert_eq!(v.summary, "Rot – die Probe mit dem aktuellen Stand von Arch Linux ist gescheitert (Schritt „Start in QEMU“).");
    }

    #[test]
    fn laedt_nur_ueber_https_und_meldet_fehlendes_netz_als_hinweis() {
        struct Net(Option<&'static str>, Vec<String>);
        impl Runner for Net {
            fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
                assert_eq!(program, "curl");
                self.1 = args.to_vec();
                Ok(match self.0 {
                    Some(text) => Output { code: 0, text: text.to_string() },
                    None => Output { code: 6, text: "curl: (6) Could not resolve host".into() },
                })
            }
        }
        let pending = [paket("linux", "7.3.8.arch1-1", "7.3.9.arch1-1")];
        let mut net = Net(Some(GUT), Vec::new());
        assert_eq!(check(&mut net, &pending).level, "gruen");
        assert_eq!(net.1.last().map(String::as_str), Some(URL));
        assert!(net.1.windows(2).any(|w| w[0] == "--proto" && w[1] == "=https"));
        let v = check(&mut Net(None, Vec::new()), &pending);
        assert_eq!(v.level, "");
        assert_eq!(v.note, "Die Update-Ampel ließ sich nicht laden (curl: (6) Could not resolve host).");
        let v = check(&mut Net(Some("kein JSON"), Vec::new()), &pending);
        assert_eq!(v.note, "Der Stand der Update-Ampel ist nicht lesbar.");
    }
}
