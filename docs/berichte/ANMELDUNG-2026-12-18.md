# Anmeldebildschirm: von SDDM zum Plasma Login Manager? (18.12.2026)

Anlass: Am 17.12.2026 brachte Arch `xorg-server 26.1.0-1` ohne passenden Eingabetreiber; der Anmeldebildschirm
(SDDM unter X11) nahm bei Mike weder Maus noch Tastatur an. Am 18.12. wurde SDDM auf Wayland gestellt
(`mikos-sddm 2.r20-1`), dabei zeigte sich ein Mangel. Mike fragte nach einem Login-Manager, der nur auf Wayland
aufsetzt, fand die Oberfläche des Plasma Login Managers in Ordnung und bat um eine Prüfung der Umsetzung.
Dieser Bericht hält fest, was geprüft wurde, und schlägt einen Umbau in Stufen vor.

**Nachtrag, 18.12.2026, 09:00:** Mike hat Stufe 0 an seinem Rechner für gut befunden und den Umbau freigegeben –
ohne Rücksicht auf bestehende Installationen, alles umbauen und aufräumen. Umgesetzt am selben Tag; was daraus
wurde, steht am Ende unter „Umsetzung“.

## Was geprüft wurde

Alle Läufe: frische Installation in einer virtuellen Maschine („Installation prüfen“ in `mikos-repo`), Stand der
Pakete vom 18.12.2026 (Plasma 6.8.4, `plasma-login-manager 6.8.4-1`, `sddm 0.21.0-7`).

| Frage | SDDM unter X11 | SDDM unter Wayland | Plasma Login Manager |
|---|---|---|---|
| Anmelden über die Tastatur (deutsche Belegung) | ja (50232482294) | ja (50241111714) | ja (50243224432) |
| Maus am Anmeldebildschirm | nicht geprüft | ja | ja |
| Abmelden, neuer Anmeldebildschirm, zweite Anmeldung | nicht geprüft | ja (50241111714) | ja (50243224432) |
| Textkonsole (Strg+Alt+F3) und zurück | nicht geprüft | **nein** – schwarzer Bildschirm (50235803221) | ja (50246526583) |
| braucht den X-Server | ja | nein, das Paket `sddm` verlangt ihn aber | nein |
| eigenes Design (Theme „mikos“) | ja | ja | **nein** |

Zielzustand nachgestellt (Lauf 50250086536, Auswahl `plm-umbau`): Plasma Login Manager eingeschaltet, `sddm`,
`mikos-sddm`, `xorg-server` und `xf86-input-libinput` aus dem Abbild entfernt, `/etc/plasmalogin.conf` mit
automatischer Anmeldung und eigenem Hintergrund. Ergebnis: Der erste Start meldet von selbst an, nach dem Abmelden
erscheint der Anmeldebildschirm mit dem gewählten Bild (Nordlicht), die Anmeldung über die Tastatur gelingt.
Übrig blieben an X-Paketen nur Hilfsprogramme und `xorg-xwayland`.

## Was der Plasma Login Manager ist

- Von KDE aus SDDM hervorgegangen, seit Plasma 6.6; bei Arch im Paket `plasma-login-manager` (Gruppe `plasma`).
  Mit `mikos-desktop` ist er schon installiert, der Dienst `plasmalogin.service` ist nicht eingeschaltet –
  `mikos-apply --sddm` schaltet bei der Einrichtung SDDM ein und ihn aus.
- Er startet KWin, den Anmeldebildschirm (`/usr/lib/plasma-login-greeter`) und den Hintergrund
  (`plasma-login-wallpaper`) als Dienste des Benutzers `plasmalogin` (Heimatordner `/var/lib/plasmalogin`).
  Bildschirmtastatur: `plasma-keyboard` (schon installiert).
- **Keine austauschbare Oberfläche:** Das Paket enthält keine QML-Dateien, die Oberfläche steckt im Programm.
  Farben, Icons und Schrift kommen aus den Vorgaben von Plasma – in der Probe ohne weiteres Zutun die von MikOS
  (dunkle Farben, Gipfel-Wallpaper weichgezeichnet, Uhr, Benutzer, Kennwort, Standby, Neu starten,
  Herunterfahren, „Weitere …“, Bildschirmtastatur).
