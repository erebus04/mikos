# Lizenzen, Quellen und Marken

Stand: 16.12.2026 (durchgesehen und mit den Angaben von Arch Linux abgeglichen). Diese Seite sagt, unter welcher Lizenz MikOS steht, was von anderen stammt
und wo der Quelltext zu allem liegt, was als fertiges Paket oder ISO verteilt wird. Sie ist nach
bestem Wissen zusammengestellt und keine Rechtsberatung. Fehlt eine Angabe oder ist eine falsch:
bitte ein [Issue](https://github.com/erebus04/mikos/issues) anlegen.

MikOS ist ein privates, nicht kommerzielles Projekt. Es gibt keine Gewährleistung und keine
Haftung, soweit das Gesetz das zulässt – siehe Abschnitte 15 und 16 der [GPL](../LICENSE).

## Lizenz von MikOS

| Was | Lizenz |
|---|---|
| Alles in diesem Repo, soweit unten nichts anderes steht: Skripte, Paketbeschreibungen, ISO-Profil, MikOS Cockpit, Dokumentation, Logo und Wortmarke als Bilddateien | [GPL-3.0-or-later](../LICENSE) |
| Wallpaper (`branding/wallpaper/`: Gipfel, Gipfel hell und dunkel, Nordlicht, Grat, Höhenlinien – eigene Zeichnungen, Quelle `erzeugen.py`) | [CC-BY-SA-4.0](../LICENSES/CC-BY-SA-4.0.txt) |

Copyright © 2026 erebus04 und Mitwirkende. Große Teile sind mit Unterstützung einer KI (Claude)
entstanden; der Verlauf des Repos weist das je Commit aus.

Die Lizenzen erlauben, die Dateien zu nutzen, zu ändern und weiterzugeben. Sie geben kein Recht,
ein eigenes Produkt unter dem Namen „MikOS“ oder mit dem Gipfel-Logo als Kennzeichen auszugeben,
wenn es nicht MikOS ist – wer eine Abwandlung verteilt, gibt ihr bitte einen eigenen Namen.

## Was von anderen stammt

MikOS baut auf Arch Linux auf und hängt von keinem Paket und keiner Paketquelle von CachyOS ab
(bis Dezember 2026 war das anders). Wo CachyOS unten genannt ist, geht es um die Herkunft von
Ideen und von zwei Gerätelisten – solche Angaben bleiben, solange das Übernommene enthalten ist.

### Im Repo enthalten oder daraus abgeleitet

| Ort | Herkunft | Lizenz der Vorlage |
|---|---|---|
| `iso/` | Das ISO-Profil entsteht beim Bau aus dem Profil `releng` von [archiso](https://gitlab.archlinux.org/archlinux/archiso) (dem Profil des offiziellen Arch-ISO); `iso/lib/prepare-profile.sh` ändert es, die Dateien unter `iso/overlay` – darunter der Installer `mikos-installieren` – sind eigene. | GPL-3.0-or-later (archiso) |
| `system/branding`, `system/zz-mikos-branding.hook` | Eigener Code nach dem Vorbild von [cachyos-hooks](https://github.com/CachyOS/cachyos-hooks): ein pacman-Hook trägt den Namen des Systems ein. | – (kein Code übernommen) |
| `apps/mikos-cockpit/helper/hardware-regeln` | Eigene Regeln nach dem Vorbild der Profile von [chwd](https://github.com/CachyOS/chwd). Übernommen sind zwei Gerätelisten: die Broadcom-WLAN-Chips für den Treiber `wl` (`profiles/pci/network_drivers`) und die Fingerabdruck-Leser (`ids/fprint.ids`, dort nach fprint.freedesktop.org). | GPL-3.0 (chwd) |
| `packages/mikos-vela/PKGBUILD` | Abgewandelt aus `packaging/arch/PKGBUILD` von [Vela](https://github.com/vela-desktop/vela). | GPL-3.0-or-later |
| `branding/color-schemes/MikOSDark.colors`, `MikOSLight.colors` und die Farben des Designs | Eigene Farbschemas (Quelle: `erzeugen.py` im selben Ordner). Der Aufbau der Datei ist der von KDE-Farbschemas ([Breeze](https://invent.kde.org/plasma/breeze)); die Meldungsfarben stammen aus der Palette [Nord](https://www.nordtheme.com) von Arctic Ice Studio und Sven Greb, teils aufgehellt oder abgedunkelt, damit der Kontrast reicht. | GPL-3.0-or-later; Nord: MIT |
| `apps/mikos-cockpit` | Eigener Code. Nennt Dateinamen aus dem Paket `archlinux-wallpaper`, enthält aber keine Bilder daraus. Vorgänger in Python: das Repo `erebus04/Linux` (am 15.12.2026 gelöscht). Anregung für den Aufbau: [Soplos Theme Manager](https://github.com/SoplosLinux/soplos-theme-manager-3.0) (kein Code übernommen). | – |

### Forks, aus denen Pakete gebaut werden

Es gibt genau einen Fork, und er bleibt: **Vela**. Symbole, Stile und Anmeldebildschirm sind seit
dem 15.12.2026 eigene Arbeit (oben); die früheren Forks dafür sind gelöscht.

| Fork | Original | Lizenz | Was MikOS ändert |
|---|---|---|---|
| [erebus04/vela](https://github.com/erebus04/vela) | [vela-desktop/vela](https://github.com/vela-desktop/vela) | GPL-3.0-or-later; die Wayland-Protokolldateien und ein aus wlroots übernommener Teil unter MIT bzw. MIT-artigen Lizenzen | Am Quelltext derzeit nichts: Die deutsche Übersetzung steckt seit dem 11.12.2026 im Original (#377). Der Branch `main` des Forks wird mit dem Original abgeglichen; eigene Änderungen lägen in eigenen Branches (in `packages/mikos-vela/PKGBUILD` unter `_merge`, derzeit keine). |

Wozu der Fork dann dient: Gebaut wird aus einem Stand, den MikOS selbst festhält, nicht aus dem,
was das Original gerade veröffentlicht – und eigene Änderungen haben einen Ort, bis das Original
sie aufnimmt. Anders als das Original bringt das Paket `mikos-vela` Velas eigenen Updater nicht mit
(aktualisiert wird über die MikOS-Paketquelle), nennt die Qt-Version in der Paketversion und wird
für alle Rechner der Stufe x86-64-v3 gebaut. Der Commit, aus dem ein Paket entstanden ist, steht in
`state.txt` im Release und im Paket unter `/usr/share/doc/mikos-vela/STAND`; die Lizenztexte des
Originals liegen unter `/usr/share/licenses/mikos-vela`.

## Fertige Pakete und ISO

Verteilt werden sie über [erebus04/mikos-repo](https://github.com/erebus04/mikos-repo/releases).

### Pakete

| Paket | Quelltext | Lizenz |
|---|---|---|
| `mikos-settings`, `mikos-desktop`, `mikos-boot` | dieses Repo | GPL-3.0-or-later; die Wallpaper in `mikos-settings` CC-BY-SA-4.0 |
| `mikos-cockpit` (die App MikOS Cockpit) | dieses Repo, `apps/mikos-cockpit` | GPL-3.0-or-later. Eingebaut sind 41 Rust-Bausteine (Stand 0.44) von [crates.io](https://crates.io) unter MIT, Apache-2.0, Zlib und Unicode-3.0 (wo ein Baustein mehrere Lizenzen zur Wahl stellt – meist „MIT OR Apache-2.0“, zweimal „Unlicense OR MIT“ – gilt hier MIT; darunter [cxx-qt](https://github.com/KDAB/cxx-qt), [cxx](https://github.com/dtolnay/cxx) und seit 0.44 [qrcodegen](https://www.nayuki.io/page/qr-code-generator-library) für den QR-Code des Wiederherstellungsschlüssels); ihre Lizenztexte liegen im Paket unter `/usr/share/licenses/mikos-cockpit`. Qt und KDE Frameworks (LGPL) werden zur Laufzeit vom System geladen und sind nicht Teil des Pakets. |
| `mikos-rettung` | dieses Repo, `packages/mikos-rettung`; Aufbau angeregt von CachyOS Recovery, kein Code daraus. Die Startdatei enthält unverändert aus Arch Linux: Kernel `linux-lts`, `systemd` (Stub, udev), `busybox`, `bash`, `coreutils`, `util-linux`, `btrfs-progs`, `cryptsetup`, `kbd`, die Schrift `terminus-font` und deren Bibliotheken; Quelltext bei [Arch Linux](https://gitlab.archlinux.org/archlinux/packaging/packages) | GPL-3.0-or-later; die enthaltenen Programme unter GPL-2.0, GPL-3.0, LGPL-2.1 und OFL-1.1 |
| `mikos-symbole` | Eigene Zeichnungen (`branding/symbole/`, `branding/zeiger/`), abgeleitet aus dem Gipfel-Logo; die Namenslisten nennen nur die Symbolnamen von breeze-icons, keine Zeichnungen daraus. Die Buchstaben „2“ und „He“ im Helium-Symbol sind Umrisse aus der Schrift [Inter](https://github.com/rsms/inter) (SIL Open Font License 1.1). Das Helium-Symbol ist ein eigener Entwurf und nicht das Logo des Helium-Projekts. | GPL-3.0-or-later |
| `mikos-stil` | Plasma-Stil „MikOS“. Die Grafiken sind unveränderte Kopien der deckenden Flächen aus dem Plasma-Stil Breeze ([libplasma](https://invent.kde.org/plasma/libplasma), KDE Visual Design Group), beim Paketbau aus dem installierten libplasma übernommen; `HERKUNFT.md` im Paket nennt die Fassung. | LGPL-2.0-or-later (Grafiken), GPL-3.0-or-later (Rest) |
| `mikos-vela` | Fork `vela`, Stand `main` (plus Branches unter `_merge`, derzeit keine) | GPL-3.0-or-later; übernommene Wayland-Protokolle und ein Teil aus wlroots unter MIT |
| `helium-browser-bin`, `limine-mkinitcpio-hook`, `limine-snapper-sync` | eigene Bauanleitungen in `mikos-repo/pakete/` (Herkunft dort in `pakete/README.md`), die direkt beim Hersteller laden: Helium als fertiges, signiertes Programm von den Releases von [imputnet/helium-linux](https://github.com/imputnet/helium-linux) (Quelltext: [imputnet/helium](https://github.com/imputnet/helium)); die Limine-Werkzeuge aus dem Quelltext von Zesko – [limine-entry-tool](https://gitlab.com/Zesko/limine-entry-tool) und [limine-snapper-sync](https://gitlab.com/Zesko/limine-snapper-sync) –, übersetzt mit GraalVM | GPL-3.0-only und BSD-3-Clause (Helium), GPL-3.0-only (Limine-Werkzeuge). Die Texte dieser gängigen Lizenzen bringt Arch im Paket `licenses` mit. |

Jedes Paket bringt seine Lizenztexte und Urheberhinweise unter `/usr/share/licenses/<Paket>` mit;
bei den Themes liegt dort auch die Liste der MikOS-Änderungen (`MIKOS.md`).

Zu jedem veröffentlichten Stand nennt die Datei `state.txt` im Release die Commits, aus denen
gebaut wurde – seit dem 16.12.2026 genau die, die der Bau vorher festgehalten hat; `mikos-vela`
nennt sie zusätzlich in `/usr/share/doc/mikos-vela/STAND`, das ISO in `iso-state.txt` und in der
Beschreibung seines Release. Die Bauskripte liegen in `mikos-repo`.

### Worauf die Pakete aufbauen (Arch Linux)

Die MikOS-Pakete enthalten diese Programme nicht; pacman installiert sie als Abhängigkeiten aus
den Paketquellen von Arch Linux (`core`, `extra`). Die Lizenzen sind die Angaben von Arch
(`pacman -Si`, abgefragt am 16.12.2026); maßgeblich sind die Texte unter `/usr/share/licenses`.

| Wofür | Pakete | Lizenz laut Arch |
|---|---|---|
| Oberfläche von MikOS Cockpit, Vela | `qt6-base`, `qt6-declarative`, `qt6-svg`, `qt6-wayland`, `qt6-virtualkeyboard` | GPL-3.0-only, LGPL-3.0-only (Qt, mit der Qt-GPL-Ausnahme) – genutzt unter LGPL/GPL, zur Laufzeit geladen |
| | `kirigami`, `qqc2-desktop-style`, `kimageformats` | LGPL-2.0-only, LGPL-3.0-only |
| | `libjxl` | BSD-3-Clause |
| Plasma und Aussehen | `plasma-workspace`, `plasma-desktop`, `kwin`, `libplasma`, `breeze`, `breeze-gtk` | LGPL-2.0-or-later |
| | `breeze-icons` | LGPL-3.0-or-later, LGPL-2.1-only |
| | `hicolor-icon-theme` | GPL-2.0-or-later |
| | `plymouth` | GPL-2.0-or-later |
| Anmeldung | `plasma-login-manager` (aus SDDM hervorgegangen; seit 18.12.2026 statt `sddm` mit eigenem Theme) | GPL-2.0-or-later |
| | `layer-shell-qt` | GPL-2.0-or-later, LGPL-2.0-or-later |
| | `inter-font` (Schrift Inter) | OFL-1.1 |
| Pakete und Aktualisieren | `pacman`, `pacman-contrib` | GPL-2.0-or-later |
| | `fakeroot` | GPL-3.0-or-later |
| | `flatpak`, `fwupd` | LGPL-2.1-or-later |
| | `archlinux-appstream-data` | GPL |
| Rechte | `polkit` | LGPL-2.0-or-later |
| Start, Snapshots, Dateisystem | `limine` | BSD-2-Clause |
| | `snapper`, `btrfs-progs` | GPL-2.0-only |
| | `snap-pac` | GPL |
| | `btrfs-assistant` | GPL-3.0-or-later |
| | `cryptsetup` (verschlüsselte Platte) | GPL-2.0-or-later |
| | `zram-generator` | MIT |
| Werkzeuge, die MikOS Cockpit aufruft | `squashfs-tools` (AppImages ansehen) | GPL-2.0-or-later |
| | `curl` | curl (MIT-artig) |
| | `coreutils` | GPL-3.0-or-later |
| | `util-linux` | GPL-2.0-or-later und weitere (BSD, ISC, LGPL-2.1-or-later) |
| | `vulkan-tools` | Apache-2.0 |
| Netz, Firewall, Drucken | `networkmanager` | LGPL-2.1-or-later, GPL-2.0-or-later |
| | `ufw` | GPL-3.0 |
| | `cups`, `cups-filters` | Apache-2.0 mit LLVM-Ausnahme (cups zusätzlich BSD, Zlib) |
| | `ipp-usb` | BSD-2-Clause |
| | `avahi`, `nss-mdns` | LGPL-2.1-or-later |
| Energie | `tlp` | GPL-2.0-or-later |
| | `power-profiles-daemon` | GPL-3.0-only |
| Shell | `fish` | GPL-2.0-only und weitere (BSD-3-Clause, ISC, MIT, PSF-2.0) |
| | `fastfetch` | MIT |
| Vela zusätzlich | `wlroots0.20`, `wayland`, `wireplumber` | MIT |
| | `pipewire` | MIT, LGPL-2.1-or-later |
| | `mesa` | MIT, BSD-3-Clause, SGI-B-2.0 |
| Kernel | `linux`, `linux-lts` | GPL-2.0-only (einzelne Teile unter weiteren Lizenzen) |
| | `linux-firmware` | Sammelpaket; die Firmware steht unter den Weitergabe-Lizenzen der Hersteller |
| Bau des ISO | `archiso` | GPL-3.0-or-later |

Die vollständige Liste der Abhängigkeiten steht in den Bauanleitungen (`packages/*/PKGBUILD`,
`depends`); `mikos-desktop` nennt dort alle Pakete der Plasma-Arbeitsfläche einzeln.

### ISO

Das ISO ist ein Live-System aus Paketen von [Arch Linux](https://archlinux.org), ergänzt um die
MikOS-Pakete für Aussehen und Cockpit (`iso/live-pakete.txt`) und den Installer. Jedes Paket steht unter seiner
eigenen Lizenz; auf dem laufenden System liegen die Texte unter `/usr/share/licenses`, und
`pacman -Qi <Paket>` nennt die Lizenz. Die genaue Liste mit Versionen liegt als
`….pkgs.txt` neben jedem ISO.

Wo der Quelltext liegt:

- **Arch Linux:** Bauanleitungen unter <https://gitlab.archlinux.org/archlinux/packaging/packages>,
  dazu die Quelltexte der jeweiligen Projekte; ältere Fassungen unter <https://archive.archlinux.org>.
- **MikOS:** dieses Repo, [mikos-repo](https://github.com/erebus04/mikos-repo) (Bauskripte, Bauanleitungen für
  Helium und die Limine-Werkzeuge) und der Vela-Fork oben.
- **Rust-Bausteine in MikOS Cockpit:** [crates.io](https://crates.io), die Fassungen stehen in
  `apps/mikos-cockpit/Cargo.lock`.

Wer den Quelltext zu einem im ISO oder in den Paketen enthaltenen Programm unter GPL oder LGPL
auf diesem Weg nicht findet, bekommt ihn auf Anfrage über ein
[Issue](https://github.com/erebus04/mikos/issues) – für jede hier verteilte Fassung drei Jahre
lang ab ihrer Veröffentlichung.

Nicht alles im ISO ist freie Software. Für die Unterstützung von Hardware enthält es wie das
ISO von Arch unter anderem: `linux-firmware` (Firmware verschiedener Hersteller unter deren
Weitergabe-Lizenzen), `intel-ucode` und `amd-ucode` (Prozessor-Microcode) und `sof-firmware`.

Programme, die MikOS bei der Installation mitbringt oder die dort gewählt werden, lädt der Installer aus den Paketquellen von
Arch Linux und aus der Paketquelle von MikOS (Helium); OnlyOffice und gewählte Flatpaks (etwa Orca
Slicer) kommen beim ersten Start von Flathub – diese verteilt MikOS nicht selbst.

## Marken

MikOS steht in keiner Verbindung zu den folgenden Projekten und Firmen und wird von ihnen weder
unterstützt noch geprüft. Die Namen werden nur genannt, um zu sagen, worauf MikOS aufbaut.

- **Arch Linux** und das Arch-Logo sind Marken von Arch Linux. MikOS baut auf Arch Linux auf; es
  ist nicht Arch Linux. Bitte keine Fragen zu MikOS in den Foren von Arch Linux stellen.
- **CachyOS** ist der Name des gleichnamigen Projekts; MikOS baute bis Dezember 2026 darauf auf und
  hat einzelne Ideen und zwei Gerätelisten von dort (siehe oben).
- **Linux** ist eine eingetragene Marke von Linus Torvalds.
- **KDE** und **Plasma** sind Marken des KDE e.V.; **Qt** ist eine Marke der Qt Group.
- **NVIDIA**, **Intel**, **AMD**, **ONLYOFFICE** und weitere genannte Namen gehören ihren Inhabern.

## Persönliche Daten

Die Repos enthalten keine Zugangsdaten. Wer ein Issue anlegt oder einen Beitrag einreicht, tut das
mit seinem GitHub-Konto; dafür gelten die Bedingungen von GitHub.
