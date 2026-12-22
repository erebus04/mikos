# shellcheck shell=bash disable=SC2034,SC2154,SC2168
# Prüfung im Paketbau von MikOS Cockpit: Die Läufe der Oberfläche: Notebook-Daten, der große Selbsttest, der Update-Hinweis.
# Eingelesen von check() im PKGBUILD, in der Reihenfolge der Nummern und in derselben Funktion: Variablen (local)
# gelten in den folgenden Teilen weiter; „return 1“ bricht den Bau ab.

  # Zweiter Datensatz für die Seite System: ein Notebook, auf dem alles eingerichtet ist und nichts
  # aufzuräumen (testdata/system-notebook.sh – mit solchen Daten fror die Seite am 12.12.2026 ein).
  # Die Beispieldaten oben decken den Fall „alles in Ordnung“ nicht ab.
  local nbdemo="$srcdir/system-notebook"
  bash "$_app/testdata/system-notebook.sh" "$nbdemo" > /dev/null
  bash "$_app/testdata/software-daten.sh" "$nbdemo"
  printed=$(MIKOS_COCKPIT_DEFAULTS="$srcdir/regeln.conf" MIKOS_COCKPIT_SYSTEM_ROOT="$nbdemo/root" PATH="$nbdemo/stubs:$PATH" "$app" --system)
  [[ $(grep -c '^Hardware: .*: eingerichtet$' <<< "$printed") == 11 ]] && ! grep -q '^Hardware: .*fehlt' <<< "$printed" \
    && grep -qxF 'Bootmenü:        MikOS (/boot/limine.conf): linux, linux-lts' <<< "$printed" \
    && grep -qxF 'Verwaist:        keine Pakete' <<< "$printed" \
    && grep -qxF 'Hardware:        Energie – Energieprofile für Notebooks: eingerichtet' <<< "$printed" \
    && grep -qxF '  Verwaltung:    Energieprofile von Plasma (power-profiles-daemon 0.30-1)' <<< "$printed" \
    && grep -qxF '  BAT0:          99 %, lädt nicht, Zustand 76 %, 212 Ladezyklen' <<< "$printed" \
    && grep -qxF '  Ladegrenze:    bietet das Gerät nicht an' <<< "$printed" \
    || { echo "$printed"; echo "mikos-cockpit: Die Notebook-Daten ergeben nicht den erwarteten Stand." >&2; return 1; }
  mkdir -p "$srcdir/home-nb" "$srcdir/run"
  if ! HOME="$srcdir/home-nb" XDG_DATA_HOME="$srcdir/home-nb/.local/share" XDG_CONFIG_HOME="$srcdir/home-nb/.config" \
       XDG_RUNTIME_DIR="$srcdir/run" PATH="$nbdemo/stubs:$PATH" MIKOS_COCKPIT_SYSTEM_ROOT="$nbdemo/root" \
       MIKOS_COCKPIT_DEFAULTS="$srcdir/regeln.conf" QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software \
       timeout 120 "$app" --selftest > "$srcdir/selftest-nb.log" 2>&1 \
     || ! grep -q 'Selbsttest System: 2 Kernel, 1 Grafikkarte(n) (Intel/i915), 0 verwaiste Pakete' "$srcdir/selftest-nb.log"; then
    cat "$srcdir/selftest-nb.log"
    echo "mikos-cockpit: Der Selbsttest mit den Notebook-Daten scheitert (siehe oben)." >&2
    return 1
  fi
  if ! HOME="$srcdir/home" XDG_DATA_HOME="$srcdir/home/.local/share" XDG_CONFIG_HOME="$srcdir/home/.config" \
       XDG_RUNTIME_DIR="$srcdir/run" PATH="$srcdir/stubs:$sysdemo/stubs:$PATH" XDG_DATA_DIRS="$share:/usr/local/share:/usr/share" \
       MIKOS_COCKPIT_SYSTEM_ROOT="$sysdemo/root" \
       MIKOS_COCKPIT_SELFTEST_ACCENT='#bf616a' MIKOS_COCKPIT_SELFTEST_APPEARANCE=light \
       QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software \
       MIKOS_COCKPIT_DEFAULTS="$probe_defaults" \
       MIKOS_COCKPIT_SELFTEST_APPLY="$srcdir/home/Bilder/Mein Testbild.png" \
       MIKOS_COCKPIT_SELFTEST_LAYOUT=fokus MIKOS_COCKPIT_SELFTEST_RESET=widget-style MIKOS_COCKPIT_SELFTEST_INSTALL=1 \
       MIKOS_COCKPIT_SELFTEST_PROFILE=abend MIKOS_COCKPIT_SELFTEST_MISSING=saved:fehlt \
       MIKOS_COCKPIT_SELFTEST_THEME="$exported" MIKOS_COCKPIT_CHANGE_ICONS="$srcdir/stubs/plasma-changeicons" \
       timeout 180 "$app" --selftest "$_app/testdata/flatpak/probe.flatpak" > "$out" 2>&1; then
    cat "$out"
    echo "mikos-cockpit: Die Oberfläche lässt sich nicht laden (siehe oben)." >&2
    return 1
  fi
  # Update-Hinweis (seit 0.29): Die kleine Oberfläche für die Taskleiste muss sich laden lassen.
  local hin="$srcdir/hinweis.txt"
  if ! HOME="$srcdir/home" XDG_RUNTIME_DIR="$srcdir/run" QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software \
       timeout 60 "$app" --hinweis --selftest > "$hin" 2>&1 \
     || ! grep -q 'Selbsttest Hinweis: geladen; ' "$hin" \
     || grep -F 'qrc:/qt/qml/io/github/erebus04/mikoscockpit/' "$hin"; then
    cat "$hin"
    echo "mikos-cockpit: Der Update-Hinweis lässt sich nicht laden (siehe oben)." >&2
    return 1
  fi
  grep -F 'Selbsttest Hinweis' "$hin"
  grep -q 'Selbsttest: 14 Seiten geöffnet' "$out" || { cat "$out"; echo "mikos-cockpit: Selbsttest unvollständig" >&2; return 1; }
  # Seiten bleiben beim Wechsel bestehen (seit 0.20): Der zweite Besuch zeigt dieselbe Seite.
  grep -qF 'Selbsttest Seiten: bleiben erhalten (14)' "$out" || { cat "$out"; echo "mikos-cockpit: Die Seiten bleiben beim Wechsel nicht erhalten." >&2; return 1; }
  # Fundstücke (seit 0.45.0): die mitgelieferte Liste ist gelesen, Suche und Kategorie finden etwas – die genauen Zahlen
  # prüfen die Tests des Kerns (core/src/finds.rs), damit eine neue Zeile in der Liste nicht den Paketbau ändert
  grep -qE '^Selbsttest Fundstücke: [1-9][0-9]* Einträge, davon [1-9][0-9]* in [1-9][0-9]* Sammlung(en)?, [1-9][0-9]* mit AppImage, Kategorien: .+, geprüft am [0-9]{2}\.[0-9]{2}\.[0-9]{4}$' "$out" \
    && grep -qE '^Selbsttest Fundstücke-Suche: kalender → [1-9][0-9]* \(.+\) \| 3D-Druck und CAD → [1-9][0-9]* \(.+\)$' "$out" \
    || { cat "$out"; echo "mikos-cockpit: Die Seite Fundstücke zeigt nicht, was in der Liste steht." >&2; return 1; }
  # … die Releases dazu, und was seit dem letzten Besuch neu ist; „Aufnehmen“, während die Seite AppImages gerade liest
  # (bis 0.45 ging die Adresse dabei verloren)
  grep -qE '^Selbsttest Fundstücke-Stand: Flectar Mail v9\.9 vom 20\.12\.2026 fassung; neu: [1-9][0-9]*$' "$out" \
    && grep -qxF 'Selbsttest Aufnehmen: Feld „https://github.com/beispiel/projekt“, nachgeschlagen' "$out" \
    && grep -q '^curl .*https://api\.github\.com/repos/beispiel/projekt/' "$calls" \
    || { grep 'Selbsttest Fundst\|Selbsttest Aufnehmen' "$out"; grep '^curl ' "$calls"; echo "mikos-cockpit: Fundstücke: Releases oder „Aufnehmen“ gehen nicht." >&2; return 1; }
  # Suche über alle Seiten (seit 0.46): tippen, wählen, zum Abschnitt springen
  grep -qxF 'Selbsttest Suche: „wartezeit“ → Wartezeit im Bootmenü (System › Kernel & Start, Abschnitt Start)' "$out" \
    && grep -qxF 'Selbsttest Suche, Sprung: Abschnitt gefunden' "$out" \
    || { grep 'Selbsttest Suche' "$out"; echo "mikos-cockpit: Die Suche (Strg+K) findet nicht, was sie soll." >&2; return 1; }
  # Kopf mit Reitern: Nichts darf über den Rand ragen – vom kleinsten Fenster bis zum Ultrawide (hier samt „Installieren“)
  grep 'Selbsttest Breiten' "$out" | cut -c1-1500
  grep -q '^Selbsttest Breiten: der Kopf passt bei 612, ' "$out" \
    || { grep 'Selbsttest Breiten' "$out"; echo "mikos-cockpit: Der Kopf des Fensters passt nicht in jede Breite." >&2; return 1; }
  # QML meldet Fehler in einzelnen Ausdrücken nur als Warnung; aus den eigenen Dateien darf im
  # Selbsttest keine kommen. (Meldungen aus Kirigami selbst bleiben unbeachtet.)
  # Ausgenommen: der Hinweis, den Qt ausgibt, wenn Kirigami eine Seite erst anlegt und dann einhängt.
  if grep -F 'qrc:/qt/qml/io/github/erebus04/mikoscockpit/' "$out" \
     | grep -vF 'Created graphical object was not placed in the graphics scene'; then
    echo "mikos-cockpit: QML meldet Fehler (siehe oben)." >&2
    return 1
  fi
