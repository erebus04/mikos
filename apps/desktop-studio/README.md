# MikOS Cockpit

Die MikOS-App (Befehl und Paket `mikos-cockpit`; bis 0.23 „Desktop Studio“ – Ordner, Rust-Pakete
und QML-Modul tragen den alten Namen weiter): Aussehen des Plasma-Desktops, Software (Pakete,
Flatpak, AppImages), System (Kernel und Bootmenü, Hardware und Energie, Aktualisierungen,
Paketquellen, Aufräumen), Drucker und Vela. Geschrieben in Rust, Oberfläche mit Kirigami (QML),
verbunden über [cxx-qt](https://github.com/KDAB/cxx-qt).

| Ordner | Inhalt |
|---|---|
| `core/` | Programmlogik ohne Oberfläche, mit Tests (`cargo test -p desktop-studio-core`) |
| `app/` | Oberfläche (QML unter `app/qml`) und die Brücken dorthin (`app/src`) |
| `helper/` | Werkzeuge, die mit Verwalterrechten laufen (`system-aendern` über pkexec), und die Hardware-Regeln |
| `testdata/` | nachgestellte Systeme für Tests und Selbsttest |

Grundsätze für Eingriffe ins System: erst zeigen, dann tun; Snapshot davor; nur fest eingebaute
Befehle über die Passwortabfrage – siehe [docs/SICHERHEIT.md](../../docs/SICHERHEIT.md). Der
aktuelle Stand steht in [docs/STAND.md](../../docs/STAND.md), die Geschichte der Fassungen in [docs/GESCHICHTE.md](../../docs/GESCHICHTE.md).

Ohne Oberfläche: `mikos-cockpit --help` nennt die Befehle (`--system`, `--software`, `--appimages`,
`--drucker`, `--selftest` …).

## Geschichte der Fassungen (bis 0.18)

Fassung 0.18 (Zweig `arch`, MikOS auf reinem Arch Linux):

- **Kernel von Arch:** Die Seite System bietet `linux` (Standard), `linux-lts` (Reserve) und
  Liquorix (`linux-lqx`, aus dessen Paketquelle) an; BORE und die CachyOS-Kernel entfallen
  (`KERNELS` in `core/src/system/mod.rs`, `kernel_package` in `helper/system-aendern`).
- **NVIDIA:** Die fertigen Module heißen bei Arch `nvidia-open` (zu `linux`) und `nvidia-open-lts`
  (zu `linux-lts`), nicht `<kernel>-nvidia-open` (`nvidia_module`). Für andere Kernel gibt es keins;
  `nvidia-open-dkms` schließt die fertigen Module aus. Liquorix mit fertigen Modulen lehnen Plan
  und Werkzeug deshalb ab.
- **Hardware-Regeln statt chwd** (`core/src/hardware.rs`, `helper/hardware-regeln`): Die
  Treiber stecken im Kernel; was darüber hinaus gebraucht wird (Firmware, Microcode, Vulkan und
  Videobeschleunigung, NVIDIA über DKMS, Ton-Firmware, Bluetooth, Broadcom-WLAN, Mobilfunk,
  Fingerabdruck, Sensoren, Thunderbolt, Gastwerkzeuge in VMs), steht als feste Regeln in einer
  Datei, die App und Werkzeug beide lesen. Erkannt wird über PCI- und USB-Geräte, geladene Module,
  Prozessor und Gehäuseart. Die Karte heißt „Hardware und Treiber“: WLAN und Bluetooth, je Regel
  „eingerichtet“ oder „fehlt: …“, „Einrichten“ (`system-aendern hardware-einrichten`), dazu
  Firmware, die der Kernel nicht laden konnte (`journalctl -k -b`). `desktop-studio
  --hardware-fehlt` nennt die Regeln, bei denen etwas fehlt; `mikos-apply` richtet sie damit bei
  der Installation ein. Ersetzt `treiber` (`chwd -a`) und `treiber-pakete`. Fingerabdruck: fprintd, und
  sudo nimmt ihn an (Aktion `fprint-sudo`: pam_fprintd vor den übrigen auth-Zeilen in
  /etc/pam.d/sudo, wie chwd unter CachyOS; Mike, 12.12.).

Fassung 0.17:

- **Updates installieren** (Seite System, Karte Aktualisierungen): Nach der Suche „Jetzt
  aktualisieren“ – `system-aendern aktualisieren` (`pacman -Syu`, danach `flatpak --system update`),
  dann die Flatpak-Apps des Benutzers ohne Verwalterrechte (`system::update_user_flatpaks`). Die
  Ausgabe kommt zeilenweise in die Oberfläche (`Runner::run_lines`, Standard- und Fehlerausgabe in
  einer Leitung; gelesen in einem eigenen Faden, damit ein offen gehaltener Nachkomme das Ende
  nicht aufhält). Dafür braucht der Bau Rust ab 1.87 (`std::io::pipe`).
- **Bootmenü und Standard-Kernel** (Karte Kernel): Gelesen wird limine.conf – direkt oder über
  `bootmenue-lesen` (pkexec ohne Passwort). Je Kernel „Standard“ bzw. „fehlt im Bootmenü“ mit „Ins
  Bootmenü“ (`system-aendern bootmenue-eintragen`, ruft `limine-mkinitcpio <kernel>`). „Standard-Kernel“
  (`system-aendern standard-kernel`): BOOT_ORDER in /etc/default/limine nennt den Kernel zuerst
  (Muster, die ihn auch träfen, etwa `*lts`, fallen weg – sonst setzt limine-entry-tool ihn nach
  hinten, geprüft in der Probe), `default_entry: 2`, `remember_last_entry: no`, dann
  `limine-mkinitcpio <kernel>` (etwa 10 s; ordnet ihn nach BOOT_ORDER ein) und Prüfung; sonst
  Rückweg über `limine-update`. Mike, 11.12.: fester Kernel statt „zuletzt gewählter“.

Fassung 0.16:

- **Seite Vela** (`core/src/vela.rs`, `app/src/vela.rs`, `app/qml/VelaPage.qml`). Installiert und
  entfernt die zweite Desktop-Umgebung Vela (Paket `mikos-vela` aus der MikOS-Paketquelle) über
  `system-aendern vela-installieren` bzw. `vela-entfernen` – fester Paketname, keine Argumente,
  Snapshot davor; Entfernen mit `pacman -Rs` (auch die Abhängigkeiten, die nur Vela braucht), nicht
  solange `vela-compositor` läuft. Vorher prüft die Seite die Voraussetzungen aus Velas README und
  sperrt das Installieren, solange eine fehlt (Mike, 11.12.): Prozessor x86-64-v3 (die Liste von
  `vela-cpu-check`, gelesen aus `/proc/cpuinfo`), eine echte Grafikkarte mit Vulkan 1.4
  (`vulkaninfo --summary`, Paket `vulkan-tools` neu als Abhängigkeit; llvmpipe zählt nicht),
  Kernel ab 6.5. PipeWire und WirePlumber nur zur Auskunft (kommen mit Vela). Was dazukäme bzw.
  ginge: `pacman -Sp` bzw. `pacman -Rsp` mit `--print-format`, ohne Verwalterrechte. „Abmelden …“
  öffnet den Abmelden-Dialog von Plasma (`org.kde.LogoutPrompt`). `desktop-studio --vela` gibt
  den Stand als Text aus.

Fassung 0.15:

- **Seite Drucker** (`core/src/printers.rs`, `app/src/printers.rs`, `app/qml/PrinterPage.qml`).
  Grundsatz (Mike, 11.12.): erst ohne Treiber, dann mit. Gelesen wird die Grundausstattung
  (`pacman -Q`, `systemctl show` für `cups.socket`, `cups.service`, `avahi-daemon.service`), die
  eingerichteten Drucker (`lpstat -v`, `lpstat -d`, `lpoptions -p`; vorübergehende Warteschlangen
  von CUPS zählen nicht), die gefundenen im Netz (`ippfind` über Avahi, je Drucker eine Zeile nach
  UUID; ohne Treiber heißt: `pdl` nennt `image/urf` oder `image/pwg-raster`, oder `URF` ist gesetzt)
  und am USB-Kabel (`/sys/bus/usb/devices`, Schnittstellenklasse 07; Protokoll 04 = IPP über USB,
  über ipp-usb). Drucker ohne Treiber richtet `system-aendern drucker-einrichten` ein
  (`lpadmin -m everywhere`, nur `dnssd://…?uuid=…`-Adressen, Name aus Buchstaben, Ziffern, `-`,
  `_`); der erste wird Standarddrucker. Für Drucker mit Treiber öffnet die Seite die
  Druckereinstellungen von KDE (`kcmshell6 kcm_printer_manager`) – sie rät keinen Treiber.
  Testseite über `lp` ohne Verwalterrechte, Entfernen über `drucker-entfernen`, „Drucken
  einrichten“ über `drucken-einrichten` (fehlende Pakete der festen Liste, Dienste ein, nss-mdns in
  `/etc/nsswitch.conf` – CUPS verbindet sich mit einem gefundenen Drucker über seinen Namen
  `….local`; ohne das schlägt das Einrichten fehl). `ippfind` liefert das Schema als „=ipp“
  (CUPS 2.4); der Platzhalter `{service_regtype}` existiert nicht.
  `desktop-studio --drucker` gibt den Stand als Text aus. Treiber aus dem AUR gibt es bewusst
  nicht (Mike, 11.12.).

Fassung 0.14:

- **Weitere Kernel:** Neben LTS und Standard bietet die Seite BORE (`linux-cachyos-bore`, bis 0.17)
  und Liquorix (`linux-lqx`) an (Tabelle `KERNELS` in `core/src/system/mod.rs`, Abbildung `kernel_package`
  in `helper/system-aendern`). Liquorix gibt es nur aus der Paketquelle seines Entwicklers:
  `system-aendern` trägt sie markiert am Ende von `/etc/pacman.conf` ein, holt den Schlüssel nach
  festem Fingerabdruck vom Schlüsselserver, signiert ihn lokal und lädt nur die Paketliste dieser
  Quelle (eigene kurze pacman-Konfiguration, kein `-Sy` für alle). Mit dem Kernel gehen Quelle und
  Schlüssel wieder (`liquorix-entfernen`). Bei NVIDIA mit Modul-Paketen statt DKMS gibt es zu
  linux-lqx kein Modul – dann lehnen Plan und Werkzeug ab.

Fassung 0.13:

- **System mit Knöpfen.** Zwei Werkzeuge in `helper/`, installiert unter `/usr/lib/mikos-cockpit`
  und über pkexec aufgerufen: `snapshots-lesen` (nur `snapper list`; Polkit erlaubt es dem
  angemeldeten Benutzer ohne Passwort) und `system-aendern` (Passwort eines Verwalters): verwaiste
  Pakete nach Auswahl entfernen, Zwischenspeicher aufräumen (`paccache -rk3`, `-ruk0`),
  `paccache.timer` an/aus, Standard- oder LTS-Kernel installieren und entfernen (nie den laufenden,
  nie den letzten; Kopfdateien und NVIDIA-Modul wie beim vorhandenen Kernel), Treiber einrichten
  (`chwd -a`) oder fehlende Grafikpakete installieren. Jeder Knopf zeigt erst einen Plan
  (`system::plan`), dann führt `system::apply` ihn aus. Vor Paketvorgängen legt snap-pac einen
  Snapshot an; fehlt snap-pac, legt das Werkzeug selbst einen an – ohne Snapshot ändert es keine
  Pakete. Die Regeln prüft das Werkzeug selbst noch einmal. `pacman-contrib` und `polkit` sind
  jetzt Abhängigkeiten. Für Tests nennen die Vorgaben einen anderen Ordner (`SYSTEM_TOOL_DIR`).

Fassung 0.12:

- **System** (`core/src/system/` – `mod.rs` liest, `boot.rs` Bootmenü, `plan.rs` Eingriffe, `version.rs` Fassungen; `app/src/system.rs`; `qml/SystemPage.qml` mit den Teilen `qml/System*.qml` und Bausteinen `qml/Sys*.qml`) – nur lesend, vier
  Karten: **Aktualisierungen** (letzte vollständige aus `/var/log/pacman.log`; auf Knopfdruck
  `checkupdates` aus pacman-contrib, im Hintergrund), **Kernel** (`/usr/lib/modules/*/pkgbase`,
  Fassungen aus `pacman -Q`, der laufende aus `/proc/sys/kernel/osrelease`; „Neustart nötig“,
  wenn der laufende nicht mehr installiert ist; Hinweis, wenn kein LTS-Kernel als Reserve da ist),
  **Grafik und Treiber** (PCI-Geräte aus `/sys/bus/pci/devices`, Namen aus `hwdata/pci.ids`,
  Treiber im Kernel, die wichtigsten Pakete des passenden chwd-Profils, eingerichtete Profile aus
  `/var/lib/chwd/local`; Geräte ohne Treiber; bei NVIDIA fehlende Kernel-Module),
  **Aufräumen** (verwaiste Pakete `pacman -Qdtq` mit Größe, Paket-Zwischenspeicher mit dem, was
  `paccache -rk3` und `-ruk0` frei machen würden – Fassungen verglichen wie `vercmp` –,
  `paccache.timer`, Snapshots über `snapper --jsonout list`, wenn der Benutzer sie lesen darf).
  `desktop-studio --system` gibt dasselbe als Text aus. `DESKTOP_STUDIO_SYSTEM_ROOT` legt die
  gelesenen Dateien für Tests unter einen anderen Ordner (`testdata/system-beispiel.sh`).
- **Durchsicht und Sicherheit** – siehe [docs/SICHERHEIT.md](../../docs/SICHERHEIT.md).

Fassung 0.11:

- **Anmeldebildschirm** (Wallpaper-Seite, `core/src/login.rs`) – nur über das Werkzeug von
  `mikos-sddm` (`/usr/lib/mikos/sddm-hintergrund`, Aufruf `pkexec … setzen BILD` bzw.
  `zuruecksetzen`, Polkit-Regel `org.mikos.sddm-hintergrund`). Das Werkzeug kopiert das Bild nach
  `/var/lib/mikos-sddm` und trägt es in `configs/mikos.conf.user` im Theme-Ordner ein (SDDM liest
  zur Theme-Konfiguration eine gleichnamige `.user`-Datei); der Fork von SilentSDDM lädt dafür
  Hintergründe mit absolutem Pfad. Angeboten wird das nur, wenn die Vorgaben es erlauben
  (`SDDM_BACKGROUND_CHANGE="tool"`) und das Werkzeug da ist.

Fassung 0.10:

- **Fehlendes nachinstallieren** (Theme- und Profil-Seite, `core/src/packages.rs`) – zu jedem
  fehlenden Bestandteil das Paket: erst eine kleine Liste sicher bekannter (MikOS, KDE, Papirus,
  Adwaita), dann die Dateiliste der Paketquellen (`pacman -Fqx`, gibt es nach `pacman -Fy`).
  Installiert wird mit `pkexec /usr/bin/pacman -S --needed --noconfirm --noprogressbar <Pakete>`;
  Paketnamen werden geprüft, nichts davon kommt aus Benutzereingaben.
- **Themes samt Dateien** (`core/src/bundle.rs`) – Archiv mit `theme.json` und den Bestandteilen
  unter `share/…` und `config/Kvantum/…`; kein Globales Design (QML), keine Programmteile.
  Verknüpfungen, die aus ihrem Bestandteil hinauszeigen, werden beim Export durch ihren Inhalt
  ersetzt. Der Import prüft das Verzeichnis des Archivs (nur Dateien, Ordner und Verknüpfungen
  innerhalb ihres Bestandteils, nur die erlaubten Orte, höchstens 1 GB / 200 000 Einträge),
  entpackt in einen leeren Ordner, prüft noch einmal und richtet dann unter `~/.local/share` und
  `~/.config/Kvantum` ein, ohne Vorhandenes zu ersetzen.

Fassung 0.9:

- **Wallpaper je Bildschirm** – „nur auf <Bildschirm>“ setzt das Bild über die Skript-Schnittstelle
  von Plasma nur auf den Arbeitsflächen dieses Bildschirms. Zugeordnet wird über die Lage (linke
  obere Ecke in logischen Pixeln: bei Qt `virtualX/virtualY`, bei Plasma `screenGeometry()`),
  weil die Nummern, unter denen Plasma Bildschirme führt, der Oberfläche nicht bekannt sind.
- **Sperrbildschirm** – die Seite nennt, was auf Desktop und Sperrbildschirm zu sehen ist, und
  markiert das Bild des Sperrbildschirms.
- **Diashow** – Modul `org.kde.slideshow` mit `SlidePaths` und `SlideInterval` (10 s bis 7 Tage),
  für Desktop (alle Bildschirme oder einen) und Sperrbildschirm (`kscreenlockerrc`). „Rückgängig“
  und Profile halten auch die Diashow fest. Am Sperrbildschirm schreibt die App nur die Werte, die
  sich ändern.

Fassung 0.8:

- **Einstellungen als Kacheln** (Übersicht) – die neun Einstellungen mit kleiner Zeichnung aus
  den installierten Dateien (`core/src/sketch.rs`): Vorschaubild des Globalen Designs; Farben des
  Farbschemas, eines Plasma-Stils mit eigener `colors`-Datei, eines Kvantum-Themes
  (`[GeneralColors]` der `.kvconfig`) und eines GTK-Themes (`@define-color theme_…` in
  `gtk.css`); vier Symbole aus dem Icon-Theme. Was sich nicht ablesen lässt, zeichnet die
  Oberfläche in den Farben des Farbschemas.
- **Fenstergröße** – Breite, Höhe und „maximiert“ in `~/.config/desktop-studiorc` (`[Fenster]`).

Fassung 0.7:

- **Profile** (eigene Seite) – der ganze Desktop unter einem Namen: die neun Einstellungen des
  Themes, die Akzentfarbe, der Hintergrund von Desktop und Sperrbildschirm (`kscreenlockerrc`)
  und Kopien der beiden Leisten-Dateien von Plasma (darin auch Widgets und Desktop-Hintergrund).
  Abgelegt unter `~/.local/share/desktop-studio/profiles/<Name>/` (`profil.json` und die Kopien).
  Anwenden in dieser Reihenfolge: helle oder dunkle Darstellung von MikOS, wenn das Farbschema
  des Profils eine davon ist (sie zieht GTK 4, Flatpak und `gsettings` mit); die übrigen
  Einstellungen einzeln, was schon stimmt oder nicht installiert ist, wird übergangen; die
  Akzentfarbe (setzen oder zurücknehmen); der Sperrbildschirm; zuletzt Leisten und Hintergrund
  – dazu wird die Arbeitsfläche angehalten, die Dateien zurückgeschrieben und wieder gestartet,
  aber nur, wenn sie sich unterscheiden. Vorher wird der jetzige Stand als Profil
  `vor-dem-letzten-wechsel` festgehalten („Rückgängig“), dazu wie bei jedem Wechsel eine
  Sicherung der Leisten und der Stand vor dem letzten Theme-Wechsel. Profile lassen sich
  überschreiben und löschen; ihre Bilder überstehen das Aufräumen alter Zuschnitte.
- **Eigene Layouts** (Layout-Seite) – die jetzige Anordnung unter einem Namen sichern
  (`~/.local/share/desktop-studio/layouts/<Name>/`, Kopien der beiden Leisten-Dateien). Beim
  Anwenden wird vorher gesichert wie bei jeder Vorlage; der Desktop-Hintergrund bleibt: Modul und
  Einstellungen des Hintergrunds werden je Arbeitsfläche (Bildschirm und Aktivität) aus der
  laufenden Datei in die gesicherte übernommen, bevor sie zurückgeschrieben wird.
- **Rückgängig überall** – Wallpaper: vor dem Setzen wird der Hintergrund je Arbeitsfläche
  (Modul und Bild) und der Sperrbildschirm festgehalten
  (`~/.local/share/desktop-studio/wallpaper-vorher.json`); „Rückgängig“ trägt ihn über die
  Skript-Schnittstelle von Plasma und `kwriteconfig6` wieder ein. Theme: „Rückgängig“ wendet
  den Stand vor dem letzten Wechsel an. Layout und Profile: wie oben.
- **Hell/Dunkel beim Anwenden** – Ist das Farbschema eines eigenen Themes oder Profils eine der
  beiden Darstellungen von MikOS und gilt gerade die andere, läuft zuerst der Schalter Hell/Dunkel
  (samt GTK 4, Flatpak und `gsettings`); so führt auch „Rückgängig“ nach „Hell“ ganz zurück.

Fassung 0.6 (Stand 0.6.1):

- **Hell oder dunkel** (Theme-Seite) – schaltet zwischen den beiden Darstellungen von MikOS um:
  Farbschema, Plasma-Stil, Icons und GTK (und Kvantum, falls die Vorgaben eines nennen – MikOS seit
  0.32 nicht mehr) nach den `LIGHT_`-Werten der Vorgaben
  (docs/VORGABEN.md); Globales Design, Anwendungsstil, Mauszeiger, Fensterrahmen, Wallpaper und
  Leisten bleiben. Vorher wird geprüft, ob alle Teile installiert sind. Mitgezogen werden die
  Kopien, die `mikos-look` für GTK-4- und Flatpak-Programme anlegt: `~/.config/gtk-4.0` (nur wenn
  dort keine eigene `gtk.css` liegt), `~/.themes/<GTK-Theme>` und die Flatpak-Vorgabe
  `GTK_THEME` (nur wenn es Flatpak gibt), dazu `gsettings` (`color-scheme`, `gtk-theme`,
  `icon-theme`). Die Kopie des Kvantum-Ordners im Benutzerordner wird für das Theme der
  Darstellung aufgefrischt, weil sie Vorrang vor dem System hat. Die Übersicht vergleicht in der
  hellen Darstellung mit deren Vorgaben; die Vorgabe der Akzentfarbe ist dort `LIGHT_ACCENT_COLOR`.

- **Akzentfarbe** (Theme-Seite) – die Farbe für Auswahl, Markierungen und Knöpfe, unabhängig vom
  Theme: die Farbe der Vorgaben (`ACCENT_COLOR`), Vorschläge aus der Nord-Palette oder eine
  beliebige. Plasma rechnet sie ins Farbschema ein (`plasma-apply-colorscheme --accent-color`);
  damit sie einen Wechsel des Schemas übersteht, steht sie in `kdeglobals`
  (`[General] AccentColor`). Qt-Programme zeichnet auf MikOS Breeze, das dem Farbschema folgt.
  Nur wenn die Vorgaben ein Kvantum-Theme nennen (`KVANTUM_DIR`, bei MikOS bis zum 15.12.2026),
  entsteht daraus eine Fassung in dieser Farbe unter `~/.config/Kvantum/MikOSAkzent` – die
  Vorlage im System bleibt unberührt. GTK-Programme und die Ordner-Icons haben ihre Farbe fest
  eingebaut und bleiben, wie sie sind. Zurücknehmen löscht den Eintrag in `kdeglobals`, rechnet
  die Farbe der Vorgaben wieder ein (und stellt ein erzeugtes Kvantum-Theme auf die Vorlage zurück).

- **Allgemein** – Kommt das Fenster wieder nach vorn, lesen Übersicht und offene Seite den Stand
  des Systems neu ein. Läuft die App nicht in einer Plasma-Sitzung (`$XDG_CURRENT_DESKTOP` nennt
  kein `KDE`), steht oben ein Hinweis. Die Info-Seite legt auf Knopfdruck einen Bericht für die
  Fehlersuche in die Zwischenablage (`desktop-studio --report` gibt denselben Text aus): Fassung,
  Sitzung, erkannte Leisten, Übersicht – ohne Pfade aus dem Benutzerordner.

- **Übersicht** – der Desktop auf einen Blick. Oben ein gezeichnetes Bild des jetzigen Stands:
  das eingestellte Wallpaper, die Leisten, wie sie in Plasmas Dateien stehen
  (`plasma-org.kde.plasma.desktop-appletsrc`, `plasmashellrc`), und ein Fenster in den Farben des
  Farbschemas; daneben der Vergleich mit den Vorgaben von MikOS (`/usr/share/mikos/defaults.conf`)
  in Worten. Drei Kacheln führen zu Wallpaper, Layout und Theme. Was von den Vorgaben abweicht,
  steht einzeln da und lässt sich einzeln zurücksetzen („Vorgabe übernehmen“, über dieselben
  Werkzeuge wie die Theme-Seite); die ganze Liste der neun Einstellungen (Globales Design,
  Farbschema, Plasma-Stil, Anwendungsstil, Kvantum, GTK, Icons, Mauszeiger, Fensterdekoration)
  klappt auf Wunsch auf. „Als Theme sichern“ und „Zurück zur MikOS-Vorgabe“ sind dieselben
  Vorgänge wie auf der Theme-Seite. Der Name in der Layout-Kachel ergibt sich aus der Form der
  Leisten, nicht aus ihrem Inhalt.
- **Wallpaper** – Auswahl aus den installierten Wallpaper-Paketen und Hintergrundbildern oder ein
  eigenes Bild. Einzelbilder werden für den gewählten Bildschirm zugeschnitten; die Lage des
  Ausschnitts lässt sich mit Vorschau verschieben. Gesetzt wird als Desktop-Hintergrund und
  Sperrbildschirm, über die Wege, die Plasma dafür vorsieht (`plasma-apply-wallpaperimage`,
  `kwriteconfig6`) und ohne Systemrechte. Zuschnitte liegen unter
  `~/.local/share/wallpapers/desktop-studio`; das Original bleibt unverändert.
  Auf MikOS steht das Standard-Wallpaper an erster Stelle. Den Anmeldebildschirm ändert die App
  nur über das Werkzeug von `mikos-sddm` (siehe 0.11) – anders als die Python-Fassung, die
  SilentSDDM selbst umgestellt hat.
  Fehlt das Paket `archlinux-wallpaper` mit den dunklen Hintergründen, die zum Design passen,
  bietet die Seite an, es zu installieren: ein fester Aufruf `pkexec /usr/bin/pacman -S --needed
  --noconfirm --noprogressbar archlinux-wallpaper`, das Passwort fragt das System ab. Systemrechte
  braucht Desktop Studio nur hier, beim Nachinstallieren fehlender Theme-Teile (0.10), für den
  Anmeldebildschirm (0.11) und für die Knöpfe der System-Seite (0.13) – alle in
  [docs/SICHERHEIT.md](../../docs/SICHERHEIT.md).
- **Layout** – fünf Anordnungen der Leisten zur Wahl, jede mit schematischer Vorschau: Fokus,
  COSMIC-Stil, Deepin-Stil, Klassisch (Vorlagen in `core/layouts/`, übernommen aus der
  Python-Fassung) und auf MikOS der Auslieferungszustand. Angewendet wird über die
  Skript-Schnittstelle von Plasma (`busctl … evaluateScript`); der Starter bekommt das Symbol aus
  den MikOS-Vorgaben. Vor jedem Wechsel werden Plasmas Leisten-Dateien gesichert
  (`~/.local/share/desktop-studio/layout-backups`, höchstens zehn); „Rückgängig“ spielt die
  jüngste Sicherung zurück und verbraucht sie. „MikOS-Standard“ ist keine Kopie des Layouts,
  sondern ruft den Befehl aus den Vorgaben (`LAYOUT_COMMAND`).
  Die Karte des eingerichteten Layouts ist als „aktiv“ markiert. Erkannt wird es an der Form der
  Leisten; haben zwei Vorlagen dieselbe Form (MikOS-Standard und Klassisch), entscheidet, welche
  zuletzt hier angewendet wurde (Merkzettel `~/.local/share/desktop-studio/layout-applied`).
- **Theme** – das Aussehen als Ganzes (dieselben neun Einstellungen wie in der Übersicht). Drei
  Abschnitte: das Design von MikOS (angewendet mit dem Befehl aus den Vorgaben, `APPLY_COMMAND`),
  eigene Themes und die installierten Global Themes von Plasma (`plasma-apply-lookandfeel`).
  Eigene Themes sind kleine JSON-Dateien unter `~/.local/share/desktop-studio/themes`, die die
  Bestandteile beim Namen nennen; sie lassen sich sichern, exportieren, importieren und löschen.
  Beim Anwenden wird jede Einstellung über ihr Werkzeug gesetzt (`plasma-apply-colorscheme`,
  `plasma-apply-desktoptheme`, `plasma-apply-cursortheme`, `plasma-changeicons`, `kwriteconfig6`,
  der GTK-Dienst von KDE); was nicht installiert ist, wird übersprungen. Vor jedem Anwenden wird
  der jetzige Stand als „Stand vor dem letzten Wechsel“ festgehalten. Karten zeigen das
  Vorschaubild des Designs oder eine Zeichnung aus den Farben des Farbschemas.
- **Info** – Fassung der App, Lizenz, Verweise (die Info-Seite von Kirigami).

Auf einem MikOS-System gilt für die App, was in [docs/VORGABEN.md](../../docs/VORGABEN.md) steht:
nichts überschreiben, was einem Paket gehört; die Wahl des Benutzers ist erlaubt.

## Aufbau

| Ordner | Inhalt |
|---|---|
| `core/` | Programmlogik in Rust, ohne Qt: Einstellungsdateien und Vorgaben lesen, vergleichen, Wallpaper-Auswahl, Ausschnitt berechnen, Befehle zum Setzen. Mit Tests; Befehle laufen dort über eine Attrappe. |
| `app/src/` | Startpunkt (`main.rs`) und die Verbindung zur Oberfläche: je Seite ein Objekt, dessen Eigenschaften QML anzeigt (`backend.rs`, `wallpapers.rs`). Zuschneiden und Setzen laufen in einem eigenen Thread. |
| `app/cpp/` | Bildverarbeitung mit Qt (lesen, zuschneiden, speichern) – damit gehen alle Bildformate, die KDE anzeigen kann |
| `app/qml/` | Die Oberfläche. Wird ins Programm eingebettet. |
| `data/` | Eintrag fürs Startmenü |

Neue Funktionen kommen zuerst als Logik mit Tests nach `core/`, dann als Eigenschaft oder Aufruf
nach `backend.rs`, zuletzt als Seite nach `qml/`.

## Benutzen

```bash
sudo pacman -S mikos-desktop-studio     # aus der MikOS-Paketquelle
desktop-studio                          # Oberfläche (auch im Startmenü: Desktop Studio)
desktop-studio --print                  # dieselbe Übersicht als Text im Terminal
desktop-studio --system                 # Kernel, Treiber, Aufräumen, Aktualisierungen (nur lesend)
desktop-studio --report                 # Bericht für die Fehlersuche
desktop-studio --crop foto.jpg 5120x1440 -20
                                        # Bild zuschneiden, ohne es zu setzen (Lage -100 … 100)
```

## Bauen und prüfen

Die Pakete baut GitHub (`mikos-repo`, Ablauf „Pakete bauen“). Dabei laufen die Tests der Logik und
ein Selbsttest der Oberfläche: Das Programm wird ohne Bildschirm gestartet, öffnet jede Seite
einmal, schneidet auf der Wallpaper-Seite ein Bild zu und „setzt“ es – statt der Plasma-Werkzeuge
stehen dabei Attrappen im Pfad, die nur mitschreiben, womit sie aufgerufen werden. Lässt sich
eine Seite nicht laden oder stimmen die Aufrufe nicht, schlägt der Paketbau fehl.

Von Hand, auf einem Rechner mit Rust, Qt 6 und Kirigami
(`sudo pacman -S --needed rust qt6-base qt6-declarative kirigami qqc2-desktop-style`):

```bash
cd apps/desktop-studio
cargo test -p desktop-studio-core       # Logik; braucht weder Qt noch Bildschirm
cargo check -p desktop-studio           # App übersetzen (braucht die Entwicklungsdateien von Qt 6)
cargo run -p desktop-studio             # App aus dem Quelltext starten
```

Zum Ausprobieren ohne MikOS nennt `DESKTOP_STUDIO_DEFAULTS=/pfad/zu/defaults.conf` eine
Vorgaben-Datei.

## Lizenz

GPL-3.0-or-later, siehe [LICENSE](../../LICENSE). Ins Programm eingebaut sind Rust-Bausteine
anderer Projekte unter MIT, Apache-2.0 und ähnlichen Lizenzen, allen voran
[cxx-qt](https://github.com/KDAB/cxx-qt) von KDAB und [cxx](https://github.com/dtolnay/cxx); das
Paket bringt ihre Lizenztexte unter `/usr/share/licenses/mikos-desktop-studio` mit. Qt und KDE
Frameworks (LGPL) lädt das Programm zur Laufzeit vom System. Mehr in
[docs/LIZENZEN.md](../../docs/LIZENZEN.md).
