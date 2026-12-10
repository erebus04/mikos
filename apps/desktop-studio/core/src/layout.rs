//! Layout: die Anordnung der Leisten. Eine Handvoll fertiger Anordnungen zum Anwenden, dazu der
//! Weg zurück – zur vorherigen Anordnung (Sicherung) und zum Auslieferungszustand von MikOS.
//!
//! Angewendet wird über die Skript-Schnittstelle von Plasma (`evaluateScript`); die Vorlagen
//! liegen als JavaScript in `core/layouts/`. Vor jedem Wechsel werden die beiden Dateien, in denen
//! Plasma die Leisten ablegt, gesichert. „Rückgängig“ spielt die jüngste Sicherung zurück und
//! verbraucht sie dabei – mehrmals gedrückt geht es also Schritt für Schritt zurück.
//!
//! Das MikOS-Standardlayout ist keine Kopie: Es steckt im Global Theme und wird mit dem Befehl
//! aus den Vorgaben (`LAYOUT_COMMAND`) angewendet (docs/VORGABEN.md).

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::ini::{Ini, IniDoc};
use crate::run::Runner;
use crate::{Defaults, Env};

/// Kennung des Eintrags „MikOS-Standard“.
pub const MIKOS_ID: &str = "mikos";
/// Die Dateien, in denen Plasma Leisten und Arbeitsfläche ablegt (im Einstellungsordner des Benutzers).
pub const CONFIG_FILES: [&str; 2] = ["plasma-org.kde.plasma.desktop-appletsrc", "plasmashellrc"];
/// So viele Sicherungen bleiben liegen.
pub const KEEP_BACKUPS: usize = 10;
/// Der Dienst, unter dem die Arbeitsfläche von Plasma läuft.
const PLASMASHELL_SERVICE: &str = "plasma-plasmashell.service";

/// Eine Leiste in der schematischen Vorschau.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelSketch {
    /// Bildschirmkante: `top` oder `bottom`; bei erkannten Leisten ([`current_panels`]) auch `left` und `right`
    pub edge: &'static str,
    /// über die volle Breite (sonst: so lang wie der Inhalt, mittig)
    pub fill: bool,
    /// Höhe in Pixeln
    pub height: u32,
    /// schwebend (mit Abstand zum Rand)
    pub floating: bool,
    /// `none` bleibt stehen, `autohide` blendet sich aus, `dodgewindows` weicht Fenstern aus;
    /// bei erkannten Leisten auch `below` (Fenster dürfen darüber liegen)
    pub hiding: &'static str,
    /// Zahl der Elemente links, in der Mitte und rechts
    pub left: u8,
    /// siehe `left`
    pub center: u8,
    /// siehe `left`
    pub right: u8,
}

/// Wie ein Layout angewendet wird.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    /// Vorlage aus `core/layouts/`; `fallback_icon` ist das Symbol des Starters, wenn die
    /// Vorgaben keines nennen
    Script { script: &'static str, fallback_icon: &'static str },
    /// der Befehl aus den MikOS-Vorgaben
    MikosCommand,
}

/// Ein Eintrag der Auswahl.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Layout {
    /// Kennung
    pub id: &'static str,
    /// Name
    pub title: &'static str,
    /// Beschreibung in ein, zwei Sätzen
    pub description: &'static str,
    /// Zusatz, der vor dem Anwenden wichtig ist (leer, wenn es nichts zu sagen gibt)
    pub note: &'static str,
    /// das Standardlayout von MikOS
    pub is_default: bool,
    /// Die Leisten sind gerade so eingerichtet. [`catalog`] lässt das offen, [`mark_current`] setzt es.
    pub current: bool,
    /// die Leisten für die Vorschau
    pub panels: Vec<PanelSketch>,
    #[serde(skip)]
    source: Source,
}

const fn bar(edge: &'static str, height: u32, floating: bool, left: u8, center: u8, right: u8) -> PanelSketch {
    PanelSketch { edge, fill: true, height, floating, hiding: "none", left, center, right }
}

const fn dock(height: u32, hiding: &'static str, items: u8) -> PanelSketch {
    PanelSketch { edge: "bottom", fill: false, height, floating: true, hiding, left: 0, center: items, right: 0 }
}

/// Die Auswahl. Der Eintrag „MikOS-Standard“ steht vorn und erscheint nur, wenn die Vorgaben
/// einen Befehl dafür nennen.
pub fn catalog(defaults: Option<&Defaults>) -> Vec<Layout> {
    let mut out = Vec::new();
    if defaults.and_then(|d| d.get("LAYOUT_COMMAND")).is_some() {
        out.push(Layout {
            id: MIKOS_ID,
            title: "MikOS-Standard",
            description: "Eine schwebende Leiste unten über die volle Breite – so wird MikOS ausgeliefert.",
            note: "Stellt neben den Leisten auch Design und Wallpaper von MikOS wieder her.",
            is_default: true,
            current: false,
            panels: vec![bar("bottom", 44, true, 6, 0, 3)],
            source: Source::MikosCommand,
        });
    }
    out.push(Layout {
        id: "fokus",
        title: "Fokus",
        description: "Schmale Leiste oben mit Menü, Arbeitsflächen, Uhr und Systemabschnitt; das Dock unten blendet sich aus. \
                      Lässt Fenstern die volle Höhe.",
        note: "",
        is_default: false,
        current: false,
        panels: vec![bar("top", 30, false, 2, 1, 1), dock(56, "autohide", 4)],
        source: Source::Script { script: include_str!("../layouts/fokus.js"), fallback_icon: "start-here-kde-symbolic" },
    });
    out.push(Layout {
        id: "cosmic",
        title: "COSMIC-Stil",
        description: "Leiste oben mit Arbeitsflächen, Uhr in der Mitte und Systemabschnitt; Dock unten in der Mitte, das Fenstern ausweicht.",
        note: "",
        is_default: false,
        current: false,
        panels: vec![bar("top", 34, true, 1, 1, 1), dock(60, "dodgewindows", 5)],
        source: Source::Script { script: include_str!("../layouts/cosmic.js"), fallback_icon: "view-app-grid-symbolic" },
    });
    out.push(Layout {
        id: "deepin",
        title: "Deepin-Stil",
        description: "Ein einziges schwebendes Dock unten in der Mitte: Starter, Programme, Systemabschnitt und Uhr. Es weicht Fenstern aus.",
        note: "",
        is_default: false,
        current: false,
        panels: vec![dock(60, "dodgewindows", 8)],
        source: Source::Script { script: include_str!("../layouts/deepin.js"), fallback_icon: "view-app-grid-symbolic" },
    });
    out.push(Layout {
        id: "klassisch",
        title: "Klassisch",
        description: "Eine Leiste unten über die volle Breite, wie bei Plasma üblich.",
        note: "",
        is_default: false,
        current: false,
        panels: vec![bar("bottom", 44, true, 6, 0, 3)],
        source: Source::Script { script: include_str!("../layouts/klassisch.js"), fallback_icon: "start-here-kde-symbolic" },
    });
    out
}

