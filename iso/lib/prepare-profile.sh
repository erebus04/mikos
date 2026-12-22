#!/usr/bin/env bash
# Macht aus dem Profil "releng" von archiso (das Profil des offiziellen Arch-ISO) das Profil des
# MikOS-ISO. Aufruf durch iso/build.sh:
#
#   prepare-profile.sh <releng-Ordner> <Ziel-Ordner> <MikOS-Ordner>
#
# Geändert wird nur an wenigen, geprüften Stellen: Name und Kennung des Mediums, die Titel im
# Bootmenü (MikOS statt Arch Linux – die Marke Arch Linux darf nicht der Name einer Ableitung
# sein), das Startbild von syslinux, die Begrüßung und Tastatur im Live-System, der Installer
# (/usr/local/bin/mikos-installieren), die grafische Oberfläche (Plasma, Benutzer liveuser). Passt eine Stelle nicht mehr (archiso hat sich geändert),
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
# Ein Pfad mit / am Ende gilt samt Inhalt (das Heimverzeichnis des Live-Benutzers; die
# Ausführbarkeit braucht das Symbol auf dem Desktop, sonst startet Plasma es nicht)
perms=(
  '["/usr/local/bin/mikos-installieren"]="0:0:755"'
  '["/usr/local/bin/mikos-live-willkommen"]="0:0:755"'
  '["/etc/gshadow"]="0:0:400"'
  '["/etc/sudoers.d"]="0:0:750"'
  '["/etc/sudoers.d/liveuser"]="0:0:440"'
  '["/home/liveuser/"]="1000:1000:755"'
)
for line in "${perms[@]}"; do
  sed -i -E "/^file_permissions=\\(/a\\  $line" "$out/profiledef.sh"
  grep -qF -- "$line" "$out/profiledef.sh" || die "profiledef.sh: Rechte nicht eingetragen: $line"
done
bash -n "$out/profiledef.sh" || die "profiledef.sh ist nach der Änderung fehlerhaft."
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
# Kein Signalton beim Bootmenü: releng piept zur Barrierefreiheit (systemd-boot „beep on“, GRUB „play …“), damit
# Blinde wissen, dass das Menü bereit ist. MikOS lässt das weg (Mikes Wunsch, 15.12.2026); den Eintrag mit
# Sprachausgabe gibt es weiter.
change efiboot/loader/loader.conf 's/^beep on$/beep off/' "Signalton im UEFI-Bootmenü"
change grub/grub.cfg 's/^([[:space:]]*)play [0-9 ]+$/\1# MikOS: kein Signalton/' "Signalton im GRUB-Menü"
! grep -rqE '^[[:space:]]*(beep on|play [0-9])' "$out/efiboot" "$out/grub" "$out/syslinux" || die "Im Bootmenü piept noch etwas."
note "Bootmenü: ohne Signalton"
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

# --- Grafische Oberfläche -----------------------------------------------------------------------
# Plasma, Anmeldung ohne Passwort als liveuser (Plasma Login Manager), Netz über NetworkManager (WLAN über das
# Symbol in der Leiste) statt systemd-networkd und iwd wie im Arch-ISO.
etc="$out/airootfs/etc"; units="$etc/systemd/system"
# Benutzer liveuser (Gruppen: overlay/airootfs/etc/group und gshadow)
grep -q '^root:' "$etc/passwd" && grep -q '^root:' "$etc/shadow" || die "passwd/shadow des releng-Profils sehen anders aus."
printf 'liveuser:x:1000:1000:MikOS Live:/home/liveuser:/usr/bin/bash\n' >> "$etc/passwd"
printf 'liveuser::14871::::::\n' >> "$etc/shadow"
# Dienste: so, wie "systemctl enable/disable" die Verweise setzen würde
for l in multi-user.target.wants/iwd.service multi-user.target.wants/systemd-networkd.service \
         sockets.target.wants/systemd-networkd.socket dbus-org.freedesktop.network1.service \
         network-online.target.wants/systemd-networkd-wait-online.service; do
  [[ -L $units/$l ]] || die "Dienst-Verweis $l fehlt im releng-Profil – hat sich archiso geändert?"
  rm -f "$units/$l"
done
ln -s /usr/lib/systemd/system/NetworkManager.service "$units/multi-user.target.wants/NetworkManager.service"
ln -s /usr/lib/systemd/system/NetworkManager-dispatcher.service "$units/dbus-org.freedesktop.nm-dispatcher.service"
ln -s /usr/lib/systemd/system/plasmalogin.service "$units/display-manager.service"
# Uhrzeit des Live-Systems: deutsche Zeit statt UTC
[[ -L $etc/localtime ]] || die "etc/localtime fehlt im releng-Profil."
ln -sfn /usr/share/zoneinfo/Europe/Berlin "$etc/localtime"
# Das Hintergrundbild von MikOS bringt das Paket mikos-settings mit (iso/live-pakete.txt). Bis zum 16.12.2026 lag
# es zusätzlich als Kopie im Profil – seit die MikOS-Pakete zum Live-System gehören, brach mkarchiso daran ab
# („exists in filesystem“; gefunden vom ersten Probe-ISO). Im Profil darf deshalb nichts liegen, was ein
# MikOS-Paket selbst mitbringt.
grep -qxE '[[:space:]]*mikos-settings[[:space:]]*(#.*)?' "$mikos/iso/live-pakete.txt" \
  || die "iso/live-pakete.txt nennt mikos-settings nicht – von dort kommt das Hintergrundbild des Live-Systems."
