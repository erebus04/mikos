//! Ändern: erst zeigen, dann tun. [`plan`] beschreibt einen Eingriff in Worten (für die Rückfrage)
//! und legt die Argumente für `system-aendern` fest; [`apply`] führt ihn über pkexec aus. Teil von
//! [`super`].

use super::*;

/// Was ein Eingriff tun würde, in Worten – für die Rückfrage vor dem Ausführen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    /// Frage als Überschrift
    pub title: String,
    /// was im Einzelnen geschieht (eine Zeile je Paket oder Schritt)
    pub lines: Vec<String>,
    /// was man vorher wissen sollte (Snapshot, Rückweg)
    pub note: String,
    /// Beschriftung des Knopfs
    pub confirm: String,
    /// Meldung danach, wenn es geklappt hat
    pub done: String,
    /// die Argumente für `system-aendern`
    #[serde(skip)]
    pub args: Vec<String>,
}

pub(crate) const SNAPSHOT_NOTE: &str = "Vorher entsteht ein Snapshot (snap-pac); über das Bootmenü lässt sich zu ihm zurückkehren.";

/// Die Pakete, die beim Installieren eines Kernels dazukommen – dieselbe Regel wie im Werkzeug
/// (`helper/system-aendern`): Kopfdateien, wenn schon welche da sind oder ein DKMS-Modul sie braucht;
/// bei NVIDIA das Modul in derselben Art wie beim vorhandenen Kernel.
/// Für linux-lqx gibt es kein fertiges NVIDIA-Modul: Nutzt das System die fertigen Module von Arch
/// (`nvidia-open`, `nvidia-open-lts`) statt DKMS, ist das ein Fehler.
pub(super) fn kernel_packages(kernel: &str, installed: &BTreeMap<String, String>) -> Result<Vec<String>, String> {
    let mut list = vec![kernel.to_string()];
    let has = |p: &str| installed.contains_key(p);
    let headers = KERNELS.iter().any(|(_, k, _, _)| has(&format!("{k}-headers"))) || installed.keys().any(|p| p.ends_with("-dkms"));
    if headers {
        list.push(format!("{kernel}-headers"));
    }
    let modules = KERNELS.iter().any(|(_, k, _, _)| nvidia_module(k).is_some_and(has));
    if modules {
        let Some(module) = nvidia_module(kernel) else {
            return Err(format!(
                "Für {kernel} gibt es kein fertiges NVIDIA-Modul – mit diesem Kernel liefe die Grafik nicht. Das ginge nur, \
                 wenn der NVIDIA-Treiber auf DKMS umgestellt wird (nvidia-open-dkms statt nvidia-open und nvidia-open-lts)."
            ));
        };
        list.push(module.to_string());
    }
    Ok(list)
}

