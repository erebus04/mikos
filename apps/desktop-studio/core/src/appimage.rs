//! AppImages (seit 0.28): Dateien ins Startmenü aufnehmen, ihre Quelle festhalten und neuere
//! Fassungen anbieten.
//!
//! - **Ablage:** `~/Applications`. Je App ein Starter `mikos-appimage-<kennung>.desktop` unter
//!   `~/.local/share/applications`; er trägt in `X-MikOS-*`-Zeilen, was die App dazu weiß (Datei,
//!   Quelle, Stand). Die Starter sind das einzige Verzeichnis – es gibt keine zweite Liste, die
//!   davon abweichen könnte.
//! - **Quelle:** ein GitHub-Projekt (`github:besitzer/projekt`) – vom Benutzer genannt oder aus
//!   der im AppImage eingebetteten Angabe gelesen (`gh-releases-zsync|…` im ELF-Abschnitt
//!   `.upd_info`, AppImage-Spezifikation). Andere Quellen (zsync-Adresse, GitLab, Codeberg) werden
//!   erkannt und benannt, aber noch nicht abgefragt.
//! - **Lesen ohne Starten:** Name, Symbol und Fassung kommen aus dem Dateisystem im AppImage
//!   (`unsquashfs` ab dem Ende des ELF-Kopfteils). Das AppImage wird dafür **nicht** ausgeführt.
//!   Geht das nicht (anderes Dateisystem, Typ 1), bleibt der Dateiname.
//! - **Prüfen:** Heruntergeladenes muss in der Größe und – wo GitHub sie nennt – in der
//!   SHA-256-Summe zu den Angaben des Releases passen und eine ELF-Datei sein. Den Inhalt prüft
//!   niemand: Ein AppImage läuft ohne Sandbox mit den Rechten des Benutzers.
//! - **Ohne Verwalterrechte:** alles liegt im Ordner des Benutzers; `pkexec` kommt nicht vor.
//!
//! Befehle laufen über [`Runner`] (`unsquashfs`, `curl`, `sha256sum`), damit Tests ohne Netz und
//! ohne die Programme auskommen.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::env::Env;
use crate::run::Runner;

/// Vorsilbe der Starter-Dateien.
pub const ENTRY_PREFIX: &str = "mikos-appimage-";
/// So lange gilt eine Abfrage bei GitHub (Sekunden). Ohne Anmeldung erlaubt GitHub 60 Abfragen je
/// Stunde und Anschluss.
pub const CHECK_INTERVAL: u64 = 6 * 3600;
/// Größte Datei, die heruntergeladen wird (4 GiB).
const MAX_DOWNLOAD: u64 = 4 << 30;
/// Größtes Symbol, das übernommen wird.
const MAX_ICON: u64 = 4 << 20;

/// Wo alles liegt.
#[derive(Debug, Clone)]
pub struct Paths {
    /// `~/Applications`
    pub apps: PathBuf,
    /// `~/.local/share/applications`
    pub entries: PathBuf,
    /// Symbole der AppImages
    pub icons: PathBuf,
    /// Zwischenablage (Auspacken, Stand der Abfragen)
    pub cache: PathBuf,
}

impl Paths {
    pub fn from_env(env: &Env) -> Self {
        let cache = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| env.home.join(".cache"))
            .join(crate::env::APP_DIR);
        Self { apps: env.home.join("Applications"), entries: env.data_home.join("applications"), icons: env.app_data().join("appimage-icons"), cache }
    }

    /// Alles unter einem Ordner (Tests).
    pub fn under(root: &Path) -> Self {
        Self { apps: root.join("Applications"), entries: root.join("share/applications"), icons: root.join("share/icons"), cache: root.join("cache") }
    }

    fn entry_file(&self, id: &str) -> PathBuf {
        self.entries.join(format!("{ENTRY_PREFIX}{id}.desktop"))
    }

    fn state_file(&self) -> PathBuf {
        self.cache.join("appimage-updates.json")
    }
}

/// Woher neue Fassungen kommen.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Source {
    pub owner: String,
    pub repo: String,
    /// leer: das neueste Release; sonst ein festes Tag (etwa `continuous`, `nightly`)
    pub channel: String,
    /// Muster des Dateinamens im Release (`*` für Wechselndes); leer: die einzige passende Datei
    pub pattern: String,
}

impl Source {
    /// `github:besitzer/projekt`
    pub fn label(&self) -> String {
        format!("github:{}/{}", self.owner, self.repo)
    }

    pub fn page(&self) -> String {
        format!("https://github.com/{}/{}", self.owner, self.repo)
    }

    fn api(&self) -> String {
        if self.channel.is_empty() {
            format!("https://api.github.com/repos/{}/{}/releases/latest", self.owner, self.repo)
        } else {
            format!("https://api.github.com/repos/{}/{}/releases/tags/{}", self.owner, self.repo, self.channel)
        }
    }
}

fn valid_part(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && !s.starts_with(['-', '.'])
        && s != ".."
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn valid_channel(s: &str) -> bool {
    s.len() <= 100 && !s.starts_with('-') && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'+'))
}

/// Ein GitHub-Projekt aus dem, was jemand einfügt: die Adresse der Projektseite (auch mit
/// `/releases/…` dahinter), `github.com/a/b`, `github:a/b` oder `a/b`.
pub fn parse_project(input: &str) -> Result<(String, String), String> {
    let t = input.trim();
    let rest = ["https://github.com/", "http://github.com/", "https://www.github.com/", "github.com/", "www.github.com/", "github:"]
        .iter()
        .find_map(|p| t.strip_prefix(p))
        .unwrap_or(t);
    if rest.contains("://") || rest.contains(' ') {
        return Err("Das ist keine Adresse eines GitHub-Projekts. Erwartet: https://github.com/besitzer/projekt".into());
    }
    let rest = rest.split(['?', '#']).next().unwrap_or("");
    let mut parts = rest.split('/').filter(|p| !p.is_empty());
    let (Some(owner), Some(repo)) = (parts.next(), parts.next()) else {
        return Err("Erwartet: https://github.com/besitzer/projekt".into());
    };
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    if !valid_part(owner) || !valid_part(repo) {
        return Err("Besitzer oder Projekt enthalten unerwartete Zeichen.".into());
    }
    Ok((owner.to_string(), repo.to_string()))
}

/// Die eingebettete Update-Angabe eines AppImage deuten. `Ok(None)`: keine Angabe.
/// `Err`: eine Angabe, die MikOS Cockpit (noch) nicht abfragen kann – der Text sagt, welche.
pub fn parse_update_info(info: &str) -> Result<Option<Source>, String> {
    let info = info.trim();
    if info.is_empty() {
        return Ok(None);
    }
    let parts: Vec<&str> = info.split('|').collect();
    match parts[0] {
        "gh-releases-zsync" if parts.len() == 5 => {
            let (owner, repo, tag) = (parts[1], parts[2], parts[3]);
            if !valid_part(owner) || !valid_part(repo) || !valid_channel(tag) {
                return Err("Die eingebettete Quelle (GitHub) ist nicht lesbar.".into());
            }
            let pattern = parts[4].strip_suffix(".zsync").unwrap_or(parts[4]);
            let pattern_ok = pattern.len() <= 200 && !pattern.contains('/') && pattern.chars().all(|c| !c.is_control());
            // „latest“ und seine Spielarten (latest-pre, latest-all): das neueste Release
            let channel = if tag.starts_with("latest") { "" } else { tag };
            Ok(Some(Source { owner: owner.into(), repo: repo.into(), channel: channel.into(), pattern: if pattern_ok { pattern.into() } else { String::new() } }))
        }
        "zsync" => Err("Eingebettete Quelle: eine zsync-Adresse – die fragt MikOS Cockpit noch nicht ab.".into()),
        "gl-releases-zsync" => Err("Eingebettete Quelle: GitLab – die fragt MikOS Cockpit noch nicht ab.".into()),
        "cb-releases-zsync" | "gitea-releases-zsync" | "forgejo-releases-zsync" => {
            Err("Eingebettete Quelle: Codeberg/Gitea – die fragt MikOS Cockpit noch nicht ab.".into())
        }
        other => Err(format!("Eingebettete Quelle unbekannter Art ({}).", clean(other, 40))),
    }
}

// --- Die Datei lesen ------------------------------------------------------------------------------

/// Was der Kopf einer Datei verrät.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Header {
    /// 0: keine ELF-Datei; 1, 2: AppImage dieses Typs; 9: ELF ohne AppImage-Kennung
    pub kind: u8,
    /// Ende des ELF-Kopfteils – dort beginnt bei Typ 2 das Dateisystem
    pub payload: u64,
    /// die eingebettete Update-Angabe (leer: keine)
    pub update_info: String,
}

fn le16(b: &[u8], at: usize) -> u64 {
    u64::from(u16::from_le_bytes([b[at], b[at + 1]]))
}
fn le32(b: &[u8], at: usize) -> u64 {
    u64::from(u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]))
}
fn le64(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3], b[at + 4], b[at + 5], b[at + 6], b[at + 7]])
}

/// Liest den ELF-Kopf (64 Bit, x86-64-üblich) und den Abschnitt `.upd_info`. Liest höchstens
/// einige Kilobyte, gleich wie groß die Datei ist.
pub fn read_header(path: &Path) -> std::io::Result<Header> {
    let mut f = fs::File::open(path)?;
    let mut head = [0u8; 64];
    if f.read_exact(&mut head).is_err() || &head[..4] != b"\x7fELF" {
        return Ok(Header::default());
    }
    let kind = match &head[8..11] {
        b"AI\x02" => 2,
        b"AI\x01" => 1,
        _ => 9,
    };
    // nur 64 Bit, Little Endian – alles andere bleibt ohne Einzelheiten
    if head[4] != 2 || head[5] != 1 {
        return Ok(Header { kind, ..Header::default() });
    }
    let (shoff, shentsize, shnum, shstrndx) = (le64(&head, 0x28), le16(&head, 0x3a), le16(&head, 0x3c), le16(&head, 0x3e));
    if shentsize != 64 || shnum == 0 || shnum > 256 || shstrndx >= shnum {
        return Ok(Header { kind, ..Header::default() });
    }
    // Unsinnige Stellen (hinter dem Dateiende) sind kein Fehler der Platte, nur keine Angabe.
    let mut read_at = |off: u64, len: u64| -> Option<Vec<u8>> {
        let mut buf = vec![0u8; len as usize];
        f.seek(SeekFrom::Start(off)).ok()?;
        f.read_exact(&mut buf).ok()?;
        Some(buf)
    };
    let Some(table) = read_at(shoff, shentsize * shnum) else {
        return Ok(Header { kind, ..Header::default() });
    };
    let payload = shoff + shentsize * shnum;
    let section = |i: u64| &table[(i * 64) as usize..(i * 64 + 64) as usize];
    // Namen der Abschnitte
    let strtab = section(shstrndx);
    let (str_off, str_size) = (le64(strtab, 0x18), le64(strtab, 0x20).min(16 * 1024));
    let Some(names) = read_at(str_off, str_size) else {
        return Ok(Header { kind, payload, ..Header::default() });
    };
    let mut update_info = String::new();
    for i in 0..shnum {
        let s = section(i);
        let name_at = le32(s, 0) as usize;
        let name = names.get(name_at..).and_then(|n| n.split(|b| *b == 0).next()).unwrap_or(&[]);
        if name == b".upd_info" {
            let (off, size) = (le64(s, 0x18), le64(s, 0x20).min(2048));
            if let Some(raw) = read_at(off, size) {
                let text = raw.split(|b| *b == 0).next().unwrap_or(&[]);
                if text.iter().all(|b| (0x20..0x7f).contains(b)) {
                    update_info = String::from_utf8_lossy(text).trim().to_string();
                }
            }
            break;
        }
    }
    Ok(Header { kind, payload, update_info })
}

