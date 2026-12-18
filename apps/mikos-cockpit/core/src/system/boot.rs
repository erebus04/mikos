//! Das Bootmenü (Limine) lesen: Einträge, Standard-Kernel, Snapshots – aus limine.conf oder, wenn
//! der Benutzer sie nicht lesen darf, über das Werkzeug `bootmenue-lesen`. Teil von [`super`].

use super::*;

/// Ein Wert aus /etc/default/limine (die letzte Zeile gilt), ohne Anführungszeichen.
pub(super) fn limine_setting(text: &str, name: &str) -> Option<String> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix(name)?.strip_prefix('=').map(|v| v.trim().trim_matches('"').trim().to_string()))
        .next_back()
}

/// Eine Zeile des Menüs, die einen Eintrag beginnt: Tiefe (Zahl der „/“) und Name (ohne „+“).
pub(super) fn menu_entry(line: &str) -> Option<(usize, String)> {
    let line = line.trim();
    let depth = line.chars().take_while(|c| *c == '/').count();
    if depth == 0 {
        return None;
    }
    let name = line[depth..].strip_prefix('+').unwrap_or(&line[depth..]).trim();
    Some((depth, name.to_string()))
}

/// Liest das Bootmenü aus dem Text der limine.conf (oder der Ausgabe von `bootmenue-lesen`).
/// `target` ist TARGET_OS_NAME aus /etc/default/limine.
pub fn parse_boot(text: &str, target: Option<&str>) -> Boot {
    // alle Einträge in der Reihenfolge der Datei: (Tiefe, Name, oberer Eintrag, Kennung des Kernels)
    let mut entries: Vec<(usize, String, String, String)> = Vec::new();
    let mut top = String::new();
    let mut timeout = String::new();
    let mut default_entry = String::new();
    let mut remember = false;
    for raw in text.lines() {
        if let Some(v) = raw.strip_prefix("timeout:") {
            timeout = v.trim().to_string();
        } else if let Some(v) = raw.strip_prefix("default_entry:") {
            default_entry = v.trim().to_string();
        } else if let Some(v) = raw.strip_prefix("remember_last_entry:") {
            remember = v.trim() == "yes";
        } else if let Some((depth, name)) = menu_entry(raw) {
            if depth == 1 {
                top = name.clone();
            }
            entries.push((depth, name, top.clone(), String::new()));
        } else if let Some(id) = raw.trim().strip_prefix("comment: kernel-id=") {
            if let Some(last) = entries.last_mut() {
                if last.0 == 2 && last.3.is_empty() {
                    last.3 = id.trim().to_string();
                }
            }
        }
    }
    let os = target
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .or_else(|| entries.iter().find(|e| e.0 == 2 && !e.3.is_empty()).map(|e| e.2.clone()))
        .unwrap_or_default();
    let kernels: Vec<String> = entries.iter().filter(|e| e.0 == 2 && e.2 == os && !e.3.is_empty()).map(|e| e.3.clone()).collect();
    // ohne Wahl: default_entry als Nummer (gezählt über alle Einträge) oder als Pfad „MikOS/linux“
    let pointed = if let Ok(n) = default_entry.parse::<usize>() {
        entries.get(n.saturating_sub(1))
    } else if let Some((dir, name)) = default_entry.split_once('/') {
        entries.iter().find(|e| e.0 == 2 && e.2 == dir && e.1 == name)
    } else if default_entry.is_empty() {
        entries.first()
    } else {
        None
    };
    let default_kernel = pointed.filter(|e| e.0 == 2 && e.2 == os && !e.3.is_empty()).map(|e| e.3.clone()).unwrap_or_default();
    // Der erste Eintrag oben muss der aufgeklappte des Systems sein: dann ist Eintrag 2 sein erster Kernel.
    let first_top = text.lines().find(|l| menu_entry(l).is_some_and(|(d, _)| d == 1)).map(str::trim).unwrap_or("");
    let mut note = String::new();
    let mut settable = false;
    if kernels.is_empty() {
        note = format!("Im Bootmenü steht unter „{os}“ kein Kernel.");
    } else if first_top != format!("/+{os}") {
        note = format!("Das Bootmenü ist anders aufgebaut als erwartet (oben steht nicht der aufgeklappte Eintrag „{os}“).");
    } else {
        settable = true;
        if !remember && default_kernel.is_empty() {
            // kein Hindernis: Festlegen behebt es
            note = format!("Ohne Wahl startet kein Kernel dieses Systems (default_entry: {default_entry}).");
        }
    }
    // Einträge der Snapshots: dritte Ebene, „<Nummer> │ <Zeitpunkt>“
    let mut snapshots: Vec<u64> = entries
        .iter()
        .filter(|e| e.0 == 3 && e.2 == os)
        .filter_map(|e| {
            let digits: String = e.1.chars().take_while(char::is_ascii_digit).collect();
            let rest = &e.1[digits.len()..];
            (rest.is_empty() || rest.starts_with([' ', '│', '|'])).then(|| digits.parse().ok()).flatten()
        })
        .collect();
    snapshots.sort_unstable();
    snapshots.dedup();
    Boot {
        state: "ok".into(),
        os,
        snapshots,
        settable,
        kernels,
        timeout,
        remember_last: remember,
        default_kernel: if remember { String::new() } else { default_kernel },
        note,
        ..Boot::default()
    }
}

