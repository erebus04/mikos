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
| Platte | ganze Platte, der größte freie Bereich (etwa neben Windows) oder ein vorhandenes MikOS ersetzen und `/home` behalten (davor ein Snapshot von `@home`); jeweils eigene EFI-Partition 2 GiB unter `/boot`, Rest Btrfs – auf Wunsch verschlüsselt (LUKS2; Kennwort bei jedem Start), mit Wiederherstellungsschlüssel |
| Zweite Platte | auf Wunsch: als `/home`, als Datenplatte (`/daten`) oder mit ihren Daten unverändert eingebunden (NTFS, ext4, Btrfs, XFS, exFAT, FAT) |
| Andere Systeme | Windows kommt ins Bootmenü, auch von einer anderen Platte |
| Btrfs | Subvolumes `@`, `@home`, `@root`, `@srv`, `@cache`, `@tmp`, `@log` wie bei CachyOS; Snapper für `@` |
| Bootmanager | Limine mit `limine-mkinitcpio-hook` und `limine-snapper-sync`: Eintrag „MikOS“ mit den Kerneln und den letzten 5 Snapshots |
| Kernel | `linux` (Standard) und `linux-lts` (Reserve); Liquorix später über MikOS Cockpit |
| Desktop | KDE Plasma (die Pakete von `plasma-meta` ohne Discover und ohne den Begrüßungsassistenten) mit Konsole, Dolphin, Kate, Ark, Spectacle, Gwenview, Okular u. a.; Anmeldung über den Plasma Login Manager (Wayland, ohne X-Server) |
| MikOS | `mikos-desktop`, `mikos-boot` (Design, Helium, FreeCAD, Flatpak, Drucken, MikOS Cockpit; OnlyOffice und Orca Slicer von Flathub beim ersten Start), danach `mikos-apply --anmeldung` |
| Hardware | `mikos-apply` richtet nach den Hardware-Regeln ein, was fehlt (Grafik, Ton, Bluetooth, Fingerabdruck …) |
| Sprache | Deutsch; Tastatur (Deutschland, Österreich, Schweiz) und Zeitzone wählbar – Vorgabe: deutsch ohne Tottasten, Europe/Berlin |
| Dazu | Programme aus der Empfehlungsliste der Seite Software und das Aussehen (hell/dunkel, Farbton, Icons, Wallpaper) gleich beim Installieren |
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

**Mit „Die ganze Platte“ löscht die Installation alles darauf** – auch ein Windows oder ein anderes
Linux. „Den freien Bereich“ lässt die übrigen Partitionen unberührt, „MikOS neu installieren“ behält
`/home`. Trotzdem vorher sichern, was bleiben soll (Dokumente, Schlüssel, Lesezeichen).

1. ISO auf einen USB-Stick schreiben (siehe unten) und im BIOS **Secure Boot ausschalten**.
2. Vom Stick starten (bei HP: Esc oder F9 beim Einschalten). Im Bootmenü „MikOS installieren
   (Live-System)“.
3. Es startet ohne Anmeldung die grafische Oberfläche (Benutzer `liveuser`, kein Passwort). Ein
   Fenster begrüßt und prüft das Netz. Ohne Netzwerkkabel: **WLAN über das Netzwerk-Icon unten
   rechts** verbinden, danach im Fenster die Eingabetaste drücken.
4. MikOS Cockpit öffnet sich auf der Seite **Installieren**. Oben steht, ob der Rechner bereit ist
   (UEFI, Secure Boot, Netz, Netzteil, Arbeitsspeicher). Dann: Platte und Art wählen (ganz, freier Bereich
   oder MikOS ersetzen), auf Wunsch eine zweite Platte, Aussehen und Programme; Name, Benutzer, Passwort,
   Tastatur und Zeitzone; auf Wunsch verschlüsseln; bestätigen, „MikOS installieren“. Danach läuft alles
   ohne weitere Fragen, je nach Leitung 15 bis 40 Minuten (es werden rund 3 GB geladen).
5. Mit Verschlüsselung zeigt die Seite am Ende den **Wiederherstellungsschlüssel** (auch als QR-Code):
   aufschreiben oder abfotografieren. Dann „Neu starten“ und den Stick abziehen.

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

1. Prüft, ob der Rechner bereit ist (`--vorab`: UEFI, Secure Boot, Netz und MikOS-Paketquelle, Strom,
   Arbeitsspeicher; dazu SMART der Platte); fragt nach Platte, Art und Angaben.
