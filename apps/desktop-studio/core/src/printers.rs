//! Drucker: Grundausstattung, eingerichtete Drucker, gefundene Drucker (seit 0.15).
//!
//! Grundsatz (Mike, 11.12.): erst ohne Treiber, dann mit. Die meisten Drucker beherrschen AirPrint
//! oder IPP Everywhere und brauchen keinen Treiber – im Netz direkt, am USB-Kabel über ipp-usb.
//! Solche Drucker richtet die Seite selbst ein (CUPS-Modell „everywhere“). Braucht ein Drucker
//! einen Treiber, sagt die Seite das und verweist auf die Druckereinstellungen von KDE; sie rät
//! keinen Treiber. Treiber aus dem AUR gibt es nicht (Mike, 11.12.).
//!
//! Gelesen wird aus der Paketdatenbank (`pacman -Q`), vom Dienstverwalter (`systemctl show`), von
//! CUPS (`lpstat`, `lpoptions`), aus der Suche im Netz (`ippfind`, über Avahi) und aus `/sys` (USB).
//! Geändert wird nur über das Werkzeug `system-aendern` (pkexec, Passwort eines Verwalters), nach
//! einer Rückfrage ([`Plan`]) – mit Ausnahme der Testseite: Drucken darf jeder Benutzer (`lp`).

use std::collections::BTreeMap;

use serde::Serialize;

use crate::run::Runner;
use crate::system::{first_line, parse_installed, read_trimmed, Package, Places, Plan, Tools, SNAPSHOT_NOTE};

/// Die Grundausstattung zum Drucken (gehört zu mikos-desktop): Paket und wofür es da ist.
/// Dieselbe Liste steht im Werkzeug (`helper/system-aendern`, PRINT_PACKAGES).
pub const BASE: [(&str, &str); 6] = [
    ("cups", "Druckdienst"),
    ("cups-filters", "bereitet Druckaufträge für den Drucker auf"),
    ("ipp-usb", "Drucker am USB-Kabel ohne Treiber"),
    ("nss-mdns", "findet Drucker im Netz unter ihrem Namen (….local)"),
    ("print-manager", "Druckereinstellungen von KDE"),
    ("system-config-printer", "Treiber-Empfehlung in den Druckereinstellungen"),
];

/// Was in der Zeile `hosts:` von /etc/nsswitch.conf stehen muss, damit Namen wie
/// `BRW105BAD2B1A3C.local` aufgelöst werden (über Avahi). Ohne das erreicht CUPS einen Drucker im
/// Netz nicht, obwohl die Suche ihn findet: Es löst die gefundene Adresse in diesen Namen auf.
pub const MDNS_HOSTS: &str = "mdns4_minimal [NOTFOUND=return]";

/// Die Testseite von CUPS.
pub const TESTPAGE: &str = "/usr/share/cups/data/testprint";

/// Wie lange die Suche im Netz nach der letzten Antwort noch wartet (Sekunden, `ippfind -T`).
const SEARCH_SECONDS: &str = "2";

// --- Ergebnis --------------------------------------------------------------------------------

/// Die Grundausstattung: Pakete und Dienste.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Base {
    /// die Pakete aus [`BASE`] mit installierter Fassung (leer: fehlt)
    pub packages: Vec<Package>,
    /// was davon fehlt
    pub missing: Vec<String>,
    /// Druckdienst: „läuft“, „bereit“ (startet bei Bedarf), „aus“, „fehlt“ oder „unbekannt“
    pub cups: String,
    /// startet er nach einem Neustart von selbst?
    pub cups_boot: bool,
    /// Druckersuche im Netz (avahi-daemon): „an“, „aus“, „fehlt“ oder „unbekannt“
    pub avahi: String,
    /// startet sie nach einem Neustart von selbst?
    pub avahi_boot: bool,
    /// Lassen sich Namen im Netz (….local) auflösen? (nss-mdns in /etc/nsswitch.conf)
    pub mdns: bool,
    /// Gibt es etwas einzurichten (Paket fehlt, Dienst aus)?
    pub fix: bool,
}

/// Ein eingerichteter Drucker (eine Warteschlange von CUPS).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Queue {
    /// Name der Warteschlange
    pub name: String,
    /// Adresse (`device-uri`)
    pub uri: String,
    /// Gerät und Treiber laut CUPS (`printer-make-and-model`)
    pub model: String,
    /// ohne Treiber eingerichtet (IPP Everywhere oder „driverless“)?
    pub driverless: bool,
    /// Standarddrucker?
    pub default: bool,
    /// „Netzwerk“, „USB“, „PDF“ oder „andere“
    pub connection: String,
    /// Rechnername bzw. Gerät, zum Anzeigen
    pub host: String,
    /// „bereit“, „druckt“, „angehalten“ (leer: unbekannt)
    pub state: String,
    /// Nimmt er Aufträge an?
    pub accepting: bool,
}

/// Ein gefundener Drucker – im Netz (auch über ipp-usb) oder am USB-Kabel.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    /// Kennung für die Rückfrage: die UUID des Druckers, bei USB ohne IPP `usb:VID:PID:SERIENNUMMER`
    pub id: String,
    /// Gerät, wie es sich meldet
    pub model: String,
    /// „Netzwerk“ oder „USB“
    pub connection: String,
    /// Rechnername im Netz (bei USB leer)
    pub host: String,
    /// Adresse zum Einrichten (`dnssd://…`); leer, wenn die Seite ihn nicht selbst einrichten kann
    pub uri: String,
    /// Geht ohne Treiber (AirPrint, IPP Everywhere)?
    pub driverless: bool,
    /// eingerichtet als … (leer: noch nicht)
    pub queue: String,
    /// was dazu zu sagen ist (etwa: braucht einen Treiber)
    pub hint: String,
    /// Vorschlag für den Namen der Warteschlange
    pub suggested: String,
    /// Dienstname im Netz (zum Zuordnen)
    #[serde(skip)]
    pub service: String,
    /// USB: Hersteller- und Gerätenummer, Seriennummer (zum Zuordnen)
    #[serde(skip)]
    pub usb: (String, String),
}

/// Was die Seite kann.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Abilities {
    /// Das Werkzeug für Änderungen ist da.
    pub change: bool,
    /// Die Druckereinstellungen von KDE sind da (print-manager).
    pub settings: bool,
    /// Eine Testseite lässt sich drucken (CUPS und die Datei sind da).
    pub testpage: bool,
}

/// Alles zusammen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// Grundausstattung
    pub base: Base,
    /// eingerichtete Drucker
    pub queues: Vec<Queue>,
    /// gefundene Drucker
    pub found: Vec<Found>,
    /// Wurde im Netz gesucht? (nicht, wenn die Druckersuche aus ist)
    pub searched: bool,
    /// Name des Standarddruckers (leer: keiner)
    pub default: String,
    /// Was sich nicht lesen ließ
    pub notes: Vec<String>,
    /// Was die Seite kann
    pub can: Abilities,
}

// --- Lesen -----------------------------------------------------------------------------------

