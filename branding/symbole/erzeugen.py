#!/usr/bin/env python3
"""Erzeugt das Symbol-Thema von MikOS (MikOS-Dark, MikOS-Light).

    erzeugen.py ZIEL        legt ZIEL/MikOS-Dark und ZIEL/MikOS-Light an
    erzeugen.py --liste     nennt die Symbole und ihre Namen, ohne etwas zu schreiben

Alle Symbole entstehen aus einer Geometrie im Raster 64x64 (Listen ZEICHEN und THEMEN): eine
Hauptform und eine zweite Form, wie die zwei Gipfel im Logo. Daraus werden

  * Ordner und Orte im Stil "Papierschnitt": hinten Tiefblau, vorn Eisblau, das Zeichen auf der Front;
  * Programme im Stil "Eis": Kachel im Blauverlauf, die zwei Gipfel im Grund, das Zeichen in Weiss.

Das Thema bringt nur mit, was MikOS selbst zeichnet; alles andere erbt es von Colloid-Nord (Paket
mikos-icons) und Breeze. Entwuerfe und Entscheidungen: docs/SYMBOLE.md. Braucht nur Python 3.
Eigene Arbeit von MikOS, GPL-3.0-or-later. Die Buchstaben im Helium-Symbol sind Umrisse aus der
Schrift Inter (SIL Open Font License 1.1).
"""
import os
import sys

EIS, TIEF, DUNKEL = "#6CB4EE", "#3F6FB5", "#252a33"

