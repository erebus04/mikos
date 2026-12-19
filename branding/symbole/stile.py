"""Weitere Icon-Themes von MikOS: dieselben Zeichen und Namen wie MikOS-Dark/-Light, aber andere Hüllen
(Ordner, Programm, Gerät, Blatt, Dialog) und Farben. Entwürfe vom 19.12.2026:

  * Nordlicht   – dunkle Flächen, leuchtende Kanten; Programme mit einem Lichtvorhang von Mint nach Violett
  * Alpenglühen – warm und hell; die Ordnerkante ist ein Grat, Programme sind runde Scheiben mit Gipfeln
  * Kontur      – Linie und leicht getönte Fläche; folgt Text- und Akzentfarbe des Farbschemas

Jeder Stil liefert dieselben Bausteine wie erzeugen.py: ordner, flaeche, app, helium, geraet, datei, meldung.
Embleme bleiben in allen Themes die von MikOS (kleine Signale, überall gleich gelernt).
"""
import math

from zeichen import TEILE, MEHR   # noqa: F401  (MEHR: Zeichen der Programme und Geräte aus der Ergänzung)

KOPF = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64">'
RUECKEN = "M5 16a5 5 0 0 1 5-5h12a5 5 0 0 1 4.4 2.6L30 20h24a5 5 0 0 1 5 5v24a5 5 0 0 1-5 5H10a5 5 0 0 1-5-5z"
BLATT = "M15 5h22l15 15v35a4 4 0 0 1-4 4H15a4 4 0 0 1-4-4V9a4 4 0 0 1 4-4z"
ECKE = "M37 5v11a4 4 0 0 0 4 4h11z"
KORB = "M14 22h36l-3.2 28.6A5 5 0 0 1 41.8 55H22.2a5 5 0 0 1-5-4.4z"
PAPIER = "M17 23l5-9 6 5 5-8 7 7 6-3 2 8z"
KACHEL = 'x="3" y="3" width="58" height="58" rx="15"'
WARN = "#BF616A"
# Teile der Dialoge (wie in erzeugen.meldung)
MELDUNG = {
 "info": [("p", "M32 28v16"), ("d", (32, 18, 4))],
 "frage": [("p", "M24 24a8 8 0 1 1 12 7c-3 2-4 4-4 7"), ("d", (32, 48, 4))],
 "fehler": [("p", "M22 22l20 20M42 22 22 42")],
 "gut": [("p", "M18 33l10 10 18-20")],
 "kennwort": [("p", "M19 30h26a3 3 0 0 1 3 3v13a3 3 0 0 1-3 3H19a3 3 0 0 1-3-3V33a3 3 0 0 1 3-3z"), ("p", "M24 30v-6a8 8 0 0 1 16 0v6")],
}


def front(y, rx=5):
    """Die Front eines Ordners, oben bei y (23 geschlossen, 29 offen)."""
    return f"M5 {y + 5}a5 5 0 0 1 5-5h44a5 5 0 0 1 5 5v{21 - (y - 23)}a5 5 0 0 1-5 5H10a5 5 0 0 1-5-5z"


def teile_von(kennung):
    return TEILE.get(kennung) or MEHR[kennung]


def zeichen(teile, p, s, breite, attr=lambda f, art: f'stroke="{f}"', fuell=lambda f: f'fill="{f}"'):
    """Die Linien eines Zeichens; attr/fuell erlauben Klassen des Farbschemas statt fester Farben (Kontur)."""
    out = []
    for art, d in teile:
        if art in ("d", "do", "wd"):
            x, y, r = d
            f = {"d": s, "do": p, "wd": WARN}[art]
            out.append(f'<circle cx="{x}" cy="{y}" r="{r}" {fuell(f)} stroke="none"' + (' opacity=".35"' if art == "do" else "") + "/>")
        elif art in ("fs", "fw", "fo"):
            f = WARN if art == "fw" else s
            out.append(f'<path d="{d}" {fuell(f)} stroke="none"' + (' opacity=".5"' if art == "fo" else "") + "/>")
        else:
            f = {"p": p, "s": s, "o": p, "w": WARN}[art]
            out.append(f'<path d="{d}" {attr(f, art)}' + (' opacity=".35"' if art == "o" else "") + "/>")
    return f'<g fill="none" stroke-width="{breite}" stroke-linecap="round" stroke-linejoin="round">' + "".join(out) + "</g>"


