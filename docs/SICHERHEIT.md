# Sicherheit von MikOS Cockpit

Stand: 22.12.2026, Fassung 0.46.0. Diese Datei beschreibt, wie MikOS Cockpit gebaut ist, wovor es
sich schützt, wo es Systemrechte braucht und was bewusst offen bleibt. Sie ist nach Themen
geordnet und gibt den Stand des Quelltexts wieder (`apps/mikos-cockpit`, dazu das Werkzeug für den
Anmeldebildschirm in `system/anmeldung-hintergrund` (Paket `mikos-settings`) und der Installer unter `iso/`). Bei jeder neuen Stelle
mit Systemrechten, fremden Dateien oder Zugriff aufs Netz wird sie fortgeschrieben; in Klammern
steht, seit welcher Fassung etwas gilt.

Inhalt: [Aufbau](#aufbau) · [Annahmen](#annahmen) · [Rechte](#rechte-systemänderungen-über-polkit) ·
[Pakete](#paketverwaltung) · [Bootmenü und Snapshots](#bootmenü-und-snapshots) ·
[Firmware](#firmware) · [Firewall](#firewall) · [AppImages](#appimages) ·
[Fremde Dateien und Downloads](#fremde-dateien-und-downloads) · [Dateisystem](#zugriffe-aufs-dateisystem) ·
[Drucker](#drucker) · [Update-Hinweis](#update-hinweis-in-der-taskleiste) ·
[Installer](#installer-verschlüsselte-platte) · [Bausteine und Bau](#rust-bausteine-und-bau) ·
[Bewusst offen](#bewusst-offen) · [Verlauf](#verlauf)

## Aufbau

| Teil | Was er tut | Rechte |
|---|---|---|
| **Kern** `mikos-cockpit-core` (Rust) | die ganze Logik: Zustand lesen, Eingaben prüfen, Befehle zusammenstellen, Dateien schreiben. Ohne Qt, ohne `unsafe`; rund 180 Tests laufen bei jeder Änderung (Ablauf „Prüfen“) und beim Paketbau | Benutzer |
| **Oberfläche** `mikos-cockpit` (Rust mit cxx-qt, QML/Kirigami) | zeigt an und reicht Eingaben an den Kern. Entscheidet nichts über Rechte | Benutzer |
| **Werkzeuge** unter `/usr/lib/mikos-cockpit`: `system-aendern`, `snapshots-lesen`, `bootmenue-lesen`, dazu die Datei `hardware-regeln` | die einzigen Programme von MikOS Cockpit, die als root laufen – gestartet über `pkexec`. Sie prüfen jede Angabe selbst noch einmal | root (Polkit) |
| **`anmeldung-hintergrund`** (`/usr/lib/mikos`, Paket `mikos-settings`; bis 18.12.2026 `sddm-hintergrund` im Paket `mikos-sddm`) | setzt das Bild des Anmeldebildschirms (Plasma Login Manager) | root (Polkit) |
| **Update-Hinweis** `mikos-cockpit --hinweis` | Icon in der Taskleiste, sucht nach Updates | Benutzer |

Die Grundsätze für jeden Eingriff ins System – sie gelten für alles Weitere:

1. **Erst zeigen, dann tun.** Vor jeder Änderung steht eine Rückfrage, die nennt, was geschieht
   (Pakete, Dateien, Befehle).
2. **Snapshot davor**, wo ein Snapshot die Änderung zurückholen kann. Ohne Snapshot bricht das
   Werkzeug ab. (Ausnahmen mit Begründung: Zwischenspeicher leeren, Snapshots löschen, Firmware.)
3. **Nur fest eingebaute Befehle über die Passwortabfrage.** Die Oberfläche kann dem Werkzeug
   keinen Befehl und keine Option mitgeben, nur Werte aus engen, vom Werkzeug geprüften Mengen.
4. **Der laufende und der letzte Kernel sind nicht entfernbar.**

## Annahmen

- MikOS Cockpit läuft als der angemeldete Benutzer, ohne setuid und ohne Hintergrunddienst mit
  Systemrechten. Was die App im Benutzerordner ändert, könnte der Benutzer auch selbst ändern –
  dort ist sie keine zusätzliche Angriffsfläche.
- Ein Programm, das schon als dieser Benutzer läuft, kann ohnehin alles, was die App kann
  (Plasma per Skript steuern, Einstellungen schreiben). Davor schützt die App nicht und muss es
  nicht.
- Geschützt werden muss: **das System** (alles, was Verwalterrechte braucht) und der Benutzer vor
  **fremden Dateien**, die er hereinholt (Theme-Archive, Theme-Dateien, Bilder, AppImages).
- Eine eigene Netzverbindung baut die App nur an den Stellen auf, die unter
  [Fremde Dateien und Downloads](#fremde-dateien-und-downloads) aufgezählt sind – immer über
  `curl` oder das jeweilige Systemwerkzeug, nie über eigenen Netzwerk-Code.

## Rechte: Systemänderungen über Polkit

MikOS Cockpit läuft ohne setuid und ohne Hintergrunddienst mit Systemrechten. Systemrechte gibt es
nur an den folgenden Stellen, jeweils über `pkexec` mit fest eingebautem Programm. Das System fragt
nach dem Passwort eines Verwalters; die App selbst sieht es nie. Ohne Passwort laufen nur die
beiden Werkzeuge, die ausschließlich lesen (Liste der Snapshots, Bootmenü). Firmware-Updates
laufen nicht über `pkexec` – siehe [Firmware](#firmware).

| Stelle | Aufruf | Geprüft wird |
|---|---|---|
| Wallpaper: Zusatzpaket | `pkexec /usr/bin/pacman -S --needed --noconfirm --noprogressbar archlinux-wallpaper` | fester Paketname |
| Theme/Profil: Fehlendes nachinstallieren | `pkexec /usr/bin/pacman -S --needed --noconfirm --noprogressbar <Pakete>` | Pakete kommen aus einer festen Liste oder aus `pacman -Fqx` zu Dateinamen; jeder Name muss wie ein Paketname aussehen (Kleinbuchstaben, Ziffern, `@._+-`, nicht mit `-` oder `.` am Anfang) – Optionen lassen sich so nicht einschleusen |
| System: Snapshots lesen (0.13) | `pkexec /usr/lib/mikos-cockpit/snapshots-lesen` | nimmt keine Argumente, führt nur `snapper --jsonout -c root list` aus. Polkit-Regel `org.mikos.cockpit.snapshots`: ohne Passwort, aber nur für den angemeldeten Benutzer an diesem Rechner (`allow_active yes`, sonst `no`) – die Liste nennt Zeitpunkte und Paketbefehle, nichts Vertrauliches |
| System: Bootmenü lesen (0.17) | `pkexec /usr/lib/mikos-cockpit/bootmenue-lesen` | nur, wenn der Benutzer limine.conf nicht selbst lesen darf (EFI-Partition meist nur für root). Nimmt keine Argumente; gibt nur die Einstellungen oben (`timeout`, `default_entry`, `remember_last_entry`), die Namen der Einträge der ersten beiden Ebenen und die Kennungen der Kernel aus – keine Kernel-Parameter, keine Pfade. Polkit-Regel `org.mikos.cockpit.bootmenue`: ohne Passwort, nur für den angemeldeten Benutzer an diesem Rechner (`allow_active yes`) |
| System: ändern (0.13) | `pkexec /usr/lib/mikos-cockpit/system-aendern BEFEHL …` | Polkit-Regel `org.mikos.cockpit.system` (`auth_admin_keep`). Das Werkzeug prüft selbst, nicht nur die App: verwaiste Pakete nur, wenn `pacman -Qdtq` sie nennt; Kernel nur `standard`/`lts`/`lqx` (fest auf linux, linux-lts bzw. linux-lqx abgebildet – Arch, 0.18; Liquorix siehe unten), nie der laufende, nie der letzte, nichts nach einem Kernel-Update ohne Neustart; Hardware (0.18, statt der festen Liste der Grafikpakete) nur Regeln aus `hardware-regeln` neben dem Werkzeug – die Datei muss dem ausführenden Benutzer (root) gehören und darf für andere nicht schreibbar sein; Paketnamen und Dienste daraus werden noch einmal geprüft; feste Aktionen nur `nvidia-kms`, `broadcom-wl` und `fprint-sudo` (pam_fprintd als `sufficient` vor den übrigen auth-Zeilen von /etc/pam.d/sudo, Kopie davor unter /var/lib/mikos-cockpit; erst nach dem Installieren von fprintd); Druckpakete nur aus einer festen Liste (0.15); Drucker einrichten nur mit `dnssd://…._ipp(s)._tcp.local/?uuid=<UUID>` (wie die Suche im Netz sie liefert) und `lpadmin -m everywhere` (ohne Treiber), Druckernamen nur aus Buchstaben, Ziffern, `-` und `_`, nicht mit `-` am Anfang, kein Überschreiben eines vorhandenen Druckers; Vela nur das feste Paket `mikos-vela`, ohne Argumente, Entfernen nicht, solange `vela-compositor` läuft (0.16); Aktualisieren nur `pacman -Syu` und `flatpak --system update`, ohne Argumente (0.17); Bootmenü nur für die drei bekannten Kernel, nur mit den Limine-Werkzeugen, nicht bei eingetragener Prüfsumme der limine.conf (0.17); Paketnamen nach dem Muster von pacman, nichts, was mit `-` beginnt. Vor Paketvorgängen ein Snapshot (snap-pac, sonst selbst; ohne Snapshot bricht es ab). `PATH=/usr/bin`, `LC_ALL=C`, `set -euo pipefail`. Energie (0.27): `energie` nur `tlp` oder `standard` (feste Pakete tlp, tlp-pd, power-profiles-daemon); `ladegrenze` nur Zahlen (Stopp 50–99, Start darunter) oder `aus`, nur wenn der Kernel am Akku eine Grenze anbietet, geschrieben wird allein `/etc/tlp.d/50-mikos-cockpit.conf` (eine fremde Datei dieses Namens bleibt unangetastet); `vollladen` ohne Argumente. Pakete ohne `-y` (keine halbe Aktualisierung) |
| Geräte-Check (0.49) | `pkexec /usr/lib/mikos-cockpit/system-aendern usb-verbinden ANSCHLUSS` und `usb-wach KENNUNG an\|aus` | dieselbe Polkit-Regel wie „System: ändern“. Der Anschluss muss wie `3-4.1` aussehen und unter `/sys/bus/usb/devices` liegen, die Kennung wie `046d:c548`. Hängt darunter ein Datenträger, bricht das Neuverbinden ab; scheitert es unterwegs, lässt das Werkzeug das Gerät wieder zu. Die Ausnahme vom Stromsparen steht allein in `/etc/udev/rules.d/90-mikos-usb-wach.rules`. Zum Lesen braucht der Check keine Verwalterrechte; vom Mikrofon misst er nur die Lautstärke, vom Kamerabild und vom Ton wird nichts gespeichert, den Namen des WLANs liest er nicht |
| Anmeldebildschirm | `pkexec /usr/lib/mikos/anmeldung-hintergrund setzen BILD` bzw. `zuruecksetzen` | Pfad des Werkzeugs aus den Vorgaben von MikOS; die App nimmt es nur, wenn es ein absoluter Pfad zu einer Datei ist, die nur ihr Besitzer ändern darf. Die Polkit-Regel `org.mikos.anmeldung-hintergrund` gilt nur für genau dieses Programm (`auth_admin_keep`) |

`pacman` wird nie über die Shell aufgerufen; alle Befehle laufen mit getrennten Argumenten
(`std::process::Command`), ohne Eingabe (stdin geschlossen).

**Die Polkit-Regeln** (`org.mikos.cockpit.policy`, `org.mikos.anmeldung-hintergrund`):

| Regel | Gilt für | Abfrage |
|---|---|---|
| `org.mikos.cockpit.system` | `system-aendern` | Passwort eines Verwalters, gilt einige Minuten weiter (`auth_admin_keep`) |
| `org.mikos.cockpit.snapshots` | `snapshots-lesen` | keine – nur für den angemeldeten Benutzer an diesem Rechner (`allow_active yes`, sonst `no`) |
| `org.mikos.cockpit.bootmenue` | `bootmenue-lesen` | keine – wie oben |
| `org.mikos.anmeldung-hintergrund` | `anmeldung-hintergrund` | Passwort eines Verwalters (`auth_admin_keep`) |

Jede Regel nennt genau ein Programm mit festem Pfad. Die Befehle von `system-aendern` sind eine
feste Liste (Stand 0.35.1): `verwaiste`, `zwischenspeicher`, `aufraeumen-timer`,
`kernel-installieren`, `kernel-entfernen`, `standard-kernel`, `bootmenue-eintragen`,
`liquorix-einbinden`, `liquorix-entfernen`, `quelle-einbinden`, `quelle-entfernen`,
`software-installieren`, `software-datei`, `software-entfernen`, `hardware-einrichten`, `drucken-einrichten`,
`drucker-einrichten`, `drucker-entfernen`, `vela-installieren`, `vela-entfernen`, `energie`,
`ladegrenze`, `vollladen`, `aktualisieren`, `snapshot-anlegen`, `snapshots-loeschen`,
`snapshots-aufraeumen`. Alles andere lehnt das Werkzeug ab; zu jedem Befehl prüft es Zahl und Form
der Argumente.

### Das Werkzeug `anmeldung-hintergrund` (läuft als root)

- Liest das Bild **mit den Rechten des Aufrufers** (`PKEXEC_UID`, über `setpriv`): Eine Datei,
  die nur root lesen darf, kann so nicht als Hintergrund – und damit lesbar für alle – unter
  `/var/lib/mikos/anmeldung` landen.
- Kopiert erst (höchstens 50 MB) und prüft dann **die Kopie**: Größe und Format an den ersten
  Bytes (PNG, JPEG, WebP). So gibt es keinen Moment, in dem die Datei nach der Prüfung noch
  ausgetauscht werden könnte. Kein Hilfsprogramm legt den Inhalt aus.
- Schreibt nur zwei feste Orte: `/var/lib/mikos/anmeldung/hintergrund.<endung>` und in
  `/etc/plasmalogin.conf` den Schlüssel `Image` unter `[Greeter][Wallpaper][org.kde.image][General]`
  (dazu `WallpaperPluginId=org.kde.image` unter `[Greeter]`). Geschrieben wird mit `kwriteconfig6` von KDE –
  was sonst in der Datei steht (automatische Anmeldung, vorgewählte Sitzung), bleibt. Der Pfad, der eingetragen
  wird, ist fest; aus dem Namen des gewählten Bildes kommt nichts in die Datei. Danach ist die Datei für alle
  lesbar (`644`) – der Anmeldebildschirm läuft als Benutzer `plasmalogin`. Ein Kennwort steht in ihr nicht.
- Arbeitet mit `set -euo pipefail`, festem `PATH=/usr/bin`, festen Pfaden und einer Zwischendatei, die bei jedem
  Abbruch entfernt wird. Keine MikOS-Datei eines Pakets wird verändert.
- Der Paketbau von `mikos-settings` und die Prüfung der Paketquelle lassen es laufen: Bild übernehmen, andere
  Einträge der Datei bleiben, Unsinn wird abgewiesen, zurücksetzen räumt auf.

## Paketverwaltung

Pakete installiert, entfernt und aktualisiert nur `system-aendern` – mit `pacman` und
`flatpak --system`, nie mit einem AUR-Helfer. Gelesen wird ohne Sonderrechte.

### Aktualisieren (0.17)

- **Aktualisieren** ist dasselbe wie `sudo pacman -Syu`, mit `--noconfirm`: Rückfragen von pacman
  werden mit ihrer Vorgabe beantwortet. Bei einem Paketkonflikt ist die Vorgabe „nein“ – pacman
  bricht dann ab, ohne etwas zu ändern. Ersetzungen (`replaces`) nimmt es an, wie es die
  Paketquellen vorsehen. Die Flatpak-Apps des Systems aktualisiert das Werkzeug danach, die des
  Benutzers die App selbst, ohne Verwalterrechte. Die Liste in der Rückfrage stammt aus der Suche;
  was in der Zwischenzeit dazukommt, wird mit aktualisiert (das sagt die Rückfrage).
- **Flatpak in der Suche (seit 0.35.3).** Die Suche fragt zusätzlich `flatpak remote-ls --updates`, je
  einmal für die Apps aller Benutzer und für die eigenen – nur lesend, ohne Sonderrechte. Jede Kennung
  aus der Ausgabe wird geprüft (Buchstaben, Ziffern, `.`, `_`, `-`; nichts, was als Option gelesen würde),
  bevor sie in die Liste kommt; die Rückfrage prüft sie noch einmal. An `system-aendern` geht weiterhin
  nur das feste Wort `aktualisieren`, keine Kennung und kein Paketname.
- **Nur eigene Flatpak-Apps (seit 0.35.3).** Stehen allein Updates für Apps aus, die nur für den Benutzer
  installiert sind, läuft `flatpak --user update` ohne Werkzeug, ohne Passwort und ohne Snapshot: Diese
  Apps liegen im Benutzerordner, den ein Snapshot des Systems nicht erfasst. Die Rückfrage sagt das.

**Teilweise gelungen (seit 0.35.2).** Ein Update hat drei Teile: Systempakete, Flatpak-Apps des Systems,
eigene Flatpak-Apps. Jeder wird für sich bewertet. Scheitert ein Flatpak-Teil, nachdem die Systempakete
eingespielt sind, endet das Werkzeug mit 0 (der erste Teil lässt sich nicht zurücknehmen) und meldet es
mit einer Zeile „Teilweise: …“; die Seite zeigt das Update dann als Warnung, nicht als geklappt.

### Update-Ampel (0.40)

- **Was sie ist.** Der Ablauf „Update-Ampel“ im Repo `mikos-repo` installiert MikOS mehrmals am Tag mit dem
  aktuellen Stand von Arch Linux in eine VM, startet sie und meldet sich über die Tastatur an – aber nur, wenn
  sich seit der letzten Probe Pakete geändert haben. Das Ergebnis liegt als `stand.json` im Zweig `ampel`:
  bestanden oder gescheitert, wann, und mit welchen Fassungen der Pakete.
- **Abruf.** Nur bei „Nach Updates suchen“ und nur, wenn Systempakete anstehen: ein Abruf über https von
  `raw.githubusercontent.com/erebus04/mikos-repo/ampel/stand.json`, mit denselben Grenzen wie die anderen Abrufe
  (nur https, drei Weiterleitungen, 15 Sekunden, höchstens 768 KiB). Übertragen wird dabei nichts über den Rechner.
- **Nur Text.** Gelesen werden Format, Zeit, Ergebnis, Meldung und die Paketliste. Paketnamen und Fassungen müssen
  dem üblichen Muster folgen, sonst fallen sie weg; Meldungen werden von Steuerzeichen befreit und gekürzt und als
  reiner Text gezeigt. Ein unlesbarer oder fremder Stand ergibt einen Hinweis, keine Farbe.
- **Sie sperrt nichts.** Die Ampel vergleicht die anstehenden Fassungen mit den geprüften und färbt eine Zeile.
  „Aktualisieren“ bleibt bedienbar (bei Rot heißt der Knopf „Trotzdem aktualisieren“); ausgelöst wird durch sie
  nichts. Wer den Stand fälschen könnte (Schreibrecht im Repo), könnte ein Update schönreden oder schlechtreden –
  mehr nicht. Die Pakete selbst kommen weiter aus den Paketquellen.
- **Grenzen.** Geprüft wird eine frische Installation in einer VM, nicht dieser Rechner und nicht das Update eines
  gewachsenen Systems. Im Ablauf hat nur der letzte Job Schreibrecht; er führt nichts aus dem Ergebnis der Probe
  aus, sondern prüft und kürzt es (`scripts/ampel.py`, mit nachgestellten Fällen in `scripts/test-ampel.sh`).

### Nacharbeiten nach dem Update (0.40)

- **Lesen ohne Sonderrechte.** Abgelegte Einstellungsdateien sucht die Seite unter `/etc` (bis sechs Ordner tief,
  höchstens 60, keine symbolischen Verweise); Ordner, die nur root lesen darf, bleiben außen vor. „Seit dem Start
  aktualisiert“ kommt aus dem Ende des Protokolls von pacman, die Dienste eines Pakets aus seiner Dateiliste, ihr
  Startzeitpunkt aus `systemctl show`.
- **Vergleich.** Der Unterschied zweier Dateien wird im Programm selbst berechnet und als reiner Text gezeigt
  (höchstens 256 KiB je Datei, 1500 Zeilen, Steuerzeichen entfernt). Dateien, die nur root lesen darf, zeigt er
  nicht – dafür fragt die Seite nicht nach dem Passwort.
- **Verwerfen und Übernehmen** (`vorlage-verwerfen`, `vorlage-uebernehmen`): Das Werkzeug nimmt nur Pfade unter
  `/etc` an, die auf `.pacnew` oder `.pacsave` enden, aus Buchstaben, Ziffern und `. _ + @ -` bestehen und deren
  Ordner kein symbolischer Verweis ist; die Datei muss eine gewöhnliche Datei von root sein. Vor jedem Schritt
  bleibt eine Kopie unter `/var/lib/mikos-cockpit/abgelegt` (nur für root lesbar, ein halbes Jahr). Ein Snapshot
  entsteht nicht: Es ändert sich kein Paket, und die Kopie ist der Rückweg.
- **Geschützte Dateien.** Für Dateien mit Einstellungen dieses Systems – Benutzer und Gruppen, `sudoers`, PAM,
  `fstab`, `crypttab`, mkinitcpio, Limine, snapper, `pacman.conf` und `pacman.d`, Sprache, Namensauflösung,
  Anmeldebildschirm, SSH – bietet die Seite „Übernehmen“ nicht an, und das Werkzeug lehnt es ab. Die Liste steht
  im Kern und im Werkzeug; ein Test vergleicht beide.
- **Dienste neu starten** (`dienste-neustarten`): nur Dienste, die ein Paket unter `/usr/lib/systemd/system`
  mitbringt und die gerade laufen; nie Vorlagen (`@`), nie der Anmeldebildschirm, D-Bus, polkit, NetworkManager
  oder Dienste von systemd – dafür empfiehlt die Seite den Neustart des Rechners.

### Reiter Software (0.22)

- **Gelesen** wird ohne Sonderrechte: App-Daten aus Dateien, `pacman -Sl`, `flatpak list`.
  Bildschirmfotos lädt die App-Seite von den Adressen in den App-Daten (nur `https://`), erst
  wenn eine App geöffnet wird.
- **Geändert** wird nur über `system-aendern software-installieren|software-entfernen`. Das
  Werkzeug nimmt ausschließlich `paket:NAME` und `flatpak:KENNUNG` an, prüft die Schreibweise,
  verlangt, dass ein Paket in einer eingebundenen Paketquelle steht, und installiert Flatpaks nur
  von der Quelle `flathub` des Systems. Vor Paketen entsteht ein Snapshot.
- **Flatpaks aus einer Datei (0.47):** Zum Ansehen liest MikOS Cockpit die Datei selbst, ohne Verwalterrechte und ohne sie
  zu installieren (`core/src/flatpak_file.rs`): nur das Verzeichnis am Anfang, jede Länge gegen die Dateigröße geprüft; ein
  Test füttert den Leser mit abgeschnittenen und veränderten Dateien. Die Rückfrage nennt die Rechte außerhalb der Sandbox,
  das Weitreichendste zuerst, dazu die Quelle für Updates und ob sie signiert ist. Das Werkzeug (`software-datei PFAD
  PRÜFSUMME KENNUNG`) kopiert die Datei in einen Ordner, den nur root lesen kann, vergleicht die SHA-256-Prüfsumme mit der
  aus der Rückfrage und installiert die Kopie – wer die Datei dazwischen austauscht, bekommt eine Ablehnung. Verweise
  (`.flatpakref`) nur mit `https://`. **Bewusst so:** Woher eine Datei stammt, prüft niemand; die Rückfrage sagt das.
- **Umzugsdatei (0.50):** enthält keine Passwörter, WLAN-Zugänge, App-Einstellungen oder Dokumente; von Druckern stehen nur Name,
  Modell und Kennung darin (eine Adresse könnte Zugangsdaten enthalten). Sie entsteht mit den Rechten 600. Beim Öffnen gilt sie als
  fremd: Das Verzeichnis des Archivs wird vor dem Auspacken geprüft (nur bekannte Orte, keine Verknüpfungen nach außen, höchstens
  1 GB), Paketnamen, Kennungen und Druckernamen nach festem Muster, Kernel- und Treiberpakete fallen heraus. Installiert wird nur
  über `system-aendern software-installieren` und `drucker-einrichten`; die Adresse eines Druckers kommt aus der Suche im Netz, nicht
  aus der Datei. **Bewusst so:** Leisten und Widgets aus der Datei gelten danach auf dem Desktop – nur eigene Umzugsdateien öffnen.
- **Windows-Programme und fremde Pakete (0.49):** `.exe`, `.msi`, `.deb` und `.rpm` werden nur gelesen (`core/src/foreign.rs`): der
  Anfang der Datei und bei `.exe` der Produktname aus den Ressourcen, höchstens 8 MiB. Gestartet oder installiert wird davon
  nichts; die Seite führt zu einer App unter Entdecken.
- **Entfernen:** Nähme `pacman -Rs` ein Paket aus der Schutzliste mit (Kernel, Grundsystem,
  Plasma-Kern, alles `mikos-*`), lehnt das Werkzeug ab.
- **Nicht dabei:** AUR (Bauanleitungen von Nutzern als root bauen), Installieren von GitHub (außer AppImages, siehe dort).
  Chaotic-AUR erscheint nur, wenn es unter Paketquellen eingebunden wurde, und ist als inoffiziell
  markiert – auch im Plan vor dem Installieren.

### Paketquellen

MikOS bringt neben den Quellen von Arch nur die eigene mit (`[mikos]`, siehe
[Bewusst offen](#bewusst-offen)). Drei weitere lassen sich auf Wunsch einbinden – jede mit Rückfrage,
Snapshot davor und einem Rückweg.

**multilib (0.20).** Eine Quelle von Arch Linux selbst (32-Bit-Pakete), mit den Schlüsseln von Arch
geprüft – kein neuer Schlüssel, kein fremder Anbieter. Das Werkzeug trägt einen markierten
Abschnitt am Ende von pacman.conf ein und lädt vorher nur diese eine Paketliste.

**Chaotic-AUR (0.19).**
Als Vorgabe hat MikOS Chaotic-AUR verworfen (12.12.); seit dem 13.12. lässt es sich auf Mikes
Wunsch über die Seite System einbinden. Es gilt dasselbe wie bei Liquorix unten, mit diesen
Unterschieden:

- **Mehr Vertrauen nötig:** Die Pakete baut ein Automat aus Bauanleitungen des AUR, die jeder
  Nutzer einstellen kann. Das Paket chaotic-keyring bringt die Schlüssel mehrerer Betreuer mit;
  pacman vertraut ihnen danach für Pakete aller Quellen. Das steht in der Rückfrage.
- **Fester Fingerabdruck** des Primärschlüssels `EF925EA60F33D0CB85C44AD13056513887B78AEB`
  (`3056513887B78AEB`, wie aur.chaotic.cx ihn nennt). Mit ihm müssen chaotic-keyring und
  chaotic-mirrorlist signiert sein – das Werkzeug installiert sie mit einer eigenen kurzen
  pacman-Konfiguration, die Signaturen auch für geladene Paketdateien verlangt.
- **Erst prüfen, dann eintragen:** Der Abschnitt kommt erst in pacman.conf, wenn sich die
  Paketliste der Quelle laden ließ – eine tote Quelle bräche sonst jede Aktualisierung ab.
- **Rückweg:** „Austragen“ entfernt Abschnitt, Paketliste, die beiden Pakete und den selbst
  geholten Schlüssel. Daraus installierte Pakete bleiben und veralten; das Werkzeug nennt sie.
  Die übrigen Schlüssel aus chaotic-keyring bleiben im Schlüsselbund von pacman, ohne die Quelle
  haben sie nichts mehr zu beglaubigen.

**Liquorix (0.14).**
Mike hat am 10.12. entschieden, den Liquorix-Kernel anzubieten, obwohl es ihn nur aus der eigenen
Paketquelle seines Entwicklers gibt. Was das bedeutet und wie es begrenzt ist:

- **Der Schlüssel gilt für alles.** pacman unterscheidet bei vertrauten Schlüsseln nicht nach
  Quellen: Ein lokal signierter Schlüssel könnte Pakete jeder Quelle beglaubigen. Wer den Schlüssel
  von Liquorix kontrolliert, hätte damit Zugang zum System – das steht so in der Rückfrage.
- **Fester Fingerabdruck** `C5ADB4F3FEBBCE27A3E54D7D9AE4078033F8024D` (der Schlüssel, den
  liquorix.net in seinem Installationsskript nennt, `9AE4078033F8024D`; abgeglichen mit
  keys.openpgp.org und mit dem Namen, den die Probe vom Schlüsselserver bekommt). Geholt wird nach
  dem vollen Fingerabdruck; signiert wird nur genau dieser Schlüssel.
- **Ans Ende** von `/etc/pacman.conf`, nach allen anderen Quellen, mit `SigLevel = Required
  DatabaseOptional`: Pakete müssen signiert sein; gleichnamige Pakete anderer Quellen gehen vor.
- **Keine halbe Aktualisierung:** Beim Eintragen lädt das Werkzeug nur die Paketliste von
  liquorix.net (eigene kurze pacman-Konfiguration), nicht alle Listen.
- **Rückweg:** Mit dem Kernel trägt das Werkzeug Quelle und Schlüssel wieder aus – den Schlüssel
  nur, wenn es ihn selbst geholt hat (`/var/lib/mikos-cockpit/liquorix-schluessel`). Eine von Hand
  eingetragene Quelle fasst es nicht an.
- Vor dem Eintragen legt das Werkzeug selbst einen Snapshot an (Quelle und Schlüssel sind keine
  Paketvorgänge, snap-pac sähe sie nicht).

### Kernel, Treiber, Aufräumen (0.13, 0.18)

- **Zwischenspeicher ohne Snapshot:** Ein Snapshot hielte die gelöschten Paketdateien fest und
  machte keinen Platz frei; die Dateien lädt pacman bei Bedarf neu.
- **Verwaiste Pakete mit `pacman -R`**, nicht `-Rns`: entfernt wird genau, was in der Rückfrage
  steht; geänderte Einstellungsdateien bleiben als `.pacsave`.
- **Kernel mit `pacman -S --needed`**, ohne `-y`: Sind die Paketlisten veraltet, schlägt das Laden
  fehl, statt eine halbe Aktualisierung zu machen.
- **Treiber ohne chwd** (Arch, 0.18): Die App nennt je Grafikkarte feste Pakete aus den
  Paketquellen von Arch; das Werkzeug installiert nur Pakete aus derselben festen Liste. Ein
  Treiber wird nicht gewechselt (etwa NVIDIA von fertigen Modulen auf DKMS) – das bleibt Handarbeit.
- **Fingerabdruck für sudo** (0.18, 0.20): `pam_fprintd` steht als `sufficient` vor den übrigen
  auth-Zeilen von `/etc/pam.d/sudo` (Kopie davor unter `/var/lib/mikos-cockpit`); `timeout=10`
  verkürzt nur die Wartezeit bis zur Passwortfrage.

### Vela (0.16)

- **Ein Paket, fest benannt.** `vela-installieren` und `vela-entfernen` nehmen keine Argumente; das
  Werkzeug installiert nur `mikos-vela` aus den eingetragenen Paketquellen (`pacman -S --needed`,
  ohne `-y`) und entfernt es mit `pacman -Rs` – genau die Pakete, die die Rückfrage nennt
  (`pacman -Rsp`). Snapshot davor wie bei allen Paketvorgängen.
- **Voraussetzungen prüft die Seite, nicht das Werkzeug.** Prozessor, Grafik und Kernel liest die
  App ohne Verwalterrechte (`/proc/cpuinfo`, `vulkaninfo`, `/proc/sys/kernel/osrelease`) und sperrt
  den Knopf. Wer das Werkzeug von Hand mit Passwort aufruft, kann Vela auch ohne sie installieren –
  das schadet nichts außer einer Sitzung, die nicht startet; Plasma bleibt unberührt.
- **Nicht im Betrieb entfernen:** Läuft `vela-compositor` (irgendein Benutzer ist in Vela
  angemeldet), lehnt das Werkzeug das Entfernen ab.
- **Vela ist fremder Code in Beta**, gebaut aus dem Fork `erebus04/vela` (Stand des Originals plus
  eigener Branches, siehe `packages/mikos-vela`). Velas eigener Update-Dienst ist abgeschaltet;
  Updates kommen nur über die MikOS-Paketquelle. Die Einstellungen in `~/.config/vela` bleiben beim
  Entfernen (gehören dem Benutzer).

## Bootmenü und Snapshots

### Bootmenü (0.17)

- **Das Bootmenü schreibt nicht die App.** Einträge legen die Limine-Werkzeuge an
  (`limine-mkinitcpio`, `limine-update`); das Werkzeug ändert von Hand nur zwei Einstellungen oben
  in limine.conf (`default_entry: 2`, `remember_last_entry: no`) und eine Zeile in
  /etc/default/limine (`BOOT_ORDER`). Kernel-Parameter (`KERNEL_CMDLINE`) fasst es nicht an.
- **Die EFI-Partition erfasst kein Snapshot.** Deshalb vorher eine Kopie von limine.conf und
  /etc/default/limine unter /var/lib/mikos-cockpit (und ein Snapshot für /etc). Nach dem Eintragen
  prüft das Werkzeug, ob der gewählte Kernel oben steht und die Einstellungen stimmen; sonst stellt
  es BOOT_ORDER und die beiden Zeilen wieder her und lässt `limine-update` das Menü neu schreiben.
  Eine alte limine.conf kopiert es bewusst nicht zurück: Sie enthält Prüfsummen (BLAKE2) der
  Kernel und Initramfs-Dateien, die nach dem Neubau nicht mehr passen.
- **Prüfsumme der limine.conf im Startprogramm** (`ENABLE_ENROLL_LIMINE_CONFIG=yes`, Secure Boot):
  Dann startet Limine nach einer Änderung von Hand nicht mehr, wenn die Prüfsumme nicht neu
  eingetragen wird. Das Werkzeug ändert das Bootmenü in diesem Fall gar nicht.
- **Aufbau des Menüs:** `default_entry: 2` zählt nur dann den ersten Kernel, wenn oben der
  aufgeklappte Eintrag des Systems steht (`/+MikOS`) – so legt CachyOS das Menü an. Ist es anders
  (etwa ein Windows-Eintrag oben), ändert das Werkzeug nichts.

### Snapshots (0.30)

- **Lesen ohne Passwort, ändern mit.** Die Liste kommt wie bisher über `snapshots-lesen` (nur
  lesen). Anlegen, Löschen und Aufräumen sind drei fest eingebaute Befehle von `system-aendern`
  (`snapshot-anlegen`, `snapshots-loeschen`, `snapshots-aufraeumen`) – erst die Rückfrage mit
  allem, was geschieht, dann das Passwort.
- **Eingaben prüft das Werkzeug selbst.** Die Beschreibung: eine Zeile, höchstens 80 Zeichen,
  nur Buchstaben, Ziffern, Leerzeichen und `. , : ; ( ) _ + - / # ! ?`, nicht mit `-` beginnend;
  sie geht als ein Argument an snapper, nie durch eine Shell. Nummern: nur Ziffern, und nur
  solche, die snapper gerade nennt.
- **Kein Snapshot vor dem Löschen von Snapshots** – er hielte genau das fest, was weg soll. Die
  Rückfrage sagt, dass Gelöschtes nicht zurückkommt, und warnt, wenn danach keiner mehr da wäre.
  „Vorher“ und „nachher“ eines Paketvorgangs werden zusammen gelöscht.
- **Aus einem Snapshot gestartet: nichts ändern.** Läuft das System aus einem Snapshot (Kernel-Zeile
  `rootflags=subvol=…/<Nummer>/snapshot`), lehnen App und Werkzeug alle drei Befehle ab und
  zeigen stattdessen den Hinweis zum Wiederherstellen.
- **Zurückgehen macht das Werkzeug von Limine.** „Wiederherstellen“ startet
  `/usr/bin/limine-snapper-restore` (fester Pfad, ohne Argumente, mit den Rechten des Benutzers).
  Es fragt selbst nach Snapshot, Bestätigung und Passwort, stellt auch die passenden Kernel auf
  der EFI-Partition wieder her und sichert vorher den jetzigen Stand. MikOS Cockpit baut das
  nicht nach – ein zweiter Weg an derselben Stelle wäre eine zweite Fehlerquelle.

- **Start aus einem Snapshot: beschreibbar nur im Arbeitsspeicher (seit 16.12.2026).** Snapshots sind nur
  lesbar. `mikos-apply` trägt deshalb den Hook der Limine-Werkzeuge in die Initramfs ein
  (`sd-btrfs-overlayfs`, Drop-in `/etc/mkinitcpio.conf.d/40-mikos-snapshot-start.conf`): Wird aus einem nur
  lesbaren Snapshot gestartet, liegt eine Schicht im Arbeitsspeicher darüber (overlayfs). Ohne sie scheitern
  Dienste, die schreiben müssen – darunter die Anmeldeverwaltung. Was in einer solchen Sitzung am System
  geändert wird, ist nach dem Neustart weg; der Snapshot bleibt, wie er war. `/home` ist ein eigenes
  Subvolume und wird wie immer geschrieben. Der gewöhnliche Start ist nicht betroffen.

- **In einer solchen Sitzung ändert MikOS Cockpit nichts am System (seit 0.35.2).** Pakete und
  Einstellungen lägen nur im Arbeitsspeicher und wären nach dem Neustart weg; ein Update oder ein Kernel
  schriebe trotzdem in den Startbereich (`/boot` liegt auf der EFI-Partition, außerhalb jedes Snapshots),
  der dann nicht mehr zum eigentlichen System passte. Die Rückfrage lehnt jeden Eingriff ab, bevor ein
  Passwort verlangt wird, und `system-aendern` lehnt jeden Befehl noch einmal ab. Für `pacman` in der
  Konsole gilt das nicht – siehe [Bewusst offen](#bewusst-offen).

Dass der Start aus einem Snapshot wirklich funktioniert, prüft die Start-Probe in `mikos-repo`
(`scripts/test-installation.sh` mit `MIKOS_SNAPSHOT=1`, auch mit verschlüsselter Platte) bei jeder
Änderung an den Boot-Paketen und vor jedem ISO: zwei Snapshots, dazwischen eine erkennbare
Änderung, Start aus dem älteren über das Bootmenü, danach wieder ein gewöhnlicher Start.

## MikOS Rettung (seit dem 24.12.2026)

Das Notfallsystem auf der Startpartition (`packages/mikos-rettung`) läuft als root und fragt nach keinem Anmeldepasswort.
**Bewusst so:** Wer vor dem Rechner sitzt, kann ihn ebenso von einem USB-Stick starten; die Rettung gibt ihm nichts dazu. Vor
fremden Augen schützt die Verschlüsselung der Platte – ohne ihr Kennwort (oder den Wiederherstellungsschlüssel) kommt auch
die Rettung nicht an das System. Das Kennwort wird nur an `cryptsetup` weitergereicht, nie auf die Platte und nie ins
Protokoll geschrieben (das prüft die Probe). Auf der unverschlüsselten Startpartition liegt `rettung.conf` mit Tastatur,
Kennungen der Partitionen und dem Rechnernamen, nichts Geheimes. Die gesicherten Protokolle nennen Programme, Geräte und Netze; wer
sie auf die Startpartition legt, legt sie unverschlüsselt ab – das Menü sagt vorher, was darin steht. Einen Rechner im
Ruhezustand ändert die Rettung nur nach einer eigenen Warnung, weil die schlafende Sitzung sonst das Dateisystem zerstörte.

## Zustand, Ruhezustand, Start-Einstellungen (0.41)

### Zustand: nur lesen

Die Seite System › Zustand liest ohne Verwalterrechte: `udisksctl dump` (was die Platten über sich sagen; für
NVMe-Platten dazu je eine Abfrage `SmartGetAttributes` über `busctl`), die Fehlerzähler von Btrfs aus
`/sys/fs/btrfs/…/error_stats`, `df` für System und EFI-Partition, `systemctl list-units --failed` (System und
Benutzer), `systemctl show` und `journalctl` für den Prüflauf sowie `~/.config/kuprc` für die Sicherung. Den Pfad
eines Laufwerks reicht die Seite nur an `busctl` weiter, wenn er unter `/org/freedesktop/UDisks2/drives/` liegt
und aus Buchstaben, Ziffern und `_` besteht. Das Protokoll eines Dienstes (`journalctl --unit …`) gibt es nur für
Namen aus der gelesenen Liste; alle Texte werden von Steuerzeichen befreit und als reiner Text gezeigt.

Die Seite wertet, sie repariert nicht: Meldet eine Platte eine kritische Warnung oder zählt das Dateisystem
Fehler, steht dort „Daten sichern“ – mehr kann ein Programm an dieser Stelle nicht ehrlich versprechen.

### Prüflauf des Dateisystems

`pruefung-starten` startet `btrfs-scrub@-.service` (aus btrfs-progs), `pruefung-timer an|aus` schaltet
`btrfs-scrub@-.timer`. Beide Befehle nehmen sonst nichts an und laufen nur, wenn das System auf Btrfs liegt. Der
Lauf liest und vergleicht; er ändert nichts. Ein Snapshot entsteht dafür nicht. Seit 0.42 schaltet der Installer den
Zeitplan ein (monatlich, mit niedrigster Priorität für Rechner und Platte); auf einem Notebook läuft er auch im
Akkubetrieb, wenn der Termin fällig ist.

### Ruhezustand

`ruhezustand an` legt eine Auslagerungsdatei in der Größe des Arbeitsspeichers an – in einem eigenen Subvolume
`@swap` unter `/swap` (ein Subvolume mit aktiver Auslagerungsdatei lässt sich nicht als Snapshot festhalten; in `@`
stünde sie den Snapshots im Weg) – und trägt zwei Zeilen zwischen Markierungen in `/etc/fstab` ein. Vorher
entsteht ein Snapshot; eine Kopie der `fstab` bleibt unter `/var/lib/mikos-cockpit`. `ruhezustand aus` nimmt genau
das wieder weg; ein Subvolume löscht es nur, wenn es leer ist.

- **Am Start ändert sich nichts.** Keine Kernel-Parameter, kein Eingriff ins Bootmenü: Wo das Abbild liegt, merkt
  sich systemd beim Einschlafen in einer UEFI-Variable, und die Initramfs (mit systemd) liest sie. Schlägt das
  Aufwachen fehl, startet das System gewöhnlich – verloren ist dann die offene Sitzung, nicht das System.
- **Voraussetzungen**, die Seite und Werkzeug prüfen: Btrfs, Start über UEFI, Initramfs mit systemd, ein Kernel
  ohne Riegel (bei Secure Boot sperrt „lockdown“ den Ruhezustand), genug Platz (Datei und 10 GiB Luft). Eine
  Auslagerung, die jemand anders eingerichtet hat, fasst das Werkzeug nicht an.
- **Was im Abbild steht.** Das Abbild enthält den Arbeitsspeicher – auch geöffnete Dokumente und Schlüssel. Bei
  verschlüsselter Platte liegt es in der verschlüsselten Partition, und der Start fragt vor dem Aufwachen nach
  dem Kennwort. Ohne Verschlüsselung liegt es lesbar auf der Platte, wie alle anderen Daten dort auch.
- **Zurückgehen auf einen Snapshot.** Die Auslagerungsdatei liegt außerhalb der Snapshots, `/etc/fstab` darin. Beides
  kann deshalb auseinanderlaufen, und für beide Richtungen ist vorgesorgt: Nennt `/etc/fstab` die Auslagerung, obwohl
  Subvolume und Datei fehlen, startet das System trotzdem (die Einträge tragen `nofail`), und „Entfernen“ räumt
  auf. Liegt umgekehrt `@swap` mit der Datei noch da, ohne dass `/etc/fstab` davon weiß, übernimmt „Einrichten“
  es – aber nur, wenn dort nichts anderes liegt als eine Datei, die das Kennzeichen einer Auslagerung trägt.
- **Snapshots und Ruhezustand.** Die Initramfs weckt, bevor sie das System einhängt. Wer nach dem Einschlafen im
  Bootmenü einen Snapshot wählt, dürfte deshalb die schlafende Sitzung zurückbekommen und nicht den Snapshot – das
  ist nicht geprüft. Zum Starten aus einem Snapshot den Rechner vorher gewöhnlich ausschalten, nicht in den
  Ruhezustand schicken.

- **Virtuelle Maschinen.** In einer QEMU-Maschine vom Typ q35 (auch unter virt-manager) läuft nach jedem
  Einschalten der Wachhund der virtuellen Hauptplatine an (iTCO). Das aufgeweckte System weiß davon nichts, und der
  Wachhund setzt die Maschine kurz nach dem Aufwachen zurück – in der Probe nach 13 Sekunden, QEMU meldete
  `WATCHDOG`. Die Seite nennt das in solchen Maschinen; die Probe klemmt den Wachhund für diese Phasen ab
  (`ICH9-LPC.noreboot=true`). Ob ein echter Rechner mit diesem Wachhund dasselbe zeigt, ist nicht geprüft – üblich
  ist, dass die Firmware ihn beim Einschalten anhält.

### Start-Einstellungen

`bootmenue-wartezeit` setzt `timeout:` oben in `limine.conf` (nur 1, 2, 3, 5, 8, 10, 15 oder 30 Sekunden – mit 0
erschiene das Menü nicht mehr, und die Snapshots wären beim Start nicht zu erreichen), mit Kopie der Datei unter
`/var/lib/mikos-cockpit`; es ändert nichts, wenn die Prüfsumme der `limine.conf` im Startprogramm eingetragen ist.
`bootmenue-snapshots` setzt `MAX_SNAPSHOT_ENTRIES` von limine-snapper-sync (3 bis 10) und gleicht das Bootmenü ab;
eine Zeile darüber merkt, dass die Zahl von Hand gewählt ist – `mikos-apply` lässt sie dann stehen.

„Neu starten ins UEFI“ ruft kein Werkzeug von MikOS: `systemctl reboot --firmware-setup`, die Abfrage des
Passworts kommt von systemd (Polkit). Die Seite bietet es nur an, wenn die Firmware es kann
(`OsIndicationsSupported`).

## Firmware

**Firmware-Updates (System › Updates, seit 0.35).** Gesucht wird mit `fwupdmgr refresh` und
`fwupdmgr get-updates --json` – ohne Verwalterrechte, ändert nichts. Eingespielt wird mit dem festen
Befehl `fwupdmgr update --assume-yes --no-reboot-check`: keine Angabe kommt aus der Oberfläche oder
aus einer Datei, eine Auswahl einzelner Geräte gibt es bewusst nicht. Anders als die übrigen
Eingriffe läuft das **nicht** über `system-aendern` und `pkexec`: Die Rechte prüft der Dienst fwupd
selbst (seine eigene Polkit-Abfrage), MikOS Cockpit startet nur den Befehl als Benutzer. Einen
Snapshot davor gibt es nicht, weil Firmware nicht im Dateisystem liegt – ein Snapshot könnte sie
nicht zurückholen. Dafür zeigt die Rückfrage jedes Gerät mit alter und neuer Fassung und warnt vor
dem Ausschalten. Den Neustart macht der Benutzer selbst. Was die Firmware taugt, verantwortet der
Hersteller; fwupd prüft die Signaturen des Linux Vendor Firmware Service.

**Ergebnis je Gerät (seit 0.35.2).** Vor dem Einspielen merkt sich die App, was angeboten ist
(`fwupdmgr get-updates --json`, ohne Netz), danach liest sie den Verlauf von fwupd
(`fwupdmgr get-history --json`) – beides liest nur. Die Meldung nennt je Gerät: eingespielt, für den
nächsten Neustart vorgemerkt, gescheitert (mit dem Grund von fwupd) oder „kein Ergebnis gemeldet“. Ist
ein Teil gelungen und ein anderer nicht, ist das „teilweise“ (Warnung). Gezählt wird nur ein Eintrag zum
selben Gerät und zur angebotenen Fassung; gibt fwupd keine Auskunft, entscheidet die Rückgabe von `fwupdmgr`.

## Firewall

Eine Verwaltung der Firewall hat MikOS Cockpit nicht – es zeigt ihren Zustand an.

- **Einrichtung (0.20):** `ufw`, einmal von `mikos-apply` eingeschaltet – eingehend gesperrt,
  ausgehend erlaubt (Vorgabe von ufw). mDNS (Drucker- und Gerätesuche) lässt ufw durch. Danach fasst
  MikOS die Einstellung nicht mehr an; abschalten: `sudo ufw disable`.
- **Anzeige (Startseite, seit 0.35):** Nur lesend und aus Dateien (`/etc/ufw/ufw.conf`, Verknüpfungen unter
  `/etc/systemd/system/*.wants`); kein Programm wird gestartet. Gezeigt wird deshalb, was beim Start
  des Systems gilt – ob gerade Regeln geladen sind, ließe sich nur mit Verwalterrechten fragen. Die
  Kachel öffnet die Firewall-Seite der Systemeinstellungen; MikOS Cockpit selbst ändert an der
  Firewall nichts.

## AppImages

Seit 0.48 unter Software › Aus Datei, zusammen mit den Flatpaks aus einer Datei (deren Grundsätze: Abschnitt Software).

### Grundsätze (seit 0.28)

- **Keine Verwalterrechte.** Alles liegt im Ordner des Benutzers (`~/Applications`, Starter unter
  `~/.local/share/applications`); `pkexec` und `system-aendern` kommen nicht vor.
- **Ansehen ohne Starten.** Name, Symbol und Fassung liest `unsquashfs` aus dem AppImage (nur
  Starter und Bilder, in einen eigenen Ordner unter `~/.cache`); Verweise, die aus diesem Ordner
  hinauszeigen, und Dateien über 4 MiB werden nicht angefasst. Das AppImage selbst wird dabei
  nicht ausgeführt.
- **Herkunft.** Geladen wird nur von `https://github.com/<besitzer>/<projekt>/releases/download/…`
  des eingetragenen Projekts, über `curl` mit `--proto =https --proto-redir =https`. Geprüft
  werden die Größe und, wo GitHub sie nennt, die SHA-256-Summe laut Release sowie dass es eine
  ELF-Datei ist. **Der Inhalt wird nicht geprüft:** GitHub-Releases sind nicht signiert, und ein
  AppImage läuft ohne Sandbox mit den Rechten des Benutzers. Die Seite sagt das.
- **Starter.** Werte aus dem AppImage kommen einzeilig und ohne Steuerzeichen in den Starter; die
  Zeile `Exec=` enthält nur den Pfad der Datei (maskiert nach der Desktop-Entry-Spezifikation),
  nie etwas aus dem AppImage. Dateinamen in `~/Applications` bestehen aus Buchstaben, Ziffern und
  `._-+`.
- **Löschen.** Entfernt werden nur Dateien, die unmittelbar in `~/Applications` liegen und keine
  Verweise sind; alles andere bleibt und wird genannt.

### Quellen (seit 0.31)

- **Fünf Arten von Quellen:** GitHub (wie bisher), GitLab (gitlab.com oder ein genannter Server),
  Codeberg/Gitea/Forgejo, die feste Adresse einer `.zsync`-Datei und die feste Adresse der
  AppImage-Datei selbst. Gefragt wird ohne Anmeldung, nur über https (auch bei Weiterleitungen);
  Adressen mit Anmeldedaten, Port, Leer- oder Sonderzeichen nimmt die App nicht an.
- **Dateien nur vom Dienst selbst.** Bei GitHub nur aus dem Release des Projekts, bei Gitea und
  GitLab nur Dateien auf demselben Server. Verweise eines GitLab-Releases auf fremde Server
  zählen nicht – dafür ist die feste Adresse da, die der Benutzer dann bewusst einträgt.
- **Wie viel geprüft wird, hängt von der Quelle ab** – und die App sagt es vor dem Laden und danach:
  GitHub Größe und SHA-256; `.zsync` Größe und SHA-1 (die Prüfsumme kommt vom selben Server wie
  die Datei: Sie schützt vor kaputten Downloads, nicht vor einem übernommenen Server); Gitea nur
  die Größe; GitLab und feste Adressen ohne Längenangabe nichts.
- **„Neuer“ bei festen Adressen:** bei `.zsync` die Prüfsumme aus der Datei; bei einer
  AppImage-Adresse die Angaben des Servers (ETag, sonst Änderungsdatum und Länge). Macht der Server
  keine Angaben, meldet die App nie ein Update.
- **Eine eingebettete zsync-Adresse** (aus dem AppImage) wird wie jede eingebettete Quelle
  angezeigt, bevor die Datei aufgenommen wird; über http lehnt die App sie ab.

### Robustheit (seit 0.35.1)

- **Beschädigte Dateien.** Der Kopf einer ELF-Datei wird mit geprüfter Arithmetik gelesen; eine
  abgeschnittene oder unsinnige Datei führt zu einer Meldung, nicht zu einem Absturz.
- **Auspacken in Grenzen.** Bevor `unsquashfs` Starter und Bilder herausholt, listet die App den
  Inhalt und packt nur aus, wenn es höchstens 200 Dateien und zusammen höchstens 64 MiB sind – ein
  AppImage, das Millionen passender Dateien enthält, füllt so nicht den Benutzerordner.
- **Ersetzen lässt sich zurücknehmen.** Beim Aktualisieren und beim Aufnehmen wird die vorige
  Datei erst beiseitegelegt und erst gelöscht, wenn die neue liegt und der Eintrag gespeichert ist.
  Scheitert ein Schritt, steht alles wie zuvor; halbe Kopien bleiben nicht liegen. Tests stellen
  beide Fälle nach.
- **Downloads.** `curl` bricht ab, wenn eine Minute lang weniger als 1 KiB je Sekunde kommt; die
  Datei darf höchstens 4 GiB groß und nicht leer sein. Die Meldung nennt den Grund (kein Netz,
  Zeitüberschreitung, Zertifikat, zu groß, abgebrochen).

Seit 0.35.2:

- **Ein Download zur Zeit.** Die Teil-Datei hat einen festen Namen (die Oberfläche liest daran den
  Fortschritt ab). Eine Dateisperre im Cache (`flock`, endet mit dem Prozess) sorgt dafür, dass ein zweiter
  Download – etwa aus einem zweiten Fenster – nicht anläuft und das Stück des ersten nicht anrührt.
- **Eigener Ordner je Prüfung.** Jedes Ansehen packt nach `~/.cache/mikos-cockpit/appimage-lesen-<Prozess>-<Zähler>`
  aus. Aufgeräumt werden Ordner beendeter Prozesse sowie ältere eigene; nie einer, in dem gerade gearbeitet wird.
- **Entfernen meldet Fehler.** Lässt sich eine Datei nicht löschen, hört das Entfernen dort auf, nennt Pfad
  und Grund, und der Eintrag bleibt für einen neuen Versuch.
- **Weiterleitungen.** `curl` folgt höchstens fünf (statt bis zu 50), weiter nur über https.

### Fundstücke (seit 0.45.0)

- **Kein eigener Weg ins System.** Die Seite Fundstücke liest nur die mitgelieferte Liste
  (`core/data/fundstuecke.txt`, im Programm einkompiliert); dazu, seit 0.46, die Datei `stand.json`.
- **Eine kleine Datei aus dem Repo von MikOS (seit 0.46).** Beim Öffnen lädt die Seite höchstens einmal am Tag
  `raw.githubusercontent.com/erebus04/mikos/fundstuecke-stand/stand.json` (`curl`, nur https, höchstens 256 KiB, dieselben
  Grenzen wie die anderen Abrufe) und legt sie unter `~/.cache/mikos-cockpit` ab. Darin stehen je Projekt Fassung und Tag
  des neuesten Releases; sie werden nur angezeigt (Datum geprüft, Fassung gekürzt, ohne Steuerzeichen). Adressen kommen
  nie von dort: Maßgeblich bleibt die eingebaute Liste. Die Projekte selbst werden nicht gefragt. Wann die Seite zuletzt offen
  war und welche Einträge es da gab, steht in `~/.local/share/mikos-cockpit/fundstuecke-besuch.json` und geht nirgends hin.
- **Aufnehmen = Nachschlagen unter Software › Aus Datei.** Der Knopf trägt die Projektadresse aus der Liste in das Feld
  der AppImage-Seite ein und schlägt nach. Alles Weitere ist der bekannte Weg oben: Datei wählen, Größe und Prüfsumme
  gegen die Angaben des Dienstes, erst nach dem Bestätigen in `~/Applications`. Die Liste kann so nichts an der
  Prüfung vorbei installieren.
- **Adressen geprüft.** Beim Lesen der Liste müssen Webseite und Quelltext `https://` sein; „AppImage | ja“ nimmt nur
  Projekte bei GitHub, GitLab oder Codeberg an (derselbe Leser wie die AppImage-Seite). Die Tests des Kerns lehnen
  eine Liste mit anderen Adressen ab, der Paketbau also auch.
- **Links öffnen im Browser** (`Qt.openUrlExternally`, also `xdg-open`); die App lädt dort nichts.
- **Was die Liste verspricht, prüft ein Ablauf auf GitHub** (`.github/workflows/fundstuecke.yml`, täglich und von
  Hand): Gibt es die Repos noch, sind sie archiviert, hat das neueste Release das AppImage? Der Job, der fremde Angaben liest,
  hat keine Rechte zum Schreiben; ein zweiter legt das Ergebnis in den Zweig `fundstuecke-stand` und führt nichts davon aus.

## Fremde Dateien und Downloads

**Was MikOS Cockpit aus dem Netz holt** – vollständig:

| Was | Wie | Wann |
|---|---|---|
| Paketlisten und Pakete | `pacman`, `checkupdates`, `flatpak` – mit deren eigener Prüfung | auf Knopfdruck; der Update-Hinweis sucht alle sechs Stunden |
| Bildschirmfotos im Reiter Software | Adressen aus den App-Daten, nur `https://` | wenn eine App geöffnet wird |
| AppImages und die Angaben ihrer Quellen | `curl`, nur https (auch bei Weiterleitungen) | auf Knopfdruck; der Update-Hinweis fragt die Quellen |
| Firmware-Verzeichnis und Firmware | `fwupdmgr` (Linux Vendor Firmware Service, signiert) | auf Knopfdruck, mit der Suche nach Aktualisierungen |
| Schlüssel für Liquorix und Chaotic-AUR | `pacman-key`, nach festem Fingerabdruck | beim Einbinden der Quelle |

Themes aus dem KDE-Store lädt die App bewusst nicht (sie können Code mitbringen).

**Theme-Dateien (`.json`) und Profile.** Werte werden geprüft, bevor sie an ein Werkzeug gehen:
Namen dürfen nicht mit `-` beginnen (sonst könnten sie als Option gelesen werden) und keine
Steuerzeichen enthalten; Dateien werden höchstens bis 256 KB gelesen. Ordnernamen für eigene
Themes, Layouts und Profile bildet die App selbst (`store::valid_slug`), nie aus einem Pfad in
der Datei.

**Theme-Archive (`.tar.gz`, seit 0.10).** Bewusst nicht enthalten: Globale Designs (sie bringen
QML- und JavaScript-Code mit, den Plasma ausführt), Programmteile (Fensterdekorationen als
Bibliothek, Anwendungsstile). Erlaubt sind nur Daten: Farbschemata, Plasma-Stile, Icons,
GTK-Themes, Aurorae-Dekorationen (bis 0.32 auch Kvantum-Themes). Beim Import:

- höchstens 500 MB groß, `tar` läuft mit Zeitgrenze (5 Minuten);
- das Verzeichnis des Archivs wird **vor** dem Auspacken geprüft: nur Dateien, Ordner und
  Verknüpfungen; nur die erlaubten Orte; keine absoluten Pfade und kein `..`; Verknüpfungen nur
  innerhalb ihres Bestandteils; zusammen höchstens 1 GB und 200 000 Einträge;
- ausgepackt wird in einen eigenen Ordner, ohne Besitzer und Rechte aus dem Archiv
  (`--no-same-owner --no-same-permissions`), danach werden die Rechte vereinheitlicht (Ordner
  755, Dateien 644 – nichts wird ausführbar) und der ausgepackte Baum ein zweites Mal geprüft;
- installiert wird nur, was es noch nicht gibt; Vorhandenes wird nie ersetzt.

Beim **Export** samt Dateien folgt die App Verknüpfungen nur innerhalb des Ordners, in dem der
Bestandteil liegt (etwa `/usr/share/icons`). Zeigt eine Verknüpfung in einem Icon-Theme in den
Benutzerordner, gerät von dort nichts ins Archiv.

**Bilder.** Werden mit Qt gelesen und als neue Datei gespeichert (Zuschnitt); das Original bleibt
unverändert. Für den Anmeldebildschirm siehe oben.

**Plasma-Skripte.** Wallpaper je Bildschirm, Diashow und Layouts gehen als Skript an Plasma
(`evaluateScript`). Werte aus Dateien oder Eingaben stehen darin nur als JSON-Zeichenkette, nie
als Code, und werden als Letztes eingesetzt (siehe unten). Die Skripte der Layouts sind fest
eingebaut; das Symbol des Starters aus den Vorgaben darf nur Buchstaben, Ziffern und `-_.` haben.

## Zugriffe aufs Dateisystem

**Lesen.**

- Die Seite **System** (0.12) liest nur: `/proc`, `/sys` (seit 0.18 auch USB-Geräte, geladene Module, Gehäuseart), `/usr/lib/modules`, (bis 0.17 `/var/lib/chwd`), das Kernel-Protokoll dieses Starts (`journalctl -k -b`, nur wenn der Benutzer es lesen darf; seit 0.18),
  den Paket-Zwischenspeicher, `/var/log/pacman.log` (vom Ende höchstens 8 MB), dazu `pacman -Q`,
  `-Qdtq`, `-Qi` und `snapper list` (nur wenn der Benutzer darf). `checkupdates` läuft nur auf
  Knopfdruck; es lädt die Paketlisten in einen eigenen Ordner und ändert nichts am System.
- Der Reiter Software merkt sich die gelesenen App-Daten unter `~/.cache/mikos-cockpit/software`
  (seit 0.34; gilt nur, solange Fassung der App, Größe und Zeitstempel der Quelldatei passen; seit 0.35.2
  trägt jede Ablage einen Hash über den Pfad ihrer Quelldatei im Namen, und überholte werden aufgeräumt). Der
  Ordner gehört dem Benutzer; ein unbrauchbarer Inhalt führt nur dazu, dass frisch gelesen wird.

**Schreiben.** Als Benutzer nur im Benutzerordner: Einstellungen von Plasma (über deren Werkzeuge),
eigene Themes, Profile und Layouts unter `~/.local/share/mikos-cockpit`, AppImages unter
`~/Applications` mit Startern unter `~/.local/share/applications`, Zwischenspeicher unter `~/.cache`.

- Eigene Dateien (Themes, Profile, Layouts) und die zurückgespielten Leisten-Dateien schreibt die
  App erst unter einem vorläufigen Namen und benennt sie dann um; neue Einträge entstehen in einem
  Arbeitsordner. Ein Abbruch hinterlässt so keine halb geschriebene Datei. Verknüpfungen und
  Dateirechte bleiben dabei erhalten.
- **Geänderte Vorgaben (Startseite, seit 0.35).** MikOS Cockpit merkt sich je Benutzer die zuletzt gesehenen
  Vorgaben (`~/.local/share/mikos-cockpit/vorgaben-gesehen.conf`, nur Namen von Themes). Die Datei
  gehört dem Benutzer; wer sie ändert, erreicht höchstens, dass eine Frage erscheint oder ausbleibt.
  Umgestellt wird nur nach „Übernehmen“, nur für Einstellungen, die noch auf der alten Vorgabe
  stehen, und über dieselben Werkzeuge wie auf der Theme-Seite; die neuen Werte stammen aus der
  Vorgaben-Datei des Pakets `mikos-settings`, nicht aus der gemerkten Datei.
- Der Bericht für die Fehlersuche (`--bericht`, „Bericht kopieren“) enthält keine Pfade aus dem
  Benutzerordner.

**Als root** schreiben nur die Werkzeuge, und nur an festen Orten: was `pacman` und `flatpak`
installieren, markierte Abschnitte in `/etc/pacman.conf`, `/etc/tlp.d/50-mikos-cockpit.conf`, die
Zeile `hosts:` in `/etc/nsswitch.conf`, zwei Einstellungen in `limine.conf` und eine Zeile in
`/etc/default/limine`, `/etc/pam.d/sudo` (Fingerabdruck), Kopien und Merker unter
`/var/lib/mikos-cockpit`; `anmeldung-hintergrund` unter `/var/lib/mikos/anmeldung` und in `/etc/plasmalogin.conf`.

**Schalter für Tests.**

- Umgebungsvariablen für Tests (`MIKOS_COCKPIT_DEFAULTS`, `MIKOS_COCKPIT_CHANGE_ICONS`,
  `MIKOS_COCKPIT_SYSTEM_ROOT`, `MIKOS_COCKPIT_SELFTEST_*`) wirken nur für den Benutzer, der sie
  setzt, und führen zu keinem Recht, das er nicht schon hat. Die Selbsttest-Abläufe laufen nur
  mit `--selftest`. Zeigen die Vorgaben auf andere Werkzeuge (`SYSTEM_TOOL_DIR`, nur über
  `MIKOS_COCKPIT_DEFAULTS` möglich), fragt pkexec für diese nach der allgemeinen Regel – mit
  Passwort und ihrem Pfad in der Abfrage; das kann der Benutzer auch ohne die App.
- `system-aendern` kennt einen Testschalter (`MIKOS_COCKPIT_OHNE_SNAPSHOT=1`, für die Probe im
  Container ohne Btrfs). Er wirkt nur, wenn das Werkzeug **nicht** über pkexec läuft – also nur für
  root selbst; pkexec gibt solche Variablen ohnehin nicht weiter.

## Drucker

- **Was aus dem Netz kommt, ist fremd.** Name, Modell und Fähigkeiten eines Druckers stammen aus
  seiner Ankündigung im Netz (DNS-SD) – jedes Gerät im Netz kann sich als Drucker ausgeben. Die
  App zeigt diese Angaben nur an und baut daraus eine Adresse, deren Name sie Zeichen für Zeichen
  kodiert (%XX); das Werkzeug nimmt nur Adressen nach dem festen Muster an. Eingerichtet wird nur,
  was der Benutzer in der Rückfrage bestätigt hat.
- **Keine Treiber.** Die Seite richtet nur Drucker ohne Treiber ein (`-m everywhere`): Es landet
  kein Programm eines Herstellers auf dem System. Treiber aus dem AUR gibt es nicht (Mike, 11.12.).
- **Testseite ohne Verwalterrechte:** `lp` darf jeder Benutzer; die App schickt nur die feste
  Testseite von CUPS an einen eingerichteten Drucker.
- **/etc/nsswitch.conf:** Damit CUPS einen gefundenen Drucker unter seinem Namen (….local)
  erreicht, trägt „Drucken einrichten“ (wie `mikos-apply`) `mdns4_minimal [NOTFOUND=return]` in die
  Zeile `hosts:` ein – nur, wenn dort noch kein mdns steht; mit eigenem Snapshot davor, über eine
  Zwischendatei. `mdns4_minimal` beantwortet nur Namen auf `.local` und lokale Adressen.
- **Druckersuche heißt Avahi:** `avahi-daemon` kündigt im lokalen Netz auch den eigenen Rechner an
  (Name, Dienste wie die Druckerfreigabe, wenn sie jemand einschaltet). Das ist bei MikOS jetzt
  vorgegeben, weil sonst kein Netzwerkdrucker gefunden wird. Freigegeben wird nichts.

## Update-Hinweis in der Taskleiste

- **Zeigt nur an.** `mikos-cockpit --hinweis` läuft mit den Rechten des Benutzers, ohne `pkexec`.
  Es installiert nichts und ändert nichts am System; ein Klick öffnet MikOS Cockpit bei
  „Aktualisierungen“ – dort gelten die bekannten Regeln (erst zeigen, Snapshot davor, Rückfrage).
- **Die Suche liest nur.** `checkupdates` lädt die Paketlisten in einen eigenen Ordner (die
  Datenbank des Systems bleibt unberührt, es entsteht kein „halbes Update“), `flatpak remote-ls
  --updates` fragt die eingetragenen Quellen, die AppImage-Quellen werden wie in der App gefragt
  (höchstens alle sechs Stunden).
- **Sparsam.** Erste Suche drei Minuten nach der Anmeldung, dann alle sechs Stunden. Dazwischen
  vergleicht der Hinweis einmal in der Minute fünf Zeitstempel (Paketdatenbank, Flatpak- und
  AppImage-Ordner) und sucht nur neu, wenn sich dort etwas geändert hat und es eine Minute ruhig
  war – so verschwindet das Symbol nach einem Update von selbst.
- **Immer sichtbar (seit 0.32.3):** zwei Pfeile, wenn alles aktuell ist, mit Punkt und einer Meldung, wenn
  Aktualisierungen anstehen. Die Meldung kommt nur, wenn es mehr geworden sind.
- **Höchstens einmal je Sitzung** (Socket unter `$XDG_RUNTIME_DIR`); ausblendbar über das Menü
  (bis zur nächsten Anmeldung) oder dauerhaft in den Systemeinstellungen unter „Autostart“.
- **Von außen kommt nur Text an:** Die Zahl der Zeilen aus `checkupdates`/`flatpak` wird gezählt,
  ihr Inhalt nicht ausgeführt und nicht angezeigt.
- **Zustand (seit 0.42):** Mit der ersten Suche und dann einmal am Tag liest der Hinweis den Zustand – dieselben
  Abfragen wie die Seite Zustand, ohne Verwalterrechte. Meldet eine Platte etwas, zählt das Dateisystem Fehler oder
  geht der Platz aus, zeigt das Icon eine Warnung und der Hinweis meldet es einmal. Gescheiterte Dienste meldet er
  nicht (oft harmlos; sie stehen in der App).

## Ein Fenster, Fristen (0.42)

- **Nur ein Fenster je Sitzung.** Das erste Fenster legt einen Socket im Laufzeitordner des Benutzers an
  (`$XDG_RUNTIME_DIR/mikos-cockpit-fenster.sock`, nur für ihn erreichbar). Ein weiterer Start schreibt dort eine Zeile –
  die gewünschte Seite, etwa `system/updates` – und endet; das Fenster kommt nach vorn. Angenommen werden höchstens
  128 Bytes und nur Seitennamen aus Kleinbuchstaben (`[a-z]+(/[a-z]+)?`); alles andere holt das Fenster nur nach vorn.
  Ein übrig gebliebener Socket (Absturz) wird beim nächsten Start ersetzt. Selbsttest und Update-Hinweis nehmen nicht teil.
- **Fristen für Abfragen.** Lesende Programme bekommen eine Frist (am Rechner 30 Sekunden: `udisksctl`, `busctl`,
  `systemctl`, `journalctl`, `df`, `snapper`, `pacman`, `lpstat` …; im Netz 120 Sekunden: `checkupdates`, `fwupdmgr`,
  `flatpak`). Danach wird das Programm beendet, und die Seite sagt, welches nicht geantwortet hat. Keine Frist haben
  `pkexec` (dort wartet die Passwortabfrage auf den Menschen) und alle Eingriffe mit laufender Ausgabe – ein Update
  bricht nie wegen einer Frist ab.

## Installer: verschlüsselte Platte

Seit dem 15.12.2026 kann `mikos-installieren` die Platte verschlüsseln.

- **Was verschlüsselt ist:** die Btrfs-Partition mit System und `/home` (LUKS2, Vorgaben von
  cryptsetup: AES-XTS, Argon2id). **Was nicht:** die EFI-Partition `/boot` mit Limine, Kernel und
  Initramfs – ohne sie könnte der Rechner nicht starten. Wer den Rechner in die Hand bekommt,
  kann die Daten nicht lesen; gegen jemanden, der unbemerkt die Startdateien austauscht, schützt
  erst Secure Boot (eigener, späterer Schritt).
- **Das Kennwort** nimmt der Installer nur mit Zeichen an, die sich beim Start sicher tippen
  lassen (druckbare ASCII-Zeichen, mindestens 8). Es geht über die Standardeingabe an
  cryptsetup, steht in keiner Befehlszeile und nicht im Protokoll.
- **Es gibt kein Zurücksetzen.** Ohne Kennwort sind die Daten verloren. Ein zweites Kennwort
  lässt sich später hinzufügen (`sudo cryptsetup luksAddKey <Partition>`), die Kopfdaten sichern
  (`sudo cryptsetup luksHeaderBackup <Partition> --header-backup-file <Datei>`, Datei außerhalb
  des Rechners aufbewahren).
- **TRIM ist durchgereicht** (`rd.luks.options=discard`), damit SSDs schnell bleiben. Das verrät,
  welche Bereiche der Platte unbenutzt sind, nicht ihren Inhalt – der übliche Kompromiss.
- **Der Installer prüft vor „Fertig“**, dass die Zeile im Bootmenü (`rd.luks.name=…`) und das
  Entsperren in jeder Initramfs (Hook `sd-encrypt`) vorhanden sind.
- **Wiederherstellungsschlüssel (0.44).** Auf Wunsch (Vorgabe: ja) legt der Installer mit
  `systemd-cryptenroll --recovery-key` einen zweiten Schlüssel an; entsperrt wird dafür mit einer Kennwortdatei
  in `/run` (Rechte 600, beim Ende gelöscht), nicht über die Befehlszeile. Der Schlüssel wird vor dem Weitermachen
  einmal zum Öffnen probiert. Er steht **nicht im Protokoll**: Der Textmodus zeigt ihn am Ende (mit QR-Code, wenn
  `qrencode` da ist) und wartet auf die Eingabetaste; mit `--antworten` schreibt der Installer ihn in die Datei
  `SCHLUESSELDATEI` – nur einen absoluten, noch nicht vorhandenen Pfad ohne `..`, in einem Ordner, der root oder
  dem aufrufenden Benutzer gehört, mit `umask 077` und dem aufrufenden Benutzer als Besitzer. MikOS Cockpit legt
  dafür eine zufällig benannte Datei in `$XDG_RUNTIME_DIR` an, liest sie nach dem Lauf, prüft die Form (8 Gruppen
  zu 8 Zeichen aus dem Alphabet von systemd), **löscht sie sofort** und hält den Schlüssel nur im Speicher, bis die
  Seite verlassen wird („Vergessen“). Der QR-Code entsteht im Programm (Baustein `qrcodegen`), nicht im Netz.
- **Neu installieren mit „Dateien behalten“ (0.44).** Der Installer fragt das vorhandene Kennwort ab und prüft
  es (`cryptsetup open --test-passphrase`) – er legt kein neues an. Alles, was scheitern kann (Kennwort,
  `@home`, der Ordner des Benutzers), wird geprüft, **bevor** etwas geändert wird; erst dann steht im Protokoll
  „Ab hier wird die Platte verändert.“ Vor dem Löschen der Systemteile ein schreibgeschützter Snapshot
  `@home-vor-neuinstallation-…`. Besitzer und Gruppe des Ordners werden übernommen (`useradd -M -u … -g …`),
  nichts wird rekursiv umgeschrieben.
- **… mit zweiter Platte (22.12.2026).** War im bisherigen MikOS eine zweite Platte eingerichtet, liest der Installer vor der
  ersten Änderung deren Zeile in `/etc/fstab` und `/etc/crypttab` und die Schlüsseldatei; sie liegt bis zum Eintragen in
  `/run` (600) und wird danach gelöscht. Auf der Platte selbst ändert er nichts außer dem Snapshot, wenn `/home` dort liegt.
  Ist sie dann nicht angeschlossen oder öffnet die Schlüsseldatei sie nicht, bricht er ab, bevor etwas geändert ist. Eine
  weitere Platte lässt sich in diesem Fall nicht zugleich löschen – so kann nicht versehentlich die mit `/home` gewählt werden.
- **Zweite Platte (0.44).** Als `/home` oder Datenplatte wird sie gelöscht, verschlüsselt mit demselben Kennwort
  und zusätzlich mit einer zufälligen Schlüsseldatei (`/etc/cryptsetup-keys.d/mikos-zweite.key`, 400, root) –
  so entsperrt sie beim Start ohne zweite Abfrage, aber nur, wenn die Systemplatte schon offen ist. „Einbinden“
  ändert nichts auf der Platte: nur eine Zeile in `/etc/fstab` mit `nofail` und Frist; NTFS mit `windows_names`,
  ohne fremde Rechte zu setzen. Die Datenplatte hängt mit `nofail`, damit ein fehlendes Kabel den Start nicht
  aufhält.
- **Windows im Bootmenü (0.44).** Andere EFI-Partitionen werden nur lesend eingehängt; eingetragen wird ein fester
  Pfad (`/EFI/Microsoft/Boot/bootmgfw.efi`) über die PARTUUID. Eine Windows-Partition wird nie verkleinert oder
  beschrieben; „neben Windows“ heißt: im freien Bereich.
- **Zusätzliche Programme (0.44).** Paketnamen und Flatpak-Kennungen werden gegen enge Muster geprüft; die Seite
  bietet nur die Empfehlungsliste von Software an. Flatpaks merkt sich der Installer in
  `/var/lib/mikos/flatpaks-erststart` (root), `mikos-apply` prüft jede Zeile noch einmal und installiert von Flathub.

## Rust-Bausteine und Bau

**Bausteine.** `cargo audit` (RustSec-Datenbank, 16.12.2026): 71 Bausteine, keine bekannte
Sicherheitslücke, keine Warnung (nicht mehr gepflegt, zurückgezogen). Dependabot meldet neue Lücken
und schlägt Aktualisierungen vor ([DEPENDABOT.md](DEPENDABOT.md)); beim Paketbau sind die Fassungen
durch `Cargo.lock` festgelegt (`--locked`), und eine neue Lizenz bricht den Bau ab.

**Bau und Veröffentlichung** (Repo `mikos-repo`, seit 16.12.2026):

- **Gebaut wird ohne Zugangsdaten.** Der Job, der fremden Quelltext übersetzt, hat nur Leserechte
  und kein Token. Sein Ergebnis geht als Artefakt an einen zweiten Job, der nichts baut: Er prüft
  Namen und Prüfsummen jeder Datei gegen die Paketdatenbank und lädt erst dann in die Vorstufe.
- **Fester Quellstand.** Jeder Bau hält die Commits vorher fest und baut genau sie; `state.txt`
  nennt sie. Das gilt auch für den Vela-Fork und das ISO.
- **Erst Vorstufe, dann Paketquelle.** Übernommen wird nach bestandener Prüfung der Vorstufe
  (Installation aller Pakete, Selbsttests; bei Boot-Paketen zusätzlich Installation und Start in
  QEMU, auch aus einem Snapshot und mit verschlüsselter Platte). Eine veröffentlichte Datei
  gleichen Namens mit anderem Inhalt wird nicht stillschweigend ersetzt.
- **Ein ISO wird nur geprüft veröffentlicht:** Inhalt, Start mit UEFI, Live-System, Installation
  und erster Start müssen bestanden sein (`scripts/iso-probe.sh`); eine Ausnahme muss beim Start
  des Laufs verlangt werden und steht dann in der Beschreibung des Release.

## Bewusst offen

- **Pakete sind nicht signiert** (`SigLevel = Optional TrustAll` für die MikOS-Quelle, Übertragung
  über HTTPS von GitHub). Wer die Releases von `mikos-repo` verändern kann, kann Pakete
  austauschen. Steht als „Später: Pakete signieren“ in [STAND.md](STAND.md).
- **`auth_admin_keep`** beim Anmeldebildschirm: Nach einer Anmeldung als Verwalter darf
  dasselbe Programm das Werkzeug einige Minuten lang ohne erneute Abfrage aufrufen. Das Werkzeug
  kann nur ein Bild setzen oder zurücksetzen.
- **Programme, die Theme-Dateien lesen** (Qt für SVG, GTK für CSS), können selbst Fehler haben.
  Theme-Archive deshalb nur aus Quellen einspielen, denen man traut – wie bei jedem Theme aus dem
  Netz. Themes aus dem KDE-Store lädt die App bewusst nicht (sie können Code mitbringen).
- **`LAYOUT_COMMAND` und `APPLY_COMMAND`** aus den Vorgaben werden ausgeführt. Die Vorgaben-Datei
  gehört root (`/usr/share/mikos/defaults.conf`); eine andere über `MIKOS_COCKPIT_DEFAULTS`
  betrifft nur den, der sie setzt.
- **`pacman` in einer Sitzung aus einem Snapshot.** MikOS Cockpit ändert dann nichts; wer in der Konsole
  `sudo pacman -Syu` aufruft, wird nicht gehindert. Die Pakete lägen nur im Arbeitsspeicher, ein neuer
  Kernel aber wirklich auf der EFI-Partition. Ob die Werkzeuge von Limine das selbst abfangen, ist nicht
  geprüft. Ein Riegel für pacman (Hook) wäre möglich – er ist zurückgestellt (Entscheidung vom 17.12.2026).

## Verlauf

Die Abschnitte oben beschreiben den jetzigen Stand. Was sich bei den Durchsichten geändert hat:

**22.12.2026 (0.46.0) – Suche, Fundstücke, Installer.** Die Suche (Strg+K) arbeitet nur im Speicher. Neu im Netz: eine
Datei je Tag für die Fundstücke. Der Installer bindet beim Behalten die zweite Platte wieder ein. Auf GitHub baut ein Zweig
das Paket jetzt schon vor `main` – ohne Schreibrecht und ohne fremde Geheimnisse.

**21.12.2026 (0.45.0) – Fundstücke.** Neue Seite mit fremden Projekten zum Ausprobieren; sie installiert nichts
selbst, sondern übergibt an die AppImage-Seite (Einzelheiten unter [Fundstücke](#fundstücke-seit-0450)). Neu auf
GitHub: der lesende Ablauf „Fundstücke prüfen“.

**20.12.2026 (0.44.0) – Installer erweitert.** Neu im Installer: Vorab-Prüfung (`--vorab`, liest nur),
freier Bereich, Neuinstallation mit `/home`, Wiederherstellungsschlüssel, Tastatur und Zeitzone (nur aus festen
Listen bzw. vorhandenen Dateien unter `/usr/share/zoneinfo`), zweite Platte, Programme, Aussehen; Einzelheiten
oben unter [Installer](#installer-verschlüsselte-platte). Neu in MikOS Cockpit (nur im Live-System von Belang):
`--platten` wird zuerst mit `sudo -n` gelesen (sonst fehlt SMART), bei Ablehnung ohne; „Protokoll speichern“
kopiert `/var/log/mikos-installieren.log` an einen Ort, den der Benutzer im Dialog wählt; die Tastaturwahl
schaltet im Live-System auch die Belegung der Sitzung um (`kxkbrc` des Benutzers, Signal an KDE – keine
Verwalterrechte). `--wallpaper NAME` nimmt nur Ordner `MikOS*` unter `/usr/share/wallpapers`; `mikos-look`
liest beim ersten Anmelden die Wahl aus `~/.config/mikos/erste-wahl` (Werte nur aus Buchstaben, Ziffern, `-`)
und löscht die Datei. Das Werkzeug `system-aendern` ist unverändert.

**19.12.2026 (0.43.0) – Icon-Themes.** Neu: die Zeile „Icons“ auf Aussehen › Theme und `--darstellung icons=KENNUNG`.
Gewählt wird nur aus einer festen Liste im Programm (`appearance::ICON_STYLES`, unbekannte Kennungen werden
abgelehnt); gesetzt wird wie bisher über `plasma-changeicons` bzw. `kdeglobals` und `gsettings`, ohne
Verwalterrechte und erst, wenn das Theme installiert ist. Der Stand davor wird festgehalten. Die Vorschau
lädt ein SVG aus dem installierten Theme unter `/usr/share/icons` (nur lesend).

**19.12.2026 (0.42.0) – Durchsicht von Code und Gestaltung.** Neu: nur ein Fenster (Socket, siehe „Ein Fenster,
Fristen“), Fristen für lesende Abfragen, der Update-Hinweis liest einmal am Tag den Zustand, der Installer plant den
Prüflauf von Btrfs monatlich ein. Kein neuer Befehl im Werkzeug; das Werkzeug selbst ist unverändert. Siehe
[APP-PRUEFUNG-2026-12-19.md](berichte/APP-PRUEFUNG-2026-12-19.md).

**19.12.2026 (0.41.0) – Zustand, Ruhezustand, Start-Einstellungen.** Die Seite Zustand liest nur (UDisks, sysfs,
df, systemctl, journalctl, kuprc). Fünf neue Befehle des Werkzeugs: `pruefung-starten`, `pruefung-timer`,
`ruhezustand`, `bootmenue-wartezeit`, `bootmenue-snapshots` – alle mit festen Wertebereichen. Der Ruhezustand ändert
nichts am Start (UEFI-Variable von systemd statt Kernel-Parametern) und ist in der Probe „Installation prüfen“ echt
durchlaufen (verschlüsselt und unverschlüsselt): einrichten, einschlafen, in derselben Sitzung aufwachen, entfernen –
in QEMU, mit abgeklemmtem Wachhund der virtuellen Hauptplatine; auf einem echten Rechner noch nicht. Siehe den Abschnitt „Zustand,
Ruhezustand, Start-Einstellungen“.

**18.12.2026 (0.40.0) – Update-Ampel und Nacharbeiten.** Ein neuer Abruf aus dem Netz (der Stand der Update-Ampel,
nur Text, nur bei der Update-Suche) und drei neue Befehle des Werkzeugs: `vorlage-verwerfen`,
`vorlage-uebernehmen`, `dienste-neustarten`. Alle drei nehmen nur eng geprüfte Angaben an und sind in der Prüfung
der Paketquelle echt ausgeführt (auch mit Pfaden über symbolische Verweise, mit geschützten Dateien und fremden
Diensten). Siehe die Abschnitte „Update-Ampel“ und „Nacharbeiten nach dem Update“.

**18.12.2026 (0.39.0) – Anmeldebildschirm: Plasma Login Manager statt SDDM.** Anlass: Arch brachte am 17.12.
`xorg-server 26.1.0-1` ohne passenden Eingabetreiber; der Anmeldebildschirm (SDDM unter X11) nahm weder Maus noch
Tastatur an. Der Plasma Login Manager läuft unter Wayland; SDDM und der X-Server sind nicht mehr im System. Für die
Sicherheit heißt das: Das eigene Anmelde-Theme (rund 800 Zeilen QML, die als Benutzer `sddm` liefen) entfällt – die
Oberfläche der Anmeldung kommt jetzt von KDE und wird mit Plasma gepflegt. Das Werkzeug mit Verwalterrechten bleibt
eines, mit denselben Prüfungen (Lesen mit den Rechten des Aufrufers, Prüfen der Kopie, feste Orte), heißt
`anmeldung-hintergrund`, gehört zu `mikos-settings` und kann weniger: Die Größe stellt es nicht mehr ein. Neu ist,
dass es eine Einstellungsdatei unter `/etc` ändert, die auch anderes enthält (automatische Anmeldung) – deshalb
schreibt es mit `kwriteconfig6` genau einen Schlüssel und lässt den Rest stehen; der Paketbau und die Prüfung der
Paketquelle spielen das mit dem echten Programm durch. Die Oberfläche öffnet für alles Weitere das Modul
„Anmeldebildschirm“ der Systemeinstellungen (`kcmshell6 kcm_plasmalogin`, als Benutzer; dessen eigener Helfer
fragt selbst nach dem Passwort). Bericht: [ANMELDUNG-2026-12-18.md](berichte/ANMELDUNG-2026-12-18.md).

**17.12.2026 (0.38.0) – Seite „Installieren“.** Nur im Live-System des ISO (`/run/archiso` vorhanden, der Installer
liegt unter `/usr/local/bin/mikos-installieren`, gehört root und ist nur für seinen Besitzer schreibbar); auf einem
installierten Rechner gibt es weder Reiter noch Aufruf. Gestartet wird ein fester Befehl: `sudo -n systemd-inhibit
--what=idle:sleep:handle-lid-switch … /usr/local/bin/mikos-installieren --antworten DATEI` – im Live-System darf der
Benutzer `liveuser` das ohne Passwort (dort gibt es nichts zu schützen). Von außen kommen nur die Angaben des
Formulars; sie werden vor dem Start geprüft (Platte aus der Liste des Installers, Namen nach festen Mustern, keine
Steuerzeichen) und vom Installer selbst noch einmal. Die Antworten enthalten Passwörter: Datei in
`$XDG_RUNTIME_DIR` (Arbeitsspeicher, Ordner 0700), neu angelegt mit 0600, gelöscht, sobald der Installer beim Schritt
„Partitionen und Dateisysteme“ ist (er hat sie dann gelesen), und in jedem Fall am Ende. In der Ausgabe und im
Protokoll stehen keine Passwörter. Mit `MIKOS_COCKPIT_INSTALLER_ANSICHT=1` lässt sich die Seite auf einem
installierten Rechner ansehen; starten lässt sich dort nichts.

**17.12.2026 (0.37.0) – Farbton.** Kein neuer Eingriff ins System: Der Farbton stellt ein Farbschema des Benutzers
ein (`plasma-apply-colorscheme`, ohne Verwalterrechte). Angenommen wird nur eine Kennung, die die Vorgaben unter
`COLOR_SCHEME` oder `DARK_COLOR_SCHEMES` nennen (nur Buchstaben und Ziffern) und deren Datei installiert ist.

**17.12.2026 (0.36.0) – „Was ist neu“.** Zwei neue Abrufe aus dem Netz, beide nur bei „Nach Updates suchen“ und nur,
wenn Pakete anstehen: `https://archlinux.org/feeds/news/` (Meldungen von Arch Linux) und – wenn ein Paket von MikOS
ansteht – `neuigkeiten.json` aus dem Repo von MikOS (raw.githubusercontent.com). Abgerufen mit `curl`, nur https
(auch bei Weiterleitungen), höchstens drei Weiterleitungen, 15 Sekunden, begrenzte Größe (1 MiB bzw. 256 KiB).
Übertragen wird nichts über den Rechner außer der Anfrage selbst. Was zurückkommt, ist Text zum Anzeigen: reiner
Text (`Text.PlainText`), Steuerzeichen entfernt, Länge und Zahl begrenzt (`news.rs`: `parse`, `parse_feed`). Ein
Verweis wird nur angenommen, wenn er mit `https://archlinux.org/news/` beginnt und danach nur Buchstaben, Ziffern,
`-`, `_`, `/` und `.` enthält; nur solche Verweise öffnet der Knopf „Lesen“ im Browser. Ausgeführt wird von alledem
nichts, und kein Eingriff hängt davon ab. Der Verlauf liest `/var/log/pacman.log` (für alle lesbar), höchstens die
letzten 8 MiB. Fällt ein Abruf aus, steht ein Satz auf der Seite; die Update-Suche selbst ist davon unberührt.

**17.12.2026 (0.35.6).** `system-aendern aktualisieren` wiederholt `pacman -Syu` genau einmal, wenn der Lauf
scheitert und eine Paketquelle mit „404“ geantwortet hat (sie wird dann meist gerade aktualisiert). Kein neuer
Befehl, keine neue Angabe von außen; der zweite Lauf ist derselbe feste Aufruf. Geprüft im Paketbau.

**17.12.2026 (0.35.5).** Neu: `mikos-cockpit --darstellung hell|dunkel`. Derselbe Schalter wie auf der Seite
Aussehen › Theme, dieselbe Funktion des Kerns; läuft als Benutzer, ohne Werkzeug mit Verwalterrechten. Der
einzige Wert von außen ist eines der beiden Wörter – alles andere wird abgelehnt.

**17.12.2026 (0.35.4).** Durchsicht des ganzen Projekts ([REVIEW-2026-12-17.md](berichte/REVIEW-2026-12-17.md)):
Der Kern verbietet `unsafe` jetzt im Quelltext (`#![forbid(unsafe_code)]` in `core/src/lib.rs`) – vorher
stand es nur hier. `cargo audit` ohne Befund (71 Rust-Bausteine).

**17.12.2026 (0.35.3).** Die Seite System › Updates listet auch Flatpak-Updates und bietet das Aktualisieren
an, sobald irgendetwas ansteht; der pacman-Hook für Sitzungen aus einem Snapshot ist zurückgestellt.
Einzelheiten: [FINDINGS-2026-12-17.md](berichte/FINDINGS-2026-12-17.md), Nachtrag.

**17.12.2026 (0.35.2).** Acht ergänzende Findings und FIRMWARE-001 geprüft und, soweit sie bestanden, behoben;
gezielte Durchsicht von `system-aendern`, Installer, Theme-Import und `sddm-hintergrund`. Einzelheiten:
[FINDINGS-2026-12-17.md](berichte/FINDINGS-2026-12-17.md).

**16.12.2026 (0.33 bis 0.35.1).** Kvantum entfernt (ein Bestandteil weniger in Archiven); Firmware,
Firewall-Anzeige und geänderte Vorgaben beschrieben; AppImages robuster (Grenzen beim Auspacken,
zurücknehmbares Ersetzen); Bau ohne Zugangsdaten, fester Quellstand, verbindliche ISO-Prüfung;
diese Datei nach Themen neu geordnet.

**Vor 0.12 (erste Durchsicht).**

- `sddm-hintergrund`: liest mit den Rechten des Aufrufers; prüft die Kopie statt der Quelle;
  braucht `file` nicht mehr. Aufräumen beim Entfernen des Pakets.
- Login: Werkzeug nur, wenn absolut und nur für seinen Besitzer schreibbar.
- Theme-Archive: Größengrenze, Zeitgrenze für `tar`, Rechte vereinheitlicht; Export folgt keinen
  Verknüpfungen aus dem Ordner des Bestandteils hinaus.
- Die Suche nach fehlenden Paketen (`pacman -F`) läuft im Hintergrund – vorher stand das Fenster
  einige Sekunden still.
- Dateien werden atomar geschrieben (vorläufiger Name, dann umbenennen) – vorher direkt.
- Skript für Wallpaper je Bildschirm und Diashow: Die Platzhalter wurden nacheinander ersetzt,
  der Pfad des Bildes vor dem Platzhalter `LAGE`. Stand „LAGE“ in einem Pfad (etwa ein Ordner
  „LAGEPLAN“), wurde mitten in die Zeichenkette ein Stück Code eingesetzt und das Skript
  zerbrach. Ausführen ließ sich so nichts Fremdes (eingesetzt wurden nur Zahlen), aber das
  Setzen schlug fehl. Jetzt kommen die Pfade als Letztes; ein Test prüft es.