/// MAX_SNAPSHOT_ENTRIES aus /etc/limine-snapper-sync.conf (sonst /etc/default/limine); 0: nicht gesetzt oder
/// limine-snapper-sync fehlt. Hinter der Zahl darf ein Kommentar stehen.
pub(super) fn snapshot_entries(places: &Places) -> u32 {
    if !places.at("/usr/bin/limine-snapper-sync").is_file() {
        return 0;
    }
    ["/etc/limine-snapper-sync.conf", "/etc/default/limine"]
        .iter()
        .filter_map(|f| std::fs::read_to_string(places.at(f)).ok())
        .filter_map(|text| limine_setting(&text, "MAX_SNAPSHOT_ENTRIES"))
        .find_map(|v| v.split(|c: char| !c.is_ascii_digit()).next().and_then(|d| d.parse().ok()))
        .unwrap_or(0)
}

/// Kann die Firmware „beim nächsten Start in die Einstellungen“? Die UEFI-Variable OsIndicationsSupported
/// (vier Bytes Merkmale, dann der Wert) nennt es im untersten Bit.
pub(super) fn firmware_setup(places: &Places) -> bool {
    std::fs::read(places.at("/sys/firmware/efi/efivars/OsIndicationsSupported-8be4df61-93ca-11d2-aa0d-00e098032b8c")).is_ok_and(|bytes| bytes.len() >= 5 && bytes[4] & 1 == 1)
}

/// Liest das Bootmenü: limine.conf direkt, wenn der Benutzer sie lesen darf, sonst über das
/// Werkzeug `bootmenue-lesen` (pkexec, ohne Passwort).
pub(super) fn read_boot(runner: &mut dyn Runner, places: &Places, tools: &Tools) -> Boot {
    let defaults = std::fs::read_to_string(places.at("/etc/default/limine")).ok();
    let setting = |name: &str| defaults.as_deref().and_then(|t| limine_setting(t, name)).filter(|v| !v.is_empty());
    let mut dirs: Vec<String> = setting("ESP_PATH").into_iter().collect();
    dirs.extend(["/efi", "/boot", "/boot/efi", "/limine"].map(String::from));
    let mut found: Option<(String, String)> = None;
    let mut denied = false;
    for dir in &dirs {
        let path = format!("{}/limine.conf", dir.trim_end_matches('/'));
        match std::fs::read_to_string(places.at(&path)) {
            Ok(text) => {
                found = Some((path, text));
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => denied = true,
            Err(_) => {}
        }
    }
    if found.is_none() && (denied || defaults.is_some()) {
        if let Some(tool) = &tools.boot {
            if let Ok(out) = runner.run("pkexec", &[tool.to_string_lossy().into_owned()]) {
                match out.code {
                    0 => {
                        let path = out.text.lines().next().and_then(|l| l.strip_prefix("# ")).unwrap_or("").to_string();
                        found = Some((path, out.text));
                    }
                    3 => return Boot { state: "kein".into(), ..Boot::default() },
                    _ => {}
                }
            }
        }
    }
    let Some((conf, text)) = found else {
        return if denied || defaults.is_some() {
            Boot { state: "unlesbar".into(), note: "Das Bootmenü (limine.conf) ließ sich nicht lesen.".into(), ..Boot::default() }
        } else {
            Boot { state: "kein".into(), ..Boot::default() }
        };
    };
    let mut boot = parse_boot(&text, setting("TARGET_OS_NAME").as_deref());
    boot.conf = conf;
    boot.boot_order = setting("BOOT_ORDER").unwrap_or_default();
    boot.adjustable = !boot.conf.is_empty() && setting("ENABLE_ENROLL_LIMINE_CONFIG").as_deref() != Some("yes");
    boot.snapshot_entries = snapshot_entries(places);
    boot.firmware_setup = firmware_setup(places);
    boot.timeouts = BOOT_TIMEOUTS.to_vec();
    // Ändern geht nur mit den Limine-Werkzeugen und ihren Einstellungen
    if boot.settable {
        let blocker = if !places.at("/usr/bin/limine-mkinitcpio").is_file() {
            "limine-mkinitcpio fehlt (Paket limine-mkinitcpio-hook)."
        } else if defaults.is_none() {
            "/etc/default/limine fehlt (Einstellungen der Limine-Werkzeuge)."
        } else if setting("ENABLE_ENROLL_LIMINE_CONFIG").as_deref() == Some("yes") {
            "Die Prüfsumme der limine.conf ist im Startprogramm eingetragen (ENABLE_ENROLL_LIMINE_CONFIG=yes) – das Bootmenü ändert die Seite dann nicht."
        } else {
            ""
        };
        if !blocker.is_empty() {
            boot.settable = false;
            boot.note = blocker.to_string();
        }
    }
    boot
}
