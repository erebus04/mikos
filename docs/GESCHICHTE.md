# Geschichte des Projekts (bis 15.12.2026)

Das frühere `STAND.md`, unverändert aufgehoben: wie MikOS von CachyOS auf Arch kam, welche
Fassungen von MikOS Cockpit (früher Desktop Studio) was brachten, was wann geprüft wurde und
warum Entscheidungen so fielen. **Vieles hier ist überholt** (CachyOS, Calamares, alte Zweige,
alte Namen) – der gültige Stand steht in [STAND.md](STAND.md). Hier nachschlagen, wenn die Frage
„warum ist das so?“ lautet.

---

## Stand des Projekts (alte Fassung)

Kurzfassung für alle, die hier weiterarbeiten – Mensch oder KI. Diese Datei wird bei jeder
größeren Änderung nachgeführt. Einzelheiten stehen in den verlinkten Dokumenten.

Zuletzt nachgeführt: 12.12.2026 (Zweig `arch`)

## Was MikOS ist

Eigene Distribution von Mike auf Basis von CachyOS: nur KDE Plasma, Limine als Bootmanager,
Btrfs mit Snapper, die letzten 5 Snapshots im Bootmenü, eigenes Design (Colloid-Nord mit
Eisblau `#6CB4EE`, Fensterdekoration Plastik, Gipfel-Logo), SDDM mit SilentSDDM.
Vorinstalliert: OnlyOffice, Helium, FreeCAD, Flatpak, Orca Slicer; seit 11.12. auch das Drucken
(CUPS, ipp-usb, Druckereinstellungen von KDE – ohne Treiberpakete).

## Umstellung auf reines Arch Linux (Zweig `arch`, seit 12.12.2026)

Mike hat am 12.12. entschieden: MikOS kommt auf reines Arch Linux statt CachyOS. Gearbeitet wird
in den Zweigen `arch` von `mikos` und `mikos-repo`, bis alles sauber läuft; `main` bleibt bis dahin
die CachyOS-Fassung (Mikes Notebook).

- **Warum:** Die Markenrichtlinie von CachyOS verlangt von Ableitungen, Name und Logo zu
  entfernen; die Richtlinie für ihre Paketquellen erlaubt die Weitergabe ihrer Pakete in einem
  verteilten System-Abbild (ISO) nur dem CachyOS-Team. Ein öffentliches MikOS-ISO auf
  CachyOS-Basis verträgt sich damit nicht. Arch erlaubt „based on Arch Linux“; zur Weitergabe der
  Arch-Pakete sagt seine Markenrichtlinie nichts. Geprüft im Wiki-Repo von CachyOS
  (`src/content/docs/policy/`) und auf terms.archlinux.org.
- **Kernel:** `linux` (Standard), `linux-lts` (Reserve), Liquorix zum Installieren (Mike, 12.12.).
  Es entfallen BORE und die CachyOS-Kernel, chwd, die Optimierung auf x86-64-v3 (außer Vela, das
  sie selbst verlangt) und die CachyOS-Werkzeuge.
- **Paketquelle:** Release `x86_64-arch` in `mikos-repo` (gebaut gegen `core`/`extra`; Ablauf
  „Pakete bauen“ von Hand mit Zweig `arch`, Zeitpläne laufen nur im Hauptzweig). `defaults.conf`
  und `mikos-update` zeigen im Zweig `arch` dorthin; `mikos-update` lehnt Systeme mit
  CachyOS-Paketquellen ab.
- **AUR:** Was MikOS braucht und Arch nicht hat (`limine-mkinitcpio-hook`, `limine-snapper-sync`,
  `onlyoffice-bin`, `helium-browser-bin`), baut `mikos-repo` aus geprüften, festgehaltenen
  Kopien der AUR-Bauanleitungen (`mikos-repo/aur/`, Herkunft und Durchsicht in `aur/README.md`).
  **Nicht Chaotic-AUR:** Dessen Betreiber hat die Nutzung durch eine Distribution 2021 als seine
  ausdrückliche Erlaubnis für Garuda beschrieben; eine Regel für andere Distributionen nennt die
  Seite nicht. Dazu kamen 2026 mehrere Angriffswellen auf das AUR. Für eigene Extras der Nutzer
  bleibt Chaotic-AUR möglich.
- **Systemkennung:** `ID_LIKE=arch`; der Hook hört auf `filesystem` und `lsb-release`; der
  frühere Name des Bootmenü-Eintrags kann „Arch Linux“ oder „CachyOS“ sein; `branding undo`
  stellt die Kennung von Arch wieder her.
- **zram:** kam bei CachyOS aus `cachyos-settings`; jetzt `mikos-settings`
  (`/usr/lib/systemd/zram-generator.conf`, halber Arbeitsspeicher, zstd; sysctl nach dem Arch-Wiki).
- **Desktop Studio 0.18:** Kernel und NVIDIA-Module von Arch (`nvidia-open`, `nvidia-open-lts`;
  Liquorix mit NVIDIA nur über DKMS), Treiber ohne chwd.
- **Hardware-Regeln statt chwd** (Mike, 12.12.: „das machen wir so“): Die Treiber für WLAN,
  Bluetooth, Grafik, Ton usw. stecken im Kernel; chwd hat vor allem Grafikpakete und ein paar
  Sonderfälle eingerichtet. Jetzt: feste Regeln in `apps/desktop-studio/helper/hardware-regeln`
  (→ `/usr/lib/desktop-studio/hardware-regeln`), gelesen von Desktop Studio (Karte „Hardware und
  Treiber“, Knopf „Einrichten“) und vom Werkzeug (`system-aendern hardware-einrichten`);
  `mikos-apply` richtet bei der Installation ein, was fehlt (`desktop-studio --hardware-fehlt`).
  Entscheidungen: NVIDIA ab Turing über `nvidia-open-dkms` (so geht auch Liquorix), ältere Karten
  mit nouveau; keine 32-Bit-Pakete (multilib bleibt aus; Steam bei Bedarf als Flatpak);
  Fingerabdruck: fprintd, und sudo nimmt ihn an (pam_fprintd in /etc/pam.d/sudo wie bei chwd;
  Mike, 12.12.).
- **Mikes Notebook** (HP, Subsystem 8720; `lspci -k` vom 12.12.): Intel Tiger Lake mit Iris Xe
  (i915), Wi-Fi 6 AX201 (iwlwifi, Bluetooth am USB), Audio mit Sound Open Firmware
  (sof-audio-pci-intel-tgl → `sof-firmware`), LTE-Modem Intel XMM7360 (iosm), Sensor-Hub
  (intel_ish_ipc), Thunderbolt 4, NVMe hinter Intel VMD (RAID-Modus, Modul vmd), Fingerabdruck-Leser
  (chwd-Profil fprint). Bei der Neuinstallation prüfen: dass der Installer die NVMe hinter VMD
  sieht, und ob das XMM7360 mit ModemManager Verbindungen aufbaut.
- **Geprüft (12.12., Paketbau und Probe der Paketquelle in reinen Arch-Containern):** alle
  MikOS-Pakete und die vier AUR-Pakete bauen und installieren sich; Desktop Studio 0.18 besteht
  Tests und Selbsttest; Vela installiert sich (Qt 6.12.1, ohne AVX-512); die Systemkennung
  heißt nach einem Update von `filesystem` weiter MikOS (`ID_LIKE=arch`).
- **Gefunden:** Auf Arch bringen die Limine-Werkzeuge nur `/etc/limine-entry-tool.conf` mit
  (`BOOT_ORDER="*, *fallback, Snapshots"`). `/etc/default/limine` (ESP_PATH, Kernel-Zeile,
  BOOT_ORDER, TARGET_OS_NAME) hatte bei CachyOS der Installer angelegt – das muss jetzt der
  MikOS-Installer tun, sonst kann Desktop Studio keinen Standard-Kernel festlegen.
- **ISO und Installer (12.12., auf Mikes Wunsch gebaut):** Profil `releng` von archiso mit
  geprüften Änderungen (`iso/lib/prepare-profile.sh`: Name, Bootmenü „MikOS“ statt „Arch Linux“,
  Startbild, deutsche Tastatur, Begrüßung); Release `iso-arch`. Statt archinstall ein eigener
  Installer `mikos-installieren` (Konsole): archinstall richtet Limine selbst ein (eigener Ordner
  `EFI/arch-limine`, eigene Einträge „Arch Linux …“) und passt nicht zu den Limine-Werkzeugen, die
  MikOS nutzt (`$ESP_PATH/limine.conf`, Einträge je Kernel, Snapshots). Der Installer macht es wie
  CachyOS: EFI 2 GiB unter /boot, Btrfs-Subvolumes, `/etc/default/limine` vor dem ersten Kernel,
  `limine-install --fallback`, Kernel-Hooks; danach `installer-setup`. Geprüft wird er auf GitHub
  (*Installation prüfen*): Installation auf ein Platten-Abbild, Start in QEMU mit UEFI, Anmeldung,
  SDDM, Journal. Test in VMware: Firmware-Typ UEFI. Checkliste: Issue-Vorlage „ISO-Test (Arch)“
  (liegt auch im Hauptzweig, weil GitHub Vorlagen nur dort liest).
  Ergebnis 12.12. (*Installation prüfen*, KVM): Installation in 4 Minuten, Limine mit
  Gipfel-Hintergrund, Anmeldung nach 15 Sekunden, SilentSDDM auf Deutsch, Eintrag „MikOS“ mit
  linux und linux-lts, ein Snapshot im Bootmenü, `ID_LIKE=arch`, im Journal nur zwei harmlose
  Meldungen. Unterwegs behoben: fstab ohne udev mit Gerätenamen, Plymouth fehlte in den HOOKS,
  /mnt ließ sich wegen gpg-agent nicht aushängen. Hinweis aus dem Container: limine-install meldet
  dort „Limine EFI install failed“ (kein UEFI-Eintrag möglich); auf echter Hardware legt es den
  Eintrag „Limine“ an, dazu immer den Standardpfad EFI/BOOT/BOOTX64.EFI.
- **Live-System mit Oberfläche (12.12., Mikes Wunsch):** Das ISO startet über SDDM ohne Anmeldung
  in Plasma (Benutzer `liveuser`, kein Passwort, sudo ohne Passwort), deutsch, NetworkManager statt
  systemd-networkd/iwd (WLAN über das Symbol in der Leiste), MikOS-Hintergrundbild. Ein Fenster
  (`mikos-live-willkommen`, Autostart und Symbol „MikOS installieren“) prüft das Netz, fragt und
  startet denselben Installer über sudo. Zusätzliche Pakete: `iso/live-pakete.txt` (bewusst
  schlank, ISO 1,8 GB – Grenze bei GitHub 2 GiB je Datei). Schlichtes Plasma, nicht das
  MikOS-Design. Energieverwaltung des Live-Benutzers ohne Abdunkeln/Bereitschaft, dazu
  `systemd-inhibit` während der Installation (sonst wäre ein Notebook im Akkubetrieb mittendrin
  eingeschlafen). Der ISO-Bau probt jetzt die ganze Kette in QEMU über die Tastatur
  (`scripts/build-iso.sh` in mikos-repo): Live-System, Installation auf eine leere NVMe-Platte
  mit UEFI-Eintrag, Neustart von der Platte. Ergebnis 12.12.: Installation 9 Minuten, Neustart
  über den UEFI-Eintrag (`EFI/limine/limine_x64.efi`), SilentSDDM erscheint.
- **Notebook-Test 12.12.:** Installation vom ISO lief; alle neun Hardware-Regeln eingerichtet.
  Desktop Studio fror auf der Seite System ein: Endlosschleife beim Anordnen – ein Flow meldet
  als Wunschbreite, was er gerade belegt, die Karte (Kirigami.AbstractCard) übernahm das, das
  Raster gab ihr die Breite (738 ↔ 488 Pixel, Layout-Protokoll in Issue 1 von mikos-repo). Seit
  0.18.2 feste Wunschbreite der Karten und `Layout.preferredWidth: 0` an jedem Flow. Lehre: Der
  Selbsttest mit Beispieldaten zeigte es nicht (drei statt fünf Paket-Felder); Notebook-Daten:
  `testdata/system-notebook.sh`. Fehlersuche: `DESKTOP_STUDIO_DEBUG=1`, `hilfe/layout.sh`.
  Seit 0.18.1 wartet die App auf das Ende eines Befehls, nicht auf das Ende seiner Leitung.
  Offen daraus: „Bootmenü: linux, linux-lts, linux“ (Snapshot-Eintrag mitgezählt?),
  `wireless-regdb` in die Hardware-Regeln (Meldung „Firmware fehlt: regulatory.db“), Abstürze
  (Rückgabe 139) am Ende mancher Selbsttest-Läufe bei Skalierung über 1.
- **Zusätzliche Paketquellen (13.12., Mikes Wunsch, Desktop Studio 0.19):** Karte „Paketquellen“
  auf der Seite System: zeigt die Abschnitte aus pacman.conf und bietet feste zusätzliche Quellen
  an – als erste Chaotic-AUR (als Vorgabe weiterhin verworfen, jetzt auf Wunsch einzubinden).
  `system-aendern quelle-einbinden|quelle-entfernen chaotic-aur`: Snapshot, Primärschlüssel nach
  festem Fingerabdruck, chaotic-keyring und chaotic-mirrorlist (Signatur verlangt), Abschnitt
  zwischen Markierungen am Ende von pacman.conf (Arch und MikOS behalten Vorrang); Austragen nur,
  wenn hier eingetragen. Weitere Quellen: Eintrag in `SOURCES` (core/src/system.rs) und ein
  Funktionspaar im Werkzeug. Der Paketquellen-Test bindet Chaotic-AUR wirklich ein und trägt es
  wieder aus.
- **fish mit fastfetch (13.12.):** `system/fish/mikos.fish` → `/usr/share/fish/vendor_conf.d/`
  (mikos-settings): Begrüßung ist fastfetch mit dem MikOS-Logo, wie zuvor unter CachyOS;
  abschaltbar über `set -U fish_greeting ""`. fish und fastfetch hängen an mikos-desktop.
  Die Kürzel von CachyOS (ls über eza usw.) sind nicht übernommen.
- **Shelly als Softwareverwaltung (13.12., Mikes Wunsch):** `shelly-bin` und
  `shelly-flatpak-backend-bin` (GPL-3.0-only, Seafoam Labs; bei CachyOS seit April 2026 Standard)
  als geprüfte AUR-Kopie in mikos-repo/aur, Abhängigkeit von mikos-desktop – kommt also bei jeder
  Installation mit. Der Benachrichtigungsdienst von Shelly ist nicht von uns eingeschaltet.