/// Der Plan für einen Eingriff. `kind` und `items` kommen von der Oberfläche; geprüft wird gegen
/// den gelesenen Stand (und im Werkzeug noch einmal gegen das System).
pub fn plan(state: &State, kind: &str, items: &[String]) -> Result<Plan, String> {
    if !state.can.change {
        return Err("Das Werkzeug für Änderungen fehlt (/usr/lib/mikos-cockpit/system-aendern) – mikos-cockpit neu installieren.".into());
    }
    // Aus einem Snapshot gestartet (über das Bootmenü)? Dann liegt über dem nur lesbaren Snapshot eine
    // Schicht im Arbeitsspeicher: Was jetzt am System geändert wird, ist nach dem Neustart weg – und ein
    // Update oder ein Kernel schriebe in den Startbereich (/boot), der zum eigentlichen System gehört und
    // dann nicht mehr zu ihm passte. Deshalb hier kein Eingriff, gleich welcher; das Werkzeug lehnt
    // dasselbe noch einmal ab.
    let booted = state.cleanup.snapshots.booted;
    if booted > 0 {
        return Err(format!(
            "Das System läuft gerade aus Snapshot {booted} (über das Bootmenü gestartet). Was jetzt am System geändert wird, liegt nur im Arbeitsspeicher und ist nach dem Neustart weg. Erst entscheiden: diesen Stand wiederherstellen (System › Snapshots) oder normal neu starten."
        ));
    }
    let one = || items.first().map(String::as_str).unwrap_or("");
    match kind {
        "verwaiste" => {
            if items.is_empty() {
                return Err("Keine Pakete ausgewählt.".into());
            }
            let mut lines = Vec::new();
            let mut bytes = 0;
            for name in items {
                let o = state.cleanup.orphans.iter().find(|o| &o.name == name).ok_or_else(|| format!("{name} ist kein verwaistes Paket."))?;
                bytes += o.size;
                lines.push(format!("{} {} ({})", o.name, o.version, human(o.size)));
            }
            let n = items.len();
            Ok(Plan {
                title: if n == 1 { "Verwaistes Paket entfernen?".into() } else { format!("{n} verwaiste Pakete entfernen?") },
                lines,
                note: format!(
                    "Frei werden etwa {}. {SNAPSHOT_NOTE} Geänderte Einstellungsdateien bleiben als .pacsave liegen. \
                     Hängt danach ein weiteres Paket an nichts mehr, erscheint es beim nächsten Einlesen.",
                    human(bytes)
                ),
                confirm: "Entfernen".into(),
                done: format!("Entfernt: {}.", items.join(", ")),
                args: std::iter::once("verwaiste".to_string()).chain(items.iter().cloned()).collect(),
            })
        }
        "zwischenspeicher" => {
            let c = &state.cleanup.cache;
            if !state.can.paccache {
                return Err("Dafür fehlt paccache (Paket pacman-contrib).".into());
            }
            if c.old_bytes + c.gone_bytes == 0 {
                return Err("Im Zwischenspeicher ist nichts frei zu machen.".into());
            }
            let mut lines = Vec::new();
            if c.old_files > 0 {
                lines.push(format!("ältere Fassungen (mehr als drei je Paket): {} in {} Dateien", human(c.old_bytes), c.old_files));
            }
            if c.gone_files > 0 {
                lines.push(format!("Pakete, die nicht mehr installiert sind: {} in {} Dateien", human(c.gone_bytes), c.gone_files));
            }
            Ok(Plan {
                title: "Paket-Zwischenspeicher aufräumen?".into(),
                lines,
                note: "Gelöscht werden nur heruntergeladene Paketdateien (paccache -rk3 und -ruk0); installiert bleibt alles, \
                       und pacman lädt sie bei Bedarf neu. Einen Snapshot gibt es dafür nicht – er hielte die Dateien fest \
                       und machte keinen Platz frei."
                    .into(),
                confirm: "Aufräumen".into(),
                done: "Der Zwischenspeicher ist aufgeräumt.".into(),
                args: vec!["zwischenspeicher".into()],
            })
        }
        "timer" => {
            let on = match one() {
                "an" => true,
                "aus" => false,
                _ => return Err("an oder aus?".into()),
            };
            if !state.can.paccache {
                return Err("Dafür fehlt paccache (Paket pacman-contrib).".into());
            }
            Ok(Plan {
                title: if on { "Wöchentlich aufräumen einschalten?".into() } else { "Wöchentliches Aufräumen ausschalten?".into() },
                lines: vec![if on {
                    "paccache.timer: einmal pro Woche behält er je Paket die drei neuesten Fassungen im Zwischenspeicher.".into()
                } else {
                    "paccache.timer wird ausgeschaltet; der Zwischenspeicher wächst dann wieder.".into()
                }],
                note: "Rückgängig machen geht hier mit demselben Knopf.".into(),
                confirm: if on { "Einschalten".into() } else { "Ausschalten".into() },
                done: if on { "Wöchentliches Aufräumen ist eingeschaltet.".into() } else { "Wöchentliches Aufräumen ist ausgeschaltet.".into() },
                args: vec!["aufraeumen-timer".into(), one().to_string()],
            })
        }
        "kernel-installieren" => {
            let k = one();
            let (_, package, label, _) = KERNELS.iter().find(|(kind, _, _, _)| *kind == k).ok_or("Diesen Kernel bietet die Seite nicht an.")?;
            let nvidia_only = state.installed.contains_key(*package);
            if !state.kernels.offer.iter().any(|o| o.kind == k) && !state.drivers.nvidia_fix.iter().any(|o| o == k) {
                return Err(if nvidia_only {
                    format!("{package} ist schon installiert.")
                } else {
                    "Hier wird kein Kernel angeboten (keiner unter /usr/lib/modules gefunden).".to_string()
                });
            }
            let packages: Vec<String> =
                kernel_packages(package, &state.installed)?.into_iter().filter(|p| !state.installed.contains_key(p)).collect();
            let title = if nvidia_only { format!("NVIDIA-Modul für {package} installieren?") } else { format!("{label} installieren?") };
            let lqx = k == "lqx";
            let mut lines = Vec::new();
            if lqx && !state.kernels.liquorix_source {
                lines.push("Paketquelle liquorix.net am Ende von /etc/pacman.conf eintragen".to_string());
                lines.push(format!("ihrem Schlüssel vertrauen: {} (Steven Barrett, Liquorix)", spaced(LIQUORIX_KEY)));
            }
            let from = if lqx { "aus der Paketquelle von Liquorix" } else { "aus den Paketquellen von Arch Linux" };
            lines.extend(packages.iter().map(|p| format!("{p} ({from})")));
            Ok(Plan {
                title,
                lines,
                note: format!(
                    "{}{}{SNAPSHOT_NOTE} Ist das System nicht aktuell, lädt pacman die Pakete nicht – dann erst aktualisieren \
                     (sudo pacman -Syu) und noch einmal versuchen.",
                    if lqx && !state.kernels.liquorix_source {
                        "Der Schlüssel gilt danach für Pakete aus allen Quellen, nicht nur für Liquorix; mit dem Kernel \
                         entfernt die Seite Quelle und Schlüssel wieder. Liquorix wird danach mit „pacman -Syu“ aktualisiert. "
                    } else {
                        ""
                    },
                    if nvidia_only {
                        String::new()
                    } else if state.boot.state == "ok" && !state.boot.remember_last && !state.boot.default_kernel.is_empty() {
                        format!("Limine trägt ihn ins Bootmenü ein; ohne Wahl startet weiter {}. ", state.boot.default_kernel)
                    } else {
                        "Limine trägt ihn ins Bootmenü ein; gestartet wird weiter der bisherige, bis du ihn dort wählst. ".to_string()
                    }
                ),
                confirm: "Installieren".into(),
                done: format!("Installiert: {}.", packages.join(", ")),
                args: vec!["kernel-installieren".into(), k.to_string()],
            })
        }
        "kernel-entfernen" => {
            let k = one();
            let kernel = state.kernels.installed.iter().find(|x| x.kind == k).ok_or("Diesen Kernel gibt es hier nicht.")?;
            if !kernel.removable {
                return Err(if kernel.running {
                    format!("{} läuft gerade und bleibt.", kernel.package)
                } else if state.kernels.reboot {
                    "Erst neu starten – der laufende Kernel wurde aktualisiert.".to_string()
                } else {
                    format!("{} ist der letzte Kernel und bleibt.", kernel.package)
                });
            }
            let packages: Vec<String> = [kernel.package.clone(), format!("{}-headers", kernel.package)]
                .into_iter()
                .chain(nvidia_module(&kernel.package).map(str::to_string))
                .filter(|p| state.installed.contains_key(p))
                .collect();
            let mut lines: Vec<String> = packages.iter().map(|p| format!("{p} {}", state.installed.get(p).map_or("", String::as_str))).collect();
            if k == "lqx" && state.kernels.liquorix_ours {
                lines.push("danach: Paketquelle liquorix.net und ihren Schlüssel wieder austragen".to_string());
            }
            // War er der feste Standard, startet danach der nächste im Bootmenü.
            let next = state.boot.kernels.iter().find(|p| **p != kernel.package);
            let default_note = match next {
                Some(next) if kernel.boot_default => format!("Er ist der Standard-Kernel; danach startet {next} ohne Wahl. "),
                _ => String::new(),
            };
            Ok(Plan {
                title: format!("{} entfernen?", kernel.package),
                lines,
                note: format!("Limine nimmt ihn aus dem Bootmenü. {default_note}{SNAPSHOT_NOTE}"),
                confirm: "Entfernen".into(),
                done: format!("Entfernt: {}.", packages.join(", ")),
                args: vec!["kernel-entfernen".into(), k.to_string()],
            })
        }
        "liquorix-entfernen" => {
            if !state.kernels.liquorix_source {
                return Err("Die Paketquelle von Liquorix ist nicht eingetragen.".into());
            }
            if state.installed.contains_key("linux-lqx") {
                return Err("linux-lqx ist noch installiert – erst den Kernel entfernen.".into());
            }
            if !state.kernels.liquorix_ours {
                return Err("Die Paketquelle von Liquorix wurde nicht von MikOS Cockpit eingetragen – sie bleibt, wie sie ist.".into());
            }
            Ok(Plan {
                title: "Paketquelle von Liquorix austragen?".into(),
                lines: vec![
                    "Abschnitt [liquorix] aus /etc/pacman.conf entfernen".into(),
                    format!("Schlüssel {} wieder herausnehmen (wenn die Seite ihn eingetragen hat)", spaced(LIQUORIX_KEY)),
                ],
                note: "Es ist kein Liquorix-Kernel installiert; die Quelle wird nicht mehr gebraucht.".into(),
                confirm: "Austragen".into(),
                done: "Die Paketquelle von Liquorix ist ausgetragen.".into(),
                args: vec!["liquorix-entfernen".into()],
            })
        }
        "quelle-einbinden" | "quelle-entfernen" => {
            let offer = state.sources.offers.iter().find(|o| o.id == one()).ok_or_else(|| format!("Unbekannte Paketquelle: {}", one()))?;
            let (id, name) = (&offer.id, &offer.name);
            if kind == "quelle-einbinden" {
                if offer.enabled {
                    return Err(format!("{name} ist schon eingebunden."));
                }
                if offer.official {
                    return Ok(Plan {
                        title: format!("Paketquelle {name} einbinden?"),
                        lines: vec![
                            format!("Paketliste von [{id}] laden (Server wie bei core und extra)"),
                            format!("Abschnitt [{id}] am Ende von /etc/pacman.conf eintragen"),
                        ],
                        note: format!("{} Vorher entsteht ein Snapshot.", offer.warning),
                        confirm: "Einbinden".into(),
                        done: format!(
                            "{name} ist eingebunden. Vor dem ersten Installieren daraus bitte das System aktualisieren, \
                             damit 32-Bit- und 64-Bit-Pakete zueinander passen."
                        ),
                        args: vec!["quelle-einbinden".into(), id.clone()],
                    });
                }
                return Ok(Plan {
                    title: format!("Paketquelle {name} einbinden?"),
                    lines: vec![
                        format!("dem Schlüssel von {name} vertrauen: {}", spaced(CHAOTIC_KEY)),
                        "chaotic-keyring und chaotic-mirrorlist installieren (weitere Schlüssel der Quelle, Liste ihrer Server)".into(),
                        format!("Abschnitt [{id}] am Ende von /etc/pacman.conf eintragen"),
                    ],
                    note: format!(
                        "{} Die Quelle steht am Ende: Gibt es ein Paket auch bei Arch Linux oder MikOS, gilt weiter deren Fassung. \
                         Vorher entsteht ein Snapshot.",
                        offer.warning
                    ),
                    confirm: "Einbinden".into(),
                    done: format!("{name} ist eingebunden. Pakete daraus installiert „sudo pacman -S <Name>“; sie werden mit dem System aktualisiert."),
                    args: vec!["quelle-einbinden".into(), id.clone()],
                });
            }
            if !offer.enabled {
                return Err(format!("{name} ist nicht eingebunden."));
            }
            if !offer.ours {
                return Err(format!("{name} wurde nicht von MikOS Cockpit eingetragen – die Quelle bleibt, wie sie ist."));
            }
            if offer.official {
                return Ok(Plan {
                    title: format!("Paketquelle {name} austragen?"),
                    lines: vec![format!("Abschnitt [{id}] aus /etc/pacman.conf entfernen")],
                    note: "Pakete, die aus dieser Quelle installiert sind, bleiben – sie bekommen dann aber keine Updates mehr. \
                           Das Werkzeug nennt sie am Ende."
                        .into(),
                    confirm: "Austragen".into(),
                    done: format!("{name} ist ausgetragen."),
                    args: vec!["quelle-entfernen".into(), id.clone()],
                });
            }
            Ok(Plan {
                title: format!("Paketquelle {name} austragen?"),
                lines: vec![
                    format!("Abschnitt [{id}] aus /etc/pacman.conf entfernen"),
                    "chaotic-keyring und chaotic-mirrorlist entfernen".into(),
                    format!("Schlüssel {} wieder herausnehmen (wenn die Seite ihn eingetragen hat)", spaced(CHAOTIC_KEY)),
                ],
                note: "Pakete, die aus dieser Quelle installiert sind, bleiben – sie bekommen dann aber keine Updates mehr. \
                       Das Werkzeug nennt sie am Ende."
                    .into(),
                confirm: "Austragen".into(),
                done: format!("{name} ist ausgetragen."),
                args: vec!["quelle-entfernen".into(), id.clone()],
            })
        }
        "hardware-einrichten" => {
            let hw = &state.hardware;
            if !hw.rules {
                return Err("Die Hardware-Regeln fehlen (/usr/lib/mikos-cockpit/hardware-regeln) – mikos-cockpit neu installieren.".into());
            }
            // ohne Auswahl: alles, was fehlt
            let wanted: Vec<&crate::hardware::Item> = if items.is_empty() {
                hw.items.iter().filter(|i| !i.ok).collect()
            } else {
                let mut out = Vec::new();
                for id in items {
                    let item = hw.items.iter().find(|i| i.id == *id).ok_or_else(|| format!("„{id}“ trifft auf diesen Rechner nicht zu."))?;
                    if item.ok {
                        return Err(format!("{} ist schon eingerichtet.", item.name));
                    }
                    out.push(item);
                }
                out
            };
            if wanted.is_empty() {
                return Err("Für die Hardware fehlt nichts.".into());
            }
            let mut lines = Vec::new();
            let mut hints = Vec::new();
            for item in &wanted {
                let parts = item.todo();
                lines.push(format!("{} – {}: {}", item.area, item.name, parts.join("; ")));
                if !item.hint.is_empty() {
                    hints.push(item.hint.clone());
                }
            }
            hints.dedup();
            Ok(Plan {
                title: if wanted.len() == 1 { format!("{} einrichten?", wanted[0].name) } else { format!("Hardware einrichten ({} Punkte)?", wanted.len()) },
                lines,
                note: format!(
                    "Die Pakete kommen aus den Paketquellen von Arch Linux. {}{SNAPSHOT_NOTE} Ist das System nicht aktuell, lädt pacman die \
                     Pakete nicht – dann erst aktualisieren (sudo pacman -Syu) und noch einmal versuchen.",
                    hints.iter().map(|h| format!("{h} ")).collect::<String>()
                ),
                confirm: "Einrichten".into(),
                done: format!("Eingerichtet: {}.", wanted.iter().map(|i| i.name.as_str()).collect::<Vec<_>>().join(", ")),
                args: std::iter::once("hardware-einrichten".to_string()).chain(wanted.iter().map(|i| i.id.clone())).collect(),
            })
        }
        "standard-kernel" => {
            let k = one();
            let kernel = state.kernels.installed.iter().find(|x| x.kind == k && !k.is_empty()).ok_or("Diesen Kernel gibt es hier nicht.")?;
            let boot = &state.boot;
            if boot.state != "ok" {
                return Err("Das Bootmenü (Limine) ließ sich nicht lesen.".into());
            }
            if !boot.settable {
                return Err(boot.note.clone());
            }
            if !kernel.in_boot_menu {
                return Err(format!("{} steht nicht im Bootmenü – erst „Ins Bootmenü“ eintragen.", kernel.package));
            }
            if kernel.boot_default {
                return Err(format!("{} ist schon der Standard-Kernel.", kernel.package));
            }
            let order: Vec<&str> =
                std::iter::once(kernel.package.as_str()).chain(boot.kernels.iter().map(String::as_str).filter(|p| *p != kernel.package)).collect();
            let wait = if boot.timeout.is_empty() { String::new() } else { format!(" nach {} Sekunden", boot.timeout) };
            let mut lines = vec![format!("Limine startet ohne Wahl{wait}: {}", kernel.package)];
            lines.push(if boot.remember_last {
                "bisher: der zuletzt gewählte Eintrag – das Bootmenü merkt sich die Wahl danach nicht mehr".to_string()
            } else {
                format!("bisher: {}", if boot.default_kernel.is_empty() { "unklar" } else { &boot.default_kernel })
            });
            lines.push(format!("Reihenfolge im Bootmenü danach: {}", order.join(", ")));
            lines.push(format!("dafür: BOOT_ORDER in /etc/default/limine nennt {} zuerst; limine-mkinitcpio trägt ihn neu ein", kernel.package));
            Ok(Plan {
                title: format!("{} als Standard-Kernel?", kernel.package),
                lines,
                note: "Die anderen Kernel bleiben im Bootmenü zur Wahl – die Wahl gilt dann nur für diesen Start. Das Eintragen \
                       dauert etwa zehn Sekunden. Vorher entsteht ein Snapshot (für /etc/default/limine); die limine.conf liegt auf \
                       der EFI-Partition, die kein Snapshot erfasst – eine Kopie kommt nach /var/lib/mikos-cockpit. Stimmt das \
                       Ergebnis nicht, stellt das Werkzeug den vorherigen Stand wieder her."
                    .into(),
                confirm: "Festlegen".into(),
                done: format!("{} startet jetzt ohne Wahl.", kernel.package),
                args: vec!["standard-kernel".into(), k.to_string()],
            })
        }
        "bootmenue-eintragen" => {
            let k = one();
            let kernel = state.kernels.installed.iter().find(|x| x.kind == k && !k.is_empty()).ok_or("Diesen Kernel gibt es hier nicht.")?;
            let boot = &state.boot;
            if boot.state != "ok" {
                return Err("Das Bootmenü (Limine) ließ sich nicht lesen.".into());
            }
            if kernel.in_boot_menu {
                return Err(format!("{} steht schon im Bootmenü.", kernel.package));
            }
            Ok(Plan {
                title: format!("{} ins Bootmenü eintragen?", kernel.package),
                lines: vec![format!("limine-mkinitcpio {}: Initramfs bauen und den Eintrag unter „{}“ schreiben", kernel.package, boot.os)],
                note: "Das erledigen sonst die Limine-Werkzeuge beim Installieren eines Kernels. Kein Snapshot: Es ändert sich nur \
                       das Bootmenü auf der EFI-Partition; die Limine-Werkzeuge legen selbst eine Kopie an (limine.conf.old)."
                    .into(),
                confirm: "Eintragen".into(),
                done: format!("{} steht im Bootmenü.", kernel.package),
                args: vec!["bootmenue-eintragen".into(), k.to_string()],
            })
        }
        "aktualisieren" => {
            if items.is_empty() {
                return Err("Erst nach Updates suchen – es steht kein Update aus.".into());
            }
            // Was ansteht, nach Art: Systempakete (nur der Name), Flatpak-Apps für alle Benutzer
            // (`flatpak:KENNUNG`) und eigene (`flatpak-eigen:KENNUNG`) – siehe `Pending::item`.
            let (mut packages, mut flatpaks, mut own): (Vec<&str>, Vec<&str>, Vec<&str>) = (Vec::new(), Vec::new(), Vec::new());
            for item in items {
                match item.split_once(':') {
                    Some(("flatpak", id)) if valid_flatpak_id(id) => flatpaks.push(id),
                    Some(("flatpak-eigen", id)) if valid_flatpak_id(id) => own.push(id),
                    Some(_) => return Err(format!("Unerwarteter Eintrag: {item}")),
                    None if valid_package(item) => packages.push(item),
                    None => return Err(format!("Unerwarteter Paketname: {item}")),
                }
            }
            let some = |list: &[&str]| {
                let shown: Vec<&str> = list.iter().take(6).copied().collect();
                let rest = if list.len() > shown.len() { format!(" und {} weitere", list.len() - shown.len()) } else { String::new() };
                format!("{}{rest}", shown.join(", "))
            };
            let own_line = (!own.is_empty()).then(|| {
                format!(
                    "{} (flatpak update --user, ohne Verwalterrechte): {}",
                    if own.len() == 1 { "1 eigene Flatpak-App".to_string() } else { format!("{} eigene Flatpak-Apps", own.len()) },
                    some(&own)
                )
            });
            // Nur eigene Flatpak-Apps: Die liegen im Benutzerordner – kein Werkzeug, kein Passwort, kein Snapshot.
            if packages.is_empty() && flatpaks.is_empty() {
                return Ok(Plan {
                    title: "Eigene Flatpak-Apps aktualisieren?".into(),
                    lines: own_line.into_iter().collect(),
                    note: "Dafür braucht es kein Passwort und keinen Snapshot: Diese Apps sind nur für dich installiert und liegen in deinem \
                           Benutzerordner, den ein Snapshot des Systems nicht erfasst. Am System selbst ändert sich nichts."
                        .into(),
                    confirm: "Aktualisieren".into(),
                    done: "Die eigenen Flatpak-Apps sind aktualisiert.".into(),
                    args: Vec::new(),
                });
            }
            let mut lines = Vec::new();
            if !packages.is_empty() {
                lines.push(format!(
                    "{} aus den Paketquellen (pacman -Syu): {}",
                    if packages.len() == 1 { "1 Paket".to_string() } else { format!("{} Pakete", packages.len()) },
                    some(&packages)
                ));
            }
            if !flatpaks.is_empty() {
                lines.push(format!(
                    "{} für alle Benutzer (flatpak update): {}",
                    if flatpaks.len() == 1 { "1 Flatpak-App".to_string() } else { format!("{} Flatpak-Apps", flatpaks.len()) },
                    some(&flatpaks)
                ));
            } else if state.can.flatpak && own.is_empty() {
                lines.push("danach die Flatpak-Apps (flatpak update)".into());
            }
            lines.extend(own_line);
            if packages.is_empty() {
                // das Werkzeug aktualisiert immer das ganze System – auch wenn die Suche dafür nichts fand
                lines.push("Dabei läuft auch „pacman -Syu“ mit; für die Systempakete hat die Suche kein Update gefunden.".into());
            }
            // Ein neuer Kernel (oder ein neues Modul dazu) wird erst nach einem Neustart benutzt.
            let kernel = packages.iter().any(|name| {
                KERNELS.iter().any(|(_, k, _, _)| name == k || name.starts_with(&format!("{k}-")))
                    || state.kernels.installed.iter().any(|k| *name == k.package)
            });
            Ok(Plan {
                title: "System aktualisieren?".into(),
                lines,
                note: format!(
                    "{SNAPSHOT_NOTE} {}Das kann einige Minuten dauern; die App zeigt laufend, was geschieht. Was in der Zwischenzeit \
                     dazugekommen ist, wird mit aktualisiert. Stellt pacman eine Frage, die sich nicht von selbst beantworten lässt \
                     (etwa bei einem Paketkonflikt), bricht es ab, ohne etwas zu ändern – dann im Terminal „sudo pacman -Syu“.",
                    if kernel { "Ein neuer Kernel ist dabei: danach neu starten. " } else { "" }
                ),
                confirm: "Aktualisieren".into(),
                done: if kernel {
                    "Das System ist aktualisiert. Bitte neu starten – ein neuer Kernel ist dabei.".into()
                } else {
                    "Das System ist aktualisiert.".into()
                },
                args: vec!["aktualisieren".into()],
            })
        }
        // --- Energie und Akku (seit 0.27) ---
        "energie" => {
            let p = &state.power;
            if !p.battery {
                return Err("Dieser Rechner hat keinen Akku – die Energieverwaltung bleibt, wie sie ist.".into());
            }
            match one() {
                "tlp" => {
                    if p.manager == "tlp" && !p.switcher_missing {
                        return Err("TLP ist schon eingerichtet.".into());
                    }
                    let mut lines = Vec::new();
                    if state.installed.contains_key("power-profiles-daemon") {
                        lines.push("power-profiles-daemon ausschalten und entfernen (beide zugleich vertragen sich nicht)".into());
                    }
                    lines.push("tlp und tlp-pd installieren".into());
                    lines.push("tlp.service und tlp-pd.service einschalten".into());
                    Ok(Plan {
                        title: "Energieverwaltung auf TLP umstellen?".into(),
                        lines,
                        note: format!(
                            "{SNAPSHOT_NOTE} TLP spart auch im Leerlauf und wechselt je nach Netz- oder Akkubetrieb selbst das Profil; \
                             die Auswahl im Akku-Icon von Plasma bleibt (über tlp-pd). TLP schaltet USB-Geräte und Geräte im Rechner \
                             sparsamer – zeigt sich danach etwas Ungewohntes (Dock, Ruhezustand), führt „Zurück zum Standard“ hierher zurück."
                        ),
                        confirm: "Umstellen".into(),
                        done: "TLP verwaltet jetzt die Energie. Die Energieprofile stehen weiter im Akku-Icon.".into(),
                        args: vec!["energie".into(), "tlp".into()],
                    })
                }
                "standard" => {
                    if p.manager != "tlp" {
                        return Err("TLP ist nicht installiert – es gilt schon der Standard.".into());
                    }
                    let mut lines = Vec::new();
                    if p.limit {
                        lines.push("Ladegrenze aufheben".into());
                    }
                    lines.push("tlp.service und tlp-pd.service ausschalten, tlp und tlp-pd entfernen".into());
                    lines.push("power-profiles-daemon installieren und einschalten".into());
                    Ok(Plan {
                        title: "Zurück zu den Energieprofilen von Plasma?".into(),
                        lines,
                        note: SNAPSHOT_NOTE.into(),
                        confirm: "Zurückstellen".into(),
                        done: "Die Energieprofile von Plasma (power-profiles-daemon) verwalten wieder die Energie.".into(),
                        args: vec!["energie".into(), "standard".into()],
                    })
                }
                other => Err(format!("Unbekannte Energieverwaltung: {other}")),
            }
        }
        "ladegrenze" => {
            let p = &state.power;
            let Some(bat) = p.batteries.first().filter(|b| b.limit) else {
                return Err(if p.limit_note.is_empty() { "Dieser Rechner hat keinen Akku.".to_string() } else { p.limit_note.clone() });
            };
            if p.manager != "tlp" {
                return Err("Die Ladegrenze setzt TLP – erst die Energieverwaltung auf TLP umstellen.".into());
            }
            let stop: u32 = one().parse().map_err(|_| format!("Unerwartete Ladegrenze: {}", one()))?;
            if !crate::power::LIMITS.contains(&stop) {
                return Err(format!("Unerwartete Ladegrenze: {stop}"));
            }
            if stop == 100 {
                return Ok(Plan {
                    title: "Ladegrenze aufheben?".into(),
                    lines: vec![format!("{} entfernen", crate::power::TLP_CONF), "den Akku wieder bis 100 % laden".into()],
                    note: "Vorher entsteht ein Snapshot.".into(),
                    confirm: "Aufheben".into(),
                    done: "Der Akku lädt wieder voll.".into(),
                    args: vec!["ladegrenze".into(), "aus".into()],
                });
            }
            let start = crate::power::start_for(stop, bat.limit_start);
            let mut lines = vec![format!("Laden endet bei {stop} %")];
            if start > 0 {
                lines.push(format!("geladen wird erst wieder unter {start} %"));
            }
            lines.push(format!("eingetragen in {} – TLP setzt die Grenze bei jedem Start neu", crate::power::TLP_CONF));
            Ok(Plan {
                title: format!("Akku nur bis {stop} % laden?"),
                lines,
                note: "Das schont den Akku, wenn das Notebook meist am Netz hängt. Nicht jedes Gerät nimmt jeden Wert an – \
                       das Werkzeug zeigt am Ende, was nun gilt. Für unterwegs: „Einmal voll laden“. Vorher entsteht ein Snapshot."
                    .into(),
                confirm: "Einstellen".into(),
                done: format!("Die Ladegrenze steht auf {stop} %."),
                args: vec!["ladegrenze".into(), start.to_string(), stop.to_string()],
            })
        }
        "vollladen" => {
            let p = &state.power;
            if !p.limit || p.manager != "tlp" {
                return Err("Einmal voll laden gibt es nur mit TLP und einer Ladegrenze.".into());
            }
            Ok(Plan {
                title: "Den Akku einmal voll laden?".into(),
                lines: vec!["Die Ladegrenze wird ausgesetzt, bis das Notebook neu startet oder vom Netz geht (tlp fullcharge)".into()],
                note: "Das Netzteil muss angeschlossen sein. Auf der Platte ändert sich nichts.".into(),
                confirm: "Voll laden".into(),
                done: "Der Akku lädt jetzt bis 100 %.".into(),
                args: vec!["vollladen".into()],
            })
        }
        "snapshot-anlegen" | "snapshots-loeschen" | "snapshots-aufraeumen" => {
            let snaps = &state.cleanup.snapshots;
            if snaps.state != "ok" {
                return Err("Die Snapshots lassen sich hier nicht lesen – ohne Liste ändere ich nichts.".into());
            }
            match kind {
                "snapshot-anlegen" => {
                    let description = snapshot_description(one())?;
                    Ok(Plan {
                        title: "Snapshot anlegen?".into(),
                        lines: vec![format!("Beschreibung: {description}"), "hält den jetzigen Stand des Systems fest (ohne /home)".into()],
                        note: "Ein Snapshot von Hand bleibt, bis du ihn löschst – das Aufräumen von snapper lässt ihn stehen. \
                               Er erscheint auch im Bootmenü unter „Snapshots“, solange dort Platz ist."
                            .into(),
                        confirm: "Anlegen".into(),
                        done: "Der Snapshot ist angelegt.".into(),
                        args: vec!["snapshot-anlegen".into(), description],
                    })
                }
                "snapshots-loeschen" => {
                    if items.is_empty() {
                        return Err("Nichts ausgewählt.".into());
                    }
                    let mut numbers = BTreeSet::new();
                    for item in items {
                        let n: u64 = item.parse().map_err(|_| format!("Keine Snapshot-Nummer: {item}"))?;
                        let snap = snaps.items.iter().find(|s| s.number == n).ok_or_else(|| format!("Snapshot {n} gibt es nicht (mehr) – Liste neu laden."))?;
                        numbers.insert(n);
                        // „vorher“ und „nachher“ eines Paketvorgangs gehören zusammen
                        let partner = match snap.kind.as_str() {
                            "post" => snaps.items.iter().find(|s| s.kind == "pre" && s.number == snap.pre_number),
                            "pre" => snaps.items.iter().find(|s| s.kind == "post" && s.pre_number == n),
                            _ => None,
                        };
                        numbers.extend(partner.map(|s| s.number));
                    }
                    if numbers.len() > 100 {
                        return Err("Höchstens 100 Snapshots auf einmal.".into());
                    }
                    let lines: Vec<String> = snaps
                        .items
                        .iter()
                        .filter(|s| numbers.contains(&s.number))
                        .map(|s| {
                            let what = if s.description.is_empty() { s.origin.clone() } else { s.description.clone() };
                            let pair = if items.contains(&s.number.to_string()) { "" } else { " (gehört zum gewählten Paketvorgang)" };
                            format!("{} · {} · {}{}", s.number, s.date, what, pair)
                        })
                        .collect();
                    let all = numbers.len() == snaps.items.len();
                    Ok(Plan {
                        title: if numbers.len() == 1 { "Diesen Snapshot löschen?".into() } else { format!("{} Snapshots löschen?", numbers.len()) },
                        lines,
                        note: format!(
                            "Gelöschte Snapshots lassen sich nicht zurückholen; zu diesen Ständen kann der Rechner dann nicht mehr zurückgehen. \
                             Das laufende System ändert sich nicht. Die Einträge im Bootmenü verschwinden mit.{}",
                            if all { " Achtung: Danach gibt es keinen Snapshot mehr." } else { "" }
                        ),
                        confirm: "Löschen".into(),
                        done: if numbers.len() == 1 { "Der Snapshot ist gelöscht.".into() } else { format!("{} Snapshots sind gelöscht.", numbers.len()) },
                        args: std::iter::once("snapshots-loeschen".to_string()).chain(numbers.iter().map(u64::to_string)).collect(),
                    })
                }
                _ => {
                    let by_rule = snaps.items.iter().filter(|s| !s.cleanup.is_empty()).count();
                    if by_rule == 0 {
                        return Err("Es gibt keine Snapshots, die das Aufräumen erfassen würde.".into());
                    }
                    Ok(Plan {
                        title: "Snapshots jetzt aufräumen?".into(),
                        lines: vec![
                            format!("{by_rule} von {} Snapshots unterliegen einer Aufräum-Regel", snaps.items.len()),
                            "gelöscht werden davon die ältesten, soweit sie über den Grenzen von snapper liegen (snapper cleanup)".into(),
                        ],
                        note: "Das ist derselbe Lauf, den MikOS jede Stunde einplant (snapper-cleanup.timer; Grenzen in /etc/snapper/configs/root). \
                               Snapshots von Hand bleiben stehen. Liegt nichts über den Grenzen, wird nichts gelöscht."
                            .into(),
                        confirm: "Aufräumen".into(),
                        done: "Die Snapshots sind aufgeräumt.".into(),
                        args: vec!["snapshots-aufraeumen".into()],
                    })
                }
            }
        }
        "bootmenue-wartezeit" => {
            let seconds: u32 = one().parse().ok().filter(|n| BOOT_TIMEOUTS.contains(n)).ok_or("Diese Wartezeit bietet die Seite nicht an.")?;
            let boot = &state.boot;
            if boot.state != "ok" {
                return Err("Das Bootmenü (limine.conf) ließ sich nicht lesen – ohne den jetzigen Stand ändere ich nichts.".into());
            }
            if !boot.adjustable {
                return Err("Die Prüfsumme der limine.conf ist im Startprogramm eingetragen (ENABLE_ENROLL_LIMINE_CONFIG=yes) – das Bootmenü ändert die Seite dann nicht.".into());
            }
            if boot.timeout == seconds.to_string() {
                return Err(format!("Die Wartezeit steht schon auf {seconds} Sekunden."));
            }
            Ok(Plan {
                title: format!("Wartezeit im Bootmenü auf {} setzen?", if seconds == 1 { "1 Sekunde".to_string() } else { format!("{seconds} Sekunden") }),
                lines: vec![
                    format!("jetzt: {}", if boot.timeout.is_empty() { "nicht gesetzt (Vorgabe von Limine)".to_string() } else { format!("{} Sekunden", boot.timeout) }),
                    format!("{}: timeout: {seconds}", boot.conf),
                ],
                note: "So lange zeigt Limine bei jedem Start das Bootmenü, bevor der Standard-Eintrag startet; eine Taste hält es an. \
                       Eine Kopie der limine.conf bleibt unter /var/lib/mikos-cockpit. Einen Snapshot gibt es dafür nicht – die Datei liegt auf der \
                       EFI-Partition, die kein Snapshot erfasst."
                    .into(),
                confirm: "Setzen".into(),
                done: format!("Die Wartezeit im Bootmenü steht auf {seconds} Sekunden."),
                args: vec!["bootmenue-wartezeit".into(), seconds.to_string()],
            })
        }
        "bootmenue-snapshots" => {
            let count: u32 = one().parse().ok().filter(|n| SNAPSHOT_ENTRIES.contains(n)).ok_or("Diese Zahl bietet die Seite nicht an.")?;
            let boot = &state.boot;
            if boot.snapshot_entries == 0 {
                return Err("limine-snapper-sync oder seine Einstellung MAX_SNAPSHOT_ENTRIES fehlt – ohne den jetzigen Stand ändere ich nichts.".into());
            }
            if boot.snapshot_entries == count {
                return Err(format!("Im Bootmenü stehen schon höchstens {count} Snapshots."));
            }
            Ok(Plan {
                title: format!("Höchstens {count} Snapshots im Bootmenü?"),
                lines: vec![format!("jetzt: höchstens {}", boot.snapshot_entries), format!("/etc/limine-snapper-sync.conf: MAX_SNAPSHOT_ENTRIES={count}"), "danach gleicht limine-snapper-sync das Bootmenü ab".into()],
                note: format!(
                    "Das ändert nur, wie viele der jüngsten Snapshots sich beim Start wählen lassen – nicht, wie viele es gibt (das regelt snapper). {}\
                     Die bisherige Datei bleibt als Kopie unter /var/lib/mikos-cockpit; ein Snapshot entsteht dafür nicht.",
                    if count > boot.snapshot_entries { "Mehr Einträge brauchen mehr Platz auf der EFI-Partition, wenn Snapshots einen älteren Kernel haben. " } else { "" }
                ),
                confirm: "Setzen".into(),
                done: format!("Im Bootmenü stehen jetzt höchstens {count} Snapshots."),
                args: vec!["bootmenue-snapshots".into(), count.to_string()],
            })
        }
        "firmware-neustart" => {
            if !state.boot.firmware_setup {
                return Err("Die Firmware dieses Rechners bietet den Neustart in ihre Einstellungen nicht an (oder der Rechner ist nicht über UEFI gestartet).".into());
            }
            Ok(Plan {
                title: "Jetzt neu starten und die Firmware-Einstellungen (UEFI) öffnen?".into(),
                lines: vec!["Der Rechner startet sofort neu.".into(), "Statt des Bootmenüs öffnen sich einmalig die Einstellungen der Firmware (BIOS/UEFI).".into()],
                note: "Offene Dokumente vorher speichern – Programme werden beim Neustart beendet. Das System fragt nach dem Passwort eines Verwalters. \
                       Beim Verlassen der Firmware-Einstellungen startet MikOS wie gewohnt."
                    .into(),
                confirm: "Neu starten".into(),
                done: "Der Neustart ist angefordert.".into(),
                // kein Werkzeug: Das erledigt systemd selbst (siehe `firmware_restart`)
                args: Vec::new(),
            })
        }
        "pruefung-timer" | "pruefung-starten" => {
            if !state.can.scrub {
                return Err("Den Prüflauf gibt es hier nicht: Das System liegt nicht auf Btrfs, oder btrfs-progs fehlt.".into());
            }
            if kind == "pruefung-starten" {
                return Ok(Plan {
                    title: "Dateisystem jetzt prüfen?".into(),
                    lines: vec!["Btrfs liest alle Daten des Systems und vergleicht sie mit ihren Prüfsummen (scrub).".into()],
                    note: "Der Lauf arbeitet im Hintergrund mit niedriger Priorität und dauert je nach Platte und Belegung Minuten bis Stunden; der Rechner \
                           bleibt benutzbar. Geändert wird nichts – findet er beschädigte Daten, stehen sie danach unter System › Zustand. Am Notebook \
                           besser am Netzteil."
                        .into(),
                    confirm: "Prüfen".into(),
                    done: "Der Prüflauf ist gestartet – das Ergebnis steht nach seinem Ende unter System › Zustand.".into(),
                    args: vec!["pruefung-starten".into()],
                });
            }
            let on = match one() {
                "an" => true,
                "aus" => false,
                _ => return Err("an oder aus?".into()),
            };
            Ok(Plan {
                title: if on { "Dateisystem monatlich prüfen?".into() } else { "Monatliche Prüfung ausschalten?".into() },
                lines: vec![if on {
                    "btrfs-scrub@-.timer: einmal im Monat liest Btrfs alle Daten und vergleicht sie mit ihren Prüfsummen.".into()
                } else {
                    "btrfs-scrub@-.timer wird ausgeschaltet; beschädigte Daten fallen dann erst auf, wenn sie gelesen werden.".into()
                }],
                note: if on {
                    "Der Lauf arbeitet im Hintergrund mit niedriger Priorität. War der Rechner zur geplanten Zeit aus, holt er ihn nach dem nächsten Start nach. \
                     Rückgängig machen geht mit demselben Schalter."
                        .into()
                } else {
                    "Rückgängig machen geht mit demselben Schalter.".into()
                },
                confirm: if on { "Einschalten".into() } else { "Ausschalten".into() },
                done: if on { "Das Dateisystem wird jetzt monatlich geprüft.".into() } else { "Die monatliche Prüfung ist ausgeschaltet.".into() },
                args: vec!["pruefung-timer".into(), one().to_string()],
            })
        }
        "ruhezustand" => {
            let h = &state.hibernate;
            match (one(), h.state.as_str()) {
                ("an", "aus") => Ok(Plan {
                    title: "Ruhezustand einrichten?".into(),
                    lines: vec![
                        format!("Auslagerungsdatei {} anlegen: {} GiB, so groß wie der Arbeitsspeicher", crate::hibernate::SWAP_FILE, h.ram_gib),
                        "in einem eigenen Subvolume @swap – die Snapshots des Systems bleiben davon unberührt".into(),
                        "zwei Zeilen in /etc/fstab, damit sie bei jedem Start bereitsteht".into(),
                    ],
                    note: format!(
                        "Danach steht im Menü zum Ausschalten „Ruhezustand“: Der Rechner schreibt die laufende Sitzung auf die Platte und schaltet ganz aus; \
                         beim Einschalten ist alles wieder da. Am Start ändert sich nichts – wo das Abbild liegt, merkt sich systemd in der Firmware. \
                         Bitte einmal ausprobieren, solange nichts Ungesichertes offen ist: Wacht der Rechner nicht auf, startet er gewöhnlich, und nur \
                         die offene Sitzung ist verloren. Gebraucht werden {} GiB und {} GiB Luft. {SNAPSHOT_NOTE}",
                        h.ram_gib,
                        crate::hibernate::RESERVE_GIB
                    ),
                    confirm: "Einrichten".into(),
                    done: "Der Ruhezustand ist eingerichtet – im Menü zum Ausschalten steht jetzt „Ruhezustand“.".into(),
                    args: vec!["ruhezustand".into(), "an".into()],
                }),
                ("aus", "an") => Ok(Plan {
                    title: "Ruhezustand wieder entfernen?".into(),
                    lines: vec![
                        format!("Auslagerungsdatei {} löschen{}", crate::hibernate::SWAP_FILE, if h.swap_bytes > 0 { format!(" ({} werden frei)", human(h.swap_bytes)) } else { String::new() }),
                        "Subvolume @swap und die Zeilen in /etc/fstab entfernen".into(),
                    ],
                    note: "Danach lagert MikOS wieder nur in den Arbeitsspeicher aus, und „Ruhezustand“ verschwindet aus dem Menü. Standby bleibt, wie es ist. \
                           Eine Kopie der bisherigen /etc/fstab bleibt unter /var/lib/mikos-cockpit."
                        .into(),
                    confirm: "Entfernen".into(),
                    done: "Der Ruhezustand ist entfernt.".into(),
                    args: vec!["ruhezustand".into(), "aus".into()],
                }),
                ("an", "an") => Err("Der Ruhezustand ist schon eingerichtet.".into()),
                ("aus", "aus") => Err("Der Ruhezustand ist nicht eingerichtet.".into()),
                ("an" | "aus", "fremd" | "nein") => Err(h.note.clone()),
                ("an" | "aus", _) => Err("Der Stand des Ruhezustands ließ sich nicht lesen.".into()),
                _ => Err("an oder aus?".into()),
            }
        }
        "vorlage-verwerfen" | "vorlage-uebernehmen" => {
            let path = one();
            let left = state.followup.leftovers.iter().find(|l| l.path == path).ok_or("Diese Datei steht nicht in der Liste der abgelegten Einstellungsdateien.")?;
            if kind == "vorlage-verwerfen" {
                return Ok(Plan {
                    title: if left.kind == "pacsave" { "Aufgehobene Datei entfernen?".into() } else { "Neue Vorlage verwerfen?".into() },
                    lines: vec![
                        format!("{} wird entfernt", left.path),
                        if left.kind == "pacsave" { "Sie stammt von einem entfernten Paket.".to_string() } else { format!("{} bleibt, wie sie ist", left.base) },
                    ],
                    note: "Eine Kopie der Datei bleibt unter /var/lib/mikos-cockpit/abgelegt (ein halbes Jahr). Einen Snapshot gibt es dafür nicht – es ändert sich kein Paket.".into(),
                    confirm: if left.kind == "pacsave" { "Entfernen".into() } else { "Verwerfen".into() },
                    done: format!("Entfernt: {}.", left.path),
                    args: vec!["vorlage-verwerfen".into(), left.path.clone()],
                });
            }
            if left.kind != "pacnew" {
                return Err("Übernehmen lässt sich nur eine neue Vorlage (.pacnew).".into());
            }
            if left.protected {
                return Err(format!(
                    "{} enthält Einstellungen dieses Systems (Benutzer, Start, Paketquellen …). Die Vorlage zu übernehmen würde sie überschreiben – vergleichen und nur von Hand zusammenführen.",
                    left.base
                ));
            }
            if !left.adoptable {
                return Err(format!("{} gibt es nicht mehr – es gibt nichts zu ersetzen.", left.base));
            }
            Ok(Plan {
                title: "Neue Vorlage übernehmen?".into(),
                lines: vec![format!("{} wird durch die Vorlage des Pakets ersetzt", left.base), "deine Anpassungen an dieser Datei gehen dabei verloren".into()],
                note: "Vorher am besten den Unterschied ansehen. Eine Kopie deiner bisherigen Datei bleibt unter /var/lib/mikos-cockpit/abgelegt (ein halbes Jahr). \
                       Einen Snapshot gibt es dafür nicht – es ändert sich kein Paket."
                    .into(),
                confirm: "Übernehmen".into(),
                done: format!("{} ist jetzt die Vorlage des Pakets.", left.base),
                args: vec!["vorlage-uebernehmen".into(), left.path.clone()],
            })
        }
        "dienste-neustarten" => {
            if items.is_empty() {
                return Err("Keine Dienste ausgewählt.".into());
            }
            let mut lines = Vec::new();
            for unit in items {
                let service = state.followup.services.iter().find(|s| &s.unit == unit).ok_or_else(|| format!("{unit} steht nicht in der Liste der Dienste in alter Fassung."))?;
                lines.push(format!("{} (Paket {})", service.unit, service.package));
            }
            let n = items.len();
            Ok(Plan {
                title: if n == 1 { "Dienst neu starten?".into() } else { format!("{n} Dienste neu starten?") },
                lines,
                note: "Die Dienste laufen noch in der Fassung von vor dem Update; nach dem Neustart des Dienstes läuft die neue. Was der Dienst gerade tut, \
                       bricht dabei ab (ein laufender Druckauftrag etwa). Ein Neustart des Rechners erledigt dasselbe."
                    .into(),
                confirm: "Neu starten".into(),
                done: if n == 1 { format!("Neu gestartet: {}.", items[0]) } else { format!("{n} Dienste sind neu gestartet.") },
                args: std::iter::once("dienste-neustarten".to_string()).chain(items.iter().cloned()).collect(),
            })
        }
        _ => Err(format!("Unbekannter Eingriff: {kind}")),
    }
}