/// Was sich über ein AppImage sagen lässt, ohne es zu starten.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inspect {
    pub path: String,
    pub file_name: String,
    pub size: u64,
    /// siehe [`Header::kind`]
    pub kind: u8,
    /// Name, Symbol und Fassung stammen aus dem AppImage (sonst: nur der Dateiname)
    pub read: bool,
    pub name: String,
    pub comment: String,
    pub version: String,
    /// Kennung, unter der die App geführt wird
    pub id: String,
    /// das ausgepackte Symbol (leer: keines)
    pub icon: String,
    /// die eingebettete Quelle, soweit abfragbar
    pub source: Option<Source>,
    /// die eingebettete Angabe im Wortlaut und, falls nicht abfragbar, warum
    pub update_info: String,
    pub source_note: String,
    /// unter dieser Kennung gibt es schon eine App – Hinzufügen ersetzt deren Datei
    pub replaces: bool,
    #[serde(skip)]
    categories: String,
    #[serde(skip)]
    wm_class: String,
    #[serde(skip)]
    terminal: bool,
}

/// Einzeiler ohne Steuerzeichen, gekürzt.
fn clean(text: &str, max: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_string()
}

/// Kennung aus einem Namen: Kleinbuchstaben, Ziffern, Bindestriche.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        let c = match c {
            'ä' | 'Ä' => "ae".to_string(),
            'ö' | 'Ö' => "oe".to_string(),
            'ü' | 'Ü' => "ue".to_string(),
            'ß' => "ss".to_string(),
            c if c.is_ascii_alphanumeric() => c.to_ascii_lowercase().to_string(),
            _ => "-".to_string(),
        };
        if c == "-" && (out.is_empty() || out.ends_with('-')) {
            continue;
        }
        out.push_str(&c);
    }
    let out: String = out.trim_end_matches('-').chars().take(48).collect();
    out.trim_end_matches('-').to_string()
}

/// Der Name, den ein Dateiname nahelegt: ohne Endung, Fassung und Architektur.
pub fn name_from_file(file: &str) -> String {
    let lower = file.to_ascii_lowercase();
    let stem = if lower.ends_with(".appimage") { &file[..file.len() - 9] } else { file };
    let mut words = Vec::new();
    for w in stem.split(['-', '_', ' ']) {
        let l = w.to_ascii_lowercase();
        let version = l.trim_start_matches('v').chars().next().is_some_and(|c| c.is_ascii_digit());
        if version || ["x86", "x64", "amd64", "linux", "x86_64", "64", "aarch64", "arm64", "glibc", "appimage", "latest", "continuous", "nightly"].contains(&l.as_str()) {
            break;
        }
        if !w.is_empty() {
            words.push(w);
        }
    }
    let name = if words.is_empty() { stem.to_string() } else { words.join(" ") };
    clean(&name, 80)
}

/// Ein Wert aus dem Abschnitt `[Desktop Entry]`; `Name` und `Comment` bevorzugt deutsch.
fn desktop_value(text: &str, key: &str) -> String {
    let mut inside = false;
    let (mut plain, mut german) = (None, None);
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == "[Desktop Entry]";
            continue;
        }
        if !inside {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            if k == key && plain.is_none() {
                plain = Some(v.trim());
            } else if k.strip_prefix(key).is_some_and(|r| r == "[de]") && german.is_none() {
                german = Some(v.trim());
            }
        }
    }
    german.or(plain).unwrap_or("").to_string()
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// Liegt `path` wirklich in `dir` (nach dem Auflösen von Verweisen) und ist eine gewöhnliche Datei
/// in vernünftiger Größe?
fn inside(dir: &Path, path: &Path) -> Option<PathBuf> {
    let real = fs::canonicalize(path).ok()?;
    let base = fs::canonicalize(dir).ok()?;
    let meta = fs::metadata(&real).ok()?;
    (real.starts_with(&base) && meta.is_file() && meta.len() > 0 && meta.len() <= MAX_ICON).then_some(real)
}

fn is_image(p: &Path) -> bool {
    matches!(p.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref(), Some("png" | "svg"))
}

/// Packt aus einem AppImage vom Typ 2 nur Starter und Symbole der obersten Ebene nach `dir`.
/// `true`, wenn ein Starter herauskam.
fn unpack_meta(runner: &mut dyn Runner, path: &Path, payload: u64, dir: &Path, extra: &[String]) -> bool {
    let mut a = args(&["-q", "-n", "-f", "-no-xattrs", "-o", &payload.to_string(), "-d", &dir.to_string_lossy(), &path.to_string_lossy()]);
    if extra.is_empty() {
        a.extend(args(&["*.desktop", ".DirIcon", "*.png", "*.svg"]));
    } else {
        a.extend(extra.iter().cloned());
    }
    // Der Rückgabewert sagt wenig (fehlende Muster zählen als Fehler) – es zählt, was da liegt.
    let _ = runner.run("unsquashfs", &a);
    fs::read_dir(dir).is_ok_and(|d| d.flatten().any(|e| e.path().extension().is_some_and(|x| x == "desktop")))
}

/// Liest ein AppImage, ohne es zu starten. `work`: ein Ordner zum Auspacken (wird geleert).
pub fn inspect(runner: &mut dyn Runner, paths: &Paths, path: &Path) -> Result<Inspect, String> {
    // der wirkliche, absolute Pfad: Verweise aufgelöst, und nichts, was ein Programm für eine Option hielte
    let path = &fs::canonicalize(path).map_err(|_| "Die Datei gibt es nicht (mehr).".to_string())?;
    let meta = fs::metadata(path).map_err(|_| "Die Datei gibt es nicht (mehr).".to_string())?;
    if !meta.is_file() {
        return Err("Das ist keine Datei.".into());
    }
    let header = read_header(path).map_err(|e| format!("Die Datei lässt sich nicht lesen: {e}"))?;
    let file_name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if header.kind == 0 {
        return Err("Das ist kein AppImage (keine ausführbare ELF-Datei).".into());
    }
    if header.kind == 9 && !file_name.to_ascii_lowercase().ends_with(".appimage") {
        return Err("Das ist kein AppImage (die Kennung im Dateikopf fehlt).".into());
    }
    let mut out = Inspect {
        path: path.to_string_lossy().into_owned(),
        name: name_from_file(&file_name),
        file_name,
        size: meta.len(),
        kind: header.kind,
        update_info: header.update_info.clone(),
        ..Inspect::default()
    };
    match parse_update_info(&header.update_info) {
        Ok(src) => out.source = src,
        Err(note) => out.source_note = note,
    }

    // Starter und Symbol aus dem Dateisystem im AppImage
    let work = paths.cache.join("appimage-lesen");
    let _ = fs::remove_dir_all(&work);
    if header.payload > 0 && header.payload < meta.len() && fs::create_dir_all(&paths.cache).is_ok() && unpack_meta(runner, path, header.payload, &work, &[]) {
        let mut desktops: Vec<PathBuf> =
            fs::read_dir(&work).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "desktop")).collect()).unwrap_or_default();
        desktops.sort();
        let text = desktops.first().and_then(|p| inside(&work, p)).and_then(|p| fs::read_to_string(p).ok()).unwrap_or_default();
        let name = clean(&desktop_value(&text, "Name"), 80);
        if !name.is_empty() {
            out.read = true;
            out.name = name;
            out.comment = clean(&desktop_value(&text, "Comment"), 200);
            out.version = clean(&desktop_value(&text, "X-AppImage-Version"), 40);
            out.categories = desktop_value(&text, "Categories").chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, ';' | '-')).take(200).collect();
            out.wm_class = desktop_value(&text, "StartupWMClass").chars().filter(|c| c.is_ascii_graphic()).take(80).collect();
            out.terminal = desktop_value(&text, "Terminal") == "true";
            // Symbol: nach dem Namen im Starter, sonst .DirIcon, sonst das erste Bild
            let icon_name: String = desktop_value(&text, "Icon").chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')).take(100).collect();
            let named = |dir: &Path| ["png", "svg"].iter().map(|x| dir.join(format!("{icon_name}.{x}"))).find_map(|p| inside(dir, &p));
            let mut icon = if icon_name.is_empty() { None } else { named(&work) };
            if icon.is_none() {
                icon = inside(&work, &work.join(".DirIcon"));
            }
            if icon.is_none() && !icon_name.is_empty() {
                // tiefer im AppImage: die üblichen Orte, in einem zweiten Durchgang
                let deep: Vec<String> = ["256x256", "512x512", "128x128", "scalable", "64x64"]
                    .iter()
                    .flat_map(|s| ["png", "svg"].map(|x| format!("usr/share/icons/hicolor/{s}/apps/{icon_name}.{x}")))
                    .chain(["png", "svg"].map(|x| format!("usr/share/pixmaps/{icon_name}.{x}")))
                    .collect();
                unpack_meta(runner, path, header.payload, &work, &deep);
                icon = deep.iter().find_map(|d| inside(&work, &work.join(d)));
            }
            if icon.is_none() {
                let mut images: Vec<PathBuf> = fs::read_dir(&work).map(|d| d.flatten().map(|e| e.path()).filter(|p| is_image(p)).collect()).unwrap_or_default();
                images.sort();
                icon = images.iter().find_map(|p| inside(&work, p));
            }
            out.icon = icon.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        }
    }
    out.id = slug(&out.name);
    if out.id.is_empty() {
        out.id = slug(&out.file_name);
    }
    if out.id.is_empty() {
        return Err("Aus Name und Dateiname lässt sich keine Kennung bilden.".into());
    }
    out.replaces = paths.entry_file(&out.id).exists();
    Ok(out)
}

