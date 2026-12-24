#!/usr/bin/env bash
# Beispieldaten für die Seiten System, Drucker und Vela von MikOS Cockpit: ein nachgestelltes System
# unter ZIEL/root und Attrappen für pacman, snapper, checkupdates, systemctl (nur „show“), journalctl,
# nmcli, pactl, lpstat, lpoptions, lp, ippfind und vulkaninfo unter ZIEL/stubs. Gebraucht im Paketbau (PKGBUILD, check) und in der
# Probe (Bildschirmfotos mit Inhalt).
#
#   system-beispiel.sh ZIEL
#
# Danach: MIKOS_COCKPIT_SYSTEM_ROOT=ZIEL/root PATH=ZIEL/stubs:$PATH mikos-cockpit --system
#    bzw. MIKOS_COCKPIT_SYSTEM_ROOT=ZIEL/root PATH=ZIEL/stubs:$PATH mikos-cockpit --drucker
# Die Attrappe für pacman beantwortet nur -Q, -Qq, -Qqe, -Qqm, -Qdtq, -Qi, -Si mikos-vela, -Slq, -Sp und -Rsp; alles andere
# geht an das echte pacman.
set -euo pipefail
dest="${1:?Aufruf: system-beispiel.sh ZIEL}"
root="$dest/root" stubs="$dest/stubs"
rm -rf "$root" "$stubs"
install -d "$root/proc/sys/kernel" "$root/usr/share/hwdata" "$root/etc" "$root/var/log" "$root/var/cache/pacman/pkg" "$stubs"

# Kernel: der laufende und ein LTS-Kernel als Reserve
echo "6.18.1-arch1-2" > "$root/proc/sys/kernel/osrelease"
echo notebook > "$root/etc/hostname"
for k in "6.18.1-arch1-2 linux" "6.12.60-1-lts linux-lts"; do
  read -r release base <<< "$k"
  install -d "$root/usr/lib/modules/$release"
  echo "$base" > "$root/usr/lib/modules/$release/pkgbase"
done

# PCI: eine AMD-Grafikkarte mit Treiber, WLAN mit Treiber, ein Netzwerkchip ohne Treiber, eine Brücke
pci() { # slot klasse hersteller gerät treiber boot_vga
  local d="$root/sys/bus/pci/devices/$1"
  install -d "$d"
  echo "$2" > "$d/class"; echo "$3" > "$d/vendor"; echo "$4" > "$d/device"
  [[ -n $5 ]] && ln -s "../../../bus/pci/drivers/$5" "$d/driver"
  [[ $6 == 1 ]] && echo 1 > "$d/boot_vga"
  return 0
}
pci 0000:03:00.0 0x030000 0x1002 0x73bf amdgpu 1
pci 0000:05:00.0 0x028000 0x8086 0x2725 iwlwifi 0
pci 0000:06:00.0 0x020000 0x10ec 0x8125 "" 0
pci 0000:00:00.0 0x060000 0x1022 0x14d8 "" 0
# Hardware (seit 0.18): Audio mit Sound Open Firmware (Modul snd_sof geladen), ein Bluetooth-Adapter
# am USB, das WLAN-Gerät als wlan0 – dazu fehlen sof-firmware und bluez; der Kernel fand eine
# Bluetooth-Firmware nicht (journalctl).
pci 0000:00:1f.3 0x040100 0x1022 0x15e3 sof-audio-pci-amd 0
install -d "$root/sys/module/snd_sof" "$root/sys/class/bluetooth/hci0" "$root/sys/class/net/wlan0/wireless" "$root/sys/class/net/lo"
ln -s ../../../bus/pci/devices/0000:05:00.0 "$root/sys/class/net/wlan0/device"
install -d "$root/sys/bus/usb/devices/1-4" "$root/sys/bus/usb/devices/1-4:1.0"
echo 8087 > "$root/sys/bus/usb/devices/1-4/idVendor"; echo 0032 > "$root/sys/bus/usb/devices/1-4/idProduct"
echo e0 > "$root/sys/bus/usb/devices/1-4:1.0/bInterfaceClass"; echo 01 > "$root/sys/bus/usb/devices/1-4:1.0/bInterfaceSubClass"
echo 01 > "$root/sys/bus/usb/devices/1-4:1.0/bInterfaceProtocol"
cat > "$root/usr/share/hwdata/pci.ids" <<'IDS'
# Auszug aus pci.ids
1002  Advanced Micro Devices, Inc. [AMD/ATI]
	73bf  Navi 21 [Radeon RX 6800/6800 XT / 6900 XT]
