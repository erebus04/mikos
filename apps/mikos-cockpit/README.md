# MikOS Cockpit

Die App von [MikOS](../../README.md): Aussehen, Software und System an einem Ort. Befehl und Paket
heißen `mikos-cockpit`. Geschrieben in Rust, die Oberfläche mit Kirigami (QML), verbunden über
[cxx-qt](https://github.com/KDAB/cxx-qt).

![MikOS Cockpit, Startseite](../../docs/bilder/cockpit-start.png)

## Was die App kann

| Reiter | Unterseiten | Inhalt |
|---|---|---|
| **Start** | – | Überblick in acht Kacheln (System, Zustand, Updates, Firmware, Snapshots, Sicherung, Aufräumen, Firewall), Hinweis auf geänderte MikOS-Vorgaben, Liste „Einrichten“ |
| **Aussehen** | Mein Desktop, Wallpaper, Layout, Theme, Profile, Vela | Vorschau des Desktops und Vergleich mit den MikOS-Vorgaben; Wallpaper je Bildschirm, Sperrbildschirm, Diashow, Hintergrund des Anmeldebildschirms (Plasma Login Manager); Leisten-Layouts; hell/dunkel, Akzentfarbe, eigene Themes; Zonen für Fenster je Bildschirm; der ganze Desktop als Profil, auf Wunsch mit automatischem Wechsel beim An- und Abstecken (Dock-Automatik); die zweite Desktop-Umgebung Vela installieren und entfernen, mit Prüfung der Voraussetzungen |
| **Software** | Entdecken, Installiert, Aus Datei | Apps von Arch Linux, MikOS und Flathub suchen, installieren, entfernen; „Aus Datei“ (seit 0.48): heruntergeladene Flatpaks (`.flatpak`, `.flatpakref`) – mit Blick auf ihre Rechte vorher – und AppImages, mit Quelle für Updates; bei `.exe`, `.msi`, `.deb` und `.rpm` nennt die Seite die App, die man unter MikOS nimmt ([`core/data/fremde-programme.txt`](core/data/fremde-programme.txt)) |
| **Fundstücke** | – | Projekte, die noch nicht fertig sind (seit 0.45.0): nach Kategorien, mit Suche und Sammlungen; „Aufnehmen“ übergibt ein Projekt mit AppImage an Software › Aus Datei. Die Liste steht in [`core/data/fundstuecke.txt`](core/data/fundstuecke.txt), der Ablauf „Fundstücke prüfen“ sieht jeden Tag nach, ob die Releases noch stimmen und welches das neueste ist – die Seite zeigt Fassung, Tag und was seit dem letzten Besuch neu ist |
| **System** | Zustand, Kernel & Start, Geräte, Updates, Paketquellen, Snapshots, Aufräumen, Umzug | Zustand von Platten, Dateisystem, Platz und Diensten, Stand der Sicherung; Kernel und Bootmenü (Wartezeit, Snapshots im Menü, Neustart ins UEFI); Geräte-Check (Netz, Ton, Mikrofon, Kamera, Bildschirme, USB-Geräte mit ihren Abmeldungen), Treiber, Energie und Akku, Ruhezustand; Updates für Pakete, Flatpak und Firmware – mit Update-Ampel (hat der Stand der Paketquellen die Start-Probe bestanden?), „Was ist neu“ (was ein Update bringt, Meldungen von Arch Linux, Verlauf mit dem Snapshot davor) und den Nacharbeiten danach (Neustart, Dienste, abgelegte Einstellungsdateien); zusätzliche Paketquellen; Snapshots ansehen, anlegen, zurückgehen; verwaiste Pakete und Zwischenspeicher; Umzug: Apps, Aussehen und Drucker in eine Datei sichern und auf einem anderen Rechner zurückholen |
| **Drucker** | – | Druckdienst, eingerichtete und gefundene Drucker; Einrichten ohne Treiber, Testseite |
| **Info** (über das Logo) | – | Fassung, Tastenkürzel, Lizenz, Bericht für die Fehlersuche |

**Strg+K** öffnet die Suche über alle Seiten; sie springt zum passenden Abschnitt. Die Ziele stehen in
[`core/data/suche.txt`](core/data/suche.txt).

Dazu der **Update-Hinweis**: ein Icon in der Taskleiste, das nach Updates sucht (Pakete, Flatpak,
AppImages) und die App bei System › Updates öffnet.

<table>
<tr>
<td width="50%"><img src="../../docs/bilder/cockpit-aussehen.png" alt="Aussehen: Mein Desktop"><br><sub>Aussehen › Mein Desktop</sub></td>
<td width="50%"><img src="../../docs/bilder/cockpit-theme.png" alt="Aussehen: Theme"><br><sub>Aussehen › Theme</sub></td>
</tr>
<tr>
<td><img src="../../docs/bilder/cockpit-system.png" alt="System: Kernel und Start"><br><sub>System › Kernel &amp; Start</sub></td>
<td><img src="../../docs/bilder/cockpit-updates.png" alt="System: Updates"><br><sub>System › Updates</sub></td>
</tr>
</table>

Die Bilder stammen aus einer Probe-Installation in QEMU (siehe [docs/bilder](../../docs/bilder/README.md)).

## Grundsätze

Für jeden Eingriff ins System gilt:

1. **Erst zeigen, dann tun.** Vor jeder Änderung steht eine Rückfrage, die nennt, was geschieht.
2. **Snapshot davor.** Vor Änderungen an Systempaketen legt `snap-pac` einen Snapshot an; fehlt es,
   tut es das Werkzeug selbst – ohne Snapshot ändert es keine Pakete.
3. **Nur fest eingebaute Befehle** laufen über die Passwortabfrage. Eingaben werden geprüft, bevor
   sie ein Werkzeug erreichen, und das Werkzeug prüft sie noch einmal.
4. **Nichts überschreiben, was einem Paket gehört.** Die Wahl des Benutzers ist erlaubt
   ([docs/VORGABEN.md](../../docs/VORGABEN.md)).

Wie das im Einzelnen gebaut ist, wovor es schützt und was bewusst offen bleibt:
[docs/SICHERHEIT.md](../../docs/SICHERHEIT.md).

## Benutzen

```bash
mikos-cockpit                          # Oberfläche (auch im Startmenü: MikOS Cockpit)
mikos-cockpit --seite system/updates   # gleich bei einer Seite öffnen
mikos-cockpit --darstellung hell       # helle oder dunkle Darstellung einstellen (hell|dunkel)
mikos-cockpit --darstellung icons=nordlicht  # Icons wählen (mikos|nordlicht|alpengluehen|kontur)
mikos-cockpit --wallpaper MikOS-Gipfel   # ein Wallpaper von MikOS setzen (Ordnername unter /usr/share/wallpapers)
mikos-cockpit --uebersicht             # Übersicht des Desktops als Text (früher --print)
mikos-cockpit --system                 # Kernel, Hardware, Aufräumen, Stand der Updates (nur lesend)
mikos-cockpit --zustand                # Platten, Dateisystem, Platz, Dienste, Sicherung, Ruhezustand (nur lesend)
mikos-cockpit --geraete                # Geräte-Check mit USB-Verlauf (nur lesend)
mikos-cockpit --umzug-sichern DATEI    # Apps, Aussehen und Drucker in eine Umzugsdatei sichern
mikos-cockpit --umzug DATEI            # eine Umzugsdatei ansehen (nur lesend)
mikos-cockpit --zonen DP-5 mitte       # Zonen für Fenster einrichten (mitte|drittel|haelften|seite|vier)
mikos-cockpit --software firefox       # Apps suchen (nur lesend)
mikos-cockpit --drucker                # Druckdienst und Drucker (nur lesend)
mikos-cockpit --firmware               # nach Firmware-Updates suchen (ändert nichts)
mikos-cockpit --appimages prüfen       # aufgenommene AppImages und neue Fassungen
mikos-cockpit --bericht                # Bericht für die Fehlersuche (früher --report)
mikos-cockpit --help                   # alle Optionen
```

Es gibt ein Fenster je Sitzung: Ein zweiter Aufruf (auch mit `--seite`) holt das offene Fenster nach vorn und zeigt
dort die Seite.

Tastenkürzel im Fenster: **Strg+1** bis **Strg+9** die Reiter, **Strg+Tab** und **Strg+Umschalt+Tab** die
Unterreiter, **F5** liest die offene Seite neu ein, **Strg+Q** beendet.

Installiert wird die App mit MikOS; einzeln: `sudo pacman -S mikos-cockpit` aus der
[MikOS-Paketquelle](https://github.com/erebus04/mikos-repo#einbinden).

## Aufbau

| Ordner | Inhalt |
|---|---|
| `core/` | die ganze Logik in Rust, ohne Qt und ohne `unsafe`: Zustand lesen, Eingaben prüfen, Befehle zusammenstellen, Dateien schreiben. Befehle laufen in den Tests über eine Attrappe |
| `app/src/` | Startpunkt (`main.rs`) und die Brücken zur Oberfläche: je Seite ein Objekt, dessen Eigenschaften QML anzeigt. Was dauert, läuft in einem eigenen Faden |
| `app/qml/` | die Oberfläche; wird ins Programm eingebettet |
| `app/cpp/` | Bildverarbeitung mit Qt (lesen, zuschneiden, speichern) |
| `helper/` | die Werkzeuge, die als root laufen (`system-aendern`, `snapshots-lesen`, `bootmenue-lesen`, gestartet über `pkexec`), die Polkit-Regeln und die Hardware-Regeln |
| `data/` | Einträge für Startmenü und Autostart, das Icon |
| `testdata/` | nachgestellte Systeme für Tests und Selbsttest |
| `licenses/` | Lizenztexte der eingebauten Rust-Bausteine |

Neue Funktionen kommen zuerst als Logik mit Tests nach `core/`, dann als Eigenschaft oder Aufruf in
die Brücke unter `app/src/`, zuletzt als Seite nach `app/qml/`.

## Bauen und prüfen

Die Pakete baut GitHub ([mikos-repo](https://github.com/erebus04/mikos-repo), Ablauf „Pakete
bauen“). Geprüft wird in drei Stufen:

| Wo | Was |
|---|---|
| Ablauf „Prüfen“ in diesem Repo, bei jeder Änderung | Tests und clippy der Logik (`core/`), Schreibweise aller QML-Seiten; auf Zweigen und bei Pull Requests auch das ganze Paket samt Selbsttest, dazu Bilder aller Seiten |
| Paketbau, Skripte in [`packages/mikos-cockpit/pruefung/`](../../packages/mikos-cockpit/pruefung) | Selbsttest der Oberfläche: Das Programm startet ohne Bildschirm, öffnet jede Seite, schneidet ein Bild zu, wendet Theme, Layout und Profil an, sucht, nimmt ein Fundstück auf und misst, ob der Kopf in jede Fensterbreite passt. Statt der Werkzeuge von Plasma und statt `pkexec` stehen Attrappen im Pfad, die mitschreiben, womit sie aufgerufen werden. Dazu eine Zeitgrenze für das Einlesen der Seiten |
| Paketbau, „Vorstufe prüfen“ | das fertige Paket in einem frischen Arch-Container: installieren, starten, die Werkzeuge mit Verwalterrechten wirklich ausführen |

Von Hand, auf einem Rechner mit Rust (ab 1.89), Qt 6 und Kirigami
(`sudo pacman -S --needed rust qt6-base qt6-declarative kirigami qqc2-desktop-style`):

```bash
cd apps/mikos-cockpit
cargo test -p mikos-cockpit-core       # Logik; braucht weder Qt noch Bildschirm
cargo clippy -p mikos-cockpit-core --all-targets -- -D warnings
cargo run -p mikos-cockpit             # App aus dem Quelltext starten
```

Zum Ausprobieren ohne MikOS nennt `MIKOS_COCKPIT_DEFAULTS=/pfad/zu/defaults.conf` eine
Vorgaben-Datei; `MIKOS_COCKPIT_SYSTEM_ROOT` legt die gelesenen Systemdateien unter einen anderen
Ordner (so arbeiten die Tests, siehe `testdata/system-beispiel.sh`).

## Mehr dazu

| Dokument | Inhalt |
|---|---|
| [docs/STAND.md](../../docs/STAND.md) | aktueller Stand, was die letzten Fassungen brachten, offene Punkte |
| [docs/SICHERHEIT.md](../../docs/SICHERHEIT.md) | Aufbau, Rechte, Schutzmaßnahmen, bewusst Offenes |
| [docs/VORGABEN.md](../../docs/VORGABEN.md) | die MikOS-Vorgaben, an die sich die App hält, und die Wortliste für Texte |
| [docs/GESCHICHTE.md](../../docs/GESCHICHTE.md) | wie es dazu kam, Fassung für Fassung |

## Lizenz

GPL-3.0-or-later, siehe [LICENSE](../../LICENSE). Ins Programm eingebaut sind Rust-Bausteine
anderer Projekte unter MIT, Apache-2.0 und ähnlichen Lizenzen, allen voran
[cxx-qt](https://github.com/KDAB/cxx-qt) von KDAB und [cxx](https://github.com/dtolnay/cxx); das
Paket bringt ihre Lizenztexte unter `/usr/share/licenses/mikos-cockpit` mit. Qt und KDE
Frameworks (LGPL) lädt das Programm zur Laufzeit vom System. Mehr in
[docs/LIZENZEN.md](../../docs/LIZENZEN.md).
