# Stand des Projekts

Kurzfassung für alle, die hier weiterarbeiten – Mensch oder KI. Nur das, was **jetzt gilt**. Wie es
dazu kam (CachyOS-Zeit, alte Fassungen, frühere Prüfungen), steht in [GESCHICHTE.md](GESCHICHTE.md).

Zuletzt nachgeführt: 01.01.2027

## Was MikOS ist

Mikes eigene Distribution auf Basis von **reinem Arch Linux**: KDE Plasma, Limine als Bootmanager,
Btrfs mit Snapper (Snapshots im Bootmenü), eigenes Theme (eigene Farbschemas, Plasma-Stil, Icons und Mauszeiger; Breeze als Anwendungsstil; Eisblau `#6CB4EE`,
Gipfel-Logo), Anmeldung über den Plasma Login Manager von KDE (Wayland, kein X-Server im System; bis 18.12.2026 SDDM mit eigenem Theme), Kernel `linux` und `linux-lts`. Dazu die App **MikOS Cockpit**
(Befehl `mikos-cockpit`) für Aussehen, Software, System, Drucker und Vela. Keine Pakete aus dem AUR:
Was Arch nicht hat (Helium, die Limine-Werkzeuge, der Treiber für 3D-Mäuse), baut `mikos-repo` aus eigenen Bauanleitungen;
OnlyOffice kommt als Flatpak. FreeCAD und Orca Slicer kommen seit dem 22.12.2026 nicht mehr von selbst mit (Mike) – beim
Installieren und unter Software wählbar.

## Repos und Zweige

| Repo | Inhalt |
|---|---|
| `erebus04/mikos` | Quelltext: Design, Werkzeuge (`bin/`), Paketbeschreibungen (`packages/`), MikOS Cockpit (`apps/mikos-cockpit`), ISO-Profil und Installer (`iso/`), Dokumente |
| `erebus04/mikos-repo` | Bauabläufe (GitHub Actions), eigene Bauanleitungen fremder Software (`pakete/`), Prüfskripte; Ergebnisse als Releases |
| `erebus04/vela` | Fork von Vela; `main` folgt dem Original (die deutsche Übersetzung ist dort aufgenommen) |

Gearbeitet wird auf `main`. In `mikos-repo` bleibt zusätzlich `probe-arch` (Probe-Skripte, die Fragen an ein
echtes Arch-System beantworten) und `ampel` (Stand der Update-Ampel). In `mikos` schreibt der Ablauf „Fundstücke
prüfen“ in den Zweig `fundstuecke-stand`. Größere Änderungen entstehen auf einem eigenen Zweig (seit 22.12.2026):
Dort läuft der ganze App-Test, bevor etwas nach `main` kommt.

Releases in `mikos-repo`: `x86_64` (die Paketquelle `[mikos]`), `x86_64-vorstufe` (Zwischenstand
des Paketbaus, nicht für Rechner), `iso`.

## Wie eine Änderung auf die Rechner kommt

1. Push nach `mikos`. Dort läuft **„Prüfen“** (`pruefen.yml`, wenige Minuten):
   shellcheck, Erzeuger für Icons und Farbschemas, Tests und clippy der App-Logik, Schreibweise der QML-Seiten.
   Auf jedem anderen Zweig als `main`, bei einem Pull Request und beim Start von Hand baut der Job **„App“** zusätzlich
   das Paket genau wie der Paketbau (`makepkg` mit Selbsttest der Oberfläche und Lizenzprüfung) und macht Bilder aller
   Seiten in mehreren Breiten, hell und dunkel (`.github/bilder/aufnehmen.sh`; im Lauf unter „Artifacts“).
   Ist das Secret `MIKOS_REPO_TOKEN` hinterlegt, stößt der Ablauf danach den Paketbau an.
2. „Pakete bauen“ in `mikos-repo` (`build.yml`; läuft bei Push in `mikos-repo`, angestoßen von „Prüfen“,
   alle sechs Stunden und von Hand; der Bau von MikOS Cockpit nutzt einen Zwischenspeicher für Rust-Bausteine):
   - **Quellen prüfen** – hat sich etwas geändert? Dazu shellcheck und nachgestellte Tests
     (`test-vorstufe.sh`, `test-boot.sh`, `test-iso-freigabe.sh`, `test-ampel.sh`).
   - **Bauen** – ohne Schreibrecht und ohne Token; genau die Commits, die vorher festgehalten wurden.
     Das Ergebnis geht als Artefakt weiter.
   - **In die Vorstufe legen** (`scripts/vorstufe.sh`) – prüft Namen und Prüfsummen jeder Datei gegen die
     Paketdatenbank und lädt erst dann nach `x86_64-vorstufe`; unveränderte Pakete liegen dort schon.
   - **Vorstufe prüfen** (`scripts/test-repo.sh`): alles installieren, MikOS Cockpit ohne Bildschirm
     starten, Werkzeuge echt ausführen (Paketquellen, TLP, AppImages, Update-Hinweis …).
   - **Start-Probe** (`scripts/test-installation.sh`) – nur wenn sich der Inhalt eines Boot-Pakets
     geändert hat (`limine-mkinitcpio-hook`, `limine-snapper-sync`, `mikos-boot`) oder `mikos-apply`
     (richtet Initramfs und Bootmenü ein) – das entscheidet `scripts/boot-geaendert.sh` anhand der Paketdatenbanken
     (bis 22.12.2026 anhand der Dateiliste: Darin standen auch abgelöste Pakete, die Probe lief deshalb jedes Mal): MikOS mit dem Installer auf ein Platten-Abbild installieren
     und in QEMU starten, einmal unverschlüsselt, einmal verschlüsselt. Geprüft: Bootmenü mit beiden
     Kerneln und Snapshots, SDDM läuft; **Start aus einem Snapshot** (im Bootmenü gewählt: älterer Stand,
     beschreibbar, kein Dienst mehr gescheitert als sonst), danach wieder gewöhnlicher Start, `btrfs check`.
   - **Veröffentlichen** (`scripts/promote.sh`) – erst jetzt wandern die Pakete nach `x86_64`. Eine
     veröffentlichte Datei gleichen Namens mit anderem Inhalt wird nur beim erzwungenen Bau ersetzt.
   Scheitert ein Schritt, bleibt die Paketquelle, wie sie war. Derselbe Stand wird höchstens
   zweimal versucht.
3. Auf dem Rechner: MikOS Cockpit › System › Updates (oder `sudo pacman -Syu`). Der
   Update-Hinweis in der Taskleiste meldet es.

Weitere Abläufe: `fassungen.yml` (täglich: neue Fassungen von Helium und den Limine-Werkzeugen –
Helium wird selbst übernommen, Limine als Issue gemeldet), `installer.yml` (Installation und Start
von Hand, auf Wunsch verschlüsselt, mit Snapshot-Start oder Bildern der Arbeitsfläche), `iso.yml` (ISO,
**nur auf Mikes Wunsch**), `iso-pruefen.yml` (prüft das veröffentlichte ISO, verändert nichts), `probe.yml`
(Bildschirmfotos, Zweig `probe-arch`).

**Ein ISO wird nur geprüft veröffentlicht** (seit 16.12.2026, `iso.yml`): fester Commit für den ganzen Lauf →
Start-Probe (unverschlüsselt und verschlüsselt, mit Snapshot-Start) → Bauen ohne Zugangsdaten → Prüfen
(`scripts/iso-probe.sh`: Inhalt und Prüfsumme, Start in QEMU mit UEFI, das Live-System meldet sich,
Installation über die Tastatur, erster Start, Bestand; bei einem Fehlschlag ein zweiter Anlauf) →
Veröffentlichen. Schalter beim Start: „veröffentlichen“ aus = Probe-ISO; „trotzdem veröffentlichen“ (wird im
Release vermerkt); „Gegenprobe“ (prüft die Prüfung, veröffentlicht nie). Einzelheiten: README von `mikos-repo`.

## MikOS Cockpit – was es kann (0.47.0)

| Reiter | Inhalt |
|---|---|
| Start | Überblick in acht Kacheln (System, **Zustand**, Updates, Firmware, Snapshots, **Sicherung**, Aufräumen, Firewall), Hinweis auf geänderte MikOS-Vorgaben, Einrichten-Liste |
| Aussehen | Mein Desktop, Wallpaper, Layout (mit **Zonen für Fenster**), Theme, Profile (mit **Dock-Automatik**), **Vela** (bis 0.45 ein eigener Reiter) |
| Software | Entdecken (Arch, Flathub), Installiert (auch Flatpaks, die Flathub nicht kennt), **Aus Datei** (Flatpaks `.flatpak`/`.flatpakref` und AppImages: ziehen, wählen, Doppelklick in Dolphin; AppImages auch über eine Adresse bei GitHub, GitLab, Codeberg/Gitea, feste Adresse/zsync, mit Updates) |
| Fundstücke | Projekte, die noch nicht fertig sind (seit 0.45.0): Liste `core/data/fundstuecke.txt` – Mike gibt Links, Claude bereitet sie auf (Kategorie, deutscher Kurztext, Stand, Lizenz, AppImage ja/nein); „Aufnehmen“ übergibt an Software › Aus Datei; Ablauf „Fundstücke prüfen“ (täglich): meldet montags, was nicht mehr stimmt, und schreibt das neueste Release je Projekt nach `fundstuecke-stand` – die Seite zeigt daraus Fassung, Tag und „neue Fassung“ |
| System | **Zustand** (Platten, Dateisystem mit Prüflauf, Platz, gescheiterte Dienste, Sicherung), Kernel & Start (mit **Wartezeit und Snapshots im Bootmenü, Neustart ins UEFI**), **Geräte** (bis 0.48 „Hardware“: **Geräte-Check**, USB-Geräte mit Verlauf, Treiber, Energie und Akku, **Ruhezustand**), Updates (Pakete, Flatpak und **Firmware** über fwupd; **Update-Ampel**; **Nacharbeiten**: Neustart, Dienste, abgelegte Einstellungsdateien), Paketquellen, **Snapshots** (ansehen, anlegen, löschen, aufräumen, zurückgehen), Aufräumen, **Umzug** (Apps, Aussehen, Drucker in eine Datei und zurück) |

**0.51.3 (01.01.2027) – 3D-Maus wählbar** (Mike: Treiber ins Repo aufnehmen, „wählbar“): Software › Entdecken
bietet unter „3D-Druck und CAD“ den Eintrag „3D-Maus“ (`paket:spnavcfg`; Stichworte 3d-maus, spacemouse, 3dconnexion).
Die Pakete `spacenavd` 1.4 (Dienst, ohne X11, eigene Dienst-Unit) und `spnavcfg` 1.3 (Einstellprogramm, Qt 6) baut
`mikos-repo` seit dem 01.01.2027 aus eigenen Bauanleitungen (`pakete/`); `spacenavd` schaltet seinen Dienst beim
Installieren ein. Sie gehören zu keinem Meta-Paket. Auf Mikes Rechner läuft der Treiber mit seiner SpaceMouse Pro
(Mike, 01.01.). *Nicht geprüft:* der Eintrag in der Oberfläche auf einem Rechner; ob ein Programm die Maus annimmt,
hängt vom Programm ab.

**0.51.2 (26.12.) – Berichtigung zu 0.51.1** (aus Mikes Protokoll nach dem Update, 09:26): (1) System › Geräte nannte den
abgezogenen Logitech-Empfänger „fehlt – seit dem letzten Aufwachen weg“ (188 Abmeldungen, 159 davon mit schneller Rückkehr):
`judge` in `devices.rs` nahm jede auffällige Abmeldung eines nicht mehr angesteckten Geräts als „fehlt“. Jetzt gilt ein Gerät mit
gehäuften Übertragungsfehlern als „abgezogen“ (Hinweis), außer seine letzte Abmeldung hing am Standby und ist noch offen. (2)
`snapper-cleanup.timer` läuft **jede Stunde** (zehn Minuten nach dem Start, dann stündlich – snapper 0.13.2), nicht täglich; die
Texte in Cockpit, `mikos-apply` und unten sind berichtigt. *Beobachtet:* Beim ersten `sudo mikos-apply` startete das Einschalten
des Timers den Aufräum-Lauf sofort, mitten in den übrigen Abschnitten; er scheiterte einmal mit „Die Konfiguration ist gesperrt“
(snapper sperrt sie, solange jemand `snapper list` ausführt – `cmd-list.cc`). Der nächste Lauf eine Stunde später holt es nach;
bis dahin steht `snapper-cleanup.service` unter Zustand als gescheitert. *Ebenfalls aus dem Protokoll:* keine stündlichen
Snapshots mehr (0 von 45), Timer wie vorgesehen, `drkonqi` nicht mehr unter Zustand, `rtkit`, `libappimage` und `hunspell-de`
installiert. *Veröffentlicht* am 26.12. als `mikos-cockpit 0.51.2.r207-1` und `mikos-settings 2.r86-1` (Paketbau 51927764399
mit beiden Start-Proben; „Prüfen“ 51926077360 auf dem Zweig `usb-abgezogen-0.51.2`, 51927576613 auf `main`).
*Nicht geprüft:* ob PipeWire den Echtzeit-Vorrang nach einer neuen Anmeldung bekommt; die Marke „abgezogen“ am Bildschirm.

