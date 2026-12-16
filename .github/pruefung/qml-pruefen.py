#!/usr/bin/env python3
"""Prüft QML-Dateien mit qmllint auf Fehler in der Schreibweise – für den Ablauf „Prüfen“ (pruefen.yml).

    qml-pruefen.py [--qmllint PFAD] DATEI.qml …      Dateien prüfen
    qml-pruefen.py [--qmllint PFAD] --selbsttest      prüfen, dass diese Prüfung Fehler wirklich bemerkt

Warum nicht einfach der Rückgabewert von qmllint: Die Bausteine der App (Modul
io.github.erebus04.mikoscockpit, Kirigami) sind im Ablauf „Prüfen“ nicht da – sie entstehen erst beim
Übersetzen. qmllint meldet deshalb für jede Datei Warnungen zu Importen und Typen und endet mit einem
Rückgabewert ungleich 0, auch wenn die Datei in Ordnung ist. Ausgewertet wird darum die Ausgabe als JSON:

  - Meldungen der Art „warning“, „info“ oder „hint“ sind hier ohne Belang und werden nur gezählt.
    (Ob eine Seite wirklich ohne Warnungen lädt, prüft der Paketbau: Er lädt jede Seite mit allen
    Bausteinen und bricht bei jeder QML-Meldung ab – check() im PKGBUILD von mikos-cockpit.)
  - Jede andere Art (qmllint meldet Fehler in der Schreibweise als „critical“) ist ein Fehler.
  - Liefert qmllint keine lesbare Ausgabe, ist das ebenfalls ein Fehler – eine Prüfung, die nicht lief,
    gilt nicht als bestanden.

Rückgabe: 0 in Ordnung, 1 Fehler in einer Datei, 2 die Prüfung selbst ließ sich nicht ausführen.
"""
import json
import os
import subprocess
import sys
import tempfile

HARMLOS = {"warning", "info", "hint"}


def pruefe(qmllint, datei):
    """Gibt (fehler, warnungen, störung) zurück: Listen von Meldungen und ein Text, wenn qmllint nicht lief."""
    with tempfile.TemporaryDirectory() as tmp:
        ausgabe = os.path.join(tmp, "ergebnis.json")
        try:
            lauf = subprocess.run([qmllint, "--json", ausgabe, datei], capture_output=True, text=True, timeout=120)
        except (OSError, subprocess.TimeoutExpired) as e:
            return [], [], f"qmllint ließ sich nicht ausführen: {e}"
        try:
            with open(ausgabe, encoding="utf-8") as f:
                daten = json.load(f)
            eintraege = daten["files"]
        except (OSError, ValueError, KeyError, TypeError):
            text = (lauf.stderr or lauf.stdout or "").strip().splitlines()
            return [], [], f"qmllint lieferte keine lesbare Ausgabe (Rückgabe {lauf.returncode}): {text[0] if text else 'keine Meldung'}"
    fehler, warnungen = [], []
    for eintrag in eintraege:
        for m in eintrag.get("warnings", []):
            art = str(m.get("type", "")).lower()
            zeile = f"{datei}:{m.get('line', '?')}:{m.get('column', '?')}: {m.get('message', '')}"
            (warnungen if art in HARMLOS else fehler).append((art or "unbekannt", m.get("id") or "", zeile))
    # Rückgabe 0 und trotzdem ein Fehler, oder eine Rückgabe, die qmllint sonst nicht kennt: nicht durchwinken
    if lauf.returncode not in (0, 255, 1) and not fehler:
        return [], warnungen, f"qmllint endete mit der unerwarteten Rückgabe {lauf.returncode}"
    return fehler, warnungen, ""


def laufe(qmllint, dateien):
    schlecht = gestoert = 0
    for datei in dateien:
        fehler, warnungen, stoerung = pruefe(qmllint, datei)
        if stoerung:
            gestoert += 1
            print(f"GESTÖRT  {datei}: {stoerung}")
            continue
        arten = {}
        for _, kennung, _ in warnungen:
            arten[kennung or "ohne Kennung"] = arten.get(kennung or "ohne Kennung", 0) + 1
        zusatz = ", ".join(f"{n}× {k}" for k, n in sorted(arten.items())) if arten else "keine"
        if fehler:
            schlecht += 1
            print(f"FEHLER   {datei}")
            for art, _, zeile in fehler:
                print(f"           [{art}] {zeile}")
        else:
            print(f"in Ordnung  {datei}  (Warnungen ohne Belang: {zusatz})")
    print(f"{len(dateien)} Dateien geprüft: {schlecht} mit Fehlern, {gestoert} nicht prüfbar.")
    return 2 if gestoert else 1 if schlecht else 0


def selbsttest(qmllint):
    """Die Prüfung muss eine gültige Datei durchlassen und den abgelegten fehlerhaften Testfall bemerken."""
    hier = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(hier, "qml-fehlerhaft.txt"), encoding="utf-8") as f:
        kaputt = f.read()
    with tempfile.TemporaryDirectory() as tmp:
        gut, schlecht = os.path.join(tmp, "Gut.qml"), os.path.join(tmp, "Fehlerhaft.qml")
        with open(gut, "w", encoding="utf-8") as f:
            f.write('import QtQuick\n\nItem {\n    width: 10\n\n    Rectangle {\n        color: "red"\n    }\n}\n')
        with open(schlecht, "w", encoding="utf-8") as f:
            f.write(kaputt)
        f_gut, _, s_gut = pruefe(qmllint, gut)
        f_schlecht, _, s_schlecht = pruefe(qmllint, schlecht)
        _, _, s_fehlt = pruefe(os.path.join(tmp, "gibt-es-nicht"), gut)
    ok = True
    if s_gut or f_gut:
        ok = False
        print(f"Selbsttest: Die gültige Datei besteht nicht ({s_gut or f_gut}).")
    if s_schlecht or not f_schlecht:
        ok = False
        print(f"Selbsttest: Der fehlerhafte Testfall wird nicht als Fehler erkannt ({s_schlecht or 'keine Meldung'}).")
    if not s_fehlt:
        ok = False
        print("Selbsttest: Ein fehlendes qmllint gilt als bestandene Prüfung.")
    if ok:
        print(f"Selbsttest bestanden: gültige Datei in Ordnung, fehlerhafter Testfall erkannt ({f_schlecht[0][2].split(': ', 1)[-1]}), fehlendes qmllint bemerkt.")
    return 0 if ok else 2


def main(argv):
    qmllint = "/usr/lib/qt6/bin/qmllint"
    if len(argv) >= 2 and argv[0] == "--qmllint":
        qmllint, argv = argv[1], argv[2:]
    if argv == ["--selbsttest"]:
        return selbsttest(qmllint)
    if not argv or argv[0].startswith("-"):
        print(__doc__)
        return 2
    return laufe(qmllint, argv)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
