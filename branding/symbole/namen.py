"""Unter welchen Namen die Symbole von MikOS liegen (siehe erzeugen.py und docs/SYMBOLE.md).

Programme fragen nach festen Namen (freedesktop Icon Naming, dazu die Namen von Plasma). Der erste Name einer
Zeile ist die Datei, die weiteren sind Verweise darauf. Die Listen in namen/ stammen aus breeze-icons auf Arch
(scripts/probe-namen.sh in mikos-repo, 15.12.2026): Regeln mit Muster legen einen Verweis für jeden Namen an, den
Breeze kennt und auf den das Muster passt. So fragt Plasma nie an unserem Symbol vorbei nach dem von Breeze.
"""
from zeichen import (A1, A2, DOT, AKKU, LAUT, GLOCKE, STATUS, AKTIONEN, TEILE, MEHR, KREIS, SCHLOSS, STERN, MOND, SCHILD,
                     AUGE, MIKRO, KABEL, SONNE, STRAHLEN, BLATT)

S, A, G, M = dict(STATUS), dict(AKTIONEN), TEILE, MEHR
ACHTUNG = [("w", "M55 34v10"), ("wd", (55, 53, 3.2))]   # „eingeschränkt“: ein Ausrufezeichen am Rand
STRICH = [("w", "M12 10l40 44")]


def blass(teile):
    """Alles blass: ausgeschaltet oder nicht vorhanden."""
    return [({"d": "do", "wd": "do"}.get(a, "o"), d) for a, d in teile]


def wlan(n):
    return [("s" if n >= 3 else "o", A1), ("s" if n >= 2 else "o", A2), ("d" if n >= 1 else "do", DOT)]


def mobil(n):
    spitzen = ["M6 52l8-12 8 12", "M22 52l10-20 10 20", "M38 52 48 22l10 30"]
    return [("s" if n > i else "o", p) for i, p in enumerate(spitzen)]


def akku(stand, laedt=False):
    """Akku mit Füllung nach Stand (0..100); unter 15 % in der Warnfarbe, beim Laden mit Blitz."""
    teile = [("p", AKKU)]
    breite = round(30 * stand / 100, 1)
    if breite:
        art = "fo" if laedt else ("fw" if stand < 15 else "fs")
        teile.append((art, f"M14 26h{breite}v12h-{breite}z"))
    if laedt:
        teile.append(("p", "M32 23l-8 10h10l-5 8"))
    return teile


MIK = [("p", MIKRO), ("s", "M16 30a16 16 0 0 0 32 0M32 46v10")]
M["mikrofon"], M["tastatur"] = MIK, S["Tastatur"]

