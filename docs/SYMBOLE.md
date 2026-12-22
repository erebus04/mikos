# Icons und Mauszeiger von MikOS

MikOS hat seit dem 15.12.2026 ein eigenes Icon-Theme, **MikOS-Dark** und **MikOS-Light**, und zwei
eigene Mauszeiger, **MikOS-Schnee** und **MikOS-Nacht** (alles im Paket `mikos-symbole`). Das Theme
bringt mit, was MikOS selbst zeichnet – alles andere erbt es von Breeze. Die Colloid-Icons (früher
Paket `mikos-icons`) sind seit dem 15.12.2026 entfernt. Fremde Programme behalten ihr eigenes Icon –
bis auf Helium, FreeCAD, OnlyOffice und Orca Slicer: Für sie bringt MikOS seit dem 16.12.2026 eigene
Entwürfe mit (ohne die Logos der Projekte).

## Die Idee

Alles leitet sich aus dem Logo ab: zwei Formen in Eisblau `#6CB4EE` und Tiefblau `#3F6FB5`, runde
Enden, der Winkel der Gipfel. Jedes Zeichen besteht aus einer Hauptform und einer zweiten Form.
Entschieden hat Mike am 15.12.2026 (Entwürfe: Zeichenfläche „MikOS-Symbole – Vorschläge“):

| Wofür | Stil | Merkmal |
|---|---|---|
| Ordner und Orte | „Papierschnitt“ | zwei Lagen: hinten Tiefblau, vorn Eisblau; die Lasche fällt im Winkel des Gipfels ab; das Zeichen steht auf der Front |
| Programme | „Eis“ | Kachel im Blauverlauf, im Grund die zwei Gipfel, das Zeichen in Weiß |
| Helium | Eis-Kachel mit Kästchen aus dem Periodensystem („2“, „He“) | eigener Entwurf, nicht das Logo des Helium-Projekts; die Buchstaben sind Umrisse (Inter, OFL-1.1) |
| Geräte | „Papierschnitt“ | blaue Platte mit dem Zeichen; klein (bis 32 px) als Linie, wie bei Breeze |
| Dateitypen | Blatt | umgeknickte Ecke in der Farbe der Art (wie die Ordnergruppen), darauf das Zeichen; Quelltext und Skripte auf dunklem Papier |
| Embleme, Dialoge | Scheibe | Embleme mit dunklem Rand; die Warnung ist ein Gipfel |
| Leiste, Menüs, Einstellungen | „Gipfellinie“ | einfarbige Linie in der Textfarbe, die zweite Form in der Akzentfarbe; folgt dem Farbschema von Plasma |
| Mauszeiger | Schnee und Nacht | weiß mit dunklem Rand (Vorgabe) oder dunkel mit weißem Rand; „beschäftigt“ dreht die zwei Bögen in den Farben des Logos |

## Was das Thema enthält

`python3 branding/symbole/erzeugen.py --liste` nennt alles. In Kürze:

- **Ordner** unter den Namen, nach denen Plasma und Dolphin fragen: `folder`, `user-home`,
  `user-desktop`, `folder-documents`, `folder-download`, `folder-pictures`, `folder-music`,
  `folder-videos`, `folder-templates`, `folder-public`, dazu `folder-development`, `folder-git`,
  `folder-games`, `folder-mail`, `folder-print`, `folder-network`, `folder-locked`, `folder-tar` …
- **Ordnerfarben:** `folder-red`, `-yellow`, `-green`, `-violet`, `-grey` (Nord-Palette).
- **Themen für eigene Ordner:** `folder-mikos-<thema>` – 3D-Druck, Rechnungen, Verträge, Finanzen,
  Arbeit, Projekte, CAD, Werkstatt, Code, Git, Virtuelle Maschinen, Smart Home, Fotos, Videos,
  Musik, Bücher, Spiele, Reisen, Garten, Rezepte, Schule, Gesundheit, Archiv, Sicherungen,
  Favoriten, Vorlagen, Öffentlich, Briefe. Jedes in der Farbe seiner Gruppe und zusätzlich in
  jeder anderen (`folder-mikos-<thema>-<farbe>`, Farben: eis, gruen, gelb, rot, lila, grau).
  Zuweisen: in Dolphin Rechtsklick › Eigenschaften › auf das Symbol klicken › nach „mikos“ suchen.