/// Liest den ganzen Stand. Die Suche im Netz dauert ein paar Sekunden.
pub fn read(runner: &mut dyn Runner, places: &Places, tools: &Tools) -> State {
    let mut notes = Vec::new();
    let installed = match runner.run("pacman", &["-Q".to_string()]) {
        Ok(out) if out.code == 0 => parse_installed(&out.text),
        Ok(out) => {
            notes.push(format!("Die Paketdatenbank ließ sich nicht lesen: {}", first_line(&out.text)));
            BTreeMap::new()
        }
        Err(e) => {
            notes.push(format!("Die Paketdatenbank ließ sich nicht lesen: {e}"));
            BTreeMap::new()
        }
    };
    let base = read_base(runner, places, &installed, &mut notes);
    let cups = installed.contains_key("cups");
    let mut state = State {
        can: Abilities {
            change: tools.change.is_some(),
            settings: installed.contains_key("print-manager"),
            testpage: cups && places.at(TESTPAGE).is_file(),
        },
        ..State::default()
    };
    if cups && base.cups != "aus" {
        state.default = read_default(runner);
        state.queues = read_queues(runner, &state.default, &mut notes);
    } else if cups {
        notes.push("Der Druckdienst ist aus – eingerichtete Drucker lassen sich erst lesen, wenn er läuft (Drucken einrichten).".into());
    }
    if cups && base.avahi != "aus" && base.avahi != "fehlt" {
        state.searched = true;
        state.found = search_network(runner, &mut notes);
    }
    add_usb(places, &installed, &mut state.found);
    connect(&mut state.queues, &mut state.found);
    state.base = base;
    state.notes = notes;
    state
}

/// Ein Dienst laut `systemctl show`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Unit {
    load: String,
    active: String,
    file: String,
}

impl Unit {
    fn loaded(&self) -> bool {
        self.load == "loaded"
    }
    fn active(&self) -> bool {
        self.active == "active"
    }
    fn enabled(&self) -> bool {
        self.file == "enabled"
    }
}

/// `systemctl show -p Id -p LoadState -p ActiveState -p UnitFileState …`: Blöcke, durch Leerzeilen getrennt.
fn parse_units(text: &str) -> BTreeMap<String, Unit> {
    let mut units = BTreeMap::new();
    for block in text.split("\n\n") {
        let mut id = String::new();
        let mut unit = Unit::default();
        for (key, value) in block.lines().filter_map(|l| l.split_once('=')) {
            let value = value.trim().to_string();
            match key.trim() {
                "Id" => id = value,
                "LoadState" => unit.load = value,
                "ActiveState" => unit.active = value,
                "UnitFileState" => unit.file = value,
                _ => {}
            }
        }
        if !id.is_empty() {
            units.insert(id, unit);
        }
    }
    units
}

/// Steht nss-mdns in der Zeile `hosts:` von /etc/nsswitch.conf?
fn nsswitch_mdns(text: &str) -> bool {
    text.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .find(|l| l.starts_with("hosts:"))
        .is_some_and(|l| l.split_whitespace().any(|w| w.starts_with("mdns")))
}

fn read_base(runner: &mut dyn Runner, places: &Places, installed: &BTreeMap<String, String>, notes: &mut Vec<String>) -> Base {
    let packages: Vec<Package> = BASE
        .iter()
        .map(|(name, _)| Package { name: (*name).to_string(), version: installed.get(*name).cloned().unwrap_or_default() })
        .collect();
    // ohne Paketdatenbank fehlt nichts „sicher“
    let missing: Vec<String> = if installed.is_empty() { Vec::new() } else { packages.iter().filter(|p| p.version.is_empty()).map(|p| p.name.clone()).collect() };
    let args: Vec<String> = ["show", "-p", "Id", "-p", "LoadState", "-p", "ActiveState", "-p", "UnitFileState", "cups.socket", "cups.service", "avahi-daemon.service"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    let units = match runner.run("systemctl", &args) {
        Ok(out) if out.code == 0 => Some(parse_units(&out.text)),
        Ok(out) => {
            notes.push(format!("Der Zustand der Dienste ließ sich nicht lesen: {}", first_line(&out.text)));
            None
        }
        Err(e) => {
            notes.push(format!("Der Zustand der Dienste ließ sich nicht lesen: {e}"));
            None
        }
    };
    let mdns = (installed.is_empty() || installed.contains_key("nss-mdns"))
        && nsswitch_mdns(&std::fs::read_to_string(places.at("/etc/nsswitch.conf")).unwrap_or_default());
    let mut base = Base { packages, missing, mdns, ..Base::default() };
    let cups_installed = installed.is_empty() || installed.contains_key("cups");
    match units {
        None => {
            base.cups = if cups_installed { "unbekannt" } else { "fehlt" }.into();
            base.avahi = "unbekannt".into();
        }
        Some(units) => {
            let get = |id: &str| units.get(id).cloned().unwrap_or_default();
            let (socket, service, avahi) = (get("cups.socket"), get("cups.service"), get("avahi-daemon.service"));
            base.cups = if !cups_installed || !(socket.loaded() || service.loaded()) {
                "fehlt"
            } else if service.active() {
                "läuft"
            } else if socket.active() {
                "bereit"
            } else {
                "aus"
            }
            .into();
            base.cups_boot = socket.enabled() || service.enabled();
            base.avahi = if !avahi.loaded() {
                "fehlt"
            } else if avahi.active() {
                "an"
            } else {
                "aus"
            }
            .into();
            base.avahi_boot = avahi.enabled();
        }
    }
    let known = base.cups != "unbekannt";
    base.fix = !base.missing.is_empty()
        || !base.mdns
        || (known && (matches!(base.cups.as_str(), "aus" | "fehlt") || !base.cups_boot || base.avahi != "an" || !base.avahi_boot));
    base
}

/// `lpstat`, `lpoptions` und `lp` ohne Übersetzung, damit die Ausgabe sich lesen lässt.
fn cups_command(runner: &mut dyn Runner, program: &str, args: &[&str]) -> Result<crate::run::Output, String> {
    let mut all = vec!["LC_ALL=C".to_string(), program.to_string()];
    all.extend(args.iter().map(|s| (*s).to_string()));
    runner.run("env", &all)
}

fn read_default(runner: &mut dyn Runner) -> String {
    match cups_command(runner, "lpstat", &["-d"]) {
        Ok(out) => out.text.lines().find_map(|l| l.strip_prefix("system default destination:")).map(|s| s.trim().to_string()).unwrap_or_default(),
        Err(_) => String::new(),
    }
}

/// `lpstat -v`: „device for NAME: URI“
fn parse_devices(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| l.strip_prefix("device for "))
        .filter_map(|rest| rest.split_once(": "))
        .map(|(name, uri)| (name.trim().to_string(), uri.trim().to_string()))
        .filter(|(name, _)| !name.is_empty())
        .collect()
}

/// Die Namen der eingerichteten Drucker (`lpstat -v`) – für die Startseite, ohne die Suche im Netz
/// und ohne den übrigen Stand. Leer, wenn es keine gibt oder CUPS nicht antwortet.
pub fn queue_names(runner: &mut dyn Runner) -> Vec<String> {
    match cups_command(runner, "lpstat", &["-v"]) {
        Ok(out) if out.code == 0 => parse_devices(&out.text).into_iter().map(|(name, _)| name).collect(),
        _ => Vec::new(),
    }
}

/// `lpoptions -p NAME`: Optionen „name=wert“, Werte mit Leerzeichen in Anführungszeichen.
fn parse_options(text: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let mut chars = text.trim().chars().peekable();
    loop {
        while chars.peek().is_some_and(|c| c.is_whitespace()) {
            chars.next();
        }
        if chars.peek().is_none() {
            break;
        }
        let mut key = String::new();
        while let Some(&c) = chars.peek() {
            if c == '=' || c.is_whitespace() {
                break;
            }
            key.push(c);
            chars.next();
        }
        let mut value = String::new();
        if chars.peek() == Some(&'=') {
            chars.next();
            let mut quote: Option<char> = None;
            while let Some(&c) = chars.peek() {
                match quote {
                    None if c.is_whitespace() => break,
                    None if c == '\'' || c == '"' => {
                        quote = Some(c);
                        chars.next();
                    }
                    Some(q) if c == q => {
                        quote = None;
                        chars.next();
                    }
                    _ if c == '\\' => {
                        chars.next();
                        if let Some(n) = chars.next() {
                            value.push(n);
                        }
                    }
                    _ => {
                        value.push(c);
                        chars.next();
                    }
                }
            }
        }
        if !key.is_empty() {
            map.insert(key, value);
        }
    }
    map
}

