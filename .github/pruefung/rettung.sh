#!/usr/bin/env bash
# MikOS Rettung: das Paket bauen und die Startdatei in QEMU (UEFI) ausprobieren, unverschlüsselt und verschlüsselt. Das
# Abbild trägt ein sehr kleines Arch mit dem Aufbau von MikOS (Subvolumes, Snapshots) und Attrappen für die Limine-Werkzeuge –
# geprüft wird die Rettung selbst: finden, entsperren (deutsche Tastatur), zurückholen, neu bauen lassen, Protokolle
# sichern, neu starten. Den ganzen Weg mit einem echten MikOS geht die Probe in mikos-repo (scripts/test-installation.sh,
# Variante „rettung“). Läuft im Ablauf „Prüfen“ im Container archlinux mit erweiterten Rechten, als root.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
W=/work; install -d "$W"
export DM_DISABLE_UDEV=1
step() { printf '\n==> %s\n' "$*"; }
note() { printf '    %s\n' "$*"; }
die()  { echo "FEHLER: $*" >&2; exit 1; }
shot() {
  python3 -c 'import sys; from PIL import Image; Image.open(sys.argv[1]).save(sys.argv[2])' "$2" "$W/$1.png" 2> /dev/null || return 0
  echo "-----BEGIN $1-----"; base64 -w 0 "$W/$1.png"; echo; echo "-----END $1-----"
}

step "Paket bauen"
pacman -Syu --noconfirm --needed git arch-install-scripts btrfs-progs dosfstools gptfdisk qemu-system-x86 edk2-ovmf python-pillow socat cryptsetup > /tmp/pacman.log 2>&1 || { tail -n 20 /tmp/pacman.log; exit 1; }
mapfile -t brauchen < <(cd "$ROOT/packages/mikos-rettung" && startdir=$PWD bash -c '. ./PKGBUILD; printf "%s\n" "${makedepends[@]}"')
pacman -S --noconfirm --needed "${brauchen[@]}" > /tmp/pacman.log 2>&1 || { tail -n 20 /tmp/pacman.log; exit 1; }
id bau > /dev/null 2>&1 || useradd -m bau
install -d -o bau /paket-rettung; chown -R bau "$ROOT"
( cd "$ROOT/packages/mikos-rettung" && runuser -u bau -- env PKGDEST=/paket-rettung makepkg --noconfirm --nodeps 2>&1 | tail -n 25; exit "${PIPESTATUS[0]}" ) || die "Das Paket lässt sich nicht bauen."
paket=$(ls /paket-rettung/mikos-rettung-*.pkg.tar.*)
note "$(basename "$paket"): $(( $(stat -c %s "$paket") / 1000000 )) MB"
install -d "$W/paket"; tar -xf "$paket" -C "$W/paket"
efi="$W/paket/usr/lib/mikos/rettung/rettung.efi"
if [[ -c /dev/kvm ]]; then kvm=(-enable-kvm -cpu host); warte=25; else kvm=(-cpu max); warte=110; fi
note "KVM: $([[ -c /dev/kvm ]] && echo ja || echo nein)"

mon() { echo "$1" | socat - UNIX-CONNECT:"$W/monitor.sock" > /dev/null 2>&1 || true; }
# Tasten wie auf einer deutschen Tastatur
tippe() {
  local c k i
  for (( i = 0; i < ${#1}; i++ )); do
    c="${1:i:1}"
    case "$c" in y) k=z ;; z) k=y ;; Y) k=shift-z ;; Z) k=shift-y ;; -) k=slash ;; ' ') k=spc ;; [A-Z]) k="shift-${c,,}" ;; *) k="$c" ;; esac
    mon "sendkey $k"; sleep 0.2
  done
  mon "sendkey ret"; sleep "${2:-2}"
}

