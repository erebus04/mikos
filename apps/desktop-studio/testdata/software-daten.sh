#!/usr/bin/env bash
# Legt in einem nachgestellten System (testdata/system-beispiel.sh, system-notebook.sh) die Daten für
# den Reiter „Software“ an: App-Daten von Arch (vier Apps), die Antwort auf „pacman -Sl“ in der
# pacman-Attrappe. Aufruf: software-daten.sh ZIEL (derselbe Ordner wie beim System-Skript).
set -euo pipefail
dest=${1:?Zielordner fehlt}
root="$dest/root" stubs="$dest/stubs"
install -d "$root/usr/share/swcatalog/xml" "$root/usr/share/swcatalog/icons/archlinux-arch-extra/64x64"
app() {  # <Kennung> <Paket> <Name> <Satz> <Satz deutsch> <Kategorie>
  printf '<component type="desktop-application"><id>%s</id><pkgname>%s</pkgname><name>%s</name><summary>%s</summary><summary xml:lang="de">%s</summary>' "$1" "$2" "$3" "$4" "$5"
  printf '<summary xml:lang="fr">autre</summary><description><p>%s.</p></description><description xml:lang="de"><p>%s – eine Beschreibung in zwei Absätzen.</p><p>Der zweite Absatz.</p><ul><li>Erster Punkt</li><li>Zweiter Punkt</li></ul></description>' "$4" "$5"
  printf '<project_license>GPL-3.0-or-later</project_license><developer><name>Beispiel e. V.</name></developer><categories><category>%s</category></categories><url type="homepage">https://example.org/%s</url><releases><release version="1.2.3"/></releases></component>\n' "$6" "$2"
}
{
  printf '<?xml version="1.0" encoding="utf-8"?>\n<components version="1.0" origin="archlinux-arch-extra">\n'
  app org.kde.kdenlive.desktop kdenlive Kdenlive 'Video editor' 'Video-Editor' AudioVideo
  app gimp.desktop gimp GIMP 'Image editor' 'Bildbearbeitung' Graphics
  app firefox.desktop firefox Firefox 'Web browser' 'Webbrowser' Network
  app vlc.desktop vlc 'VLC media player' 'Media player' 'Medienwiedergabe' AudioVideo
  printf '<component type="addon"><id>addon.x</id><name>Zusatz</name><pkgname>zusatz</pkgname></component>\n</components>\n'
} | gzip > "$root/usr/share/swcatalog/xml/extra.xml.gz"
# pacman -Sl: in die Attrappe vor dem ersten „esac“
grep -q -- '-Sl)' "$stubs/pacman" || sed -i "0,/^esac\$/s//  -Sl) printf '%s\\\\n' 'extra kdenlive 26.08.2-1' 'extra gimp 3.0.6-1 [installed]' 'extra firefox 146.0-1 [installed]' 'extra vlc 3.0.21-1' 'mikos onlyoffice-bin 9.1.0-1 [installed]' 'mikos helium-browser-bin 0.7.6-1 [installed]' 'mikos mikos-settings 1.r90-1 [installed]'; exit 0 ;;\\nesac/" "$stubs/pacman"
grep -q -- '-Sl)' "$stubs/pacman"
