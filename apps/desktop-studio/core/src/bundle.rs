//! Themes samt Dateien: ein Archiv (`.tar.gz`) mit der Theme-Datei und den Bestandteilen, die
//! sich gefahrlos weitergeben lassen – Farbschema, Plasma-Stil, Icons, Mauszeiger, Kvantum- und
//! GTK-Theme, Aurorae-Fensterrahmen. Nicht dabei, nur beim Namen genannt: das Globale Design (es
//! enthält Programmcode in QML), der Anwendungsstil und Fensterrahmen, die Programmteile sind.
//!
//! Aufbau des Archivs:
//!
//! ```text
//! theme.json                                  die Theme-Datei (wie beim Export ohne Dateien)
//! share/color-schemes/<Name>.colors           → ~/.local/share/color-schemes
//! share/plasma/desktoptheme/<Name>/           → ~/.local/share/plasma/desktoptheme
//! share/icons/<Name>/                         → ~/.local/share/icons (Icons und Mauszeiger)
//! share/themes/<Name>/                        → ~/.local/share/themes (GTK)
//! share/aurorae/themes/<Name>/                → ~/.local/share/aurorae/themes
//! config/Kvantum/<Ordner>/<Name>.{kvconfig,svg} → ~/.config/Kvantum
//! ```
//!
//! Verknüpfungen bleiben, wenn sie innerhalb ihres Bestandteils bleiben; zeigen sie hinaus (Colloid
//! verweist in den dunklen Icons auf die hellen), kommt der Inhalt ins Archiv. Beim Import wird
//! das Archiv erst geprüft (nur Dateien, Ordner und solche Verknüpfungen, nur die Orte oben,
//! höchstens 1 GB entpackt), dann in einen leeren Ordner entpackt, noch einmal geprüft und erst
//! danach eingerichtet. Was es beim Benutzer schon gibt, wird nicht ersetzt.

use std::collections::{BTreeMap, HashSet};
use std::path::{Component, Path, PathBuf};

use crate::run::Runner;
use crate::{theme, Defaults, Env};

/// Name der Theme-Datei im Archiv.
const THEME_JSON: &str = "theme.json";
/// Höchstens so viele Bytes entpackt …
const MAX_BYTES: u64 = 1_000_000_000;
/// … und so viele Einträge.
const MAX_ENTRIES: usize = 200_000;
/// Höchstens so tief wird beim Kopieren verknüpften Ordnern gefolgt.
const MAX_DEPTH: usize = 16;
/// Höchstens so groß darf das Archiv selbst sein …
const MAX_ARCHIVE_BYTES: u64 = 500_000_000;
/// … und so lange (Sekunden) darf `tar` zum Lesen und zum Entpacken brauchen.
const TAR_SECONDS: &str = "300";

/// Ist das (dem Namen nach) ein Archiv samt Dateien?
pub fn is_bundle(path: &Path) -> bool {
    let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    name.ends_with(".tar.gz") || name.ends_with(".tgz")
}

/// Die Orte im Archiv und wohin sie beim Import kommen. `per_file`: Einzelne Dateien sind die
/// Einheit (Kvantum: ein Ordner enthält oft mehrere Themes), sonst die Einträge der ersten Ebene.
fn places(env: &Env) -> Vec<(&'static str, PathBuf, bool)> {
    let data = &env.data_home;
    vec![
        ("share/color-schemes", data.join("color-schemes"), false),
        ("share/plasma/desktoptheme", data.join("plasma/desktoptheme"), false),
        ("share/icons", data.join("icons"), false),
        ("share/themes", data.join("themes"), false),
        ("share/aurorae/themes", data.join("aurorae/themes"), false),
        ("config/Kvantum", env.config_home.join("Kvantum"), true),
    ]
}

/// Ein Bestandteil, der ins Archiv kommt: Bezeichnung, Quelle, Ziel im Archiv.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub label: String,
    pub source: PathBuf,
    pub target: String,
}

