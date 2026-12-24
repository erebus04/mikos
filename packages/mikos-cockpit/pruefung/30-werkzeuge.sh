# shellcheck shell=bash disable=SC2034,SC2154,SC2168
# Prüfung im Paketbau von MikOS Cockpit: Textausgaben der Übersicht; die Werkzeuge der System-Seite lehnen ab, was sie nicht kennen.
# Eingelesen von check() im PKGBUILD, in der Reihenfolge der Nummern und in derselben Funktion: Variablen (local)
# gelten in den folgenden Teilen weiter; „return 1“ bricht den Bau ab.

  # Was die Übersicht aus diesen Dateien liest, steht auch in der Textausgabe.
  local printed
  printed=$(HOME="$srcdir/home" XDG_DATA_HOME="$srcdir/home/.local/share" XDG_CONFIG_HOME="$srcdir/home/.config" \
            MIKOS_COCKPIT_DEFAULTS="$_root/branding/defaults.conf" "$app" --uebersicht)
  grep -qxF 'Wallpaper: 3840x2160' <<< "$printed" && grep -qxF 'Layout:    MikOS-Standard (Leiste unten, schwebend)' <<< "$printed" \
    && grep -qxF 'Theme:     Eigene Zusammenstellung' <<< "$printed" \
    || { echo "$printed"; echo "mikos-cockpit: Die Übersicht erkennt Wallpaper, Leisten oder Theme nicht wie erwartet." >&2; return 1; }
  # Der Bericht für die Fehlersuche: Fassung, Sitzung (im Bau keine), die erkannte Leiste – und kein Pfad aus dem Benutzerordner.
  printed=$(HOME="$srcdir/home" XDG_DATA_HOME="$srcdir/home/.local/share" XDG_CONFIG_HOME="$srcdir/home/.config" \
            XDG_CURRENT_DESKTOP='' MIKOS_COCKPIT_DEFAULTS="$_root/branding/defaults.conf" "$app" --bericht)
  grep -q '^MikOS Cockpit [0-9]' <<< "$printed" && grep -q 'keine Plasma-Sitzung$' <<< "$printed" \
    && grep -qxF 'Leisten:   bottom · volle Breite · Höhe 44 · schwebend · Ausblenden: none · Inhalt 2/0/2' <<< "$printed" \
    && ! grep -qF "$srcdir" <<< "$printed" \
    || { echo "$printed"; echo "mikos-cockpit: Der Bericht für die Fehlersuche sieht nicht aus wie erwartet." >&2; return 1; }
  # Die Werkzeuge der System-Seite: Syntax, und dass sie Unbekanntes ablehnen, ohne etwas zu tun
  bash -n "$_app/helper/system-aendern" && bash -n "$_app/helper/snapshots-lesen" && bash -n "$_app/helper/bootmenue-lesen" \
    || { echo "mikos-cockpit: Die Werkzeuge der System-Seite haben Syntaxfehler." >&2; return 1; }
  if bash "$_app/helper/system-aendern" quatsch 2> /dev/null || bash "$_app/helper/snapshots-lesen" egal 2> /dev/null \
     || bash "$_app/helper/bootmenue-lesen" egal 2> /dev/null; then
    echo "mikos-cockpit: Die Werkzeuge nehmen unbekannte Befehle an." >&2; return 1
  fi
  # Aktualisieren und Bootmenü: feste Befehle, nur bekannte Kernel
  if bash "$_app/helper/system-aendern" aktualisieren --dbonly 2> /dev/null \
     || bash "$_app/helper/system-aendern" standard-kernel 2> /dev/null \
     || bash "$_app/helper/system-aendern" standard-kernel mainline 2> /dev/null \
     || bash "$_app/helper/system-aendern" standard-kernel lts extra 2> /dev/null \
     || bash "$_app/helper/system-aendern" bootmenue-eintragen /boot 2> /dev/null; then
    echo "mikos-cockpit: Das Werkzeug nimmt beim Aktualisieren oder beim Bootmenü Angaben an, die es ablehnen soll." >&2; return 1
  fi
  # Update, während die Paketquelle gerade aktualisiert wird: Antwortet sie mit 404, versucht das Werkzeug es
  # genau einmal noch; bei jedem anderen Fehler nicht. Geprüft wird der Abschnitt „pacman-syu“ des Werkzeugs
  # mit einem nachgestellten pacman, das je Fall beim ersten, bei jedem oder bei keinem Lauf mit 404 endet.
  sed -n '/^# >>> pacman-syu/,/^# <<< pacman-syu/p' "$_app/helper/system-aendern" > "$srcdir/syu.sh"
  grep -q '^pacman_syu()' "$srcdir/syu.sh" || { echo "mikos-cockpit: Der Abschnitt pacman-syu fehlt im Werkzeug." >&2; return 1; }
  mkdir -p "$srcdir/syu"
  cat > "$srcdir/syu/pacman" <<'ATTRAPPE'
#!/bin/sh
n=$(( $(cat "$SYU_ZAEHLER" 2> /dev/null || echo 0) + 1 )); echo "$n" > "$SYU_ZAEHLER"
case "$SYU_FALL:$n" in
  einmal404:1 | immer404:*) echo "error: failed retrieving file 'mikos-cockpit-1-1-x86_64.pkg.tar.zst' from github.com : The requested URL returned error: 404" >&2; exit 1 ;;
  konflikt:*) echo "error: failed to prepare transaction (conflicting dependencies)" >&2; exit 1 ;;