10ec  Realtek Semiconductor Co., Ltd.
	8125  RTL8125 2.5GbE Controller
8086  Intel Corporation
	2725  Wi-Fi 6E(802.11ax) AX210/AX1675* 2x2 [Typhoon Peak]
C 00  Unclassified device
IDS
# Bootmenü (Limine) wie bei MikOS: Eintrag „MikOS“ mit beiden Kerneln, darunter die Snapshots; Limine
# startet den zuletzt gewählten Eintrag. Die Einstellungen der Limine-Werkzeuge.
install -d "$root/boot" "$root/etc/default" "$root/usr/bin"
cat > "$root/boot/limine.conf" <<'CONF'
timeout: 5
default_entry: 2
remember_last_entry: yes
wallpaper: boot():/mikos-splash.png

comment: machine-id=0123456789abcdef0123456789abcdef
/+MikOS
  //linux
  comment: Kernel version: 6.18.1-arch1-2
  comment: kernel-id=linux
  protocol: linux
  cmdline: quiet nowatchdog splash rw rootflags=subvol=/@ root=UUID=00000000-0000-0000-0000-000000000000

  //linux-lts
  comment: Kernel version: 6.12.60-1-lts
  comment: kernel-id=linux-lts
  protocol: linux
  cmdline: quiet nowatchdog splash rw rootflags=subvol=/@ root=UUID=00000000-0000-0000-0000-000000000000

    //Snapshots
    comment: 5 / 5 snapshots
    ///58 | 2026-12-11 16:41:14
    ////linux
    comment: kernel-id=linux

/EFI fallback
comment: Default EFI loader
comment: order-priority=10
CONF
printf '%s\n' 'ESP_PATH="/boot"' 'KERNEL_CMDLINE[default]+="quiet nowatchdog splash rw rootflags=subvol=/@ root=UUID=00000000-0000-0000-0000-000000000000"' \
  'BOOT_ORDER="*, *lts, *fallback, Snapshots"' 'TARGET_OS_NAME="MikOS"' > "$root/etc/default/limine"
: > "$root/usr/bin/limine-mkinitcpio"

# Paket-Zwischenspeicher: vier Fassungen von mesa (eine überzählig), ein Paket, das nicht mehr
# installiert ist. Die Dateien sind „leer“ (sparse), haben aber eine Größe.
printf '[options]\nCacheDir = /var/cache/pacman/pkg/\n\n[core]\nInclude = /etc/pacman.d/mirrorlist\n\n[extra]\nInclude = /etc/pacman.d/mirrorlist\n\n[mikos]\nServer = https://example.invalid/mikos\n' > "$root/etc/pacman.conf"
# paccache (pacman-contrib) ist da: Die Seite bietet das Aufräumen an
install -D /dev/null "$root/usr/bin/paccache"
for f in "mesa-1:25.3.2-1 31M" "mesa-1:25.3.1-1 31M" "mesa-1:25.3.0-1 30M" "mesa-1:25.2.9-1 30M" \
         "linux-6.18.1.arch1-2 150M" "linux-6.18.0.arch1-1 149M" "alte-app-2.0-1 12M"; do
  read -r file size <<< "$f"
  truncate -s "$size" "$root/var/cache/pacman/pkg/$file-x86_64.pkg.tar.zst"
done

# Protokoll: das letzte vollständige Update vor zwei Tagen
then=$(date -d '2 days ago' +%Y-%m-%dT%H:%M:%S%z)
{
  echo "[$then] [PACMAN] Running 'pacman -Syu'"
  echo "[$then] [PACMAN] synchronizing package lists"
  echo "[$then] [PACMAN] starting full system upgrade"
  echo "[$then] [ALPM] transaction started"
  for p in "linux (6.18.0.arch1-1 -> 6.18.1.arch1-2)" "mesa (1:25.3.1-1 -> 1:25.3.2-1)" "plasma-workspace (6.5.3-1 -> 6.5.4-1)"; do
    echo "[$then] [ALPM] upgraded $p"
  done
  echo "[$then] [ALPM] transaction completed"
} > "$root/var/log/pacman.log"

