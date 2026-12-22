# shellcheck shell=bash disable=SC2034,SC2154,SC2168
# Prüfung im Paketbau von MikOS Cockpit: Benutzerordner und Attrappen für den Selbsttest: Plasma, Paketwerkzeuge, Netz, Themes, Profile.
# Eingelesen von check() im PKGBUILD, in der Reihenfolge der Nummern und in derselben Funktion: Variablen (local)
# gelten in den folgenden Teilen weiter; „return 1“ bricht den Bau ab.

  # Oberfläche: ohne Bildschirm laden, jede Seite einmal öffnen, auf der Übersicht eine Einstellung
  # auf die Vorgabe setzen, auf der Wallpaper-Seite ein eigenes Bild zuschneiden, setzen und zurücknehmen, eine Diashow einstellen,
  # auf der Layout-Seite ein Layout anwenden und zurücknehmen, ein eigenes sichern und anwenden,
  # auf der Theme-Seite ein Theme sichern, anwenden, exportieren, importieren und löschen, auf der
  # Profil-Seite ein Profil sichern, ein anderes anwenden und zurücknehmen. Statt der Plasma-Werkzeuge stehen Attrappen im Pfad, die
  # nur mitschreiben, womit sie aufgerufen werden. Schlägt fehl, wenn QML, Kirigami und die
  # Programmlogik nicht zusammenpassen.
  install -dm755 "$srcdir/stubs"
  local tool
  for tool in plasma-apply-wallpaperimage kwriteconfig6 plasma-apply-colorscheme plasma-apply-desktoptheme \
              plasma-apply-cursortheme plasma-apply-lookandfeel plasma-changeicons mikos-look pkexec gsettings flatpak; do
    printf '#!/bin/sh\necho "%s $*" >> "%s"\n' "$tool" "$calls" > "$srcdir/stubs/$tool"
    chmod 755 "$srcdir/stubs/$tool"
  done
  # Layout-Seite: Plasma selbst wird ebenfalls gespielt. Die Attrappe für busctl legt das Skript
  # ab, das Plasma bekäme, tut bei einem Layout so, als habe Plasma daraufhin seine Leisten neu
  # geschrieben, und antwortet wie Plasma ohne Meldung. Das Skript für „Rückgängig“ der
  # Wallpaper-Seite landet in einer eigenen Datei. systemctl (Arbeitsfläche anhalten und starten)
  # schreibt nur mit.
  local applets="$srcdir/home/.config/plasma-org.kde.plasma.desktop-appletsrc" script="$srcdir/layout-script.js"
  local undo_script="$srcdir/wallpaper-undo.js" slide_script="$srcdir/wallpaper-slideshow.js"
  cat > "$srcdir/stubs/busctl" <<STUB
#!/bin/sh
echo "busctl \$1 \$2 \$3 \$4 \$5 \$6 \$7" >> "$calls"
if [ "\$6" = evaluateScript ]; then
  case "\$8" in
    "var vorher"*) printf '%s' "\$8" > "$undo_script" ;;
    "var modul"*) printf '%s' "\$8" > "$slide_script" ;;
    *) printf '%s' "\$8" > "$script"; echo "nach dem Wechsel" > "$applets" ;;
  esac
  echo 's ""'
fi
STUB
  # „systemctl show“ (nur lesend, Seite Drucker) beantwortet die Attrappe aus testdata/system-beispiel.sh
  # (seit 0.41 ebenso „list-units --failed“ für die Seite Zustand – gelesen wird bei jedem Einlesen, gezählt wird es nicht)
  printf '#!/bin/sh\ncase "$1 $2" in "show "*|"list-units "*|"--user list-units") exec "%s" "$@" ;; esac\necho "systemctl $*" >> "%s"\n' \
    "$srcdir/system-beispiel/stubs/systemctl" "$calls" > "$srcdir/stubs/systemctl"
  # System-Seite: die Suche nach Updates findet zwei (ohne Netz)
  printf '#!/bin/sh\necho "checkupdates $*" >> "%s"\nprintf "mesa 1:25.3.2-1 -> 1:25.3.3-1\\nfirefox 146.0-1 -> 146.0.1-1\\nmikos-cockpit 0.1.0.r1-1 -> 99.0.0.r2-1\\n"\n' "$calls" > "$srcdir/stubs/checkupdates"
  # „Was ist neu“ (seit 0.36): Die Update-Suche fragt mit curl nach den Meldungen von Arch Linux und – weil ein
  # Paket von MikOS ansteht – nach den Neuigkeiten zu MikOS. Die Attrappe antwortet ohne Netz: eine Meldung von
  # heute, eine mit fremdem Verweis (muss wegfallen), und Neuigkeiten für die Fassungen 99.0.0 und 100.0.0
  # (die zweite liegt über dem, was das Update bringt, und darf nicht erscheinen).
  cat > "$srcdir/stubs/curl" <<STUB