# --- Zustände (Leiste): Datei -> (Teile, Namen, Muster) --------------------------------------------------
ZUSTAENDE = [
 ("network-wireless-connected-100", wlan(3), ["network-wireless-connected-80", "network-wireless-connected-75", "network-wireless-100", "network-wireless-80",
   "network-wireless-signal-excellent", "network-wireless-signal-good", "network-wireless", "network-wireless-on", "network-wireless-available",
   "network-wireless-100-locked", "network-wireless-80-locked", "nm-signal-100", "nm-signal-75", "preferences-system-network", "preferences-system-network-wireless"], None),
 ("network-wireless-connected-50", wlan(2), ["network-wireless-connected-60", "network-wireless-connected-40", "network-wireless-60", "network-wireless-40",
   "network-wireless-signal-ok", "network-wireless-60-locked", "network-wireless-40-locked", "nm-signal-50"], None),
 ("network-wireless-connected-25", wlan(1), ["network-wireless-connected-20", "network-wireless-20", "network-wireless-signal-weak", "network-wireless-20-locked",
   "network-wireless-acquiring", "nm-signal-25"], None),
 ("network-wireless-connected-00", wlan(0), ["network-wireless-0", "network-wireless-signal-none", "network-wireless-0-locked", "nm-signal-00", "nm-signal-0"], None),
 ("network-wireless-100-limited", wlan(3) + ACHTUNG, ["network-wireless-80-limited"], None),
 ("network-wireless-60-limited", wlan(2) + ACHTUNG, ["network-wireless-40-limited"], None),
 ("network-wireless-20-limited", wlan(1) + ACHTUNG, ["network-wireless-0-limited", "network-limited"], None),
 ("network-wireless-disconnected", S["WLAN getrennt"], ["network-wireless-off"], None),
 ("network-wired-activated", S["Kabel"], ["network-wired", "network-wired-available", "network-wired-activated-locked", "nm-device-wired", "network-connect",
   "preferences-system-network-ethernet"], None),
 ("network-wired-activated-limited", S["Kabel"] + ACHTUNG, [], None),
 ("network-wired-unavailable", blass(S["Kabel"]) + [("p", "M14 12l38 40")], ["network-wired-disconnected", "network-offline", "network-unavailable", "nm-no-connection",
   "network-disconnect"], None),
 ("network-mobile-100", mobil(3), ["network-mobile-80", "network-mobile-on", "network-mobile-available", "network-mobile"], r"network-mobile-(80|100)-(?!.*limited)"),
 ("network-mobile-60", mobil(2), ["network-mobile-40"], r"network-mobile-(40|60)-(?!.*limited)"),
 ("network-mobile-20", mobil(1), [], r"network-mobile-20-(?!.*limited)"),
 ("network-mobile-0", mobil(0), ["network-mobile-off"], r"network-mobile-0-(?!.*limited)"),
 ("network-mobile-100-limited", mobil(3) + ACHTUNG, [], r"network-mobile-(60|80|100)-.*limited"),
 ("network-mobile-20-limited", mobil(1) + ACHTUNG, [], r"network-mobile-(0|20|40)-.*limited"),
 ("network-vpn", S["VPN"], ["security-high", "preferences-system-network-vpn", "preferences-security"], None),
 ("security-medium", [("p", SCHILD)], [], None),
 ("security-low", [("p", SCHILD), ("w", "M32 20v14"), ("wd", (32, 43, 3.2))], [], None),
 ("network-flightmode-on", S["Flugmodus"], ["flightmode-on"], None),
 ("network-flightmode-off", blass(S["Flugmodus"]), ["flightmode-off"], None),
 ("network-bluetooth-activated", S["Bluetooth"], ["network-bluetooth", "network-bluetooth-activated-locked", "network-wireless-bluetooth", "preferences-system-bluetooth",
   "preferences-system-bluetooth-activated", "bluetooth", "bluetooth-active"], None),
 ("network-bluetooth-inactive", blass(S["Bluetooth"]), ["preferences-system-bluetooth-inactive", "bluetooth-inactive", "bluetooth-disabled"], None),
 ("audio-volume-high", S["Ton laut"], ["audio-volume-high-warning", "audio-volume-high-danger", "audio-on", "audio", "preferences-desktop-sound", "audio-card"], r"audio-(volume-high|on).*-rtl"),
 ("audio-volume-medium", S["Ton leise"], ["audio-ready"], r"audio-(volume-medium|ready).*-rtl"),
 ("audio-volume-low", [("p", LAUT), ("o", "M38 24a11 11 0 0 1 0 16"), ("o", "M45 16a22 22 0 0 1 0 32")], [], r"audio-volume-low.*-rtl"),
 ("audio-volume-muted", S["Ton aus"], ["audio-off"], r"audio-(volume-muted|off).*-rtl"),
 ("microphone-sensitivity-high", MIK, ["microphone-sensitivity-medium", "microphone-sensitivity-low", "mic-on", "mic-ready", "audio-input-microphone"], r"(microphone-sensitivity-(high|medium|low)|mic-(on|ready)).*-rtl"),
 ("microphone-sensitivity-muted", blass(MIK) + STRICH, ["mic-off"], r"microphone-sensitivity-muted.*-rtl"),
 ("brightness-high", S["Helligkeit"], ["high-brightness", "video-display-brightness", "redshift-status-day", "contrast"], None),
 ("brightness-low", [("p", SONNE), ("o", STRAHLEN)], ["low-brightness"], None),
 ("redshift-status-on", S["Nachtfarben"], [], None),
 ("redshift-status-off", blass(S["Nachtfarben"]), [], None),
 ("notification-inactive", S["Meldungen"], ["notification-empty", "notification-progress-inactive", "notifications", "preferences-desktop-notification",
   "preferences-desktop-notification-bell"], None),
 ("notification-active", S["Neue Meldung"], ["notification-progress-active"], None),
 ("notification-disabled", S["Nicht stören"], ["notifications-disabled"], None),
 ("klipper", S["Zwischenablage"], [], None),
 ("update-low", S["Updates"], ["update-medium", "update-high", "system-software-update", "kpackagekit-updates", "kpackagekit-important", "kpackagekit-security"], None),
 ("update-none", A["Aktualisieren"], ["update-busy", "kpackagekit-inactive"], None),
 ("input-keyboard", S["Tastatur"], ["keyboard-layout", "input-keyboard-virtual", "input-keyboard-virtual-on", "input-keyboard-brightness", "preferences-desktop-keyboard"], None),
 ("input-keyboard-virtual-off", blass(S["Tastatur"]), [], None),
 ("printer", S["Drucker"], ["preferences-devices-printer", "cups", "cupsprinter", "printer-laser"], None),
 ("system-suspend-inhibited", [("p", MOND)] + STRICH, [], None),
 ("media-playback-playing", M["media-playback-start"], [], None),
 ("media-playback-paused", M["media-playback-pause"], [], None),
 ("media-playback-stopped", M["media-playback-stop"], [], None),
]
# Akku: je Stand, jeweils auch ladend; die Namen mit Energieprofil zeigen auf dasselbe Bild
for stand in range(0, 101, 10):
    for laedt in (False, True):
        name = f"battery-{stand:03d}" + ("-charging" if laedt else "")
        mehr = {100: ["battery-full"], 80: ["battery-good"], 30: ["battery-low"], 10: ["battery-caution"], 0: ["battery-empty"]}.get(stand, [])
        mehr = [m + ("-charging" if laedt else "") for m in mehr] + (["battery", "preferences-system-power-management"] if stand == 100 and not laedt else [])
        ZUSTAENDE.append((name, akku(stand, laedt), mehr, rf"battery-{stand:03d}" + ("-charging" if laedt else "") + r"-profile-.*"))