fn read_queues(runner: &mut dyn Runner, default: &str, notes: &mut Vec<String>) -> Vec<Queue> {
    let devices = match cups_command(runner, "lpstat", &["-v"]) {
        Ok(out) if out.text.contains("No destinations added") => return Vec::new(),
        Ok(out) if out.code == 0 => parse_devices(&out.text),
        Ok(out) => {
            notes.push(format!("Die eingerichteten Drucker ließen sich nicht lesen: {}", first_line(&out.text)));
            return Vec::new();
        }
        Err(e) => {
            notes.push(format!("Die eingerichteten Drucker ließen sich nicht lesen: {e}"));
            return Vec::new();
        }
    };
    let mut queues = Vec::new();
    for (name, uri) in devices {
        let options = cups_command(runner, "lpoptions", &["-p", &name]).ok().filter(|o| o.code == 0).map(|o| parse_options(&o.text)).unwrap_or_default();
        // Vorübergehende Warteschlangen legt CUPS selbst an, solange gedruckt wird – nicht „eingerichtet“.
        if options.get("printer-is-temporary").is_some_and(|v| v == "true") {
            continue;
        }
        let model = options.get("printer-make-and-model").cloned().unwrap_or_default();
        let lower = model.to_lowercase();
        let (connection, host) = connection_of(&uri);
        queues.push(Queue {
            driverless: lower.contains("ipp everywhere") || lower.contains("driverless"),
            default: name == default,
            state: match options.get("printer-state").map(String::as_str) {
                Some("3") => "bereit",
                Some("4") => "druckt",
                Some("5") => "angehalten",
                _ => "",
            }
            .into(),
            accepting: options.get("printer-is-accepting-jobs").is_none_or(|v| v == "true"),
            name,
            uri,
            model,
            connection,
            host,
        });
    }
    queues
}

/// Verbindung und Rechner einer Adresse, zum Anzeigen.
fn connection_of(uri: &str) -> (String, String) {
    let (scheme, rest) = uri.split_once("://").unwrap_or((uri.split(':').next().unwrap_or(""), ""));
    let authority = rest.split(['/', '?']).next().unwrap_or("");
    let host = authority.rsplit('@').next().unwrap_or("");
    let host = if host.starts_with('[') { host.split(']').next().map(|h| format!("{h}]")).unwrap_or_default() } else { host.split(':').next().unwrap_or("").to_string() };
    let host = percent_decode(&host);
    match scheme {
        "usb" => ("USB".into(), String::new()),
        "cups-pdf" => ("PDF".into(), String::new()),
        "dnssd" => {
            // dnssd://Dienstname._ipp._tcp.local/?uuid=…: angezeigt wird der Dienstname
            let service = host.split("._").next().unwrap_or("").to_string();
            ("Netzwerk".into(), service)
        }
        "ipp" | "ipps" | "http" | "https" | "socket" | "lpd" | "smb" => {
            if matches!(host.as_str(), "localhost" | "127.0.0.1" | "[::1]") {
                ("USB".into(), String::new())
            } else {
                ("Netzwerk".into(), host)
            }
        }
        _ => ("andere".into(), String::new()),
    }
}