/// Prüft die Beschreibung für einen Snapshot von Hand: eine Zeile, 1 bis 80 Zeichen, nur
/// Buchstaben, Ziffern, Leerzeichen und übliche Satzzeichen (dieselbe Regel wie im Werkzeug).
pub fn snapshot_description(text: &str) -> Result<String, String> {
    let d = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if d.is_empty() {
        return Err("Bitte eine kurze Beschreibung eingeben – daran erkennst du den Snapshot später wieder.".into());
    }
    if d.chars().count() > 80 {
        return Err("Die Beschreibung ist zu lang (höchstens 80 Zeichen).".into());
    }
    if let Some(bad) = d.chars().find(|c| !(c.is_alphanumeric() || " .,:;()_+-/#!?".contains(*c))) {
        return Err(format!("Das Zeichen „{bad}“ geht in der Beschreibung nicht (erlaubt: Buchstaben, Ziffern und . , : ; ( ) _ + - / # ! ?)."));
    }
    if d.starts_with('-') {
        return Err("Die Beschreibung darf nicht mit „-“ beginnen.".into());
    }
    Ok(d)
}

/// Fingerabdruck in Vierergruppen, wie gpg ihn zeigt.
pub(super) fn spaced(fingerprint: &str) -> String {
    fingerprint.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join(" ")
}

