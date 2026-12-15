# MikOS

Eigene Distribution auf Basis von **Arch Linux** mit KDE Plasma: eigenes Design, Limine als
Bootmenü mit Snapshots, eigener Installer und die App **MikOS Cockpit**.

Dieses Repo enthält den Quelltext: Design, Werkzeuge, die App, Paketbeschreibungen, ISO-Profil. Die
fertigen Pakete und das ISO liegen in [mikos-repo](https://github.com/erebus04/mikos-repo); GitHub
baut die Pakete automatisch, sobald sich hier oder in einem der Forks etwas ändert, das ISO nur
auf Anforderung. Stand, Entscheidungen und offene Punkte: [docs/STAND.md](docs/STAND.md).

(Bis Dezember 2026 baute MikOS auf CachyOS auf; diese Fassung ist entfallen und steht nur noch in
der Git-Geschichte.)

## Aufbau

| Ordner | Inhalt |
|---|---|
| `apps/desktop-studio/` | **MikOS Cockpit** (Befehl `mikos-cockpit`; Rust, Kirigami): Aussehen, Software samt AppImages, System, Drucker, Vela – siehe [apps/desktop-studio/README.md](apps/desktop-studio/README.md) |
| `packages/mikos-cockpit/` | Paket der App |
| `packages/mikos-settings/` | Branding, Plymouth-Theme, Global Theme, Werkzeuge `mikos-update`, `mikos-look`, `mikos-apply`, `mikos-info`, fish mit fastfetch |
| `packages/mikos-desktop/` | Meta-Paket: Plasma (ohne Discover), Design, Standardsoftware, Drucken, Firewall |
| `packages/mikos-boot/` | Meta-Paket für Snapper und Snapshots im Bootmenü (Limine) |
| `packages/mikos-stil/` | Plasma-Stil „MikOS“: Leiste, Startmenü und Kurzinfos deckend in der Fensterfarbe (Flächen aus Breeze, folgt dem Farbschema) |
| `packages/mikos-sddm/` | Anmeldebildschirm: eigenes SDDM-Theme „mikos“ aus `branding/sddm/mikos` |
| `packages/mikos-vela/` | Vela, eine eigenständige Desktop-Umgebung, als zweite Sitzung neben Plasma (aus Fork `vela`, Stand `main`) – zum Testen; installieren über MikOS Cockpit |
| `branding/` | Logo, Wortmarken, Plymouth-Theme, Farbschema, Wallpaper, Global Theme, `defaults.conf` |
| `bin/` | Die Werkzeuge im Quelltext |
| `system/` | Bausteine für die Installation: Einrichtung im Installer, beim ersten Start, beim ersten Anmelden |
| `iso/` | Bauskript, Profil und Installer des MikOS-ISO, siehe [iso/README.md](iso/README.md) |
| `docs/` | Stand, Sicherheit, Lizenzen, Vorgaben, Testanleitungen |

Die verbindlichen Grundeinstellungen (Theme-Namen, Fensterdekoration, Wallpaper, Anmeldebildschirm,
Paketquelle) stehen in `branding/defaults.conf`, installiert als `/usr/share/mikos/defaults.conf`.
MikOS Cockpit und die Werkzeuge lesen sie dort; die Regeln dazu stehen in
[docs/VORGABEN.md](docs/VORGABEN.md).

## Installieren und testen

Das ISO aus dem Release [`iso`](https://github.com/erebus04/mikos-repo/releases/tag/iso) auf einen
Stick schreiben und davon starten; `iso/README.md` beschreibt den Ablauf. Checkliste zum Abhaken:
[Test-Protokoll anlegen](https://github.com/erebus04/mikos/issues/new?template=iso-test.md).

## Laufender Betrieb

Aktualisieren über MikOS Cockpit (Knopf „Aktualisierungen“ in der Kopfzeile) oder im Terminal:

```bash
mikos-update      # System und MikOS-Pakete aktualisieren (auch: sudo pacman -Syu)
sudo mikos-apply  # nur nötig, wenn sich Systemeinstellungen geändert haben
```

## Standardsoftware

Helium (Browser) und FreeCAD kommen als Pakete, OnlyOffice und Orca Slicer beim ersten Start von
Flathub. Weitere Software: MikOS Cockpit › Software – Pakete von Arch, Flatpaks von Flathub und
AppImages mit Quelle für Updates. Aus dem AUR kommt nichts; Chaotic-AUR und multilib lassen sich
in Cockpit zuschalten. Zum Drucken bringt MikOS CUPS, ipp-usb und die Druckereinstellungen von KDE
mit – ohne Treiberpakete; die meisten Drucker brauchen keine, und Cockpit (Seite Drucker) zeigt,
wenn doch. Die Firewall (ufw) ist eingeschaltet.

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

Das Global Theme `org.mikos.desktop` setzt das eigene Design mit Eisblau-Akzent: die Farbschemas
MikOS Dunkel und MikOS Hell, den Plasma-Stil MikOS (Leiste und Startmenü deckend in der Fensterfarbe),
eigene Symbole und Mauszeiger, Breeze als Anwendungsstil und Fensterdekoration (beide folgen dem Farbschema),
dazu das Gipfel-Wallpaper und eine Leiste unten mit dem Gipfel-Logo als Startknopf.
Ein Startbild nach der Anmeldung gibt es nicht; der Desktop erscheint direkt. `mikos-look` richtet zusätzlich GTK- und Flatpak-Programme ein.

```bash
mikos-look            # Design anwenden – Leisten bleiben, wie sie sind
mikos-look --layout   # zusätzlich das MikOS-Standardlayout (ersetzt die vorhandenen Leisten)
```

Die Anpassungen an den Themes liegen in den Forks jeweils auf dem Branch `mikos`;
der Standard-Branch bleibt unverändert, damit sich Neuerungen aus dem Original übernehmen lassen.
Das Farbschema „MikOS Nord“ (Breeze-basiert) bleibt als Rückfalloption installiert.

Der Anmeldebildschirm ist SDDM mit dem eigenen Theme „mikos“ (`branding/sddm/mikos`): Sperrbild mit Uhr,
Anmeldung mit Benutzerbild, Auswahl von Sitzung und Tastaturbelegung, Bildschirmtastatur, Ein/Aus. `sudo mikos-apply --sddm`
stellt vom Plasma Login Manager auf SDDM um; wirksam wird das nach einem Neustart.
Ohne installierten X-Server läuft SDDM dabei unter Wayland.

## Lizenz und Quellen

MikOS steht unter der [GPL-3.0-or-later](LICENSE), das Wallpaper „MikOS Gipfel“ unter
[CC-BY-SA-4.0](LICENSES/CC-BY-SA-4.0.txt). Es baut auf
[Arch Linux](https://archlinux.org) auf und verwendet Breeze von [KDE](https://kde.org) (auch für GTK-Programme). Der
Anmeldebildschirm war bis Dezember 2026 eine Fassung von [SilentSDDM](https://github.com/uiriansan/SilentSDDM) (uiriansan). MikOS
ist ein privates Projekt und steht in keiner Verbindung zu diesen Projekten.

Was im Einzelnen von wem stammt, unter welcher Lizenz die verteilten Pakete und das ISO stehen
und wo ihr Quelltext liegt: [docs/LIZENZEN.md](docs/LIZENZEN.md).