/// Die Auswahl als JSON-Liste für die Oberfläche.
pub fn catalog_json(entries: &[Layout]) -> String {
    serde_json::to_string(entries).unwrap_or_else(|_| "[]".to_string())
}

/// Das Skript eines Layouts, fertig zum Anwenden. Der Starter bekommt das Symbol aus den Vorgaben
/// (`START_ICON`, auf MikOS das Gipfel-Logo), sonst das der Vorlage. `None` für unbekannte
/// Kennungen und für „MikOS-Standard“ (das hat kein Skript, sondern einen Befehl).
pub fn script(id: &str, defaults: Option<&Defaults>) -> Option<String> {
    let layout = catalog(defaults).into_iter().find(|l| l.id == id)?;
    let Source::Script { script, fallback_icon } = layout.source else { return None };
    // Der Name landet in einer JavaScript-Zeichenkette: nur zulassen, was ein Symbolname sein kann.
    let icon = defaults
        .and_then(|d| d.get("START_ICON"))
        .filter(|v| v.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')))
        .unwrap_or(fallback_icon);
    Some(script.replace("@START_ICON@", icon))
}

// --- Was ist gerade eingerichtet? --------------------------------------------------------------

/// Wert einer Leiste aus `plasmashellrc`. Plasma legt das meiste unter `[PlasmaViews][Panel N]` ab,
/// die Höhe unter `…[Defaults]`; ältere Fassungen schrieben einiges in Gruppen je Auflösung
/// (`…[Horizontal1920]`). Gesucht wird in dieser Reihenfolge.
fn view_value<'a>(views: &'a Ini, id: &str, key: &str) -> Option<&'a str> {
    let main = format!("PlasmaViews][Panel {id}");
    let sub = format!("{main}][");
    views.get(&main, key)
        .or_else(|| views.get(&format!("{main}][Defaults"), key))
        .or_else(|| views.group_names().into_iter().filter(|g| g.starts_with(&sub)).find_map(|g| views.get(g, key)))
}

/// Wahrheitswert, wie KDE ihn ablegt: als Zahl oder als Wort.
fn flag(value: &str) -> Option<bool> {
    match value.trim() {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
        _ => None,
    }
}

/// Zahl der Elemente einer Leiste links, in der Mitte und rechts. Abstandhalter teilen die Leiste;
/// ohne Abstandhalter steht alles bis zur Fensterleiste links, der Rest rechts.
fn applet_counts(applets: &Ini, id: &str, fill: bool) -> (u8, u8, u8) {
    let prefix = format!("Containments][{id}][Applets][");
    let plugin_of = |applet: &str| applets.get(&format!("{prefix}{applet}"), "plugin").filter(|p| !p.is_empty());
    let ordered: Vec<&str> = applets.get(&format!("Containments][{id}][General"), "AppletOrder")
        .map(|order| order.split(';').filter_map(|a| plugin_of(a.trim())).collect())
        .unwrap_or_default();
    let plugins: Vec<&str> = if ordered.is_empty() {
        // ohne Reihenfolge: nach der Nummer des Elements
        let mut found: Vec<(u64, &str)> = applets.group_names().into_iter()
            .filter_map(|g| g.strip_prefix(prefix.as_str()))
            .filter(|rest| !rest.contains("]["))
            .filter_map(|n| Some((n.parse().ok()?, plugin_of(n)?)))
            .collect();
        found.sort();
        found.into_iter().map(|(_, p)| p).collect()
    } else {
        ordered
    };
    // Trenner ohne eigenen Inhalt zählen nicht mit
    let plugins: Vec<&str> = plugins.into_iter().filter(|p| *p != "org.kde.plasma.marginsseparator").collect();
    let cap = |n: usize| n.min(8) as u8;
    let is_spacer = |p: &&str| *p == "org.kde.plasma.panelspacer";
    if !fill {
        return (0, cap(plugins.iter().filter(|p| !is_spacer(p)).count()).max(1), 0);
    }
    let parts: Vec<usize> = plugins.split(is_spacer).map(<[&str]>::len).collect();
    match parts[..] {
        [all] => match plugins.iter().position(|p| p.contains("icontasks") || p.contains("taskmanager")) {
            Some(tasks) => (cap(tasks + 1), 0, cap(all - tasks - 1)),
            None => (cap(all), 0, 0),
        },
        [left, right] => (cap(left), 0, cap(right)),
        [left, ref middle @ .., right] => (cap(left), cap(middle.iter().sum()), cap(right)),
        [] => (0, 0, 0),
    }
}

/// Die Leisten, wie sie jetzt in den Dateien von Plasma stehen – für die Vorschau der Übersicht.
/// Bei mehreren Bildschirmen die des ersten. Plasma schreibt seine Dateien mit etwas Verzug; kurz
/// nach einer Änderung kann hier noch der alte Stand stehen.
pub fn current_panels(env: &Env) -> Vec<PanelSketch> {
    let Some(applets) = Ini::load(&env.config_home.join(CONFIG_FILES[0])) else {
        return Vec::new();
    };
    let views = Ini::load(&env.config_home.join(CONFIG_FILES[1])).unwrap_or_default();
    panels_from(&applets, &views)
}

