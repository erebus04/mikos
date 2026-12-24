//! Software: Apps suchen, vormerken, installieren und entfernen (Reiter „Software“, seit 0.22).
//!
//! Woher die Apps kommen:
//! * **Arch Linux** – die App-Daten (AppStream) aus dem Paket `archlinux-appstream-data`:
//!   `/usr/share/swcatalog/xml/{core,extra,multilib}.xml.gz`, Symbole daneben unter `icons/`.
//! * **Flathub** – die App-Daten, die Flatpak für die Quelle `flathub` lädt:
//!   `/var/lib/flatpak/appstream/flathub/x86_64/active/appstream.xml.gz`.
//! * **MikOS und Chaotic-AUR** haben keine App-Daten. Was MikOS empfiehlt, steht mit Name und
//!   Beschreibung in [`RECOMMENDED`]; alles andere aus diesen Quellen findet die Suche nur über den
//!   Paketnamen.
//!
//! Gelesen wird nur; installiert und entfernt wird über `system-aendern software-installieren` bzw.
//! `software-entfernen` (Passwort eines Verwalters, Snapshot davor) – erst nach einem Plan, der zeigt,
//! was geschieht. Das AUR selbst ist bewusst nicht dabei.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::BufRead;
use std::path::{Path, PathBuf};

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use serde::{Deserialize, Serialize};

use crate::run::Runner;
use crate::system::{Places, Plan};

/// Empfohlen von MikOS: `Kategorie | paket:NAME oder flatpak:KENNUNG | Name | Beschreibung`.
/// Name und Beschreibung nur, wo die App-Daten fehlen (Pakete von MikOS) oder nicht passen (ein
/// Paket mit mehreren Apps). Was es in den eingebundenen Quellen nicht gibt, erscheint nicht.
pub const RECOMMENDED: &str = include_str!("../data/software-empfohlen.txt");
/// Suche nach Aufgabe: `stichwort, stichwort … = paket paket …` (Paketnamen oder Flatpak-Kennungen).
pub const KEYWORDS: &str = include_str!("../data/software-stichworte.txt");

/// Die Kategorien der Seite: Kennung, Name, Erläuterung, zugehörige AppStream-Kategorien.
pub const CATEGORIES: [(&str, &str, &str, &[&str]); 8] = [
    ("buero", "Büro", "Schreiben, Tabellen, PDF", &["Office"]),
    ("internet", "Internet", "Browser, Mail, Chat", &["Network", "WebBrowser", "Email", "Chat", "InstantMessaging"]),
    ("bild", "Bild und Foto", "Bearbeiten, Zeichnen", &["Graphics", "Photography"]),
    ("video", "Video und Ton", "Schneiden, Aufnehmen, Hören", &["AudioVideo", "Audio", "Video"]),
    ("cad", "3D-Druck und CAD", "Slicer, Konstruktion", &["Engineering", "3DGraphics"]),
    ("spiele", "Spiele", "Plattformen, Spiele, Werkzeuge", &["Game"]),
    ("entwicklung", "Entwicklung", "Editoren, Git, Container", &["Development"]),
    ("system", "System", "Sicherung, Platten, Fernzugriff", &["System", "Utility", "Settings"]),
];

/// Eine Quelle, aus der sich eine App installieren lässt.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    /// `arch`, `mikos`, `chaotic` oder `flathub`
    pub kind: String,
    /// Name für die Anzeige
    pub label: String,
    /// was das Werkzeug bekommt: `paket:NAME` oder `flatpak:KENNUNG`
    pub item: String,
    /// Paketname bzw. Flatpak-Kennung
    pub package: String,
    /// Fassung, die sich aus dieser Quelle installieren lässt: bei Paketen die der Paketquelle,
    /// bei Flathub die jüngste laut App-Daten; leer, wenn unbekannt
    pub version: String,
    /// lässt sich jetzt installieren (steht in einer eingebundenen Quelle)
    pub available: bool,
    /// ist installiert
    pub installed: bool,
    /// warum nicht verfügbar, oder was man wissen sollte
    pub note: String,
    /// als Flatpak aus einer Datei installiert (seit 0.48 eine Liste unter Software › Aus Datei)
    pub from_file: bool,
}

/// Eine App.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct App {
    /// Kennung (AppStream-Kennung ohne `.desktop`, sonst `paket:NAME`)
    pub id: String,
    pub name: String,
    /// ein Satz
    pub summary: String,
    /// Beschreibung als Text (Absätze durch Zeilenumbruch getrennt)
    pub description: String,
    pub license: String,
    pub developer: String,
    pub homepage: String,
    /// Fassung laut App-Daten (kann hinter der Paketquelle zurückliegen)
    pub version: String,
    /// Pfad des Symbols (64×64), leer: keins
    pub icon: String,
    /// Adressen der Bildschirmfotos (höchstens vier)
    pub screenshots: Vec<String>,
    /// Kategorien der Seite (Kennungen aus [`CATEGORIES`])
    pub categories: Vec<String>,
    /// Stichwörter für die Suche, klein geschrieben
    #[serde(skip)]
    pub keywords: Vec<String>,
    pub sources: Vec<Source>,
    /// von MikOS empfohlen
    pub recommended: bool,
}

impl App {
    pub fn installed(&self) -> bool {
        self.sources.iter().any(|s| s.installed)
    }
    fn has_kind(&self, kind: &str) -> bool {
        self.sources.iter().any(|s| s.kind == kind)
    }
}

/// Kurzfassung einer App für Listen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Brief {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub icon: String,
    /// Name der ersten Kategorie der Seite (für die Spalte der Tabelle), leer: keine
    pub category: String,
    pub sources: Vec<Source>,
    pub installed: bool,
    pub recommended: bool,
}

impl From<&App> for Brief {
    fn from(a: &App) -> Self {
        let category = a.categories.first().and_then(|id| CATEGORIES.iter().find(|(c, ..)| c == id)).map(|(_, name, ..)| name.to_string()).unwrap_or_default();
        Brief { id: a.id.clone(), name: a.name.clone(), summary: a.summary.clone(), icon: a.icon.clone(), category, sources: a.sources.clone(), installed: a.installed(), recommended: a.recommended }
    }
}

/// Eine Kategorie mit der Zahl ihrer Apps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CategoryInfo {
    pub id: String,
    pub name: String,
    pub hint: String,
    pub count: usize,
}

/// Startansicht: Kategorien, Empfohlenes, Zahlen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Home {
    pub categories: Vec<CategoryInfo>,
    pub recommended: Vec<Brief>,
    /// Zahl aller Apps
    pub total: usize,
    /// App-Daten von Arch gefunden
    pub arch_data: bool,
    /// Flathub ist als Quelle eingerichtet und seine App-Daten sind da
    pub flathub: bool,
    /// Chaotic-AUR ist eingebunden
    pub chaotic: bool,
    /// multilib ist eingebunden
    pub multilib: bool,
    /// was sich nicht lesen ließ
    pub notes: Vec<String>,
}

/// Alles, was die Seite kennt.
#[derive(Debug, Clone, Default)]
pub struct Catalog {
    apps: Vec<App>,
    /// Paketname bzw. Flatpak-Kennung → Index in `apps`
    by_package: HashMap<String, usize>,
    /// Stichwort → Pakete
    keywords: Vec<(Vec<String>, Vec<String>)>,
    /// Pakete der Quellen ohne App-Daten: Name → (Quelle, installiert)
    plain: BTreeMap<String, (String, bool, String)>,
    arch_data: bool,
    flathub: bool,
    repos: HashSet<String>,
    notes: Vec<String>,
}

/// Für die Oberfläche: ein Wert dieses Moduls als JSON.
pub fn to_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

// --- App-Daten lesen ---------------------------------------------------------------------------

/// Eine App, wie sie in einer AppStream-Datei steht.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Raw {
    id: String,
    pkgname: String,
    bundle: String,
    name: String,
    name_de: String,
    summary: String,
    summary_de: String,
    desc: String,
    desc_de: String,
    license: String,
    developer: String,
    categories: Vec<String>,
    keywords: Vec<String>,
    icons: Vec<(u32, String)>,
    screenshots: Vec<String>,
    homepage: String,
    version: String,
}

fn attr(e: &BytesStart, key: &str) -> String {
    e.attributes()
        .flatten()
        .find(|a| a.key.as_ref() == key.as_bytes())
        .and_then(|a| a.normalized_value(quick_xml::XmlVersion::Implicit1_0).ok().map(|v| v.into_owned()))
        .unwrap_or_default()
}