# --- Geometrie: (Kennung, Name, Teile). "p" Hauptform, "s" zweite Form, "d" Punkt (x, y, Radius) ---
ZEICHEN = [
 ("start", "Startknopf", [("p","M9 50 25 16l16 34"),("s","M23 50 39 16l16 34")]),
 ("ordner", "Ordner", [("p","M8 20v28a4 4 0 0 0 4 4h40a4 4 0 0 0 4-4V24a4 4 0 0 0-4-4H32l-6-7H12a4 4 0 0 0-4 4z"),("s","M23 44l9-14 9 14")]),
 ("home", "Persönlicher Ordner", [("p","M14 31v19a2 2 0 0 0 2 2h32a2 2 0 0 0 2-2V31"),("p","M27 52V40h10v12"),("s","M8 33 32 11l24 22")]),
 ("downloads", "Downloads", [("p","M32 10v30M20 30l12 12 12-12"),("s","M10 44v6a4 4 0 0 0 4 4h36a4 4 0 0 0 4-4v-6")]),
 ("papierkorb", "Papierkorb", [("p","M16 20l3 30a4 4 0 0 0 4 4h18a4 4 0 0 0 4-4l3-30"),("p","M27 28v16M37 28v16"),("s","M10 18h44M26 18v-6h12v6")]),
 ("einstellungen", "Einstellungen", [("p","M10 18h4M30 18h24M10 32h24M50 32h4M10 46h10M36 46h18"),("s","M22 12a6 6 0 1 0 0 12a6 6 0 1 0 0-12zM42 26a6 6 0 1 0 0 12a6 6 0 1 0 0-12zM28 40a6 6 0 1 0 0 12a6 6 0 1 0 0-12z")]),
 ("terminal", "Konsole", [("p","M12 12h40a4 4 0 0 1 4 4v32a4 4 0 0 1-4 4H12a4 4 0 0 1-4-4V16a4 4 0 0 1 4-4z"),("p","M32 41h13"),("s","M18 24l10 8-10 8")]),
 ("netz", "WLAN", [("p","M10.8 26.8A30 30 0 0 1 53.2 26.8"),("p","M19.3 35.3A18 18 0 0 1 44.7 35.3"),("d",(32,47,4))]),
 ("update", "Aktualisierung", [("p","M14 30A18 18 0 0 1 47 22M48 10v13H35"),("s","M50 34A18 18 0 0 1 17 42M16 54V41h13")]),
 ("snapshot", "Snapshot", [("p","M32 9 55 21 32 33 9 21z"),("s","M9 32l23 12 23-12"),("s","M9 43l23 12 23-12")]),
 ("drucker", "Drucker", [("p","M18 46h-4a4 4 0 0 1-4-4V30a4 4 0 0 1 4-4h36a4 4 0 0 1 4 4v12a4 4 0 0 1-4 4h-4"),("p","M18 38h28v16H18z"),("s","M20 26V11h24v15")]),
 ("software", "Software", [("p","M32 8 54 20v24L32 56 10 44V20z"),("s","M10 20l22 12 22-12M32 32v24")]),
 ("sperren", "Sperren", [("p","M16 28h32a4 4 0 0 1 4 4v18a4 4 0 0 1-4 4H16a4 4 0 0 1-4-4V32a4 4 0 0 1 4-4z"),("p","M32 39v5"),("s","M22 28v-8a10 10 0 0 1 20 0v8")]),
 ("suche", "Suche", [("p","M28 12a16 16 0 1 0 0 32a16 16 0 1 0 0-32z"),("s","M40 40l14 14")]),
 ("aus", "Ausschalten", [("p","M20 18A20 20 0 1 0 44 18"),("s","M32 8v22")]),
 ("akku", "Akku", [("p","M12 22h34a4 4 0 0 1 4 4v12a4 4 0 0 1-4 4H12a4 4 0 0 1-4-4V26a4 4 0 0 1 4-4zM56 28v8"),("s","M17 29v6M25 29v6M33 29v6")]),
]
ZEICHEN += [
 ("bildschirm", "Schreibtisch", [("p","M10 12h44a4 4 0 0 1 4 4v24a4 4 0 0 1-4 4H10a4 4 0 0 1-4-4V16a4 4 0 0 1 4-4z"),("s","M24 54h16M32 44v10")]),
 ("blatt", "Dokument", [("p","M16 8h22l10 10v34a4 4 0 0 1-4 4H16a4 4 0 0 1-4-4V12a4 4 0 0 1 4-4z"),("s","M22 30h20M22 40h20")]),
 ("bild", "Bild", [("p","M12 12h40a4 4 0 0 1 4 4v32a4 4 0 0 1-4 4H12a4 4 0 0 1-4-4V16a4 4 0 0 1 4-4z"),("s","M12 46l12-16 9 12 6-8 13 14"),("d",(42,23,4))]),
 ("editor", "Texteditor", [("p","M12 52l3-13L42 12l10 10-27 27z"),("p","M36 54h18"),("s","M36 18l10 10")]),
 ("rechner", "Rechner", [("p","M16 8h32a4 4 0 0 1 4 4v40a4 4 0 0 1-4 4H16a4 4 0 0 1-4-4V12a4 4 0 0 1 4-4z"),("s","M21 17h22v8H21z"),("d",(22,36,2.8)),("d",(32,36,2.8)),("d",(42,36,2.8)),("d",(22,46,2.8)),("d",(32,46,2.8)),("d",(42,46,2.8))]),
 ("bildschirmfoto", "Bildschirmfoto", [("p","M8 22v-8a4 4 0 0 1 4-4h8M44 10h8a4 4 0 0 1 4 4v8M56 42v8a4 4 0 0 1-4 4h-8M20 54h-8a4 4 0 0 1-4-4v-8"),("s","M32 22a10 10 0 1 0 0 20a10 10 0 1 0 0-20z")]),
 ("torte", "Belegung", [("p","M30 12a22 22 0 1 0 22 22H30z"),("s","M38 6a20 20 0 0 1 20 20H38z")]),
 ("platte", "Partitionen", [("p","M12 10h40a4 4 0 0 1 4 4v36a4 4 0 0 1-4 4H12a4 4 0 0 1-4-4V14a4 4 0 0 1 4-4z"),("s","M8 38h48M28 38v16"),("d",(46,46,3))]),
 ("schluessel", "Passwortspeicher", [("p","M22 22a12 12 0 1 0 0 24a12 12 0 1 0 0-24z"),("s","M34 34h22M48 34v10M56 34v7")]),
 ("puls", "Systemmonitor", [("p","M12 12h40a4 4 0 0 1 4 4v32a4 4 0 0 1-4 4H12a4 4 0 0 1-4-4V16a4 4 0 0 1 4-4z"),("s","M14 34h9l5-12 7 20 5-12h10")]),
]

