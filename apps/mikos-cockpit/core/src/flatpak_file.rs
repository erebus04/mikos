//! Flatpaks aus einer Datei (seit 0.47): `.flatpak` (die ganze App in einer Datei) und `.flatpakref` (ein Verweis auf
//! eine Quelle, wie ihn Webseiten zum Herunterladen anbieten).
//!
//! Angesehen wird die Datei ohne sie zu installieren und ohne Verwalterrechte: Name, Fassung und Icon, die Laufzeit, die
//! Rechte außerhalb der Sandbox und ob es danach Updates gibt. Installiert wird erst nach der Rückfrage über das
//! Werkzeug `system-aendern software-datei` – mit der Prüfsumme der angesehenen Datei: Hat sie sich seitdem geändert,
//! lehnt das Werkzeug ab.
//!
//! Aufbau einer `.flatpak`-Datei: ein „static delta“ von OSTree, geschrieben als GVariant. Gelesen wird nur sein erstes
//! Feld, ein Verzeichnis (`a{sv}`) mit Angaben wie `ref`, `metadata`, `origin`, `runtime-repo`, `appdata` und `icon-128`.
//! Die Nutzdaten stehen im selben Verzeichnis; sie bleiben ungelesen, deshalb geht das auch bei großen Dateien schnell.
//! Jede Länge und jede Stelle wird gegen die Datei geprüft – sie kann von überall her stammen.

use std::os::unix::fs::FileExt as _;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::ini::Ini;
use crate::news::tidy;
use crate::run::Runner;
use crate::system::Plan;

/// So groß darf eine Angabe höchstens sein, die gelesen wird (Icons und App-Daten sind wenige Kilobytes groß).
const MAX_VALUE: u64 = 2 * 1024 * 1024;
/// So viele Einträge hat das Verzeichnis höchstens (die Nutzdaten einer großen App stehen in einigen Hundert).
const MAX_ENTRIES: u64 = 20_000;
/// Größe einer `.flatpakref`-Datei
const MAX_REF: u64 = 256 * 1024;

/// Ein Recht außerhalb der Sandbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Right {
    /// `bad` (hebt die Sandbox praktisch auf), `warn` (weitreichend) oder `ok` (üblich)
    pub level: String,
    pub text: String,
}

/// Eine angesehene Datei.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FlatpakFile {
    pub path: String,
    pub file_name: String,
    pub size: u64,
    pub sha256: String,
    /// `datei` (.flatpak) oder `verweis` (.flatpakref)
    pub kind: String,
    /// Kennung der App
    pub id: String,
    pub branch: String,
    pub name: String,
    pub summary: String,
    pub version: String,
    pub license: String,
    /// Laufzeit, die die App braucht (`org.kde.Platform 6.9`), leer: unbekannt
    pub runtime: String,
    /// Pfad des Icons im Zwischenspeicher, leer: keines
    pub icon: String,
    /// Adresse der Quelle, aus der Updates kommen; leer: keine
    pub origin: String,
    /// die Quelle hat einen Schlüssel – sonst werden ihre Updates ungeprüft übernommen
    pub signed: bool,
    /// Quelle für die Laufzeit, wenn es nicht Flathub ist (flatpak trägt sie beim Installieren ein)
    pub runtime_repo: String,
    /// die Rechte sind bekannt (ein Verweis nennt sie nicht)
    pub rights_known: bool,
    pub rights: Vec<Right>,
    /// installierte Fassung (leer: nicht installiert oder ohne Angabe)
    pub installed_version: String,
    pub installed: bool,
    /// genau diese Fassung ist schon da
    pub same: bool,
    /// die Datei ist älter als die installierte Fassung
    pub older: bool,
    /// woher die installierte App stammt (Name der Quelle bei flatpak)
    pub installed_origin: String,
    /// es gibt die App auch bei Flathub (trägt die Seite nach, sie kennt die App-Daten)
    pub flathub: bool,
    #[serde(skip)]
    pub commit: String,
}

/// Endet der Name so, wie es die Seite annimmt?
pub fn is_flatpak_file(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("flatpak") || e.eq_ignore_ascii_case("flatpakref"))
}

/// Eine Kennung, wie flatpak sie zulässt (dieselbe Regel wie im Werkzeug).
fn valid_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('.').collect();
    id.len() <= 255 && parts.len() >= 2 && !id.starts_with('-') && parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
}

