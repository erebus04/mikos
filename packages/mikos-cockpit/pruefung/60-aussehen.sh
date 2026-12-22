# shellcheck shell=bash disable=SC2034,SC2154,SC2168
# Prüfung im Paketbau von MikOS Cockpit: Ergebnis des Selbsttests: Übersicht, Wallpaper, Layout, Theme, Profil.
# Eingelesen von check() im PKGBUILD, in der Reihenfolge der Nummern und in derselben Funktion: Variablen (local)
# gelten in den folgenden Teilen weiter; „return 1“ bricht den Bau ab.

  # Die Übersicht: eine einzelne Einstellung zurück auf die Vorgabe von MikOS
  grep -qF 'Selbsttest Vorgabe: „Anwendungsstil“ steht wieder auf der Vorgabe „Breeze“.' "$out" \
    && grep -qxF 'kwriteconfig6 --file kdeglobals --group KDE --key widgetStyle Breeze' "$calls" \
    || { cat "$out" "$calls"; echo "mikos-cockpit: Das Zurücksetzen auf die Vorgabe im Selbsttest hat nicht geklappt." >&2; return 1; }
  # Das Setzen: Meldung der Oberfläche, Aufrufe der Werkzeuge, die zugeschnittene Datei
  grep -qF 'Selbsttest Wallpaper: „Mein Testbild.png“ ist gesetzt als Desktop-Hintergrund und Sperrbildschirm.' "$out" \
    || { cat "$out"; echo "mikos-cockpit: Das Setzen des Wallpapers im Selbsttest hat nicht geklappt." >&2; return 1; }
  # Die Info-Seite: der Bericht lässt sich erzeugen und kopieren
  grep -q 'Selbsttest Bericht: [0-9]* Zeilen, beginnt mit „MikOS Cockpit ' "$out" \
    || { cat "$out"; echo "mikos-cockpit: Der Bericht der Info-Seite im Selbsttest fehlt." >&2; return 1; }
  # „Mehr Wallpaper“: ein Aufruf über pkexec, mit festem Paketnamen und ohne Auffrischen der Listen
  grep -qF 'Selbsttest Zusatzpaket: „archlinux-wallpaper“ ist installiert.' "$out" \
    && grep -qxF 'pkexec /usr/bin/pacman -S --needed --noconfirm --noprogressbar archlinux-wallpaper' "$calls" \
    || { cat "$out" "$calls"; echo "mikos-cockpit: Das Installieren des Zusatzpakets im Selbsttest hat nicht geklappt." >&2; return 1; }
  local set_file
  set_file=$(sed -n 's/^plasma-apply-wallpaperimage //p' "$calls")
  [[ $set_file == "$srcdir"/home/.local/share/wallpapers/mikos-cockpit/Mein-Testbild-*x*-m020.png && -f $set_file ]] \
    || { cat "$calls"; echo "mikos-cockpit: Als Desktop-Hintergrund wurde nicht der Zuschnitt gesetzt." >&2; return 1; }
  # (drei beim Setzen, drei für die Diashow, zwei beim Anwenden des Profils; beim Zurücknehmen keiner,
  # weil die Attrappen nichts schreiben und der Sperrbildschirm deshalb unverändert gilt)
  [[ $(grep -c '^kwriteconfig6 --file kscreenlockerrc ' "$calls") == 8 ]] \
    && grep -qF -- "--key Image file://$set_file" "$calls" \
    || { cat "$calls"; echo "mikos-cockpit: Der Sperrbildschirm wurde nicht wie erwartet gesetzt." >&2; return 1; }
  # Rückgängig: Plasma bekommt den Hintergrund davor (je Arbeitsfläche)
  grep -qF 'Selbsttest Wallpaper Rückgängig: Das vorherige Wallpaper ist wieder gesetzt' "$out" \
    && grep -qF "\"image\":\"file://$_root/branding/wallpaper/MikOS/contents/images/3840x2160.png\"" "$undo_script" \
    && grep -qF 'd.wallpaperPlugin = v.plugin;' "$undo_script" \
    || { cat "$out" "$undo_script"; echo "mikos-cockpit: Das Zurücknehmen des Wallpapers im Selbsttest hat nicht geklappt." >&2; return 1; }
  # Diashow aus dem Ordner des Testbilds: für den Bildschirm an seiner Stelle und den Sperrbildschirm
  grep -qF 'Selbsttest Diashow: Die Diashow läuft jetzt als Desktop-Hintergrund und Sperrbildschirm.' "$out" \
    && grep -qF 'var modul = "org.kde.slideshow";' "$slide_script" \
    && grep -qF "[\"SlidePaths\",\"$srcdir/home/Bilder/\"],[\"SlideInterval\",\"900\"]" "$slide_script" \
    && grep -qF 'var lage = {"x": 0, "y": 0};' "$slide_script" \
    && grep -qxF "kwriteconfig6 --file kscreenlockerrc --group Greeter --group Wallpaper --group org.kde.slideshow --group General --key SlidePaths $srcdir/home/Bilder/" "$calls" \
    && grep -qxF 'kwriteconfig6 --file kscreenlockerrc --group Greeter --key WallpaperPlugin org.kde.slideshow' "$calls" \
    || { cat "$out" "$slide_script"; echo "mikos-cockpit: Die Diashow im Selbsttest hat nicht geklappt." >&2; return 1; }
  # Anmeldebildschirm: der Zuschnitt über das Werkzeug übernommen, dann zurückgesetzt
  grep -qF 'Selbsttest Anmeldebildschirm: Der Anmeldebildschirm zeigt jetzt „Mein Testbild.png“' "$out" \
    && grep -qF 'Selbsttest Anmeldebildschirm zurück: Der Anmeldebildschirm zeigt wieder das Wallpaper von MikOS.' "$out" \
    && grep -qxF "pkexec $srcdir/stubs/anmeldung-hintergrund setzen $set_file" "$calls" \
    && grep -qxF "pkexec $srcdir/stubs/anmeldung-hintergrund zuruecksetzen" "$calls" \
    || { cat "$out" "$calls"; echo "mikos-cockpit: Der Anmeldebildschirm im Selbsttest hat nicht geklappt." >&2; return 1; }
  # Das Layout: angewendet (Skript „Fokus“ mit dem Startsymbol aus den MikOS-Vorgaben an Plasma
  # übergeben), dann zurückgenommen (Arbeitsfläche angehalten, Sicherung zurückgespielt, gestartet).
  grep -qF 'Selbsttest Layout: Das Layout „Fokus“ ist angewendet. Die vorherige Anordnung ist gesichert' "$out" \
    || { cat "$out"; echo "mikos-cockpit: Das Anwenden des Layouts im Selbsttest hat nicht geklappt." >&2; return 1; }
  grep -qF 'Selbsttest Rückgängig: Die vorherige Anordnung ist wiederhergestellt.' "$out" \
    || { cat "$out"; echo "mikos-cockpit: Das Zurücknehmen des Layouts im Selbsttest hat nicht geklappt." >&2; return 1; }
  grep -qF 'top.height = 30;' "$script" && grep -qF 'writeConfig("icon", "mikos-logo")' "$script" \
    || { cat "$script"; echo "mikos-cockpit: An Plasma ging nicht das erwartete Skript." >&2; return 1; }
  # (am Ende des Selbsttests: nach Layout, eigenem Layout, Profil und dessen Rücknahme wieder der Stand vom Anfang)
  cmp -s "$applets" "$before" \
    || { cat "$applets"; echo "mikos-cockpit: Die Sicherung der Leisten wurde nicht zurückgespielt." >&2; return 1; }
  # Arbeitsfläche angehalten und gestartet: Layout zurück, eigenes Layout, Profil, Profil zurück
  grep -qxF 'busctl --user call org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell evaluateScript s' "$calls" \
    && [[ $(grep -c '^systemctl --user \(is-active --quiet\|stop\|start\) plasma-plasmashell.service$' "$calls") == 12 ]] \
    || { cat "$calls"; echo "mikos-cockpit: unerwartete Aufrufe beim Layout." >&2; return 1; }
  # Die Sicherung des Layout-Wechsels ist verbraucht; je eine gibt es vom eigenen Layout, vom Profil und von dessen Rücknahme.
  [[ $(ls "$srcdir/home/.local/share/mikos-cockpit/layout-backups" 2>/dev/null | wc -l) == 3 ]] \
    || { ls -la "$srcdir/home/.local/share/mikos-cockpit/layout-backups"; echo "mikos-cockpit: unerwartete Sicherungen der Leisten." >&2; return 1; }
  # Das eigene Layout: gesichert und angewendet; der Hintergrund bleibt
  grep -qF 'Selbsttest eigenes Layout sichern: Die jetzige Anordnung ist als Layout „Selbsttest-Layout“ gesichert.' "$out" \
    && grep -qF 'Selbsttest eigenes Layout: Das Layout „Selbsttest-Layout“ ist angewendet; der Desktop-Hintergrund ist geblieben.' "$out" \
    && cmp -s "$data/mikos-cockpit/layouts/selbsttest-layout/plasma-org.kde.plasma.desktop-appletsrc" "$before" \
    || { cat "$out"; echo "mikos-cockpit: Das eigene Layout im Selbsttest hat nicht geklappt." >&2; return 1; }
  # Das Theme: gesichert, angewendet (jeder Bestandteil über sein Werkzeug), exportiert (nur Namen
  # und samt Dateien), beides importiert und wieder gelöscht, Fehlendes nachinstalliert.
  local line archive="${exported%.json}.tar.gz"
  for line in 'sichern: Der jetzige Stand ist als „Selbsttest“ gesichert.' \
              'anwenden: Das Theme „Selbsttest“ ist angewendet.' \
              "exportieren: Exportiert nach $exported." \
              "samt Dateien exportieren: Exportiert nach $archive – samt Dateien" \
              'importieren: „Selbsttest“ ist importiert' \
              'löschen: Das Theme ist gelöscht.' \
              'samt Dateien importieren: „Selbsttest“ ist importiert und steht unter den eigenen Themes.' \
              'fehlt: {"packages":["mikos-symbole"],"unknown":[],"count":1}' \
              'Fehlendes installieren: Installiert: „mikos-symbole“.'; do
    grep -qF "Selbsttest Theme $line" "$out" \
      || { cat "$out"; echo "mikos-cockpit: Selbsttest der Theme-Seite – es fehlt: $line" >&2; return 1; }
  done
  grep -qF '"color-scheme": "Probe"' "$exported" && grep -qF '"icons": "ProbeIcons"' "$exported" \
    || { cat "$exported"; echo "mikos-cockpit: Die exportierte Theme-Datei stimmt nicht." >&2; return 1; }
  # das Archiv: Theme-Datei, Farbschema, Icons – und nichts vom Globalen Design oder von Kvantum (seit 0.33)
  local listing
  listing=$(tar -tzf "$archive")
  grep -qxF './theme.json' <<< "$listing" && grep -qxF './share/color-schemes/Probe.colors' <<< "$listing" \
    && grep -qxF './share/icons/ProbeIcons/index.theme' <<< "$listing" \
    && ! grep -q 'Kvantum' <<< "$listing" \
    && ! grep -q 'look-and-feel' <<< "$listing" \
    && grep -qxF 'pkexec /usr/bin/pacman -S --needed --noconfirm --noprogressbar mikos-symbole' "$calls" \
    || { echo "$listing"; echo "mikos-cockpit: Das Archiv samt Dateien sieht nicht aus wie erwartet." >&2; return 1; }
  # (dazu der Stand, den die Übersicht vor dem Zurücksetzen festgehalten hat)
  [[ $(ls "$data/mikos-cockpit/themes" | tr '\n' ' ') == "fehlt.json selbsttest.json vor-dem-letzten-wechsel.json " ]] \
    || { ls "$data/mikos-cockpit/themes"; echo "mikos-cockpit: unerwartete Dateien unter den eigenen Themes." >&2; return 1; }
  grep -qxF 'plasma-apply-colorscheme Probe' "$calls" && grep -qxF 'plasma-apply-desktoptheme default' "$calls" \
    && grep -qxF 'plasma-changeicons ProbeIcons' "$calls" \
    && grep -qxF 'kwriteconfig6 --file kdeglobals --group KDE --key widgetStyle Fusion' "$calls" \
    || { cat "$calls"; echo "mikos-cockpit: unerwartete Aufrufe beim Anwenden des Themes." >&2; return 1; }
  # Die Akzentfarbe: für Plasma festgehalten und eingerechnet. Qt-Programme zeichnet Breeze, das dem Farbschema
  # folgt; unter ~/.config/Kvantum entsteht nichts.
  grep -qF 'Selbsttest Akzentfarbe: Die Akzentfarbe ist jetzt #bf616a.' "$out" \
    && grep -qxF 'kwriteconfig6 --file kdeglobals --group General --key AccentColor 191,97,106' "$calls" \
    && grep -qxF 'plasma-apply-colorscheme --accent-color #bf616a' "$calls" \
    && ! grep -qF 'MikOSAkzent' "$calls" && ! grep -F 'Selbsttest Akzentfarbe' "$out" | grep -qF 'Kvantum' \
    && [[ ! -e "$srcdir/home/.config/Kvantum" ]] \
    || { cat "$out" "$calls"; echo "mikos-cockpit: Das Setzen der Akzentfarbe im Selbsttest hat nicht geklappt." >&2; return 1; }
  # Hell/Dunkel: vier Einstellungen der hellen Darstellung, Flatpak und GNOME-Einstellungen; in ~/.themes entsteht
  # keine Kopie (sie hätte Vorrang vor dem System), die gtk.css von Plasma für GTK 4 bleibt unberührt.
  local light_calls='plasma-apply-colorscheme MikOSLight