- **Orte und Geräte:** Papierkorb (leer, voll), Dieser Rechner, Laufwerk; dazu Notebook, Telefon,
  Drucker, Scanner, Kamera, Kopfhörer, Lautsprecher, Mikrofon, USB-Stick, Speicherkarte, CD/DVD,
  Gamepad, Tastatur, Maus, Touchpad, Bildschirm, Prozessor, Netzwerk, Akku.
- **Programme:** Konsole, Dolphin, Systemeinstellungen, Kate/KWrite, Ark, Spectacle, Gwenview,
  Okular, KCalc, Filelight, Partitionsverwaltung, KWallet, Systemmonitor, Helium.
- **Dateitypen:** Text, PDF, Bild, Musik, Video, Archiv, Tabelle, Präsentation, Schrift, Webseite,
  Abbild, Paket, Quelltext, Skript, AppImage, Unbekannt – unter den festen Namen und unter jedem
  Namen von Breeze, auf den das Muster der Art passt (`image-*`, `audio-*`, Archive, Office …).
- **Embleme** (Verknüpfung, geschützt, geteilt, Favorit, abgeglichen, Fehler …) und **Dialoge**
  (Hinweis, Frage, Fehler, Warnung, Erfolg, Kennwort).
- **Leiste:** WLAN und Mobilfunk in jeder Stärke (auch „eingeschränkt“), Kabel, VPN, Flugmodus,
  Bluetooth, Akku in Zehnerschritten (auch ladend), Lautstärke, Mikrofon, Helligkeit, Nachtfarben,
  Meldungen, Zwischenablage, Aktualisierungen, Tastatur, Drucker.
- **Aktionen:** Neu, Öffnen, Speichern, Kopieren, Einfügen, Rückgängig, Löschen, Suchen, Pfeile,
  Fenster, Zoom, Wiedergabe, Ausschalten/Neustart/Abmelden, Ansichten, Einstellungen, Hilfe …
- **Bereiche der Systemeinstellungen:** Anzeige, Farben, Hintergrund, Fenster, Sprache, Maus,
  Touchpad, Autostart, Schriften, Sicherung, Laufwerke, Anmeldung, Zugangshilfen, Leistung, Dienste.
- **Kategorien des Startmenüs:** Büro, Dienstprogramme, Entwicklung, Grafik, Internet, Lernprogramme,
  Multimedia, Spiele, System, Wissenschaft.

**Ergänzung vom 16.12.2026 (Teil 1, `ergaenzung.py`):** Ein installiertes MikOS wurde danach abgefragt, welche
Symbole Startmenü, Systemeinstellungen, Infozentrum und Plasma wirklich anfordern (Proben `probe-menue.sh`,
`probe-kcm.sh`, `probe-symbolnutzung.sh` in mikos-repo). Dabei teilten sich viele Themen ein Zeichen – CUPS und
Druckeinstellungen, „Sicherheit“ und VPN, Internet und „Region & Sprache“, Arbeitsspeicher und Prozessor, Kate und
KWrite. 108 neue Zeichen geben jedem Thema sein eigenes (Entwurfsbogen „MikOS-Symbole – Ergänzung Teil 1“, von Mike
am 16.12.2026 freigegeben):

- **Einstellungen:** rund 50 Module der Systemeinstellungen und des Infozentrums (Schnelleinstellungen, Globales
  Design, Plasma-Stil, Fensterdekoration, Mauszeiger, Bildschirmsperre, Kurzbefehle, Firewall, Benutzer, Datum &
  Zeit, Energie, Proxy, Sensoren, Wayland, X-Server …).
- **Kategorien** der Systemeinstellungen und des Startmenüs (Internet, Netzwerk, System, alle Anwendungen,
  Spielarten, Übersetzung, Web-Entwicklung …), dazu Linien unter den `-symbolic`-Namen, nach denen das Startmenü fragt.
