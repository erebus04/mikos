# MikOS-ISO

Das MikOS-ISO ist das Live- und Installationsmedium von CachyOS mit einem umgestellten
Installer. Installiert wird ein CachyOS-System mit den MikOS-Vorgaben:

| Bereich | CachyOS-ISO | MikOS-ISO |
|---|---|---|
| Bootmanager | Auswahl aus vier | nur Limine (UEFI und BIOS) |
| Dateisystem | Btrfs, XFS, ext4, F2FS, ZFS | nur Btrfs, mit Snapper |
| Snapshots im Bootmenü | Vorgabe von CachyOS | die letzten 5 |
| Desktop | Auswahl aus 18 | nur KDE Plasma, Seite entfällt |
| Design | CachyOS | MikOS (Pakete `mikos-desktop`, `mikos-boot`) |
| Anmeldebildschirm | Plasma Login Manager | SDDM mit SilentSDDM |
| Software | CachyOS-Auswahl | zusätzlich OnlyOffice, Helium, FreeCAD, Flatpak, Orca Slicer |
| Browser | Firefox vorgewählt | Helium; Firefox bleibt wählbar |

Unverändert von CachyOS bleiben: die Live-Umgebung selbst, Kernel, Treibererkennung, Paketquellen
und die Systemkennung (`/etc/os-release`). Die Kennung bleibt bewusst „CachyOS“, weil Limine, die
Snapshot-Einträge und die CachyOS-Werkzeuge sich darauf verlassen. Name und Logo „MikOS“ erscheinen
im Installer, im Info-Center, im Startbild, am Anmeldebildschirm und auf dem Desktop.

## Bauen

Auf einem CachyOS-Rechner aus einem Klon dieses Repos. Gebraucht werden rund 25 GB freier Platz
und eine Internetverbindung; der Bau dauert 20 bis 60 Minuten.

```bash
git clone https://github.com/erebus04/mikos.git ~/MikOS   # einmalig; später: git -C ~/MikOS pull
~/MikOS/iso/build.sh --prepare-only # Probelauf: Profil erzeugen und prüfen, wenige Minuten
~/MikOS/iso/build.sh                # ISO bauen
```