**0.51.1 (26.12.) – Snapshots räumen sich auf, Hardware schon beim Installieren** (Auswertung der Protokolle von Mikes
EliteBook, installiert am 22.12.; Mike: stündliche Snapshots abschalten, die vorhandenen löschen, höchstens 20 Update-Snapshots).
*Snapshots:* „snapper create-config“ schaltet den stündlichen Zeitplan von selbst ein (`TIMELINE_CREATE="yes"` und
`snapper-timeline.timer`; der Verweis entstand auf Mikes Rechner in der Minute des Aufrufs im Installer), das Aufräumen
(`snapper-cleanup.timer`) schaltete niemand ein – nach vier Tagen 103 Snapshots, 60 davon stündliche, und im Bootmenü
verdrängten sie die Stände von vor dem Update. `mikos-apply` hat dafür den Abschnitt „Snapshots: aufräumen, keine stündlichen“:
`TIMELINE_CREATE="no"`, `NUMBER_LIMIT` von 50 auf 20 (nur die Vorgabe von snapper wird ersetzt), Zeitplan aus, Aufräumen an (jede Stunde). Die
Merkzeile `# MikOS: Zeitplan und Grenzen von Hand gewählt` in `/etc/snapper/configs/root` lässt eine eigene Wahl stehen.
**Bestehende Installationen:** `sudo mikos-apply` – von selbst läuft es bei einem Update nicht. System › Zustand meldet
„Die Snapshots werden nicht von selbst aufgeräumt“ (`health.rs`, `snapshot_cleanup`; nicht in der Taskleiste).
*Hardware im Installer:* `arch-chroot` reicht `/run` des Live-Systems durch; `system-aendern` schloss aus dem Socket auf einen
brauchbaren Systembus, snapper meldete „ServiceUnknown“, und `hardware-einrichten` brach vor dem Snapshot ab – die Hardware kam
erst beim ersten Start (braucht Internet). Jetzt `snapper_ueber_bus`: nicht in der chroot-Umgebung (`systemd-detect-virt --chroot`),
dazu ein zweiter Versuch ohne Bus. Der Installer lädt die Pakete beim Installieren aus der Paketquelle, die Korrektur wirkt deshalb
auch mit dem ISO vom 24.12. Die Start-Probe (`mikos-repo`, `test-installation.sh`) legt dafür einen Socket hin, hinter dem niemand
antwortet (im Container gibt es keinen Systembus – deshalb fiel es nie auf), liest das Protokoll der Einrichtung aus `@log` und prüft
Zeitplan, Aufräumen und Grenze.
*Kleineres:* `drkonqi-coredump-pickup.service` mit Ergebnis `timeout` zählt nicht mehr als gescheiterter Dienst (KDE gibt ihm
30 Minuten; nur dieser Dienst, nur dieses Ergebnis). System › Geräte behält ein abgezogenes USB-Gerät als Hinweis „abgezogen“,
wenn sein Anschluss in sieben Tagen mindestens dreimal Salven von Übertragungsfehlern meldete (`devices.rs`, `TROUBLE`; Fehler
nach dem Abziehen zählen zu dem, was dort zuletzt steckte). Neu in `mikos-desktop`: `rtkit` (Ton mit Echtzeit-Vorrang),
`libappimage` (Vorschaubilder und Angaben zu AppImages), `hunspell-de`.
*Beobachtet, kein Fehler in MikOS:* Logitech-Empfänger 046d:c52b am Anschluss 3-1 mit Dutzenden „error -71“ am 25.12. (Empfänger,
Buchse oder Kontakt); `linux-lqx` bringt `intel_pstate=disable` mit (Akkulaufzeit nicht gemessen).
*Veröffentlicht* am 26.12. als `mikos-cockpit 0.51.1.r206-1`, `mikos-desktop 2.r25-1` und `mikos-settings 2.r85-1` (Paketbau
51915769197 mit beiden Start-Proben, darin die drei neuen Prüfungen; „Prüfen“ 51913782707 auf dem Zweig `snapshots-aufraeumen`
mit dem Job „App“, 51915563130 auf `main`). Kein neues ISO.
*Nicht geprüft:* der Abschnitt von `mikos-apply` auf einem laufenden System (hier nur mit Attrappen durchgespielt, in der
Start-Probe in der chroot-Umgebung); die Anzeige „abgezogen“ am Bildschirm; ob PipeWire mit `rtkit` den Vorrang wirklich bekommt.

**MikOS Rettung (24.12.)** (Etappe 4 von 4): neues Paket `packages/mikos-rettung`, Abhängigkeit von `mikos-boot` – also bei jeder
Installation und mit dem nächsten Update. Eine Startdatei (UKI, 49 MB: `linux-lts`, Treiber, Textmenü `mikos-rettung`), gebaut im
Paketbau und nicht auf dem Rechner; `rettung-einrichten` (pacman-Hook) legt sie nach `/boot/EFI/MikOS/` und trägt sie zuunterst ins
Bootmenü ein (`limine-entry-tool --add-efi`). Kann: Snapshot zurückholen (`@` wird ersetzt, der Stand davor bleibt als
`@vor-rettung-<Datum>`, danach baut das zurückgeholte System Kernel und Bootmenü neu), Start reparieren, Protokolle sichern,
Eingabeaufforderung. Neue Fassung nur bei Änderungen im Ordner, nicht mit jedem Kernel. *Geprüft:* `.github/pruefung/rettung.sh`
(kleines Abbild, offen und verschlüsselt) und in `mikos-repo` „Installation prüfen“ mit `variante=rettung`: echtes MikOS, Snapshot
zurückgeholt, gelöschte Kernel repariert, beide Male bis zum Anmeldebildschirm. *Nicht geprüft:* echte Rechner (Tastatur, große
Bildschirme), USB-Stick als Ziel, Rechner im Ruhezustand. *Offen:* MikOS Cockpit zeigt aufgehobene Stände noch nicht unter Aufräumen.
*Veröffentlicht* am 24.12. als `mikos-rettung 1.r4-1` und `mikos-boot 2.r4-1` (Paketbau 51587330840 mit beiden Start-Proben),
zusammen mit `mikos-cockpit 0.51.0.r205-1`.

**0.51.0 (24.12.) – Dock-Automatik und Zonen** (Etappe 3 von 4): `core/src/dock.rs`, `app/src/dock.rs`, `DockSection.qml`,
`ZoneSection.qml`; gewechselt wird im Update-Hinweis (`Hinweis.qml`: fünf Sekunden nach der letzten Änderung der Bildschirme, dazu
einmal in der Minute). Ein Platz sind die äußeren Bildschirme nach ihrer Selbstauskunft (Hersteller, Modell, Seriennummer), der
eingebaute zählt nicht mit. Je Umstecken wird einmal entschieden; gesperrt wartet die Automatik, weil sich schlafende Bildschirme
abmelden. Profile ändert sie nie von selbst. Zonen gehören nicht ins Profil: KWin merkt sie sich je Bildschirm (`kwinrc`,
`[Tiling][Arbeitsfläche][Bildschirm]`) und liest sie nur beim Anlegen des Bildschirms – geändert werden sie deshalb über ein
KWin-Skript, geprüft mit dem echten KWin (`.github/pruefung/kwin-zonen.sh`). *Nicht geprüft:* An- und Abstecken an echtem Dock.

**0.50.0 (24.12.) – MikOS-Umzug** (Etappe 2 von 4): System › Umzug, `core/src/moving.rs`, `app/src/moving.rs`, `SystemMove.qml`;
`mikos-cockpit --umzug-sichern DATEI` und `--umzug DATEI`. Die Datei (`MikOS-Umzug-<Rechner>.tar.gz`, Rechte 600) enthält Apps aus
Paketquellen und Flathub, weitere von Hand installierte Pakete, Drucker (nur Name, Modell und Kennung, keine Adressen) und das
Aussehen als Profil samt eigenen Profilen, Layouts, Themes, Hintergrundbildern und selbst eingerichteten Theme-Bestandteilen.
Kernel, Treiber und `mikos-*` bleiben draußen (`tied_to_machine`). In den Dateien stehen Platzhalter statt Benutzerordner und Bildern;
beim Zurückholen bekommt die Arbeitsfläche die Aktivität des neuen Rechners, sonst bliebe der Desktop leer. Vorgeschlagen sind die
fehlenden Apps, sichtbare Drucker und das Aussehen; einzelne Pakete nur auf Wunsch, damit Altes aus früheren MikOS-Fassungen
nicht mitwandert. *Nicht geprüft:* ein Umzug zwischen zwei echten Rechnern mit laufendem Plasma.

**0.49.0 (24.12.) – Geräte-Check und Hilfe bei Windows-Programmen** (Ideen 1 und 4 vom 24.12.; Mike: „1 2 3 4 und 7 gerne umsetzten …
bei grundlegenden entscheidungen möchte ich gefragt werden“; Etappe 1 von 4). *Entscheidungen Mikes für alle vier Etappen:* Rettung
selbst bauen und klein anfangen (Snapshot zurückholen, Start reparieren, Protokoll sichern), bei jeder Installation, mit Eintrag im Bootmenü;
Dock-Automatik wechselt das ganze Profil (Leisten, Zonen, Aussehen), von selbst und mit Rückgängig; Umzugsdatei enthält Apps,
Aussehen und Drucker, aber keine Passwörter, WLAN-Zugänge, App-Einstellungen oder Dokumente; der Geräte-Check steht unter System ›
„Geräte“ (vorher „Hardware“, Kennung bleibt `system/hardware`).
*Geräte-Check* (`core/src/devices.rs`, `app/src/devices.rs`, `SystemDevices.qml`, `CameraView.qml`; `mikos-cockpit --geraete`): Reihen für
Netz, Bluetooth, Ton, Mikrofon, Kamera, Bildschirme und Dock; Testton, Pegel, Kamerabild (`qt6-multimedia` ist neue Abhängigkeit).
USB-Geräte mit Verlauf aus dem Protokoll des Kernels (sieben Tage): auffällig ist eine Abmeldung nur, wenn das Dock oder der Hub
darüber dabei blieb und das Gerät bald wiederkam. Anlass war Mikes Logitech-Empfänger am Dock. Eingriffe: `system-aendern
usb-verbinden` und `usb-wach`. *Windows-Hilfe* (`core/src/foreign.rs`, Liste `core/data/fremde-programme.txt`): `.exe`, `.msi`, `.deb`, `.rpm`
unter Software › Aus Datei; der Paketbau nennt Einträge, deren Paket es nicht mehr gibt.
*Nicht geprüft:* Testton, Mikrofonpegel, Kamerabild und das Neuverbinden an echten Geräten.

**0.48.0 (24.12.) – Reiter „Aus Datei“** (Mike zum Knopf „Flatpak-Datei …“: „etwas zu klein und man übersieht ihn“; Entwurf B mit
dem Knopf aus A): Der Reiter „AppImages“ heißt „Aus Datei“ und nimmt beide Arten, mit großer Ablagefläche und einer
gemeinsamen Liste (`Catalog::file_flatpaks`: Flatpaks, deren Quelle auf `-origin` endet). Unter Entdecken steht der blaue Knopf
„Datei installieren …“ neben der Suche. Dateien gehen immer über `Main.qml`, `openFile` dorthin, auch beim Ziehen auf
Entdecken und beim Doppelklick. Die Kennung des Reiters bleibt `software/appimages`, die Datei `AppImagePage.qml`. Es gibt nur
noch ein Objekt `Software` fürs ganze Fenster (`root.software`); `workPlace` sagt, auf welcher Seite das Ergebnis steht.
*Veröffentlicht* am 24.12. als `mikos-cockpit 0.48.0.r196-1` (Paketbau 51512776227). *Nicht geprüft:* das Ziehen mit der Maus und die
Dateiauswahl in einer echten Plasma-Sitzung.

**0.47.0 (22.12.) – Flatpaks aus einer Datei** (Mike: „flatpaks aus lokaler quelle installieren“): Knopf „Flatpak-Datei …“ auf
der Seite Software, Ziehen auf die Seite (auch auf AppImages – die Seiten reichen einander weiter), Doppelklick in Dolphin
(`MimeType` in der Desktop-Datei; `mikos-cockpit DATEI`, ein offenes Fenster bekommt sie über den Socket). *Ansehen:*
`core/src/flatpak_file.rs` liest das Verzeichnis der Datei selbst (GVariant): Name, Fassung, Icon, Laufzeit, Rechte, Quelle,
Commit. *Rückfrage:* `FlatpakDialog.qml`, mit den Rechten außerhalb der Sandbox in Worten. *Installieren:* für alle Benutzer,
`system-aendern software-datei PFAD PRÜFSUMME KENNUNG` – die Kopie muss die Prüfsumme der angesehenen Datei haben.
*So verhält sich flatpak 1.18* (Probe 51061672000 u. f.): Eine neuere oder ältere Datei ersetzt die installierte App ohne
Zusatz, dieselbe wird abgelehnt; stammt die App von Flathub, bleibt Flathub ihre Quelle, und das nächste Update holt wieder
dessen Fassung; ohne Quelle in der Datei gibt es keine Updates (`…-origin`, verborgen). „Installiert“ zeigt jetzt auch
Flatpaks, die nicht von Flathub kommen. Prüfung mit dem echten flatpak: `.github/pruefung/flatpak-datei.sh` (Job „App“).
Beispieldateien der Tests: `testdata/flatpak/`. Weiterhin nicht gebaut: Flatpaks über GitHub nachschlagen (siehe unten). *Veröffentlicht* am
22.12. als `mikos-cockpit 0.47.0.r194-1` (Paketbau 51072485514). *Nicht geprüft:* die Laufzeit einer wirklichen App dabei von
Flathub holen (nur am 17.12. mit RustDesk gesehen), das Ziehen mit der Maus und der Doppelklick in einer echten Plasma-Sitzung.

