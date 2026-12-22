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

Xvfb "$DISPLAY" -screen 0 3840x1500x24 > /dev/null 2>&1 & sleep 2
openbox > /dev/null 2>&1 & sleep 1

farben Dark; starten
groesse 1280 860
reihe dunkel start aussehen/desk aussehen/wallpaper aussehen/layout aussehen/theme aussehen/profile aussehen/vela \
  software/discover software/installed software/appimages fundstuecke system/zustand system/kernel system/hardware \
  system/updates system/sources system/snapshots system/cleanup drucker info
# die Suche (Strg+K)
seite start; xdotool windowactivate "$W" 2> /dev/null; xdotool key --window "$W" ctrl+k; sleep 1; xdotool type --window "$W" "warte"; sleep 1; foto dunkel-suche
xdotool key --window "$W" Escape
for b in 612 720 864 1008; do groesse "$b" 700; seite system/hardware; foto "breite-$b"; done
groesse 640 760
reihe schmal start fundstuecke software/appimages system/updates system/zustand aussehen/theme aussehen/vela info
groesse 3600 1300
reihe breit start fundstuecke software/discover system/zustand system/hardware aussehen/theme
beenden
sort /tmp/gui.txt | uniq -c | sort -rn | head -n 20
farben Light; starten; groesse 1280 860
reihe hell start fundstuecke system/updates system/hardware software/discover aussehen/theme info
beenden
# das Live-System mit der Seite „Installieren“
mv /tmp/archiso /tmp/demo/root/run/archiso; farben Dark; starten; groesse 1280 860
install -d /tmp/demo/root/run/archiso/cowspace   # daran erkennt MikOS Cockpit das echte Live-System
seite start 4; reihe live installieren start system/zustand; beenden
echo "==> $(find "$ZIEL" -name '*.jpg' | wc -l) Bilder"
