//! Fundstücke (Reiter „Fundstücke“, seit 0.45.0): Projekte, die noch nicht fertig sind – zum Ansehen und
//! Ausprobieren. Die Liste steht in `data/fundstuecke.txt` und kommt mit dem Programm. Dazu lädt die Seite
//! höchstens einmal am Tag eine kleine Datei aus dem Repo von MikOS ([`STATE_URL`]): das neueste Release je
//! Projekt mit Datum, wie es der Ablauf „Fundstücke prüfen“ gefunden hat (seit 0.46). Die Projekte selbst werden
//! nicht gefragt, und ohne Netz fehlt nur das Datum. Installiert wird nur über die bestehenden Wege: Einträge mit AppImage übergibt die
//! Seite an Software › AppImages (dort Nachschlagen, Prüfsumme, Updates), alles andere öffnet die Webseite.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::appimage;
use crate::run::Runner;

/// Die neuesten Releases, geschrieben vom Ablauf „Fundstücke prüfen“ (Zweig `fundstuecke-stand` im Repo `mikos`).
pub const STATE_URL: &str = "https://raw.githubusercontent.com/erebus04/mikos/fundstuecke-stand/stand.json";
/// So lange gilt die geladene Datei (Sekunden).
const STATE_MAX_AGE: u64 = 24 * 60 * 60;
const STATE_MAX_BYTES: &str = "262144";

/// Die Liste, `Kategorie | Name | Sammlung | Webseite | Quelltext | AppImage | Stand | Lizenz | Beschreibung`.
pub const LIST: &str = include_str!("../data/fundstuecke.txt");

/// Kategorien in der Reihenfolge der Seite – dieselben Namen wie im Reiter Software, dazu „KI“.
pub const CATEGORIES: [&str; 9] =
    ["Büro", "Internet", "Bild und Foto", "Video und Ton", "3D-Druck und CAD", "Spiele", "Entwicklung", "System", "KI"];
/// So heißt der Kopf einer Sammlung in der ersten Spalte.
pub const COLLECTION: &str = "Sammlung";
/// Wie Projekte sich selbst einordnen.
pub const STAGES: [&str; 5] = ["stabil", "Beta", "Alpha", "früh", "in Entwicklung"];

/// Ein Eintrag; Köpfe von Sammlungen haben `collection: true` und `members`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Find {
    pub category: String,
    pub name: String,
    /// Name der Sammlung, zu der der Eintrag gehört (leer: keine)
    pub group: String,
    pub website: String,
    pub source: String,
    /// Bezeichnung der AppImage-Quelle (`github:a/b`), wenn „AppImage | ja“ – so steht sie auch in der
    /// Liste von Software › AppImages; leer: kein AppImage
    pub appimage: String,
    pub stage: String,
    pub license: String,
    pub text: String,
    pub collection: bool,
    pub members: Vec<Find>,
    /// das neueste Release: Fassung und Tag (TT.MM.JJJJ); leer: nicht bekannt
    pub release: String,
    pub release_date: String,
    /// seit dem letzten Besuch der Seite: `neu` (Eintrag), `fassung` (neues Release) oder leer
    pub fresh: String,
}

/// Alles für die Seite.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finds {
    /// Datum der letzten Prüfung (JJJJ-MM-TT)
    pub checked: String,
    /// Einträge ohne Sammlung und Köpfe der Sammlungen, in der Reihenfolge der Datei
    pub items: Vec<Find>,
    /// Kategorien, die vorkommen (auch über Mitglieder einer Sammlung), mit Anzahl
    pub categories: Vec<(String, usize)>,
}

fn https(url: &str) -> bool {
    url.starts_with("https://") && url.len() > 8 && !url.contains(char::is_whitespace)
}

