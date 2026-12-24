//! MikOS-Umzug (seit 0.50): Apps, Aussehen und Drucker eines Rechners in eine Datei sichern und auf einem anderen – oder
//! nach einer Neuinstallation – zurückholen.
//!
//! Bewusst nicht in der Datei (Mike, 24.12.2026): Passwörter, WLAN-Zugänge, Einstellungen und Daten von Apps, Dokumente.
//! Dokumente sichert Kup.
//!
//! Aufbau des Archivs (`.tar.gz`):
//!
//! ```text
//! umzug.json            Rechner, Zeitpunkt, Apps, weitere Pakete, Drucker, was von Hand bleibt
//! aktuell/              der Desktop als Profil (wie `profile.rs`)
//! profile/<Name>/       eigene Profile
//! layouts/<Name>/       eigene Layouts
//! themes/<Name>.json    eigene Themes
//! bilder/<Nummer>/…     eigene Hintergrundbilder (eine Datei oder ein Wallpaper-Paket je Ordner)
//! share/…               selbst eingerichtete Bestandteile von Themes (wie `bundle.rs`)
//! ```
//!
//! In den Dateien darunter stehen statt des Benutzerordners und der eigenen Bilder Platzhalter ([`HOME`], [`image_mark`]):
//! Auf dem neuen Rechner heißt der Benutzer vielleicht anders. Ebenso bekommt die Arbeitsfläche dort die Aktivität, die es
//! dort gibt – sonst bliebe der Desktop leer.
//!
//! Beim Lesen wird das Archiv geprüft wie ein fremdes Theme: nur die Orte oben, keine Verknüpfungen nach außen.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ini::IniDoc;
use crate::run::Runner;
use crate::software::Catalog;
use crate::system::{Places, Plan};
use crate::{appimage, bundle, layout, own_layout, printers, profile, store, theme, wallpaper, Defaults, Env};

/// Fassung der Datei
pub const FORMAT: u32 = 1;
const META: &str = "umzug.json";
const CURRENT: &str = "aktuell";
/// steht für den Benutzerordner
const HOME: &str = "@UMZUG-HOME@";
/// Größer darf ein einzelnes Hintergrundbild nicht sein.
const MAX_IMAGE: u64 = 100_000_000;
const EXTRA: bundle::Extra = bundle::Extra { names: &[META, CURRENT, "profile", "layouts", "themes", "bilder"], what: "einer Umzugsdatei" };

/// steht für ein eigenes Bild
fn image_mark(number: usize) -> String {
    format!("@UMZUG-BILD-{number}@")
}

/// Eine App, die sich wieder installieren lässt.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedApp {
    /// `paket:NAME` oder `flatpak:KENNUNG`
    pub item: String,
    pub name: String,
}

/// Ein eingerichteter Drucker.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedPrinter {
    /// Name der Warteschlange
    pub name: String,
    pub model: String,
    /// Kennung des Druckers im Netz (leer: Er braucht einen Treiber oder hängt am Kabel)
    #[serde(default)]
    pub uuid: String,
    #[serde(default)]
    pub default: bool,
}

/// Was nicht von selbst umzieht.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByHand {
    pub name: String,
    pub detail: String,
}

/// Der Inhalt von `umzug.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveFile {
    pub format: u32,
    /// Sekunden seit 1970
    pub created: u64,
    /// Name des alten Rechners
    pub host: String,
    /// Fassung von MikOS Cockpit
    pub version: String,
    #[serde(default)]
    pub apps: Vec<MovedApp>,
    /// von Hand installierte Pakete, die keine App sind
    #[serde(default)]
    pub packages: Vec<String>,
    #[serde(default)]
    pub printers: Vec<MovedPrinter>,
    #[serde(default)]
    pub by_hand: Vec<ByHand>,
    /// was vom Aussehen dabei ist, in Worten
    #[serde(default)]
    pub look: Vec<String>,
}

/// Heißt die Datei wie eine Umzugsdatei („MikOS-Umzug-….tar.gz“)? Ob sie eine ist, zeigt erst [`read`].
pub fn is_move_file(path: &Path) -> bool {
    bundle::is_bundle(path) && path.file_name().is_some_and(|n| n.to_string_lossy().to_lowercase().starts_with("mikos-umzug"))
}

// --- Sichern ---------------------------------------------------------------------------------------

/// Gehört ein Paket zu diesem Rechner statt zum Benutzer (Kernel, Treiber, Startprogramm, MikOS selbst)? Auf dem neuen
/// Rechner richtet das der Installer passend ein.
pub fn tied_to_machine(package: &str) -> bool {
    const START: [&str; 14] = ["linux", "nvidia", "lib32-nvidia", "vulkan-", "lib32-vulkan-", "xf86-video-", "mikos-", "limine", "grub", "sof-firmware", "broadcom-wl", "open-vm-tools", "virtualbox-guest", "tlp"];
    const WHOLE: [&str; 6] = ["base", "efibootmgr", "cryptsetup", "mkinitcpio", "amd-ucode", "intel-ucode"];
    WHOLE.contains(&package) || START.iter().any(|s| package.starts_with(s))
}

fn lines_of(runner: &mut dyn Runner, args: &[&str]) -> Vec<String> {
    let args: Vec<String> = args.iter().map(|a| (*a).to_string()).collect();
    runner.run("pacman", &args).ok().filter(|o| o.code == 0).map(|o| o.text.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()).unwrap_or_default()
}

/// Die Kennung aus der Adresse eines Druckers ohne Treiber (`dnssd://…/?uuid=…`).
fn uuid_of(uri: &str) -> String {
    let uuid = uri.strip_prefix("dnssd://").and_then(|r| r.split_once("?uuid=")).map(|(_, u)| u.to_lowercase()).unwrap_or_default();
    if valid_uuid(&uuid) { uuid } else { String::new() }
}

