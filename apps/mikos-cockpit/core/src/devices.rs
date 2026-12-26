//! Geräte-Check (seit 0.49): Was ist angeschlossen, funktioniert es, und welches USB-Gerät hat sich abgemeldet?
//!
//! Alles hier liest nur: `/sys` (Netz, Funk, Kameras, Bildschirme, USB), `nmcli` (Signalstärke), `pactl` (Ton) und das
//! Protokoll des Kernels der letzten sieben Tage (`journalctl`). Der Anlass: Ein Logitech-Empfänger, der ab und zu weg
//! ist oder nach dem Standby nicht wiederkommt (Mike, 23.12.2026). Aus dem Protokoll lässt sich ablesen, ob nur das
//! Gerät verschwand oder das Dock mit allem daran – daran hängt, wo man sucht.
//!
//! Zwei Eingriffe gibt es, beide über `system-aendern` und erst nach einer Rückfrage: ein USB-Gerät neu verbinden und
//! das Stromsparen für ein Gerät ausschalten ([`plan`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::run::Runner;
use crate::system::{Places, Plan};

/// Wie viele Tage des Protokolls gelesen werden.
pub const DAYS: u32 = 7;
/// Hier steht, welche Geräte der Kernel nicht schlafen legen soll (schreibt `system-aendern usb-wach`).
pub const AWAKE_RULES: &str = "/etc/udev/rules.d/90-mikos-usb-wach.rules";
/// So viele Zeilen zeigt der Verlauf eines Geräts höchstens.
const HISTORY: usize = 24;
/// So lange nach dem Aufwachen gilt eine Abmeldung als Folge des Standbys (Sekunden).
const AFTER_RESUME: f64 = 60.0;
/// Meldet sich ein Gerät so schnell wieder an, hat es niemand umgesteckt (Sekunden).
const QUICK_RETURN: f64 = 10.0;
/// Ab so vielen Salven von Übertragungsfehlern bleibt ein abgezogenes Gerät als Hinweis in der Liste.
const TROUBLE: usize = 3;
/// So nah beieinander gelten zwei Abmeldungen als eine (Dock und alles daran; Sekunden).
const TOGETHER: f64 = 3.0;

/// Eine Zeile des Geräte-Checks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    /// `wlan`, `lan`, `bluetooth`, `ton`, `mikrofon`, `kamera`, `bildschirm`, `dock`
    pub kind: String,
    pub name: String,
    /// was gerade ist, in Worten
    pub detail: String,
    /// `gut`, `hinweis`, `fehlt` oder `info` (nichts zu bewerten)
    pub level: String,
}

/// Etwas, das mit einem USB-Gerät geschah.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    /// Sekunden seit 1970
    pub when: f64,
    /// `weg`, `da`, `schlaf`, `wach`, `start` oder `fehler`
    pub kind: String,
    pub text: String,
}

/// Ein USB-Gerät – angeschlossen, oder im Protokoll und jetzt weg.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsbDevice {
    /// Kennung `046d:c548`
    pub id: String,
    /// Anschluss, wie ihn der Kernel nennt (`3-4.1`)
    pub path: String,
    pub name: String,
    /// worüber es angeschlossen ist („am Notebook“ oder Name des Hubs)
    pub via: String,
    /// steckt es an einem Hub (Dock, Monitor)?
    pub hub: bool,
    pub present: bool,
    /// Der Kernel darf es schlafen legen (`power/control` = auto).
    pub saving: bool,
    /// Das Stromsparen ist für diese Kennung hier ausgeschaltet worden ([`AWAKE_RULES`]).
    pub awake: bool,
    /// Abmeldungen in den letzten [`DAYS`] Tagen
    pub drops: usize,
    /// davon solche, die niemand durch Umstecken erklärt
    pub odd: usize,
    /// `gut`, `hinweis` oder `fehlt`
    pub level: String,
    /// was auffällt und was man probieren kann (leer: nichts)
    pub advice: String,
    pub history: Vec<Event>,
}

/// Der Stand des Geräte-Checks.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Devices {
    pub checks: Vec<Check>,
    pub usb: Vec<UsbDevice>,
    /// Das Protokoll des Kernels ließ sich lesen.
    pub journal: bool,
    /// Der USB-Baustein selbst fiel in diesen Tagen aus (Zeitpunkt; 0: nein).
    pub controller_died: f64,
}

impl Devices {
    /// Als JSON für die Oberfläche.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    /// Als Text für die Konsole und den Bericht.
    pub fn text(&self) -> String {
        let mut out = String::from("Geräte:\n");
        for c in &self.checks {
            out.push_str(&format!("  [{}] {}: {}\n", c.level, c.name, c.detail));
        }
        out.push_str("USB:\n");
        for u in &self.usb {
            out.push_str(&format!("  [{}] {} ({}, {}, Anschluss {}); abgemeldet: {}, auffällig: {}{}\n", u.level, u.name, u.id, u.via, u.path, u.drops, u.odd,
                                  if u.saving { "; Stromsparen an" } else { "" }));
            for e in &u.history {
                out.push_str(&format!("      {:.0} {}\n", e.when, e.text));
            }
        }
        if !self.journal {
            out.push_str("Das Protokoll des Kernels ließ sich nicht lesen.\n");
        }
        if self.controller_died > 0.0 {
            out.push_str(&format!("Der USB-Baustein fiel aus: {:.0}\n", self.controller_died));
        }
        out
    }
}

fn read(path: &Path) -> String {
    fs::read(path).map(|b| String::from_utf8_lossy(&b).trim().to_string()).unwrap_or_default()
}

/// Die Namen in einem Ordner, sortiert (leer, wenn es ihn nicht gibt).
fn names(path: &Path) -> Vec<String> {
    let mut list: Vec<String> = fs::read_dir(path).map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    list.sort();
    list
}

fn check(kind: &str, name: &str, detail: impl Into<String>, level: &str) -> Check {
    Check { kind: kind.into(), name: name.into(), detail: detail.into(), level: level.into() }
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| (*a).to_string()).collect()
}

/// Ist die Funkart gesperrt (Flugmodus, Taste)? `wlan` oder `bluetooth`.
fn blocked(places: &Places, kind: &str) -> bool {
    let base = places.at("/sys/class/rfkill");
    names(&base).iter().map(|n| base.join(n)).any(|d| read(&d.join("type")) == kind && (read(&d.join("soft")) == "1" || read(&d.join("hard")) == "1"))
}