- **Programme:** KWrite, Infozentrum, Menü-Editor, Absturz-Betrachter, Emoji-Auswahl, Druckerverwaltung (CUPS),
  Druckeinstellungen, Tresore, Sicherungen, „Über dieses System“ und – als eigene Entwürfe ohne Projektlogos –
  FreeCAD, OnlyOffice und Orca Slicer.
- **Orte und Geräte:** Wurzelordner, Temporär, Protokolle, Comics, Entschlüsselt, Server, Netzwerk; Bildschirm und
  Fernseher getrennt, Arbeitsspeicher, Tablet, Musikspieler, Webcam, Videokamera, Diskette, USV, Hotspot,
  Ziffernblock, mehrere Laufwerke, Sound- und Netzwerkkarte, Grafiktablett, Touchscreen. Der Startknopf
  (`start-here-kde`) zeigt das Logo von MikOS.

Namen, die die Ergänzung zeichnet, geben die älteren Listen ab (`NEU` in `erzeugen.py`), so bleibt jeder Name
eindeutig.

**Teil 2 (`ergaenzung2.py`, ebenfalls am 16.12.2026 freigegeben):** 150 Zeichen für die Aktionen der KDE-Programme
(Text und Format, Bearbeiten, Ansicht und Seiten, Fenster, Zeichnen und Ausrichten in Gwenview/Spectacle,
System und Werkzeuge) und die Zustände der Leiste (Geräteüberwachung, Drucker, Speicherplatz, Feststelltaste,
Akkus von Tastatur/Maus/Telefon, Kamera, Anwesenheit, Bildschirme umschalten mit Meta+P), 34 Verweise auf
vorhandene Zeichen, dazu kleine Fassungen aller Ordner (`folder-…-symbolic`: Umriss mit dem Zeichen in der
Akzentfarbe) und Geräte (gleicher Name, die farbigen gelten erst ab 33 px). Bewusst weiter von Breeze: Mail- und
Chat-Aktionen, Eingabemethoden für Chinesisch/Japanisch/Koreanisch, Wetter, sehr seltene Aktionen.

Außerdem blendet `mikos-settings` seit dem 16.12.2026 Entwicklerwerkzeuge im Startmenü aus (Qt Assistant, Designer,
Linguist, D-Bus Viewer, V4L2-Testprogramme, lstopo, seit dem 17.12.2026 auch „Vulkan Cube“ und „Vulkan Cube PP“ aus vulkan-tools; pacman-Hook `zz-mikos-menue.hook`).

`erzeugen.py --abdeckung` zeigt, wie viele der Namen von Breeze das Thema selbst mitbringt (Stand
16.12., nach Teil 2: Zustände 619 von 828, Aktionen 733 von 3905, Einstellungen 85 von 230, Dateitypen 234 von 518, Geräte klein 120 von 149, groß 59 von 65).
Der Rest – vor allem seltene Aktionen einzelner Programme – kommt von Breeze und sieht damit etwas
anders aus (dünnere Linie, einfarbig).

## Weitere Icon-Themes: Nordlicht, Alpenglühen, Kontur (seit 19.12.2026)

Drei weitere Themes mit denselben Zeichen und Namen wie MikOS, aber anderen Hüllen und Farben
(`branding/symbole/stile.py`, Entwürfe von Mike freigegeben am 19.12.2026). Jedes gibt es als `-Dark`
und `-Light`; im Paket `mikos-symbole`, gewählt unter MikOS Cockpit › Aussehen › Theme › Icons
(oder `mikos-cockpit --darstellung icons=nordlicht`).

