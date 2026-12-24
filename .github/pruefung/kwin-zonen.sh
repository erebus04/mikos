#!/usr/bin/env bash
# Zonen für Fenster (MikOS Cockpit 0.51) mit dem echten KWin: ein KWin ohne Bildschirm (--virtual) im Format eines
# Ultrawide-Monitors, darin richtet MikOS Cockpit jede Vorlage ein; geprüft wird, was KWin danach selbst in kwinrc ablegt.
# Läuft im Ablauf „Prüfen“, Job „App“ (Container archlinux, als root), mit dem dort gebauten und installierten Paket.
set -euo pipefail
fail() { echo "FEHLER: $*" >&2; [[ ! -f /tmp/run-zonen/kwin.log ]] || tail -n 40 /tmp/run-zonen/kwin.log >&2; exit 1; }
pacman -S --noconfirm --needed kwin python > /dev/null
id zonen > /dev/null 2>&1 || useradd -m zonen
install -d -o zonen -m 700 /tmp/run-zonen
cat > /tmp/zonen-innen.sh <<'INNEN'
#!/usr/bin/env bash
# innerhalb einer eigenen D-Bus-Sitzung
kwin_wayland --virtual --width 5120 --height 1440 --no-lockscreen --no-global-shortcuts > /tmp/run-zonen/kwin.log 2>&1 &
kwin=$!
for _ in $(seq 40); do busctl --user status org.kde.KWin > /dev/null 2>&1 && break; sleep 0.5; done
sleep 1
for v in mitte drittel haelften seite vier; do
  mikos-cockpit --zonen Virtual-0 "$v" || { kill "$kwin"; exit 1; }
  sleep 3   # KWin schreibt zwei Sekunden nach der letzten Änderung
  cp ~/.config/kwinrc "/tmp/run-zonen/$v.rc" || true
done
mikos-cockpit --zonen Virtual-0 gibtsnicht > /dev/null 2>&1 && { echo "nimmt eine unbekannte Vorlage an"; kill "$kwin"; exit 1; }
kill "$kwin"; wait "$kwin" 2> /dev/null
exit 0
INNEN
chmod 755 /tmp/zonen-innen.sh
# KWin trägt das Recht, seinen Takt zu erhöhen; im Container gibt es das nicht, und das Programm startete gar nicht erst
setcap -r /usr/bin/kwin_wayland 2> /dev/null || true
runuser -u zonen -- env HOME=/home/zonen XDG_RUNTIME_DIR=/tmp/run-zonen KWIN_COMPOSE=Q LANG=C.UTF-8 \
  timeout 120 dbus-run-session -- /tmp/zonen-innen.sh || fail "KWin oder das Skript läuft nicht."
python3 -I - <<'PY' || fail "Die Zonen stimmen nicht."
import json, re, sys
soll = {"mitte": [.25, .5, .25], "drittel": [.33, .34, .33], "haelften": [.5, .5], "seite": [.67, .33], "vier": [.25] * 4}
gut = True
for name, breiten in soll.items():
    text = open(f"/tmp/run-zonen/{name}.rc", encoding="utf-8").read()
    eintrag = re.search(r"^tiles=(.*)$", text, re.M)
    baum = json.loads(eintrag[1].replace("\\\\", "\\")) if eintrag else {}
    ist = [t["width"] for t in baum.get("tiles", [])]
    geteilt = [len(t.get("tiles", [])) for t in baum.get("tiles", [])]
    passt = baum.get("layoutDirection") == "horizontal" and len(ist) == len(breiten) and all(abs(a - b) < .011 for a, b in zip(ist, breiten)) \
        and geteilt == ([0, 2] if name == "seite" else [0] * len(breiten))
    gut &= passt
    print(f"    {name}: {[round(i, 3) for i in ist]}, geteilt {geteilt} – {'in Ordnung' if passt else 'FALSCH'}")
sys.exit(0 if gut else 1)
PY
echo "==> KWin $(kwin_wayland --version | awk '{print $2}'): alle Vorlagen eingerichtet"