/// Die Leisten aus den beiden Dateien von Plasma (siehe [`CONFIG_FILES`]) – auch aus gespeicherten
/// Kopien, etwa eines eigenen Layouts oder Profils.
pub fn panels_from(applets: &Ini, views: &Ini) -> Vec<PanelSketch> {
    let mut found: Vec<(i64, u8, u64, PanelSketch)> = Vec::new();
    for group in applets.group_names() {
        let Some(id) = group.strip_prefix("Containments][").filter(|id| !id.contains("][")) else { continue };
        if applets.get(group, "plugin") != Some("org.kde.panel") {
            continue;
        }
        let (rank, edge) = match applets.get(group, "location") {
            Some("3") => (0, "top"),
            Some("4") => (1, "bottom"),
            Some("5") => (2, "left"),
            Some("6") => (3, "right"),
            _ => continue,
        };
        let screen = applets.get(group, "lastScreen").and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
        let number = |key: &str| view_value(views, id, key).and_then(|v| v.trim().parse::<i64>().ok());
        let fill = number("panelLengthMode").unwrap_or(0) == 0;
        let (left, center, right) = applet_counts(applets, id, fill);
        found.push((screen, rank, id.parse().unwrap_or(u64::MAX), PanelSketch {
            edge,
            fill,
            height: number("thickness").filter(|h| (8..=400).contains(h)).unwrap_or(44) as u32,
            // Plasma 6 lässt Leisten schweben, solange nichts anderes eingestellt ist
            floating: view_value(views, id, "floating").and_then(flag).unwrap_or(true),
            hiding: match number("panelVisibility") {
                Some(1) => "autohide",
                Some(2) => "dodgewindows",
                Some(3) => "below",
                _ => "none",
            },
            left,
            center,
            right,
        }));
    }
    let first_screen = found.iter().map(|f| f.0).filter(|s| *s >= 0).min().unwrap_or(-1);
    found.retain(|f| f.0 == first_screen || first_screen < 0);
    found.sort_by_key(|f| (f.1, f.2));
    found.into_iter().map(|f| f.3).collect()
}

/// Die Leisten in Worten: „Leiste oben · Dock unten, blendet sich aus“.
pub fn describe(panels: &[PanelSketch]) -> String {
    if panels.is_empty() {
        return "Keine Leiste gefunden".to_string();
    }
    panels.iter().map(|p| {
        let kind = if p.fill { "Leiste" } else { "Dock" };
        let edge = match p.edge {
            "top" => "oben",
            "left" => "links",
            "right" => "rechts",
            _ => "unten",
        };
        let floating = if p.fill && p.floating { ", schwebend" } else { "" };
        let hiding = match p.hiding {
            "autohide" => ", blendet sich aus",
            "dodgewindows" => ", weicht Fenstern aus",
            "below" => ", Fenster liegen darüber",
            _ => "",
        };
        format!("{kind} {edge}{floating}{hiding}")
    }).collect::<Vec<_>>().join(" · ")
}

/// Name des Layouts der Auswahl, dessen Leisten in der Form den übergebenen gleichen: dieselben
/// Kanten, volle Breite oder Dock, schwebend oder nicht, dasselbe Ausblenden. Was in den Leisten
/// steckt, wird nicht verglichen. Bei gleicher Form gewinnt der frühere Eintrag der Auswahl.
pub fn matching_title(panels: &[PanelSketch], defaults: Option<&Defaults>) -> Option<&'static str> {
    if panels.is_empty() {
        return None;
    }
    let wanted = shape(panels);
    catalog(defaults).into_iter().find(|l| shape(&l.panels) == wanted).map(|l| l.title)
}

/// Die Form von Leisten, unabhängig von ihrer Reihenfolge.
pub(crate) fn shape(panels: &[PanelSketch]) -> Vec<(&'static str, bool, bool, &'static str)> {
    let mut out: Vec<_> = panels.iter().map(|p| (p.edge, p.fill, p.floating, p.hiding)).collect();
    out.sort_unstable();
    out
}

/// Merkzettel: die Kennung des Layouts, das Desktop Studio zuletzt angewendet hat. Zwei Vorlagen
/// können dieselbe Form haben („MikOS-Standard“ und „Klassisch“); an den Leisten allein ist dann
/// nicht zu sehen, welche gewählt wurde.
pub(crate) fn applied_file(env: &Env) -> PathBuf {
    env.data_home.join("desktop-studio").join("layout-applied")
}

/// Kennung des Eintrags der Auswahl, dem die übergebenen Leisten entsprechen. Verglichen wird die
/// Form (siehe [`matching_title`]). Passt das zuletzt hier angewendete Layout dazu, ist es dieses;
/// sonst der erste Eintrag gleicher Form.
pub fn current_id(env: &Env, panels: &[PanelSketch], defaults: Option<&Defaults>) -> Option<&'static str> {
    if panels.is_empty() {
        return None;
    }
    let wanted = shape(panels);
    let entries = catalog(defaults);
    let applied = std::fs::read_to_string(applied_file(env)).unwrap_or_default();
    // zuletzt ein eigenes Layout angewendet, und die Leisten haben noch seine Form: dann ist es keine Vorlage
    if applied.trim().strip_prefix(crate::own_layout::PREFIX).is_some_and(|slug| crate::own_layout::fits(env, slug, &wanted)) {
        return None;
    }
    let fits = |l: &&Layout| shape(&l.panels) == wanted;
    entries.iter().filter(fits).find(|l| l.id == applied.trim()).or_else(|| entries.iter().find(fits)).map(|l| l.id)
}

/// Markiert in der Auswahl den Eintrag, der gerade eingerichtet ist.
pub fn mark_current(entries: &mut [Layout], env: &Env, defaults: Option<&Defaults>) {
    let current = current_id(env, &current_panels(env), defaults);
    for entry in entries {
        entry.current = Some(entry.id) == current;
    }
}

// --- Sicherungen -----------------------------------------------------------------------------

/// Eine Sicherung der Leisten-Anordnung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backup {
    /// Ordner der Sicherung
    pub dir: PathBuf,
    /// Zeitpunkt in Sekunden seit 1970 (UTC)
    pub time: u64,
}

/// Ordner, in dem die Sicherungen liegen.
pub fn backup_dir(env: &Env) -> PathBuf {
    env.data_home.join("desktop-studio").join("layout-backups")
}

/// Tage seit 1970 für ein Datum (gregorianisch).
pub(crate) fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Datum zu Tagen seit 1970.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// Ordnername einer Sicherung: `JJJJMMTT-HHMMSS` in Weltzeit – so sortiert der Name nach dem Alter.
fn stamp(time: u64) -> String {
    let (days, rest) = ((time / 86_400) as i64, time % 86_400);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}{m:02}{d:02}-{:02}{:02}{:02}", rest / 3600, rest % 3600 / 60, rest % 60)
}