# Nacharbeiten nach einem Update (seit 0.40): Der Rechner läuft seit drei Tagen – das Update von vor zwei Tagen
# (mesa, plasma-workspace) wirkt also erst nach einem Neustart. Dazu zwei abgelegte Einstellungsdateien: eine
# gewöhnliche (lässt sich übernehmen) und die Liste der Spiegelserver (geschützt).
install -d "$root/proc" "$root/etc/pacman.d"
printf 'cpu  1 2 3 4\nbtime %s\n' "$(date -d '3 days ago' +%s)" > "$root/proc/stat"
printf 'name=probe\nfarbe=blau\n' > "$root/etc/beispiel.conf"
printf 'name=probe\nfarbe=rot\n' > "$root/etc/beispiel.conf.pacnew"
printf 'Server = https://example.invalid/$repo/os/$arch\n' > "$root/etc/pacman.d/mirrorlist"
printf '#Server = https://example.invalid/neu/$repo/os/$arch\n' > "$root/etc/pacman.d/mirrorlist.pacnew"

# Zustand, Start-Einstellungen und Ruhezustand (seit 0.41): ein System wie MikOS ab Werk – Btrfs, über UEFI gestartet,
# Initramfs mit systemd, nur Auslagerung in den Arbeitsspeicher –, ein Dateisystem ohne gezählte Fehler, Kup und
# limine-snapper-sync installiert. Die Attrappen weiter unten liefern dazu eine SATA-Platte ohne Befund, die
# Belegung und einen gescheiterten Dienst.
btrfs_uuid=11111111-2222-3333-4444-555555555555
install -d "$root/sys/fs/btrfs/$btrfs_uuid/devinfo/1" "$root/sys/firmware/efi/efivars" "$root/sys/power" "$root/usr/lib/systemd/system" "$root/usr/bin"
printf 'write_errs 0\nread_errs 0\nflush_errs 0\ncorruption_errs 0\ngeneration_errs 0\n' > "$root/sys/fs/btrfs/$btrfs_uuid/devinfo/1/error_stats"
printf '/dev/nvme0n1p2 / btrfs rw,noatime 0 0\n/dev/nvme0n1p1 /boot vfat rw 0 0\n' > "$root/proc/mounts"
printf 'MemTotal:       16303412 kB\n' > "$root/proc/meminfo"
printf 'Filename Type Size Used Priority\n/dev/zram0 partition 8151704 0 100\n' > "$root/proc/swaps"
printf 'freeze mem disk\n' > "$root/sys/power/state"
printf 'HOOKS=(base systemd plymouth microcode modconf kms keyboard sd-vconsole block filesystems fsck)\n' > "$root/etc/mkinitcpio.conf"
# OsIndicationsSupported: vier Bytes Merkmale, dann der Wert – das unterste Bit heißt „kann in die Einstellungen starten“
printf '\006\000\000\000\001\000\000\000\000\000\000\000' > "$root/sys/firmware/efi/efivars/OsIndicationsSupported-8be4df61-93ca-11d2-aa0d-00e098032b8c"
: > "$root/usr/lib/systemd/system/btrfs-scrub@.timer"
: > "$root/usr/lib/systemd/system/btrfs-scrub@.service"
: > "$root/usr/bin/limine-snapper-sync"
: > "$root/usr/bin/kup-daemon"
printf 'LIMIT_USAGE_PERCENT=85\nMAX_SNAPSHOT_ENTRIES=5\n' > "$root/etc/limine-snapper-sync.conf"

