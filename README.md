<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="branding/mikos-wortmarke-dunkel.svg">
    <img src="branding/mikos-wortmarke-hell.svg" alt="MikOS" width="280">
  </picture>
</p>

<p align="center">
  <b>Eine eigene Distribution auf Basis von Arch Linux mit KDE Plasma</b><br>
  eigenes Design · Snapshots im Bootmenü · eigener Installer · die App MikOS Cockpit
</p>

<p align="center">
  <a href="https://github.com/erebus04/mikos-repo/releases/tag/iso"><b>ISO laden</b></a> ·
  <a href="iso/README.md">Installieren</a> ·
  <a href="apps/mikos-cockpit/README.md">MikOS Cockpit</a> ·
  <a href="docs/README.md">Dokumentation</a> ·
  <a href="docs/STAND.md">Stand</a>
</p>

<p align="center">
  <a href="https://github.com/erebus04/mikos/actions/workflows/pruefen.yml"><img src="https://github.com/erebus04/mikos/actions/workflows/pruefen.yml/badge.svg" alt="Prüfen"></a>
  <a href="https://github.com/erebus04/mikos-repo/actions/workflows/build.yml"><img src="https://github.com/erebus04/mikos-repo/actions/workflows/build.yml/badge.svg" alt="Pakete bauen"></a>
</p>

![Die Arbeitsfläche von MikOS mit geöffnetem MikOS Cockpit](docs/bilder/arbeitsflaeche.png)

## Auf einen Blick

- **Arch Linux darunter, unverändert.** Kernel, Plasma und alle Programme kommen aus den
  Paketquellen von Arch; aus dem AUR kommt nichts. MikOS legt acht eigene Pakete darüber und baut
  drei fremde Programme selbst, die Arch nicht hat.
- **Ein Design aus einem Guss.** Eigene Farbschemas (dunkel und hell), eigener Plasma-Stil, eigene
  Icons und Mauszeiger, eigener Anmeldebildschirm, Startbild und Bootmenü – alles mit dem
  Gipfel-Logo in Eisblau.
- **Snapshots, von denen man starten kann.** Btrfs mit Snapper; vor jedem Paketvorgang entsteht
  ein Snapshot, die letzten fünf stehen im Bootmenü.
- **Rettung im Bootmenü.** Startet MikOS nicht mehr, holt ein eigenes kleines Notfallsystem einen
  Snapshot zurück, repariert den Start oder sichert die Protokolle – ohne USB-Stick.
- **MikOS Cockpit.** Eine App für Aussehen, Software, Updates, Kernel, Geräte, Snapshots und
  Drucker – jede Änderung mit Rückfrage und Snapshot davor.
- **Geprüft, bevor es erscheint.** Pakete und ISO baut GitHub; in die Paketquelle und ins Release
  kommt nur, was installiert, gestartet und durchgeprüft wurde.

> [!NOTE]
> MikOS ist ein privates Projekt ohne Gewährleistung, auf Deutsch und für UEFI-Rechner mit
> x86-64. Die Pakete sind noch nicht signiert, Secure Boot wird noch nicht unterstützt. Es steht
> in keiner Verbindung zu Arch Linux oder KDE.

## Bilder

<table>
<tr>
<td width="50%"><img src="docs/bilder/sperrbild.png" alt="Anmeldebildschirm mit Uhr"><br><sub><b>Anmeldebildschirm</b> – Plasma Login Manager in den Farben von MikOS, erst die Uhr …</sub></td>
<td width="50%"><img src="docs/bilder/anmeldung.png" alt="Anmeldung"><br><sub>… dann die Anmeldung</sub></td>
</tr>
<tr>
<td><img src="docs/bilder/startmenue.png" alt="Leiste und Startmenü"><br><sub><b>Arbeitsfläche</b> – Leiste und Startmenü in der Fensterfarbe</sub></td>
<td><img src="docs/bilder/dateien.png" alt="Dolphin mit den Ordner-Icons von MikOS"><br><sub><b>Dateien</b> – eigene Icons für Ordner und Orte</sub></td>
</tr>
<tr>
<td><img src="docs/bilder/bootmenue.png" alt="Bootmenü mit Snapshots"><br><sub><b>Bootmenü</b> – beide Kernel und die Snapshots zur Wahl</sub></td>
<td><img src="docs/bilder/live-installer.png" alt="Installer im Live-System"><br><sub><b>Installer</b> – fragt nach Platte und Benutzer, läuft dann allein durch</sub></td>
</tr>
<tr>
<td><img src="docs/bilder/cockpit-aussehen.png" alt="MikOS Cockpit, Aussehen"><br><sub><b>MikOS Cockpit › Aussehen</b> – der Desktop auf einen Blick, verglichen mit den MikOS-Vorgaben</sub></td>
<td><img src="docs/bilder/cockpit-theme.png" alt="MikOS Cockpit, Theme"><br><sub><b>Theme</b> – hell oder dunkel, Akzentfarbe, eigene Themes</sub></td>
</tr>
<tr>
<td><img src="docs/bilder/hell-dateien.png" alt="Helle Darstellung: Dolphin"><br><sub><b>Hell</b> – ein Schalter stellt Farbschema, Icons und GTK-Programme um …</sub></td>
<td><img src="docs/bilder/hell-cockpit.png" alt="Helle Darstellung: MikOS Cockpit"><br><sub>… in MikOS Cockpit oder mit <code>mikos-cockpit --darstellung hell</code></sub></td>
</tr>
</table>