/// Zeitpunkt aus einem Ordnernamen; ein Zusatz hinter dem Stempel (`-2`) wird überlesen.
fn parse_stamp(name: &str) -> Option<u64> {
    let b = name.as_bytes();
    if b.len() < 15 || b[8] != b'-' || !b[..8].iter().chain(&b[9..15]).all(u8::is_ascii_digit) {
        return None;
    }
    let n = |r: std::ops::Range<usize>| name[r].parse::<i64>().ok();
    let (y, m, d, h, mi, s) = (n(0..4)?, n(4..6)?, n(6..8)?, n(9..11)?, n(11..13)?, n(13..15)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 59 {
        return None;
    }
    u64::try_from(days_from_civil(y, m, d) * 86_400 + h * 3600 + mi * 60 + s).ok()
}

/// Die vorhandenen Sicherungen, die jüngste zuerst.
pub fn backups(env: &Env) -> Vec<Backup> {
    let mut out: Vec<(String, Backup)> = std::fs::read_dir(backup_dir(env))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let time = parse_stamp(&name)?;
            Some((name, Backup { dir: e.path(), time }))
        })
        .collect();
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out.into_iter().map(|(_, b)| b).collect()
}

/// Sichert die Anordnung, wie sie jetzt in den Dateien steht. `Ok(None)`: Es gibt noch nichts zu
/// sichern (keine der Dateien vorhanden). Ältere Sicherungen über [`KEEP_BACKUPS`] hinaus werden entfernt.
pub fn backup(env: &Env, now: u64) -> Result<Option<Backup>, String> {
    let present: Vec<&str> = CONFIG_FILES.iter().copied().filter(|f| env.config_home.join(f).is_file()).collect();
    if present.is_empty() {
        return Ok(None);
    }
    let base = backup_dir(env);
    let mut dir = base.join(stamp(now));
    let mut n = 2;
    while dir.exists() {
        dir = base.join(format!("{}-{n}", stamp(now)));
        n += 1;
    }
    let fail = |e: std::io::Error| format!("Die Sicherung ließ sich nicht anlegen ({}): {e}", dir.display());
    std::fs::create_dir_all(&dir).map_err(fail)?;
    for file in present {
        if let Err(e) = std::fs::copy(env.config_home.join(file), dir.join(file)) {
            let _ = std::fs::remove_dir_all(&dir);
            return Err(fail(e));
        }
    }
    for old in backups(env).into_iter().skip(KEEP_BACKUPS) {
        let _ = std::fs::remove_dir_all(old.dir);
    }
    Ok(Some(Backup { dir, time: now }))
}

// --- Anwenden und zurücknehmen ---------------------------------------------------------------

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

fn first_line(text: &str) -> &str {
    text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("")
}

/// Wendet ein Layout an; vorher wird die jetzige Anordnung gesichert. Gibt Erfolg und einen Satz
/// für die Oberfläche zurück.
pub fn apply(runner: &mut dyn Runner, env: &Env, defaults: Option<&Defaults>, id: &str, now: u64) -> (bool, String) {
    if let Some(slug) = id.strip_prefix(crate::own_layout::PREFIX) {
        return crate::own_layout::apply(runner, env, slug, now);
    }
    let Some(layout) = catalog(defaults).into_iter().find(|l| l.id == id) else {
        return (false, format!("Das Layout „{id}“ gibt es nicht."));
    };
    let saved = match backup(env, now) {
        Ok(b) => b.is_some(),
        // Ohne Sicherung kein Wechsel: Der Weg zurück wäre sonst verbaut.
        Err(e) => return (false, format!("{e} Das Layout wurde nicht geändert.")),
    };
    let failure = match layout.source {
        Source::Script { .. } => evaluate_script(runner, &script(id, defaults).unwrap_or_default()),
        Source::MikosCommand => {
            let command = defaults.and_then(|d| d.get("LAYOUT_COMMAND")).unwrap_or_default();
            let mut words = command.split_whitespace();
            match words.next() {
                None => Some("In den MikOS-Vorgaben steht kein Befehl für das Standardlayout.".to_string()),
                Some(program) => match runner.run(program, &words.map(str::to_string).collect::<Vec<_>>()) {
                    Err(e) => Some(e),
                    Ok(out) if out.code != 0 => {
                        Some(format!("„{command}“ ist gescheitert: {}", out.text.lines().last().unwrap_or("").trim()))
                    }
                    Ok(_) => None,
                },
            }
        }
    };
    let undo = if saved { " Die vorherige Anordnung ist gesichert; „Rückgängig“ holt sie zurück." } else { "" };
    if failure.is_none() {
        // nur ein Merkzettel für die Anzeige – scheitert das Schreiben, ändert das am Ergebnis nichts
        let memo = applied_file(env);
        let _ = memo.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(&memo, layout.id);
    }
    match failure {
        None => (true, format!("Das Layout „{}“ ist angewendet.{undo}", layout.title)),
        Some(why) => (false, format!("Das Layout „{}“ ließ sich nicht anwenden. {why}", layout.title)),
    }
}

/// Lässt Plasma ein Skript ausführen (Skript-Schnittstelle der Arbeitsfläche). `None`, wenn es
/// durchlief, sonst der Grund.
pub(crate) fn evaluate_script(runner: &mut dyn Runner, script: &str) -> Option<String> {
    let call = args(&["--user", "call", "org.kde.plasmashell", "/PlasmaShell", "org.kde.PlasmaShell", "evaluateScript", "s", script]);
    match runner.run("busctl", &call) {
        Err(e) => Some(e),
        Ok(out) if out.code != 0 => {
            Some(format!("Plasma hat nicht geantwortet – läuft eine Plasma-Sitzung? ({})", first_line(&out.text)))
        }
        // Plasma antwortet mit dem, was das Skript ausgegeben hat: leer, wenn alles durchlief.
        Ok(out) => match out.text.trim() {
            "" | "s \"\"" => None,
            reply => Some(format!("Plasma meldet: {}", reply.strip_prefix("s ").unwrap_or(reply).trim_matches('"'))),
        },
    }
}

/// Spielt die jüngste Sicherung zurück und entfernt sie danach. Dazu wird die Arbeitsfläche von
/// Plasma kurz angehalten – sie schreibt ihre Dateien beim Beenden selbst und würde die
/// zurückgespielten sonst überschreiben.
pub fn restore(runner: &mut dyn Runner, env: &Env) -> (bool, String) {
    let Some(latest) = backups(env).into_iter().next() else {
        return (false, "Es gibt keine Sicherung, die sich zurückspielen ließe.".to_string());
    };
    let files = match read_files(&latest.dir) {
        Ok(files) => files,
        Err(why) => return (false, format!("Die Sicherung ließ sich nicht lesen ({why}). Nichts geändert.")),
    };
    match put_files(runner, env, &files) {
        Err(why) => (false, why.text().to_string()),
        Ok(start_error) => {
            let _ = std::fs::remove_dir_all(&latest.dir);
            // welches Layout jetzt wieder gilt, ist nicht bekannt
            let _ = std::fs::remove_file(applied_file(env));
            match start_error {
                None => (true, "Die vorherige Anordnung ist wiederhergestellt.".to_string()),
                Some(why) => (false, format!("Die Sicherung ist zurückgespielt, aber die Arbeitsfläche startet nicht ({why}). \
                                              Bitte ab- und wieder anmelden.")),
            }
        }
    }
}