fn valid_uuid(text: &str) -> bool {
    text.len() == 36 && text.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

/// Was auf diesem Rechner installiert und eingerichtet ist (ohne das Aussehen).
pub fn collect(runner: &mut dyn Runner, env: &Env, places: &Places, catalog: &Catalog, printers: &printers::State, now: u64) -> MoveFile {
    let explicit = lines_of(runner, &["-Qqe"]);
    let foreign = lines_of(runner, &["-Qqm"]);
    let chosen: HashSet<&String> = explicit.iter().collect();
    let mut file = MoveFile {
        format: FORMAT,
        created: now,
        host: std::fs::read_to_string(places.at("/etc/hostname")).unwrap_or_default().trim().chars().take(64).collect(),
        version: crate::VERSION.to_string(),
        ..MoveFile::default()
    };
    let mut known: HashSet<String> = HashSet::new();
    for app in catalog.installed() {
        for s in app.sources.iter().filter(|s| s.installed) {
            if s.from_file {
                file.by_hand.push(ByHand { name: app.name.clone(), detail: "Flatpak aus einer Datei – die Datei noch einmal laden".into() });
            } else if s.item.starts_with("flatpak:") {
                file.apps.push(MovedApp { item: s.item.clone(), name: app.name.clone() });
            } else {
                known.insert(s.package.clone());
                // nur, was jemand selbst gewählt hat, nicht was als Teil eines anderen Pakets kam
                if chosen.contains(&s.package) && !tied_to_machine(&s.package) && !foreign.contains(&s.package) {
                    file.apps.push(MovedApp { item: s.item.clone(), name: app.name.clone() });
                }
            }
        }
    }
    file.packages = explicit.iter().filter(|p| !known.contains(*p) && !foreign.contains(p) && !tied_to_machine(p)).cloned().collect();
    file.by_hand.extend(foreign.iter().filter(|p| !tied_to_machine(p)).map(|p| ByHand { name: p.clone(), detail: "Paket aus keiner eingebundenen Paketquelle".into() }));
    file.by_hand.extend(appimage::list(&appimage::Paths::from_env(env)).into_iter().map(|e| ByHand {
        name: e.name,
        detail: e.source.as_ref().map_or("AppImage ohne Quelle – die Datei noch einmal laden".to_string(), |s| format!("AppImage von {}", s.label())),
    }));
    file.printers = printers.queues.iter().filter(|q| printers::valid_queue_name(&q.name)).map(|q| MovedPrinter {
        name: q.name.clone(),
        model: q.model.trim_end_matches(" - IPP Everywhere").to_string(),
        uuid: if q.driverless { uuid_of(&q.uri) } else { String::new() },
        default: q.default,
    }).collect();
    file
}

/// Eigene Hintergrundbilder, die mitkommen: Pfad → Nummer.
#[derive(Default)]
struct Images {
    list: Vec<PathBuf>,
    skipped: BTreeSet<String>,
}

impl Images {
    /// Ist der Wert ein eigenes Bild, kommt es mit; zurück kommt der Platzhalter dafür.
    fn take(&mut self, env: &Env, value: &str) -> Option<String> {
        let path = PathBuf::from(wallpaper::normalize(value));
        if !path.starts_with(&env.home) {
            return None;
        }
        let meta = std::fs::metadata(&path).ok()?;
        // Ordner nur, wenn es Wallpaper-Pakete sind – keine Fotosammlung
        let fits = if meta.is_dir() { path.parent() == Some(&env.data_home.join("wallpapers")) } else { wallpaper::is_image(&path) };
        if !fits {
            return None;
        }
        if meta.is_file() && meta.len() > MAX_IMAGE {
            self.skipped.insert(path.file_name()?.to_string_lossy().into_owned());
            return None;
        }
        let number = self.list.iter().position(|p| *p == path).unwrap_or_else(|| {
            self.list.push(path);
            self.list.len() - 1
        });
        Some(image_mark(number))
    }

    /// Setzt in eine Einstellungsdatei die Platzhalter ein.
    fn mark(&mut self, env: &Env, text: &str) -> String {
        let home = format!("{}/", env.home.display());
        let mut out = String::with_capacity(text.len());
        for line in text.lines() {
            match line.split_once('=') {
                Some((key @ ("Image" | "PreviewImage"), value)) if !value.is_empty() => match self.take(env, value) {
                    Some(mark) => out.push_str(&format!("{key}={mark}")),
                    None => out.push_str(&line.replace(&home, &format!("{HOME}/"))),
                },
                _ => out.push_str(&line.replace(&home, &format!("{HOME}/"))),
            }
            out.push('\n');
        }
        out
    }

    /// Dasselbe für den Ordner eines Profils oder Layouts.
    fn mark_dir(&mut self, env: &Env, dir: &Path) -> Result<(), String> {
        for name in layout::CONFIG_FILES {
            let path = dir.join(name);
            if let Ok(bytes) = std::fs::read(&path) {
                write(&path, &self.mark(env, &String::from_utf8_lossy(&bytes)))?;
            }
        }
        let meta = dir.join(profile::META);
        if let Some(mut file) = store::read_json::<profile::ProfileFile>(&meta) {
            let home = format!("{}/", env.home.display());
            for (key, value) in &mut file.lock {
                *value = (key == "image" || key == "preview").then(|| self.take(env, value)).flatten().unwrap_or_else(|| value.replace(&home, &format!("{HOME}/")));
            }
            store::write_json(&meta, &file)?;
        }
        Ok(())
    }
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Kopiert die Dateien eines gesicherten Eintrags (Profil, Layout) – nur die, die dazugehören.
fn copy_entry(from: &Path, to: &Path, meta: &str) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for name in layout::CONFIG_FILES.iter().chain(std::iter::once(&meta)) {
        if from.join(name).is_file() {
            std::fs::copy(from.join(name), to.join(name)).map_err(|e| format!("{}: {e}", from.join(name).display()))?;
        }
    }
    Ok(())
}

fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

/// Schreibt die Umzugsdatei. `file` kommt von [`collect`]. Gibt den Pfad und eine Zusammenfassung zurück.
pub fn save(runner: &mut dyn Runner, env: &Env, mut file: MoveFile, target: &Path) -> Result<(PathBuf, String), String> {
    let name = target.file_name().ok_or("Kein Dateiname angegeben.")?.to_string_lossy().into_owned();
    let target = if bundle::is_bundle(target) { target.to_path_buf() } else { target.with_file_name(format!("{name}.tar.gz")) };
    let staging = env.app_data().join(format!(".umzug-{}-{}", std::process::id(), file.created));
    let _ = std::fs::remove_dir_all(&staging);
    let result = (|| {
        std::fs::create_dir_all(&staging).map_err(|e| format!("{}: {e}", staging.display()))?;
        let mut images = Images::default();
        // der Desktop, wie er jetzt ist
        profile::capture(env, &staging.join(CURRENT), "Umzug", file.created)?;
        images.mark_dir(env, &staging.join(CURRENT))?;
        file.look = vec!["dein Desktop: Leisten, Farben, Icons, Hintergrund und Sperrbildschirm".to_string()];
        let mut components: Vec<BTreeMap<String, String>> = vec![theme::current_map(env)];
        // eigene Profile, Layouts und Themes
        let mut n = 0;
        for (slug, path) in store::entries(&profile::dir(env)) {
            if let Some(c) = profile::components(env, &slug).filter(|_| slug != profile::PREVIOUS_SLUG) {
                copy_entry(&path, &staging.join("profile").join(&slug), profile::META)?;
                images.mark_dir(env, &staging.join("profile").join(&slug))?;
                components.push(c);
                n += 1;
            }
        }
        if n > 0 {
            file.look.push(count(n, "eigenes Profil", "eigene Profile"));
        }
        n = 0;
        for (slug, path) in store::entries(&own_layout::dir(env)) {
            if own_layout::read_meta(&path).is_some() {
                copy_entry(&path, &staging.join("layouts").join(&slug), own_layout::META)?;
                images.mark_dir(env, &staging.join("layouts").join(&slug))?;
                n += 1;
            }
        }
        if n > 0 {
            file.look.push(count(n, "eigenes Layout", "eigene Layouts"));
        }
        n = 0;
        for (slug, own) in theme::saved(env).into_iter().filter(|(slug, _)| slug != theme::PREVIOUS_SLUG && store::valid_slug(slug)) {
            store::write_json(&staging.join("themes").join(format!("{slug}.json")), &own)?;
            components.push(own.components);
            n += 1;
        }
        if n > 0 {
            file.look.push(count(n, "eigenes Theme", "eigene Themes"));
        }
        // Bilder
        let mut stats = (0u64, 0usize);
        for (i, path) in images.list.iter().enumerate() {
            let dir = staging.join("bilder").join(i.to_string());
            std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            bundle::copy_part(path, &dir.join(path.file_name().unwrap_or_default()), path, path, 0, &mut HashSet::new(), &mut stats)?;
        }
        if !images.list.is_empty() {
            file.look.push(count(images.list.len(), "eigenes Hintergrundbild", "eigene Hintergrundbilder"));
        }
        file.by_hand.extend(images.skipped.iter().map(|n| ByHand { name: n.clone(), detail: "Hintergrundbild, zu groß für die Umzugsdatei".into() }));
        // Bestandteile der Themes, die der Benutzer selbst eingerichtet hat; alles andere kommt aus Paketen
        let mut parts: Vec<bundle::Part> = Vec::new();
        for part in components.iter().flat_map(|c| bundle::parts(env, c).0).filter(|p| p.source.starts_with(&env.home)) {
            if !parts.iter().any(|p| p.target == part.target) {
                parts.push(part);
            }
        }
        for part in &parts {
            let to = staging.join(&part.target);
            if let Some(dir) = to.parent() {
                std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            let allowed = part.source.parent().and_then(|p| std::fs::canonicalize(p).ok()).unwrap_or_default();
            bundle::copy_part(&part.source, &to, &part.source, &allowed, 0, &mut HashSet::new(), &mut stats)?;
        }
        if !parts.is_empty() {
            file.look.push(format!("selbst eingerichtet: {}", parts.iter().map(|p| p.label.as_str()).collect::<Vec<_>>().join(", ")));
        }
        store::write_json(&staging.join(META), &file)?;
        // erst daneben, nur für den Benutzer lesbar, dann an seinen Platz
        let part = target.with_file_name(format!(".{}.neu", target.file_name().unwrap_or_default().to_string_lossy()));
        make_private(&part)?;
        let args: Vec<String> = ["-czf", &part.to_string_lossy(), "-C", &staging.to_string_lossy(), "."].iter().map(|a| (*a).to_string()).collect();
        let packed = match runner.run("tar", &args) {
            Err(e) => Err(e),
            Ok(out) if out.code != 0 => Err(out.text.lines().last().unwrap_or("").trim().to_string()),
            Ok(_) => std::fs::rename(&part, &target).map_err(|e| e.to_string()),
        };
        if let Err(e) = packed {
            let _ = std::fs::remove_file(&part);
            return Err(format!("Die Umzugsdatei ließ sich nicht schreiben: {e}"));
        }
        let size = std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
        Ok((target.clone(), format!("Gesichert nach {} ({}): {}, {} und dein Aussehen.", target.display(), bundle::size_text(size),
                                    count(file.apps.len(), "App", "Apps"), count(file.printers.len(), "Drucker", "Drucker"))))
    })();
    let _ = std::fs::remove_dir_all(&staging);
    result
}

/// Legt eine leere Datei an, die nur der Benutzer lesen darf (Rechnername, Apps und Bilder gehen niemanden sonst etwas an).
fn make_private(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::OpenOptionsExt;
    let fail = |e: std::io::Error| format!("{}: {e}", path.display());
    let _ = std::fs::remove_file(path);
    std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(path).map(|_| ()).map_err(fail)
}

// --- Ansehen ---------------------------------------------------------------------------------------

/// Eine App oder ein Paket aus der Datei, verglichen mit diesem Rechner.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfferItem {
    pub item: String,
    pub name: String,
    pub summary: String,
    pub icon: String,
    /// `da`, `fehlt` oder `unbekannt` (gibt es hier in keiner Paketquelle)
    pub state: String,
}

/// Ein Drucker aus der Datei, verglichen mit diesem Rechner.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfferPrinter {
    pub name: String,
    pub model: String,
    /// `da`, `gefunden` (lässt sich einrichten), `weg` (gerade nicht zu sehen) oder `treiber`
    pub state: String,
    pub default: bool,
    /// Adresse zum Einrichten
    #[serde(skip)]
    pub uri: String,
}

