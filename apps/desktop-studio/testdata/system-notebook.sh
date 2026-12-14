#!/usr/bin/env bash
# Beispieldaten wie auf Mikes Notebook nach einer frischen Installation (HP mit Intel Tiger Lake):
# alles eingerichtet, nichts aufzuräumen, neun Hardware-Regeln treffen zu. Mit genau diesem Stand
# fror die Seite System ein (12.12.2026) – die Daten aus system-beispiel.sh zeigten das nicht.
#
#   system-notebook.sh ZIEL      (baut auf system-beispiel.sh auf: erst dessen Daten, dann diese)
set -euo pipefail
dest="${1:?Aufruf: system-notebook.sh ZIEL}"
bash "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/system-beispiel.sh" "$dest"
root="$dest/root" stubs="$dest/stubs"

# Kernel
rm -r "$root/usr/lib/modules"
echo "7.3.8-arch1-1" > "$root/proc/sys/kernel/osrelease"
for k in "7.3.8-arch1-1 linux" "6.18.67-1-lts linux-lts"; do
  read -r release base <<< "$k"
  install -d "$root/usr/lib/modules/$release"
  echo "$base" > "$root/usr/lib/modules/$release/pkgbase"
done
printf 'processor\t: 0\nvendor_id\t: GenuineIntel\n' > "$root/proc/cpuinfo"
install -d "$root/sys/class/dmi/id"; echo 10 > "$root/sys/class/dmi/id/chassis_type"

# Akku wie am EliteBook: Ladung statt Energie, keine Ladegrenze im Kernel; Netzteil
echo HP > "$root/sys/class/dmi/id/sys_vendor"
bat="$root/sys/class/power_supply/BAT0"
install -d "$bat" "$root/sys/class/power_supply/AC"
echo Mains > "$root/sys/class/power_supply/AC/type"
while read -r f v; do echo "$v" > "$bat/$f"; done << 'AKKU'
type Battery
present 1
status Not charging
capacity 99
cycle_count 212
charge_full 5343000
charge_full_design 7030000
voltage_min_design 7700000
manufacturer 333-AC-13-A
model_name HK04054XL
AKKU

# PCI und USB: Intel-Grafik, WLAN, Ton (SOF), Mobilfunk, Sensor-Hub, Thunderbolt; Fingerabdruck-Leser
rm -r "$root/sys/bus/pci/devices" "$root/sys/bus/usb/devices" "$root/sys/class/net/wlan0"
pci() {
  local d="$root/sys/bus/pci/devices/$1"
  install -d "$d"
  echo "$2" > "$d/class"; echo "$3" > "$d/vendor"; echo "$4" > "$d/device"
  [[ -n $5 ]] && ln -s "../../../bus/pci/drivers/$5" "$d/driver"
  [[ $6 == 1 ]] && echo 1 > "$d/boot_vga"
  return 0
}
pci 0000:00:02.0 0x030000 0x8086 0x9a49 i915 1
pci 0000:00:14.3 0x028000 0x8086 0xa0f0 iwlwifi 0
pci 0000:00:1f.3 0x040100 0x8086 0xa0c8 sof-audio-pci-intel-tgl 0
pci 0000:02:00.0 0x0d4000 0x8086 0x7360 iosm 0
pci 0000:00:12.0 0x070000 0x8086 0xa0fc intel_ish_ipc 0
pci 0000:00:0d.2 0x0c0340 0x8086 0x9a1b thunderbolt 0
install -d "$root/sys/class/net/wlp0s20f3/wireless"
ln -s ../../../bus/pci/devices/0000:00:14.3 "$root/sys/class/net/wlp0s20f3/device"
usb() {
  local d="$root/sys/bus/usb/devices/$1" kv
  shift
  install -d "$d"
  for kv in "$@"; do echo "${kv#*=}" > "$d/${kv%%=*}"; done
}
usb 3-10 idVendor=8087 idProduct=0026
usb 3-10:1.0 bInterfaceClass=e0 bInterfaceSubClass=01 bInterfaceProtocol=01
usb 3-7 idVendor=0483 idProduct=2016
cat > "$root/usr/share/hwdata/pci.ids" <<'IDS'
8086  Intel Corporation
	9a49  TigerLake-LP GT2 [Iris Xe Graphics]
C 00  Unclassified device
IDS
install -d "$root/etc/pam.d"
printf '#%%PAM-1.0\nauth      sufficient  pam_fprintd.so  # MikOS Cockpit: Fingerabdruck\nauth      include   system-auth\n' > "$root/etc/pam.d/sudo"