**0.46.2 (22.12.) – Live-System ohne falschen Alarm** (aus den Bildern der ISO-Prüfung 51030626194): Im Live-System steht oben
„Live-System“ statt „4 Hinweise“; gezählt werden dort nur Befunde von Platten und Dateisystemen (`Places::live`, erkannt an den
Ordnern von archiso, nicht an `/run/archiso` allein – den haben auch die Beispieldaten). Die Leiste kommt jetzt auch im
Live-System aus dem Global Theme (`home/liveuser/.config/kdeglobals`); vorher legte Plasma seine eigene an, mit einem angehefteten
Discover als Fragezeichen. Die ISO-Probe prüft beides (`leiste`, `urteil`). Wirkt ab dem nächsten ISO. *Veröffentlicht* am 22.12. als
`mikos-cockpit 0.46.2.r191-1` (Paketbau 51057819581). Die Anzeige ist mit Bildern geprüft (51055368670); die Leiste und die beiden
neuen Punkte der ISO-Probe laufen erst beim nächsten ISO-Bau zum ersten Mal.

**0.46.1 (22.12.) – FreeCAD und Orca Slicer nur noch auf Wunsch** (Mike: „nicht mehr automatisch installieren“): aus
`mikos-desktop` und `mikos-apply` heraus, im Installer jetzt anwählbar statt „schon dabei“ (`installer::INCLUDED`), weiter in der
Empfehlungsliste; die eigenen Icons bleiben. Auf bestehenden Installationen bleibt beides liegen; FreeCAD gilt nach dem Update
als verwaist (System › Aufräumen), Orca Slicer lässt sich unter Software › Installiert entfernen. *Veröffentlicht* am 22.12. als
`mikos-cockpit 0.46.1.r189-1`, `mikos-desktop 2.r24-1`, `mikos-settings 2.r83-1` und `mikos-vela …r20261222.0118.g04114e2`
(Stand des Forks nach Mikes Sync; Paketbau 51022769138 mit beiden Start-Proben).

**0.46.0 (22.12.) – Suche und aufgeräumte Oberfläche** (Durchsicht vom 22.12., Mike: „Bitte setzt alle deine vorschläge um“):
*Neu:* Suche mit Strg+K; sechs Reiter (Vela unter Aussehen, Info am Logo); Fundstücke mit Fassung, Tag und „neu“ seit dem
letzten Besuch; eigene Info-Seite mit Tastenkürzeln. *Behoben:* „Aufnehmen“ verlor die Adresse, wenn AppImages schon offen
war (`AppImagePage.take` wartet jetzt, bis die Seite gelesen hat); der Kopf lief bei schmalem Fenster über (er wird
gerechnet, `head.stage` in `Main.qml`; der Selbsttest misst sechs Breiten); Karten hatten unten 4 statt 16 Pixel (der
Plasma-Stil setzt `bottomPadding` eigens, `Card.qml`); `emblem-important-symbolic` war die farbige Scheibe
(`ergaenzung2.py`); gelbe Marken auf Türkis, weil `Kirigami.ColorUtils.linearInterpolation` über den Farbton mischt –
**Farben nur noch mit `Qt.tint(grund, Qt.alpha(farbe, anteil))` mischen.** *Bausteine:* `Chip`, `BodyText`, `PageSection`,
`StatusRow`, `AppIcon`, `MoreText` gelten für alle Seiten (die `Sys…`-Fassungen und die Kopien in den Seiten sind weg).
Sehr breites Fenster: zwei Spalten bei Fundstücken und auf den System-Reitern mit mehreren Abschnitten. Der rechte
Rand rechnet die Bildlaufleiste ab (`Main.qml`, `rightMargin`), gesperrte Knöpfe sind lesbar (`PillButton`). *Paketbau:* Die
Prüfungen aus `check()` liegen in `packages/mikos-cockpit/pruefung/`. *Veröffentlicht* am 22.12. als
`mikos-cockpit 0.46.0.r188-1` und `mikos-symbole r19-1` (Paketbau 51004798355, Start-Probe zu Recht übersprungen;
„Prüfen“ 51004509378); Bilder aus einer Installation: 51007699125. Kein neues ISO.

**0.45.0 (21.12.) – Fundstücke:** Eigener Reiter oben (Mike: „Dann bleibt Software übersichtlicher“; Name von ihm
gewählt). Erste Einträge: Flectar Mail, Aerion, satchel.email (private Mail bei Infomaniak, IMAP/CalDAV/CardDAV);
SolidCraft, FieldCraft, PCBCraft (Tangency Labs); Sammlung ArtCraft mit 17 Programmen und ArtCraft Studio. Geprüft
am 21.12. über den neuen Ablauf: 22 Einträge haben ein AppImage im neuesten Release, Aerion keins (nur Webseite),
Craft Anything noch kein Repo.

