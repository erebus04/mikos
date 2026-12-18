# MikOS-ISO

Das Live- und Installationsmedium von MikOS auf Basis von Arch Linux. Es entsteht aus dem Profil
`releng` von archiso – dem Profil des offiziellen Arch-ISO – mit wenigen, geprüften Änderungen und
dem eigenen Installer `mikos-installieren`.

![Der Installer im Live-System](../docs/bilder/live-installer.png)

*Das Live-System des ISO vom 17.12.2026 in QEMU: Der Installer hat Platte und Angaben abgefragt und
wartet auf die Bestätigung.*

| Bereich | MikOS |
|---|---|
| Start | nur UEFI (in VMware: Firmware-Typ UEFI einstellen) |
| Live-System | KDE Plasma, Anmeldung ohne Passwort als `liveuser`; WLAN über das Netzwerk-Icon; Fenster mit Begrüßung und Icon „MikOS installieren“ |
| Platte | ganze Platte: EFI-Partition 2 GiB unter `/boot`, Rest Btrfs – auf Wunsch verschlüsselt (LUKS2; der Rechner fragt dann bei jedem Start nach dem Kennwort) |
| Btrfs | Subvolumes `@`, `@home`, `@root`, `@srv`, `@cache`, `@tmp`, `@log` wie bei CachyOS; Snapper für `@` |
| Bootmanager | Limine mit `limine-mkinitcpio-hook` und `limine-snapper-sync`: Eintrag „MikOS“ mit den Kerneln und den letzten 5 Snapshots |
| Kernel | `linux` (Standard) und `linux-lts` (Reserve); Liquorix später über MikOS Cockpit |
| Desktop | KDE Plasma (die Pakete von `plasma-meta` ohne Discover und ohne den Begrüßungsassistenten) mit Konsole, Dolphin, Kate, Ark, Spectacle, Gwenview, Okular u. a.; Anmeldung über den Plasma Login Manager (Wayland, ohne X-Server) |
| MikOS | `mikos-desktop`, `mikos-boot` (Design, Helium, FreeCAD, Flatpak, Drucken, MikOS Cockpit; OnlyOffice und Orca Slicer von Flathub beim ersten Start), danach `mikos-apply --anmeldung` |
| Hardware | `mikos-apply` richtet nach den Hardware-Regeln ein, was fehlt (Grafik, Ton, Bluetooth, Fingerabdruck …) |
| Sprache | Deutsch, Tastatur deutsch (ohne Tottasten), Zeitzone Europe/Berlin |
| Benutzer | einer, mit sudo (Gruppe wheel), Shell fish; root ist gesperrt |

## Bauen