| Theme | Ordner | Programme | Geräte, Dateien, Dialoge |
|---|---|---|---|
| `MikOS-Nordlicht` | dunkler Schiefer, oben eine leuchtende Kante, je Ordnergruppe eigene Lichtfarben | fast schwarze Kachel mit Lichtvorhang (Mint nach Violett), Zeichen weiß | dunkle Platte auf einem Lichtsaum; dunkles Blatt mit farbiger Ecke; Scheiben mit leuchtendem Ring |
| `MikOS-Alpengluehen` (Name „MikOS-Alpenglühen“) | Front mit Grat (zwei Gipfel) als Oberkante; Rosé, Salbei, Honig, Koralle, Lavendel, Fels; `folder-blue` in Himmelblau | runde Scheibe im Morgenhimmel mit violetten Gipfeln | sandfarbene Platte; warmes Papier; Scheiben in den Gruppenfarben, die Warnung ein Gipfel in Honig |
| `MikOS-Kontur` | Umriss in Textfarbe, Front leicht getönt in der Akzentfarbe; die farbigen Gruppen behalten feste Nord-Farben | Umriss-Kachel, Zeichen in Text- und Akzentfarbe | alles als Linie; folgt dem Farbschema |

- **Was gleich bleibt:** Embleme (kleine Signale, überall gleich gelernt), das Startsymbol, die Linien in
  Leiste und Menüs – die Themes verweisen mit `symbolic` auf die Ordner von `MikOS-Dark`/`MikOS-Light`.
- **Kontur** trägt in jedem farbigen Symbol das Stylesheet `current-color-scheme` (Klassen `ColorScheme-Text`,
  `-Highlight`, `-NegativeText`, `-PositiveText`, `-NeutralText`). Plasma ersetzt es durch das Farbschema; die
  Werte im Stylesheet sind nur Ersatzfarben (für GTK-Programme). Deshalb zeichnet Kontur hell und dunkel getrennt.
- **Hell/Dunkel:** Gilt eines der Themes, stellt der Schalter Hell/Dunkel des Cockpits dessen andere Fassung ein.
- **Entwurfsbögen:** `python3 branding/symbole/entwurfsbogen.py ZIEL` legt sie als SVG an (nicht im Paket).
- Die Paketprüfung verlangt, dass jedes Theme genau die Namen von `MikOS-Dark` kennt.

## Wie die Linien dem Farbschema folgen

Die Linien-Symbole liegen in `symbolic/` und tragen das Stylesheet `current-color-scheme` mit den
Klassen `ColorScheme-Text`, `-Highlight` und `-NegativeText`. Das Thema setzt
`FollowsColorScheme=true`; Plasma ersetzt das Stylesheet dann durch die Farben des laufenden
Farbschemas. Deshalb passen dieselben Zeichnungen ins dunkle und ins helle Thema und nehmen die
Akzentfarbe an. Programme, die das nicht können, sehen die eingetragenen Farben (hell in
MikOS-Dark, dunkel in MikOS-Light). GTK färbt `-symbolic`-Symbole selbst um und füllt dabei jede
Form; damit aus Linien keine Flächen werden, verbietet jede Linie die Füllung (`fill:none
!important`). Geprüft mit Qt 6 und librsvg am 15.12.2026, nicht in einem laufenden GTK-Programm.
Namen mit `-symbolic` zeigen deshalb nie auf ein farbiges Emblem: Eingefärbt bliebe nur eine volle Scheibe (so war es bis
zum 22.12.2026 bei `emblem-important-symbolic`, dem Warnzeichen in MikOS Cockpit).

**Aktionen bleiben ausgegraut erkennbar.** Auf einem Knopf, der gerade nichts tun kann, zeichnet Breeze das
Symbol mit den Farben des ausgegrauten Zustands, und dort ist die Akzentfarbe fast die des Hintergrunds. In der
Probe mit Anmeldung (15.12.2026) blieb in Dolphin vom Pfeil „Zurück“ nur der Strich. Deshalb trägt bei Aktionen
die Textfarbe alles, was man zum Erkennen braucht; die Akzentfarbe bekommt nur Beiwerk (das Plus am Blatt, den
Schaft des Pfeils, die Regler-Knöpfe). Welche Aktionen zweifarbig sind, steht in `namen.py` (`AKZENT`, `TAUSCH`).
Leiste und Einstellungen sind davon nicht betroffen und bleiben durchgehend zweifarbig.