fn network(runner: &mut dyn Runner, places: &Places, out: &mut Vec<Check>) {
    let base = places.at("/sys/class/net");
    let all = names(&base);
    let up = |n: &String| read(&base.join(n).join("operstate")) == "up";
    // echte Netzwerkkarten: mit Gerät dahinter, Ethernet, kein WLAN
    let wired: Vec<&String> = all.iter().filter(|n| base.join(n).join("device").exists() && !base.join(n).join("wireless").exists() && read(&base.join(n).join("type")) == "1").collect();
    let wired_up = wired.iter().any(|n| up(n));
    let wifi: Vec<&String> = all.iter().filter(|n| base.join(n).join("wireless").exists()).collect();
    if !wifi.is_empty() {
        out.push(if blocked(places, "wlan") {
            check("wlan", "WLAN", "ausgeschaltet (Flugmodus oder Taste)", "hinweis")
        } else if wifi.iter().any(|n| up(n)) {
            // Signalstärke des verbundenen Netzes, ohne neu zu suchen; der Name des Netzes wird nicht gelesen
            let signal = runner.run("nmcli", &args(&["-t", "-f", "IN-USE,SIGNAL", "device", "wifi", "list", "--rescan", "no"])).ok().filter(|o| o.code == 0)
                .and_then(|o| o.text.lines().find_map(|l| l.strip_prefix("*:").and_then(|s| s.trim().parse::<u32>().ok())));
            match signal {
                Some(s) if s < 35 => check("wlan", "WLAN", format!("verbunden, Signal schwach ({s} %)"), "hinweis"),
                Some(s) => check("wlan", "WLAN", format!("verbunden, Signal {} ({s} %)", if s >= 65 { "gut" } else { "mittel" }), "gut"),
                None => check("wlan", "WLAN", "verbunden", "gut"),
            }
        } else {
            check("wlan", "WLAN", if wired_up { "nicht verbunden – das Netz kommt über das Kabel" } else { "nicht verbunden" }, if wired_up { "info" } else { "hinweis" })
        });
    }
    if !wired.is_empty() {
        let speed = wired.iter().filter(|n| up(n)).filter_map(|n| read(&base.join(n).join("speed")).parse::<i64>().ok()).filter(|s| *s > 0).max();
        out.push(match (wired_up, speed) {
            (true, Some(s)) if s < 1000 => check("lan", "Netzwerkkabel", format!("verbunden mit {s} Mbit/s – für heutige Netze langsam, oft liegt es am Kabel"), "hinweis"),
            (true, Some(s)) => check("lan", "Netzwerkkabel", format!("verbunden mit {}", if s % 1000 == 0 { format!("{} Gbit/s", s / 1000) } else { format!("{s} Mbit/s") }), "gut"),
            (true, None) => check("lan", "Netzwerkkabel", "verbunden", "gut"),
            (false, _) => check("lan", "Netzwerkkabel", "nicht angeschlossen", "info"),
        });
    }
    if names(&places.at("/sys/class/bluetooth")).iter().any(|n| n.starts_with("hci") && !n.contains(':')) {
        out.push(if blocked(places, "bluetooth") {
            check("bluetooth", "Bluetooth", "ausgeschaltet", "info")
        } else {
            check("bluetooth", "Bluetooth", "eingeschaltet", "gut")
        });
    }
}

fn pactl(runner: &mut dyn Runner, what: &[&str]) -> serde_json::Value {
    // feste Sprache: pactl setzt sonst Zahlen und Namen nach der eingestellten Sprache, auch im JSON
    let mut list = args(&["LC_ALL=C", "pactl", "--format=json"]);
    list.extend(args(what));
    runner.run("env", &list).ok().filter(|o| o.code == 0).and_then(|o| serde_json::from_str(o.text.trim()).ok()).unwrap_or(serde_json::Value::Null)
}

fn sound(runner: &mut dyn Runner, out: &mut Vec<Check>) {
    let info = pactl(runner, &["info"]);
    if info.is_null() {
        out.push(check("ton", "Lautsprecher", "Der Tondienst antwortet nicht. Ab- und wieder anmelden startet ihn neu.", "fehlt"));
        return;
    }
    let text = |v: &serde_json::Value, key: &str| v.get(key).and_then(|x| x.as_str()).unwrap_or("").to_string();
    for (kind, name, list, default) in [("ton", "Lautsprecher", "sinks", "default_sink_name"), ("mikrofon", "Mikrofon", "sources", "default_source_name")] {
        let all = pactl(runner, &["list", list]);
        let devices: Vec<&serde_json::Value> =
            all.as_array().map(|a| a.iter().filter(|d| !text(d, "name").ends_with(".monitor") && text(d, "name") != "auto_null").collect()).unwrap_or_default();
        let chosen = devices.iter().find(|d| text(d, "name") == text(&info, default)).or(devices.first());
        out.push(match chosen {
            None if kind == "ton" => check(kind, name, "keine Tonausgabe gefunden", "fehlt"),
            None => check(kind, name, "keins gefunden", "info"),
            Some(d) => {
                let more = if devices.len() > 1 { format!(" · {} zur Wahl", devices.len()) } else { String::new() };
                let label = text(d, "description");
                if d.get("mute").and_then(|m| m.as_bool()) == Some(true) {
                    check(kind, name, format!("{label} – stummgeschaltet{more}"), "hinweis")
                } else {
                    check(kind, name, format!("{label}{more}"), "gut")
                }
            }
        });
    }
}

/// Der Name eines Bildschirms aus seiner Selbstauskunft (EDID, Feld 0xFC). Leer: Er nennt keinen (Notebook-Bildschirme).
pub fn edid_name(edid: &[u8]) -> String {
    if edid.len() < 128 || edid[..8] != [0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0] {
        return String::new();
    }
    [54usize, 72, 90, 108]
        .iter()
        .map(|o| &edid[*o..*o + 18])
        .find(|d| d[..5] == [0, 0, 0, 0xfc, 0])
        .map(|d| d[5..].iter().take_while(|b| **b != b'\n').filter(|b| (0x20..0x7f).contains(*b)).map(|b| *b as char).collect::<String>().trim().to_string())
        .unwrap_or_default()
}

/// Ein angeschlossener Bildschirm.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Screen {
    /// Anschluss (`eDP-1`, `DP-5`)
    pub port: String,
    /// Name aus der Selbstauskunft (leer: keiner)
    pub name: String,
    /// beste Auflösung („5120x1440“)
    pub mode: String,
    /// der eingebaute Bildschirm eines Notebooks
    pub internal: bool,
    /// Hersteller, Modell und Seriennummer aus der Selbstauskunft (16 Hexziffern; leer: keine) – derselbe Bildschirm hat
    /// sie an jedem Anschluss
    pub id: String,
}

/// Die angeschlossenen Bildschirme, der eingebaute zuerst.
pub fn screens(places: &Places) -> Vec<Screen> {
    let base = places.at("/sys/class/drm");
    let mut list: Vec<Screen> = names(&base)
        .iter()
        .filter_map(|n| n.split_once('-').map(|(card, port)| (n, card, port)))
        .filter(|(n, card, _)| card.starts_with("card") && read(&base.join(n).join("status")) == "connected")
        .map(|(n, _, port)| (n, port.to_string(), fs::read(base.join(n).join("edid")).unwrap_or_default()))
        .map(|(n, port, edid)| Screen {
            port,
            name: edid_name(&edid),
            id: edid.get(8..16).map(|b| b.iter().map(|v| format!("{v:02x}")).collect()).unwrap_or_default(),
            mode: read(&base.join(n).join("modes")).lines().next().unwrap_or("").to_string(),
            internal: ["eDP", "LVDS", "DSI"].iter().any(|p| n.split_once('-').is_some_and(|(_, port)| port.starts_with(p))),
        })
        .collect();
    list.sort_by_key(|s| !s.internal);
    list
}

