# Symbole von MikOS

MikOS hat seit dem 15.12.2026 ein eigenes Symbol-Thema: **MikOS-Dark** und **MikOS-Light** (Paket
`mikos-symbole`). Es bringt nur mit, was MikOS selbst zeichnet – alles andere erbt es von
Colloid-Nord (Paket `mikos-icons`) und Breeze. Fremde Programme (Firefox, FreeCAD, OnlyOffice …)
behalten ihr eigenes Symbol.

## Die Idee

Alles leitet sich aus dem Logo ab: zwei Formen in Eisblau `#6CB4EE` und Tiefblau `#3F6FB5`, runde
Enden, der Winkel der Gipfel. Jedes Zeichen besteht aus einer Hauptform und einer zweiten Form.
Entschieden hat Mike am 15.12.2026 (Entwürfe: Zeichenfläche „MikOS-Symbole – Vorschläge“):

| Wofür | Stil | Merkmal |
|---|---|---|
| Ordner und Orte | „Papierschnitt“ | zwei Lagen: hinten Tiefblau, vorn Eisblau; die Lasche fällt im Winkel des Gipfels ab; das Zeichen steht auf der Front |
| Programme | „Eis“ | Kachel im Blauverlauf, im Grund die zwei Gipfel, das Zeichen in Weiß |
| Helium | Eis-Kachel mit Kästchen aus dem Periodensystem („2“, „He“) | eigener Entwurf, nicht das Logo des Helium-Projekts; die Buchstaben sind Umrisse (Inter, OFL-1.1) |
| Leiste und Menüs | (noch Colloid) | die Linien-Zeichen dafür gibt es als Entwurf; das Thema liefert sie noch nicht – siehe „Offen“ |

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
- **Orte und Geräte:** Papierkorb (leer, voll), Dieser Rechner, Laufwerk.
- **Programme:** Konsole, Dolphin, Systemeinstellungen, Kate/KWrite, Ark, Spectacle, Gwenview,
  Okular, KCalc, Filelight, Partitionsverwaltung, KWallet, Systemmonitor, Helium.

## Ein Symbol ergänzen

1. In `branding/symbole/erzeugen.py` das Zeichen in `ZEICHEN` (oder ein Ordner-Thema in `THEMEN`)
   eintragen: Linien im Raster 64×64, `p` Hauptform, `s` zweite Form, `d` Punkt.
2. In `ORDNER` bzw. `PROGRAMME` die Namen nennen, unter denen danach gefragt wird (der Wert von
   `Icon=` in der `.desktop`-Datei des Programms).
3. Pushen – der Paketbau erzeugt das Thema und prüft es.

## Offen

- **Leiste und Menüs** (Stil „Gipfellinie“): Netz, Akku, Lautstärke und Aktionen haben in Plasma
  viele Zustände (jede Signalstärke, jeder Ladestand); die kommen als eigener Schritt.
- **Dateitypen** (Dokument, Bild, Musik als einzelne Datei) bleiben vorerst bei Colloid.
- Das Cockpit-Symbol bleibt die dunkle „Schalttafel“ (Mikes Wahl vom 14.12.).
