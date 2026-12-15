#!/usr/bin/env python3
"""Erzeugt die Mauszeiger von MikOS: MikOS-Schnee (weiß, dunkler Rand) und MikOS-Nacht (dunkel, weißer Rand).

    erzeugen.py ZIEL            legt ZIEL/MikOS-Schnee und ZIEL/MikOS-Nacht an (braucht rsvg-convert und xcursorgen)
    erzeugen.py --bilder ZIEL   schreibt nur die SVG-Bilder (zum Ansehen)

Jede Form ist im Raster 64x64 gezeichnet; die Spitze (der Punkt, der klickt) steht daneben. Daraus entstehen
Xcursor-Dateien in den Größen GROESSEN; ein Zeiger der Nenngröße 24 ist 32 Pixel groß, wie bei Breeze.
"Beschäftigt" dreht die zwei Bögen in den Farben des Logos. Die Namen sind die von breeze_cursors
(verweise.txt: Name -> Datei, aus scripts/probe-namen.sh in mikos-repo, 15.12.2026); was hier fehlt, erbt das
Thema von breeze_cursors. Eigene Arbeit von MikOS, GPL-3.0-or-later.
"""
import os
import shutil
import subprocess
import sys
import tempfile

HIER = os.path.dirname(os.path.abspath(__file__))
GROESSEN = (24, 30, 36, 48, 60, 72, 96)
BILDER, TAKT = 12, 40          # "Beschäftigt": 12 Bilder je halber Drehung, 40 ms je Bild
STILE = {"MikOS-Schnee": ("#FFFFFF", "#252a33", "MikOS Schnee", "Weiß mit dunklem Rand"),
         "MikOS-Nacht": ("#252a33", "#FFFFFF", "MikOS Nacht", "Dunkel mit weißem Rand")}
EIS, TIEF, ROT = "#6CB4EE", "#3F6FB5", "#BF616A"

PFEIL = "M12 6v44l12-11 8 18 8-4-8-17h16z"
HOCH = "M32 6 50 28H39v26H25V28H14z"
HAND = "M24 30V12a4 4 0 0 1 8 0v14l14 3a6 6 0 0 1 5 7l-2 14a8 8 0 0 1-8 7H30a8 8 0 0 1-7-4L13 38a4 4 0 0 1 6-5z"
OFFEN = "M18 36V20a4 4 0 0 1 8 0v-6a4 4 0 0 1 8 0v2a4 4 0 0 1 8 0v6a4 4 0 0 1 8 0v20c0 10-7 16-16 16h-4c-6 0-11-3-14-8L8 42a4 4 0 0 1 6-5z"
ZU = "M18 38V30a4 4 0 0 1 8 0v-4a4 4 0 0 1 8 0v2a4 4 0 0 1 8 0v4a4 4 0 0 1 8 0v10c0 10-7 16-16 16h-4c-6 0-11-3-14-8l-4-6a4 4 0 0 1 6-5z"
TEXT = "M22 8c6 0 10 2 10 6v36c0 4-4 6-10 6M42 8c-6 0-10 2-10 6v36c0 4 4 6 10 6M26 32h12"
BREITE = "M6 32l13-13v8h26v-8l13 13-13 13v-8H19v8z"
KREUZ = "M32 8v18M32 38v18M8 32h18M38 32h18"
PLUS = "M32 10v44M10 32h44"
ALLE = "M32 8v48M8 32h48M24 16l8-8 8 8M24 48l8 8 8-8M16 24l-8 8 8 8M48 24l8 8-8 8"
SEITE = "M10 12v40M54 32H22M34 20 22 32l12 12"
ECKE = "M10 34V10h24M52 52 24 24M24 40V24h16"
SPALTE = "M32 10v44M24 32H8M14 24l-8 8 8 8M40 32h16M50 24l8 8-8 8"
STIFT = "M10 54l4-15L41 12l11 11-27 27z"
PIPETTE = "M10 54l3-11 20-20 8 8-20 20zM35 15l6-6 14 14-6 6z"
IX = "M14 14l36 36M50 14 14 50"


def flaeche(d, f, s, dreh=0, spiegel=False):
    t = (f' transform="rotate({dreh} 32 32)"' if dreh else "") or (' transform="translate(64 0) scale(-1 1)"' if spiegel else "")
    return f'<path d="{d}" fill="{f}" stroke="{s}" stroke-width="3.4" stroke-linejoin="round" stroke-linecap="round"{t}/>'


def strich(d, f, s, dreh=0):
    t = f' transform="rotate({dreh} 32 32)"' if dreh else ""
    return (f'<g fill="none" stroke-linecap="round" stroke-linejoin="round"{t}><path d="{d}" stroke="{s}" stroke-width="10"/>'
            f'<path d="{d}" stroke="{f}" stroke-width="4.4"/></g>')