fn squeeze(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Welche Elemente einer App gelesen werden (Pfad unterhalb von `component`).
fn wanted(path: &[String], name: &str) -> bool {
    match path.first().map(String::as_str) {
        None => matches!(
            name,
            "id" | "pkgname" | "name" | "summary" | "description" | "project_license" | "developer_name" | "developer" | "categories" | "keywords" | "icon" | "url" | "bundle" | "screenshots" | "releases"
        ),
        Some("description") => true,
        Some("developer") => name == "name",
        Some("categories") => name == "category",
        Some("keywords") => name == "keyword",
        Some("screenshots") => (path.len() == 1 && name == "screenshot") || (path.len() == 2 && name == "image"),
        Some("releases") => path.len() == 1 && name == "release",
        _ => false,
    }
}

/// Verarbeitet den Text eines Elements. Seit quick-xml 0.38 kommt Text in Stücken an (Text, Zeichen- und
/// Entity-Verweise wie `&amp;` einzeln); [`parse_catalog`] setzt sie zusammen und ruft das hier einmal je
/// zusammenhängendem Text auf.
fn take_text(app: &mut Raw, path: &[String], meta: &[(bool, String, String)], para: &mut String, text: &str) {
    let Some((de, kind, width)) = meta.last().cloned() else { return };
    let p: Vec<&str> = path.iter().map(String::as_str).collect();
    match p.as_slice() {
        ["id"] => app.id = text.trim().to_string(),
        ["pkgname"] => app.pkgname = text.trim().to_string(),
        ["name"] if de => app.name_de = squeeze(text),
        ["name"] => app.name = squeeze(text),
        ["summary"] if de => app.summary_de = squeeze(text),
        ["summary"] => app.summary = squeeze(text),
        ["project_license"] => app.license = squeeze(text),
        ["developer_name"] | ["developer", "name"] if app.developer.is_empty() || de => app.developer = squeeze(text),
        ["categories", "category"] => app.categories.push(text.trim().to_string()),
        ["keywords", "keyword"] => app.keywords.push(squeeze(text).to_lowercase()),
        ["icon"] if kind == "cached" => app.icons.push((width.parse().unwrap_or(64), text.trim().to_string())),
        ["url"] if kind == "homepage" => app.homepage = text.trim().to_string(),
        ["bundle"] if kind == "flatpak" => app.bundle = text.trim().to_string(),
        ["screenshots", "screenshot", "image"] if (kind.is_empty() || kind == "source") && app.screenshots.len() < 4 => {
            let url = text.trim();
            if url.starts_with("https://") {
                app.screenshots.push(url.to_string());
            }
        }
        ["description", ..] => {
            if !para.is_empty() {
                para.push(' ');
            }
            para.push_str(&squeeze(text));
        }
        _ => {}
    }
}

/// Liest eine AppStream-Sammlung (schon entpackt). Liefert die Herkunft (`origin` der Wurzel) und
/// die Desktop-Apps. Übersetzungen außer Deutsch und alles, was die Seite nicht braucht, wird
/// übersprungen – die Dateien sind entpackt 30 bis 50 MB groß.
fn parse_catalog<R: BufRead>(input: R) -> Result<(String, Vec<Raw>), String> {
    let mut reader = Reader::from_reader(input);
    let (mut buf, mut skip) = (Vec::new(), Vec::new());
    let mut origin = String::new();
    let mut out = Vec::new();
    let mut cur: Option<Raw> = None;
    // Pfad unterhalb der App; dazu je Element: deutsch?, Attribut type, Attribut width
    let mut path: Vec<String> = Vec::new();
    let mut meta: Vec<(bool, String, String)> = Vec::new();
    let mut para = String::new();
    // Text eines Elements, aus seinen Stücken zusammengesetzt; verarbeitet, sobald etwas anderes folgt
    let mut pending = String::new();
    loop {
        buf.clear();
        let event = reader.read_event_into(&mut buf);
        if !matches!(event, Ok(Event::Text(_) | Event::CData(_) | Event::GeneralRef(_))) && !pending.is_empty() {
            if let Some(app) = cur.as_mut() {
                if !pending.trim().is_empty() {
                    take_text(app, &path, &meta, &mut para, &pending);
                }
            }
            pending.clear();
        }
        match event {
            Err(e) => return Err(format!("App-Daten nicht lesbar (Stelle {}): {e}", reader.buffer_position())),
            Ok(Event::Eof) => break,
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                let Some(app) = cur.as_mut() else {
                    if name == "components" {
                        origin = attr(&e, "origin");
                    } else if name == "component" && matches!(attr(&e, "type").as_str(), "desktop-application" | "desktop") {
                        cur = Some(Raw::default());
                        path.clear();
                        meta.clear();
                    } else {
                        skip.clear();
                        reader.read_to_end_into(e.name(), &mut skip).map_err(|e| format!("App-Daten nicht lesbar: {e}"))?;
                    }
                    continue;
                };
                let lang = attr(&e, "xml:lang");
                let inherited_de = meta.last().is_some_and(|m| m.0);
                if !wanted(&path, &name) || (!lang.is_empty() && lang != "de") {
                    skip.clear();
                    reader.read_to_end_into(e.name(), &mut skip).map_err(|e| format!("App-Daten nicht lesbar: {e}"))?;
                    continue;
                }
                if path.len() == 1 && path[0] == "releases" {
                    if app.version.is_empty() {
                        app.version = attr(&e, "version");
                    }
                    skip.clear();
                    reader.read_to_end_into(e.name(), &mut skip).map_err(|e| format!("App-Daten nicht lesbar: {e}"))?;
                    continue;
                }
                meta.push((lang == "de" || inherited_de, attr(&e, "type"), attr(&e, "width")));
                path.push(name);
            }
            Ok(Event::Empty(e)) => {
                if let Some(app) = cur.as_mut() {
                    if path.len() == 1 && path[0] == "releases" && e.name().as_ref() == b"release" && app.version.is_empty() {
                        app.version = attr(&e, "version");
                    }
                }
            }
            Ok(Event::Text(t)) => {
                if cur.is_some() {
                    pending.push_str(&t.decode().unwrap_or_default());
                }
            }
            Ok(Event::CData(t)) => {
                if cur.is_some() {
                    pending.push_str(&t.decode().unwrap_or_default());
                }
            }
            Ok(Event::GeneralRef(r)) => {
                if cur.is_some() {
                    match r.resolve_char_ref() {
                        Ok(Some(c)) => pending.push(c),
                        _ => pending.push_str(match r.decode().unwrap_or_default().as_ref() {
                            "amp" => "&", "lt" => "<", "gt" => ">", "quot" => "\"", "apos" => "'", _ => "",
                        }),
                    }
                }
            }
            Ok(Event::End(e)) => {
                if cur.is_none() {
                    continue;
                }
                if path.is_empty() {
                    // Ende der App
                    if e.name().as_ref() == b"component" {
                        if let Some(app) = cur.take() {
                            if !app.id.is_empty() && !(app.name.is_empty() && app.name_de.is_empty()) {
                                out.push(app);
                            }
                        }
                    }
                    continue;
                }
                let name = path.pop().unwrap_or_default();
                let (de, ..) = meta.pop().unwrap_or_default();
                let in_description = path.first().is_some_and(|p| p == "description");
                if in_description && matches!(name.as_str(), "p" | "li") && !para.is_empty() {
                    if let Some(app) = cur.as_mut() {
                        let target = if de { &mut app.desc_de } else { &mut app.desc };
                        if !target.is_empty() {
                            target.push('\n');
                        }
                        if name == "li" {
                            target.push_str("• ");
                        }
                        target.push_str(&para);
                    }
                    para.clear();
                } else if name == "description" {
                    para.clear();
                }
            }
            Ok(_) => {}
        }
    }
    Ok((origin, out))
}

/// Eine gelesene AppStream-Datei im Zwischenspeicher des Benutzers. Gilt, solange Fassung der App,
/// Pfad, Größe und Änderungszeit der Datei dieselben sind.
#[derive(Serialize, Deserialize)]
struct Stored {
    app: String,
    file: String,
    len: u64,
    mtime: u128,
    origin: String,
    apps: Vec<Raw>,
}

/// Wo die gelesenen App-Daten zwischengespeichert werden (`$XDG_CACHE_HOME`, sonst `~/.cache`).
pub fn cache_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from).filter(|p| p.is_absolute()).map(|h| h.join(".cache")))?;
    Some(base.join("mikos-cockpit").join("software"))
}

/// Der Dateiname der Ablage zu einer Quelldatei: ihr Name (zum Wiedererkennen, gekürzt und auf harmlose
/// Zeichen beschränkt) und ein Hash über den ganzen Pfad (FNV-1a, 64 Bit – fest, also bei jedem Start
/// und mit jeder Rust-Fassung derselbe). Bis 0.35.1 wurde der Pfad nur zeichenweise ersetzt: `/a/b_c`
/// und `/a/b/c` bekamen dieselbe Ablage. Falsche Daten gab es dadurch nicht (der Pfad steht auch in der
/// Ablage), aber die beiden verdrängten einander.
fn cache_name(file: &Path) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in file.as_os_str().as_encoded_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let base: String = file
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
        .chars()
        .take(60)
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' })
        .collect();
    format!("{base}-{hash:016x}.json")
}

/// Räumt den Ordner der Ablagen auf: Jede Ablage (`.json`), die zu keiner der gerade gelesenen
/// Quelldateien gehört, wird gelöscht – Namen aus früheren Fassungen und Ablagen verschwundener Quellen.
/// Anderes im Ordner bleibt. Fehler sind gleichgültig.
fn prune_cache(dir: &Path, used: &[PathBuf]) {
    let keep: HashSet<String> = used.iter().map(|f| cache_name(f)).collect();
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".json") && !keep.contains(&name) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn stamp(file: &Path) -> Option<(u64, u128)> {
    let meta = std::fs::metadata(file).ok()?;
    let mtime = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos();
    Some((meta.len(), mtime))
}

