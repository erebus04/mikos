# Vela auf MikOS testen

Vela ist eine eigenständige Desktop-Umgebung für Wayland (eigener Fenstermanager, eigene Leiste,
Dateimanager, Einstellungen). Das Paket `mikos-vela` wird aus dem Fork
<https://github.com/erebus04/vela> gebaut: Stand des Branches `main` (mit dem Original
abgeglichen). Die deutsche Übersetzung ist seit dem 11.12.2026 im Original (Pull Request #377) und
kommt damit über `main`. Stand: 11.12.2026.

**Checkliste zum Abhaken:** [Test-Protokoll anlegen](https://github.com/erebus04/mikos/issues/new?template=vela-test.md)
– einmal auf „Create“ klicken, danach lassen sich die Kästchen anklicken. Die Buchstaben A bis F
hier und dort gehören zusammen.

Vela ist Beta-Software. Plasma bleibt installiert und unverändert; Vela kommt als zweite Sitzung
dazu, die an der Anmeldung gewählt wird. Geht etwas schief, meldest du dich wieder mit Plasma an.

## Wo der Test geht – und wo nicht

- **Nicht in VMware.** Vela braucht eine Grafikkarte mit **Vulkan 1.4** und hat keinen
  Software-Ersatz. VMware (und VirtualBox) bieten das nicht; die Sitzung würde dort nicht starten.
  Einzige virtuelle Umgebung, die laut Vela geht: QEMU/KVM mit „Venus“ – aufwendig und selbst
  noch im Versuchsstadium.
- **Auf echter Hardware**, also dem Notebook: Grafik von AMD oder Intel (Mesa ab 25.0) oder
  NVIDIA (eigener Treiber ab 570), dazu eine CPU der Stufe x86-64-v3 (ungefähr ab Baujahr 2017).
  Auf Intel-Grafik ist Vela laut Hersteller bisher nur versuchsweise geprüft.

## A. Voraussetzungen prüfen

Einfacher seit Desktop Studio 0.16: Die Seite **Vela** prüft Prozessor, Grafik und Kernel, zeigt,
was dazukäme, und installiert bzw. entfernt Vela per Knopf (mit Snapshot davor). Die Befehle unten
sind der Weg von Hand und die Gegenprobe.

```bash
pacman -Sl mikos | grep vela
```
Erwartet: eine Zeile mit `mikos-vela`. Kommt nichts oder ein Fehler, ist die MikOS-Paketquelle
noch nicht eingebunden – dann zuerst `mikos-update` ausführen.

```bash
/lib/ld-linux-x86-64.so.2 --help | grep x86-64-v3
```
Erwartet: `x86-64-v3 (supported, searched)`.

```bash
sudo pacman -S --needed vulkan-tools
vulkaninfo --summary | grep -E "deviceName|apiVersion"
```
Erwartet: bei der Grafikkarte des Rechners eine `apiVersion` von **1.4** oder höher. (Der Eintrag
„llvmpipe“ zählt nicht, das ist der Software-Ersatz.) Steht dort 1.3 oder weniger, startet Vela
auf diesem Rechner nicht – dann hier aufhören.

## B. Installieren

```bash
sudo pacman -Syu mikos-vela
```
Das zieht einige Pakete nach (unter anderem `wlroots0.20`, `xdg-desktop-portal-wlr`,
`xdg-desktop-portal-gtk`). An Plasma ändert das nichts.

Aus welchem Stand das Paket gebaut ist:
```bash
cat /usr/share/doc/mikos-vela/STAND
```

## C. Anmelden

1. Abmelden.
2. An der Anmeldung die Sitzung **Vela** wählen (Auswahl der Sitzung, bisher steht dort „Plasma“)
   und anmelden.
3. Beim ersten Start fragt Vela, wo Passwörter abgelegt werden (KWallet oder GNOME-Schlüsselbund).
   Auf MikOS: **KWallet**.

Bleibt der Bildschirm schwarz oder landest du wieder an der Anmeldung: Sitzung **Plasma** wählen,
anmelden und das Protokoll ansehen (siehe „Wenn etwas nicht geht“). Notfalls `Strg+Alt+F3` für
eine Textkonsole.

## D. Deutsche Übersetzung

Vela richtet sich nach der Systemsprache. Ist das System deutsch, sollte alles deutsch sein.
Sonst: Einstellungen → Zeit und Sprache → Sprache → Deutsch.

Durchsehen und im Protokoll notieren, was englisch geblieben, abgeschnitten oder schief
übersetzt ist – am besten mit dem Ort (zum Beispiel „Einstellungen → Bildschirm → Nachtmodus“):

- Leiste, Startmenü, Schnelleinstellungen, Benachrichtigungen
- Einstellungen (alle Seiten einmal öffnen)
- Dateimanager „Dateien“ (Menüs, Kontextmenü, Dialoge beim Kopieren und Löschen)
- Sperrbildschirm (`Super+L`) und die Passwortabfrage, wenn ein Programm Systemrechte braucht

## E. Alltag

- Programme starten (Browser, Konsole, ein KDE-Programm wie Dolphin oder Kate)
- Fenster verschieben, an den Rand andocken, zwischen Fenstern wechseln
- Ton: Lautstärke ändern, etwas abspielen
- WLAN/Netzwerk in den Schnelleinstellungen
- Externer Bildschirm, falls vorhanden: wird er erkannt, stimmen Auflösung und Skalierung
- Helligkeit und Akku-Anzeige (Notebook)
- Sperren, entsperren; Bereitschaft und wieder aufwecken
- Abmelden, herunterfahren

## F. Zurück zu Plasma

Abmelden, an der Anmeldung wieder **Plasma** wählen. Plasma muss aussehen wie vorher.

Vela wieder entfernen (oder in Desktop Studio, Seite Vela, „Vela entfernen“ – das geht nicht,
solange jemand in Vela angemeldet ist):
```bash
sudo pacman -Rns mikos-vela
```
Eigene Einstellungen von Vela bleiben in `~/.config/vela` liegen und können gelöscht werden.

## Aktualisieren

Vela kommt über die MikOS-Paketquelle, also mit `mikos-update` oder `sudo pacman -Syu` – wie
alles andere. Neu gebaut wird, wenn sich im Fork `main` (oder ein unter `_merge` eingetragener
Branch) geändert hat und in
`erebus04/mikos-repo` der Paketbau läuft: *Actions → Pakete bauen → Run workflow* (rund eine
Viertelstunde). Von selbst – über den Zeitplan dort – geschieht das bisher nicht zuverlässig.

Zwei Dinge sind deshalb anders als beim Original:

- **Einstellungen → Updates** meldet, der Update-Dienst laufe nicht. Das ist Absicht: Velas
  eigener Updater würde den Stand des Originals installieren, ohne deine Änderungen. Der Befehl
  `vela-update` ist aus demselben Grund nicht im Paket.
- **Nach einem Qt-Update** kann Vela vorübergehend Fehler zeigen oder nicht starten: Es nutzt
  interne Schnittstellen von Qt, die sich mit jeder Qt-Version ändern können, und soll deshalb
  für jede neu gebaut werden. Die Paketquelle tut das von selbst; pacman weist nach dem Update
  darauf hin. Bis das neue Paket da ist: Plasma wählen, später noch einmal `sudo pacman -Syu`.

Ein neuer Stand des Originals kommt so ins Paket: `main` des Forks über „Sync fork“ abgleichen.
Eigene Änderungen, die (noch) nicht im Original sind: in einem eigenen Branch des Forks pflegen und
in `packages/mikos-vela/PKGBUILD` unter `_merge` eintragen; sobald das Original sie übernommen hat,
dort wieder streichen und den Branch löschen.

## Wenn etwas nicht geht

Vela schreibt je Sitzung ein Protokoll:
```bash
less ~/.local/state/vela/vela.log        # letzte Sitzung
less ~/.local/state/vela/vela.log.old    # die davor
```
Häufige Ursachen, wenn die Sitzung gar nicht startet:

- kein Vulkan 1.4 (Abschnitt A) – im Protokoll steht dann etwas zu „Vulkan“ oder „renderer“
- CPU ohne x86-64-v3 – im Protokoll steht „CPU compatibility preflight failed“
- Qt wurde gerade aktualisiert und das neue Vela-Paket ist noch nicht da – `pacman -Q mikos-vela
  qt6-base` zeigt zwei verschiedene Qt-Versionen (bei Vela hinter `.qt`)

Für eine Fehlermeldung hilfreich: die letzten 50 Zeilen des Protokolls, dazu die Ausgabe von
`pacman -Q mikos-vela qt6-base mesa` und `vulkaninfo --summary`.
