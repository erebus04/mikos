#!/usr/bin/env python3
"""Schreibt die Farbschemas von MikOS (in diesen Ordner): MikOSDark.colors und MikOSLight.colors – die beiden
Darstellungen – und seit dem 17.12.2026 zwei weitere dunkle: MikOSMitternacht.colors und MikOSFjord.colors.

Die Farben sind die des MikOS-Designs (docs/VORGABEN.md): Fensterfarbe #242932, Eisblau #6CB4EE im dunklen,
MikOS-Blau #3F6FB5 im hellen Schema; Meldungsfarben aus der Nord-Palette. Der Aufbau der Datei (Abschnitte und
Schlüssel) ist der von KDE-Farbschemas (Breeze). Die erzeugten Dateien liegen im Repo; dieses Skript ist ihre Quelle.
Eigene Arbeit von MikOS, GPL-3.0-or-later.
"""
import os

HIER = os.path.dirname(os.path.abspath(__file__))


def rgb(h):
    h = h.lstrip("#")
    return ",".join(str(int(h[i:i + 2], 16)) for i in (0, 2, 4))


SCHEMAS = {
 "MikOSDark": dict(
    name="MikOS Dunkel", akzent="#6CB4EE", akzent_text="#1E222A",
    text="#D8DEE9", blass="#A3ADBF", link="#88C0D0", besucht="#C6A5C0", rot="#E08A93", gelb="#EBCB8B", gruen="#A3BE8C",
    # Fläche, Wechselfläche
    Window=("#242932", "#2E3440"), View=("#333A47", "#3A4150"), Button=("#414958", "#4A5365"), Header=("#1E222A", "#242932"),
    Tooltip=("#1C1F26", "#242932"), Complementary=("#1E222A", "#242932"),
    wm=("#1E222A", "#D8DEE9", "#242932", "#A3ADBF"), wm_blend=("#D8DEE9", "#4C566A"),
    aus="56,56,56", inaktiv="112,111,110"),
 "MikOSLight": dict(
    name="MikOS Hell", akzent="#3F6FB5", akzent_text="#FFFFFF",
    text="#2E3440", blass="#626D80", link="#2F5A96", besucht="#876582", rot="#B0444E", gelb="#9A6B12", gruen="#4F7A3A",
    Window=("#F8FAFC", "#EEF1F6"), View=("#FFFFFF", "#F3F6FA"), Button=("#EEF1F6", "#E3E8F0"), Header=("#EDF0F5", "#E3E8F0"),
    Tooltip=("#F8FAFC", "#EEF1F6"), Complementary=("#2E3440", "#3B4252"),
    wm=("#EDF0F5", "#2E3440", "#F8FAFC", "#626D80"), wm_blend=("#2E3440", "#C3CCDB"),
    aus="200,200,200", inaktiv="112,111,110"),
 # Weitere dunkle Farbschemas (in branding/defaults.conf unter DARK_COLOR_SCHEMES genannt; MikOS Cockpit bietet sie
 # unter Aussehen › Theme als „Farbton“ an). Alles andere – Icons, Plasma-Stil, GTK – ist das der dunklen Darstellung.
 # Mitternacht: fast schwarz, Eisblau bleibt (für OLED und dunkle Räume; Schrift auf Inhalt 14,4 : 1).
 "MikOSMitternacht": dict(
    name="MikOS Mitternacht", akzent="#6CB4EE", akzent_text="#0A0C10",
    text="#E6EAF0", blass="#98A2B3", link="#88C0D0", besucht="#C6A5C0", rot="#E08A93", gelb="#EBCB8B", gruen="#A3BE8C",
    Window=("#0F1217", "#161A21"), View=("#161A21", "#1B2029"), Button=("#222833", "#2A313D"), Header=("#0A0C10", "#0F1217"),
    Tooltip=("#07090C", "#0F1217"), Complementary=("#0A0C10", "#0F1217"),
    wm=("#0A0C10", "#E6EAF0", "#0F1217", "#98A2B3"), wm_blend=("#E6EAF0", "#3A4352"),
    aus="56,56,56", inaktiv="112,111,110"),
 # Fjord: tiefes Blaugrün, Akzent Gletschergrün (Schrift auf Inhalt 11,5 : 1).
 "MikOSFjord": dict(
    name="MikOS Fjord", akzent="#5FCFC0", akzent_text="#0F1921",
    text="#DCE7EE", blass="#93A7B5", link="#7FC4E8", besucht="#B9A6CE", rot="#E58E93", gelb="#E9CC8D", gruen="#9CCB96",
    Window=("#15212B", "#1B2933"), View=("#1C2B37", "#223340"), Button=("#2A3C4A", "#324656"), Header=("#0F1921", "#15212B"),
    Tooltip=("#0C141B", "#15212B"), Complementary=("#0F1921", "#15212B"),
    wm=("#0F1921", "#DCE7EE", "#15212B", "#93A7B5"), wm_blend=("#DCE7EE", "#3E5362"),
    aus="56,56,56", inaktiv="112,111,110"),
}