fn valid_branch(branch: &str) -> bool {
    !branch.is_empty() && branch.len() <= 100 && !branch.starts_with(['-', '.']) && branch.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

fn web_address(url: &str) -> bool {
    url.starts_with("https://") && url.len() <= 400 && !url.bytes().any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
}

fn is_flathub(url: &str) -> bool {
    ["https://dl.flathub.org/", "https://flathub.org/"].iter().any(|p| url.starts_with(p))
}

// ------------------------------------------------------------------------------------- GVariant lesen

/// Ein Stück der Datei.
#[derive(Clone, Copy)]
struct Part<'a> {
    file: &'a std::fs::File,
    start: u64,
    len: u64,
}

impl<'a> Part<'a> {
    fn sub(&self, from: u64, to: u64) -> Option<Part<'a>> {
        (from <= to && to <= self.len).then(|| Part { file: self.file, start: self.start + from, len: to - from })
    }

    fn bytes(&self, max: u64) -> Option<Vec<u8>> {
        if self.len > max {
            return None;
        }
        let mut buffer = vec![0u8; usize::try_from(self.len).ok()?];
        self.file.read_exact_at(&mut buffer, self.start).ok()?;
        Some(buffer)
    }

    /// Breite der Stellenangaben am Ende eines Behälters dieser Größe
    fn width(&self) -> u64 {
        match self.len {
            0..=0xff => 1,
            0x100..=0xffff => 2,
            0x1_0000..=0xffff_ffff => 4,
            _ => 8,
        }
    }

    /// Die Stellenangabe, die bei `at` steht (kleinstes Byte zuerst).
    fn offset(&self, at: u64) -> Option<u64> {
        let raw = self.sub(at, at.checked_add(self.width())?)?.bytes(8)?;
        let value = raw.iter().rev().fold(0u64, |n, b| (n << 8) | u64::from(*b));
        (value <= self.len).then_some(value)
    }
}

fn align8(n: u64) -> u64 {
    n.div_ceil(8) * 8
}

/// Die Angaben einer `.flatpak`-Datei.
struct Bundle<'a> {
    entries: Vec<(String, Part<'a>)>,
    commit: String,
}