/// „==> finished: 3 packages removed (disk space saved: 120.50 MiB)“ (paccache) auf Deutsch.
pub(super) fn paccache_done(line: &str) -> Option<String> {
    let rest = line.strip_prefix("==> finished: ")?;
    let (count, rest) = rest.split_once(" packages removed")?;
    let saved = rest.split_once("disk space saved: ").and_then(|(_, r)| r.strip_suffix(')')).unwrap_or("");
    let saved = if saved.is_empty() { String::new() } else { format!(", {} frei geworden", saved.replace('.', ",")) };
    Some(format!("{count} Paketdateien gelöscht{saved}."))
}

/// Führt einen Plan aus: `pkexec system-aendern …`. Ergebnis: die Meldung für die Oberfläche.
pub fn apply(runner: &mut dyn Runner, tools: &Tools, plan: &Plan) -> Result<String, String> {
    apply_lines(runner, tools, plan, &mut |_| {})
}

/// Wie ein Eingriff ausgegangen ist, der aus mehreren Teilen besteht. Beim Aktualisieren sind das die
/// Systempakete, die Flatpak-Apps des Systems und die eigenen Flatpak-Apps: Scheitert einer davon, ist
/// das Update nicht „geklappt“ – aber auch nicht ganz gescheitert.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// alles gelungen
    Done(String),
    /// ein Teil ist gelungen, ein anderer nicht; der Satz nennt, welcher
    Partial(String),
    /// nichts geändert oder abgebrochen
    Failed(String),
}