# Ein nachgestelltes Live-System des ISO (seit 0.38, Seite „Installieren“): archiso hängt sein Medium unter
# /run/archiso ein, der Rechner ist über UEFI gestartet, und unter dem festen Pfad liegt der Installer – hier
# eine Attrappe. Sie nennt zwei Platten (eine zu klein), prüft „bereit“ (seit 0.44: ein Hinweis) und spielt einen
# Lauf ab: die Schritte des echten Installers aus dem Repo, in derselben Form. Die Datei mit den Antworten hält sie
# samt ihren Rechten fest; nennt sie eine Schlüsseldatei, legt die Attrappe dort einen Wiederherstellungsschlüssel ab.
install -d "$root/run/archiso" "$root/sys/firmware/efi" "$root/usr/local/bin"
echt="$(dirname "$(readlink -f "$0")")/../../../iso/overlay/airootfs/usr/local/bin/mikos-installieren"
{
  cat <<STUB
#!/bin/sh
case "\$1" in
  --platten) printf '/dev/nvme0n1\t512110190592\tProbe SSD\tgpt\t0\tleer\t\tok\n/dev/sda\t16000000000\tKlein\n' ;;
  --vorab) printf 'ok\tuefi\tGestartet über UEFI.\nhinweis\tstrom\tDas Notebook läuft auf Akku.\n' ;;
  --antworten)
    cp "\$2" "$dest/antworten-gesehen.txt"; stat -c %a "\$2" > "$dest/antworten-rechte.txt"
    schluessel=\$(sed -n 's/^SCHLUESSELDATEI=//p' "\$2")
STUB
  sed -n 's/^step "\(.*\)"$/    printf "\\033[1m==> \1\\033[0m\\n"/p' "$echt"
  cat <<'STUB'
    [ -z "$schluessel" ] || echo "cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv" > "$schluessel"
    echo "    MikOS ist auf /dev/nvme0n1 installiert." ;;
  *) echo "FEHLER: unerwarteter Aufruf" >&2; exit 1 ;;
esac
STUB
} > "$root/usr/local/bin/mikos-installieren"
chmod 755 "$root/usr/local/bin/mikos-installieren"

# Attrappen
cat > "$stubs/pacman" <<'STUB'
#!/bin/sh
case "$1" in
  -Q) if [ $# -eq 1 ]; then
        printf '%s\n' 'linux 6.18.1.arch1-2' 'linux-lts 6.12.60-1' 'mesa 1:25.3.2-1' 'linux-firmware 20261124-1' 'wireless-regdb 2026.10.07-1' \
          'gst-plugin-va 1.28.9-3' 'amd-ucode 20261103-1' \
          'vulkan-radeon 1:25.3.2-1' 'python-alt 3.1-2' 'qt5-alt 5.15.17-1' \
          'cups 2:2.4.21-1' 'cups-filters 2.0.1-3' 'ipp-usb 0.9.34-2' 'nss-mdns 0.15.1-3' 'print-manager 1:6.8.4-1' \
          'system-config-printer 1.5.18-7' 'pipewire 1:1.4.9-1' 'wireplumber 0.5.12-1'
        exit 0
      fi ;;
  # Vela (Seite Vela): in der Paketquelle, noch nicht installiert; was dazukäme bzw. ginge
  -Si) if [ "$2" = mikos-vela ]; then
         printf 'Repository      : mikos\nName            : mikos-vela\nVersion         : 0.3.0.r20261211.1238.g27a4f2f.qt6.12.1.m10-1\nDownload Size   : 9.81 MiB\nInstalled Size  : 38.20 MiB\n'
         exit 0
       fi ;;
  -Sp) printf '%s\n' 'mikos-vela 0.3.0.r20261211.1238.g27a4f2f.qt6.12.1.m10-1 10286694' 'wlroots0.20 0.20.1-1 1048576' \
         'xdg-desktop-portal-wlr 0.8.1-1 52428'; exit 0 ;;
  -Rsp) printf '%s\n' 'mikos-vela 0.3.0.r20261211.1238.g27a4f2f.qt6.12.1.m10-1' 'wlroots0.20 0.20.1-1'; exit 0 ;;
  # Umzug (seit 0.50): von Hand installiert, davon eines aus keiner Paketquelle
  -Qqe) printf '%s\n' gimp htop linux linux-lts mikos-desktop nodejs paru-bin; exit 0 ;;
  -Qqm) echo paru-bin; exit 0 ;;
  -Qq) printf '%s\n' gimp htop linux linux-lts mikos-desktop; exit 0 ;;
  -Slq) printf '%s\n' gimp htop nodejs vlc kdenlive linux linux-lts; exit 0 ;;
  -Qdtq) printf 'python-alt\nqt5-alt\n'; exit 0 ;;
  -Qi) printf 'Name            : python-alt\nVersion         : 3.1-2\nDescription     : Eine Bibliothek, die keiner mehr braucht\nInstalled Size  : 4.20 MiB\n\nName            : qt5-alt\nVersion         : 5.15.17-1\nDescription     : Überbleibsel einer älteren Anwendung\nInstalled Size  : 38.50 MiB\n\n'; exit 0 ;;