ZUSTAENDE.append(("battery-missing", blass([("p", AKKU)]) + [("w", "M22 26l12 12M34 26 22 38")], [], None))

# --- Aktionen: Datei -> (Teile, weitere Namen) -----------------------------------------------------------
AKT = [
 ("document-new", A["Neu"], ["document-new-from-template", "filenew"]),
 ("document-open", A["Öffnen"], ["document-open-folder", "fileopen", "folder-open-symbolic"]),
 ("document-save", A["Speichern"], ["document-save-as", "document-save-all", "filesave"]),
 ("edit-copy", A["Kopieren"], ["edit-copy-path", "edit-duplicate"]),
 ("edit-cut", A["Ausschneiden"], []),
 ("edit-paste", A["Einfügen"], ["edit-paste-in-place"]),
 ("edit-undo", A["Rückgängig"], ["document-revert"]),
 ("edit-redo", A["Wiederholen"], []),
 ("edit-delete", A["Löschen"], ["trash-empty", "edit-clear-history", "delete"]),
 ("edit-find", A["Suchen"], ["system-search", "search", "preferences-desktop-search", "plasma-search"]),
 ("document-edit", A["Bearbeiten"], ["edit-rename", "edit-entry", "editor"]),
 ("view-refresh", A["Aktualisieren"], ["reload"]),
 ("list-add", A["Hinzufügen"], ["tab-new", "add", "contact-new", "bookmark-new"]),
 ("list-remove", A["Entfernen"], ["remove"]),
 ("go-previous", A["Zurück"], ["draw-arrow-back", "go-previous-view", "previous"]),
 ("go-next", A["Vor"], ["draw-arrow-forward", "go-next-view", "next"]),
 ("go-up", A["Nach oben"], ["draw-arrow-up"]),
 ("go-home", A["Startseite"], ["user-home-symbolic"]),
 ("window-close", A["Schließen"], ["dialog-close", "dialog-cancel", "tab-close", "document-close", "edit-delete-remove", "process-stop"]),
 ("dialog-ok", A["Anwenden"], ["dialog-ok-apply", "checkmark", "emblem-ok-symbolic", "answer-correct"]),
 ("zoom-in", A["Vergrößern"], []),
 ("document-print", A["Drucken"], ["document-print-preview", "document-print-direct"]),
 ("document-share", A["Teilen"], ["emblem-shared-symbolic", "preferences-system-network-sharing"]),
 ("bookmarks", A["Merken"], ["non-starred", "rating-unrated", "favorite", "emblem-favorite-symbolic", "bookmarks-bookmarked", "favorites"]),
 ("view-filter", A["Filtern"], ["filter"]),
 ("view-sort", A["Sortieren"], ["view-sort-ascending", "view-sort-descending"]),
 ("view-list-icons", A["Symbole"], ["view-grid", "applications-all", "applications-other"]),
 ("view-list-details", A["Liste"], ["view-list-tree", "view-list-text"]),
 ("view-fullscreen", A["Vollbild"], ["zoom-fit-best"]),
 ("download", A["Herunterladen"], ["document-import", "edit-download", "folder-download-symbolic", "folder-downloads-symbolic"]),
 ("upload", A["Hochladen"], ["document-export", "document-send"]),
 ("insert-link", A["Verknüpfen"], ["link", "edit-link"]),
 ("view-preview", A["Vorschau"], ["view-visible", "visibility", "password-show-on", "hint", "quickview"]),
 ("view-history", A["Verlauf"], ["document-open-recent", "clock", "chronometer", "appointment-new", "preferences-system-time", "folder-recent-symbolic"]),
 ("application-menu", A["Menü"], ["open-menu", "format-justify-fill"]),
 ("overflow-menu", A["Mehr"], ["view-more", "view-more-horizontal", "overflow-menu-horizontal"]),
 ("configure", A["Einstellungen"], ["settings-configure", "tools", "games-config-options", "preferences-other", "preferences", "applications-system"]),
 ("object-locked", A["Sperren"], ["lock", "system-lock-screen", "preferences-desktop-user-password"]),
 ("help-about", A["Info"], ["help-hint", "showinfo", "documentinfo", "dialog-information-symbolic"]),
 ("help-contents", A["Hilfe"], ["system-help", "help-browser", "help-contextual", "dialog-question-symbolic"]),
 ("starred", M["starred"], ["rating"]),
 ("password-show-off", M["view-hidden"], ["view-hidden"]),
 ("object-unlocked", M["object-unlocked"], ["unlock"]),
 ("im-user", M["im-user"], ["user-identity", "system-switch-user", "user", "preferences-desktop-user", "preferences-system-users", "user-available"]),
 ("system-suspend", M["system-suspend"], ["system-hibernate", "system-suspend-hibernate", "system-suspend-uninhibited"]),
 ("view-calendar", M["view-calendar"], ["office-calendar", "view-calendar-day", "view-calendar-month", "view-pim-calendar"]),
 ("mail-send", M["mail-send"], []),
 ("mail-message", M["mail-message"], ["mail-unread", "mail-read", "view-pim-mail", "mail-message-new"]),
]
AKT += [("view-split-left-right", [("p", "M12 12h40a4 4 0 0 1 4 4v32a4 4 0 0 1-4 4H12a4 4 0 0 1-4-4V16a4 4 0 0 1 4-4z"), ("s", "M32 12v40")], ["view-split-top-bottom", "view-right-new", "view-left-new"])]
AKT += [(n, M[n], []) for n in ("go-down", "go-first", "go-last", "go-jump", "arrow-left", "arrow-right", "arrow-up", "arrow-down", "window-maximize", "window-minimize",
                               "window-restore", "window-new", "view-restore", "zoom-out", "zoom-original", "media-playback-start", "media-playback-pause", "media-playback-stop",
                               "media-skip-forward", "media-skip-backward", "media-seek-forward", "media-seek-backward", "media-record", "media-eject", "system-shutdown",
                               "system-reboot", "system-log-out", "system-run", "folder-new", "edit-select-all", "edit-clear", "document-properties")]

