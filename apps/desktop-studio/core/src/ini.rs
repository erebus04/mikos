//! Liest Einstellungsdateien im Format von KDE (und GTK): Gruppen in eckigen Klammern,
//! darunter `Schlüssel=Wert`.

use std::collections::HashMap;
use std::path::Path;

/// Inhalt einer Einstellungsdatei.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ini {
    groups: HashMap<String, HashMap<String, String>>,
}

impl Ini {
    /// Text einlesen. Unverständliche Zeilen werden überlesen.
    pub fn parse(text: &str) -> Self {
        let mut groups: HashMap<String, HashMap<String, String>> = HashMap::new();
        let mut current = String::new();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                // KDE schachtelt Gruppen als [A][B]; die ganze Zeile ist der Name: "A][B"
                current = line[1..line.len() - 1].to_string();
                continue;
            }
            if let Some((key, value)) = line.split_once('=') {
                // KDE hängt Kennzeichen an den Schlüssel: Schlüssel[$i]=Wert (unveränderlich), [$e] …
                let key = key.trim();
                let key = match key.find("[$") {
                    Some(pos) if key.ends_with(']') => key[..pos].trim_end(),
                    _ => key,
                };
                if !key.is_empty() {
                    groups.entry(current.clone()).or_default().insert(key.to_string(), value.trim().to_string());
                }
            }
        }
        Self { groups }
    }

    /// Datei einlesen; `None`, wenn es sie nicht gibt oder sie sich nicht lesen lässt.
    pub fn load(path: &Path) -> Option<Self> {
        std::fs::read_to_string(path).ok().map(|t| Self::parse(&t))
    }

    /// Wert eines Schlüssels. Geschachtelte Gruppen: `"A][B"`.
    pub fn get(&self, group: &str, key: &str) -> Option<&str> {
        self.groups.get(group)?.get(key).map(String::as_str)
    }

    /// Die Namen aller Gruppen, sortiert. Geschachtelte Gruppen heißen `"A][B"`.
    pub fn group_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.groups.keys().map(String::as_str).collect();
        names.sort_unstable();
        names
    }

    /// Werte eines Schlüssels aus allen Gruppen, deren Name auf `group_suffix` endet
    /// (für Dateien, in denen dieselbe Gruppe je Bildschirm einmal vorkommt). Nach Gruppenname sortiert.
    pub fn find_all(&self, group_suffix: &str, key: &str) -> Vec<&str> {
        let mut hits: Vec<(&str, &str)> = self.groups.iter()
            .filter(|(name, _)| name.ends_with(group_suffix))
            .filter_map(|(name, values)| values.get(key).map(|v| (name.as_str(), v.as_str())))
            .collect();
        hits.sort();
        hits.into_iter().map(|(_, v)| v).collect()
    }
}

/// Eine Einstellungsdatei zum Bearbeiten: Gruppen und Zeilen bleiben in ihrer Reihenfolge, so wie
/// sie in der Datei stehen; Kommentare und Kennzeichen (`[$i]`) bleiben erhalten. Gebraucht, wo eine
/// gespeicherte Datei von Plasma vor dem Zurückspielen angepasst wird.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IniDoc {
    /// (Name der Gruppe – leer für Zeilen vor der ersten Gruppe –, Zeilen ohne die Kopfzeile).
    /// Der erste Eintrag ist immer der Abschnitt vor der ersten Gruppe.
    sections: Vec<(String, Vec<String>)>,
}

impl Default for IniDoc {
    fn default() -> Self {
        Self { sections: vec![(String::new(), Vec::new())] }
    }
}

/// Schlüssel einer Zeile `Schlüssel[$i]=Wert`, ohne Kennzeichen; `None` bei Kommentaren und Leerzeilen.
fn line_key(line: &str) -> Option<&str> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
        return None;
    }
    let key = line.split_once('=')?.0.trim();
    let key = match key.find("[$") {
        Some(pos) if key.ends_with(']') => key[..pos].trim_end(),
        _ => key,
    };
    (!key.is_empty()).then_some(key)
}