esac
exec /usr/bin/pacman "$@"
STUB
d1=$(date -d '9 days ago' '+%Y-%m-%d %H:%M:%S') d2=$(date -d '2 days ago' '+%Y-%m-%d %H:%M:%S')
cat > "$stubs/snapper" <<STUB
#!/bin/sh
echo '{"root":[{"number":0,"type":"single","date":"","cleanup":"","description":"current"},{"number":41,"type":"pre","pre-number":null,"date":"$d1","cleanup":"number","description":"pacman -Syu"},{"number":42,"type":"post","pre-number":41,"date":"$d1","cleanup":"number","description":"firefox linux mesa"},{"number":57,"type":"pre","pre-number":null,"date":"$d2","cleanup":"number","description":"pacman -Syu"},{"number":58,"type":"post","pre-number":57,"date":"$d2","cleanup":"number","description":"gimp kdenlive"}]}'
STUB
cat > "$stubs/checkupdates" <<'STUB'
#!/bin/sh
printf '%s\n' 'firefox 146.0-1 -> 146.0.1-1' 'linux 6.18.1.arch1-2 -> 6.18.2.arch1-1' 'mesa 1:25.3.2-1 -> 1:25.3.3-1'
STUB
chmod 755 "$stubs/pacman" "$stubs/snapper" "$stubs/checkupdates"

# --- Drucker ---------------------------------------------------------------------------------
# Eingerichtet: ein Laser im Netz mit Treiber (Standard) und ein HP am USB-Kabel ohne Treiber
# (über ipp-usb). Gefunden: der Brother von Mike im Netz (geht ohne Treiber, noch nicht
# eingerichtet), derselbe HP und ein älterer Kyocera, der nur PostScript kann (braucht Treiber).
# Am USB-Kabel: der HP (IPP über USB) und ein Samsung ohne IPP (braucht Treiber).
install -d "$root/usr/share/cups/data"
printf 'passwd: files systemd\nhosts: mymachines mdns4_minimal [NOTFOUND=return] resolve [!UNAVAIL=return] files myhostname dns\n' \
  > "$root/etc/nsswitch.conf"
printf '%%!PS testprint\n' > "$root/usr/share/cups/data/testprint"
usb() { # gerät datei=wert …
  local d="$root/sys/bus/usb/devices/$1" kv
  shift
  install -d "$d"
  for kv in "$@"; do echo "${kv#*=}" > "$d/${kv%%=*}"; done
}
usb 1-2 idVendor=04e8 idProduct=330f "manufacturer=Samsung Electronics Co., Ltd." "product=ML-2160 Series" serial=Z7TBB8KD
usb 1-2:1.0 bInterfaceClass=07 bInterfaceSubClass=01 bInterfaceProtocol=02
usb 1-3 idVendor=03f0 idProduct=3d53 manufacturer=HP "product=DeskJet 2700 series" serial=CN12AB34CD
usb 1-3:1.0 bInterfaceClass=07 bInterfaceSubClass=01 bInterfaceProtocol=02
usb 1-3:1.1 bInterfaceClass=07 bInterfaceSubClass=01 bInterfaceProtocol=04
usb 1-4 idVendor=046d idProduct=c52b "product=USB Receiver"
usb 1-4:1.0 bInterfaceClass=03

# --- Geräte-Check (seit 0.49) ------------------------------------------------------------------
# Ein Notebook am Dock: WLAN verbunden, Netzwerkkabel im Dock, Kamera, zwei Bildschirme; am Dock ein Empfänger für Maus
# und Tastatur, der sich nach dem Standby zweimal abgemeldet hat, während das Dock blieb (das Protokoll dazu liefert die
# Attrappe für journalctl).
usb 3-4 idVendor=0bda idProduct=5411 "manufacturer=Dell Inc." "product=Dock WD19" bDeviceClass=09
usb 3-4.1 idVendor=046d idProduct=c548 manufacturer=Logitech "product=USB Receiver" bDeviceClass=00
usb 3-4.3 idVendor=0bda idProduct=8153 manufacturer=Realtek "product=USB 10/100/1000 LAN" bDeviceClass=00
install -d "$root/sys/bus/usb/devices/3-4.1/power" "$root/sys/class/net/enp0s20u4u3/device" "$root/sys/class/video4linux/video0" \
  "$root/sys/class/drm/card1-eDP-1" "$root/sys/class/drm/card1-DP-5"