/// Wie [`apply`]; jede Zeile, die das Werkzeug schreibt, geht schon während des Laufs an `on_line`.
/// „Teilweise“ gilt hier als gelungen (der Satz dazu steht im Text) – wer es unterscheiden muss, nimmt
/// [`apply_outcome`].
pub fn apply_lines(runner: &mut dyn Runner, tools: &Tools, plan: &Plan, on_line: &mut dyn FnMut(&str)) -> Result<String, String> {
    match apply_outcome(runner, tools, plan, on_line) {
        Outcome::Done(text) | Outcome::Partial(text) => Ok(text),
        Outcome::Failed(text) => Err(text),
    }
}

/// Führt einen Eingriff aus und sagt, ob er ganz, teilweise oder nicht gelungen ist. „Teilweise“ meldet
/// das Werkzeug selbst mit einer Zeile, die mit `Teilweise:` beginnt (es endet dann trotzdem mit 0, weil
/// der erste Teil getan ist und sich nicht zurücknehmen lässt).
pub fn apply_outcome(runner: &mut dyn Runner, tools: &Tools, plan: &Plan, on_line: &mut dyn FnMut(&str)) -> Outcome {
    let Some(tool) = tools.change.as_ref() else {
        return Outcome::Failed("Das Werkzeug für Änderungen fehlt – mikos-cockpit neu installieren.".into());
    };
    let mut args = vec![tool.to_string_lossy().into_owned()];
    args.extend(plan.args.iter().cloned());
    match runner.run_lines("pkexec", &args, on_line) {
        Err(e) => Outcome::Failed(format!("pkexec ließ sich nicht starten: {e}")),
        Ok(out) if out.code == 0 => {
            let mut text = plan.done.clone();
            let mut partial = false;
            for line in out.text.lines().map(str::trim) {
                if let Some(numbers) = line.strip_prefix("Neue Snapshots:") {
                    text.push_str(&format!(" Snapshots dazu: {}.", numbers.trim().replace(' ', ", ")));
                } else if let Some(n) = line.strip_prefix("Snapshot ").and_then(|r| r.strip_suffix(" angelegt.")) {
                    text.push_str(&format!(" Snapshot {n} davor."));
                } else if let Some(what) = line.strip_prefix("Teilweise:") {
                    partial = true;
                    text.push(' ');
                    text.push_str(what.trim());
                } else if line.starts_with("Hinweis:") || line.starts_with("Aufgeräumt:") {
                    text.push(' ');
                    text.push_str(line);
                } else if let Some(done) = paccache_done(line) {
                    text.push(' ');
                    text.push_str(&done);
                }
            }
            if partial {
                Outcome::Partial(text)
            } else {
                Outcome::Done(text)
            }
        }
        // pkexec: 126 – Anmeldung abgebrochen, 127 – nicht erlaubt; das Werkzeug lief dann nicht
        Ok(out) if out.code == 126 => Outcome::Failed("Abgebrochen – es wurde kein Passwort eingegeben. Nichts geändert.".into()),
        Ok(out) if out.code == 127 => Outcome::Failed("Nicht erlaubt – die Anmeldung als Verwalter hat nicht geklappt. Nichts geändert.".into()),
        Ok(out) => {
            let lines: Vec<&str> = out.text.lines().filter(|l| !l.trim().is_empty()).collect();
            let tail = lines[lines.len().saturating_sub(12)..].join("\n");
            Outcome::Failed(format!("Das hat nicht geklappt (Rückgabewert {}):\n{tail}", out.code))
        }
    }
}