# --- Themen fuer eigene Ordner: (Kennung, Name, Farbe der Gruppe, Teile) -----------------------------
THEMEN = [  # Kennung, Name, Farbe des Ordners, Teile
 ("rechnung", "Rechnungen", "gelb", [("p","M16 8h32v48l-5.3-4-5.3 4-5.4-4-5.3 4-5.3-4-5.4 4z"),("s","M24 22h16M24 32h16M24 42h8")]),
 ("vertrag", "Verträge", "gelb", [("p","M16 8h22l10 10v34a4 4 0 0 1-4 4H16a4 4 0 0 1-4-4V12a4 4 0 0 1 4-4z"),("s","M20 44c4-9 6 6 10-2s6 6 12-2")]),
 ("finanzen", "Finanzen", "gelb", [("p","M12 52V38M26 52V28M40 52V34"),("s","M54 52V14")]),
 ("arbeit", "Arbeit", "gelb", [("p","M12 20h40a4 4 0 0 1 4 4v24a4 4 0 0 1-4 4H12a4 4 0 0 1-4-4V24a4 4 0 0 1 4-4z"),("s","M24 20v-6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v6M8 34h48")]),
 ("projekte", "Projekte", "eis", [("p","M6 54 26 22l20 32M40 44l6-9 12 19"),("s","M26 22V7h15l-4 5.5 4 5.5H26")]),
 ("3ddruck", "3D-Druck", "eis", [("s","M22 6h20v9l-10 9-10-9z"),("p","M18 36h28M12 45h40M18 54h28")]),
 ("cad", "CAD", "eis", [("p","M10 54V12l42 42z"),("s","M22 44V35l9 9z")]),
 ("werkstatt", "Werkstatt", "eis", [("p","M12 52 34 30"),("s","M34 30a11 11 0 0 1 13-15l-7 7 1.5 5.5 5.5 1.5 7-7a11 11 0 0 1-15 13")]),
 ("code", "Code", "lila", [("p","M22 18 8 32l14 14M42 18l14 14-14 14"),("s","M37 12 27 52")]),
 ("git", "Git", "lila", [("p","M18 22v20M18 44c0-13 28-8 28-22"),("d",(18,14,6.5)),("d",(18,50,6.5)),("d",(46,16,6.5))]),
 ("vm", "Virtuelle Maschinen", "lila", [("p","M18 10h34a4 4 0 0 1 4 4v22a4 4 0 0 1-4 4"),("s","M12 22h30a4 4 0 0 1 4 4v20a4 4 0 0 1-4 4H12a4 4 0 0 1-4-4V26a4 4 0 0 1 4-4zM20 56h14")]),
 ("smarthome", "Smart Home", "lila", [("p","M12 33v17a2 2 0 0 0 2 2h36a2 2 0 0 0 2-2V33M6 35 32 12l26 23"),("s","M23 41a12 12 0 0 1 18 0"),("d",(32,47,3.5))]),
 ("fotos", "Fotos", "rot", [("p","M12 20h8l4-6h16l4 6h8a4 4 0 0 1 4 4v24a4 4 0 0 1-4 4H12a4 4 0 0 1-4-4V24a4 4 0 0 1 4-4z"),("s","M32 27a8 8 0 1 0 0 16a8 8 0 1 0 0-16z")]),
 ("videos", "Videos", "rot", [("p","M12 12h40a4 4 0 0 1 4 4v32a4 4 0 0 1-4 4H12a4 4 0 0 1-4-4V16a4 4 0 0 1 4-4z"),("s","M26 22v20l16-10z")]),
 ("musik", "Musik", "rot", [("p","M24 46V16l24-6v30"),("d",(18,46,7)),("d",(42,40,7))]),
 ("buecher", "Bücher", "rot", [("p","M32 16v38M32 16c-6-5-14-6-22-5v38c8-1 16 0 22 5"),("s","M32 16c6-5 14-6 22-5v38c-8-1-16 0-22 5")]),
 ("spiele", "Spiele", "rot", [("p","M18 20h28a12 12 0 0 1 12 12v8a8 8 0 0 1-14 5l-4-5H24l-4 5a8 8 0 0 1-14-5v-8a12 12 0 0 1 12-12z"),("s","M20 28v8M16 32h8"),("d",(44,32,3.5))]),
 ("reisen", "Reisen", "gruen", [("p","M8 30 56 8 42 56 28 38z"),("s","M28 38 56 8")]),
 ("garten", "Garten", "gruen", [("p","M12 52C10 28 26 10 54 10c0 26-16 44-42 42z"),("s","M12 52 38 26")]),
 ("rezepte", "Rezepte", "gruen", [("p","M20 8v48M12 8v14a8 8 0 0 0 16 0V8"),("s","M44 56V8c-9 4-9 22 0 26")]),
 ("schule", "Schule", "gruen", [("p","M4 24 32 12l28 12-28 12z"),("s","M16 30v14c8 8 24 8 32 0V30M60 24v16")]),
 ("gesundheit", "Gesundheit", "gruen", [("p","M32 54C14 42 8 32 8 22a12 12 0 0 1 24-4a12 12 0 0 1 24 4c0 10-6 20-24 32z")]),
 ("archiv", "Archiv", "grau", [("s","M8 12h48v10H8z"),("p","M12 22v28a4 4 0 0 0 4 4h32a4 4 0 0 0 4-4V22M26 34h12")]),
 ("sicherung", "Sicherungen", "grau", [("p","M32 8 52 15v15c0 13-8 21-20 26C20 51 12 43 12 30V15z"),("s","M23 31l7 7 12-13")]),
 ("favoriten", "Favoriten", "grau", [("p","M32 8l7.4 15 16.6 2.4-12 11.7 2.8 16.5L32 45.8 17.2 53.6 20 37.1 8 25.4 24.6 23z")]),
 ("vorlagen", "Vorlagen", "grau", [("p","M16 8h22l10 10v34a4 4 0 0 1-4 4H16a4 4 0 0 1-4-4V12a4 4 0 0 1 4-4z"),("s","M24 30h16M32 22v16M24 46h16")]),
 ("oeffentlich", "Öffentlich", "grau", [("p","M22 14a8 8 0 1 0 0 16a8 8 0 1 0 0-16zM6 54c0-10 7-16 16-16s16 6 16 16"),("s","M44 20a7 7 0 1 0 0 14a7 7 0 1 0 0-14zM46 42c7 1 12 6 12 12")]),
 ("mail", "Briefe", "grau", [("p","M12 14h40a4 4 0 0 1 4 4v28a4 4 0 0 1-4 4H12a4 4 0 0 1-4-4V18a4 4 0 0 1 4-4z"),("s","M9 18l23 17 23-17")]),
]
TEILE = {k: p for k, _, p in ZEICHEN}
TEILE.update({k: p for k, _, _, p in THEMEN})