/// Der Inhalt der Datei, verglichen mit diesem Rechner.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub path: String,
    pub host: String,
    pub created: u64,
    pub apps: Vec<OfferItem>,
    pub packages: Vec<OfferItem>,
    pub printers: Vec<OfferPrinter>,
    pub by_hand: Vec<ByHand>,
    pub look: Vec<String>,
}

fn valid_item(item: &str) -> bool {
    let name = |n: &str, more: &[u8]| !n.is_empty() && n.len() <= 200 && !n.starts_with(['-', '.']) && n.bytes().all(|b| b.is_ascii_alphanumeric() || more.contains(&b));
    match item.split_once(':') {
        Some(("paket", n)) => name(n, b"@._+-"),
        Some(("flatpak", n)) => name(n, b"._-") && n.contains('.'),
        _ => false,
    }
}

/// Prüft den Inhalt von `umzug.json` und räumt ihn auf.
fn validate(mut file: MoveFile) -> Result<MoveFile, String> {
    if file.format != FORMAT {
        return Err(format!("Diese Umzugsdatei hat das Format {}; MikOS Cockpit kennt nur das Format {FORMAT}. Hier fehlt vermutlich ein Update.", file.format));
    }
    let clean = |t: &str| t.chars().filter(|c| !c.is_control()).take(200).collect::<String>().trim().to_string();
    file.host = clean(&file.host);
    file.apps.retain(|a| valid_item(&a.item));
    file.apps.iter_mut().for_each(|a| a.name = clean(&a.name));
    file.packages.retain(|p| valid_item(&format!("paket:{p}")) && !tied_to_machine(p));
    file.printers.retain(|p| printers::valid_queue_name(&p.name));
    for p in &mut file.printers {
        p.model = clean(&p.model);
        if !valid_uuid(&p.uuid) {
            p.uuid.clear();
        }
    }
    for b in &mut file.by_hand {
        *b = ByHand { name: clean(&b.name), detail: clean(&b.detail) };
    }
    file.look.iter_mut().for_each(|l| *l = clean(l));
    Ok(file)
}