/// Wie `read_gz`, aber mit Zwischenspeicher: Das Entpacken und Lesen der App-Daten (bei Flathub
/// rund 50 MB XML) entfällt, solange sich die Datei nicht geändert hat. Jeder Fehler am
/// Zwischenspeicher führt nur dazu, dass frisch gelesen wird.
fn read_gz_cached(file: &Path, cache: Option<&Path>) -> Result<(String, Vec<Raw>), String> {
    let (Some(dir), Some((len, mtime))) = (cache, stamp(file)) else { return read_gz(file) };
    let key = file.to_string_lossy().to_string();
    let name = cache_name(file);
    let stored_at = dir.join(&name);
    let app = env!("CARGO_PKG_VERSION");
    if let Ok(f) = std::fs::File::open(&stored_at) {
        if let Ok(s) = serde_json::from_reader::<_, Stored>(std::io::BufReader::with_capacity(1 << 16, f)) {
            if s.app == app && s.file == key && s.len == len && s.mtime == mtime {
                return Ok((s.origin, s.apps));
            }
        }
    }
    let (origin, apps) = read_gz(file)?;
    let stored = Stored { app: app.to_string(), file: key, len, mtime, origin, apps };
    let tmp = dir.join(format!("{name}.{}", std::process::id()));
    let written = std::fs::create_dir_all(dir)
        .and_then(|_| std::fs::File::create(&tmp))
        .and_then(|f| {
            let mut w = std::io::BufWriter::with_capacity(1 << 16, f);
            serde_json::to_writer(&mut w, &stored).map_err(std::io::Error::other)?;
            std::io::Write::flush(&mut w)
        })
        .and_then(|_| std::fs::rename(&tmp, &stored_at));
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    Ok((stored.origin, stored.apps))
}

fn read_gz(file: &Path) -> Result<(String, Vec<Raw>), String> {
    let f = std::fs::File::open(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let gz = flate2::read::MultiGzDecoder::new(std::io::BufReader::new(f));
    parse_catalog(std::io::BufReader::with_capacity(1 << 16, gz)).map_err(|e| format!("{}: {e}", file.display()))
}

/// Was die App-Daten in einer Flatpak-Datei über sie sagen (gepacktes AppStream-XML, höchstens 8 MiB entpackt).
pub(crate) struct AppData {
    pub name: String,
    pub summary: String,
    pub version: String,
    pub license: String,
}

pub(crate) fn appdata(gz: &[u8]) -> Option<AppData> {
    use std::io::Read as _;
    let xml = std::io::BufReader::new(flate2::read::MultiGzDecoder::new(gz).take(8 * 1024 * 1024));
    let raw = parse_catalog(xml).ok()?.1.into_iter().next()?;
    let pick = |german: String, other: String| if german.is_empty() { other } else { german };
    Some(AppData { name: pick(raw.name_de, raw.name), summary: pick(raw.summary_de, raw.summary), version: raw.version, license: raw.license })
}

/// Eine App, die flatpak installiert hat.
struct Flat {
    name: String,
    version: String,
    origin: String,
}

impl Flat {
    /// Aus einer Datei installiert? flatpak legt dafür eine eigene Quelle „…-origin“ an.
    fn is_from_file(&self) -> bool {
        self.origin.ends_with("-origin")
    }
}

/// `flatpak list` mit den Spalten Kennung, Name, Fassung und Quelle.
fn parse_flatpaks(text: &str) -> BTreeMap<String, Flat> {
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').map(str::trim).collect();
            let id = f.first().filter(|l| l.contains('.') && !l.contains(' '))?;
            let at = |i: usize| f.get(i).map(|s| crate::news::tidy(s, 80)).unwrap_or_default();
            Some(((*id).to_string(), Flat { name: at(1), version: at(2), origin: at(3) }))
        })
        .collect()
}

/// Icon einer installierten Flatpak-App: das, das flatpak für das Startmenü ablegt.
fn flatpak_icon(places: &Places, id: &str) -> String {
    let root = places.at("/var/lib/flatpak/exports/share/icons/hicolor");
    [("128x128", "png"), ("scalable", "svg"), ("256x256", "png"), ("64x64", "png"), ("512x512", "png")]
        .iter()
        .map(|(size, ext)| root.join(size).join("apps").join(format!("{id}.{ext}")))
        .find(|f| f.is_file())
        .map(|f| f.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn page_categories(raw: &[String]) -> Vec<String> {
    CATEGORIES.iter().filter(|(_, _, _, list)| raw.iter().any(|c| list.contains(&c.as_str()))).map(|(id, ..)| id.to_string()).collect()
}

/// Das Symbol einer App im Ordner der Quelle: 64×64, sonst 128×128; `.png` oder `.jxl`.
fn find_icon(dir: &Path, icons: &[(u32, String)], fallback_stem: &str) -> String {
    let mut stems: Vec<String> = icons.iter().map(|(_, f)| f.rsplit_once('.').map_or(f.as_str(), |(s, _)| s).to_string()).collect();
    if !fallback_stem.is_empty() {
        stems.push(fallback_stem.to_string());
    }
    stems.dedup();
    for size in ["64x64", "128x128", "48x48"] {
        for stem in &stems {
            for ext in ["png", "jxl"] {
                let file = dir.join(size).join(format!("{stem}.{ext}"));
                if file.is_file() {
                    return file.to_string_lossy().into_owned();
                }
            }
        }
    }
    String::new()
}

/// Icon eines Pakets ohne App-Daten (MikOS-Pakete wie Helium): die Bilddatei, die das installierte
/// Paket unter `hicolor` ablegt – gesucht unter dem Paketnamen, auch ohne die Endung `-bin`/`-git`.
/// Leer, wenn nichts da ist (dann zeigt die Liste den Anfangsbuchstaben).
fn installed_icon(places: &Places, package: &str) -> String {
    let short = package.strip_suffix("-bin").or_else(|| package.strip_suffix("-git")).unwrap_or(package);
    let root = places.at("/usr/share/icons/hicolor");
    for size in ["128x128", "256x256", "64x64", "48x48"] {
        for stem in [package, short] {
            let file = root.join(size).join("apps").join(format!("{stem}.png"));
            if file.is_file() {
                return file.to_string_lossy().into_owned();
            }
        }
    }
    String::new()
}

fn label(kind: &str) -> &'static str {
    match kind {
        "mikos" => "MikOS",
        "chaotic" => "Chaotic-AUR",
        "flathub" => "Flathub",
        _ => "Arch",
    }
}

fn kind_of_repo(repo: &str) -> &'static str {
    match repo {
        "mikos" => "mikos",
        "chaotic-aur" => "chaotic",
        _ => "arch",
    }
}

fn normal_id(id: &str) -> String {
    id.strip_suffix(".desktop").unwrap_or(id).to_lowercase()
}

/// `pacman -Sl`: je Zeile „Quelle Paket Fassung [installiert]“ → Paket → (Quelle, installiert, Fassung).
/// Steht ein Paket in mehreren Quellen, gilt die erste (wie bei pacman).
fn parse_sync_list(text: &str) -> BTreeMap<String, (String, bool, String)> {
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let mut f = line.split_whitespace();
        let (Some(repo), Some(name), Some(version)) = (f.next(), f.next(), f.next()) else { continue };
        map.entry(name.to_string()).or_insert_with(|| (repo.to_string(), f.next().is_some(), version.to_string()));
    }
    map
}

fn pacman_source(package: &str, sync: &BTreeMap<String, (String, bool, String)>, expected_repo: &str) -> Source {
    match sync.get(package) {
        Some((repo, installed, version)) => {
            let kind = kind_of_repo(repo);
            Source {
                kind: kind.into(),
                label: label(kind).into(),
                item: format!("paket:{package}"),
                package: package.into(),
                version: version.clone(),
                available: true,
                installed: *installed,
                note: if kind == "chaotic" { "Inoffizielles Paket – weder Arch Linux noch MikOS prüfen es.".into() } else { String::new() },
                from_file: false,
            }
        }
        None => Source {
            kind: "arch".into(),
            label: "Arch".into(),
            item: format!("paket:{package}"),
            package: package.into(),
            version: String::new(),
            available: false,
            installed: false,
            note: if expected_repo == "multilib" {
                "Braucht die Paketquelle multilib (System › Paketquellen).".into()
            } else {
                "Steht in keiner eingebundenen Paketquelle.".into()
            },
            from_file: false,
        },
    }
}

impl Catalog {
    /// Liest App-Daten und Stand: welche Pakete es gibt, was installiert ist.
    pub fn read(runner: &mut dyn Runner, places: &Places) -> Catalog {
        Self::read_with_cache(runner, places, None)
    }

    /// Wie `read`; `cache` nennt den Ordner, in dem gelesene App-Daten zwischengespeichert werden.
    pub fn read_with_cache(runner: &mut dyn Runner, places: &Places, cache: Option<&Path>) -> Catalog {
        let mut notes = Vec::new();
        let sync = match runner.run("pacman", &["-Sl".to_string()]) {
            Ok(out) if out.code == 0 => parse_sync_list(&out.text),
            Ok(out) => {
                notes.push(format!("Die Paketlisten ließen sich nicht lesen (pacman -Sl, Rückgabe {}).", out.code));
                BTreeMap::new()
            }
            Err(e) => {
                notes.push(e);
                BTreeMap::new()
            }
        };
        let flatpaks = match runner.run("flatpak", &["list".into(), "--app".into(), "--system".into(), "--columns=application,name,version,origin".into()]) {
            Ok(out) if out.code == 0 => parse_flatpaks(&out.text),
            _ => BTreeMap::new(),
        };

        // Arch: alle Sammlungen im Ordner
        let mut arch: Vec<(String, Vec<Raw>, PathBuf)> = Vec::new();
        // welche Quelldateien gelesen wurden – für das Aufräumen der Ablagen
        let mut sources: Vec<PathBuf> = Vec::new();
        let icons_root = places.at("/usr/share/swcatalog/icons");
        for dir in ["/usr/share/swcatalog/xml", "/usr/share/app-info/xmls"] {
            let Ok(entries) = std::fs::read_dir(places.at(dir)) else { continue };
            let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(".xml.gz")).collect();
            files.sort();
            for file in files {
                sources.push(file.clone());
                match read_gz_cached(&file, cache) {
                    Ok((origin, apps)) => {
                        let icons = icons_root.join(&origin);
                        arch.push((origin, apps, icons));
                    }
                    Err(e) => notes.push(e),
                }
            }
            if !arch.is_empty() {
                break;
            }
        }
        let arch_data = arch.iter().any(|(_, apps, _)| !apps.is_empty());
        if !arch_data {
            notes.push("Die App-Daten von Arch Linux fehlen (Paket archlinux-appstream-data) – die Suche kennt nur Flathub und die Empfehlungen.".into());
        }

