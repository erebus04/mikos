# shellcheck shell=bash disable=SC2034,SC2154,SC2168
# Prüfung im Paketbau von MikOS Cockpit: Ergebnis des Selbsttests: Software, System, Drucker, Vela, Updates, Installieren; Zahl der Aufrufe.
# Eingelesen von check() im PKGBUILD, in der Reihenfolge der Nummern und in derselben Funktion: Variablen (local)
# gelten in den folgenden Teilen weiter; „return 1“ bricht den Bau ab.

  # Reiter Software: App-Daten gelesen, Suche nach Aufgabe, Plan für die erste freie Empfehlung
  grep -qxF 'Selbsttest Software: 5 Apps, 5 empfohlen, 3 installiert; Arch-Daten: ja, Flathub: nein; Suche „videoschnitt“: Kdenlive; Plan: VLC media player installieren?' "$out" \
    || { grep 'Selbsttest Software' "$out"; echo "mikos-cockpit: Der Reiter Software im Selbsttest sieht nicht aus wie erwartet." >&2; return 1; }
  # Eine Flatpak-Datei (seit 0.47): angesehen ohne zu installieren, die Rückfrage nennt Rechte und Updates; das Werkzeug
  # bekommt Pfad, Prüfsumme und Kennung (pkexec ist eine Attrappe)
  local flatdatei="$_app/testdata/flatpak/probe.flatpak" flatsumme
  flatsumme=$(sha256sum "$flatdatei" | cut -d' ' -f1)
  grep -qxF 'Selbsttest Flatpak-Datei: Probe-Anwendung installieren? org.mikos.Probe 1.0; Rechte: warn Liest und ändert deinen ganzen persönlichen Ordner, ok Liest: Downloads, ok Internet und lokales Netz, ok Ton und Mikrofon; Keine Updates: Die Datei nennt keine Quelle. Eine neuere Fassung installierst du wieder aus einer Datei.' "$out" \
    && grep -qxF 'Selbsttest Flatpak-Datei installieren: geklappt – Probe-Anwendung ist installiert.' "$out" \
    && grep -qxF 'Selbsttest Windows-Programm: windows VLC: VLC media player' "$out" \
    && grep -qxF "pkexec $srcdir/werkzeuge/system-aendern software-datei $flatdatei $flatsumme org.mikos.Probe" "$calls" \
    || { grep 'Selbsttest Flatpak\|Selbsttest Windows' "$out"; grep 'software-datei' "$calls"; echo "mikos-cockpit: Die Flatpak-Datei im Selbsttest hat nicht geklappt." >&2; return 1; }
  # Die System-Seite: gelesen hat sie, die Suche nach Updates fand die zwei Pakete und das Flatpak der Attrappen
  grep -qF 'Selbsttest System: 2 Kernel, 1 Grafikkarte(n) (AMD/amdgpu), 2 verwaiste Pakete, Snapshots: ok' "$out" \
    && grep -qF 'Selbsttest Rückfragen: zwischenspeicher: Paket-Zwischenspeicher aufräumen? | timer an: Wöchentlich aufräumen einschalten? | kernel-installieren lts: linux-lts ist schon installiert. | kernel-installieren lqx: Liquorix-Kernel installieren? | kernel-entfernen lts: linux-lts entfernen? | kernel-entfernen standard: linux läuft gerade und bleibt. | liquorix-entfernen: Die Paketquelle von Liquorix ist nicht eingetragen. | hardware-einrichten: Hardware einrichten (2 Punkte)? | standard-kernel lts: linux-lts als Standard-Kernel? | bootmenue-eintragen lts: linux-lts steht schon im Bootmenü. | aktualisieren mesa: System aktualisieren?' "$out" \
    && grep -qxF 'Selbsttest Ändern: geklappt – Entfernt: python-alt.' "$out" \
    && grep -qxF "pkexec $srcdir/werkzeuge/system-aendern verwaiste python-alt" "$calls" \
    && grep -qxF 'Selbsttest Updates: 4 Updates stehen aus: 3 Pakete, 1 Flatpak.' "$out" \
    && grep -qxF 'checkupdates ' "$calls" \
    && grep -qxF 'flatpak remote-ls --updates --system --columns=application,name,version' "$calls" \
    && grep -qxF 'flatpak remote-ls --updates --user --columns=application,name,version' "$calls" \
    || { cat "$out"; echo "mikos-cockpit: Die System-Seite im Selbsttest hat nicht geklappt." >&2; return 1; }
  # Bootmenü: gelesen; LTS als Standard-Kernel festgelegt (pkexec ist eine Attrappe)
  grep -qxF 'Selbsttest Bootmenü: MikOS: linux, linux-lts; ohne Wahl: zuletzt gewählter; festlegbar: ja' "$out" \
    && grep -qF 'Selbsttest Standard-Rückfrage: linux-lts als Standard-Kernel? / • Limine startet ohne Wahl nach 5 Sekunden: linux-lts / • bisher: der zuletzt gewählte Eintrag – das Bootmenü merkt sich die Wahl danach nicht mehr / • Reihenfolge im Bootmenü danach: linux-lts, linux / ' "$out" \
    && grep -qxF 'Selbsttest Standard-Kernel: geklappt – linux-lts startet jetzt ohne Wahl.' "$out" \
    && grep -qxF "pkexec $srcdir/werkzeuge/system-aendern standard-kernel lts" "$calls" \
    || { cat "$out" "$calls"; echo "mikos-cockpit: Das Bootmenü im Selbsttest hat nicht geklappt." >&2; return 1; }
  # Reiter Snapshots (seit 0.30): Liste aus snapper, Einträge aus dem Bootmenü, die drei Rückfragen
  grep -qxF 'Selbsttest Snapshots: 4 in der Liste, jüngster 58 (Paketvorgang, im Bootmenü); gestartet aus: normal | anlegen: Snapshot anlegen? [2] | ohne Text: Bitte eine kurze Beschreibung eingeben – daran erkennst du den Snapshot später wieder. | löschen: 2 Snapshots löschen? [2] | aufräumen: Snapshots jetzt aufräumen? [2]' "$out" \
    || { grep -F 'Selbsttest Snapshots' "$out" || cat "$out"; echo "mikos-cockpit: Der Reiter Snapshots zeigt nicht, was er soll." >&2; return 1; }
  # Die Drucker-Seite: gelesen, Rückfragen, den Brother ohne Treiber eingerichtet (pkexec ist eine
  # Attrappe), eine Testseite an den Standarddrucker geschickt
  local brother='dnssd://Brother%20MFC-L8690CDW%20series._ipp._tcp.local/?uuid=e3248000-80ce-11db-8000-30055c773bcf'
  grep -qxF 'Selbsttest Drucker: Druckdienst bereit, Suche an, einzurichten: nein, eingerichtet: Buero_Laser (Standard) mit Treiber, HP_DeskJet_2700 ohne Treiber, gefunden: Brother MFC-L8690CDW series [Netzwerk, ohne Treiber], HP DeskJet 2700 series [USB, eingerichtet], Kyocera FS-1020D [Netzwerk, Treiber nötig], Samsung Electronics Co., Ltd. ML-2160 Series [USB, Treiber nötig]' "$out" \
    && grep -qxF 'Selbsttest Drucker-Rückfragen: drucken-einrichten: Drucken ist schon eingerichtet. | drucker-einrichten Brother MFC-L8690CDW series: Brother MFC-L8690CDW series einrichten? | drucker-einrichten HP DeskJet 2700 series: HP DeskJet 2700 series ist schon eingerichtet als „HP_DeskJet_2700“. | drucker-einrichten Kyocera FS-1020D: Kyocera FS-1020D: Braucht einen Treiber – in den Druckereinstellungen einrichten. | drucker-einrichten Samsung Electronics Co., Ltd. ML-2160 Series: Samsung Electronics Co., Ltd. ML-2160 Series: Braucht einen Treiber – in den Druckereinstellungen einrichten. | drucker-entfernen Buero_Laser: Drucker „Buero_Laser“ entfernen? | drucker-entfernen HP_DeskJet_2700: Drucker „HP_DeskJet_2700“ entfernen?' "$out" \
    && grep -qF 'Selbsttest Drucker-Rückfrage: Brother MFC-L8690CDW series einrichten? / • Name: Brother_MFC-L8690CDW_series / • Verbindung: Netzwerk (BRW105BAD2B1A3C.local) / ' "$out" \
    && grep -qxF 'Selbsttest Drucker einrichten: geklappt – Brother MFC-L8690CDW series ist eingerichtet als „Brother_MFC-L8690CDW_series“.' "$out" \
    && grep -qxF "pkexec $srcdir/werkzeuge/system-aendern drucker-einrichten $brother Brother_MFC-L8690CDW_series" "$calls" \
    && grep -qxF 'Selbsttest Testseite: geklappt – Testseite an „Buero_Laser“ geschickt (Auftrag Buero_Laser-7).' "$out" \
    || { cat "$out" "$calls"; echo "mikos-cockpit: Die Drucker-Seite im Selbsttest hat nicht geklappt." >&2; return 1; }
  # Die Vela-Seite: gelesen, Rückfragen, Vela installiert (pkexec ist eine Attrappe)
  grep -qxF 'Selbsttest Vela: installiert: nein, Paketquelle: 0.3.0.r20261211.1238.g27a4f2f.qt6.12.1.m10-1, Prozessor: ja, Grafik: ja, Kernel: ja, installierbar: ja (3 Pakete)' "$out" \
    && grep -qxF 'Selbsttest Vela-Rückfragen: vela-installieren: Vela installieren? | vela-entfernen: Vela ist nicht installiert.' "$out" \
    && grep -qF 'Selbsttest Vela-Rückfrage: Vela installieren? / • mikos-vela 0.3.0.r20261211.1238.g27a4f2f.qt6.12.1.m10-1 aus der MikOS-Paketquelle (Installationsgröße 38,20 MiB) / • dazu 2 Pakete: wlroots0.20, xdg-desktop-portal-wlr / • Herunterzuladen: 10,9 MiB / ' "$out" \
    && grep -qxF 'Selbsttest Vela ändern: geklappt – Vela ist installiert. Zum Ausprobieren abmelden und im Anmeldebildschirm die Sitzung „Vela“ wählen.' "$out" \
    && grep -qxF "pkexec $srcdir/werkzeuge/system-aendern vela-installieren" "$calls" \
    || { cat "$out" "$calls"; echo "mikos-cockpit: Die Vela-Seite im Selbsttest hat nicht geklappt." >&2; return 1; }
  # (Seit 0.33 ohne Kvantum: einer weniger beim Anwenden des Themes.)
  # 16 Aufrufe für Übersicht, Wallpaper, Layout und Theme, 8 für die helle Darstellung, 1 für das
  # Zurücknehmen des Wallpapers, 4 für die Diashow, 3 für das eigene Layout, 1 für das Nachinstallieren,
  # 16 für das Profil und 3 für dessen Rücknahme, 2 für den Anmeldebildschirm, 3 für die Suche nach Updates
  # (checkupdates und seit 0.35.3 zwei Abfragen bei Flatpak: für alle Benutzer, nur für diesen),
  # 1 für das Entfernen eines verwaisten Pakets, 1 für den Standard-Kernel, 1 für das Einrichten eines
  # Druckers, 1 für Vela, 1 für die installierten Flatpak-Apps (Reiter Software, nur lesend), 3 für die Flatpak-Datei
  # (beim Ansehen und nach dem Installieren lesen, dazwischen pkexec)
  # Was ist neu: ungelesen ist der Eintrag der laufenden Fassung; das Update bringt 99.0.0 (nicht 100.0.0); von
  # Arch Linux die eine Meldung mit Verweis auf archlinux.org; der Verlauf aus dem Protokoll von pacman; nach
  # „Gelesen“ ist nichts mehr ungelesen, und der Merkzettel nennt die laufende Fassung.
  local version_app
  version_app=$(sed -nE '/^\[workspace\.package\]/,/^\[/ s/^version[[:space:]]*=[[:space:]]*"([0-9]+(\.[0-9]+)+)".*/\1/p' "$_app/Cargo.toml" | head -n 1)
  grep -qxF "Selbsttest Neuigkeiten: ungelesen $version_app; das Update bringt 99.0.0 (2 Punkte); Arch Linux: Probe: manual intervention & more <https://archlinux.org/news/probe-meldung/>; Verlauf: 1 (Update, 3 aktualisiert, 3 genannt)" "$out" \
    && grep -qxF 'Selbsttest Neuigkeiten gelesen: noch ungelesen 0' "$out" \
    && grep -qF -- '-- https://archlinux.org/feeds/news/' "$calls" \
    && [[ $(grep '^curl ' "$calls" | grep -vc 'api\.github\.com\|fundstuecke-stand') == 3 ]] \
    && [[ $(cat "$srcdir/home/.local/share/mikos-cockpit/neuigkeiten-gelesen") == "$version_app" ]] \
    || { grep 'Selbsttest Neuigkeiten' "$out"; grep '^curl ' "$calls"; echo "mikos-cockpit: „Was ist neu“ im Selbsttest sieht nicht aus wie erwartet." >&2; return 1; }
  # Update-Ampel: Gelb mit den drei Zeilen dazu (neuer als geprüft, eines wie geprüft, eines außerhalb der Probe)
  grep -qF 'Selbsttest Ampel: gelb; Gelb – die letzte Probe hat bestanden, aber 1 anstehendes Paket weicht vom geprüften Stand ab. | Neuer als geprüft – Arch Linux hat seit der Probe nachgelegt: firefox 146.0.1-1 (geprüft: 146.0-1). | 1 Paket steht in genau der geprüften Fassung an. | 1 Paket gehört nicht zur Probe (mikos-cockpit) – dazu sagt die Ampel nichts. | ' "$out" \
    && grep -qF -- '-- https://raw.githubusercontent.com/erebus04/mikos-repo/ampel/stand.json' "$calls" \
    || { grep 'Selbsttest Ampel' "$out"; echo "mikos-cockpit: Die Update-Ampel im Selbsttest sieht nicht aus wie erwartet." >&2; return 1; }
  # Nacharbeiten (seit 0.40): zwei abgelegte Einstellungsdateien (die Liste der Spiegelserver ist geschützt und lässt
  # sich nur verwerfen), der Vergleich Zeile für Zeile, und der Neustart-Hinweis für das Update seit dem Start.
  grep -qxF 'Selbsttest Nacharbeiten: 2 abgelegt (beispiel.conf.pacnew, mirrorlist.pacnew geschützt); Neustart: Mesa (Grafik), Plasma; Dienste: ; Vergleich:   name=probe / - farbe=blau / + farbe=rot; Neue Vorlage übernehmen? – Neue Vorlage verwerfen?, abgelehnt – Neue Vorlage verwerfen?' "$out" \
    || { grep 'Selbsttest Nacharbeiten' "$out"; echo "mikos-cockpit: Die Nacharbeiten im Selbsttest sehen nicht aus wie erwartet." >&2; return 1; }
  # Zustand, Start-Einstellungen und Ruhezustand (seit 0.41): eine Platte ohne Befund, ein gescheiterter Dienst (ein
  # Hinweis), Kup eingerichtet, aber ohne Lauf; Prüflauf und Ruhezustand lassen sich einrichten (die Rückfragen
  # kommen); Wartezeit 5 Sekunden, 5 Snapshots im Bootmenü, die Firmware kann „in die Einstellungen starten“.
  grep -qxF 'Selbsttest Zustand: 1 Hinweis (warn); Platten: Samsung SSD 870 ok; Dienste: probe-dienst.service; Sicherung: warn; Hinweise: 1 – Ein Dienst ist gescheitert: probe-dienst.service.; Prüflauf: Dateisystem monatlich prüfen? / Dateisystem jetzt prüfen?; Ruhezustand: aus – Ruhezustand einrichten?; Start: 5 s, 5 Snapshots, UEFI ja – Wartezeit im Bootmenü auf 10 Sekunden setzen? / Höchstens 8 Snapshots im Bootmenü? / Jetzt neu starten und die Firmware-Einstellungen (UEFI) öffnen?' "$out" \
    || { grep 'Selbsttest Zustand' "$out"; echo "mikos-cockpit: Zustand, Start-Einstellungen oder Ruhezustand im Selbsttest sehen nicht aus wie erwartet." >&2; return 1; }
  # Installieren: Die Seite liest die Platten vom Installer (eine passt, eine ist zu klein; seit 0.44 über sudo),
  # prüft, ob der Rechner bereit ist, kennt seine 14 Schritte, die 8 Gruppen der Programme und beanstandet leere
  # Angaben. Mit ausgefüllten Angaben startet sie ihn über sudo von seinem festen Pfad; die Datei mit den Antworten
  # ist nur für den Benutzer lesbar (600), enthält das Passwort unverändert (es endet auf „=“) und ist nach dem Lauf
  # gelöscht. Seit 0.44 nennt sie eine Schlüsseldatei im Laufzeitordner: Den Schlüssel, den die Attrappe dort ablegt,
  # zeigt die Seite (mit QR-Code), und die Datei ist danach weg.
  grep -qxF 'Selbsttest Installieren: 2 Platten (/dev/nvme0n1 476,9 GiB, /dev/sda 14,9 GiB zu klein), 14 Schritte, UEFI ja, Prüfung: ok uefi, hinweis strom, Programme: 8 Gruppen, leere Angaben: disk hostname user password confirmed' "$out" \
    && grep -qxF 'Selbsttest Installieren, Lauf: geklappt – MikOS ist installiert. Das Medium entfernen und neu starten. | Schritt 13 | letzte Zeile: MikOS ist auf /dev/nvme0n1 installiert. | Schlüssel: cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv mit QR-Code' "$out" \
    && grep -qxF "sudo -n $sysdemo/root/usr/local/bin/mikos-installieren --platten" "$calls" \
    && grep -qE "^sudo -n systemd-inhibit --what=idle:sleep:handle-lid-switch --who=MikOS --why=Installation läuft $sysdemo/root/usr/local/bin/mikos-installieren --antworten $srcdir/run/mikos-cockpit-installieren-[0-9]+-[0-9]+\.antworten\$" "$calls" \
    && [[ $(cat "$sysdemo/antworten-rechte.txt") == 600 ]] \
    && [[ $(grep -v '^SCHLUESSELDATEI=' "$sysdemo/antworten-gesehen.txt") == $'ZIEL=/dev/nvme0n1\nMODUS=ganz\nRECHNER=probe-pc\nBENUTZER=anna\nNAME=Anna Beispiel\nPASSWORT=geheim=\nTASTATUR=de-nodeadkeys\nZEITZONE=Europe/Berlin\nVERSCHLUESSELN=j\nPLATTENKENNWORT=lang genug 1!\nWIEDERHERSTELLUNG=j\nLOESCHEN=JA' ]] \
    && grep -qE "^SCHLUESSELDATEI=$srcdir/run/mikos-cockpit-schluessel-[0-9]+-[0-9]+\$" "$sysdemo/antworten-gesehen.txt" \
    && [[ -z $(compgen -G "$srcdir/run/mikos-cockpit-installieren-*" || true) ]] \
    && [[ -z $(compgen -G "$srcdir/run/mikos-cockpit-schluessel-*" || true) ]] \
    || { grep 'Selbsttest Installieren' "$out"; grep '^sudo ' "$calls"; cat "$sysdemo/antworten-gesehen.txt" 2> /dev/null; ls "$srcdir/run";
         echo "mikos-cockpit: Die Seite „Installieren“ im Selbsttest sieht nicht aus wie erwartet." >&2; return 1; }
  # Geräte-Check (seit 0.49): das Notebook am Dock aus testdata/system-beispiel.sh, der Empfänger mit seinen zwei Abmeldungen
  grep -qxF 'Selbsttest Geräte: WLAN gut, Netzwerkkabel gut, Bluetooth gut, Lautsprecher gut, Mikrofon hinweis, Kamera gut, Bildschirme gut; USB: Logitech-Empfänger (Bolt) hinweis (2/2, Verlauf 6), HP DeskJet 2700 series gut (0/0, Verlauf 0), Logitech-Empfänger (Unifying) gut (0/0, Verlauf 0), Realtek USB 10/100/1000 LAN gut (0/0, Verlauf 0), Samsung Electronics ML-2160 Series gut (0/0, Verlauf 0); Logitech-Empfänger (Bolt) neu verbinden? / Stromsparen für Logitech-Empfänger (Bolt) ausschalten?' "$out" \
    || { grep 'Selbsttest Geräte' "$out"; echo "mikos-cockpit: Der Geräte-Check im Selbsttest sieht nicht aus wie erwartet." >&2; return 1; }
  # Umzug (seit 0.50): eine Datei vom Rechner „werkstatt“, verglichen mit den Beispieldaten; vorgeschlagen sind die fehlenden
  # Apps, der Drucker im Netz und das Aussehen, nicht die einzelnen Pakete
  grep -qxF 'Selbsttest Umzug: werkstatt; Apps: GIMP da, VLC media player fehlt, Kdenlive fehlt, Altes Werkzeug unbekannt; Pakete: htop da, nodejs fehlt; Drucker: Brother_Buero gefunden, HP_DeskJet_2700 da, Werkstatt weg, Plotter treiber; Aussehen: dein Desktop: Leisten, Farben, Icons, Hintergrund und Sperrbildschirm, 2 eigene Profile, 1 eigenes Hintergrundbild; Plan: Von „werkstatt“ zurückholen? Snapshot anlegen / 2 Apps und Pakete installieren: VLC media player, Kdenlive / Drucker einrichten: Brother_Buero (Brother MFC-L8690CDW series) / Aussehen übernehmen: dein Desktop: Leisten, Farben, Icons, Hintergrund und Sperrbildschirm, 2 eigene Profile, 1 eigenes Hintergrundbild' "$out" \
    || { grep 'Selbsttest Umzug' "$out"; echo "mikos-cockpit: Der Umzug im Selbsttest sieht nicht aus wie erwartet." >&2; return 1; }
  # Dock-Automatik (seit 0.51): der Bildschirm aus den Beispieldaten, ein Profil für unterwegs gewählt und eingeschaltet
  grep -qxF 'Selbsttest Dock: aus; DELL U4919DW (hier) → nicht wechseln, Unterwegs → nicht wechseln | an; DELL U4919DW (hier) → nicht wechseln, Unterwegs → Abend' "$out" \
    || { grep 'Selbsttest Dock' "$out"; echo "mikos-cockpit: Die Dock-Automatik im Selbsttest sieht nicht aus wie erwartet." >&2; return 1; }
  # (66 seit 0.40: dazu kam der Abruf der Update-Ampel; 67 seit 0.44: Die Platten liest die Seite über sudo;
  # 71 seit 0.50: Der Umzug vergleicht mit den installierten Apps und liest dafür die Flatpaks)
  # Seit 0.46 fragen die Fundstücke nach (Stand der Releases, „Aufnehmen“ bei GitHub) – geprüft in 50-selbsttest.sh, hier nicht gezählt.
  local gezaehlt
  gezaehlt=$(grep -vc '^curl .*\(api\.github\.com\|fundstuecke-stand\)' "$calls")
  [[ $gezaehlt == 71 ]] || { cat "$calls"; echo "mikos-cockpit: unerwartete Aufrufe im Selbsttest ($gezaehlt statt 71)." >&2; return 1; }
