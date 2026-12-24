#!/usr/bin/env bash
# Eine Umzugsdatei von einem anderen Rechner („werkstatt“) für den Selbsttest und die Bilder der Probe, passend zu den
# Beispieldaten aus system-beispiel.sh und software-daten.sh: manches ist dort schon da, manches fehlt.
#
#   umzug-beispiel.sh DATEI.tar.gz
set -euo pipefail
ziel="${1:?Aufruf: umzug-beispiel.sh DATEI.tar.gz}"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
install -d "$work/aktuell" "$work/bilder/0"
printf 'kein echtes Bild\n' > "$work/bilder/0/Bergsee.png"
echo '{"format":1,"name":"Umzug","created":1797800000,"components":{"color-scheme":"MikOSDark","icons":"MikOS-Dark"},"accent":"#a3be8c","lock":{"plugin":"org.kde.image","image":"@UMZUG-BILD-0@"},"layout":""}' > "$work/aktuell/profil.json"
cat > "$work/umzug.json" <<'JSON'
{"format":1,"created":1797800000,"host":"werkstatt","version":"0.50.0",
 "apps":[{"item":"paket:gimp","name":"GIMP"},{"item":"paket:vlc","name":"VLC media player"},{"item":"paket:kdenlive","name":"Kdenlive"},{"item":"paket:altes-werkzeug","name":"Altes Werkzeug"}],
 "packages":["htop","nodejs"],
 "printers":[{"name":"Brother_Buero","model":"Brother MFC-L8690CDW series","uuid":"e3248000-80ce-11db-8000-30055c773bcf","default":true},
             {"name":"HP_DeskJet_2700","model":"HP DeskJet 2700 series","uuid":"5b0a5c4e-1d2f-4a51-9e2a-0c3d4e5f6a7b"},
             {"name":"Werkstatt","model":"Epson ET-2850","uuid":"11111111-2222-3333-4444-555555555555"},
             {"name":"Plotter","model":"HP DesignJet 500"}],
 "byHand":[{"name":"LocalSend","detail":"AppImage von github:localsend/localsend"}],
 "look":["dein Desktop: Leisten, Farben, Icons, Hintergrund und Sperrbildschirm","2 eigene Profile","1 eigenes Hintergrundbild"]}
JSON
tar -czf "$ziel" -C "$work" .