# Aktionen stehen auch auf Knöpfen, die gerade nichts tun können (Zurück ohne Verlauf, Einfügen ohne Inhalt). Für
# solche Knöpfe nimmt Breeze die Farben des ausgegrauten Zustands, und dort ist die Akzentfarbe fast die des
# Hintergrunds: Was in der Akzentfarbe gezeichnet ist, verschwindet (gesehen am 15.12.2026 in Dolphin: vom Pfeil
# „Zurück“ blieb nur der Strich). Deshalb trägt bei Aktionen die Textfarbe alles, was man zum Erkennen braucht;
# die Akzentfarbe bekommt nur, was fehlen darf. AKZENT nennt die Aktionen, deren zweite Form so ein Beiwerk ist;
# TAUSCH die, bei denen die Formen dafür die Rollen tauschen (der Schaft des Pfeils darf fehlen, die Spitze nicht).
AKZENT = {"document-new", "document-open", "document-save", "edit-copy", "edit-paste", "edit-delete", "document-edit", "view-refresh", "go-home",
          "zoom-in", "zoom-out", "zoom-original", "document-print", "view-sort", "view-list-icons", "view-list-details", "view-fullscreen", "download", "upload",
          "insert-link", "view-preview", "application-menu", "configure", "object-locked", "object-unlocked", "go-first", "go-last", "window-restore",
          "window-new", "view-restore", "media-skip-forward", "media-skip-backward", "media-seek-forward", "media-seek-backward", "media-eject", "im-user",
          "view-calendar", "folder-new", "mail-send", "mail-message", "edit-select-all", "edit-clear", "document-properties", "view-split-left-right"}
