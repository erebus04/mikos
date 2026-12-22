#!/usr/bin/env bash
# Flatpaks aus einer Datei (MikOS Cockpit 0.47) mit dem echten flatpak durchspielen: ansehen, eine veränderte Datei
# ablehnen, installieren, ersetzen, in „Installiert“ wiederfinden, entfernen. Die App und ihre Laufzeit baut die Prüfung
# selbst (wenige Kilobytes); geladen wird nur das Paket flatpak. Läuft im Ablauf „Prüfen“, Job „App“ (Container
# archlinux, als root), mit dem dort gebauten und installierten Paket.
set -euo pipefail
ID=org.mikos.Probe LAUFZEIT=org.mikos.ProbeLaufzeit
WERKZEUG=/usr/lib/mikos-cockpit/system-aendern
W=$(mktemp -d); cd "$W"
export LC_ALL=C.UTF-8 MIKOS_COCKPIT_OHNE_SNAPSHOT=1
fail() { echo "FEHLER: $*" >&2; exit 1; }
gut() { echo "    $*"; }
pacman -S --noconfirm --needed flatpak > /dev/null
flatpak --version

mkdir -p laufzeit/usr/bin laufzeit/files
printf '[Runtime]\nname=%s\nruntime=%s/x86_64/1\nsdk=%s/x86_64/1\n' "$LAUFZEIT" "$LAUFZEIT" "$LAUFZEIT" > laufzeit/metadata
echo x > laufzeit/usr/bin/x
flatpak build-export --runtime --disable-sandbox repo laufzeit 1 > /dev/null
flatpak build-bundle --runtime repo laufzeit.flatpak "$LAUFZEIT" 1
bauen() {  # <Fassung>
  mkdir -p app/files/bin app/files/share/app-info/xmls app/export/share/applications
  printf '#!/bin/sh\necho %s\n' "$1" > app/files/bin/probe; chmod 755 app/files/bin/probe
  printf '[Application]\nname=%s\nruntime=%s/x86_64/1\nsdk=%s/x86_64/1\ncommand=probe\n\n[Context]\nshared=network;\nsockets=wayland;\nfilesystems=xdg-documents;\n' "$ID" "$LAUFZEIT" "$LAUFZEIT" > app/metadata
  printf '<components version="0.8" origin="flatpak"><component type="desktop-application"><id>%s</id><name>Probe-App</name><summary>Eine Probe</summary><releases><release version="%s" timestamp="1797900000"/></releases></component></components>' "$ID" "$1" \
    | gzip -9n > "app/files/share/app-info/xmls/$ID.xml.gz"
  printf '[Desktop Entry]\nType=Application\nName=Probe-App\nExec=probe\n' > "app/export/share/applications/$ID.desktop"
  flatpak build-export --disable-sandbox repo app stable > /dev/null
  flatpak build-bundle repo "Probe App $1.flatpak" "$ID" stable
}
bauen 1.0; bauen 2.0
flatpak install --system --noninteractive -y --bundle "$W/laufzeit.flatpak" > /dev/null

sehen() { mikos-cockpit --flatpak-datei "$1" || fail "Die Datei $1 lässt sich nicht ansehen."; }
hat() { grep -qF -- "$1" <<< "$2" || { echo "$2"; fail "In der Ausgabe fehlt: $1"; }; }
fassung() { flatpak list --system --app --columns=application,version | awk -v id="$ID" '$1 == id { print $2 }'; }

echo "==> Ansehen"
eins="$W/Probe App 1.0.flatpak" zwei="$W/Probe App 2.0.flatpak"
a=$(sehen "$eins")
hat "App:             Probe-App ($ID, Zweig stable)" "$a"; hat "Fassung:         1.0" "$a"; hat "Liest und ändert: Dokumente" "$a"
hat "Laufzeit:        $LAUFZEIT 1" "$a"; hat "Keine Updates" "$a"
summe=$(sed -n 's/^Prüfsumme: *//p' <<< "$a")
[[ $summe == "$(sha256sum "$eins" | cut -d' ' -f1)" ]] || fail "Die Prüfsumme stimmt nicht."
gut "Name, Fassung, Rechte, Laufzeit und Prüfsumme gelesen"

