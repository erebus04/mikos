#!/usr/bin/env bash
# Erzeugt aus dem Live-ISO-Profil von CachyOS das MikOS-Profil. Aufgerufen von iso/build.sh.
#
#   prepare-profile.sh <CachyOS-Live-ISO> <Zielordner> <MikOS-Klon> <Paketablage>
#
# Das CachyOS-Profil wird kopiert und an festgelegten Stellen geändert. Jede Änderung prüft,
# ob die Stelle noch so aussieht wie erwartet; wenn nicht, bricht das Skript ab, statt ein
# Profil zu liefern, das nur halb umgestellt ist.
set -euo pipefail

die()  { printf 'FEHLER: %s\n' "$*" >&2; exit 1; }
note() { printf '    %s\n' "$*"; }

[[ $# -eq 4 ]] || die "Aufruf: prepare-profile.sh <CachyOS-Live-ISO> <Zielordner> <MikOS-Klon> <Paketablage>"
up="$1/archiso"; out="$2"; mikos="$3"; repo="$4"
overlay="$mikos/iso/overlay"
version="${MIKOS_ISO_VERSION:-$(date +%y%m%d)}"
mirrorlist_url="${MIKOS_MIRRORLIST_URL:-https://github.com/CachyOS/CachyOS-PKGBUILDS/raw/master/cachyos-mirrorlist/cachyos-mirrorlist}"

# Zusätzliche Pakete im Live-System: YAML-Bibliothek für mikos-installer-config, kdialog für
# dessen Fehlermeldung.
extra_packages=(python-ruamel-yaml kdialog)

need() { [[ -e "$up/$1" ]] || die "Im CachyOS-Profil fehlt '$1' – der Aufbau hat sich geändert."; }
for f in packages_desktop.x86_64 profiledef.sh pacman.conf grub/grub.cfg syslinux/archiso_head.cfg \
         airootfs/usr/local/bin/calamares-online.sh airootfs/etc/systemd/system airootfs/etc/pacman.d; do
  need "$f"
done
[[ -d "$overlay/airootfs" ]] || die "MikOS-Overlay fehlt: $overlay"
[[ ! -e "$out" ]] || die "Zielordner existiert bereits: $out"
compgen -G "$repo/*.pkg.tar.*" >/dev/null || die "Keine MikOS-Pakete in $repo"
[[ -e "$repo/mikos.db" ]] || die "Paketdatenbank mikos.db fehlt in $repo"

mkdir -p "$(dirname "$out")"
cp -a "$up" "$out"
a="$out/airootfs"

# --- Paketliste des Live-Systems -------------------------------------------------------------
{ cat "$up/packages_desktop.x86_64"; printf '%s\n' "${extra_packages[@]}"; } | sed '/^[[:space:]]*$/d' | sort -u > "$out/packages.x86_64"
note "Paketliste: $(wc -l < "$out/packages.x86_64") Pakete (CachyOS-Liste + ${extra_packages[*]})"

# --- Was das Bauskript von CachyOS vor dem Bau am Profil erledigt (prepare_profile) -----------
grep -q '^CACHYOS_VERSION=' "$out/grub/grub.cfg" || die "grub.cfg: Zeile CACHYOS_VERSION nicht gefunden"
sed -i "s/^CACHYOS_VERSION=\".*\"/CACHYOS_VERSION=\"${version}\"/" "$out/grub/grub.cfg"

curl -fsSL --retry 3 "$mirrorlist_url" -o "$a/etc/pacman.d/cachyos-mirrorlist" \
  || die "CachyOS-Mirrorliste ließ sich nicht laden ($mirrorlist_url)"
grep -q '^Server' "$a/etc/pacman.d/cachyos-mirrorlist" || die "Geladene CachyOS-Mirrorliste enthält keine Server"

ln -sfn /dev/null "$a/etc/systemd/system/cachyos-rate-mirrors.timer"
ln -sfn /usr/lib/systemd/system/plasmalogin.service "$a/etc/systemd/system/display-manager.service"
# CachyOS ändert an dieser Stelle /usr/bin/mkarchiso auf dem Baurechner, um diesen Timer aus dem
# Abbild zu entfernen. Ihn im Abbild zu maskieren hat dieselbe Wirkung und lässt den Baurechner in Ruhe.
ln -sfn /dev/null "$a/etc/systemd/system/archlinux-keyring-wkd-sync.timer"
printf 'ZPOOL_VDEV_NAME_PATH=1\n' > "$a/etc/environment"
printf '%s\n' "$version" > "$a/etc/version-tag"
printf 'desktop\n' > "$a/etc/edition-tag"
cat > "$a/etc/motd" <<'EOF'
MikOS – Live- und Installationsmedium (privat), aufgebaut auf dem Live-ISO von CachyOS.

Installiert wird mit Calamares: KDE Plasma, Limine, Btrfs mit Snapshots, MikOS-Design.

Quellen des CachyOS-ISO: https://github.com/cachyos/cachyos-live-iso
Archiso:                 https://gitlab.archlinux.org/archlinux/archiso
Calamares:               https://github.com/calamares/calamares
EOF
note "CachyOS-Vorbereitung nachvollzogen (Version $version)"

# --- Name des Mediums ------------------------------------------------------------------------
p="$out/profiledef.sh"
grep -q '^iso_name="cachyos"' "$p"    || die "profiledef.sh: iso_name nicht wie erwartet"
grep -q '^iso_label="COS_' "$p"       || die "profiledef.sh: iso_label nicht wie erwartet"
grep -q '^file_permissions=(' "$p"    || die "profiledef.sh: file_permissions nicht gefunden"
sed -i \
  -e 's/^iso_name="cachyos"/iso_name="mikos"/' \
  -e 's/^iso_label="COS_/iso_label="MIKOS_/' \
  -e 's|^iso_publisher=.*|iso_publisher="MikOS (privat), auf Basis von CachyOS <https://cachyos.org>"|' \
  -e 's|^iso_application=.*|iso_application="MikOS Live/Install"|' \
  -e '/^file_permissions=(/a\  ["/usr/local/bin/mikos-installer-config"]="0:0:755"\n  ["/usr/local/bin/mikos-installer-repo"]="0:0:755"' \
  "$p"
bash -n "$p" || die "profiledef.sh ist nach der Änderung fehlerhaft"
# shellcheck disable=SC1090,SC2154  # die Variablen kommen aus profiledef.sh
( declare -A file_permissions   # so legt mkarchiso die Tabelle an, bevor es das Profil liest
  source "$p"
  [[ "$iso_name" == mikos && "$iso_label" == MIKOS_* ]] || exit 1
  [[ "${file_permissions[/usr/local/bin/mikos-installer-config]}" == "0:0:755" ]] || exit 1
  [[ "${file_permissions[/usr/local/bin/calamares-online.sh]}" == "0:0:755" ]] || exit 1
) || die "profiledef.sh: Änderungen greifen nicht wie erwartet"
note "Medium heißt mikos"

# --- MikOS-Dateien für das Live-System --------------------------------------------------------
cp -a "$overlay/airootfs/." "$a/"
for f in mikos-installer-config mikos-installer-repo; do
  [[ -f "$a/usr/local/bin/$f" ]] || die "Overlay unvollständig: $f fehlt"
done

# --- MikOS-Pakete und Arbeitskopie des Repos für das Zielsystem -------------------------------
install -d "$a/var/lib/mikos/repo" "$a/var/lib/mikos/src"
cp -rL "$repo/." "$a/var/lib/mikos/repo/"
for pkg in mikos-desktop mikos-boot mikos-settings mikos-theme-kde mikos-theme-gtk mikos-icons mikos-sddm; do
  compgen -G "$a/var/lib/mikos/repo/$pkg-*.pkg.tar.*" >/dev/null || die "Paket $pkg fehlt in $repo"
done
branch="$(git -C "$mikos" rev-parse --abbrev-ref HEAD)"
[[ "$branch" != HEAD ]] || die "Der MikOS-Klon steht auf keinem Branch (detached HEAD)"
# HEAD gehört mit ins Bündel: ohne ihn weiß "git clone" nicht, welcher Branch ausgecheckt wird.
git -C "$mikos" bundle create -q "$a/var/lib/mikos/src/mikos.bundle" HEAD "$branch"
printf '%s\n' "$branch" > "$a/var/lib/mikos/src/branch"
# Die Prüfung braucht einen Git-Ordner als Bezug, deshalb -C auf den Klon.
verify="$(git -C "$mikos" bundle verify "$a/var/lib/mikos/src/mikos.bundle" 2>&1)" \
  || die "Git-Bündel des MikOS-Repos ist fehlerhaft: $verify"
# Adresse des Originals, ohne eventuell eingebettete Zugangsdaten
git -C "$mikos" remote get-url origin 2>/dev/null | sed -E 's#(https?://)[^/@]+@#\1#' > "$a/var/lib/mikos/src/origin-url" || true
note "MikOS-Pakete: $(find "$a/var/lib/mikos/repo" -name '*.pkg.tar.*' ! -name '*.sig' | wc -l), Repo-Stand $(git -C "$mikos" log -1 --format=%h) ($branch)"
if [[ -n "$(git -C "$mikos" status --porcelain --untracked-files=no)" ]]; then
  note "Hinweis: Der MikOS-Klon enthält nicht eingecheckte Änderungen; sie kommen nicht aufs ISO."
fi

# --- Installer-Start: nach dem Auffrischen von Calamares auf MikOS umstellen -------------------
launcher="$a/usr/local/bin/calamares-online.sh"
# shellcheck disable=SC2016  # die Zeile wird wörtlich gesucht
anchor='sudo cp "/usr/share/calamares/settings_${mode}.conf" /etc/calamares/settings.conf'
[[ "$(grep -cF "$anchor" "$launcher")" == 1 ]] \
  || die "calamares-online.sh: erwartete Zeile nicht (genau einmal) gefunden – Startskript hat sich geändert"
grep -q 'local log=' "$launcher" || die "calamares-online.sh: Variable 'log' nicht gefunden"
awk -v anchor="$anchor" '
  { print }
  index($0, anchor) {
    print ""
    print "    # MikOS: Installer umstellen (Limine, Btrfs, nur Plasma, MikOS-Pakete). Gelingt das nicht,"
    print "    # startet der Installer nicht – sonst würde ein unverändertes CachyOS installiert."
    print "    if ! sudo /usr/local/bin/mikos-installer-config >> \"$log\" 2>&1; then"
    print "        kdialog --title \"MikOS\" --error \"Der Installer konnte nicht auf MikOS umgestellt werden.\\nEinzelheiten stehen in $log\" 2>/dev/null \\"
    print "            || echo \"MikOS: Installer konnte nicht umgestellt werden, siehe $log\" >&2"
    print "        exit 1"
    print "    fi"
  }' "$launcher" > "$launcher.new"
mv "$launcher.new" "$launcher"
bash -n "$launcher" || die "calamares-online.sh ist nach der Änderung fehlerhaft"
note "Installer-Start ruft mikos-installer-config auf"

# --- Bootmenü des Mediums: Name und Hintergrund ------------------------------------------------
sed -i -E 's/^(menuentry ")(Welcome to )?CachyOS/\1\2MikOS/' "$out/grub/grub.cfg"
sed -i -E 's/^(MENU TITLE )CachyOS/\1MikOS/; s/^(MENU LABEL )CachyOS/\1MikOS/' "$out"/syslinux/*.cfg
grep -q '^menuentry "MikOS' "$out/grub/grub.cfg" || note "Hinweis: Bootmenü (GRUB) trägt weiter den Namen CachyOS"
[[ -f "$overlay/boot/splash-1920x1080.png" ]] && for f in grub/splash.png syslinux/splash.png; do
  [[ -f "$out/$f" ]] && cp "$overlay/boot/splash-1920x1080.png" "$out/$f"
done
[[ -f "$overlay/boot/splash-640x480.png" && -f "$out/syslinux/splash1.png" ]] \
  && cp "$overlay/boot/splash-640x480.png" "$out/syslinux/splash1.png"
note "Bootmenü des Mediums angepasst"

echo "    Profil fertig: $out"