TAUSCH = {"go-previous", "go-next", "go-up", "go-down", "system-log-out", "system-run"}


def aktion(name, teile):
    """Die Teile einer Aktion so, dass sie auch ausgegraut erkennbar bleibt (siehe oben)."""
    if name in TAUSCH:
        return [({"p": "s", "s": "p"}.get(a, a), d) for a, d in teile]
    if name in AKZENT:
        return teile
    return [({"s": "p", "d": "dt"}.get(a, a), d) for a, d in teile]


# --- Bereiche der Systemeinstellungen (Linie ohne Kachel): Datei -> (Teile, weitere Namen) ---------------
BEREICHE = [
 ("preferences-desktop-display", G["bildschirm"], ["preferences-desktop-display-randr", "video-display-symbolic", "preferences-desktop"]),
 ("preferences-desktop-color", M["palette"], ["preferences-desktop-theme", "preferences-desktop-theme-global", "preferences-desktop-plasma-theme", "preferences-desktop-theme-applications"]),
 ("preferences-desktop-wallpaper", M["image"], ["preferences-desktop-screensaver"]),
 ("preferences-system-windows", M["window"], ["preferences-system-windows-behavior", "preferences-system-windows-actions", "preferences-desktop-theme-windowdecorations"]),
 ("preferences-desktop-locale", M["sprache"], ["preferences-desktop-online-accounts", "preferences-online-accounts", "applications-internet", "applications-network"]),
 ("preferences-desktop-mouse", M["maus"], ["input-mouse-symbolic"]),
 ("preferences-desktop-touchpad", M["touchpad"], ["input-touchpad-symbolic", "input-touchpad-on"]),
 ("preferences-system-startup", M["start"], ["preferences-desktop-default-applications", "preferences-desktop-launch-feedback"]),
 ("preferences-desktop-icons", M["raster"], ["preferences-desktop-plasma", "preferences-desktop-activities", "preferences-desktop-virtual"]),
 ("preferences-desktop-font", M["schrift"], []),
 ("preferences-system-backup", M["snapshot"], []),
 ("preferences-system-disks", G["platte"], ["preferences-smart-status"]),
 ("preferences-system-login", G["sperren"], []),
 ("preferences-desktop-accessibility", [("p", KREIS), ("s", "M32 26v22M20 26h24M26 48l6-12 6 12"), ("d", (32, 18, 3))], []),
 ("preferences-system-performance", G["puls"], ["preferences-devices-cpu"]),
 ("preferences-system-services", M["terminal"], ["preferences-system-session-services"]),
 ("preferences-desktop-gaming", M["gamepad"], ["input-gamepad-symbolic"]),
]

# Kategorien des Startmenüs (dieselbe Linie wie die Bereiche der Einstellungen)
from zeichen import THEMEN as _THEMEN   # noqa: E402
_T = {k: teile for k, _, _, teile in _THEMEN}
BEREICHE += [
 ("applications-office", G["blatt"], []),
 ("applications-utilities", _T["werkstatt"], ["applications-accessories"]),
 ("applications-development", _T["code"], []),
 ("applications-graphics", M["palette"], []),
 ("applications-multimedia", _T["videos"], []),
 ("applications-education", _T["schule"], ["applications-education-language", "applications-education-mathematics", "applications-education-science"]),
 ("applications-games", _T["spiele"], []),
 ("applications-science", M["chip"], []),
 ("applications-engineering", _T["cad"], []),
]

