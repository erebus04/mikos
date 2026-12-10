#!/usr/bin/env bash
# Beispieldaten für die System-Seite von Desktop Studio: ein nachgestelltes System unter ZIEL/root
# und Attrappen für pacman, snapper und checkupdates unter ZIEL/stubs. Gebraucht im Paketbau
# (PKGBUILD, check) und in der Probe (Bildschirmfotos mit Inhalt).
#
#   system-beispiel.sh ZIEL
#
# Danach: DESKTOP_STUDIO_SYSTEM_ROOT=ZIEL/root PATH=ZIEL/stubs:$PATH desktop-studio --system
# Die Attrappe für pacman beantwortet nur -Q, -Qdtq und -Qi; alles andere geht an das echte pacman.
set -euo pipefail
dest="${1:?Aufruf: system-beispiel.sh ZIEL}"
root="$dest/root" stubs="$dest/stubs"
rm -rf "$root" "$stubs"
install -d "$root/proc/sys/kernel" "$root/usr/share/hwdata" "$root/etc" "$root/var/log" "$root/var/cache/pacman/pkg" "$stubs"

# Kernel: der laufende und ein LTS-Kernel als Reserve
echo "6.18.1-2-cachyos" > "$root/proc/sys/kernel/osrelease"
for k in "6.18.1-2-cachyos linux-cachyos" "6.12.60-1-cachyos-lts linux-cachyos-lts"; do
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
install -d "$root/var/lib/chwd/local/pci/graphic_drivers"
printf '[amd]\ndesc = "Mesa open source driver for AMD"\npackages = "mesa lib32-mesa vulkan-radeon"\n' \
  > "$root/var/lib/chwd/local/pci/graphic_drivers/profiles.toml"

# Paket-Zwischenspeicher: vier Fassungen von mesa (eine überzählig), ein Paket, das nicht mehr
# installiert ist. Die Dateien sind „leer“ (sparse), haben aber eine Größe.
printf '[options]\nCacheDir = /var/cache/pacman/pkg/\n' > "$root/etc/pacman.conf"
# paccache (pacman-contrib) ist da: Die Seite bietet das Aufräumen an
install -D /dev/null "$root/usr/bin/paccache"
for f in "mesa-1:25.3.2-1 31M" "mesa-1:25.3.1-1 31M" "mesa-1:25.3.0-1 30M" "mesa-1:25.2.9-1 30M" \
         "linux-cachyos-6.18.1-2 150M" "linux-cachyos-6.18.0-1 149M" "alte-app-2.0-1 12M"; do
  read -r file size <<< "$f"
  truncate -s "$size" "$root/var/cache/pacman/pkg/$file-x86_64.pkg.tar.zst"
done

# Protokoll: die letzte vollständige Aktualisierung vor zwei Tagen
then=$(date -d '2 days ago' +%Y-%m-%dT%H:%M:%S%z)
{
  echo "[$then] [PACMAN] Running 'pacman -Syu'"
  echo "[$then] [PACMAN] synchronizing package lists"
  echo "[$then] [PACMAN] starting full system upgrade"
  for p in "linux-cachyos (6.18.0-1 -> 6.18.1-2)" "mesa (1:25.3.1-1 -> 1:25.3.2-1)" "plasma-workspace (6.5.3-1 -> 6.5.4-1)"; do
    echo "[$then] [ALPM] upgraded $p"
  done
  echo "[$then] [ALPM] transaction completed"
} > "$root/var/log/pacman.log"

# Attrappen
cat > "$stubs/pacman" <<'STUB'
#!/bin/sh
case "$1" in
  -Q) if [ $# -eq 1 ]; then
        printf '%s\n' 'chwd 1.17.0-1' 'linux-cachyos 6.18.1-2' 'linux-cachyos-lts 6.12.60-1' 'mesa 1:25.3.2-1' \
          'vulkan-radeon 1:25.3.2-1' 'python-alt 3.1-2' 'qt5-alt 5.15.17-1'
        exit 0
      fi ;;
  -Qdtq) printf 'python-alt\nqt5-alt\n'; exit 0 ;;
  -Qi) printf 'Name            : python-alt\nVersion         : 3.1-2\nDescription     : Eine Bibliothek, die keiner mehr braucht\nInstalled Size  : 4.20 MiB\n\nName            : qt5-alt\nVersion         : 5.15.17-1\nDescription     : Überbleibsel einer älteren Anwendung\nInstalled Size  : 38.50 MiB\n\n'; exit 0 ;;
esac
exec /usr/bin/pacman "$@"
STUB
d1=$(date -d '9 days ago' '+%Y-%m-%d %H:%M:%S') d2=$(date -d '2 days ago' '+%Y-%m-%d %H:%M:%S')
cat > "$stubs/snapper" <<STUB
#!/bin/sh
echo '{"root":[{"number":0,"date":"","description":"current"},{"number":41,"date":"$d1","description":"pacman -Syu"},{"number":42,"date":"$d1","description":"pacman -Syu"},{"number":57,"date":"$d2","description":"pacman -Syu"},{"number":58,"date":"$d2","description":"pacman -Syu"}]}'
STUB
cat > "$stubs/checkupdates" <<'STUB'
#!/bin/sh
printf '%s\n' 'firefox 146.0-1 -> 146.0.1-1' 'linux-cachyos 6.18.1-2 -> 6.18.2-1' 'mesa 1:25.3.2-1 -> 1:25.3.3-1'
STUB
chmod 755 "$stubs/pacman" "$stubs/snapper" "$stubs/checkupdates"
