# MikOS

Private Distribution auf Basis von CachyOS mit KDE Plasma.

## Aufbau

| Ordner | Inhalt |
|---|---|
| `branding/` | Logo, Wortmarken, Plymouth-Theme, Farbschema, Wallpaper, Global Theme |
| `packages/mikos-settings/` | Branding, Plymouth-Theme, Werkzeuge `mikos-update` und `mikos-apply` |
| `packages/mikos-desktop/` | Meta-Paket mit der Standardsoftware |
| `bin/` | Die Werkzeuge im Quelltext |
| `iso/` | ISO-Profil (folgt) |
| `repo/` | Lokal gebaute Pakete (nicht in Git) |

## Erste Einrichtung auf einem CachyOS-Rechner

```bash
git clone git@github.com:erebus04/mikos.git ~/MikOS
~/MikOS/bin/mikos-update
sudo mikos-apply
mikos-look --layout   # Design und Standardlayout für den eigenen Benutzer
```

## Laufender Betrieb

```bash
mikos-update      # neuesten Stand holen, Pakete bauen und einspielen
sudo mikos-apply  # nur nötig, wenn sich Systemeinstellungen geändert haben
```

## Standardsoftware

OnlyOffice, Helium, FreeCAD und Flatpak kommen als Pakete; Orca Slicer als Flatpak von Flathub.

## Snapshots

Btrfs mit Snapper, `snap-pac` legt bei jedem Paketvorgang Snapshots an,
`limine-snapper-sync` trägt die letzten fünf ins Limine-Bootmenü ein.

## Design

Das Global Theme `org.mikos.desktop` setzt das Farbschema „MikOS Nord“ (Nord-Töne mit
Eisblau-Akzent) auf Breeze, das Gipfel-Wallpaper, das Startbild beim Anmelden und eine
Leiste unten mit dem Gipfel-Logo als Startknopf.

```bash
mikos-look            # nur Farben, Wallpaper, Startbild – Leisten bleiben, wie sie sind
mikos-look --layout   # zusätzlich das MikOS-Standardlayout (ersetzt die vorhandenen Leisten)
```
