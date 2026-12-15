//! Fehlende Bestandteile nachinstallieren: Zu einer Einstellung, deren Bestandteil hier fehlt (ein
//! Icon-Theme, ein Farbschema …), das Paket finden, das ihn mitbringt, und es installieren.
//!
//! Gesucht wird zuerst in einer kleinen Liste sicher bekannter Pakete (die von MikOS und die
//! üblichen von KDE), dann in der Dateiliste der Paketquellen (`pacman -F`) – die gibt es nur,
//! wenn sie einmal geladen wurde (`sudo pacman -Fy`). Installiert wird wie das Zusatzpaket der
//! Wallpaper-Seite über `pkexec pacman -S --needed`, ohne die Paketlisten aufzufrischen.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::run::Runner;
use crate::{overview, theme, Env};

/// Ergebnis der Suche für die Oberfläche.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Missing {
    /// Pakete, die die fehlenden Bestandteile mitbringen (ohne Doppelte)
    pub packages: Vec<String>,
    /// fehlende Bestandteile, für die sich kein Paket fand („Icons „X““)
    pub unknown: Vec<String>,
    /// fehlende Bestandteile insgesamt
    pub count: usize,
}

/// Sicher bekannte Pakete: Einstellung, Name (genau oder als Anfang mit `*`), Paket.
const KNOWN: &[(&str, &str, &str)] = &[
    // MikOS
    ("color-scheme", "Colloid*", "mikos-theme-kde"),
    ("plasma-theme", "Colloid*", "mikos-theme-kde"),
    ("kvantum", "Colloid*", "mikos-theme-kde"),
    ("decoration", "*__aurorae__svg__Colloid*", "mikos-theme-kde"),
    ("gtk-theme", "Colloid*", "mikos-theme-gtk"),
    ("icons", "Colloid*", "mikos-icons"),
    ("icons", "MikOS*", "mikos-symbole"),
    ("cursor", "Colloid*", "mikos-icons"),
    ("cursor", "MikOS*", "mikos-symbole"),
    ("look-and-feel", "org.mikos.desktop", "mikos-settings"),
    // KDE
    ("icons", "breeze", "breeze-icons"),
    ("icons", "breeze-dark", "breeze-icons"),
    ("cursor", "breeze_cursors", "breeze"),
    ("cursor", "Breeze_Light", "breeze"),
    ("gtk-theme", "Breeze", "breeze-gtk"),
    ("gtk-theme", "Breeze-Dark", "breeze-gtk"),
    // weitere verbreitete
    ("icons", "Papirus*", "papirus-icon-theme"),
    ("icons", "Adwaita", "adwaita-icon-theme"),
    ("cursor", "Adwaita", "adwaita-cursors"),
];

fn matches(pattern: &str, value: &str) -> bool {
    match (pattern.strip_prefix('*'), pattern.strip_suffix('*')) {
        (Some(rest), _) if rest.ends_with('*') => value.contains(rest.trim_end_matches('*')),
        (_, Some(start)) => value.starts_with(start),
        (Some(end), None) => value.ends_with(end),
        _ => pattern == value,
    }
}

/// Ein Paketname, wie pacman ihn kennt.
pub fn valid_package(name: &str) -> bool {
    !name.is_empty() && name.len() <= 100 && !name.starts_with(['-', '.'])
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"@._+-".contains(&b))
}

/// Für reguläre Ausdrücke von `pacman -Fx`: Zeichen mit Sonderbedeutung schützen.
fn escape(value: &str) -> String {
    value.chars().flat_map(|c| if "\\.^$|?*+()[]{}".contains(c) { vec!['\\', c] } else { vec![c] }).collect()
}