fn things(places: &Places, out: &mut Vec<Check>) {
    let video = places.at("/sys/class/video4linux");
    let mut cameras: Vec<String> = Vec::new();
    for n in names(&video) {
        let d = video.join(&n);
        // je Kamera gibt es mehrere Knoten; der erste (index 0) steht für das Gerät
        let name = read(&d.join("name")).split(':').next().unwrap_or("").trim().to_string();
        if read(&d.join("index")) == "0" && !name.is_empty() && !cameras.contains(&name) {
            cameras.push(name);
        }
    }
    out.push(if cameras.is_empty() { check("kamera", "Kamera", "keine gefunden", "info") } else { check("kamera", "Kamera", cameras.join(" · "), "gut") });
    let screens = screens(places);
    if !screens.is_empty() {
        let text = |s: &Screen| {
            let name = if s.internal { "eingebaut" } else if s.name.is_empty() { &s.port } else { &s.name };
            if s.mode.is_empty() { name.to_string() } else { format!("{name} ({})", s.mode.replace('x', " × ")) }
        };
        out.push(check("bildschirm", if screens.len() == 1 { "Bildschirm" } else { "Bildschirme" }, screens.iter().map(text).collect::<Vec<_>>().join(" · "), "gut"));
    }
    let tb = places.at("/sys/bus/thunderbolt/devices");
    let docks: Vec<String> = names(&tb)
        .iter()
        // „0-0“ ist der Rechner selbst
        .filter(|n| n.contains('-') && !n.ends_with("-0") && !n.contains(':') && !n.contains('.'))
        .map(|n| read(&tb.join(n).join("device_name")))
        .filter(|n| !n.is_empty())
        .collect();
    if !docks.is_empty() {
        out.push(check("dock", "Dock (Thunderbolt)", docks.join(" · "), "gut"));
    }
}

// --- USB -------------------------------------------------------------------------------------------

/// Ist das der Anschluss eines USB-Geräts (`3-4.1`)? Schnittstellen (`3-4:1.0`) und die Wurzeln (`usb3`) sind keine.
pub fn is_usb_path(path: &str) -> bool {
    let Some((bus, ports)) = path.split_once('-') else { return false };
    let number = |s: &str| !s.is_empty() && s.len() <= 3 && s.bytes().all(|b| b.is_ascii_digit());
    path.len() <= 32 && number(bus) && ports.split('.').all(number)
}

/// Der Anschluss darüber: `3-4.1` → `3-4` → `usb3`.
pub fn parent(path: &str) -> String {
    match path.rsplit_once('.') {
        Some((up, _)) => up.to_string(),
        None => format!("usb{}", path.split('-').next().unwrap_or("")),
    }
}

/// Ein Name, unter dem man das Gerät erkennt.
fn device_name(id: &str, maker: &str, product: &str) -> String {
    match id {
        "046d:c548" => return "Logitech-Empfänger (Bolt)".into(),
        "046d:c52b" | "046d:c532" => return "Logitech-Empfänger (Unifying)".into(),
        _ if id.starts_with("046d:") && product.contains("Receiver") => return "Logitech-Empfänger".into(),
        _ => {}
    }
    // „Dell Inc.“ → „Dell“, „Samsung Electronics Co., Ltd.“ → „Samsung Electronics“
    let maker = [" Inc", " Co.", " Corp", " Ltd", " GmbH"].iter().filter_map(|s| maker.find(s)).min().map_or(maker, |i| &maker[..i]).trim_end_matches(['.', ',', ' ']);
    match (maker.is_empty(), product.is_empty()) {
        (_, true) if maker.is_empty() => format!("USB-Gerät {id}"),
        (_, true) => format!("{maker} ({id})"),
        (true, _) => product.to_string(),
        // Der Hersteller steht schon im Namen („Apple Inc.“ und „Apple Keyboard“)
        _ if maker.split_whitespace().next().is_some_and(|w| product.to_lowercase().contains(&w.to_lowercase())) => product.to_string(),
        _ => format!("{maker} {product}"),
    }
}

struct Plugged {
    id: String,
    name: String,
    hub: bool,
    saving: bool,
}

/// Was angeschlossen ist: Anschluss → Gerät (auch Hubs).
fn plugged(places: &Places) -> BTreeMap<String, Plugged> {
    let base = places.at("/sys/bus/usb/devices");
    names(&base)
        .into_iter()
        .filter(|n| is_usb_path(n))
        .map(|n| {
            let d = base.join(&n);
            let get = |f: &str| read(&d.join(f));
            let id = format!("{}:{}", get("idVendor"), get("idProduct")).to_lowercase();
            let name = device_name(&id, &get("manufacturer"), &get("product"));
            let hub = get("bDeviceClass") == "09";
            let saving = get("power/control") == "auto";
            (n, Plugged { id, name, hub, saving })
        })
        .collect()
}

/// Eine Zeile aus dem Protokoll des Kernels, soweit sie hier zählt.
#[derive(Debug, Clone, PartialEq)]
enum Line {
    Found { path: String, id: String },
    Product { path: String, text: String },
    Maker { path: String, text: String },
    Gone { path: String },
    Trouble { path: String },
    Sleep,
    Wake,
    Boot,
    Died,
}

fn parse_line(line: &str) -> Option<(f64, Line)> {
    // „1797613572.123456 rechner kernel: usb 3-4.1: USB disconnect, device number 12“
    let (when, rest) = line.split_once(' ')?;
    let when: f64 = when.parse().ok()?;
    let message = rest.split_once("kernel: ")?.1;
    let what = if message.starts_with("Linux version ") {
        Line::Boot
    } else if message.starts_with("PM: suspend entry") || message.starts_with("PM: hibernation: hibernation entry") {
        Line::Sleep
    } else if message.starts_with("PM: suspend exit") || message.starts_with("PM: hibernation: hibernation exit") {
        Line::Wake
    } else if message.starts_with("xhci_hcd ") && (message.contains("HC died") || message.contains("assume dead")) {
        Line::Died
    } else {
        let (path, text) = message.strip_prefix("usb ")?.split_once(": ")?;
        if !is_usb_path(path) {
            return None;
        }
        let path = path.to_string();
        if let Some(ids) = text.strip_prefix("New USB device found, idVendor=") {
            let (vendor, rest) = ids.split_once(", idProduct=")?;
            let product = rest.split(',').next()?.trim();
            Line::Found { path, id: format!("{vendor}:{product}").to_lowercase() }
        } else if let Some(p) = text.strip_prefix("Product: ") {
            Line::Product { path, text: p.trim().to_string() }
        } else if let Some(m) = text.strip_prefix("Manufacturer: ") {
            Line::Maker { path, text: m.trim().to_string() }
        } else if text.starts_with("USB disconnect") {
            Line::Gone { path }
        } else if text.contains("error -") || text.starts_with("gone after usb resume") {
            Line::Trouble { path }
        } else {
            return None;
        }
    };
    Some((when, what))
}

/// Was über ein Gerät im Protokoll steht, während es gelesen wird.
#[derive(Default)]
struct Track {
    path: String,
    maker: String,
    product: String,
    /// Abmeldungen: Zeitpunkt, Anschluss, nach dem Aufwachen?, wieder da nach … Sekunden (None: nicht mehr)
    drops: Vec<Loss>,
    history: Vec<Event>,
    /// Salven von Übertragungsfehlern (höchstens eine je Minute gezählt)
    trouble: usize,
}

struct Loss {
    when: f64,
    path: String,
    after_sleep: bool,
    back: Option<f64>,
    /// Danach startete der Rechner neu – ob es sonst wiedergekommen wäre, ist offen.
    closed: bool,
}

fn event(when: f64, kind: &str, text: impl Into<String>) -> Event {
    Event { when, kind: kind.into(), text: text.into() }
}