/// Die Suche im Netz: `ippfind` über Avahi, je Dienst eine Zeile mit Tabulatoren.
fn search_network(runner: &mut dyn Runner, notes: &mut Vec<String>) -> Vec<Found> {
    let mut args: Vec<String> = ["-T", SEARCH_SECONDS, "_ipp._tcp", "_ipps._tcp", "--exec", "/usr/bin/printf", "%s\\t%s\\t%s\\t%s\\t%s\\t%s\\t%s\\t%s\\t%s\\t%s\\n"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    for key in ["{service_name}", "{service_scheme}", "{service_domain}", "{service_hostname}", "{txt_ty}", "{txt_pdl}", "{txt_urf}", "{txt_uuid}", "{txt_usb_hwid}", "{txt_usb_ser}"] {
        args.push(key.to_string());
    }
    args.push(";".to_string());
    match runner.run("ippfind", &args) {
        // 0: gefunden, 1: nichts gefunden
        Ok(out) if out.code == 0 || out.code == 1 => parse_found(&out.text),
        Ok(out) => {
            notes.push(format!("Die Suche nach Druckern im Netz ging nicht: {}", first_line(&out.text)));
            Vec::new()
        }
        Err(e) => {
            notes.push(format!("Die Suche nach Druckern im Netz ging nicht: {e}"));
            Vec::new()
        }
    }
}

/// Die Zeilen aus `ippfind`: je Drucker einer (nach UUID), `_ipp` vor `_ipps`.
fn parse_found(text: &str) -> Vec<Found> {
    let mut by_id: BTreeMap<String, (bool, Found)> = BTreeMap::new();
    for line in text.lines() {
        // Leere Felder am Zeilenende fehlen, wenn die Ausgabe am Ende gekürzt wurde (Runner).
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 4 {
            continue;
        }
        let at = |i: usize| f.get(i).copied().unwrap_or("");
        // Diensttyp: ippfind kennt nur das Schema (`{service_scheme}`: ipp, ipps), nicht `_ipp._tcp`
        let (name, scheme, domain, hostname, ty, pdl, urf, uuid, hwid, serial) = (at(0), at(1), at(2), at(3), at(4), at(5), at(6), at(7), at(8), at(9));
        // (CUPS 2.4 setzt dabei ein „=“ davor: „=ipp“)
        let scheme = match scheme.trim().trim_start_matches('=') {
            "ipp" => "_ipp",
            "ipps" => "_ipps",
            _ => continue,
        };
        let uuid = uuid.trim().trim_start_matches("urn:uuid:").to_lowercase();
        let pdl = pdl.to_lowercase();
        let urf = urf.trim();
        let driverless = pdl.contains("image/urf") || pdl.contains("image/pwg-raster") || (!urf.is_empty() && !urf.eq_ignore_ascii_case("none"));
        let usb = !hwid.trim().is_empty();
        let domain = domain.trim().trim_end_matches('.');
        let domain = if domain.is_empty() { "local" } else { domain };
        let uri = if valid_uuid(&uuid) { format!("dnssd://{}.{scheme}._tcp.{domain}/?uuid={uuid}", percent_encode(name)) } else { String::new() };
        let id = if uuid.is_empty() { format!("dienst:{name}") } else { uuid.clone() };
        let hint = if !driverless {
            "Braucht einen Treiber – in den Druckereinstellungen einrichten.".to_string()
        } else if uri.is_empty() {
            "Meldet keine Kennung (UUID) – in den Druckereinstellungen einrichten.".to_string()
        } else {
            String::new()
        };
        let found = Found {
            id: id.clone(),
            model: if ty.trim().is_empty() { name.to_string() } else { ty.trim().to_string() },
            connection: if usb { "USB" } else { "Netzwerk" }.into(),
            host: if usb { String::new() } else { hostname.trim().trim_end_matches('.').to_string() },
            uri,
            driverless,
            queue: String::new(),
            hint,
            suggested: String::new(),
            service: name.to_string(),
            usb: (hwid.trim().to_lowercase(), serial.trim().to_string()),
        };
        let plain = scheme == "_ipp";
        match by_id.get(&id) {
            Some((true, _)) => {}
            Some((false, _)) if !plain => {}
            _ => {
                by_id.insert(id, (plain, found));
            }
        }
    }
    let mut list: Vec<Found> = by_id.into_values().map(|(_, f)| f).collect();
    list.sort_by(|a, b| a.model.to_lowercase().cmp(&b.model.to_lowercase()).then(a.id.cmp(&b.id)));
    list
}

/// Eine UUID, wie sie im TXT-Eintrag steht (36 Zeichen, Ziffern, a–f und Bindestriche).
fn valid_uuid(uuid: &str) -> bool {
    uuid.len() == 36 && uuid.bytes().enumerate().all(|(i, b)| if [8, 13, 18, 23].contains(&i) { b == b'-' } else { b.is_ascii_hexdigit() })
}

/// Für Adressen: alles außer Buchstaben, Ziffern und `-._~` als %XX.
fn percent_encode(text: &str) -> String {
    text.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() && bytes[i + 1].is_ascii_hexdigit() && bytes[i + 2].is_ascii_hexdigit() {
            let hex = |b: u8| (b as char).to_digit(16).unwrap_or(0) as u8;
            out.push(hex(bytes[i + 1]) * 16 + hex(bytes[i + 2]));
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Drucker am USB-Kabel aus `/sys/bus/usb/devices`: Schnittstellen der Klasse 07 (Drucker);
/// Protokoll 04 heißt IPP über USB (geht ohne Treiber, über ipp-usb). Wer schon über ipp-usb im
/// Netz gefunden wurde, steht nicht doppelt da.
fn add_usb(places: &Places, installed: &BTreeMap<String, String>, found: &mut Vec<Found>) {
    let dir = places.at("/sys/bus/usb/devices");
    let Ok(entries) = std::fs::read_dir(&dir) else { return };
    // Gerät → (hat Druckerschnittstelle, kann IPP über USB)
    let mut devices: BTreeMap<String, (bool, bool)> = BTreeMap::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some((device, _)) = name.split_once(':') else { continue };
        let path = dir.join(&name);
        if read_trimmed(&path.join("bInterfaceClass")) != "07" {
            continue;
        }
        let ipp = read_trimmed(&path.join("bInterfaceSubClass")) == "01" && read_trimmed(&path.join("bInterfaceProtocol")) == "04";
        let slot = devices.entry(device.to_string()).or_default();
        slot.0 = true;
        slot.1 |= ipp;
    }
    for (device, (_, ipp)) in devices {
        let path = dir.join(&device);
        let vendor = read_trimmed(&path.join("idVendor")).to_lowercase();
        let product_id = read_trimmed(&path.join("idProduct")).to_lowercase();
        let serial = read_trimmed(&path.join("serial"));
        let hwid = format!("{vendor}:{product_id}");
        // schon über ipp-usb gefunden?
        if found.iter().any(|f| f.usb.0 == hwid && (f.usb.1.is_empty() || serial.is_empty() || f.usb.1 == serial)) {
            continue;
        }
        let maker = read_trimmed(&path.join("manufacturer"));
        let product = read_trimmed(&path.join("product"));
        let model = match (maker.is_empty(), product.is_empty()) {
            (_, true) => format!("USB-Drucker {hwid}"),
            (true, false) => product.clone(),
            (false, false) if product.to_lowercase().starts_with(&maker.to_lowercase()) => product.clone(),
            (false, false) => format!("{maker} {product}"),
        };
        let hint = if !ipp {
            "Braucht einen Treiber – in den Druckereinstellungen einrichten.".to_string()
        } else if !installed.is_empty() && !installed.contains_key("ipp-usb") {
            "Geht ohne Treiber, sobald ipp-usb installiert ist (Drucken einrichten).".to_string()
        } else {
            "Geht ohne Treiber über ipp-usb, wurde aber nicht gefunden – Drucker aus- und wieder einschalten oder neu einstecken.".to_string()
        };
        found.push(Found {
            id: format!("usb:{hwid}:{serial}"),
            model,
            connection: "USB".into(),
            host: String::new(),
            uri: String::new(),
            driverless: ipp,
            queue: String::new(),
            hint,
            suggested: String::new(),
            service: product,
            usb: (hwid, serial),
        });
    }
}

/// Gefundene Drucker und Warteschlangen einander zuordnen; Namensvorschläge für die übrigen.
fn connect(queues: &mut [Queue], found: &mut [Found]) {
    for f in found.iter_mut() {
        let hit = queues.iter_mut().find(|q| {
            let uri = q.uri.to_lowercase();
            let decoded = percent_decode(&q.uri).to_lowercase();
            if f.id.starts_with("usb:") {
                // klassisch am USB-Kabel: usb://Hersteller/Modell?serial=…
                uri.starts_with("usb:") && ((!f.usb.1.is_empty() && decoded.contains(&format!("serial={}", f.usb.1.to_lowercase())))
                    || (!f.service.is_empty() && decoded.contains(&f.service.to_lowercase())))
            } else {
                (valid_uuid(&f.id) && uri.contains(&f.id))
                    || (!f.service.is_empty() && decoded.starts_with(&format!("dnssd://{}._ipp", f.service.to_lowercase())))
                    || (!f.host.is_empty() && q.connection == "Netzwerk" && q.host.eq_ignore_ascii_case(&f.host))
            }
        });
        if let Some(q) = hit {
            f.queue = q.name.clone();
            if f.connection == "USB" {
                q.connection = "USB".into();
                q.host = String::new();
            }
        }
    }
    let mut taken: Vec<String> = queues.iter().map(|q| q.name.to_lowercase()).collect();
    for f in found.iter_mut().filter(|f| f.queue.is_empty()) {
        f.suggested = queue_name(&f.model, &taken);
        taken.push(f.suggested.to_lowercase());
    }
}

/// Name für eine neue Warteschlange: Buchstaben, Ziffern, `-` und `_`, eindeutig.
fn queue_name(model: &str, taken: &[String]) -> String {
    let mut name = String::new();
    for c in model.chars() {
        let c = if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' };
        if !(c == '_' && name.ends_with('_')) {
            name.push(c);
        }
    }
    let mut name: String = name.trim_start_matches(['_', '-']).trim_end_matches('_').chars().take(60).collect();
    if name.is_empty() {
        name = "Drucker".into();
    }
    let mut candidate = name.clone();
    let mut n = 2;
    while taken.iter().any(|t| t.eq_ignore_ascii_case(&candidate)) {
        candidate = format!("{name}_{n}");
        n += 1;
    }
    candidate
}

/// Ein gültiger Name für eine Warteschlange, wie ihn das Werkzeug annimmt.
pub fn valid_queue_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && !name.starts_with('-') && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

// --- Ändern: erst zeigen, dann tun -----------------------------------------------------------

/// Was ein Eingriff tun würde. `kind`: `drucken-einrichten`, `drucker-einrichten` (Kennung des
/// gefundenen Druckers) oder `drucker-entfernen` (Name der Warteschlange).
pub fn plan(state: &State, kind: &str, items: &[String]) -> Result<Plan, String> {
    if !state.can.change {
        return Err("Das Werkzeug für Änderungen fehlt (/usr/lib/desktop-studio/system-aendern) – mikos-desktop-studio neu installieren.".into());
    }
    let one = items.first().map(String::as_str).unwrap_or("");
    let b = &state.base;
    match kind {
        "drucken-einrichten" => {
            if !b.fix {
                return Err("Drucken ist schon eingerichtet.".into());
            }
            let mut lines: Vec<String> = b
                .missing
                .iter()
                .map(|p| format!("{p} installieren – {}", BASE.iter().find(|(n, _)| n == p).map(|(_, w)| *w).unwrap_or("")))
                .collect();
            if (b.cups != "läuft" && b.cups != "bereit") || !b.cups_boot {
                lines.push("Druckdienst einschalten (cups.socket – startet bei Bedarf, auch nach einem Neustart)".into());
            }
            if b.avahi != "an" || !b.avahi_boot {
                lines.push("Druckersuche im Netz einschalten (avahi-daemon)".into());
            }
            if !b.mdns {
                lines.push(format!("Druckernamen im Netz (….local) auflösen: „{MDNS_HOSTS}“ in die Zeile „hosts:“ von /etc/nsswitch.conf eintragen"));
            }
            let note = if !b.missing.is_empty() {
                format!("{SNAPSHOT_NOTE} Die Pakete gehören zu MikOS (mikos-desktop); sie fehlen nur, wenn sie entfernt wurden.")
            } else if !b.mdns {
                "Vor dem Ändern von /etc/nsswitch.conf legt Desktop Studio einen Snapshot an; über das Bootmenü lässt sich zu ihm zurückkehren.".to_string()
            } else {
                "Ändert keine Pakete, deshalb kein Snapshot.".to_string()
            };
            Ok(Plan {
                title: "Drucken einrichten?".into(),
                lines,
                note,
                confirm: "Einrichten".into(),
                done: "Drucken ist eingerichtet.".into(),
                args: vec!["drucken-einrichten".into()],
            })
        }
        "drucker-einrichten" => {
            let f = state.found.iter().find(|f| f.id == one).ok_or("Diesen Drucker gibt es nicht mehr – neu einlesen.")?;
            if !f.queue.is_empty() {
                return Err(format!("{} ist schon eingerichtet als „{}“.", f.model, f.queue));
            }
            if !f.driverless || f.uri.is_empty() {
                return Err(format!("{}: {}", f.model, if f.hint.is_empty() { "lässt sich hier nicht einrichten." } else { &f.hint }));
            }
            if matches!(b.cups.as_str(), "aus" | "fehlt") {
                return Err("Der Druckdienst ist aus – erst „Drucken einrichten“.".into());
            }
            if f.connection == "Netzwerk" && !b.mdns {
                return Err("Druckernamen im Netz lassen sich noch nicht auflösen (nss-mdns) – erst „Drucken einrichten“.".into());
            }
            if !valid_queue_name(&f.suggested) {
                return Err(format!("Kein gültiger Name für die Warteschlange: {}", f.suggested));
            }
            let mut lines = vec![
                format!("Name: {}", f.suggested),
                if f.connection == "USB" { "Verbindung: USB, über ipp-usb".to_string() } else { format!("Verbindung: Netzwerk ({})", f.host) },
                "Ohne Treiber (IPP Everywhere): Papier, Farbe und beidseitigen Druck fragt CUPS beim Drucker selbst ab.".into(),
            ];
            if state.default.is_empty() {
                lines.push("Wird Standarddrucker – bisher gibt es keinen.".into());
            }
            Ok(Plan {
                title: format!("{} einrichten?", f.model),
                lines,
                note: "Ändert keine Pakete, deshalb kein Snapshot. Der Drucker muss dafür eingeschaltet sein. \
                       Entfernen geht hier oder in den Druckereinstellungen."
                    .into(),
                confirm: "Einrichten".into(),
                done: format!("{} ist eingerichtet als „{}“.", f.model, f.suggested),
                args: vec!["drucker-einrichten".into(), f.uri.clone(), f.suggested.clone()],
            })
        }
        "drucker-entfernen" => {
            let q = state.queues.iter().find(|q| q.name == one).ok_or("Diesen Drucker gibt es nicht mehr – neu einlesen.")?;
            if !valid_queue_name(&q.name) {
                return Err(format!("„{}“ entfernt die Seite nicht (Sonderzeichen im Namen) – bitte in den Druckereinstellungen.", q.name));
            }
            let mut lines = vec![
                if q.model.is_empty() { "Treiber: unbekannt".to_string() } else { format!("Gerät und Treiber: {}", q.model) },
                format!("Adresse: {}", q.uri),
            ];
            if q.default {
                lines.push("Er ist der Standarddrucker – danach gibt es keinen, bis ein anderer festgelegt ist.".into());
            }
            Ok(Plan {
                title: format!("Drucker „{}“ entfernen?", q.name),
                lines,
                note: "Wartende Druckaufträge gehen verloren. Am Drucker selbst ändert sich nichts; er lässt sich jederzeit wieder einrichten. \
                       Ändert keine Pakete, deshalb kein Snapshot."
                    .into(),
                confirm: "Entfernen".into(),
                done: format!("Der Drucker „{}“ ist entfernt.", q.name),
                args: vec!["drucker-entfernen".into(), q.name.clone()],
            })
        }
        _ => Err(format!("Unbekannter Eingriff: {kind}")),
    }
}

/// Eine Testseite an einen eingerichteten Drucker schicken (`lp`, ohne Verwalterrechte).
pub fn test_page(runner: &mut dyn Runner, state: &State, name: &str) -> Result<String, String> {
    let q = state.queues.iter().find(|q| q.name == name).ok_or("Diesen Drucker gibt es nicht mehr – neu einlesen.")?;
    if !state.can.testpage {
        return Err(format!("Die Testseite von CUPS fehlt ({TESTPAGE})."));
    }
    match cups_command(runner, "lp", &["-d", &q.name, TESTPAGE]) {
        Ok(out) if out.code == 0 => {
            let job = out.text.lines().find_map(|l| l.strip_prefix("request id is ")).and_then(|r| r.split_whitespace().next()).unwrap_or("");
            Ok(if job.is_empty() { format!("Testseite an „{}“ geschickt.", q.name) } else { format!("Testseite an „{}“ geschickt (Auftrag {job}).", q.name) })
        }
        Ok(out) => Err(format!("Die Testseite ließ sich nicht schicken: {}", first_line(&out.text))),
        Err(e) => Err(format!("Die Testseite ließ sich nicht schicken: {e}")),
    }
}

impl State {
    /// Als JSON für die Oberfläche.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    /// Als Text (`desktop-studio --drucker`).
    pub fn text(&self) -> String {
        let mut out = vec!["Drucker (nur gelesen, nichts geändert)".to_string()];
        let b = &self.base;
        let version = |name: &str| b.packages.iter().find(|p| p.name == name).map(|p| p.version.clone()).unwrap_or_default();
        let cups = match b.cups.as_str() {
            "läuft" => "läuft",
            "bereit" => "bereit (startet bei Bedarf)",
            "aus" => "aus",
            "fehlt" => "nicht installiert",
            _ => "Zustand unbekannt",
        };
        let boot = |on: bool| if on { "" } else { ", nach einem Neustart aus" };
        out.push(format!(
            "Druckdienst:     {}{cups}{}",
            if version("cups").is_empty() { String::new() } else { format!("CUPS {} – ", version("cups")) },
            if matches!(b.cups.as_str(), "läuft" | "bereit") { boot(b.cups_boot) } else { "" }
        ));
        out.push(format!(
            "Druckersuche:    {}",
            match b.avahi.as_str() {
                "an" => format!("an (Avahi){}", boot(b.avahi_boot)),
                "aus" => "aus (avahi-daemon)".to_string(),
                "fehlt" => "avahi ist nicht installiert".to_string(),
                _ => "Zustand unbekannt".to_string(),
            }
        ));
        let have = |name: &str| if version(name).is_empty() { format!("{name} fehlt") } else { format!("{name} {}", version(name)) };
        out.push(format!(
            "Druckernamen:    {}",
            if b.mdns { "werden aufgelöst (nss-mdns)".to_string() } else if version("nss-mdns").is_empty() { "nss-mdns fehlt".to_string() } else { "nss-mdns nicht in /etc/nsswitch.conf eingetragen".to_string() }
        ));
        out.push(format!("USB ohne Treiber: {}", have("ipp-usb")));
        out.push(format!("Einstellungen:   {}, {}", have("print-manager"), have("system-config-printer")));
        if b.fix {
            out.push("Einzurichten:    ja (Seite Drucker, „Drucken einrichten“)".to_string());
        }
        if self.queues.is_empty() {
            out.push("Eingerichtet:    keine Drucker".to_string());
        }
        for q in &self.queues {
            let driver = if q.driverless { "ohne Treiber".to_string() } else if q.model.is_empty() { "Treiber unbekannt".to_string() } else { format!("Treiber: {}", q.model) };
            let place = if q.host.is_empty() { q.connection.clone() } else { format!("{} ({})", q.connection, q.host) };
            out.push(format!(
                "Eingerichtet:    {}{} – {driver} – {place}{}",
                q.name,
                if q.default { " (Standard)" } else { "" },
                if q.state.is_empty() { String::new() } else { format!(" – {}", q.state) }
            ));
        }
        if !self.searched {
            out.push("Gefunden:        im Netz nicht gesucht (Druckersuche aus)".to_string());
        } else if self.found.is_empty() {
            out.push("Gefunden:        keine Drucker".to_string());
        }
        for f in &self.found {
            let place = if f.host.is_empty() { f.connection.clone() } else { format!("{} ({})", f.connection, f.host) };
            let verdict = if !f.queue.is_empty() {
                format!("eingerichtet als {}", f.queue)
            } else if f.driverless && !f.uri.is_empty() {
                format!("geht ohne Treiber – einzurichten als {}", f.suggested)
            } else {
                f.hint.clone()
            };
            out.push(format!("Gefunden:        {} – {place} – {verdict}", f.model));
        }
        for n in &self.notes {
            out.push(format!("Hinweis:         {n}"));
        }
        out.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Output;
    use std::path::PathBuf;

    /// Antwortet je nach Befehl mit festen Ausgaben; schreibt die Aufrufe mit.
    #[derive(Default)]
    struct Fake {
        answers: Vec<(String, i32, String)>,
        calls: Vec<String>,
    }

    impl Fake {
        fn answer(mut self, prefix: &str, code: i32, text: &str) -> Self {
            self.answers.push((prefix.to_string(), code, text.to_string()));
            self
        }
    }

    impl Runner for Fake {
        fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
            let call = std::iter::once(program.to_string()).chain(args.iter().cloned()).collect::<Vec<_>>().join(" ");
            self.calls.push(call.clone());
            match self.answers.iter().find(|(p, _, _)| call.starts_with(p.as_str())) {
                Some((_, code, text)) => Ok(Output { code: *code, text: text.clone() }),
                None => Err(format!("„{program}“ ist nicht installiert")),
            }
        }
    }

    const UNITS: &str = "Id=cups.socket\nLoadState=loaded\nActiveState=active\nUnitFileState=enabled\n\n\
                         Id=cups.service\nLoadState=loaded\nActiveState=inactive\nUnitFileState=disabled\n\n\
                         Id=avahi-daemon.service\nLoadState=loaded\nActiveState=active\nUnitFileState=enabled\n";
    const ALL: &str = "cups 2:2.4.21-1\ncups-filters 2.0.1-3\nipp-usb 0.9.34-2\nnss-mdns 0.15.1-3\nprint-manager 1:6.8.4-1\nsystem-config-printer 1.5.18-7\n";
    const NSSWITCH: &str = "passwd: files systemd\nhosts: mymachines mdns_minimal [NOTFOUND=return] resolve [!UNAVAIL=return] files myhostname dns\n";
    const BROTHER: &str = "Brother MFC-L8690CDW series\t=ipp\tlocal.\tBRW105BAD2B1A3C.local.\tBrother MFC-L8690CDW series\t\
                           application/octet-stream,image/urf,image/pwg-raster,application/pdf\tW8,SRGB24,CP1,IS1-4,MT1-3-4-5-8,OB10,PQ4,RS300-600,V1.4,DM1\t\
                           e3248000-80ce-11db-8000-30055c773bcf\t\t";

    fn tools() -> Tools {
        Tools { read: None, change: Some(PathBuf::from("/usr/lib/desktop-studio/system-aendern")), boot: None, rules: None }
    }

    /// Ein Ordner als Wurzel, mit /etc/nsswitch.conf (mit mdns).
    fn empty_root(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ds-drucker-{}-{name}", std::process::id()));
        let _ = std::fs::create_dir_all(dir.join("etc"));
        // Mehrere Tests teilen sich einen Ordner und laufen gleichzeitig. Die Datei wird deshalb unter
        // anderem Namen geschrieben und dann umbenannt: So liest kein Test eine eben geleerte Datei
        // (12.12.2026: ein Bau scheiterte daran, weil gerade ein anderer Test sie neu schrieb).
        let tmp = dir.join(format!("etc/nsswitch.conf.{:?}", std::thread::current().id()));
        let _ = std::fs::write(&tmp, NSSWITCH);
        let _ = std::fs::rename(&tmp, dir.join("etc/nsswitch.conf"));
        dir
    }

    #[test]
    fn dienste_lesen() {
        let units = parse_units(UNITS);
        assert!(units["cups.socket"].active() && units["cups.socket"].enabled());
        assert!(!units["cups.service"].active());
        let mut notes = Vec::new();
        let places = Places::under(&empty_root("dienste"));
        let mut r = Fake::default().answer("systemctl show", 0, UNITS);
        let b = read_base(&mut r, &places, &parse_installed(ALL), &mut notes);
        assert!(b.mdns);
        assert_eq!((b.cups.as_str(), b.cups_boot, b.avahi.as_str(), b.avahi_boot, b.fix), ("bereit", true, "an", true, false));
        // ein Paket fehlt, die Druckersuche ist aus
        let mut r = Fake::default().answer("systemctl show", 0, &UNITS.replace("ActiveState=active\nUnitFileState=enabled\n", "ActiveState=inactive\nUnitFileState=disabled\n"));
        let b = read_base(&mut r, &places, &parse_installed(&ALL.replace("ipp-usb 0.9.34-2\n", "")), &mut notes);
        assert_eq!(b.missing, vec!["ipp-usb"]);
        assert_eq!((b.cups.as_str(), b.avahi.as_str(), b.fix), ("aus", "aus", true));
        // systemctl geht nicht (Container): unbekannt, nichts einzurichten
        let mut r = Fake::default().answer("systemctl show", 1, "System has not been booted with systemd as init system (PID 1).");
        let b = read_base(&mut r, &places, &parse_installed(ALL), &mut notes);
        assert_eq!((b.cups.as_str(), b.fix), ("unbekannt", false));
        assert!(notes.last().unwrap().contains("booted with systemd"));
        // nss-mdns nicht eingetragen: einzurichten
        let root = empty_root("ohne-mdns");
        std::fs::write(root.join("etc/nsswitch.conf"), "hosts: mymachines resolve [!UNAVAIL=return] files myhostname dns\n# hosts: mdns\n").unwrap();
        let mut r = Fake::default().answer("systemctl show", 0, UNITS);
        let b = read_base(&mut r, &Places::under(&root), &parse_installed(ALL), &mut notes);
        assert!(!b.mdns && b.fix);
        assert!(nsswitch_mdns("hosts: files mdns4_minimal [NOTFOUND=return] dns") && !nsswitch_mdns("hosts: files dns # mdns"));
    }

    #[test]
    fn optionen_von_lpoptions() {
        let o = parse_options("copies=1 device-uri=dnssd://Brother%20MFC._ipp._tcp.local/?uuid=e3 printer-info='Büro, 1. Stock' \
                               printer-make-and-model='Brother MFC-L8690CDW series - IPP Everywhere' printer-location printer-state=3 \
                               note=\"mit \\\"Anführung\\\"\" printer-is-temporary=false");
        assert_eq!(o["printer-make-and-model"], "Brother MFC-L8690CDW series - IPP Everywhere");
        assert_eq!(o["printer-info"], "Büro, 1. Stock");
        assert_eq!(o["printer-location"], "");
        assert_eq!(o["note"], "mit \"Anführung\"");
        assert_eq!(o["printer-state"], "3");
        assert_eq!(o["device-uri"], "dnssd://Brother%20MFC._ipp._tcp.local/?uuid=e3");
    }

    #[test]
    fn verbindungen() {
        assert_eq!(connection_of("dnssd://Brother%20MFC-L8690CDW%20series._ipp._tcp.local/?uuid=e3"), ("Netzwerk".into(), "Brother MFC-L8690CDW series".into()));
        assert_eq!(connection_of("ipp://BRW105BAD2B1A3C.local:631/ipp/print"), ("Netzwerk".into(), "BRW105BAD2B1A3C.local".into()));
        assert_eq!(connection_of("ipp://localhost:60000/ipp/print"), ("USB".into(), String::new()));
        assert_eq!(connection_of("usb://Samsung/ML-2160%20Series?serial=Z7"), ("USB".into(), String::new()));
        assert_eq!(connection_of("socket://192.168.1.20:9100"), ("Netzwerk".into(), "192.168.1.20".into()));
        assert_eq!(connection_of("ipp://[fe80::1]:631/ipp/print"), ("Netzwerk".into(), "[fe80::1]".into()));
        assert_eq!(connection_of("cups-pdf:/"), ("PDF".into(), String::new()));
    }

    #[test]
    fn gefundene_drucker() {
        let ipps = BROTHER.replacen("\t=ipp\t", "\t=ipps\t", 1);
        let usb = "HP DeskJet 2700 series [9A1B2C]\tipp\tlocal.\tlocalhost.\tHP DeskJet 2700 series\timage/urf,application/pdf\t\t\
                   5b0a5c4e-1d2f-4a51-9e2a-0c3d4e5f6a7b\t03f0:3d53\tCN12AB34CD";
        let old = "Laser im Flur\tipp\tlocal.\tlaser.local.\tKyocera FS-1020\tapplication/postscript\t\t\t\t";
        // (die letzte Zeile ohne die leeren Felder am Ende – so kommt sie aus dem Runner)
        let list = parse_found(&format!("{ipps}\n{BROTHER}\n{usb}\nkaputt\n{}", old.trim_end()));
        assert_eq!(list.len(), 3);
        let b = &list[0];
        assert_eq!(b.model, "Brother MFC-L8690CDW series");
        assert_eq!(b.uri, "dnssd://Brother%20MFC-L8690CDW%20series._ipp._tcp.local/?uuid=e3248000-80ce-11db-8000-30055c773bcf");
        assert!(b.driverless && b.hint.is_empty());
        assert_eq!((b.connection.as_str(), b.host.as_str()), ("Netzwerk", "BRW105BAD2B1A3C.local"));
        let h = &list[1];
        assert_eq!((h.connection.as_str(), h.host.as_str(), h.usb.0.as_str()), ("USB", "", "03f0:3d53"));
        let k = &list[2];
        assert!(!k.driverless && k.uri.is_empty() && k.hint.contains("Treiber"));
        // nur _ipps gefunden: dann eben das
        let only = parse_found(&ipps);
        assert!(only[0].uri.starts_with("dnssd://Brother%20MFC-L8690CDW%20series._ipps._tcp.local/"));
    }

    #[test]
    fn namen_und_adressen() {
        assert_eq!(queue_name("Brother MFC-L8690CDW series", &[]), "Brother_MFC-L8690CDW_series");
        assert_eq!(queue_name("Brother MFC-L8690CDW series", &["brother_mfc-l8690cdw_series".into()]), "Brother_MFC-L8690CDW_series_2");
        assert_eq!(queue_name("  ##  ", &[]), "Drucker");
        assert_eq!(queue_name("-Laser-", &[]), "Laser-");
        assert!(!valid_queue_name("-x"));
        assert_eq!(queue_name("Épson ÄT-2750 (Büro)", &[]), "pson_T-2750_B_ro");
        assert!(valid_queue_name("Brother_MFC-L8690CDW_series") && !valid_queue_name("a b") && !valid_queue_name("") && !valid_queue_name("-x/y"));
        assert_eq!(percent_encode("Brother MFC (Büro)"), "Brother%20MFC%20%28B%C3%BCro%29");
        assert_eq!(percent_decode("Brother%20MFC%20%28B%C3%BCro%29"), "Brother MFC (Büro)");
        assert_eq!(percent_decode("100%"), "100%");
        assert!(valid_uuid("e3248000-80ce-11db-8000-30055c773bcf") && !valid_uuid("e3248000") && !valid_uuid("e3248000-80ce-11db-8000-30055c773bcg"));
    }

    #[test]
    fn usb_aus_sys() {
        let root = empty_root("usb");
        let usb = root.join("sys/bus/usb/devices");
        let _ = std::fs::remove_dir_all(&usb);
        let dev = |name: &str, files: &[(&str, &str)]| {
            std::fs::create_dir_all(usb.join(name)).unwrap();
            for (f, v) in files {
                std::fs::write(usb.join(name).join(f), format!("{v}\n")).unwrap();
            }
        };
        dev("1-2", &[("idVendor", "04e8"), ("idProduct", "330f"), ("manufacturer", "Samsung Electronics Co., Ltd."), ("product", "ML-2160 Series"), ("serial", "Z7TBB8KD")]);
        dev("1-2:1.0", &[("bInterfaceClass", "07"), ("bInterfaceSubClass", "01"), ("bInterfaceProtocol", "02")]);
        dev("1-3", &[("idVendor", "03F0"), ("idProduct", "3D53"), ("product", "DeskJet 2700 series"), ("serial", "CN12AB34CD")]);
        dev("1-3:1.0", &[("bInterfaceClass", "07"), ("bInterfaceSubClass", "01"), ("bInterfaceProtocol", "02")]);
        dev("1-3:1.1", &[("bInterfaceClass", "07"), ("bInterfaceSubClass", "01"), ("bInterfaceProtocol", "04")]);
        dev("1-4", &[("idVendor", "046d"), ("idProduct", "c52b"), ("product", "USB Receiver")]);
        dev("1-4:1.0", &[("bInterfaceClass", "03")]);
        let places = Places::under(&root);
        let installed = parse_installed(ALL);
        let mut found = Vec::new();
        add_usb(&places, &installed, &mut found);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].model, "Samsung Electronics Co., Ltd. ML-2160 Series");
        assert!(!found[0].driverless && found[0].hint.contains("Treiber"));
        assert!(found[1].driverless && found[1].hint.contains("nicht gefunden"));
        // über ipp-usb schon im Netz gefunden: nicht doppelt
        let mut found = parse_found("HP DeskJet 2700 series [CN12]\tipp\tlocal.\tlocalhost.\tHP DeskJet 2700 series\timage/urf\t\t5b0a5c4e-1d2f-4a51-9e2a-0c3d4e5f6a7b\t03f0:3d53\tCN12AB34CD");
        add_usb(&places, &installed, &mut found);
        assert_eq!(found.len(), 2);
        assert_eq!(found.iter().filter(|f| f.model.contains("DeskJet")).count(), 1);
        // ohne ipp-usb: geht erst, wenn es installiert ist
        let mut found = Vec::new();
        add_usb(&places, &parse_installed("cups 2.4\n"), &mut found);
        assert!(found[1].hint.contains("sobald ipp-usb installiert ist"));
        let _ = std::fs::remove_dir_all(&root);
    }

    fn sample(runner: &mut Fake) -> State {
        read(runner, &Places::under(&empty_root("leer")), &tools())
    }

    fn runner() -> Fake {
        Fake::default()
            .answer("pacman -Q", 0, ALL)
            .answer("systemctl show", 0, UNITS)
            .answer("env LC_ALL=C lpstat -d", 0, "system default destination: Flur")
            .answer("env LC_ALL=C lpstat -v", 0, "device for Flur: socket://192.168.1.20:9100\ndevice for Tmp: ipp://x.local/ipp/print\n")
            .answer("env LC_ALL=C lpoptions -p Flur", 0, "device-uri=socket://192.168.1.20:9100 printer-make-and-model='Generic PCL 6/PCL XL Printer Foomatic/pxlcolor' printer-state=5 printer-is-accepting-jobs=true")
            .answer("env LC_ALL=C lpoptions -p Tmp", 0, "printer-is-temporary=true")
            .answer("ippfind", 0, BROTHER)
    }

    #[test]
    fn ganzer_stand_und_plaene() {
        let mut r = runner();
        let s = sample(&mut r);
        assert!(s.notes.is_empty(), "{:?}", s.notes);
        assert_eq!(s.queues.len(), 1);
        let q = &s.queues[0];
        assert!(q.default && !q.driverless && q.state == "angehalten" && q.host == "192.168.1.20");
        assert_eq!(s.found.len(), 1);
        assert_eq!(s.found[0].suggested, "Brother_MFC-L8690CDW_series");
        assert!(r.calls.iter().any(|c| c.starts_with("ippfind -T 2 _ipp._tcp _ipps._tcp --exec /usr/bin/printf")
            && c.contains("{service_name} {service_scheme} {service_domain}") && c.ends_with("{txt_usb_ser} ;")));
        let text = s.text();
        assert!(text.contains("Druckdienst:     CUPS 2:2.4.21-1 – bereit (startet bei Bedarf)"), "{text}");
        assert!(text.contains("Eingerichtet:    Flur (Standard) – Treiber: Generic PCL 6/PCL XL Printer Foomatic/pxlcolor – Netzwerk (192.168.1.20) – angehalten"), "{text}");
        assert!(text.contains("Gefunden:        Brother MFC-L8690CDW series – Netzwerk (BRW105BAD2B1A3C.local) – geht ohne Treiber – einzurichten als Brother_MFC-L8690CDW_series"), "{text}");

        let p = plan(&s, "drucker-einrichten", &[s.found[0].id.clone()]).unwrap();
        assert_eq!(p.title, "Brother MFC-L8690CDW series einrichten?");
        assert_eq!(p.args, vec!["drucker-einrichten", &s.found[0].uri, "Brother_MFC-L8690CDW_series"]);
        assert!(!p.lines.iter().any(|l| l.contains("Standarddrucker")));
        assert_eq!(plan(&s, "drucken-einrichten", &[]).unwrap_err(), "Drucken ist schon eingerichtet.");
        let p = plan(&s, "drucker-entfernen", &["Flur".into()]).unwrap();
        assert_eq!(p.args, vec!["drucker-entfernen", "Flur"]);
        assert!(p.lines.iter().any(|l| l.contains("Standarddrucker")));
        assert!(plan(&s, "drucker-entfernen", &["Tmp".into()]).is_err());
        assert!(plan(&s, "drucker-einrichten", &["gibt-es-nicht".into()]).is_err());
        assert!(plan(&s, "quatsch", &[]).is_err());
        // ohne Namensauflösung im Netz: erst „Drucken einrichten“, das nsswitch.conf ändert (mit Snapshot)
        let mut s3 = s.clone();
        s3.base.mdns = false;
        s3.base.fix = true;
        assert!(plan(&s3, "drucker-einrichten", &[s.found[0].id.clone()]).unwrap_err().contains("nss-mdns"));
        let p = plan(&s3, "drucken-einrichten", &[]).unwrap();
        assert_eq!(p.lines, vec!["Druckernamen im Netz (….local) auflösen: „mdns4_minimal [NOTFOUND=return]“ in die Zeile „hosts:“ von /etc/nsswitch.conf eintragen"]);
        assert!(p.note.contains("Snapshot an"));

        // eingerichtet: dieselbe UUID in der Adresse
        let mut r = runner()
            .answer("env LC_ALL=C lpstat -v", 0, "device for Brother: dnssd://Brother%20MFC-L8690CDW%20series._ipp._tcp.local/?uuid=e3248000-80ce-11db-8000-30055c773bcf\n")
            .answer("env LC_ALL=C lpoptions -p Brother", 0, "printer-make-and-model='Brother MFC-L8690CDW series - IPP Everywhere' printer-state=3");
        r.answers.retain(|(p, _, t)| !(p == "env LC_ALL=C lpstat -v" && t.contains("Flur")));
        let s = sample(&mut r);
        assert_eq!(s.found[0].queue, "Brother");
        assert!(s.queues[0].driverless && s.queues[0].state == "bereit");
        assert_eq!(plan(&s, "drucker-einrichten", &[s.found[0].id.clone()]).unwrap_err(), "Brother MFC-L8690CDW series ist schon eingerichtet als „Brother“.");

        // ohne Werkzeug: nichts zu ändern
        let mut s2 = s.clone();
        s2.can.change = false;
        assert!(plan(&s2, "drucker-entfernen", &["Brother".into()]).unwrap_err().contains("Werkzeug"));
    }

    #[test]
    fn druckdienst_aus_und_erster_drucker() {
        let off = UNITS.replace("Id=cups.socket\nLoadState=loaded\nActiveState=active\nUnitFileState=enabled", "Id=cups.socket\nLoadState=loaded\nActiveState=inactive\nUnitFileState=disabled");
        let mut r = Fake::default().answer("pacman -Q", 0, ALL).answer("systemctl show", 0, &off).answer("ippfind", 1, "");
        let s = sample(&mut r);
        assert!(s.base.fix && s.queues.is_empty() && s.found.is_empty() && s.searched);
        assert!(s.notes[0].contains("Druckdienst ist aus"));
        assert!(!r.calls.iter().any(|c| c.contains("lpstat")));
        let p = plan(&s, "drucken-einrichten", &[]).unwrap();
        assert_eq!(p.lines, vec!["Druckdienst einschalten (cups.socket – startet bei Bedarf, auch nach einem Neustart)"]);
        assert!(p.note.contains("kein Snapshot"));
        // Druckdienst läuft, noch kein Drucker: der erste wird Standard
        let mut r = Fake::default()
            .answer("pacman -Q", 0, ALL)
            .answer("systemctl show", 0, UNITS)
            .answer("env LC_ALL=C lpstat -d", 0, "no system default destination")
            .answer("env LC_ALL=C lpstat -v", 1, "lpstat: No destinations added.")
            .answer("ippfind", 0, BROTHER);
        let s = sample(&mut r);
        assert!(s.notes.is_empty(), "{:?}", s.notes);
        let p = plan(&s, "drucker-einrichten", &[s.found[0].id.clone()]).unwrap();
        assert!(p.lines.iter().any(|l| l == "Wird Standarddrucker – bisher gibt es keinen."));
    }

    #[test]
    fn testseite() {
        let mut r = runner().answer("env LC_ALL=C lp -d Flur", 0, "request id is Flur-12 (1 file(s))");
        let mut s = sample(&mut r);
        s.can.testpage = true;
        assert_eq!(test_page(&mut r, &s, "Flur").unwrap(), "Testseite an „Flur“ geschickt (Auftrag Flur-12).");
        assert!(r.calls.iter().any(|c| c == "env LC_ALL=C lp -d Flur /usr/share/cups/data/testprint"));
        assert!(test_page(&mut r, &s, "Unbekannt").is_err());
        let mut r = runner().answer("env LC_ALL=C lp -d Flur", 1, "lp: The printer or class is not accepting jobs.");
        assert!(test_page(&mut r, &s, "Flur").unwrap_err().contains("not accepting"));
        s.can.testpage = false;
        assert!(test_page(&mut r, &s, "Flur").unwrap_err().contains("fehlt"));
    }
}