        // Flathub
        let flat_dir = places.at("/var/lib/flatpak/appstream/flathub/x86_64/active");
        let flat_file = flat_dir.join("appstream.xml.gz");
        let (flathub, flat_apps) = if flat_file.is_file() {
            sources.push(flat_file.clone());
            match read_gz_cached(&flat_file, cache) {
                Ok((_, apps)) => (true, apps),
                Err(e) => {
                    notes.push(e);
                    (false, Vec::new())
                }
            }
        } else {
            (false, Vec::new())
        };
        if let Some(dir) = cache {
            prune_cache(dir, &sources);
        }

        let mut apps: Vec<App> = Vec::new();
        let mut by_id: HashMap<String, usize> = HashMap::new();
        let mut by_package: HashMap<String, usize> = HashMap::new();
        // Apps, deren Kurzbeschreibung die App-Daten auf Deutsch mitbringen
        let mut german: HashSet<String> = HashSet::new();
        for (origin, raws, icon_dir) in arch {
            let expected_repo = origin.rsplit('-').next().unwrap_or("").to_string();
            for raw in raws {
                if raw.pkgname.is_empty() {
                    continue;
                }
                let key = normal_id(&raw.id);
                if by_id.contains_key(&key) || by_package.contains_key(&raw.pkgname) {
                    continue;
                }
                if !raw.summary_de.is_empty() {
                    german.insert(key.clone());
                }
                let app = App {
                    id: key.clone(),
                    name: if raw.name_de.is_empty() { raw.name.clone() } else { raw.name_de.clone() },
                    summary: if raw.summary_de.is_empty() { raw.summary.clone() } else { raw.summary_de.clone() },
                    description: if raw.desc_de.is_empty() { raw.desc.clone() } else { raw.desc_de.clone() },
                    license: raw.license.clone(),
                    developer: raw.developer.clone(),
                    homepage: raw.homepage.clone(),
                    version: raw.version.clone(),
                    icon: find_icon(&icon_dir, &raw.icons, ""),
                    screenshots: raw.screenshots.clone(),
                    categories: page_categories(&raw.categories),
                    keywords: raw.keywords.clone(),
                    sources: vec![pacman_source(&raw.pkgname, &sync, &expected_repo)],
                    recommended: false,
                };
                by_id.insert(key, apps.len());
                by_package.insert(raw.pkgname.clone(), apps.len());
                apps.push(app);
            }
        }
        let flat_icons = flat_dir.join("icons");
        for raw in flat_apps {
            // die Flatpak-Kennung: aus <bundle> „app/KENNUNG/x86_64/stable“, sonst die App-Kennung
            let flat_id = raw.bundle.split('/').nth(1).filter(|s| !s.is_empty()).map(str::to_string).unwrap_or_else(|| raw.id.strip_suffix(".desktop").unwrap_or(&raw.id).to_string());
            // aus einer Datei installiert (seit 0.47): dieselbe App, aber Updates kommen nicht von Flathub
            let present = flatpaks.get(&flat_id);
            let foreign = present.filter(|f| !f.origin.is_empty() && f.origin != "flathub");
            let source = Source {
                kind: "flathub".into(),
                label: "Flathub".into(),
                item: format!("flatpak:{flat_id}"),
                package: flat_id.clone(),
                version: foreign.filter(|f| !f.version.is_empty()).map_or_else(|| raw.version.clone(), |f| f.version.clone()),
                available: true,
                installed: present.is_some(),
                note: foreign.map(|_| "Aus einer Datei oder anderen Quelle installiert – Updates kommen nicht von Flathub.".to_string()).unwrap_or_default(),
                from_file: present.is_some_and(Flat::is_from_file),
            };
            let key = normal_id(&raw.id);
            if let Some(&i) = by_id.get(&key) {
                let app = &mut apps[i];
                if !app.has_kind("flathub") {
                    app.sources.push(source);
                    by_package.insert(flat_id, i);
                }
                if app.screenshots.is_empty() {
                    app.screenshots = raw.screenshots.clone();
                }
                if app.description.is_empty() {
                    app.description = if raw.desc_de.is_empty() { raw.desc.clone() } else { raw.desc_de.clone() };
                }
                continue;
            }
            if !raw.summary_de.is_empty() {
                german.insert(key.clone());
            }
            let app = App {
                id: key.clone(),
                name: if raw.name_de.is_empty() { raw.name.clone() } else { raw.name_de.clone() },
                summary: if raw.summary_de.is_empty() { raw.summary.clone() } else { raw.summary_de.clone() },
                description: if raw.desc_de.is_empty() { raw.desc.clone() } else { raw.desc_de.clone() },
                license: raw.license.clone(),
                developer: raw.developer.clone(),
                homepage: raw.homepage.clone(),
                version: raw.version.clone(),
                icon: find_icon(&flat_icons, &raw.icons, &flat_id),
                screenshots: raw.screenshots.clone(),
                categories: page_categories(&raw.categories),
                keywords: raw.keywords.clone(),
                sources: vec![source],
                recommended: false,
            };
            by_id.insert(key, apps.len());
            by_package.insert(flat_id, apps.len());
            apps.push(app);
        }