- **Discover wird nicht mehr installiert (13.12., Mikes Wunsch – für Arch nicht zu gebrauchen):**
  mikos-desktop nennt die Plasma-Pakete jetzt einzeln statt über `plasma-meta` (nur das verlangt
  Discover); der Installer fordert `plasma-meta` nicht mehr an. Auf bestehenden Rechnern entfernt
  `mikos-apply` (Schritt „Softwareverwaltung“) `plasma-meta` und `discover`, wenn nichts anderes
  sie braucht. Kommt in Plasma ein Paket neu zu plasma-meta, muss es hier von Hand nachgetragen
  werden. Paketquellen-Test und ISO-Probe melden Discover als unerwünscht.
  **Das ISO vom 13.12. (sha256 c550ea…) installiert Discover noch** – sein Installer ist der alte.
  Neues ISO erst auf Mikes Wort.
- **Durchsicht des Codes (13.12., Desktop Studio 0.19.4):** Befunde, Behobenes und offene
  Vorschläge in `docs/archiv/DESKTOP-STUDIO-PRUEFUNG.md`. Wichtigster Fund: Absturz beim Beenden
  (Abbau-Reihenfolge in `main`). Designvorschläge für die App: Design-Artefakt
  „Desktop Studio – Designvorschläge“ (Mike wählt).
- **Bestandsprüfung (13.12.):** Die ISO-Probe prüft nach der Installation die Platte: Pakete,
  Dateien, Dienste, Benutzer – samt Shelly, fish/fastfetch, Paketquellen, neuen Hardware-Regeln
  (`scripts/build-iso.sh`, „Bestand der Installation“). Neue Regel `notebook-energie`
  (power-profiles-daemon; fehlte auf Notebooks, plasma-meta bringt es nicht mit).
  Nicht aufgenommen, als Vorschläge an Mike: Firewall (CachyOS hatte ufw), fwupd, 7zip für Ark,
  multilib als weitere Paketquelle in Desktop Studio.
- **Desktop Studio 0.20.0 und Grundausstattung (13.12., Mikes Wort „so umsetzen“):** Seiten bleiben
  beim Wechsel bestehen; teure Seiten lesen höchstens alle 30 s neu ein; multilib als Paketquelle;
  `pam_fprintd.so timeout=10`; mikos-desktop bringt `ufw`, `fwupd`, `7zip`. `mikos-apply`: Schritte
  „Fingerabdruck für sudo: Zeitgrenze“ und „Firewall (ufw)“ – die Firewall wird einmal eingeschaltet
  (Merker `/var/lib/mikos/firewall-eingerichtet`), danach nicht mehr angefasst; KDE Connect bekommt
  seine Ports nur, wenn es installiert ist. Wer per SSH auf den Rechner will: `sudo ufw allow ssh`.
- **Design der App (13.12.):** Mike wählt die Mischung aus A und B – Zentrale (Startseite mit Zustand,
  „Mein Desktop“, Einrichten) mit Reitern oben statt Seitenleiste, Listen statt Karten auf den
  Systemseiten. Entwurf D auf der Design-Fläche.
- **Entwurf D umgesetzt, Stufe 1 (13.12., Desktop Studio 0.21.0):** `Main.qml` hat Reiter statt
  Seitenleiste (`mainTabs`, `subTabs`, `show(main, sub)`); neue `StartPage.qml` (Zustand in vier
  Kacheln, Mein Desktop, Einrichten) liest aus der Systemseite, die es von Programmstart an gibt
  (`root.sys`). Die Systemseite zeigt je Unterreiter einen Bereich (`part`). Die alte Übersicht ist
  „Aussehen › Mein Desktop“. Selbsttest: 10 Seiten, Bild `0-kopf` statt `0-seitenleiste`, die
  Nummern der Bilder sind um eins verschoben (System jetzt 7).
  **Offen (Stufe 2):** Inhalte der Systembereiche als Zeilen statt als Karte wie im Entwurf;
  Titelzeile der Seiten unter den Reitern verschlanken. Erst nach Mikes Test am Notebook.
- **Reiter „Software“ (13.12., Desktop Studio 0.22.0; Mike: „Shelly gefällt mir noch nicht“, Entwurf E
  freigegeben, beide Stufen, mit Flathub):** `core/src/software.rs` liest die App-Daten (AppStream)
  von Arch (`archlinux-appstream-data`, Symbole als JPEG XL → `kimageformats` + `libjxl`) und von
  Flathub (`/var/lib/flatpak/appstream/flathub/…`), führt dieselbe App aus beiden Quellen zusammen
  und sucht nach Name, Paket und Aufgabe (`core/data/software-stichworte.txt`). Empfehlungen in
  `core/data/software-empfohlen.txt` (MikOS-Pakete ohne App-Daten stehen dort mit Name und
  Beschreibung). Chaotic-AUR- und MikOS-Pakete ohne App-Daten findet die Suche nur über den
  Paketnamen. Oberfläche: `SoftwarePage.qml` (Entdecken, Installiert, App-Seite, Warteschlange).
  Werkzeug: `software-installieren`, `software-entfernen` (nur `paket:`/`flatpak:`, Namen geprüft,
  Systemteile geschützt). `desktop-studio --software [SUCHE]` für Tests. Kein AUR, kein GitHub.
  Vorbilder: CachyOS Package Installer 2.0, ArchEasy (MIT; nur Ideen: eine Suche über alle Quellen,
  Warteschlange, Suche nach Aufgabe). **Shelly bleibt installiert**, bis Mike den Reiter getestet
  hat; dann aus mikos-desktop nehmen. Technisch: flate2 mit zlib des Systems und `crc32fast =1.4.2`,
  weil der Paketbau keine AVX-512-Befehle im Programm zulässt.
  Offen: Flatpaks nur systemweit; Aktualisierungen bleiben unter System; keine Größenangaben.
- **Entwurf F umgesetzt, Schritte 1 und 2 (13.12., Desktop Studio 0.23.0; Design-Review auf Mikes
  Wunsch „moderner“):** eine schlanke Kopfzeile (Reiter, Zustand, Aktualisierungen), darunter die
  Zeile zur Seite (Unterreiter links, Aktionen der Seite und Warteschlange rechts);
  `pageStack.globalToolBar.style: None` – die Seiten haben keine Titelzeile mehr, ihre `actions`
  zeigt `Main.qml`. Inhalt mittig mit Höchstbreite (`root.sideMargin`; Seiten mit `ownMargins`
  setzen die Ränder selbst). Eigene Bausteine `Card.qml` und `PillButton.qml` statt
  `Kirigami.AbstractCard` und `QQC2.Button` – in allen Seiten ersetzt. Software: Tabelle mit
  sortierbaren Spalten (`sortBy`, `sorted`), Kategorien als Leiste, Warteschlange als Knopf in der
  Kopfzeile (`reviewQueue()`), ohne Auswahl weiter die Empfehlungen (Mikes Wahl „wie bisher“).
  Schritt 3 (14.12., 0.23.1): Systembereiche mit Überschrift über der Karte und Listenzeilen
  (`Section`, `ItemRow`, `ItemBlock` in `SystemPage.qml`). Breite: keine feste Höchstbreite mehr –
  Mike am Ultrawide: „bleibt in der Mitte“ sah bei großem Fenster merkwürdig aus; der Rand ist
  jetzt 6 % der Fensterbreite (`sideMargin`), die Spalten der Software-Tabelle wachsen mit.
  **Neuer Name für die App:** Mike überlegt,
  bisherige Vorschläge (Basislager, Kompass, MikOS Zentrale, Leitstand, Gipfelbuch) passten nicht;
  erst sichtbarer Name, später Befehl/Paket/Ordner mit Umzug der gespeicherten Profile.
- **Die App heißt „MikOS Cockpit“ (14.12., Mikes Wahl; Desktop Studio 0.24.0):** Logo „Schalttafel“
  (Gipfel über drei Anzeigen, `apps/desktop-studio/data/mikos-cockpit.svg`, Symbolname
  `mikos-cockpit`). Stufe 1 ist umgesetzt: sichtbarer Name in Fenster, Kopfzeile, Startmenü
  (`.desktop`), Info-Seite und allen Texten der Oberfläche. **Unverändert** (Stufe 2, mit Umzug der
  gespeicherten Profile/Themes): Befehl `desktop-studio`, Paket `mikos-desktop-studio`, Ordner
  `/usr/lib/desktop-studio` und `~/.local/share/desktop-studio`, die Kennung
  `io.github.erebus04.desktopstudio`, die Texte der Befehlszeile und der Programmlogik (auch die
  Markierungen „von Desktop Studio eingetragen“ in pacman.conf – die dürfen sich nicht ändern, sonst
  erkennt das Werkzeug alte Einträge nicht). Achtung beim späteren Umbenennen: „Cockpit“ gibt es
  schon – die Web-Verwaltung von Red Hat, bei Arch als Paket `cockpit`. Unser Paket und Befehl
  müssen deshalb `mikos-cockpit` heißen, nie `cockpit`.
  Dazu 0.23.2: Die Startseite zeigt eingerichtete Drucker mit Haken und Namen (`lpstat -v`).