/// Liest die Dateien aus [`CONFIG_FILES`], die in einem Ordner (Sicherung, eigenes Layout, Profil)
/// liegen. Fehlt die Datei mit den Leisten, ist der Ordner unbrauchbar.
pub(crate) fn read_files(dir: &Path) -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    let mut out = Vec::new();
    for file in CONFIG_FILES {
        let path = dir.join(file);
        if path.is_file() {
            out.push((file, std::fs::read(&path).map_err(|e| format!("{file}: {e}"))?));
        } else if file == CONFIG_FILES[0] {
            return Err(format!("{file} fehlt"));
        }
    }
    Ok(out)
}

/// Kopiert die Dateien aus [`CONFIG_FILES`] aus dem Einstellungsordner in einen Ordner.
pub(crate) fn copy_files_to(env: &Env, dir: &Path) -> Result<(), String> {
    if !env.config_home.join(CONFIG_FILES[0]).is_file() {
        return Err("Plasma hat noch keine Leisten abgelegt; es gibt nichts zu sichern.".to_string());
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for file in CONFIG_FILES {
        let from = env.config_home.join(file);
        if from.is_file() {
            std::fs::copy(&from, dir.join(file)).map_err(|e| format!("{file}: {e}"))?;
        }
    }
    Ok(())
}

/// Schreibt Dateien von Plasma zurück in den Einstellungsordner. Dazu wird die Arbeitsfläche kurz
/// angehalten – sie schreibt ihre Dateien beim Beenden selbst und würde die zurückgespielten sonst
/// überschreiben. `Err(Unchanged(…))`: Es wurde nichts geändert; `Err(Failed(…))`: Das Schreiben
/// ist gescheitert; `Ok(Some(…))`: geschrieben, aber die Arbeitsfläche startet nicht wieder.
pub(crate) fn put_files(runner: &mut dyn Runner, env: &Env, files: &[(&str, Vec<u8>)]) -> Result<Option<String>, PutError> {
    match runner.run("systemctl", &args(&["--user", "is-active", "--quiet", PLASMASHELL_SERVICE])) {
        Err(e) => return Err(PutError::Unchanged(format!("{e} Nichts geändert."))),
        Ok(out) if out.code != 0 => {
            return Err(PutError::Unchanged("Die Arbeitsfläche von Plasma läuft hier nicht als Dienst des Benutzers; \
                        ohne das lassen sich die Leisten nicht sicher zurückspielen. Nichts geändert.".to_string()));
        }
        Ok(_) => {}
    }
    if let Some(why) = run_ok(runner, "systemctl", &["--user", "stop", PLASMASHELL_SERVICE]) {
        return Err(PutError::Unchanged(format!("Die Arbeitsfläche ließ sich nicht anhalten ({why}). Nichts geändert.")));
    }
    let mut copy_error = None;
    for (file, content) in files {
        if let Err(e) = crate::store::write_atomic(&env.config_home.join(file), content) {
            copy_error = Some(format!("{file}: {e}"));
            break;
        }
    }
    // Die Arbeitsfläche in jedem Fall wieder starten.
    let start_error = run_ok(runner, "systemctl", &["--user", "start", PLASMASHELL_SERVICE]);
    match copy_error {
        Some(why) => Err(PutError::Failed(format!("Die Dateien der Leisten ließen sich nicht zurückschreiben ({why})."))),
        None => Ok(start_error),
    }
}

/// Warum [`put_files`] nicht durchlief.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PutError {
    /// Es wurde nichts geändert.
    Unchanged(String),
    /// Das Schreiben ist mittendrin gescheitert.
    Failed(String),
}

impl PutError {
    /// Der Text für die Oberfläche.
    pub(crate) fn text(&self) -> &str {
        match self {
            Self::Unchanged(t) | Self::Failed(t) => t,
        }
    }
}

/// Eine Arbeitsfläche (Containment) in der Datei mit den Leisten – eine je Bildschirm und Aktivität.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Desktop {
    /// Nummer des Containments
    pub id: String,
    /// Bildschirm (`lastScreen`)
    pub screen: String,
    /// Aktivität
    pub activity: String,
}

/// Die Arbeitsflächen in der Datei mit den Leisten. Leisten und der Systemabschnitt der Leiste
/// gehören nicht dazu (sie haben keine Aktivität).
pub(crate) fn desktops(doc: &IniDoc) -> Vec<Desktop> {
    doc.group_names().into_iter()
        .filter_map(|g| g.strip_prefix("Containments][").filter(|id| !id.contains("][")))
        .filter_map(|id| {
            let group = format!("Containments][{id}");
            let activity = doc.get(&group, "activityId").unwrap_or_default();
            if activity.is_empty() || doc.get(&group, "plugin") == Some("org.kde.panel") {
                return None;
            }
            Some(Desktop { id: id.to_string(), screen: doc.get(&group, "lastScreen").unwrap_or("0").to_string(),
                           activity: activity.to_string() })
        })
        .collect()
}