        // Empfehlungen: markieren; Pakete ohne App-Daten (MikOS) als eigene Apps aufnehmen
        for line in RECOMMENDED.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let f: Vec<&str> = line.split('|').map(str::trim).collect();
            let (Some(cat), Some(item)) = (f.first(), f.get(1)) else { continue };
            let Some((kind, package)) = item.split_once(':') else { continue };
            let cat_id = CATEGORIES.iter().find(|(_, name, ..)| name == cat).map(|(id, ..)| id.to_string());
            if let Some(&i) = by_package.get(package) {
                let app = &mut apps[i];
                app.recommended = app.sources.iter().any(|s| s.available);
                // Der Name aus der Liste geht vor (Pakete mit mehreren Apps, etwa LibreOffice) – dann auch ihre
                // Beschreibung. Sonst gilt der Kurztext der Liste nur, wenn die App-Daten keinen deutschen haben.
                let named = f.get(2).is_some_and(|s| !s.is_empty());
                if let Some(name) = f.get(2).filter(|s| !s.is_empty()) {
                    app.name = name.to_string();
                }
                if let Some(summary) = f.get(3).filter(|s| !s.is_empty()) {
                    if named || !german.contains(&app.id) {
                        app.summary = summary.to_string();
                    }
                }
                if let Some(c) = &cat_id {
                    if !app.categories.contains(c) {
                        app.categories.insert(0, c.clone());
                    }
                }
                continue;
            }
            if kind != "paket" || !sync.contains_key(package) {
                continue;
            }
            let (Some(name), Some(summary)) = (f.get(2).filter(|s| !s.is_empty()), f.get(3)) else { continue };
            by_package.insert(package.to_string(), apps.len());
            apps.push(App {
                id: format!("paket:{package}"),
                name: name.to_string(),
                summary: summary.to_string(),
                icon: installed_icon(places, package),
                categories: cat_id.into_iter().collect(),
                sources: vec![pacman_source(package, &sync, "")],
                recommended: true,
                ..App::default()
            });
        }

        // Installierte Flatpaks, die Flathub nicht kennt (aus einer Datei oder einer anderen Quelle, seit 0.47): Sie
        // stehen unter „Installiert“ und lassen sich dort entfernen
        for (id, flat) in &flatpaks {
            if by_package.contains_key(id) {
                continue;
            }
            let from_file = flat.is_from_file();
            by_package.insert(id.clone(), apps.len());
            apps.push(App {
                id: format!("flatpak:{id}"),
                name: if flat.name.is_empty() { id.clone() } else { flat.name.clone() },
                summary: format!("Flatpak {id}"),
                icon: flatpak_icon(places, id),
                version: flat.version.clone(),
                sources: vec![Source {
                    kind: "datei".into(),
                    label: if from_file || flat.origin.is_empty() { "Datei".into() } else { flat.origin.clone() },
                    item: format!("flatpak:{id}"),
                    package: id.clone(),
                    version: flat.version.clone(),
                    available: false,
                    installed: true,
                    note: if from_file { "Aus einer Flatpak-Datei installiert.".into() } else { format!("Abgeschottetes Flatpak aus der Quelle „{}“ ({id})", flat.origin) },
                    from_file,
                }],
                ..App::default()
            });
        }

        // Pakete der Quellen ohne App-Daten: nur über den Namen zu finden
        let plain: BTreeMap<String, (String, bool, String)> =
            sync.iter().filter(|(name, (repo, ..))| matches!(repo.as_str(), "mikos" | "chaotic-aur") && !by_package.contains_key(*name)).map(|(n, v)| (n.clone(), v.clone())).collect();
        let keywords = KEYWORDS
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .filter_map(|l| l.split_once('='))
            .map(|(words, packages)| (words.split(',').map(|w| w.trim().to_lowercase()).filter(|w| !w.is_empty()).collect(), packages.split_whitespace().map(str::to_string).collect()))
            .collect();
        let repos = sync.values().map(|(repo, ..)| repo.clone()).collect();
        Catalog { apps, by_package, keywords, plain, arch_data, flathub, repos, notes }
    }

    pub fn len(&self) -> usize {
        self.apps.len()
    }
    pub fn is_empty(&self) -> bool {
        self.apps.is_empty()
    }

    pub fn app(&self, id: &str) -> Option<&App> {
        self.apps.iter().find(|a| a.id == id)
    }

    /// Gibt es diese Flatpak-Kennung bei Flathub?
    pub fn on_flathub(&self, id: &str) -> bool {
        self.by_package.get(id).is_some_and(|&i| self.apps[i].has_kind("flathub"))
    }

    /// Startansicht.
    pub fn home(&self) -> Home {
        let categories = CATEGORIES
            .iter()
            .map(|(id, name, hint, _)| CategoryInfo { id: id.to_string(), name: name.to_string(), hint: hint.to_string(), count: self.apps.iter().filter(|a| a.categories.iter().any(|c| c == id)).count() })
            .collect();
        Home {
            categories,
            recommended: self.recommended(),
            total: self.apps.len(),
            arch_data: self.arch_data,
            flathub: self.flathub,
            chaotic: self.repos.contains("chaotic-aur"),
            multilib: self.repos.contains("multilib"),
            notes: self.notes.clone(),
        }
    }

    /// Die Empfehlungen in der Reihenfolge der Liste.
    pub fn recommended(&self) -> Vec<Brief> {
        let mut seen = HashSet::new();
        RECOMMENDED
            .lines()
            .filter_map(|l| l.split('|').nth(1))
            .filter_map(|item| item.trim().split_once(':'))
            .filter_map(|(_, package)| self.by_package.get(package))
            .filter(|i| seen.insert(**i))
            .map(|&i| &self.apps[i])
            .filter(|a| a.recommended)
            .map(Brief::from)
            .collect()
    }

    /// Installierte Apps, nach Name.
    pub fn installed(&self) -> Vec<Brief> {
        let mut list: Vec<&App> = self.apps.iter().filter(|a| a.installed()).collect();
        list.sort_by_key(|a| a.name.to_lowercase());
        list.into_iter().map(Brief::from).collect()
    }

    /// Flatpaks, die aus einer Datei installiert sind, nach Name.
    pub fn file_flatpaks(&self) -> Vec<Brief> {
        self.installed().into_iter().filter(|a| a.sources.iter().any(|s| s.installed && s.from_file)).collect()
    }

    /// Die Apps zu Paketnamen und Flatpak-Kennungen, in dieser Reihenfolge; was es hier nicht gibt, fehlt.
    pub fn by_packages(&self, packages: &[String]) -> Vec<Brief> {
        let mut seen = HashSet::new();
        packages.iter().filter_map(|p| self.by_package.get(p)).filter(|i| seen.insert(**i)).map(|&i| Brief::from(&self.apps[i])).collect()
    }

    /// Suche. `filter`: `""`/`alle`, `arch`, `mikos`, `flathub`, `chaotic` oder `installiert`;
    /// `category`: Kennung aus [`CATEGORIES`] oder leer. Ohne Suchwort: alle der Kategorie.
    /// Höchstens `limit` Treffer, die besten zuerst.
    pub fn search(&self, query: &str, filter: &str, category: &str, limit: usize) -> Vec<Brief> {
        let q = query.trim().to_lowercase();
        let words: Vec<&str> = q.split_whitespace().collect();
        // Pakete, die ein Stichwort der Liste trifft (die ganze Eingabe oder ein Wort davon)
        let mut by_keyword: HashSet<usize> = HashSet::new();
        if !q.is_empty() {
            for (phrases, packages) in &self.keywords {
                if phrases.iter().any(|p| p == &q || (q.len() >= 4 && p.contains(&q)) || words.iter().any(|w| w.len() >= 4 && p == w)) {
                    by_keyword.extend(packages.iter().filter_map(|p| self.by_package.get(p)));
                }
            }
        }
        let fits = |a: &App| -> bool {
            (category.is_empty() || a.categories.iter().any(|c| c == category))
                && match filter {
                    "" | "alle" => true,
                    "installiert" => a.installed(),
                    kind => a.has_kind(kind),
                }
        };
        let mut hits: Vec<(u32, &App)> = Vec::new();
        for (i, a) in self.apps.iter().enumerate() {
            if !fits(a) {
                continue;
            }
            let score = if q.is_empty() {
                1
            } else {
                let name = a.name.to_lowercase();
                let pkgs: Vec<String> = a.sources.iter().map(|s| s.package.to_lowercase()).collect();
                let summary = a.summary.to_lowercase();
                let all = |hay: &dyn Fn(&str) -> bool| words.iter().all(|w| hay(w));
                if name == q || pkgs.iter().any(|p| p == &q) {
                    100
                } else if name.starts_with(&q) {
                    80
                } else if by_keyword.contains(&i) {
                    70
                } else if all(&|w| name.contains(w)) {
                    60
                } else if all(&|w| pkgs.iter().any(|p| p.contains(w))) {
                    50
                } else if all(&|w| a.keywords.iter().any(|k| k.contains(w))) {
                    40
                } else if all(&|w| name.contains(w) || summary.contains(w) || a.keywords.iter().any(|k| k.contains(w))) {
                    30
                } else {
                    0
                }
            };
            if score > 0 {
                // Empfohlenes und Installiertes bei gleichem Rang nach vorn; Arch vor nur-Flathub
                let bonus = u32::from(a.recommended) * 5 + u32::from(a.installed()) * 2 + u32::from(!a.has_kind("flathub") || a.sources.len() > 1);
                hits.push((score + bonus, a));
            }
        }
        hits.sort_by(|x, y| y.0.cmp(&x.0).then_with(|| x.1.name.to_lowercase().cmp(&y.1.name.to_lowercase())));
        let mut out: Vec<Brief> = hits.into_iter().take(limit).map(|(_, a)| Brief::from(a)).collect();
        // Pakete ohne App-Daten (MikOS, Chaotic-AUR): über den Namen
        if q.len() >= 3 && category.is_empty() && out.len() < limit {
            for (name, (repo, installed, _)) in &self.plain {
                let kind = kind_of_repo(repo);
                let wanted = match filter {
                    "" | "alle" => true,
                    "installiert" => *installed,
                    f => f == kind,
                };
                if wanted && words.iter().all(|w| name.contains(w)) {
                    out.push(Brief {
                        id: format!("paket:{name}"),
                        name: name.clone(),
                        summary: format!("Paket aus {} – ohne App-Daten, nur der Paketname ist bekannt.", label(kind)),
                        icon: String::new(),
                        category: String::new(),
                        sources: vec![pacman_source(name, &self.plain, "")],
                        installed: *installed,
                        recommended: false,
                    });
                    if out.len() >= limit {
                        break;
                    }
                }
            }
        }
        out
    }

    /// Der Stand als Text (`mikos-cockpit --software [SUCHE]`): Zahlen, Empfehlungen oder Treffer.
    pub fn text(&self, query: &str) -> String {
        let home = self.home();
        let yes = |b: bool| if b { "ja" } else { "nein" };
        let mut out = vec![
            format!("Apps:            {} ({} installiert)", home.total, self.installed().len()),
            format!("App-Daten:       Arch Linux: {}, Flathub: {}", yes(home.arch_data), yes(home.flathub)),
            format!("Kategorien:      {}", home.categories.iter().map(|c| format!("{} {}", c.name, c.count)).collect::<Vec<_>>().join(", ")),
        ];
        out.extend(home.notes.iter().map(|n| format!("Hinweis:         {n}")));
        let line = |b: &Brief| {
            let sources = b.sources.iter().map(|s| format!("{}{}", s.label, if s.installed { " (installiert)" } else if s.available { "" } else { " (nicht verfügbar)" })).collect::<Vec<_>>().join(", ");
            format!("  {} – {} [{}]", b.name, b.summary, sources)
        };
        if query.trim().is_empty() {
            out.push(format!("Empfohlen:       {}", home.recommended.len()));
            out.extend(home.recommended.iter().map(line));
        } else {
            let hits = self.search(query, "", "", 20);
            out.push(format!("Suche „{}“: {} Treffer", query.trim(), hits.len()));
            out.extend(hits.iter().map(line));
        }
        out.join("\n")
    }

    /// Die Quelle zu `paket:NAME` / `flatpak:KENNUNG` samt dem Namen der App.
    fn resolve(&self, item: &str) -> Option<(String, Source)> {
        let (_, package) = item.split_once(':')?;
        if let Some(&i) = self.by_package.get(package) {
            let app = &self.apps[i];
            return app.sources.iter().find(|s| s.item == item).map(|s| (app.name.clone(), s.clone()));
        }
        item.starts_with("paket:").then(|| self.plain.get(package)).flatten().map(|_| (package.to_string(), pacman_source(package, &self.plain, "")))
    }

    /// Was das Installieren der vorgemerkten Apps tun würde.
    pub fn plan_install(&self, items: &[String]) -> Result<Plan, String> {
        if items.is_empty() {
            return Err("Es ist nichts vorgemerkt.".into());
        }
        let (mut pkgs, mut flats, mut names, mut warn) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for item in items {
            let (name, source) = self.resolve(item).ok_or_else(|| format!("Unbekannt: {item}"))?;
            if !source.available {
                return Err(format!("{name} lässt sich nicht installieren: {}", source.note));
            }
            if source.installed {
                return Err(format!("{name} ist schon installiert."));
            }
            if source.kind == "chaotic" {
                warn.push(name.clone());
            }
            if source.kind == "flathub" { &mut flats } else { &mut pkgs }.push((name.clone(), source.package.clone()));
            names.push(name);
        }
        let mut lines = Vec::new();
        if !pkgs.is_empty() {
            lines.push("Snapshot anlegen".to_string());
            lines.push(format!("aus den Paketquellen installieren: {} – samt allem, was sie brauchen", pkgs.iter().map(|(_, p)| p.as_str()).collect::<Vec<_>>().join(", ")));
        }
        if !flats.is_empty() {
            lines.push(format!("von Flathub installieren (für alle Benutzer): {}", flats.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>().join(", ")));
        }
        let mut note = "Eine Passwortabfrage für alles zusammen.".to_string();
        if !warn.is_empty() {
            note.push_str(&format!(" Inoffiziell (Chaotic-AUR, von niemandem geprüft): {}.", warn.join(", ")));
        }
        let count = names.len();
        Ok(Plan {
            title: if count == 1 { format!("{} installieren?", names[0]) } else { format!("{count} Apps installieren?") },
            lines,
            note,
            confirm: if count == 1 { "Installieren".into() } else { format!("{count} installieren") },
            done: if count == 1 { format!("{} ist installiert.", names[0]) } else { format!("{count} Apps sind installiert: {}.", names.join(", ")) },
            args: std::iter::once("software-installieren".to_string()).chain(items.iter().cloned()).collect(),
        })
    }

    /// Was das Entfernen einer App tun würde.
    pub fn plan_remove(&self, item: &str) -> Result<Plan, String> {
        let (name, source) = self.resolve(item).ok_or_else(|| format!("Unbekannt: {item}"))?;
        if !source.installed {
            return Err(format!("{name} ist nicht installiert."));
        }
        let flat = item.starts_with("flatpak:");
        Ok(Plan {
            title: format!("{name} entfernen?"),
            lines: if flat {
                vec![format!("Flatpak {} entfernen (für alle Benutzer)", source.package)]
            } else {
                vec!["Snapshot anlegen".into(), format!("Paket {} entfernen – samt dem, was nur dieses Paket gebraucht hat", source.package)]
            },
            note: if flat {
                "Die eigenen Daten der App (im persönlichen Ordner unter .var/app) bleiben.".into()
            } else {
                "Eigene Einstellungen und Dateien im persönlichen Ordner bleiben. Pakete, die zum System gehören, lehnt das Werkzeug ab.".into()
            },
            confirm: "Entfernen".into(),
            done: format!("{name} ist entfernt."),
            args: vec!["software-entfernen".into(), item.to_string()],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Output;
    use std::io::Write;

    const ARCH: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<components version="1.0" origin="archlinux-arch-extra" time="x">
<component type="desktop-application">
  <id>org.kde.kdenlive.desktop</id>
  <pkgname>kdenlive</pkgname>
  <name>Kdenlive</name>
  <name xml:lang="fr">Kdenlive FR</name>
  <summary>Video editor</summary>
  <summary xml:lang="de">Video-Editor</summary>
  <summary xml:lang="fr">Éditeur vidéo</summary>
  <project_license>GPL-3.0-only</project_license>
  <developer id="org.kde"><name>KDE</name><name xml:lang="fr">KDE FR</name></developer>
  <description xml:lang="fr"><p>Français</p></description>
  <description>
    <p>Kdenlive is a video
      editing <em>application</em>.</p>
    <ul><li>Nested Sequences</li></ul>
  </description>
  <description xml:lang="de">
    <p>Kdenlive ist ein Videobearbeitungsprogramm &amp; mehr.</p>
    <p>Funktionen:</p>
    <ul><li>Verschachtelte Sequenzen</li><li>Proxy-Bearbeitung</li></ul>
  </description>
  <categories><category>Qt</category><category>AudioVideo</category></categories>
  <keywords><keyword>cut</keyword><keyword xml:lang="de">Schnitt</keyword><keyword xml:lang="fr">couper</keyword></keywords>
  <icon type="stock">kdenlive</icon>
  <icon type="cached" width="48" height="48">kdenlive_kdenlive.png</icon>
  <icon type="cached" width="64" height="64">kdenlive_kdenlive.png</icon>
  <url type="homepage">https://kdenlive.org/</url>
  <url type="bugtracker">https://bugs.kde.org/</url>
  <screenshots>
    <screenshot type="default"><caption>Main</caption>
      <image type="source" width="1920" height="1080">https://cdn.kde.org/screenshots/kdenlive/a.png</image>
      <image type="thumbnail" width="224" height="126">https://cdn.kde.org/thumb.png</image>
    </screenshot>
  </screenshots>
  <releases><release type="stable" version="26.08.2" timestamp="1"><description><p>News</p></description></release><release version="26.08.1"/></releases>
  <provides><binary>kdenlive</binary></provides>
</component>
<component type="addon"><id>addon.x</id><name>Addon</name><pkgname>addon</pkgname></component>
<component type="desktop-application">
  <id>gimp.desktop</id><pkgname>gimp</pkgname><name>GIMP</name><summary>Image Editor</summary>
  <categories><category>Graphics</category></categories>
</component>
</components>"#;

    const MULTILIB: &str = r#"<components version="1.0" origin="archlinux-arch-multilib">
<component type="desktop-application"><id>com.valvesoftware.Steam.desktop</id><pkgname>steam</pkgname><name>Steam</name><summary>Launcher</summary><categories><category>Game</category></categories></component>
</components>"#;

    const FLAT: &str = r#"<components version="0.8" origin="flatpak">
  <component type="desktop-application">
    <id>org.kde.kdenlive</id><name>Kdenlive</name><summary>Video editor</summary>
    <releases><release version="26.12.0" timestamp="2"/><release version="26.08.3"/></releases>
    <bundle type="flatpak" runtime="org.kde.Platform/x86_64/6.9">app/org.kde.kdenlive/x86_64/stable</bundle>
    <icon type="cached" height="64" width="64">org.kde.kdenlive.png</icon>
  </component>
  <component type="desktop-application">
    <id>com.usebottles.bottles</id><name>Bottles</name><summary>Run Windows software</summary>
    <bundle type="flatpak">app/com.usebottles.bottles/x86_64/stable</bundle>
    <categories><category>Utility</category><category>Game</category></categories>
    <icon type="cached" height="64" width="64">com.usebottles.bottles.png</icon>
  </component>
  <component type="runtime"><id>org.kde.Platform</id><name>KDE</name></component>
</components>"#;

    fn gz(file: &Path, text: &str) {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let mut enc = flate2::write::GzEncoder::new(std::fs::File::create(file).unwrap(), flate2::Compression::fast());
        enc.write_all(text.as_bytes()).unwrap();
        enc.finish().unwrap();
    }

    struct Fake {
        sync: String,
        flatpaks: String,
    }
    impl Runner for Fake {
        fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
            match (program, args.first().map(String::as_str)) {
                ("pacman", Some("-Sl")) => Ok(Output { code: 0, text: self.sync.clone() }),
                ("flatpak", Some("list")) => Ok(Output { code: 0, text: self.flatpaks.clone() }),
                _ => Err(format!("„{program}“ ist nicht installiert")),
            }
        }
    }

    fn sample(name: &str, with_multilib: bool) -> (PathBuf, Catalog) {
        let root = std::env::temp_dir().join(format!("ds-software-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        gz(&root.join("usr/share/swcatalog/xml/extra.xml.gz"), ARCH);
        gz(&root.join("usr/share/swcatalog/xml/multilib.xml.gz"), MULTILIB);
        gz(&root.join("var/lib/flatpak/appstream/flathub/x86_64/active/appstream.xml.gz"), FLAT);
        let icons = root.join("usr/share/swcatalog/icons/archlinux-arch-extra/64x64");
        std::fs::create_dir_all(&icons).unwrap();
        std::fs::write(icons.join("kdenlive_kdenlive.jxl"), b"x").unwrap();
        let ficons = root.join("var/lib/flatpak/appstream/flathub/x86_64/active/icons/64x64");
        std::fs::create_dir_all(&ficons).unwrap();
        std::fs::write(ficons.join("com.usebottles.bottles.png"), b"x").unwrap();
        let mut sync = "extra kdenlive 26.08.2-1\nextra gimp 3.0-1 [installed]\nmikos helium-browser-bin 9.0-1 [installiert]\nmikos mikos-settings 1-1 [installed]\nchaotic-aur davinci-resolve 20-1\n".to_string();
        if with_multilib {
            sync.push_str("multilib steam 1.0-1\n");
        }
        let mut fake = Fake { sync, flatpaks: "com.usebottles.bottles\n".into() };
        let catalog = Catalog::read(&mut fake, &Places::under(&root));
        (root, catalog)
    }

    #[test]
    fn flatpaks_aus_dateien() {
        let (root, _) = sample("ausdatei", false);
        let icon = root.join("var/lib/flatpak/exports/share/icons/hicolor/128x128/apps");
        std::fs::create_dir_all(&icon).unwrap();
        std::fs::write(icon.join("org.mikos.Probe.png"), b"x").unwrap();
        let mut fake = Fake {
            sync: String::new(),
            flatpaks: "org.mikos.Probe\tProbe-App\t1.0\tprobe-origin\norg.fremd.App\t\t\tfremd\norg.kde.kdenlive\tKdenlive\t25.0\tkdenlive-origin\n".into(),
        };
        let c = Catalog::read(&mut fake, &Places::under(&root));
        let own = c.app("flatpak:org.mikos.Probe").unwrap();
        assert_eq!((own.name.as_str(), own.sources[0].label.as_str(), own.sources[0].installed, own.sources[0].available), ("Probe-App", "Datei", true, false));
        assert!(own.icon.ends_with("org.mikos.Probe.png"));
        let other = c.app("flatpak:org.fremd.App").unwrap();
        assert_eq!((other.name.as_str(), other.sources[0].label.as_str()), ("org.fremd.App", "fremd"));
        // bei Flathub bekannt, aber aus einer Datei: Fassung der Installation, und es steht dabei
        let known = c.app("org.kde.kdenlive").unwrap().sources.iter().find(|s| s.kind == "flathub").unwrap().clone();
        assert!(known.installed && known.version == "25.0" && known.note.contains("nicht von Flathub"));
        assert!(c.on_flathub("org.kde.kdenlive") && !c.on_flathub("org.mikos.Probe"));
        assert_eq!(c.installed().len(), 3);
        // Software › Aus Datei: nur, was aus einer Datei kam – nicht das aus der fremden Quelle
        assert_eq!(c.file_flatpaks().iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["Kdenlive", "Probe-App"]);
        let plan = c.plan_remove("flatpak:org.mikos.Probe").unwrap();
        assert_eq!((plan.args, plan.lines), (vec!["software-entfernen".to_string(), "flatpak:org.mikos.Probe".into()], vec!["Flatpak org.mikos.Probe entfernen (für alle Benutzer)".to_string()]));
        assert!(c.plan_install(&["flatpak:org.mikos.Probe".into()]).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn zwischenspeicher_gilt_bis_sich_die_datei_aendert() {
        let dir = std::env::temp_dir().join(format!("mikos-cockpit-swcache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (file, cache) = (dir.join("extra.xml.gz"), dir.join("cache"));
        let xml = |name: &str| format!("<components origin=\"archlinux-arch-extra\"><component type=\"desktop-application\"><id>a.b.C</id><pkgname>c</pkgname><name>{name}</name></component></components>");
        gz(&file, &xml("Eins"));
        let first = read_gz_cached(&file, Some(&cache)).unwrap();
        assert_eq!((first.0.as_str(), first.1[0].name.as_str()), ("archlinux-arch-extra", "Eins"));
        let stored: Vec<_> = std::fs::read_dir(&cache).unwrap().flatten().map(|e| e.path()).collect();
        assert_eq!(stored.len(), 1, "{stored:?}");
        // zweites Lesen kommt aus dem Zwischenspeicher: Die Ablage wird verändert, der Stempel der Quelle nicht
        let text = std::fs::read_to_string(&stored[0]).unwrap().replace("Eins", "Zwischen");
        std::fs::write(&stored[0], text).unwrap();
        assert_eq!(read_gz_cached(&file, Some(&cache)).unwrap().1[0].name, "Zwischen");
        // geänderte Quelle (andere Größe): frisch gelesen, Ablage erneuert
        gz(&file, &xml("Zweitens"));
        assert_eq!(read_gz_cached(&file, Some(&cache)).unwrap().1[0].name, "Zweitens");
        assert!(std::fs::read_to_string(&stored[0]).unwrap().contains("Zweitens"));
        // kaputte Ablage und nicht beschreibbarer Ort: es wird einfach gelesen
        std::fs::write(&stored[0], "{kaputt").unwrap();
        assert_eq!(read_gz_cached(&file, Some(&cache)).unwrap().1[0].name, "Zweitens");
        assert_eq!(read_gz_cached(&file, Some(Path::new("/proc/nichts/da"))).unwrap().1[0].name, "Zweitens");
        assert_eq!(read_gz_cached(&file, None).unwrap().1[0].name, "Zweitens");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// CODE-004: Zwei Quelldateien, deren Pfade sich nur in Zeichen unterscheiden, die im Namen der Ablage
    /// nicht vorkommen dürfen („/“ und „_“), bekamen bis 0.35.1 dieselbe Ablage und verdrängten einander.
    #[test]
    fn jede_quelldatei_hat_ihre_eigene_ablage() {
        let dir = std::env::temp_dir().join(format!("mikos-cockpit-swcache-namen-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("a")).unwrap();
        let (one, two, cache) = (dir.join("a_b.xml.gz"), dir.join("a/b.xml.gz"), dir.join("cache"));
        let xml = |name: &str| format!("<components origin=\"archlinux-arch-extra\"><component type=\"desktop-application\"><id>a.b.C</id><pkgname>c</pkgname><name>{name}</name></component></components>");
        gz(&one, &xml("Eins"));
        gz(&two, &xml("Zwei"));
        assert_ne!(cache_name(&one), cache_name(&two));
        assert_eq!(cache_name(&one), cache_name(&one), "derselbe Pfad, derselbe Name – auch beim nächsten Start");
        assert!(cache_name(&one).bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_')), "{}", cache_name(&one));
        assert_eq!(cache_name(Path::new("/usr/share/swcatalog/xml/extra.xml.gz")), "extra.xml.gz-b38081d94971616d.json", "der Name hängt nur am Pfad (FNV-1a)");
        assert_eq!(read_gz_cached(&one, Some(&cache)).unwrap().1[0].name, "Eins");
        assert_eq!(read_gz_cached(&two, Some(&cache)).unwrap().1[0].name, "Zwei");
        assert_eq!(std::fs::read_dir(&cache).unwrap().count(), 2, "je Quelldatei eine Ablage");
        // beide kommen danach aus ihrer Ablage: Die erste wird verändert, die zweite nicht
        let stored = cache.join(cache_name(&one));
        std::fs::write(&stored, std::fs::read_to_string(&stored).unwrap().replace("Eins", "Zwischen")).unwrap();
        assert_eq!(read_gz_cached(&one, Some(&cache)).unwrap().1[0].name, "Zwischen");
        assert_eq!(read_gz_cached(&two, Some(&cache)).unwrap().1[0].name, "Zwei");
        // Aufräumen: was zu keiner der gelesenen Dateien gehört (frühere Namen, verschwundene Quellen), geht weg
        std::fs::write(cache.join("_usr_share_swcatalog_xml_extra.xml.gz.json"), "{}").unwrap();
        std::fs::write(cache.join("fremd.txt"), "bleibt").unwrap();
        prune_cache(&cache, std::slice::from_ref(&one));
        let mut left: Vec<String> = std::fs::read_dir(&cache).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        left.sort();
        assert_eq!(left, vec![cache_name(&one), "fremd.txt".to_string()], "nur Ablagen (.json) werden aufgeräumt");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "Messung: cargo test --release -- --ignored messung_zwischenspeicher --nocapture"]
    fn messung_zwischenspeicher() {
        let dir = std::env::temp_dir().join(format!("mikos-cockpit-swmess-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut xml = String::from("<components origin=\"flatpak\">");
        for i in 0..4000 {
            xml.push_str(&format!("<component type=\"desktop-application\"><id>org.beispiel.App{i}</id><name>App {i}</name><name xml:lang=\"de\">App {i}</name><summary>Eine Beispiel-App</summary><summary xml:lang=\"fr\">Une application</summary><description><p>Ein längerer Text, der beschreibt, was die App kann &amp; was nicht.</p>"));
            for lang in ["de", "fr", "es", "it", "pl", "ru", "ja", "zh", "pt", "nl", "sv", "tr"] {
                xml.push_str(&format!("<p xml:lang=\"{lang}\">Ein längerer Text, der beschreibt, was die App kann &amp; was nicht – in einer anderen Sprache.</p>"));
            }
            xml.push_str("</description><categories><category>Utility</category></categories><icon type=\"cached\" height=\"64\">a.png</icon><releases><release version=\"1.2\"><description><p>Neu</p></description></release></releases></component>");
        }
        xml.push_str("</components>");
        let (file, cache) = (dir.join("appstream.xml.gz"), dir.join("cache"));
        gz(&file, &xml);
        let t = std::time::Instant::now();
        let a = read_gz(&file).unwrap();
        let frisch = t.elapsed();
        read_gz_cached(&file, Some(&cache)).unwrap();
        let t = std::time::Instant::now();
        let b = read_gz_cached(&file, Some(&cache)).unwrap();
        println!("{} MB XML, {} Apps: frisch {:?}, aus dem Zwischenspeicher {:?}", xml.len() >> 20, a.1.len(), frisch, t.elapsed());
        assert_eq!(a, b);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn text_mit_verweisen_bleibt_ein_stueck() {
        // quick-xml liefert „&amp;“ und „&#252;“ als eigene Ereignisse; der Name darf dabei nicht zerfallen
        let xml = r#"<components origin="x"><component type="desktop-application"><id>a.b</id>
            <name>Fast &amp; Safe</name><summary xml:lang="de">  Schnell &amp;
            sicher f&#252;r <![CDATA[<alle>]]> </summary><summary>Quick &lt;3</summary></component></components>"#;
        let (_, apps) = parse_catalog(xml.as_bytes()).unwrap();
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].name, "Fast & Safe");
        assert_eq!(apps[0].summary_de, "Schnell & sicher für <alle>");
        assert_eq!(apps[0].summary, "Quick <3");
    }

    #[test]
    fn liest_app_daten_deutsch_und_ueberspringt_den_rest() {
        let (origin, apps) = parse_catalog(ARCH.as_bytes()).unwrap();
        assert_eq!(origin, "archlinux-arch-extra");
        assert_eq!(apps.len(), 2, "Addons zählen nicht");
        let k = &apps[0];
        assert_eq!((k.id.as_str(), k.pkgname.as_str(), k.name.as_str(), k.name_de.as_str()), ("org.kde.kdenlive.desktop", "kdenlive", "Kdenlive", ""));
        assert_eq!((k.summary.as_str(), k.summary_de.as_str()), ("Video editor", "Video-Editor"));
        assert_eq!(k.desc, "Kdenlive is a video editing application .\n• Nested Sequences");
        assert_eq!(k.desc_de, "Kdenlive ist ein Videobearbeitungsprogramm & mehr.\nFunktionen:\n• Verschachtelte Sequenzen\n• Proxy-Bearbeitung");
        assert_eq!((k.license.as_str(), k.developer.as_str(), k.homepage.as_str(), k.version.as_str()), ("GPL-3.0-only", "KDE", "https://kdenlive.org/", "26.08.2"));
        assert_eq!(k.categories, ["Qt", "AudioVideo"]);
        assert_eq!(k.keywords, ["cut", "schnitt"]);
        assert_eq!(k.icons, [(48, "kdenlive_kdenlive.png".to_string()), (64, "kdenlive_kdenlive.png".to_string())]);
        assert_eq!(k.screenshots, ["https://cdn.kde.org/screenshots/kdenlive/a.png"]);
        assert_eq!(apps[1].pkgname, "gimp");
    }

    #[test]
    fn katalog_fuehrt_quellen_zusammen() {
        let (root, c) = sample("zusammen", false);
        let k = c.app("org.kde.kdenlive").expect("Kdenlive");
        assert_eq!((k.name.as_str(), k.summary.as_str()), ("Kdenlive", "Video-Editor"));
        assert_eq!(k.sources.iter().map(|s| (s.kind.as_str(), s.item.as_str(), s.available, s.installed)).collect::<Vec<_>>(), [("arch", "paket:kdenlive", true, false), ("flathub", "flatpak:org.kde.kdenlive", true, false)]);
        // Fassung je Quelle: die der Paketquelle bzw. die jüngste laut App-Daten von Flathub
        assert_eq!(k.sources.iter().map(|s| s.version.as_str()).collect::<Vec<_>>(), ["26.08.2-1", "26.12.0"]);
        assert!(k.icon.ends_with("archlinux-arch-extra/64x64/kdenlive_kdenlive.jxl"), "{}", k.icon);
        assert_eq!(k.categories, ["video"]);
        assert!(k.recommended);
        // nur bei Flathub; installiert; Symbol über die Kennung
        let b = c.app("com.usebottles.bottles").unwrap();
        assert!(b.installed() && b.icon.ends_with("icons/64x64/com.usebottles.bottles.png"));
        assert_eq!(b.categories, ["spiele", "system"]);
        // multilib nicht eingebunden: bekannt, aber nicht verfügbar
        let s = c.app("com.valvesoftware.steam").unwrap();
        assert!(!s.sources[0].available && s.sources[0].note.contains("multilib") && !s.recommended && s.sources[0].version.is_empty());
        // Paket von MikOS ohne App-Daten: aus der Empfehlungsliste, installiert (auch mit deutscher Markierung)
        let o = c.app("paket:helium-browser-bin").unwrap();
        assert_eq!((o.name.as_str(), o.sources[0].kind.as_str(), o.installed(), o.recommended, o.sources[0].version.as_str()), ("Helium", "mikos", true, true, "9.0-1"));
        let home = c.home();
        assert!(home.arch_data && home.flathub && home.chaotic && !home.multilib && home.notes.is_empty(), "{home:?}");
        assert_eq!(home.categories.iter().find(|c| c.id == "video").unwrap().count, 1);
        assert_eq!(home.recommended.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(), ["Helium", "GIMP", "Kdenlive", "Bottles"]);
        assert_eq!(c.installed().iter().map(|b| b.name.as_str()).collect::<Vec<_>>(), ["Bottles", "GIMP", "Helium"]);
        let _ = std::fs::remove_dir_all(&root);

        let (root, c) = sample("multilib", true);
        assert!(c.app("com.valvesoftware.steam").unwrap().sources[0].available && c.home().multilib);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn suche_nach_name_stichwort_und_paket() {
        let (root, c) = sample("suche", false);
        let names = |q: &str, f: &str, cat: &str| c.search(q, f, cat, 20).into_iter().map(|b| b.name).collect::<Vec<_>>();
        assert_eq!(names("kden", "", ""), ["Kdenlive"]);
        assert_eq!(c.search("kden", "", "", 5)[0].category, "Video und Ton");
        assert_eq!(names("Videoschnitt", "", ""), ["Kdenlive"], "Stichwort der Liste");
        assert_eq!(names("video-editor", "", ""), ["Kdenlive"], "deutsche Kurzbeschreibung");
        assert_eq!(names("schnitt", "", ""), ["Kdenlive"], "Stichwort der App");
        assert_eq!(names("bildbearbeitung", "", ""), ["GIMP"]);
        // Helium hat keine App-Daten: das Icon kommt aus dem installierten Paket (hier noch keines da)
        assert_eq!(c.app("paket:helium-browser-bin").unwrap().icon, "");
        let png = root.join("usr/share/icons/hicolor/128x128/apps/helium-browser.png");
        gz(&png, "");
        assert_eq!(installed_icon(&Places::under(&root), "helium-browser-bin"), png.to_string_lossy());
        // Empfehlung ohne deutsche Kurzbeschreibung in den App-Daten („Launcher“): der Kurztext der Liste
        assert!(c.app("com.valvesoftware.steam").unwrap().summary.starts_with("Spieleplattform von Valve"));
        assert_eq!(c.app("org.kde.kdenlive").unwrap().summary, "Video-Editor", "deutsche App-Daten gehen vor");
        assert_eq!(names("", "", "spiele"), ["Bottles", "Steam"]);
        assert_eq!(names("", "installiert", ""), ["GIMP", "Helium", "Bottles"]);
        assert_eq!(names("kdenlive", "flathub", ""), ["Kdenlive"]);
        assert_eq!(names("gimp", "flathub", ""), Vec::<String>::new());
        // Paket ohne App-Daten: nur über den Namen, mit Herkunft; Systempakete von MikOS ebenso
        let d = c.search("davinci", "", "", 20);
        assert_eq!((d.len(), d[0].name.as_str(), d[0].sources[0].kind.as_str(), d[0].sources[0].item.as_str()), (1, "davinci-resolve", "chaotic", "paket:davinci-resolve"));
        assert!(d[0].sources[0].note.starts_with("Inoffizielles Paket"));
        assert_eq!(names("xyzxyz", "", ""), Vec::<String>::new());
        let text = c.text("");
        assert!(text.starts_with("Apps:            5 (3 installiert)\nApp-Daten:       Arch Linux: ja, Flathub: ja\n"), "{text}");
        assert!(text.contains("\nEmpfohlen:       4\n  Helium – Schlanker Browser auf Chromium-Basis, ohne Ballast [MikOS (installiert)]\n"), "{text}");
        assert!(c.text("kdenlive").ends_with("Suche „kdenlive“: 1 Treffer\n  Kdenlive – Video-Editor [Arch, Flathub]"), "{}", c.text("kdenlive"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn plaene() {
        let (root, c) = sample("plaene", false);
        let p = c.plan_install(&["paket:kdenlive".into(), "flatpak:org.kde.kdenlive".into(), "paket:davinci-resolve".into()]).unwrap();
        assert_eq!(p.title, "3 Apps installieren?");
        assert_eq!(p.lines, ["Snapshot anlegen", "aus den Paketquellen installieren: kdenlive, davinci-resolve – samt allem, was sie brauchen", "von Flathub installieren (für alle Benutzer): Kdenlive"]);
        assert!(p.note.contains("Inoffiziell (Chaotic-AUR, von niemandem geprüft): davinci-resolve."));
        assert_eq!(p.args, ["software-installieren", "paket:kdenlive", "flatpak:org.kde.kdenlive", "paket:davinci-resolve"]);
        let one = c.plan_install(&["flatpak:org.kde.kdenlive".into()]).unwrap();
        assert_eq!((one.title.as_str(), one.confirm.as_str(), one.lines.len()), ("Kdenlive installieren?", "Installieren", 1));
        assert_eq!(c.plan_install(&[]).unwrap_err(), "Es ist nichts vorgemerkt.");
        assert_eq!(c.plan_install(&["paket:gimp".into()]).unwrap_err(), "GIMP ist schon installiert.");
        assert!(c.plan_install(&["paket:steam".into()]).unwrap_err().contains("multilib"));
        assert_eq!(c.plan_install(&["paket:gibtsnicht".into()]).unwrap_err(), "Unbekannt: paket:gibtsnicht");
        assert_eq!(c.plan_install(&["unsinn".into()]).unwrap_err(), "Unbekannt: unsinn");
        let r = c.plan_remove("paket:gimp").unwrap();
        assert_eq!((r.title.as_str(), r.args.clone()), ("GIMP entfernen?", vec!["software-entfernen".to_string(), "paket:gimp".to_string()]));
        assert_eq!(c.plan_remove("flatpak:com.usebottles.bottles").unwrap().lines, ["Flatpak com.usebottles.bottles entfernen (für alle Benutzer)"]);
        assert_eq!(c.plan_remove("paket:kdenlive").unwrap_err(), "Kdenlive ist nicht installiert.");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn listen_sind_wohlgeformt() {
        for line in RECOMMENDED.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let f: Vec<&str> = line.split('|').map(str::trim).collect();
            assert!(CATEGORIES.iter().any(|(_, name, ..)| *name == f[0]), "Kategorie unbekannt: {line}");
            let (kind, package) = f[1].split_once(':').unwrap_or_else(|| panic!("ohne Art: {line}"));
            assert!(matches!(kind, "paket" | "flatpak") && !package.is_empty() && !package.contains(' '), "{line}");
            assert!(f.len() == 4 && !f[3].is_empty(), "vier Felder, mit deutschem Kurztext: {line}");
        }
        for line in KEYWORDS.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let (words, packages) = line.split_once('=').unwrap_or_else(|| panic!("ohne =: {line}"));
            assert!(!words.trim().is_empty() && !packages.trim().is_empty(), "{line}");
            assert_eq!(words, words.to_lowercase(), "Stichwörter klein schreiben: {line}");
        }
    }
}