echo auto > "$root/sys/bus/usb/devices/3-4.1/power/control"
echo up > "$root/sys/class/net/wlan0/operstate"
echo up > "$root/sys/class/net/enp0s20u4u3/operstate"; echo 1 > "$root/sys/class/net/enp0s20u4u3/type"
echo 1000 > "$root/sys/class/net/enp0s20u4u3/speed"
echo "HP HD Camera: HP HD Camera" > "$root/sys/class/video4linux/video0/name"; echo 0 > "$root/sys/class/video4linux/video0/index"
echo connected | tee "$root/sys/class/drm/card1-eDP-1/status" > "$root/sys/class/drm/card1-DP-5/status"
echo 1920x1200 > "$root/sys/class/drm/card1-eDP-1/modes"; echo 5120x1440 > "$root/sys/class/drm/card1-DP-5/modes"
{ printf '\000\377\377\377\377\377\377\000'; head -c 64 /dev/zero; printf '\000\000\000\374\000DELL U4919DW\n'; head -c 38 /dev/zero; } \
  > "$root/sys/class/drm/card1-DP-5/edid"
printf '#!/bin/sh\nprintf ":80\\n*:72\\n"\n' > "$stubs/nmcli"
cat > "$stubs/pactl" <<'STUB'
#!/bin/sh
case "$*" in
  *info) echo '{"default_sink_name":"alsa_output.usb-dock","default_source_name":"alsa_input.intern"}' ;;
  *sinks) echo '[{"name":"alsa_output.intern","description":"Lautsprecher des Notebooks","mute":false},{"name":"alsa_output.usb-dock","description":"Dock WD19 Audio","mute":false}]' ;;
  *sources) echo '[{"name":"alsa_input.intern","description":"Internes Mikrofon","mute":true}]' ;;
esac
STUB
chmod 755 "$stubs/nmcli" "$stubs/pactl"

cat > "$stubs/systemctl" <<'STUB'
#!/bin/sh
# Zustand (seit 0.41): ein gescheiterter Dienst des Systems, keiner des Benutzers
case "$*" in
  "list-units --failed"*) echo '[{"unit":"probe-dienst.service","load":"loaded","active":"failed","sub":"failed","description":"Probe-Dienst"}]'; exit 0 ;;
  "--user list-units --failed"*) echo '[]'; exit 0 ;;
esac
# sonst nur „systemctl show“ für die Drucker-Seite: Druckdienst bereit (startet bei Bedarf), Druckersuche an
[ "$1" = show ] || exit 0
printf 'Id=cups.socket\nLoadState=loaded\nActiveState=active\nUnitFileState=enabled\n\n'
printf 'Id=cups.service\nLoadState=loaded\nActiveState=inactive\nUnitFileState=disabled\n\n'
printf 'Id=avahi-daemon.service\nLoadState=loaded\nActiveState=active\nUnitFileState=enabled\n\n'
# für die Hardware-Regeln (Seite System): Bluetooth ist aus
printf 'Id=bluetooth.service\nLoadState=loaded\nActiveState=inactive\nUnitFileState=disabled\n'
STUB
# Zustand (seit 0.41): UDisks nennt eine SATA-Platte, die sich selbst für gesund hält; df die Belegung von System
# und EFI-Partition (60 GiB von 100 frei, 0,7 GiB von 2 frei)
cat > "$stubs/udisksctl" <<'STUB'
#!/bin/sh
[ "$1" = dump ] || exit 1
cat <<'DUMP'
/org/freedesktop/UDisks2/drives/Samsung_SSD_870_S5Y1NX0R123456:
  org.freedesktop.UDisks2.Drive:
    ConnectionBus:              
    MediaRemovable:             false
    Model:                      Samsung SSD 870
    Optical:                    false
    Removable:                  false
    Size:                       500107862016
  org.freedesktop.UDisks2.Drive.Ata:
    SmartEnabled:                               true
    SmartFailing:                               false
    SmartNumAttributesFailing:                  0
    SmartNumBadSectors:                         0
    SmartPowerOnSeconds:                        3600000
    SmartSupported:                             true
    SmartTemperature:                           305.15
    SmartUpdated:                               1797613570