FARBEN = {  # Rueckseite, Front oben, Front unten, Zeichen
 "eis":   ("#3F6FB5", "#8CCAF8", "#5BA6E8", "#2D5A9E"),
 "gruen": ("#6F8F5C", "#B5CFA0", "#93B37C", "#4F6B40"),
 "gelb":  ("#C29A4A", "#F3D9A0", "#E6C078", "#8A6A26"),
 "rot":   ("#9A4650", "#D4838B", "#BF616A", "#6E2C35"),
 "lila":  ("#876582", "#C7A6C2", "#B48EAD", "#5E4259"),
 "grau":  ("#4C566A", "#9AA6BC", "#7B88A1", "#353D4C"),
}
KOPF = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64">'


def zeichen(teile, farbe_p, farbe_s, breite):
    """Die Linien eines Zeichens."""
    out = []
    for art, d in teile:
        if art == "d":
            x, y, r = d
            out.append(f'<circle cx="{x}" cy="{y}" r="{r}" fill="{farbe_s}"/>')
        else:
            out.append(f'<path d="{d}" stroke="{farbe_p if art == "p" else farbe_s}"/>')
    return f'<g fill="none" stroke-width="{breite}" stroke-linecap="round" stroke-linejoin="round">' + "".join(out) + "</g>"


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


KACHEL = ('<defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#7CC0F4"/><stop offset="1" stop-color="#3766AC"/></linearGradient>'
          '<clipPath id="c"><rect x="3" y="3" width="58" height="58" rx="15"/></clipPath></defs><rect x="3" y="3" width="58" height="58" rx="15" fill="url(#g)"/>'
          '<g clip-path="url(#c)" fill="#1F3F78"><path d="M-6 66 20 26l26 40z" opacity=".28"/><path d="M22 66 46 30l28 36z" opacity=".38"/></g>')


def eis(kennung):
    """Programm: Eis-Kachel mit den Gipfeln im Grund, das Zeichen in Weiss."""
    return KOPF + KACHEL + f'<g transform="translate(12.2 12.2) scale(.62)">{zeichen(TEILE[kennung], "#FFFFFF", "#D4E9FB", 6)}</g></svg>'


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