impl IniDoc {
    /// Text einlesen. Kommt eine Gruppe mehrmals vor, landen ihre Zeilen bei der ersten.
    pub fn parse(text: &str) -> Self {
        let mut sections: Vec<(String, Vec<String>)> = vec![(String::new(), Vec::new())];
        let mut current = 0;
        for raw in text.lines() {
            let line = raw.trim();
            if line.starts_with('[') && line.ends_with(']') && line.len() > 1 {
                let name = &line[1..line.len() - 1];
                current = match sections.iter().position(|(n, _)| n == name) {
                    Some(i) => i,
                    None => {
                        sections.push((name.to_string(), Vec::new()));
                        sections.len() - 1
                    }
                };
                continue;
            }
            sections[current].1.push(raw.to_string());
        }
        Self { sections }
    }

    /// Die Namen der Gruppen in ihrer Reihenfolge (geschachtelte als `"A][B"`).
    pub fn group_names(&self) -> Vec<&str> {
        self.sections.iter().skip(1).map(|(n, _)| n.as_str()).collect()
    }

    fn section(&self, group: &str) -> Option<&Vec<String>> {
        self.sections.iter().skip(1).find(|(n, _)| n == group).map(|(_, l)| l)
    }

    /// Wert eines Schlüssels (der letzte, falls er mehrmals vorkommt).
    pub fn get(&self, group: &str, key: &str) -> Option<&str> {
        self.section(group)?.iter().rev()
            .find(|l| line_key(l) == Some(key))
            .and_then(|l| l.split_once('=')).map(|(_, v)| v.trim())
    }

    /// Die Zeilen einer Gruppe, ohne Kopfzeile.
    pub fn lines(&self, group: &str) -> Option<&[String]> {
        self.section(group).map(Vec::as_slice)
    }

    /// Setzt einen Wert. Vorhandene Zeilen des Schlüssels werden ersetzt (Kennzeichen entfallen),
    /// sonst kommt eine Zeile hinzu; die Gruppe wird bei Bedarf angelegt.
    pub fn set(&mut self, group: &str, key: &str, value: &str) {
        let line = format!("{key}={value}");
        let index = match self.sections.iter().skip(1).position(|(n, _)| n == group) {
            Some(i) => i + 1,
            None => {
                self.sections.push((group.to_string(), Vec::new()));
                self.sections.len() - 1
            }
        };
        let lines = &mut self.sections[index].1;
        let mut placed = false;
        lines.retain_mut(|l| {
            if line_key(l) != Some(key) {
                return true;
            }
            if placed {
                return false;
            }
            *l = line.clone();
            placed = true;
            true
        });
        if !placed {
            // vor den Leerzeilen am Ende der Gruppe einfügen
            let at = lines.iter().rposition(|l| !l.trim().is_empty()).map_or(0, |i| i + 1);
            lines.insert(at, line);
        }
    }

    /// Entfernt einen Schlüssel aus einer Gruppe.
    pub fn remove_key(&mut self, group: &str, key: &str) {
        if let Some((_, lines)) = self.sections.iter_mut().skip(1).find(|(n, _)| n == group) {
            lines.retain(|l| line_key(l) != Some(key));
        }
    }

    /// Entfernt alle Gruppen, auf die `wanted` zutrifft.
    pub fn remove_groups(&mut self, wanted: impl Fn(&str) -> bool) {
        let mut first = true;
        self.sections.retain(|(name, _)| std::mem::take(&mut first) || !wanted(name));
    }

    /// Fügt eine Gruppe mit diesen Zeilen an; gibt es sie schon, werden ihre Zeilen ersetzt.
    pub fn put_group(&mut self, group: &str, lines: Vec<String>) {
        match self.sections.iter_mut().skip(1).find(|(n, _)| n == group) {
            Some((_, old)) => *old = lines,
            None => self.sections.push((group.to_string(), lines)),
        }
    }