- **Einstellungen** (Quelltext 6.8.4): `/etc/plasmalogin.conf` (schreibt das Modul „Anmeldebildschirm“ der
  Systemeinstellungen), Vorgaben einer Distribution in `/usr/lib/plasmalogin/defaults.conf` (bei Arch nicht
  mitgeliefert), Ergänzungen in `/etc/plasmalogin.conf.d/`.
  `[Autologin]` `User`, `Session`, `Relogin`; `[Greeter]` `PreselectedUser`, `PreselectedSession`, `ShowClock`,
  `WallpaperPluginId`; das Bild unter `[Greeter][Wallpaper][org.kde.image][General]` `Image=file://…`.
- **„Plasma-Einstellungen anwenden“** im Modul überträgt aus dem Benutzerkonto: `kdeglobals`, `plasmarc`,
  `plasma-localerc`, `kcminputrc` (Mauszeiger), `kwinoutputconfig.json` (Anordnung und Skalierung der
  Bildschirme), `fontconfig/fonts.conf`, `kxkbrc` (Tastaturbelegungen). Das ersetzt unseren Größenregler.
- PAM wie bei SDDM (`system-login`, KWallet); wer sich bisher anmelden konnte, kann es weiter.

## Was wegfiele, was bliebe

- **Weg:** das eigene Anmelde-Design vom 15.12. (`branding/sddm/mikos`, rund 800 Zeilen QML), das Werkzeug
  `sddm-hintergrund` mit seiner Polkit-Regel, der Größenregler in MikOS Cockpit, der X-Server.
- **Bleibt:** Wallpaper und Farben von MikOS, Uhr, Wahl der Sitzung und der Tastaturbelegung, Bildschirmtastatur,
  Ein/Aus, eigener Hintergrund (über `/etc/plasmalogin.conf`).
- **Gewinn:** KDE pflegt ihn zusammen mit Plasma; kein X-Server mehr im System; die Textkonsole funktioniert;
  weniger eigener Code mit Verwalterrechten.

## Nicht geprüft

Echte Hardware (die Probe ist eine virtuelle Maschine mit einem Bildschirm, 1280 × 800): Größe auf dem großen
Monitor, mehrere Bildschirme, Fingerabdruck bei der Anmeldung, Nvidia; das Menü „Weitere …“; die Bildschirmtastatur
(die Probe kann den Knopf nicht anklicken); verschlüsselte Platte zusammen mit dem Plasma Login Manager; das
Live-System des ISO; ob Ergänzungen in `/etc/plasmalogin.conf.d/` beachtet werden (im Netz gibt es Berichte, dass
manche Fassungen sie übergehen – deshalb in der Probe die Datei selbst).

## Vorschlag: Umbau in vier Stufen

**Stufe 0 – am eigenen Rechner ausprobieren (Mike, rückholbar, nichts wird gebaut).**
`sudo systemctl disable sddm && sudo systemctl enable plasmalogin`, dann neu starten. Zurück:
`sudo systemctl disable plasmalogin && sudo systemctl enable sddm`. Ansehen: Größe auf dem großen Monitor,
mehrere Bildschirme, Fingerabdruck, Bildschirmtastatur, Strg+Alt+F3 und zurück. Stimmt die Größe nicht:
Systemeinstellungen › Anmeldebildschirm › „Plasma-Einstellungen anwenden“. Erst wenn das passt, lohnt Stufe 1.

**Stufe 1 – neue Installationen und MikOS Cockpit (ein Versionsschritt).**
- `bin/mikos-apply`: Der Schritt „Anmeldebildschirm“ schaltet `plasmalogin.service` ein (statt `--sddm`);
  `system/firstboot` und `system/installer-setup` rufen ihn so auf.
- Installer: `sddm` aus der Paketliste; die Meldung am Ende nennt den Plasma Login Manager.
- MikOS Cockpit, Wallpaper › Anmeldebildschirm: Hintergrund setzen und zurücksetzen über ein kleines festes
  Werkzeug, das `/etc/plasmalogin.conf` schreibt (wie bisher mit Passwort); der Größenregler entfällt, dafür ein
  Knopf, der das Modul „Anmeldebildschirm“ der Systemeinstellungen öffnet. `core/src/login.rs`, `WallpaperPage.qml`,
  Vorgaben `SDDM_*` in `branding/defaults.conf`, Selbsttest im Paketbau.
- Bestehende Installationen: MikOS Cockpit zeigt die Umstellung an und führt sie auf Knopfdruck aus (zeigt vorher,
  was geschieht; Snapshot davor) – kein stilles Umschalten durch ein Paket.
- „Installation prüfen“: der gewöhnliche Lauf fährt den Plasma Login Manager.