- **Umbenennung Stufe 2 (14.12., Fassung 0.25.0; Mike: „passt ja auch zu unseren anderen Befehlen“):**
  Befehl `mikos-cockpit` (`desktop-studio` bleibt als Verweis), Paket `mikos-cockpit` im Ordner
  `packages/mikos-cockpit` (`replaces`/`provides`/`conflicts` mikos-desktop-studio – pacman fragt
  bei der Aktualisierung nach dem Ersetzen), Werkzeuge unter `/usr/lib/mikos-cockpit` (alter Pfad
  als Verweis), Texte der Befehlszeile und der Programmlogik. Ordner des Benutzers:
  `~/.local/share/mikos-cockpit` und `~/.local/share/wallpapers/mikos-cockpit`; beim ersten Start
  der Oberfläche zieht `Env::migrate_app_dirs` die alten Ordner um und lässt am alten Ort einen
  Verweis (Plasma merkt sich das Wallpaper mit vollem Pfad). Scheitert der Umzug, gilt der alte
  Ordner weiter (`Env::app_data`).
  **Bewusst unverändert:** Quellordner `apps/desktop-studio` und die Rust-Pakete
  (`desktop-studio-core`), die Kennung `io.github.erebus04.desktopstudio` (Starter-Datei – sonst
  gingen angeheftete Starter verloren – und QML-Modul), der Anwendungsname `desktop-studio` für Qt,
  die Polkit-Kennungen `org.mikos.desktop-studio.*`, die Umgebungsvariablen `DESKTOP_STUDIO_*` und
  alle Markierungen in Systemdateien („von Desktop Studio eingetragen“ in pacman.conf,
  „# MikOS (Desktop Studio)“ in PAM/modprobe) – an denen erkennt das Werkzeug seine Einträge.
- **Umbenennung Stufe 3 (14.12., Fassung 0.26.0; Mike setzt das System ohnehin neu auf – „dann wäre
  alles sauber“):** auch die Markierungen in Systemdateien heißen jetzt nach der App
  („# >>> … – von MikOS Cockpit eingetragen“ in pacman.conf, „# MikOS Cockpit: Fingerabdruck“ in
  /etc/pam.d/sudo, „# MikOS Cockpit (Hardware-Regel …)“), die Starter-Datei ist
  `org.mikos.cockpit.desktop` (`APP_ID`), die Polkit-Regeln `org.mikos.cockpit.*` in
  `org.mikos.cockpit.policy`, der Anwendungsname für Qt `mikos-cockpit`.
  **Folge für Rechner mit älterem Stand:** Einträge mit der alten Markierung („von Desktop Studio
  eingetragen“) erkennt das Werkzeug nicht mehr als eigene – es lässt sie stehen und meldet „nicht
  von MikOS Cockpit eingetragen“; angeheftete Starter der alten Kennung zeigen ins Leere. Gewollt:
  Neuinstallation. Weiter unverändert (nur im Quelltext sichtbar): Ordner `apps/desktop-studio`,
  Rust-Pakete `desktop-studio*`, QML-Modul `io.github.erebus04.desktopstudio`, Umgebungsvariablen
  `DESKTOP_STUDIO_*`; die Verweise `desktop-studio` (Befehl, Werkzeugordner) bleiben vorerst.
- **ISO vom 14.12.2026** (`mikos-2026.12.14-x86_64.iso`, 1784 MiB, sha256 `b90670f5…ebc1db`, Release
  `iso-arch`): mit MikOS Cockpit 0.26.0, ohne Discover/plasma-meta, mit Firewall. Probe in QEMU
  (Installation, erster Start): „Bestand: vollständig“. Auf echter Hardware noch nicht geprüft.
- **Energie und Akku (14.12., Fassung 0.27.0; Mike: „das machen wir so wie du vorgeschlagen hast“):**
  TLP (https://linrunner.de/tlp) als **umschaltbare Option**, nicht als Standard. Seite System ›
  Hardware, Abschnitt „Energie und Akku“: Akkus (Ladestand, Zustand, Zyklen), wer die Energie
  verwaltet, Knöpfe „Auf TLP umstellen“ / „Zurück zum Standard“, Ladegrenze (60/80/90 %/voll) und
  „Einmal voll laden“ – die Ladegrenze nur, wo der Kernel sie am Akku anbietet
  (`charge_control_end_threshold`) **und** TLP aktiv ist. Kern: `core/src/power.rs` (liest nur
  Dateien, kein Befehl – die Zahl der Aufrufe im Selbsttest bleibt 65), Pläne `energie`,
  `ladegrenze`, `vollladen` in `system.rs`; Werkzeug: `system-aendern energie tlp|standard`,
  `ladegrenze START STOP|aus`, `vollladen`. Die Grenze steht in `/etc/tlp.d/50-mikos-cockpit.conf`
  (an `/etc/tlp.conf` ändern wir nichts). `tlp-pd` ersetzt power-profiles-daemon (gleiche
  Schnittstelle fürs Akku-Symbol, Pakete schließen sich aus); die Regel `notebook-energie` nimmt
  deshalb „power-profiles-daemon|tlp-pd“ – dafür können `dienste` in den Regeln jetzt auch „a|b“.
  `tlp-rdw` bewusst nicht dabei (würde das Maskieren von systemd-rfkill verlangen).
  **Mikes Notebook (HP EliteBook x360 1040 G8): keine Ladegrenze unter Linux** – am Akku fehlt der
  Eintrag, HP steht nicht in TLPs Herstellerliste; bei HP regelt das die Firmware (BIOS: Battery
  Health Manager). Die Seite sagt das und zeigt die BIOS-Einstellung, falls der Kernel sie unter
  `/sys/class/firmware-attributes` anbietet (ungeprüft, ob das bei ihm lesbar ist). Idee für
  später: diese BIOS-Einstellung über die App setzen – erst, wenn Mikes Ausgabe vorliegt.
  **Geprüft:** Kern-Tests (144), Umstellen und Zurückstellen wirklich im Arch-Container
  (`test-repo.sh`, mit TLP 1.11.0-1; Paket 0.27.0.r108). **Falle:** `pacman -Q power-profiles-daemon`
  nennt auch tlp-pd (stellt den Namen bereit) – im Werkzeug deshalb `ppd_da` (prüft den Paketnamen genau). **Nicht geprüft:** TLP auf echter Hardware (Dock, Ruhezustand, Akku-Symbol von
  Plasma mit tlp-pd), das Setzen einer Ladegrenze (kein Gerät mit Grenze zur Hand).
- **AppImages (14.12., Fassung 0.28.0; Mike: „starte mit GitHub und der eingebetteten Quelle …
  die Geschwindigkeit der App nicht außer Betracht lassen“):** dritter Unterreiter Software ›
  AppImages. Vorbild: CachyOS Package Installer 2.0 (Datei oder GitHub-Projekt, Starter als
  Verzeichnis) – mit drei Unterschieden: (1) die im AppImage **eingebettete Quelle** wird gelesen
  (ELF-Abschnitt `.upd_info`, `gh-releases-zsync|…`), (2) das AppImage wird zum Ansehen **nicht
  gestartet** (`unsquashfs` ab dem Ende des ELF-Kopfteils, nur Starter und Symbol), (3) jede Zeile
  zeigt die Quelle, sie lässt sich nachtragen und ändern. Kern: `core/src/appimage.rs`; Brücke:
  `app/src/appimages.rs` (ein Objekt fürs ganze Fenster, `root.appImages`); Seite:
  `app/qml/AppImagePage.qml`. Ablage `~/Applications`, Starter
  `~/.local/share/applications/mikos-appimage-<kennung>.desktop` mit `X-MikOS-*`-Zeilen (das
  einzige Verzeichnis), Symbole unter `~/.local/share/mikos-cockpit/appimage-icons`, Stand der
  Abfragen in `~/.cache/mikos-cockpit/appimage-updates.json`. **Ohne Verwalterrechte**, kein
  pkexec. Updates: Abfrage bei GitHub höchstens alle 6 h (oder „Nach Updates suchen“), Download
  über `curl` nur https, geprüft gegen Größe und – wo GitHub sie nennt – SHA-256; die vorige Datei
  bleibt als „Vorige Fassung“ bis zum nächsten Update (abweichend vom Vorschlag „bis die neue
  einmal gestartet wurde“ – ob sie gestartet wurde, erfährt die App nicht verlässlich). Die
  Kopfzeile zählt AppImage-Updates mit; System › Aktualisierungen verweist darauf. Nichts läuft
  automatisch im Hintergrund außer der Abfrage. **Geschwindigkeit:** alles, was Platte oder Netz
  anfasst, läuft in eigenen Threads; beim Start nur das Lesen der Starter, das Netz nur, wenn es
  Apps mit Quelle gibt und die letzte Abfrage alt ist; die App-Daten des Software-Reiters werden
  für den Hinweis „gibt es auch als Paket“ nicht eigens geladen. Noch nicht: GitLab, Codeberg,
  zsync-Adressen (werden erkannt und benannt), Delta-Updates, Signaturen (GitHub-Releases sind
  nicht signiert). Befehle zum Prüfen: `mikos-cockpit --appimage DATEI`, `--appimage-aufnehmen`,
  `--appimage-entfernen`, `--appimages [prüfen]`, `--appimage-projekt`, `--appimage-holen`.
  Neue Abhängigkeiten von mikos-cockpit: squashfs-tools, curl. Selbsttest: jetzt 12 Seiten.
- **Shelly entfernt (14.12., Mike: „Software hat soweit funktioniert“):** nicht mehr in
  mikos-desktop, `aur/shelly-bin` aus mikos-repo gelöscht. Auf einem vorhandenen System wird es
  dadurch zum verwaisten Paket (Cockpit › System › Aufräumen). Neu in mikos-desktop: `fuse2`
  (ältere AppImages starten nur damit).
- **Grenze dieser Arbeitsumgebung:** api.github.com antwortet hier nur für Mikes eigene Repos –
  das Holen eines fremden Projekts ist deshalb nur in der GitHub-Aktion geprüft (`test-repo.sh`,
  localsend/localsend; fällt dort die Abfrage aus, steht ein Hinweis im Protokoll).
- **Ohne AUR (14.12., Mike: „Ich möchte, wenn es geht, auf das AUR verzichten“ … „setz das so
  um“):** Geprüft auf einem echten Arch (Probe): Bei Arch selbst gibt es keines der Pakete; im
  Chaotic-AUR alle (das sind aber dieselben AUR-Bauanleitungen, fertig gebaut von Dritten – nicht
  ab Werk einbinden); bei Flathub nur OnlyOffice (vom Hersteller, bestätigt). FlatPark
  (flatpark.org, Community-Flatpak-Quelle, sehr jung, Betreiber nicht genannt) hätte Helium als
  inoffizielles Flatpak – der Hersteller lehnt Flatpak wegen der Chromium-Sandbox ab; nicht
  genommen. **Umgesetzt:** OnlyOffice kommt von Flathub (`org.onlyoffice.desktopeditors`,
  mikos-apply lädt es wie Orca Slicer beim ersten Start; nicht mehr in mikos-desktop). Helium und
  die beiden Limine-Werkzeuge haben **eigene Bauanleitungen** in `mikos-repo/pakete/` (früher
  `aur/`), die direkt beim Hersteller laden – Helium mit Signaturprüfung und eigenem Startbefehl
  `helium-browser` (statt gepatchtem Startskript), nur x86-64. Paketnamen unverändert.
- **Aktuell halten:** `mikos-repo/scripts/fassungen.sh` + Aktion „Fassungen prüfen“ (täglich
  05:23 UTC; Datei in `main` und `arch`, weil Zeitpläne nur aus dem Hauptzweig laufen). Helium
  wird von selbst übernommen und gebaut (Signatur geprüft); die Limine-Werkzeuge werden als Issue
  gemeldet und mit einem Klick übernommen (Aktion von Hand, Paket wählen) – sie schreiben das
  Bootmenü. Arch-Pakete und Flatpaks kommen ohnehin über „System aktualisieren“; AppImages über
  ihre Quelle. Schwäche: Der Paketbau veröffentlicht vor der Prüfung der Paketquelle.
- **Aufgeräumt (14.12., Mike: „Die alte auf Cachy basierte Version könnten wir löschen“; Antworten
  auf die Rückfragen: main = Arch, alte Releases löschen und umbenennen, Repo Linux mit Hinweis,
  Vela-Fork behalten):** Der Arch-Stand ist jetzt `main` in `mikos` und `mikos-repo`
  (Zusammenführung, bei der der Inhalt von `arch` gilt – nichts überschrieben; die CachyOS-Fassung
  steht in der Geschichte). Die Releases heißen `x86_64` und `iso` (vorher `x86_64-arch`,
  `iso-arch`); die alten CachyOS-Releases dieses Namens sind gelöscht. Entfernt: `docs/TESTEN.md`,
  `docs/ISO-TEST.md`, die CachyOS-Testvorlage, in mikos-repo `lib-cachyos.sh` und die alten
  Proben. Beschreibungen (README beider Repos, App, ISO, Lizenzen) auf dem Stand. Der Paketbau
  läuft wieder nach Zeitplan (zweimal je Stunde, nur bei geänderten Quellen). **Gearbeitet wird ab
  jetzt auf `main`.** Vela: Mikes Übersetzung ist im Original (#377), der Fork-`main` ist auf dem
  Stand des Originals – am Paket war nichts zu ändern. Zweige, die Mike löschen kann: mikos
  `arch`, `drucker`, `system-0.17`, `vela-seite`, `erebus04-errorinstall`; mikos-repo `arch`,
  `probe-drucker`, `probe-limine` (`probe-arch` bleibt – dort liegen die Proben); vela `i18n-de`,
  `i18n-de-notes`.
- **ISO vom 14.12.2026, zweiter Bau** (aus `main`, Release `iso`: `mikos-2026.12.14-x86_64.iso`,
  1784 MiB, sha256 `41157ce9…586d6c` – gleicher Dateiname wie der Bau vom Morgen, anderer Inhalt):
  mit MikOS Cockpit 0.28.1 (AppImages, Energie und Akku), ohne Shelly und ohne OnlyOffice-Paket,
  mit fuse2 und den eigenen Paketen für Helium und Limine. Probe in QEMU: „Bestand: vollständig“.
  Alle Pakete wurden dafür einmal vollständig neu gebaut (Release `x86_64`, 12 Pakete).
  Löschen von Releases ist aus der Arbeitsumgebung nicht möglich: Die alten CachyOS-Dateien hat
  der normale Bau ersetzt; die Releases `x86_64-arch` und `iso-arch` muss Mike selbst löschen.
- **Noch offen:** Mike testet das ISO direkt auf dem Notebook (keine VMware zur Hand; `/home`
  vorher sichern, Secure Boot aus). Dort erstmals echt: Hardware-Regeln (WLAN, Bluetooth, Ton,
  Fingerabdruck auch für sudo), Platte hinter Intel VMD, Modem XMM7360 (unsicher). SDDM läuft noch
  unter X11.

## Repos

| Repo | Inhalt |
|---|---|
| `erebus04/mikos` | Quelltext: Design, Werkzeuge, PKGBUILDs, ISO-Profil, Dokumentation |
| `erebus04/mikos-repo` | Bauabläufe (GitHub Actions) und Ergebnisse: Pakete im Release `x86_64`, das ISO im Release `iso` |
| `erebus04/Colloid-kde`, `Colloid-gtk-theme`, `Colloid-icon-theme`, `SilentSDDM` | Forks; die MikOS-Anpassungen liegen jeweils im Branch `mikos`, der Standard-Branch bleibt unberührt |
| `erebus04/vela` | Fork der Desktop-Umgebung Vela. `main` wird mit dem Original abgeglichen; eigene Änderungen liegen in eigenen Branches (derzeit keine – die deutsche Übersetzung `i18n-de` ist seit 11.12.2026 im Original, #377). Das Paket `mikos-vela` baut `main` plus die Branches unter `_merge` |
| `erebus04/Linux` | Desktop Studio in der ersten Fassung (Python + Kirigami) samt den Skripten und Layouts dazu. Abgelöst durch `apps/desktop-studio` in `mikos`; bleibt Vorlage, bis Wallpaper- und Layout-Seite übernommen sind |

Alle Repos sind öffentlich.

## Wie eine Änderung auf die Rechner kommt

1. Änderung nach `mikos` (oder in einen Fork-Branch `mikos`) pushen.
2. In `mikos-repo` den Paketbau anstoßen: *Actions → Pakete bauen → Run workflow* (Claude tut das
   nach eigenen Änderungen selbst). Er baut alle geänderten Pakete in einem Arch-Container,
   veröffentlicht sie und prüft die Paketquelle in einem zweiten Container.
   Eigentlich soll `mikos-repo` Änderungen selbst bemerken (Zeitplan, zweimal je Stunde). Dieser
   Zeitplan ist bis zum Abend des 09.12.2026 **kein einziges Mal** gelaufen – bei neuen Repos
   lässt GitHub geplante Abläufe oft lange oder ganz aus. Solange das so ist, gilt: ohne
   „Run workflow“ kein neues Paket. Das betrifft auch „Sync fork“ bei Vela und zusammengeführte
   Pull Requests von Dependabot.
3. Auf dem Rechner: `mikos-update` (oder `sudo pacman -Syu`), danach je nach Änderung
   `mikos-look` bzw. `sudo mikos-apply`.

Die Paketversion von `mikos-settings`, `mikos-desktop`, `mikos-boot` ist die Zahl der Commits
in `mikos` (`r28` = 28. Commit).

Bei **Vela** genügt „Sync fork“ für `main` im Fork `erebus04/vela` (oder ein Push in einen unter
`_merge` eingetragenen Branch): Der Paketbau arbeitet die eigenen Branches in den Stand von `main` ein und baut
`mikos-vela` neu. Dasselbe passiert von selbst, wenn CachyOS eine neue Qt-Version ausliefert.

## Werkzeuge

| Befehl | Aufgabe |
|---|---|
| `mikos-update` | Paketquelle prüfen, System und MikOS-Pakete aktualisieren |
| `sudo mikos-apply [--sddm]` | Systemeinstellungen: Plymouth, früher Grafikstart, Snapshots, Design-Standard, Systemkennung und Bootmenü-Eintrag MikOS, Flatpak-Apps, auf Wunsch SDDM |
| `mikos-look [--layout]` | Design für den angemeldeten Benutzer |
| `mikos-info [--boot]` | Diagnose, ändert nichts |
| `iso/build.sh` | ISO von Hand bauen (sonst automatisch), siehe [iso/README.md](../iso/README.md) |

## Entscheidungen

- **Grundeinstellungen an einer Stelle:** `branding/defaults.conf` → `/usr/share/mikos/defaults.conf`.
  Werkzeuge und Desktop Studio lesen sie dort ([VORGABEN.md](VORGABEN.md)).
- **Kein eigener Fork von ISO und Installer:** `iso/build.sh` holt das CachyOS-Profil in einem
  festgelegten Stand und ändert es an geprüften Stellen; der Installer (Calamares) wird beim Start
  im Live-System umgestellt. Passt eine Stelle nicht mehr, bricht es mit einer Meldung ab.
- **Pakete zentral gebaut, nicht auf den Rechnern.** Unsigniert, Übertragung über HTTPS.
- **Kein echter Fork von CachyOS:** Kernel, Paketquellen und Paketnamen bleiben die von CachyOS.
  MikOS ist eine Marken- und Konfigurationsschicht darüber.
- **Name des Systems ist MikOS**, auch in `/etc/os-release` (`ID=mikos`, `ID_LIKE="cachyos arch"`).
  Mechanismus wie bei CachyOS gegenüber Arch: ein pacman-Hook (`zz-mikos-branding.hook`) trägt den
  Namen nach jedem Update von `filesystem`, `lsb-release`, `cachyos-hooks` neu ein
  (`/usr/lib/mikos/branding`). Geprüft: Die CachyOS-Werkzeuge (Settings, Hello, chwd, Kernel Manager,
  Paketinstaller) werten die Kennung nicht aus. Die Limine-Werkzeuge suchen ihren Eintrag über
  `TARGET_OS_NAME` bzw. die Kennung des Rechners in `limine.conf`; beides setzt `branding`.
- **ISO und Pakete baut GitHub** (`mikos-repo`: Abläufe „Pakete bauen“, „ISO bauen“, dazu „Probe“
  als Werkzeug, um Fragen an ein echtes Arch/CachyOS zu klären). Die Pakete entstehen automatisch
  bei jeder Änderung; das ISO **nur auf Anforderung von Mike** (Run workflow), nie von selbst.
- **Vela als Paket aus dem eigenen Fork** (`mikos-vela`, nicht Teil von `mikos-desktop`): eine
  zweite Sitzung neben Plasma, zum Testen. Aktualisiert wird über die MikOS-Paketquelle; Velas
  eigener Updater (`vela-update`, Hintergrunddienst) ist im Paket abgeschaltet, weil er den Stand
  des Originals ohne die eigenen Änderungen installieren würde. Vela nutzt interne
  Qt-Schnittstellen und soll nach jedem Qt-Update neu gebaut werden – die Qt-Version steht in der
  Paketversion, und der Paketbau baut bei neuem Qt von selbst neu.
  Eigene Branches werden beim Bau eingearbeitet (`_merge` im PKGBUILD), nicht in einem
  `mikos`-Branch des Forks gepflegt: So bleibt `i18n-de` sauber für den Pull Request ans Original.
  Im Änderungsprotokoll (`CHANGELOG.md`) behält der Bau die Einträge beider Seiten, statt
  abzubrechen; Konflikte im Quelltext brechen ihn weiterhin ab.
- **Desktop Studio in Rust**, Oberfläche mit Kirigami (QML), verbunden über cxx-qt 0.10 – der Weg,
  den KDE selbst beschreibt. Quelltext in `apps/desktop-studio`, Paket `mikos-desktop-studio`
  (seit 10.12.2026 Abhängigkeit von `mikos-desktop`, also Teil jeder Installation). Aufteilung: `core/` ist reine
  Logik ohne Qt und mit Tests, `app/` die Oberfläche. Der Paketbau startet die App ohne Bildschirm
  und öffnet jede Seite einmal (`--selftest`); lädt eine Seite nicht, gibt es kein Paket.
  Geprüfte Alternative: „Qt Bridge for Rust“ von der Qt Group (seit Herbst 2026, noch Vorschau,
  Fassung 0.4) wäre für reine Rust-Programme schlanker, ist aber noch im Fluss – bei Fassung 1.0
  neu bewerten. Beide lassen sich in einer App mischen, ein späterer Wechsel wäre seitenweise möglich.
- **Wallpaper in Desktop Studio:** Der Katalog ist nicht fest eingebaut, sondern das, was
  installiert ist (Wallpaper-Pakete, Bilder unter `/usr/share/backgrounds`). Der Anmeldebildschirm
  ist kein Ziel mehr – auf MikOS gehört er `mikos-sddm`, und die App braucht dadurch nirgends
  Systemrechte. Zugeschnitten wird mit Qt statt mit ImageMagick; Zuschnitte liegen im
  Benutzerordner und tragen Größe und Lage im Namen, weil Plasma ein Bild unter gleichem Namen
  nicht neu lädt.
- **Lizenzen und Quellen** (seit die Repos öffentlich sind): `mikos` und `mikos-repo` stehen unter
  GPL-3.0-or-later, das Wallpaper unter CC-BY-SA-4.0. [LIZENZEN.md](LIZENZEN.md) nennt, was von
  wem stammt, die Lizenzen der Pakete und des ISO und wo der Quelltext liegt. Jedes Paket bringt
  seine Lizenztexte mit; die Theme-Forks beschreiben ihre Änderungen in `MIKOS.md`. `mikos-sddm`
  liefert die Hintergrundbilder des Originals nicht mit aus, weil ihre Weitergabe nicht geklärt
  ist. Kommt ein neues Paket oder übernommenes Material dazu, gehört es in LIZENZEN.md.
- **fastfetch wie bei CachyOS, nur das Logo getauscht** (Wunsch von Mike). Seit 11.12.2026 steht unter
  den Gipfeln der Name MIKOS in Blockschrift (figlet „ANSI Shadow“, „MIK“ Eisblau, „OS“ MikOS-Blau);
  Mike wählte das aus acht Vorschlägen in zwei Runden, die Gipfel stehen mittig darüber. CachyOS hat keine eigene
  fastfetch-Einstellung: Es gelten die Vorgaben von fastfetch, Farben (Titel grün, Schlüssel cyan)
  kommen aus dem eingebauten CachyOS-Logo. Die MikOS-Einstellung setzt deshalb nur das Gipfel-Logo
  und genau diese zwei Farben, dazu die Liste der Zeilen (Vorgabe von fastfetch – ohne sie zeigt
  fastfetch mit einer Einstellungsdatei nur das Logo; so war es bis 09.12.2026). Die Probe
  der Paketquelle vergleicht Zeilen und Farben mit fastfetch samt CachyOS-Logo.
- **Fassungsnummern der Theme-Pakete** (`mikos-theme-kde`, `mikos-theme-gtk`, `mikos-icons`,
  `mikos-sddm`): `r<Commits im Fork>.<Commit>.m<Commits im MikOS-Repo, die den Paketordner
  ändern>`, wie bei `mikos-vela`. Seit 10.12.: Vorher hing die Fassung nur am Fork, und eine
  geänderte Bauanleitung allein ergab kein neues Paket (so geschehen mit der hellen GTK-Variante;
  die Prüfung der Paketquelle hat es bemerkt). pacman sieht `r444.ce7639e5.m5` als neuer als
  `r444.ce7639e5`.
- **Dependabot nur für Desktop Studio** (die einzigen fremden Bausteine, die MikOS selbst
  einbaut): Warnungen und Sicherheits-Updates über die Einstellungen des Repos, Versions-Updates
  monatlich gebündelt und nur innerhalb dessen, was `Cargo.toml` erlaubt. Jeder Pull Request an der
  App wird vom Ablauf „Desktop Studio prüfen“ gebaut und getestet, mit demselben Skript wie in der
  Paketquelle. Ein Baustein unter einer bisher nicht vorkommenden Lizenz bricht den Bau ab.
  Was Mike einstellt und was bei einem Pull Request zu tun ist: [DEPENDABOT.md](DEPENDABOT.md).
- **Gebaut wird für die Stufe x86-64-v3, nicht für den Bau-Rechner.** Das pacman von CachyOS
  stellt makepkg auf `-march=native` (C/C++) und `target-cpu=native` (Rust). In der Bauumgebung bei
  GitHub hieß das: Die Pakete liefen nur auf Prozessoren, die können, was der zufällige Bau-Rechner
  kann – `mikos-desktop-studio` enthielt bis 09.12.2026 AVX-512-Befehle und stürzte auf einem
  Rechner ohne AVX-512 mit „Illegal instruction“ ab (auf Mikes Notebook fiel es nicht auf, dessen
  Prozessor kann AVX-512). Seitdem ersetzt die Bauumgebung die Schalter
  (`scripts/lib-cachyos.sh`, `portable_build_flags`), der Bau bricht bei „native“ ab, und die
  Probe der Paketquelle sucht in Desktop Studio und Vela nach AVX-512-Befehlen.
- **Gebaut wird gegen die Pakete von CachyOS** (Stufe x86-64-v3), nicht gegen die von Arch, damit
  übersetzte Pakete zu den Bibliotheken auf den Rechnern passen.
- **Anmelde-Hintergrund** ändert nur das Werkzeug von `mikos-sddm` (`SDDM_BACKGROUND_CHANGE="tool"`, seit 0.11 von Desktop Studio).

## Erledigt und von Mike am Notebook bestätigt (08.12.)

Dunkle Leiste in Fensterfarbe, Plastik-Dekoration, eisblaue Icons und Logo, deutsche Hilfetexte am
Anmeldebildschirm, Startbild ohne Flackern, kürzere Ladezeit von SDDM, kein Startbild nach der
Anmeldung, 5 Snapshots eingestellt.

## Stand der Prüfung (09.12.2026)

- **Pakete:** Bau und Probe der Paketquelle laufen auf GitHub durch. Die Probe installiert
  `mikos-settings` in ein frisches Arch und bestätigt: Der Hook trägt MikOS ein, das übersteht
  ein Update von `filesystem`, und `fastfetch` zeigt Name und Gipfel-Logo, sonst alles wie bei CachyOS.
- **ISO:** Bau auf GitHub läuft durch (rund 3,1 GiB, 21 Minuten). Am veröffentlichten ISO geprüft
  (Abbild heruntergeladen und ausgelesen): Bezeichnung und Bootmenü „MikOS“, im Live-System
  `os-release` = MikOS, Rechnername, Design-Vorgaben, alle Skripte ausführbar, der Installer-Start
  ruft die MikOS-Umstellung auf, `cachyos-hello` und `cachyos-kde-settings` fehlen wie beabsichtigt.
  **Erster Start des Installers (Mike, 09.12., auf dem Notebook): Absturz** nach der Wahl des
  Bootmanagers. Ursache: Mit „nur Btrfs“ stand ein einziges Dateisystem zur Wahl, und damit stürzt
  der Installer von CachyOS ab (siehe Kommentar in `mikos-installer-config`). Behoben; das ISO vom
  09.12., 18:44 Uhr, enthält die Korrektur (und das berichtigte fastfetch).
  Seitdem gibt es in `mikos-repo` den Ablauf „Installer prüfen“: Er startet den Installer in einem
  Container und klickt bis zur Partitionierung durch (mit Gegenprobe: die alte Einstellung stürzt
  dort nachweislich ab, die neue nicht). Vor jedem ISO-Bau laufen lassen.
  **Installation vom ISO auf dem Notebook (Mike, 10.12.): hat funktioniert.** Zwei Befunde
  daraus, beide behoben: (1) Die Leiste mit den Schritten unten im Installer blieb englisch,
  wenn man auf der ersten Seite Deutsch wählte. Ursache: Die Leiste ist in QML geschrieben, und
  Calamares meldet ihr den Sprachwechsel nicht. `mikos-installer-config` hängt die Beschriftung
  jetzt an Werte, die sich beim Sprachwechsel und bei jedem Schritt melden; „Installer prüfen“
  wählt dazu auf der ersten Seite Deutsch und hält die Leiste fest (Gegenprobe mit der Leiste
  von CachyOS: bleibt englisch). **Wirkt erst mit einem neu gebauten ISO** – das ISO vom
  09.12. hat die englische Leiste noch. (2) Desktop Studio war nicht dabei: `mikos-desktop`
  hängt jetzt von `mikos-desktop-studio` ab. Das wirkt ohne neues ISO, weil der Installer die
  MikOS-Pakete aus dem Netz holt, und auf bestehenden Systemen mit dem nächsten Update.
  **ISO vom 10.12., 06:55 Uhr** (von Mike selbst über „Run workflow“ gestartet – auch dieser
  Weg ist damit erprobt): heruntergeladen, Prüfsumme stimmt, ausgelesen. Im Live-System steckt
  die Umstellung mit der Anpassung der Schrittleiste, die Leiste von CachyOS liegt dort, wo die
  Umstellung sie sucht, `mikos-settings` hat den Stand r75. Am laufenden Installer von Mike noch
  nicht angesehen.
- **Vela:** Das Paket `mikos-vela` baut auf GitHub (rund 6 Minuten) und liegt in der Paketquelle.
  Die Probe installiert es samt Abhängigkeiten in einen Container mit den CachyOS-Paketen und
  bestätigt: Sitzung `vela.desktop` vorhanden, alle Programme finden ihre Bibliotheken und lassen
  sich laden, die Qt-Version passt, die deutsche Übersetzung ist in allen fünf Programmen
  eingebettet, Velas eigener Updater ist abgeschaltet.
  Neu gebaut am 11.12. auf Mikes Wunsch: `mikos-vela 0.3.0.r20261211.0536.gdff64a5.qt6.12.1.m9`
  (Fork-`main` = Original `dff64a5`, dazu `i18n-de` `843f8ee`, neu auf `main` aufgesetzt). Vela
  führt die Version seit #373 in `packaging/versions.conf`; das Paket liest sie dort (Rückfall
  `CMakeLists.txt`, dessen Kopie Vela nur noch für ältere Leser behält). Probe grün.
  **Übersetzung im Original (11.12.):** Mikes Pull Request #377 ist als ein Commit `27a4f2f`
  übernommen, inhaltlich gleich `i18n-de` (Vergleich ohne Unterschied). Auf Mikes Wunsch: Fork-`main`
  auf `27a4f2f` vorgespult (kein Überschreiben), `i18n-de` aus `_merge` gestrichen (m10). Mike löscht
  `i18n-de` und `i18n-de-notes` (nur die Anleitung zum Testen und zum Pull Request).
- **Desktop Studio:** Bau auf GitHub (rund 6 Minuten), dabei die Tests der Logik und der Selbsttest
  der Oberfläche mit Qt 6.12 und Kirigami 6.32: jede Seite öffnen, ein Bild zuschneiden und über
  Attrappen der Plasma-Werkzeuge setzen. Der Zuschnitt ist gegen eine unabhängige Rechnung
  geprüft (richtiger Bildausschnitt, richtige Größe). Im Probebau zusätzlich Bildschirmfotos
  aller Seiten angesehen (ohne Bildschirm gerendert, helles Standard-Farbschema, ohne Symbole).
- **Nicht geprüft:** alles, was erst beim Starten passiert – Live-Sitzung, Installer, Installation,
  erster Start des installierten Systems. Bei Desktop Studio: das Fenster in einer echten Plasma-Sitzung (MikOS-Farben, Symbole
  aus dem Colloid-Thema, Eintrag im Startmenü) und das Setzen eines Wallpapers mit den echten
  Plasma-Werkzeugen – insbesondere, ob der Sperrbildschirm den Eintrag so annimmt. Bei Vela: die Sitzung selbst (braucht eine Grafikkarte
  mit Vulkan 1.4, die es im Bau nicht gibt) – ob sie auf Mikes Notebook startet, wie die deutsche
  Oberfläche aussieht.

## Offen, in dieser Reihenfolge

1. **Test des ISO in einer VM** (Mike, VMware). Das ISO baut GitHub; Anleitung in
   `ISO-TEST.md` (inzwischen entfallen), die Checkliste dazu als Protokoll zum Abhaken (Issue-Vorlage
   „ISO-Test“ – in Dateien lassen sich Kästchen auf GitHub nicht anklicken). Ergebnisse stehen
   danach in den Issues dieses Repos. Bisher nur mit Attrappen bzw. im Bau geprüft, nicht an einer
   echten Installation: der umgestellte Installer, `mikos-apply` in der Installationsumgebung,
   die Umstellung von Systemkennung und Limine-Eintrag, `mikos-firstboot`,
   `mikos-look --first-login`, die Begrüßung im Live-System.
2. **Kennung auf Mikes Notebook:** erst nach bestandenem VM-Test `sudo mikos-apply` ausführen
   (benennt den Limine-Eintrag um; Sicherung `limine.conf.vor-mikos`).
3. **Vela auf dem Notebook testen** (Mike). Geht nicht in VMware: Vela braucht Vulkan 1.4 und hat
   keinen Software-Ersatz. Anleitung in [VELA-TEST.md](VELA-TEST.md), Checkliste als Issue-Vorlage
   „Vela-Test“. Voraussetzung ist die eingebundene MikOS-Paketquelle (`mikos-update`).
4. **Desktop Studio** (Rust). Erledigt: Fassung 0.5 – Seiten „Übersicht“, „Wallpaper“ (Auswahl,
   eigenes Bild, Zuschnitt mit Vorschau, Setzen als Desktop-Hintergrund und Sperrbildschirm),
   „Layout“ (vier Leisten-Layouts plus MikOS-Standard, Sicherung vor jedem Wechsel,
   „Rückgängig“), „Theme“ (MikOS, eigene Themes, installierte Designs; sichern, exportieren,
   importieren, löschen) und „Info“ (Fassung, Lizenz).
   Die **Übersicht** ist in 0.5 neu gebaut, nach einem von drei Entwürfen, die Mike am 09.12.
   gesehen hat (Variante A „Mein Desktop“; angeregt vom Soplos Theme Manager): oben ein
   gezeichnetes Bild des Desktops (Wallpaper, erkannte Leisten, Fenster in den Farben des
   Farbschemas) mit dem Stand in Worten, darunter drei Kacheln zu Wallpaper, Layout und Theme,
   darunter die Abweichungen von den Vorgaben, jede mit „Vorgabe übernehmen“; die ganze Liste
   klappt auf. „Als Theme sichern“ und „Zurück zur MikOS-Vorgabe“ rufen dieselbe Logik wie die
   Theme-Seite.
   Von Mike am 09.12. am Notebook getestet und für gut befunden: Wallpaper und Layout; die
   Theme-Seite „sieht gut aus“, Test läuft noch.
   Am 10.12. hat Mike die neue Übersicht (0.5.0) am Notebook angesehen: „es wird alles richtig
   angezeigt“ – also auch die aus Plasmas Dateien erkannten Leisten
   (`plasma-org.kde.plasma.desktop-appletsrc`, `plasmashellrc`; gelesen so, wie plasma-workspace,
   `shell/panelview.cpp`, Stand 12/2026, sie schreibt). Plasma schreibt diese Dateien mit Verzug;
   nach einem Wechsel kann „Neu einlesen“ nötig sein.
   Test durch Mike: [DESKTOP-STUDIO-TEST.md](archiv/DESKTOP-STUDIO-TEST.md), Checkliste als
   Issue-Vorlage.
   Mögliche nächste Schritte: Themes samt ihrer Dateien exportieren (bisher nur die Namen),
   Vorschaubild für eigene Themes aus einem Bildschirmfoto, Wallpaper und Layout wahlweise ins
   Theme aufnehmen; die neun Einstellungen der Übersicht als Kacheln mit kleiner Zeichnung
   (Entwurf B) statt als Liste.
   0.5.1 (10.12.): Die Wallpaper-Seite bietet das Paket `archlinux-wallpaper` mit einem Knopf
   „Installieren“ an (Mike wollte einen Knopf statt des Hinweises mit Terminal-Befehl). Das ist
   die einzige Stelle mit Systemrechten: `pkexec pacman -S --needed …` mit festem Paketnamen,
   bewusst ohne Auffrischen der Paketlisten. An echtem System noch nicht bestätigt (im Bau
   antwortet eine Attrappe für `pkexec`).
   Am 10.12. hat Mike außerdem gemeldet: „die Funktionen passen“ – also auch „Vorgabe
   übernehmen“ und das Anwenden von Themes an echtem Plasma.
   Hinweis aus dem Test: Wer früher die Python-Fassung mit `install-local.sh` eingerichtet hat,
   hat in `~/.local/share/applications` einen Starter gleichen Namens, der die neue App verdeckt.
   **Fahrplan, mit Mike am 10.12. abgestimmt** („genau so gehen wir vor“). Die Nummern sind die
   der Vorschlagsliste aus dem Gespräch:
   - **0.5.2 Feinschliff – erledigt am 10.12.:** (1) Übersicht und Seiten lesen sich neu ein,
     wenn das Fenster wieder nach vorn kommt; (2) die Layout-Seite markiert das aktive Layout
     (bei gleicher Form zweier Vorlagen entscheidet ein Merkzettel, welche zuletzt hier
     angewendet wurde); (4) Hinweis, wenn die Sitzung nicht Plasma ist; (8) Bericht für die
     Fehlersuche per Knopf auf der Info-Seite und als `desktop-studio --report`. Im Probebau
     geprüft und auf Bildern angesehen; an Mikes Rechner noch nicht – insbesondere das
     Neu-Einlesen beim Aktivieren des Fensters und das Kopieren in die Zwischenablage lassen
     sich ohne Bildschirm nicht wirklich prüfen. Welchen Namen Vela als Sitzung meldet, ist
     nicht bekannt; der Hinweis erscheint bei allem, was nicht „KDE“ heißt.
   - **0.6.0 Akzentfarbe – erledigt am 10.12.** (erster Teil von Punkt 7). Mike hat sich für
     die freie Farbwahl entschieden, im Wissen um die Grenze: Plasma und KDE-Programme über das
     Farbschema, Qt-Programme über eine erzeugte Fassung des Kvantum-Themes
     (`~/.config/Kvantum/MikOSAkzent`); GTK-Programme und Ordner-Icons bleiben eisblau, weil die
     Farbe dort fest eingebaut ist. Verworfen: acht fertig gebaute Colloid-Farbvarianten
     (überall einheitlich, aber viel größere Pakete und nicht auf MikOS abgestimmt). Mit eigener
     Farbe meldet die Übersicht das Kvantum-Theme als Abweichung – das stimmt, es ist ein
     anderes. `mikos-look` löscht eine eigene Akzentfarbe. An echtem Plasma noch nicht geprüft:
     ob Plasma die Farbe so einrechnet wie nachgelesen (plasma-workspace, `kcms/colors`), wie
     das erzeugte Kvantum-Theme aussieht und ob das Zurücknehmen den Auslieferungszustand genau
     trifft (es rechnet die Farbe der Vorgaben ein, statt das Schema neu anzuwenden – dasselbe
     Schema noch einmal anzuwenden, lehnt Plasma ab).
   - **0.6.1 Hell/Dunkel – gebaut am 10.12.** (zweiter Teil von Punkt 7). Mike hat für hell
     das dunklere MikOS-Blau `#3f6fb5` gewählt. KDE-Fork: helles Nord-Farbschema und helles
     Kvantum-Theme von Nord-Blau auf `#3f6fb5` (Hover `#2f5a96`; weiße Schrift erreicht 5:1).
     GTK-Fork: die helle Variante hatte `#3f6fb5` schon. Neu in den Paketen: helles Farbschema,
     Plasma-Stil `Colloid-light-nord` (unverändert aus dem Original), helle Fensterrahmen, GTK
     `Colloid-Light-Nord`; die hellen Icons waren schon da. Vorgaben: `LIGHT_`-Schlüssel.
     Der Schalter zieht auch die Kopien von `mikos-look` mit (GTK 4, `~/.themes`, Flatpak,
     Kvantum-Ordner im Benutzerordner) – ohne das blieben GTK-4- und Flatpak-Programme dunkel.
     „MikOS“ anwenden und `mikos-look` stellen weiterhin die dunkle Darstellung her. An echtem
     Plasma noch nicht geprüft: das Aussehen der hellen Darstellung selbst, ob alle Programmarten
     folgen, ob Plasma beim Wechsel des Farbschemas eine eigene Akzentfarbe richtig mitnimmt.
   - **0.7.0 Profile, eigene Layouts, Rückgängig – gebaut am 10.12.** (Punkte 9, 10, 3). Neue
     Seite „Profile“: Theme, Akzentfarbe, Hintergrund von Desktop und Sperrbildschirm und die
     Leisten zusammen sichern, anwenden, überschreiben, löschen, „Rückgängig“. Ein Profil hält
     Kopien der beiden Leisten-Dateien von Plasma fest (darin stecken auch Widgets und
     Desktop-Hintergrund); angewendet werden sie wie beim Layout-Rückgängig (Arbeitsfläche
     anhalten, Dateien zurückschreiben, starten) – nur wenn sie sich unterscheiden. Ist das
     Farbschema eines Profils die helle oder dunkle Darstellung von MikOS, läuft der Schalter
     Hell/Dunkel mit, damit GTK 4 und Flatpak folgen. Eigene Layouts: dieselben zwei Dateien,
     beim Anwenden bleibt der Desktop-Hintergrund (aus der laufenden Datei übernommen).
     „Rückgängig“ jetzt auf Wallpaper-, Layout-, Theme- und Profil-Seite. Mit Attrappen im Bau
     geprüft (Ablauf, Aufrufe, Dateien); an echtem Plasma noch nicht: ob Plasma die
     zurückgeschriebenen Dateien so übernimmt wie bei „Rückgängig“ auf der Layout-Seite (dort
     von Mike bestätigt), ob `desktops()` mit `screen` im Skript für das Wallpaper-Rückgängig
     die richtigen Arbeitsflächen trifft, und ob nach einem Profilwechsel alle Programmarten
     folgen.
     Veröffentlicht als `mikos-desktop-studio 0.7.0.r43` (Probebau mit Bildern angesehen,
     Paketquelle geprüft). Zweig `profile` ist zusammengeführt und kann gelöscht werden.
   - **Mike, 10.12.: „setz 1–6 um“** – die Punkte 5, 6, 12, 13, 14, 15 in vier Fassungen: 0.8 (5, 6),
     0.9 (12), 0.10 (14, 15), 0.11 (13; braucht Verwalterrechte, Weg über SilentSDDM klären).
   - **0.8.0 Fenstergröße, Einstellungen als Kacheln – gebaut am 10.12.** Kacheln mit Zeichnungen
     aus den installierten Dateien (Vorschaubild, Farben von Farbschema/Plasma-Stil/Kvantum/GTK,
     echte Symbole). Bei Colloid liegen die skalierbaren App-Symbole der dunklen Fassung in einem
     verknüpften Ordner der hellen; die Suche folgt Verknüpfungen. Ein Plasma-Stil ohne eigene
     `colors`-Datei (so Colloid) folgt dem Farbschema und wird so gezeichnet.
     Veröffentlicht am 10.12.; von Mike am 10.12. mittags getestet: „lief ohne Probleme“.
   - **0.9.0 Wallpaper je Bildschirm, Sperrbildschirm, Diashow – gebaut am 10.12.** Zuordnung des
     Bildschirms über seine Lage (Qt und Plasma geben dieselbe linke obere Ecke an); an echtem
     Plasma mit Dock noch nicht geprüft. Diashow über `org.kde.slideshow` für Desktop und
     Sperrbildschirm. Veröffentlicht am 10.12.
   - **0.10.0 Fehlendes nachinstallieren, Themes samt Dateien – gebaut am 10.12.** Paketsuche
     über eine Liste sicher bekannter Pakete, sonst `pacman -F` (nur mit geladener Dateiliste).
     Archiv ohne Programmcode; der Import prüft zweimal und ersetzt nichts. Zwei Raster liefen beim
     Anordnen in eine Schleife (Spalten aus der eigenen Breite); jetzt aus der Seitenbreite.
     Veröffentlicht am 10.12.
   - **0.11.0 Hintergrund des Anmeldebildschirms – gebaut am 10.12.** Neue Regel in
     VORGABEN.md (Punkt 5): Den Hintergrund ändert nur das Werkzeug von `mikos-sddm`
     (`/usr/lib/mikos/sddm-hintergrund`, über `pkexec`, Polkit-Regel mit Anmeldung als Verwalter).
     Es kopiert das Bild nach `/var/lib/mikos-sddm` und schreibt `configs/mikos.conf.user` in den
     Theme-Ordner – das ist der Weg, den SDDM vorsieht und den auch die Einstellungsseite von KDE
     geht (Debian hält eine Datei unter `/usr` für falsch, KDE sagt, SDDM erwarte sie dort; für
     MikOS genügt, dass sie keinem Paket gehört). Der Fork von SilentSDDM lädt Hintergründe mit
     absolutem Pfad (Commit 790576b) und fällt bei einem Ladefehler auf `mikos.png` zurück. Vorgaben:
     `SDDM_BACKGROUND_CHANGE="tool"`, neu `SDDM_BACKGROUND_TOOL`, `SDDM_BACKGROUND_DIR`. An echtem
     SDDM noch nicht geprüft. Die SDDM-Probe (veröffentlichtes Paket) hat mit dem Werkzeug ein
     eigenes Bild gesetzt, `/etc/passwd` abgelehnt, den Anmeldebildschirm damit ohne Fehlermeldung
     geladen, `pacman -Qkk mikos-sddm` ohne Änderungen gemeldet und sauber zurückgesetzt.
     Veröffentlicht am 10.12. als `mikos-desktop-studio 0.11.0.r53` und
     `mikos-sddm r310.790576b.m5`. Die zusammengeführten Zweige hat Mike am 10.12. gelöscht.
     Mike testet 0.11 (und damit 0.9 bis 0.11) ab dem 10.12. nachmittags.
   - **Durchsicht und Sicherheit vor 0.12 – 10.12.** (Mike: „prüf alles sehr sorgfältig, auch den
     bisherigen Stand … auch das Thema Security“). Ergebnis in `docs/SICHERHEIT.md` (Annahmen, die
     drei Stellen mit Systemrechten, Umgang mit fremden Dateien, was bewusst offen bleibt).
     Gefunden und behoben: (1) `sddm-hintergrund` prüfte die Quelle und kopierte danach – jetzt
     erst kopieren, dann die Kopie prüfen (Format an den ersten Bytes, `file` nicht mehr nötig);
     es las als root – jetzt mit den Rechten des Aufrufers (`PKEXEC_UID`, `setpriv`), damit kein
     nur für root lesbares Bild für alle lesbar wird; beim Entfernen von `mikos-sddm` räumt
     `mikos-sddm.install` die `.user`-Datei und `/var/lib/mikos-sddm` weg. (2) Login: Werkzeug nur,
     wenn absoluter Pfad und nur für seinen Besitzer schreibbar. (3) Theme-Archive: höchstens
     500 MB, `tar` mit Zeitgrenze, Rechte nach dem Auspacken vereinheitlicht (nichts ausführbar);
     beim Export keine Verknüpfungen aus dem Ordner des Bestandteils hinaus (sonst hätte ein
     Icon-Theme mit Verknüpfung in den Benutzerordner Dateien von dort ins Archiv gebracht).
     (4) Die Suche nach fehlenden Paketen (`pacman -F`) hielt das Fenster einige Sekunden an –
     jetzt im Hintergrund. (5) Eigene Dateien und zurückgespielte Leisten-Dateien werden atomar
     geschrieben (Verknüpfungen und Rechte bleiben). (6) Profile setzen die Akzentfarbe nur, wenn
     sie sich ändert; Beispiel-Icons der Skizzen werden zwischengespeichert. (7) Doku: Die
     Testanleitung sagte noch, die App fasse den Anmeldebildschirm nicht an, das README nannte nur
     eine Stelle mit Systemrechten. (8) Skript für Wallpaper je Bildschirm/Diashow: Ein Pfad mit
     „LAGE“ (etwa Ordner „LAGEPLAN“) zerbrach das Skript, weil der Platzhalter danach ersetzt
     wurde – jetzt Pfade zuletzt, mit Test. `cargo audit`: 65 Bausteine, keine bekannte Lücke.
     **Arbeitsweise seit 10.12.:** Die App lässt sich hier übersetzen (`QMAKE=/usr/lib/qt6/bin/qmake
     cargo check -p desktop-studio`), QML mit `/usr/lib/qt6/bin/qmllint` prüfen – beides vor jedem
     Hochladen. Ein Klammerfehler aus der Durchsicht war erst in der Probe aufgefallen.
   - **0.12.0 System, nur lesend – gebaut am 10.12.** Neue Seite „System“ (Seitenleiste unter einem
     Strich, über Info) mit vier Karten: Aktualisierungen (letzte vollständige aus
     `/var/log/pacman.log`, „Nach Updates suchen“ mit `checkupdates`), Kernel (installierte,
     laufender, LTS, „Neustart nötig“), Grafik und Treiber (PCI, Treiber im Kernel, Pakete des
     passenden chwd-Profils, eingerichtete Profile, Geräte ohne Treiber, fehlende NVIDIA-Module),
     Aufräumen (verwaiste Pakete mit Größe, Zwischenspeicher mit dem, was `paccache -rk3`/`-ruk0`
     frei machen würden, `paccache.timer`, Snapshots über snapper, wenn lesbar). Nichts davon
     ändert etwas. Dazu `desktop-studio --system`. Beispieldaten für Paketbau und Probe:
     `apps/desktop-studio/testdata/system-beispiel.sh`. Probe grün (im Container und mit
     Beispieldaten, normal und schmal). Veröffentlicht am 10.12. als
     `mikos-desktop-studio 0.12.0.r59` und `mikos-sddm r310.790576b.m7`. Dabei aufgefallen und in
     `mikos-repo` behoben: Der Paketbau ermittelte den Stand der Quellen für `state.txt` erst am
     Ende – kam während des Baus ein Commit, galt er als gebaut, obwohl der ältere gebaut war
     (zuerst kam so r57 statt r59 heraus). Jetzt wird der Stand vor dem Holen festgehalten.
     SDDM-Probe mit dem veröffentlichten Paket grün: eigenes Bild gesetzt, `/etc/passwd` abgelehnt,
     ein nur für root lesbares Bild über `PKEXEC_UID` abgelehnt, ein lesbares angenommen,
     Anmeldebildschirm geladen, `pacman -Qkk mikos-sddm` ohne Änderungen, zurückgesetzt, beim
     Entfernen keine Reste. Zweig `system` ist in main; Mike kann ihn löschen.
     Mikes erstes Foto der Seite (10.12. abends, Intel TigerLake, linux-cachyos 7.3.8 + LTS 6.18,
     chwd-Profile intel und fprint, 3,4 GiB Zwischenspeicher, `paccache.timer` aus): Angaben stimmen.
     Nachgebessert: Snapshots zeigten „nicht lesbar – Keine Berechtigungen.“, weil snapper deutsch
     antwortet und nur „permission“ erkannt wurde (jetzt „nur mit Verwalterrechten lesbar“);
     „Frei zu machen: 0 B ältere Fassungen …“ ohne Null-Teile; „läuft“/„LTS“ direkt hinter dem
     Kernel statt am rechten Rand; Symbole der Karten einheitlich farbig aus Colloid
     (Tux, Grafikchip `cs-drivers`, Papierkorb) mit Ersatz für andere Icon-Themes.
   - **0.13.0 Knöpfe auf der Seite „System“ – 10.12. abends** (Mike: „mach 1. und dann die Knöpfe
     gleich mit“, nachdem er die Snapshots nur „mit Verwalterrechten lesbar“ sah). Zwei Werkzeuge
     im Paket mikos-desktop-studio unter `/usr/lib/desktop-studio` (Quelle `apps/desktop-studio/helper/`),
     Polkit-Regeln in `org.mikos.desktop-studio.policy`: `snapshots-lesen` (nur `snapper list`,
     ohne Passwort für den angemeldeten Benutzer) und `system-aendern` (Passwort): verwaiste Pakete
     nach Auswahl (`pacman -R`), Zwischenspeicher (`paccache -rk3`/`-ruk0`, bewusst ohne Snapshot),
     `paccache.timer` an/aus, Kernel Standard/LTS installieren (mit Kopfdateien und NVIDIA-Modul wie
     beim vorhandenen) und entfernen (nie laufend, nie letzter, nicht vor dem Neustart nach einem
     Kernel-Update), Treiber (`chwd -a`) oder fehlende Grafikpakete (feste Liste). Regeln wie
     vereinbart: erst zeigen (Rückfrage mit Plan), Snapshot davor (snap-pac; fehlt es, legt das
     Werkzeug einen an, sonst Abbruch), nur fest eingebaute Befehle. Das Werkzeug prüft alles selbst.
     `pacman-contrib` und `polkit` jetzt Abhängigkeiten. Probe prüft die Werkzeuge echt als root
     (ablehnen, ein verwaistes Paket entfernen, ohne Snapshot über pkexec ablehnen). Wording: „Bootmenü“
     für Limine, „Startmenü“ bleibt für den Starter von Plasma. Veröffentlicht am 10.12. als
     `mikos-desktop-studio 0.13.0.r64`; „Paketquelle prüfen“ bestätigt 755 root und Polkit-Regel.
     Der Selbsttest fotografiert die Rückfrage über das Element des Dialogs (ein Bild von
     `root.overlay` oder dem ganzen Fenster liefert grabToImage nicht). Zweige `feinschliff` und
     `knoepfe` sind in main; Mike kann sie löschen.
     Mike am 10.12. abends: „Sieht gut aus und funktioniert.“
   - **0.14.0 weitere Kernel – 11.12.** Mike wollte „andere Kernel hinzufügen, lqx wäre gut“. Auf
     Rückfrage entschieden: Liquorix-Quelle einbinden (statt linux-zen oder selbst bauen) und dazu
     CachyOS BORE; Echtzeit, Server/Hardened und Arch-Kernel nicht. Damit gilt die frühere Regel
     „nur Standard und LTS anbieten“ nicht mehr; angeboten werden LTS, Standard, BORE, Liquorix.
     Liquorix-Quelle markiert am Ende von /etc/pacman.conf, Schlüssel nach festem Fingerabdruck
     (C5ADB4F3…9AE4078033F8024D), nur ihre Paketliste geladen, mit dem Kernel wieder ausgetragen;
     Abwägung in `docs/SICHERHEIT.md`. Bei NVIDIA mit Modul-Paketen kein lqx (kein fertiges Modul).
     Probe echt als root: Schlüssel geholt (uid „Steven Barrett <steven@liquorix.net>“ – dritte
     Bestätigung des Fingerabdrucks), linux-lqx 7.3.8.lqx1-1 in der Paketliste, nur liquorix.db
     neu geladen, ausgetragen: pacman.conf wie vorher, Schlüssel weg. (pacman setzt bei
     Paketlisten die Zeit des Servers – „find -newer“ taugt dafür nicht.) Veröffentlicht am 11.12.
     als `mikos-desktop-studio 0.14.0.r66`. Zweig `kernel-auswahl` ist in main.
   - **0.15.0 Drucker – 11.12.** Mike: „Druckertreiber installieren, vor allem die richtigen, ist
     immer ein Thema.“ Geprüft (Probe `probe-drucker` in mikos-repo): MikOS brachte fürs Drucken
     nichts mit (die Druckgruppe des Installers ist nicht vorgewählt und bringt ~20 000 Treiber,
     aber weder Druckereinstellungen von KDE noch ipp-usb); die Treiber-Empfehlung von
     system-config-printer (die KDE nutzt) setzt ohne passenden Treiber trotzdem einen an die
     erste Stelle; brlaser, escpr/escpr2, splix, foo2zjs, Canon- und Brother-Treiber gibt es nur
     im AUR. Mikes Entscheidungen: (1) MikOS liefert das Drucken mit – `mikos-desktop` zieht
     `cups`, `cups-filters`, `ipp-usb`, `nss-mdns`, `print-manager`, `system-config-printer`
     nach, keine Treiberpakete; `mikos-apply` schaltet `cups.socket` (oder lässt `cups.service`)
     und `avahi-daemon` ein und trägt `mdns4_minimal [NOTFOUND=return]` in die Zeile `hosts:` von
     `/etc/nsswitch.conf` ein (vor resolve/files/dns wie im Arch-Wiki, aber nur IPv4 wie Debian und
     Ubuntu: mit `mdns_minimal` sprach CUPS in der Probe den eigenen Rechner über ::1 an, der
     nachgestellte Drucker lehnte ab; mit `mdns4_minimal` lief alles durch) – ohne das erreicht CUPS
     einen gefundenen Netzwerkdrucker nicht: Es löst die dnssd-Adresse in den Rechnernamen
     (….local) auf und verbindet sich über ihn (echte Probe: „Temporary failure in name
     resolution“). `ippfind` kennt nur `{service_scheme}` und setzt in CUPS 2.4 ein „=“ davor; (2) keine Treiber aus dem AUR; (3) sein Drucker: Brother MFC-L8690CDW im
     Netz (kann AirPrint). Desktop Studio bekommt die Seite **Drucker**: erst ohne Treiber, dann
     mit – Drucker mit AirPrint/IPP Everywhere richtet sie selbst ein (`lpadmin -m everywhere`,
     dnssd-Adresse mit UUID), für die übrigen geht es in die Druckereinstellungen von KDE; sie
     rät keinen Treiber. Dazu Testseite, Entfernen, „Drucken einrichten“, `--drucker`.
     Probe echt (Avahi, CUPS und `ippeveprinter`, der sich als Brother MFC-L8690CDW meldet): die
     App findet ihn, `system-aendern drucker-einrichten` richtet ihn ohne Treiber ein und macht ihn
     zum Standarddrucker, die Testseite des Benutzers kommt beim Drucker an (PDF im Spool),
     `drucker-entfernen` nimmt ihn wieder weg; Werkzeug und `mikos-apply` tragen nss-mdns gleich
     ein. Gefunden und behoben dabei: `{service_regtype}` gibt es in ippfind nicht; das Schema
     kommt als „=ipp“; ohne nss-mdns keine Verbindung; nach einem Fehlschlag lässt CUPS eine halbe
     Warteschlange stehen (das Werkzeug entfernt sie). Im Container lehnt `ippeveprinter` Anfragen
     über ::1 ab („Bad Host“) – mit `mdns4_minimal` tritt das nicht auf. Veröffentlicht am 11.12.
     als `mikos-desktop-studio 0.15.0.r73`, dazu `mikos-desktop r134` (Druckpakete) und
     `mikos-settings r134` (`mikos-apply`, Abschnitt Drucken). Zweig `drucker` ist in main;
     `probe-drucker` in mikos-repo war nur zum Prüfen. Beide kann Mike löschen.
   - **0.16.0 Vela – 11.12.** Mike: „in die App einbauen, dass Vela installiert werden kann“.
     Entscheidungen: eigene Seite **Vela** (nicht in der System-Seite); fehlt eine Voraussetzung,
     ist „Installieren“ gesperrt. Die Seite prüft ohne Verwalterrechte Prozessor (x86-64-v3, Liste
     aus `vela-cpu-check`), Grafik (`vulkaninfo --summary`: echte Grafikkarte mit Vulkan 1.4;
     llvmpipe zählt nicht – `vulkan-tools` ist neue Abhängigkeit von `mikos-desktop-studio`) und
     Kernel (ab 6.5); PipeWire/WirePlumber nur zur Auskunft. Was dazukäme bzw. ginge, zeigt sie
     über `pacman -Sp`/`-Rsp`. `system-aendern vela-installieren`/`vela-entfernen`: nur
     `mikos-vela`, keine Argumente, Snapshot davor, Entfernen mit `-Rs` und nicht, solange
     `vela-compositor` läuft. „Abmelden …“ öffnet den Abmelden-Dialog von Plasma. Probe echt
     (Container mit der MikOS-Paketquelle): installiert (211 Pakete im nackten Container),
     Sitzung `vela.desktop` da, zweimal installieren abgelehnt, entfernt; was danach bleibt,
     brauchen die Pakete, die die Probe mit `pacman -Sdd` installiert hat (plasma-workspace u. a.),
     nichts verwaist. Im Container sperrt die Seite richtig (keine Grafikkarte). Den Stand aus
     `/usr/share/doc/mikos-vela/STAND` zeigt sie nur außerhalb des Containers (das Arch-Abbild
     lässt `usr/share/doc` weg).
   - **0.17.0 Updates und Bootmenü – 11.12.** Mike: „zu der Update-Prüfung noch einen
     Installations-Button“, „wenn ein Kernel installiert wird, soll er auch in Limine auswählbar
     sein“, „eine Einstellung, welcher als Standard gebootet wird“. Entscheidungen: der Knopf
     aktualisiert Systempakete **und** Flatpak-Apps; **fester Kernel** statt „zuletzt gewählter“.
     Stand bei Mike (Fotos 11.12.): limine 12.11.3, limine-mkinitcpio-hook 1.41.0, alle drei Kernel
     im Bootmenü (das Eintragen klappt also), `default_entry: 2`, `remember_last_entry: yes`,
     /etc/default/limine mit `BOOT_ORDER="*, *lts, *fallback, Snapshots"` und
     `TARGET_OS_NAME="MikOS"`, keine eingetragene Prüfsumme. Umsetzung: „Jetzt aktualisieren“
     (`system-aendern aktualisieren`: `pacman -Syu`, `flatpak --system update`; die eigenen
     Flatpak-Apps ohne Verwalterrechte; Ausgabe laufend in der App, `stdbuf -oL`). Kernel-Karte
     liest limine.conf (direkt oder `bootmenue-lesen`, Polkit ohne Passwort): je Kernel „Standard“
     bzw. „fehlt im Bootmenü“ mit „Ins Bootmenü“; „Standard-Kernel“ festlegen
     (`system-aendern standard-kernel`). Geklärt in Proben mit echter FAT32-Partition (Ablauf
     „Probe“ kann jetzt mit Sonderrechten laufen): limine-entry-tool prüft, ob die ESP eine
     eingehängte FAT32-Partition ist; `limine-update` (alle Kernel, ~15 s) und
     `limine-mkinitcpio <kernel>` (~8 s) ordnen nach BOOT_ORDER; ein genannter Kernel kommt nach
     vorn, aber ein späteres Muster, das ihn auch trifft (`*lts`), holt ihn wieder nach hinten –
     deshalb fällt es weg; „*“ tut das nicht. Die Werkzeuge lassen die Einstellungen oben in
     limine.conf stehen (auch `remember_last_entry: no`) und legen selbst limine.conf.old an.
     Einträge tragen BLAKE2-Prüfsummen der Dateien – eine alte limine.conf zurückzukopieren wäre
     nach einem Neubau falsch; der Rückweg setzt deshalb BOOT_ORDER und die beiden Zeilen zurück
     und lässt `limine-update` neu schreiben. Probe echt: LTS als Standard und zurück, BORE dazu
     (Standard bleibt vorn), fehlenden Kernel eintragen, Fehlschlag von limine-mkinitcpio → alles
     wie vorher, Prüfsumme eingetragen → abgelehnt; `pacman -Syu` über das Werkzeug hebt ein
     Probe-Paket von Fassung 1 auf 2.
   - **Danach einzeln:** (5) Fenstergröße merken, (6) die neun Einstellungen als Kacheln,
     (12) Wallpaper je Bildschirm, eigener Sperrbildschirm, Diashow,
     (13) Hintergrund des Anmeldebildschirms, (14) fehlende Theme-Bestandteile per Knopf
     nachinstallieren, (15) Themes samt Dateien exportieren.
   - **Bereich „System“** (Mikes Idee vom 10.12.: Treiber prüfen, Kernel installieren,
     ungenutzte Pakete aufräumen), hinter den Punkten oben. **Lesender Teil: 0.12 (eine Seite mit
     vier Karten statt drei Seiten – solange nichts zu bedienen ist, genügt eine).** Knöpfe: 0.13
     (weiter eine Seite; die Karten tragen ihre Knöpfe selbst). `pacman-contrib` kommt seit 0.13
     als Abhängigkeit mit. Weitere Kernel (BORE, Liquorix): 0.14. Aufsetzen auf dem, was CachyOS
     mitbringt (`chwd` ist im ISO vom 10.12. enthalten, der Kernel Manager im Live-System nicht –
     für das installierte System noch nachsehen). Drei Seiten: Treiber, Kernel (nur Standard und
     LTS anbieten), Aufräumen (verwaiste Pakete, Paket-Zwischenspeicher, Snapshots), dazu der
     Update-Stand. Zuerst nur lesend, dann die Knöpfe einzeln: Aufräumen, Reserve-Kernel,
     Treiber. Regeln für jeden Eingriff: erst zeigen, dann tun; Snapshot davor; nur fest
     eingebaute Befehle über die Passwortabfrage des Systems; der laufende und der letzte Kernel
     lassen sich nicht entfernen; verwaiste Pakete nur nach Auswahl. (Seit 0.14 nicht mehr „nur
     Standard und LTS“, sondern auch BORE und Liquorix – Mike, 10.12.) Der Name „Desktop Studio“
     wird dafür zu eng – entscheiden, wenn der Bereich steht.
   - **Bewusst nicht:** Themes aus dem KDE-Store laden (können Code ausführen), eigene Seiten
     für Schriften oder Effekte, Übersetzungen (erst, wenn andere die App nutzen sollen),
     (11) Fenster-Aufteilung für den breiten Monitor – das kann KDE selbst (Mike, 10.12.).
5. **Später:** Pakete signieren; automatischer Installationstest des ISO (CachyOS hat dafür
   `testiso.sh` mit QEMU in seinem Bauablauf).

## Bekannte Eigenheiten

- Mikes Testrechner: Notebook mit Intel-Grafik, CachyOS, Limine, Btrfs; internes Display plus
  5120×1440-Monitor an einer USB-Dockingstation. Beim Start blinkt das Bild einmal kurz, wenn der
  zweite Monitor erkannt wird; zwischen Startbild und Anmeldung vergehen rund 3 Sekunden.
- Skripte hier werden vor dem Push mit Attrappen durchgespielt (pacman, sudo, Plasma-Befehle),
  weil in der Entwicklungsumgebung kein Arch läuft. Der echte Test ist der Paketbau auf GitHub
  und danach Mikes Rechner bzw. die VM.

---

## MikOS Cockpit: Fassungen 0.6 bis 0.18 (aus der README der App)

Bis zum 17.12.2026 stand dieser Abschnitt in `apps/mikos-cockpit/README.md`; er ist unverändert
hierher umgezogen, damit die README der App beschreibt, was jetzt gilt. Die App hieß damals noch
„Desktop Studio“. **Überholt ist darin unter anderem:** `chwd` und die CachyOS-Kernel (seit 0.18
Hardware-Regeln und die Kernel von Arch), Kvantum und „neun Einstellungen“ (seit 0.33 acht, ohne
Kvantum), SilentSDDM (seit 15.12.2026 eigener Anmeldebildschirm), die Karten der Seite System (seit
0.2x Unterseiten). Was die Fassungen ab 0.19 brachten, steht weiter oben und in [STAND.md](STAND.md).


Fassung 0.18 (Zweig `arch`, MikOS auf reinem Arch Linux):

- **Kernel von Arch:** Die Seite System bietet `linux` (Standard), `linux-lts` (Reserve) und
  Liquorix (`linux-lqx`, aus dessen Paketquelle) an; BORE und die CachyOS-Kernel entfallen
  (`KERNELS` in `core/src/system/mod.rs`, `kernel_package` in `helper/system-aendern`).
- **NVIDIA:** Die fertigen Module heißen bei Arch `nvidia-open` (zu `linux`) und `nvidia-open-lts`
  (zu `linux-lts`), nicht `<kernel>-nvidia-open` (`nvidia_module`). Für andere Kernel gibt es keins;
  `nvidia-open-dkms` schließt die fertigen Module aus. Liquorix mit fertigen Modulen lehnen Plan
  und Werkzeug deshalb ab.
- **Hardware-Regeln statt chwd** (`core/src/hardware.rs`, `helper/hardware-regeln`): Die
  Treiber stecken im Kernel; was darüber hinaus gebraucht wird (Firmware, Microcode, Vulkan und
  Videobeschleunigung, NVIDIA über DKMS, Ton-Firmware, Bluetooth, Broadcom-WLAN, Mobilfunk,
  Fingerabdruck, Sensoren, Thunderbolt, Gastwerkzeuge in VMs), steht als feste Regeln in einer
  Datei, die App und Werkzeug beide lesen. Erkannt wird über PCI- und USB-Geräte, geladene Module,
  Prozessor und Gehäuseart. Die Karte heißt „Hardware und Treiber“: WLAN und Bluetooth, je Regel
  „eingerichtet“ oder „fehlt: …“, „Einrichten“ (`system-aendern hardware-einrichten`), dazu
  Firmware, die der Kernel nicht laden konnte (`journalctl -k -b`). `mikos-cockpit
  --hardware-fehlt` nennt die Regeln, bei denen etwas fehlt; `mikos-apply` richtet sie damit bei
  der Installation ein. Ersetzt `treiber` (`chwd -a`) und `treiber-pakete`. Fingerabdruck: fprintd, und
  sudo nimmt ihn an (Aktion `fprint-sudo`: pam_fprintd vor den übrigen auth-Zeilen in
  /etc/pam.d/sudo, wie chwd unter CachyOS; Mike, 12.12.).

Fassung 0.17:

- **Updates installieren** (Seite System, Karte Aktualisierungen): Nach der Suche „Jetzt
  aktualisieren“ – `system-aendern aktualisieren` (`pacman -Syu`, danach `flatpak --system update`),
  dann die Flatpak-Apps des Benutzers ohne Verwalterrechte (`system::update_user_flatpaks`). Die
  Ausgabe kommt zeilenweise in die Oberfläche (`Runner::run_lines`, Standard- und Fehlerausgabe in
  einer Leitung; gelesen in einem eigenen Faden, damit ein offen gehaltener Nachkomme das Ende
  nicht aufhält). Dafür braucht der Bau Rust ab 1.87 (`std::io::pipe`).
- **Bootmenü und Standard-Kernel** (Karte Kernel): Gelesen wird limine.conf – direkt oder über
  `bootmenue-lesen` (pkexec ohne Passwort). Je Kernel „Standard“ bzw. „fehlt im Bootmenü“ mit „Ins
  Bootmenü“ (`system-aendern bootmenue-eintragen`, ruft `limine-mkinitcpio <kernel>`). „Standard-Kernel“
  (`system-aendern standard-kernel`): BOOT_ORDER in /etc/default/limine nennt den Kernel zuerst
  (Muster, die ihn auch träfen, etwa `*lts`, fallen weg – sonst setzt limine-entry-tool ihn nach
  hinten, geprüft in der Probe), `default_entry: 2`, `remember_last_entry: no`, dann
  `limine-mkinitcpio <kernel>` (etwa 10 s; ordnet ihn nach BOOT_ORDER ein) und Prüfung; sonst
  Rückweg über `limine-update`. Mike, 11.12.: fester Kernel statt „zuletzt gewählter“.

Fassung 0.16:

- **Seite Vela** (`core/src/vela.rs`, `app/src/vela.rs`, `app/qml/VelaPage.qml`). Installiert und
  entfernt die zweite Desktop-Umgebung Vela (Paket `mikos-vela` aus der MikOS-Paketquelle) über
  `system-aendern vela-installieren` bzw. `vela-entfernen` – fester Paketname, keine Argumente,
  Snapshot davor; Entfernen mit `pacman -Rs` (auch die Abhängigkeiten, die nur Vela braucht), nicht
  solange `vela-compositor` läuft. Vorher prüft die Seite die Voraussetzungen aus Velas README und
  sperrt das Installieren, solange eine fehlt (Mike, 11.12.): Prozessor x86-64-v3 (die Liste von
  `vela-cpu-check`, gelesen aus `/proc/cpuinfo`), eine echte Grafikkarte mit Vulkan 1.4
  (`vulkaninfo --summary`, Paket `vulkan-tools` neu als Abhängigkeit; llvmpipe zählt nicht),
  Kernel ab 6.5. PipeWire und WirePlumber nur zur Auskunft (kommen mit Vela). Was dazukäme bzw.
  ginge: `pacman -Sp` bzw. `pacman -Rsp` mit `--print-format`, ohne Verwalterrechte. „Abmelden …“
  öffnet den Abmelden-Dialog von Plasma (`org.kde.LogoutPrompt`). `mikos-cockpit --vela` gibt
  den Stand als Text aus.

Fassung 0.15:

- **Seite Drucker** (`core/src/printers.rs`, `app/src/printers.rs`, `app/qml/PrinterPage.qml`).
  Grundsatz (Mike, 11.12.): erst ohne Treiber, dann mit. Gelesen wird die Grundausstattung
  (`pacman -Q`, `systemctl show` für `cups.socket`, `cups.service`, `avahi-daemon.service`), die
  eingerichteten Drucker (`lpstat -v`, `lpstat -d`, `lpoptions -p`; vorübergehende Warteschlangen
  von CUPS zählen nicht), die gefundenen im Netz (`ippfind` über Avahi, je Drucker eine Zeile nach
  UUID; ohne Treiber heißt: `pdl` nennt `image/urf` oder `image/pwg-raster`, oder `URF` ist gesetzt)
  und am USB-Kabel (`/sys/bus/usb/devices`, Schnittstellenklasse 07; Protokoll 04 = IPP über USB,
  über ipp-usb). Drucker ohne Treiber richtet `system-aendern drucker-einrichten` ein
  (`lpadmin -m everywhere`, nur `dnssd://…?uuid=…`-Adressen, Name aus Buchstaben, Ziffern, `-`,
  `_`); der erste wird Standarddrucker. Für Drucker mit Treiber öffnet die Seite die
  Druckereinstellungen von KDE (`kcmshell6 kcm_printer_manager`) – sie rät keinen Treiber.
  Testseite über `lp` ohne Verwalterrechte, Entfernen über `drucker-entfernen`, „Drucken
  einrichten“ über `drucken-einrichten` (fehlende Pakete der festen Liste, Dienste ein, nss-mdns in
  `/etc/nsswitch.conf` – CUPS verbindet sich mit einem gefundenen Drucker über seinen Namen
  `….local`; ohne das schlägt das Einrichten fehl). `ippfind` liefert das Schema als „=ipp“
  (CUPS 2.4); der Platzhalter `{service_regtype}` existiert nicht.
  `mikos-cockpit --drucker` gibt den Stand als Text aus. Treiber aus dem AUR gibt es bewusst
  nicht (Mike, 11.12.).

Fassung 0.14:

- **Weitere Kernel:** Neben LTS und Standard bietet die Seite BORE (`linux-cachyos-bore`, bis 0.17)
  und Liquorix (`linux-lqx`) an (Tabelle `KERNELS` in `core/src/system/mod.rs`, Abbildung `kernel_package`
  in `helper/system-aendern`). Liquorix gibt es nur aus der Paketquelle seines Entwicklers:
  `system-aendern` trägt sie markiert am Ende von `/etc/pacman.conf` ein, holt den Schlüssel nach
  festem Fingerabdruck vom Schlüsselserver, signiert ihn lokal und lädt nur die Paketliste dieser
  Quelle (eigene kurze pacman-Konfiguration, kein `-Sy` für alle). Mit dem Kernel gehen Quelle und
  Schlüssel wieder (`liquorix-entfernen`). Bei NVIDIA mit Modul-Paketen statt DKMS gibt es zu
  linux-lqx kein Modul – dann lehnen Plan und Werkzeug ab.

Fassung 0.13:

- **System mit Knöpfen.** Zwei Werkzeuge in `helper/`, installiert unter `/usr/lib/mikos-cockpit`
  und über pkexec aufgerufen: `snapshots-lesen` (nur `snapper list`; Polkit erlaubt es dem
  angemeldeten Benutzer ohne Passwort) und `system-aendern` (Passwort eines Verwalters): verwaiste
  Pakete nach Auswahl entfernen, Zwischenspeicher aufräumen (`paccache -rk3`, `-ruk0`),
  `paccache.timer` an/aus, Standard- oder LTS-Kernel installieren und entfernen (nie den laufenden,
  nie den letzten; Kopfdateien und NVIDIA-Modul wie beim vorhandenen Kernel), Treiber einrichten
  (`chwd -a`) oder fehlende Grafikpakete installieren. Jeder Knopf zeigt erst einen Plan
  (`system::plan`), dann führt `system::apply` ihn aus. Vor Paketvorgängen legt snap-pac einen
  Snapshot an; fehlt snap-pac, legt das Werkzeug selbst einen an – ohne Snapshot ändert es keine
  Pakete. Die Regeln prüft das Werkzeug selbst noch einmal. `pacman-contrib` und `polkit` sind
  jetzt Abhängigkeiten. Für Tests nennen die Vorgaben einen anderen Ordner (`SYSTEM_TOOL_DIR`).

Fassung 0.12:

- **System** (`core/src/system/` – `mod.rs` liest, `boot.rs` Bootmenü, `plan.rs` Eingriffe, `version.rs` Fassungen; `app/src/system.rs`; `qml/SystemPage.qml` mit den Teilen `qml/System*.qml` und Bausteinen `qml/Sys*.qml`) – nur lesend, vier
  Karten: **Aktualisierungen** (letzte vollständige aus `/var/log/pacman.log`; auf Knopfdruck
  `checkupdates` aus pacman-contrib, im Hintergrund), **Kernel** (`/usr/lib/modules/*/pkgbase`,
  Fassungen aus `pacman -Q`, der laufende aus `/proc/sys/kernel/osrelease`; „Neustart nötig“,
  wenn der laufende nicht mehr installiert ist; Hinweis, wenn kein LTS-Kernel als Reserve da ist),
  **Grafik und Treiber** (PCI-Geräte aus `/sys/bus/pci/devices`, Namen aus `hwdata/pci.ids`,
  Treiber im Kernel, die wichtigsten Pakete des passenden chwd-Profils, eingerichtete Profile aus
  `/var/lib/chwd/local`; Geräte ohne Treiber; bei NVIDIA fehlende Kernel-Module),
  **Aufräumen** (verwaiste Pakete `pacman -Qdtq` mit Größe, Paket-Zwischenspeicher mit dem, was
  `paccache -rk3` und `-ruk0` frei machen würden – Fassungen verglichen wie `vercmp` –,
  `paccache.timer`, Snapshots über `snapper --jsonout list`, wenn der Benutzer sie lesen darf).
  `mikos-cockpit --system` gibt dasselbe als Text aus. `MIKOS_COCKPIT_SYSTEM_ROOT` legt die
  gelesenen Dateien für Tests unter einen anderen Ordner (`testdata/system-beispiel.sh`).
- **Durchsicht und Sicherheit** – siehe [SICHERHEIT.md](SICHERHEIT.md).

Fassung 0.11:

- **Anmeldebildschirm** (Wallpaper-Seite, `core/src/login.rs`) – nur über das Werkzeug von
  `mikos-sddm` (`/usr/lib/mikos/sddm-hintergrund`, Aufruf `pkexec … setzen BILD` bzw.
  `zuruecksetzen`, Polkit-Regel `org.mikos.sddm-hintergrund`). Das Werkzeug kopiert das Bild nach
  `/var/lib/mikos-sddm` und trägt es in `configs/mikos.conf.user` im Theme-Ordner ein (SDDM liest
  zur Theme-Konfiguration eine gleichnamige `.user`-Datei); der Fork von SilentSDDM lädt dafür
  Hintergründe mit absolutem Pfad. Angeboten wird das nur, wenn die Vorgaben es erlauben
  (`SDDM_BACKGROUND_CHANGE="tool"`) und das Werkzeug da ist.

Fassung 0.10:

- **Fehlendes nachinstallieren** (Theme- und Profil-Seite, `core/src/packages.rs`) – zu jedem
  fehlenden Bestandteil das Paket: erst eine kleine Liste sicher bekannter (MikOS, KDE, Papirus,
  Adwaita), dann die Dateiliste der Paketquellen (`pacman -Fqx`, gibt es nach `pacman -Fy`).
  Installiert wird mit `pkexec /usr/bin/pacman -S --needed --noconfirm --noprogressbar <Pakete>`;
  Paketnamen werden geprüft, nichts davon kommt aus Benutzereingaben.
- **Themes samt Dateien** (`core/src/bundle.rs`) – Archiv mit `theme.json` und den Bestandteilen
  unter `share/…` (bis 0.32 auch `config/Kvantum/…`); kein Globales Design (QML), keine Programmteile.
  Verknüpfungen, die aus ihrem Bestandteil hinauszeigen, werden beim Export durch ihren Inhalt
  ersetzt. Der Import prüft das Verzeichnis des Archivs (nur Dateien, Ordner und Verknüpfungen
  innerhalb ihres Bestandteils, nur die erlaubten Orte, höchstens 1 GB / 200 000 Einträge),
  entpackt in einen leeren Ordner, prüft noch einmal und richtet dann unter `~/.local/share`
  ein, ohne Vorhandenes zu ersetzen.

Fassung 0.9:

- **Wallpaper je Bildschirm** – „nur auf <Bildschirm>“ setzt das Bild über die Skript-Schnittstelle
  von Plasma nur auf den Arbeitsflächen dieses Bildschirms. Zugeordnet wird über die Lage (linke
  obere Ecke in logischen Pixeln: bei Qt `virtualX/virtualY`, bei Plasma `screenGeometry()`),
  weil die Nummern, unter denen Plasma Bildschirme führt, der Oberfläche nicht bekannt sind.
- **Sperrbildschirm** – die Seite nennt, was auf Desktop und Sperrbildschirm zu sehen ist, und
  markiert das Bild des Sperrbildschirms.
- **Diashow** – Modul `org.kde.slideshow` mit `SlidePaths` und `SlideInterval` (10 s bis 7 Tage),
  für Desktop (alle Bildschirme oder einen) und Sperrbildschirm (`kscreenlockerrc`). „Rückgängig“
  und Profile halten auch die Diashow fest. Am Sperrbildschirm schreibt die App nur die Werte, die
  sich ändern.

Fassung 0.8:

- **Einstellungen als Kacheln** (Übersicht) – die Einstellungen (seit 0.33 acht, ohne Kvantum) mit kleiner Zeichnung aus
  den installierten Dateien (`core/src/sketch.rs`): Vorschaubild des Globalen Designs; Farben des
  Farbschemas, eines Plasma-Stils mit eigener `colors`-Datei und eines GTK-Themes (`@define-color theme_…` in
  `gtk.css`); vier Symbole aus dem Icon-Theme. Was sich nicht ablesen lässt, zeichnet die
  Oberfläche in den Farben des Farbschemas.
- **Fenstergröße** – Breite, Höhe und „maximiert“ in `~/.config/mikos-cockpitrc` (`[Fenster]`).

Fassung 0.7:

- **Profile** (eigene Seite) – der ganze Desktop unter einem Namen: die neun Einstellungen des
  Themes, die Akzentfarbe, der Hintergrund von Desktop und Sperrbildschirm (`kscreenlockerrc`)
  und Kopien der beiden Leisten-Dateien von Plasma (darin auch Widgets und Desktop-Hintergrund).
  Abgelegt unter `~/.local/share/mikos-cockpit/profiles/<Name>/` (`profil.json` und die Kopien).
  Anwenden in dieser Reihenfolge: helle oder dunkle Darstellung von MikOS, wenn das Farbschema
  des Profils eine davon ist (sie zieht GTK 4, Flatpak und `gsettings` mit); die übrigen
  Einstellungen einzeln, was schon stimmt oder nicht installiert ist, wird übergangen; die
  Akzentfarbe (setzen oder zurücknehmen); der Sperrbildschirm; zuletzt Leisten und Hintergrund
  – dazu wird die Arbeitsfläche angehalten, die Dateien zurückgeschrieben und wieder gestartet,
  aber nur, wenn sie sich unterscheiden. Vorher wird der jetzige Stand als Profil
  `vor-dem-letzten-wechsel` festgehalten („Rückgängig“), dazu wie bei jedem Wechsel eine
  Sicherung der Leisten und der Stand vor dem letzten Theme-Wechsel. Profile lassen sich
  überschreiben und löschen; ihre Bilder überstehen das Aufräumen alter Zuschnitte.
- **Eigene Layouts** (Layout-Seite) – die jetzige Anordnung unter einem Namen sichern
  (`~/.local/share/mikos-cockpit/layouts/<Name>/`, Kopien der beiden Leisten-Dateien). Beim
  Anwenden wird vorher gesichert wie bei jeder Vorlage; der Desktop-Hintergrund bleibt: Modul und
  Einstellungen des Hintergrunds werden je Arbeitsfläche (Bildschirm und Aktivität) aus der
  laufenden Datei in die gesicherte übernommen, bevor sie zurückgeschrieben wird.
- **Rückgängig überall** – Wallpaper: vor dem Setzen wird der Hintergrund je Arbeitsfläche
  (Modul und Bild) und der Sperrbildschirm festgehalten
  (`~/.local/share/mikos-cockpit/wallpaper-vorher.json`); „Rückgängig“ trägt ihn über die
  Skript-Schnittstelle von Plasma und `kwriteconfig6` wieder ein. Theme: „Rückgängig“ wendet
  den Stand vor dem letzten Wechsel an. Layout und Profile: wie oben.
- **Hell/Dunkel beim Anwenden** – Ist das Farbschema eines eigenen Themes oder Profils eine der
  beiden Darstellungen von MikOS und gilt gerade die andere, läuft zuerst der Schalter Hell/Dunkel
  (samt GTK 4, Flatpak und `gsettings`); so führt auch „Rückgängig“ nach „Hell“ ganz zurück.

Fassung 0.6 (Stand 0.6.1):

- **Hell oder dunkel** (Theme-Seite) – schaltet zwischen den beiden Darstellungen von MikOS um:
  Farbschema, Plasma-Stil, Icons und GTK nach den `LIGHT_`-Werten der Vorgaben
  (docs/VORGABEN.md); Globales Design, Anwendungsstil, Mauszeiger, Fensterrahmen, Wallpaper und
  Leisten bleiben. Vorher wird geprüft, ob alle Teile installiert sind. Mitgezogen werden die
  Kopien, die `mikos-look` für GTK-4- und Flatpak-Programme anlegt: `~/.config/gtk-4.0` (nur wenn
  dort keine eigene `gtk.css` liegt), `~/.themes/<GTK-Theme>` und die Flatpak-Vorgabe
  `GTK_THEME` (nur wenn es Flatpak gibt), dazu `gsettings` (`color-scheme`, `gtk-theme`,
  `icon-theme`). Die Übersicht vergleicht in der
  hellen Darstellung mit deren Vorgaben; die Vorgabe der Akzentfarbe ist dort `LIGHT_ACCENT_COLOR`.

- **Akzentfarbe** (Theme-Seite) – die Farbe für Auswahl, Markierungen und Knöpfe, unabhängig vom
  Theme: die Farbe der Vorgaben (`ACCENT_COLOR`), Vorschläge aus der Nord-Palette oder eine
  beliebige. Plasma rechnet sie ins Farbschema ein (`plasma-apply-colorscheme --accent-color`);
  damit sie einen Wechsel des Schemas übersteht, steht sie in `kdeglobals`
  (`[General] AccentColor`). Qt-Programme zeichnet auf MikOS Breeze, das dem Farbschema folgt.
  (Bis 0.32 entstand zusätzlich ein Kvantum-Theme in dieser Farbe; seit 0.33 kennt die App Kvantum
  nicht mehr.) GTK-Programme und die Ordner-Icons haben ihre Farbe fest
  eingebaut und bleiben, wie sie sind. Zurücknehmen löscht den Eintrag in `kdeglobals`, rechnet
  die Farbe der Vorgaben wieder ein.

- **Allgemein** – Kommt das Fenster wieder nach vorn, lesen Übersicht und offene Seite den Stand
  des Systems neu ein. Läuft die App nicht in einer Plasma-Sitzung (`$XDG_CURRENT_DESKTOP` nennt
  kein `KDE`), steht oben ein Hinweis. Die Info-Seite legt auf Knopfdruck einen Bericht für die
  Fehlersuche in die Zwischenablage (`mikos-cockpit --report` gibt denselben Text aus): Fassung,
  Sitzung, erkannte Leisten, Übersicht – ohne Pfade aus dem Benutzerordner.

- **Übersicht** – der Desktop auf einen Blick. Oben ein gezeichnetes Bild des jetzigen Stands:
  das eingestellte Wallpaper, die Leisten, wie sie in Plasmas Dateien stehen
  (`plasma-org.kde.plasma.desktop-appletsrc`, `plasmashellrc`), und ein Fenster in den Farben des
  Farbschemas; daneben der Vergleich mit den Vorgaben von MikOS (`/usr/share/mikos/defaults.conf`)
  in Worten. Drei Kacheln führen zu Wallpaper, Layout und Theme. Was von den Vorgaben abweicht,
  steht einzeln da und lässt sich einzeln zurücksetzen („Vorgabe übernehmen“, über dieselben
  Werkzeuge wie die Theme-Seite); die ganze Liste der acht Einstellungen (Globales Design,
  Farbschema, Plasma-Stil, Anwendungsstil, GTK, Icons, Mauszeiger, Fensterdekoration)
  klappt auf Wunsch auf. „Als Theme sichern“ und „Zurück zur MikOS-Vorgabe“ sind dieselben
  Vorgänge wie auf der Theme-Seite. Der Name in der Layout-Kachel ergibt sich aus der Form der
  Leisten, nicht aus ihrem Inhalt.
- **Wallpaper** – Auswahl aus den installierten Wallpaper-Paketen und Hintergrundbildern oder ein
  eigenes Bild. Einzelbilder werden für den gewählten Bildschirm zugeschnitten; die Lage des
  Ausschnitts lässt sich mit Vorschau verschieben. Gesetzt wird als Desktop-Hintergrund und
  Sperrbildschirm, über die Wege, die Plasma dafür vorsieht (`plasma-apply-wallpaperimage`,
  `kwriteconfig6`) und ohne Systemrechte. Zuschnitte liegen unter
  `~/.local/share/wallpapers/mikos-cockpit`; das Original bleibt unverändert.
  Auf MikOS steht das Standard-Wallpaper an erster Stelle. Den Anmeldebildschirm ändert die App
  nur über das Werkzeug von `mikos-sddm` (siehe 0.11) – anders als die Python-Fassung, die
  SilentSDDM selbst umgestellt hat.
  Fehlt das Paket `archlinux-wallpaper` mit den dunklen Hintergründen, die zum Design passen,
  bietet die Seite an, es zu installieren: ein fester Aufruf `pkexec /usr/bin/pacman -S --needed
  --noconfirm --noprogressbar archlinux-wallpaper`, das Passwort fragt das System ab. Systemrechte
  braucht MikOS Cockpit nur hier, beim Nachinstallieren fehlender Theme-Teile (0.10), für den
  Anmeldebildschirm (0.11) und für die Knöpfe der System-Seite (0.13) – alle in
  [SICHERHEIT.md](SICHERHEIT.md).
- **Layout** – fünf Anordnungen der Leisten zur Wahl, jede mit schematischer Vorschau: Fokus,
  COSMIC-Stil, Deepin-Stil, Klassisch (Vorlagen in `core/layouts/`, übernommen aus der
  Python-Fassung) und auf MikOS der Auslieferungszustand. Angewendet wird über die
  Skript-Schnittstelle von Plasma (`busctl … evaluateScript`); der Starter bekommt das Symbol aus
  den MikOS-Vorgaben. Vor jedem Wechsel werden Plasmas Leisten-Dateien gesichert
  (`~/.local/share/mikos-cockpit/layout-backups`, höchstens zehn); „Rückgängig“ spielt die
  jüngste Sicherung zurück und verbraucht sie. „MikOS-Standard“ ist keine Kopie des Layouts,
  sondern ruft den Befehl aus den Vorgaben (`LAYOUT_COMMAND`).
  Die Karte des eingerichteten Layouts ist als „aktiv“ markiert. Erkannt wird es an der Form der
  Leisten; haben zwei Vorlagen dieselbe Form (MikOS-Standard und Klassisch), entscheidet, welche
  zuletzt hier angewendet wurde (Merkzettel `~/.local/share/mikos-cockpit/layout-applied`).
- **Theme** – das Aussehen als Ganzes (dieselben neun Einstellungen wie in der Übersicht). Drei
  Abschnitte: das Design von MikOS (angewendet mit dem Befehl aus den Vorgaben, `APPLY_COMMAND`),
  eigene Themes und die installierten Global Themes von Plasma (`plasma-apply-lookandfeel`).
  Eigene Themes sind kleine JSON-Dateien unter `~/.local/share/mikos-cockpit/themes`, die die
  Bestandteile beim Namen nennen; sie lassen sich sichern, exportieren, importieren und löschen.
  Beim Anwenden wird jede Einstellung über ihr Werkzeug gesetzt (`plasma-apply-colorscheme`,
  `plasma-apply-desktoptheme`, `plasma-apply-cursortheme`, `plasma-changeicons`, `kwriteconfig6`,
  der GTK-Dienst von KDE); was nicht installiert ist, wird übersprungen. Vor jedem Anwenden wird
  der jetzige Stand als „Stand vor dem letzten Wechsel“ festgehalten. Karten zeigen das
  Vorschaubild des Designs oder eine Zeichnung aus den Farben des Farbschemas.
- **Info** – Fassung der App, Lizenz, Verweise (die Info-Seite von Kirigami).
