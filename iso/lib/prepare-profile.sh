#!/usr/bin/env bash
# Macht aus dem Profil "releng" von archiso (das Profil des offiziellen Arch-ISO) das Profil des
# MikOS-ISO (Zweig arch). Aufruf durch iso/build.sh:
#
#   prepare-profile.sh <releng-Ordner> <Ziel-Ordner> <MikOS-Ordner>
#
# Geändert wird nur an wenigen, geprüften Stellen: Name und Kennung des Mediums, die Titel im
# Bootmenü (MikOS statt Arch Linux – die Marke Arch Linux darf nicht der Name einer Ableitung
# sein), das Startbild von syslinux, die Begrüßung und Tastatur im Live-System, der Installer
# (/usr/local/bin/mikos-installieren). Passt eine Stelle nicht mehr (archiso hat sich geändert),
# bricht es mit einer Meldung ab, statt ein halb umgestelltes ISO zu bauen.
set -euo pipefail

src="${1:?releng-Ordner}"; out="${2:?Ziel-Ordner}"; mikos="${3:?MikOS-Ordner}"
overlay="$mikos/iso/overlay"
note() { printf '    %s\n' "$*"; }
die()  { printf 'FEHLER: %s\n' "$*" >&2; exit 1; }

[[ -f $src/profiledef.sh && -f $src/packages.x86_64 ]] || die "$src ist kein archiso-Profil."
rm -rf "$out"
cp -a "$src" "$out"

# Ersetzt in einer Datei und prüft, dass sich etwas geändert hat
change() {  # <Datei> <sed-Ausdruck> <Beschreibung>
  local f="$out/$1" before
  [[ -f $f ]] || die "$1 fehlt im releng-Profil ($3)."
  before=$(sha256sum "$f")
  sed -i -E "$2" "$f"
  [[ $(sha256sum "$f") != "$before" ]] || die "$1: Stelle nicht gefunden ($3) – hat sich archiso geändert?"
}

# --- Name und Kennung des Mediums ---------------------------------------------------------------
change profiledef.sh 's/^iso_name=.*/iso_name="mikos"/' "iso_name"
change profiledef.sh 's/^iso_label=.*/iso_label="MIKOS_$(date --date="@${SOURCE_DATE_EPOCH:-$(date +%s)}" +%Y%m)"/' "iso_label"
change profiledef.sh 's|^iso_publisher=.*|iso_publisher="MikOS <https://github.com/erebus04/mikos>"|' "iso_publisher"
change profiledef.sh 's|^iso_application=.*|iso_application="MikOS Live- und Installationsmedium"|' "iso_application"
grep -q '^file_permissions=(' "$out/profiledef.sh" || die "profiledef.sh: file_permissions fehlt."
sed -i -E '/^file_permissions=\(/a\  ["/usr/local/bin/mikos-installieren"]="0:0:755"' "$out/profiledef.sh"
grep -q 'mikos-installieren"\]="0:0:755"' "$out/profiledef.sh" || die "profiledef.sh: Rechte für den Installer nicht eingetragen."
note "Medium: mikos-<Datum>-x86_64.iso, Kennung MIKOS_<JahrMonat>"

# --- Bootmenü des Mediums -------------------------------------------------------------------
# UEFI (systemd-boot), BIOS (syslinux) und GRUB (u. a. für UEFI mit 32 Bit): alle Titel
n=0
while IFS= read -r -d '' f; do
  rel="${f#"$out"/}"
  if grep -q 'Arch Linux' "$f"; then
    sed -i -e 's/Arch Linux install medium/MikOS installieren (Live-System)/g' -e 's/Arch Linux/MikOS/g' \
      -e 's/ with speech/ mit Sprachausgabe/g' "$f"
    n=$((n + 1))
  fi
  ! grep -q 'Arch Linux' "$f" || die "$rel: noch 'Arch Linux' im Bootmenü."
done < <(find "$out/efiboot" "$out/syslinux" "$out/grub" -type f \( -name '*.conf' -o -name '*.cfg' \) -print0 2> /dev/null)
(( n > 0 )) || die "Keine Titel im Bootmenü gefunden (efiboot, syslinux, grub)."
note "Bootmenü: $n Dateien auf MikOS umgestellt"
# Startbild von syslinux (BIOS): im Original das Arch-Logo
[[ -f $out/syslinux/splash.png ]] || die "syslinux/splash.png fehlt."
cp "$overlay/boot/splash-640x480.png" "$out/syslinux/splash.png"
note "Startbild (BIOS): MikOS-Gipfel"

# --- Live-System ------------------------------------------------------------------------------
cp -a "$overlay/airootfs/." "$out/airootfs/"
chmod 755 "$out/airootfs/usr/local/bin/mikos-installieren"
# Auf der ersten Konsole nach dem Start einmal fragen, ob installiert werden soll
[[ -f $out/airootfs/root/.zlogin ]] || die "airootfs/root/.zlogin fehlt."
printf '\n# MikOS\n[[ -f ~/.mikos-frage.sh ]] && source ~/.mikos-frage.sh\n' >> "$out/airootfs/root/.zlogin"
note "Live-System: Begrüßung, deutsche Tastatur, Rechnername mikos-live, Frage nach der Installation"

# --- Pakete des Live-Systems ------------------------------------------------------------------
# Was der Installer braucht, bringt releng schon mit; geprüft wird es trotzdem.
for p in arch-install-scripts btrfs-progs dosfstools gptfdisk efibootmgr curl; do
  grep -qx "$p" "$out/packages.x86_64" || [[ $p == curl ]] || die "packages.x86_64: $p fehlt – der Installer braucht es."
done
note "Pakete: releng (Installer-Werkzeuge vorhanden)"