2. Partitionen und Btrfs-Subvolumes, eingehängt unter `/mnt` (EFI unter `/mnt/boot`). „Ganz“: neue
   Partitionstabelle; „frei“: zwei neue Partitionen im größten freien Bereich; „behalten“: vorher prüfen
   (Kennwort, `@home`, Benutzer), dann Snapshot von `@home`, die übrigen Subvolumes neu. Erst danach steht im
   Protokoll „Ab hier wird die Platte verändert.“ Verschlüsselt: auf Wunsch ein Wiederherstellungsschlüssel
   (`systemd-cryptenroll --recovery-key`), geprüft und nur in eine Datei für die Anzeige geschrieben.
3. `pacstrap` in drei Stufen: das Grundsystem ohne Kernel; dann `/etc/default/limine`
   (ESP `/boot`, Kernel-Zeile, BOOT_ORDER, `TARGET_OS_NAME="MikOS"`) und Snapper; dann
   `limine-mkinitcpio-hook` und `limine-install --fallback` (Limine in die EFI-Partition samt
   UEFI-Eintrag und Standardpfad); zuletzt Kernel, Plasma und MikOS – deren Hooks legen Initramfs
   und Einträge im Bootmenü an.
4. Benutzer, Dienste, `installer-setup` (darin `mikos-apply --anmeldung`: Hardware, Design, Plymouth,
   Anmeldebildschirm, Drucken, Snapshots im Bootmenü).
5. Zusätzliche Programme (Pakete gleich, Flatpaks beim ersten Start), das gewählte Aussehen (setzt
   `mikos-look` beim ersten Anmelden), Windows ins Bootmenü (über die Kennung seiner EFI-Partition).
6. Prüft am Ende, dass `limine.conf` den Eintrag „MikOS“ mit `linux` und `linux-lts` hat, Limine
   auf dem Standardpfad liegt, Tastatur und Zeitzone eingetragen sind und – wenn gewählt – der
   Wiederherstellungsschlüssel im Kopf der Platte steht.

## Wenn archiso etwas ändert

`prepare-profile.sh` prüft jede Stelle, die es ändert. Passt eine nicht mehr (archiso hat das
Profil umgebaut), bricht der Bau mit einer Meldung ab, statt ein ISO mit „Arch Linux“ im Bootmenü
zu bauen. Ein altes ISO installiert irgendwann nicht mehr (veraltete Schlüssel und Mirrorlisten):
dann neu bauen.

## Installieren mit Oberfläche (seit dem ISO vom 17.12.2026, abends)

Nach dem Start des Live-Systems öffnet sich MikOS Cockpit auf dem Reiter **Installieren**. Dahinter läuft
der Installer `mikos-installieren`; die Seite reicht ihm die Angaben. Seit MikOS Cockpit 0.44 (ab dem ISO
nach dem 20.12.2026): Prüfung „bereit?“, freier Bereich und „Dateien behalten“, Tastatur und Zeitzone,
Wiederherstellungsschlüssel mit QR-Code, Aussehen, Programme, zweite Platte. Scheitert etwas, nennt die
Seite den Grund in einem Satz, sagt, ob die Platte schon verändert war, und bietet „Protokoll speichern“ und
„Nochmal versuchen“. Wer lieber im Terminal installiert, nimmt das Icon „MikOS installieren (Textmodus)“;
dort fragt der Installer nach Art, Tastatur, Zeitzone und Schlüssel (zweite Platte, Programme und Aussehen
nur über die Seite oder `--antworten`).

![Nach der Installation: alle Schritte abgehakt](../docs/bilder/live-installiert.png)

## Bekannte Grenzen

- Nur UEFI. Neben Windows nur in einem freien Bereich – eine Partition verkleinert der Installer nicht
  (dafür ist im Live-System die Partitionsverwaltung von KDE dabei; bei BitLocker erst in Windows).
- Secure Boot muss ausgeschaltet sein (steht auf der Warteliste).
- Die Sprache ist Deutsch.
- Der Installer lädt alle Pakete aus dem Netz – ohne Netz keine Installation. Er installiert den
  Stand der Paketquellen zum Zeitpunkt der Installation, nicht den vom Tag des ISO.
- Das Live-System ist zum Installieren da: eine schlanke Plasma-Oberfläche mit MikOS Cockpit, ohne
  die Standardsoftware.
- Das ISO soll unter 2000 MiB bleiben: GitHub nimmt je Datei eines Release höchstens 2 GiB an,
  darüber legt der Bau es in Teilen ab, die man zusammensetzen muss. Das ISO vom 17.12.2026 hat
  1826 MiB; ab 1950 MiB warnt der Bau.