# --- Geräte auf der blauen Platte (Papierschnitt): Zeichen -> Namen --------------------------------------
GERAETE = {
 "laptop": ["computer-laptop", "laptop"],
 "telefon": ["smartphone", "phone", "phone-apple-iphone", "multimedia-player"],
 "drucker": ["printer", "printer-laser", "cupsprinter"],
 "scanner": ["scanner"],
 "kamera": ["camera-photo", "camera-web", "camera-video"],
 "kopfhoerer": ["audio-headphones", "audio-headset", "audio-headphones-bluetooth", "audio-headset-bluetooth"],
 "lautsprecher": ["audio-speakers", "audio-speakers-bluetooth", "audio-card", "audio-card-bluetooth"],
 "mikrofon": ["audio-input-microphone"],
 "stick": ["drive-removable-media-usb", "drive-removable-media-usb-pendrive", "drive-removable-media", "media-removable"],
 "karte": ["media-flash-sd-mmc", "media-flash", "media-flash-memory-stick", "media-flash-smart-media"],
 "scheibe": ["media-optical", "drive-optical", "media-optical-audio", "media-optical-data", "media-optical-dvd", "media-optical-blu-ray", "media-optical-video", "media-optical-recordable"],
 "gamepad": ["input-gamepad", "input-gaming"],
 "tastatur": ["input-keyboard"],
 "maus": ["input-mouse"],
 "touchpad": ["input-touchpad", "input-tablet"],
 "fernseher": ["video-television", "tv", "video-display", "monitor"],
 "chip": ["cpu", "memory"],
 "netz": ["network-card", "network-server", "network-workgroup"],
 "akku": ["battery"],
 "sperren": ["drive-harddisk-encrypted"],
}

# --- Dateitypen: Entwurf -> (Namen, Muster über die Namen von Breeze) -------------------------------------
TYPEN = {
 "Text": (["text-plain", "text-x-generic", "x-office-document", "text-markdown", "text-x-readme", "application-msword", "application-rtf", "text-rtf", "text-richtext",
           "application-vnd.oasis.opendocument.text", "application-vnd.openxmlformats-officedocument.wordprocessingml.document", "text-x-log", "text-x-changelog"],
          r"(application-vnd\.(oasis\.opendocument\.text|ms-word|sun\.xml\.writer|openxmlformats-officedocument\.wordprocessingml)|application-(msword|x-abiword|vnd\.wordperfect)|text-x-(authors|copying|install|readme|log|nfo))"),
 "PDF": (["application-pdf", "application-x-pdf", "gnome-mime-application-pdf", "application-postscript", "application-epub+zip", "application-x-mobipocket-ebook"], None),
 "Bild": (["image-x-generic", "image-png", "image-jpeg", "image-svg+xml", "image-gif", "image-bmp", "image-tiff", "image-webp"], r"image-"),
 "Musik": (["audio-x-generic", "audio-mpeg", "audio-x-wav", "audio-flac", "audio-x-flac", "audio-ogg", "audio-mp4"], r"audio-"),
 "Video": (["video-x-generic", "video-mp4", "video-x-matroska", "video-webm", "video-quicktime", "video-x-msvideo"], r"video-"),
 "Archiv": (["application-x-archive", "application-zip", "application-x-tar", "application-gzip", "application-x-7z-compressed", "application-vnd.rar", "application-x-compressed-tar",
             "application-x-bzip", "application-x-xz", "application-zstd", "application-x-zstd-compressed-tar", "application-x-xz-compressed-tar", "application-x-bzip-compressed-tar"],
            r"application-(x-)?(.*(zip|compress|archive|lzma|lzip|lzop|lha|arj|ace|cpio|bzip|gzip|zstd|\brar|7z).*|x-tar.*|x-xz.*|vnd\.rar|x-rar|x-ar)$"),
 "Tabelle": (["x-office-spreadsheet", "text-csv", "application-vnd.ms-excel", "application-vnd.oasis.opendocument.spreadsheet",
              "application-vnd.openxmlformats-officedocument.spreadsheetml.sheet"], r"(application-vnd\..*(spreadsheet|excel|\.calc).*|text-(x-)?csv|application-x-(gnumeric|kspread))"),
 "Präsentation": (["x-office-presentation", "application-vnd.ms-powerpoint", "application-vnd.oasis.opendocument.presentation",
                   "application-vnd.openxmlformats-officedocument.presentationml.presentation"], r"application-vnd\..*(presentation|powerpoint|impress).*"),
 "Schrift": (["font-x-generic", "application-x-font-ttf", "application-x-font-otf", "font-ttf", "font-otf"], r"(font-|application-x-font-)"),
 "Webseite": (["text-html", "application-xhtml+xml", "application-x-mswinurl", "text-x-html"], None),
 "Abbild": (["application-x-cd-image", "application-x-iso", "application-x-raw-disk-image", "application-vnd.efi.iso", "application-x-virtualbox-vdi", "application-x-qemu-disk",
             "application-vnd.squashfs", "application-x-partition", "application-x-gnome-disk-image"], r"application-x-(virtualbox|vmware|qemu|cd-image|cue|iso).*"),
 "Paket": (["package-x-generic", "application-x-alpm-package", "application-x-xz-pkg", "application-x-pkg", "application-x-rpm", "application-x-deb", "application-vnd.debian.binary-package",
            "application-vnd.flatpak.ref", "application-vnd.flatpak", "application-vnd.flatpak.repo", "application-vnd.snap", "application-x-redhat-package-manager"], None),
 "Quelltext": (["text-x-csrc", "text-x-chdr", "text-x-c++src", "text-x-c++hdr", "text-x-python", "text-rust", "text-x-rust", "text-x-java", "text-x-go", "text-x-qml",
                "application-javascript", "application-json", "application-xml", "text-xml", "application-toml", "application-x-yaml", "text-x-yaml", "text-css", "text-x-cmake",
                "text-x-makefile", "text-x-patch", "text-x-typescript", "application-x-php", "text-x-php", "text-x-ruby", "application-x-ruby", "text-x-lua", "text-x-haskell",
                "text-x-kotlin", "text-x-csharp", "text-x-sql", "application-sql"], r"text-x-(.*src|.*hdr|objc.*|pascal|perl|tcl|scala|r|d|erlang|lisp|scheme|ocaml|vala|dart|swift|nim|zig|elixir|javascript)$"),
 "Skript": (["application-x-shellscript", "text-x-script", "text-x-sh", "application-x-executable-script", "application-x-desktop", "text-x-systemd-unit", "application-x-perl",
             "application-x-python-bytecode", "application-x-awk", "application-x-fishscript", "application-x-zsh"], None),
 "AppImage": (["application-vnd.appimage", "application-x-iso9660-appimage", "application-x-appimage"], None),
 "Unbekannt": (["unknown", "application-octet-stream", "application-x-zerosize", "none"], None),
}