Alle Bilder stammen aus Probe-Installationen in QEMU, die GitHub ausführt – nichts ist
nachgestellt. Woher jedes einzelne kommt: [docs/bilder](docs/bilder/README.md).

## Installieren

1. Das ISO aus dem Release [`iso`](https://github.com/erebus04/mikos-repo/releases/tag/iso) laden
   und mit der Prüfsumme daneben vergleichen.
2. Auf einen USB-Stick schreiben, im BIOS Secure Boot ausschalten, vom Stick starten.
3. Im Live-System öffnet sich MikOS Cockpit auf der Seite „Installieren“: Platte (ganz, freier Bereich
   oder ein vorhandenes MikOS ersetzen und `/home` behalten), Benutzer, Tastatur, Zeitzone, auf Wunsch
   Verschlüsselung mit Wiederherstellungsschlüssel, Aussehen, Programme und eine zweite Platte; danach
   läuft er allein durch (15 bis 40 Minuten, rund 3 GB aus dem Netz).

**„Die ganze Platte“ löscht alles darauf**; „der freie Bereich“ lässt die übrigen Partitionen unberührt. Voraussetzungen, Schritte im
Einzelnen, Test in einer VM und bekannte Grenzen: [iso/README.md](iso/README.md). Zum Testen gibt
es eine [Checkliste zum Abhaken](https://github.com/erebus04/mikos/issues/new?template=iso-test.md).

## Was dabei ist

| Bereich | MikOS |
|---|---|
| Basis | Arch Linux, rollend; Kernel `linux`, dazu `linux-lts` als Reserve |
| Desktop | KDE Plasma (Wayland), Anmeldung über den Plasma Login Manager – ohne X-Server |
| Start | Limine als Bootmanager, Startbild mit dem Gipfel-Logo |
| Dateisystem | Btrfs mit Subvolumes, auf Wunsch verschlüsselt (LUKS2); Snapper, `snap-pac`, Snapshots im Bootmenü |
| Software | Helium (Browser) als Paket, OnlyOffice von Flathub beim ersten Start; alles Weitere (etwa FreeCAD und Orca Slicer) beim Installieren wählbar oder später über MikOS Cockpit › Software |
| Paketquellen | Arch Linux und `[mikos]`; multilib und Chaotic-AUR lassen sich in MikOS Cockpit zuschalten, die Quelle von Liquorix kommt mit dessen Kernel |
| Drucken | CUPS und ipp-usb – die meisten Drucker laufen ohne Treiber; MikOS Cockpit richtet sie ein |
| Sicherheit | Firewall (ufw) eingeschaltet, root gesperrt, Firmware-Updates über fwupd |
| Konsole | fish, Begrüßung mit fastfetch |
| Sprache | Deutsch, deutsche Tastatur, Zeitzone Europe/Berlin |

## MikOS Cockpit

<img src="docs/bilder/cockpit-system.png" alt="MikOS Cockpit: System, Kernel und Start" width="640">

| Reiter | Inhalt |
|---|---|
| **Start** | Überblick: System, Zustand, Updates, Firmware, Snapshots, Sicherung, Aufräumen, Firewall |
| **Aussehen** | Mein Desktop, Wallpaper, Layout, Theme (hell/dunkel, Akzentfarbe), Profile mit Dock-Automatik; die zweite Desktop-Umgebung Vela zum Ausprobieren |
| **Software** | Apps suchen, installieren, entfernen; Flatpaks und AppImages aus einer Datei, AppImages mit Quelle für Updates; Ersatz für Windows-Programme |
| **Fundstücke** | Projekte, die noch nicht fertig sind, zum Ausprobieren – Mailprogramme, CAD von Tangency Labs, die Programme von ArtCraft |
| **System** | Zustand (Platten, Dateisystem, Dienste, Sicherung), Kernel & Start, Geräte (Geräte-Check, Treiber, Akku, Ruhezustand), Updates (Pakete, Flatpak, Firmware; mit Update-Ampel), Paketquellen, Snapshots, Aufräumen, Umzug auf einen anderen Rechner |
| **Drucker** | Drucker suchen und einrichten |

**Strg+K** sucht über alle Seiten: „Wartezeit“ oder „Hintergrund“ tippen, Enter springt zur Einstellung.

Mehr dazu, auch zum Aufbau und zu den Grundsätzen für Eingriffe ins System:
[apps/mikos-cockpit](apps/mikos-cockpit/README.md).

## Im Betrieb

Updates kommen über MikOS Cockpit (Knopf „Updates“ in der Kopfzeile; ein Icon in der Taskleiste
meldet sie) oder im Terminal:

```bash
mikos-update          # System und MikOS-Pakete aktualisieren (wie sudo pacman -Syu)
mikos-info            # Stand des Systems: Fassungen, Design, Dienste – für die Fehlersuche
mikos-look            # das MikOS-Design wieder anwenden; Leisten bleiben, wie sie sind
mikos-look --layout   # dazu das MikOS-Standardlayout (ersetzt die vorhandenen Leisten)
sudo mikos-apply      # Systemeinstellungen von MikOS neu einrichten (selten nötig)
```

<details>
<summary><b>Wie es gebaut ist</b> – Startbild, Snapshots, Design, Anmeldebildschirm</summary>

**Vorgaben an einer Stelle.** Die verbindlichen Grundeinstellungen (Theme-Namen,
Fensterdekoration, Wallpaper, Anmeldebildschirm, Paketquelle) stehen in `branding/defaults.conf`,
installiert als `/usr/share/mikos/defaults.conf`. MikOS Cockpit und die Werkzeuge lesen sie dort;
die Regeln dazu stehen in [docs/VORGABEN.md](docs/VORGABEN.md).

**Startbild.** Plymouth zeigt das Gipfel-Logo. Damit der Bildschirm währenddessen nicht kurz
schwarz wird, lädt `mikos-apply` bei Intel- und AMD-Grafik den Grafiktreiber schon im Initramfs
(`/etc/mkinitcpio.conf.d/10-mikos-kms.conf`) und lässt Plymouth auf ihn warten (`UseSimpledrm=0`).
Rechner, auf denen nur der NVIDIA-Treiber läuft, bleiben unverändert.

**Snapshots.** `snap-pac` legt bei jedem Paketvorgang Snapshots an, `limine-snapper-sync` trägt
die letzten fünf ins Bootmenü ein (`MAX_SNAPSHOT_ENTRIES=5`, gesetzt von `mikos-apply`). Aus einem
Snapshot gestartet, läuft das System auf einer Schicht im Arbeitsspeicher; MikOS Cockpit ändert
in so einer Sitzung nichts am System und sagt das auf jeder Seite.

**Rettung.** `mikos-rettung` ist eine einzige Startdatei (Kernel `linux-lts`, Treiber, Textmenü, knapp 50 MB) auf der
Startpartition, mit dem Eintrag „MikOS Rettung“ im Bootmenü. Sie entsteht beim Paketbau, nicht auf dem Rechner, und hängt
nicht vom installierten System ab. Ein zurückgeholter Snapshot ersetzt `@`; der Stand davor bleibt als `@vor-rettung-<Datum>`
aufgehoben, bis man ihn bei der nächsten Rettung löschen lässt.

**Design.** Das Global Theme `org.mikos.desktop` setzt die Farbschemas MikOS Dunkel und MikOS
Hell, den Plasma-Stil MikOS (Leiste und Startmenü deckend in der Fensterfarbe), die Icons
`MikOS-Dark`/`MikOS-Light` und die Mauszeiger, Breeze als Anwendungsstil und Fensterdekoration
(beide folgen dem Farbschema, auch für GTK-Programme), dazu das Gipfel-Wallpaper und eine Leiste
unten mit dem Logo als Startknopf. Ein Startbild nach der Anmeldung gibt es nicht; der Desktop
erscheint direkt. Wie die Icons entstehen: [docs/SYMBOLE.md](docs/SYMBOLE.md).

**Anmeldebildschirm.** Der Plasma Login Manager von KDE (seit dem 18.12.2026; davor SDDM mit eigenem
Theme): Uhr, Anmeldung mit Benutzerbild, Auswahl von Sitzung und Tastaturbelegung, Bildschirmtastatur,
Standby, Neu starten, Herunterfahren. Er läuft unter Wayland wie der Desktop und zeigt Farben und
Wallpaper von MikOS; einen X-Server gibt es im System nicht mehr (für Programme, die nur X11 können,
bleibt XWayland). Den Hintergrund setzt MikOS Cockpit unter Wallpaper; Größe, Bildschirme und Tastatur
stellt das Modul „Anmeldebildschirm“ der Systemeinstellungen ein. Warum der Wechsel:
[docs/berichte/ANMELDUNG-2026-12-18.md](docs/berichte/ANMELDUNG-2026-12-18.md).

</details>

## Wie MikOS entsteht

```mermaid
flowchart LR
    A["<b>mikos</b><br>Quelltext"] -- "Prüfen" --> B["<b>mikos-repo</b><br>bauen und prüfen"]
    B --> C["Paketquelle<br><b>[mikos]</b>"]
    B -. "nur auf Anforderung" .-> D["<b>ISO</b>"]
    C --> E["Rechner<br><i>Update</i>"]
    D --> E
```

Dieses Repo enthält den Quelltext. Nach jeder Änderung läuft hier der Ablauf **Prüfen**
(shellcheck, Tests und clippy der App-Logik, die QML-Seiten, die Erzeuger für Icons und
Farbschemas); ist er grün, baut [mikos-repo](https://github.com/erebus04/mikos-repo) die Pakete,
installiert sie zur Probe und veröffentlicht sie erst dann. Das ISO entsteht nur auf Anforderung
und nur geprüft: Installation, Start, auch aus einem Snapshot und mit verschlüsselter Platte.

## Aufbau des Repos

| Ordner | Inhalt |
|---|---|
| [`apps/mikos-cockpit/`](apps/mikos-cockpit/README.md) | die App **MikOS Cockpit** (Rust, Kirigami) |
| `packages/` | die Bauanleitungen der sieben MikOS-Pakete: `mikos-settings` (Vorgaben, Werkzeuge, Startbild, Global Theme), `mikos-desktop` und `mikos-boot` (Meta-Pakete), `mikos-cockpit`, `mikos-stil`, `mikos-symbole`, `mikos-vela` |
| `branding/` | Logo, Farbschemas, Plasma-Stil, Icons und Mauszeiger (mit ihren Erzeugern), Wallpaper, Startbild, `defaults.conf` |
| `bin/` | die Werkzeuge `mikos-apply`, `mikos-look`, `mikos-info`, `mikos-update` |
| `system/` | Bausteine für die Installation: Einrichtung im Installer, beim ersten Start, beim ersten Anmelden |
| [`iso/`](iso/README.md) | Profil und Bauskript des ISO, der Installer `mikos-installieren` |
| [`docs/`](docs/README.md) | Stand, Vorgaben, Sicherheit, Lizenzen, Berichte, Bilder |
| `.github/` | der Ablauf „Prüfen“, die Checklisten für Tests |

## Dokumentation

| Dokument | Inhalt |
|---|---|
| [docs/STAND.md](docs/STAND.md) | wo das Projekt steht: was gilt, was geprüft ist, was offen ist |
| [docs/VORGABEN.md](docs/VORGABEN.md) | die Grundeinstellungen von MikOS und die Wortliste für Texte |
| [docs/SICHERHEIT.md](docs/SICHERHEIT.md) | wie MikOS Cockpit mit Systemrechten umgeht |
| [docs/LIZENZEN.md](docs/LIZENZEN.md) | was von wem stammt und unter welcher Lizenz |
| [iso/README.md](iso/README.md) | das ISO: bauen, testen, installieren |
| [alle Dokumente](docs/README.md) | Übersicht, auch der Berichte und der Geschichte |

## Lizenz und Quellen

MikOS steht unter der [GPL-3.0-or-later](LICENSE), die Wallpaper unter
[CC-BY-SA-4.0](LICENSES/CC-BY-SA-4.0.txt). Es baut auf [Arch Linux](https://archlinux.org) auf
und verwendet Breeze von [KDE](https://kde.org). Was im Einzelnen von wem stammt, unter welcher
Lizenz die verteilten Pakete und das ISO stehen und wo ihr Quelltext liegt:
[docs/LIZENZEN.md](docs/LIZENZEN.md).