/// Die Datei, an der sich ein Bestandteil im System erkennen lässt, als Ausdruck für `pacman -Fx`.
fn file_pattern(id: &str, value: &str) -> Option<String> {
    let v = escape(value);
    Some(match id {
        "color-scheme" => format!("^usr/share/color-schemes/{v}\\.colors$"),
        "plasma-theme" => format!("^usr/share/plasma/desktoptheme/{v}/metadata\\.(json|desktop)$"),
        "look-and-feel" => format!("^usr/share/plasma/look-and-feel/{v}/metadata\\.(json|desktop)$"),
        "icons" => format!("^usr/share/icons/{v}/index\\.theme$"),
        "cursor" => format!("^usr/share/icons/{v}/cursors/left_ptr$"),
        "gtk-theme" => format!("^usr/share/themes/{v}/(index\\.theme|gtk-3\\.0/gtk\\.css)$"),
        "kvantum" => format!("^usr/share/Kvantum/[^/]+/{v}\\.kvconfig$"),
        "decoration" => {
            let theme = value.split_once("__aurorae__svg__")?.1.split(['/', ' ']).next()?;
            format!("^usr/share/aurorae/themes/{}/metadata\\.(json|desktop)$", escape(theme))
        }
        _ => return None,
    })
}

/// Das Paket, das einen Bestandteil mitbringt; `None`, wenn es sich nicht ermitteln lässt.
pub fn package_for(runner: &mut dyn Runner, id: &str, value: &str) -> Option<String> {
    if let Some((_, _, package)) = KNOWN.iter().find(|(i, p, _)| *i == id && matches(p, value)) {
        return Some((*package).to_string());
    }
    let pattern = file_pattern(id, value)?;
    let out = runner.run("pacman", &["-Fqx".to_string(), pattern]).ok().filter(|o| o.code == 0)?;
    // Antwort: „repo/paket“ je Zeile
    out.text.lines().map(str::trim).filter_map(|l| l.rsplit('/').next()).find(|p| valid_package(p)).map(str::to_string)
}

/// Die fehlenden Bestandteile dieser Einstellungen und die Pakete dazu.
pub fn missing(runner: &mut dyn Runner, env: &Env, components: &BTreeMap<String, String>) -> Missing {
    let labels = overview::setting_labels();
    let mut out = Missing::default();
    for (id, value) in components {
        // die Kvantum-Fassung in der eigenen Akzentfarbe erzeugt MikOS Cockpit selbst
        if value.is_empty() || theme::is_installed(env, id, value) || (id == "kvantum" && value.starts_with(crate::accent::GENERATED)) {
            continue;
        }
        out.count += 1;
        match package_for(runner, id, value) {
            Some(p) if !out.packages.contains(&p) => out.packages.push(p),
            Some(_) => {}
            None => {
                let label = labels.iter().find(|(i, _)| *i == id.as_str()).map_or(id.as_str(), |(_, l)| *l);
                out.unknown.push(format!("{label} „{value}“"));
            }
        }
    }
    out
}

impl Missing {
    /// Als JSON für die Oberfläche.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }
}

