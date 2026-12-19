#!/usr/bin/env python3
"""Erzeugt das Symbol-Thema von MikOS.

    erzeugen.py ZIEL        legt ZIEL/MikOS-Dark und ZIEL/MikOS-Light an, dazu je Dark/Light
                            MikOS-Nordlicht, MikOS-Alpengluehen und MikOS-Kontur (stile.py)
    erzeugen.py --liste     nennt die Symbole und ihre Namen, ohne etwas zu schreiben
    erzeugen.py --abdeckung zeigt, wie viele der Namen von Breeze das Thema selbst mitbringt

Alle Symbole entstehen aus einer Geometrie im Raster 64x64 (zeichen.py): eine Hauptform und eine zweite
Form, wie die zwei Gipfel im Logo. Daraus werden

  * Ordner, Orte und Geräte im Stil "Papierschnitt": hinten Tiefblau, vorn Eisblau, das Zeichen auf der Front;
  * Programme im Stil "Eis": Kachel im Blauverlauf, die zwei Gipfel im Grund, das Zeichen in Weiss;
  * Dateitypen als Blatt mit farbiger Ecke, Embleme als Scheibe, Dialoge als Scheibe und Gipfel;
  * Zustände der Leiste, Aktionen und die Bereiche der Einstellungen als einfarbige Linie, die dem
    Farbschema von Plasma folgt (im dunklen wie im hellen Thema lesbar).

Unter welchen Namen sie liegen, steht in namen.py. Was MikOS nicht selbst zeichnet, erbt das Thema von
Breeze (Paket breeze-icons). Entwürfe und Entscheidungen: docs/SYMBOLE.md. Braucht nur Python 3.
Eigene Arbeit von MikOS, GPL-3.0-or-later. Die Buchstaben im Helium-Symbol sind Umrisse aus der
Schrift Inter (SIL Open Font License 1.1).
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from zeichen import TEILE, THEMEN, MEHR, DATEIEN, EMBLEME   # noqa: E402
import namen as N                                           # noqa: E402
from ergaenzung import ERGAENZUNG                           # noqa: E402
from ergaenzung2 import ERGAENZUNG2                         # noqa: E402
from stile import Nordlicht, Alpengluehen, Kontur            # noqa: E402

# Namen, die die Ergänzung vom 16.12.2026 selbst zeichnet: Die älteren Listen (namen.py, ORDNER, PROGRAMME) geben
# sie ab, damit jedes Thema sein eigenes Zeichen hat und kein Name doppelt vergeben ist.
NEU = {n for *_, namen in ERGAENZUNG + ERGAENZUNG2 for n in namen}
for _gruppe, _kennung, _titel, _stil, _teile, _namen in ERGAENZUNG:
    MEHR["e-" + _kennung] = _teile
    TEILE["e-" + _kennung] = _teile

HIER = os.path.dirname(os.path.abspath(__file__))

FARBEN = {  # Rueckseite, Front oben, Front unten, Zeichen
 "eis":   ("#3F6FB5", "#8CCAF8", "#5BA6E8", "#2D5A9E"),
 "gruen": ("#6F8F5C", "#B5CFA0", "#93B37C", "#4F6B40"),
 "gelb":  ("#C29A4A", "#F3D9A0", "#E6C078", "#8A6A26"),
 "rot":   ("#9A4650", "#D4838B", "#BF616A", "#6E2C35"),
 "lila":  ("#876582", "#C7A6C2", "#B48EAD", "#5E4259"),
 "grau":  ("#4C566A", "#9AA6BC", "#7B88A1", "#353D4C"),
}
WARN = "#BF616A"
KOPF = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64">'


def zeichen(teile, farbe_p, farbe_s, breite):
    """Die Linien eines Zeichens in festen Farben (für die farbigen Symbole)."""
    out = []
    for art, d in teile:
        if art in ("d", "do", "wd"):
            x, y, r = d
            farbe = {"d": farbe_s, "do": farbe_p, "wd": WARN}[art]
            out.append(f'<circle cx="{x}" cy="{y}" r="{r}" fill="{farbe}"' + (' opacity=".35"' if art == "do" else "") + "/>")
        elif art in ("fs", "fw", "fo"):
            out.append(f'<path d="{d}" fill="{WARN if art == "fw" else farbe_s}" stroke="none"' + (' opacity=".5"' if art == "fo" else "") + "/>")
        else:
            farbe = {"p": farbe_p, "s": farbe_s, "o": farbe_p, "w": WARN}[art]
            out.append(f'<path d="{d}" stroke="{farbe}"' + (' opacity=".35"' if art == "o" else "") + "/>")
    return f'<g fill="none" stroke-width="{breite}" stroke-linecap="round" stroke-linejoin="round">' + "".join(out) + "</g>"


def linie(teile, hell=False, breite=5.2):
    """Einfarbige Linie für Leiste, Menüs und Werkzeugleisten. Die Farben kommen aus dem Farbschema von Plasma:
    KDE ersetzt das Stylesheet mit der Kennung current-color-scheme (FollowsColorScheme im Thema); wer das nicht
    kann (GTK), sieht die hier eingetragenen Farben des dunklen oder hellen Themas. GTK färbt Symbole mit
    -symbolic im Namen selbst um und füllt dabei jede Form ("fill ... !important"); damit aus den Linien keine
    Flächen werden, verbietet jede Linie die Füllung ebenso nachdrücklich. Qt liest diese Angabe nicht und nimmt
    die Füllung vom umgebenden Rahmen (keine) – beides geprüft am 15.12.2026 mit Qt 6 und librsvg."""
    text, akzent = ("#2E3440", "#3F6FB5") if hell else ("#ECEFF4", "#6CB4EE")
    return (KOPF + '<defs><style type="text/css" id="current-color-scheme">'
            f'.ColorScheme-Text {{ color: {text}; }} .ColorScheme-Highlight {{ color: {akzent}; }} .ColorScheme-NegativeText {{ color: {WARN}; }}</style></defs>'
            f'<g fill="none" stroke-width="{breite}" stroke-linecap="round" stroke-linejoin="round">' + linien_teile(teile, breite) + "</g></svg>")


def linien_teile(teile, breite):
    """Die Elemente einer Linie. ("T", (x, y, s, teile)): Teile verkleinert auf s an die Stelle x, y (etwa das
    Zeichen auf einem Ordner); die Linie bleibt dabei so kräftig wie sie ist."""
    out = []
    for art, d in teile:
        if art == "T":
            x, y, s, innen = d
            out.append(f'<g transform="translate({x - 32 * s:.2f} {y - 32 * s:.2f}) scale({s})" stroke-width="{breite / s * .8:.2f}">{linien_teile(innen, breite)}</g>')
            continue
        klasse = {"p": "Text", "o": "Text", "do": "Text", "dt": "Text", "s": "Highlight", "d": "Highlight", "fs": "Highlight", "fo": "Highlight"}.get(art, "NegativeText")
        blass = ' opacity=".35"' if art in ("o", "do") else (' opacity=".5"' if art == "fo" else "")
        if art in ("d", "do", "dt", "wd"):
            x, y, r = d
            out.append(f'<circle cx="{x}" cy="{y}" r="{r}" class="ColorScheme-{klasse}" style="fill:currentColor;stroke:none"{blass}/>')
        elif art in ("fs", "fw", "fo"):
            out.append(f'<path d="{d}" class="ColorScheme-{klasse}" style="fill:currentColor;stroke:none"{blass}/>')
        else:
            out.append(f'<path d="{d}" class="ColorScheme-{klasse}" style="stroke:currentColor;fill:none !important"{blass}/>')
    return "".join(out)


def marke(kennung, farbe, cx=32, cy=38.5, s=.34, breite=7):
    """Ein Zeichen klein und einfarbig, etwa auf der Front eines Ordners."""
    return f'<g transform="translate({cx - 32 * s:.2f} {cy - 32 * s:.2f}) scale({s})" opacity=".9">{zeichen(TEILE[kennung], farbe, farbe, breite)}</g>'


def ordner(kennung=None, farbe="eis", offen=False):
    """Ordner im Papierschnitt. Die Lasche faellt im Winkel des Gipfels ab; offen: die Front ist heruntergeklappt."""
    hinten, oben, unten, z = FARBEN[farbe]
    y = 29 if offen else 23
    return (KOPF + f'<defs><linearGradient id="f" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{oben}"/><stop offset="1" stop-color="{unten}"/></linearGradient></defs>'
            f'<path d="M5 16a5 5 0 0 1 5-5h12a5 5 0 0 1 4.4 2.6L30 20h24a5 5 0 0 1 5 5v24a5 5 0 0 1-5 5H10a5 5 0 0 1-5-5z" fill="{hinten}"/>'
            + ('<path d="M9 24h46v8H9z" fill="#fff" fill-opacity=".8"/>' if offen else "")
            + f'<path d="M5 {y + 5}a5 5 0 0 1 5-5h44a5 5 0 0 1 5 5v{21 - (y - 23)}a5 5 0 0 1-5 5H10a5 5 0 0 1-5-5z" fill="url(#f)"/>'
            f'<path d="M10 {y + .6}h44" stroke="#fff" stroke-opacity=".35" stroke-width="1.2" stroke-linecap="round"/>'
            + (marke(kennung, z, cy=38.5 + (y - 23) / 2, s=.34 if not offen else .3) if kennung else "") + "</svg>")


def flaeche(name):
    """Orte und Geraete, die kein Ordner sind."""
    grad = '<defs><linearGradient id="f" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8CCAF8"/><stop offset="1" stop-color="#5BA6E8"/></linearGradient></defs>'
    korb = '<path d="M14 22h36l-3.2 28.6A5 5 0 0 1 41.8 55H22.2a5 5 0 0 1-5-4.4z" fill="url(#f)"/><rect x="9" y="14" width="46" height="8" rx="4" fill="#3F6FB5"/><path d="M26 14v-2.5a2.5 2.5 0 0 1 2.5-2.5h7a2.5 2.5 0 0 1 2.5 2.5V14" fill="none" stroke="#3F6FB5" stroke-width="4"/>'
    koerper = {
     "papierkorb": korb + marke("start", "#2D5A9E", 32, 38.5, .3),
     # voll: zerknuelltes Papier schaut unter dem schraeg aufliegenden Deckel hervor
     "papierkorb-voll": '<path d="M17 23l5-9 6 5 5-8 7 7 6-3 2 8z" fill="#E8EEF6"/><path d="M14 22h36l-3.2 28.6A5 5 0 0 1 41.8 55H22.2a5 5 0 0 1-5-4.4z" fill="url(#f)"/>' + marke("start", "#2D5A9E", 32, 38.5, .3),
     "laufwerk": '<rect x="6" y="18" width="52" height="30" rx="8" fill="url(#f)"/><path d="M6 36h52v4a8 8 0 0 1-8 8H14a8 8 0 0 1-8-8z" fill="#3F6FB5"/><circle cx="47" cy="42" r="2.4" fill="#fff"/><path d="M15 42h14" stroke="#fff" stroke-opacity=".7" stroke-width="3" stroke-linecap="round"/>',
     "rechner": '<path d="M24 55h16M32 44v11" stroke="#3F6FB5" stroke-width="5" stroke-linecap="round"/><rect x="6" y="9" width="52" height="36" rx="6" fill="#3F6FB5"/><rect x="10" y="13" width="44" height="28" rx="3" fill="url(#f)"/>' + marke("start", "#2D5A9E", 32, 27, .3),
    }[name]
    return KOPF + grad + koerper + "</svg>"


def _kachel_umriss(x=3.0, y=3.0, seite=58.0, r=15.0, teile=24):
    """Die abgerundete Kachel als Vieleck (im Uhrzeigersinn, y nach unten), jede Ecke in `teile` Stücken.
    Die Punkte liegen auf dem Umriss, das Vieleck also nirgends außerhalb der Kachel."""
    import math
    punkte = []
    for mx, my, start in ((x + seite - r, y + r, -90), (x + seite - r, y + seite - r, 0), (x + r, y + seite - r, 90), (x + r, y + r, 180)):
        for i in range(teile + 1):
            w = math.radians(start + 90 * i / teile)
            punkte.append((mx + r * math.cos(w), my + r * math.sin(w)))
    return punkte


def _beschnitten(vieleck, umriss):
    """Ein Vieleck auf ein gewölbtes Vieleck beschneiden (Sutherland–Hodgman) und als SVG-Pfad zurückgeben."""
    def innen(p, a, b):      # rechts von der Kante a→b (Umriss im Uhrzeigersinn bei y nach unten)
        return (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) >= 0
    def schnitt(p, q, a, b):
        dx, dy, ex, ey = q[0] - p[0], q[1] - p[1], b[0] - a[0], b[1] - a[1]
        s = ((a[0] - p[0]) * ey - (a[1] - p[1]) * ex) / (dx * ey - dy * ex)
        return (p[0] + s * dx, p[1] + s * dy)
    punkte = list(vieleck)
    for i, a in enumerate(umriss):
        b = umriss[(i + 1) % len(umriss)]
        neu = []
        for j, q in enumerate(punkte):
            p = punkte[j - 1]
            if innen(q, a, b):
                if not innen(p, a, b):
                    neu.append(schnitt(p, q, a, b))
                neu.append(q)
            elif innen(p, a, b):
                neu.append(schnitt(p, q, a, b))
        punkte = neu
        if not punkte:
            return ""
    zahl = lambda v: f"{v:.2f}".rstrip("0").rstrip(".")
    return "M" + "L".join(f"{zahl(px)} {zahl(py)}" for px, py in punkte) + "z"


# Die Gipfel im Grund der Kachel reichen über ihren Rand hinaus und müssen auf die abgerundete Kachel beschnitten
# sein. Das ist hier gerechnet, nicht mit <clipPath> gelöst: Qt – und damit Plasma – zeichnet Icons mit einem
# SVG-Zeichner, der clip-path nicht beachtet. Die Gipfel standen deshalb unten und an den Ecken über die Kachel
# hinaus; auf dunklem Grund fiel das kaum auf, in der hellen Darstellung deutlich (bemerkt am 17.12.2026 an den
# Bildern der Probe; mit librsvg gezeichnet sah es immer richtig aus).
_UMRISS = _kachel_umriss()
KACHEL = ('<defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#7CC0F4"/><stop offset="1" stop-color="#3766AC"/></linearGradient>'
          '</defs><rect x="3" y="3" width="58" height="58" rx="15" fill="url(#g)"/>'
          f'<g fill="#1F3F78"><path d="{_beschnitten([(-6, 66), (20, 26), (46, 66)], _UMRISS)}" opacity=".28"/>'
          f'<path d="{_beschnitten([(22, 66), (46, 30), (74, 66)], _UMRISS)}" opacity=".38"/></g>')


def eis(kennung):
    """Programm: Eis-Kachel mit den Gipfeln im Grund, das Zeichen in Weiss."""
    return KOPF + KACHEL + f'<g transform="translate(12.2 12.2) scale(.62)">{zeichen(TEILE.get(kennung) or MEHR[kennung], "#FFFFFF", "#D4E9FB", 6)}</g></svg>'


def geraet(kennung):
    """Gerät: blaue Platte im Papierschnitt, das Zeichen wie auf der Front eines Ordners."""
    teile = TEILE.get(kennung) or MEHR[kennung]
    return (KOPF + '<defs><linearGradient id="f" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8CCAF8"/><stop offset="1" stop-color="#5BA6E8"/></linearGradient></defs>'
            '<rect x="5" y="11" width="54" height="46" rx="10" fill="#3F6FB5"/><rect x="5" y="7" width="54" height="46" rx="10" fill="url(#f)"/>'
            '<path d="M14 8.6h36" stroke="#fff" stroke-opacity=".35" stroke-width="1.2" stroke-linecap="round"/>'
            f'<g transform="translate(14.4 12.4) scale(.55)">{zeichen(teile, "#2D5A9E", "#2D5A9E", 6.5)}</g></svg>')


def datei(farbe, teile):
    """Dateityp: ein Blatt mit umgeknickter Ecke; die Farbe der Ecke nennt die Art. Quelltext liegt auf dunklem Papier."""
    dunkel = farbe == "dunkel"
    hinten, _, unten, z = FARBEN["eis" if dunkel else farbe]
    blatt, ecke, strich = ("#2B313C", "#4C566A", "#8CCAF8") if dunkel else ("#EEF2F8", unten, z)
    return (KOPF + f'<path d="M15 5h22l15 15v35a4 4 0 0 1-4 4H15a4 4 0 0 1-4-4V9a4 4 0 0 1 4-4z" fill="{blatt}" stroke="{"#4C566A" if dunkel else "#C3CCDB"}" stroke-width="1.4"/><path d="M37 5v11a4 4 0 0 0 4 4h11z" fill="{ecke}"/>'
            f'<g transform="translate(20.2 27.5) scale(.37)">{zeichen(teile, strich, "#6CB4EE" if dunkel else hinten, 7)}</g></svg>')


def emblem(farbe, teile):
    """Emblem: farbige Scheibe mit dunklem Rand, damit es auf jedem Symbol sitzt."""
    return (KOPF + f'<circle cx="32" cy="32" r="29" fill="{farbe}"/><circle cx="32" cy="32" r="29" fill="none" stroke="#2E3440" stroke-width="5"/>'
            f'<g transform="translate(14.4 14.4) scale(.55)">{zeichen(teile, "#fff", "#fff", 8)}</g></svg>')


def meldung(art):
    """Symbole der Dialoge. Die Warnung ist ein Gipfel."""
    if art == "warnung":
        return (KOPF + '<g stroke-linejoin="round" stroke-width="8"><path d="M32 12 56 52H8z" fill="#C29A4A" stroke="#C29A4A" transform="translate(3 3)" opacity=".55"/>'
                '<path d="M32 12 56 52H8z" fill="#EBCB8B" stroke="#EBCB8B"/></g><path d="M32 26v13" stroke="#5A4416" stroke-width="5" stroke-linecap="round"/><circle cx="32" cy="46.5" r="3" fill="#5A4416"/></svg>')
    vorn, hinten, teile = {
     "info": ("#5BA6E8", "#3F6FB5", [("p", "M32 28v16"), ("d", (32, 18, 4))]),
     "frage": ("#B48EAD", "#876582", [("p", "M24 24a8 8 0 1 1 12 7c-3 2-4 4-4 7"), ("d", (32, 48, 4))]),
     "fehler": ("#BF616A", "#9A4650", [("p", "M22 22l20 20M42 22 22 42")]),
     "gut": ("#93B37C", "#6F8F5C", [("p", "M18 33l10 10 18-20")]),
     "kennwort": ("#7B88A1", "#4C566A", [("p", "M19 30h26a3 3 0 0 1 3 3v13a3 3 0 0 1-3 3H19a3 3 0 0 1-3-3V33a3 3 0 0 1 3-3z"), ("p", "M24 30v-6a8 8 0 0 1 16 0v6")]),
    }[art]
    return (KOPF + f'<circle cx="35" cy="35" r="25" fill="{hinten}" opacity=".55"/><circle cx="32" cy="32" r="25" fill="{vorn}"/>'
            f'<g transform="translate(9.6 9.6) scale(.7)">{zeichen(teile, "#fff", "#fff", 6.5)}</g></svg>')


# "2" und "He" als Umrisse (Inter Bold), damit das Symbol auf jedem Rechner gleich aussieht
HE_ZWEI = "M15.11 22.5H20.25V21.27H17.18V21.22L18.27 20.14C19.76 18.76 20.15 18.09 20.15 17.28C20.15 16.02 19.13 15.13 17.59 15.13C16.08 15.13 15.04 16.04 15.04 17.46H16.46C16.46 16.75 16.9 16.32 17.58 16.32C18.23 16.32 18.71 16.72 18.71 17.37C18.71 17.95 18.34 18.36 17.68 19.01L15.11 21.43Z"
HE = "M17.47 45H21.04V37.56H28.65V45H32.23V27.54H28.65V34.59H21.04V27.54H17.47ZM41.23 45.26C44.28 45.26 46.37 43.84 47.01 41.66L43.82 41.06C43.45 42.07 42.52 42.61 41.29 42.61C39.52 42.61 38.33 41.51 38.25 39.36H47.21V38.38C47.21 33.9 44.48 31.73 41.06 31.73C37.23 31.73 34.77 34.48 34.77 38.52C34.77 42.66 37.23 45.26 41.23 45.26ZM38.27 37.16C38.41 35.54 39.42 34.38 41.09 34.38C42.72 34.38 43.65 35.45 43.82 37.16Z"


def helium():
    """Helium: das Kaestchen aus dem Periodensystem auf der Eis-Kachel (Mikes Wahl, 15.12.2026). Kein Logo des Projekts."""
    return (KOPF + KACHEL + '<rect x="9" y="9" width="46" height="46" rx="10" fill="none" stroke="#fff" stroke-opacity=".85" stroke-width="2"/>'
            f'<path d="{HE_ZWEI}" fill="#fff"/><path d="{HE}" fill="#fff"/></svg>')


# --- Welche Datei unter welchen Namen ----------------------------------------------------------------
# Ordner: Zeichen -> Namen, unter denen Plasma und Dolphin danach fragen (der erste ist die Datei, die anderen Verweise)
ORDNER = {
 None: ["folder", "inode-directory", "folder-blue"],
 "home": ["user-home", "folder-home"],
 "bildschirm": ["user-desktop", "folder-desktop"],
 "downloads": ["folder-download", "folder-downloads"],
 "blatt": ["folder-documents", "folder-txt", "folder-text"],
 "bild": ["folder-pictures", "folder-picture", "folder-images", "folder-image"],
 "fotos": ["folder-camera", "folder-photo", "folder-photos"],
 "musik": ["folder-music", "folder-sound"],
 "videos": ["folder-videos", "folder-video"],
 "vorlagen": ["folder-templates"],
 "oeffentlich": ["folder-public", "folder-publicshare"],
 "favoriten": ["folder-bookmark", "folder-bookmarks", "folder-favorites"],
 "code": ["folder-development", "folder-code", "folder-script"],
 "git": ["folder-git", "folder-github"],
 "spiele": ["folder-games"],
 "mail": ["folder-mail"],
 "drucker": ["folder-print"],
 "netz": ["folder-network", "folder-remote", "folder-html"],
 "sperren": ["folder-locked", "folder-encrypted"],
 "archiv": ["folder-tar"],
 "projekte": ["folder-projects"],
 "buecher": ["folder-book"],
 "cad": ["folder-design", "folder-drawing"],
 "vm": ["folder-vbox"],
 "finanzen": ["folder-chart", "folder-calculate"],
 "suche": ["folder-saved-search"],
}
FARBNAMEN = {"gruen": "green", "gelb": "yellow", "rot": "red", "lila": "violet", "grau": "grey"}
# Programme: Zeichen -> Namen
PROGRAMME = {
 "terminal": ["utilities-terminal", "org.kde.konsole", "konsole"],
 "ordner": ["system-file-manager", "org.kde.dolphin", "dolphin"],
 "einstellungen": ["systemsettings", "preferences-system", "org.kde.systemsettings"],
 "editor": ["kate", "org.kde.kate", "kwrite", "org.kde.kwrite", "accessories-text-editor"],
 "archiv": ["ark", "org.kde.ark"],
 "bildschirmfoto": ["spectacle", "org.kde.spectacle"],
 "bild": ["gwenview", "org.kde.gwenview"],
 "blatt": ["okular", "org.kde.okular"],
 "rechner": ["accessories-calculator", "kcalc", "org.kde.kcalc"],
 "torte": ["filelight", "org.kde.filelight"],
 "platte": ["partitionmanager", "org.kde.partitionmanager"],
 "schluessel": ["kwalletmanager", "org.kde.kwalletmanager", "kwalletmanager5"],
 "puls": ["utilities-system-monitor", "org.kde.plasma-systemmonitor"],
}



def breeze(liste):
    """Die Namen, die Breeze in einem Bereich kennt (namen/*.txt)."""
    with open(os.path.join(HIER, "namen", liste + ".txt"), encoding="utf-8") as f:
        return [z.strip() for z in f if z.strip()]


def farbig(stil=None):
    """Die farbigen Symbole: {Ordner/Name.svg: SVG} und {Verweis: Ziel im selben Ordner}.

    stil: None für MikOS selbst, sonst ein Stil aus stile.py (Nordlicht, Alpenglühen, Kontur). Er zeichnet
    die Hüllen anders; Zeichen, Namen und Verweise sind dieselben, Embleme bleiben die von MikOS."""
    svg, verweise = {}, {}
    ordner_ = stil.ordner if stil else ordner
    flaeche_ = stil.flaeche if stil else flaeche
    eis_ = stil.app if stil else eis
    geraet_ = stil.geraet if stil else geraet
    datei_ = stil.datei if stil else datei
    meldung_ = stil.meldung if stil else meldung
    helium_ = (lambda: stil.helium(HE, HE_ZWEI)) if stil else helium
    # folder-blue: ist die Grundfarbe eines Stils nicht blau, bekommt der Name eine blaue Fassung des Stils
    blau = getattr(stil, "BLAU", None)

    def lege(ordnername, namen, inhalt, neu=False):
        if not neu:
            namen = [n for n in namen if n not in NEU]
            if not namen:
                return
        svg[f"{ordnername}/{namen[0]}.svg"] = inhalt
        for n in namen[1:]:
            if f"{ordnername}/{n}.svg" not in svg:
                verweise[f"{ordnername}/{n}.svg"] = f"{namen[0]}.svg"

    for kennung, namen in ORDNER.items():
        if kennung is None and blau:
            namen = [n for n in namen if n != "folder-blue"]
            lege("places", ["folder-blue"], ordner_(None, blau))
        lege("places", namen, ordner_(kennung))
    lege("places", ["folder-open", "folder-drag-accept", "folder-visiting"], ordner_(offen=True))
    for farbe, name in FARBNAMEN.items():
        lege("places", [f"folder-{name}"], ordner_(None, farbe))
    # eigene Themen: in der Farbe ihrer Gruppe und in jeder anderen Farbe
    bekannt = {k for k in ORDNER if k}
    for kennung, _, gruppe, _ in THEMEN:
        lege("places", [f"folder-mikos-{kennung}"], ordner_(kennung, gruppe))
        for farbe in FARBEN:
            if farbe != gruppe:
                lege("places", [f"folder-mikos-{kennung}-{farbe}"], ordner_(kennung, farbe))
    for kennung in ("snapshot", "software", "home", "downloads") + tuple(sorted(bekannt - {k for k, *_ in THEMEN} - {"home", "downloads"})):
        if f"places/folder-mikos-{kennung}.svg" not in svg:
            lege("places", [f"folder-mikos-{kennung}"], ordner_(kennung))
    lege("places", ["user-trash", "folder-trash"], flaeche_("papierkorb"))
    lege("places", ["user-trash-full"], flaeche_("papierkorb-voll"))
    lege("devices", ["computer"], flaeche_("rechner"))
    lege("devices", ["drive-harddisk", "drive-harddisk-root", "drive-partition", "drive-multidisk", "drive-multipartition", "drive"], flaeche_("laufwerk"))
    for kennung, namen in N.GERAETE.items():
        lege("devices", namen, geraet_(kennung))
    for kennung, namen in PROGRAMME.items():
        lege("apps", namen, eis_(kennung))
    lege("apps", ["helium-browser", "helium"], helium_())
    # Ergänzung vom 16.12.2026: Programme, Geräte, Orte; der Startknopf als Logo von MikOS
    for _, kennung, _, stil, _, namen in ERGAENZUNG:
        if stil == "eis":
            lege("apps", namen, eis_("e-" + kennung), neu=True)
        elif stil == "geraet":
            lege("devices", namen, geraet_("e-" + kennung), neu=True)
        elif stil == "ordner":
            lege("places", namen, ordner_("e-" + kennung), neu=True)
    with open(os.path.join(HIER, "..", "mikos-logo.svg"), encoding="utf-8") as f:
        lege("places", ["start-here-kde", "start-here-kde-plasma", "start-here", "distributor-logo-mikos"], f.read().strip())
    # Dateitypen: erst die festen Namen aller Arten, dann die Muster über die Namen von Breeze
    vergeben = set()
    arten = {name: (farbe, teile) for name, farbe, teile in DATEIEN}
    for art, (namen, _) in N.TYPEN.items():
        lege("mimetypes", namen, datei_(*arten[art]))
        vergeben.update(namen)
    for art, (namen, muster) in N.TYPEN.items():
        for n in breeze("mimetypes-64") if muster else []:
            if n not in vergeben and re.match(muster, n):
                verweise[f"mimetypes/{n}.svg"] = f"{namen[0]}.svg"
                vergeben.add(n)
    farben = {name: (farbe, teile) for name, farbe, teile in EMBLEME}
    for art, namen in N.EMBLEMNAMEN.items():
        lege("emblems", namen, emblem(*farben[art]))
    for name, farbe, teile, mehr in N.EMBLEME_MEHR:
        lege("emblems", [name] + mehr, emblem(farbe, teile))
    for art, namen in (("info", ["dialog-information", "data-information"]), ("frage", ["dialog-question", "data-question"]), ("fehler", ["dialog-error", "data-error"]),
                       ("warnung", ["dialog-warning", "data-warning"]), ("gut", ["dialog-positive", "data-success"]), ("kennwort", ["dialog-password"])):
        lege("status", namen, meldung_(art))
    return svg, verweise


def linien():
    """Die einfarbigen Symbole: {Ordner/Name.svg: Teile} und {Verweis: Ziel im selben Ordner}. Jeder Name auch mit -symbolic."""
    teile, verweise, namen = {}, {}, {}

    def lege(ordnername, name, form, mehr, neu=False):
        if not neu:
            alle = [n for n in [name] + list(mehr) if n not in NEU]
            if not alle:
                return
            name, mehr = alle[0], alle[1:]
        teile[f"{ordnername}/{name}.svg"] = form
        for n in [name] + list(mehr):
            if n in namen and namen[n] != (ordnername, name):
                raise SystemExit(f"Der Name {n} ist doppelt vergeben: {namen[n]} und {(ordnername, name)}")
            namen[n] = (ordnername, name)

    status = breeze("status-22")
    for name, form, mehr, muster in N.ZUSTAENDE:
        lege("status", name, form, mehr)
        if muster:
            for n in status:
                if re.fullmatch(muster + ("" if muster.endswith(".*") or muster.endswith("-rtl") else ".*"), n) and n not in namen and n not in NEU:
                    namen[n] = ("status", name)
    for name, form, mehr in N.AKT:
        lege("actions", name, N.aktion(name, form), mehr)
    for name, form, mehr in N.BEREICHE:
        lege("categories", name, form, mehr)
    # Ergänzung vom 16.12.2026: Einstellungen und Kategorien als Linie; Geräte klein ebenfalls als Linie
    linie_namen = {n for _, _, _, stil, _, liste in ERGAENZUNG if stil == "linie" for n in liste}
    for _, kennung, _, stil, form, liste in ERGAENZUNG:
        if stil == "linie":
            lege("categories", liste[0], form, liste[1:], neu=True)
        elif stil == "geraet":
            klein = [n for n in liste if n not in linie_namen]
            if klein:
                lege("status", klein[0], form, klein[1:], neu=True)
    # Teil 2 (16.12.2026): Aktionen und Zustände der Leiste. Die Aktionen sind schon so gezeichnet, dass sie
    # ausgegraut lesbar bleiben (alles Nötige in der Textfarbe), aktion() ändert an ihnen nichts.
    for _, kennung, _, stil, form, liste in ERGAENZUNG2:
        if stil in ("aktion", "zustand"):
            lege("actions" if stil == "aktion" else "status", liste[0], form, liste[1:], neu=True)
    # Kleine Fassungen der Ordner (Name-symbolic) und Geräte (gleicher Name, die farbigen gelten erst ab 33 px),
    # abgeleitet aus den großen: der Umriss des Ordners mit dem Zeichen in der Akzentfarbe.
    def ordner_linie(zeichen):
        innen = [({"p": "s"}.get(a, a), d) for a, d in zeichen]
        return [("p", TEILE["ordner"][0][1]), ("T", (32, 37, .42, innen))]
    ordner_namen = [(None, ORDNER[None])] + [(k, v) for k, v in ORDNER.items() if k]
    ordner_namen += [("e-" + k, liste) for _, k, _, stil, _, liste in ERGAENZUNG if stil == "ordner"]
    for kennung, liste in ordner_namen:
        klein = [n + "-symbolic" for n in liste if n + "-symbolic" not in namen]
        if klein:
            form = [("p", TEILE["ordner"][0][1]), ("s", TEILE["ordner"][1][1])] if kennung is None else ordner_linie(TEILE[kennung])
            lege("places", klein[0], form, klein[1:], neu=True)
    for name, form in (("user-trash-symbolic", TEILE["papierkorb"]), ("user-trash-full-symbolic", TEILE["papierkorb"] + [("d", (44, 10, 4.5))])):
        if name not in namen:
            lege("places", name, form, [], neu=True)
    geraete = [(TEILE.get(k) or MEHR[k], liste) for k, liste in N.GERAETE.items()]
    geraete += [(TEILE["bildschirm"], ["computer"]), (TEILE["platte"], ["drive-harddisk", "drive-harddisk-root", "drive-partition", "drive-multipartition", "drive"])]
    for form, liste in geraete:
        klein = [n for n in liste if n not in namen and n not in NEU]
        if klein:
            lege("status", klein[0], form, klein[1:], neu=True)
    # Verweise der Ergänzung auf vorhandene Zeichen
    for _, kennung, _, stil, ziel, liste in ERGAENZUNG2:
        if stil == "verweis":
            if ziel not in namen:
                raise SystemExit(f"Verweis {kennung}: Ziel {ziel} gibt es nicht")
            for n in liste:
                if n in namen:
                    raise SystemExit(f"Der Name {n} ist doppelt vergeben")
                namen[n] = namen[ziel]
    for n in sorted(namen):
        if not n.endswith("-symbolic") and n + "-symbolic" not in namen:
            namen[n + "-symbolic"] = namen[n]
    for n, (ordnername, name) in namen.items():
        if n != name:
            verweise[f"{ordnername}/{n}.svg"] = f"{name}.svg"
    return teile, verweise


BEREICHE = [  # Ordner, Kontext, kleinste und größte Größe
 ("scalable/places", "Places", 8, 512), ("scalable/apps", "Applications", 8, 512), ("scalable/mimetypes", "MimeTypes", 8, 512),
 ("scalable/emblems", "Emblems", 8, 512), ("scalable/status", "Status", 8, 512),
 # Geräte gibt es doppelt, wie bei Breeze: klein als Linie (Leiste), groß farbig (Dolphin). Die farbigen gelten
 # deshalb erst ab 33 Pixel und stehen VOR den Linien: bei gleichem Namen gewinnt der erste passende Ordner.
 ("scalable/devices", "Devices", 33, 512),
 ("symbolic/status", "Status", 8, 512), ("symbolic/actions", "Actions", 8, 512), ("symbolic/categories", "Categories", 8, 512),
 ("symbolic/places", "Places", 8, 512),
]


def index(name, erbt, kommentar):
    kopf = (f"[Icon Theme]\nName={name}\nComment={kommentar}\nInherits={erbt}\nExample=folder\nFollowsColorScheme=true\n"
            "Directories=" + ",".join(o for o, *_ in BEREICHE) + "\n")
    return kopf + "".join(f"\n[{o}]\nSize={22 if o.startswith('symbolic') else 64}\nMinSize={a}\nMaxSize={b}\nType=Scalable\nContext={c}\n"
                          for o, c, a, b in BEREICHE)


def pruefen(svg, verweise, teile, lverweise):
    """Kein Name doppelt (außer Geräte: klein Linie, groß farbig), kein Verweis ins Leere."""
    farbe = {p.split("/")[1][:-4]: p.split("/")[0] for p in list(svg) + list(verweise)}
    for p in list(teile) + list(lverweise):
        n = p.split("/")[1][:-4]
        if n in farbe and farbe[n] != "devices":
            raise SystemExit(f"Der Name {n} liegt farbig ({farbe[n]}) und als Linie ({p.split('/')[0]}) vor")
    for quelle, ziele in ((verweise, svg), (lverweise, teile)):
        for v, z in quelle.items():
            if v.split("/")[0] + "/" + z not in ziele:
                raise SystemExit(f"Der Verweis {v} zeigt ins Leere ({z})")
            if v in ziele:
                raise SystemExit(f"{v} ist Datei und Verweis zugleich")


def schreiben(wurzel, inhalte, verweise):
    for pfad, inhalt in inhalte.items():
        voll = os.path.join(wurzel, pfad)
        os.makedirs(os.path.dirname(voll), exist_ok=True)
        with open(voll, "w", encoding="utf-8") as f:
            f.write(inhalt + "\n")
    for pfad, zielname in verweise.items():
        voll = os.path.join(wurzel, pfad)
        if os.path.lexists(voll):
            os.remove(voll)
        os.symlink(zielname, voll)


def verweis(wurzel, name, ziel):
    """Ein Ordner des Themes als Verweis auf den eines anderen (relativ, bleibt beim Kopieren gültig)."""
    pfad = os.path.join(wurzel, name)
    if os.path.lexists(pfad):
        os.remove(pfad)
    os.symlink(ziel, pfad)


# Weitere Themes: Ordnername (ohne -Dark/-Light), Name in den Einstellungen, Stil, Beschreibung
WEITERE = [
 ("MikOS-Nordlicht", "MikOS-Nordlicht", Nordlicht, "dunkle Flächen, leuchtende Kanten"),
 ("MikOS-Alpengluehen", "MikOS-Alpenglühen", Alpengluehen, "warm, der Grat als Ordnerkante, runde Programme"),
 ("MikOS-Kontur", "MikOS-Kontur", Kontur, "Linie, folgt Text- und Akzentfarbe"),
]


def main():
    svg, verweise = farbig()
    teile, lverweise = linien()
    pruefen(svg, verweise, teile, lverweise)
    if len(sys.argv) == 2 and sys.argv[1] == "--liste":
        for quelle, links in ((svg, verweise), (teile, lverweise)):
            for pfad in sorted(quelle):
                mehr = sorted(v[:-4].split("/")[1] for v, z in links.items() if v.split("/")[0] == pfad.split("/")[0] and z == pfad.split("/")[1])
                print(pfad[:-4] + (" (" + ", ".join(mehr) + ")" if mehr else ""))
        print(f"{len(svg) + len(teile)} Dateien, {len(verweise) + len(lverweise)} Verweise")
        return 0
    if len(sys.argv) == 2 and sys.argv[1] == "--abdeckung":
        eigene = {p.split("/")[1][:-4] for p in list(svg) + list(verweise) + list(teile) + list(lverweise)}
        for liste in sorted(os.listdir(os.path.join(HIER, "namen"))):
            alle = set(breeze(liste[:-4]))
            print(f"{liste[:-4]:16} {len(alle & eigene):5} von {len(alle):5} Namen von Breeze bringt MikOS selbst mit")
        return 0
    if len(sys.argv) != 2 or sys.argv[1].startswith("-"):
        print(__doc__.strip().split("\n\n")[1], file=sys.stderr)
        return 2
    ziel = sys.argv[1]
    # MikOS selbst: die farbigen Symbole einmal (das helle Thema verweist darauf), die Linien je Darstellung
    for thema, hell, erbt, wort in (("MikOS-Dark", False, "breeze-dark,hicolor", "dunkel"), ("MikOS-Light", True, "breeze,hicolor", "hell")):
        wurzel = os.path.join(ziel, thema)
        os.makedirs(wurzel, exist_ok=True)
        if hell:   # die farbigen Symbole sind in beiden Themen dieselben
            verweis(wurzel, "scalable", "../MikOS-Dark/scalable")
        else:
            schreiben(os.path.join(wurzel, "scalable"), svg, verweise)
        schreiben(os.path.join(wurzel, "symbolic"), {p: linie(t, hell) for p, t in teile.items()}, lverweise)
        with open(os.path.join(wurzel, "index.theme"), "w", encoding="utf-8") as f:
            f.write(index(thema, erbt, f"MikOS: eigene Symbole ({wort}); der Rest von Breeze"))
    # Weitere Themes (19.12.2026): eigene Hüllen und Farben, die Linien sind die von MikOS (Verweis auf deren Ordner).
    # Kontur folgt dem Farbschema auch in den farbigen Symbolen; seine Ersatzfarben (für Programme, die das
    # Farbschema nicht kennen) sind hell und dunkel verschieden – deshalb zeichnet es beide Fassungen selbst.
    zahl = len(svg)
    for stamm, anzeige, stil, beschreibung in WEITERE:
        for hell, endung, erbt, wort in ((False, "Dark", "breeze-dark,hicolor", "dunkel"), (True, "Light", "breeze,hicolor", "hell")):
            thema = f"{stamm}-{endung}"
            wurzel = os.path.join(ziel, thema)
            os.makedirs(wurzel, exist_ok=True)
            if hell and not getattr(stil, "JE_DARSTELLUNG", False):
                verweis(wurzel, "scalable", f"../{stamm}-Dark/scalable")
            else:
                maler = stil(hell=hell) if getattr(stil, "JE_DARSTELLUNG", False) else stil()
                bilder, links = farbig(maler)
                pruefen(bilder, links, teile, lverweise)
                schreiben(os.path.join(wurzel, "scalable"), bilder, links)
                zahl += len(bilder)
            verweis(wurzel, "symbolic", f"../MikOS-{endung}/symbolic")
            with open(os.path.join(wurzel, "index.theme"), "w", encoding="utf-8") as f:
                f.write(index(f"{anzeige}-{endung}", erbt, f"MikOS {anzeige.removeprefix('MikOS-')}: {beschreibung} ({wort}); der Rest von Breeze"))
    print(f"{zahl + len(teile)} Symbole in {2 + 2 * len(WEITERE)} Themes nach {ziel}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