/// Liest die Liste; jede Zeile, die nicht passt, ist ein Fehler mit Zeilennummer (die Tests halten die Datei sauber).
pub fn parse(text: &str) -> Result<Finds, String> {
    let mut finds = Finds::default();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        let at = index + 1;
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(date) = line.strip_prefix("@geprueft ") {
            let date = date.trim();
            let ok = date.len() == 10 && date.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
            if !ok {
                return Err(format!("Zeile {at}: Datum JJJJ-MM-TT erwartet"));
            }
            finds.checked = date.to_string();
            continue;
        }
        let fields: Vec<&str> = line.split('|').map(str::trim).collect();
        if fields.len() != 9 {
            return Err(format!("Zeile {at}: 9 Felder erwartet, {} gefunden", fields.len()));
        }
        let [category, name, group, website, source, appimage, stage, license, text] = fields[..] else { unreachable!() };
        let head = category == COLLECTION;
        if !head && !CATEGORIES.contains(&category) {
            return Err(format!("Zeile {at}: unbekannte Kategorie „{category}“"));
        }
        if name.is_empty() || text.is_empty() {
            return Err(format!("Zeile {at}: Name und Beschreibung dürfen nicht leer sein"));
        }
        if !https(website) || !(source.is_empty() || https(source)) {
            return Err(format!("Zeile {at}: Webseite und Quelltext brauchen https-Adressen"));
        }
        if !STAGES.contains(&stage) {
            return Err(format!("Zeile {at}: unbekannter Stand „{stage}“"));
        }
        let label = match appimage {
            "ja" if !head => appimage::parse_source(source)
                .ok()
                .filter(appimage::Source::is_project)
                .map(|s| s.label())
                .ok_or_else(|| format!("Zeile {at}: „AppImage | ja“ braucht als Quelltext ein Projekt bei GitHub, GitLab oder Codeberg"))?,
            "nein" => String::new(),
            _ => return Err(format!("Zeile {at}: AppImage ist „ja“ oder „nein“ (der Kopf einer Sammlung immer „nein“)")),
        };
        let find = Find {
            category: if head { String::new() } else { category.into() },
            name: name.into(),
            group: group.into(),
            website: website.into(),
            source: source.into(),
            appimage: label,
            stage: stage.into(),
            license: license.into(),
            text: text.into(),
            collection: head,
            ..Find::default()
        };
        if head {
            if !group.is_empty() {
                return Err(format!("Zeile {at}: der Kopf einer Sammlung gehört selbst zu keiner"));
            }
            if finds.items.iter().any(|f| f.collection && f.name == name) {
                return Err(format!("Zeile {at}: Sammlung „{name}“ gibt es schon"));
            }
            finds.items.push(find);
        } else if group.is_empty() {
            finds.items.push(find);
        } else {
            let owner = finds
                .items
                .iter_mut()
                .find(|f| f.collection && f.name == group)
                .ok_or_else(|| format!("Zeile {at}: Sammlung „{group}“ steht nicht weiter oben"))?;
            owner.members.push(find);
        }
    }
    if finds.checked.is_empty() {
        return Err("Es fehlt die Zeile „@geprueft JJJJ-MM-TT“.".into());
    }
    for f in &finds.items {
        if f.collection && f.members.is_empty() {
            return Err(format!("Sammlung „{}“ ist leer", f.name));
        }
    }
    finds.categories = CATEGORIES
        .iter()
        .map(|c| {
            let n = finds.items.iter().flat_map(|f| std::iter::once(f).chain(&f.members)).filter(|f| f.category == *c).count();
            (c.to_string(), n)
        })
        .filter(|(_, n)| *n > 0)
        .collect();
    Ok(finds)
}

/// Die Liste, die mit dem Programm kommt.
pub fn load() -> Finds {
    parse(LIST).unwrap_or_default()
}

// ------------------------------------------------------------------- neueste Releases und letzter Besuch

/// Ein Release aus der Datei des Ablaufs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    /// TT.MM.JJJJ
    pub date: String,
    /// Sekunden seit 1970
    pub when: u64,
}

/// Zum Quelltext eines Eintrags (`https://github.com/a/b`, kleingeschrieben) sein neuestes Release.
pub type Releases = BTreeMap<String, Release>;

#[derive(Deserialize)]
struct RawState {
    format: u64,
    #[serde(default)]
    releases: BTreeMap<String, RawRelease>,
}

#[derive(Deserialize)]
struct RawRelease {
    #[serde(default)]
    fassung: String,
    #[serde(default)]
    datum: String,
    #[serde(default)]
    zeit: u64,
}