DUMP
STUB
cat > "$stubs/df" <<'STUB'
#!/bin/sh
printf '   1B-blocks        Used        Avail Mounted on\n107374182400 42949672960  64424509440 /\n  2147483648  1395864371    751619277 /boot\n'
STUB
chmod 755 "$stubs/udisksctl" "$stubs/df"
cat > "$stubs/journalctl" <<'STUB'
#!/bin/sh
# Geräte-Check (seit 0.49): zweimal Standby, der Empfänger am Dock meldet sich dabei ab, das Dock nicht
case "$*" in
  _TRANSPORT=kernel*)
    zeile() { printf '%s.000000 rechner kernel: %s\n' "$1" "$2"; }
    da() { zeile "$1" "usb $2: New USB device found, idVendor=$3, idProduct=$4, bcdDevice= 5.01"; zeile "$1" "usb $2: Product: $6"; zeile "$1" "usb $2: Manufacturer: $5"; }
    jetzt=$(date +%s)
    zeile $((jetzt - 200000)) "Linux version 6.18.1-arch1-2"
    da $((jetzt - 199999)) 3-4 0bda 5411 "Dell Inc." "Dock WD19"
    da $((jetzt - 199998)) 3-4.1 046d c548 Logitech "USB Receiver"
    for vor in 100000 20000; do
      t=$((jetzt - vor))
      zeile $t "PM: suspend entry (s2idle)"
      zeile $((t + 600)) "PM: suspend exit"
      zeile $((t + 602)) "usb 3-4.1: USB disconnect, device number 7"
      da $((t + 640)) 3-4.1 046d c548 Logitech "USB Receiver"
    done
    exit 0 ;;
esac
# sonst nur das Kernel-Protokoll dieses Starts (Seite System, Firmware)
printf '%s\n' 'Bluetooth: hci0: Direct firmware load for intel/ibt-0041-0041.sfi failed with error -2' \
  'iwlwifi 0000:05:00.0: loaded firmware version 89.202a2f7b.0 ty-a0-gf-a0-89.ucode'
STUB
chmod 755 "$stubs/journalctl"
cat > "$stubs/lpstat" <<'STUB'
#!/bin/sh
case "$1" in
  -d) echo "system default destination: Buero_Laser" ;;
  -v) echo "device for Buero_Laser: socket://192.168.178.30:9100"
      echo "device for HP_DeskJet_2700: dnssd://HP%20DeskJet%202700%20series%20%5BCN12AB34CD%5D._ipp._tcp.local/?uuid=5b0a5c4e-1d2f-4a51-9e2a-0c3d4e5f6a7b" ;;
esac
STUB
cat > "$stubs/lpoptions" <<'STUB'
#!/bin/sh
case "$2" in
  Buero_Laser) echo "copies=1 device-uri=socket://192.168.178.30:9100 printer-info=Buero_Laser printer-is-accepting-jobs=true printer-is-temporary=false printer-make-and-model='Generic PCL 6/PCL XL Printer Foomatic/pxlcolor' printer-state=3 printer-state-reasons=none" ;;
  HP_DeskJet_2700) echo "copies=1 device-uri=dnssd://HP%20DeskJet%202700%20series%20%5BCN12AB34CD%5D._ipp._tcp.local/?uuid=5b0a5c4e-1d2f-4a51-9e2a-0c3d4e5f6a7b printer-info='HP DeskJet 2700 series' printer-is-accepting-jobs=true printer-is-temporary=false printer-make-and-model='HP DeskJet 2700 series - IPP Everywhere' printer-state=3 printer-state-reasons=none" ;;
  *) echo "lpoptions: The printer or class does not exist." >&2; exit 1 ;;