plasma-apply-desktoptheme MikOS
plasma-changeicons MikOS-Light
busctl --user call org.kde.GtkConfig /GtkConfig org.kde.GtkConfig setGtkTheme s
flatpak override --user --unset-env=GTK_THEME
gsettings set org.gnome.desktop.interface color-scheme default
gsettings set org.gnome.desktop.interface gtk-theme Breeze
gsettings set org.gnome.desktop.interface icon-theme MikOS-Light'
  grep -qF 'Selbsttest Darstellung: Die helle Darstellung ist eingestellt.' "$out" \
    && grep -A7 -xF 'plasma-apply-colorscheme MikOSLight' "$calls" | head -n 8 | diff -q - <(echo "$light_calls") > /dev/null \
    && grep -qxF "@import 'colors.css';" "$srcdir/home/.config/gtk-4.0/gtk.css" && [[ ! -e "$srcdir/home/.config/gtk-4.0/assets" ]] \
    && [[ ! -e "$srcdir/home/.themes/Breeze" ]] \
    || { cat "$out" "$calls"; echo "mikos-cockpit: Das Umstellen auf die helle Darstellung im Selbsttest hat nicht geklappt." >&2; return 1; }
  # Das Profil: gesichert; „Abend“ angewendet – helle Darstellung, Anwendungsstil, Akzentfarbe,
  # Sperrbildschirm, Leisten –, danach zurückgenommen (nur die Leisten sind in den
  # Dateien anders; die Attrappen schreiben sonst nichts).
  grep -qF 'Selbsttest Profil sichern: Der jetzige Desktop ist als Profil „Selbsttest“ gesichert.' "$out" \
    && grep -qF 'Selbsttest Profil anwenden: Das Profil „Abend“ ist angewendet.' "$out" \
    && grep -qF 'Selbsttest Profil Rückgängig: Der Stand vor dem letzten Profilwechsel ist wiederhergestellt.' "$out" \
    && grep -qxF 'kwriteconfig6 --file kdeglobals --group General --key AccentColor 163,190,140' "$calls" \
    && grep -qxF 'plasma-apply-colorscheme --accent-color #a3be8c' "$calls" \
    && grep -qxF 'kwriteconfig6 --file kscreenlockerrc --group Greeter --group Wallpaper --group org.kde.image --group General --key Image file:///abend.png' "$calls" \
    && [[ $(grep -cxF 'plasma-apply-colorscheme MikOSLight' "$calls") == 2 ]] \
    || { cat "$out" "$calls"; echo "mikos-cockpit: Das Profil im Selbsttest hat nicht geklappt." >&2; return 1; }
  [[ $(ls "$data/mikos-cockpit/profiles" | tr '\n' ' ') == "abend selbsttest vor-dem-letzten-wechsel " ]] \
    && grep -qF '"name": "Stand vor dem letzten Profilwechsel"' "$data/mikos-cockpit/profiles/vor-dem-letzten-wechsel/profil.json" \
    || { ls -R "$data/mikos-cockpit/profiles"; echo "mikos-cockpit: unerwartete Ordner unter den Profilen." >&2; return 1; }