    /// Wieder als Text, mit einer Leerzeile zwischen den Gruppen.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        for (i, (name, lines)) in self.sections.iter().enumerate() {
            let body: Vec<&String> = {
                let end = lines.iter().rposition(|l| !l.trim().is_empty()).map_or(0, |e| e + 1);
                lines[..end].iter().collect()
            };
            if i > 0 {
                if !out.is_empty() && !out.ends_with("\n\n") {
                    out.push('\n');
                }
                out.push_str(&format!("[{name}]\n"));
            } else if body.is_empty() {
                continue;
            }
            for line in body {
                out.push_str(line);
                out.push('\n');
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liest_gruppen_und_werte() {
        let ini = Ini::parse("[General]\nColorScheme=ColloidDarkNord\n\n[KDE]\nwidgetStyle = kvantum\n# Kommentar\nLookAndFeelPackage=org.mikos.desktop\n");
        assert_eq!(ini.get("General", "ColorScheme"), Some("ColloidDarkNord"));
        assert_eq!(ini.get("KDE", "widgetStyle"), Some("kvantum"));
        assert_eq!(ini.get("KDE", "LookAndFeelPackage"), Some("org.mikos.desktop"));
        assert_eq!(ini.get("KDE", "fehlt"), None);
        assert_eq!(ini.get("Fehlt", "widgetStyle"), None);
    }

    #[test]
    fn kennzeichen_am_schluessel_und_geschachtelte_gruppen() {
        let ini = Ini::parse("[Containments][1][Wallpaper]\nImage[$i]=file:///x.png\n[org.kde.kdecoration2]\nlibrary[$ie]=org.kde.kwin.aurorae\n");
        assert_eq!(ini.get("Containments][1][Wallpaper", "Image"), Some("file:///x.png"));
        assert_eq!(ini.get("org.kde.kdecoration2", "library"), Some("org.kde.kwin.aurorae"));
    }

    #[test]
    fn werte_aus_allen_gruppen_mit_gleichem_ende() {
        let ini = Ini::parse("[Containments][2][Wallpaper][org.kde.image][General]\nImage=b\n[Containments][1][Wallpaper][org.kde.image][General]\nImage=a\n[Containments][1][General]\nImage=nein\n");
        assert_eq!(ini.find_all("][Wallpaper][org.kde.image][General", "Image"), vec!["a", "b"]);
        assert!(ini.find_all("][Wallpaper][org.kde.image][General", "Fehlt").is_empty());
    }

    #[test]
    fn namen_der_gruppen_sortiert() {
        let ini = Ini::parse("[B]\nx=1\n[A][2]\ny=2\n[A]\nz=3\n[Leer]\n");
        assert_eq!(ini.group_names(), vec!["A", "A][2", "B"]);
    }

    #[test]
    fn werte_mit_gleichheitszeichen_und_ohne_gruppe() {
        let ini = Ini::parse("frei=1\n[A]\nbefehl=a=b=c\nkaputte zeile\n=ohne schluessel\n");
        assert_eq!(ini.get("", "frei"), Some("1"));
        assert_eq!(ini.get("A", "befehl"), Some("a=b=c"));
    }

    #[test]
    fn bearbeiten_behaelt_reihenfolge_und_kennzeichen() {
        let text = "# Kopf\n[B]\nx[$i]=1\ny=2\n\n[A][1]\nz=3\n";
        let mut doc = IniDoc::parse(text);
        assert_eq!(doc.to_text(), "# Kopf\n\n[B]\nx[$i]=1\ny=2\n\n[A][1]\nz=3\n");
        assert_eq!(doc.group_names(), vec!["B", "A][1"]);
        assert_eq!(doc.get("B", "x"), Some("1"));
        doc.set("B", "y", "neu");
        doc.set("B", "w", "4");
        doc.set("C][D", "k", "v");
        doc.remove_key("A][1", "z");
        assert_eq!(doc.to_text(), "# Kopf\n\n[B]\nx[$i]=1\ny=neu\nw=4\n\n[A][1]\n\n[C][D]\nk=v\n");
        doc.remove_groups(|g| g.starts_with("A]["));
        doc.put_group("C][D", vec!["k=w".to_string()]);
        doc.put_group("E", vec!["e=1".to_string()]);
        assert_eq!(doc.group_names(), vec!["B", "C][D", "E"]);
        assert_eq!(doc.lines("C][D").unwrap(), ["k=w".to_string()]);
        // was IniDoc schreibt, liest Ini genauso
        let back = Ini::parse(&doc.to_text());
        assert_eq!(back.get("B", "y"), Some("neu"));
        assert_eq!(back.get("E", "e"), Some("1"));
    }

    #[test]
    fn leere_datei_bekommt_gruppen() {
        let mut doc = IniDoc::default();
        doc.set("A", "x", "1");
        assert_eq!(doc.to_text(), "[A]\nx=1\n");
        assert_eq!(IniDoc::parse(""), IniDoc::default());
    }

    #[test]
    fn doppelte_gruppen_werden_zusammengelegt() {
        let doc = IniDoc::parse("[A]\nx=1\n[B]\ny=2\n[A]\nx=3\n");
        assert_eq!(doc.group_names(), vec!["A", "B"]);
        assert_eq!(doc.get("A", "x"), Some("3"));
    }
}
