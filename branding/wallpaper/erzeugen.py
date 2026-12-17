#!/usr/bin/env python3
"""Zeichnet die Wallpaper von MikOS, die seit dem 17.12.2026 dazugekommen sind (in diesen Ordner):

  MikOS-Gipfel-Tag-und-Nacht   das Gipfel-Motiv in hell; in der dunklen Darstellung das bisherige (Plasma wechselt
                               selbst: contents/images für hell, contents/images_dark für dunkel)
  MikOS-Nordlicht              Polarlicht hinter den Gipfeln, Sterne
  MikOS-Grat                   Bergketten in der blauen Stunde, mit Mond
  MikOS-Hoehenlinien           Karte mit Höhenlinien, das Logo als Gipfelzeichen; hell und dunkel

Das bisherige Wallpaper (Ordner MikOS, „MikOS Gipfel“) bleibt, wie es ist; dieses Skript liest es nur.

Aufruf:  python3 branding/wallpaper/erzeugen.py            schreibt alle Bilder neu
         python3 branding/wallpaper/erzeugen.py --pruefen  prüft nur, ob Ordner und Größen vollständig sind

Die Bilder liegen im Repo; das Skript ist ihre Quelle und zeichnet bei jedem Lauf dieselben (feste Startwerte).
Es braucht cairocffi, numpy, contourpy und Pillow – deshalb läuft es nicht im Paketbau, sondern von Hand, wenn
sich ein Motiv ändert. Farben und Formen sind die des MikOS-Designs (docs/VORGABEN.md): die Flanke des Logos,
Eisblau #6CB4EE, MikOS-Blau #3F6FB5, Fensterfarbe #242932. Eigene Arbeit von MikOS, CC-BY-SA-4.0.
"""
import json
import math
import os
import sys

HIER = os.path.dirname(os.path.abspath(__file__))
GROESSEN = [(3840, 2160), (3440, 1440), (5120, 1440)]     # wie beim bisherigen Wallpaper
H = 900                       # gezeichnet wird in einer Höhe von 900 Einheiten; die Breite folgt dem Format
STEIGUNG = 136 / 64           # die Flanke des MikOS-Logos
# Lage der vier Gipfel wie im bisherigen Wallpaper: Abstand von der Mitte, Höhe der Spitze, Strichbreite
GIPFEL = [(-325, 550, 50), (-94, 388, 50), (119, 388, 50), (348, 500, 50)]

PAKETE = {
    "MikOS-Gipfel-Tag-und-Nacht": ("MikOS Gipfel (hell und dunkel)", "gipfel_hell", "bestand"),
    "MikOS-Nordlicht": ("MikOS Nordlicht", "nordlicht", None),
    "MikOS-Grat": ("MikOS Grat", "grat", None),
    "MikOS-Hoehenlinien": ("MikOS Höhenlinien", "hoehenlinien_hell", "hoehenlinien"),
}


def farbe(h, a=1.0):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)) + (a,)


class Blatt:
    """Eine Zeichenfläche in Pixeln; gezeichnet wird in Einheiten (Höhe 900, Mitte bei x = 0)."""

    def __init__(self, breite, hoehe):
        import cairocffi as cairo
        self.cairo = cairo
        self.px = (breite, hoehe)
        self.k = hoehe / H
        self.w = breite / self.k              # Breite in Einheiten
        self.s = cairo.ImageSurface(cairo.FORMAT_ARGB32, breite, hoehe)
        self.c = cairo.Context(self.s)
        self.c.scale(self.k, self.k)
        self.c.translate(self.w / 2, 0)       # x = 0 ist die Mitte

    @property
    def links(self):
        return -self.w / 2

    def verlauf(self, stufen):
        g = self.cairo.LinearGradient(0, 0, 0, H)
        for pos, f in stufen:
            g.add_color_stop_rgba(pos, *farbe(f))
        self.c.set_source(g)
        self.c.paint()

    def gipfel(self, x, spitze, breite, quelle, unten=H + 80):
        """Eine Flanke hoch, eine hinunter – die Form des Logos, mit runden Enden."""
        c, dx = self.c, (unten - spitze) / STEIGUNG
        c.set_line_width(breite)
        c.set_line_cap(self.cairo.LINE_CAP_ROUND)
        c.set_line_join(self.cairo.LINE_JOIN_ROUND)
        c.move_to(x - dx, unten)
        c.line_to(x, spitze)
        c.line_to(x + dx, unten)
        c.set_source_rgba(*quelle)
        c.stroke()

    def als_bild(self):
        import numpy as np
        from PIL import Image
        a = np.frombuffer(self.s.get_data(), np.uint8).reshape(self.px[1], self.px[0], 4)
        return Image.fromarray(a[:, :, [2, 1, 0]].copy(), "RGB")