/// Prüft das Archiv (nur sein Verzeichnis) und liest `umzug.json`, ohne es auszupacken.
pub fn read(runner: &mut dyn Runner, env: &Env, source: &Path) -> Result<MoveFile, String> {
    let src = source.to_string_lossy().into_owned();
    std::fs::metadata(source).map_err(|e| format!("Die Datei lässt sich nicht lesen: {e}"))?;
    let listing = match bundle::tar(runner, &["-tvzf", &src]) {
        Ok(out) if out.code == 0 => out.text,
        Err(e) => return Err(format!("Die Datei lässt sich nicht lesen: {e}")),
        Ok(_) => return Err("Das ist keine Umzugsdatei von MikOS Cockpit.".to_string()),
    };
    if !listing.lines().any(|l| l.ends_with(&format!(" ./{META}"))) {
        return Err("Das ist keine Umzugsdatei von MikOS Cockpit.".to_string());
    }
    bundle::check_listing(&listing, env, EXTRA)?;
    match bundle::tar(runner, &["-xzOf", &src, &format!("./{META}")]) {
        Ok(out) if out.code == 0 => serde_json::from_str::<MoveFile>(&out.text).map_err(|_| "Die Umzugsdatei ist beschädigt.".to_string()).and_then(validate),
        _ => Err("Die Umzugsdatei ist beschädigt.".to_string()),
    }
}

/// Vergleicht die Datei mit diesem Rechner.
pub fn compare(runner: &mut dyn Runner, file: MoveFile, path: &Path, catalog: &Catalog, printers: &printers::State) -> Offer {
    let have: HashSet<String> = lines_of(runner, &["-Qq"]).into_iter().collect();
    let known: HashSet<String> = lines_of(runner, &["-Slq"]).into_iter().collect();
    let apps = file.apps.into_iter().map(|a| {
        let (kind, package) = a.item.split_once(':').unwrap_or_default();
        let brief = catalog.by_packages(&[package.to_string()]).into_iter().next();
        let state = if have.contains(package) && kind == "paket" || brief.as_ref().is_some_and(|b| b.installed) {
            "da"
        } else if kind == "paket" && !known.contains(package) || kind == "flatpak" && !brief.as_ref().is_some_and(|b| b.sources.iter().any(|s| s.item == a.item && s.available)) {
            "unbekannt"
        } else {
            "fehlt"
        };
        OfferItem {
            name: brief.as_ref().map_or(a.name, |b| b.name.clone()),
            summary: brief.as_ref().map(|b| b.summary.clone()).unwrap_or_default(),
            icon: brief.map(|b| b.icon).unwrap_or_default(),
            state: state.into(),
            item: a.item,
        }
    }).collect();
    let packages = file.packages.into_iter().map(|p| OfferItem {
        item: format!("paket:{p}"),
        state: if have.contains(&p) { "da" } else if known.contains(&p) { "fehlt" } else { "unbekannt" }.into(),
        name: p,
        ..OfferItem::default()
    }).collect();
    let printers = file.printers.into_iter().map(|p| {
        let found = printers.found.iter().find(|f| !p.uuid.is_empty() && uuid_of(&f.uri) == p.uuid);
        let there = printers.queues.iter().any(|q| q.name == p.name || (!p.uuid.is_empty() && uuid_of(&q.uri) == p.uuid)) || found.is_some_and(|f| !f.queue.is_empty());
        OfferPrinter {
            state: if there { "da" } else if p.uuid.is_empty() { "treiber" } else if found.is_some_and(|f| f.driverless) { "gefunden" } else { "weg" }.into(),
            uri: found.map(|f| f.uri.clone()).unwrap_or_default(),
            name: p.name,
            model: p.model,
            default: p.default,
        }
    }).collect();
    Offer { path: path.to_string_lossy().into_owned(), host: file.host, created: file.created, apps, packages, printers, by_hand: file.by_hand, look: file.look }
}

// --- Zurückholen -----------------------------------------------------------------------------------