# Bootmenü wie nach der Installation: linux als Standard, drei Sekunden
cat > "$root/boot/limine.conf" <<'CONF'
timeout: 3
default_entry: 2
remember_last_entry: no
wallpaper: boot():/mikos-splash.png

/+MikOS
  comment: machine-id=0123456789abcdef0123456789abcdef order-priority=50
  //linux
  comment: 7.3.8-arch1-1
  comment: kernel-id=linux
  protocol: linux
  cmdline: root=UUID=0 rootflags=subvol=/@ rw quiet splash nowatchdog

  //linux-lts
  comment: 6.18.67-1-lts
  comment: kernel-id=linux-lts
  protocol: linux
  cmdline: root=UUID=0 rootflags=subvol=/@ rw quiet splash nowatchdog

    //Snapshots
    comment: 6 / 8 snapshots
    ///10 │ 2026-12-12 16:20:04
    ////linux
    comment: kernel-id=linux

/EFI fallback
comment: Default EFI loader
CONF

# Zwischenspeicher: viele Pakete, nichts Überzähliges
rm -r "$root/var/cache/pacman/pkg"; install -d "$root/var/cache/pacman/pkg"
for i in $(seq 1 903); do truncate -s 3M "$root/var/cache/pacman/pkg/paket$i-1.0-1-x86_64.pkg.tar.zst"; done
now=$(date +%Y-%m-%dT%H:%M:%S%z)
printf '%s\n' "[$now] [PACMAN] Running 'pacman -Syu'" "[$now] [PACMAN] synchronizing package lists" \
  "[$now] [PACMAN] starting full system upgrade" > "$root/var/log/pacman.log"

cat > "$stubs/pacman" <<'STUB'
#!/bin/sh
case "$1" in
  -Q) if [ $# -eq 1 ]; then
        printf '%s\n' 'linux 7.3.8.arch1-1' 'linux-lts 6.18.67-1' 'mesa 1:26.3.1-3' 'vulkan-intel 1:26.3.1-3' \
          'intel-media-driver 26.3.5-1' 'vpl-gpu-rt 26.3.5-1' 'gst-plugin-va 1.28.9-3' 'linux-firmware 20261124-1' 'wireless-regdb 2026.10.07-1' \
          'intel-ucode 20261103-1' 'sof-firmware 2026.09-1' 'bluez 5.85-1' 'bluez-utils 5.85-1' 'modemmanager 1.26.0-1' \
          'fprintd 1.94.5-1' 'iio-sensor-proxy 3.8-1' 'bolt 0.9.10-1' 'power-profiles-daemon 0.30-1' 'pipewire 1:1.4.9-1' 'wireplumber 0.5.12-1' \
          'cups 2:2.4.21-1' 'pacman-contrib 1.13.1-1'
        i=1; while [ $i -le 903 ]; do echo "paket$i 1.0-1"; i=$((i + 1)); done
        exit 0
      fi ;;
  -Qdtq) exit 1 ;;
esac
exec /usr/bin/pacman "$@"
STUB
d=$(date '+%Y-%m-%d %H:%M:%S')
cat > "$stubs/snapper" <<STUB
#!/bin/sh
echo '{"root":[{"number":0,"date":"","description":"current"},{"number":5,"date":"$d","description":"a"},{"number":6,"date":"$d","description":"b"},{"number":7,"date":"$d","description":"c"},{"number":8,"date":"$d","description":"d"},{"number":9,"date":"$d","description":"e"},{"number":10,"date":"$d","description":"f"}]}'
STUB
cat > "$stubs/systemctl" <<'STUB'
#!/bin/sh
[ "$1" = show ] || exit 0
printf 'Id=cups.socket\nLoadState=loaded\nActiveState=active\nUnitFileState=enabled\n\n'
printf 'Id=ModemManager.service\nLoadState=loaded\nActiveState=active\nUnitFileState=enabled\n\n'
printf 'Id=bluetooth.service\nLoadState=loaded\nActiveState=active\nUnitFileState=enabled\n\n'
printf 'Id=power-profiles-daemon.service\nLoadState=loaded\nActiveState=active\nUnitFileState=enabled\n'
STUB
cat > "$stubs/journalctl" <<'STUB'
#!/bin/sh
printf '%s\n' 'platform regulatory.0: Direct firmware load for regulatory.db failed with error -2' \
  'iwlwifi 0000:00:14.3: loaded firmware version 77.0b4c06ad.0 QuZ-a0-hr-b0-77.ucode'
STUB
chmod 755 "$stubs/pacman" "$stubs/snapper" "$stubs/systemctl" "$stubs/journalctl"