echo "==> Ablehnen"
nein() { if "$WERKZEUG" software-datei "$@" > aus.txt 2>&1; then cat aus.txt; fail "Das Werkzeug nimmt an: $*"; fi; }
nein "$zwei" "$summe" "$ID"; grep -q 'seit dem Ansehen geändert' aus.txt || { cat aus.txt; fail "Der Grund fehlt."; }
nein "$W/fehlt.flatpak" "$summe" "$ID"; nein "Probe App 1.0.flatpak" "$summe" "$ID"; nein "$eins" "${summe}x" "$ID"; nein "$eins" "$summe" "--option"
printf '[Flatpak Ref]\nName=%s\nBranch=stable\nUrl=file://%s/repo\n' "$ID" "$W" > lokal.flatpakref
nein "$W/lokal.flatpakref" "$(sha256sum lokal.flatpakref | cut -d' ' -f1)" "$ID"
if mikos-cockpit --flatpak-datei lokal.flatpakref > /dev/null 2>&1; then fail "Ein Verweis ohne https wird angesehen."; fi
[[ -z $(fassung) ]] || fail "Trotz Ablehnung ist etwas installiert."
gut "veränderte Datei, falsche Angaben und Verweis ohne https abgelehnt"

echo "==> Installieren und ersetzen"
"$WERKZEUG" software-datei "$eins" "$summe" "$ID" > aus.txt 2>&1 || { cat aus.txt; fail "Installieren schlägt fehl."; }
[[ $(fassung) == 1.0 ]] || fail "Installiert ist: $(fassung)"
hat "genau diese Fassung" "$(sehen "$eins")"
b=$(sehen "$zwei"); hat "Installiert:     1.0" "$b"
"$WERKZEUG" software-datei "$zwei" "$(sed -n 's/^Prüfsumme: *//p' <<< "$b")" "$ID" > aus.txt 2>&1 || { cat aus.txt; fail "Ersetzen schlägt fehl."; }
[[ $(fassung) == 2.0 ]] || fail "Nach dem Ersetzen ist installiert: $(fassung)"
hat "neuer als die Datei" "$(sehen "$eins")"
gut "1.0 installiert, durch 2.0 ersetzt; dieselbe und die ältere Fassung erkannt"

echo "==> Wiederfinden und entfernen"
hat "[Datei (installiert)]" "$(mikos-cockpit --software Probe-App)"
"$WERKZEUG" software-entfernen "flatpak:$ID" > aus.txt 2>&1 || { cat aus.txt; fail "Entfernen schlägt fehl."; }
[[ -z $(fassung) ]] || fail "Nach dem Entfernen ist die App noch da."
[[ -z $(compgen -G '/var/tmp/mikos-flatpak.*' || true) ]] || fail "Eine Kopie der Datei ist liegen geblieben (/var/tmp)."
gut "steht unter den installierten Apps, lässt sich entfernen, keine Kopie bleibt liegen"

echo "==> Zuordnung für den Doppelklick"
grep -q '^MimeType=.*application/vnd.flatpak;.*application/vnd.flatpak.ref;' /usr/share/applications/org.mikos.cockpit.desktop || fail "Die Zuordnung in der Desktop-Datei fehlt."
grep -q '^Exec=mikos-cockpit %f$' /usr/share/applications/org.mikos.cockpit.desktop || fail "Die Desktop-Datei gibt die Datei nicht weiter."
for t in application/vnd.flatpak application/vnd.flatpak.ref; do grep -q "type=\"$t\"" /usr/share/mime/packages/freedesktop.org.xml || fail "Den Dateityp $t kennt das System nicht."; done
gut "Dateitypen bekannt und MikOS Cockpit zugeordnet"