def abschnitt(titel, s, flaeche, wechsel, text=None, blass=None):
    hell_auf_dunkel = titel.startswith("Colors:Complementary") and s["name"].endswith("Hell")
    text = text or ("#ECEFF4" if hell_auf_dunkel else s["text"])
    blass = blass or ("#AEB7C7" if hell_auf_dunkel else s["blass"])
    return (f"[{titel}]\nBackgroundAlternate={rgb(wechsel)}\nBackgroundNormal={rgb(flaeche)}\nDecorationFocus={rgb(s['akzent'])}\n"
            f"DecorationHover={rgb(s['akzent'])}\nForegroundActive={rgb(s['akzent'])}\nForegroundInactive={rgb(blass)}\nForegroundLink={rgb(s['link'])}\n"
            f"ForegroundNegative={rgb(s['rot'])}\nForegroundNeutral={rgb(s['gelb'])}\nForegroundNormal={rgb(text)}\nForegroundPositive={rgb(s['gruen'])}\n"
            f"ForegroundVisited={rgb(s['besucht'])}\n")


def schema(kennung, s):
    teile = [f"[ColorEffects:Disabled]\nColor={s['aus']}\nColorAmount=0\nColorEffect=0\nContrastAmount=0.65\nContrastEffect=1\nIntensityAmount=0.1\nIntensityEffect=2\n",
             f"[ColorEffects:Inactive]\nChangeSelectionColor=true\nColor={s['inaktiv']}\nColorAmount=0.025\nColorEffect=2\nContrastAmount=0.1\nContrastEffect=2\nEnable=false\n"
             "IntensityAmount=0\nIntensityEffect=0\n"]
    for rolle in ("Button", "Complementary", "Header"):
        teile.append(abschnitt(f"Colors:{rolle}", s, *s[rolle]))
    teile.append(abschnitt("Colors:Header][Inactive", s, s["Window"][0], s["Header"][1]))
    # Auswahl: Schrift auf der Akzentfarbe
    teile.append(f"[Colors:Selection]\nBackgroundAlternate={rgb(s['akzent'])}\nBackgroundNormal={rgb(s['akzent'])}\nDecorationFocus={rgb(s['akzent'])}\n"
                 f"DecorationHover={rgb(s['akzent'])}\nForegroundActive={rgb(s['akzent_text'])}\nForegroundInactive={rgb(s['akzent_text'])}\nForegroundLink={rgb(s['akzent_text'])}\n"
                 f"ForegroundNegative={rgb(s['akzent_text'])}\nForegroundNeutral={rgb(s['akzent_text'])}\nForegroundNormal={rgb(s['akzent_text'])}\n"
                 f"ForegroundPositive={rgb(s['akzent_text'])}\nForegroundVisited={rgb(s['akzent_text'])}\n")
    for rolle in ("Tooltip", "View", "Window"):
        teile.append(abschnitt(f"Colors:{rolle}", s, *s[rolle]))
    aktiv, aktiv_text, ruhend, ruhend_text = s["wm"]
    teile.append(f"[General]\nColorScheme={kennung}\nName={s['name']}\nshadeSortColumn=true\n")
    teile.append("[KDE]\ncontrast=4\n")
    teile.append(f"[WM]\nactiveBackground={rgb(aktiv)}\nactiveBlend={rgb(s['wm_blend'][0])}\nactiveForeground={rgb(aktiv_text)}\ninactiveBackground={rgb(ruhend)}\n"
                 f"inactiveBlend={rgb(s['wm_blend'][1])}\ninactiveForeground={rgb(ruhend_text)}\n")
    return "\n".join(teile)


if __name__ == "__main__":
    for kennung, s in SCHEMAS.items():
        with open(os.path.join(HIER, kennung + ".colors"), "w", encoding="utf-8") as f:
            f.write(schema(kennung, s))
        print(kennung + ".colors")