/// Was der Benutzer ausgewählt hat.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Choice {
    /// `paket:NAME`, `flatpak:KENNUNG`
    #[serde(default)]
    pub items: Vec<String>,
    /// Namen der Warteschlangen
    #[serde(default)]
    pub printers: Vec<String>,
    #[serde(default)]
    pub look: bool,
}

/// Die Eingriffe mit Verwalterrechten: erst die Apps, dann je Drucker einer (der Standarddrucker zuerst – der erste wird
/// Standard, wenn es noch keinen gibt).
pub fn plans(offer: &Offer, choice: &Choice) -> Result<Vec<Plan>, String> {
    let mut out = Vec::new();
    let mut names = Vec::new();
    for item in &choice.items {
        let found = offer.apps.iter().chain(&offer.packages).find(|a| a.item == *item).ok_or_else(|| format!("Nicht in der Umzugsdatei: {item}"))?;
        if found.state != "fehlt" {
            return Err(format!("{} lässt sich nicht installieren.", found.name));
        }
        names.push(found.name.clone());
    }
    if !names.is_empty() {
        let title = count(names.len(), "App oder Paket", "Apps und Pakete");
        out.push(Plan {
            title: format!("{title} installieren"),
            lines: vec![format!("{title} installieren: {}", names.join(", "))],
            done: format!("{title} installiert."),
            args: std::iter::once("software-installieren".to_string()).chain(choice.items.iter().cloned()).collect(),
            ..Plan::default()
        });
    }
    let mut chosen: Vec<&OfferPrinter> = offer.printers.iter().filter(|p| choice.printers.contains(&p.name)).collect();
    chosen.sort_by_key(|p| !p.default);
    for p in chosen {
        if p.state != "gefunden" {
            return Err(format!("Der Drucker „{}“ lässt sich gerade nicht einrichten.", p.name));
        }
        out.push(Plan {
            title: format!("Drucker „{}“ einrichten", p.name),
            lines: vec![format!("Drucker einrichten: {} ({})", p.name, p.model)],
            done: format!("Drucker „{}“ eingerichtet.", p.name),
            args: vec!["drucker-einrichten".into(), p.uri.clone(), p.name.clone()],
            ..Plan::default()
        });
    }
    Ok(out)
}

/// Alles zusammen für die Rückfrage (ohne Befehl).
pub fn overview(offer: &Offer, choice: &Choice) -> Result<Plan, String> {
    let steps = plans(offer, choice)?;
    if steps.is_empty() && !choice.look {
        return Err("Es ist nichts ausgewählt.".into());
    }
    let mut lines: Vec<String> = Vec::new();
    if steps.iter().any(|p| p.args[0] == "software-installieren") && choice.items.iter().any(|i| i.starts_with("paket:")) {
        lines.push("Snapshot anlegen".into());
    }
    lines.extend(steps.iter().flat_map(|p| p.lines.clone()));
    if choice.look {
        lines.push(format!("Aussehen übernehmen: {}", offer.look.join(", ")));
    }
    let mut note = String::new();
    if !steps.is_empty() {
        note.push_str("Für Apps und Drucker fragt das System nach dem Passwort eines Verwalters.");
    }
    if choice.look {
        note.push_str(" Beim Aussehen startet die Arbeitsfläche kurz neu; dein jetziges bleibt als Stand vor dem letzten Profilwechsel und lässt sich unter Aussehen › Profile zurückholen.");
    }
    Ok(Plan { title: format!("Von „{}“ zurückholen?", offer.host), lines, note: note.trim().to_string(), confirm: "Zurückholen".into(), ..Plan::default() })
}

/// Der Pfad als Adresse, wie Plasma sie ablegt.
fn file_url(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut out = String::from("file://");
    for b in path.as_os_str().as_bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(b) {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Die Aktivität, zu der die meisten Arbeitsflächen gehören (leer: keine).
fn main_activity(text: &str) -> String {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for d in layout::desktops(&IniDoc::parse(text)) {
        *seen.entry(d.activity).or_default() += 1;
    }
    seen.into_iter().max_by_key(|(_, n)| *n).map(|(a, _)| a).unwrap_or_default()
}

/// Setzt statt der Platzhalter ein, was auf diesem Rechner gilt.
struct Unpacked<'a> {
    env: &'a Env,
    images: Vec<(String, String)>,
    activity: String,
}

impl Unpacked<'_> {
    fn fill(&self, text: &str) -> String {
        let mut out = text.to_string();
        for (mark, url) in &self.images {
            out = out.replace(mark, url);
        }
        out.replace(HOME, &self.env.home.to_string_lossy())
    }

    fn fill_dir(&self, dir: &Path) -> Result<(), String> {
        for name in layout::CONFIG_FILES {
            let path = dir.join(name);
            let Ok(bytes) = std::fs::read(&path) else { continue };
            let mut text = self.fill(&String::from_utf8_lossy(&bytes));
            let old = main_activity(&text);
            if !old.is_empty() && !self.activity.is_empty() {
                let (from, to) = (format!("activityId={old}"), format!("activityId={}", self.activity));
                text = text.lines().map(|l| if l == from { to.as_str() } else { l }).collect::<Vec<_>>().join("\n") + "\n";
            }
            write(&path, &text)?;
        }
        let meta = dir.join(profile::META);
        if let Some(mut file) = store::read_json::<profile::ProfileFile>(&meta) {
            file.lock.values_mut().for_each(|v| *v = self.fill(v));
            store::write_json(&meta, &file)?;
        }
        Ok(())
    }
}

/// Legt ein mitgebrachtes Bild zu den Wallpapern des Benutzers; ein gleiches wird nicht verdoppelt.
fn place_image(env: &Env, from: &Path) -> Result<PathBuf, String> {
    let dir = env.data_home.join("wallpapers");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let stem = from.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let end = from.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    for n in 1..100 {
        let to = dir.join(if n == 1 { format!("{stem}{end}") } else { format!("{stem}-{n}{end}") });
        if !to.exists() {
            bundle::copy_part(from, &to, from, from, 0, &mut HashSet::new(), &mut (0, 0))?;
            return Ok(to);
        }
        let same = if from.is_dir() { to.is_dir() } else { std::fs::read(from).ok() == std::fs::read(&to).ok() };
        if same {
            return Ok(to);
        }
    }
    Err(format!("Zu viele Bilder mit dem Namen {stem}."))
}