probe() {  # <Kennzeichen> <verschlüsselt 0|1>
  local soll=snapshot-1 vorher=kaputt kz=$1 crypt=$2 img="$W/$1.img" loop esp dev uuid luks="" n q i kennwort='Zy-Probe-2026'
  step "Abbild: $kz"
  rm -f "$img"; truncate -s 8G "$img"
  sgdisk -n 1:0:+1G -t 1:ef00 -n 2:0:0 -t 2:8300 "$img" > /dev/null
  loop=$(losetup -fP --show "$img"); sleep 1
  for n in 1 2; do [[ -b ${loop}p$n ]] || { IFS=: read -r a b < "/sys/class/block/${loop#/dev/}p$n/dev"; mknod "${loop}p$n" b "$a" "$b"; }; done
  esp=${loop}p1; dev=${loop}p2
  mkfs.fat -F 32 "$esp" > /dev/null
  if (( crypt )); then
    printf '%s' "$kennwort" | cryptsetup luksFormat --type luks2 --batch-mode --key-file - "$dev"
    luks=$(cryptsetup luksUUID "$dev"); printf '%s' "$kennwort" | cryptsetup open --key-file - "$dev" probe-luks; dev=/dev/mapper/probe-luks
  fi
  mkfs.btrfs -q "$dev"; uuid=$(blkid -p -o value -s UUID "$dev")
  mount -o subvolid=5 "$dev" /mnt
  for n in @ @home @log; do btrfs -q subvolume create "/mnt/$n"; done
  umount /mnt
  mount -o subvol=@ "$dev" /mnt; install -d /mnt/home /mnt/var/log /mnt/boot
  mount -o subvol=@log "$dev" /mnt/var/log; mount "$esp" /mnt/boot
  pacstrap -c /mnt bash coreutils systemd > "$W/pacstrap.log" 2>&1 || { tail "$W/pacstrap.log"; die "pacstrap scheitert."; }
  install -d /mnt/usr/lib/modules/6.18.1-1-lts /mnt/etc/default
  echo linux-lts > /mnt/usr/lib/modules/6.18.1-1-lts/pkgbase; : > /mnt/usr/lib/modules/6.18.1-1-lts/vmlinuz
  printf 'UUID=%s / btrfs rw,noatime,subvolid=256,subvol=/@ 0 0\nUUID=%s /var/log btrfs rw,noatime,subvolid=258,subvol=/@log 0 0\n' "$uuid" "$uuid" > /mnt/etc/fstab
  ln -sf /usr/share/zoneinfo/Europe/Berlin /mnt/etc/localtime
  # Attrappen: Sie halten fest, dass sie im richtigen System mit eingehängter Startpartition liefen
  printf '#!/bin/bash\nmountpoint -q /boot && mkdir -p /boot/EFI/BOOT && echo "limine-install $* stand=$(cat /etc/stand)" >> /boot/probe.txt && : > /boot/EFI/BOOT/LIMINE.txt\n' > /mnt/usr/bin/limine-install
  printf '#!/bin/bash\nmountpoint -q /boot && ls /sys/firmware/efi > /dev/null && printf "/+MikOS\\n  //linux-lts\\n  comment: kernel-id=linux-lts\\n" > /boot/limine.conf && echo "limine-mkinitcpio stand=$(cat /etc/stand)" >> /boot/probe.txt\necho "==> Building image from preset"\n' > /mnt/usr/bin/limine-mkinitcpio
  chmod 755 /mnt/usr/bin/limine-install /mnt/usr/bin/limine-mkinitcpio
  # Snapshots wie von snapper, dazu ein eigenes Subvolume im System
  btrfs -q subvolume create /mnt/.snapshots; [[ -d /mnt/var/lib/machines ]] || btrfs -q subvolume create /mnt/var/lib/machines
  echo inhalt > /mnt/var/lib/machines/bleibt
  for n in 1 2; do
    echo "snapshot-$n" > /mnt/etc/stand
    install -d "/mnt/.snapshots/$n"
    btrfs -q subvolume snapshot -r /mnt "/mnt/.snapshots/$n/snapshot"
    printf '<?xml version="1.0"?>\n<snapshot>\n  <type>single</type>\n  <num>%s</num>\n  <date>2026-12-%s 09:30:00</date>\n  <description>Vor dem Update &amp; Umbau %s</description>\n</snapshot>\n' "$n" "$((20 + n))" "$n" > "/mnt/.snapshots/$n/info.xml"
  done
  echo kaputt > /mnt/etc/stand; mkdir -p /mnt/var/lib/pacman; : > /mnt/var/lib/pacman/db.lck
  install -d /mnt/boot/EFI/BOOT /mnt/boot/EFI/MikOS
  cp "$efi" /mnt/boot/EFI/BOOT/BOOTX64.EFI; cp "$efi" /mnt/boot/EFI/MikOS/rettung.efi
  printf 'KEYMAP=de-latin1\nWURZEL=%s\nLUKS=%s\nRECHNER=probe\n' "$uuid" "$luks" > /mnt/boot/EFI/MikOS/rettung.conf
  sync; umount -R /mnt; (( ! crypt )) || cryptsetup close probe-luks; losetup -d "$loop"

  step "Start: $kz"
  cp /usr/share/edk2/x64/OVMF_VARS.4m.fd "$W/vars.fd"; rm -f "$W/monitor.sock"
  qemu-system-x86_64 -machine q35 "${kvm[@]}" -m 2048 -smp 2 -no-reboot \
    -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd -drive if=pflash,format=raw,file="$W/vars.fd" \
    -drive file="$img",format=raw,if=virtio -nic none -vga std -display none -serial file:"$W/serial.log" -monitor unix:"$W/monitor.sock",server,nowait &
  q=$!
  sleep "$warte"; mon "screendump $W/a.ppm"; sleep 1; shot "rettung-$kz-1-menue" "$W/a.ppm"
  kill -0 "$q" 2> /dev/null || die "QEMU läuft nicht mehr."
  tippe 1 4
  if (( crypt )); then
    mon "screendump $W/a.ppm"; sleep 1; shot "rettung-$kz-2-kennwort" "$W/a.ppm"
    tippe falsch 10; tippe "$kennwort" 14
  fi
  mon "screendump $W/a.ppm"; sleep 1; shot "rettung-$kz-3-snapshots" "$W/a.ppm"
  tippe 2 3                                   # der zweite von oben: Snapshot 1
  mon "screendump $W/a.ppm"; sleep 1; shot "rettung-$kz-4-frage" "$W/a.ppm"
  tippe ja "$warte"
  mon "screendump $W/a.ppm"; sleep 1; shot "rettung-$kz-5-fertig" "$W/a.ppm"
  if (( ! crypt )); then
    # ein zweites Mal: jetzt Snapshot 2; der Stand aus der ersten Rettung darf nach der Frage weg
    tippe "" 2; tippe 1 3; tippe 1 3; tippe ja 5
    mon "screendump $W/a.ppm"; sleep 1; shot "rettung-$kz-5b-alter-stand" "$W/a.ppm"
    tippe ja "$warte"; soll=snapshot-2 vorher=snapshot-1
  fi
  tippe "" 2; tippe 3 4                         # Protokolle: einziges Ziel ist die Startpartition
  mon "screendump $W/a.ppm"; sleep 1; shot "rettung-$kz-6-protokolle" "$W/a.ppm"
  tippe 1 "$warte"
  mon "screendump $W/a.ppm"; sleep 1; shot "rettung-$kz-7-gesichert" "$W/a.ppm"
  tippe "" 2; tippe 5 1                         # neu starten: -no-reboot beendet QEMU
  for i in $(seq 30); do kill -0 "$q" 2> /dev/null || break; sleep 1; done
  if kill -0 "$q" 2> /dev/null; then mon "screendump $W/a.ppm"; sleep 1; shot "rettung-$kz-8-ende" "$W/a.ppm"; kill "$q"; die "„Neu starten“ startet nicht neu."; fi
  wait "$q" 2> /dev/null || true

  step "Ergebnis: $kz"
  loop=$(losetup -fP --show "$img"); sleep 1
  for n in 1 2; do [[ -b ${loop}p$n ]] || { IFS=: read -r a b < "/sys/class/block/${loop#/dev/}p$n/dev"; mknod "${loop}p$n" b "$a" "$b"; }; done
  dev=${loop}p2
  if (( crypt )); then printf '%s' "$kennwort" | cryptsetup open --key-file - "$dev" probe-luks; dev=/dev/mapper/probe-luks; fi
  mount -o ro,subvolid=5 "$dev" /mnt; install -d /efi; mount -o ro "${loop}p1" /efi
  ls /mnt; cat /efi/probe.txt 2> /dev/null || true; ls /efi
  tar -xzOf /efi/MikOS-Protokoll-*.tar.gz --wildcards '*/rettung.log' 2> /dev/null | tail -n 60 | sed 's/^/    | /' || true
  alt=$(find /mnt -maxdepth 1 -name '@vor-rettung-*' -printf '%f\n')
  [[ $(wc -l <<< "$alt") == 1 ]] || die "Aufgehoben ist nicht genau ein früherer Stand: $alt"
  [[ $(< /mnt/@/etc/stand) == "$soll" ]] || die "Das System steht nicht auf $soll, sondern auf: $(< /mnt/@/etc/stand)"
  [[ $(< "/mnt/$alt/etc/stand") == "$vorher" ]] || die "Aufgehoben ist nicht der Stand davor ($vorher)."
  [[ -d /mnt/@/.snapshots/1/snapshot/etc && -d /mnt/@/.snapshots/2/snapshot/etc && ! -e "/mnt/$alt/.snapshots/1" ]] || die "Die Snapshots sind nicht mit umgezogen."
  [[ $(cat /mnt/@/var/lib/machines/bleibt) == inhalt ]] || die "Ein eigenes Subvolume im System ist nicht mit umgezogen."
  grep -q 'subvol=/@ ' /mnt/@/etc/fstab && ! grep -q subvolid /mnt/@/etc/fstab || die "In /etc/fstab steht noch die Nummer des alten Subvolumes."
  [[ -z $(btrfs property get /mnt/@ ro | grep true) ]] || die "Das zurückgeholte System ist nur lesbar."
  grep -qx "limine-install --fallback stand=$soll" /efi/probe.txt && grep -qx "limine-mkinitcpio stand=$soll" /efi/probe.txt || die "Kernel und Bootmenü wurden nicht im zurückgeholten System gebaut."
  tar -tzf /efi/MikOS-Protokoll-*.tar.gz > "$W/protokoll.txt"
  for n in rechner.txt limine.conf fstab rettung.log; do grep -q "/$n\$" "$W/protokoll.txt" || die "Im Protokoll fehlt $n."; done
  tar -xzOf /efi/MikOS-Protokoll-*.tar.gz > "$W/protokoll.bin"
  ! grep -a -q "$kennwort" "$W/protokoll.bin" || die "Das Kennwort steht im Protokoll."
  umount /efi /mnt; btrfs check --readonly "$dev" > "$W/check.txt" 2>&1 || { tail "$W/check.txt"; die "btrfs check meldet Fehler."; }
  (( ! crypt )) || cryptsetup close probe-luks; losetup -d "$loop"; rm -f "$img"
  note "$kz: zurückgeholt, neu gebaut, Protokolle gesichert, neu gestartet; Dateisystem ohne Befund"
}
probe offen 0
probe verschluesselt 1
step "MikOS Rettung in Ordnung"