[[ ! -e $out/airootfs/usr/share/wallpapers/MikOS && ! -e $out/airootfs/usr/share/mikos && ! -e $out/airootfs/usr/bin/mikos-cockpit ]] \
  || die "Im Profil liegt eine Datei, die ein MikOS-Paket selbst mitbringt (Hintergrundbild, /usr/share/mikos oder MikOS Cockpit)."
# Design wie nach der Installation: Beim Anmelden richtet mikos-look das MikOS-Theme ein (derselbe Autostart wie
# beim ersten Anmelden eines installierten Systems; mikos-look entfernt ihn danach selbst).
install -Dm644 "$mikos/system/first-login.desktop" "$out/airootfs/home/liveuser/.config/autostart/mikos-first-login.desktop"
grep -qx 'Exec=mikos-look --first-login' "$out/airootfs/home/liveuser/.config/autostart/mikos-first-login.desktop" \
  || die "system/first-login.desktop ruft mikos-look nicht wie erwartet auf."
grep -qx "LookAndFeelPackage=$(sed -nE 's/^LOOK_AND_FEEL="([^"]+)"$/\1/p' "$mikos/branding/defaults.conf")" "$out/airootfs/home/liveuser/.config/kdeglobals" \
  || die "home/liveuser/.config/kdeglobals nennt nicht das Global Theme von MikOS – die Leiste käme von Plasma."
for f in home/liveuser/.config/powerdevilrc home/liveuser/Desktop/mikos-installieren.desktop home/liveuser/.config/autostart/mikos-willkommen.desktop \
         etc/plasmalogin.conf etc/sudoers.d/liveuser etc/group etc/gshadow etc/locale.gen \
         etc/pacman.d/hooks/40-mikos-locale-gen.hook usr/local/bin/mikos-live-willkommen; do
  [[ -f $out/airootfs/$f ]] || die "Im Profil fehlt $f."
done
grep -q 'remove from airootfs' "$etc/pacman.d/hooks/40-mikos-locale-gen.hook" || die "Der Hook für die Sprachumgebung würde im Live-System bleiben."
bash -n "$out/airootfs/usr/local/bin/mikos-live-willkommen" || die "mikos-live-willkommen hat Syntaxfehler."
note "Oberfläche: Plasma, Anmeldung als liveuser, NetworkManager, deutsch, Symbol „MikOS installieren“"

# --- MikOS-Paketquelle für das Live-System ------------------------------------------------------
# Das Live-System sieht aus wie ein installiertes MikOS: Design, Symbole, Mauszeiger und MikOS Cockpit kommen als
# Pakete aus der MikOS-Paketquelle (iso/live-pakete.txt). Beim Bau des ISO wird sie dafür eingebunden; der
# Installer holt die Pakete für die Platte wie bisher frisch aus dem Netz.
repo_url=$(sed -nE 's/^PACKAGE_REPO_URL="([^"]+)"$/\1/p' "$mikos/branding/defaults.conf")
[[ $repo_url == https://* ]] || die "branding/defaults.conf nennt keine Paketquelle (PACKAGE_REPO_URL)."
grep -q '^\[mikos\]' "$out/pacman.conf" && die "pacman.conf des Profils kennt [mikos] schon."
printf '\n# MikOS-Pakete für das Live-System (https://github.com/erebus04/mikos-repo)\n[mikos]\nSigLevel = Optional TrustAll\nServer = %s\n' "$repo_url" >> "$out/pacman.conf"
note "Paketquelle [mikos] für das Live-System eingebunden"

# --- Pakete des Live-Systems ------------------------------------------------------------------
# Was der Installer braucht, bringt releng schon mit; geprüft wird es trotzdem. Dazu kommen die
# Pakete der Oberfläche aus iso/live-pakete.txt.
for p in arch-install-scripts btrfs-progs dosfstools gptfdisk efibootmgr sudo; do
  grep -qx "$p" "$out/packages.x86_64" || die "packages.x86_64: $p fehlt – der Installer braucht es."
done
added=0
while IFS= read -r p; do
  p="${p%%#*}"; p="${p//[[:space:]]/}"
  [[ -n $p ]] || continue
  [[ $p =~ ^[a-z0-9][a-z0-9+._-]*$ ]] || die "live-pakete.txt: ungültiger Paketname '$p'."
  grep -qx "$p" "$out/packages.x86_64" || { printf '%s\n' "$p" >> "$out/packages.x86_64"; added=$((added + 1)); }
done < "$mikos/iso/live-pakete.txt"
(( added > 0 )) || die "live-pakete.txt hat keine Pakete ergänzt."
note "Pakete: releng und $added für die Oberfläche (iso/live-pakete.txt)"
