# shellcheck shell=bash disable=SC2034,SC2154,SC2168
# Prüfung im Paketbau von MikOS Cockpit: System, Software, Drucker, Vela als Text, mit Beispieldaten und mit der Bauumgebung; Ladezeiten.
# Eingelesen von check() im PKGBUILD, in der Reihenfolge der Nummern und in derselben Funktion: Variablen (local)
# gelten in den folgenden Teilen weiter; „return 1“ bricht den Bau ab.

  # System (nur lesend): einmal mit nachgestellten Daten und Attrappen für pacman, snapper und
  # checkupdates (testdata/system-beispiel.sh), einmal mit dem, was die Bauumgebung hergibt
  local sysdemo="$srcdir/system-beispiel"
  bash "$_app/testdata/system-beispiel.sh" "$sysdemo"
  # Reiter Software: App-Daten von Arch (vier Apps) und die Paketlisten dazu
  bash "$_app/testdata/software-daten.sh" "$sysdemo"
  # Firewall und Firmware (seit 0.35): im nachgestellten System ist weder ufw noch fwupdmgr da – die Ausgabe sagt
  # das, und es wird nichts gestartet.
  printed=$(MIKOS_COCKPIT_SYSTEM_ROOT="$sysdemo/root" PATH="$sysdemo/stubs:$PATH" "$app" --system)
  grep -q '^Firewall:        ' <<< "$printed" \
    && [[ $(MIKOS_COCKPIT_SYSTEM_ROOT="$sysdemo/root" PATH="$sysdemo/stubs:$PATH" "$app" --firmware) == 'Firmware: fwupdmgr ist nicht installiert (Paket fwupd).' ]] \
    || { echo "$printed"; echo "mikos-cockpit: Firewall-Zeile oder --firmware sehen nicht aus wie erwartet." >&2; return 1; }
  # Das Live-System des ISO (seit 0.46.2) wird nicht beurteilt wie ein eingerichteter Rechner: derselbe gescheiterte
  # Dienst, einmal ein Hinweis, im Live-System keiner. Erkannt wird es an den Ordnern von archiso (in einer Kopie der
  # Beispieldaten, damit die übrigen Prüfungen weiter einen Rechner sehen).
  local zustand live
  zustand() { MIKOS_COCKPIT_SYSTEM_ROOT="$1" PATH="$sysdemo/stubs:$PATH" "$app" --zustand; }
  cp -a "$sysdemo/root" "$srcdir/system-live"
  install -d "$srcdir/system-live/run/archiso/cowspace"
  local zustand_rc=0 live_rc=0   # 1: ein Hinweis, 0: keiner
  printed=$(zustand "$sysdemo/root") || zustand_rc=$?
  live=$(zustand "$srcdir/system-live") || live_rc=$?
  [[ $zustand_rc == 1 && $live_rc == 0 ]] && grep -qxE 'Zustand: +1 Hinweis' <<< "$printed" && grep -qxE 'Zustand: +Live-System' <<< "$live" && ! grep -q '^Platz:' <<< "$live" \
    || { echo "$printed"; echo "$live"; echo "mikos-cockpit: Der Zustand im Live-System sieht nicht aus wie erwartet." >&2; return 1; }
  # Ladezeiten: Seiten, die im Vordergrund einlesen, dürfen das Fenster nicht aufhalten. Die Grenze ist
  # weit gesteckt (die Bauumgebung schwankt) – sie fängt grobe Rückschritte ab, etwa ein Programm, das
  # beim Einlesen gestartet wird. Der zweite Lauf zählt (der erste wärmt den Dateipuffer an).
  local zeiten
  zeiten() { HOME="$srcdir/home" XDG_DATA_HOME="$srcdir/home/.local/share" XDG_CONFIG_HOME="$srcdir/home/.config" XDG_CACHE_HOME="$srcdir/home/.cache" \
             MIKOS_COCKPIT_DEFAULTS="$_root/branding/defaults.conf" MIKOS_COCKPIT_SYSTEM_ROOT="$sysdemo/root" PATH="$sysdemo/stubs:$PATH" \
             MIKOS_COCKPIT_ZEITGRENZE_MS=400 "$app" --zeiten; }
  zeiten > /dev/null 2>&1 || true
  zeiten > "$srcdir/zeiten.txt" 2>&1 \
    || { cat "$srcdir/zeiten.txt"; echo "mikos-cockpit: Eine Seite braucht beim Einlesen zu lange (--zeiten)." >&2; return 1; }
  sed 's/^/  Ladezeit: /' "$srcdir/zeiten.txt"
  [[ $(grep -c 'Vordergrund' "$srcdir/zeiten.txt") == 5 ]] && grep -q '^Software (Zwischenspeicher) .* 5 Apps' "$srcdir/zeiten.txt" \
    && compgen -G "$srcdir/home/.cache/mikos-cockpit/software/*.json" > /dev/null \
    || { cat "$srcdir/zeiten.txt"; echo "mikos-cockpit: Die Ausgabe von --zeiten sieht nicht aus wie erwartet." >&2; return 1; }
  printed=$(MIKOS_COCKPIT_SYSTEM_ROOT="$sysdemo/root" PATH="$sysdemo/stubs:$PATH" "$app" --software)
  grep -qxF 'Apps:            5 (3 installiert)' <<< "$printed" \
    && grep -qxF 'App-Daten:       Arch Linux: ja, Flathub: nein' <<< "$printed" \
    && grep -qxF '  Helium – Schlanker Browser auf Chromium-Basis, ohne Ballast [MikOS (installiert)]' <<< "$printed" \
    && grep -qxF '  Kdenlive – Video-Editor [Arch]' <<< "$printed" \
    && MIKOS_COCKPIT_SYSTEM_ROOT="$sysdemo/root" PATH="$sysdemo/stubs:$PATH" "$app" --software bildbearbeitung | grep -qxF '  GIMP – Bildbearbeitung [Arch (installiert)]' \
    || { echo "$printed"; echo "mikos-cockpit: Die Ausgabe von --software sieht nicht aus wie erwartet." >&2; return 1; }
  # nur die Hardware-Regeln als „Werkzeug“, damit die Seite sie liest
  install -Dm644 "$_app/helper/hardware-regeln" "$srcdir/regeln/hardware-regeln"
  printf 'SYSTEM_TOOL_DIR="%s"\n' "$srcdir/regeln" > "$srcdir/regeln.conf"
  printed=$(MIKOS_COCKPIT_DEFAULTS="$srcdir/regeln.conf" MIKOS_COCKPIT_SYSTEM_ROOT="$sysdemo/root" PATH="$sysdemo/stubs:$PATH" "$app" --system)
  grep -qxF 'Kernel:          linux 6.18.1.arch1-2 (läuft) · linux-lts 6.12.60-1 (LTS)' <<< "$printed" \
    && grep -qxF 'Neustart nötig:  nein' <<< "$printed" \
    && grep -qxF 'Grafik:          AMD Navi 21 [Radeon RX 6800/6800 XT / 6900 XT] (1002:73bf) · Treiber amdgpu' <<< "$printed" \
    && grep -qxF '  Regel:         grafik-amd – Pakete vollständig' <<< "$printed" \
    && grep -qxF 'Hardware:        Grafik – AMD-Grafik: Vulkan und Videobeschleunigung: eingerichtet' <<< "$printed" \
    && grep -qxF 'Hardware:        Ton – Firmware für den Audio-Prozessor (Sound Open Firmware): fehlt (sof-firmware installieren)' <<< "$printed" \
    && grep -qxF 'Hardware:        Bluetooth – Bluetooth: fehlt (bluez, bluez-utils installieren; bluetooth.service einschalten)' <<< "$printed" \
    && grep -qxF 'WLAN:            wlan0 (iwlwifi)' <<< "$printed" \
    && grep -qxF 'Firmware fehlt:  intel/ibt-0041-0041.sfi' <<< "$printed" \
    && grep -qF 'Ohne Treiber:    Netzwerk – Realtek Semiconductor Co., Ltd. RTL8125 2.5GbE Controller' <<< "$printed" \
    && grep -qxF 'Verwaist:        2 Pakete, 42,7 MiB (python-alt, qt5-alt)' <<< "$printed" \
    && grep -qF 'ältere Fassungen 30,0 MiB (1), nicht mehr installiert 12,0 MiB (1)' <<< "$printed" \
    && grep -qF 'Snapshots:       4 (ältester ' <<< "$printed" \
    && grep -qxF 'Bootmenü:        MikOS (/boot/limine.conf): linux, linux-lts' <<< "$printed" \
    && grep -qxF '  ohne Wahl:     der zuletzt gewählte Eintrag (nach 5 s)' <<< "$printed" \
    && grep -qF '(3 Pakete, vor 2 Tagen)' <<< "$printed" \
    && grep -qxF 'Paketquellen:    core, extra, mikos' <<< "$printed" \
    && grep -qxF '  zusätzlich:    Chaotic-AUR – nicht eingebunden' <<< "$printed" \
    && grep -qxF '  zusätzlich:    multilib – nicht eingebunden' <<< "$printed" \
    || { echo "$printed"; echo "mikos-cockpit: Die Ausgabe der System-Seite sieht nicht aus wie erwartet." >&2; return 1; }
  printed=$(MIKOS_COCKPIT_DEFAULTS="$srcdir/regeln.conf" MIKOS_COCKPIT_SYSTEM_ROOT="$sysdemo/root" PATH="$sysdemo/stubs:$PATH" "$app" --hardware-fehlt)
  [[ $printed == "ton-sof bluetooth" ]] \
    || { echo "$printed"; echo "mikos-cockpit: --hardware-fehlt nennt nicht die erwarteten Regeln." >&2; return 1; }
  "$app" --system > "$srcdir/system-bau.txt" 2>&1 \
    || { cat "$srcdir/system-bau.txt"; echo "mikos-cockpit: mikos-cockpit --system schlägt in der Bauumgebung fehl." >&2; return 1; }
  # Drucker (nur lesend): mit denselben Beispieldaten, und mit dem, was die Bauumgebung hergibt
  printed=$(MIKOS_COCKPIT_SYSTEM_ROOT="$sysdemo/root" PATH="$sysdemo/stubs:$PATH" "$app" --drucker)
  grep -qxF 'Druckdienst:     CUPS 2:2.4.21-1 – bereit (startet bei Bedarf)' <<< "$printed" \
    && grep -qxF 'Druckersuche:    an (Avahi)' <<< "$printed" \
    && grep -qxF 'Druckernamen:    werden aufgelöst (nss-mdns)' <<< "$printed" \
    && grep -qxF 'Eingerichtet:    Buero_Laser (Standard) – Treiber: Generic PCL 6/PCL XL Printer Foomatic/pxlcolor – Netzwerk (192.168.178.30) – bereit' <<< "$printed" \
    && grep -qxF 'Eingerichtet:    HP_DeskJet_2700 – ohne Treiber – USB – bereit' <<< "$printed" \
    && grep -qxF 'Gefunden:        Brother MFC-L8690CDW series – Netzwerk (BRW105BAD2B1A3C.local) – geht ohne Treiber – einzurichten als Brother_MFC-L8690CDW_series' <<< "$printed" \
    && grep -qxF 'Gefunden:        HP DeskJet 2700 series – USB – eingerichtet als HP_DeskJet_2700' <<< "$printed" \
    && grep -qxF 'Gefunden:        Kyocera FS-1020D – Netzwerk (KM2A4E21.local) – Braucht einen Treiber – in den Druckereinstellungen einrichten.' <<< "$printed" \
    && grep -qxF 'Gefunden:        Samsung Electronics Co., Ltd. ML-2160 Series – USB – Braucht einen Treiber – in den Druckereinstellungen einrichten.' <<< "$printed" \
    && ! grep -q '^Hinweis' <<< "$printed" \
    || { echo "$printed"; echo "mikos-cockpit: Die Ausgabe der Drucker-Seite sieht nicht aus wie erwartet." >&2; return 1; }
  timeout 60 "$app" --drucker > "$srcdir/drucker-bau.txt" 2>&1 \
    || { cat "$srcdir/drucker-bau.txt"; echo "mikos-cockpit: mikos-cockpit --drucker schlägt in der Bauumgebung fehl." >&2; return 1; }
  # Umzug (0.50): sichern und wieder ansehen – Kernel und MikOS bleiben draußen, die Datei liest nur ihr Besitzer; eine
  # Datei von einem anderen Rechner, verglichen mit den Beispieldaten (die liest später auch der Selbsttest)
  install -d "$srcdir/umzug-home/.config"
  umzug() { HOME="$srcdir/umzug-home" MIKOS_COCKPIT_SYSTEM_ROOT="$sysdemo/root" PATH="$sysdemo/stubs:$PATH" "$app" "$@"; }
  bash "$_app/testdata/umzug-beispiel.sh" "$srcdir/home/MikOS-Umzug-werkstatt.tar.gz"
  printed=$(umzug --umzug-sichern "$srcdir/umzug-home/MikOS-Umzug-notebook.tar.gz")
  grep -q ': 1 App, 2 Drucker und dein Aussehen\.$' <<< "$printed" \
    && [[ $(stat -c %a "$srcdir/umzug-home/MikOS-Umzug-notebook.tar.gz") == 600 ]] \
    && ! tar -xzOf "$srcdir/umzug-home/MikOS-Umzug-notebook.tar.gz" ./umzug.json | grep -q 'linux\|mikos-desktop\|192\.168' \
    && printed=$(umzug --umzug "$srcdir/home/MikOS-Umzug-werkstatt.tar.gz") \
    && grep -qxF '  [da] GIMP (paket:gimp)' <<< "$printed" \
    && grep -qxF '  [fehlt] Kdenlive (paket:kdenlive)' <<< "$printed" \
    && grep -qxF '  [unbekannt] Altes Werkzeug (paket:altes-werkzeug)' <<< "$printed" \
    && grep -qxF '  [gefunden] Brother_Buero (Brother MFC-L8690CDW series), Standard' <<< "$printed" \
    && ! umzug --umzug "$_app/testdata/flatpak/probe.flatpak" > /dev/null 2>&1 \
    || { echo "$printed"; echo "mikos-cockpit: Der Umzug sieht nicht aus wie erwartet." >&2; return 1; }
  # Vela (nur lesend): mit denselben Beispieldaten, und mit dem, was die Bauumgebung hergibt
  printed=$(MIKOS_COCKPIT_SYSTEM_ROOT="$sysdemo/root" PATH="$sysdemo/stubs:$PATH" "$app" --vela)
  grep -qxF 'Installiert:     nein' <<< "$printed" \
    && grep -qxF 'Paketquelle:     mikos-vela 0.3.0.r20261211.1238.g27a4f2f.qt6.12.1.m10-1' <<< "$printed" \
    && grep -qxF 'Prozessor:       ja – AMD Ryzen 7 5800X 8-Core Processor: kann x86-64-v3' <<< "$printed" \
    && grep -qxF 'Grafik:          ja – AMD Radeon RX 6800 XT (RADV NAVI21) (Vulkan 1.4)' <<< "$printed" \
    && grep -qxF 'Kernel:          ja – Linux 6.18.1-arch1-2' <<< "$printed" \
    && grep -qxF 'Ton:             PipeWire und WirePlumber sind da' <<< "$printed" \
    && grep -qxF 'Installierbar:   ja' <<< "$printed" \
    && grep -qxF 'Käme dazu:       3 Pakete, 10,9 MiB herunterzuladen' <<< "$printed" \
    && ! grep -q '^Hinweis' <<< "$printed" \
    || { echo "$printed"; echo "mikos-cockpit: Die Ausgabe der Vela-Seite sieht nicht aus wie erwartet." >&2; return 1; }
  timeout 60 "$app" --vela > "$srcdir/vela-bau.txt" 2>&1 \
    || { cat "$srcdir/vela-bau.txt"; echo "mikos-cockpit: mikos-cockpit --vela schlägt in der Bauumgebung fehl." >&2; return 1; }