# --- Embleme: Entwurf -> Namen ---------------------------------------------------------------------------
EMBLEMNAMEN = {
 "Verknüpfung": ["emblem-symbolic-link", "emblem-link", "emblem-symlink"],
 "Geschützt": ["emblem-locked", "emblem-readonly", "emblem-encrypted-locked", "emblem-unreadable"],
 "Geteilt": ["emblem-shared", "emblem-public"],
 "Favorit": ["emblem-favorite"],
 "Abgeglichen": ["emblem-success", "emblem-checked", "emblem-default", "emblem-mounted", "vcs-normal", "emblem-default-symbolic"],
 "Fehler": ["emblem-error", "emblem-unavailable", "vcs-conflicting"],
 "Wird abgeglichen": ["emblem-synchronizing", "emblem-synchronizing-symbolic", "vcs-update-required", "emblem-downloads"],
}
EMBLEME_MEHR = [  # Name, Farbe, Teile, weitere Namen
 ("emblem-important", "#D9A441", [("p", "M32 14v22"), ("d", (32, 48, 4.5))], ["emblem-warning", "emblem-important-symbolic", "vcs-locally-modified", "vcs-locally-modified-unstaged"]),
 ("emblem-information", "#5E81AC", [("p", "M32 28v20"), ("d", (32, 16, 4.5))], []),
 ("emblem-question", "#B48EAD", [("p", "M22 24a10 10 0 1 1 15 9c-4 2-5 4-5 8"), ("d", (32, 52, 4.5))], []),
 ("emblem-added", "#7FA56B", [("p", "M32 14v36M14 32h36")], ["vcs-added"]),
 ("emblem-remove", "#BF616A", [("p", "M14 32h36")], ["vcs-removed"]),
 ("emblem-pause", "#4C566A", [("p", "M24 16v32M40 16v32")], []),
 ("emblem-unlocked", "#7FA56B", [("p", SCHLOSS), ("p", "M22 28v-8a10 10 0 0 1 19-4")], ["emblem-encrypted-unlocked"]),
]