Das ISO baut GitHub, aber nur auf Anforderung: unter *Actions → ISO bauen → Run workflow*
im Repo [mikos-repo](https://github.com/erebus04/mikos-repo). Das fertige ISO liegt
dort im Release [`iso`](https://github.com/erebus04/mikos-repo/releases/tag/iso), mit
Prüfsumme. Veröffentlicht wird es nur geprüft: Der Lauf installiert MikOS zuerst mit demselben
Installer auf ein Platten-Abbild und startet es (auch aus einem Snapshot und mit verschlüsselter
Platte), baut dann das ISO und prüft es in QEMU mit UEFI – Live-System, Installation aus dem
Live-System, erster Start. Die Einzelheiten stehen in der README von `mikos-repo`, Abschnitt „Das ISO“.

Das Live-System bringt nur die MikOS-Pakete für Aussehen und Cockpit mit (`iso/live-pakete.txt`).
Alles für die Platte holt der Installer wie alle anderen Pakete aus dem Netz, die MikOS-Pakete aus
der Paketquelle `x86_64`. Installiert wird also immer deren aktueller Stand.

Von Hand auf einem Arch-Rechner (rund 10 GB frei, 10 bis 30 Minuten):

```bash
git clone https://github.com/erebus04/mikos.git ~/MikOS
~/MikOS/iso/build.sh --prepare-only   # Probelauf: Profil erzeugen und prüfen
~/MikOS/iso/build.sh                  # ISO bauen, Ergebnis in ~/MikOS/iso/out/
```

## Testen auf einem echten Rechner (Notebook)

**Die Installation löscht die gewählte Platte vollständig** – auch ein Windows oder ein anderes
Linux darauf. Vorher sichern, was bleiben soll (`/home`, Dokumente, Schlüssel, Lesezeichen).

1. ISO auf einen USB-Stick schreiben (siehe unten) und im BIOS **Secure Boot ausschalten**.
2. Vom Stick starten (bei HP: Esc oder F9 beim Einschalten). Im Bootmenü „MikOS installieren
   (Live-System)“.
3. Es startet ohne Anmeldung die grafische Oberfläche (Benutzer `liveuser`, kein Passwort). Ein
   Fenster begrüßt und prüft das Netz. Ohne Netzwerkkabel: **WLAN über das Netzwerk-Icon unten
   rechts** verbinden, danach im Fenster die Eingabetaste drücken.
4. Auf „MikOS jetzt installieren?“ mit `j` antworten (oder später das Icon „MikOS installieren“
   auf dem Desktop). Der Installer fragt nach der Platte (Nummer), dem Rechnernamen, dem
   Benutzernamen, dem vollen Namen und dem Passwort und ob die Platte verschlüsselt werden soll;
   zum Löschen der Platte muss man **JA** eingeben. Danach läuft alles ohne weitere Fragen, je nach Leitung 15 bis 40 Minuten (es werden
   rund 3 GB geladen).
5. Am Ende fragt das Fenster nach dem Neustart: Stick abziehen, Eingabetaste.

Startet die Oberfläche nicht: Mit Strg+Alt+F2 auf eine Konsole wechseln, als `root` ohne Passwort
anmelden, WLAN mit `nmtui` verbinden und `mikos-installieren` starten.

## Testen in VMware

Neue virtuelle Maschine: ISO als CD-Laufwerk, Gastsystem „Linux, 64-Bit“, mindestens **4 GB**
Arbeitsspeicher, **2 Prozessorkerne**, **40 GB** Platte. **Firmware auf UEFI stellen**
(Einstellungen der VM → Optionen → Erweitert → Firmware-Typ UEFI; Secure Boot aus) – ohne UEFI
bricht der Installer mit einem Hinweis ab. Danach wie oben ab Schritt 2; vor dem Neustart das ISO
aus dem CD-Laufwerk nehmen.

Die Checkliste zum Abhaken ist die Issue-Vorlage
[„ISO-Test“](https://github.com/erebus04/mikos/issues/new?template=iso-test.md).

Wenn etwas nicht stimmt:

```bash
cat /var/log/mikos-installieren.log          # der Installer (im Live-System und danach im System)
cat /var/log/mikos-install.log               # mikos-apply während der Installation
journalctl -b -u mikos-firstboot --no-pager  # Einrichtung beim ersten Start
mikos-info
```

## Auf einen USB-Stick schreiben

```bash
lsblk                                       # den Stick heraussuchen, z. B. /dev/sdb
sudo dd if=mikos-JJJJ.MM.TT-x86_64.iso of=/dev/sdX bs=4M status=progress oflag=sync
```

`dd` überschreibt das angegebene Laufwerk ohne Rückfrage – den Namen vorher zweimal prüfen.
Auf einem echten Rechner prüfen: Startet er über UEFI? Steht die SSD hinter Intel VMD (RAID-Modus
im BIOS), sieht der Kernel sie trotzdem (Modul `vmd`).

## Nach der Installation

- **Erster Start:** `mikos-firstboot` holt im Hintergrund nach, was in der Installation nicht ging
  (Flatpak-Apps wie Orca Slicer, Abgleich der Snapshots im Bootmenü) und schaltet sich danach ab.
- **Erstes Anmelden:** `mikos-look` richtet einmalig GTK- und Flatpak-Programme auf das Design ein.
- **Updates:** Die Paketquelle `[mikos]` (`x86_64`) ist eingetragen. MikOS-Pakete kommen mit
  jedem gewöhnlichen Update (MikOS Cockpit › System › Updates, `mikos-update` oder `sudo pacman -Syu`).

## Aufbau

| Datei | Aufgabe |
|---|---|
| `build.sh` | Bauablauf: Voraussetzungen, Probe der Paketquelle, Profil erzeugen, `mkarchiso` |
| `lib/prepare-profile.sh` | Macht aus `releng` das MikOS-Profil: Name und Kennung, Titel im Bootmenü (MikOS statt Arch Linux), Startbild, Live-System |
| `overlay/airootfs/usr/local/bin/mikos-installieren` | Der Installer |
| `overlay/airootfs/etc/` | Begrüßung (`motd`), Rechnername, deutsche Tastatur im Live-System |
| `overlay/airootfs/root/.mikos-frage.sh` | Frage nach der Installation auf der ersten Konsole |
| `overlay/boot/splash-640x480.png` | Startbild des Bootmenüs (BIOS/syslinux) |
| `../system/installer-setup` | im Zielsystem: `mikos-apply --anmeldung`, erster Start, erstes Anmelden |
| `../system/firstboot`, `mikos-firstboot.service` | Einrichtung beim ersten Start |

## Wie der Installer vorgeht

1. Prüft UEFI, Netz und die MikOS-Paketquelle; fragt nach Platte und Angaben.
2. Partitionen und Btrfs-Subvolumes, eingehängt unter `/mnt` (EFI unter `/mnt/boot`).
3. `pacstrap` in drei Stufen: das Grundsystem ohne Kernel; dann `/etc/default/limine`
   (ESP `/boot`, Kernel-Zeile, BOOT_ORDER, `TARGET_OS_NAME="MikOS"`) und Snapper; dann
   `limine-mkinitcpio-hook` und `limine-install --fallback` (Limine in die EFI-Partition samt
   UEFI-Eintrag und Standardpfad); zuletzt Kernel, Plasma und MikOS – deren Hooks legen Initramfs
   und Einträge im Bootmenü an.
4. Benutzer, Dienste, `installer-setup` (darin `mikos-apply --anmeldung`: Hardware, Design, Plymouth,
   Anmeldebildschirm, Drucken, Snapshots im Bootmenü).
5. Prüft am Ende, dass `limine.conf` den Eintrag „MikOS“ mit `linux` und `linux-lts` hat und Limine
   auf dem Standardpfad liegt.

## Wenn archiso etwas ändert

`prepare-profile.sh` prüft jede Stelle, die es ändert. Passt eine nicht mehr (archiso hat das
Profil umgebaut), bricht der Bau mit einer Meldung ab, statt ein ISO mit „Arch Linux“ im Bootmenü
zu bauen. Ein altes ISO installiert irgendwann nicht mehr (veraltete Schlüssel und Mirrorlisten):
dann neu bauen.

## Installieren mit Oberfläche (seit dem ISO vom 17.12.2026, abends)

Nach dem Start des Live-Systems öffnet sich MikOS Cockpit auf dem Reiter **Installieren**: Platte wählen,
Benutzer anlegen, auf Wunsch verschlüsseln, bestätigen. Dahinter läuft derselbe Installer wie bisher
(`mikos-installieren`): ganze Platte, automatisch aufgeteilt. Wer lieber im Terminal installiert, nimmt das
Icon „MikOS installieren (Textmodus)“ auf dem Desktop.

![Nach der Installation: alle Schritte abgehakt](../docs/bilder/live-installiert.png)

## Bekannte Grenzen

- Nur UEFI und nur eine ganze Platte; kein Nebeneinander mit Windows oder einem anderen Linux.
- Secure Boot muss ausgeschaltet sein (steht auf der Warteliste).
- Sprache, Tastatur und Zeitzone sind fest auf Deutsch.
- Der Installer lädt alle Pakete aus dem Netz – ohne Netz keine Installation. Er installiert den
  Stand der Paketquellen zum Zeitpunkt der Installation, nicht den vom Tag des ISO.
- Das Live-System ist zum Installieren da: eine schlanke Plasma-Oberfläche mit MikOS Cockpit, ohne
  die Standardsoftware.
- Das ISO soll unter 2000 MiB bleiben: GitHub nimmt je Datei eines Release höchstens 2 GiB an,
  darüber legt der Bau es in Teilen ab, die man zusammensetzen muss. Das ISO vom 17.12.2026 hat
  1826 MiB; ab 1950 MiB warnt der Bau.
