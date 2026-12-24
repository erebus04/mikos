#!/usr/bin/env bash
# Bilder von MikOS Cockpit im echten Fenster (mit Kopf und Reitern): alle Seiten, dazu schmal, sehr breit und hell.
# Läuft im Ablauf „Prüfen“, Job „App“ (Container archlinux, als root), mit dem dort gebauten Paket und den
# Beispieldaten des Paketbaus (testdata/). Die Bilder sind zum Ansehen da; sie ändern nichts und prüfen nichts –
# ob der Kopf in jede Breite passt, prüft der Selbsttest. Die Bilder in docs/bilder stammen nicht von hier,
# sondern aus einer wirklichen Installation (siehe docs/bilder/README.md).
#
#   aufnehmen.sh ZIEL     legt ZIEL/<Name>.jpg an
set -uo pipefail
ZIEL=$(realpath -m "${1:?Zielordner fehlt}"); install -d "$ZIEL"
HIER="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
export DISPLAY=:7
W=""

# Das Abbild von Docker lässt die Sprachdaten weg; für deutsche Texte und Daten hier wieder dazu
sed -i '/^NoExtract/d' /etc/pacman.conf
# plasma-integration und breeze: Farben, Schrift und Stil wie in einer Plasma-Sitzung
pacman -S --noconfirm --needed xorg-server-xvfb xdotool imagemagick openbox qt6-svg plasma-integration breeze noto-fonts > /dev/null
pacman -S --noconfirm glibc kirigami > /dev/null
# Icons, Farbschemas, Wallpaper aus diesem Stand des Repos, nicht aus der Paketquelle
python3 "$HIER/branding/symbole/erzeugen.py" /usr/share/icons > /dev/null
install -Dm644 -t /usr/share/color-schemes "$HIER"/branding/color-schemes/*.colors
cp -R "$HIER"/branding/wallpaper/MikOS* /usr/share/wallpapers/ 2> /dev/null || true
install -Dm644 "$HIER/branding/defaults.conf" /etc/mikos-bilder/defaults.conf
sed -i 's/^#de_DE.UTF-8/de_DE.UTF-8/' /etc/locale.gen; locale-gen > /dev/null
id mike > /dev/null 2>&1 || useradd -m -c "Mike Beispiel" mike
install -d -o mike -m 700 /tmp/run-mike; install -d -o mike /home/mike/.config
bash "$HIER/apps/mikos-cockpit/testdata/system-beispiel.sh" /tmp/demo > /dev/null
bash "$HIER/apps/mikos-cockpit/testdata/software-daten.sh" /tmp/demo > /dev/null
chmod -R a+rX /tmp/demo
mv /tmp/demo/root/run/archiso /tmp/archiso   # erst einmal kein Live-System

farben() {  # Dark|Light
  { printf '[General]\nColorScheme=MikOS%s\n[Icons]\nTheme=MikOS-%s\n[KDE]\nwidgetStyle=Breeze\n' "$1" "$1"
    sed -n '/^\[Colors/,$p' "/usr/share/color-schemes/MikOS$1.colors"; } > /home/mike/.config/kdeglobals
  chown mike /home/mike/.config/kdeglobals
}
app() {
  runuser -u mike -- env DISPLAY="$DISPLAY" QT_QPA_PLATFORM=xcb XDG_RUNTIME_DIR=/tmp/run-mike QT_QPA_PLATFORMTHEME=kde \
    LANG=de_DE.UTF-8 XDG_CURRENT_DESKTOP=KDE XDG_SESSION_TYPE=wayland MIKOS_COCKPIT_DEFAULTS=/etc/mikos-bilder/defaults.conf \
    MIKOS_COCKPIT_SYSTEM_ROOT=/tmp/demo/root PATH="/tmp/demo/stubs:$PATH" mikos-cockpit "$@"
}
starten() { app > /tmp/gui.txt 2>&1 & sleep 5; W=$(xdotool search --onlyvisible --name "MikOS Cockpit" | tail -n 1); }
beenden() { pkill -x mikos-cockpit; sleep 1; }
groesse() { timeout 5 xdotool windowsize "$W" "$1" "$2"; sleep 1.2; }
seite() { app --seite "$1" > /dev/null 2>&1; sleep "${2:-2}"; }
foto() { import -window "$W" -quality 82 "$ZIEL/$1.jpg" || echo "kein Bild: $1"; }
reihe() { local vor=$1 s; shift; for s in "$@"; do seite "$s"; foto "$vor-${s//\//-}"; done; }

# Flatpak-Datei (seit 0.47): eine Attrappe für flatpak nennt eine App aus einer Datei; angesehen wird die echte Beispieldatei
cat > /tmp/demo/stubs/flatpak <<'STUB'
#!/bin/sh
case "$*" in
  *columns=application,name,*) printf 'org.mikos.Beispiel\tNotizen\t1.4\tbeispiel-origin\n' ;;
  *columns=application,branch,*) printf 'org.mikos.Probe\tstable\t0.9\tprobe-origin\t000000000000\n' ;;
esac
STUB
chmod 755 /tmp/demo/stubs/flatpak
install -Dm644 "$HIER/apps/mikos-cockpit/testdata/flatpak/probe.flatpak" /tmp/downloads/Probe-Anwendung-1.0.flatpak

# ein aufgenommenes AppImage, damit Software › Aus Datei beide Arten zeigt (nur der Starter und eine leere Datei)
install -Dm755 -o mike /dev/null /home/mike/Applications/Beispiel-2.1.AppImage
install -d -o mike /home/mike/.local/share/applications
printf '%s\n' '[Desktop Entry]' Type=Application Name=Zeichenbrett 'Comment=Skizzen und Pläne' Terminal=false \
  X-MikOS-AppImage=/home/mike/Applications/Beispiel-2.1.AppImage X-MikOS-Version=2.1 'Exec="/home/mike/Applications/Beispiel-2.1.AppImage" %U' \
  > /home/mike/.local/share/applications/mikos-appimage-zeichenbrett.desktop
# zwei Profile und die Dock-Automatik (seit 0.51): am Dock aus den Beispieldaten das eine, unterwegs das andere
for p in "am-dock|Am Dock|Dark" "unterwegs|Unterwegs|Light"; do
  IFS='|' read -r ordner name art <<< "$p"
  install -d "/home/mike/.local/share/mikos-cockpit/profiles/$ordner"
  printf '{"format":1,"name":"%s","created":1797900000,"components":{"color-scheme":"MikOS%s","icons":"MikOS-%s"},"accent":null,"lock":{},"layout":""}\n' "$name" "$art" "$art" \
    > "/home/mike/.local/share/mikos-cockpit/profiles/$ordner/profil.json"
done
echo '{"format":1,"enabled":true,"places":[{"key":"","label":"Unterwegs","profile":"unterwegs","seen":1797800000}],"last":""}' > /home/mike/.local/share/mikos-cockpit/dock.json
chown -R mike /home/mike/.local /home/mike/Applications

Xvfb "$DISPLAY" -screen 0 3840x1500x24 > /dev/null 2>&1 & sleep 2
openbox > /dev/null 2>&1 & sleep 1

farben Dark; starten
groesse 1280 860
reihe dunkel start aussehen/desk aussehen/wallpaper aussehen/layout aussehen/theme aussehen/profile aussehen/vela \
  software/discover software/installed software/appimages fundstuecke system/zustand system/kernel system/hardware \
  system/updates system/sources system/snapshots system/cleanup drucker info
# eine Flatpak-Datei, wie per Doppelklick in Dolphin
app /tmp/downloads/Probe-Anwendung-1.0.flatpak > /dev/null 2>&1; sleep 4; foto dunkel-flatpak-datei
xdotool windowactivate "$W" 2> /dev/null; xdotool key --window "$W" Escape; sleep 1
# ein Windows-Programm (seit 0.49): was man stattdessen nimmt
printf 'MZ' > "/tmp/downloads/Photoshop_Set-Up.exe"
app /tmp/downloads/Photoshop_Set-Up.exe > /dev/null 2>&1; sleep 4; foto dunkel-windows-programm
# eine Umzugsdatei von einem anderen Rechner (seit 0.50)
bash "$HIER/apps/mikos-cockpit/testdata/umzug-beispiel.sh" /tmp/downloads/MikOS-Umzug-werkstatt.tar.gz; chmod 644 /tmp/downloads/MikOS-Umzug-werkstatt.tar.gz
app /tmp/downloads/MikOS-Umzug-werkstatt.tar.gz > /dev/null 2>&1; sleep 7; foto dunkel-umzug-datei
# lange Seiten ganz: Layout mit den Zonen (seit 0.51)
groesse 1280 1480; seite aussehen/layout; foto dunkel-layout-ganz; seite aussehen/profile; foto dunkel-profile-ganz; groesse 1280 860
# die Suche (Strg+K)
seite start; xdotool windowactivate "$W" 2> /dev/null; xdotool key --window "$W" ctrl+k; sleep 1; xdotool type --window "$W" "warte"; sleep 1; foto dunkel-suche
xdotool key --window "$W" Escape
for b in 612 720 864 1008; do groesse "$b" 700; seite system/hardware; foto "breite-$b"; done
groesse 640 760
app /tmp/downloads/Probe-Anwendung-1.0.flatpak > /dev/null 2>&1; sleep 4; foto schmal-flatpak-datei
xdotool key --window "$W" Escape; sleep 1
app /tmp/downloads/MikOS-Umzug-werkstatt.tar.gz > /dev/null 2>&1; sleep 7; foto schmal-umzug-datei
reihe schmal start fundstuecke software/discover software/appimages system/updates system/zustand aussehen/theme aussehen/vela info
groesse 3600 1300
reihe breit start fundstuecke software/discover software/appimages system/zustand system/hardware aussehen/theme
beenden
sort /tmp/gui.txt | uniq -c | sort -rn | head -n 20
farben Light; starten; groesse 1280 860
app /tmp/downloads/Probe-Anwendung-1.0.flatpak > /dev/null 2>&1; sleep 4; foto hell-flatpak-datei
xdotool key --window "$W" Escape; sleep 1
app /tmp/downloads/MikOS-Umzug-werkstatt.tar.gz > /dev/null 2>&1; sleep 7; foto hell-umzug-datei
reihe hell start fundstuecke system/updates system/hardware software/discover software/appimages aussehen/theme info
beenden
# das Live-System mit der Seite „Installieren“
mv /tmp/archiso /tmp/demo/root/run/archiso
install -d /tmp/demo/root/run/archiso/cowspace   # daran erkennt MikOS Cockpit das echte Live-System
farben Dark; starten; groesse 1280 860
reihe live installieren start system/zustand; beenden
echo "==> $(find "$ZIEL" -name '*.jpg' | wc -l) Bilder"