**0.44.0 (20.12.) – Der Installer kann mehr:** Die Seite „Installieren“ (nur im Live-System) bekommt die Prüfung
„Ist der Rechner bereit?“, die Arten ganz/frei/behalten, Tastatur und Zeitzone (die Wahl stellt auch die Belegung der
Sitzung um), Wiederherstellungsschlüssel mit QR-Code (Baustein `qrcodegen`), Aussehen, Programme und eine zweite Platte;
Fehler mit Schritt, „Platte verändert?“, „Protokoll speichern …“ und „Nochmal versuchen“. Neu auf der Befehlszeile:
`--wallpaper NAME`. Einzelheiten unter [Installer](#installer-mikos-installieren-im-live-system).

**0.43.0 (19.12.) – Drei weitere Icon-Themes:** Nordlicht, Alpenglühen und Kontur (Entwürfe von Mike am 19.12. freigegeben: „Die sehen richtig gut aus. Das kannst du veröffentlichen.“). Quelle `branding/symbole/stile.py`; der Erzeuger schreibt je `MikOS-<Name>-Dark`/`-Light` ins Paket `mikos-symbole`, die Linien verweisen auf die von MikOS, Embleme und Startsymbol bleiben die von MikOS. Kontur folgt dem Farbschema auch in den farbigen Symbolen (Stylesheet `current-color-scheme`) und zeichnet deshalb hell und dunkel getrennt. Im Cockpit: Aussehen › Theme › Zeile „Icons“ (mit farbiger Vorschau), `--darstellung icons=nordlicht|alpengluehen|kontur|mikos`; der Schalter Hell/Dunkel behält die gewählte Icon-Familie (`appearance::icon_target`). Vorgabe bleibt MikOS. Entwurfsbögen: `branding/symbole/entwurfsbogen.py`; Doku `docs/SYMBOLE.md`. *Veröffentlicht* am 19.12. als `mikos-cockpit 0.43.0.r172-1` und `mikos-symbole r17-1` (Paketbau 50523810454 mit allen Stufen; „Prüfen“ 50523661421). Desktop-Probe 50527430210 (Bilder i1–i5): Nordlicht in Dolphin und Startmenü, Kontur unter Fjord in Gletschergrün (Plasma ersetzt das Stylesheet also auch in den farbigen Symbolen), Alpenglühen hell nach dem Wechsel der Darstellung (`MikOS-Alpengluehen-Light`), die Zeile „Icons“ mit Vorschau. **Eigenheit:** Die angehefteten Programme in der Leiste (Helium, Konsole, Systemeinstellungen) behalten nach dem Wechsel der Icons die alten, bis Plasma sie neu zeichnet (nach dem Wechsel Hell/Dunkel oder einer neuen Anmeldung waren sie richtig); laufende Programme und das Startmenü wechseln sofort.

**0.42.1 (19.12.) – Kleinigkeit aus den Bildern der Probe:** Über dem ersten Eintrag einer Karte (System › Hardware, Kernel, Snapshots, Paketquellen, Aufräumen) stand eine Trennlinie direkt unter dem Kartenrand. `SysItemBlock`/`SysItemRow` zeichnen sie jetzt nur zwischen Einträgen (Repeater und Teile ohne Höhe zählen nicht mit). Die übrigen Bilder der Probe 50472456051 (Start, Zustand, Kernel & Start, Updates, Drucker, Theme dunkel und hell, Software) zeigen die Gestaltung wie gedacht. *Veröffentlicht* am 19.12. als `mikos-cockpit 0.42.1.r171-1` (Paketbau 50477469781 mit allen Stufen; „Prüfen“ 50477339384).

**0.42.0 (19.12.) – Durchsicht von Code und Gestaltung umgesetzt** ([APP-PRUEFUNG-2026-12-19.md](berichte/APP-PRUEFUNG-2026-12-19.md); Mike: „alle vorgeschlagenen Punkte umsetzen“).
*Fehler:* Hinweise an einer Stelle (`core/src/issues.rs`, für Kopfzeile, Startseite und Zustand); nach jedem Eingriff wird auch der Zustand neu gelesen; Kacheln und Kopfzeile können rot werden; „Nicht alles lesbar“ statt „In Ordnung“, wenn sich etwas nicht lesen ließ; einfarbiges Icon am Knopf der Sicherung; „In Ordnung“ oben rechts führt zum ersten Hinweis. Dazu: Die Kachel „Snapshots“ führte zum Reiter Aufräumen statt Snapshots.
*Robustheit:* Fristen für lesende Abfragen (`run::limit_for`, 30/120 s, Rückgabe 124); Drucker der Startseite und das Protokoll eines Dienstes im Hintergrund; die Ausgabe eines Eingriffs höchstens zehnmal je Sekunde; nur ein Fenster (`app/src/instance.rs`, Socket im Laufzeitordner).
*Gestaltung:* eine Überschrift für alle Seiten (`SectionHeading.qml`, Icon, auf Wunsch ein Punkt in der Farbe des Zustands), Karten ohne Einzug (Kante mit dem Text), eine Trennlinie, eine Form der Marken; Zustand in sechs Abschnitten mit Balken für den Platz; Kernel & Start in zwei Abschnitten mit einem Raster für die Einstellungen; Ruhezustand nach Treibern und Energie; Erklärtexte mit „Mehr dazu“ (`SysMore.qml`); keine Einleitung mehr über jedem System-Reiter; Startseite: „Was ist neu“ als Zeile (nicht auf frischen Installationen), Kachel „Kernel & Hardware“, „Neu einlesen“ neben der Begrüßung; „…“ nur noch, wo ein Dialog etwas abfragt; Tastenkürzel; Drucker ohne doppelten Knopf; Flathub-Farbe aus dem Farbschema.
*Aufräumen:* Selbsttest in `SelfTest.qml` (Main.qml von 1 334 auf rund 700 Zeilen); leerer Stand aus dem Kern statt 14 Rückfällen in QML (ein Test prüft die Felder); `tidy`, `run_ok`, `write_atomic`, `pacman -Q` und das Öffnen anderer Programme je an einer Stelle; `parse_project` und `Profiles.missingJson` entfernt; Hinweise an Knöpfen über `tip`; `--uebersicht`/`--bericht` (die alten Namen gehen weiter); clippy auch für den App-Teil (in „Prüfen“ bei Pull Requests und Handstart).
*Neu:* Der Installer plant den Prüflauf von Btrfs monatlich ein (`btrfs-scrub@-.timer`; die Start-Probe prüft das). Der Update-Hinweis liest einmal am Tag den Zustand und meldet Platten, Dateisystem und Platz (nicht gescheiterte Dienste).
*Veröffentlicht* am 19.12. als `mikos-cockpit 0.42.0.r170-1` (Paketbau 50469054680: Bau mit Selbsttest, Vorstufe, Prüfung der Vorstufe, beide Start-Proben, Veröffentlichen; „Prüfen“ 50468930739).
**Nicht geprüft (0.42.0):** die neue Gestaltung am Bildschirm über die Bilder der Probe hinaus (Dialoge, schmales Fenster, hell); das Nach-vorn-Holen des Fensters unter Wayland (KWin kann das Fenster statt dessen nur markieren); die Meldung des Zustands in der Taskleiste mit einem echten Befund; Mikes Installation vom 18.12. hat den monatlichen Prüflauf nicht – dort unter System › Zustand „Monatlich prüfen“.

**0.41.0 (19.12.) – Zustand, Sicherung, Start-Einstellungen, Ruhezustand** (Ideen 3 bis 6 aus [IDEEN-2026-12-18.md](berichte/IDEEN-2026-12-18.md)).
(3) *Zustand* (`core/src/health.rs`, Reiter System › Zustand, Kachel auf der Startseite, `mikos-cockpit --zustand` mit Rückgabewert 0/1/2): Platten über `udisksctl dump` (SATA: SMART-Urteil, defekte Sektoren; NVMe: kritische Warnung, Reserve, Verschleiß, Medienfehler über `busctl … SmartGetAttributes`), Fehlerzähler von Btrfs aus `/sys/fs/btrfs/<uuid>/devinfo/*/error_stats`, Platz auf `/` (Hinweis unter 10 GiB, schlecht unter 3 GiB) und EFI-Partition (ab 85 %/95 %), gescheiterte Dienste (System und Benutzer) mit „Protokoll“, Prüflauf (`btrfs-scrub@-.service`/`.timer`; letztes Ergebnis aus dem Journal, weil `btrfs scrub status` ohne Verwalterrechte nicht geht). Gelesen wird im Hintergrund nach dem übrigen Stand der System-Seite – die Seite wartet nicht darauf. Nur lesend; zwei Befehle im Werkzeug: `pruefung-starten`, `pruefung-timer an|aus`.
(4) *Sicherung:* MikOS Cockpit sichert nicht selbst. Es liest `~/.config/kuprc` (Kup ist installiert), zeigt „Nicht eingerichtet / Aktuell / Überfällig“ (über 30 Tage) und öffnet das Modul von Kup (`kcmshell6 kcm_kup`).
(6) *Start-Einstellungen* (System › Kernel & Start): Wartezeit des Bootmenüs (`bootmenue-wartezeit`, feste Werte 1–30 s, nie 0), Zahl der Snapshots im Bootmenü (`bootmenue-snapshots`, 3–10; eine Merkzeile in `/etc/limine-snapper-sync.conf` sagt `mikos-apply`, dass der Wert von Hand gewählt ist), „Neu starten ins UEFI“ (`systemctl reboot --firmware-setup`, ohne Werkzeug; nur wenn `OsIndicationsSupported` es anbietet).
(5) *Ruhezustand* (`core/src/hibernate.rs`, System › Hardware; ab Werk aus): `ruhezustand an` legt das Subvolume `@swap` an, hängt es über `/etc/fstab` unter `/swap` ein und erzeugt dort die Auslagerungsdatei in der Größe des Arbeitsspeichers (Rang 1, hinter zram mit 100); vorher Snapshot, Platzprüfung (Datei und 10 GiB). **Am Start ändert sich nichts** – keine Kernel-Parameter: systemd schreibt den Ort des Abbilds beim Einschlafen in die UEFI-Variable `HibernateLocation`, die Initramfs (mit systemd) liest sie. `ruhezustand aus` nimmt alles wieder weg. Nicht angeboten wird es ohne Btrfs, ohne UEFI, ohne systemd in der Initramfs, bei verriegeltem Kernel (Secure Boot) und bei einer fremden Auslagerung auf der Platte.
*Was die Probe über den Ruhezustand ergab* („Installation prüfen“ mit `ruhezustand=true`, `scripts/test-installation.sh`): drei Läufe am 19.12., alle bestanden – 50444987942 (verschlüsselt), 50446751608 (unverschlüsselt), 50448597782 (verschlüsselt, mit den Fällen nach dem Zurückgehen auf einen Snapshot). Geprüft: einrichten (Auslagerungsdatei 4 GiB bei 4 GiB Arbeitsspeicher, hinter zram); einschlafen (QEMU meldet `SUSPEND_DISK` und schaltet aus); einschalten – bei verschlüsselter Platte nach dem Kennwort – und **in derselben Sitzung aufwachen** (gleiche Start-Kennung, eine Marke im Arbeitsspeicher noch da, danach 20 Lebenszeichen im Sekundentakt); entfernen (alles wie vorher); `btrfs check` ohne Befund. Dazu die Reste, die das Zurückgehen auf einen Snapshot hinterlassen kann: Ein übrig gebliebenes `@swap` mit Auslagerungsdatei übernimmt „Einrichten“ (die Datei wird neu angelegt); ein verwaister Eintrag in `/etc/fstab` hält den Start nicht auf (`nofail`; `swap.mount` gilt dann als gescheitert und steht unter Zustand), „Entfernen“ räumt ihn auf. Start-Einstellungen im selben Lauf: Wartezeit 3 → 10 bleibt nach `limine-update`, Snapshots im Bootmenü 5 → 7 → 4 mit Merkzeile, Unzulässiges abgelehnt.
*Veröffentlicht* am 19.12. als `mikos-cockpit 0.41.0.r166-1` und `mikos-settings 2.r78-1` (Paketbau 50451161934: Bau mit Selbsttest – darunter die Zeile „Selbsttest Zustand“ –, Vorstufe, Prüfung der Vorstufe mit den neuen Befehlen des Werkzeugs, beide Start-Proben, Veröffentlichen; „Prüfen“ 50451038615). In einem ISO steckt die Fassung noch nicht – das letzte ISO ist vom 18.12. (0.39.0); ein neues baut nur Mike.
*Eigenheit virtueller Maschinen:* In QEMU-Maschinen vom Typ q35 setzt der Wachhund der virtuellen Hauptplatine (iTCO) das System kurz nach dem Aufwachen zurück (Lauf 50360052983: zweimal in derselben Sitzung aufgewacht, je 13 Sekunden gelebt, dann meldete QEMU `WATCHDOG`). Die Seite nennt das in solchen Maschinen; die Probe klemmt den Wachhund für diese Phasen ab. **Auf einem echten Rechner ist der Ruhezustand nicht geprüft** – das kann nur Mikes Test zeigen (Testanleitung, Punkte „ab 0.41.0“).
**Nicht geprüft (0.41.0):** der Ruhezustand auf echter Hardware (Treiber, WLAN, Grafik nach dem Aufwachen); SMART an echten Platten (die Auswertung ist mit dem Abzug einer QEMU-Platte und nachgestellten NVMe-Werten getestet); die Anzeige einer wirklich gelaufenen Kup-Sicherung (die Namen der Einstellungen – Gruppe „Kup settings“ mit „Backups enabled“ und „Number of backups“, Gruppen „Plan/N“ mit „Last complete backup“ – stammen aus den Programmdateien von Kup 6.8.4, gelesen in der Probe; das Auswerten ist an einer nachgestellten `kuprc` getestet); „Neu starten ins UEFI“ aus einer Plasma-Sitzung; die Dialoge am Bildschirm.

**0.40.0 (18.12.) – Update-Ampel und Nacharbeiten** (Ideen 1 und 2 aus [IDEEN-2026-12-18.md](berichte/IDEEN-2026-12-18.md); Mike am 18.12.: „1–6 gerne umsetzen“).
(1) *Update-Ampel:* Im Repo `mikos-repo` läuft der Ablauf „Update-Ampel“ (`.github/workflows/ampel.yml`, dreimal am Tag: 05:41, 11:41, 17:41 Uhr MEZ, und von Hand). Er vergleicht die Paketquellen mit dem Stand der letzten Probe (`scripts/ampel.py noetig`); nur bei geänderten Paketen, nach einer gescheiterten Probe oder nach sieben Tagen läuft die Start-Probe (`test-installation.sh`: installieren, starten, über die Tastatur anmelden, abmelden, noch einmal anmelden; rund 15 Minuten), bei einem Fehlschlag einmal wiederholt. Das Ergebnis steht als `stand.json` im Zweig `ampel` (daneben `gut.json`, die letzte bestandene Probe). MikOS Cockpit lädt es bei der Update-Suche (`core/src/ampel.rs`) und vergleicht Fassung für Fassung: grün (genau dieser Stand geprüft), gelb (Probe bestanden, aber anstehende Pakete weichen ab), rot (Probe gescheitert; mit dem, was sich seit der letzten bestandenen geändert hat), ohne Farbe (kein anstehendes Paket gehört zur Probe). Sie sperrt nichts; bei Rot heißt der Knopf „Trotzdem aktualisieren“. Ein roter Stand macht auch den Lauf bei GitHub rot. **Geprüft:** Der erste Lauf (50345210640) hat bestanden und 872 Pakete abgelegt, der zweite (50348351678) hat nur bestätigt; `test-ampel.sh` spielt die Fälle nach (auch gescheiterte Probe ohne Paketliste, zwei Fehlschläge hintereinander, unlesbare Zeilen). **Nicht geprüft:** ein echter roter Lauf bei GitHub und die Anzeige am Rechner.
(2) *Nacharbeiten* (`core/src/followup.rs`, Abschnitt „Nach dem Update“ auf System › Updates): „Neustart empfohlen“ für seit dem Start aktualisierte Teile (systemd, glibc, D-Bus, Firmware, Mesa, NVIDIA, Plasma, Qt, Anmeldebildschirm, PipeWire, NetworkManager) – auch auf der Startseite; Dienste aus seit dem Start aktualisierten Paketen, die davor gestartet wurden, mit „Dienste neu starten“; abgelegte Einstellungsdateien unter `/etc` (`.pacnew`, `.pacsave`) mit Erklärung, „Unterschied“ (eigener Zeilenvergleich), „Verwerfen“ und – außer bei geschützten Dateien – „Übernehmen“. Drei neue Befehle in `system-aendern`: `vorlage-verwerfen`, `vorlage-uebernehmen`, `dienste-neustarten` (Kopie unter `/var/lib/mikos-cockpit/abgelegt`, kein Snapshot). **Nicht geprüft:** der Dialog „Unterschied“ am Bildschirm (im Selbsttest wird nur sein Text geprüft); „Dienste in alter Fassung“ an einem echten Update (das Format `systemctl show --timestamp=unix` ist nachgestellt; weicht es ab, meldet die Seite nichts statt Falsches).
| Drucker | wie gehabt |
| (Logo oben links) | Info: Fassung, Tastenkürzel, Lizenz, Bericht kopieren |
| (Strg+K) | Suche über alle Seiten: Ziele in `core/data/suche.txt`, Rangfolge in `core/src/search.rs`; springt zum Abschnitt |

**Programm-Kacheln sauber beschnitten** (`mikos-symbole` ab r13, 17.12.): Die Gipfel im Grund der 27 Kacheln standen in Plasma über die Kachel hinaus – der SVG-Zeichner von Qt beachtet `clip-path` nicht. In der hellen Darstellung war das als grauer Streifen unter jedem Programm-Icon zu sehen (aufgefallen am Bild der Probe). Jetzt rechnet `erzeugen.py` die Form aus; der Paketbau lehnt Beschneidungspfade, Masken und Filter ab.

**Eigene Symbole und Mauszeiger** (seit 15.12.): `MikOS-Dark`/`MikOS-Light` und die Zeiger `MikOS-Schnee` (Vorgabe)/`MikOS-Nacht` aus dem Paket `mikos-symbole` – Ordner und Orte, 28 Ordner-Themen, Geräte, 14 Programme, Helium, Dateitypen, Embleme, Dialoge, dazu Leiste, Aktionen und Einstellungen als Linie, die dem Farbschema folgt. Das Paket `mikos-icons` (Colloid-Icons) ist entfernt; der Rest erbt von Breeze. Einzelheiten: [SYMBOLE.md](SYMBOLE.md).

**Ohne Colloid-kde und Kvantum** (seit 15.12.): Farbschemas `MikOSDark`/`MikOSLight` (mikos-settings; Quelle `branding/color-schemes/erzeugen.py`), Plasma-Stil `MikOS` (Paket `mikos-stil`: die deckenden Flächen aus dem Breeze-Stil von libplasma, beim Bau kopiert; folgt dem Farbschema, deshalb derselbe Stil für hell und dunkel), Anwendungsstil und Fensterdekoration Breeze. Die Vorgaben nennen kein Kvantum-Theme mehr; MikOS Cockpit behandelt Kvantum als freiwilligen Bestandteil (eigene Themes mit Kvantum gehen weiter). Auch GTK-Programme nutzen seit dem 15.12. Breeze (`breeze-gtk`): kde-gtk-config schreibt die Farben des Farbschemas nach `~/.config/gtk-3.0` und `gtk-4.0` (`colors.css`), deshalb ist das GTK-Theme hell wie dunkel `Breeze`. `mikos-look` und Cockpit kopieren nichts mehr nach `~/.config/gtk-4.0`; das Paket `mikos-theme-gtk` ist entfernt. Gesehen in der Probe mit Anmeldung: Plasma legt in beiden Ordnern `colors.css`, `gtk.css` (eine Zeile `@import 'colors.css';`), `settings.ini`, `window_decorations.css` und `assets` an; nach dem Wechsel auf Hell stehen dort `#f8fafc` und `#3f6fb5`. Von Colloid ist nichts mehr übrig.

**Seit der Gesamtprüfung (0.33/0.34, 16.12.):** ohne Kvantum (acht Einstellungen statt neun); Begriffe nach der Wortliste in [VORGABEN.md](VORGABEN.md) (Update, Icon, Theme, Wallpaper); „Mein Desktop“ nennt Werte wie die Systemeinstellungen (Kennung in der Kurzinfo); deutsche Kurztexte für die Empfehlungen; häufige Meldungen fremder Werkzeuge werden erklärt (`system::explain`); Wallpaper › Anmeldebildschirm mit Regler für die Größe (50–200 %, `sddm-hintergrund groesse`); gelesene App-Daten liegen in `~/.cache/mikos-cockpit/software`; `mikos-cockpit --zeiten` misst das Einlesen je Seite, der Paketbau bricht über 400 ms ab.

**0.39.0 (18.12.) – Anmeldebildschirm: Plasma Login Manager:** Wallpaper › „Für die Anmeldung übernehmen“ ruft jetzt das Werkzeug `anmeldung-hintergrund` von `mikos-settings` (schreibt das Bild in `/etc/plasmalogin.conf`); der Stand kommt aus dieser Datei (`core/src/login.rs`). Der Größenregler ist weg – dafür der Knopf „Anmeldebildschirm einstellen“, der das Modul der Systemeinstellungen öffnet (`kcmshell6 kcm_plasmalogin`). Vorgaben `LOGIN_*` statt `SDDM_*`.

**0.38.4 (17.12.) – die Firmware-Kachel merkt sich die letzte Suche:** Mike: Nach einem Update zeigt die Kachel „Firmware“ alles richtig, nach einem Neustart wieder „Nicht geprüft“. Ursache: Das Ergebnis der Firmware-Suche stand nur im Fenster. Jetzt wird jede gelungene Suche gemerkt (`~/.local/share/mikos-cockpit/firmware-stand.json`, `firmware::save`) und beim Einlesen gezeigt, solange im Fenster nicht selbst gesucht wurde – auf der Startseite „Aktuell – geprüft heute um 20:55 Uhr“, unter System › Updates „… Zuletzt gesucht heute um 20:55 Uhr.“ Das Ergebnis gilt eine Woche; standen Updates aus, nur bis zum nächsten Neustart (`btime` aus `/proc/stat`), weil viele erst dabei geschrieben werden. Geprüft: Tests im Kern und der Bau; **nicht** an einem Rechner mit fwupd-Geräten gesehen (die Probe-VM hat keine) – steht in der Checkliste.

**0.38.3 (17.12.) – Stand des Update-Hinweises auf der Startseite:** Mike nach der Neuinstallation vom ISO: Die Kachel „Updates“ zeigte „Unbekannt“, obwohl der Hinweis in der Taskleiste gesucht hatte und „aktuell“ meldete – auch nach „Neu einlesen“. Ursache: Hinweis und Fenster sind zwei Programme, und nach einer frischen Installation steht im Protokoll von pacman kein vollständiges Update. Jetzt merkt sich der Hinweis jede gelungene Suche (`~/.local/share/mikos-cockpit/hinweis-stand.json`, `notice::save`), und Startseite und Knopf oben zeigen diesen Stand, solange im Fenster nicht selbst gesucht wurde („vom Update-Hinweis geprüft, heute um 18:42 Uhr“). Er gilt höchstens einen Tag und nur, bis sich der Paketbestand ändert. In der Probe mit echtem Plasma gesehen (Lauf 50128742698): Kachel „Aktuell – vom Update-Hinweis geprüft, heute um 19:49 Uhr“, Knopf oben „Aktuell“. Dazu auf der Seite „Installieren“ (wirkt mit dem nächsten ISO): breitere Karte für die Schritte, zu lange Namen werden gekürzt; im Live-System öffnet das Fenster maximiert.

**0.38.2 (17.12.) – Installieren mit der Tastatur:** Die Schreibmarke steht beim Öffnen der Seite im Feld „Voller Name“; Tab führt durch alle Angaben bis „MikOS installieren“, nach der Installation liegt der Fokus auf „Neu starten“ (Eingabetaste). Anlass: Die ISO-Prüfung fährt die Installation über die Tastatur – seit die Begrüßung MikOS Cockpit öffnet, über diese Seite (der erste ISO-Bau mit 0.38.1 scheiterte daran, dass die Prüfung noch ins Terminal tippte; die Seite selbst war da schon zu sehen: Platte gelesen und gewählt). Die Begrüßung wartet jetzt, bis das Design eingerichtet ist – sonst stand das Fenster in hellen Farben da.

**0.38.1 (17.12.) – neues Standard-Wallpaper:** „MikOS Gipfel (hell und dunkel)“ ist der Standard (Mike, 17.12.): `WALLPAPER_PATH=/usr/share/wallpapers/MikOS-Gipfel-Tag-und-Nacht` in `defaults.conf`, in `mikos-look` und im Layout des Global Theme. Dunkel sieht es aus wie bisher, hell ist es hell – Plasma wechselt selbst. Auf bestehenden Installationen ändert sich nichts: Ein gesetztes Wallpaper bleibt. Die Abfrage „geänderte Vorgaben“ (`changes.rs`) kennt nur die Einstellungen des Themes, nicht das Wallpaper – wer das neue will, wählt es unter Aussehen › Wallpaper oder ruft `mikos-look` auf. „Mein Desktop“ zeigt das bisherige dann als Abweichung von der Vorgabe. Das bisherige „MikOS Gipfel“ bleibt als eigenes Wallpaper. Die Vorschau (Wallpaper-Liste, „Mein Desktop“) nimmt in einer dunklen Darstellung die dunkle Fassung eines Pakets (`wallpaper::best_package_image_in`, `dark_now`); „Für die Anmeldung übernehmen“ nimmt immer die dunkle.

**0.38.0 (17.12.) – Seite „Installieren“ (wirkt erst mit dem nächsten ISO):** Im Live-System des ISO hat MikOS Cockpit einen Reiter „Installieren“ (nur dort: `/run/archiso` und der Installer unter seinem festen Pfad). Er fragt ab, was `mikos-installieren` sonst im Terminal fragt – Platte, Rechnername, Benutzer, Passwort, Verschlüsselung –, prüft nach denselben Regeln (`core/src/installer.rs`, 7 Tests; ein Test vergleicht die Schritte mit dem Skript im Repo) und startet den Installer mit `sudo -n systemd-inhibit … mikos-installieren --antworten DATEI`. **Installiert wird unverändert von `mikos-installieren`: ganze Platte, automatisch aufgeteilt.** Die Datei mit den Antworten liegt im Laufzeitordner des Benutzers (0600) und wird gelöscht, sobald der Installer die Platte anfasst. Während des Laufs: Schritte, letzte Zeile, Ausgabe zum Aufklappen, vier Bilder zu MikOS. Der Installer nennt die Platten jetzt mit `--platten` (eine Quelle für Terminal und Oberfläche) und liest Antworten mit „=“ am Ende richtig (vorher ging das Zeichen verloren). Live-System: Der Autostart öffnet MikOS Cockpit auf dieser Seite; das Icon „MikOS installieren“ ebenso, daneben „MikOS installieren (Textmodus)“ für den bisherigen Weg. **Geprüft:** Kern-Tests und der Selbsttest im Paketbau (nachgestelltes Live-System, Attrappen für sudo und den Installer). **Noch nicht geprüft:** die Seite in einem echten Live-System – das zeigt erst der nächste ISO-Bau (ISO-Prüfung) und Mikes Test. Der Weg im Terminal ist unverändert und bleibt der, den die Proben fahren.

**0.37.0 (17.12.) – Farbtöne und Wallpaper:** Zwei weitere dunkle Farbschemas, `MikOSMitternacht` (fast schwarz, Eisblau bleibt) und `MikOSFjord` (Blaugrün, Akzent Gletschergrün); Quelle wie bisher `branding/color-schemes/erzeugen.py`, genannt in `defaults.conf` unter `DARK_COLOR_SCHEMES`. Aussehen › Theme zeigt sie als Zeile „Farbton“ (nur das Farbschema wechselt; Icons, Plasma-Stil und GTK sind die der dunklen Darstellung; aus der hellen heraus wird zuerst auf dunkel umgestellt; der Stand davor wird festgehalten). Als Befehl: `mikos-cockpit --darstellung farbton=MikOSFjord`. Beim Wechsel Hell → Dunkel gilt wieder „MikOS Dunkel“ (der zuletzt gewählte Farbton wird nicht gemerkt). Vier neue Wallpaper in `mikos-settings` (Quelle `branding/wallpaper/erzeugen.py`, läuft von Hand): Nordlicht, Grat, Höhenlinien (hell und dunkel), Gipfel (hell und dunkel). Die beiden mit heller und dunkler Fassung wechselt Plasma selbst mit der Darstellung (`contents/images` und `contents/images_dark`). **Das Standard-Wallpaper ist unverändert „MikOS Gipfel“** (nur dunkel) – ob „Gipfel (hell und dunkel)“ der Standard wird, entscheidet Mike.

**0.36.0 (17.12.) – „Was ist neu“:** (1) *Vor dem Update:* Stehen Pakete an, zeigt System › Updates, was ein Update von MikOS Cockpit bringt (Einträge aus `core/data/neuigkeiten.json`, geholt aus dem Repo), und die Meldungen von Arch Linux seit dem letzten vollständigen Update, mit Knopf „Lesen“ (öffnet archlinux.org im Browser). (2) *Danach:* Die Startseite zeigt die Einträge der neuen Fassung, bis „Gelesen“ gedrückt ist (Merkzettel `~/.local/share/mikos-cockpit/neuigkeiten-gelesen`). (3) *Verlauf:* die letzten zwölf Paketvorgänge aus dem Protokoll von pacman, jeder mit dem Snapshot unmittelbar davor – ein Klick führt zu den Snapshots und hebt ihn hervor. Logik in `core/src/news.rs` (11 Tests), im Paketbau mit nachgestelltem curl geprüft. **Regel:** Jede neue Fassung von MikOS Cockpit bekommt einen Eintrag in `neuigkeiten.json` (in ganzen Sätzen, für Benutzer geschrieben); fehlt er, scheitert der Test `die_mitgelieferten_neuigkeiten…` und damit „Prüfen“.

**0.35.6 (17.12.):** Update, während die Paketquelle gerade aktualisiert wird: Antwortet sie mit „404“, holt das Werkzeug die Paketliste neu und versucht es genau einmal noch (nach 20 Sekunden); bei jedem anderen Fehler bleibt es bei dem einen Lauf. Der Paketbau prüft das mit einem nachgestellten pacman. Dazu in `mikos-repo`: Abgelöste Pakete bleiben mindestens 24 Stunden in der Paketquelle liegen (`aufgehoben.txt`).

**0.35.5 (17.12.):** `mikos-cockpit --darstellung hell|dunkel` – der Schalter Hell/Dunkel der Seite Aussehen › Theme als Befehl (dieselbe Funktion des Kerns, keine Verwalterrechte). Anlass: Die Probe mit Anmeldung fotografiert damit die helle Darstellung so, wie der Knopf sie einstellt.

**0.35.4 (17.12.):** Kleinigkeiten aus der Durchsicht vom 17.12. ([REVIEW-2026-12-17.md](berichte/REVIEW-2026-12-17.md)): Die Fassung eines Kernels wird auf System › Kernel & Start nicht mehr trotz freiem Platz gekürzt; drei Texte folgen der Wortliste (Update, Icon); der Kern verbietet `unsafe` jetzt im Quelltext (`#![forbid(unsafe_code)]`).

**0.35.3 (17.12.):** Die Seite System › Updates listet auch Flatpak-Updates (`system::check_flatpak_updates`: `flatpak remote-ls --updates` je Installation, für alle Benutzer und nur für den Benutzer; die Suche läuft neben `checkupdates` her, dauert also nicht länger). „Jetzt aktualisieren“ ist da, sobald irgendetwas ansteht – auch nur ein Flatpak, auch noch einmal nach einem teilweise gelungenen Update. Stehen nur Updates für Apps aus, die allein für den Benutzer installiert sind, geht es ohne Passwort und ohne Snapshot (`plan` ohne Befehl, `update_user_only`). Flatpak wird auch aktualisiert, wenn nur Laufzeiten installiert sind (vorher blieb deren Update stehen). Selbsttest im Paketbau mit einem nachgestellten Flatpak-Update.

**0.35.2 (17.12.):** ergänzende Findings ([FINDINGS-2026-12-17.md](berichte/FINDINGS-2026-12-17.md)): Updates und Firmware kennen einen dritten Ausgang „teilweise“ (`system::Outcome`; Warnung statt grüner Meldung); nach einem Firmware-Update steht je Gerät da, was daraus wurde; AppImages: ein Download zur Zeit (Dateisperre), eigener Auspack-Ordner je Prüfung, Fehler beim Entfernen werden gemeldet; **in einer Sitzung, die aus einem Snapshot gestartet ist, ändert MikOS Cockpit nichts am System** (Rückfrage und `system-aendern` lehnen ab). Mindestversion von Rust 1.89.

**0.35 (16.12.):** Firewall-Kachel (nur lesend, aus Dateien: `core/src/firewall.rs`); Firmware-Updates suchen und nach Rückfrage einspielen (`core/src/firmware.rs`, `mikos-cockpit --firmware`; fester Befehl `fwupdmgr update`, die Rechte prüft fwupd); geänderte MikOS-Vorgaben werden auf der Startseite angeboten, nur für Einstellungen, die noch auf der alten Vorgabe stehen (`core/src/changes.rs`, gemerkt in `~/.local/share/mikos-cockpit/vorgaben-gesehen.conf`). Geprüft: Paketbau 49780465046 grün; Startseite fotografiert (Probe 49782024019); mit echtem fwupd 2.1.10 ohne Dienst endet die Suche nach 58 ms mit einem erklärten Satz, die Firewall-Zeile folgt `ufw.conf` und der Verknüpfung des Dienstes (Probe 49783581321, `probe-firmware.sh`). Am echten Rechner noch nicht gesehen: Firmware-Suche mit laufendem fwupd, Einspielen, Öffnen der Firewall-Seite, der Hinweis auf geänderte Vorgaben (nur mit Tests belegt).

Dazu `mikos-cockpit --hinweis`: Symbol immer in der Taskleiste (seit 0.32.3, Wunsch vom 16.12.), mit Punkt und Meldung, wenn Updates anstehen
(Autostart in Plasma).

Regeln für Eingriffe ins System (gelten für alles Neue): erst zeigen, dann tun; Snapshot davor,
wo er Sinn hat; nur fest eingebaute Befehle über die Passwortabfrage (`system-aendern`); laufender
und letzter Kernel nicht entfernbar. Einzelheiten und Begründungen: [SICHERHEIT.md](SICHERHEIT.md).

Für die Arbeit am Quelltext: kein `cargo fmt`; das Programm darf kein AVX-512 enthalten (`%zmm`);
nach einer neuen Fassung in `Cargo.toml` lokal bauen, damit `Cargo.lock` mitkommt; die Oberfläche
läuft in der Entwicklungsumgebung nicht – sie wird auf dem Zweig und im Paketbau geladen
(`packages/mikos-cockpit/pruefung/`, scheitert an QML-Warnungen) und dort fotografiert.

## Installer (`mikos-installieren` im Live-System)

UEFI, EFI-Partition 2 GiB unter `/boot`, Btrfs mit Subvolumes, Snapper, Limine, Deutsch. Seit 0.44.0
(20.12.2026, Mike: „Deine vorschläge aus bereich A und B würde ich umsetzten“): **Vorab-Prüfung** (UEFI,
Secure Boot, Netz, Netzteil, Arbeitsspeicher; SMART je Platte); **Art**: ganze Platte, größter freier Bereich
(etwa neben Windows; nichts wird verkleinert) oder „MikOS neu installieren, `/home` behalten“ (Snapshot von
`@home` vorher, Einstellungen behalten oder nach `~/MikOS-alte-Einstellungen-…`); **Tastatur** (de ohne
Tottasten, de, at, ch) und **Zeitzone**; **Wiederherstellungsschlüssel** bei Verschlüsselung (einmal angezeigt,
QR-Code); **Aussehen** (hell/dunkel, Farbton, Icons, Wallpaper – gesetzt beim ersten Anmelden) und
**Programme** aus der Empfehlungsliste; **zweite Platte** als `/home`, Datenplatte `/daten` oder eingebunden (seit 22.12. kommt sie beim Neuinstallieren mit
„Dateien behalten“ von selbst wieder dazu – gelesen aus `/etc/fstab` und `/etc/crypttab` des bisherigen Systems);
Windows auf irgendeiner Platte kommt ins Bootmenü; **verständliche Fehler** mit Schritt, „Platte verändert ja/
nein“, „Protokoll speichern“ und „Nochmal versuchen“. Zurückgestellt: TPM (C9), Antwortdatei vom Stick (C10);
keine manuelle Partitionierung, keine Offline-Installation.
Proben: `installer.yml` mit Eingabe `variante` (behalten, neben-windows, zweite-platte und behalten-zweite mit `zweite_art`). Start aus einem Snapshot mit beschreibbarer Schicht im Arbeitsspeicher (Hook `sd-btrfs-overlayfs`,
von `mikos-apply` eingetragen). **Auf Wunsch verschlüsselt** (LUKS2, Kennwort beim Start; `/boot` bleibt offen). Secure
Boot ist nicht eingerichtet.

## Was geprüft ist – und was nicht

Stand 16.12.2026. „Bau“ heißt: im Paketbau auf GitHub, in einem Container bzw. in QEMU.

| Thema | Im Bau geprüft | Offen (nur am echten Rechner zu sehen) |
|---|---|---|
| Paketbau mit Vorstufe | sechs Läufe am 15.12.; ein gescheiterter Stand (fehlendes fakeroot) blieb unveröffentlicht | – |
| Start-Probe | Installation, Bootmenü mit beiden Kerneln und Snapshots, erster Start bis SDDM; seit 16.12. **Start aus einem Snapshot** (über die Tastatur im Bootmenü gewählt): älterer Stand läuft, System beschreibbar, nur das erwartete „Remount Root“ scheitert, Snapshot unverändert, `/home` unberührt; danach gewöhnlicher Start, `btrfs check` ohne Befund (Lauf 49832721226) | Anmelden und Arbeiten in einem Snapshot-Start; „Wiederherstellen“ |
| Verschlüsselung | Installation; Kennwortabfrage im MikOS-Startbild (Bild angesehen); Kennwort mit deutscher Tastenbelegung getippt (y, z, -), entsperrt, SDDM erreicht; Snapshot-Start wie oben mit verschlüsselter Platte | echte Hardware |
| ISO-Prüfung (`iso-probe.sh`, 16.12.) | gegen das ISO vom 15.12. (Lauf 49822032402): Start mit UEFI, Live-System meldet SDDM, Plasma, Begrüßung, Netz; Installation über die Tastatur in 4 Minuten; erster Start, Bestand vollständig. Richtig beanstandet: Dem alten ISO fehlen die MikOS-Pakete im Live-System (kamen erst danach). Gegenproben: beschädigtes ISO und Start ohne Medium → gescheitert; ohne QEMU → „nicht geprüft“ | – |
| Update-Hinweis | lädt, zählt wie `checkupdates`, läuft nur einmal je Sitzung, 45 MiB | Symbol, Kurzinfo, Menü, Meldung in Plasma; Verschwinden nach dem Update |
| Snapshots in Cockpit | Seite fotografiert (Liste, „im Bootmenü“); Rückfragen; anlegen, ablehnen, löschen, aufräumen mit echtem snapper auf Btrfs | Seite bedienen; „Wiederherstellen“ (Werkzeug von Limine); Verhalten, wenn aus einem Snapshot gestartet |
| AppImages, Quellen 2. Stufe | echte Abfragen bei Codeberg und GitLab; ein AppImage von Codeberg geladen und aufgenommen (OpenRGB); zsync und feste Adresse nur mit nachgestellten Antworten | Laden von GitLab; zsync-Adresse und feste Adresse an echten Servern; Seite bedienen |
| AppImages, 1. Stufe | echtes Projekt von GitHub geladen und geprüft | Datei wählen, ziehen, Fortschritt, Dialoge; echtes Update alt → neu |
| System-Seite nach dem Aufteilen (0.31.1) | lädt ohne QML-Meldungen; Kernel- und Snapshot-Teil fotografiert | alle Teile einmal durchklicken |
| Symbole und Mauszeiger (mikos-symbole r2) | Paketbau 49513193735: 452 Symbole, 1465 Verweise, je 115 Zeigernamen; KDE (`kiconfinder6`) findet 38 Namen aus Leiste, Menüs, Dateitypen und Geräten im Thema, den Rest bei Breeze; Linien mit Qt und ersetztem Farbschema gezeichnet und angesehen (hell und dunkel); Zeiger laden über libXcursor in mehreren Größen | alles in Plasma ansehen: Leiste, Menüs, Dolphin, Systemeinstellungen, Zeiger in allen Formen und am Anmeldebildschirm; GTK-Programme |
| Design ohne Colloid-kde und Kvantum (15.12.) | Paketbau grün; Probe mit Anmeldung in QEMU (`installer.yml`, Eingabe `desktop`): Arbeitsfläche, Startmenü, Dolphin, Systemeinstellungen und helles Farbschema fotografiert und angesehen – Leiste und Startmenü deckend in der Fensterfarbe, Symbole der Leiste und der Programme sind die von MikOS, Zeiger MikOS-Schnee, Breeze mit MikOS-Farben, hell wie dunkel lesbar | am echten Rechner: Skalierung, Unschärfe-Effekt mit echter Grafikkarte, GTK-Programme, eigene Akzentfarbe; in der Probe ist die Oberfläche englisch (im Container fehlen die deutschen Sprachdaten – am ISO nicht) |
| GTK mit Breeze (15.12.) | Paketbau grün; Probe mit Anmeldung: Plasma schreibt `colors.css` und `gtk.css` für GTK 3 und 4, nach dem Wechsel auf Hell mit `#f8fafc`/`#3f6fb5`. **Fehler von Mike gefunden (ISO 19:39):** GTK-Demo dunkel ohne Rahmen und Hintergrund. Ursache vermutlich die Kopie `~/.themes/Breeze` von mikos-look: Sie hatte Vorrang vor dem System, ihre dunkle Fassung verweist auf `../../Breeze-Dark`, das dort fehlte. Seit Cockpit 0.32.2 und mikos-settings vom 15.12. abends keine Kopie mehr; Flatpak nimmt die Erweiterung `org.gtk.Gtk3theme.Breeze` von Flathub | GTK-Programme nach der Korrektur ansehen |
| Eigener Anmeldebildschirm (15.12., `mikos-sddm` 2.r…) | Proben mit dem echten Greeter im Testmodus (`probe-sddm.sh`, Läufe bis 49639557899): Sperrbild mit Uhr und deutschem Datum, Anmeldung, abgelehnte Anmeldung (rot, Feld wackelt), Benutzerwechsel, Initialen statt Standardgesicht, Auswahl von Sitzung, Belegung und Ein/Aus, deutsche Bildschirmtastatur. Paketbau 49642169821 grün | 16.12.: Mike hat sich angemeldet. Korrigiert: Passwortfeld mittig unter dem Namen; Größe nach der Pixeldichte des Bildschirms statt nach der Auflösung (war auf dem 5120×1440 zu groß), `[Layout] scale` für eigene Anpassung. Von Mike bestätigt: Größe auf beiden Bildschirmen, Knöpfe unten (Ein/Aus usw.). Offen: Wechsel vom alten Paket (gewählter Hintergrund wird mitgenommen), Hintergrund aus dem Cockpit |
| Installer 0.44 (20.12.) | `installer.yml` je Variante, alle grün: verschlüsselt mit Wiederherstellungsschlüssel (öffnet die Platte, steht nicht im Protokoll; 50587679687); „behalten“ verschlüsselt mit Tastatur at und Zeitzone Europe/Vienna – unbekannter Benutzer vor jeder Änderung abgelehnt, Datei und Besitzer in `/home` erhalten, Snapshot `@home-vor-…`, erster Start (50587681118); neben einer Windows-Attrappe im freien Bereich – Windows-Partitionen unverändert (Prüfsummen), Eintrag „Windows“ übersteht `limine-mkinitcpio` und die Snapshot-Einträge (50588553112); zweite Platte als `/home` verschlüsselt, beim Start mit der Schlüsseldatei entsperrt (50588767783), als `/daten` (50589158508), ext4 eingebunden, Datei unverändert (50589160098) | Seite „Installieren“ bedienen (erst mit neuem ISO); Tastatur im Live-System umschalten; QR-Code ansehen; echtes Windows starten (auch mit BitLocker); Programme und Aussehen nach der ersten Anmeldung |
| „Dateien behalten“ mit zweiter Platte (22.12., wirkt ab dem nächsten ISO) | `installer.yml`, Variante `behalten-zweite`: erste Installation mit zweiter Platte, danach „behalten“ – Datenplatte unverschlüsselt wieder eingebunden (50990498698); `/home` auf der verschlüsselten zweiten Platte erhalten, mit Snapshot (50995871698); `behalten` ohne zweite Platte unverändert grün (50990502752) | echte Platten |
| MikOS Cockpit in Bildern (22.12.) | Ablauf „Prüfen“, Job „App“: 47 Bilder in der Optik von Plasma (dunkel, hell, schmal, sehr breit, Live-System) mit Beispieldaten, angesehen; der Kopf passt in sechs Breiten (Selbsttest) | bedienen am echten Rechner |
| Energie/TLP | Umstellen und zurück | echtes Notebook; Ladegrenze (HP: zurückgestellt) |
| OnlyOffice-Flatpak, Helium, Firewall mit Netzwerkdrucker | Pakete, Starter | erster Start am Rechner |

Checkliste zum Abhaken: Issue-Vorlage „ISO-Test“ (`.github/ISSUE_TEMPLATE/iso-test.md`).

## Offen

- **Mike:** Test am Notebook (siehe Tabelle); zweiter Rechner oder VM zum Ausprobieren von
  „Wiederherstellen“ und der Verschlüsselung. In GitHub: Beschreibung, Topics und Vorschaubild der Repos
  setzen (Vorschläge in [REVIEW-2026-12-17.md](berichte/REVIEW-2026-12-17.md); über die Schnittstelle lässt
  sich das aus der Arbeitsumgebung von Claude nicht setzen – versucht am 17.12.).
- **Paketlisten durchgesehen (17.12., [PAKETE-2026-12-17.md](berichte/PAKETE-2026-12-17.md)):** `mikos-desktop`
  ohne Oxygen (167 MiB) und mit `tesseract-data-deu`/`-eng` – tesseract ist eine feste Abhängigkeit von
  Spectacle, pacman wählte als Sprachpaket sonst Afrikaans. Die beiden Pakete stehen auch in der Liste des
  Installers: Nur dann nimmt pacman sie *statt* Afrikaans – mit dem ISO vom 17.12. kommt es noch zusätzlich mit
  (7,5 MiB). Auf einem schon installierten Rechner bleiben Oxygen (danach unter System › Aufräumen als
  verwaist) und `tesseract-data-afr` liegen. **`base-devel` und `git` bleiben drin** (Mike, 17.12.2026) –
  nicht ungefragt streichen. Sie werden bei der Installation aus dem Netz geladen (285 MiB auf der Platte) und
  stecken nicht im ISO, ändern dessen Größe also nicht.
- **Aus den Vorschlägen der Durchsicht umgesetzt (17.12., von Mike freigegeben):** Dependabot auch für die
  Bausteine der Abläufe in beiden Repos (einmal im Monat, siehe [DEPENDABOT.md](DEPENDABOT.md)); der ISO-Bau
  warnt ab 1950 MiB (ab 2000 MiB legt er das ISO in Teilen ab); Bild der hellen Darstellung über den Schalter
  der App. Nicht umgesetzt: clippy für den App-Teil (geringer Nutzen).
- **Von Mike nach der Installation vom ISO (17.12., abends) gemeldet:** (1) „Vulkan Cube“ und „Vulkan Cube PP“ im
  Startmenü – Vorführprogramme aus `vulkan-tools`, das MikOS Cockpit wegen `vulkaninfo` braucht (Seite Vela). Seit
  `mikos-settings` r76 ausgeblendet wie die Entwicklerwerkzeuge von Qt (`menue-ausblenden`, Hook); der Paketbau
  prüft, dass Werkzeug und Hook dieselben Einträge nennen. (2) Dolphin, Rechtsklick auf einen Ordner: „Open Folder
  With“ auf Englisch. Das ist kein Fehler von MikOS: Der Text steht in KIO (`libKF6KIOWidgets`, kio 6.33.0), und der
  deutsche Katalog `kio6.mo` dieser Fassung enthält ihn nicht (Probe 50144541646). Zu erwarten ist, dass die
  Übersetzung mit einer späteren Fassung der KDE Frameworks über `pacman -Syu` kommt (nicht nachgeprüft, ob sie bei
  KDE schon vorliegt); nichts geändert – ein eigener Katalog würde die Übersetzung von KIO
  einfrieren. (3) Kachel „Updates“ zeigte „Unbekannt“ – behoben mit 0.38.3 (siehe oben).
- **X-Server bei Arch, 17./18.12. – Anmeldung ohne Maus und Tastatur (von Mike gemeldet):** Arch brachte
  `xorg-server 26.1.0-1` (vorher 21.1.26) zunächst ohne passenden Eingabetreiber: `xf86-input-libinput 1.5.0-1` ist
  für die Schnittstelle 24 gebaut, der neue Server verlangt 26 und lädt den Treiber nicht – im Arch-Forum mit genau
  dieser Meldung beschrieben. In der Nacht zum 18.12. nachgebaut (Treiber `1.5.0-3` um 01:15 UTC, Server `26.1.0-4`
  um 01:19 UTC). **Wozu MikOS den X-Server hat:** Die Sitzung läuft unter Wayland, aber der Anmeldebildschirm nicht –
  SDDM startet ihn in der Vorgabe unter X11 (`DisplayServer=x11`), und `sddm` verlangt `xorg-server` als Paket.
  Dazu kommt `xorg-xwayland` (eigenes Paket, für Programme, die nur X11 können). Geprüft am 18.12. mit frischen
  Installationen (Läufe 50232482294 und 50230899432): mit dem heutigen Stand gelingt die Anmeldung über die
  Tastatur unter X11; mit `DisplayServer=wayland` und KWin als Fensterverwalter des Anmeldebildschirms ebenfalls,
  das Bild ist dasselbe. Die Maus prüft die Probe nicht. Neu in „Installation prüfen“: Die Probe meldet sich
  wirklich über die Tastatur an (vorher nur ein Bild) und hat die Auswahl `anmeldung` (wayland, x11).
  **Entscheidung von Mike (18.12.): Anmeldebildschirm auf Wayland** – umgesetzt in `mikos-sddm`
  (`/etc/sddm.conf.d/zz-mikos.conf`: `DisplayServer=wayland`, `CompositorCommand=kwin_wayland --drm
  --no-lockscreen --no-global-shortcuts --locale1`; `kwin` ist jetzt Abhängigkeit). Der X-Server bleibt
  installiert (von `sddm` verlangt), wird aber nicht gestartet. Zurück auf X11: `/etc/sddm.conf.d/zzz-x11.conf`
  mit `[General]` und `DisplayServer=x11`. Nicht prüfbar aus der Probe und am Rechner anzusehen: die Größe auf
  Mikes großem Monitor (unter X11 von ihm abgenommen), mehrere Bildschirme, Bildschirmtastatur, Mauszeiger-Theme.
  Das Live-System des ISO bleibt, wie es ist (eigene Paketliste mit `xorg-server`, automatische Anmeldung).
  **Geprüft mit `mikos-sddm 2.r20-1` (Lauf 50241111714):** Anmelden über die Tastatur, Maus, Abmelden, neuer
  Anmeldebildschirm, zweite Anmeldung – alles gelungen. **Bekannter Mangel (Lauf 50235803221):** Vom
  Anmeldebildschirm mit Strg+Alt+F3 auf die Textkonsole und mit Strg+Alt+F1 zurück – der Bildschirm bleibt schwarz,
  Eingaben kommen nicht an. Aus der Sitzung heraus klappt derselbe Wechsel (Lauf 50237283467), es liegt also nicht
  an der Maschine der Probe. Abhilfe: auf der Textkonsole `sudo systemctl restart sddm`. Zu SDDM unter Wayland
  gibt es weitere Berichte über schwarze Bildschirme (Abmelden, Nvidia); SDDM nennt die Betriebsart selbst
  „experimentell“. Das hätte vor der Empfehlung geprüft gehört – nachgeholt.
  „Installation prüfen“ fährt jetzt: anmelden (Tastatur), Maus bewegen, abmelden, zweite Anmeldung, Textkonsole
  aus der Sitzung; Auswahl `anmeldung` (wayland, x11, plm) und `konsole` (Textkonsole vor der Anmeldung).
- **Frage von Mike (18.12.): ein Login-Manager, der nur auf Wayland aufsetzt?** Geprüft: der **Plasma Login
  Manager** von KDE (`plasma-login-manager 6.8.4`, Nachfolger von SDDM, aus SDDM hervorgegangen; mit
  `mikos-desktop` schon installiert, Dienst `plasmalogin.service` nicht eingeschaltet). Aus der Probe: verlangt
  keinen X-Server (nur XWayland über plasma-workspace), startet KWin und den Anmeldebildschirm als Dienste des
  Benutzers `plasmalogin`, Bildschirmtastatur `plasma-keyboard`; das Paket enthält keine QML-Dateien – eine
  eigene Oberfläche wie unser Theme „mikos“ geht damit nicht. Lauf 50243224432 (`anmeldung=plm`): anmelden,
  abmelden, zweite Anmeldung gelungen; er zeigte von sich aus das Gipfel-Wallpaper (weichgezeichnet) und dunkle
  Farben. Nicht geprüft: Textkonsole am Anmeldebildschirm, wie Hintergrund und Farben gesetzt werden, mehrere
  Bildschirme, echte Hardware. Ein Umstieg hieße: `mikos-sddm` (Theme, Helfer `sddm-hintergrund`) ablösen, die
  Seite Wallpaper › Anmeldebildschirm in MikOS Cockpit umbauen, Installer und Live-System anpassen.
  Andere: greetd mit eigener Oberfläche (reines Wayland, eigenes Design möglich, aber ein selbst gepflegtes
  Anmeldeprogramm), GDM (zieht GNOME nach, kein eigenes Design).
  **Mike (18.12.): „Die Oberfläche sieht ok aus“, Umsetzung prüfen.** Geprüft und als Bericht mit Umbauplan in
  vier Stufen abgelegt: [ANMELDUNG-2026-12-18.md](berichte/ANMELDUNG-2026-12-18.md). Kurz: Textkonsole und
  zurück klappt beim Plasma Login Manager (Lauf 50246526583); der Zielzustand ohne SDDM und ohne X-Server mit
  eigenem Hintergrund und automatischer Anmeldung läuft (Lauf 50250086536). Einstellungen in
  `/etc/plasmalogin.conf`.
  **Mike (18.12., 09:00): „Bitte fang an mit dem Umbau. Stufe 0 passt soweit. Auf bestehende Installationen
  brauchen wir keine Rücksicht zu nehmen. Du kannst alles umbauen und aufräumen.“ – umgesetzt am 18.12.:**
  - `bin/mikos-apply --anmeldung` (statt `--sddm`) schaltet `plasmalogin.service` ein; `system/firstboot` und
    `system/installer-setup` rufen es so auf. Der Installer installiert `sddm` nicht mehr.
  - Neues Werkzeug `system/anmeldung-hintergrund` mit Polkit-Regel `org.mikos.anmeldung-hintergrund`, im Paket
    `mikos-settings`; Vorgaben `LOGIN_MANAGER`, `LOGIN_CONFIG`, `LOGIN_BACKGROUND_*`.
  - MikOS Cockpit 0.39.0 (siehe oben).
  - Entfernt: Paket `mikos-sddm` (Theme, `sddm-hintergrund`, Polkit-Regel), `branding/sddm`; `mikos-desktop`
    verlangt es nicht mehr. In der Paketquelle bleibt die alte Datei noch einen Tag liegen (Frist für Abgelöstes),
    in der Paketdatenbank steht sie nicht mehr.
  - Live-System (wirksam mit dem nächsten ISO, **nicht gebaut und damit ungeprüft**): `plasma-login-manager` statt
    `sddm` und `xorg-server`, automatische Anmeldung über `etc/plasmalogin.conf`, `display-manager.service` →
    `plasmalogin.service`; `iso-probe.sh` angepasst.
  - Proben: `test-repo.sh` verlangt, dass `mikos-desktop` weder `sddm` noch `xorg-server` nachzieht, und lässt das
    Werkzeug laufen; „Installation prüfen“ fährt den Plasma Login Manager als Normalfall (Auswahl `anmeldung`:
    `hintergrund`).
  - Kein Übergang für bestehende Installationen (so entschieden): Wer von einem älteren Stand kommt, schaltet mit
    `sudo mikos-apply --anmeldung` um und räumt mit `sudo pacman -Rns mikos-sddm sddm xorg-server
    xf86-input-libinput` auf.
  - **Veröffentlicht (Paketbau 50267723293):** `mikos-cockpit 0.39.0.r157-1`, `mikos-settings 2.r77-1`,
    `mikos-desktop 2.r23-1`; `mikos-sddm` steht nicht mehr in der Paketdatenbank.
  - **Geprüft:** Prüfung der Paketquelle (kein `sddm`, kein `xorg-server` unter den Abhängigkeiten von
    `mikos-desktop`; das Werkzeug läuft als root mit den echten Pfaden); zwei frische Installationen,
    unverschlüsselt und verschlüsselt, je mit Start aus einem Snapshot (anmelden über die Tastatur, abmelden,
    zweite Anmeldung); Desktop-Probe 50272128760 mit `anmeldung=hintergrund`: automatische Anmeldung über
    `/etc/plasmalogin.conf`, die Seite Wallpaper zeigt „Anmeldebildschirm: eigenes Bild“ mit den Knöpfen „Für die
    Anmeldung übernehmen“, „Vorgabe“ und „Anmeldebildschirm einstellen“, und nach dem Abmelden zeigt der
    Anmeldebildschirm das Bild, das das Werkzeug eingetragen hat.
  - **ISO vom 18.12. (von Mike gebaut, Lauf 50282118078):** `mikos-2026.12.18-x86_64.iso`, 1827 MiB, mit
    MikOS Cockpit 0.39.0 und `mikos-settings 2.r77`. Alle 28 Prüfungen bestanden – damit ist auch das Live-System
    geprüft: Anmeldedienst Plasma Login Manager, Anmeldung ohne Passwort als liveuser, Installation über die Seite
    „Installieren“, erster Start, Bestand (876 Pakete, ohne SDDM und X-Server). Mike testet es am Rechner
    („funktioniert bis jetzt alles sehr gut“, 18.12., 16:35).
  - **Nicht geprüft:** die Knöpfe der Seite Wallpaper wirklich
    gedrückt (Passwortabfrage, Öffnen der Systemeinstellungen – im Paketbau nur mit Attrappen); echte Hardware:
    Größe auf dem großen Monitor, mehrere Bildschirme, Fingerabdruck, Bildschirmtastatur.
  - **Nebenbei:** Die Start-Probe des Paketbaus fuhr beide Installationen im selben Container; die zweite
    scheiterte an Resten der ersten (Läufe 50258821454, 50262809965). Jetzt je ein eigener Container. Die Ursache
    im Einzelnen (zuletzt lieferte `lsblk` im Installer nichts) ist nicht untersucht.
- **Wunsch von Mike (17.12., abends), nur geprüft, nicht gebaut: Flatpak-Dateien wie AppImages einrichten** – über
  dieselbe Eingabe; trägt ein Projekt beides, soll man wählen können. Befund aus zwei Proben (Läufe 50147551394 und
  50148415547, Flatpak 1.18.6, Datei von RustDesk):
  - Von zwölf nachgesehenen Projekten tragen drei im neuesten Release AppImage **und** `.flatpak` (RustDesk,
    Sunshine, OrcaSlicer), acht nur AppImage, eines hatte kein „neuestes Release“. Alle drei mit `.flatpak` gibt es
    auch bei Flathub (also schon über die Seite Software).
  - Die Datei beginnt mit `flatpak\0`; GitHub nennt auch für sie Größe und SHA-256. Kennung, Laufzeit und Rechte
    lassen sich vor dem Einrichten lesen (libflatpak, in der Probe über python-gobject) – Name, Symbol und
    App-Daten enthielt die Datei nicht.
  - `flatpak install --bundle` holt die Laufzeit von Flathub (hier 24.08, von Flathub als „end-of-life“ gemeldet;
    rund 1,6 GB zu 17 MB App). Den Starter legt flatpak selbst an. Die Datei nennt keine Quelle: `flatpak update`
    findet danach nichts – Updates müsste MikOS Cockpit wie bei AppImages über das Release holen.
  - Neuere Datei über ältere: gelingt ohne Zusatz; dieselbe Datei noch einmal scheitert („already installed“), auch
    mit `--or-update`; `--reinstall` geht immer (auch zurück), die Daten unter `~/.var/app` bleiben.
  - Nur für den Benutzer (`--user`, ohne Passwort): geht, wenn die Laufzeit schon beim System liegt; liegt sie
    nirgends, scheitert es, bis Flathub auch Quelle des Benutzers ist – die Laufzeit landet dann im Benutzerordner
    (2,1 GB). Für alle (`--system`) als gewöhnlicher Benutzer ließ sich im Container nicht prüfen (kein Systembus).
  - Entfernen nimmt unbenutzte Laufzeiten mit; die verborgene Quelle `…-origin` verschwindet.
  **Entscheidung von Mike (17.12.): wird nicht gebaut** (nur das Nachschlagen über GitHub; Dateien vom Rechner seit 0.47.0) – „dann lassen wir es wie es ist“. Flatpak-Apps kommen
  weiter über die Seite Software von Flathub, AppImages über die AppImage-Seite. Nicht erneut vorschlagen.
- **Vier Vorhaben vom 17.12. (von Mike freigegeben), Stand:** (1) *Paketquelle ausfallsicher* – in Betrieb: Beim
  Veröffentlichen von 0.35.6 blieb 0.35.5 liegen (`aufgehoben.txt`). (2) *„Was ist neu“* (0.36.0) und (3) *Farbtöne
  und Wallpaper* (0.37.0) – veröffentlicht und in der Probe mit echtem Plasma gesehen (Lauf 50075710608): Startseite
  mit „Neu in MikOS Cockpit“, Verlauf mit „Snapshot 5“, Zeile „Farbton“, Mitternacht und Fjord in Leiste, Startmenü
  und Dolphin, alle neuen Wallpaper; „Gipfel (hell und dunkel)“ wechselte beim Umstellen von hell auf Mitternacht von
  selbst auf die dunkle Fassung. Nicht mit echtem Netz gesehen: die Zeilen „Das bringt …“ und die Meldungen von Arch
  Linux (im Paketbau mit nachgestelltem curl geprüft; der Aufbau des echten RSS entspricht dem, was `parse_feed`
  erwartet). (4) *Seite „Installieren“* (0.38.0) – veröffentlicht, Selbsttest im Paketbau bestanden; im ISO vom 17.12. (abends) enthalten
  und dort von der ISO-Prüfung durchgespielt.
  Entschieden (Mike, 17.12.): „MikOS Gipfel (hell und dunkel)“ ist das Standard-Wallpaper (0.38.1).
- **Erste Pull Requests von Dependabot (17.12.):** #2 (`mikos`, `actions/cache` 6) und #4 (`mikos-repo`,
  `cache` 6, `upload-artifact` 7, `download-artifact` 8) zusammengeführt, „Prüfen“ und der Paketbau danach
  grün. #3 (`cxx` 1.0.206) von Mike geschlossen: Dependabot ließ `cxx-gen` auf 0.7.205, die App ließ sich
  damit nicht linken – und „Prüfen“ hätte es nicht bemerkt, weil es nur die Logik testete. Seitdem: Die
  cxx-Bausteine sind von Dependabot ausgenommen und bleiben Handarbeit, alle sechs zusammen
  ([DEPENDABOT.md](DEPENDABOT.md), „Die cxx-Bausteine“); „Prüfen“ baut bei Pull Requests die App. `cxx` steht
  auf 1.0.205, keine Sicherheitsmeldung dazu.