esac
echo "there is nothing to do"
ATTRAPPE
  printf '#!/bin/sh\necho "$1" >> "$SYU_PAUSEN"\n' > "$srcdir/syu/sleep"
  chmod 755 "$srcdir/syu/pacman" "$srcdir/syu/sleep"
  local fall soll_rc soll_laeufe ist_rc
  while read -r fall soll_rc soll_laeufe; do
    : > "$srcdir/syu/zaehler"; : > "$srcdir/syu/pausen"
    ist_rc=0
    ( export PATH="$srcdir/syu:$PATH" SYU_FALL="$fall" SYU_ZAEHLER="$srcdir/syu/zaehler" SYU_PAUSEN="$srcdir/syu/pausen"
      set -euo pipefail; PACMAN=(pacman); . "$srcdir/syu.sh"; pacman_syu ) > "$srcdir/syu/aus.txt" 2>&1 || ist_rc=$?
    if [[ $ist_rc != "$soll_rc" || $(cat "$srcdir/syu/zaehler") != "$soll_laeufe" \
          || $(grep -c . "$srcdir/syu/pausen") != $(( soll_laeufe - 1 )) ]]; then
      cat "$srcdir/syu/aus.txt"
      echo "mikos-cockpit: Update mit nachgestellter Paketquelle, Fall „$fall“: Rückgabe $ist_rc (erwartet $soll_rc), $(cat "$srcdir/syu/zaehler") Läufe (erwartet $soll_laeufe)." >&2
      return 1
    fi
  done <<< $'gut 0 1\neinmal404 0 2\nimmer404 1 2\nkonflikt 1 1'
  if grep -q 'Zweiter Versuch' "$srcdir/syu/aus.txt"; then   # die Ausgabe des letzten Falls (anderer Fehler)
    echo "mikos-cockpit: zweiter Versuch auch bei einem anderen Fehler." >&2; return 1
  fi
  # Drucker: nur dnssd-Adressen mit UUID, keine Namen, die wie Optionen aussehen
  if bash "$_app/helper/system-aendern" drucker-einrichten ipp://192.168.1.2/ipp/print Drucker 2> /dev/null \
     || bash "$_app/helper/system-aendern" drucker-einrichten 'dnssd://X._ipp._tcp.local/?uuid=e3248000-80ce-11db-8000-30055c773bcf' -x 2> /dev/null \
     || bash "$_app/helper/system-aendern" drucker-entfernen -x 2> /dev/null; then
    echo "mikos-cockpit: Das Werkzeug nimmt Drucker-Angaben an, die es ablehnen soll." >&2; return 1
  fi
  # Vela: nur das feste Paket, keine Argumente
  if bash "$_app/helper/system-aendern" vela-installieren firefox 2> /dev/null \
     || bash "$_app/helper/system-aendern" vela-entfernen linux 2> /dev/null; then
    echo "mikos-cockpit: Das Werkzeug nimmt bei Vela Argumente an." >&2; return 1
  fi
  # USB-Geräte (0.49): nur Anschlüsse und Kennungen, keine Pfade und nichts Weiteres
  if bash "$_app/helper/system-aendern" usb-verbinden ../../block/sda 2> /dev/null \
     || bash "$_app/helper/system-aendern" usb-verbinden usb1 2> /dev/null \
     || bash "$_app/helper/system-aendern" usb-verbinden 1-1:1.0 2> /dev/null \
     || bash "$_app/helper/system-aendern" usb-wach '046d:c548"' an 2> /dev/null \
     || bash "$_app/helper/system-aendern" usb-wach 046d:c548 vielleicht 2> /dev/null; then
    echo "mikos-cockpit: Das Werkzeug nimmt bei USB-Geräten Angaben an, die es ablehnen soll." >&2; return 1
  fi
  # Ersatz für Windows-Programme (0.49): Gibt es die genannten Pakete noch? Nur ein Hinweis – eines fehlt, wenn Arch es umbenennt
  local paket   # steam (multilib) und Helium (eigene Paketquelle) kennt der Bauplatz nicht
  while read -r paket; do
    [[ $paket == steam || $paket == helium-browser-bin ]] || pacman -Si "$paket" > /dev/null 2>&1 || echo "Hinweis: fremde-programme.txt nennt $paket – das gibt es in den Paketquellen hier nicht."
  done < <(grep -v '^#' "$_app/core/data/fremde-programme.txt" | awk -F'|' 'NF > 3 {print $4}' | tr ' ' '\n' | grep -v '\..*\.' | grep . | sort -u)
  # Hardware (0.18): nur Regeln aus der Regeldatei, keine Paketnamen oder Optionen
  if bash "$_app/helper/system-aendern" hardware-einrichten 2> /dev/null \
     || bash "$_app/helper/system-aendern" hardware-einrichten gibtsnicht 2> /dev/null \
     || bash "$_app/helper/system-aendern" hardware-einrichten -Syu 2> /dev/null \
     || bash "$_app/helper/system-aendern" treiber-pakete mesa 2> /dev/null; then
    echo "mikos-cockpit: Das Werkzeug nimmt bei der Hardware Angaben an, die es ablehnen soll." >&2; return 1
  fi