// --- Die Starter: das Verzeichnis der Apps ----------------------------------------------------------

/// Eine aufgenommene App.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub comment: String,
    /// die AppImage-Datei
    pub path: String,
    /// Die Datei ist da.
    pub present: bool,
    pub size: u64,
    /// Fassung laut AppImage (kann fehlen)
    pub version: String,
    pub icon: String,
    pub source: Option<Source>,
    /// Die Quelle stammt aus dem AppImage selbst.
    pub embedded: bool,
    /// der Stand, zu dem die Datei gehört (Tag des Releases; leer: unbekannt)
    pub release: String,
    /// das Tag, das die Seite zeigt
    pub release_tag: String,
    /// die vorige Datei, solange sie aufgehoben wird (leer: keine)
    pub previous: String,
    pub previous_tag: String,
    #[serde(skip)]
    categories: String,
    #[serde(skip)]
    wm_class: String,
    #[serde(skip)]
    terminal: bool,
}

/// Für die Zeile `Exec=`: in Anführungszeichen, mit den Maskierungen der Desktop-Entry-Spezifikation.
fn exec_quote(path: &str) -> String {
    let mut out = String::from("\"");
    for c in path.chars().filter(|c| !c.is_control()) {
        match c {
            '"' | '`' | '$' => {
                out.push_str("\\\\");
                out.push(c);
            }
            '\\' => out.push_str("\\\\\\\\"),
            '%' => out.push_str("%%"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Ein Wert für eine Zeile des Starters: einzeilig, `\` verdoppelt.
fn entry_value(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect::<String>().replace('\\', "\\\\")
}

fn entry_text(e: &Entry) -> String {
    let mut out = String::from("[Desktop Entry]\nType=Application\n");
    let mut line = |k: &str, v: &str| {
        if !v.is_empty() {
            out.push_str(&format!("{k}={}\n", entry_value(v)));
        }
    };
    line("Name", &e.name);
    line("Comment", &e.comment);
    line("Icon", if e.icon.is_empty() { "application-x-executable" } else { &e.icon });
    line("Terminal", if e.terminal { "true" } else { "false" });
    line("Categories", &e.categories);
    line("StartupWMClass", &e.wm_class);
    line("TryExec", &e.path);
    line("X-MikOS-AppImage", &e.path);
    line("X-MikOS-Version", &e.version);
    if let Some(s) = &e.source {
        line("X-MikOS-Source", &s.label());
        line("X-MikOS-Channel", &s.channel);
        line("X-MikOS-Pattern", &s.pattern);
        line("X-MikOS-Embedded", if e.embedded { "true" } else { "" });
    }
    line("X-MikOS-Release", &e.release);
    line("X-MikOS-ReleaseTag", &e.release_tag);
    line("X-MikOS-Previous", &e.previous);
    line("X-MikOS-PreviousTag", &e.previous_tag);
    // Exec zuletzt und ohne die Maskierung von `entry_value` (exec_quote maskiert selbst)
    out.push_str(&format!("Exec={} %U\n", exec_quote(&e.path)));
    out
}

fn parse_entry(id: &str, text: &str) -> Option<Entry> {
    let get = |k: &str| desktop_value(text, k).replace("\\\\", "\\");
    let path = get("X-MikOS-AppImage");
    if path.is_empty() || !Path::new(&path).is_absolute() {
        return None;
    }
    let source = get("X-MikOS-Source").strip_prefix("github:").and_then(|s| {
        let (owner, repo) = s.split_once('/')?;
        let channel = get("X-MikOS-Channel");
        (valid_part(owner) && valid_part(repo) && valid_channel(&channel)).then(|| Source { owner: owner.into(), repo: repo.into(), channel, pattern: clean(&get("X-MikOS-Pattern"), 200) })
    });
    let meta = fs::metadata(&path).ok().filter(|m| m.is_file());
    let icon = get("Icon");
    Some(Entry {
        id: id.to_string(),
        name: clean(&get("Name"), 80),
        comment: clean(&get("Comment"), 200),
        present: meta.is_some(),
        size: meta.map_or(0, |m| m.len()),
        version: clean(&get("X-MikOS-Version"), 40),
        icon: if Path::new(&icon).is_absolute() { icon } else { String::new() },
        embedded: source.is_some() && get("X-MikOS-Embedded") == "true",
        source,
        release: clean(&get("X-MikOS-Release"), 120),
        release_tag: clean(&get("X-MikOS-ReleaseTag"), 120),
        previous: get("X-MikOS-Previous"),
        previous_tag: clean(&get("X-MikOS-PreviousTag"), 120),
        categories: get("Categories"),
        wm_class: get("StartupWMClass"),
        terminal: get("Terminal") == "true",
        path,
    })
}

/// Die aufgenommenen Apps, nach Namen.
pub fn list(paths: &Paths) -> Vec<Entry> {
    let mut out: Vec<Entry> = fs::read_dir(&paths.entries)
        .map(|d| d.flatten().collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let id = name.strip_prefix(ENTRY_PREFIX)?.strip_suffix(".desktop")?.to_string();
            if id.is_empty() || slug(&id) != id {
                return None;
            }
            // Starter sind klein; alles andere ist nicht von hier
            let text = fs::metadata(e.path()).ok().filter(|m| m.is_file() && m.len() < 64 * 1024).and_then(|_| fs::read_to_string(e.path()).ok())?;
            parse_entry(&id, &text)
        })
        .collect();
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
    out
}

pub fn find(paths: &Paths, id: &str) -> Result<Entry, String> {
    if id.is_empty() || slug(id) != id {
        return Err("Unerwartete Kennung.".into());
    }
    fs::read_to_string(paths.entry_file(id)).ok().and_then(|t| parse_entry(id, &t)).ok_or_else(|| "Diese App ist nicht (mehr) aufgenommen.".to_string())
}

/// Schreibt in eine Nachbardatei und benennt um – ein halber Starter bleibt nie liegen.
fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or("kein Ordner")?;
    fs::create_dir_all(dir).map_err(|e| format!("{} lässt sich nicht anlegen: {e}", dir.display()))?;
    let tmp = dir.join(format!(".{}.neu", path.file_name().unwrap_or_default().to_string_lossy()));
    fs::write(&tmp, text).and_then(|_| fs::rename(&tmp, path)).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("{} lässt sich nicht schreiben: {e}", path.display())
    })
}

fn save(paths: &Paths, e: &Entry) -> Result<(), String> {
    write_atomic(&paths.entry_file(&e.id), &entry_text(e))
}

/// Ein Dateiname, der in `~/Applications` keinen Ärger macht.
fn safe_file_name(name: &str) -> String {
    let cleaned: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '+') { c } else { '_' }).take(160).collect();
    let cleaned = cleaned.trim_start_matches(['.', '-']).to_string();
    if cleaned.to_ascii_lowercase().ends_with(".appimage") {
        cleaned
    } else {
        format!("{}.AppImage", if cleaned.is_empty() { "app" } else { &cleaned })
    }
}

/// Liegt die Datei unmittelbar in `~/Applications`? Nur dort löscht und ersetzt MikOS Cockpit.
fn in_apps(paths: &Paths, file: &Path) -> bool {
    match (file.parent().and_then(|p| fs::canonicalize(p).ok()), fs::canonicalize(&paths.apps).ok()) {
        (Some(parent), Some(apps)) => parent == apps && !file.is_symlink(),
        _ => false,
    }
}

fn remove_owned(paths: &Paths, file: &str) {
    let p = Path::new(file);
    if !file.is_empty() && in_apps(paths, p) {
        let _ = fs::remove_file(p);
    }
}

/// Das Symbol aus dem Auspack-Ordner unter der Kennung ablegen.
fn keep_icon(paths: &Paths, id: &str, unpacked: &str) -> String {
    if unpacked.is_empty() {
        return String::new();
    }
    let ext = if unpacked.to_ascii_lowercase().ends_with(".svg") { "svg" } else { "png" };
    let dest = paths.icons.join(format!("{id}.{ext}"));
    let other = paths.icons.join(format!("{id}.{}", if ext == "svg" { "png" } else { "svg" }));
    if fs::create_dir_all(&paths.icons).is_ok() && fs::copy(unpacked, &dest).is_ok() {
        let _ = fs::remove_file(other);
        dest.to_string_lossy().into_owned()
    } else {
        String::new()
    }
}

fn make_executable(path: &Path) -> Result<(), String> {
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).map_err(|e| format!("{} lässt sich nicht ausführbar machen: {e}", path.display()))
}

/// Eine Datei unter `name` nach `~/Applications` bringen (kopieren; liegt sie schon dort, bleibt
/// sie). Gibt es dort schon eine andere Datei dieses Namens, bekommt die neue eine Zahl angehängt.
fn place(paths: &Paths, from: &Path, name: &str, moving: bool) -> Result<PathBuf, String> {
    fs::create_dir_all(&paths.apps).map_err(|e| format!("{} lässt sich nicht anlegen: {e}", paths.apps.display()))?;
    let safe = safe_file_name(name);
    // Liegt die Datei schon dort und heißt harmlos, bleibt sie; sonst kommt eine Kopie mit sauberem Namen dazu.
    if !moving && in_apps(paths, from) && from.file_name().is_some_and(|n| n.to_string_lossy() == safe) {
        make_executable(from)?;
        return Ok(from.to_path_buf());
    }
    let (stem, ext) = safe.split_at(safe.len() - 9);
    let dest = (0..100)
        .map(|n| if n == 0 { paths.apps.join(&safe) } else { paths.apps.join(format!("{stem}-{n}{ext}")) })
        .find(|p| !p.exists())
        .ok_or("In ~/Applications liegen zu viele Dateien dieses Namens.")?;
    if moving {
        fs::rename(from, &dest).map_err(|e| format!("Die Datei lässt sich nicht nach {} bringen: {e}", dest.display()))?;
    } else {
        let tmp = paths.apps.join(format!(".{safe}.teil"));
        fs::copy(from, &tmp).and_then(|_| fs::rename(&tmp, &dest)).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("Die Datei lässt sich nicht nach {} kopieren: {e}", dest.display())
        })?;
    }
    make_executable(&dest)?;
    Ok(dest)
}

/// Aus einer gelesenen Datei den Eintrag bauen (ohne Quelle und Stand).
fn entry_from(paths: &Paths, seen: &Inspect, file: &Path) -> Entry {
    Entry {
        id: seen.id.clone(),
        name: seen.name.clone(),
        comment: seen.comment.clone(),
        path: file.to_string_lossy().into_owned(),
        present: true,
        size: seen.size,
        version: seen.version.clone(),
        icon: keep_icon(paths, &seen.id, &seen.icon),
        categories: seen.categories.clone(),
        wm_class: seen.wm_class.clone(),
        terminal: seen.terminal,
        ..Entry::default()
    }
}

/// Eine lokale Datei aufnehmen. Gibt es die App (dieselbe Kennung) schon, ersetzt die neue Datei
/// die alte; die alte bleibt als vorige Fassung liegen. Eine eingebettete Quelle wird übernommen,
/// eine schon eingetragene bleibt.
pub fn add_file(runner: &mut dyn Runner, paths: &Paths, file: &Path) -> Result<Entry, String> {
    let seen = inspect(runner, paths, file)?;
    let old = find(paths, &seen.id).ok();
    let dest = place(paths, file, &seen.file_name, false)?;
    // erst nach dem Kopieren noch einmal lesen? Nein: derselbe Inhalt. Nur der Pfad ist neu.
    let mut entry = entry_from(paths, &seen, &dest);
    match &old {
        Some(o) => {
            entry.source = o.source.clone().or(seen.source.clone());
            entry.embedded = if o.source.is_some() { o.embedded } else { seen.source.is_some() };
            if o.path != entry.path {
                remove_owned(paths, &o.previous);
                entry.previous = o.path.clone();
                entry.previous_tag = o.release_tag.clone();
            } else {
                entry.previous = o.previous.clone();
                entry.previous_tag = o.previous_tag.clone();
            }
        }
        None => {
            entry.embedded = seen.source.is_some();
            entry.source = seen.source.clone();
        }
    }
    save(paths, &entry)?;
    Ok(entry)
}

/// Eine App entfernen: Starter, Symbol, die Datei und die aufgehobene vorige Datei – Dateien nur,
/// wenn sie in `~/Applications` liegen. Sagt, was gelöscht wurde.
pub fn remove(paths: &Paths, id: &str) -> Result<String, String> {
    let e = find(paths, id)?;
    remove_owned(paths, &e.path);
    remove_owned(paths, &e.previous);
    for ext in ["png", "svg"] {
        let _ = fs::remove_file(paths.icons.join(format!("{id}.{ext}")));
    }
    fs::remove_file(paths.entry_file(id)).map_err(|e| format!("Der Starter lässt sich nicht löschen: {e}"))?;
    forget_state(paths, id);
    let kept = Path::new(&e.path).exists();
    Ok(if kept { format!("{} ist aus dem Startmenü entfernt. Die Datei liegt außerhalb von ~/Applications und bleibt: {}", e.name, e.path) } else { format!("{} ist entfernt.", e.name) })
}

/// Zur vorigen Datei zurück (die jetzige wird dann die vorige).
pub fn restore(runner: &mut dyn Runner, paths: &Paths, id: &str) -> Result<Entry, String> {
    let e = find(paths, id)?;
    if e.previous.is_empty() || !Path::new(&e.previous).is_file() {
        return Err("Es ist keine vorige Fassung aufgehoben.".into());
    }
    let seen = inspect(runner, paths, Path::new(&e.previous))?;
    let mut next = e.clone();
    next.path = e.previous.clone();
    next.version = seen.version.clone();
    next.size = seen.size;
    next.release = if e.previous_tag.is_empty() { "vorige".into() } else { e.previous_tag.clone() };
    next.release_tag = e.previous_tag.clone();
    next.previous = e.path.clone();
    next.previous_tag = e.release_tag.clone();
    let icon = keep_icon(paths, id, &seen.icon);
    if !icon.is_empty() {
        next.icon = icon;
    }
    save(paths, &next)?;
    Ok(next)
}

/// Die Quelle einer App setzen (`None`: keine Updates mehr). Der Stand gilt danach als unbekannt,
/// bis die nächste Abfrage ihn an der Prüfsumme erkennt.
pub fn set_source(paths: &Paths, id: &str, source: Option<Source>) -> Result<Entry, String> {
    let mut e = find(paths, id)?;
    if e.source != source {
        e.release.clear();
        e.release_tag.clear();
    }
    e.source = source;
    e.embedded = false;
    save(paths, &e)?;
    forget_state(paths, id);
    Ok(e)
}

// --- GitHub ---------------------------------------------------------------------------------------

/// Eine Datei eines Releases.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
    /// SHA-256 in Hex, soweit GitHub sie nennt
    pub digest: String,
    /// Zeitpunkt des Hochladens
    pub updated: String,
}

/// Ein Release.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub tag: String,
    pub published: String,
    /// nur die AppImage-Dateien für x86-64
    pub assets: Vec<Asset>,
}

/// Nennt der Dateiname eine andere Architektur? Nach Wörtern, damit „Charm“ nicht als „arm“ zählt.
fn foreign_arch(lower: &str) -> bool {
    const OTHER: [&str; 17] =
        ["aarch64", "arm64", "arm", "armhf", "armel", "armv7", "armv7l", "armv6", "arm32", "i386", "i686", "ia32", "riscv64", "ppc64", "ppc64le", "s390x", "loongarch64"];
    lower.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| OTHER.contains(&word))
}

fn own_arch(lower: &str) -> bool {
    ["x86_64", "x86-64", "amd64", "x64"].iter().any(|a| lower.contains(a))
}

/// Die Antwort von GitHub auf „Release“ lesen. Behält nur AppImage-Dateien für diese Architektur:
/// die ausdrücklich für x86-64 benannten, sonst die ohne fremde Architektur im Namen.
pub fn parse_release(json: &str, source: &Source) -> Result<Release, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|_| "GitHub hat etwas Unerwartetes geantwortet.".to_string())?;
    let tag = clean(v["tag_name"].as_str().unwrap_or(""), 120);
    if tag.is_empty() {
        return Err(clean(v["message"].as_str().unwrap_or("GitHub nennt kein Release."), 160));
    }
    let wanted = format!("https://github.com/{}/{}/releases/download/", source.owner, source.repo).to_lowercase();
    let mut assets: Vec<Asset> = v["assets"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[])
        .iter()
        .filter_map(|a| {
            let name = a["name"].as_str()?;
            let url = a["browser_download_url"].as_str()?;
            let lower = name.to_ascii_lowercase();
            // nur Dateien dieses Projekts, nur über https von github.com
            if !lower.ends_with(".appimage") || foreign_arch(&lower) || !url.to_lowercase().starts_with(&wanted) || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
                return None;
            }
            let digest = a["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).filter(|d| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit())).unwrap_or("");
            Some(Asset {
                name: clean(name, 200),
                url: url.to_string(),
                size: a["size"].as_u64().unwrap_or(0),
                digest: digest.to_ascii_lowercase(),
                updated: clean(a["updated_at"].as_str().unwrap_or(""), 40),
            })
        })
        .collect();
    if assets.iter().any(|a| own_arch(&a.name.to_ascii_lowercase())) {
        assets.retain(|a| own_arch(&a.name.to_ascii_lowercase()));
    }
    assets.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Release { tag, published: clean(v["published_at"].as_str().unwrap_or(""), 40), assets })
}

/// Passt `name` auf `pattern`? Nur `*` ist besonders; Groß- und Kleinschreibung zählen nicht.
pub fn matches(pattern: &str, name: &str) -> bool {
    let (p, n): (Vec<char>, Vec<char>) = (pattern.to_lowercase().chars().collect(), name.to_lowercase().chars().collect());
    let (mut pi, mut ni, mut star, mut mark) = (0, 0, None, 0);
    while ni < n.len() {
        if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ni;
            pi += 1;
        } else if pi < p.len() && p[pi] == n[ni] {
            pi += 1;
            ni += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|c| *c == '*')
}

/// Ein Muster, das dieselbe Datei auch im nächsten Release trifft: Ziffernfolgen (Fassung, Datum)
/// werden zu `*`, die Architektur bleibt wörtlich.
pub fn pattern_for(name: &str) -> String {
    const KEEP: [&str; 6] = ["x86_64", "x86-64", "amd64", "x64", "glibc2", "qt6"];
    let lower = name.to_ascii_lowercase();
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let rest: String = lower.chars().skip(i).collect();
        if let Some(k) = KEEP.iter().find(|k| rest.starts_with(**k)) {
            out.extend(&chars[i..i + k.len()]);
            i += k.len();
        } else if chars[i].is_ascii_digit() {
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            out.push('*');
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    // „*.*.*“ und „**“ zu einem Stern
    loop {
        let next = out.replace("*.*", "*").replace("**", "*");
        if next == out {
            break;
        }
        out = next;
    }
    out
}

/// Welche Datei eines Releases gemeint ist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pick<'a> {
    One(&'a Asset),
    /// mehrere kommen in Frage – der Benutzer wählt
    Many,
    None,
}

pub fn pick<'a>(release: &'a Release, pattern: &str) -> Pick<'a> {
    if !pattern.is_empty() {
        let hits: Vec<&Asset> = release.assets.iter().filter(|a| matches(pattern, &a.name)).collect();
        if hits.len() == 1 {
            return Pick::One(hits[0]);
        }
    }
    match release.assets.len() {
        0 => Pick::None,
        1 => Pick::One(&release.assets[0]),
        _ => Pick::Many,
    }
}

/// Der Stand, an dem sich „neuer“ entscheidet: beim neuesten Release das Tag; bei einem festen Tag
/// (`continuous`, `nightly`) der Zeitpunkt, zu dem die Datei hochgeladen wurde.
fn marker(source: &Source, release: &Release, asset: &Asset) -> String {
    if source.channel.is_empty() {
        release.tag.clone()
    } else {
        format!("{}@{}", release.tag, asset.updated)
    }
}

/// Fragt GitHub nach dem Release der Quelle.
pub fn fetch_release(runner: &mut dyn Runner, source: &Source) -> Result<Release, String> {
    let url = source.api();
    let out = runner
        .run(
            "curl",
            &args(&[
                "-sS", "-L", "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "10", "--max-time", "25", "--max-filesize", "4194304", "-A", "mikos-cockpit",
                "-H", "Accept: application/vnd.github+json", "-H", "X-GitHub-Api-Version: 2022-11-28", "-w", "\n%{http_code}", &url,
            ]),
        )
        .map_err(|e| format!("curl fehlt: {e}"))?;
    let (body, code) = out.text.trim_end().rsplit_once('\n').unwrap_or(("", out.text.trim()));
    match (out.code, code.trim()) {
        (0, "200") => parse_release(body, source),
        (0, "404") => Err(if source.channel.is_empty() {
            format!("{}: Das Projekt gibt es nicht, oder es hat kein veröffentlichtes Release.", source.label())
        } else {
            format!("{}: Das Release „{}“ gibt es nicht.", source.label(), source.channel)
        }),
        (0, "403" | "429") => {
            // meist die Grenze für Abfragen ohne Anmeldung; sonst sagt GitHub (oder ein Proxy davor), warum
            let message = serde_json::from_str::<serde_json::Value>(body).ok().and_then(|v| v["message"].as_str().map(|m| clean(m, 160))).unwrap_or_default();
            Err(if message.is_empty() || message.to_lowercase().contains("rate limit") {
                "GitHub nimmt gerade keine weiteren Abfragen von diesem Anschluss an (ohne Anmeldung 60 je Stunde). Später noch einmal.".to_string()
            } else {
                format!("GitHub lehnt die Abfrage ab: {message}")
            })
        }
        (0, other) => Err(format!("GitHub antwortet mit {other}.")),
        _ => Err(format!("GitHub ist nicht erreichbar ({}).", clean(out.text.lines().last().unwrap_or("kein Netz?"), 160))),
    }
}

/// Was das Nachschlagen eines Projekts ergibt.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lookup {
    pub source: Source,
    pub page: String,
    pub tag: String,
    pub published: String,
    pub assets: Vec<Asset>,
    /// die Datei, die ohne Nachfrage genommen würde (leer: bitte wählen)
    pub chosen: String,
    /// unter welcher Kennung es die App wohl schon gibt (leer: neu)
    pub note: String,
}

pub fn lookup(runner: &mut dyn Runner, input: &str) -> Result<Lookup, String> {
    let (owner, repo) = parse_project(input)?;
    lookup_source(runner, Source { owner, repo, ..Source::default() })
}

/// Wie [`lookup`], für eine schon bekannte Quelle (mit ihrem festen Release, falls sie eines hat).
pub fn lookup_source(runner: &mut dyn Runner, source: Source) -> Result<Lookup, String> {
    let release = fetch_release(runner, &source)?;
    if release.assets.is_empty() {
        return Err(format!("Das Release {} von {} enthält kein AppImage für x86-64.", release.tag, source.label()));
    }
    let chosen = match pick(&release, &source.pattern) {
        Pick::One(a) => a.name.clone(),
        _ => String::new(),
    };
    Ok(Lookup { page: source.page(), tag: release.tag, published: release.published, assets: release.assets, chosen, source, note: String::new() })
}

fn sha256(runner: &mut dyn Runner, file: &Path) -> Option<String> {
    let out = runner.run("sha256sum", &args(&["--", &file.to_string_lossy()])).ok()?;
    let hex: String = out.text.trim_start_matches('\\').chars().take(64).collect();
    (out.code == 0 && hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hex.to_ascii_lowercase())
}

/// Wohin ein Download zunächst geschrieben wird (die Oberfläche liest daran den Fortschritt ab).
pub fn part_file(paths: &Paths) -> PathBuf {
    paths.apps.join(".mikos-cockpit-download.teil")
}

/// Lädt eine Datei eines Releases und prüft sie. Ergebnis: die Teil-Datei und ein Satz zur Prüfung.
fn download(runner: &mut dyn Runner, paths: &Paths, asset: &Asset) -> Result<(PathBuf, String), String> {
    if asset.size > MAX_DOWNLOAD {
        return Err("Die Datei ist größer als 4 GiB – das lädt MikOS Cockpit nicht.".into());
    }
    fs::create_dir_all(&paths.apps).map_err(|e| format!("{} lässt sich nicht anlegen: {e}", paths.apps.display()))?;
    let part = part_file(paths);
    let _ = fs::remove_file(&part);
    let fail = |text: String| {
        let _ = fs::remove_file(&part);
        Err(text)
    };
    let out = runner
        .run(
            "curl",
            &args(&[
                "-sS", "-f", "-L", "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "15", "--max-filesize", &MAX_DOWNLOAD.to_string(), "-A", "mikos-cockpit", "-o",
                &part.to_string_lossy(), &asset.url,
            ]),
        )
        .map_err(|e| format!("curl fehlt: {e}"))?;
    if out.code != 0 {
        return fail(format!("Der Download ist gescheitert ({}).", clean(out.text.lines().last().unwrap_or("kein Netz?"), 160)));
    }
    let size = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if asset.size > 0 && size != asset.size {
        return fail(format!("Die geladene Datei hat {size} Byte, GitHub nennt {} – verworfen.", asset.size));
    }
    let checked = if asset.digest.is_empty() {
        "Größe geprüft (GitHub nennt für diese Datei keine Prüfsumme)".to_string()
    } else {
        match sha256(runner, &part) {
            Some(sum) if sum == asset.digest => "Größe und SHA-256 stimmen mit den Angaben von GitHub überein".to_string(),
            Some(_) => return fail("Die Prüfsumme der geladenen Datei stimmt nicht mit der Angabe von GitHub überein – verworfen.".into()),
            None => return fail("Die Prüfsumme ließ sich nicht berechnen (sha256sum) – verworfen.".into()),
        }
    };
    if read_header(&part).map(|h| h.kind).unwrap_or(0) == 0 {
        return fail("Die geladene Datei ist kein AppImage – verworfen.".into());
    }
    Ok((part, checked))
}

/// Ein AppImage aus einem GitHub-Projekt holen und aufnehmen (neu oder als neuere Fassung einer
/// schon aufgenommenen App). `asset_name`: die gewählte Datei des Releases.
pub fn install(runner: &mut dyn Runner, paths: &Paths, source: &Source, asset_name: &str) -> Result<(Entry, String), String> {
    let release = fetch_release(runner, source)?;
    let asset = release.assets.iter().find(|a| a.name == asset_name).ok_or("Diese Datei gibt es im Release nicht (mehr).")?;
    let mut source = source.clone();
    if release.assets.len() > 1 || source.pattern.is_empty() {
        source.pattern = pattern_for(&asset.name);
    }
    take_in(runner, paths, &source, &release, asset, None)
}

/// Geladenes prüfen, ablegen und eintragen. `known`: die App, die aktualisiert wird.
fn take_in(runner: &mut dyn Runner, paths: &Paths, source: &Source, release: &Release, asset: &Asset, known: Option<&Entry>) -> Result<(Entry, String), String> {
    let (part, checked) = download(runner, paths, asset)?;
    let seen = match inspect(runner, paths, &part) {
        Ok(s) => s,
        Err(e) => {
            let _ = fs::remove_file(&part);
            return Err(e);
        }
    };
    // Bei einem Update bleibt die Kennung, auch wenn die neue Datei sich anders nennt.
    let id = known.map(|k| k.id.clone()).unwrap_or_else(|| if seen.read { seen.id.clone() } else { slug(&source.repo) });
    if id.is_empty() {
        let _ = fs::remove_file(&part);
        return Err("Aus dem Namen lässt sich keine Kennung bilden.".into());
    }
    let old = known.cloned().or_else(|| find(paths, &id).ok());
    // Die alte Datei aus dem Weg, falls sie genauso heißt wie die neue
    // (eine alte Datei, die fehlt, wird nicht als vorige Fassung geführt)
    let mut previous = old.as_ref().map(|o| o.path.clone()).filter(|p| Path::new(p).is_file()).unwrap_or_default();
    let target = paths.apps.join(safe_file_name(&asset.name));
    if let Some(o) = &old {
        if Path::new(&o.path) == target && target.is_file() && in_apps(paths, &target) {
            let aside = paths.apps.join(format!("{}.vorige", safe_file_name(&asset.name)));
            let _ = fs::remove_file(&aside);
            fs::rename(&target, &aside).map_err(|e| format!("Die bisherige Datei lässt sich nicht beiseitelegen: {e}"))?;
            previous = aside.to_string_lossy().into_owned();
        }
    }
    let dest = match place(paths, &part, &asset.name, true) {
        Ok(d) => d,
        Err(e) => {
            let _ = fs::remove_file(&part);
            return Err(e);
        }
    };
    let mut seen = seen;
    seen.id = id;
    if !seen.read {
        seen.name = old.as_ref().map(|o| o.name.clone()).unwrap_or_else(|| source.repo.clone());
    }
    let mut entry = entry_from(paths, &seen, &dest);
    entry.size = asset.size.max(seen.size);
    if entry.icon.is_empty() {
        entry.icon = old.as_ref().map(|o| o.icon.clone()).unwrap_or_default();
    }
    entry.source = Some(source.clone());
    entry.embedded = old.as_ref().is_some_and(|o| o.embedded && o.source.as_ref() == Some(source));
    entry.release = marker(source, release, asset);
    entry.release_tag = release.tag.clone();
    if let Some(o) = &old {
        if previous != o.previous {
            remove_owned(paths, &o.previous);
        }
        entry.previous = previous;
        entry.previous_tag = o.release_tag.clone();
    }
    save(paths, &entry)?;
    forget_state(paths, &entry.id);
    Ok((entry, checked))
}

// --- Updates --------------------------------------------------------------------------------------

/// Was die letzte Abfrage zu einer App ergab.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Seen {
    /// Stand der Quelle (wie [`Entry::release`])
    pub marker: String,
    pub tag: String,
    pub asset: String,
    pub size: u64,
    /// mehrere Dateien kämen in Frage – der Benutzer muss wählen
    pub ambiguous: bool,
    /// warum die Abfrage scheiterte (leer: sie gelang)
    pub error: String,
}

/// Der gemerkte Stand der Abfragen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// wann zuletzt gefragt wurde (Sekunden seit 1970)
    pub checked: u64,
    pub apps: BTreeMap<String, Seen>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn read_state(paths: &Paths) -> State {
    fs::read_to_string(paths.state_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn write_state(paths: &Paths, state: &State) {
    if let Ok(text) = serde_json::to_string(state) {
        let _ = write_atomic(&paths.state_file(), &text);
    }
}

fn forget_state(paths: &Paths, id: &str) {
    let mut state = read_state(paths);
    if state.apps.remove(id).is_some() {
        write_state(paths, &state);
    }
}

/// Ist die letzte Abfrage noch frisch genug?
pub fn fresh(state: &State, at: u64) -> bool {
    state.checked > 0 && at >= state.checked && at - state.checked < CHECK_INTERVAL
}

/// Fragt für jede App mit Quelle nach dem Stand – höchstens alle sechs Stunden, außer mit `force`.
/// Apps, deren Stand unbekannt ist, werden an Größe und Prüfsumme der Datei erkannt.
pub fn check(runner: &mut dyn Runner, paths: &Paths, force: bool) -> State {
    let entries = list(paths);
    let old = read_state(paths);
    let with_source: Vec<&Entry> = entries.iter().filter(|e| e.source.is_some()).collect();
    if with_source.is_empty() || (!force && fresh(&old, now()) && with_source.iter().all(|e| old.apps.contains_key(&e.id))) {
        return old;
    }
    let mut state = State { checked: now(), apps: BTreeMap::new() };
    for e in with_source {
        let source = e.source.as_ref().expect("gefiltert");
        let seen = match fetch_release(runner, source) {
            Err(error) => Seen { error, ..Seen::default() },
            Ok(release) => match pick(&release, &source.pattern) {
                Pick::None => Seen { tag: release.tag.clone(), error: format!("Das Release {} enthält kein AppImage für x86-64.", release.tag), ..Seen::default() },
                Pick::Many => Seen { tag: release.tag.clone(), ambiguous: true, ..Seen::default() },
                Pick::One(asset) => {
                    let m = marker(source, &release, asset);
                    // Stand unbekannt (Datei von Hand aufgenommen): dieselbe Datei wie im Release?
                    if e.release.is_empty() && e.present && asset.size == e.size && !asset.digest.is_empty() && sha256(runner, Path::new(&e.path)).as_deref() == Some(asset.digest.as_str()) {
                        // frisch lesen: Ein Vorgang nebenher kann den Eintrag inzwischen geändert haben
                        if let Some(mut known) = find(paths, &e.id).ok().filter(|k| k.path == e.path && k.release.is_empty() && k.source == e.source) {
                            known.release = m.clone();
                            known.release_tag = release.tag.clone();
                            let _ = save(paths, &known);
                        }
                    }
                    Seen { marker: m, tag: release.tag.clone(), asset: asset.name.clone(), size: asset.size, ..Seen::default() }
                }
            },
        };
        state.apps.insert(e.id.clone(), seen);
    }
    write_state(paths, &state);
    state
}

/// Eine App auf den Stand ihrer Quelle bringen. `asset_name` leer: die Datei nach dem Muster.
pub fn update(runner: &mut dyn Runner, paths: &Paths, id: &str, asset_name: &str) -> Result<(Entry, String), String> {
    let e = find(paths, id)?;
    let mut source = e.source.clone().ok_or("Diese App hat keine Quelle.")?;
    let release = fetch_release(runner, &source)?;
    let asset = if asset_name.is_empty() {
        match pick(&release, &source.pattern) {
            Pick::One(a) => a,
            Pick::Many => return Err("Das Release enthält mehrere passende Dateien – bitte eine wählen.".into()),
            Pick::None => return Err(format!("Das Release {} enthält kein AppImage für x86-64.", release.tag)),
        }
    } else {
        let a = release.assets.iter().find(|a| a.name == asset_name).ok_or("Diese Datei gibt es im Release nicht (mehr).")?;
        source.pattern = pattern_for(&a.name);
        a
    };
    if !e.release.is_empty() && e.release == marker(&source, &release, asset) && e.present {
        return Err(format!("{} ist schon auf dem Stand der Quelle ({}).", e.name, release.tag));
    }
    take_in(runner, paths, &source, &release, asset, Some(&e))
}

/// Eine Zeile der Seite: die App und was über Updates bekannt ist.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    #[serde(flatten)]
    pub entry: Entry,
    pub source_label: String,
    pub source_page: String,
    /// Es gibt eine neuere Fassung (oder der Stand ist unbekannt und die Quelle hat ein Release).
    pub update: bool,
    /// das Tag, das die Quelle anbietet, und die Größe der Datei dort
    pub available: String,
    pub available_size: u64,
    pub ambiguous: bool,
    pub error: String,
}

/// Apps und Stand zusammengeführt.
pub fn rows(paths: &Paths, state: &State) -> Vec<Row> {
    list(paths)
        .into_iter()
        .map(|entry| {
            let seen = state.apps.get(&entry.id).cloned().unwrap_or_default();
            let update = entry.source.is_some() && seen.error.is_empty() && (seen.ambiguous || (!seen.marker.is_empty() && seen.marker != entry.release));
            Row {
                source_label: entry.source.as_ref().map(Source::label).unwrap_or_default(),
                source_page: entry.source.as_ref().map(Source::page).unwrap_or_default(),
                update,
                available: seen.tag,
                available_size: seen.size,
                ambiguous: seen.ambiguous,
                error: if entry.source.is_some() { seen.error } else { String::new() },
                entry,
            }
        })
        .collect()
}

/// Zeilen für die Textausgabe (`mikos-cockpit --appimages`).
pub fn text(rows: &[Row]) -> String {
    if rows.is_empty() {
        return "AppImages: keine aufgenommen\n".to_string();
    }
    let mut out = format!("AppImages: {}\n", rows.len());
    for r in rows {
        let e = &r.entry;
        out.push_str(&format!(
            "  {} [{}] – {}{}{}\n",
            e.name,
            e.id,
            if e.source.is_some() { format!("Quelle {}", r.source_label) } else { "ohne Quelle".to_string() },
            if e.release_tag.is_empty() { String::new() } else { format!(", Stand {}", e.release_tag) },
            if !e.present { ", Datei fehlt".to_string() } else if r.update { format!(", Update: {}", r.available) } else { String::new() },
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::{Output, RecordingRunner};

    struct Scratch(PathBuf);
    impl Scratch {
        fn new(name: &str) -> Self {
            let p = std::env::temp_dir().join(format!("mikos-cockpit-appimage-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            Self(p)
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Eine ELF-Datei mit AppImage-Kennung, dem Abschnitt `.upd_info` und etwas dahinter.
    fn fake_appimage(update_info: &str, kind: u8) -> Vec<u8> {
        let names = b"\0.shstrtab\0.upd_info\0";
        let mut info = update_info.as_bytes().to_vec();
        info.resize(64, 0);
        let (names_at, info_at) = (64u64, 64 + names.len() as u64);
        let shoff = info_at + info.len() as u64;
        let mut f = vec![0u8; 64];
        f[..4].copy_from_slice(b"\x7fELF");
        f[4] = 2;
        f[5] = 1;
        if kind > 0 {
            f[8..11].copy_from_slice(&[b'A', b'I', kind]);
        }
        f[0x28..0x30].copy_from_slice(&shoff.to_le_bytes());
        f[0x3a..0x3c].copy_from_slice(&64u16.to_le_bytes());
        f[0x3c..0x3e].copy_from_slice(&3u16.to_le_bytes());
        f[0x3e..0x40].copy_from_slice(&1u16.to_le_bytes());
        f.extend_from_slice(names);
        f.extend_from_slice(&info);
        let mut section = |name: u32, off: u64, size: u64| {
            let mut s = vec![0u8; 64];
            s[..4].copy_from_slice(&name.to_le_bytes());
            s[0x18..0x20].copy_from_slice(&off.to_le_bytes());
            s[0x20..0x28].copy_from_slice(&size.to_le_bytes());
            f.extend_from_slice(&s);
        };
        section(0, 0, 0);
        section(1, names_at, names.len() as u64);
        section(11, info_at, 64);
        f.extend_from_slice(b"hsqs-und-so-weiter");
        f
    }

    /// Spielt `unsquashfs`, `curl` und `sha256sum`: packt einen Starter und ein Symbol aus, liefert
    /// eine Release-Antwort und schreibt beim Download die hinterlegte Datei.
    struct Fake {
        calls: Vec<Vec<String>>,
        desktop: Option<String>,
        release: String,
        code: &'static str,
        payload: Vec<u8>,
        sum: String,
    }
    impl Fake {
        fn new() -> Self {
            Self { calls: vec![], desktop: Some("[Desktop Entry]\nName=Demo App\nName[de]=Demo-Programm\nComment=Zum Testen\nIcon=demo\nCategories=Utility;\nX-AppImage-Version=1.2.3\n".into()), release: String::new(), code: "200", payload: vec![], sum: String::new() }
        }
    }
    impl Runner for Fake {
        fn run(&mut self, program: &str, a: &[String]) -> Result<Output, String> {
            let mut call = vec![program.to_string()];
            call.extend(a.iter().cloned());
            self.calls.push(call);
            match program {
                "unsquashfs" => {
                    let dir = PathBuf::from(&a[a.iter().position(|x| x == "-d").unwrap() + 1]);
                    if let Some(d) = &self.desktop {
                        fs::create_dir_all(&dir).unwrap();
                        fs::write(dir.join("demo.desktop"), d).unwrap();
                        fs::write(dir.join("demo.png"), b"PNG").unwrap();
                    }
                    Ok(Output { code: 0, text: String::new() })
                }
                "curl" => {
                    if let Some(o) = a.iter().position(|x| x == "-o") {
                        fs::write(&a[o + 1], &self.payload).unwrap();
                        Ok(Output { code: 0, text: String::new() })
                    } else {
                        Ok(Output { code: 0, text: format!("{}\n{}", self.release, self.code) })
                    }
                }
                "sha256sum" => Ok(Output { code: 0, text: format!("{}  datei\n", self.sum) }),
                _ => Err("fehlt".into()),
            }
        }
    }

    fn release_json(tag: &str, files: &[(&str, usize, &str)]) -> String {
        let assets: Vec<String> = files
            .iter()
            .map(|(n, size, digest)| {
                format!(
                    r#"{{"name":"{n}","size":{size},"updated_at":"2026-12-01T10:00:00Z","browser_download_url":"https://github.com/demo/app/releases/download/{tag}/{n}"{}}}"#,
                    if digest.is_empty() { String::new() } else { format!(r#","digest":"sha256:{digest}""#) }
                )
            })
            .collect();
        format!(r#"{{"tag_name":"{tag}","published_at":"2026-12-01T10:00:00Z","assets":[{}]}}"#, assets.join(","))
    }

    #[test]
    fn projekt_und_eingebettete_quelle() {
        for ok in ["https://github.com/localsend/localsend", "github.com/localsend/localsend/releases/tag/v1", "github:localsend/localsend", " localsend/localsend.git ", "https://github.com/localsend/localsend?tab=readme#x"] {
            assert_eq!(parse_project(ok).unwrap(), ("localsend".to_string(), "localsend".to_string()), "{ok}");
        }
        for bad in ["", "localsend", "https://gitlab.com/a/b", "a/b c", "-a/b", "a/..", "a/b;rm", "https://github.com/a"] {
            assert!(parse_project(bad).is_err(), "{bad}");
        }
        let s = parse_update_info("gh-releases-zsync|neovim|neovim|latest|nvim-linux-x86_64.appimage.zsync").unwrap().unwrap();
        assert_eq!((s.label().as_str(), s.channel.as_str(), s.pattern.as_str()), ("github:neovim/neovim", "", "nvim-linux-x86_64.appimage"));
        assert_eq!(s.api(), "https://api.github.com/repos/neovim/neovim/releases/latest");
        let s = parse_update_info("gh-releases-zsync|probonopd|AppImages|continuous|Subsurface-*x86_64.AppImage.zsync").unwrap().unwrap();
        assert_eq!(s.api(), "https://api.github.com/repos/probonopd/AppImages/releases/tags/continuous");
        assert_eq!(parse_update_info("gh-releases-zsync|a|b|latest-pre|x.AppImage.zsync").unwrap().unwrap().channel, "");
        assert_eq!(parse_update_info("  ").unwrap(), None);
        assert!(parse_update_info("zsync|https://example.org/x.zsync").unwrap_err().contains("zsync-Adresse"));
        assert!(parse_update_info("gl-releases-zsync|a|b|latest|x").unwrap_err().contains("GitLab"));
        assert!(parse_update_info("gh-releases-zsync|a/../b|c|latest|x").is_err());
        assert!(parse_update_info("gh-releases-zsync|a|b|la test|x").is_err());
        assert!(parse_update_info("irgendwas|x").unwrap_err().contains("unbekannter Art"));
    }

    #[test]
    fn kopf_lesen() {
        let dir = Scratch::new("kopf");
        let f = dir.0.join("a.AppImage");
        fs::write(&f, fake_appimage("gh-releases-zsync|demo|app|latest|Demo-*x86_64.AppImage.zsync", 2)).unwrap();
        let h = read_header(&f).unwrap();
        assert_eq!((h.kind, h.update_info.as_str()), (2, "gh-releases-zsync|demo|app|latest|Demo-*x86_64.AppImage.zsync"));
        // Das Dateisystem beginnt hinter den Abschnittsköpfen
        let all = fs::read(&f).unwrap();
        assert_eq!(&all[h.payload as usize..], b"hsqs-und-so-weiter");
        fs::write(&f, fake_appimage("", 1)).unwrap();
        assert_eq!(read_header(&f).unwrap().kind, 1);
        fs::write(&f, fake_appimage("", 0)).unwrap();
        assert_eq!(read_header(&f).unwrap().kind, 9);
        fs::write(&f, b"#!/bin/sh\necho nein\n").unwrap();
        assert_eq!(read_header(&f).unwrap().kind, 0);
        fs::write(&f, b"\x7fELF").unwrap();
        assert_eq!(read_header(&f).unwrap().kind, 0);
        // Unsinn in den Köpfen: kein Absturz, keine Angabe
        let mut broken = fake_appimage("x", 2);
        broken[0x28..0x30].copy_from_slice(&u64::MAX.to_le_bytes());
        fs::write(&f, &broken).unwrap();
        assert_eq!(read_header(&f).unwrap().update_info, "");
        let mut broken = fake_appimage("x", 2);
        broken[0x3c..0x3e].copy_from_slice(&9999u16.to_le_bytes());
        fs::write(&f, &broken).unwrap();
        assert_eq!(read_header(&f).unwrap(), Header { kind: 2, ..Header::default() });
    }

    #[test]
    fn namen_muster_und_auswahl() {
        assert_eq!(slug("Demo-Programm 2 (Beta)"), "demo-programm-2-beta");
        assert_eq!(slug("Größe"), "groesse");
        assert_eq!(slug("../../etc"), "etc");
        assert_eq!(name_from_file("LocalSend-1.18.2-linux-x86-64.AppImage"), "LocalSend");
        assert_eq!(name_from_file("nvim-linux-x86_64.appimage"), "nvim");
        assert_eq!(name_from_file("Bambu_Studio_linux_fedora-v02.04.AppImage"), "Bambu Studio");
        assert_eq!(pattern_for("LocalSend-1.18.2-linux-x86-64.AppImage"), "LocalSend-*-linux-x86-64.AppImage");
        assert_eq!(pattern_for("OrcaSlicer_Linux_AppImage_Ubuntu2404_V2.3.1.AppImage"), "OrcaSlicer_Linux_AppImage_Ubuntu*_V*.AppImage");
        assert_eq!(pattern_for("app-x64-20261201.AppImage"), "app-x64-*.AppImage");
        assert!(matches("LocalSend-*-linux-x86-64.AppImage", "localsend-1.19.0-linux-x86-64.appimage"));
        assert!(!matches("LocalSend-*-linux-x86-64.AppImage", "LocalSend-1.19.0-linux-arm-64.AppImage"));
        assert!(matches("*", "x") && matches("a*b*c", "aXbYc") && !matches("a*b", "ab c") && matches("", "") && !matches("", "a"));
        assert_eq!(safe_file_name("../Mein Programm (1).AppImage"), "_Mein_Programm__1_.AppImage");
        assert_eq!(safe_file_name("-x"), "x.AppImage");
        assert_eq!(exec_quote("/home/a b/$x\"y`z\\%.AppImage"), "\"/home/a b/\\\\$x\\\\\"y\\\\`z\\\\\\\\%%.AppImage\"");

        let src = Source { owner: "demo".into(), repo: "app".into(), ..Source::default() };
        assert!(foreign_arch("demo-arm-64.appimage") && foreign_arch("demo_armhf.appimage") && !foreign_arch("charm-1.0-x86_64.appimage") && !foreign_arch("alarm.appimage"));
        let json = release_json("v2", &[("Demo-2-x86_64.AppImage", 10, ""), ("Demo-2-aarch64.AppImage", 10, ""), ("Demo-2-x86_64.AppImage.zsync", 1, ""), ("Demo-2.tar.gz", 5, "")]);
        let r = parse_release(&json, &src).unwrap();
        assert_eq!(r.assets.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["Demo-2-x86_64.AppImage"]);
        assert_eq!(pick(&r, ""), Pick::One(&r.assets[0]));
        // ohne Architektur im Namen: gilt als x86-64; zwei Spielarten: wählen oder Muster
        let json = release_json("v2", &[("Demo-2.AppImage", 10, &"a".repeat(64)), ("Demo-2-lite.AppImage", 10, "zu-kurz")]);
        let r = parse_release(&json, &src).unwrap();
        assert_eq!(r.assets.len(), 2);
        assert_eq!((r.assets[0].digest.len(), r.assets[1].digest.len()), (0, 64));
        assert_eq!(pick(&r, ""), Pick::Many);
        assert_eq!(pick(&r, "Demo-*-lite.AppImage"), Pick::One(&r.assets[0]));
        assert_eq!(pick(&r, "Demo-*.AppImage"), Pick::Many);
        // Dateien, die nicht von diesem Projekt bei github.com kommen, zählen nicht
        let foreign = r#"{"tag_name":"v1","assets":[{"name":"x.AppImage","size":1,"browser_download_url":"https://evil.example/demo/app/releases/download/v1/x.AppImage"},{"name":"y.AppImage","size":1,"browser_download_url":"https://github.com/other/app/releases/download/v1/y.AppImage"}]}"#;
        assert_eq!(pick(&parse_release(foreign, &src).unwrap(), ""), Pick::None);
        assert_eq!(parse_release(r#"{"message":"Not Found"}"#, &src).unwrap_err(), "Not Found");
        assert!(parse_release("<html>", &src).is_err());
    }

    #[test]
    fn datei_aufnehmen_ersetzen_entfernen() {
        let dir = Scratch::new("datei");
        let paths = Paths::under(&dir.0);
        let download = dir.0.join("Downloads");
        fs::create_dir_all(&download).unwrap();
        let file = download.join("Demo App-1.2.3-x86_64.AppImage");
        fs::write(&file, fake_appimage("gh-releases-zsync|demo|app|latest|Demo-*x86_64.AppImage.zsync", 2)).unwrap();
        let mut fake = Fake::new();
        let seen = inspect(&mut fake, &paths, &file).unwrap();
        assert!(seen.read && !seen.replaces);
        assert_eq!((seen.name.as_str(), seen.id.as_str(), seen.version.as_str(), seen.comment.as_str()), ("Demo-Programm", "demo-programm", "1.2.3", "Zum Testen"));
        assert!(seen.icon.ends_with("demo.png"));
        // unsquashfs bekam die Stelle hinter dem ELF-Kopf und nur Muster der obersten Ebene
        let call = &fake.calls[0];
        assert_eq!(call[0], "unsquashfs");
        assert!(call.contains(&read_header(&file).unwrap().payload.to_string()) && call.ends_with(&args(&["*.desktop", ".DirIcon", "*.png", "*.svg"])));

        let e = add_file(&mut fake, &paths, &file).unwrap();
        assert_eq!(e.path, paths.apps.join("Demo_App-1.2.3-x86_64.AppImage").to_string_lossy());
        assert!(file.exists(), "die Vorlage bleibt (kopiert, nicht verschoben)");
        assert_eq!(fs::metadata(&e.path).unwrap().permissions().mode() & 0o777, 0o755);
        assert_eq!(e.source.as_ref().unwrap().label(), "github:demo/app");
        assert!(e.embedded && e.release.is_empty());
        let text = fs::read_to_string(paths.entry_file("demo-programm")).unwrap();
        assert!(text.contains("\nName=Demo-Programm\n") && text.contains("\nX-MikOS-Source=github:demo/app\n") && text.contains("\nX-MikOS-Pattern=Demo-*x86_64.AppImage\n"));
        assert!(text.ends_with(&format!("Exec=\"{}\" %U\n", e.path)));
        assert_eq!(list(&paths), vec![e.clone()]);
        assert_eq!(fs::read(paths.icons.join("demo-programm.png")).unwrap(), b"PNG");

        // dieselbe App in neuerer Datei: ersetzt, die alte bleibt als vorige; die Quelle bleibt
        let newer = download.join("Demo App-1.3.0-x86_64.AppImage");
        fs::write(&newer, fake_appimage("", 2)).unwrap();
        assert!(inspect(&mut fake, &paths, &newer).unwrap().replaces);
        let e2 = add_file(&mut fake, &paths, &newer).unwrap();
        assert_eq!((e2.previous.as_str(), e2.source.is_some(), e2.embedded), (e.path.as_str(), true, true));
        assert_eq!(list(&paths).len(), 1);
        // zurück zur vorigen
        let back = restore(&mut fake, &paths, "demo-programm").unwrap();
        assert_eq!((back.path.as_str(), back.previous.as_str()), (e.path.as_str(), e2.path.as_str()));
        // Quelle von Hand setzen und wieder nehmen
        let other = Source { owner: "x".into(), repo: "y".into(), ..Source::default() };
        let set = set_source(&paths, "demo-programm", Some(other.clone())).unwrap();
        assert_eq!((set.source, set.embedded), (Some(other), false));
        assert_eq!(set_source(&paths, "demo-programm", None).unwrap().source, None);
        // entfernen: beide Dateien, Starter und Symbol sind weg – die Vorlage im Download-Ordner nicht
        assert_eq!(remove(&paths, "demo-programm").unwrap(), "Demo-Programm ist entfernt.");
        assert!(list(&paths).is_empty() && !Path::new(&e.path).exists() && !Path::new(&e2.path).exists() && file.exists());
        assert!(!paths.icons.join("demo-programm.png").exists());
        assert!(remove(&paths, "demo-programm").is_err() && remove(&paths, "../x").is_err());

        // liegt die Datei schon in ~/Applications: bleibt, wenn sie harmlos heißt – sonst eine Kopie mit sauberem Namen
        let plain = paths.apps.join("Schon-da.AppImage");
        let odd = paths.apps.join("Schon da\nX-Fremd=1.AppImage");
        fs::write(&plain, fake_appimage("", 2)).unwrap();
        fs::write(&odd, fake_appimage("", 2)).unwrap();
        fake.desktop = Some("[Desktop Entry]\nName=Schon da\n".into());
        assert_eq!(add_file(&mut fake, &paths, &plain).unwrap().path, plain.to_string_lossy());
        let kept = add_file(&mut fake, &paths, &odd).unwrap();
        assert_eq!(kept.path, paths.apps.join("Schon_da_X-Fremd_1.AppImage").to_string_lossy());
        assert!(!fs::read_to_string(paths.entry_file("schon-da")).unwrap().contains("\nX-Fremd"));
        remove(&paths, "schon-da").unwrap();
        fake.desktop = Fake::new().desktop;
        // kein AppImage
        let script = download.join("x.AppImage");
        fs::write(&script, b"#!/bin/sh\n").unwrap();
        assert!(add_file(&mut fake, &paths, &script).unwrap_err().contains("kein AppImage"));
        // nicht lesbar (anderes Dateisystem): Name aus dem Dateinamen
        fake.desktop = None;
        let seen = inspect(&mut fake, &paths, &file).unwrap();
        assert_eq!((seen.read, seen.name.as_str(), seen.id.as_str()), (false, "Demo App", "demo-app"));
    }

    #[test]
    fn fremde_starter_und_dateien_bleiben() {
        let dir = Scratch::new("fremd");
        let paths = Paths::under(&dir.0);
        fs::create_dir_all(&paths.entries).unwrap();
        fs::create_dir_all(&paths.apps).unwrap();
        let outside = dir.0.join("wichtig.AppImage");
        fs::write(&outside, b"x").unwrap();
        // ein Starter, der auf eine Datei außerhalb von ~/Applications zeigt
        fs::write(paths.entry_file("fremd"), format!("[Desktop Entry]\nName=Fremd\nX-MikOS-AppImage={}\nX-MikOS-Previous=/etc/passwd\n", outside.display())).unwrap();
        // Starter ohne unsere Zeile und mit krummer Kennung zählen nicht
        fs::write(paths.entries.join("mikos-appimage-ohne.desktop"), "[Desktop Entry]\nName=Ohne\n").unwrap();
        fs::write(paths.entries.join("mikos-appimage-Gross.desktop"), "[Desktop Entry]\nX-MikOS-AppImage=/x\n").unwrap();
        fs::write(paths.entries.join("firefox.desktop"), "[Desktop Entry]\nX-MikOS-AppImage=/x\n").unwrap();
        assert_eq!(list(&paths).iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["fremd"]);
        assert!(remove(&paths, "fremd").unwrap().contains("bleibt"));
        assert!(outside.exists() && !paths.entry_file("fremd").exists());
    }

    #[test]
    fn aus_github_holen_und_aktualisieren() {
        let dir = Scratch::new("github");
        let paths = Paths::under(&dir.0);
        let mut fake = Fake::new();
        fake.payload = fake_appimage("", 2);
        fake.sum = "b".repeat(64);
        let size = fake.payload.len();
        fake.release = release_json("v1.0", &[("Demo-1.0-x86_64.AppImage", size, &"b".repeat(64)), ("Demo-1.0-aarch64.AppImage", size, "")]);
        let found = lookup(&mut fake, "https://github.com/demo/app").unwrap();
        assert_eq!((found.tag.as_str(), found.chosen.as_str(), found.assets.len()), ("v1.0", "Demo-1.0-x86_64.AppImage", 1));
        let (e, checked) = install(&mut fake, &paths, &found.source, &found.chosen).unwrap();
        assert!(checked.contains("SHA-256"));
        assert_eq!((e.id.as_str(), e.release.as_str(), e.release_tag.as_str()), ("demo-programm", "v1.0", "v1.0"));
        assert_eq!(e.source.as_ref().unwrap().pattern, "Demo-*-x86_64.AppImage");
        assert!(Path::new(&e.path).is_file() && !part_file(&paths).exists());
        // der Download ging nur über https und ohne Umweg über andere Protokolle
        let dl = fake.calls.iter().find(|c| c[0] == "curl" && c.contains(&"-o".to_string())).unwrap();
        assert!(dl.windows(2).any(|w| w == ["--proto", "=https"]) && dl.windows(2).any(|w| w == ["--proto-redir", "=https"]));
        assert_eq!(dl.last().unwrap(), "https://github.com/demo/app/releases/download/v1.0/Demo-1.0-x86_64.AppImage");

        // Stand abfragen: nichts Neues; innerhalb von sechs Stunden keine zweite Abfrage
        let state = check(&mut fake, &paths, false);
        assert!(!rows(&paths, &state)[0].update);
        let before = fake.calls.len();
        check(&mut fake, &paths, false);
        assert_eq!(fake.calls.len(), before);
        assert!(fresh(&state, state.checked + CHECK_INTERVAL - 1) && !fresh(&state, state.checked + CHECK_INTERVAL) && !fresh(&State::default(), 5));
        assert!(update(&mut fake, &paths, "demo-programm", "").unwrap_err().contains("schon auf dem Stand"));

        // neues Release
        fake.release = release_json("v1.1", &[("Demo-1.1-x86_64.AppImage", size, &"b".repeat(64))]);
        let state = check(&mut fake, &paths, true);
        let row = &rows(&paths, &state)[0];
        assert!(row.update && row.available == "v1.1");
        assert!(text(&rows(&paths, &state)).contains("Demo-Programm [demo-programm] – Quelle github:demo/app, Stand v1.0, Update: v1.1"));
        let (e2, _) = update(&mut fake, &paths, "demo-programm", "").unwrap();
        assert_eq!((e2.release_tag.as_str(), e2.previous.as_str(), e2.previous_tag.as_str()), ("v1.1", e.path.as_str(), "v1.0"));
        assert!(Path::new(&e2.path).is_file() && Path::new(&e.path).is_file());
        assert!(!rows(&paths, &read_state(&paths))[0].update, "nach dem Update ist der gemerkte Stand verworfen");
        // noch ein Release: die vorvorige Datei verschwindet
        fake.release = release_json("v1.2", &[("Demo-1.2-x86_64.AppImage", size, &"b".repeat(64))]);
        let (e3, _) = update(&mut fake, &paths, "demo-programm", "").unwrap();
        assert!(!Path::new(&e.path).exists() && Path::new(&e2.path).is_file() && e3.previous == e2.path);
        // gleiches Release, gleicher Dateiname, neu hochgeladen (fester Kanal): alte Datei beiseite
        let fixed = Source { channel: "continuous".into(), ..e3.source.clone().unwrap() };
        set_source(&paths, "demo-programm", Some(fixed)).unwrap();
        fake.release = release_json("continuous", &[("Demo-1.2-x86_64.AppImage", size, "")]);
        let (e4, checked) = update(&mut fake, &paths, "demo-programm", "").unwrap();
        assert!(checked.contains("keine Prüfsumme"));
        assert_eq!(e4.path, e3.path);
        assert!(e4.previous.ends_with("Demo-1.2-x86_64.AppImage.vorige") && Path::new(&e4.previous).is_file());
        assert_eq!(e4.release, "continuous@2026-12-01T10:00:00Z");

        // falsche Prüfsumme, falsche Größe, kein AppImage: verworfen, nichts bleibt liegen, der Eintrag bleibt
        set_source(&paths, "demo-programm", Some(Source { channel: String::new(), ..e4.source.clone().unwrap() })).unwrap();
        fake.release = release_json("continuous", &[("Demo-1.3-x86_64.AppImage", size, &"c".repeat(64))]);
        assert!(update(&mut fake, &paths, "demo-programm", "").unwrap_err().contains("Prüfsumme"));
        fake.release = release_json("continuous", &[("Demo-1.3-x86_64.AppImage", size + 1, "")]);
        assert!(update(&mut fake, &paths, "demo-programm", "").unwrap_err().contains("Byte"));
        fake.payload = b"<html>Fehler</html>".to_vec();
        fake.release = release_json("continuous", &[("Demo-1.3-x86_64.AppImage", fake.payload.len(), "")]);
        assert!(update(&mut fake, &paths, "demo-programm", "").unwrap_err().contains("kein AppImage"));
        assert!(!part_file(&paths).exists());
        assert_eq!(find(&paths, "demo-programm").unwrap().path, e4.path);

        // GitHub antwortet nicht wie erhofft
        fake.code = "403";
        fake.release = r#"{"message":"API rate limit exceeded for 203.0.113.7."}"#.into();
        assert!(lookup(&mut fake, "demo/app").unwrap_err().contains("60 je Stunde"));
        fake.release = r#"{"message":"Repository access blocked"}"#.into();
        assert_eq!(lookup(&mut fake, "demo/app").unwrap_err(), "GitHub lehnt die Abfrage ab: Repository access blocked");
        fake.code = "404";
        assert!(lookup(&mut fake, "demo/app").unwrap_err().contains("kein veröffentlichtes Release"));
        let state = check(&mut fake, &paths, true);
        assert!(!rows(&paths, &state)[0].update && rows(&paths, &state)[0].error.contains("gibt es nicht"));
        let mut none = RecordingRunner { missing: vec!["curl".into()], ..RecordingRunner::default() };
        assert!(lookup(&mut none, "demo/app").unwrap_err().contains("curl fehlt"));
    }

    #[test]
    fn stand_an_der_pruefsumme_erkennen() {
        let dir = Scratch::new("summe");
        let paths = Paths::under(&dir.0);
        let file = dir.0.join("Demo-1.0-x86_64.AppImage");
        fs::write(&file, fake_appimage("gh-releases-zsync|demo|app|latest|Demo-*x86_64.AppImage.zsync", 2)).unwrap();
        let mut fake = Fake::new();
        let e = add_file(&mut fake, &paths, &file).unwrap();
        assert!(e.release.is_empty());
        fake.sum = "d".repeat(64);
        fake.release = release_json("v1.0", &[("Demo-1.0-x86_64.AppImage", e.size as usize, &"d".repeat(64))]);
        let state = check(&mut fake, &paths, false);
        let row = &rows(&paths, &state)[0];
        assert_eq!((row.update, row.entry.release_tag.as_str()), (false, "v1.0"));
        // andere Datei als im Release: Update wird angeboten
        set_source(&paths, "demo-programm", e.source.clone().map(|s| Source { pattern: String::new(), ..s })).unwrap();
        fake.sum = "e".repeat(64);
        let state = check(&mut fake, &paths, true);
        assert!(rows(&paths, &state)[0].update);
    }
}