- **Durchsicht vom 17.12.2026** ([REVIEW-2026-12-17.md](berichte/REVIEW-2026-12-17.md)): Befunde, was behoben
  ist, was offen bleibt. Seitdem: Einstiegsseiten der Repos neu, mit Bildern aus Probe-Installationen
  ([bilder/](bilder/README.md)); Übersicht aller Dokumente in [README.md](README.md); Berichte unter `berichte/`.
- **Die Start-Probe installiert seit dem 17.12. vollständig** – vorher ließ ihr Container Übersetzungen und
  Sprachdaten weg (`NoExtract`), das geprobte System war englisch und ohne `de_DE`. Die Probe prüft die Sprache
  jetzt, der Installer bricht ab, wenn sie sich nicht erzeugen lässt (wirkt ab dem nächsten ISO).
- **ISO vom 22.12., veröffentlicht** (`mikos-2026.12.22-x86_64.iso`, 1829 MiB, Lauf 51030626194, SHA-256 `746bca3c…2afc24`): gebaut
  auf Mikes Wort aus deccb31 mit MikOS Cockpit 0.46.1; ohne FreeCAD und Orca Slicer; erstmals mit „Dateien behalten“ samt zweiter
  Platte. Beide Start-Proben und alle 28 Prüfungen bestanden, die Installation hat 822 Pakete. **Aufgefallen, nur im Live-System
  (behoben für das nächste ISO, siehe 0.46.2):** in der Leiste ein Fragezeichen-Icon (angeheftetes Programm, das es dort nicht gibt), und MikOS Cockpit zählt oben rot
  „4 Hinweise“, obwohl sie für ein Live-System nichts bedeuten.