def gipfel_hell(b):
    b.verlauf([(0, "#F7FAFD"), (0.55, "#E9EFF7"), (1, "#D3DFEF")])
    for (x, y, breite), (f, a) in zip(GIPFEL, [("#3F6FB5", .20), ("#6CB4EE", .42), ("#3F6FB5", .34), ("#3F6FB5", .16)]):
        b.gipfel(x, y, breite, farbe(f, a))
    return b.als_bild()


def nordlicht(b):
    import numpy as np
    from PIL import Image, ImageFilter
    cairo, c = b.cairo, b.c
    b.verlauf([(0, "#0D1118"), (0.6, "#141C28"), (1, "#1F2B3B")])
    rng = np.random.default_rng(7)
    # Sterne: über die größte Breite gestreut, damit jedes Format denselben Himmel zeigt
    for _ in range(620):
        x, y = rng.uniform(-1700, 1700), rng.uniform(0, H * 0.75)
        r = rng.choice([0.7, 0.9, 1.2, 1.7], p=[0.5, 0.3, 0.15, 0.05])
        a = rng.uniform(0.15, 0.7) * (1 - y / (H * 0.75) * 0.7)
        c.arc(x, y, r, 0, 2 * math.pi)
        c.set_source_rgba(0.86, 0.91, 0.98, a)
        c.fill()
    grund = b.als_bild()
    # Bänder auf eigener Fläche: viele senkrechte Streifen, unten hell, nach oben auslaufend; danach weichgezeichnet
    licht = Blatt(*b.px)
    lc = licht.c
    lc.set_operator(cairo.OPERATOR_OVER)
    baender = [("#7FE0C4", 430, 70, 0.0042, 0.3, 300, .55), ("#6CB4EE", 360, 55, 0.0031, 2.1, 260, .45),
               ("#B79AE0", 300, 40, 0.0056, 4.0, 200, .22)]
    schritt = 2
    for f, y0, amp, k, ph, hoehe, a in baender:
        r, g, bl, _ = farbe(f)
        x = b.links
        while x < -b.links:
            u = x + 800                        # dieselbe Wellenlage wie im Entwurf (dort lief x von 0 bis 1600)
            y = y0 + amp * math.sin(k * u + ph) + amp * 0.45 * math.sin(k * 2.7 * u + ph * 1.7)
            h = hoehe * (0.55 + 0.45 * math.sin(k * 5.1 * u + ph) ** 2)
            staerke = a * (0.45 + 0.55 * math.sin(k * 1.9 * u + ph * 0.6) ** 2)
            gr = cairo.LinearGradient(0, y, 0, y - h)
            gr.add_color_stop_rgba(0, r, g, bl, staerke)
            gr.add_color_stop_rgba(0.25, r, g, bl, staerke * 0.55)
            gr.add_color_stop_rgba(1, r, g, bl, 0)
            lc.set_source(gr)
            lc.rectangle(x, y - h, schritt + 0.5, h)
            lc.fill()
            x += schritt
    # Weichzeichnen in der Form, in der cairo speichert (Farbe schon mit der Deckkraft verrechnet – so entstehen
    # keine dunklen Ränder), erst danach für Pillow entrechnen.
    a = np.frombuffer(licht.s.get_data(), np.uint8).reshape(b.px[1], b.px[0], 4)
    weich = Image.fromarray(a.copy(), "RGBA").filter(ImageFilter.GaussianBlur(14 * b.k))
    bild = grund.convert("RGBA")
    bild.alpha_composite(_entrechnet(np.array(weich)))
    # Gipfel als dunkle Schatten davor
    vorn = Blatt(*b.px)
    for (x, y, breite), (f, al) in zip(GIPFEL, [("#0E131B", .80), ("#111824", .88), ("#0E131B", .88), ("#111824", .78)]):
        vorn.gipfel(x, y + 70, breite, farbe(f, al))
    a = np.frombuffer(vorn.s.get_data(), np.uint8).reshape(b.px[1], b.px[0], 4)
    bild.alpha_composite(_entrechnet(a))
    return bild.convert("RGB")