def an(teile, p, s, x, y, sc, breite, **kw):
    """Zeichen verkleinert auf sc, Mitte bei x, y."""
    return f'<g transform="translate({x - 32 * sc:.2f} {y - 32 * sc:.2f}) scale({sc})">{zeichen(teile, p, s, breite, **kw)}</g>'


def verlauf(kennung, stops, waagrecht=False, raum=None):
    """Linearer Verlauf; raum=(x1, y1, x2, y2) in Koordinaten des Symbols (nötig für Linien ohne Fläche)."""
    if raum:
        x1, y1, x2, y2 = raum
        kopf = f'<linearGradient id="{kennung}" gradientUnits="userSpaceOnUse" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">'
    else:
        kopf = f'<linearGradient id="{kennung}" x1="0" y1="0" x2="{1 if waagrecht else 0}" y2="{0 if waagrecht else 1}">'
    return kopf + "".join(f'<stop offset="{o}" stop-color="{c}"' + (f' stop-opacity="{a}"' if a != 1 else "") + "/>" for o, c, a in stops) + "</linearGradient>"


# ======================================================================================================
class Nordlicht:
    name, titel = "Nordlicht", "dunkle Flächen, leuchtende Kanten"
    # Gruppe: Licht vorn, Licht hinten
    LICHT = {"eis": ("#8FE3C4", "#6CB4EE"), "gruen": ("#B5E48C", "#8FE3C4"), "gelb": ("#F6D58E", "#F2A97E"),
             "rot": ("#F4978E", "#E58FB8"), "lila": ("#C9A8F0", "#8FA8F5"), "grau": ("#C3CCDB", "#8F9BB0")}
    RAND = "#4C566A"

    def ordner(self, kennung=None, farbe="eis", offen=False):
        a, b = self.LICHT[farbe]
        y = 29 if offen else 23
        defs = ("<defs>" + verlauf("f", [(0, "#343B48", 1), (1, "#252A33", 1)])
                + verlauf("k", [(0, a, 1), (1, b, 1)], raum=(9, 0, 55, 0))
                + verlauf("s", [(0, a, .38), (.6, a, 0)]) + "</defs>")
        kante = f"M9 {y + 1.2}h46"
        return (KOPF + defs + f'<path d="{RUECKEN}" fill="#1C2028" stroke="{self.RAND}" stroke-width="1.2"/>'
                + (f'<path d="M9 24h46v8H9z" fill="{a}" opacity=".22"/>' if offen else "")
                + f'<path d="{front(y)}" fill="url(#f)"/><path d="{front(y)}" fill="url(#s)"/>'
                f'<path d="{kante}" stroke="url(#k)" stroke-width="7" stroke-linecap="round" opacity=".3"/>'
                f'<path d="{kante}" stroke="url(#k)" stroke-width="2.8" stroke-linecap="round"/>'
                + (an(teile_von(kennung), a, b, 32, 40 + (y - 23) / 2, .34 if not offen else .3, 7) if kennung else "") + "</svg>")

    def flaeche(self, name):
        a, b = self.LICHT["eis"]
        defs = "<defs>" + verlauf("f", [(0, "#343B48", 1), (1, "#252A33", 1)]) + verlauf("k", [(0, a, 1), (1, b, 1)], raum=(6, 0, 58, 0)) + "</defs>"
        korb = (f'<path d="{KORB}" fill="url(#f)" stroke="{self.RAND}" stroke-width="1.2"/><rect x="9" y="14" width="46" height="8" rx="4" fill="url(#k)"/>'
                '<path d="M26 14v-2.5a2.5 2.5 0 0 1 2.5-2.5h7a2.5 2.5 0 0 1 2.5 2.5V14" fill="none" stroke="url(#k)" stroke-width="4"/>')
        koerper = {
         "papierkorb": korb + an(TEILE["start"], a, b, 32, 38.5, .3, 7),
         "papierkorb-voll": f'<path d="{PAPIER}" fill="#D8DEE9"/><path d="{KORB}" fill="url(#f)" stroke="{self.RAND}" stroke-width="1.2"/>' + an(TEILE["start"], a, b, 32, 38.5, .3, 7),
         "laufwerk": f'<rect x="6" y="18" width="52" height="30" rx="8" fill="url(#f)" stroke="{self.RAND}" stroke-width="1.2"/><path d="M8 38h48" stroke="url(#k)" stroke-width="2.6" stroke-linecap="round"/>'
                     f'<circle cx="47" cy="29" r="2.6" fill="{a}"/><path d="M15 29h14" stroke="#ECEFF4" stroke-opacity=".6" stroke-width="3" stroke-linecap="round"/>',
         "rechner": f'<path d="M24 55h16M32 44v11" stroke="{self.RAND}" stroke-width="5" stroke-linecap="round"/><rect x="6" y="9" width="52" height="36" rx="6" fill="#262B35" stroke="{self.RAND}" stroke-width="1.2"/>'
                    '<rect x="10" y="13" width="44" height="28" rx="3" fill="#11151C"/>' + self._strahlen(12.5, 51, 30, 13, 2.6) + an(TEILE["start"], "#FFFFFF", a, 32, 30, .28, 7),
        }[name]
        return KOPF + defs + koerper + "</svg>"

    def _strahlen(self, x0, x1, unten, hoehe, schritt):
        """Lichtvorhang: senkrechte Strahlen, unten hell, nach oben verblassend; links Mint, rechts Violett."""
        out, n = [], int((x1 - x0) / schritt) + 1
        for i in range(n):
            x = x0 + i * schritt
            u = unten - 3 + 3.2 * math.sin(x / 6.5)
            o = u - hoehe * (.7 + .3 * math.sin(x / 3.1 + 1))
            out.append(f'<path d="M{x:.1f} {o:.1f}V{u:.1f}" stroke="url(#{"v" if i < n * .55 else "w"})" stroke-width="{schritt * .82:.2f}" stroke-linecap="round"/>')
        return (f'<defs>{verlauf("v", [(0, "#8FE3C4", 0), (1, "#8FE3C4", 1)], raum=(0, unten - hoehe - 4, 0, unten))}'
                f'{verlauf("w", [(0, "#C39BF5", 0), (1, "#C39BF5", 1)], raum=(0, unten - hoehe - 4, 0, unten))}</defs>' + "".join(out))

    def _kachel(self):
        return f'<rect {KACHEL} fill="#11151C"/>' + self._strahlen(10.5, 54, 28, 16, 2.9)

    def app(self, kennung):
        return (KOPF + self._kachel() + an(teile_von(kennung), "#FFFFFF", "#8FE3C4", 32, 40, .44, 7)
                + f'<rect {KACHEL} fill="none" stroke="#8FE3C4" stroke-opacity=".45" stroke-width="1.3"/></svg>')

    def helium(self, he, zwei):
        return (KOPF + self._kachel() + '<g transform="translate(32 34) scale(.72) translate(-32 -32)">'
                f'<rect x="9" y="9" width="46" height="46" rx="10" fill="#11151C" fill-opacity=".6" stroke="#fff" stroke-opacity=".85" stroke-width="2"/><path d="{zwei}" fill="#fff"/><path d="{he}" fill="#fff"/></g>'
                f'<rect {KACHEL} fill="none" stroke="#8FE3C4" stroke-opacity=".45" stroke-width="1.3"/></svg>')

    def geraet(self, kennung):
        return (KOPF + "<defs>" + verlauf("k", [(0, "#8FE3C4", 1), (1, "#C39BF5", 1)], raum=(5, 0, 59, 0)) + "</defs>"
                '<rect x="5" y="11" width="54" height="46" rx="10" fill="url(#k)"/>'
                f'<rect x="5" y="7" width="54" height="46" rx="10" fill="#2E3440" stroke="{self.RAND}" stroke-width="1.2"/>'
                + an(teile_von(kennung), "#ECEFF4", "#8FE3C4", 32, 30, .52, 6.5) + "</svg>")

    def datei(self, farbe, teile):
        dunkel = farbe == "dunkel"
        ecke = self.LICHT["eis" if dunkel else farbe][0]
        papier, rand = ("#161A21", "#434C5E") if dunkel else ("#2B313C", "#4C566A")
        return (KOPF + f'<path d="{BLATT}" fill="{papier}" stroke="{rand}" stroke-width="1.4"/><path d="{ECKE}" fill="{ecke}"/>'
                + an(teile, "#ECEFF4", ecke, 31.8, 39.3, .37, 7) + "</svg>")

    def meldung(self, art):
        if art == "warnung":
            return (KOPF + '<path d="M32 12 56 52H8z" fill="#2E3440" stroke="#F6D58E" stroke-width="4.5" stroke-linejoin="round"/>'
                    '<path d="M32 12 56 52H8z" fill="none" stroke="#F6D58E" stroke-width="10" stroke-linejoin="round" opacity=".15"/>'
                    '<path d="M32 27v12" stroke="#F6D58E" stroke-width="5" stroke-linecap="round"/><circle cx="32" cy="46" r="3" fill="#F6D58E"/></svg>')
        farbe = {"info": "#6CB4EE", "frage": "#C9A8F0", "fehler": "#F4978E", "gut": "#8FE3C4", "kennwort": "#C3CCDB"}[art]
        return (KOPF + f'<circle cx="32" cy="32" r="27" fill="{farbe}" opacity=".15"/><circle cx="32" cy="32" r="24" fill="#232831" stroke="{farbe}" stroke-width="3"/>'
                + an(MELDUNG[art], farbe, farbe, 32, 32, .7, 6.5) + "</svg>")


