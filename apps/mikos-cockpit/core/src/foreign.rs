//! Hilfe bei Dateien für andere Systeme (seit 0.49): Wer eine `.exe`, `.msi`, `.deb` oder `.rpm` wählt, erfährt, was es
//! ist und welche App er unter MikOS stattdessen nimmt. Vorbild ist Zorin OS; die Liste ist eine eigene
//! ([`PROGRAMS`]).
//!
//! Die Datei wird nur gelesen, nie gestartet: ihr Anfang (woran man die Art erkennt) und bei Windows-Programmen der
//! Produktname aus den Angaben zur Version. Installiert wird hier nichts – die Seite führt zur App unter Entdecken.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use serde::Serialize;

/// Was man statt eines Windows-Programms nimmt.
pub const PROGRAMS: &str = include_str!("../data/fremde-programme.txt");
/// Mehr liest die Suche nach dem Produktnamen nicht.
const MAX_RESOURCES: u64 = 8 * 1024 * 1024;

/// Eine Datei für ein anderes System.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Foreign {
    /// `windows`, `deb` oder `rpm`
    pub kind: String,
    /// Dateiname
    pub file: String,
    /// das erkannte Programm (leer: nicht in der Liste)
    pub name: String,
    /// Das Programm gibt es auch für Linux (sonst: etwas mit demselben Zweck).
    pub same: bool,
    /// Paketnamen und Flatpak-Kennungen, in der Reihenfolge der Empfehlung
    pub packages: Vec<String>,
    pub hint: String,
    /// womit man sonst suchen kann
    pub query: String,
}

/// Endet der Name wie eine Datei für ein anderes System?
pub fn is_foreign_file(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| ["exe", "msi", "deb", "rpm"].contains(&e.to_lowercase().as_str()))
}

struct Program {
    words: Vec<String>,
    name: String,
    same: bool,
    packages: Vec<String>,
    hint: String,
}

fn programs(text: &str) -> Result<Vec<Program>, String> {
    let mut list = Vec::new();
    for (nr, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = line.split('|').map(str::trim).collect();
        let [words, name, how, packages, hint] = f[..] else { return Err(format!("Zeile {}: fünf Felder erwartet", nr + 1)) };
        if !["selbst", "ersatz"].contains(&how) || name.is_empty() || (packages.is_empty() && hint.is_empty()) {
            return Err(format!("Zeile {}: unvollständig", nr + 1));
        }
        list.push(Program {
            words: words.split(',').map(plain).filter(|w| !w.is_empty()).collect(),
            name: name.into(),
            same: how == "selbst",
            packages: packages.split_whitespace().map(String::from).collect(),
            hint: hint.into(),
        });
    }
    Ok(list)
}