**Stufe 2 – Live-System des ISO.** `iso/live-pakete.txt` ohne `sddm` und `xorg-server`, mit
`plasma-login-manager`; `iso/lib/prepare-profile.sh` verweist `display-manager.service` auf `plasmalogin.service`;
automatische Anmeldung über `/etc/plasmalogin.conf` statt `etc/sddm.conf.d/10-mikos-live.conf`; `iso-probe.sh`
anpassen. Wirksam mit dem nächsten ISO – gebaut wird es nur auf Mikes Wort.

**Stufe 3 – aufräumen.** Paket `mikos-sddm` und `branding/sddm` entfallen (ein Nachfolgepaket ersetzt es, damit
das Update ohne Rückfrage durchläuft); `mikos-desktop` verlangt es nicht mehr. `sddm`, `xorg-server` und
`xf86-input-libinput` sind danach verwaist und lassen sich in MikOS Cockpit entfernen. Dokumente (README, VORGABEN,
SICHERHEIT, LIZENZEN, Checkliste), `test-repo.sh`. Erst, wenn Stufe 0 bis 2 am Rechner bestätigt sind – bis dahin
bleibt SDDM als Rückweg installiert.

## Umsetzung (18.12.2026)

Die Stufen 1 bis 3 in einem Zug, ohne Übergang für bestehende Installationen (so entschieden):

- **Einrichtung:** `mikos-apply --anmeldung` (statt `--sddm`) schaltet `plasmalogin.service` ein; `firstboot` und
  `installer-setup` rufen es so auf. Der Installer installiert `sddm` nicht mehr.
- **Werkzeug:** `system/anmeldung-hintergrund` mit Polkit-Regel `org.mikos.anmeldung-hintergrund`, im Paket
  `mikos-settings`. Vorgaben `LOGIN_MANAGER`, `LOGIN_CONFIG`, `LOGIN_BACKGROUND_*`.
- **MikOS Cockpit 0.39.0:** Wallpaper › „Für die Anmeldung übernehmen“ auf dem neuen Weg; statt des Größenreglers
  der Knopf „Anmeldebildschirm einstellen“ (öffnet das Modul der Systemeinstellungen).
- **Entfernt:** Paket `mikos-sddm`, `branding/sddm`; `mikos-desktop` verlangt es nicht mehr.
- **Live-System:** `plasma-login-manager` statt `sddm` und `xorg-server`, automatische Anmeldung über
  `etc/plasmalogin.conf`. Wirksam mit dem nächsten ISO; bis dahin ungeprüft.
- **Abweichung vom Plan:** kein Nachfolgepaket für `mikos-sddm` und kein Knopf zum Umstellen in MikOS Cockpit –
  beides hätte nur bestehenden Installationen gedient. Wer von einem älteren Stand kommt:
  `sudo mikos-apply --anmeldung`, danach `sudo pacman -Rns mikos-sddm sddm xorg-server xf86-input-libinput`.

Geprüft: Paketbau 50267723293 – die Prüfung der Paketquelle verlangt, dass `mikos-desktop` weder `sddm` noch
`xorg-server` nachzieht, und lässt das Werkzeug laufen; zwei frische Installationen (unverschlüsselt und
verschlüsselt, je mit Start aus einem Snapshot): Plasma Login Manager eingeschaltet, kein SDDM und kein X-Server im
Abbild, anmelden über die Tastatur, abmelden, zweite Anmeldung. Die Desktop-Probe steht in [STAND.md](../STAND.md).

Dabei gefunden und behoben, ohne Bezug zum Anmeldebildschirm: Die Start-Probe des Paketbaus fuhr beide
Installationen nacheinander im selben Container; die zweite scheiterte dort an Resten der ersten (zuletzt lieferte
`lsblk` im Installer nichts mehr). Seit dem 18.12. läuft jede in einem eigenen Container. Die Ursache im Einzelnen
ist nicht untersucht.

## Proben und Läufe

Proben auf dem Zweig `probe-arch` von `mikos-repo`: `probe-xserver.sh`, `probe-xserver2.sh` (Arch, X-Server),
`probe-plm.sh` (blieb hängen: `plasmalogin --help` startet den Dienst), `probe-plm2.sh` (Paket, PAM, Helfer),
`probe-plm3.sh` (Quelltext 6.8.4). „Installation prüfen“ hat seit dem 18.12. die Auswahl `anmeldung`
(`wayland`, `x11`, `plm`, `plm-umbau`) und `konsole`, meldet sich über die Tastatur an, meldet ab und ein
zweites Mal an.