fn iso_date(date: &str) -> Option<String> {
    let ok = date.len() == 10 && date.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
    ok.then(|| format!("{}.{}.{}", &date[8..10], &date[5..7], &date[..4]))
}

/// Liest die Datei des Ablaufs. Was nicht passt, fällt weg; `None`: gar nicht lesbar.
pub fn parse_state(text: &str) -> Option<Releases> {
    let raw: RawState = serde_json::from_str(text).ok()?;
    if raw.format != 1 {
        return None;
    }
    Some(
        raw.releases
            .into_iter()
            .filter_map(|(source, r)| {
                let version: String = r.fassung.chars().filter(|c| !c.is_control()).take(40).collect();
                (https(&source) && !version.is_empty()).then_some(())?;
                Some((source.to_lowercase(), Release { version, date: iso_date(&r.datum)?, when: r.zeit }))
            })
            .collect(),
    )
}

/// Die zuletzt geladene Datei liegt im Zwischenspeicher der App.
pub fn state_file(cache: &Path) -> PathBuf {
    cache.join("fundstuecke-stand.json")
}

/// Die gespeicherte Datei und ob sie neu geladen werden sollte (fehlt, unlesbar oder älter als ein Tag).
pub fn saved_state(cache: &Path, now: std::time::SystemTime) -> (Releases, bool) {
    let file = state_file(cache);
    let Some(releases) = std::fs::read_to_string(&file).ok().and_then(|t| parse_state(&t)) else { return (Releases::new(), true) };
    let age = std::fs::metadata(&file).and_then(|m| m.modified()).ok().and_then(|m| now.duration_since(m).ok());
    (releases, age.is_none_or(|a| a.as_secs() > STATE_MAX_AGE))
}

/// Lädt die Datei und legt sie ab. `None`: kein Netz oder nicht lesbar – dann gilt, was schon da war.
pub fn load_state(runner: &mut dyn Runner, cache: &Path) -> Option<Releases> {
    let text = crate::news::fetch_text(runner, STATE_URL, STATE_MAX_BYTES).ok()?;
    let releases = parse_state(&text)?;
    if std::fs::create_dir_all(cache).is_ok() {
        let _ = crate::store::write_atomic(&state_file(cache), text.as_bytes());
    }
    Some(releases)
}

/// Der letzte Besuch der Seite: wann, und welche Einträge es da gab.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Visit {
    pub besucht: u64,
    pub namen: Vec<String>,
}

fn visit_file(app_data: &Path) -> PathBuf {
    app_data.join("fundstuecke-besuch.json")
}

/// `None`: noch nie besucht – dann gilt nichts als neu.
pub fn last_visit(app_data: &Path) -> Option<Visit> {
    serde_json::from_str(&std::fs::read_to_string(visit_file(app_data)).ok()?).ok()
}

/// Hält fest, dass die Seite jetzt mit diesen Einträgen besucht ist.
pub fn mark_visit(app_data: &Path, finds: &Finds, now: u64) {
    let namen = finds.items.iter().flat_map(|f| std::iter::once(f).chain(&f.members)).map(|f| f.name.clone()).collect();
    if let Ok(text) = serde_json::to_string(&Visit { besucht: now, namen }) {
        if std::fs::create_dir_all(app_data).is_ok() {
            let _ = crate::store::write_atomic(&visit_file(app_data), text.as_bytes());
        }
    }
}