- **ISO vom 17.12., abends** (ersetzt) (`mikos-2026.12.17-x86_64.iso`, 1832 MiB, Lauf 50108475171, SHA-256 `d60d81ef…8d9a3609`): gebaut auf Mikes Wort aus dem Stand mit MikOS Cockpit 0.38.2 und `mikos-settings` r74. Es ersetzt das ISO vom Vormittag (gleicher Dateiname). Beide Start-Proben und **alle 28 Prüfungen** der ISO-Prüfung bestanden – zwei neue (Live-System öffnet die Seite „Installieren“; der Installer nennt eine Platte), und **die Installation lief erstmals über die Seite „Installieren“**: von der Prüfung über die Tastatur ausgefüllt, installiert, über „Neu starten“ neu gestartet, erster Start von der Platte, Bestand vollständig (882 Pakete). Neu gegenüber dem Vormittag: Seite „Installieren“ (Begrüßung öffnet sie, Textmodus als zweites Icon), „Was ist neu“, Farbtöne Mitternacht und Fjord, fünf Wallpaper mit „Gipfel (hell und dunkel)“ als Standard, Sprachprüfung im Installer, `tesseract-data-deu`/`-eng` statt Afrikaans. Ein erster Bau am selben Abend (Lauf 50092743007) wurde **nicht** veröffentlicht: Die ISO-Prüfung tippte noch ins Terminal der alten Begrüßung. **Von Mike noch zu testen** (Checkliste „ISO-Test“, Punkte ab 0.36). Zwei kleine Schönheitsfehler dieser Seite (längster Schrittname ragt über die Karte; Knopf bei 1280 × 800 am unteren Rand) sind mit 0.38.3 behoben – im ISO erst mit dem nächsten Bau.
- **Davor: ISO vom 17.12., vormittags** (ersetzt) (`mikos-2026.12.17-x86_64.iso`, 1826 MiB, Lauf 49970820599, SHA-256 `c92e8368…6ad721`): gebaut aus Commit 9ff7631, auf Mikes Wort. Das erste ISO, das vor dem Veröffentlichen geprüft wurde: beide Start-Proben (mit Snapshot-Start, auch verschlüsselt) und alle 26 Prüfungen der ISO-Prüfung im ersten Anlauf bestanden. Neu gegenüber dem ISO vom 15.12.: Live-System wie das installierte (MikOS-Pakete für Aussehen und Cockpit), kein Signalton im Bootmenü, Cockpit 0.35.1, Start aus einem Snapshot mit beschreibbarer Schicht, Installer bietet keine Geräte im Arbeitsspeicher mehr als Platte an. **Von Mike noch zu testen** (Checkliste „ISO-Test“).
- **Davor: ISO vom 15.12., 19:39** (ersetzt) (`mikos-2026.12.15-x86_64.iso`, Lauf 49608777671, SHA-256 `01e53b11…ddef61`): Cockpit 0.32.1, eigene Symbole, Mauszeiger, Farbschemas und Plasma-Stil, Breeze für Qt und GTK, ohne Colloid und Kvantum. Probe im ISO-Bau vollständig: Live-System, Installation (ohne Verschlüsselung), erster Start bis zum Anmeldebildschirm (Foto angesehen), Bootmenü mit beiden Kerneln und Snapshot, Bestand vollständig (888 Pakete).
- **Probe-ISO vom 16.12. (nicht veröffentlicht, Lauf 49856624167):** Stand 0c75f3f gebaut und geprüft – beide Start-Proben und alle 26 Prüfungen der ISO-Prüfung bestanden. Zwei Fehler im Stand für das nächste ISO wurden dabei gefunden und behoben (Hintergrundbild doppelt im Profil; `zram0` in der Plattenliste des Installers).
- **Im ISO vom 17.12. erstmals enthalten (war dafür vorbereitet):** kein Signalton im Bootmenü des ISO (UEFI und BIOS); Live-System wie das installierte – Symbole, Mauszeiger, Farbschemas, Plasma-Stil, Breeze-GTK, MikOS Cockpit und die Einrichtung beim ersten Anmelden (Profil-Probe 49634765414: +27 Pakete, rund 40 MiB); eigener Anmeldebildschirm. Ohne den Begrüßungsassistenten von KDE (`plasma-welcome` seit 16.12. nicht mehr in `mikos-desktop`; auf bestehenden Installationen bleibt er als verwaistes Paket liegen und lässt sich in MikOS Cockpit › System aufräumen).
- **Mauszeiger am Anmeldebildschirm:** unter SDDM zeigte die Probe den schwarzen Standardzeiger von X. Mit dem Plasma Login Manager (seit 18.12.) zeigt sie einen weißen Zeiger wie in der Sitzung; ob es MikOS-Schnee ist, am echten Rechner ansehen.
- **Umbenannt (0.33, 16.12.):** Ordner `apps/mikos-cockpit`, Rust-Teile `mikos-cockpit`/`mikos-cockpit-core`, `MIKOS_COCKPIT_*`, QML-Modul `io.github.erebus04.mikoscockpit`, `/var/lib/mikos-cockpit`. Der alte Name „Desktop Studio“ kommt nur noch dort vor, wo Altes übernommen wird (Einstellungsordner, Paket ersetzt `mikos-desktop-studio`) und im Archiv.
- **Symbole, Mauszeiger, Design am Rechner ansehen:** in der Probe mit Anmeldung gesehen (QEMU); offen sind echte Hardware, SVG-Zeiger, Energieprofil am Akku, GTK-Programme (SYMBOLE.md, „Offen“). Die Probe lässt sich jederzeit wiederholen: `installer.yml` mit `desktop`.
- **Schlüsselbund im Abbild der Probe – geklärt (17.12.):** Das „No public key“ beim Nachinstallieren der GTK-Beispielprogramme lag an der Probe, nicht an MikOS: Seit sie vollständig installiert (ohne `NoExtract`), tritt es nicht mehr auf (Lauf 50010151749: „GTK-Beispielprogramme installiert“). Ein frisch mit `pacstrap -K` angelegtes System hat denselben Schlüsselbund wie Arch selbst (Probe 50006665450: 183 Haupt- und 228 Unterschlüssel).
- **Gesamtprüfung vom 16.12.2026:** Themen und Lösungswege in [PRUEFUNG-2026-12-16.md](berichte/PRUEFUNG-2026-12-16.md); umgesetzt am selben Tag bis auf das Signieren der Pakete (Warteliste); F1, F3, F4 kamen mit 0.35 dazu – Stand je Punkt steht dort unter „Umsetzung“.
- **In GitHub aufgeräumt (Stand 17.12.):** Das Secret `MIKOS_REPO_TOKEN` ist hinterlegt („Prüfen“ stößt den Paketbau an); die alten Forks (Colloid, SilentSDDM) und das Repo `Linux` gibt es nicht mehr; außer `main` und `probe-arch` keine Zweige.
- **Technischer Umsetzungsauftrag vom 16.12.2026** (zwölf Arbeitspakete aus einer statischen Prüfung): Stand je
  Paket, Abweichungen und Abschlussbericht in [UMSETZUNG-2026-12-16.md](berichte/UMSETZUNG-2026-12-16.md).
