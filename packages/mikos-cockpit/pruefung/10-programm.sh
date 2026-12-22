# shellcheck shell=bash disable=SC2034,SC2154,SC2168
# Prüfung im Paketbau von MikOS Cockpit: Programm, Programmlogik, Zuschnitt und die Aufrufe ohne Oberfläche.
# Eingelesen von check() im PKGBUILD, in der Reihenfolge der Nummern und in derselben Funktion: Variablen (local)
# gelten in den folgenden Teilen weiter; „return 1“ bricht den Bau ab.

  # Das Paket ist für alle x86-64-Rechner gedacht (Arch baut für x86-64 ohne Stufe). Übersetzt
  # makepkg nicht eigens für den eigenen Rechner (-march=native, target-cpu=native), dürfen im
  # Programm keine AVX-512-Befehle stehen.
  if [[ " $CFLAGS $CXXFLAGS $RUSTFLAGS " != *native* ]] && command -v objdump > /dev/null; then
    if objdump -d "$srcdir/target/release/mikos-cockpit" | grep -q '%zmm'; then
      echo "mikos-cockpit: Das Programm enthält AVX-512-Befehle, obwohl nicht für den eigenen Rechner gebaut wird." >&2
      return 1
    fi
  fi

  # Programmlogik
  _cargo test --release -p mikos-cockpit-core

  local app="$srcdir/target/release/mikos-cockpit"
  local out="$srcdir/selftest.log" calls="$srcdir/stubs.log"
  rm -rf "${srcdir:?}/home" "${srcdir:?}/run" "${srcdir:?}/stubs"
  install -dm700 "$srcdir/home" "$srcdir/run"

  # Zuschneiden ohne Oberfläche: 16:9 auf 32:9
  local image="$_root/branding/wallpaper/MikOS/contents/images/3840x2160.png" cropped
  cropped=$(HOME="$srcdir/home" XDG_DATA_HOME="$srcdir/home/.local/share" "$app" --crop "$image" 5120x1440 -20)
  [[ $cropped == */wallpapers/mikos-cockpit/3840x2160-5120x1440-m020.png ]] \
    || { echo "mikos-cockpit: unerwarteter Pfad des Zuschnitts: $cropped" >&2; return 1; }
  file "$cropped" | grep -q 'PNG image data, 5120 x 1440' \
    || { file "$cropped"; echo "mikos-cockpit: Der Zuschnitt hat nicht die verlangte Größe." >&2; return 1; }

  # Schalter Hell/Dunkel ohne Oberfläche (--darstellung, seit 0.35.5): Unsinn wird abgelehnt (Rückgabe 2), und ohne
  # die Vorgaben von MikOS ändert der Aufruf nichts (Rückgabe 1). Hier stehen noch keine Attrappen im Pfad – es
  # darf also auch nichts gestartet werden. Den Schalter selbst prüfen die Tests des Kerns und, mit echtem Plasma,
  # die Probe „Installation prüfen“ mit dem Haken Arbeitsfläche.
  local ende=0 wert
  for wert in quer farbton= ""; do
    ende=0
    "$app" --darstellung $wert > /dev/null 2>&1 || ende=$?
    [[ $ende == 2 ]] || { echo "mikos-cockpit: --darstellung nimmt „$wert“ an (Rückgabe $ende)." >&2; return 1; }
  done
  # Farbton (seit 0.37): ohne die Vorgaben von MikOS ändert auch er nichts (Rückgabe 1)
  ende=0
  HOME="$srcdir/home" XDG_CONFIG_HOME="$srcdir/home/.config" MIKOS_COCKPIT_DEFAULTS="$srcdir/keine-vorgaben.conf" \
    "$app" --darstellung farbton=MikOSFjord > "$srcdir/farbton.txt" 2>&1 || ende=$?
  [[ $ende == 1 ]] && grep -q 'nichts geändert' "$srcdir/farbton.txt" \
    || { cat "$srcdir/farbton.txt"; echo "mikos-cockpit: --darstellung farbton=… ohne Vorgaben: Rückgabe $ende." >&2; return 1; }
  ende=0
  HOME="$srcdir/home" XDG_CONFIG_HOME="$srcdir/home/.config" MIKOS_COCKPIT_DEFAULTS="$srcdir/keine-vorgaben.conf" \
    "$app" --darstellung hell > "$srcdir/darstellung.txt" 2>&1 || ende=$?
  [[ $ende == 1 ]] && grep -qF 'nichts geändert' "$srcdir/darstellung.txt" \
    || { cat "$srcdir/darstellung.txt"; echo "mikos-cockpit: --darstellung ohne Vorgaben: unerwartetes Ergebnis (Rückgabe $ende)." >&2; return 1; }