# ======================================================================================================
class Alpengluehen:
    name, titel = "Alpenglühen", "warm, der Grat als Ordnerkante, runde Programme"
    # Gruppe: hinten, Front oben, Front unten, Zeichen
    FARBEN = {"eis": ("#6B4F8A", "#F8C79A", "#EC8E8E", "#5B3F78"), "gruen": ("#4F6B5C", "#D8E6C2", "#9DBF94", "#3D5747"),
              "gelb": ("#9A6B2F", "#FBE3A6", "#F0BE6A", "#6E4A1C"), "rot": ("#8E3B46", "#F7B39B", "#E27268", "#6E2C35"),
              "lila": ("#55477E", "#D9CBF2", "#A996D9", "#40336A"), "grau": ("#5A5C6B", "#E8E3DC", "#B9B3AA", "#45475A"),
              "himmel": ("#4D5F94", "#C9DDF6", "#93B4E6", "#33467A")}
    VIOLETT = "#5B3F78"
    BLAU = "himmel"   # folder-blue: Himmel statt Rosé

    @staticmethod
    def grat(dy=0):
        """Front mit zwei Gipfeln als Oberkante."""
        return (f"M7 {30.5 + dy} 17.5 {23.5 + dy} 25 {28.2 + dy} 38.5 {19.5 + dy} 57 {30.5 + dy}"
                f"V{49}a5 5 0 0 1-5 5H12a5 5 0 0 1-5-5z")

    def ordner(self, kennung=None, farbe="eis", offen=False):
        hinten, oben, unten, z = self.FARBEN[farbe]
        dy = 7 if offen else 0
        return (KOPF + "<defs>" + verlauf("f", [(0, oben, 1), (1, unten, 1)]) + "</defs>"
                f'<path d="{RUECKEN}" fill="{hinten}"/>'
                + ('<path d="M9 22h46v10H9z" fill="#FFF8F0" opacity=".9"/>' if offen else "")
                + f'<path d="{self.grat(dy)}" fill="url(#f)" stroke="url(#f)" stroke-width="3" stroke-linejoin="round"/>'
                + (an(teile_von(kennung), z, z, 32, 41.5 + dy / 2, .32 if not offen else .28, 7.5) if kennung else "") + "</svg>")

    def flaeche(self, name):
        hinten, oben, unten, z = self.FARBEN["eis"]
        defs = "<defs>" + verlauf("f", [(0, oben, 1), (1, unten, 1)]) + verlauf("h", [(0, "#FFD9A8", 1), (.6, "#F39C8F", 1), (1, "#B97BA8", 1)]) + "</defs>"
        korb = (f'<path d="{KORB}" fill="url(#f)" stroke="url(#f)" stroke-width="2" stroke-linejoin="round"/><rect x="9" y="14" width="46" height="8" rx="4" fill="{hinten}"/>'
                f'<path d="M26 14v-2.5a2.5 2.5 0 0 1 2.5-2.5h7a2.5 2.5 0 0 1 2.5 2.5V14" fill="none" stroke="{hinten}" stroke-width="4"/>')
        koerper = {
         "papierkorb": korb + an(TEILE["start"], z, z, 32, 38.5, .3, 7),
         "papierkorb-voll": f'<path d="{PAPIER}" fill="#FFF8F0" stroke="#E2CDBB" stroke-width="1"/><path d="{KORB}" fill="url(#f)" stroke="url(#f)" stroke-width="2" stroke-linejoin="round"/>' + an(TEILE["start"], z, z, 32, 38.5, .3, 7),
         "laufwerk": '<rect x="6" y="22" width="52" height="30" rx="10" fill="#C98A86"/><rect x="6" y="18" width="52" height="30" rx="10" fill="#F7E6D4"/>'
                     f'<circle cx="47" cy="33" r="2.6" fill="#E27268"/><path d="M15 33h14" stroke="{z}" stroke-opacity=".6" stroke-width="3" stroke-linecap="round"/>',
         "rechner": f'<path d="M24 55h16M32 44v11" stroke="{hinten}" stroke-width="5" stroke-linecap="round"/><rect x="6" y="9" width="52" height="36" rx="7" fill="{hinten}"/>'
                    '<rect x="10" y="13" width="44" height="28" rx="3" fill="url(#h)"/>'
                    f'<path d="M10 41V36l10-9 6 5 10-10 18 14v5z" fill="{self.VIOLETT}" opacity=".55"/>',
        }[name]
        return KOPF + defs + koerper + "</svg>"

    def _scheibe(self):
        r, dx = 29, math.sqrt(29 * 29 - 14 * 14)
        return ("<defs>" + verlauf("g", [(0, "#FFD9A8", 1), (.55, "#F39C8F", 1), (1, "#B97BA8", 1)]) + "</defs>"
                f'<circle cx="32" cy="32" r="{r}" fill="url(#g)"/>'
                f'<path d="M{32 - dx:.2f} 46 20 34 27 40 40 27 {32 + dx:.2f} 46A{r} {r} 0 0 1 {32 - dx:.2f} 46z" fill="{self.VIOLETT}" opacity=".55"/>')

    def app(self, kennung):
        return KOPF + self._scheibe() + an(teile_von(kennung), "#FFFFFF", "#FFF3DE", 31.5, 31, .52, 6.5) + "</svg>"

    def helium(self, he, zwei):
        return (KOPF + self._scheibe() + '<g transform="translate(32 32) scale(.66) translate(-32 -32)">'
                f'<rect x="9" y="9" width="46" height="46" rx="10" fill="{self.VIOLETT}" fill-opacity=".25" stroke="#fff" stroke-width="2.4"/><path d="{zwei}" fill="#fff"/><path d="{he}" fill="#fff"/></g></svg>')

    def geraet(self, kennung):
        return (KOPF + '<rect x="5" y="11" width="54" height="46" rx="14" fill="#C98A86"/><rect x="5" y="7" width="54" height="46" rx="14" fill="#F7E6D4"/>'
                + an(teile_von(kennung), self.VIOLETT, "#E07F80", 32, 30, .52, 6.5) + "</svg>")

    def datei(self, farbe, teile):
        if farbe == "dunkel":
            papier, rand, ecke, p, s = "#3A2E4A", "#5B3F78", "#F39C8F", "#F8E8DA", "#F39C8F"
        else:
            _, _, ecke, p = self.FARBEN[farbe]
            papier, rand, s = "#FCF4EC", "#E2CDBB", ecke
        return (KOPF + f'<path d="{BLATT}" fill="{papier}" stroke="{rand}" stroke-width="1.4"/><path d="{ECKE}" fill="{ecke}"/>'
                + an(teile, p, s, 31.8, 39.3, .37, 7) + "</svg>")

    def meldung(self, art):
        if art == "warnung":
            hinten, _, vorn, z = self.FARBEN["gelb"]
            return (KOPF + f'<g stroke-linejoin="round" stroke-width="8"><path d="M32 12 56 52H8z" fill="{hinten}" stroke="{hinten}" transform="translate(3 3)" opacity=".45"/>'
                    f'<path d="M32 12 56 52H8z" fill="{vorn}" stroke="{vorn}"/></g><path d="M32 26v13" stroke="{z}" stroke-width="5" stroke-linecap="round"/><circle cx="32" cy="46.5" r="3" fill="{z}"/></svg>')
        gruppe = {"info": "himmel", "frage": "lila", "fehler": "rot", "gut": "gruen", "kennwort": "grau"}[art]
        hinten, _, vorn, _ = self.FARBEN[gruppe]
        return (KOPF + f'<circle cx="35" cy="35" r="25" fill="{hinten}" opacity=".45"/><circle cx="32" cy="32" r="25" fill="{vorn}"/>'
                + an(MELDUNG[art], "#fff", "#fff", 32, 32, .7, 6.5) + "</svg>")


