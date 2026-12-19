//! Ruhezustand (seit 0.41): Lässt er sich hier einrichten, und ist er eingerichtet?
//!
//! Der Ruhezustand schreibt den Arbeitsspeicher auf die Platte und schaltet aus. MikOS lagert ab Werk nur in den
//! Arbeitsspeicher aus (zram); zum Einrichten legt das Werkzeug (`system-aendern ruhezustand an`) eine
//! Auslagerungsdatei in der Größe des Arbeitsspeichers an, in einem eigenen Btrfs-Subvolume `@swap` unter `/swap`.
//! Am Start ändert sich nichts: Wo das Abbild liegt, merkt sich systemd beim Einschlafen in einer UEFI-Variable,
//! und die Initramfs mit systemd liest sie. Hier wird nur gelesen – ohne Verwalterrechte, aus Dateien.

use serde::Serialize;

use crate::system::Places;

/// Die Markierung, mit der das Werkzeug seine Zeilen in `/etc/fstab` einleitet (`SWAP_BEGIN` in `system-aendern`).
pub const FSTAB_MARK: &str = "# >>> MikOS Cockpit: Ruhezustand";
/// Die Auslagerungsdatei des Werkzeugs.
pub const SWAP_FILE: &str = "/swap/swapfile";
/// So viel Platz muss neben der Datei frei bleiben (dieselbe Zahl prüft das Werkzeug).
pub const RESERVE_GIB: u64 = 10;

/// Der Stand des Ruhezustands.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hibernate {
    /// `an` (über MikOS Cockpit eingerichtet), `fremd` (es gibt schon eine Auslagerung auf der Platte, nicht von
    /// hier), `aus` (lässt sich einrichten) oder `nein` (geht hier nicht)
    pub state: String,
    /// bei `nein`: warum; bei `fremd`: was gefunden wurde; bei `an`: ein Hinweis, wenn die Datei gerade nicht aktiv ist
    pub note: String,
    /// Größe des Arbeitsspeichers in GiB, aufgerundet – so groß wird die Auslagerungsdatei
    pub ram_gib: u64,
    /// Größe der vorhandenen Auslagerungsdatei in Bytes (0: keine)
    pub swap_bytes: u64,
}

fn read(places: &Places, path: &str) -> String {
    std::fs::read_to_string(places.at(path)).unwrap_or_default()
}

/// Die Größe des Arbeitsspeichers in GiB, aufgerundet (wie im Werkzeug).
pub fn ram_gib(meminfo: &str) -> u64 {
    meminfo
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:"))
        .and_then(|v| v.split_whitespace().next())
        .and_then(|kb| kb.parse::<u64>().ok())
        .map_or(0, |kb| kb.div_ceil(1_048_576))
}

/// Ist die Initramfs mit systemd gebaut? Die letzte Zeile `HOOKS=(…)` in `/etc/mkinitcpio.conf` entscheidet.
/// (Dateien in `mkinitcpio.conf.d` können die Liste ergänzen; MikOS nimmt dort nichts heraus.)
pub fn systemd_initramfs(conf: &str) -> bool {
    conf.lines()
        .map(str::trim)
        .rfind(|l| l.starts_with("HOOKS=("))
        .is_some_and(|l| l.trim_start_matches("HOOKS=(").trim_end_matches(')').split_whitespace().any(|h| h == "systemd"))
}