Jeder Name liegt auch mit der Endung `-symbolic` vor, weil Plasma 6 oft danach fragt und sonst das
Symbol von Breeze fände.

## Mauszeiger

`branding/zeiger/erzeugen.py` zeichnet 47 Formen je Thema und legt 68 weitere Namen als Verweis an
(dieselben Namen wie `breeze_cursors`); was fehlt, erbt das Thema von dort. Größen: 24, 30, 36, 48,
60, 72 und 96 (Xcursor). „Beschäftigt“ und „Arbeitet im Hintergrund“ sind bewegt (12 Bilder, 40 ms).
Vorgabe ist **MikOS-Schnee** (auch am Anmeldebildschirm); **MikOS-Nacht** wählt man in MikOS
Cockpit › Aussehen oder in den Systemeinstellungen › Farben und Designs › Zeiger.
Nicht dabei: die SVG-Zeiger von Plasma 6 (`cursors_scalable`). Ohne sie nimmt KWin die
Xcursor-Bilder der nächstliegenden Größe; bei krummen Skalierungen kann der Zeiger dadurch leicht
weich wirken. Das kommt erst, wenn die Zeiger auf einem echten Bildschirm gesehen wurden.

## Ein Symbol ergänzen

1. Die Form in `branding/symbole/zeichen.py` eintragen (`ZEICHEN`, `THEMEN` für Ordner, `MEHR` für
   alles Weitere): Linien im Raster 64×64, `p` Hauptform, `s` zweite Form, `d` Punkt, `o` blass
   (etwas fehlt oder ist aus), `w` Warnfarbe.
2. In `branding/symbole/namen.py` (Leiste, Aktionen, Einstellungen, Geräte, Dateitypen, Embleme)
   oder in `erzeugen.py` (`ORDNER`, `PROGRAMME`) die Namen nennen, unter denen danach gefragt wird
   – bei Programmen der Wert von `Icon=` in der `.desktop`-Datei.
3. Pushen – der Paketbau erzeugt das Thema und prüft es (kein Name doppelt, kein Verweis ins Leere,
   jede Linie folgt dem Farbschema, jede Zeigerdatei ist gültig).

**Nur einfache Formen.** Plasma zeichnet Icons mit dem SVG-Zeichner von Qt, und der beachtet
Beschneidungspfade (`clip-path`), Masken und Filter nicht. Was über eine Form hinausragt, muss deshalb
gerechnet beschnitten sein, nicht per `<clipPath>` – so macht es `erzeugen.py` bei den Gipfeln im Grund der
Programm-Kacheln (`_beschnitten`). Bis zum 17.12.2026 standen sie unten und an den Ecken über die Kachel
hinaus; mit librsvg gezeichnet fiel das nicht auf, in Plasma in der hellen Darstellung deutlich. Der Paketbau
lehnt solche Mittel jetzt ab.

Die Listen in `branding/symbole/namen/` und `branding/zeiger/verweise.txt` sind die Namen aus
`breeze-icons` und `breeze_cursors` auf Arch (15.12.2026, `scripts/probe-namen.sh` in mikos-repo).

## Offen

- **Gesehen in Plasma** ist das Thema in der Probe mit Anmeldung (QEMU, 15.12.2026): Leiste, Startmenü, Dolphin,
  Systemeinstellungen, hell und dunkel. Nicht gesehen: echte Hardware, GTK-Programme, jede einzelne Stelle.
- **Energieprofil am Akku:** die Namen `battery-…-profile-…` zeigen auf den Akku ohne Zusatz.
- **Seltene Aktionen und Dateitypen** kommen von Breeze (siehe Abdeckung oben).
- **SVG-Zeiger** für Plasma 6 (siehe oben).
- Das Cockpit-Symbol bleibt die dunkle „Schalttafel“ (Mikes Wahl vom 14.12.).
- **Nordlicht, Alpenglühen, Kontur** sind bisher in den Entwurfsbögen und in der Probe gesehen, nicht auf echter
  Hardware. Dass Kontur in Plasma die Akzentfarbe übernimmt, folgt aus demselben Weg wie bei den Linien.