impl<'a> Bundle<'a> {
    fn read(file: &'a std::fs::File, len: u64) -> Option<Bundle<'a>> {
        let all = Part { file, start: 0, len };
        let width = all.width();
        // Das Ende des ersten Felds steht ganz hinten, das des zweiten und dritten (Prüfsummen „von“ und „nach“) davor
        let first = all.offset(len.checked_sub(width)?)?;
        let from_end = all.offset(len.checked_sub(width * 2)?)?;
        let to_end = all.offset(len.checked_sub(width * 3)?)?;
        let commit = all.sub(from_end, to_end).filter(|p| p.len == 32).and_then(|p| p.bytes(32)).map(|b| b.iter().map(|x| format!("{x:02x}")).collect()).unwrap_or_default();

        let dict = all.sub(0, first)?;
        let width = dict.width();
        let table = dict.offset(dict.len.checked_sub(width)?)?;
        let count = (dict.len - table) / width;
        if count == 0 || count > MAX_ENTRIES || (dict.len - table) % width != 0 {
            return None;
        }
        let mut entries = Vec::new();
        let mut start = 0;
        for i in 0..count {
            let end = dict.offset(table + i * width)?;
            let entry = dict.sub(start, end)?;
            // {sv}: Schlüssel, dann auf acht Bytes ausgerichtet der Wert, hinten das Ende des Schlüssels
            let values_end = entry.len.checked_sub(entry.width())?;
            let key_end = entry.offset(values_end)?;
            if let Some(key) = entry.sub(0, key_end).and_then(|p| p.bytes(64)) {
                let key = String::from_utf8(key).ok()?;
                entries.push((key.trim_end_matches('\0').to_string(), entry.sub(align8(key_end), values_end)?));
            }
            start = align8(end);
        }
        // So beginnt jede .flatpak-Datei
        (entries.first().map(|(k, _)| k.as_str()) == Some("flatpak")).then_some(Bundle { entries, commit })
    }

    /// Der Wert zu einem Schlüssel, wenn er die Art `kind` hat (`s` oder `ay`).
    fn value(&self, key: &str, kind: &str) -> Option<Vec<u8>> {
        let part = self.entries.iter().find(|(k, _)| k == key)?.1;
        // Variante: der Wert, ein Nullbyte, die Art
        let split = part.len.checked_sub(kind.len() as u64 + 1)?;
        let tail = part.sub(split, part.len)?.bytes(16)?;
        (tail[0] == 0 && &tail[1..] == kind.as_bytes()).then(|| part.sub(0, split).and_then(|p| p.bytes(MAX_VALUE))).flatten()
    }

    fn text(&self, key: &str) -> String {
        self.value(key, "s").and_then(|b| String::from_utf8(b).ok()).map(|t| t.trim_end_matches('\0').to_string()).unwrap_or_default()
    }
}

// ---------------------------------------------------------------------------------------------- Rechte

/// Der Name eines Ordners, wie flatpak ihn in `filesystems` nennt.
fn folder(name: &str) -> String {
    let (base, rest) = name.split_once('/').map_or((name, ""), |(b, r)| (b, r));
    let known = match base {
        "xdg-desktop" => "Schreibtisch",
        "xdg-documents" => "Dokumente",
        "xdg-download" => "Downloads",
        "xdg-music" => "Musik",
        "xdg-pictures" => "Bilder",
        "xdg-public-share" => "Öffentlich",
        "xdg-templates" => "Vorlagen",
        "xdg-videos" => "Videos",
        "xdg-config" => "~/.config",
        "xdg-cache" => "~/.cache",
        "xdg-data" => "~/.local/share",
        "xdg-run" => "Laufzeitordner",
        _ => return tidy(name, 80),
    };
    if rest.is_empty() { known.to_string() } else { format!("{known}/{}", tidy(rest, 60)) }
}

/// Die Rechte aus den Metadaten einer App, das Weitreichendste zuerst.
pub fn rights(metadata: &str) -> Vec<Right> {
    let ini = Ini::parse(metadata);
    let list = |key: &str| -> Vec<String> { ini.get("Context", key).unwrap_or("").split(';').map(str::trim).filter(|s| !s.is_empty() && !s.starts_with('!')).map(str::to_string).collect() };
    let mut out: Vec<Right> = Vec::new();
    let mut add = |level: &str, text: String| {
        if !out.iter().any(|r| r.text == text) {
            out.push(Right { level: level.into(), text });
        }
    };
    let bus = |name: &str| ini.get("Session Bus Policy", name).is_some_and(|v| matches!(v.trim(), "talk" | "own"));

    if bus("org.freedesktop.Flatpak") {
        add("bad", "Darf Programme außerhalb der Sandbox starten – sie schützt dann praktisch nicht mehr".into());
    }
    let (mut read, mut write) = (Vec::new(), Vec::new());
    for entry in list("filesystems") {
        let (name, mode) = match entry.rsplit_once(':') {
            Some((n, m)) if matches!(m, "ro" | "rw" | "create") => (n, m),
            _ => (entry.as_str(), "rw"),
        };
        let only = if mode == "ro" { "Liest" } else { "Liest und ändert" };
        match name {
            "host" | "/" => add("bad", format!("{only} alle deine Dateien und die übrigen Laufwerke")),
            "home" | "~" => add("warn", format!("{only} deinen ganzen persönlichen Ordner")),
            "host-os" | "host-etc" | "host-root" => add("warn", "Liest Dateien des Systems".into()),
            _ => if mode == "ro" { &mut read } else { &mut write }.push(folder(name)),
        }
    }
    if !write.is_empty() {
        add("ok", format!("Liest und ändert: {}", write.join(", ")));
    }
    if !read.is_empty() {
        add("ok", format!("Liest: {}", read.join(", ")));
    }
    let sockets = list("sockets");
    let has = |s: &str| sockets.iter().any(|x| x == s);
    if has("system-bus") || has("session-bus") {
        add("warn", "Spricht ungefiltert mit Diensten des Systems und deiner Sitzung".into());
    }
    let devices = list("devices");
    if devices.iter().any(|d| d == "all") {
        add("warn", "Zugriff auf alle Geräte (Kamera, Mikrofon, USB …)".into());
    } else if devices.iter().any(|d| d == "input" || d == "usb") {
        add("ok", "Zugriff auf Eingabe- oder USB-Geräte".into());
    }
    if has("x11") && !has("wayland") {
        add("warn", "Läuft über X11 – kann Eingaben in anderen X11-Programmen mitlesen".into());
    }
    if list("shared").iter().any(|s| s == "network") {
        add("ok", "Internet und lokales Netz".into());
    }
    if has("pulseaudio") {
        add("ok", "Ton und Mikrofon".into());
    }
    if has("cups") {
        add("ok", "Drucken".into());
    }
    out.sort_by_key(|r| match r.level.as_str() {
        "bad" => 0,
        "warn" => 1,
        _ => 2,
    });
    out
}

// --------------------------------------------------------------------------------------------- Ansehen

/// `org.kde.Platform/x86_64/6.9` → `org.kde.Platform 6.9`
fn runtime_text(text: &str) -> String {
    let parts: Vec<&str> = text.split('/').collect();
    match parts[..] {
        [id, _, branch] if valid_id(id) && valid_branch(branch) => format!("{id} {branch}"),
        _ => String::new(),
    }
}

/// Legt das Icon im Zwischenspeicher ab (nur PNG) und räumt ältere weg.
fn keep_icon(cache: Option<&Path>, sha256: &str, icon: &[u8]) -> String {
    let Some(dir) = cache.map(|c| c.join("flatpak-datei")) else { return String::new() };
    if !icon.starts_with(b"\x89PNG\r\n\x1a\n") || std::fs::create_dir_all(&dir).is_err() {
        return String::new();
    }
    let file = dir.join(format!("{}.png", &sha256[..16.min(sha256.len())]));
    for old in std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| *p != file && p.extension().is_some_and(|e| e == "png")) {
        let _ = std::fs::remove_file(old);
    }
    crate::store::write_atomic(&file, icon).map(|()| file.to_string_lossy().into_owned()).unwrap_or_default()
}