- **`pacman` in einer Sitzung aus einem Snapshot** wird nicht gehindert (nur MikOS Cockpit lehnt ab). Ein Riegel als
  pacman-Hook ist **zurückgestellt** (Mike, 17.12.2026) – nicht ungefragt bauen; siehe SICHERHEIT.md „Bewusst offen“.
- **„Wiederherstellen“ aus einem Snapshot** (`limine-snapper-restore`) ist nicht im Bau geprüft: Das Werkzeug
  fragt im Dialog; das gehört an einen Testrechner oder in eine VM (Checkliste „ISO-Test“).
- **Paketquelle während eines Updates – behoben (17.12.):** Wurde genau dann veröffentlicht, wenn ein Rechner
  aktualisierte, konnte er eine Datei verlangen, die eben ersetzt worden war (Fehler 404; in den Proben am 16.12.
  einmal gesehen). Seitdem bleiben abgelöste Pakete mindestens 24 Stunden liegen (`promote.sh`, `aufgehoben.txt`,
  vier Fälle in `test-vorstufe.sh`), und MikOS Cockpit versucht es bei „404“ einmal von selbst noch einmal (0.35.6).
  Bleibt: Die Paketliste `mikos.db` fehlt beim Ersetzen für einen Augenblick (GitHub kann eine Datei eines Release
  nicht überschreiben, nur löschen und neu ablegen) – das fängt der zweite Versuch ab.

