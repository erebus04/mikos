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
}