fn read_bundle(file: &std::fs::File, found: &mut FlatpakFile, cache: Option<&Path>) -> Result<(), String> {
    const BROKEN: &str = "Das ist keine vollständige Flatpak-Datei – vielleicht ist der Download abgebrochen.";
    let bundle = Bundle::read(file, found.size).ok_or(BROKEN)?;
    let name = bundle.text("ref");
    let parts: Vec<&str> = name.split('/').collect();
    let (kind, id, arch, branch) = match parts[..] {
        [kind, id, arch, branch] if valid_id(id) && valid_branch(branch) => (kind, id, arch, branch),
        _ => return Err(BROKEN.into()),
    };
    if kind != "app" {
        return Err(format!("{id} ist keine App, sondern eine Laufzeit oder Erweiterung. Die holt flatpak von selbst, wenn eine App sie braucht."));
    }
    if arch != std::env::consts::ARCH {
        return Err(format!("Die Datei ist für {} gebaut, dieser Rechner ist {}.", tidy(arch, 20), std::env::consts::ARCH));
    }
    found.id = id.into();
    found.branch = branch.into();
    found.commit = bundle.commit.clone();
    let metadata = bundle.text("metadata");
    // Die Rechte kommen aus denselben Metadaten, die flatpak beim Installieren gegen den Inhalt prüft
    if Ini::parse(&metadata).get("Application", "name") != Some(id) {
        return Err(BROKEN.into());
    }
    found.runtime = runtime_text(Ini::parse(&metadata).get("Application", "runtime").unwrap_or(""));
    found.rights = rights(&metadata);
    found.rights_known = true;
    found.origin = tidy(&bundle.text("origin"), 400);
    found.signed = bundle.value("gpg-keys", "ay").is_some_and(|k| !k.is_empty());
    let runtime_repo = tidy(&bundle.text("runtime-repo"), 400);
    if !is_flathub(&runtime_repo) {
        found.runtime_repo = runtime_repo;
    }
    if let Some(data) = bundle.value("appdata", "ay").and_then(|gz| crate::software::appdata(&gz)) {
        found.name = tidy(&data.name, 80);
        found.summary = tidy(&data.summary, 200);
        found.version = tidy(&data.version, 40);
        found.license = tidy(&data.license, 80);
    }
    if let Some(icon) = bundle.value("icon-128", "ay").or_else(|| bundle.value("icon-64", "ay")) {
        found.icon = keep_icon(cache, &found.sha256, &icon);
    }
    Ok(())
}

