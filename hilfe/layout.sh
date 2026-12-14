#!/usr/bin/env bash
# Fehlersuche (12.12.2026): Die Seite System von MikOS Cockpit friert beim Anordnen ein. Startet
# MikOS Cockpit 25 Sekunden lang mit dem Layout-Protokoll von Qt und zeigt, welche Größen sich
# in der Schleife abwechseln. Ändert nichts am System.
#
#   curl -sL https://raw.githubusercontent.com/erebus04/mikos/arch/hilfe/layout.sh | bash
set -u
log="$HOME/layout.log"
pkill -x mikos-cockpit; pkill -x desktop-studio 2> /dev/null && sleep 1
echo ">>> MikOS Cockpit startet. Bitte JETZT auf „System“ klicken – nach 25 Sekunden endet es von selbst."
QT_LOGGING_RULES='qt.quick.layouts.debug=true' DESKTOP_STUDIO_DEBUG=1 timeout -k 1 25 mikos-cockpit < /dev/null 2>&1 | tail -n 6000 > "$log"
clear
echo "== Umgebung =="
echo "Sitzung: ${XDG_SESSION_TYPE:-?} · Stil: $(kreadconfig6 --group KDE --key widgetStyle 2> /dev/null) · Schrift: $(kreadconfig6 --group General --key font 2> /dev/null | cut -d, -f1-2)"
echo "Qt: $(pacman -Q qt6-base qt6-declarative kirigami 2> /dev/null | tr '\n' ' ')"
echo "Protokoll: $(wc -l < "$log") Zeilen (letzte 6000), aufgebaut: $(grep -c 'Seite aufgebaut' "$log")"
echo "== Größenwechsel in der Schleife (Anzahl, von --> nach) =="
grep -o 'geometryChange QRectF.*' "$log" | sed 's/geometryChange //; s/QRectF//g' | sort | uniq -c | sort -rn | head -n 22
echo "== Layouts, die neu anordnen (Anzahl, Größe) =="
grep -o 'rearrange() QSizeF.*' "$log" | sed 's/rearrange() QSizeF//' | sort | uniq -c | sort -rn | head -n 8 | tr '\n' ' '; echo
echo "== Warnungen =="
grep -i -m 3 'loop' "$log" | cut -c1-160
echo ">>> Bitte davon ein Foto. (Ganzes Protokoll: $log)"