/// Liest den Stand.
/// In einer QEMU-Maschine mit dem Wachhund der virtuellen Hauptplatine (iTCO, Maschinentyp q35) startet das System
/// kurz nach dem Aufwachen neu: Nach dem Einschalten läuft der Wachhund der neuen Maschine, das aufgeweckte System
/// weiß davon nichts. Beobachtet in der Probe „Installation prüfen“ (QEMU meldet WATCHDOG, 13 Sekunden nach dem Aufwachen).
fn virtual_watchdog(places: &Places) -> bool {
    if read(places, "/sys/class/dmi/id/sys_vendor").trim() != "QEMU" {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(places.at("/sys/class/watchdog")) else { return false };
    entries.flatten().any(|e| std::fs::read_to_string(e.path().join("identity")).is_ok_and(|identity| identity.contains("iTCO")))
}

const VIRTUAL_NOTE: &str = "Dies ist eine virtuelle Maschine (QEMU) mit einem Wachhund auf der virtuellen Hauptplatine: Er setzt das System kurz nach dem Aufwachen zurück. Ausprobieren lässt sich der Ruhezustand hier deshalb nicht.";

pub fn state(places: &Places) -> Hibernate {
    let mut h = state_without_hints(places);
    if h.note.is_empty() && matches!(h.state.as_str(), "an" | "aus") && virtual_watchdog(places) {
        h.note = VIRTUAL_NOTE.into();
    }
    h
}

fn state_without_hints(places: &Places) -> Hibernate {
    let mut h = Hibernate { ram_gib: ram_gib(&read(places, "/proc/meminfo")), ..Hibernate::default() };
    let swaps = read(places, "/proc/swaps");
    // „Dateiname Art Größe(KiB) Benutzt Priorität“, erste Zeile ist die Überschrift
    let on_disk: Vec<(&str, u64)> = swaps
        .lines()
        .skip(1)
        .filter_map(|l| {
            let mut parts = l.split_whitespace();
            let (name, _, size) = (parts.next()?, parts.next()?, parts.next()?.parse::<u64>().ok()?);
            (!name.starts_with("/dev/zram")).then_some((name, size * 1024))
        })
        .collect();
    if read(places, "/etc/fstab").lines().any(|l| l.starts_with(FSTAB_MARK)) {
        h.state = "an".into();
        match on_disk.iter().find(|(name, _)| *name == SWAP_FILE) {
            Some((_, size)) => h.swap_bytes = *size,
            None => h.note = "Die Auslagerungsdatei ist eingetragen, aber gerade nicht aktiv – nach einem Neustart sollte sie es sein. Ist sie es dann nicht (etwa nach dem Zurückgehen auf einen Snapshot): „Entfernen …“ und neu einrichten.".into(),
        }
        return h;
    }
    if let Some((name, size)) = on_disk.first() {
        h.state = "fremd".into();
        h.swap_bytes = *size;
        h.note = format!("Es gibt schon eine Auslagerung auf der Platte ({name}), die nicht über MikOS Cockpit eingerichtet ist – daran ändert die Seite nichts.");
        return h;
    }
    let reason = if !crate::system::root_is_btrfs(places) {
        "Das System liegt nicht auf Btrfs – dafür ist das Einrichten nicht vorgesehen."
    } else if !places.at("/sys/firmware/efi/efivars").is_dir() {
        "Der Rechner ist nicht über UEFI gestartet – ohne die UEFI-Variable findet der Start das Abbild nicht."
    } else if !read(places, "/sys/power/state").split_whitespace().any(|s| s == "disk") {
        "Der Kernel bietet den Ruhezustand hier nicht an."
    } else if places.at("/sys/kernel/security/lockdown").is_file() && !read(places, "/sys/kernel/security/lockdown").contains("[none]") {
        "Der Kernel ist verriegelt (lockdown, üblich bei Secure Boot) – damit ist der Ruhezustand gesperrt."
    } else if !systemd_initramfs(&read(places, "/etc/mkinitcpio.conf")) {
        "Die Initramfs ist nicht mit systemd gebaut – dann findet der Start das Abbild nicht."
    } else if h.ram_gib == 0 {
        "Die Größe des Arbeitsspeichers ließ sich nicht lesen."
    } else {
        ""
    };
    if reason.is_empty() {
        h.state = "aus".into();
    } else {
        h.state = "nein".into();
        h.note = reason.into();
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mikos-hibernate-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("Ordner");
        dir
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel.trim_start_matches('/'));
        std::fs::create_dir_all(path.parent().expect("Ordner")).expect("Ordner");
        std::fs::write(path, text).expect("Datei");
    }

    /// Ein System wie MikOS ab Werk: Btrfs, UEFI, Initramfs mit systemd, nur zram.
    fn mikos(name: &str) -> PathBuf {
        let root = tmp(name);
        write(&root, "/proc/meminfo", "MemTotal:        3994136 kB\nMemFree:         1000000 kB\n");
        write(&root, "/proc/swaps", "Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority\n/dev/zram0                              partition\t1996796\t\t0\t\t100\n");
        write(&root, "/proc/mounts", "/dev/vda2 / btrfs rw,noatime,compress=zstd:3 0 0\n/dev/vda2 /home btrfs rw 0 0\n/dev/vda1 /boot vfat rw 0 0\n");
        write(&root, "/etc/fstab", "UUID=32c9ee1e / btrfs rw,subvol=/@ 0 0\n");
        write(&root, "/sys/power/state", "freeze mem disk\n");
        write(&root, "/sys/kernel/security/lockdown", "[none] integrity confidentiality\n");
        write(&root, "/etc/mkinitcpio.conf", "#HOOKS=(base udev autodetect)\nHOOKS=(base systemd plymouth microcode modconf kms keyboard sd-vconsole block filesystems fsck)\n");
        std::fs::create_dir_all(root.join("sys/firmware/efi/efivars")).expect("Ordner");
        root
    }

    #[test]
    fn ab_werk_einrichtbar_und_danach_an() {
        let root = mikos("abwerk");
        let places = Places::under(&root);
        let h = state(&places);
        assert_eq!((h.state.as_str(), h.note.as_str(), h.ram_gib, h.swap_bytes), ("aus", "", 4, 0));
        // eingerichtet, wie das Werkzeug es einträgt
        write(
            &root,
            "/etc/fstab",
            "UUID=32c9ee1e / btrfs rw,subvol=/@ 0 0\n# >>> MikOS Cockpit: Ruhezustand (Auslagerungsdatei) – entfernen über MikOS Cockpit (System › Hardware)\nUUID=32c9ee1e /swap btrfs subvol=/@swap,noatime 0 0\n/swap/swapfile none swap defaults,pri=1 0 0\n# <<< MikOS Cockpit: Ruhezustand\n",
        );
        write(&root, "/proc/swaps", "Filename\tType\tSize\tUsed\tPriority\n/dev/zram0 partition 1996796 0 100\n/swap/swapfile file 4194300 0 1\n");
        let h = state(&places);
        assert_eq!((h.state.as_str(), h.note.as_str(), h.swap_bytes), ("an", "", 4_194_300 * 1024));
        // eingetragen, aber nicht aktiv
        write(&root, "/proc/swaps", "Filename\tType\tSize\tUsed\tPriority\n/dev/zram0 partition 1996796 0 100\n");
        let h = state(&places);
        assert!(h.state == "an" && h.note.contains("gerade nicht aktiv"));
        // dieselbe Markierung und dieselbe Datei schreibt das Werkzeug
        let tool = include_str!("../../helper/system-aendern");
        assert!(tool.contains(&format!("readonly SWAP_BEGIN='{FSTAB_MARK} (Auslagerungsdatei)")), "Markierung im Werkzeug");
        assert!(tool.contains(&format!("readonly SWAP_FILE={SWAP_FILE}")) && tool.contains(&format!("(( frei >= gib + {RESERVE_GIB} ))")));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn hinweis_in_der_virtuellen_maschine_mit_wachhund() {
        let root = mikos("vm");
        let places = Places::under(&root);
        // QEMU ohne Wachhund, ein echter Rechner mit Wachhund: kein Hinweis
        write(&root, "/sys/class/dmi/id/sys_vendor", "QEMU\n");
        assert_eq!(state(&places).note, "");
        write(&root, "/sys/class/watchdog/watchdog0/identity", "iTCO_wdt\n");
        write(&root, "/sys/class/dmi/id/sys_vendor", "HP\n");
        assert_eq!(state(&places).note, "");
        // beides zusammen: einrichtbar bleibt es, der Hinweis steht da
        write(&root, "/sys/class/dmi/id/sys_vendor", "QEMU\n");
        let h = state(&places);
        assert!(h.state == "aus" && h.note.contains("virtuelle Maschine"), "{h:?}");
        // ein Grund, warum es gar nicht geht, hat Vorrang
        write(&root, "/sys/power/state", "freeze mem\n");
        let h = state(&places);
        assert!(h.state == "nein" && h.note.contains("Kernel"), "{h:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn fremde_auslagerung_bleibt_unberuehrt() {
        let root = mikos("fremd");
        write(&root, "/proc/swaps", "Filename\tType\tSize\tUsed\tPriority\n/dev/zram0 partition 1996796 0 100\n/dev/nvme0n1p3 partition 16777212 0 -2\n");
        let h = state(&Places::under(&root));
        assert_eq!((h.state.as_str(), h.swap_bytes), ("fremd", 16_777_212 * 1024));
        assert!(h.note.contains("/dev/nvme0n1p3") && h.note.contains("ändert die Seite nichts"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn wo_es_nicht_geht_steht_der_grund() {
        let grund = |name: &str, change: &dyn Fn(&Path)| {
            let root = mikos(name);
            change(&root);
            let h = state(&Places::under(&root));
            let _ = std::fs::remove_dir_all(&root);
            assert_eq!(h.state, "nein", "{name}");
            h.note
        };
        assert!(grund("ext4", &|r| write(r, "/proc/mounts", "/dev/sda2 / ext4 rw 0 0\n")).contains("nicht auf Btrfs"));
        assert!(grund("bios", &|r| std::fs::remove_dir_all(r.join("sys/firmware/efi")).unwrap()).contains("nicht über UEFI"));
        assert!(grund("kernel", &|r| write(r, "/sys/power/state", "freeze mem\n")).contains("bietet den Ruhezustand hier nicht an"));
        assert!(grund("riegel", &|r| write(r, "/sys/kernel/security/lockdown", "none [integrity] confidentiality\n")).contains("verriegelt"));
        assert!(grund("busybox", &|r| write(r, "/etc/mkinitcpio.conf", "HOOKS=(base udev autodetect modconf block filesystems fsck)\n")).contains("nicht mit systemd gebaut"));
        assert!(grund("speicher", &|r| write(r, "/proc/meminfo", "")).contains("Arbeitsspeichers"));
    }

    #[test]
    fn groesse_und_hooks() {
        assert_eq!(ram_gib("MemTotal:       16303412 kB\n"), 16);
        assert_eq!(ram_gib("MemTotal:       32768000 kB\n"), 32);
        assert_eq!(ram_gib("MemTotal:        1048576 kB\n"), 1);
        assert_eq!(ram_gib("MemTotal:        1048577 kB\n"), 2);
        assert_eq!(ram_gib(""), 0);
        assert!(systemd_initramfs("HOOKS=(base systemd block)\n"));
        assert!(!systemd_initramfs("HOOKS=(base systemd block)\nHOOKS=(base udev block)\n"));
        assert!(!systemd_initramfs("#HOOKS=(base systemd)\n"));
        assert!(!systemd_initramfs("HOOKS=(base sd-vconsole block)\n"));
    }
}