- **Ideensammlung vom 18.12.** (Mike bat darum, während er das ISO testet): zehn Vorschläge in
  [IDEEN-2026-12-18.md](berichte/IDEEN-2026-12-18.md). Nichts davon gebaut oder entschieden – Mike wählt aus.

## Warteliste (bewusst zurückgestellt)

- **Pakete signieren** (Mike, 15.12.: Warteliste). Bis dahin: unsigniert, Übertragung über https.
- **Secure Boot** – erst sinnvoll zusammen mit der Verschlüsselung als eigener Schritt.
- **Ladegrenze über das BIOS bei HP** – bleibt in der App, der HP-Weg ruht.
- Nicht gewollt: FlatPark, Chaotic-AUR als Vorgabe (auf Wunsch in Cockpit einbindbar).

## Bekannte Eigenheiten

- Die Arbeitsumgebung von Claude erreicht fremde GitHub-Projekte, GitLab und Codeberg nicht und
  darf Releases weder löschen noch umbenennen – solche Dinge prüft der Bau auf GitHub bzw. erledigt
  Mike. GitHub-Einstellungen (Beschreibungen, Secrets) ändert Mike.
- In der Start-Probe mit serieller Konsole zeigt Plymouth Text statt des Startbilds; die
  verschlüsselte Probe läuft deshalb ohne serielle Konsole.
- Die Fassungen von `mikos-boot`, `mikos-desktop` und `mikos-settings` zählen seit dem 16.12. nur noch die Commits,
  die ihre eigenen Dateien anfassen (`2.r<n>`); die Start-Probe richtet sich weiter nach dem Inhalt des Pakets.
- Der Update-Hinweis braucht als laufendes Programm rund 45 MiB Arbeitsspeicher (Qt).