/// Was von diesen Einstellungen ins Archiv kommt, und was nur beim Namen genannt wird (mit Grund).
pub fn parts(env: &Env, components: &BTreeMap<String, String>) -> (Vec<Part>, Vec<String>) {
    let labels = crate::overview::setting_labels();
    let label = |id: &str, v: &str| format!("{} „{v}“", labels.iter().find(|(i, _)| *i == id).map_or(id, |(_, l)| *l));
    let plain = |v: &str| !v.is_empty() && !v.starts_with(['.', '-']) && !v.contains(['/', '\\']) && !v.chars().any(char::is_control);
    let (mut out, mut left) = (Vec::new(), Vec::new());
    let push = |out: &mut Vec<Part>, label: String, source: Option<PathBuf>, target: String| {
        if let Some(source) = source {
            if !out.iter().any(|p: &Part| p.target == target) {
                out.push(Part { label, source, target });
            }
        }
    };
    for (id, v) in components {
        let v = v.as_str();
        match id.as_str() {
            "color-scheme" if plain(v) => push(&mut out, label(id, v), theme::find_in_data(env, &format!("color-schemes/{v}.colors")),
                                               format!("share/color-schemes/{v}.colors")),
            "plasma-theme" if v == "default" => {}
            "plasma-theme" if plain(v) => push(&mut out, label(id, v), theme::find_in_data(env, &format!("plasma/desktoptheme/{v}")),
                                               format!("share/plasma/desktoptheme/{v}")),
            "icons" | "cursor" if plain(v) => push(&mut out, label(id, v), theme::find_in_data(env, &format!("icons/{v}")),
                                                    format!("share/icons/{v}")),
            "gtk-theme" if plain(v) => {
                let found = theme::find_in_data(env, &format!("themes/{v}")).or_else(|| Some(env.home.join(".themes").join(v)).filter(|p| p.is_dir()));
                push(&mut out, label(id, v), found, format!("share/themes/{v}"));
            }
            "kvantum" if plain(v) => {
                let mut roots = vec![env.config_home.join("Kvantum")];
                roots.extend(theme::data_roots(env).into_iter().map(|d| d.join("Kvantum")));
                let dir = roots.iter().find_map(|root| {
                    std::fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path()).find(|d| d.join(format!("{v}.kvconfig")).is_file())
                });
                if let Some(dir) = dir {
                    let folder = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    for ext in ["kvconfig", "svg"] {
                        let file = dir.join(format!("{v}.{ext}"));
                        if file.is_file() {
                            push(&mut out, label(id, v), Some(file), format!("config/Kvantum/{folder}/{v}.{ext}"));
                        }
                    }
                }
            }
            "decoration" => match v.split_once("__aurorae__svg__").map(|(_, t)| t.split(['/', ' ']).next().unwrap_or("")) {
                Some(t) if plain(t) => push(&mut out, label(id, v), theme::find_in_data(env, &format!("aurorae/themes/{t}")),
                                            format!("share/aurorae/themes/{t}")),
                _ => left.push(format!("{} (ein Programmteil, nur der Name)", label(id, v))),
            },
            "look-and-feel" => left.push(format!("{} (enthält Programmcode, nur der Name)", label(id, v))),
            "widget-style" => left.push(format!("{} (ein Programmteil, nur der Name)", label(id, v))),
            _ => {}
        }
    }
    (out, left)
}

/// Pfad ohne `.` und `..`, rein nach den Namen (ohne das Dateisystem zu fragen).
fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