#!/bin/sh
# eine Angabe (-w) enthält einen Zeilenumbruch; und die ganze Zeile in einem Stück schreiben, weil zwei Abrufe
# zugleich laufen können (sonst geraten ihre Zeilen ineinander)
zeile=\$(printf '%s' "curl \$*" | tr '\\n' ' '); echo "\$zeile" >> "$calls"
case "\$*" in
  *"-- https://archlinux.org/feeds/news/")
    echo "<rss><channel><item><title>Probe: manual intervention &amp; more</title><link>https://archlinux.org/news/probe-meldung/</link><pubDate>\$(LC_ALL=C date -u -R)</pubDate></item>"
    echo "<item><title>Fremd</title><link>https://example.org/news/x/</link><pubDate>\$(LC_ALL=C date -u -R)</pubDate></item></channel></rss>" ;;
  *"-- https://raw.githubusercontent.com/erebus04/mikos/main/apps/mikos-cockpit/core/data/neuigkeiten.json")
    echo '[{"version":"100.0.0","datum":"2027-01-01","titel":"Zu neu","punkte":["x"]},{"version":"99.0.0","datum":"2026-12-31","titel":"Probe","punkte":["eins","zwei"]}]' ;;
  # Update-Ampel (seit 0.40): die Probe hat bestanden; mesa steht in der geprüften Fassung an, firefox neuer als
  # geprüft, mikos-cockpit gehört (hier) nicht zur Probe – das ergibt Gelb.
  *"-- https://raw.githubusercontent.com/erebus04/mikos-repo/ampel/stand.json")
    echo '{"format":1,"zeit":1797600000,"ergebnis":"bestanden","lauf":7,"pakete":{"mesa":"1:25.3.3-1","firefox":"146.0-1","linux":"7.3.9.arch1-1"}}' ;;
  # Fundstücke (seit 0.46): das neueste Release eines Projekts
  *"-- https://raw.githubusercontent.com/erebus04/mikos/fundstuecke-stand/stand.json")
    echo '{"format":1,"zeit":1797900000,"releases":{"https://github.com/flectar/mail":{"fassung":"v9.9","datum":"2026-12-20","zeit":1797700000}}}' ;;
  *) echo "curl: unerwarteter Aufruf" >&2; exit 22 ;;
