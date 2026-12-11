# MikOS

Eigene Distribution auf Basis von CachyOS mit KDE Plasma.

Dieses Repo enthält den Quelltext: Design, Werkzeuge, Paketbeschreibungen, ISO-Profil. Die fertig
gebauten Pakete liegen in der öffentlichen Paketquelle [mikos-repo](https://github.com/erebus04/mikos-repo);
GitHub baut sie automatisch, sobald sich hier oder in einem der Forks etwas ändert.
Stand, Entscheidungen und offene Punkte des Projekts: [docs/STAND.md](docs/STAND.md).

## Aufbau

| Ordner | Inhalt |
|---|---|
| `branding/` | Logo, Wortmarken, Plymouth-Theme, Farbschema, Wallpaper, Global Theme |
| `packages/mikos-settings/` | Branding, Plymouth-Theme, Global Theme, Werkzeuge `mikos-update`, `mikos-look`, `mikos-apply`, `mikos-info` |
| `packages/mikos-desktop/` | Meta-Paket mit Standardsoftware und Design |
| `packages/mikos-boot/` | Meta-Paket für Snapper und Snapshots im Limine-Bootmenü (nur mit Limine) |
| `packages/mikos-theme-kde/` | Colloid-Nord für Plasma und Kvantum (aus Fork `Colloid-kde`, Branch `mikos`) |
| `packages/mikos-theme-gtk/` | Colloid-Nord als GTK-Theme (aus Fork `Colloid-gtk-theme`, Branch `mikos`) |
| `packages/mikos-icons/` | Colloid-Icons und Mauszeiger (aus Fork `Colloid-icon-theme`, Branch `mikos`) |
| `packages/mikos-sddm/` | Anmeldebildschirm SilentSDDM mit MikOS-Preset (aus Fork `SilentSDDM`, Branch `mikos`) |
| `packages/mikos-vela/` | Vela, eine eigenständige Desktop-Umgebung, als zweite Sitzung neben Plasma (aus Fork `vela`, Stand `main`; die deutsche Übersetzung ist seit #377 im Original) – zum Testen; installieren über Desktop Studio, Seite Vela, siehe [docs/VELA-TEST.md](docs/VELA-TEST.md) |
| `packages/mikos-desktop-studio/` | Paket der App Desktop Studio |
| `apps/desktop-studio/` | Desktop Studio: die App für das Aussehen des Desktops (Rust, Kirigami), siehe [apps/desktop-studio/README.md](apps/desktop-studio/README.md) |
| `bin/` | Die Werkzeuge im Quelltext |
| `system/` | Bausteine für Installationen vom ISO: Einrichtung im Installer, beim ersten Start, beim ersten Anmelden |
| `iso/` | Bauskript und Profil für das MikOS-ISO, siehe [iso/README.md](iso/README.md) |

Anleitungen zum Testen:

- [docs/ISO-TEST.md](docs/ISO-TEST.md) – das ISO in einer virtuellen Maschine, danach das Notebook.
  Die Checkliste dazu lässt sich abhaken: [Test-Protokoll anlegen](https://github.com/erebus04/mikos/issues/new?template=iso-test.md).
- [docs/TESTEN.md](docs/TESTEN.md) – MikOS auf einem bestehenden CachyOS-Rechner einrichten.

Die verbindlichen Grundeinstellungen (Theme-Namen, Fensterdekoration, Wallpaper, Anmeldebildschirm)
stehen in `branding/defaults.conf`, installiert als `/usr/share/mikos/defaults.conf`. Desktop Studio
und die MikOS-Werkzeuge lesen sie dort; die Regeln dazu stehen in [docs/VORGABEN.md](docs/VORGABEN.md).

## Erste Einrichtung auf einem CachyOS-Rechner

In `/etc/pacman.conf` am Ende die Paketquelle eintragen:

```ini
[mikos]
SigLevel = Optional TrustAll
Server = https://github.com/erebus04/mikos-repo/releases/download/x86_64
```

```bash
sudo pacman -Syu mikos-desktop mikos-boot   # mikos-boot nur mit Limine
mikos-look                # Design für den eigenen Benutzer
sudo mikos-apply          # Plymouth, Snapshots im Bootmenü, Flatpak-Apps
sudo mikos-apply --sddm   # zusätzlich: Anmeldebildschirm auf SDDM umstellen
```

## Laufender Betrieb

```bash
mikos-update      # System und MikOS-Pakete aktualisieren (auch: sudo pacman -Syu)
sudo mikos-apply  # nur nötig, wenn sich Systemeinstellungen geändert haben
```

## Standardsoftware

OnlyOffice, Helium, FreeCAD und Flatpak kommen als Pakete; Orca Slicer als Flatpak von Flathub. Zum Drucken bringt MikOS CUPS, ipp-usb und die Druckereinstellungen von KDE mit – ohne Treiberpakete; die meisten Drucker brauchen keinen (Desktop Studio, Seite Drucker).

## Startbild

Plymouth zeigt das Gipfel-Logo. Damit der Bildschirm währenddessen nicht kurz schwarz wird,
lädt `mikos-apply` bei Intel- und AMD-Grafik den Grafiktreiber schon im Initramfs
(`/etc/mkinitcpio.conf.d/10-mikos-kms.conf`) und lässt Plymouth auf ihn warten
(`UseSimpledrm=0`). Rechner, auf denen nur der NVIDIA-Treiber läuft, bleiben unverändert.

## Snapshots

Btrfs mit Snapper, `snap-pac` legt bei jedem Paketvorgang Snapshots an,
`limine-snapper-sync` trägt die letzten fünf ins Limine-Bootmenü ein
(`MAX_SNAPSHOT_ENTRIES=5`, gesetzt von `mikos-apply`).

## Design

Das Global Theme `org.mikos.desktop` setzt Colloid in der Nord-Variante mit Eisblau-Akzent:
Farbschema, Plasma-Stil (Leiste und Startmenü deckend in der Fensterfarbe), Icons, Mauszeiger,
Kvantum als Anwendungsstil, Plastik als Fensterdekoration,
dazu das Gipfel-Wallpaper und eine Leiste unten mit dem Gipfel-Logo als Startknopf.
Ein Startbild nach der Anmeldung gibt es nicht; der Desktop erscheint direkt. `mikos-look` richtet zusätzlich GTK- und Flatpak-Programme ein.

```bash
mikos-look            # Design anwenden – Leisten bleiben, wie sie sind
mikos-look --layout   # zusätzlich das MikOS-Standardlayout (ersetzt die vorhandenen Leisten)
```

Die Anpassungen an den Themes liegen in den Forks jeweils auf dem Branch `mikos`;
der Standard-Branch bleibt unverändert, damit sich Neuerungen aus dem Original übernehmen lassen.
Das Farbschema „MikOS Nord“ (Breeze-basiert) bleibt als Rückfalloption installiert.

Der Anmeldebildschirm ist SDDM mit SilentSDDM (Preset `mikos`). `sudo mikos-apply --sddm`
stellt vom Plasma Login Manager auf SDDM um; wirksam wird das nach einem Neustart.
Ohne installierten X-Server läuft SDDM dabei unter Wayland.

## Lizenz und Quellen

MikOS steht unter der [GPL-3.0-or-later](LICENSE), das Wallpaper „MikOS Gipfel“ unter
[CC-BY-SA-4.0](LICENSES/CC-BY-SA-4.0.txt). Es baut auf [CachyOS](https://cachyos.org) und damit auf
[Arch Linux](https://archlinux.org) auf und verwendet die Themes
[Colloid](https://github.com/vinceliuice) von vinceliuice und
[SilentSDDM](https://github.com/uiriansan/SilentSDDM) von uiriansan in eigenen Fassungen. MikOS
ist ein privates Projekt und steht in keiner Verbindung zu diesen Projekten.

Was im Einzelnen von wem stammt, unter welcher Lizenz die verteilten Pakete und das ISO stehen
und wo ihr Quelltext liegt: [docs/LIZENZEN.md](docs/LIZENZEN.md).