/// Holt das Aussehen zurück: Bilder, Bestandteile, eigene Themes, Layouts und Profile; der Desktop selbst wird als Profil
/// „Umzug von …“ abgelegt und gleich angewendet.
pub fn restore_look(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>, source: &Path, now: u64) -> (bool, String) {
    match unpack_look(runner, env, source, now) {
        Err(e) => (false, format!("Aussehen: {e}")),
        Ok(slug) => profile::apply(runner, env, defaults, &slug, now),
    }
}

fn unpack_look(runner: &mut dyn Runner, env: &Env, source: &Path, now: u64) -> Result<String, String> {
    let file = read(runner, env, source)?;
    let staging = env.app_data().join(format!(".umzug-{}-{now}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staging);
    let result = (|| {
        std::fs::create_dir_all(&staging).map_err(|e| format!("{}: {e}", staging.display()))?;
        match bundle::tar(runner, &["-xzf", &source.to_string_lossy(), "-C", &staging.to_string_lossy(), "--no-same-owner", "--no-same-permissions"]) {
            Ok(out) if out.code == 0 => {}
            _ => return Err("Die Umzugsdatei ließ sich nicht entpacken.".to_string()),
        }
        bundle::check_tree(&staging, &staging, env, EXTRA)?;
        bundle::normalize_permissions(&staging)?;
        let mut images = Vec::new();
        for (number, dir) in store::entries(&staging.join("bilder")) {
            let inside = std::fs::read_dir(&dir).ok().and_then(|mut d| d.next()).and_then(Result::ok).map(|e| e.path());
            if let (Ok(number), Some(from)) = (number.parse::<usize>(), inside) {
                images.push((image_mark(number), file_url(&place_image(env, &from)?)));
            }
        }
        let running = std::fs::read(env.config_home.join(layout::CONFIG_FILES[0])).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        let unpacked = Unpacked { env, images, activity: main_activity(&running) };
        bundle::place(&staging, env)?;
        // Themes, Layouts und Profile, die es unter diesem Namen schon gibt, bleiben, wie sie sind
        let have: HashSet<String> = theme::saved(env).into_iter().map(|(_, t)| t.name).collect();
        for path in std::fs::read_dir(staging.join("themes")).into_iter().flatten().flatten().map(|e| e.path()) {
            if store::read_json::<theme::ThemeFile>(&path).is_some_and(|t| !have.contains(&t.name)) {
                theme::import(env, &path, now)?;
            }
        }
        let have: HashSet<String> = own_layout::list(env).into_iter().map(|l| l.name).collect();
        for (_, from) in store::entries(&staging.join("layouts")) {
            if let Some(meta) = own_layout::read_meta(&from).filter(|m| !have.contains(&m.name)) {
                unpacked.fill_dir(&from)?;
                let slug = store::free_slug(&own_layout::dir(env), &meta.name, &[], "layout");
                store::create(&own_layout::dir(env).join(slug), |work| copy_entry(&from, work, own_layout::META))?;
            }
        }
        let own = |name: &str| store::entries(&profile::dir(env)).into_iter()
            .find(|(slug, path)| slug != profile::PREVIOUS_SLUG && store::read_json::<profile::ProfileFile>(&path.join(profile::META)).is_some_and(|f| f.name == name)).map(|(slug, _)| slug);
        for (_, from) in store::entries(&staging.join("profile")) {
            let Some(p) = store::read_json::<profile::ProfileFile>(&from.join(profile::META)).and_then(|p| profile::validate(p).ok()) else { continue };
            if own(&p.name).is_none() {
                unpacked.fill_dir(&from)?;
                let slug = store::free_slug(&profile::dir(env), &p.name, &[profile::PREVIOUS_SLUG], "profil");
                store::create(&profile::dir(env).join(slug), |work| copy_entry(&from, work, profile::META))?;
            }
        }
        let from = staging.join(CURRENT);
        unpacked.fill_dir(&from)?;
        let mut now_file = store::read_json::<profile::ProfileFile>(&from.join(profile::META)).ok_or("In der Umzugsdatei fehlt der Desktop.")?;
        now_file.name = store::clean_name(&format!("Umzug von {}", if file.host.is_empty() { "einem Rechner" } else { &file.host }), "das Profil")?;
        let now_file = profile::validate(now_file)?;
        store::write_json(&from.join(profile::META), &now_file)?;
        // ein zweites Zurückholen ersetzt das Profil des ersten
        let slug = own(&now_file.name).unwrap_or_else(|| store::free_slug(&profile::dir(env), &now_file.name, &[profile::PREVIOUS_SLUG], "profil"));
        store::create(&profile::dir(env).join(&slug), |work| copy_entry(&from, work, profile::META))?;
        Ok(slug)
    })();
    let _ = std::fs::remove_dir_all(&staging);
    result
}

impl Offer {
    /// Als JSON für die Oberfläche.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".into())
    }

    /// Als Text (`mikos-cockpit --umzug DATEI`).
    pub fn text(&self) -> String {
        let mut out = format!("Umzugsdatei von {}\n", self.host);
        for (what, list) in [("Apps", &self.apps), ("Weitere Pakete", &self.packages)] {
            out.push_str(&format!("{what}:\n"));
            list.iter().for_each(|a| out.push_str(&format!("  [{}] {} ({})\n", a.state, a.name, a.item)));
        }
        out.push_str("Drucker:\n");
        self.printers.iter().for_each(|p| out.push_str(&format!("  [{}] {} ({}){}\n", p.state, p.name, p.model, if p.default { ", Standard" } else { "" })));
        out.push_str(&format!("Aussehen: {}\n", self.look.join(", ")));
        if !self.by_hand.is_empty() {
            out.push_str("Von Hand:\n");
            self.by_hand.iter().for_each(|b| out.push_str(&format!("  {} – {}\n", b.name, b.detail)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::{Output, SystemRunner};
    use std::fs;

    /// `tar` und `timeout` laufen wirklich, `pacman` antwortet aus der Liste, alles andere schreibt nur mit.
    struct Fake {
        pacman: Vec<(&'static str, &'static str)>,
        calls: Vec<String>,
    }

    impl Runner for Fake {
        fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
            if ["tar", "timeout"].contains(&program) {
                return SystemRunner.run(program, args);
            }
            let line = format!("{program} {}", args.join(" "));
            let text = self.pacman.iter().find(|(a, _)| line == format!("pacman {a}")).map(|(_, t)| t.to_string()).unwrap_or_default();
            self.calls.push(line);
            Ok(Output { code: 0, text })
        }
    }

    fn computer(name: &str, user: &str, activity: &str) -> (Env, PathBuf) {
        let root = std::env::temp_dir().join(format!("mikos-umzug-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home").join(user).join(".config");
        fs::create_dir_all(&config).unwrap();
        let env = Env::with_dirs(config.clone(), Vec::new(), root.join("defaults.conf"), root.join("os-release"));
        fs::write(config.join("kdeglobals"), "[General]\nColorScheme=Nacht\n[Icons]\nTheme=Eis\n").unwrap();
        fs::write(config.join(layout::CONFIG_FILES[1]), "[PlasmaViews][Panel 2]\nfloating=1\n").unwrap();
        fs::write(config.join(layout::CONFIG_FILES[0]), format!("[Containments][1]\nactivityId={activity}\nlastScreen=0\nplugin=org.kde.plasma.folder\nwallpaperplugin=org.kde.image\n")).unwrap();
        (env, root)
    }

    fn there_and_back(name: &str) -> (Env, Env, PathBuf, PathBuf, PathBuf) {
        let (old, old_root) = computer(&format!("{name}-alt"), "mike", "akt-alt");
        let home = old.home.display().to_string();
        fs::create_dir_all(old.home.join("Bilder")).unwrap();
        fs::write(old.home.join("Bilder/Bergsee & Wald.png"), "bild").unwrap();
        fs::create_dir_all(old.data_home.join("icons/Eis")).unwrap();
        fs::write(old.data_home.join("icons/Eis/index.theme"), "[Icon Theme]\n").unwrap();
        fs::write(old.config_home.join(layout::CONFIG_FILES[0]),
            format!("[Containments][1]\nactivityId=akt-alt\nlastScreen=0\nplugin=org.kde.plasma.folder\nwallpaperplugin=org.kde.image\n\n\
                     [Containments][1][General]\nurl=file://{home}/Schreibtisch\n\n\
                     [Containments][1][Wallpaper][org.kde.image][General]\nImage=file://{home}/Bilder/Bergsee%20&%20Wald.png\n\n\
                     [Containments][2]\nactivityId=\nformfactor=2\nlastScreen=0\nlocation=4\nplugin=org.kde.panel\n")).unwrap();
        fs::write(old.config_home.join("kscreenlockerrc"), format!("[Greeter][Wallpaper][org.kde.image][General]\nImage=file://{home}/Bilder/Bergsee%20&%20Wald.png\n")).unwrap();
        profile::save_current(&old, "Arbeit", 5).unwrap();
        theme::save_current(&old, "Winter", 5).unwrap();
        own_layout::save_current(&old, "Zwei Leisten", 5).unwrap();
        let mut run = Fake { pacman: vec![], calls: vec![] };
        let file = MoveFile { format: FORMAT, created: 10, host: "alt-pc".into(), ..MoveFile::default() };
        let (archive, text) = save(&mut run, &old, file, &old_root.join("umzug")).unwrap();
        assert!(text.contains("0 Apps") && archive.ends_with("umzug.tar.gz"), "{text}");
        let (new, new_root) = computer(&format!("{name}-neu"), "anna", "akt-neu");
        (old, new, archive, old_root, new_root)
    }

    #[test]
    fn look_moves_to_another_user() {
        let (old, new, archive, old_root, new_root) = there_and_back("aussehen");
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(&archive).unwrap().permissions().mode() & 0o777, 0o600, "nur für den Benutzer lesbar");
        // Im Archiv steht der Benutzerordner nirgends
        let listing = SystemRunner.run("tar", &["-xzOf".to_string(), archive.display().to_string()]).unwrap().text;
        assert!(!listing.contains(&old.home.display().to_string()), "{listing}");
        let mut run = Fake { pacman: vec![], calls: vec![] };
        let file = read(&mut run, &new, &archive).unwrap();
        assert_eq!(file.look, ["dein Desktop: Leisten, Farben, Icons, Hintergrund und Sperrbildschirm", "1 eigenes Profil", "1 eigenes Layout", "1 eigenes Theme", "1 eigenes Hintergrundbild", "selbst eingerichtet: Icons „Eis“"]);
        let slug = unpack_look(&mut run, &new, &archive, 20).unwrap();
        let image = new.data_home.join("wallpapers/Bergsee & Wald.png");
        assert_eq!(fs::read_to_string(&image).unwrap(), "bild");
        for dir in [profile::dir(&new).join(&slug), profile::dir(&new).join("arbeit")] {
            let text = fs::read_to_string(dir.join(layout::CONFIG_FILES[0])).unwrap();
            assert!(text.contains("activityId=akt-neu\n") && !text.contains("akt-alt") && !text.contains('@'), "{text}");
            assert!(text.contains(&format!("url=file://{}/Schreibtisch", new.home.display())), "{text}");
            let value = text.lines().find_map(|l| l.strip_prefix("Image=")).unwrap();
            assert_eq!(Path::new(&wallpaper::normalize(value)), image);
            let p: profile::ProfileFile = store::read_json(&dir.join(profile::META)).unwrap();
            assert_eq!(Path::new(&wallpaper::normalize(&p.lock["image"])), image);
        }
        assert!(new.data_home.join("icons/Eis/index.theme").is_file());
        assert_eq!((theme::saved(&new).len(), own_layout::list(&new).len()), (1, 1));
        let (ok, text) = restore_look(&mut run, &new, None, &archive, 20);
        assert!(ok && text.contains("Das Profil „Umzug von alt-pc“ ist angewendet."), "{text}");
        assert!(run.calls.iter().any(|c| c.contains("plasma-plasmashell")), "{:?}", run.calls);
        assert!(!run.calls.iter().any(|c| c.starts_with("pkexec")), "ohne Verwalterrechte");
        // ein zweites Mal: nichts doppelt
        assert_eq!(unpack_look(&mut run, &new, &archive, 21).unwrap(), slug);
        assert_eq!((store::entries(&profile::dir(&new)).len(), theme::saved(&new).iter().filter(|(s, _)| s != theme::PREVIOUS_SLUG).count(), own_layout::list(&new).len()), (3, 1, 1), "dazu der Stand davor");
        assert_eq!(fs::read_dir(new.data_home.join("wallpapers")).unwrap().count(), 1);
        assert!(!fs::read_dir(new.app_data()).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with('.')), "nichts liegen geblieben");
        let _ = (fs::remove_dir_all(old_root), fs::remove_dir_all(new_root));
    }

    #[test]
    fn apps_and_printers() {
        let mut run = Fake {
            pacman: vec![("-Qqe", "gimp\nhtop\nlinux-lts\nmikos-desktop\nnvidia-open\nparu-bin\n"), ("-Qqm", "paru-bin\n"), ("-Qq", "htop\n"), ("-Slq", "gimp\nhtop\nnodejs\n")],
            calls: vec![],
        };
        let (env, root) = computer("apps", "mike", "a");
        let uri = "dnssd://X._ipp._tcp.local/?uuid=5b0a5c4e-1d2f-4a51-9e2a-0c3d4e5f6a7b";
        let state = printers::State {
            queues: vec![
                printers::Queue { name: "Buero".into(), uri: "smb://mike:geheim@server/drucker".into(), model: "Laser".into(), ..printers::Queue::default() },
                printers::Queue { name: "Flur".into(), uri: uri.into(), model: "HP - IPP Everywhere".into(), driverless: true, default: true, ..printers::Queue::default() },
            ],
            ..printers::State::default()
        };
        let mut file = collect(&mut run, &env, &Places::under(&root), &Catalog::default(), &state, 1);
        assert_eq!(file.packages, ["gimp", "htop"], "ohne App-Daten sind beide Pakete; Kernel, Treiber und MikOS bleiben weg");
        assert_eq!(file.by_hand, [ByHand { name: "paru-bin".into(), detail: "Paket aus keiner eingebundenen Paketquelle".into() }]);
        assert!(!serde_json::to_string(&file).unwrap().contains("geheim"), "kein Passwort aus der Adresse");
        file.packages.push("gibtsnicht".into());

        // auf dem neuen Rechner: htop ist da, der Drucker im Netz zu sehen
        let there = printers::State { found: vec![printers::Found { uri: uri.into(), driverless: true, ..printers::Found::default() }], ..printers::State::default() };
        let offer = compare(&mut run, validate(file.clone()).unwrap(), Path::new("/x.tar.gz"), &Catalog::default(), &there);
        assert_eq!(offer.packages.iter().map(|p| format!("{} {}", p.name, p.state)).collect::<Vec<_>>(), ["gimp fehlt", "htop da", "gibtsnicht unbekannt"]);
        assert_eq!(offer.printers.iter().map(|p| format!("{} {}", p.name, p.state)).collect::<Vec<_>>(), ["Buero treiber", "Flur gefunden"]);
        let choice = Choice { items: vec!["paket:gimp".into()], printers: vec!["Flur".into()], look: true };
        assert_eq!(plans(&offer, &choice).unwrap().into_iter().map(|p| p.args).collect::<Vec<_>>(), [vec!["software-installieren", "paket:gimp"], vec!["drucker-einrichten", uri, "Flur"]]);
        assert!(overview(&offer, &choice).unwrap().lines[0] == "Snapshot anlegen");
        assert!(plans(&offer, &Choice { items: vec!["paket:htop".into()], ..Choice::default() }).is_err());
        assert!(plans(&offer, &Choice { items: vec!["paket:rootkit".into()], ..Choice::default() }).is_err());
        assert!(plans(&offer, &Choice { printers: vec!["Buero".into()], ..Choice::default() }).is_err());
        assert!(overview(&offer, &Choice::default()).is_err());
        // ausgeschaltet oder ein anderes Netz
        assert_eq!(compare(&mut run, file, Path::new("/x"), &Catalog::default(), &printers::State::default()).printers[1].state, "weg");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn strange_files_are_refused() {
        let (env, root) = computer("fremd", "mike", "a");
        let pack = |name: &str, files: &[(&str, &str)]| {
            let dir = root.join(name);
            for (f, text) in files {
                fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
                fs::write(dir.join(f), text).unwrap();
            }
            let out = root.join(format!("{name}.tar.gz"));
            assert!(std::process::Command::new("tar").args(["-czf", &out.to_string_lossy(), "-C", &dir.to_string_lossy(), "."]).status().unwrap().success());
            out
        };
        let good = r#"{"format":1,"created":1,"host":"x","version":"1","apps":[{"item":"paket:-Syu","name":"x"},{"item":"flatpak:org.gimp.GIMP","name":"GIMP"}],"packages":["linux","a b","htop"],"printers":[{"name":"-x","model":""}]}"#;
        let mut run = SystemRunner;
        let file = read(&mut run, &env, &pack("gut", &[("umzug.json", good)])).unwrap();
        assert_eq!((file.apps.len(), file.packages.as_slice(), file.printers.len()), (1, &["htop".to_string()][..], 0));
        assert!(read(&mut run, &env, &pack("mehr", &[("umzug.json", good), ("config/autostart/x.desktop", "x")])).unwrap_err().contains("gehört nicht zu einer Umzugsdatei"));
        assert!(read(&mut run, &env, &pack("ohne", &[("theme.json", "{}")])).unwrap_err().contains("keine Umzugsdatei"));
        assert!(read(&mut run, &env, &pack("neuer", &[("umzug.json", &good.replace("\"format\":1", "\"format\":2"))])).unwrap_err().contains("Format 2"));
        fs::write(root.join("kein.tar.gz"), "x").unwrap();
        assert!(read(&mut run, &env, &root.join("kein.tar.gz")).is_err());
        assert!(tied_to_machine("linux-lts") && tied_to_machine("nvidia-open-dkms") && !tied_to_machine("gimp") && !tied_to_machine("basedpyright"));
        let _ = fs::remove_dir_all(root);
    }
}