/// Führt einen Befehl aus; `None` bei Erfolg, sonst der Grund.
fn run_ok(runner: &mut dyn Runner, program: &str, list: &[&str]) -> Option<String> {
    match runner.run(program, &args(list)) {
        Err(e) => Some(e),
        Ok(out) if out.code != 0 => Some(if out.text.trim().is_empty() { format!("Rückgabewert {}", out.code) } else { first_line(&out.text).to_string() }),
        Ok(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::RecordingRunner;
    use std::fs;

    const DEFAULTS: &str = "LAYOUT_COMMAND=\"mikos-look --layout\"\nSTART_ICON=\"mikos-logo\"\n";

    fn scratch(name: &str) -> (Env, PathBuf) {
        let root = std::env::temp_dir().join(format!("desktop-studio-layout-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let config = root.join("home/anna/.config");
        fs::create_dir_all(&config).unwrap();
        let env = Env::with_dirs(config, Vec::new(), root.join("defaults.conf"), root.join("os-release"));
        (env, root)
    }

    fn write_config(env: &Env, marker: &str) {
        for f in CONFIG_FILES {
            fs::write(env.config_home.join(f), format!("{f}: {marker}\n")).unwrap();
        }
    }

    fn has_config(dir: &std::path::Path) -> bool {
        CONFIG_FILES.iter().any(|f| dir.join(f).is_file())
    }

    fn read_config(env: &Env) -> String {
        fs::read_to_string(env.config_home.join(CONFIG_FILES[0])).unwrap()
    }

    #[test]
    fn auswahl_mit_und_ohne_mikos() {
        let plain: Vec<&str> = catalog(None).iter().map(|l| l.id).collect();
        assert_eq!(plain, ["fokus", "cosmic", "deepin", "klassisch"]);
        let d = Defaults::parse(DEFAULTS);
        let mikos = catalog(Some(&d));
        assert_eq!(mikos[0].id, MIKOS_ID);
        assert!(mikos[0].is_default && !mikos[0].note.is_empty());
        assert_eq!(mikos.len(), 5);
        // jede Leiste der Vorschau hat Inhalt und eine bekannte Kante
        for l in &mikos {
            assert!(!l.panels.is_empty(), "{}", l.id);
            for p in &l.panels {
                assert!(["top", "bottom"].contains(&p.edge) && p.left + p.center + p.right > 0 && p.height > 0, "{}", l.id);
            }
        }
        let json = catalog_json(&mikos);
        assert!(json.contains("\"isDefault\":true") && json.contains("\"hiding\":\"autohide\"") && !json.contains("source"), "{json}");
    }

    #[test]
    fn skripte_bekommen_das_symbol_aus_den_vorgaben() {
        let d = Defaults::parse(DEFAULTS);
        for id in ["fokus", "cosmic", "deepin", "klassisch"] {
            let with = script(id, Some(&d)).unwrap();
            assert!(with.contains("writeConfig(\"icon\", \"mikos-logo\")") && !with.contains("@START_ICON@"), "{id}");
            let without = script(id, None).unwrap();
            assert!(without.contains("-symbolic\")") && !without.contains('@'), "{id}");
            // jede Vorlage räumt zuerst die alten Leisten ab und legt mindestens eine neue an
            assert!(with.contains("panels().forEach(function (p) { p.remove(); });") && with.contains("new Panel"), "{id}");
        }
        assert_eq!(script(MIKOS_ID, Some(&d)), None);
        assert_eq!(script("gibt-es-nicht", None), None);
        // ein Name, der kein Symbolname sein kann, kommt nicht ins Skript
        let bad = Defaults::parse("START_ICON=\"x\\\"); panels(); (\\\"\"\n");
        assert!(script("fokus", Some(&bad)).unwrap().contains("start-here-kde-symbolic"));
    }

    #[test]
    fn zeitstempel_hin_und_zurueck() {
        assert_eq!(stamp(0), "19700101-000000");
        assert_eq!(stamp(1_796_835_900), "20261209-170500");
        assert_eq!(stamp(951_782_400), "20000229-000000");
        for t in [0, 86_399, 951_782_400, 1_796_835_900, 4_102_444_799] {
            assert_eq!(parse_stamp(&stamp(t)), Some(t));
        }
        assert_eq!(parse_stamp("20261209-170500-2"), Some(1_796_835_900));
        for bad in ["", "20261209", "20261309-174500", "2026x209-174500", "20261209_174500", "20261209-246000"] {
            assert_eq!(parse_stamp(bad), None, "{bad}");
        }
    }

    #[test]
    fn sichern_behaelt_die_juengsten() {
        let (env, root) = scratch("sichern");
        assert_eq!(backup(&env, 1000).unwrap(), None, "ohne Dateien gibt es nichts zu sichern");
        write_config(&env, "a");
        let first = backup(&env, 1_796_835_900).unwrap().unwrap();
        assert!(has_config(&first.dir) && first.dir.ends_with("20261209-170500"));
        // zweimal in derselben Sekunde: eigener Ordner
        let second = backup(&env, 1_796_835_900).unwrap().unwrap();
        assert!(second.dir.ends_with("20261209-170500-2"));
        for i in 0..12 {
            backup(&env, 1_796_836_000 + i).unwrap();
        }
        let all = backups(&env);
        assert_eq!(all.len(), KEEP_BACKUPS);
        assert_eq!(all[0].time, 1_796_836_011);
        assert!(all.windows(2).all(|w| w[0].time >= w[1].time));
        assert!(!first.dir.exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn anwenden_sichert_und_ruft_plasma() {
        let (env, root) = scratch("anwenden");
        write_config(&env, "vorher");
        let d = Defaults::parse(DEFAULTS);
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, Some(&d), "fokus", 1_796_835_900);
        assert!(ok, "{text}");
        assert!(text.contains("„Fokus“ ist angewendet") && text.contains("Rückgängig"), "{text}");
        assert_eq!(r.calls.len(), 1);
        let call = &r.calls[0];
        assert_eq!(&call[..8], ["busctl", "--user", "call", "org.kde.plasmashell", "/PlasmaShell", "org.kde.PlasmaShell", "evaluateScript", "s"]);
        assert!(call[8].contains("top.height = 30;") && call[8].contains("mikos-logo"));
        assert_eq!(backups(&env).len(), 1);

        // MikOS-Standard: der Befehl aus den Vorgaben, kein Skript
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, Some(&d), MIKOS_ID, 1_796_835_901);
        assert!(ok, "{text}");
        assert_eq!(r.calls, [["mikos-look", "--layout"]]);
        assert_eq!(backups(&env).len(), 2);

        // ohne Vorgaben gibt es den Eintrag nicht
        let (ok, text) = apply(&mut RecordingRunner::default(), &env, None, MIKOS_ID, 1_796_835_902);
        assert!(!ok && text.contains("gibt es nicht"), "{text}");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn anwenden_meldet_fehler_verstaendlich() {
        let (env, root) = scratch("fehler");
        write_config(&env, "vorher");
        // busctl fehlt
        let mut r = RecordingRunner { missing: vec!["busctl".into()], ..Default::default() };
        let (ok, text) = apply(&mut r, &env, None, "deepin", 10);
        assert!(!ok && text.contains("„Deepin-Stil“ ließ sich nicht anwenden") && text.contains("nicht installiert"), "{text}");
        // keine Plasma-Sitzung
        let mut r = RecordingRunner { failing: vec![("busctl".into(), "Call failed: The name is not activatable".into())], ..Default::default() };
        let (ok, text) = apply(&mut r, &env, None, "deepin", 11);
        assert!(!ok && text.contains("läuft eine Plasma-Sitzung?") && text.contains("not activatable"), "{text}");
        // die Sicherung lässt sich nicht anlegen: dann wird nichts geändert
        let blocker = backup_dir(&env);
        fs::remove_dir_all(&blocker).unwrap();
        fs::write(&blocker, "kein Ordner").unwrap();
        let mut r = RecordingRunner::default();
        let (ok, text) = apply(&mut r, &env, None, "deepin", 12);
        assert!(!ok && text.contains("nicht geändert") && r.calls.is_empty(), "{text}");
        fs::remove_dir_all(root).unwrap();
    }

    /// Attrappe, die auf den Aufruf von Plasma mit einer Meldung des Skripts antwortet.
    struct Reply(&'static str);
    impl Runner for Reply {
        fn run(&mut self, _: &str, _: &[String]) -> Result<crate::run::Output, String> {
            Ok(crate::run::Output { code: 0, text: self.0.to_string() })
        }
    }

    #[test]
    fn antwort_von_plasma_wird_ausgewertet() {
        let (env, root) = scratch("antwort");
        assert!(apply(&mut Reply("s \"\""), &env, None, "cosmic", 1).0);
        let (ok, text) = apply(&mut Reply("s \"Error: Could not find widget org.kde.plasma.kickerdash\""), &env, None, "cosmic", 2);
        assert!(!ok && text.contains("Plasma meldet: Error: Could not find widget"), "{text}");
        // ohne vorhandene Dateien gab es nichts zu sichern: kein Hinweis auf „Rückgängig“
        let (_, text) = apply(&mut Reply("s \"\""), &env, None, "cosmic", 3);
        assert!(!text.contains("Rückgängig"), "{text}");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rueckgaengig_geht_schritt_fuer_schritt_zurueck() {
        let (env, root) = scratch("zurueck");
        let (ok, text) = restore(&mut RecordingRunner::default(), &env);
        assert!(!ok && text.contains("keine Sicherung"), "{text}");

        write_config(&env, "erster Stand");
        backup(&env, 100).unwrap();
        write_config(&env, "zweiter Stand");
        backup(&env, 200).unwrap();
        write_config(&env, "dritter Stand");

        let mut r = RecordingRunner::default();
        let (ok, text) = restore(&mut r, &env);
        assert!(ok, "{text}");
        assert!(read_config(&env).contains("zweiter Stand"));
        let service = "plasma-plasmashell.service";
        assert_eq!(r.calls, [
            vec!["systemctl", "--user", "is-active", "--quiet", service],
            vec!["systemctl", "--user", "stop", service],
            vec!["systemctl", "--user", "start", service],
        ]);
        assert_eq!(backups(&env).len(), 1);
        assert!(restore(&mut RecordingRunner::default(), &env).0);
        assert!(read_config(&env).contains("erster Stand"));
        assert!(backups(&env).is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rueckgaengig_aendert_nichts_ohne_den_dienst() {
        let (env, root) = scratch("ohne-dienst");
        write_config(&env, "alt");
        backup(&env, 100).unwrap();
        write_config(&env, "neu");
        let mut r = RecordingRunner { failing: vec![("systemctl".into(), String::new())], ..Default::default() };
        let (ok, text) = restore(&mut r, &env);
        assert!(!ok && text.contains("Nichts geändert"), "{text}");
        assert_eq!(r.calls.len(), 1, "nur die Abfrage, kein Anhalten");
        assert!(read_config(&env).contains("neu"));
        assert_eq!(backups(&env).len(), 1, "die Sicherung bleibt liegen");
        fs::remove_dir_all(root).unwrap();
    }

    /// Dateien, wie Plasma 6 sie nach dem Layout „Fokus“ schreibt: Leiste oben, Dock unten.
    const FOKUS_APPLETS: &str = "[Containments][1]\nplugin=org.kde.plasma.folder\nlocation=0\nlastScreen=0\n\
        [Containments][2]\nplugin=org.kde.panel\nlocation=3\nformfactor=2\nlastScreen=0\n\
        [Containments][2][General]\nAppletOrder=3;4;5;6;7;8\n\
        [Containments][2][Applets][3]\nplugin=org.kde.plasma.kickoff\n\
        [Containments][2][Applets][3][Configuration][General]\nicon=mikos-logo\n\
        [Containments][2][Applets][4]\nplugin=org.kde.plasma.pager\n\
        [Containments][2][Applets][5]\nplugin=org.kde.plasma.panelspacer\n\
        [Containments][2][Applets][6]\nplugin=org.kde.plasma.digitalclock\n\
        [Containments][2][Applets][7]\nplugin=org.kde.plasma.panelspacer\n\
        [Containments][2][Applets][8]\nplugin=org.kde.plasma.systemtray\n\
        [Containments][9]\nplugin=org.kde.panel\nlocation=4\nformfactor=2\nlastScreen=0\n\
        [Containments][9][Applets][10]\nplugin=org.kde.plasma.icontasks\n\
        [Containments][20]\nplugin=org.kde.plasma.private.systemtray\nlocation=3\n";
    const FOKUS_VIEWS: &str = "[PlasmaViews][Panel 2]\nfloating=0\npanelVisibility=0\n\
        [PlasmaViews][Panel 2][Defaults]\nthickness=30\n\
        [PlasmaViews][Panel 9]\nalignment=132\nfloating=1\npanelLengthMode=1\npanelVisibility=1\n\
        [PlasmaViews][Panel 9][Defaults]\nthickness=56\n";

    fn write_panels(env: &Env, applets: &str, views: &str) {
        fs::write(env.config_home.join(CONFIG_FILES[0]), applets).unwrap();
        fs::write(env.config_home.join(CONFIG_FILES[1]), views).unwrap();
    }

    #[test]
    fn erkennt_die_eingerichteten_leisten() {
        let (env, root) = scratch("erkennen");
        assert!(current_panels(&env).is_empty(), "ohne Dateien keine Leisten");
        write_panels(&env, FOKUS_APPLETS, FOKUS_VIEWS);
        let panels = current_panels(&env);
        assert_eq!(panels, vec![
            PanelSketch { edge: "top", fill: true, height: 30, floating: false, hiding: "none", left: 2, center: 1, right: 1 },
            PanelSketch { edge: "bottom", fill: false, height: 56, floating: true, hiding: "autohide", left: 0, center: 1, right: 0 },
        ]);
        assert_eq!(describe(&panels), "Leiste oben · Dock unten, blendet sich aus");
        // die Form entspricht der Vorlage „Fokus“
        assert_eq!(matching_title(&panels, None), Some("Fokus"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn voreinstellungen_von_plasma_und_aeltere_ablage() {
        let (env, root) = scratch("voreinstellung");
        // Eine frische Leiste: Plasma hat zu ihr noch nichts in plasmashellrc geschrieben.
        let standard = "[Containments][3]\nplugin=org.kde.panel\nlocation=4\n\
            [Containments][3][Applets][4]\nplugin=org.kde.plasma.kickoff\n\
            [Containments][3][Applets][5]\nplugin=org.kde.plasma.icontasks\n\
            [Containments][3][Applets][6]\nplugin=org.kde.plasma.marginsseparator\n\
            [Containments][3][Applets][7]\nplugin=org.kde.plasma.systemtray\n\
            [Containments][3][Applets][8]\nplugin=org.kde.plasma.digitalclock\n";
        write_panels(&env, standard, "");
        let panels = current_panels(&env);
        assert_eq!(panels, vec![PanelSketch { edge: "bottom", fill: true, height: 44, floating: true, hiding: "none", left: 2, center: 0, right: 2 }]);
        assert_eq!(describe(&panels), "Leiste unten, schwebend");
        // dieselbe Form haben „MikOS-Standard“ und „Klassisch“; auf MikOS steht der Standard vorn
        assert_eq!(matching_title(&panels, None), Some("Klassisch"));
        assert_eq!(matching_title(&panels, Some(&Defaults::parse(DEFAULTS))), Some("MikOS-Standard"));

        // Ältere Fassungen legten Werte je Auflösung ab; eine Leiste links, über der Fenster liegen dürfen.
        write_panels(&env, "[Containments][3]\nplugin=org.kde.panel\nlocation=5\n",
                     "[PlasmaViews][Panel 3][Vertical1080]\npanelVisibility=3\nthickness=64\n[PlasmaViews][Panel 3]\nfloating=false\n");
        let panels = current_panels(&env);
        assert_eq!(panels, vec![PanelSketch { edge: "left", fill: true, height: 64, floating: false, hiding: "below", left: 0, center: 0, right: 0 }]);
        assert_eq!(describe(&panels), "Leiste links, Fenster liegen darüber");
        assert_eq!(matching_title(&panels, None), None);
        assert_eq!(describe(&[]), "Keine Leiste gefunden");
        assert_eq!(matching_title(&[], None), None);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn bei_mehreren_bildschirmen_zaehlt_der_erste() {
        let (env, root) = scratch("bildschirme");
        write_panels(&env, "[Containments][7]\nplugin=org.kde.panel\nlocation=3\nlastScreen=1\n\
                            [Containments][5]\nplugin=org.kde.panel\nlocation=4\nlastScreen=0\n\
                            [Containments][6]\nplugin=org.kde.panel\nlocation=0\nlastScreen=0\n", "");
        let panels = current_panels(&env);
        assert_eq!(panels.len(), 1);
        assert_eq!(panels[0].edge, "bottom");
        let _ = fs::remove_dir_all(root);
    }

    /// Jede Vorlage der Auswahl wird nach dem Anwenden an ihrer Form wiedererkannt: Die Zeichnung
    /// in der Auswahl und das, was das Skript einstellt, müssen zusammenpassen.
    #[test]
    fn vorlagen_setzen_was_ihre_zeichnung_zeigt() {
        for layout in catalog(None) {
            let Source::Script { script, .. } = layout.source else { continue };
            let mut seen = Vec::new();
            for block in script.split("new Panel").skip(1) {
                let value = |key: &str| block.lines().find_map(|l| l.split_once(&format!(".{key} = ")).map(|(_, v)| v.trim_end_matches(';').trim_matches('"').to_string()));
                seen.push((value("location").unwrap(), value("lengthMode").unwrap_or_else(|| "fill".into()) == "fill",
                           value("floating").unwrap() == "true", value("hiding").unwrap(), value("height").unwrap()));
            }
            let mut drawn: Vec<_> = layout.panels.iter().map(|p| (p.edge.to_string(), p.fill, p.floating, p.hiding.to_string(), p.height.to_string())).collect();
            seen.sort();
            drawn.sort();
            assert_eq!(seen, drawn, "Layout {}", layout.id);
        }
    }

    #[test]
    fn das_aktive_layout_markieren() {
        let (env, root) = scratch("aktiv");
        let d = Defaults::parse(DEFAULTS);
        let marked = |defaults: Option<&Defaults>| -> Vec<&'static str> {
            let mut entries = catalog(defaults);
            mark_current(&mut entries, &env, defaults);
            entries.iter().filter(|e| e.current).map(|e| e.id).collect()
        };
        assert!(marked(Some(&d)).is_empty(), "ohne Dateien von Plasma ist nichts markiert");

        // Leiste oben, Dock unten: eindeutig „Fokus“
        write_panels(&env, FOKUS_APPLETS, FOKUS_VIEWS);
        assert_eq!(marked(Some(&d)), ["fokus"]);

        // Eine schwebende Leiste unten haben zwei Vorlagen. Ohne Merkzettel gilt die erste …
        write_panels(&env, "[Containments][3]\nplugin=org.kde.panel\nlocation=4\n", "");
        assert_eq!(marked(Some(&d)), [MIKOS_ID]);
        assert_eq!(marked(None), ["klassisch"]);
        // … nach dem Anwenden von „Klassisch“ diese (die Attrappe ändert die Dateien nicht) …
        let mut r = RecordingRunner::default();
        assert!(apply(&mut r, &env, Some(&d), "klassisch", 1_796_835_900).0);
        assert_eq!(marked(Some(&d)), ["klassisch"]);
        assert_eq!(current_id(&env, &current_panels(&env), Some(&d)), Some("klassisch"));
        // … ein Merkzettel, der nicht zur Form passt, zählt nicht …
        write_panels(&env, FOKUS_APPLETS, FOKUS_VIEWS);
        assert_eq!(marked(Some(&d)), ["fokus"]);
        // … und nach „Rückgängig“ ist er weg.
        write_panels(&env, "[Containments][3]\nplugin=org.kde.panel\nlocation=4\n", "");
        assert!(restore(&mut r, &env).0);
        assert_eq!(marked(Some(&d)), [MIKOS_ID]);
        let _ = fs::remove_dir_all(root);
    }
}