/// Führt das Ergebnis des Updates der Systempakete (samt Flatpak-Apps des Systems) mit dem der eigenen
/// Flatpak-Apps zusammen (`None`: der Benutzer hat keine). Ein gescheiterter Teil macht aus „gelungen“
/// „teilweise“; der Text beginnt dann mit „Nicht alles ist aktualisiert.“ und nennt jeden Teil.
pub fn update_outcome(system: Outcome, user: Option<Result<String, String>>) -> Outcome {
    const LEAD: &str = "Nicht alles ist aktualisiert.";
    let lead = |text: String| if text.starts_with(LEAD) { text } else { format!("{LEAD} {text}") };
    match (system, user) {
        (Outcome::Failed(text), _) => Outcome::Failed(text),
        (Outcome::Done(text), None) => Outcome::Done(text),
        (Outcome::Done(text), Some(Ok(more))) => Outcome::Done(format!("{text} {more}")),
        (Outcome::Done(text), Some(Err(more))) => Outcome::Partial(lead(format!("{text} {more}"))),
        (Outcome::Partial(text), None) => Outcome::Partial(lead(text)),
        (Outcome::Partial(text), Some(Ok(more) | Err(more))) => Outcome::Partial(lead(format!("{text} {more}"))),
    }
}

/// Der Ausgang, wenn nur die eigenen Flatpak-Apps dran waren (kein Werkzeug, kein Passwort): das Ergebnis
/// von [`update_user_flatpaks`] als Ausgang des ganzen Vorgangs.
pub fn update_user_only(user: Option<Result<String, String>>) -> Outcome {
    match user {
        Some(Ok(_)) => Outcome::Done("Die eigenen Flatpak-Apps sind aktualisiert.".into()),
        Some(Err(why)) => Outcome::Failed(why),
        None => Outcome::Done("Es gab nichts zu aktualisieren.".into()),
    }
}

