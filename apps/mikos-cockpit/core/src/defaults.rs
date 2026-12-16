//! Die Vorgaben-Datei von MikOS: `/usr/share/mikos/defaults.conf` (Format: docs/VORGABEN.md).

use std::collections::HashMap;
use std::path::Path;

/// Die Grundeinstellungen eines MikOS-Systems.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Defaults {
    values: HashMap<String, String>,
}

impl Defaults {
    /// Text einlesen: je Zeile `SCHLUESSEL="Wert"`, Kommentare mit `#`.
    /// Unbekannte Schlüssel bleiben einfach stehen, unverständliche Zeilen werden überlesen.
    pub fn parse(text: &str) -> Self {
        let mut values = HashMap::new();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else { continue };
            let key = key.trim();
            if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                continue;
            }
            values.insert(key.to_string(), unquote(value.trim()).to_string());
        }
        Self { values }
    }

    /// Datei einlesen. `None` heißt: Das ist kein MikOS-System (docs/VORGABEN.md, Regel 1).
    pub fn load(path: &Path) -> Option<Self> {
        std::fs::read_to_string(path).ok().map(|t| Self::parse(&t))
    }

    /// Wert eines Schlüssels; leere Werte gelten als nicht gesetzt.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str).filter(|v| !v.is_empty())
    }

    /// Fassung der Datei (`MIKOS_DEFAULTS_VERSION`).
    pub fn version(&self) -> Option<&str> {
        self.get("MIKOS_DEFAULTS_VERSION")
    }
}

fn unquote(value: &str) -> &str {
    for q in ['"', '\''] {
        if value.len() >= 2 && value.starts_with(q) && value.ends_with(q) {
            return &value[1..value.len() - 1];
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liest_die_schreibweise_der_vorgaben_datei() {
        let d = Defaults::parse("# Kommentar\nMIKOS_DEFAULTS_VERSION=\"1\"\nOS_NAME=\"MikOS\"\nLAYOUT_COMMAND=\"mikos-look --layout\"\nACCENT_COLOR='#6cb4ee'\nOHNE=wert\nLEER=\"\"\n");
        assert_eq!(d.version(), Some("1"));
        assert_eq!(d.get("OS_NAME"), Some("MikOS"));
        assert_eq!(d.get("LAYOUT_COMMAND"), Some("mikos-look --layout"));
        assert_eq!(d.get("ACCENT_COLOR"), Some("#6cb4ee"));
        assert_eq!(d.get("OHNE"), Some("wert"));
        assert_eq!(d.get("LEER"), None);
        assert_eq!(d.get("UNBEKANNT"), None);
    }

    #[test]
    fn ueberliest_unverstaendliches() {
        let d = Defaults::parse("kein zuweisung\n=wert\nMIT LEERZEICHEN=\"x\"\nGUT=\"ja\"\n");
        assert_eq!(d.get("GUT"), Some("ja"));
        assert_eq!(d.get("MIT LEERZEICHEN"), None);
    }

    #[test]
    fn die_echte_vorgaben_datei_aus_dem_repo() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../branding/defaults.conf");
        let d = Defaults::load(&path).expect("branding/defaults.conf fehlt");
        for key in ["OS_NAME", "LOOK_AND_FEEL", "COLOR_SCHEME", "PLASMA_THEME", "WIDGET_STYLE", "GTK_THEME",
                    "ICON_THEME", "CURSOR_THEME", "DECORATION_LIBRARY", "DECORATION_THEME", "APPLY_COMMAND"] {
            assert!(d.get(key).is_some(), "Schlüssel {key} fehlt in branding/defaults.conf");
        }
        // Breeze zeichnet die Qt-Programme (Kvantum gibt es seit dem 15.12.2026 nicht mehr)
        assert_eq!(d.get("WIDGET_STYLE"), Some("Breeze"));
        assert!(d.get("KVANTUM_THEME").is_none() && d.get("KVANTUM_DIR").is_none() && d.get("LIGHT_KVANTUM_THEME").is_none());
    }
}