fn read_ref(file: &std::fs::File, found: &mut FlatpakFile) -> Result<(), String> {
    const BROKEN: &str = "Die .flatpakref-Datei ist unvollständig: Es fehlt, welche App von welcher Quelle kommen soll.";
    let text = Part { file, start: 0, len: found.size }.bytes(MAX_REF).and_then(|b| String::from_utf8(b).ok()).ok_or(BROKEN)?;
    let ini = Ini::parse(&text);
    let get = |key: &str| ini.get("Flatpak Ref", key).unwrap_or("").trim().to_string();
    if get("IsRuntime").eq_ignore_ascii_case("true") {
        return Err("Die Datei verweist auf eine Laufzeit oder Erweiterung, nicht auf eine App. Die holt flatpak von selbst, wenn eine App sie braucht.".into());
    }
    found.id = get("Name");
    found.branch = Some(get("Branch")).filter(|b| !b.is_empty()).unwrap_or_else(|| "master".into());
    if !valid_id(&found.id) || !valid_branch(&found.branch) {
        return Err(BROKEN.into());
    }
    found.origin = get("Url");
    if !web_address(&found.origin) {
        return Err("Die Quelle in der .flatpakref-Datei ist keine https-Adresse – so etwas installiert MikOS Cockpit nicht.".into());
    }
    found.signed = !get("GPGKey").is_empty() || is_flathub(&found.origin);
    let runtime_repo = tidy(&get("RuntimeRepo"), 400);
    if !is_flathub(&runtime_repo) {
        found.runtime_repo = runtime_repo;
    }
    let localized = |key: &str| Some(get(&format!("{key}[de]"))).filter(|t| !t.is_empty()).unwrap_or_else(|| get(key));
    // Flathub schreibt „APP from flathub“ in den Titel
    let title = localized("Title");
    found.name = tidy(title.split(" from ").next().unwrap_or(""), 80);
    found.summary = tidy(&localized("Comment"), 200);
    Ok(())
}

/// Sieht eine Datei an. `cache`: Ordner für das Icon.
pub fn inspect(runner: &mut dyn Runner, path: &Path, cache: Option<&Path>) -> Result<FlatpakFile, String> {
    if !path.is_absolute() || !is_flatpak_file(path) {
        return Err("Das ist keine Flatpak-Datei (.flatpak oder .flatpakref).".into());
    }
    // erst nachsehen, dann öffnen: Eine benannte Leitung hielte das Öffnen auf
    let meta = std::fs::metadata(path).map_err(|e| format!("Die Datei lässt sich nicht lesen: {e}"))?;
    if !meta.is_file() || meta.len() == 0 {
        return Err("Das ist keine Datei mit Inhalt.".into());
    }
    let file = std::fs::File::open(path).map_err(|e| format!("Die Datei lässt sich nicht lesen: {e}"))?;
    let mut found = FlatpakFile {
        path: path.to_string_lossy().into_owned(),
        file_name: tidy(&path.file_name().unwrap_or_default().to_string_lossy(), 120),
        size: meta.len(),
        ..FlatpakFile::default()
    };
    // nicht UTF-8: Der Pfad käme beim Werkzeug anders an
    if Path::new(&found.path) != path {
        return Err("Der Name der Datei enthält Zeichen, die sich nicht weitergeben lassen – bitte umbenennen.".into());
    }
    found.sha256 = crate::appimage::sha256(runner, path).ok_or("Die Prüfsumme der Datei ließ sich nicht bilden (sha256sum).")?;
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("flatpakref")) {
        found.kind = "verweis".into();
        read_ref(&file, &mut found)?;
    } else {
        found.kind = "datei".into();
        read_bundle(&file, &mut found, cache)?;
    }
    if found.name.is_empty() {
        found.name = found.id.rsplit('.').next().unwrap_or(&found.id).to_string();
    }
    let args: Vec<String> = ["list", "--app", "--system", "--columns=application,branch,version,origin,active"].iter().map(|s| (*s).to_string()).collect();
    match runner.run("flatpak", &args) {
        Ok(out) if out.code == 0 => {
            for line in out.text.lines() {
                let f: Vec<&str> = line.split('\t').map(str::trim).collect();
                if f.first() == Some(&found.id.as_str()) && f.get(1) == Some(&found.branch.as_str()) {
                    let at = |i: usize| f.get(i).map(|s| tidy(s, 60)).unwrap_or_default();
                    found.installed = true;
                    found.installed_version = at(2);
                    found.installed_origin = at(3);
                    let active = at(4);
                    found.same = active.len() >= 12 && found.commit.starts_with(&active);
                    found.older = !found.same && !found.version.is_empty() && !found.installed_version.is_empty()
                        && crate::system::vercmp(&found.version, &found.installed_version) == std::cmp::Ordering::Less;
                }
            }
        }
        Ok(_) => {}
        Err(_) => return Err("flatpak ist nicht installiert – ohne lässt sich die Datei nicht installieren.".into()),
    }
    Ok(found)
}