/// Liest das Protokoll und ordnet zu, welches Gerät wann verschwand. `now`: was gerade angeschlossen ist.
fn history(log: &str, now: &BTreeMap<String, Plugged>) -> (BTreeMap<String, Track>, f64) {
    let lines: Vec<(f64, Line)> = log.lines().filter_map(parse_line).collect();
    let mut tracks: BTreeMap<String, Track> = BTreeMap::new();
    // Anschluss → Kennung, so wie es gerade steckt
    let mut at: BTreeMap<String, String> = BTreeMap::new();
    // Anschluss → Kennung, die dort zuletzt angemeldet war: Scheitert das Anmelden, meldet der Kernel nur noch
    // Fehler am Anschluss, ohne Kennung – sie gehören zu dem, was dort zuletzt steckte.
    let mut last_at: BTreeMap<String, String> = BTreeMap::new();
    let mut hubs: BTreeSet<String> = now.iter().filter(|(_, p)| p.hub).map(|(_, p)| p.id.clone()).collect();
    let (mut asleep, mut woke, mut died) = (false, f64::MIN, 0.0);
    let gone: Vec<(f64, String)> = lines.iter().filter_map(|(t, l)| if let Line::Gone { path } = l { Some((*t, path.clone())) } else { None }).collect();
    for (when, line) in &lines {
        match line {
            Line::Boot => {
                at.clear();
                asleep = false;
                for t in tracks.values_mut() {
                    if let Some(d) = t.drops.last_mut().filter(|d| d.back.is_none()) {
                        d.closed = true;
                    }
                    if t.history.last().is_some_and(|e| e.kind == "weg" || e.kind == "fehler") {
                        t.history.push(event(*when, "start", "Rechner gestartet"));
                    }
                }
            }
            Line::Sleep => asleep = true,
            Line::Wake => {
                asleep = false;
                woke = *when;
            }
            Line::Died => died = *when,
            Line::Found { path, id } => {
                at.insert(path.clone(), id.clone());
                last_at.insert(path.clone(), id.clone());
                let t = tracks.entry(id.clone()).or_default();
                t.path = path.clone();
                if let Some(d) = t.drops.last_mut().filter(|d| d.back.is_none() && !d.closed) {
                    d.back = Some(when - d.when);
                    t.history.push(event(*when, "da", "wieder angemeldet"));
                }
            }
            Line::Product { path, text } => {
                if let Some(t) = at.get(path).and_then(|id| tracks.get_mut(id)) {
                    t.product = text.clone();
                }
            }
            Line::Maker { path, text } => {
                if let Some(t) = at.get(path).and_then(|id| tracks.get_mut(id)) {
                    t.maker = text.clone();
                }
            }
            Line::Trouble { path } => {
                let id = at.get(path).cloned().or_else(|| last_at.get(path).cloned()).or_else(|| now.get(path).map(|p| p.id.clone()));
                if let Some(t) = id.map(|id| tracks.entry(id).or_default()) {
                    // Solche Meldungen kommen in Salven – eine je Minute genügt
                    if !t.history.last().is_some_and(|e| e.kind == "fehler" && when - e.when < 60.0) {
                        t.history.push(event(*when, "fehler", "Übertragungsfehler am Anschluss"));
                        t.trouble += 1;
                        if t.path.is_empty() {
                            t.path = path.clone();
                        }
                    }
                }
            }
            Line::Gone { path } => {
                // Beim Lesebeginn schon angesteckt: Das Protokoll nennt die Kennung nicht, der jetzige Stand vielleicht
                let Some(id) = at.remove(path).or_else(|| now.get(path).map(|p| p.id.clone())) else { continue };
                // Ein Hub, an dem noch etwas hing: Der ist kein eigener Eintrag wert, zählt aber für „zusammen mit“
                if gone.iter().any(|(t, p)| (t - when).abs() <= TOGETHER && parent(p) == *path) {
                    hubs.insert(id.clone());
                }
                let after_sleep = asleep || (when - woke >= 0.0 && when - woke <= AFTER_RESUME);
                let together = with_hub(&gone, path, *when);
                let t = tracks.entry(id).or_default();
                t.path = path.clone();
                if after_sleep {
                    t.history.push(event(if asleep { *when } else { woke }, "wach", "Rechner aufgewacht"));
                }
                t.history.push(event(*when, "weg", if together { "abgemeldet, zusammen mit dem Hub oder Dock" } else { "abgemeldet, nur dieses Gerät" }));
                t.drops.push(Loss { when: *when, path: path.clone(), after_sleep, back: None, closed: false });
            }
        }
    }
    tracks.retain(|id, _| !hubs.contains(id));
    (tracks, died)
}

/// Verschwand zur selben Zeit ein Hub, an dem dieser Anschluss hängt?
fn with_hub(gone: &[(f64, String)], path: &str, when: f64) -> bool {
    let prefix = |p: &str| path.len() > p.len() && path.starts_with(p) && path.as_bytes()[p.len()] == b'.';
    gone.iter().any(|(t, p)| (t - when).abs() <= TOGETHER && prefix(p))
}