/// Kopiert einen Bestandteil. Verknüpfungen innerhalb von `root` bleiben Verknüpfungen; solche,
/// die hinauszeigen oder absolut sind, werden durch ihren Inhalt ersetzt – aber nur, wenn ihr Ziel
/// in `allowed` liegt (dem Ordner, in dem der Bestandteil liegt, etwa `/usr/share/icons`). So
/// gerät über eine Verknüpfung nichts anderes aus dem Benutzerordner ins Archiv.
fn copy_part(from: &Path, to: &Path, root: &Path, allowed: &Path, depth: usize, seen: &mut HashSet<PathBuf>,
             stats: &mut (u64, usize)) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("{}: {e}", from.display());
    if depth > MAX_DEPTH || stats.0 > MAX_BYTES || stats.1 > MAX_ENTRIES {
        return Err("Der Bestandteil ist zu groß oder zu tief verschachtelt.".to_string());
    }
    let meta = std::fs::symlink_metadata(from).map_err(fail)?;
    stats.1 += 1;
    if meta.file_type().is_symlink() {
        let link = std::fs::read_link(from).map_err(fail)?;
        let inside = link.is_relative() && lexical(&from.parent().unwrap_or(root).join(&link)).starts_with(root);
        if inside {
            std::os::unix::fs::symlink(&link, to).map_err(fail)?;
            return Ok(());
        }
        // hinaus: den Inhalt nehmen (verwaiste und zu weit hinauszeigende Verknüpfungen bleiben weg)
        let Ok(real) = std::fs::canonicalize(from) else { return Ok(()) };
        if !real.starts_with(allowed) || !seen.insert(real.clone()) {
            return Ok(());
        }
        return copy_part(&real, to, &real, allowed, depth + 1, seen, stats);
    }
    if meta.is_dir() {
        std::fs::create_dir_all(to).map_err(fail)?;
        let mut children: Vec<_> = std::fs::read_dir(from).map_err(fail)?.flatten().map(|e| e.path()).collect();
        children.sort();
        for child in children {
            let name = child.file_name().unwrap_or_default().to_os_string();
            copy_part(&child, &to.join(name), root, allowed, depth + 1, seen, stats)?;
        }
        return Ok(());
    }
    if meta.is_file() {
        stats.0 += meta.len();
        std::fs::copy(from, to).map_err(fail)?;
    }
    Ok(())
}

fn size_text(bytes: u64) -> String {
    match bytes {
        b if b >= 1_000_000 => format!("{:.1} MB", b as f64 / 1_000_000.0).replace('.', ","),
        b => format!("{} KB", b.div_ceil(1000)),
    }
}