/// Neu starten und einmalig die Einstellungen der Firmware öffnen (`systemctl reboot --firmware-setup`). Kein
/// Werkzeug und kein pkexec: systemd fragt über Polkit selbst nach dem Passwort eines Verwalters. Gelingt es,
/// endet die Sitzung – die Meldung sieht dann niemand mehr.
pub fn firmware_restart(runner: &mut dyn Runner, on_line: &mut dyn FnMut(&str)) -> Outcome {
    let args = ["reboot", "--firmware-setup"].map(String::from);
    match runner.run_lines("systemctl", &args, on_line) {
        Ok(out) if out.code == 0 => Outcome::Done("Der Neustart ist angefordert.".into()),
        Ok(out) => Outcome::Failed(format!("Der Neustart in die Firmware-Einstellungen ließ sich nicht anfordern: {}", first_line(&out.text))),
        Err(e) => Outcome::Failed(format!("systemctl ließ sich nicht starten: {e}")),
    }
}

/// Die Flatpak-Apps des Benutzers aktualisieren (die des Systems erledigt `system-aendern
/// aktualisieren`). Braucht keine Verwalterrechte. `None`, wenn für den Benutzer allein nichts installiert
/// ist (auch keine Laufzeit – die kann ebenfalls ein Update haben).
pub fn update_user_flatpaks(runner: &mut dyn Runner, on_line: &mut dyn FnMut(&str)) -> Option<Result<String, String>> {
    let list = ["--user", "list", "--columns=application"].map(String::from);
    let apps = runner.run("flatpak", &list).ok().filter(|o| o.code == 0)?;
    if apps.text.trim().is_empty() {
        return None;
    }
    on_line("==> Flatpak-Apps des Benutzers (flatpak update --user)");
    let args = ["--user", "update", "--noninteractive"].map(String::from);
    Some(match runner.run_lines("flatpak", &args, on_line) {
        Ok(out) if out.code == 0 => Ok("Die eigenen Flatpak-Apps sind ebenfalls aktuell.".into()),
        Ok(out) => Err(format!("Die eigenen Flatpak-Apps ließen sich nicht aktualisieren: {}", first_line(&out.text))),
        Err(e) => Err(format!("Die eigenen Flatpak-Apps ließen sich nicht aktualisieren: {e}")),
    })
}
