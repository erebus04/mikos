# Lizenzen, Quellen und Marken

Stand: 09.12.2026. Diese Seite sagt, unter welcher Lizenz MikOS steht, was von anderen stammt
und wo der Quelltext zu allem liegt, was als fertiges Paket oder ISO verteilt wird. Sie ist nach
bestem Wissen zusammengestellt und keine Rechtsberatung. Fehlt eine Angabe oder ist eine falsch:
bitte ein [Issue](https://github.com/erebus04/mikos/issues) anlegen.

MikOS ist ein privates, nicht kommerzielles Projekt. Es gibt keine Gewährleistung und keine
Haftung, soweit das Gesetz das zulässt – siehe Abschnitte 15 und 16 der [GPL](../LICENSE).

## Lizenz von MikOS

| Was | Lizenz |
|---|---|
| Alles in diesem Repo, soweit unten nichts anderes steht: Skripte, Paketbeschreibungen, ISO-Profil, Desktop Studio, Dokumentation, Logo und Wortmarke als Bilddateien | [GPL-3.0-or-later](../LICENSE) |
| Wallpaper „MikOS Gipfel“ (`branding/wallpaper/MikOS`) | [CC-BY-SA-4.0](../LICENSES/CC-BY-SA-4.0.txt) |

Copyright © 2026 erebus04 und Mitwirkende. Große Teile sind mit Unterstützung einer KI (Claude)
entstanden; der Verlauf des Repos weist das je Commit aus.

Die Lizenzen erlauben, die Dateien zu nutzen, zu ändern und weiterzugeben. Sie geben kein Recht,
ein eigenes Produkt unter dem Namen „MikOS“ oder mit dem Gipfel-Logo als Kennzeichen auszugeben,
wenn es nicht MikOS ist – wer eine Abwandlung verteilt, gibt ihr bitte einen eigenen Namen.

## Was von anderen stammt

### Im Repo enthalten oder daraus abgeleitet

| Ort | Herkunft | Lizenz der Vorlage |
|---|---|---|
| `iso/` | Das ISO-Profil entsteht beim Bau aus dem Profil `releng` von [archiso](https://gitlab.archlinux.org/archlinux/archiso) (dem Profil des offiziellen Arch-ISO); `iso/lib/prepare-profile.sh` ändert es, die Dateien unter `iso/overlay` – darunter der Installer `mikos-installieren` – sind eigene. | GPL-3.0-or-later (archiso) |
| `system/branding`, `system/zz-mikos-branding.hook` | Eigener Code nach dem Vorbild von [cachyos-hooks](https://github.com/CachyOS/cachyos-hooks): ein pacman-Hook trägt den Namen des Systems ein. | – (kein Code übernommen) |
| `apps/desktop-studio/helper/hardware-regeln` | Eigene Regeln nach dem Vorbild der Profile von [chwd](https://github.com/CachyOS/chwd). Übernommen sind zwei Gerätelisten: die Broadcom-WLAN-Chips für den Treiber `wl` (`profiles/pci/network_drivers`) und die Fingerabdruck-Leser (`ids/fprint.ids`, dort nach fprint.freedesktop.org). | GPL-3.0 (chwd) |
| `packages/mikos-vela/PKGBUILD` | Abgewandelt aus `packaging/arch/PKGBUILD` von [Vela](https://github.com/vela-desktop/vela). | GPL-3.0-or-later |
| `branding/color-schemes/MikOSNord.colors` und die Farben des Designs | Das Farbschema baut auf dem Breeze-Farbschema von [KDE](https://invent.kde.org/plasma/breeze) auf; die Farben stammen aus der Palette [Nord](https://www.nordtheme.com) von Arctic Ice Studio und Sven Greb, der Akzent ist auf Eisblau geändert. | GPL-2.0-or-later (Breeze), MIT (Nord) |
| `apps/desktop-studio` | Eigener Code. Nennt Dateinamen aus dem Paket `archlinux-wallpaper`, enthält aber keine Bilder daraus. Vorgänger in Python: [erebus04/Linux](https://github.com/erebus04/Linux). Anregung für den Aufbau: [Soplos Theme Manager](https://github.com/SoplosLinux/soplos-theme-manager-3.0) (kein Code übernommen). | – |

### Forks, aus denen Pakete gebaut werden

Bei den Themes liegen die Änderungen im Branch `mikos` und sind dort in der Datei `MIKOS.md` und
im Verlauf beschrieben, mit Datum. Bei Vela liegen sie in eigenen Branches und sind im Verlauf
beschrieben. Die Lizenz bleibt die des Originals.

| Fork | Original | Lizenz | Was MikOS ändert |
|---|---|---|---|
| [erebus04/Colloid-kde](https://github.com/erebus04/Colloid-kde/tree/mikos) | [vinceliuice/Colloid-kde](https://github.com/vinceliuice/Colloid-kde) | GPL-3.0 | Akzent Eisblau, Leiste und Startmenü dunkler |
| [erebus04/Colloid-gtk-theme](https://github.com/erebus04/Colloid-gtk-theme/tree/mikos) | [vinceliuice/Colloid-gtk-theme](https://github.com/vinceliuice/Colloid-gtk-theme) | GPL-3.0 | Akzent Eisblau in der Nord-Variante |
| [erebus04/Colloid-icon-theme](https://github.com/erebus04/Colloid-icon-theme/tree/mikos) | [vinceliuice/Colloid-icon-theme](https://github.com/vinceliuice/Colloid-icon-theme) | GPL-3.0 | Ordner in Eisblau, Gipfel-Logo als Startknopf, Icon für Desktop Studio |
| [erebus04/SilentSDDM](https://github.com/erebus04/SilentSDDM/tree/mikos) | [uiriansan/SilentSDDM](https://github.com/uiriansan/SilentSDDM) | GPL-3.0; der Stil der Bildschirmtastatur stammt von Qt (The Qt Company, GPL-3.0-only); Schriften „Red Hat“ unter OFL-1.1 | MikOS-Preset mit eigenem Hintergrund, deutsche Texte, Videohintergrund nur bei Bedarf |
| [erebus04/vela](https://github.com/erebus04/vela) | [vela-desktop/vela](https://github.com/vela-desktop/vela) | GPL-3.0-or-later; die Wayland-Protokolldateien unter ihren MIT-artigen Lizenzen | Deutsche Übersetzung – seit 11.12.2026 im Original (#377) |

## Fertige Pakete und ISO

Verteilt werden sie über [erebus04/mikos-repo](https://github.com/erebus04/mikos-repo/releases).

### Pakete

| Paket | Quelltext | Lizenz |
|---|---|---|
| `mikos-settings`, `mikos-desktop`, `mikos-boot` | dieses Repo | GPL-3.0-or-later; das Wallpaper in `mikos-settings` CC-BY-SA-4.0 |
| `mikos-cockpit` (die App MikOS Cockpit) | dieses Repo, `apps/desktop-studio` | GPL-3.0-or-later. Eingebaut sind Rust-Bausteine unter MIT, Apache-2.0, Zlib, Unlicense und Unicode-3.0 (darunter [cxx-qt](https://github.com/KDAB/cxx-qt) und [cxx](https://github.com/dtolnay/cxx)); ihre Lizenztexte liegen im Paket unter `/usr/share/licenses/mikos-cockpit`. Qt und KDE Frameworks (LGPL) werden zur Laufzeit vom System geladen und sind nicht Teil des Pakets. |
| `mikos-symbole` | Eigene Zeichnungen (`branding/symbole/`, `branding/zeiger/`), abgeleitet aus dem Gipfel-Logo; die Namenslisten nennen nur die Symbolnamen von breeze-icons, keine Zeichnungen daraus. Die Buchstaben „2“ und „He“ im Helium-Symbol sind Umrisse aus der Schrift [Inter](https://github.com/rsms/inter) (SIL Open Font License 1.1). Das Helium-Symbol ist ein eigener Entwurf und nicht das Logo des Helium-Projekts. | GPL-3.0-or-later |
| `mikos-theme-kde`, `mikos-theme-gtk`, `mikos-icons` | die Forks oben, Branch `mikos` | GPL-3.0, wie das jeweilige Original |
| `mikos-sddm` | Fork `SilentSDDM`, Branch `mikos` | GPL-3.0, Schriften OFL-1.1. Das Original bringt Hintergrundbilder und -videos von Wallpaper-Seiten mit; das Paket enthält davon nichts, nur den eigenen Hintergrund. |
| `mikos-vela` | Fork `vela`, Stand `main` (plus Branches unter `_merge`, derzeit keine) | GPL-3.0-or-later; übernommene Wayland-Protokolle und ein Teil aus wlroots unter MIT |
| `helium-browser-bin`, `limine-mkinitcpio-hook`, `limine-snapper-sync` | eigene Bauanleitungen in `mikos-repo/pakete/` (Herkunft dort in `pakete/README.md`), die direkt beim Hersteller laden: Helium als fertiges, signiertes Programm von den GitHub-Releases von imputnet; die Limine-Werkzeuge aus dem Quelltext von Zesko (GitLab), übersetzt mit GraalVM | GPL-3.0-only und BSD-3-Clause (Helium), GPL-3.0 (Limine-Werkzeuge). Die Texte dieser gängigen Lizenzen bringt Arch im Paket `licenses` mit. |

Jedes Paket bringt seine Lizenztexte und Urheberhinweise unter `/usr/share/licenses/<Paket>` mit;
bei den Themes liegt dort auch die Liste der MikOS-Änderungen (`MIKOS.md`).

Zu jedem veröffentlichten Stand nennt die Datei `state.txt` im Release die Commits, aus denen
gebaut wurde; `mikos-vela` nennt sie zusätzlich in `/usr/share/doc/mikos-vela/STAND`. Die
Bauskripte liegen in `mikos-repo`.

### ISO

Das ISO ist ein Live-System aus Paketen von [Arch Linux](https://archlinux.org), ergänzt um die
MikOS-Pakete. Jedes Paket steht unter seiner
eigenen Lizenz; auf dem laufenden System liegen die Texte unter `/usr/share/licenses`, und
`pacman -Qi <Paket>` nennt die Lizenz. Die genaue Liste mit Versionen liegt als
`….pkgs.txt` neben jedem ISO.

Wo der Quelltext liegt:

- **Arch Linux:** Bauanleitungen unter <https://gitlab.archlinux.org/archlinux/packaging/packages>,
  dazu die Quelltexte der jeweiligen Projekte; ältere Fassungen unter <https://archive.archlinux.org>.
- **MikOS:** dieses Repo, `mikos-repo` und die Forks oben.

Wer den Quelltext zu einem im ISO oder in den Paketen enthaltenen Programm unter GPL oder LGPL
auf diesem Weg nicht findet, bekommt ihn auf Anfrage über ein
[Issue](https://github.com/erebus04/mikos/issues) – für jede hier verteilte Fassung drei Jahre
lang ab ihrer Veröffentlichung.

Nicht alles im ISO ist freie Software. Für die Unterstützung von Hardware enthält es wie das
ISO von Arch unter anderem: `linux-firmware` (Firmware verschiedener Hersteller unter deren
Weitergabe-Lizenzen), `intel-ucode` und `amd-ucode` (Prozessor-Microcode) und `sof-firmware`.

Programme, die MikOS bei der Installation mitbringt, lädt der Installer aus den Paketquellen von
Arch Linux (FreeCAD und andere) und aus der Paketquelle von MikOS (Helium); OnlyOffice und Orca
Slicer kommen beim ersten Start von Flathub – diese beiden verteilt MikOS nicht selbst.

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