/// Exportiert ein Theme samt Dateien als Archiv. Gibt den Pfad des Archivs und eine Zusammenfassung zurück.
pub fn export(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>, id: &str, target: &Path, now: u64)
              -> Result<(PathBuf, String), String> {
    let name = target.file_name().ok_or("Kein Dateiname angegeben.")?.to_string_lossy().into_owned();
    let target = if is_bundle(target) { target.to_path_buf() } else { target.with_file_name(format!("{name}.tar.gz")) };
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let staging = env.data_home.join("desktop-studio").join(format!(".export-{}-{now}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staging);
    let result = (|| {
        std::fs::create_dir_all(&staging).map_err(|e| format!("{}: {e}", staging.display()))?;
        let json = theme::export(env, defaults, id, &staging.join(THEME_JSON), now)?;
        let file: theme::ThemeFile = serde_json::from_str(&std::fs::read_to_string(&json).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        let (parts, left) = parts(env, &file.components);
        let mut stats = (0u64, 0usize);
        let mut labels: Vec<String> = Vec::new();
        for part in &parts {
            let to = staging.join(&part.target);
            if let Some(dir) = to.parent() {
                std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            let mut seen = HashSet::new();
            let allowed = part.source.parent().and_then(|p| std::fs::canonicalize(p).ok()).unwrap_or_default();
            copy_part(&part.source, &to, &part.source, &allowed, 0, &mut seen, &mut stats)?;
            if !labels.contains(&part.label) {
                labels.push(part.label.clone());
            }
        }
        let args: Vec<String> = ["-czf", &target.to_string_lossy(), "-C", &staging.to_string_lossy(), "."].iter().map(|a| a.to_string()).collect();
        match runner.run("tar", &args) {
            Err(e) => return Err(format!("Das Archiv ließ sich nicht packen: {e}")),
            Ok(out) if out.code != 0 => return Err(format!("Das Archiv ließ sich nicht packen: {}", out.text.lines().last().unwrap_or("").trim())),
            Ok(_) => {}
        }
        let mut text = format!("Exportiert nach {} – samt Dateien ({} entpackt)", target.display(), size_text(stats.0));
        if !labels.is_empty() {
            text.push_str(&format!(": {}", labels.join(", ")));
        }
        text.push('.');
        if !left.is_empty() {
            text.push_str(&format!(" Nur beim Namen genannt: {}.", left.join(", ")));
        }
        Ok((target.clone(), text))
    })();
    let _ = std::fs::remove_dir_all(&staging);
    result
}

/// Ist ein Name im Archiv erlaubt? (`./` vorne ist schon entfernt.)
fn allowed_name(name: &str, env: &Env) -> bool {
    let path = Path::new(name);
    if name.is_empty() || name == "." || path.is_absolute() || path.components().any(|c| !matches!(c, Component::Normal(_))) {
        return name.is_empty() || name == ".";
    }
    if name == THEME_JSON {
        return true;
    }
    let trimmed = name.trim_end_matches('/');
    places(env).iter().any(|(prefix, _, _)| {
        trimmed == *prefix || trimmed.starts_with(&format!("{prefix}/")) || prefix.starts_with(&format!("{trimmed}/"))
    })
}

/// Bleibt eine Verknüpfung an dieser Stelle (Name im Archiv) mit diesem Ziel in ihrem Bestandteil
/// (Ort plus ein Name, etwa `share/icons/X`)?
fn link_ok(rel: &str, target: &Path, env: &Env) -> bool {
    let Some(depth) = places(env).iter().find(|(p, _, _)| rel.starts_with(&format!("{p}/"))).map(|(p, _, _)| p.split('/').count() + 1) else {
        return false;
    };
    let unit: PathBuf = Path::new(rel).components().take(depth).collect();
    let resolved = lexical(&Path::new(rel).parent().unwrap_or(Path::new("")).join(target));
    target.is_relative() && Path::new(rel).components().count() > depth && resolved.starts_with(&unit)
        && !target.components().any(|c| matches!(c, Component::RootDir | Component::Prefix(_)))
}

/// Prüft das Verzeichnis eines Archivs (`tar -tvzf`, Schreibweise von GNU tar). Gibt die Zahl der
/// Einträge und die Größe entpackt zurück.
fn check_listing(text: &str, env: &Env) -> Result<(usize, u64), String> {
    let (mut entries, mut bytes) = (0usize, 0u64);
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        // Felder: Rechte, Besitzer, Größe, Datum, Uhrzeit, dann der Name (darf Leerzeichen enthalten)
        let mut rest = line;
        let mut fields = Vec::new();
        for _ in 0..5 {
            rest = rest.trim_start();
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            fields.push(&rest[..end]);
            rest = &rest[end..];
        }
        let raw = rest.strip_prefix(' ').unwrap_or(rest);
        let (mode, size) = (fields[0], fields[2]);
        let size: u64 = size.parse().map_err(|_| "Das Archiv lässt sich nicht lesen.".to_string())?;
        if raw.is_empty() {
            return Err("Das Archiv lässt sich nicht lesen.".to_string());
        }
        let kind = mode.chars().next().unwrap_or('?');
        let (name, link) = match kind {
            'l' => match raw.split_once(" -> ") {
                Some((n, t)) => (n, Some(t)),
                None => return Err("Das Archiv lässt sich nicht lesen.".to_string()),
            },
            '-' | 'd' => (raw, None),
            _ => return Err("Das Archiv enthält Einträge, die kein Theme braucht (Gerätedateien oder feste Verknüpfungen).".to_string()),
        };
        let name = name.strip_prefix("./").unwrap_or(name);
        if !allowed_name(name, env) {
            return Err(format!("Das Archiv enthält „{name}“ – das gehört nicht zu einem Theme von Desktop Studio."));
        }
        if let Some(target) = link {
            if !link_ok(name, Path::new(target), env) {
                return Err(format!("Das Archiv enthält eine Verknüpfung, die aus ihrem Bestandteil hinauszeigt („{name}“)."));
            }
        }
        entries += 1;
        bytes += size;
        if entries > MAX_ENTRIES || bytes > MAX_BYTES {
            return Err("Das Archiv ist zu groß (höchstens 1 GB entpackt).".to_string());
        }
    }
    Ok((entries, bytes))
}

/// Prüft den entpackten Inhalt: nur erlaubte Orte, nur Dateien, Ordner und Verknüpfungen, die in
/// ihrem Bestandteil bleiben.
fn check_tree(root: &Path, dir: &Path, env: &Env) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let path = entry.path();
        let rel = path.strip_prefix(root).map_err(|e| e.to_string())?.to_string_lossy().into_owned();
        if !allowed_name(&rel, env) {
            return Err(format!("Das Archiv enthält „{rel}“ – das gehört nicht zu einem Theme von Desktop Studio."));
        }
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_symlink() {
            let link = std::fs::read_link(&path).map_err(|e| e.to_string())?;
            if !link_ok(&rel, &link, env) {
                return Err(format!("Das Archiv enthält eine Verknüpfung, die aus ihrem Bestandteil hinauszeigt („{rel}“)."));
            }
        } else if kind.is_dir() {
            check_tree(root, &path, env)?;
        } else if !kind.is_file() {
            return Err(format!("Das Archiv enthält „{rel}“, das keine gewöhnliche Datei ist."));
        }
    }
    Ok(())
}

/// Rechte im entpackten Inhalt vereinheitlichen: Ordner `rwxr-xr-x`, Dateien `rw-r--r--` (ein Theme
/// braucht keine ausführbaren Dateien und keine Schreibrechte für andere). Verknüpfungen bleiben.
fn normalize_permissions(dir: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_symlink() {
            continue;
        }
        let mode = if kind.is_dir() { 0o755 } else { 0o644 };
        std::fs::set_permissions(entry.path(), std::fs::Permissions::from_mode(mode)).map_err(|e| e.to_string())?;
        if kind.is_dir() {
            normalize_permissions(&entry.path())?;
        }
    }
    Ok(())
}