/// Klein geschrieben, alles außer Buchstaben, Ziffern und „+“ als ein Leerzeichen.
fn plain(text: &str) -> String {
    let text: String = text.chars().map(|c| if c.is_alphanumeric() || c == '+' { c.to_ascii_lowercase() } else { ' ' }).collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Ein Suchwort aus einem Dateinamen: ohne Endung, Fassung und Wörter wie „setup“.
fn query(stem: &str) -> String {
    // „VSCodeUserSetup“ → „VS Code User Setup“
    let mut spaced = String::new();
    let mut before = ' ';
    for c in stem.chars() {
        if c.is_uppercase() && before.is_lowercase() {
            spaced.push(' ');
        }
        spaced.push(c);
        before = c;
    }
    const NOISE: [&str; 26] = ["setup", "installer", "install", "user", "win", "win32", "win64", "windows", "x64", "x86", "x32", "amd64", "arm64", "i386", "all", "64bit", "32bit", "64", "32", "86",
                               "bit", "stable", "latest", "full", "de", "en"];
    plain(&spaced)
        .split(' ')
        .filter(|w| !NOISE.contains(w) && !w.trim_start_matches('v').chars().all(|c| c.is_ascii_digit()))
        .take(3)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Kommt `words` als Folge ganzer Wörter in `text` vor?
fn holds(text: &str, words: &str) -> bool {
    format!(" {text} ").contains(&format!(" {words} "))
}

/// Der Produktname eines Windows-Programms aus seinen Angaben zur Version (leer: keiner gefunden).
fn product_name(file: &mut File) -> Option<String> {
    let mut at = |pos: u64, len: usize| -> Option<Vec<u8>> {
        file.seek(SeekFrom::Start(pos)).ok()?;
        let mut buf = vec![0u8; len];
        file.read_exact(&mut buf).ok()?;
        Some(buf)
    };
    let u16_at = |b: &[u8], o: usize| u16::from_le_bytes([b[o], b[o + 1]]);
    let u32_at = |b: &[u8], o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    let dos = at(0, 64)?;
    let pe = u64::from(u32_at(&dos, 60));
    let head = at(pe, 24)?;
    if &head[..4] != b"PE\0\0" {
        return None;
    }
    let sections = usize::from(u16_at(&head, 6)).min(96);
    let table = at(pe + 24 + u64::from(u16_at(&head, 20)), sections * 40)?;
    let resources = table.chunks(40).find(|s| s.starts_with(b".rsrc\0"))?;
    let (size, start) = (u64::from(u32_at(resources, 16)), u64::from(u32_at(resources, 20)));
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut data = Vec::new();
    file.take(size.min(MAX_RESOURCES)).read_to_end(&mut data).ok()?;
    let key: Vec<u8> = "ProductName\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
    let from = data.windows(key.len()).position(|w| w == key)? + key.len();
    let units: Vec<u16> = data[from..].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).skip_while(|u| *u == 0).take_while(|u| *u != 0).take(80).collect();
    let name: String = String::from_utf16_lossy(&units).chars().filter(|c| !c.is_control()).collect();
    let name = name.trim().to_string();
    (!name.is_empty()).then_some(name)
}

/// Sieht eine Datei an. `Err`: nicht lesbar, oder der Inhalt passt nicht zur Endung.
pub fn inspect(path: &Path) -> Result<Foreign, String> {
    let file_name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut file = File::open(path).map_err(|e| format!("Die Datei lässt sich nicht lesen: {e}"))?;
    let mut head = [0u8; 8];
    let read = file.read(&mut head).unwrap_or(0);
    let kind = match &head[..read] {
        [b'M', b'Z', ..] | [0xd0, 0xcf, 0x11, 0xe0, ..] => "windows",
        h if h.starts_with(b"!<arch>") => "deb",
        [0xed, 0xab, 0xee, 0xdb, ..] => "rpm",
        _ => return Err(format!("„{file_name}“ ist weder ein Programm noch ein Paket. Vielleicht ist der Download unvollständig.")),
    };
    let stem = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    // „code_1.99.0_amd64.deb“ und „code-1.99.0-1.x86_64.rpm“: Der Paketname steht vor der Fassung
    let stem = if kind == "windows" { stem } else { stem.split('_').next().unwrap_or("").split("-").take_while(|p| !p.starts_with(|c: char| c.is_ascii_digit())).collect::<Vec<_>>().join("-") };
    let product = if head[0] == b'M' { product_name(&mut file).unwrap_or_default() } else { String::new() };
    let texts = [plain(&product), plain(&stem), query(&stem)];
    let found = programs(PROGRAMS)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| p.words.iter().filter(|w| texts.iter().any(|t| holds(t, w))).map(String::len).max().map(|n| (n, p)))
        // das längste Stichwort; bei gleicher Länge der Eintrag, der zuerst steht
        .rev()
        .max_by_key(|(n, _)| *n)
        .map(|(_, p)| p);
    let search = if product.is_empty() { query(&stem) } else { query(&product) };
    Ok(match found {
        Some(p) => Foreign { kind: kind.into(), file: file_name, name: p.name, same: p.same, packages: p.packages, hint: p.hint, query: search },
        None => Foreign { kind: kind.into(), file: file_name, query: search, ..Foreign::default() },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Eine kleine Windows-Datei mit einem Produktnamen in den Ressourcen.
    fn windows(product: &str) -> Vec<u8> {
        let mut b = vec![0u8; 64];
        b[..2].copy_from_slice(b"MZ");
        b[60] = 64;
        let mut head = vec![0u8; 24];
        head[..4].copy_from_slice(b"PE\0\0");
        head[6] = 1;
        b.extend(head);
        let mut section = vec![0u8; 40];
        section[..6].copy_from_slice(b".rsrc\0");
        let mut data: Vec<u8> = vec![7; 10];
        data.extend(format!("ProductName\0\0{product}\0Rest").encode_utf16().flat_map(u16::to_le_bytes));
        section[16..20].copy_from_slice(&(data.len() as u32).to_le_bytes());
        section[20..24].copy_from_slice(&128u32.to_le_bytes());
        b.extend(section);
        b.extend(data);
        b
    }

    fn look(name: &str, content: &[u8]) -> Result<Foreign, String> {
        let dir = std::env::temp_dir().join(format!("mikos-fremd-{}-{}", std::process::id(), name.len()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, content).unwrap();
        let found = inspect(&path);
        let _ = std::fs::remove_dir_all(&dir);
        found
    }

    #[test]
    fn list_is_sound() {
        let list = programs(PROGRAMS).unwrap();
        assert!(list.len() > 80);
        let mut seen = std::collections::BTreeSet::new();
        for p in &list {
            assert!(!p.words.is_empty(), "{}", p.name);
            for w in &p.words {
                assert!(seen.insert(w.clone()), "doppeltes Stichwort: {w}");
            }
            for k in &p.packages {
                assert!(k.bytes().all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b)), "{k}");
            }
        }
    }

    #[test]
    fn windows_programs() {
        // am Produktnamen erkannt, der Dateiname sagt nichts
        let f = look("setup.exe", &windows("Adobe Acrobat Reader DC")).unwrap();
        assert_eq!((f.kind.as_str(), f.name.as_str(), f.same, f.packages[0].as_str()), ("windows", "Adobe Acrobat Reader", false, "okular"));
        // am Dateinamen erkannt; das längere Stichwort zählt („visual studio code“ vor „visual studio“)
        assert_eq!(look("npp.8.7.Installer.x64.exe", b"MZ").unwrap().name, "Notepad++");
        assert_eq!(look("VSCodeUserSetup-x64-1.99.0.exe", &windows("Visual Studio Code")).unwrap().packages[0], "code");
        assert_eq!(look("vlc-3.0.21-win64.exe", b"MZ").unwrap().packages, ["vlc"]);
        assert_eq!(look("7z2409-x64.msi", &[0xd0, 0xcf, 0x11, 0xe0, 0, 0, 0, 0]).unwrap().kind, "windows");
        // unbekannt: ein Suchwort bleibt übrig
        let f = look("SuperToolSetup_v2.3_x64.exe", b"MZ\0\0").unwrap();
        assert_eq!((f.name.as_str(), f.packages.len(), f.query.as_str()), ("", 0, "super tool"));
    }

    #[test]
    fn packages_and_wrong_files() {
        let f = look("code_1.99.0-1744_amd64.deb", b"!<arch>\ndebian-binary").unwrap();
        assert_eq!((f.kind.as_str(), f.query.as_str()), ("deb", "code"));
        let f = look("teamviewer-15.60.3-0.x86_64.rpm", &[0xed, 0xab, 0xee, 0xdb, 3, 0, 0, 0]).unwrap();
        assert_eq!((f.kind.as_str(), f.name.as_str()), ("rpm", "TeamViewer"));
        assert!(look("kaputt.exe", b"<html>").unwrap_err().contains("weder ein Programm"));
        assert!(inspect(Path::new("/gibt/es/nicht.exe")).is_err());
        assert!(is_foreign_file(Path::new("/tmp/A.EXE")) && is_foreign_file(Path::new("a.deb")) && !is_foreign_file(Path::new("a.flatpak")) && !is_foreign_file(Path::new("exe")));
    }
}