/// Setzt Anschluss und Protokoll zusammen: jedes Gerät mit dem, was auffällt.
fn usb(places: &Places, log: Option<&str>) -> (Vec<UsbDevice>, f64) {
    let now = plugged(places);
    let (mut tracks, died) = history(log.unwrap_or(""), &now);
    let gone: Vec<(f64, String)> =
        log.unwrap_or("").lines().filter_map(parse_line).filter_map(|(t, l)| if let Line::Gone { path } = l { Some((t, path)) } else { None }).collect();
    let via = |path: &str| -> (String, bool) {
        let up = parent(path);
        match now.get(&up) {
            Some(hub) => (format!("an {}", hub.name), true),
            None if path.contains('.') => ("an einem Hub oder Dock".into(), true),
            None => ("direkt am Rechner".into(), false),
        }
    };
    let rules = read(&places.at(AWAKE_RULES));
    let awake = |id: &str| id.split_once(':').is_some_and(|(v, p)| rules.lines().any(|l| l.contains(&format!("ATTR{{idVendor}}==\"{v}\", ATTR{{idProduct}}==\"{p}\""))));
    let mut list = Vec::new();
    for (path, dev) in now.iter().filter(|(_, d)| !d.hub) {
        let track = tracks.remove(&dev.id).unwrap_or_default();
        let (via, hub) = via(path);
        list.push(judge(UsbDevice { id: dev.id.clone(), path: path.clone(), name: dev.name.clone(), via, hub, present: true, saving: dev.saving, awake: awake(&dev.id), ..UsbDevice::default() }, track, &gone, &now));
    }
    // Im Protokoll, aber nicht mehr da: nur, wenn es nicht nach Abziehen aussieht – oder wenn der Anschluss vorher
    // gehäuft Übertragungsfehler meldete (seit 0.51.1). Sonst verschwände das Auffällige mit dem Abziehen aus der
    // Liste: Mikes Logitech-Empfänger hatte am 25.12.2026 Dutzende Fehler und fehlte danach hier.
    for (id, track) in tracks {
        let troubled = track.trouble >= TROUBLE;
        if !troubled && track.drops.last().is_none_or(|d| d.back.is_some() || d.closed) {
            continue;
        }
        let (via, hub) = via(&track.path);
        let name = device_name(&id, &track.maker, &track.product);
        let dev_id = id.clone();
        let dev = judge(UsbDevice { id, path: track.path.clone(), name, via, hub, present: false, awake: awake(&dev_id), ..UsbDevice::default() }, track, &gone, &now);
        if dev.level == "fehlt" || troubled {
            list.push(dev);
        }
    }
    let rank = |l: &str| match l { "fehlt" => 0, "hinweis" => 1, _ => 2 };
    list.sort_by(|a, b| rank(&a.level).cmp(&rank(&b.level)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    (list, died)
}

/// Bewertet ein Gerät nach seinem Verlauf.
fn judge(mut dev: UsbDevice, track: Track, gone: &[(f64, String)], now: &BTreeMap<String, Plugged>) -> UsbDevice {
    let present = dev.present;
    let odd = |d: &Loss| {
        if with_hub(gone, &d.path, d.when) {
            // Das Dock ging mit: nur auffällig, wenn es wieder da ist und das Gerät nicht
            d.back.is_none() && !d.closed && d.after_sleep && !present && now.contains_key(&parent(&d.path))
        } else {
            d.after_sleep || d.back.is_some_and(|b| b <= QUICK_RETURN)
        }
    };
    dev.drops = track.drops.len();
    dev.odd = track.drops.iter().filter(|d| odd(d)).count();
    let sleep = track.drops.iter().filter(|d| odd(d) && d.after_sleep).count();
    // „fehlt“ heißt: Es ist weg, ohne dass es nach Abziehen aussieht. Ein Gerät mit gehäuften Übertragungsfehlern
    // gilt dagegen als abgezogen, wenn seine letzte Abmeldung nicht am Standby hing oder der Rechner seither neu
    // startete – auch wenn es sich davor oft kurz ab- und wieder angemeldet hat (0.51.1 nannte Mikes Empfänger
    // mit 188 Abmeldungen „fehlt – seit dem letzten Aufwachen weg“, obwohl er abgezogen war).
    let many_errors = track.trouble >= TROUBLE;
    let last_open_after_sleep = track.drops.last().is_some_and(|d| d.back.is_none() && !d.closed && d.after_sleep);
    let missing = !dev.present && dev.odd > 0 && (last_open_after_sleep || !many_errors);
    // Abgezogen nach gehäuften Übertragungsfehlern: ein Hinweis, solange das Protokoll sie zeigt
    let troubled = !dev.present && !missing && many_errors;
    dev.level = if missing {
        "fehlt"
    } else if (dev.present && dev.odd >= 2) || troubled {
        "hinweis"
    } else {
        "gut"
    }
    .into();
    if dev.level != "gut" {
        let what = if troubled && dev.odd == 0 {
            format!("Nicht mehr angesteckt. Davor meldete der Anschluss in {DAYS} Tagen {}-mal Übertragungsfehler – das spricht für das Gerät, die Buchse oder den Kontakt.", track.trouble)
        } else if troubled {
            format!(
                "Nicht mehr angesteckt. Davor meldete der Anschluss in {DAYS} Tagen {}-mal Übertragungsfehler, und das Gerät meldete sich {}-mal kurz ab – das spricht für das Gerät, die Buchse oder den Kontakt.",
                track.trouble, dev.odd
            )
        } else if !dev.present {
            "Seit dem letzten Aufwachen weg.".to_string()
        } else if sleep == dev.odd {
            format!("In {DAYS} Tagen {}-mal nach dem Standby abgemeldet, ohne dass das Dock beteiligt war.", dev.odd)
        } else {
            format!("In {DAYS} Tagen {}-mal kurz abgemeldet, ohne dass das Dock beteiligt war.", dev.odd)
        };
        let try_this = if troubled {
            "Nimm beim nächsten Mal einen anderen Anschluss oder ein kurzes Verlängerungskabel, weg von USB-3-Geräten."
        } else if dev.saving {
            "Das Stromsparen für dieses Gerät ist an; schalte es zuerst aus."
        } else if dev.hub {
            "Stecke es zum Vergleich direkt an den Rechner."
        } else {
            "Nimm zum Vergleich einen anderen Anschluss oder ein kurzes Verlängerungskabel, weg von USB-3-Geräten."
        };
        dev.advice = format!("{what} {try_this}");
    }
    let skip = track.history.len().saturating_sub(HISTORY);
    dev.history = track.history.into_iter().skip(skip).collect();
    dev
}

/// Alles einlesen.
pub fn read_all(runner: &mut dyn Runner, places: &Places) -> Devices {
    let mut checks = Vec::new();
    network(runner, places, &mut checks);
    sound(runner, &mut checks);
    things(places, &mut checks);
    let log = runner
        .run("journalctl", &args(&["_TRANSPORT=kernel", &format!("--since=-{DAYS}days"), "-o", "short-unix", "--no-pager", "--grep", "^usb [0-9]|^PM: (suspend|hibernation)|^Linux version|^xhci_hcd .*(died|dead)"]))
        .ok()
        // Rückgabewert 1 heißt bei einer Suche auch: nichts gefunden
        .filter(|o| o.code <= 1 && !o.text.contains("insufficient permissions") && !o.text.contains("not seeing messages from other users"))
        .map(|o| o.text);
    let (usb, controller_died) = usb(places, log.as_deref());
    Devices { checks, usb, journal: log.is_some(), controller_died }
}

/// Der Testton als WAV-Datei: erst links, dann rechts, leise und mit weichem Anfang und Ende.
pub fn test_tone() -> Vec<u8> {
    const RATE: u32 = 48_000;
    let part = RATE as usize * 7 / 10;
    let gap = RATE as usize / 5;
    let mut samples: Vec<i16> = Vec::new();
    for (left, hz) in [(true, 440.0f64), (false, 554.37)] {
        for i in 0..part {
            let fade = (i.min(part - i) as f64 / (f64::from(RATE) * 0.03)).min(1.0);
            let v = ((i as f64 * hz * std::f64::consts::TAU / f64::from(RATE)).sin() * fade * 6500.0) as i16;
            samples.extend(if left { [v, 0] } else { [0, v] });
        }
        samples.extend(std::iter::repeat_n(0, gap * 2));
    }
    let data: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    let size = data.len() as u32;
    let mut out = b"RIFF".to_vec();
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([1u16, 2].iter().flat_map(|v| v.to_le_bytes()));
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 4).to_le_bytes());
    out.extend([4u16, 16].iter().flat_map(|v| v.to_le_bytes()));
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    out.extend(data);
    out
}

/// Wie laut ein Stück Aufnahme ist (16 Bit, ein Kanal), von 0 (Stille, unter -60 dB) bis 1 (voll ausgesteuert).
pub fn loudness(pcm: &[u8]) -> f64 {
    let n = pcm.len() / 2;
    if n == 0 {
        return 0.0;
    }
    let sum: f64 = pcm.as_chunks::<2>().0.iter().map(|b| f64::from(i16::from_le_bytes(*b)) / 32768.0).map(|v| v * v).sum();
    let db = 10.0 * (sum / n as f64).max(1e-12).log10();
    ((db + 60.0) / 60.0).clamp(0.0, 1.0)
}