/// Trägt Releases ein und merkt an, was seit dem letzten Besuch dazugekommen ist.
pub fn annotate(finds: &mut Finds, releases: &Releases, visit: Option<&Visit>) {
    let mark = |f: &mut Find| {
        let release = releases.get(&f.source.trim_end_matches('/').to_lowercase());
        if let Some(r) = release {
            f.release = r.version.clone();
            f.release_date = r.date.clone();
        }
        f.fresh = match visit {
            Some(v) if !v.namen.contains(&f.name) => "neu".into(),
            Some(v) if release.is_some_and(|r| r.when > v.besucht) => "fassung".into(),
            _ => String::new(),
        };
    };
    for f in &mut finds.items {
        mark(f);
        f.members.iter_mut().for_each(mark);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Output;

    const STATE: &str = r#"{"format":1,"zeit":1797900000,"releases":{
        "https://github.com/A/Post":{"fassung":"v1.2","datum":"2026-12-20","zeit":1797700000},
        "https://codeberg.org/k/blatt":{"fassung":"0.3","datum":"2026-12-01","zeit":1796100000},
        "https://github.com/x/kaputt":{"fassung":"v1","datum":"gestern","zeit":5},
        "http://github.com/x/offen":{"fassung":"v1","datum":"2026-12-01","zeit":5}}}"#;

    #[test]
    fn releases_und_letzter_besuch() {
        let releases = parse_state(STATE).unwrap();
        assert_eq!(releases.len(), 2, "unlesbares Datum und http fallen weg");
        assert!(parse_state(r#"{"format":2}"#).is_none() && parse_state("404: Not Found").is_none());
        let list = "@geprueft 2026-12-21\n\
            Internet | Post | | https://post.example | https://github.com/a/post | ja | Alpha | MIT | Mail\n\
            Sammlung | Kiste | | https://kiste.example | | nein | früh | | Vieles\n\
            Büro | Blatt | Kiste | https://kiste.example | https://codeberg.org/k/blatt | ja | Beta | GPL-3.0 | Tabellen\n\
            KI | Bild | Kiste | https://kiste.example | | nein | in Entwicklung | | Bilder\n";
        let mut finds = parse(list).unwrap();
        // erster Besuch: Fassung und Tag stehen da, neu ist nichts
        annotate(&mut finds, &releases, None);
        assert_eq!((finds.items[0].release.as_str(), finds.items[0].release_date.as_str()), ("v1.2", "20.12.2026"));
        assert_eq!(finds.items[1].members[0].release_date, "01.12.2026");
        assert!(finds.items.iter().flat_map(|f| std::iter::once(f).chain(&f.members)).all(|f| f.fresh.is_empty()));
        // besucht am 10.12., ohne „Bild“: Post hat seitdem ein Release, Bild ist neu, Blatt nicht
        let visit = Visit { besucht: 1_796_900_000, namen: vec!["Post".into(), "Kiste".into(), "Blatt".into()] };
        annotate(&mut finds, &releases, Some(&visit));
        assert_eq!(finds.items[0].fresh, "fassung");
        assert_eq!(finds.items[1].fresh, "");
        assert_eq!((finds.items[1].members[0].fresh.as_str(), finds.items[1].members[1].fresh.as_str()), ("", "neu"));
    }

    struct Netz(i32, u32);
    impl Runner for Netz {
        fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
            assert_eq!((program, args.last().map(String::as_str)), ("curl", Some(STATE_URL)));
            self.1 += 1;
            Ok(Output { code: self.0, text: if self.0 == 0 { STATE.into() } else { "curl: (6) kein Netz".into() } })
        }
    }

    #[test]
    fn stand_wird_hoechstens_taeglich_geladen() {
        let dir = std::env::temp_dir().join(format!("mikos-finds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let now = std::time::SystemTime::now();
        assert_eq!(saved_state(&dir, now), (Releases::new(), true));
        // ohne Netz bleibt alles, wie es war
        assert!(load_state(&mut Netz(6, 0), &dir).is_none());
        assert!(saved_state(&dir, now).1);
        assert_eq!(load_state(&mut Netz(0, 0), &dir).unwrap().len(), 2);
        // „jetzt“ erst nach dem Schreiben nehmen, sonst kann die Datei jünger sein als „jetzt“
        let now = std::time::SystemTime::now();
        let (releases, stale) = saved_state(&dir, now);
        assert!(releases.len() == 2 && !stale);
        assert!(saved_state(&dir, now + std::time::Duration::from_secs(25 * 3600)).1, "nach einem Tag neu laden");
        // der Besuch wird gemerkt und wieder gelesen
        assert_eq!(last_visit(&dir), None);
        mark_visit(&dir, &load(), 7);
        let visit = last_visit(&dir).unwrap();
        assert!(visit.besucht == 7 && visit.namen.iter().any(|n| n == "ArtCraft") && visit.namen.iter().any(|n| n == "PhotoCraft"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mitgelieferte_liste() {
        let finds = parse(LIST).expect("fundstuecke.txt ist gültig");
        assert!(!finds.items.is_empty());
        let all: Vec<&Find> = finds.items.iter().flat_map(|f| std::iter::once(f).chain(&f.members)).collect();
        // keine doppelten Namen
        let mut names: Vec<&str> = all.iter().map(|f| f.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all.len(), "doppelter Name in fundstuecke.txt");
        // Kategorien zählen alles außer den Köpfen der Sammlungen
        let counted: usize = finds.categories.iter().map(|(_, n)| n).sum();
        assert_eq!(counted, all.iter().filter(|f| !f.collection).count());
        // AppImage-Quellen lassen sich wieder einlesen
        for f in all.iter().filter(|f| !f.appimage.is_empty()) {
            assert_eq!(appimage::parse_source(&f.appimage).map(|s| s.label()), Ok(f.appimage.clone()), "{}", f.name);
        }
    }

    #[test]
    fn eintraege_und_sammlungen() {
        let text = "@geprueft 2026-12-21\n\
            Internet | Post | | https://post.example | https://github.com/a/post | ja | Alpha | MIT | Mail\n\
            Sammlung | Kiste | | https://kiste.example | | nein | früh | | Vieles\n\
            Büro | Blatt | Kiste | https://kiste.example | https://codeberg.org/k/blatt | ja | Beta | GPL-3.0 | Tabellen\n\
            KI | Bild | Kiste | https://kiste.example | | nein | in Entwicklung | | Bilder\n";
        let finds = parse(text).unwrap();
        assert_eq!(finds.checked, "2026-12-21");
        assert_eq!(finds.items.len(), 2);
        assert_eq!(finds.items[0].appimage, "github:a/post");
        assert!(finds.items[1].collection);
        assert_eq!(finds.items[1].members.len(), 2);
        assert_eq!(finds.items[1].members[0].appimage, "gitea:codeberg.org/k/blatt");
        assert_eq!(finds.categories, vec![("Büro".to_string(), 1), ("Internet".to_string(), 1), ("KI".to_string(), 1)]);
    }

    #[test]
    fn fehler_mit_zeilennummer() {
        let ok = "Internet | Post | | https://p.example | https://github.com/a/b | ja | Alpha | MIT | Mail";
        let cases = [
            ("", "@geprueft"),
            ("@geprueft 21.12.2026\n", "Zeile 1: Datum"),
            ("@geprueft 2026-12-21\nInternet | Post | https://p.example", "Zeile 2: 9 Felder"),
            ("@geprueft 2026-12-21\nGarten | Post | | https://p.example | | nein | Alpha | | x", "unbekannte Kategorie"),
            ("@geprueft 2026-12-21\nInternet | Post | | http://p.example | | nein | Alpha | | x", "https"),
            ("@geprueft 2026-12-21\nInternet | Post | | https://p.example | | nein | fertig | | x", "unbekannter Stand"),
            ("@geprueft 2026-12-21\nInternet | Post | | https://p.example | https://example.org/x | ja | Alpha | | x", "braucht als Quelltext"),
            ("@geprueft 2026-12-21\nInternet | Post | | https://p.example | | vielleicht | Alpha | | x", "„ja“ oder „nein“"),
            ("@geprueft 2026-12-21\nInternet | Post | Fehlt | https://p.example | | nein | Alpha | | x", "nicht weiter oben"),
            ("@geprueft 2026-12-21\nSammlung | Leer | | https://p.example | | nein | Alpha | | x", "ist leer"),
            ("@geprueft 2026-12-21\nSammlung | K | | https://p.example | | ja | Alpha | | x", "„ja“ oder „nein“"),
        ];
        for (text, wanted) in cases {
            let err = parse(text).expect_err(text);
            assert!(err.contains(wanted), "{text}: {err}");
        }
        assert!(parse(&format!("@geprueft 2026-12-21\n{ok}")).is_ok());
    }
}