def ring(f, s, winkel=0, cx=32, cy=32, r=22):
    """Scheibe mit den zwei Bögen des Logos; winkel dreht die Bögen."""
    b = r * 17 / 22
    return (f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="{f}" stroke="{s}" stroke-width="{3 if r > 15 else 2.6}"/>'
            f'<g transform="rotate({winkel} {cx} {cy})" fill="none" stroke-width="{r * 7 / 22:.1f}" stroke-linecap="round">'
            f'<path d="M{cx} {cy - b}a{b} {b} 0 0 1 {b} {b}" stroke="{EIS}"/><path d="M{cx} {cy + b}a{b} {b} 0 0 1 -{b} -{b}" stroke="{TIEF}"/></g>')


def marke(f, s, art):
    """Kleine Scheibe unten rechts am Pfeil: was der Klick hier tut."""
    innen = {"plus": f'<path d="M48 41v14M41 48h14" stroke="{EIS if f != "#FFFFFF" else TIEF}"/>',
             "frage": f'<path d="M44.5 44.5a3.8 3.8 0 1 1 5.6 3.3c-1.4.8-2.1 1.8-2.1 3.4" stroke="{EIS if f != "#FFFFFF" else TIEF}"/><circle cx="48" cy="55" r="1.6" fill="{EIS if f != "#FFFFFF" else TIEF}"/>',
             "pfeil": f'<path d="M42 54c0-7 4-10 11-10M49 40l4 4-4 4" stroke="{EIS if f != "#FFFFFF" else TIEF}"/>',
             "menue": f'<path d="M42 44h12M42 48h12M42 52h12" stroke="{EIS if f != "#FFFFFF" else TIEF}"/>',
             "nein": f'<circle cx="48" cy="48" r="7" stroke="{ROT}"/><path d="M43 53l10-10" stroke="{ROT}"/>'}[art]
    return (f'<circle cx="48" cy="48" r="12.5" fill="{f}" stroke="{s}" stroke-width="2.6"/>'
            f'<g fill="none" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round">{innen}</g>')


def lupe(f, s, zeichen):
    akzent = EIS if f != "#FFFFFF" else TIEF
    return (f'<path d="M38 38l16 16" stroke="{s}" stroke-width="11" stroke-linecap="round"/><path d="M38 38l16 16" stroke="{f}" stroke-width="5" stroke-linecap="round"/>'
            f'<circle cx="26" cy="26" r="17" fill="{f}" stroke="{s}" stroke-width="3.4"/>'
            f'<path d="{"M26 18v16M18 26h16" if zeichen == "+" else "M18 26h16"}" stroke="{akzent}" stroke-width="4" stroke-linecap="round"/>')


def formen(f, s):
    """Name -> (Spitze x, Spitze y, Bild oder Liste von Bildern). Koordinaten im Raster 64."""
    pfeil = flaeche(PFEIL, f, s)
    verboten = (f'<circle cx="32" cy="32" r="22" fill="{f}" stroke="{s}" stroke-width="3"/><circle cx="32" cy="32" r="14" fill="none" stroke="{ROT}" stroke-width="6"/>'
                f'<path d="M22 42 42 22" stroke="{ROT}" stroke-width="6" stroke-linecap="round"/>')
    drehung = [i * 180 / BILDER for i in range(BILDER)]
    a = {
     "default": (12, 7, pfeil), "wayland-cursor": (12, 7, pfeil), "right_ptr": (52, 7, flaeche(PFEIL, f, s, spiegel=True)),
     "center_ptr": (32, 7, flaeche(HOCH, f, s)), "up-arrow": (32, 7, flaeche(HOCH, f, s)), "down-arrow": (32, 57, flaeche(HOCH, f, s, 180)),
     "left-arrow": (7, 32, flaeche(HOCH, f, s, 270)), "right-arrow": (57, 32, flaeche(HOCH, f, s, 90)),
     "pointer": (28, 9, flaeche(HAND, f, s)), "openhand": (32, 32, flaeche(OFFEN, f, s)), "dnd-move": (32, 32, flaeche(ZU, f, s)),
     "text": (32, 32, strich(TEXT, f, s)), "vertical-text": (32, 32, strich(TEXT, f, s, 90)),
     "crosshair": (32, 32, strich(KREUZ, f, s)), "cell": (32, 32, strich(PLUS, f, s)), "x-cursor": (32, 32, strich(IX, f, s)), "pirate": (32, 32, strich(IX, f, s)),
     "fleur": (32, 32, strich(ALLE, f, s)), "all-scroll": (32, 32, strich(ALLE, f, s) + f'<circle cx="32" cy="32" r="5" fill="{EIS}" stroke="{s}" stroke-width="2"/>'),
     "size_hor": (32, 32, flaeche(BREITE, f, s)), "size_ver": (32, 32, flaeche(BREITE, f, s, 90)),
     "size_bdiag": (32, 32, flaeche(BREITE, f, s, -45)), "size_fdiag": (32, 32, flaeche(BREITE, f, s, 45)),
     "col-resize": (32, 32, strich(SPALTE, f, s)), "row-resize": (32, 32, strich(SPALTE, f, s, 90)),
     "left_side": (10, 32, strich(SEITE, f, s)), "top_side": (32, 10, strich(SEITE, f, s, 90)), "right_side": (54, 32, strich(SEITE, f, s, 180)), "bottom_side": (32, 54, strich(SEITE, f, s, 270)),
     "top_left_corner": (10, 10, strich(ECKE, f, s)), "top_right_corner": (54, 10, strich(ECKE, f, s, 90)),
     "bottom_right_corner": (54, 54, strich(ECKE, f, s, 180)), "bottom_left_corner": (10, 54, strich(ECKE, f, s, 270)),
     "pencil": (10, 54, flaeche(STIFT, f, s)), "draft": (10, 54, flaeche(STIFT, f, s)), "color-picker": (10, 54, flaeche(PIPETTE, f, s)),
     "not-allowed": (32, 32, verboten),
     "help": (12, 7, pfeil + marke(f, s, "frage")), "copy": (12, 7, pfeil + marke(f, s, "plus")), "alias": (12, 7, pfeil + marke(f, s, "pfeil")),
     "context-menu": (12, 7, pfeil + marke(f, s, "menue")), "no-drop": (12, 7, pfeil + marke(f, s, "nein")), "dnd-no-drop": (12, 7, pfeil + marke(f, s, "nein")),
     "zoom-in": (26, 26, lupe(f, s, "+")), "zoom-out": (26, 26, lupe(f, s, "-")),
     "wait": (32, 32, [ring(f, s, w) for w in drehung]),
     "progress": (12, 7, [pfeil + ring(f, s, w, 48, 48, 12.5) for w in drehung]),
    }
    return a


