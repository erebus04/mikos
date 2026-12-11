# MikOS-ISO testen

Anleitung für den Test des ISO in einer virtuellen Maschine und für die Schritte danach auf dem
Notebook. Stand: 09.12.2026.

**Checkliste zum Abhaken:** [Test-Protokoll anlegen](https://github.com/erebus04/mikos/issues/new?template=iso-test.md)
– der Link öffnet ein vorbereitetes Protokoll. Einmal auf „Create“ klicken, danach lassen sich
die Kästchen direkt anklicken; der Stand wird gespeichert und ist auch am Handy erreichbar.
Kästchen in einer Datei wie dieser zeigt GitHub nur an, anklicken lassen sie sich dort nicht –
deshalb liegt die Checkliste im Protokoll und nicht hier. Die Buchstaben A bis F hier und dort
gehören zusammen.

Bitte nicht zuerst auf einem Rechner mit Daten ausprobieren, sondern in der virtuellen Maschine.

## A. ISO holen

1. Seite öffnen: <https://github.com/erebus04/mikos-repo/releases/tag/iso>
2. Beide Teile (`…iso.part1`, `…iso.part2`) in denselben Ordner laden. GitHub nimmt je Datei
   höchstens 2 GiB an, deshalb ist das ISO geteilt.
3. Zusammensetzen und prüfen. Die Seite nennt die Befehle mit den aktuellen Dateinamen.

   Windows (Eingabeaufforderung im Download-Ordner):
   ```
   copy /b mikos-JJJJ.MM.TT-x86_64.iso.part1+mikos-JJJJ.MM.TT-x86_64.iso.part2 mikos-JJJJ.MM.TT-x86_64.iso
   certutil -hashfile mikos-JJJJ.MM.TT-x86_64.iso SHA256
   ```
   Linux:
   ```bash
   cat mikos-*.iso.part1 mikos-*.iso.part2 > mikos-JJJJ.MM.TT-x86_64.iso
   sha256sum -c mikos-*.iso.sha256
   ```

Erwartet: Die Prüfsumme stimmt mit der auf der Seite überein. Die Teile können danach weg.

## B. Virtuelle Maschine anlegen (VMware)

| Einstellung | Wert |
|---|---|
| Gastsystem | Linux, 64 Bit |
| Firmware | **UEFI**, Secure Boot **aus** |
| Arbeitsspeicher | mindestens 4 GB |
| Prozessor | mindestens 2 Kerne |
| Festplatte | 40 GB |
| Netzwerk | NAT (die Installation braucht das Internet) |
| CD-Laufwerk | das zusammengesetzte ISO, beim Start verbunden |

Erwartet: Die Maschine startet vom ISO.

## C. Live-System

1. Im Bootmenü den ersten Eintrag „MikOS“ starten.
2. Warten, bis die Arbeitsfläche erscheint.

Erwartet:

- Das Bootmenü nennt „MikOS“ und zeigt den Gipfel-Hintergrund.
- Die Arbeitsfläche erscheint im MikOS-Design (dunkle Leiste, Gipfel-Startknopf).
- Ein Fenster fragt: „MikOS installieren“ oder „Live-System ausprobieren“.
- Nirgends öffnet sich „CachyOS Hello“.

Bleibt das Fenster aus: auf der Arbeitsfläche liegt „MikOS installieren“, ebenso im Startmenü.

## D. Installation

1. „MikOS installieren“ wählen. Es dauert bis zu einer Minute, bis der Installer erscheint.
2. Sprache Deutsch, Tastatur, Zeitzone wie gewohnt. Mit der Wahl von „Deutsch“ wechselt auch
   die Leiste mit den Schritten unten im Fenster ins Deutsche (ab dem ISO, das nach dem
   10.12.2026 gebaut ist; davor blieb sie englisch).
3. Seite **Bootmanager**: Es steht nur Limine zur Wahl. Weiter.
4. Seite **Partitionen**: „Festplatte löschen“ wählen.
5. Seite **Pakete**: nichts ändern. Weiter.
6. Benutzer anlegen, Zusammenfassung prüfen, installieren.
7. Am Ende „Jetzt neu starten“ und das ISO aus dem CD-Laufwerk nehmen.

Erwartet:

- Der Installer heißt „MikOS“ und zeigt das Gipfel-Logo.
- Bei „Festplatte löschen“ steht als Dateisystem nur Btrfs zur Wahl.
- Es gibt keine Seite „Desktop“.
- Auf der Seite Pakete sind „MikOS“ und „KDE-Desktop“ fest angehakt.
- Während der Installation läuft die MikOS-Bilderfolge (fünf Seiten).
- Die Installation endet mit „Alles erledigt“.

Bricht der Installer ab oder startet er nicht: Im Live-System liegt das Protokoll unter
`~/cachy-install.log`.

## E. Installiertes System

Nach dem Neustart anmelden und ein Terminal öffnen.

```bash
mikos-info
cat /var/log/mikos-install.log
```

Erwartet:

- Limine-Menü mit dem Eintrag „MikOS“ und dunklem Gipfel-Hintergrund, danach das Gipfel-Startbild.
- Anmeldebildschirm SilentSDDM mit deutschen Hilfetexten.
- Arbeitsfläche im MikOS-Design: dunkle Leiste, Gipfel-Startknopf, Plastik-Fensterrahmen.
- Kein Fenster „CachyOS Hello“.
- Das Terminal begrüßt mit dem Gipfel-Logo und „OS: MikOS“.
- `mikos-info` zeigt unter „System“: Systemkennung MikOS, **genau einen** Bootmenü-Eintrag „MikOS“
  (kein zweiter Eintrag „CachyOS“) und „Snapshots im Bootmenü 5“.
- Info-Center: „MikOS“ mit Gipfel-Logo.
- OnlyOffice, Helium und FreeCAD stehen im Startmenü. Orca Slicer erscheint einige Minuten nach
  dem ersten Start; er wird im Hintergrund geladen.
- Drucken ist eingerichtet (seit 11.12.): `systemctl is-enabled cups.socket avahi-daemon` (oder
  `cups.service`) sagt „enabled“, `grep '^hosts:' /etc/nsswitch.conf` enthält `mdns4_minimal`; in
  Desktop Studio, Seite Drucker, ist die Karte „Drucken“ ohne Rot.

Dann die Probe, auf die es am meisten ankommt – ob Updates und Snapshots mit dem umbenannten
Eintrag zurechtkommen:

```bash
sudo pacman -Syu
sudo reboot
```

Erwartet nach dem Neustart:

- Das System startet normal und heißt weiter MikOS (`mikos-info`).
- Im Limine-Menü gibt es unter „MikOS“ Snapshot-Einträge.
- Es ist kein zweiter Eintrag „CachyOS“ entstanden.

## F. Notebook

Erst nach bestandenem Abschnitt E.

```bash
mikos-update        # bringt den aktuellen Stand; die Systemkennung wird MikOS
mikos-info          # Kontrolle
sudo mikos-apply    # benennt den Eintrag im Limine-Menü um
sudo reboot
```

`mikos-apply` legt vor der ersten Änderung am Bootmenü eine Sicherung an
(`limine.conf.vor-mikos` neben der `limine.conf`).

Erwartet:

- `mikos-update` läuft ohne Fehler durch und stellt die Paketquelle auf
  `github.com/erebus04/mikos-repo` um.
- Nach `mikos-update` zeigt `mikos-info` die Systemkennung MikOS; das Bootmenü ist noch unverändert.
- `sudo mikos-apply` meldet keine Warnung beim Schritt „Systemkennung und Bootmenü“.
- Nach dem Neustart: Limine-Eintrag „MikOS“, das System startet normal.

## Wenn etwas nicht stimmt

Im Protokoll beim betreffenden Punkt eine Zeile dazuschreiben oder ein Foto anhängen. Hilfreich
sind diese Ausgaben:

| Wo | Befehl |
|---|---|
| Live-System, Installer bricht ab | `cat ~/cachy-install.log` |
| Installiertes System | `mikos-info` |
| Einrichtung während der Installation | `cat /var/log/mikos-install.log` |
| Einrichtung beim ersten Start | `journalctl -b -u mikos-firstboot --no-pager` |
| Bootmenü | `sudo cat /boot/limine.conf` |

Bootmenü zurück auf den Stand vor der Umbenennung (nur Notebook, falls nötig). Die Sicherung liegt
neben der `limine.conf`, meist unter `/boot`:

```bash
sudo cp /boot/limine.conf.vor-mikos /boot/limine.conf
sudo /usr/lib/mikos/branding os     # stellt die Limine-Werkzeuge wieder auf den alten Eintragsnamen ein
```