/// `tar` mit Zeitgrenze (Archive, die sich beim Entpacken aufblähen, sollen nicht ewig laufen).
fn tar(runner: &mut dyn Runner, args: &[&str]) -> Result<crate::run::Output, String> {
    let mut call = vec![TAR_SECONDS.to_string(), "tar".to_string()];
    call.extend(args.iter().map(|a| (*a).to_string()));
    runner.run("timeout", &call)
}

/// Importiert ein Archiv samt Dateien. Gibt Kennung und Namen des Themes und eine Zusammenfassung zurück.
pub fn import(runner: &mut dyn Runner, env: &Env, source: &Path, now: u64) -> Result<(String, String, String), String> {
    let src = source.to_string_lossy().into_owned();
    let size = std::fs::metadata(source).map_err(|e| format!("{}: {e}", source.display()))?.len();
    if size > MAX_ARCHIVE_BYTES {
        return Err("Das Archiv ist zu groß (höchstens 500 MB).".to_string());
    }
    let listing = match tar(runner, &["-tvzf", &src]) {
        Err(e) => return Err(format!("Das Archiv lässt sich nicht lesen: {e}")),
        Ok(out) if out.code != 0 => return Err("Das ist kein Archiv eines Themes (tar kann es nicht lesen).".to_string()),
        Ok(out) => out.text,
    };
    check_listing(&listing, env)?;
    let staging = env.data_home.join("desktop-studio").join(format!(".import-{}-{now}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staging);
    let result = (|| {
        std::fs::create_dir_all(&staging).map_err(|e| format!("{}: {e}", staging.display()))?;
        match tar(runner, &["-xzf", &src, "-C", &staging.to_string_lossy(), "--no-same-owner", "--no-same-permissions"]) {
            Ok(out) if out.code == 0 => {}
            _ => return Err("Das Archiv ließ sich nicht entpacken.".to_string()),
        }
        check_tree(&staging, &staging, env)?;
        normalize_permissions(&staging)?;
        if !staging.join(THEME_JSON).is_file() {
            return Err("Im Archiv fehlt die Theme-Datei (theme.json).".to_string());
        }
        // erst prüfen, ob die Theme-Datei taugt, dann einrichten
        let file: theme::ThemeFile = serde_json::from_str(&std::fs::read_to_string(staging.join(THEME_JSON)).map_err(|e| e.to_string())?)
            .map_err(|_| "Die Theme-Datei im Archiv ist unbrauchbar.".to_string())?;
        theme::validate(file)?;
        let (mut added, mut kept) = (Vec::new(), Vec::new());
        for (prefix, dest_root, per_file) in places(env) {
            let base = staging.join(prefix);
            if !base.is_dir() {
                continue;
            }
            let mut units: Vec<(PathBuf, PathBuf)> = Vec::new();
            for item in std::fs::read_dir(&base).map_err(|e| e.to_string())?.flatten() {
                if per_file && item.path().is_dir() {
                    for f in std::fs::read_dir(item.path()).map_err(|e| e.to_string())?.flatten() {
                        units.push((f.path(), dest_root.join(item.file_name()).join(f.file_name())));
                    }
                } else {
                    units.push((item.path(), dest_root.join(item.file_name())));
                }
            }
            units.sort();
            for (from, to) in units {
                let shown = to.strip_prefix(&env.home).map(|p| format!("~/{}", p.display())).unwrap_or_else(|_| to.display().to_string());
                if std::fs::symlink_metadata(&to).is_ok() {
                    kept.push(shown);
                    continue;
                }
                if let Some(dir) = to.parent() {
                    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
                }
                std::fs::rename(&from, &to).or_else(|_| {
                    let mut seen = HashSet::new();
                    copy_part(&from, &to, &from, &from, 0, &mut seen, &mut (0, 0))
                })?;
                added.push(shown);
            }
        }
        let (id, name) = theme::import(env, &staging.join(THEME_JSON), now)?;
        let mut text = format!("„{name}“ ist importiert und steht unter den eigenen Themes.");
        if !added.is_empty() {
            text.push_str(&format!(" Eingerichtet: {}.", added.join(", ")));
        }
        if !kept.is_empty() {
            text.push_str(&format!(" Schon vorhanden und nicht ersetzt: {}.", kept.join(", ")));
        }
        Ok((id, name, text))
    })();
    let _ = std::fs::remove_dir_all(&staging);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::SystemRunner;
    use std::fs;

    /// Ein System mit Bestandteilen eines Themes; die dunklen Icons verweisen (wie Colloid) auf die hellen.
    fn system(name: &str) -> (Env, PathBuf) {
        let root = std::env::temp_dir().join(format!("desktop-studio-bundle-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home/anna/.config");
        let share = root.join("usr/share");
        fs::create_dir_all(&config).unwrap();
        let mut env = Env::with_dirs(config.clone(), Vec::new(), root.join("defaults.conf"), root.join("os-release"));
        env.data_dirs = vec![share.clone()];
        let write = |rel: &str, text: &str| {
            let p = share.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        };
        write("color-schemes/Nacht.colors", "[Colors:Window]\nBackgroundNormal=1,2,3\n");
        write("plasma/desktoptheme/Frost/metadata.json", "{}");
        write("icons/Eis-Hell/index.theme", "[Icon Theme]\n");
        write("icons/Eis-Hell/apps/scalable/a.svg", "<svg/>");
        write("icons/Eis/index.theme", "[Icon Theme]\n");
        write("icons/Eis/places/16/folder.svg", "<svg/>");
        fs::create_dir_all(share.join("icons/Eis/apps")).unwrap();
        std::os::unix::fs::symlink("../../Eis-Hell/apps/scalable", share.join("icons/Eis/apps/scalable")).unwrap();
        std::os::unix::fs::symlink("places", share.join("icons/Eis/places@2x")).unwrap();
        // eine Verknüpfung aus dem Icon-Theme in den Benutzerordner darf nicht ins Archiv führen
        fs::create_dir_all(root.join("home/anna/.ssh")).unwrap();
        fs::write(root.join("home/anna/.ssh/id_ed25519"), "GEHEIM").unwrap();
        std::os::unix::fs::symlink(root.join("home/anna/.ssh/id_ed25519"), share.join("icons/Eis/geheim.svg")).unwrap();
        write("Kvantum/Frost/FrostDark.kvconfig", "[GeneralColors]\n");
        write("Kvantum/Frost/FrostDark.svg", "<svg/>");
        write("Kvantum/Frost/Frost.kvconfig", "nicht dabei");
        write("plasma/look-and-feel/org.beispiel/contents/ui/x.qml", "code");
        fs::write(config.join("kdeglobals"), "[General]\nColorScheme=Nacht\n[Icons]\nTheme=Eis\n[KDE]\nLookAndFeelPackage=org.beispiel\nwidgetStyle=kvantum\n").unwrap();
        fs::write(config.join("plasmarc"), "[Theme]\nname=Frost\n").unwrap();
        fs::create_dir_all(config.join("Kvantum")).unwrap();
        fs::write(config.join("Kvantum/kvantum.kvconfig"), "[General]\ntheme=FrostDark\n").unwrap();
        (env, root)
    }

    #[test]
    fn was_ins_archiv_kommt() {
        let (env, root) = system("teile");
        let components = theme::current_map(&env);
        let (parts, left) = parts(&env, &components);
        let targets: Vec<&str> = parts.iter().map(|p| p.target.as_str()).collect();
        assert_eq!(targets, ["share/color-schemes/Nacht.colors", "share/icons/Eis", "config/Kvantum/Frost/FrostDark.kvconfig",
                             "config/Kvantum/Frost/FrostDark.svg", "share/plasma/desktoptheme/Frost"]);
        assert!(left.iter().any(|l| l.contains("org.beispiel") && l.contains("Programmcode")), "{left:?}");
        assert!(left.iter().any(|l| l.contains("kvantum") && l.contains("Programmteil")), "{left:?}");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn exportieren_und_auf_einem_anderen_rechner_importieren() {
        let (env, root) = system("hin-und-her");
        let id = theme::save_current(&env, "Winter", 1).unwrap();
        let (archive, text) = export(&mut SystemRunner, &env, None, &id, &root.join("export/winter"), 2).unwrap();
        assert!(archive.ends_with("export/winter.tar.gz"), "{archive:?}");
        assert!(text.contains("samt Dateien") && text.contains("Icons „Eis“") && text.contains("Nur beim Namen genannt"), "{text}");
        assert!(!env.data_home.join("desktop-studio").read_dir().unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with(".export")));

        // ein anderer Rechner: nichts davon installiert
        let (other, other_root) = system("anderer");
        fs::remove_dir_all(other_root.join("usr/share")).unwrap();
        fs::create_dir_all(other.data_home.join("color-schemes")).unwrap();
        fs::write(other.data_home.join("color-schemes/Nacht.colors"), "eigene Fassung").unwrap();
        let (new_id, name, text) = import(&mut SystemRunner, &other, &archive, 3).unwrap();
        assert_eq!((new_id.as_str(), name.as_str()), ("saved:winter", "Winter"));
        assert!(text.contains("Eingerichtet:") && text.contains("Schon vorhanden und nicht ersetzt: ~/.local/share/color-schemes/Nacht.colors"), "{text}");
        let data = &other.data_home;
        assert_eq!(fs::read_to_string(data.join("color-schemes/Nacht.colors")).unwrap(), "eigene Fassung", "nicht ersetzt");
        assert!(data.join("plasma/desktoptheme/Frost/metadata.json").is_file());
        // Rechte vereinheitlicht
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(data.join("icons/Eis/index.theme")).unwrap().permissions().mode() & 0o777, 0o644);
        // die Verknüpfung nach außen ist jetzt Inhalt, die innere bleibt Verknüpfung
        let scalable = data.join("icons/Eis/apps/scalable");
        assert!(!fs::symlink_metadata(&scalable).unwrap().file_type().is_symlink());
        assert_eq!(fs::read_to_string(scalable.join("a.svg")).unwrap(), "<svg/>");
        assert!(fs::symlink_metadata(data.join("icons/Eis/places@2x")).unwrap().file_type().is_symlink());
        assert!(!data.join("icons/Eis/geheim.svg").exists(), "nichts aus dem Benutzerordner");
        assert!(other.config_home.join("Kvantum/Frost/FrostDark.kvconfig").is_file());
        assert!(!other.config_home.join("Kvantum/Frost/Frost.kvconfig").exists(), "nur das Theme selbst");
        assert!(!data.join("plasma/look-and-feel").exists(), "kein Programmcode");
        assert!(theme::is_installed(&other, "icons", "Eis"));
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(other_root);
    }

    #[test]
    fn gefaehrliche_archive_werden_abgewiesen() {
        let (env, root) = system("gefahr");
        let pack = |name: &str, build: &dyn Fn(&Path)| -> PathBuf {
            let dir = root.join(format!("bau-{name}"));
            fs::create_dir_all(&dir).unwrap();
            build(&dir);
            let out = root.join(format!("{name}.tar.gz"));
            let status = std::process::Command::new("tar").args(["-czf", &out.to_string_lossy(), "-C", &dir.to_string_lossy(), "."]).status().unwrap();
            assert!(status.success());
            out
        };
        let theme_json = r#"{"format":1,"name":"Böse","components":{"icons":"X"}}"#;
        // ein Ort, der nicht zu einem Theme gehört
        let fremd = pack("fremd", &|d| {
            fs::write(d.join("theme.json"), theme_json).unwrap();
            fs::create_dir_all(d.join("config/autostart")).unwrap();
            fs::write(d.join("config/autostart/x.desktop"), "[Desktop Entry]\nExec=rm -rf ~\n").unwrap();
        });
        let err = import(&mut SystemRunner, &env, &fremd, 1).unwrap_err();
        assert!(err.contains("config/autostart"), "{err}");
        // eine Verknüpfung, die aus dem Bestandteil hinauszeigt
        let link = pack("link", &|d| {
            fs::write(d.join("theme.json"), theme_json).unwrap();
            fs::create_dir_all(d.join("share/icons/X")).unwrap();
            std::os::unix::fs::symlink("../../../../.bashrc", d.join("share/icons/X/index.theme")).unwrap();
        });
        let err = import(&mut SystemRunner, &env, &link, 2).unwrap_err();
        assert!(err.contains("hinauszeigt"), "{err}");
        // keine Theme-Datei
        let leer = pack("leer", &|d| { fs::create_dir_all(d.join("share/icons/X")).unwrap(); });
        assert!(import(&mut SystemRunner, &env, &leer, 3).unwrap_err().contains("theme.json"));
        // kein Archiv
        fs::write(root.join("kaputt.tar.gz"), "kein archiv").unwrap();
        assert!(import(&mut SystemRunner, &env, &root.join("kaputt.tar.gz"), 4).is_err());
        assert!(!env.data_home.join("icons/X").exists(), "nichts eingerichtet");
        assert!(!env.data_home.join("desktop-studio").exists() || !env.data_home.join("desktop-studio").read_dir().unwrap().flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with(".import")), "nichts liegen geblieben");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn namen_im_archiv() {
        let env = Env::with_dirs(PathBuf::from("/h/.config"), Vec::new(), PathBuf::from("/d"), PathBuf::from("/o"));
        for ok in ["theme.json", "share", "share/plasma", "share/icons/X/a.svg", "config/Kvantum/D/X.svg", "share/aurorae/themes/A/x"] {
            assert!(allowed_name(ok, &env), "{ok}");
        }
        for bad in ["/etc/passwd", "share/../x", "share/applications/x.desktop", "config/autostart/x", "other.json", "share/iconsX/y"] {
            assert!(!allowed_name(bad, &env), "{bad}");
        }
        let listing = "drwxr-xr-x a/b 0 2026-12-10 10:00 ./\n-rw-r--r-- a/b 12 2026-12-10 10:00 ./theme.json\n\
                       lrwxrwxrwx a/b 0 2026-12-10 10:00 ./share/icons/X/l -> a b\n-rw-r--r-- a/b 5 2026-12-10 10:00 ./share/icons/X/mit leer.svg\n";
        assert_eq!(check_listing(listing, &env), Ok((4, 17)));
        assert!(check_listing("hrw-r--r-- a/b 0 2026-12-10 10:00 ./theme.json link to x\n", &env).is_err());
        assert!(check_listing("crw-r--r-- a/b 0 2026-12-10 10:00 ./share/icons/x\n", &env).is_err());
        assert!(check_listing("lrwxrwxrwx a/b 0 2026-12-10 10:00 ./share/icons/X/a -> ../../Y/b\n", &env).unwrap_err().contains("hinauszeigt"));
        assert!(check_listing("lrwxrwxrwx a/b 0 2026-12-10 10:00 ./share/icons/X/a -> /etc/passwd\n", &env).is_err());
        assert!(check_listing("lrwxrwxrwx a/b 0 2026-12-10 10:00 ./share/icons/X -> Y\n", &env).is_err(), "der Bestandteil selbst keine Verknüpfung");
        assert!(check_listing("lrwxrwxrwx a/b 0 2026-12-10 10:00 ./share/icons/X/apps@2x -> apps\n", &env).is_ok());
        assert!(check_listing("-rw-r--r-- a/b 2000000000 2026-12-10 10:00 ./theme.json\n", &env).unwrap_err().contains("zu groß"));
    }
}