def dateien():
    """Alle Dateien des Themas: {Pfad unter scalable/: SVG-Text} und {Verweis: Ziel im selben Ordner}."""
    svg, verweise = {}, {}

    def lege(ordnername, namen, inhalt):
        svg[f"{ordnername}/{namen[0]}.svg"] = inhalt
        for n in namen[1:]:
            verweise[f"{ordnername}/{n}.svg"] = f"{namen[0]}.svg"

    for kennung, namen in ORDNER.items():
        lege("places", namen, ordner(kennung))
    lege("places", ["folder-open", "folder-drag-accept", "folder-visiting"], ordner(offen=True))
    for farbe, name in FARBNAMEN.items():
        lege("places", [f"folder-{name}"], ordner(None, farbe))
    # eigene Themen: in der Farbe ihrer Gruppe und in jeder anderen Farbe
    bekannt = {k for k in ORDNER if k}
    for kennung, _, gruppe, _ in THEMEN:
        lege("places", [f"folder-mikos-{kennung}"], ordner(kennung, gruppe))
        for farbe in FARBEN:
            if farbe != gruppe:
                lege("places", [f"folder-mikos-{kennung}-{farbe}"], ordner(kennung, farbe))
    for kennung in ("snapshot", "software", "home", "downloads") + tuple(sorted(bekannt - {k for k, *_ in THEMEN} - {"home", "downloads"})):
        if f"places/folder-mikos-{kennung}.svg" not in svg:
            lege("places", [f"folder-mikos-{kennung}"], ordner(kennung))
    lege("places", ["user-trash", "folder-trash"], flaeche("papierkorb"))
    lege("places", ["user-trash-full"], flaeche("papierkorb-voll"))
    lege("devices", ["computer"], flaeche("rechner"))
    lege("devices", ["drive-harddisk"], flaeche("laufwerk"))
    for kennung, namen in PROGRAMME.items():
        lege("apps", namen, eis(kennung))
    lege("apps", ["helium-browser", "helium"], helium())
    return svg, verweise


def index(name, erbt, kommentar):
    teile = [("places", "Places"), ("apps", "Applications"), ("devices", "Devices")]
    kopf = (f"[Icon Theme]\nName={name}\nComment={kommentar}\nInherits={erbt}\nExample=folder\nFollowsColorScheme=false\n"
            "Directories=" + ",".join(f"scalable/{o}" for o, _ in teile) + "\n")
    return kopf + "".join(f"\n[scalable/{o}]\nSize=64\nMinSize=8\nMaxSize=512\nType=Scalable\nContext={c}\n" for o, c in teile)


def main():
    svg, verweise = dateien()
    if len(sys.argv) == 2 and sys.argv[1] == "--liste":
        for pfad in sorted(svg):
            mehr = sorted(v[:-4].split("/")[1] for v, z in verweise.items() if v.split("/")[0] == pfad.split("/")[0] and z == pfad.split("/")[1])
            print(pfad[:-4] + (" (" + ", ".join(mehr) + ")" if mehr else ""))
        print(f"{len(svg)} Dateien, {len(verweise)} Verweise")
        return 0
    if len(sys.argv) != 2 or sys.argv[1].startswith("-"):
        print(__doc__.strip().split("\n\n")[1], file=sys.stderr)
        return 2
    ziel = sys.argv[1]
    dunkel = os.path.join(ziel, "MikOS-Dark")
    for pfad, inhalt in svg.items():
        voll = os.path.join(dunkel, "scalable", pfad)
        os.makedirs(os.path.dirname(voll), exist_ok=True)
        with open(voll, "w", encoding="utf-8") as f:
            f.write(inhalt + "\n")
    for pfad, zielname in verweise.items():
        voll = os.path.join(dunkel, "scalable", pfad)
        if os.path.lexists(voll):
            os.remove(voll)
        os.symlink(zielname, voll)
    with open(os.path.join(dunkel, "index.theme"), "w", encoding="utf-8") as f:
        f.write(index("MikOS-Dark", "Colloid-Nord-Dark,breeze-dark,hicolor", "MikOS: eigene Ordner, Orte und Programme (dunkel); der Rest von Colloid-Nord"))
    hell = os.path.join(ziel, "MikOS-Light")
    os.makedirs(hell, exist_ok=True)
    if not os.path.lexists(os.path.join(hell, "scalable")):
        os.symlink("../MikOS-Dark/scalable", os.path.join(hell, "scalable"))
    with open(os.path.join(hell, "index.theme"), "w", encoding="utf-8") as f:
        f.write(index("MikOS-Light", "Colloid-Nord-Light,breeze,hicolor", "MikOS: eigene Ordner, Orte und Programme (hell); der Rest von Colloid-Nord"))
    print(f"{len(svg)} Symbole und {len(verweise)} Verweise nach {ziel}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