def _entrechnet(a):
    """cairo speichert Farben schon mit der Deckkraft verrechnet; Pillow erwartet sie unverrechnet."""
    import numpy as np
    from PIL import Image
    rgb = a[:, :, [2, 1, 0]].astype(np.float32)
    alpha = a[:, :, 3:4].astype(np.float32)
    rgb = np.where(alpha > 0, rgb * 255.0 / np.maximum(alpha, 1), 0)
    return Image.fromarray(np.concatenate([np.clip(rgb, 0, 255), alpha], axis=2).astype(np.uint8), "RGBA")


def grat(b):
    import numpy as np
    c, cairo = b.c, b.cairo
    b.verlauf([(0, "#161C27"), (0.45, "#24324A"), (0.72, "#46618B"), (1, "#6F8DB8")])
    rng = np.random.default_rng(3)
    c.arc(380, 215, 46, 0, 2 * math.pi)                      # Mond
    c.set_source_rgba(0.93, 0.95, 0.99, 0.92)
    c.fill()
    schichten = [(545, 150, "#5C7AA6"), (610, 170, "#45618C"), (680, 185, "#33486B"), (755, 180, "#232F45"), (835, 150, "#171D29")]
    welt = 3200                                               # Breite des breitesten Formats; schmalere zeigen die Mitte
    for i, (grund, amp, f) in enumerate(schichten):
        # Bergkette durch wiederholtes Teilen: jede Mitte wird um einen kleiner werdenden Betrag versetzt.
        # Begonnen wird mit drei Punkten, damit die Mitte des Bildes (die jedes Format zeigt) Gestalt hat.
        y = np.array([rng.uniform(0.3, 0.7), rng.uniform(0.3, 0.7), rng.uniform(0.3, 0.7)])
        hub = 0.62
        for _ in range(9):
            mitte = (y[:-1] + y[1:]) / 2 + rng.uniform(-hub, hub, len(y) - 1)
            neu = np.empty(len(y) * 2 - 1)
            neu[0::2], neu[1::2] = y, mitte
            y, hub = neu, hub * 0.56
        y = (y - y.min()) / (y.max() - y.min())
        x = np.linspace(-welt / 2, welt / 2, len(y))
        y = grund - amp * y + amp * 0.5
        c.move_to(-welt / 2, H + 5)
        for xx, yy in zip(x, y):
            c.line_to(xx, yy)
        c.line_to(welt / 2, H + 5)
        c.close_path()
        c.set_source_rgba(*farbe(f))
        c.fill()
        if i < 4:                                             # Dunst zwischen den Schichten
            gr = cairo.LinearGradient(0, grund - amp, 0, grund + 140)
            r, g, bl, _ = farbe("#7E9CC4")
            gr.add_color_stop_rgba(0, r, g, bl, 0)
            gr.add_color_stop_rgba(1, r, g, bl, 0.10)
            c.set_source(gr)
            c.rectangle(-welt / 2, grund - amp, welt, amp + 140)
            c.fill()
    return b.als_bild()