/// Was ein Eingriff täte – für die Rückfrage. `verbinden` und `wach` nehmen die Kennung und den Anschluss eines Geräts
/// aus dem gelesenen Stand (`046d:c548`, `3-4.1`), `schlafen` dieselben.
pub fn plan(devices: &Devices, kind: &str, id: &str, path: &str) -> Result<Plan, String> {
    let dev = devices.usb.iter().find(|u| u.id == id && u.path == path).ok_or("Dieses Gerät steht nicht mehr in der Liste – neu einlesen.")?;
    match kind {
        "verbinden" => {
            let target = if dev.present { dev.path.clone() } else { parent(&dev.path) };
            if !is_usb_path(&target) {
                // Darüber käme nur noch der Baustein des Rechners, und daran hängen alle Geräte
                return Err(format!("{} steckte direkt am Rechner. Zieh es ab und stecke es wieder ein.", dev.name));
            }
            Ok(Plan {
                title: format!("{} neu verbinden?", dev.name),
                lines: vec![if dev.present {
                    "Der Kernel meldet das Gerät ab und sofort wieder an, wie beim Aus- und Einstecken.".into()
                } else {
                    "Der Kernel meldet den Anschluss, an dem es hing, ab und sofort wieder an – mit allem, was dort sonst noch steckt.".into()
                }],
                note: "Hängt dort eine Platte oder ein USB-Stick, bricht das Werkzeug ab, damit keine Daten verloren gehen. Halte die Tastatur des Notebooks bereit.".into(),
                confirm: "Neu verbinden".into(),
                done: format!("{}: neu angemeldet.", dev.name),
                args: vec!["usb-verbinden".into(), target],
            })
        }
        "wach" => Ok(Plan {
            title: format!("Stromsparen für {} ausschalten?", dev.name),
            lines: vec!["Der Kernel legt dieses Gerät dann nicht mehr schlafen, auch nach einem Neustart nicht.".into(),
                        "Eingetragen in /etc/udev/rules.d/90-mikos-usb-wach.rules, nur für diese Kennung.".into()],
            note: "Es braucht dann etwas mehr Strom. Zurück geht es hier mit „Stromsparen erlauben“.".into(),
            confirm: "Ausschalten".into(),
            done: format!("Stromsparen für {} ist aus.", dev.name),
            args: vec!["usb-wach".into(), dev.id.clone(), "an".into()],
        }),
        "schlafen" => Ok(Plan {
            title: format!("Stromsparen für {} wieder erlauben?", dev.name),
            lines: vec!["Der Eintrag für diese Kennung verschwindet aus /etc/udev/rules.d/90-mikos-usb-wach.rules.".into()],
            note: "Danach gilt wieder die Vorgabe des Systems.".into(),
            confirm: "Erlauben".into(),
            done: format!("Für {} gilt wieder die Vorgabe.", dev.name),
            args: vec!["usb-wach".into(), dev.id.clone(), "aus".into()],
        }),
        _ => Err(format!("Unbekannter Eingriff: {kind}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Output;

    struct Fake(Vec<(&'static str, i32, String)>, Vec<String>);

    impl Runner for Fake {
        fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
            let call = format!("{program} {}", args.join(" "));
            self.1.push(call.clone());
            self.0.iter().find(|(start, _, _)| call.starts_with(start)).map(|(_, code, text)| Output { code: *code, text: text.clone() }).ok_or_else(|| "fehlt".to_string())
        }
    }

    struct Root(std::path::PathBuf);

    impl Root {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("mikos-geraete-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn write(&self, rel: &str, text: &str) {
            let p = self.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }

        fn usb(&self, path: &str, id: &str, maker: &str, product: &str, class: &str, control: &str) {
            let (v, p) = id.split_once(':').unwrap();
            for (f, text) in [("idVendor", v), ("idProduct", p), ("manufacturer", maker), ("product", product), ("bDeviceClass", class), ("power/control", control)] {
                self.write(&format!("sys/bus/usb/devices/{path}/{f}"), &format!("{text}\n"));
            }
        }

        fn places(&self) -> Places {
            Places::under(&self.0)
        }
    }

    impl std::ops::Drop for Root {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn line(when: f64, text: &str) -> String {
        format!("{when:.6} rechner kernel: {text}\n")
    }

    fn plug(when: f64, path: &str, id: &str, maker: &str, product: &str) -> String {
        let (v, p) = id.split_once(':').unwrap();
        line(when, &format!("usb {path}: new full-speed USB device number 12 using xhci_hcd"))
            + &line(when, &format!("usb {path}: New USB device found, idVendor={v}, idProduct={p}, bcdDevice= 5.01"))
            + &line(when, &format!("usb {path}: Product: {product}"))
            + &line(when, &format!("usb {path}: Manufacturer: {maker}"))
    }

    fn unplug(when: f64, path: &str) -> String {
        line(when, &format!("usb {path}: USB disconnect, device number 12"))
    }

    #[test]
    fn paths() {
        assert!(is_usb_path("3-4.1") && is_usb_path("1-10") && is_usb_path("3-4.1.2"));
        for bad in ["usb3", "3-4:1.0", "3-", "-4", "3-4.", "../x", "3-4/..", ""] {
            assert!(!is_usb_path(bad), "{bad}");
        }
        assert_eq!((parent("3-4.1").as_str(), parent("3-4").as_str()), ("3-4", "usb3"));
    }

    #[test]
    fn receiver_alone_after_sleep() {
        // Der Empfänger verschwindet zweimal beim Aufwachen, das Dock bleibt
        let r = Root::new("allein");
        r.usb("3-4", "0bda:5411", "Dell", "Dock WD19", "09", "auto");
        r.usb("3-4.1", "046d:c548", "Logitech", "USB Receiver", "00", "on");
        let mut log = line(1000.0, "Linux version 7.3.10-arch1-1") + &plug(1001.0, "3-4", "0bda:5411", "Dell", "Dock WD19") + &plug(1002.0, "3-4.1", "046d:c548", "Logitech", "USB Receiver");
        for t in [5000.0, 9000.0] {
            log += &(line(t, "PM: suspend entry (s2idle)") + &unplug(t + 100.0, "3-4.1") + &line(t + 101.0, "PM: suspend exit") + &plug(t + 130.0, "3-4.1", "046d:c548", "Logitech", "USB Receiver"));
        }
        let (list, died) = usb(&r.places(), Some(&log));
        assert_eq!((list.len(), died), (1, 0.0), "der Hub ist kein eigener Eintrag");
        let d = &list[0];
        assert_eq!((d.name.as_str(), d.via.as_str(), d.level.as_str(), d.drops, d.odd), ("Logitech-Empfänger (Bolt)", "an Dell Dock WD19", "hinweis", 2, 2));
        assert_eq!(d.advice, "In 7 Tagen 2-mal nach dem Standby abgemeldet, ohne dass das Dock beteiligt war. Stecke es zum Vergleich direkt an den Rechner.");
        assert_eq!(d.history.iter().map(|e| e.kind.as_str()).collect::<Vec<_>>(), ["wach", "weg", "da", "wach", "weg", "da"]);
    }

    #[test]
    fn dock_unplugged_is_normal() {
        // Das Dock wird abgezogen und später wieder angesteckt: nichts Auffälliges
        let r = Root::new("dock");
        r.usb("3-4", "0bda:5411", "Dell", "Dock WD19", "09", "auto");
        r.usb("3-4.1", "046d:c52b", "Logitech", "USB Receiver", "00", "on");
        let mut log = String::new();
        for t in [1000.0, 8000.0, 20000.0] {
            log += &(unplug(t, "3-4") + &unplug(t + 0.1, "3-4.1") + &plug(t + 3000.0, "3-4", "0bda:5411", "Dell", "Dock WD19") + &plug(t + 3001.0, "3-4.1", "046d:c52b", "Logitech", "USB Receiver"));
        }
        let (list, _) = usb(&r.places(), Some(&log));
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].level.as_str(), list[0].drops, list[0].odd, list[0].advice.as_str()), ("gut", 3, 0, ""));
        assert_eq!(list[0].history[0].text, "abgemeldet, zusammen mit dem Hub oder Dock");
    }

    #[test]
    fn missing_after_sleep() {
        // Dock und Empfänger gehen beim Aufwachen weg, nur das Dock kommt wieder
        let r = Root::new("fehlt");
        r.usb("3-4", "0bda:5411", "Dell", "Dock WD19", "09", "auto");
        r.usb("3-4.3", "0bda:8153", "Realtek", "USB 10/100/1000 LAN", "00", "auto");
        let log = plug(1000.0, "3-4", "0bda:5411", "Dell", "Dock WD19") + &plug(1001.0, "3-4.1", "046d:c52b", "Logitech", "USB Receiver") + &plug(1002.0, "3-4.3", "0bda:8153", "Realtek", "USB 10/100/1000 LAN")
            + &line(5000.0, "PM: suspend entry (deep)") + &line(6000.0, "PM: suspend exit")
            + &unplug(6001.0, "3-4") + &unplug(6001.1, "3-4.1") + &unplug(6001.2, "3-4.3")
            + &plug(6004.0, "3-4", "0bda:5411", "Dell", "Dock WD19") + &plug(6005.0, "3-4.3", "0bda:8153", "Realtek", "USB 10/100/1000 LAN");
        let (list, _) = usb(&r.places(), Some(&log));
        assert_eq!(list.iter().map(|d| (d.name.as_str(), d.level.as_str(), d.present)).collect::<Vec<_>>(),
                   [("Logitech-Empfänger (Unifying)", "fehlt", false), ("Realtek USB 10/100/1000 LAN", "gut", true)]);
        // Der Weg zurück geht über den Anschluss darüber
        let all = Devices { usb: list, ..Devices::default() };
        let p = plan(&all, "verbinden", "046d:c52b", "3-4.1").unwrap();
        assert_eq!(p.args, ["usb-verbinden", "3-4"]);
        assert!(plan(&all, "verbinden", "046d:c52b", "3-4.2").is_err());
        let direct = Devices { usb: vec![UsbDevice { id: "046d:c52b".into(), path: "1-3".into(), ..UsbDevice::default() }], ..Devices::default() };
        assert!(plan(&direct, "verbinden", "046d:c52b", "1-3").unwrap_err().contains("direkt am Rechner"));
    }

    #[test]
    fn unplugged_stick_stays_out() {
        // Ein USB-Stick, abgezogen und nicht wieder da: keine Meldung; ein Neustart beendet offene Abmeldungen
        let r = Root::new("stick");
        let log = plug(1000.0, "1-2", "0781:5581", "SanDisk", "Ultra") + &unplug(2000.0, "1-2")
            + &line(3000.0, "PM: suspend entry (s2idle)") + &unplug(3001.0, "1-3") + &line(3100.0, "Linux version 7.3.10-arch1-1");
        assert_eq!(usb(&r.places(), Some(&log)).0, []);
    }

    #[test]
    fn unplugged_after_errors_stays_listed() {
        // Mikes Logitech-Empfänger am 25.12.2026: direkt am Rechner, Dutzende „error -71“ ohne Standby davor,
        // dann abgezogen und der Rechner neu gestartet. Er bleibt als Hinweis stehen, solange das Protokoll das zeigt.
        let r = Root::new("fehler");
        let errors = |from: f64| -> String {
            (0..8).map(|i| line(from + f64::from(i) * 2.0, "usb 3-1: device descriptor read/64, error -71")).collect::<String>()
                + &line(from + 20.0, "usb 3-1: Device not responding to setup address.")
                + &line(from + 21.0, "usb 3-1: device not accepting address 14, error -71")
        };
        let log = line(1000.0, "Linux version 7.3.11-lqx1-1-lqx") + &plug(1002.0, "3-1", "046d:c52b", "Logitech", "USB Receiver")
            + &errors(5000.0) + &errors(5100.0) + &unplug(5200.0, "3-1") + &errors(12_000.0)
            + &line(20_000.0, "Linux version 7.3.11-lqx1-1-lqx");
        let (list, _) = usb(&r.places(), Some(&log));
        assert_eq!(list.len(), 1);
        let d = &list[0];
        assert_eq!((d.name.as_str(), d.via.as_str(), d.present, d.level.as_str(), d.drops, d.odd), ("Logitech-Empfänger (Unifying)", "direkt am Rechner", false, "hinweis", 1, 0));
        assert_eq!(
            d.advice,
            "Nicht mehr angesteckt. Davor meldete der Anschluss in 7 Tagen 3-mal Übertragungsfehler – das spricht für das Gerät, die Buchse oder den Kontakt. \
             Nimm beim nächsten Mal einen anderen Anschluss oder ein kurzes Verlängerungskabel, weg von USB-3-Geräten."
        );
        // die Fehler nach dem Abziehen (das Anmelden scheitert, der Kernel nennt keine Kennung) zählen zu ihm
        assert_eq!(d.history.iter().map(|e| e.kind.as_str()).collect::<Vec<_>>(), ["fehler", "fehler", "weg", "fehler", "start"]);
        // „Neu verbinden“ gibt es dafür nicht: Es steckte direkt am Rechner
        let devices = Devices { usb: list.clone(), ..Devices::default() };
        assert!(plan(&devices, "verbinden", "046d:c52b", "3-1").is_err());
        // So sah es bei Mike wirklich aus: Der Empfänger meldete sich zwischen den Fehlern immer wieder kurz ab und an.
        // Abgezogen bleibt abgezogen – mit oder ohne Neustart danach –, nicht „fehlt, seit dem Aufwachen weg“.
        let flapping = (0..6).map(|i| {
            let t = 5000.0 + f64::from(i) * 90.0;
            errors(t) + &unplug(t + 30.0, "3-1") + &plug(t + 33.0, "3-1", "046d:c52b", "Logitech", "USB Receiver")
        }).collect::<String>();
        let base = line(1000.0, "Linux version 7.3.11-lqx1-1-lqx") + &plug(1002.0, "3-1", "046d:c52b", "Logitech", "USB Receiver") + &flapping + &unplug(9000.0, "3-1");
        for log in [base.clone(), base.clone() + &line(20_000.0, "Linux version 7.3.11-lqx1-1-lqx")] {
            let (list, _) = usb(&r.places(), Some(&log));
            assert_eq!(list.iter().map(|d| (d.present, d.level.as_str(), d.drops, d.odd)).collect::<Vec<_>>(), [(false, "hinweis", 7, 6)]);
            assert!(list[0].advice.starts_with("Nicht mehr angesteckt. Davor meldete der Anschluss in 7 Tagen 6-mal Übertragungsfehler, und das Gerät meldete sich 6-mal kurz ab"), "{}", list[0].advice);
        }
        // nach dem Standby verschwunden und nicht wieder da: Das bleibt „fehlt“, Fehler hin oder her
        let log = base.clone() + &plug(9100.0, "3-1", "046d:c52b", "Logitech", "USB Receiver") + &line(9500.0, "PM: suspend entry (s2idle)") + &unplug(9600.0, "3-1") + &line(9601.0, "PM: suspend exit");
        let (list, _) = usb(&r.places(), Some(&log));
        assert_eq!((list[0].level.as_str(), list[0].advice.starts_with("Seit dem letzten Aufwachen weg.")), ("fehlt", true));
        // zwei Salven genügen nicht – dann gilt weiter: abgezogen ist abgezogen
        let log = plug(1002.0, "3-1", "046d:c52b", "Logitech", "USB Receiver") + &errors(5000.0) + &errors(5100.0) + &unplug(5200.0, "3-1") + &line(20_000.0, "Linux version 7.3.11-lqx1-1-lqx");
        assert_eq!(usb(&r.places(), Some(&log)).0, []);
        // steckt inzwischen etwas anderes an dem Anschluss, gehören die alten Fehler nicht dazu
        r.usb("3-1", "0781:5581", "SanDisk", "Ultra", "00", "on");
        let log = plug(1002.0, "3-1", "046d:c52b", "Logitech", "USB Receiver") + &errors(5000.0) + &errors(5100.0) + &unplug(5200.0, "3-1") + &errors(12_000.0)
            + &plug(13_000.0, "3-1", "0781:5581", "SanDisk", "Ultra");
        let (list, _) = usb(&r.places(), Some(&log));
        assert_eq!(list.iter().map(|d| (d.id.as_str(), d.present, d.level.as_str())).collect::<Vec<_>>(), [("046d:c52b", false, "hinweis"), ("0781:5581", true, "gut")]);
        assert!(list[1].history.is_empty());
    }

    #[test]
    fn saving_and_controller() {
        let r = Root::new("sparen");
        r.usb("1-3", "046d:c548", "Logitech", "USB Receiver", "00", "auto");
        r.write("etc/udev/rules.d/90-mikos-usb-wach.rules", "ACTION==\"add|change\", SUBSYSTEM==\"usb\", ENV{DEVTYPE}==\"usb_device\", ATTR{idVendor}==\"046d\", ATTR{idProduct}==\"c548\", ATTR{power/control}=\"on\"\n");
        let mut log = line(900.0, "xhci_hcd 0000:00:14.0: HC died; cleaning up");
        for t in [1000.0, 2000.0] {
            log += &(unplug(t, "1-3") + &plug(t + 2.0, "1-3", "046d:c548", "Logitech", "USB Receiver"));
        }
        log += &(line(2500.0, "usb 1-3: device descriptor read/64, error -71") + &line(2501.0, "usb 1-3: device descriptor read/64, error -71"));
        let (list, died) = usb(&r.places(), Some(&log));
        assert_eq!(died, 900.0);
        assert!(list[0].saving && list[0].awake && list[0].advice.contains("Stromsparen") && list[0].advice.contains("2-mal kurz abgemeldet"));
        assert_eq!(list[0].history.iter().filter(|e| e.kind == "fehler").count(), 1, "eine Zeile je Salve");
        let all = Devices { usb: list, ..Devices::default() };
        assert_eq!(plan(&all, "wach", "046d:c548", "1-3").unwrap().args, ["usb-wach", "046d:c548", "an"]);
        assert_eq!(plan(&all, "schlafen", "046d:c548", "1-3").unwrap().args, ["usb-wach", "046d:c548", "aus"]);
        assert!(plan(&all, "formatieren", "046d:c548", "1-3").is_err());
    }

    #[test]
    fn checks() {
        let r = Root::new("reihen");
        fs::create_dir_all(r.0.join("sys/class/net/wlan0/wireless")).unwrap();
        r.write("sys/class/net/wlan0/operstate", "up\n");
        r.write("sys/class/net/enp1s0/device/vendor", "0x8086\n");
        r.write("sys/class/net/enp1s0/type", "1\n");
        r.write("sys/class/net/enp1s0/operstate", "down\n");
        r.write("sys/class/bluetooth/hci0/x", "");
        r.write("sys/class/rfkill/rfkill0/type", "bluetooth\n");
        r.write("sys/class/rfkill/rfkill0/soft", "1\n");
        r.write("sys/class/video4linux/video0/name", "HP HD Camera: HP HD Camera\n");
        r.write("sys/class/video4linux/video0/index", "0\n");
        r.write("sys/class/video4linux/video1/name", "HP HD Camera: HP HD Camera\n");
        r.write("sys/class/video4linux/video1/index", "1\n");
        r.write("sys/class/drm/card1-DP-5/status", "connected\n");
        r.write("sys/class/drm/card1-DP-5/modes", "5120x1440\n3840x1080\n");
        let mut edid = vec![0u8; 128];
        edid[..8].copy_from_slice(&[0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0]);
        edid[72..77].copy_from_slice(&[0, 0, 0, 0xfc, 0]);
        edid[77..90].copy_from_slice(b"DELL U4919DW\n");
        fs::write(r.0.join("sys/class/drm/card1-DP-5/edid"), &edid).unwrap();
        r.write("sys/class/drm/card1-eDP-1/status", "connected\n");
        r.write("sys/class/drm/card1-eDP-1/modes", "1920x1200\n");
        r.write("sys/class/drm/card1-HDMI-A-1/status", "disconnected\n");
        let sink = r#"[{"name":"alsa_output.a","description":"Notebook","mute":false},{"name":"alsa_output.b","description":"Dell","mute":false}]"#;
        let source = r#"[{"name":"alsa_output.a.monitor","description":"Monitor of Notebook","mute":false},{"name":"alsa_input.a","description":"Internes Mikrofon","mute":true}]"#;
        let mut run = Fake(
            vec![
                ("nmcli ", 0, ":80\n*:72\n".into()),
                ("env LC_ALL=C pactl --format=json info", 0, r#"{"default_sink_name":"alsa_output.b","default_source_name":"alsa_input.a"}"#.into()),
                ("env LC_ALL=C pactl --format=json list sinks", 0, sink.into()),
                ("env LC_ALL=C pactl --format=json list sources", 0, source.into()),
                ("journalctl ", 1, "-- No entries --\n".into()),
            ],
            Vec::new(),
        );
        let d = read_all(&mut run, &r.places());
        assert!(d.journal);
        assert_eq!(
            d.checks.iter().map(|c| format!("{} {}: {}", c.level, c.name, c.detail)).collect::<Vec<_>>(),
            [
                "gut WLAN: verbunden, Signal gut (72 %)",
                "info Netzwerkkabel: nicht angeschlossen",
                "info Bluetooth: ausgeschaltet",
                "gut Lautsprecher: Dell · 2 zur Wahl",
                "hinweis Mikrofon: Internes Mikrofon – stummgeschaltet",
                "gut Kamera: HP HD Camera",
                "gut Bildschirme: eingebaut (1920 × 1200) · DELL U4919DW (5120 × 1440)",
            ]
        );
        // ohne Rechte am Protokoll und ohne Tondienst
        let mut run = Fake(vec![("journalctl ", 1, "No journal files were opened due to insufficient permissions.\n".into())], Vec::new());
        let d = read_all(&mut run, &r.places());
        assert!(!d.journal && d.checks.iter().any(|c| c.kind == "ton" && c.level == "fehlt"));
    }

    #[test]
    fn tone_and_level() {
        let tone = test_tone();
        assert_eq!((&tone[..4], &tone[8..16], tone.len()), (&b"RIFF"[..], &b"WAVEfmt "[..], 44 + 4 * (2 * 33_600 + 2 * 9_600)));
        // links klingt es zuerst, rechts ist dann still
        assert!(tone[44..44 + 4 * 1000].chunks(4).all(|c| c[2..] == [0, 0]) && tone[44..44 + 4 * 1000].iter().any(|b| *b != 0));
        assert_eq!((loudness(&[]), loudness(&[0; 3200])), (0.0, 0.0));
        let loud: Vec<u8> = std::iter::repeat_n(16384i16.to_le_bytes(), 1600).flatten().collect();
        assert!((loudness(&loud) - 0.9).abs() < 0.01);
    }

    #[test]
    fn names_of_devices() {
        assert_eq!(device_name("046d:c52b", "Logitech", "USB Receiver"), "Logitech-Empfänger (Unifying)");
        assert_eq!(device_name("0bda:8153", "Realtek", "USB LAN"), "Realtek USB LAN");
        assert_eq!(device_name("05ac:1234", "Apple Inc.", "Apple Keyboard"), "Apple Keyboard");
        assert_eq!(device_name("04e8:330f", "Samsung Electronics Co., Ltd.", "ML-2160 Series"), "Samsung Electronics ML-2160 Series");
        assert_eq!(device_name("1234:5678", "", ""), "USB-Gerät 1234:5678");
        assert_eq!(edid_name(&[0; 10]), "");
    }
}
