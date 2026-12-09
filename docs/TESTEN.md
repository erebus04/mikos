# MikOS testen

Anleitung für den ersten Test auf einer bestehenden **CachyOS**-Installation mit
KDE Plasma. Dauer: etwa 30–45 Minuten, davon der größte Teil Wartezeit beim Bauen.

**Stand der Prüfung.** Vorab geprüft sind: die Syntax aller Skripte, der Bau des
GTK-Themes und die Installation des Icon-Themes (beide als echter Probelauf), die
Paketierung von Design, Plasma-Theme und Anmeldebildschirm. Nicht prüfbar waren
bisher: der Paketbau mit `makepkg`, alles, was eine laufende Plasma-Sitzung
braucht, Plymouth, Limine und SDDM. Dort sind Fehler beim ersten Lauf möglich –
bitte die Protokolle aufheben (siehe [Was ich zur Fehlersuche brauche](#was-ich-zur-fehlersuche-brauche)).

Die Schritte sind so geordnet, dass das Risiko steigt: erst bauen, dann das
Design (jederzeit rückgängig), dann Systemeinstellungen, zuletzt der
Anmeldebildschirm.

## 0. Voraussetzungen prüfen

```bash
grep -E '^(NAME|ID)=' /etc/os-release           # muss CachyOS zeigen
echo $XDG_CURRENT_DESKTOP                       # sollte KDE zeigen
findmnt -no FSTYPE /                            # btrfs?
command -v limine limine-mkinitcpio             # Limine als Bootmanager?
sudo snapper -c root list | tail -3             # Snapper eingerichtet?
pacman -Q plymouth sddm plasma-login-manager xorg-server 2>&1
```

- [ ] Es ist CachyOS mit KDE Plasma

Auf EndeavourOS oder reinem Arch bricht `mikos-update` gleich am Anfang mit
einer klaren Meldung ab, weil OnlyOffice, Helium und die Limine-Werkzeuge aus
den CachyOS-Paketquellen kommen.

Ohne Limine funktioniert alles außer den Snapshots im Bootmenü; das Paket
`mikos-boot` wird dann automatisch ausgelassen.

Die Ausgabe der letzten Zeile bitte notieren – sie zeigt, welcher
Anmeldebildschirm aktiv ist und ob ein X-Server installiert ist (wichtig für
Schritt 6).

## 1. Sicherung anlegen

```bash
sudo snapper -c root create -d "vor MikOS-Test"
cp ~/.config/plasma-org.kde.plasma.desktop-appletsrc ~/plasma-layout-sicherung
```

- [ ] Snapshot „vor MikOS-Test“ steht in `sudo snapper -c root list`

## 2. Paketquelle

Die MikOS-Pakete kommen fertig gebaut aus der öffentlichen Paketquelle
[mikos-repo](https://github.com/erebus04/mikos-repo). Ein Zugang zu GitHub oder ein Klon des
Repos ist dafür nicht nötig.

Auf einem Rechner, der noch kein MikOS-Paket hat, in `/etc/pacman.conf` am Ende eintragen:

```ini
[mikos]
SigLevel = Optional TrustAll
Server = https://github.com/erebus04/mikos-repo/releases/download/x86_64
```

- [ ] `pacman -Sl mikos` listet nach `sudo pacman -Sy` sieben Pakete

Auf einem Rechner, der die Pakete bisher selbst gebaut hat, stellt `mikos-update` den
Eintrag um.

## 3. Pakete installieren

```bash
sudo pacman -Syu mikos-desktop mikos-boot 2>&1 | tee ~/mikos-update.log   # erstes Mal
mikos-update 2>&1 | tee ~/mikos-update.log                                # danach
```

Was `mikos-update` dabei tut:

1. Prüfung, ob die CachyOS-Paketquellen vorhanden sind.
2. Eintrag der Paketquelle `[mikos]` prüfen und bei Bedarf umstellen.
3. Von Hand installierte Theme-Dateien an denselben Stellen (zum Beispiel durch
   `colloid-nord-setup.sh`) werden nach `/var/lib/mikos/backup-…` verschoben,
   sonst würde pacman die Installation verweigern. Das Skript nennt jede
   verschobene Datei.
4. `pacman -Syu`: ein **vollständiges Systemupdate** plus die MikOS-Pakete.
   pacman fragt vor der Installation nach.

Erwartet am Ende: `==> Fertig` mit den nächsten Schritten.

```bash
pacman -Qq | grep '^mikos-'
pacman -Q onlyoffice-bin helium-browser-bin freecad flatpak kvantum
```

- [ ] Installiert sind `mikos-settings`, `mikos-desktop`, `mikos-theme-kde`,
      `mikos-theme-gtk`, `mikos-icons`, `mikos-sddm` und (mit Limine) `mikos-boot`
- [ ] OnlyOffice, Helium, FreeCAD, Flatpak und Kvantum sind installiert

Hinweis: Schon mit diesem Schritt liegt das SilentSDDM-Theme samt Konfiguration
im System. Läuft auf dem Rechner bereits SDDM, zeigt der Anmeldebildschirm ab
dem nächsten Neustart das MikOS-Preset.

## 4. Design anwenden

Ändert nur Einstellungen des eigenen Benutzers und ist ohne Neustart prüfbar.

```bash
mikos-look 2>&1 | tee ~/mikos-look.log
```

Ältere Colloid-Kopien im Benutzerprofil (aus `colloid-nord-setup.sh`) haben
Vorrang vor den Paketen und würden die neuen Farben überdecken. `mikos-look`
verschiebt sie deshalb nach `~/.local/share/mikos/backup-…` und nennt jede Datei.
Die Leisten bleiben, wie sie sind.

Danach Dolphin, Konsole und Systemeinstellungen neu öffnen und prüfen:

- [ ] Farben: dunkles Nord-Design; Markierungen, Schalter und Fokusrahmen in Eisblau
- [ ] Text in markierten Einträgen ist gut lesbar (dunkle Schrift auf Eisblau)
- [ ] Fensterrahmen: Plastik
- [ ] Leiste und Startmenü haben dieselbe Farbe wie der Fensterhintergrund, Schrift und Icons gut lesbar
- [ ] Ordner in Dolphin sind eisblau
- [ ] Startknopf in der Leiste zeigt das Gipfel-Logo in Eisblau
- [ ] Wallpaper: Gipfel-Motiv
- [ ] Systemeinstellungen → Farben & Designs → Anwendungsstil zeigt „kvantum“
- [ ] Bedienelemente sehen sauber aus: Schaltflächen, Auswahllisten, Reiter,
      Bildlaufleisten, Kontextmenüs
- [ ] FreeCAD sieht aus wie die KDE-Programme
- [ ] Ein GTK-Programm (z. B. Helium) ist dunkel

### Optional: Standardlayout

Ersetzt die vorhandenen Leisten durch die MikOS-Leiste:

```bash
mikos-look --layout
```

- [ ] Eine schwebende Leiste unten, Startknopf mit dem Gipfel-Logo in Eisblau

Zurück zum eigenen Layout:

```bash
systemctl --user stop plasma-plasmashell.service
cp ~/plasma-layout-sicherung ~/.config/plasma-org.kde.plasma.desktop-appletsrc
systemctl --user start plasma-plasmashell.service
```

## 5. Systemeinstellungen anwenden

Ändert das System: Design-Standard für neue Benutzer, Snapshot-Anzahl im
Bootmenü, Plymouth-Theme (baut das Initramfs neu) und Orca Slicer als Flatpak.
Der Anmeldebildschirm bleibt hier noch unverändert.

```bash
sudo mikos-apply 2>&1 | tee ~/mikos-apply.log
```

Am Ende steht eine Zusammenfassung. Jeder Abschnitt läuft unabhängig; ein
Fehler in einem bricht die anderen nicht ab.

- [ ] Zusammenfassung: „Alles angewendet, keine Warnungen“ – oder die Warnungen notieren

```bash
grep -H MAX_SNAPSHOT_ENTRIES /etc/limine-snapper-sync.conf /etc/default/limine 2>/dev/null
systemctl is-enabled limine-snapper-sync.service
plymouth-set-default-theme
flatpak list --app | grep -i orca
```

- [ ] `MAX_SNAPSHOT_ENTRIES=5`, Dienst `enabled`
- [ ] Plymouth-Theme ist `mikos`
- [ ] Orca Slicer ist installiert und startet im dunklen Design

Jetzt **neu starten** und prüfen:

- [ ] Limine-Menü: Snapshot-Einträge vorhanden, höchstens fünf
- [ ] Startbildschirm: Gipfel-Logo mit drei pulsierenden Punkten, ohne schwarze Unterbrechung
- [ ] Nach der Anmeldung erscheint direkt der Desktop, ohne weiteres Startbild

Erscheint beim Start das alte Bild oder nur Text, bitte schicken:

```bash
grep -rE '^HOOKS' /etc/mkinitcpio.conf /etc/mkinitcpio.conf.d 2>/dev/null
cat /proc/cmdline
plymouth-set-default-theme
```

## 6. Anmeldebildschirm umstellen

Der riskanteste Schritt, deshalb getrennt und zuletzt. Erst das Theme im
Fenster ansehen:

```bash
cd /usr/share/sddm/themes/silent
QT_IM_MODULE=qtvirtualkeyboard QML2_IMPORT_PATH=./components/ sddm-greeter-qt6 --test-mode --theme .
```

- [ ] Vorschau zeigt Gipfel-Hintergrund, Uhr, deutsches Datum, Eisblau-Akzente
      (die Anmeldung selbst funktioniert in der Vorschau nicht; Fenster schließen)

Dann umstellen:

```bash
sudo mikos-apply --sddm 2>&1 | tee -a ~/mikos-apply.log
```

Ist kein X-Server installiert (neuere CachyOS-Installationen), stellt das
Skript SDDM auf Wayland und meldet das. Genau dieser Fall ist ungetestet.

**Rückweg merken, bevor du neu startest:** Strg+Alt+F3 → anmelden →

```bash
sudo systemctl disable sddm && sudo systemctl enable plasmalogin && sudo reboot
```

Nach dem Neustart:

- [ ] Anmeldebildschirm: SilentSDDM mit Gipfel-Hintergrund
- [ ] Tastaturlayout stimmt, Anmeldung klappt
- [ ] Mauszeiger im Colloid-Stil

Bleibt der Bildschirm schwarz, nach dem Rückweg bitte schicken:

```bash
journalctl -b -1 -u sddm --no-pager | tail -40
```

## 7. Update-Weg prüfen

`mikos-update` ist ein dünner Aufruf von `sudo pacman -Syu` mit ein paar Prüfungen davor.
Verhält es sich seltsam, bringt `sudo pacman -Syu` allein dieselben Pakete – auch eine
korrigierte Fassung von `mikos-update`.

Ob eine Änderung schon als Paket bereitsteht, zeigt die Seite der Paketquelle:
<https://github.com/erebus04/mikos-repo/releases/tag/x86_64> (Tabelle mit Versionen und Bauzeit).

```bash
mikos-update
```

- [ ] Läuft ohne Fehler durch; die MikOS-Pakete sind bereits aktuell

## 8. Vorgaben-Datei und Gegenprobe für Desktop Studio

MikOS hält seine Grundeinstellungen in `/usr/share/mikos/defaults.conf` fest; Desktop Studio
liest sie dort. Hintergrund und Regeln: [VORGABEN.md](VORGABEN.md).

```bash
mikos-info | grep Vorgaben
pacman -Qkk mikos-settings mikos-sddm mikos-theme-kde mikos-theme-gtk mikos-icons mikos-desktop 2>&1 | tail -6
ls /etc/sddm.conf.d/
```

- [ ] `Vorgaben-Datei` zeigt `Fassung 1`
- [ ] `pacman -Qkk` meldet bei jedem Paket „0 veränderte Dateien“
- [ ] In `/etc/sddm.conf.d/` liegt keine `zz-silent-theme.conf`
- [ ] Nach dem Test von Desktop Studio: `mikos-look` meldet keine beiseitegelegten Dateien

## Wenn etwas schiefgeht

**System startet gar nicht:** im Limine-Menü den Snapshot „vor MikOS-Test“ wählen.

**Startbild fehlt oder kommt spät, seit der frühe Grafikstart aktiv ist:** zurückstellen mit

```bash
sudo rm /etc/mkinitcpio.conf.d/10-mikos-kms.conf
sudo sed -i 's/^UseSimpledrm=.*/UseSimpledrm=1/' /etc/plymouth/plymouthd.conf
sudo limine-mkinitcpio
```

Das System startet in jedem Fall; betroffen ist nur das Startbild. `mikos-info --boot`
zeigt, wann welcher Grafiktreiber beim letzten Start übernommen hat.

**Design ist kaputt oder gefällt nicht:** Systemeinstellungen → *Farben & Designs
→ Globales Design* → vorheriges Design wählen. Die beiseitegelegten eigenen
Theme-Dateien liegen unter `~/.local/share/mikos/backup-…` und lassen sich
zurückkopieren.

**Alles wieder entfernen:**

```bash
sudo pacman -Rn mikos-desktop mikos-boot mikos-settings mikos-theme-kde mikos-theme-gtk mikos-icons mikos-sddm
sudo sed -i '/^\[mikos\]/,+2d' /etc/pacman.conf
sudo rm -f /etc/xdg/Kvantum/kvantum.kvconfig /etc/sddm.conf.d/zzz-mikos-wayland.conf /etc/mkinitcpio.conf.d/10-mikos-kms.conf
sudo kwriteconfig6 --file /etc/xdg/kdeglobals --group KDE --key LookAndFeelPackage --delete
sudo kwriteconfig6 --file /etc/xdg/ksplashrc --group KSplash --key Theme --delete
flatpak override --user --reset
```

Die mitinstallierte Software (OnlyOffice, Helium, FreeCAD, Orca Slicer) bleibt
erhalten, weil `-Rn` keine Abhängigkeiten mit entfernt. `mikos-boot` in der
ersten Zeile weglassen, falls es nicht installiert ist. Die letzte Zeile setzt
alle eigenen Flatpak-Freigaben des Benutzers zurück, nicht nur die von MikOS. Die Paketablage und Sicherungen unter `/var/lib/mikos` bleiben
liegen und können danach von Hand gelöscht werden.

## Was ich zur Fehlersuche brauche

Am schnellsten hilft die Ausgabe von

```bash
mikos-info
```

Sie zeigt Repo-Stand, Paketversionen und das aktive Design auf einer Bildschirmseite
und ändert nichts.

Die Protokolle aus dem Home-Ordner:

- `~/mikos-update.log`
- `~/mikos-look.log`
- `~/mikos-apply.log`

Dazu die Ausgabe aus Schritt 0 und bei Darstellungsfehlern ein Bildschirmfoto
mit dem Namen des Programms.
