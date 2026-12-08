# MikOS testen

Anleitung für den ersten Test auf einer bestehenden CachyOS-Installation
(KDE Plasma, Limine, Btrfs mit Snapper). Dauer: etwa 30–45 Minuten, davon
der größte Teil Wartezeit beim Bauen der Icons.

Stand: Die Pakete und Skripte wurden bisher nur auf Syntax geprüft, nicht
auf einem echten System gebaut. Fehler beim ersten Lauf sind also zu erwarten –
bitte die Ausgabe aufheben (siehe [Wenn etwas schiefgeht](#wenn-etwas-schiefgeht)).

## 0. Voraussetzungen prüfen

```bash
cat /etc/os-release | grep -E '^(NAME|ID)='     # sollte CachyOS zeigen
findmnt -no FSTYPE /                            # sollte btrfs zeigen
ls /boot/limine.conf /boot/EFI/limine 2>/dev/null   # Limine vorhanden?
sudo snapper -c root list | tail -3             # Snapper eingerichtet?
echo $XDG_CURRENT_DESKTOP                       # sollte KDE zeigen
```

- [ ] CachyOS, Btrfs, Limine, Snapper und Plasma sind vorhanden

Fehlt Limine oder Snapper, funktioniert der Rest trotzdem; nur der
Abschnitt [Snapshots im Bootmenü](#5-snapshots-im-bootmenü) entfällt dann.

## 1. Sicherung anlegen

```bash
sudo snapper -c root create -d "vor MikOS-Test"
sudo snapper -c root list | tail -2
```

- [ ] Snapshot „vor MikOS-Test“ steht in der Liste

Zusätzlich das aktuelle Leisten-Layout sichern (nur nötig, wenn später
`mikos-look --layout` getestet wird):

```bash
cp ~/.config/plasma-org.kde.plasma.desktop-appletsrc ~/plasma-layout-sicherung
```

## 2. Repo holen

Das Repo ist privat, der Rechner braucht daher einmalig einen Zugang zu GitHub.

```bash
# Schlüssel erzeugen (Eingabetaste für alle Fragen genügt)
ssh-keygen -t ed25519 -C "mikos-$(hostname)"
cat ~/.ssh/id_ed25519.pub
```

Die ausgegebene Zeile auf GitHub unter *Settings → SSH and GPG keys → New SSH key*
einfügen. Danach:

```bash
ssh -T git@github.com          # Begrüßung mit dem Benutzernamen = Zugang klappt
git clone git@github.com:erebus04/mikos.git ~/MikOS
```

- [ ] `~/MikOS` ist vorhanden

## 3. Pakete bauen und installieren

```bash
~/MikOS/bin/mikos-update 2>&1 | tee ~/mikos-update.log
```

Das Skript fragt nach dem sudo-Passwort, installiert die Bauwerkzeuge, baut
sechs Pakete und spielt sie ein. Am längsten dauert `mikos-icons`.

Erwartet am Ende: `==> Fertig.`

```bash
pacman -Qs mikos | grep '^local'      # sechs Pakete
pacman -Q onlyoffice-bin helium-browser-bin freecad flatpak kvantum
```

- [ ] Alle sechs Pakete sind installiert: `mikos-settings`, `mikos-desktop`,
      `mikos-theme-kde`, `mikos-theme-gtk`, `mikos-icons`, `mikos-sddm`
- [ ] OnlyOffice, Helium, FreeCAD, Flatpak und Kvantum sind installiert

Wahrscheinlichste Fehlerstellen: `mikos-theme-gtk` (Installationsskript von
Colloid läuft erstmals in einem Paketbau) und `mikos-icons`.

## 4. Design anwenden (ohne Neustart prüfbar)

```bash
mikos-look 2>&1 | tee ~/mikos-look.log
```

Die Leisten bleiben dabei, wie sie sind. Danach prüfen:

- [ ] Farben: dunkles Nord-Design, markierte Einträge und Schalter in Eisblau
- [ ] Fensterrahmen im Colloid-Stil
- [ ] Icons: Ordner in Eisblau (Dolphin öffnen)
- [ ] Wallpaper: Gipfel-Motiv
- [ ] Systemeinstellungen → Farben & Designs → Anwendungsstil zeigt „kvantum“
- [ ] Dolphin, Konsole und Systemeinstellungen neu öffnen: Bedienelemente
      sehen sauber aus (keine fehlenden Rahmen, lesbarer Text in Markierungen)
- [ ] FreeCAD starten: gleiches Aussehen wie die KDE-Programme
- [ ] Ein GTK-Programm starten (z. B. OnlyOffice oder Helium): dunkel

Auf Stellen achten, an denen Text schlecht lesbar ist – vor allem dunkle
Schrift auf Eisblau in Markierungen und Schaltflächen.

### Optional: Standardlayout und Startknopf

Ersetzt die vorhandenen Leisten durch die MikOS-Leiste:

```bash
mikos-look --layout
```

- [ ] Eine schwebende Leiste unten
- [ ] Gipfel-Logo als Startknopf

Zurück zum eigenen Layout:

```bash
kquitapp6 plasmashell
cp ~/plasma-layout-sicherung ~/.config/plasma-org.kde.plasma.desktop-appletsrc
kstart plasmashell
```

## 5. Systemeinstellungen anwenden

Dieser Schritt ändert das System: Plymouth-Theme (baut das Initramfs neu),
Snapshot-Anzahl im Bootmenü, Wechsel des Anmeldebildschirms auf SDDM und
Installation von Orca Slicer als Flatpak.

```bash
sudo mikos-apply 2>&1 | tee ~/mikos-apply.log
```

Auf Zeilen mit `WARNUNG` achten.

### Snapshots im Bootmenü

```bash
grep -H MAX_SNAPSHOT_ENTRIES /etc/limine-snapper-sync.conf /etc/default/limine 2>/dev/null
systemctl is-enabled limine-snapper-sync.service
```

- [ ] `MAX_SNAPSHOT_ENTRIES=5` ist gesetzt
- [ ] Der Dienst ist `enabled`

Meldet `mikos-apply` hier „Schlüssel nicht gefunden“, bitte den Inhalt der
Konfigurationsdatei schicken:

```bash
cat /etc/limine-snapper-sync.conf /etc/default/limine 2>/dev/null
```

### Orca Slicer

```bash
flatpak list --app | grep -i orca
```

- [ ] Orca Slicer ist installiert und startet im dunklen Design

## 6. Neustart

Vor dem Neustart den Rückweg merken (siehe unten), dann neu starten.

Beim Hochfahren prüfen:

- [ ] Limine-Menü: Es gibt einen Eintrag für Snapshots mit höchstens fünf Einträgen
- [ ] Startbildschirm (Plymouth): Gipfel-Logo mit drei pulsierenden Punkten
- [ ] Anmeldebildschirm: SilentSDDM mit Gipfel-Hintergrund, Datum auf Deutsch
- [ ] Anmeldung klappt, Tastaturlayout am Anmeldebildschirm stimmt
- [ ] Nach der Anmeldung kurz das Startbild mit Gipfel-Logo

Erscheint beim Start weiterhin das alte Bild oder nur Text, ist Plymouth nicht
im Initramfs eingebunden. Dann bitte schicken:

```bash
grep -E '^HOOKS' /etc/mkinitcpio.conf
cat /proc/cmdline
plymouth-set-default-theme
```

## 7. Update-Weg prüfen

```bash
mikos-update
```

- [ ] Läuft ohne Fehler durch und meldet, dass nichts zu tun ist bzw.
      installiert die Pakete erneut

## Wenn etwas schiefgeht

**Kein Anmeldebildschirm nach dem Neustart:** mit Strg+Alt+F3 auf eine
Textkonsole wechseln, anmelden und zurückstellen:

```bash
sudo systemctl disable sddm
sudo systemctl enable plasmalogin
sudo reboot
```

**System startet gar nicht:** im Limine-Menü den Snapshot „vor MikOS-Test“ wählen.

**Design gefällt nicht oder ist kaputt:** in den Systemeinstellungen unter
*Farben & Designs → Globales Design* wieder das vorherige Design wählen.

**Alles wieder entfernen:**

```bash
sudo pacman -Rns mikos-desktop mikos-settings mikos-theme-kde mikos-theme-gtk mikos-icons mikos-sddm
sudo sed -i '/^\[mikos\]/,+2d' /etc/pacman.conf
sudo rm -rf /var/lib/mikos /etc/xdg/Kvantum/kvantum.kvconfig
```

Die mitinstallierte Software (OnlyOffice, Helium, FreeCAD) bleibt dabei erhalten.

## Was ich zur Fehlersuche brauche

Die drei Protokolle aus dem Home-Ordner:

- `~/mikos-update.log`
- `~/mikos-look.log`
- `~/mikos-apply.log`

Dazu bei Darstellungsfehlern ein Bildschirmfoto und der Name des Programms.