Das Ergebnis liegt in `~/MikOS/iso/out/`: `mikos-JJJJ.MM.TT-x86_64.iso`, die Prüfsumme, die Liste
der Pakete des Live-Systems und das Bauprotokoll. Das ISO bringt keine MikOS-Pakete mit: Der
Installer holt sie wie alle anderen Pakete aus dem Netz, aus der öffentlichen Paketquelle
[mikos-repo](https://github.com/erebus04/mikos-repo). Installiert wird also immer deren aktueller Stand.

Bricht `build.sh` mit einer Meldung ab, ist nichts am System verändert außer den nachinstallierten
Bauwerkzeugen (`archiso`, `grub`, `python-ruamel-yaml` u. a.).

## Testen

Zuerst in einer virtuellen Maschine, nicht auf einem Rechner mit Daten.

```bash
sudo pacman -S --needed qemu-desktop edk2-ovmf
cd ~/MikOS/iso/out
qemu-img create -f qcow2 mikos-test.qcow2 40G
cp /usr/share/edk2/x64/OVMF_VARS.4m.fd mikos-test-vars.fd
qemu-system-x86_64 -enable-kvm -cpu host -smp 4 -m 6G \
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \
  -drive if=pflash,format=raw,file=mikos-test-vars.fd \
  -drive file=mikos-test.qcow2,if=virtio \
  -cdrom mikos-*.iso \
  -device virtio-vga-gl -display gtk,gl=on -nic user,model=virtio-net-pci
```

Nach der Installation dieselbe Zeile ohne `-cdrom mikos-*.iso` starten.

Im Live-System:

- [ ] Bootmenü des Mediums zeigt „MikOS“ und den Gipfel-Hintergrund
- [ ] Der Installer startet aus dem Begrüßungsfenster und heißt „MikOS“
- [ ] Seite Bootmanager: nur Limine
- [ ] Partitionierung „Festplatte löschen“: als Dateisystem nur Btrfs
- [ ] Keine Seite „Desktop“; auf der Seite Pakete stehen „MikOS“ und „KDE-Desktop“ fest angehakt
- [ ] Die Installation läuft bis „Alles erledigt“ durch

Im installierten System:

- [ ] Limine-Menü, danach das Gipfel-Startbild
- [ ] Anmeldebildschirm SilentSDDM mit deutschen Hilfetexten
- [ ] Desktop im MikOS-Design: dunkle Leiste, Gipfel-Startknopf, Plastik-Fensterrahmen
- [ ] `mikos-info` zeigt die Vorgaben-Datei und „Snapshots im Bootmenü 5“
- [ ] Info-Center: „MikOS“ mit Gipfel-Logo
- [ ] OnlyOffice, Helium und FreeCAD sind im Startmenü; Orca Slicer erscheint einige Minuten
      nach dem ersten Start (wird im Hintergrund geladen)
- [ ] Nach einem zweiten Neustart: Im Limine-Menü erscheinen Snapshot-Einträge

Wenn etwas nicht stimmt, helfen diese Ausgaben bei der Fehlersuche:

```bash
cat /var/log/mikos-install.log               # Einrichtung während der Installation
journalctl -b -u mikos-firstboot --no-pager  # Einrichtung beim ersten Start
mikos-info
```

Bricht schon der Installer ab, liegt sein Protokoll im Live-System unter
`~/cachy-install.log`.

## Auf einen USB-Stick schreiben

```bash
lsblk                                       # den Stick heraussuchen, z. B. /dev/sdb
sudo dd if=mikos-JJJJ.MM.TT-x86_64.iso of=/dev/sdX bs=4M status=progress oflag=sync
```

`dd` überschreibt das angegebene Laufwerk ohne Rückfrage – den Namen vorher zweimal prüfen.

## Nach der Installation

- **Erster Start:** `mikos-firstboot` holt im Hintergrund nach, was im Installer nicht geht
  (Orca Slicer über Flatpak, Abgleich der Snapshots im Bootmenü) und schaltet sich danach ab.
- **Erstes Anmelden:** `mikos-look` richtet einmalig GTK- und Flatpak-Programme auf das Design ein.
- **Updates:** Die Paketquelle `[mikos]` ist eingetragen. MikOS-Pakete kommen mit der normalen
  Systemaktualisierung (`mikos-update` oder `sudo pacman -Syu`), ohne Klon und ohne GitHub-Zugang.

## Aufbau

| Datei | Aufgabe |
|---|---|
| `build.sh` | Bauablauf: Voraussetzungen, CachyOS-Profil holen, MikOS-Profil erzeugen, Installer-Probe, `mkarchiso` |
| `upstream.conf` | Festgelegter Stand des CachyOS-Live-ISO-Profils |
| `lib/prepare-profile.sh` | Macht aus dem CachyOS-Profil das MikOS-Profil |
| `overlay/airootfs/usr/local/bin/mikos-installer-config` | Stellt im Live-System den Installer auf MikOS um |
| `overlay/airootfs/usr/local/bin/mikos-installer-repo` | Installer-Schritt: Paketquelle `[mikos]` im Zielsystem eintragen |
| `overlay/airootfs/usr/share/mikos/installer/` | Logo und Willkommensbild des Installers |
| `overlay/boot/` | Hintergrund für das Bootmenü des Mediums |
| `../system/installer-setup` | Installer-Schritt im Zielsystem: `mikos-apply --sddm`, erster Start, erstes Anmelden |
| `../system/firstboot`, `mikos-firstboot.service` | Einrichtung beim ersten Start |

Es gibt keinen eigenen Fork des CachyOS-ISO und keinen eigenen Installer. `build.sh` holt das
Profil von CachyOS in einem festgelegten Stand und ändert es an wenigen, geprüften Stellen. Der
Installer wird erst beim Start im Live-System umgestellt, auf Grundlage des dann aktuellen
Calamares-Pakets von CachyOS; so bleiben dessen Korrekturen erhalten.

## Wenn CachyOS etwas ändert

Jede Änderung am CachyOS-Profil und am Installer prüft vorher, ob die Stelle noch so aussieht
wie erwartet. Passt etwas nicht mehr, bricht der Bau bzw. der Start des Installers mit einer
Meldung ab, statt still ein unverändertes CachyOS zu installieren.

- **Bau schlägt bei „Installer-Probe“ fehl:** CachyOS hat den Installer umgebaut. Die Meldung
  nennt die Stelle; `mikos-installer-config` muss angepasst werden.
- **`mkarchiso` findet ein Paket nicht:** Die Paketliste des festgelegten Profils ist veraltet.
  Mit `iso/build.sh --upstream latest --prepare-only` den neuesten Stand probieren; läuft er durch,
  dessen Commit in `upstream.conf` eintragen.
- **Ein altes ISO installiert nicht mehr:** neu bauen. Der Installer lädt alle Pakete frisch aus
  dem Netz, das ISO selbst altert aber mit seinen Mirrorlisten und Schlüsseln.

## Bekannte Grenzen

- Die Live-Umgebung und die Bilderfolge während der Installation zeigen das Design von CachyOS.
- Bei „Manuelle Partitionierung“ lässt der Installer weiterhin andere Dateisysteme zu; die
  Snapshots im Bootmenü gibt es nur mit Btrfs.
- Die Installation braucht eine Internetverbindung.
- Das installierte System enthält die Werkzeuge von CachyOS, darunter das Begrüßungsfenster
  „CachyOS Hello“, das sich beim ersten Anmelden öffnet (dort abschaltbar).