def _hoehenlinien(b, hell):
    import numpy as np
    from contourpy import contour_generator
    c, cairo = b.c, b.cairo
    if hell:
        b.verlauf([(0, "#F8FAFC"), (1, "#E6ECF4")])
        linie, stark, a_fein, a_stark = "#3F6FB5", "#3F6FB5", 0.20, 0.42
    else:
        b.verlauf([(0, "#1B1F27"), (1, "#242932")])
        linie, stark, a_fein, a_stark = "#6CB4EE", "#8CC6F4", 0.26, 0.55
    n = 4
    welt = 3200
    gx, gy = np.meshgrid(np.linspace(-welt / 2, welt / 2, welt // n), np.linspace(0, H, H // n))
    z = np.zeros_like(gx)
    # Berge: Ort (von der Mitte aus), Ausdehnung, Höhe. Die mittleren sechs sind die des Entwurfs; weiter außen
    # liegen die, die nur die breiten Formate zeigen.
    berge = [(330, 330, 300, 210, 1.00), (-40, 520, 260, 300, 0.78), (580, 640, 230, 190, 0.55), (-500, 250, 330, 230, 0.50),
             (-380, 760, 300, 180, 0.42), (180, 820, 240, 160, 0.35),
             (-1050, 560, 320, 260, 0.72), (-1420, 240, 280, 200, 0.45), (1050, 300, 300, 240, 0.62), (1400, 700, 300, 220, 0.50),
             (-900, 860, 260, 150, 0.30), (880, 880, 240, 140, 0.28)]
    for bx, by, sx, sy, hh in berge:
        z += hh * np.exp(-(((gx - bx) / sx) ** 2 + ((gy - by) / sy) ** 2))
    z += 0.035 * np.sin((gx + 800) * 0.011) * np.cos(gy * 0.013)
    gen = contour_generator(gx, gy, z)
    c.set_line_cap(cairo.LINE_CAP_ROUND)
    c.set_line_join(cairo.LINE_JOIN_ROUND)
    for i, st in enumerate(np.linspace(0.06, 1.02, 25)):
        haupt = i % 5 == 0
        c.set_line_width(2.6 if haupt else 1.3)
        c.set_source_rgba(*farbe(stark if haupt else linie, a_stark if haupt else a_fein))
        for zug in gen.lines(st):
            c.move_to(*zug[0])
            for p in zug[1:]:
                c.line_to(*p)
            c.stroke()
    # Gipfelzeichen auf dem höchsten Punkt: das kleine Logo
    c.set_line_width(5)
    for dx, f in ((-9, "#6CB4EE" if not hell else "#3F6FB5"), (9, "#3F6FB5" if not hell else "#6CB4EE")):
        c.move_to(330 + dx - 13, 330 + 12)
        c.line_to(330 + dx, 330 - 16)
        c.line_to(330 + dx + 13, 330 + 12)
        c.set_source_rgba(*farbe(f, 0.95))
        c.stroke()
    return b.als_bild()


def hoehenlinien(b):
    return _hoehenlinien(b, False)


def hoehenlinien_hell(b):
    return _hoehenlinien(b, True)


def bestand(b):
    """Das bisherige Wallpaper in dieser Größe, unverändert."""
    from PIL import Image
    return Image.open(os.path.join(HIER, "MikOS", "contents", "images", f"{b.px[0]}x{b.px[1]}.png")).convert("RGB")


def pruefen():
    fehler = []
    for ordner, (name, _, dunkel) in PAKETE.items():
        meta = os.path.join(HIER, ordner, "metadata.json")
        try:
            with open(meta, encoding="utf-8") as f:
                if json.load(f)["KPlugin"]["Name"] != name:
                    fehler.append(f"{meta}: anderer Name")
        except (OSError, KeyError, ValueError):
            fehler.append(f"{meta}: fehlt oder ist nicht lesbar")
        for teil in ["images"] + (["images_dark"] if dunkel else []):
            for w, h in GROESSEN:
                datei = os.path.join(HIER, ordner, "contents", teil, f"{w}x{h}.png")
                try:
                    with open(datei, "rb") as f:
                        kopf = f.read(24)
                    if kopf[:8] != b"\x89PNG\r\n\x1a\n" or (int.from_bytes(kopf[16:20], "big"), int.from_bytes(kopf[20:24], "big")) != (w, h):
                        fehler.append(f"{datei}: kein PNG in {w}x{h}")
                except OSError:
                    fehler.append(f"{datei}: fehlt")
    for zeile in fehler:
        print(zeile, file=sys.stderr)
    print(f"{len(PAKETE)} Wallpaper geprüft, {len(fehler)} Fehler.")
    return 1 if fehler else 0


def schreiben():
    motive = globals()
    for ordner, (name, hell, dunkel) in PAKETE.items():
        ziel = os.path.join(HIER, ordner)
        os.makedirs(os.path.join(ziel, "contents", "images"), exist_ok=True)
        with open(os.path.join(ziel, "metadata.json"), "w", encoding="utf-8") as f:
            json.dump({"KPlugin": {"Authors": [{"Name": "MikOS"}], "Id": ordner, "License": "CC-BY-SA-4.0", "Name": name}}, f, ensure_ascii=False, indent=4)
            f.write("\n")
        for teil, motiv in (("images", hell), ("images_dark", dunkel)):
            if motiv is None:
                continue
            os.makedirs(os.path.join(ziel, "contents", teil), exist_ok=True)
            for w, h in GROESSEN:
                bild = motive[motiv](Blatt(w, h))
                datei = os.path.join(ziel, "contents", teil, f"{w}x{h}.png")
                bild.save(datei, compress_level=9)
                print(f"{ordner}/contents/{teil}/{w}x{h}.png  {os.path.getsize(datei) // 1024} KiB")


if __name__ == "__main__":
    sys.exit(pruefen() if "--pruefen" in sys.argv[1:] else schreiben())