esac
STUB
  # … und bei Flatpak eines, für eine App, die nur für den Benutzer installiert ist (seit 0.35.3 steht es
  # in derselben Liste). Alle anderen Aufrufe schreibt die Attrappe wie bisher nur mit.
  printf '#!/bin/sh\necho "flatpak $*" >> "%s"\ncase "$*" in "remote-ls --updates --user "*) printf "org.example.Probe\\tProbe-App\\t2.0\\n" ;; esac\n' "$calls" > "$srcdir/stubs/flatpak"
  # Seite „Installieren“ (seit 0.38): Die Beispieldaten stellen ein Live-System nach, samt Installer-Attrappe
  # (testdata/system-beispiel.sh). Gestartet wird er über sudo – hier eine Attrappe, die den Aufruf mitschreibt
  # und ihn dann ohne Rechtewechsel ausführt.
  printf '#!/bin/sh\necho "sudo $*" >> "%s"\n[ "$1" = -n ] && shift\nexec "$@"\n' "$calls" > "$srcdir/stubs/sudo"
  # systemd-inhibit (hält den Rechner beim Installieren wach): die Schalter überspringen, den Rest ausführen
  printf '#!/bin/sh\nwhile [ "${1#--}" != "$1" ]; do shift; done\nexec "$@"\n' > "$srcdir/stubs/systemd-inhibit"
  chmod 755 "$srcdir/stubs/busctl" "$srcdir/stubs/systemctl" "$srcdir/stubs/checkupdates" "$srcdir/stubs/flatpak" "$srcdir/stubs/curl" "$srcdir/stubs/sudo" "$srcdir/stubs/systemd-inhibit"
  install -dm755 "$srcdir/home/.config"
  # Sicherung (seit 0.41): Kup ist eingerichtet, hat aber noch nie gesichert
  printf '[Kup settings]\nBackups enabled=true\nNumber of backups=1\n\n[Plan/1]\nDescription=Dokumente\n' > "$srcdir/home/.config/kuprc"
  # Die Leisten-Datei, wie Plasma sie schreibt: das MikOS-Wallpaper als Hintergrund und eine Leiste
  # unten. Daraus zeichnet die Übersicht ihre Vorschau.
  local before="$srcdir/applets.before"
  printf '[Containments][1]\nactivityId=probe\nlastScreen=0\nplugin=org.kde.plasma.folder\nlocation=0\n[Containments][1][Wallpaper][org.kde.image][General]\nImage=file://%s\n[Containments][2]\nplugin=org.kde.panel\nlocation=4\nlastScreen=0\n[Containments][2][Applets][3]\nplugin=org.kde.plasma.kickoff\n[Containments][2][Applets][4]\nplugin=org.kde.plasma.icontasks\n[Containments][2][Applets][5]\nplugin=org.kde.plasma.systemtray\n[Containments][2][Applets][6]\nplugin=org.kde.plasma.digitalclock\n' \
    "$_root/branding/wallpaper/MikOS/contents/images/3840x2160.png" > "$applets"
  cp "$applets" "$before"
  # Theme-Seite: ein eingestelltes Aussehen, dessen Bestandteile "installiert" sind. Der Selbsttest
  # sichert es als Theme, wendet es an, exportiert es, importiert die Datei und löscht das Importierte.
  local data="$srcdir/home/.local/share" exported="$srcdir/home/export/selbsttest.json"
  printf '[General]\nColorScheme=Probe\n[Icons]\nTheme=ProbeIcons\n[KDE]\nwidgetStyle=Fusion\n' > "$srcdir/home/.config/kdeglobals"
  printf '[Theme]\nname=default\n' > "$srcdir/home/.config/plasmarc"
  install -dm755 "$data/color-schemes" "$data/icons/ProbeIcons"
  printf '[Colors:Window]\nBackgroundNormal=36,41,50\nForegroundNormal=216,222,233\n[Colors:View]\nBackgroundNormal=46,52,64\n[Colors:Selection]\nBackgroundNormal=108,180,238\n' \
    > "$data/color-schemes/Probe.colors"
  printf '[Icon Theme]\nName=ProbeIcons\n' > "$data/icons/ProbeIcons/index.theme"
  local share="$srcdir/share"
  rm -rf "$share"
  # Hell/Dunkel: die helle Darstellung "installiert", mit den Namen aus den Vorgaben (der Plasma-Stil ist
  # in beiden Darstellungen derselbe)
  install -dm755 "$data/plasma/desktoptheme/MikOS" "$data/icons/MikOS-Light" \
    "$share/themes/Breeze/gtk-4.0/assets" "$share/themes/Breeze/gtk-3.0"
  cp "$_root/branding/color-schemes/MikOSLight.colors" "$data/color-schemes/MikOSLight.colors"
  printf '[Icon Theme]\nName=MikOS-Light\n' > "$data/icons/MikOS-Light/index.theme"
  # GTK: Breeze für beide Darstellungen (folgt dem Farbschema); in ~/.config/gtk-4.0 liegt, was Plasma anlegt
  printf '/* Breeze */\n' > "$share/themes/Breeze/gtk-4.0/gtk.css"
  printf 'png\n' > "$share/themes/Breeze/gtk-4.0/assets/knopf.png"
  printf '/* Breeze, GTK 3 */\n' > "$share/themes/Breeze/gtk-3.0/gtk.css"
  install -Dm644 /dev/stdin "$srcdir/home/.config/gtk-4.0/gtk.css" <<< "@import 'colors.css';"
  # Profil-Seite: ein vorbereitetes Profil „Abend“ – helle Darstellung, Akzentfarbe Grün, ein anderer
  # Sperrbildschirm und die Leiste oben. Der Selbsttest wendet es an und nimmt den Wechsel zurück.
  local profile="$data/mikos-cockpit/profiles/abend"
  install -dm755 "$profile"
  printf '{"format":1,"name":"Abend","created":1700000000,"components":{"color-scheme":"MikOSLight","plasma-theme":"MikOS","icons":"MikOS-Light","gtk-theme":"Breeze","widget-style":"Breeze"},"accent":"#a3be8c","lock":{"plugin":"org.kde.image","image":"file:///abend.png"},"layout":""}\n' \
    > "$profile/profil.json"
  sed 's/^location=4$/location=3/' "$before" > "$profile/plasma-org.kde.plasma.desktop-appletsrc"
  # Ein eigenes Theme, dessen Icons hier fehlen: Die Theme-Seite ermittelt das Paket dazu und
  # „installiert“ es (pkexec ist eine Attrappe).
  install -Dm644 /dev/stdin "$data/mikos-cockpit/themes/fehlt.json" <<'JSON'
{"format":1,"name":"Fehlt","components":{"icons":"MikOS-Fehlt","color-scheme":"Probe"}}
JSON
  # Anmeldebildschirm (Plasma Login Manager): Vorgaben, die auf ein Werkzeug „von mikos-settings“ zeigen (eine
  # Attrappe, aufgerufen über die Attrappe für pkexec), und eine Einstellungsdatei ohne eigenes Bild
  local probe_defaults="$srcdir/defaults-probe.conf" login_conf="$srcdir/plasmalogin.conf"
  printf '[Greeter]\nShowClock=true\n' > "$login_conf"
  printf '#!/bin/sh\nexit 0\n' > "$srcdir/stubs/anmeldung-hintergrund"
  chmod 755 "$srcdir/stubs/anmeldung-hintergrund"
  sed -e "s|^LOGIN_CONFIG=.*|LOGIN_CONFIG=\"$login_conf\"|" \
      -e "s|^LOGIN_BACKGROUND_TOOL=.*|LOGIN_BACKGROUND_TOOL=\"$srcdir/stubs/anmeldung-hintergrund\"|" \
      "$_root/branding/defaults.conf" > "$probe_defaults"
  grep -qxF "LOGIN_BACKGROUND_TOOL=\"$srcdir/stubs/anmeldung-hintergrund\"" "$probe_defaults" \
    && grep -qxF "LOGIN_CONFIG=\"$login_conf\"" "$probe_defaults" \
    || { echo "mikos-cockpit: Die Vorgaben für den Selbsttest ließen sich nicht anlegen." >&2; return 1; }
  # System-Seite: die Werkzeuge (system-aendern, snapshots-lesen) als Attrappen; aufgerufen werden
  # sie über die Attrappe für pkexec, die nur mitschreibt
  install -d "$srcdir/werkzeuge"
  printf '#!/bin/sh\nexit 0\n' > "$srcdir/werkzeuge/system-aendern"
  printf '#!/bin/sh\nexit 0\n' > "$srcdir/werkzeuge/snapshots-lesen"
  chmod 755 "$srcdir/werkzeuge/system-aendern" "$srcdir/werkzeuge/snapshots-lesen"
  install -m644 "$_app/helper/hardware-regeln" "$srcdir/werkzeuge/hardware-regeln"
  printf 'SYSTEM_TOOL_DIR="%s"\n' "$srcdir/werkzeuge" >> "$probe_defaults"
  rm -f "$script" "$undo_script" "$slide_script"
  : > "$calls"
  install -Dm644 "$image" "$srcdir/home/Bilder/Mein Testbild.png"
  # Fundstücke: der letzte Besuch liegt lange zurück, damals gab es nur einen Eintrag
  install -Dm644 /dev/stdin "$srcdir/home/.local/share/mikos-cockpit/fundstuecke-besuch.json" <<< '{"besucht":1700000000,"namen":["Flectar Mail"]}'