# ======================================================================================================
class Kontur:
    name, titel = "Kontur", "Linie, folgt Text- und Akzentfarbe des Farbschemas"
    # feste Farben der übrigen Ordnergruppen (Nord); "eis" ist die Akzentfarbe des Farbschemas
    FEST = {"gruen": "#A3BE8C", "gelb": "#EBCB8B", "rot": "#BF616A", "lila": "#B48EAD", "grau": "#8F9BB0", "himmel": "#5E81AC"}
    STRICH = 3.2
    BLAU = "himmel"          # folder-blue bleibt blau, auch wenn die Akzentfarbe eine andere ist
    JE_DARSTELLUNG = True    # die Ersatzfarben sind hell und dunkel verschieden

    def __init__(self, hell=False, akzent=None):
        self.hell, self.akzent = hell, akzent

    def kopf(self):
        text, akz = ("#2E3440", "#3F6FB5") if self.hell else ("#ECEFF4", "#6CB4EE")
        akz = self.akzent or akz
        return (KOPF + '<defs><style type="text/css" id="current-color-scheme">'
                f'.ColorScheme-Text {{ color: {text}; }} .ColorScheme-Highlight {{ color: {akz}; }} .ColorScheme-NegativeText {{ color: #BF616A; }} '
                '.ColorScheme-PositiveText { color: #8FB573; } .ColorScheme-NeutralText { color: #D9A441; }</style></defs>')

    @staticmethod
    def _f(farbe):
        """Farbe als Angabe für stroke: Klasse des Farbschemas oder feste Farbe."""
        return farbe if farbe.startswith("#") else None

    def strich(self, farbe, mehr=""):
        if farbe.startswith("#"):
            return f'stroke="{farbe}" {mehr}'
        return f'class="ColorScheme-{farbe}" style="stroke:currentColor" {mehr}'

    def flaeche_attr(self, farbe, deckung=1.0):
        d = f' fill-opacity="{deckung}"' if deckung != 1 else ""
        if farbe.startswith("#"):
            return f'fill="{farbe}"{d}'
        return f'class="ColorScheme-{farbe}" style="fill:currentColor"{d}'

    def form(self, d, linie, fuellung=None, deckung=.2, breite=None):
        """Eine Fläche mit Umriss: Umriss in `linie`, Fläche leicht getönt in `fuellung`."""
        breite = breite or self.STRICH
        out = ""
        if fuellung:
            out += f'<path d="{d}" {self.flaeche_attr(fuellung, deckung)}/>'
        return out + f'<path d="{d}" fill="none" {self.strich(linie)} stroke-width="{breite}" stroke-linejoin="round" stroke-linecap="round"/>'

    def an(self, teile, p, s, x, y, sc, breite):
        return an(teile, p, s, x, y, sc, breite,
                  attr=lambda f, art: self.strich(f), fuell=lambda f: self.flaeche_attr(f))

    def ordner(self, kennung=None, farbe="eis", offen=False):
        akz = "Highlight" if farbe == "eis" else self.FEST[farbe]
        y = 29 if offen else 23
        g = '<g transform="translate(32 33) scale(.92) translate(-32 -32)">'
        return (self.kopf() + g + self.form(RUECKEN, "Text")
                + self.form(front(y), akz, akz, .28)
                + "</g>" + (self.an(teile_von(kennung), "Text", akz, 32, 40.5 + (y - 23) / 2, .33 if not offen else .29, 7.5) if kennung else "") + "</svg>")

    def flaeche(self, name):
        korb = self.form(KORB, "Text", "Highlight", .18) + self.form("M10 18h44", "Highlight") + self.form("M26 17v-5h12v5", "Highlight")
        koerper = {
         "papierkorb": korb + self.form("M27 28v18M37 28v18", "Text", breite=2.6),
         "papierkorb-voll": self.form(PAPIER, "Text", "Text", .12, 2.2) + korb,
         "laufwerk": self.form("M14 18h36a8 8 0 0 1 8 8v14a8 8 0 0 1-8 8H14a8 8 0 0 1-8-8V26a8 8 0 0 1 8-8z", "Text", "Highlight", .14)
                     + self.form("M16 38h14", "Highlight") + f'<circle cx="47" cy="38" r="2.8" {self.flaeche_attr("Highlight")}/>',
         "rechner": self.form("M12 9h40a6 6 0 0 1 6 6v24a6 6 0 0 1-6 6H12a6 6 0 0 1-6-6V15a6 6 0 0 1 6-6z", "Text", "Highlight", .14)
                    + self.form("M24 55h16M32 45v10", "Text") + self.an(TEILE["start"], "Text", "Highlight", 32, 27, .34, 7),
        }[name]
        return self.kopf() + koerper + "</svg>"

    def app(self, kennung):
        return (self.kopf() + self.form("M19 5h26a14 14 0 0 1 14 14v26a14 14 0 0 1-14 14H19A14 14 0 0 1 5 45V19A14 14 0 0 1 19 5z", "Text", "Highlight", .14)
                + self.an(teile_von(kennung), "Text", "Highlight", 32, 32, .6, 5.6) + "</svg>")

    def helium(self, he, zwei):
        return (self.kopf() + self.form("M19 5h26a14 14 0 0 1 14 14v26a14 14 0 0 1-14 14H19A14 14 0 0 1 5 45V19A14 14 0 0 1 19 5z", "Text", "Highlight", .14)
                + f'<g transform="translate(32 32) scale(.8) translate(-32 -32)"><path d="{zwei}" {self.flaeche_attr("Highlight")}/><path d="{he}" {self.flaeche_attr("Text")}/></g></svg>')

    def geraet(self, kennung):
        return (self.kopf() + self.form("M16 9h32a10 10 0 0 1 10 10v24a10 10 0 0 1-10 10H16A10 10 0 0 1 6 43V19A10 10 0 0 1 16 9z", "Text")
                + self.form("M14 47h36", "Highlight") + self.an(teile_von(kennung), "Text", "Highlight", 32, 28, .5, 6) + "</svg>")

    def datei(self, farbe, teile):
        ecke = "Highlight" if farbe in ("eis", "dunkel") else self.FEST[farbe]
        papier = self.form(BLATT, "Text", "Text", .14) if farbe == "dunkel" else self.form(BLATT, "Text")
        return (self.kopf() + papier + f'<path d="{ECKE}" {self.flaeche_attr(ecke)}/>'
                + self.an(teile, "Text", ecke, 31.8, 39.3, .37, 7) + "</svg>")

    def meldung(self, art):
        if art == "warnung":
            return (self.kopf() + self.form("M32 12 56 52H8z", "NeutralText", "NeutralText", .2, 4)
                    + self.form("M32 27v12", "NeutralText", breite=5) + f'<circle cx="32" cy="46" r="3" {self.flaeche_attr("NeutralText")}/></svg>')
        farbe = {"info": "Highlight", "frage": "#B48EAD", "fehler": "NegativeText", "gut": "PositiveText", "kennwort": "Text"}[art]
        return (self.kopf() + self.form("M32 7a25 25 0 1 0 0 50a25 25 0 1 0 0-50z", farbe, farbe, .2, 3.6)
                + self.an(MELDUNG[art], farbe, farbe, 32, 32, .68, 6.5) + "</svg>")


STILE = {"Nordlicht": Nordlicht, "Alpengluehen": Alpengluehen, "Kontur": Kontur}