impl FlatpakFile {
    /// Woher künftige Fassungen kommen, in einem Satz.
    pub fn updates(&self) -> String {
        if self.installed && !self.installed_origin.is_empty() && !self.installed_origin.ends_with("-origin") {
            // so beobachtet (Probe vom 22.12.2026): flatpak behält die Quelle der installierten App
            return format!("Updates kommen weiter aus der Quelle „{}“ – das nächste ersetzt die Fassung aus der Datei.", self.installed_origin);
        }
        if self.origin.is_empty() {
            return "Keine Updates: Die Datei nennt keine Quelle. Eine neuere Fassung installierst du wieder aus einer Datei.".into();
        }
        let host = self.origin.split("://").nth(1).unwrap_or(&self.origin).split('/').next().unwrap_or("").to_string();
        format!("Updates kommen mit den übrigen Flatpaks, aus der Quelle {host}{}.", if self.signed { "" } else { " (ohne Signatur – flatpak kann sie nicht prüfen)" })
    }

    /// Was das Installieren tun würde.
    pub fn plan(&self) -> Result<Plan, String> {
        if self.same {
            return Err(format!("Genau diese Fassung von {} ist schon installiert.", self.name));
        }
        let mut lines = vec![if self.kind == "verweis" {
            format!("{} aus der Quelle {} installieren (für alle Benutzer)", self.id, self.origin)
        } else {
            format!("{} aus {} installieren (für alle Benutzer)", self.id, self.file_name)
        }];
        if !self.runtime.is_empty() {
            lines.push(format!("die Laufzeit {} dazuholen, wenn sie fehlt – das kann über ein Gigabyte sein", self.runtime));
        }
        if !self.runtime_repo.is_empty() {
            lines.push(format!("die Quelle {} für die Laufzeit eintragen", self.runtime_repo));
        }
        Ok(Plan {
            title: if self.installed { format!("{} ersetzen?", self.name) } else { format!("{} installieren?", self.name) },
            lines,
            note: "Deine Daten der App bleiben beim Ersetzen und Entfernen erhalten.".into(),
            confirm: if self.installed { "Ersetzen".into() } else { "Installieren".into() },
            done: format!("{} ist installiert.", self.name),
            args: vec!["software-datei".into(), self.path.clone(), self.sha256.clone(), self.id.clone()],
        })
    }

    /// Als Text (`mikos-cockpit --flatpak-datei DATEI`).
    pub fn text(&self) -> String {
        let mut out = vec![
            format!("App:             {} ({}, Zweig {})", self.name, self.id, self.branch),
            format!("Fassung:         {}", if self.version.is_empty() { "nicht genannt" } else { &self.version }),
        ];
        if !self.summary.is_empty() {
            out.push(format!("Beschreibung:    {}", self.summary));
        }
        if !self.runtime.is_empty() {
            out.push(format!("Laufzeit:        {}", self.runtime));
        }
        out.push(format!("Prüfsumme:       {}", self.sha256));
        out.push(format!("Updates:         {}", self.updates()));
        if self.installed {
            out.push(format!(
                "Installiert:     {}{}",
                if self.installed_version.is_empty() { "ja" } else { &self.installed_version },
                if self.same { " – genau diese Fassung" } else if self.older { " – neuer als die Datei" } else { "" }
            ));
        }
        for r in &self.rights {
            out.push(format!("Recht:           {}{}", r.text, if r.level == "ok" { "" } else { "  (!)" }));
        }
        if !self.rights_known {
            out.push("Recht:           nennt der Verweis nicht".into());
        }
        out.join("\n")
    }
}