esac
STUB
cat > "$stubs/lp" <<'STUB'
#!/bin/sh
# lp -d NAME DATEI
echo "request id is $2-7 (1 file(s))"
STUB
cat > "$stubs/ippfind" <<'STUB'
#!/bin/sh
# Felder wie bei „ippfind … --exec printf …“: Name, Schema (ipp/ipps), Domäne, Rechner, ty, pdl, URF, UUID,
# usb_HWID, usb_SER (Tabulator dazwischen)
t=$(printf '\t')
echo "Brother MFC-L8690CDW series${t}ipp${t}local.${t}BRW105BAD2B1A3C.local.${t}Brother MFC-L8690CDW series${t}application/octet-stream,image/urf,image/pwg-raster,application/pdf,image/jpeg${t}W8,SRGB24,CP1,IS1-4,MT1-3-4-5-8,OB10,PQ4,RS300-600,V1.4,DM1${t}e3248000-80ce-11db-8000-30055c773bcf${t}${t}"
echo "Brother MFC-L8690CDW series${t}ipps${t}local.${t}BRW105BAD2B1A3C.local.${t}Brother MFC-L8690CDW series${t}application/octet-stream,image/urf,image/pwg-raster,application/pdf,image/jpeg${t}W8,SRGB24,CP1,IS1-4,MT1-3-4-5-8,OB10,PQ4,RS300-600,V1.4,DM1${t}e3248000-80ce-11db-8000-30055c773bcf${t}${t}"
echo "HP DeskJet 2700 series [CN12AB34CD]${t}ipp${t}local.${t}localhost.${t}HP DeskJet 2700 series${t}application/pdf,image/urf,image/pwg-raster,image/jpeg${t}V1.4,W8,SRGB24,RS300-600,DM1${t}5b0a5c4e-1d2f-4a51-9e2a-0c3d4e5f6a7b${t}03f0:3d53${t}CN12AB34CD"
echo "Kyocera FS-1020D${t}ipp${t}local.${t}KM2A4E21.local.${t}Kyocera FS-1020D${t}application/postscript,application/vnd.hp-pcl${t}${t}4509a320-00a0-008f-00b6-002507510eca${t}${t}"
STUB
chmod 755 "$stubs/systemctl" "$stubs/lpstat" "$stubs/lpoptions" "$stubs/lp" "$stubs/ippfind"

# --- Vela ------------------------------------------------------------------------------------
# Ein Prozessor mit x86-64-v3 (zwei Kerne) und die Grafikkarte von oben mit Vulkan 1.4; dazu
# llvmpipe, das nicht zählt.
flags='fpu vme de pse tsc msr pae mce cx8 apic sep mtrr pge mca cmov pat pse36 clflush mmx fxsr sse sse2 ht syscall nx mmxext fxsr_opt pdpe1gb rdtscp lm constant_tsc rep_good nopl nonstop_tsc cpuid extd_apicid aperfmperf rapl pni pclmulqdq monitor ssse3 fma cx16 sse4_1 sse4_2 movbe popcnt aes xsave avx f16c rdrand lahf_lm cmp_legacy svm extapic cr8_legacy abm sse4a misalignsse 3dnowprefetch osvw ibs skinit wdt tce topoext perfctr_core bmi1 avx2 smep bmi2 erms invpcid cqm rdt_a rdseed adx smap clflushopt clwb sha_ni xsaveopt xsavec xgetbv1 xsaves'
for n in 0 1; do
  printf 'processor\t: %s\nvendor_id\t: AuthenticAMD\nmodel name\t: AMD Ryzen 7 5800X 8-Core Processor\nflags\t\t: %s\n\n' "$n" "$flags"
done > "$root/proc/cpuinfo"
cat > "$stubs/vulkaninfo" <<'STUB'
#!/bin/sh
printf '==========\nVULKANINFO\n==========\n\nVulkan Instance Version: 1.4.321\n\n\nDevices:\n========\n'
printf 'GPU0:\n\tapiVersion         = 1.4.318\n\tdriverVersion      = 25.3.2\n\tvendorID           = 0x1002\n\tdeviceID           = 0x73bf\n'
printf '\tdeviceType         = PHYSICAL_DEVICE_TYPE_DISCRETE_GPU\n\tdeviceName         = AMD Radeon RX 6800 XT (RADV NAVI21)\n\tdriverName         = radv\n'
printf 'GPU1:\n\tapiVersion         = 1.4.318\n\tdeviceType         = PHYSICAL_DEVICE_TYPE_CPU\n\tdeviceName         = llvmpipe (LLVM 21.1.6, 256 bits)\n\tdriverName         = llvmpipe\n'
STUB
chmod 755 "$stubs/vulkaninfo"