def svg(inhalt, groesse=32):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="{groesse}" height="{groesse}">{inhalt}</svg>\n'


def verweise(vorhanden):
    """(Name, Datei) für jeden Namen aus verweise.txt, dessen Kette bei einem unserer Zeiger endet."""
    with open(os.path.join(HIER, "verweise.txt"), encoding="utf-8") as f:
        roh = dict(z.split() for z in f if z.strip())
    out = []
    for von in sorted(roh):
        nach, schritte = roh[von], 0
        while nach not in vorhanden and nach in roh and schritte < 5:
            nach, schritte = roh[nach], schritte + 1
        if nach in vorhanden and von not in vorhanden:
            out.append((von, nach))
    return out


def index(name, kommentar):
    return f"[Icon Theme]\nName={name}\nComment=MikOS: {kommentar}\nInherits=breeze_cursors\n"


def main():
    if len(sys.argv) == 3 and sys.argv[1] == "--bilder":
        for thema, (f, s, *_) in STILE.items():
            os.makedirs(os.path.join(sys.argv[2], thema), exist_ok=True)
            for name, (_, _, bild) in formen(f, s).items():
                with open(os.path.join(sys.argv[2], thema, name + ".svg"), "w", encoding="utf-8") as d:
                    d.write(svg(bild[0] if isinstance(bild, list) else bild, 64))
        return 0
    if len(sys.argv) != 2 or sys.argv[1].startswith("-"):
        print(__doc__.strip().split("\n\n")[1], file=sys.stderr)
        return 2
    for werkzeug in ("rsvg-convert", "xcursorgen"):
        if not shutil.which(werkzeug):
            print(f"Es fehlt das Programm {werkzeug}.", file=sys.stderr)
            return 1
    for thema, (f, s, name, kommentar) in STILE.items():
        ziel = os.path.join(sys.argv[1], thema, "cursors")
        os.makedirs(ziel, exist_ok=True)
        alle = formen(f, s)
        with tempfile.TemporaryDirectory() as arbeit:
            for zeiger, (x, y, bild) in alle.items():
                bilder = bild if isinstance(bild, list) else [bild]
                zeilen = []
                for nr, b in enumerate(bilder):
                    quelle = os.path.join(arbeit, f"{zeiger}-{nr}.svg")
                    with open(quelle, "w", encoding="utf-8") as d:
                        d.write(svg(b))
                    for g in GROESSEN:
                        px = round(g * 4 / 3)
                        png = os.path.join(arbeit, f"{zeiger}-{nr}-{g}.png")
                        subprocess.run(["rsvg-convert", "-w", str(px), "-h", str(px), quelle, "-o", png], check=True)
                        zeilen.append((g, f"{g} {round(x * px / 64)} {round(y * px / 64)} {png}" + (f" {TAKT}" if len(bilder) > 1 else "")))
                plan = os.path.join(arbeit, zeiger + ".cursor")
                with open(plan, "w", encoding="utf-8") as d:   # je Größe alle Bilder hintereinander
                    d.write("\n".join(z for _, z in sorted(zeilen, key=lambda t: t[0])) + "\n")
                subprocess.run(["xcursorgen", plan, os.path.join(ziel, zeiger)], check=True)
        for von, nach in verweise(alle):
            pfad = os.path.join(ziel, von)
            if os.path.lexists(pfad):
                os.remove(pfad)
            os.symlink(nach, pfad)
        with open(os.path.join(sys.argv[1], thema, "index.theme"), "w", encoding="utf-8") as d:
            d.write(index(name, kommentar))
        print(f"{thema}: {len(alle)} Zeiger, {len(verweise(alle))} Verweise")
    return 0


if __name__ == "__main__":
    sys.exit(main())