/// Der Ordner für das Icon: der Zwischenspeicher der App.
pub fn cache_dir() -> Option<PathBuf> {
    crate::software::cache_dir().and_then(|d| d.parent().map(Path::to_path_buf))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Output;

    // von flatpak 1.18.6 erzeugt (Probe vom 22.12.2026): dieselbe App ohne und mit Quelle für Updates
    const PLAIN: &[u8] = include_bytes!("../../testdata/flatpak/probe.flatpak");
    const SOURCED: &[u8] = include_bytes!("../../testdata/flatpak/probe-mit-quelle.flatpak");

    /// `flatpak list` und `sha256sum`; `None`: flatpak ist nicht da
    struct Fake(Option<String>);
    impl Runner for Fake {
        fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
            match program {
                "sha256sum" => Ok(Output { code: 0, text: format!("{}  {}\n", "ab".repeat(32), args[1]) }),
                "flatpak" => self.0.clone().map(|text| Output { code: 0, text }).ok_or_else(|| "nicht installiert".to_string()),
                _ => Err(program.to_string()),
            }
        }
    }

    fn put(name: &str, content: &[u8]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mikos-flatpak-datei-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(name);
        std::fs::write(&file, content).unwrap();
        file
    }

    #[test]
    fn datei_ansehen() {
        let file = put("ansehen.flatpak", PLAIN);
        let cache = file.parent().unwrap().join("cache");
        let f = inspect(&mut Fake(Some(String::new())), &file, Some(&cache)).unwrap();
        assert_eq!((f.id.as_str(), f.branch.as_str(), f.name.as_str(), f.summary.as_str(), f.version.as_str()), ("org.mikos.Probe", "stable", "Probe-Anwendung", "Eine Probe", "1.0"));
        assert_eq!((f.runtime.as_str(), f.origin.as_str(), f.runtime_repo.as_str(), f.license.as_str()), ("org.mikos.ProbeLaufzeit 1", "", "", "MIT"));
        assert_eq!(f.commit, "7fd1c629f7351e5be1ce61369e4cf56021ace9b52f8f8647e067bca5a813c5d7");
        assert!(std::fs::read(&f.icon).unwrap().starts_with(b"\x89PNG"), "{}", f.icon);
        assert_eq!(
            f.rights.iter().map(|r| (r.level.as_str(), r.text.as_str())).collect::<Vec<_>>(),
            [("warn", "Liest und ändert deinen ganzen persönlichen Ordner"), ("ok", "Liest: Downloads"), ("ok", "Internet und lokales Netz"), ("ok", "Ton und Mikrofon")]
        );
        assert!(!f.installed && f.updates().starts_with("Keine Updates"));
        let plan = f.plan().unwrap();
        assert_eq!((plan.title.as_str(), plan.confirm.as_str()), ("Probe-Anwendung installieren?", "Installieren"));
        assert_eq!(plan.args, ["software-datei", &f.path, &"ab".repeat(32), "org.mikos.Probe"]);
        // mit Quelle: Adresse der Updates und der Laufzeit, ohne Schlüssel
        let f = inspect(&mut Fake(Some(String::new())), &put("quelle.flatpak", SOURCED), None).unwrap();
        assert_eq!((f.origin.as_str(), f.runtime_repo.as_str(), f.signed, f.icon.as_str()), ("file:///probe/repo", "file:///probe/laufzeit.flatpakrepo", false, ""));
        assert!(f.updates().contains("ohne Signatur"));
        assert!(f.plan().unwrap().lines.iter().any(|l| l.contains("laufzeit.flatpakrepo")));
    }

    #[test]
    fn schon_installiert() {
        let file = put("installiert.flatpak", PLAIN);
        let look = |line: &str| inspect(&mut Fake(Some(format!("org.andere.App\tstable\t9\tflathub\tffffffffffff\n{line}\n"))), &file, None).unwrap();
        let f = look("org.mikos.Probe\tstable\t1.0\tprobe-origin\t7fd1c629f735");
        assert!(f.installed && f.same && !f.older && f.plan().unwrap_err().contains("schon installiert"));
        // von Flathub installiert und dort neuer: ersetzen geht, Updates kommen weiter von dort
        let f = look("org.mikos.Probe\tstable\t2.0\tflathub\t000000000000");
        assert!(f.installed && !f.same && f.older);
        assert_eq!(f.plan().unwrap().title, "Probe-Anwendung ersetzen?");
        assert!(f.updates().contains("„flathub“"));
        // ein anderer Zweig ist eine andere Installation
        assert!(!look("org.mikos.Probe\tbeta\t2.0\tflathub\t000000000000").installed);
        assert!(inspect(&mut Fake(None), &file, None).unwrap_err().contains("flatpak ist nicht installiert"));
    }

    #[test]
    fn beschaedigte_dateien_ohne_absturz() {
        // an jeder Stelle abgeschnitten, und jedes Byte der Stellenangaben verändert: ablehnen oder lesen, nie abstürzen
        for n in (1..PLAIN.len()).step_by(37).chain(PLAIN.len() - 40..PLAIN.len()) {
            let _ = inspect(&mut Fake(Some(String::new())), &put("kurz.flatpak", &PLAIN[..n]), None);
        }
        for at in (0..PLAIN.len()).step_by(53).chain(3050..3115).chain(PLAIN.len() - 12..PLAIN.len()) {
            for value in [0u8, 0x7f, 0xff] {
                let mut bytes = PLAIN.to_vec();
                bytes[at] = value;
                let _ = inspect(&mut Fake(Some(String::new())), &put("kaputt.flatpak", &bytes), None);
            }
        }
        for text in [&b"Hallo"[..], b"\0", &[0xff; 300]] {
            assert!(inspect(&mut Fake(Some(String::new())), &put("text.flatpak", text), None).is_err());
        }
        assert!(inspect(&mut Fake(Some(String::new())), &put("app.zip", PLAIN), None).is_err());
        assert!(inspect(&mut Fake(Some(String::new())), Path::new("rel.flatpak"), None).is_err());
        assert!(inspect(&mut Fake(Some(String::new())), Path::new("/gibt/es/nicht.flatpak"), None).is_err());
    }

    #[test]
    fn verweise() {
        let look = |text: &str| inspect(&mut Fake(Some(String::new())), &put("v.flatpakref", text.as_bytes()), None);
        let f = look("[Flatpak Ref]\nName=org.gimp.GIMP\nBranch=stable\nTitle=org.gimp.GIMP from flathub\nUrl=https://dl.flathub.org/repo/\nRuntimeRepo=https://dl.flathub.org/repo/flathub.flatpakrepo\nIsRuntime=false\n").unwrap();
        assert_eq!((f.kind.as_str(), f.name.as_str(), f.signed, f.runtime_repo.as_str(), f.rights_known), ("verweis", "org.gimp.GIMP", true, "", false));
        assert!(f.updates().contains("dl.flathub.org") && !f.updates().contains("Signatur"));
        let f = look("[Flatpak Ref]\nName=org.beispiel.App\nTitle=Beispiel\nComment=Test\nUrl=https://beispiel.example/repo\nRuntimeRepo=https://beispiel.example/x.flatpakrepo\n").unwrap();
        assert_eq!((f.branch.as_str(), f.name.as_str(), f.signed), ("master", "Beispiel", false));
        assert!(f.plan().unwrap().lines.iter().any(|l| l.contains("beispiel.example/x.flatpakrepo")));
        for bad in [
            "",
            "[Flatpak Ref]\nName=org.a.B\nUrl=http://unsicher.example/repo\n",
            "[Flatpak Ref]\nName=org.a.B\nUrl=file:///tmp/repo\n",
            "[Flatpak Ref]\nName=--option\nUrl=https://a.example/\n",
            "[Flatpak Ref]\nName=org.a.B\nBranch=../x\nUrl=https://a.example/\n",
            "[Flatpak Ref]\nName=org.a.B\nIsRuntime=true\nUrl=https://a.example/\n",
        ] {
            assert!(look(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn rechte_in_worten() {
        let r = rights("[Context]\nshared=ipc;\nsockets=x11;session-bus;!pulseaudio;\ndevices=all;\nfilesystems=host:ro;xdg-documents/Pläne;/mnt/daten:ro;!home;\n\n[Session Bus Policy]\norg.freedesktop.Flatpak=talk\norg.freedesktop.Notifications=talk\n");
        assert_eq!(
            r.iter().map(|r| (r.level.as_str(), r.text.as_str())).collect::<Vec<_>>(),
            [
                ("bad", "Darf Programme außerhalb der Sandbox starten – sie schützt dann praktisch nicht mehr"),
                ("bad", "Liest alle deine Dateien und die übrigen Laufwerke"),
                ("warn", "Spricht ungefiltert mit Diensten des Systems und deiner Sitzung"),
                ("warn", "Zugriff auf alle Geräte (Kamera, Mikrofon, USB …)"),
                ("warn", "Läuft über X11 – kann Eingaben in anderen X11-Programmen mitlesen"),
                ("ok", "Liest und ändert: Dokumente/Pläne"),
                ("ok", "Liest: /mnt/daten"),
            ]
        );
        assert!(rights("").is_empty());
    }
}