/// Installiert Pakete über `pkexec pacman -S --needed`. Gibt Erfolg und einen Text zurück.
pub fn install(runner: &mut dyn Runner, packages: &[String]) -> (bool, String) {
    if packages.is_empty() {
        return (false, "Es gibt nichts zu installieren.".to_string());
    }
    if let Some(bad) = packages.iter().find(|p| !valid_package(p)) {
        return (false, format!("„{bad}“ ist kein gültiger Paketname; nichts installiert."));
    }
    let mut args: Vec<String> = ["/usr/bin/pacman", "-S", "--needed", "--noconfirm", "--noprogressbar"].iter().map(|a| (*a).to_string()).collect();
    args.extend(packages.iter().cloned());
    let list = packages.iter().map(|p| format!("„{p}“")).collect::<Vec<_>>().join(", ");
    match runner.run("pkexec", &args) {
        Err(why) => (false, format!("Das Installieren ließ sich nicht starten: {why}.")),
        Ok(out) if out.code == 0 => (true, format!("Installiert: {list}.")),
        Ok(out) if out.code == 126 => (false, "Abgebrochen – es wurde nichts installiert.".to_string()),
        Ok(out) if out.code == 127 => (false, "Die Anmeldung als Verwalter hat nicht geklappt – es wurde nichts installiert.".to_string()),
        Ok(out) => {
            let lines: Vec<&str> = out.text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
            let why = lines.iter().rev().find(|l| l.starts_with("error:") || l.starts_with("Fehler:")).or(lines.last())
                .map_or_else(|| format!("pacman meldet einen Fehler (Code {})", out.code), |l| (*l).to_string());
            (false, format!("{list} ließ sich nicht installieren: {why} – oft hilft es, zuerst das System zu aktualisieren \
                             (im Terminal: sudo pacman -Syu) und es dann noch einmal zu versuchen."))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::{Output, RecordingRunner};

    #[test]
    fn bekannte_pakete_und_muster() {
        assert!(matches("Colloid*", "Colloid-Nord-Dark"));
        assert!(!matches("Colloid*", "Breeze"));
        assert!(matches("*__aurorae__svg__Colloid*", "org.kde.kwin.aurorae / __aurorae__svg__Colloid-dark-round"));
        assert!(matches("breeze", "breeze") && !matches("breeze", "breeze-dark"));
        let mut r = RecordingRunner::default();
        assert_eq!(package_for(&mut r, "icons", "Colloid-Nord-Light").as_deref(), Some("mikos-icons"));
        assert_eq!(package_for(&mut r, "icons", "MikOS-Dark").as_deref(), Some("mikos-symbole"));
        assert_eq!(package_for(&mut r, "cursor", "MikOS-Nacht").as_deref(), Some("mikos-symbole"));
        assert_eq!(package_for(&mut r, "gtk-theme", "Breeze-Dark").as_deref(), Some("breeze-gtk"));
        assert!(r.calls.is_empty(), "bekannte Pakete ohne Nachfrage");
        assert!(valid_package("papirus-icon-theme") && valid_package("qt6-base") && valid_package("gtk+3"));
        assert!(!valid_package("-x") && !valid_package("Paket") && !valid_package("a b"));
    }

    #[test]
    fn dateiliste_der_paketquellen() {
        struct Quelle(Vec<Vec<String>>);
        impl Runner for Quelle {
            fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
                let mut call = vec![program.to_string()];
                call.extend(args.iter().cloned());
                self.0.push(call);
                Ok(Output { code: 0, text: "extra/orchis-theme\n".into() })
            }
        }
        let mut r = Quelle(Vec::new());
        assert_eq!(package_for(&mut r, "gtk-theme", "Orchis-Dark").as_deref(), Some("orchis-theme"));
        assert_eq!(r.0[0], ["pacman", "-Fqx", "^usr/share/themes/Orchis-Dark/(index\\.theme|gtk-3\\.0/gtk\\.css)$"]);
        assert_eq!(file_pattern("icons", "a.b+c").unwrap(), "^usr/share/icons/a\\.b\\+c/index\\.theme$");
        // ohne Dateiliste (pacman meldet einen Fehler): unbekannt
        let mut r = RecordingRunner { failing: vec![("pacman".into(), "keine Dateiliste".into())], ..Default::default() };
        assert_eq!(package_for(&mut r, "icons", "Unbekannt"), None);
        assert_eq!(package_for(&mut r, "widget-style", "Fusion"), None);
    }

    #[test]
    fn installieren_mit_festem_aufruf() {
        let mut r = RecordingRunner::default();
        let (ok, text) = install(&mut r, &["mikos-icons".to_string(), "breeze".to_string()]);
        assert!(ok, "{text}");
        assert_eq!(r.calls[0].join(" "), "pkexec /usr/bin/pacman -S --needed --noconfirm --noprogressbar mikos-icons breeze");
        let (ok, text) = install(&mut r, &["--config=/x".to_string()]);
        assert!(!ok && text.contains("kein gültiger Paketname"));
        assert!(!install(&mut r, &[]).0);
    }
}
