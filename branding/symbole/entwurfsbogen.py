"""Zeichnet die Entwurfsbögen der weiteren Icon-Themes (stile.py) als SVG: entwurfsbogen.py ZIELORDNER.
Nur zum Ansehen, nicht Teil des Pakets. Als Bild: rsvg-convert -z 1.6 ZIEL/nordlicht.svg -o nordlicht.png"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import erzeugen as E  # noqa: E402
import stile as S  # noqa: E402
from zeichen import DATEIEN  # noqa: E402

def ns(svg, k):
    svg = re.sub(r'id="([\w-]+)"', lambda m: f'id="{k}_{m.group(1)}"' if m.group(1) != "current-color-scheme" else m.group(0), svg)
    return re.sub(r'url\(#([\w-]+)\)', lambda m: f'url(#{k}_{m.group(1)})', svg)

def aufloesen(svg):
    """Nur für den Bogen: Alle Symbole stehen in einem Dokument, ihre Stylesheets würden sich gegenseitig
    überschreiben. Die Klassen des Farbschemas werden deshalb hier durch die Farben des Symbols ersetzt."""
    m = re.search(r'<style[^>]*id="current-color-scheme">(.*?)</style>', svg)
    if not m:
        return svg
    farben = dict(re.findall(r'\.ColorScheme-(\w+) \{ color: (#[0-9A-Fa-f]+); \}', m.group(1)))
    svg = svg.replace(m.group(0), "")
    svg = re.sub(r'class="ColorScheme-(\w+)" style="stroke:currentColor"', lambda k: f'stroke="{farben[k.group(1)]}"', svg)
    return re.sub(r'class="ColorScheme-(\w+)" style="fill:currentColor"', lambda k: f'fill="{farben[k.group(1)]}"', svg)

def inhalt(svg):
    svg = aufloesen(svg)
    svg = re.sub(r'^<svg[^>]*>', '', svg.strip())
    return re.sub(r'</svg>$', '', svg)

ARTEN = {n: (f, t) for n, f, t in DATEIEN}

def reihen(st):
    o, d = st.ordner, st.datei
    return [
     ("Ordner und Orte", [(o(), "Ordner"), (o("home"), "Persönlich"), (o("bildschirm"), "Schreibtisch"), (o("blatt"), "Dokumente"), (o("downloads"), "Downloads"),
       (o("bild"), "Bilder"), (o("musik"), "Musik"), (o("videos"), "Videos"), (o("code"), "Entwicklung"), (o(offen=True), "geöffnet"),
       (st.flaeche("papierkorb"), "Papierkorb"), (st.flaeche("papierkorb-voll"), "voll")]),
     ("Ordnerfarben und eigene Themen", [(o(None, "gruen"), "grün"), (o(None, "gelb"), "gelb"), (o(None, "rot"), "rot"), (o(None, "lila"), "lila"), (o(None, "grau"), "grau"),
       (o("rechnung", "gelb"), "Rechnungen"), (o("3ddruck", "eis"), "3D-Druck"), (o("git", "lila"), "Git"), (o("fotos", "rot"), "Fotos"),
       (o("garten", "gruen"), "Garten"), (o("sicherung", "grau"), "Sicherungen"), (o("cad", "eis"), "CAD")]),
     ("Programme", [(st.app("terminal"), "Konsole"), (st.app("ordner"), "Dolphin"), (st.app("einstellungen"), "Einstellungen"), (st.app("editor"), "Kate"),
       (st.app("archiv"), "Ark"), (st.app("bildschirmfoto"), "Spectacle"), (st.app("bild"), "Gwenview"), (st.app("blatt"), "Okular"),
       (st.app("rechner"), "Rechner"), (st.app("torte"), "Filelight"), (st.app("puls"), "Systemmonitor"), (st.helium(E.HE, E.HE_ZWEI), "Helium")]),
     ("Geräte", [(st.flaeche("rechner"), "Rechner"), (st.flaeche("laufwerk"), "Laufwerk"), (st.geraet("laptop"), "Notebook"), (st.geraet("telefon"), "Telefon"),
       (st.geraet("drucker"), "Drucker"), (st.geraet("kamera"), "Kamera"), (st.geraet("kopfhoerer"), "Kopfhörer"), (st.geraet("stick"), "USB-Stick"),
       (st.geraet("gamepad"), "Gamepad"), (st.geraet("tastatur"), "Tastatur"), (st.geraet("e-server") if "e-server" in S.MEHR else st.geraet("chip"), "Server"), (st.geraet("netz"), "Netzwerk")]),
     ("Dateitypen", [(d(*ARTEN[n]), n) for n in ["Text", "PDF", "Bild", "Musik", "Video", "Archiv", "Tabelle", "Präsentation", "Webseite", "Quelltext", "Skript", "AppImage"]]),
     ("Dialoge und kleine Größen", [(st.meldung(a), n) for a, n in [("info", "Hinweis"), ("frage", "Frage"), ("fehler", "Fehler"), ("warnung", "Warnung"), ("gut", "Erfolg"), ("kennwort", "Passwort")]]
       + [("klein", "")]),
    ]

GR, SCHRITT, LINKS = 52, 80, 24

def panel(st, y, titel, bg, fg, breite):
    out = [f'<rect x="0" y="{y}" width="{breite}" height="{{H}}" rx="16" fill="{bg}" stroke="#8888883a"/>',
           f'<text x="{LINKS}" y="{y + 32}" font-family="Inter, sans-serif" font-size="17" font-weight="650" fill="{fg}">{titel}</text>']
    yy = y + 54
    for ri, (name, icons) in enumerate(reihen(st)):
        out.append(f'<text x="{LINKS}" y="{yy + 12}" font-family="Inter, sans-serif" font-size="11.5" font-weight="600" fill="{fg}" opacity=".55" letter-spacing=".4">{name.upper()}</text>')
        for i, (svg, label) in enumerate(icons):
            x = LINKS + i * SCHRITT + (SCHRITT - GR) / 2 - 14
            if svg == "klein":
                # Ordner, Programm, Datei in 16, 22, 32 px
                kx = LINKS + i * SCHRITT - 6
                beispiele = [st.ordner("downloads"), st.app("terminal"), st.datei(*ARTEN["PDF"])]
                for bi, b in enumerate(beispiele):
                    for si, s in enumerate((16, 22, 32)):
                        out.append(f'<g transform="translate({kx + bi * 86 + [0, 22, 50][si]} {yy + 24 + (32 - s) / 2 + 10}) scale({s / 64})">{ns(inhalt(b), f"p{y}k{bi}{si}")}</g>')
                out.append(f'<text x="{kx + 128}" y="{yy + 24 + GR + 16}" text-anchor="middle" font-family="Inter, sans-serif" font-size="11" fill="{fg}" opacity=".7">16, 22 und 32 px</text>')
                continue
            out.append(f'<g transform="translate({x} {yy + 22}) scale({GR / 64})">{ns(inhalt(svg), f"p{y}r{ri}i{i}")}</g>')
            out.append(f'<text x="{x + GR / 2}" y="{yy + 22 + GR + 16}" text-anchor="middle" font-family="Inter, sans-serif" font-size="11" fill="{fg}" opacity=".7">{label}</text>')
        yy += GR + 58
    h = yy - y + 4
    out[0] = out[0].replace("{H}", str(h))
    return "".join(out), h

def bogen(titel, panels, datei):
    breite = LINKS * 2 + 12 * SCHRITT - 10
    out, y = [], 0
    out.append(f'<text x="4" y="30" font-family="Inter, sans-serif" font-size="24" font-weight="700" fill="#2E3440">{titel}</text>')
    y = 46
    for st, t, bg, fg in panels:
        teil, h = panel(st, y, t, bg, fg, breite)
        out.append(teil)
        y += h + 16
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="-4 0 {breite + 8} {y}" width="{breite + 8}" height="{y}"><rect x="-4" y="0" width="{breite + 8}" height="{y}" fill="#F3F5F8"/>' + "".join(out) + "</svg>"
    open(datei, "w").write(svg)

ZIEL = sys.argv[1] if len(sys.argv) > 1 else "."
N, A, K = S.Nordlicht(), S.Alpengluehen(), S.Kontur
bogen("MikOS-Nordlicht – dunkle Flächen, leuchtende Kanten",
      [(N, "Auf MikOS Mitternacht", "#0F1217", "#ECEFF4"), (N, "In der hellen Darstellung", "#FFFFFF", "#2E3440")], os.path.join(ZIEL, "nordlicht.svg"))
bogen("MikOS-Alpenglühen – warm, Grat als Ordnerkante, runde Programme",
      [(A, "In der hellen Darstellung", "#FFFFFF", "#2E3440"), (A, "Auf MikOS Dunkel", "#333A47", "#ECEFF4")], os.path.join(ZIEL, "alpengluehen.svg"))
bogen("MikOS-Kontur – folgt Text- und Akzentfarbe des Farbschemas",
      [(K(hell=False), "Auf MikOS Dunkel (Akzent Eisblau)", "#333A47", "#ECEFF4"), (K(hell=True), "In der hellen Darstellung", "#FFFFFF", "#2E3440"),
       (K(hell=False, akzent="#5FCFC0"), "Auf MikOS Fjord (Akzent Gletschergrün)", "#15212B", "#ECEFF4")], os.path.join(ZIEL, "kontur.svg"))
