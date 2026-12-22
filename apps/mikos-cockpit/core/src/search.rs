//! Die Suche über alle Seiten (Strg+K, seit 0.46): Aus ein paar Buchstaben wird das Ziel – Reiter, Unterreiter und
//! Abschnitt. Die Ziele stehen in `data/suche.txt`. Gesucht wird nur dort, im Speicher; Programme, Dateien oder das
//! Netz fasst die Suche nicht an.

use serde::Serialize;

/// Die Ziele: `Titel | Reiter/Unterreiter | Abschnitt | Stichworte`.
pub const LIST: &str = include_str!("../data/suche.txt");
/// So viele Treffer zeigt die Suche höchstens.
pub const LIMIT: usize = 9;

/// Ein Ziel der Suche.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    pub title: String,
    pub main: String,
    pub sub: String,
    /// Überschrift auf der Seite, zu der gesprungen wird; leer: Anfang der Seite
    pub section: String,
    #[serde(skip)]
    words: String,
    #[serde(skip)]
    suggested: bool,
}

/// Kleinbuchstaben, Umlaute und ß ohne Punkte: „Größe“ und „grosse“ sind dasselbe.
fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            'ä' => out.push('a'),
            'ö' => out.push('o'),
            'ü' => out.push('u'),
            'ß' => out.push_str("ss"),
            c if c.is_alphanumeric() => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}

/// Liest die Liste; eine Zeile, die nicht passt, ist ein Fehler mit Zeilennummer.
pub fn parse(text: &str) -> Result<Vec<Target>, String> {
    let mut targets = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('|').map(str::trim).collect();
        let [title, place, section, words] = fields[..] else {
            return Err(format!("Zeile {}: 4 Felder erwartet, {} gefunden", index + 1, fields.len()));
        };
        let (main, sub) = place.split_once('/').unwrap_or((place, ""));
        let suggested = title.starts_with('*');
        let title = title.trim_start_matches('*');
        if title.is_empty() || main.is_empty() {
            return Err(format!("Zeile {}: Titel oder Ziel fehlt", index + 1));
        }
        targets.push(Target { title: title.into(), main: main.into(), sub: sub.into(), section: section.into(), words: fold(words), suggested });
    }
    Ok(targets)
}

/// Wie gut ein Wort auf ein Ziel passt (kleiner ist besser); `None`: gar nicht.
fn rank(word: &str, title: &str, words: &str) -> Option<u32> {
    if title == word {
        Some(0)
    } else if title.starts_with(word) {
        Some(1)
    } else if title.split(' ').any(|t| t.starts_with(word)) {
        Some(2)
    } else if words.split(' ').any(|w| w == word) {
        Some(3)
    } else if words.split(' ').any(|w| w.starts_with(word)) {
        Some(4)
    } else if word.chars().count() >= 3 && title.contains(word) {
        Some(5)
    } else if word.chars().count() >= 3 && words.contains(word) {
        Some(6)
    } else {
        None
    }
}

/// Sucht: Jedes Wort muss passen, das beste Ziel steht oben. Ohne Eingabe die Vorschläge.
pub fn find(query: &str) -> Vec<Target> {
    let targets = parse(LIST).unwrap_or_default();
    let folded = fold(query);
    let wanted: Vec<&str> = folded.split_whitespace().collect();
    if wanted.is_empty() {
        return targets.into_iter().filter(|t| t.suggested).take(LIMIT).collect();
    }
    let mut hits: Vec<(u32, Target)> = targets
        .into_iter()
        .filter_map(|t| {
            let title = fold(&t.title);
            let sum = wanted.iter().map(|w| rank(w, &title, &t.words)).sum::<Option<u32>>()?;
            Some((sum, t))
        })
        .collect();
    hits.sort_by_key(|(sum, _)| *sum); // stabil: bei Gleichstand gilt die Reihenfolge der Datei
    hits.into_iter().map(|(_, t)| t).take(LIMIT).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(query: &str) -> String {
        find(query).first().map(|t| t.title.clone()).unwrap_or_default()
    }

    #[test]
    fn findet_was_man_tippt() {
        assert_eq!(first("warte"), "Wartezeit im Bootmenü");
        assert_eq!(first("Bootmenue timeout"), "", "beide Wörter müssen passen; „ue“ ist nicht „ü“");
        assert_eq!(first("bootmenu sekunden"), "Wartezeit im Bootmenü");
        assert_eq!(first("HINTERGRUND"), "Wallpaper wechseln");
        assert_eq!(first("darkmode"), "Hell oder Dunkel");
        assert_eq!(first("backup"), "Sicherung einrichten");
        assert_eq!(first("rollback"), "Zu einem früheren Stand zurück");
        assert_eq!(first("snap"), "Snapshots");
        assert_eq!(first("smart"), "Platten und SMART");
        assert_eq!(first("drucker"), "Drucker einrichten");
        assert!(find("xyzzy").is_empty());
        // ohne Eingabe die Vorschläge
        let suggested = find("  ");
        assert!((5..=LIMIT).contains(&suggested.len()) && suggested.iter().all(|t| t.suggested));
        assert!(find("e").len() <= LIMIT);
    }

    /// Jedes Ziel gibt es wirklich: Reiter und Unterreiter stehen in Main.qml, der Abschnitt als Überschrift in einer Seite.
    #[test]
    fn alle_ziele_gibt_es() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../app/qml");
        let read = |f: &std::path::Path| std::fs::read_to_string(f).unwrap();
        let main_qml = read(&dir.join("Main.qml"));
        let pages: String = std::fs::read_dir(&dir).unwrap().map(|e| read(&e.unwrap().path())).collect();
        let targets = parse(LIST).unwrap();
        assert!(targets.len() > 30);
        let block = |main: &str| main_qml.split(&format!("\"{main}\": [")).nth(1).and_then(|t| t.split(']').next()).unwrap_or("").to_string();
        for t in &targets {
            assert!(t.main == "info" || main_qml.contains(&format!("{{ id: \"{}\", text:", t.main)), "Reiter {}", t.main);
            assert!(t.sub.is_empty() || block(&t.main).contains(&format!("id: \"{}\"", t.sub)), "Unterreiter {}/{}", t.main, t.sub);
            assert!(t.section.is_empty() || pages.contains(&format!("heading: \"{}\"", t.section)), "Abschnitt „{}“", t.section);
        }
        // kein Titel zweimal
        let mut titles: Vec<&str> = targets.iter().map(|t| t.title.as_str()).collect();
        titles.sort_unstable();
        titles.dedup();
        assert_eq!(titles.len(), targets.len());
    }

    #[test]
    fn fehlerhafte_zeilen() {
        assert!(parse("nur ein Feld").unwrap_err().contains("Zeile 1"));
        assert!(parse("# x\n | system | | wort").unwrap_err().contains("Zeile 2"));
        assert!(!parse("Titel | drucker | | wort").unwrap()[0].suggested);
    }
}
