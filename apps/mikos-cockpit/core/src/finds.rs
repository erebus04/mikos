//! Fundstücke (Reiter „Fundstücke“, seit 0.45.0): Projekte, die noch nicht fertig sind – zum Ansehen und
//! Ausprobieren. Die Liste steht in `data/fundstuecke.txt` und kommt mit dem Programm; beim Öffnen der Seite
//! geht nichts ins Netz. Installiert wird nur über die bestehenden Wege: Einträge mit AppImage übergibt die
//! Seite an Software › AppImages (dort Nachschlagen, Prüfsumme, Updates), alles andere öffnet die Webseite.

use serde::Serialize;

use crate::appimage;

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
            members: Vec::new(),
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

#[cfg(test)]
mod tests {
    use super::*;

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
