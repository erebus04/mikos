#!/usr/bin/env python3
"""Prüft QML-Dateien mit qmllint – für den Ablauf „Prüfen“ (pruefen.yml).

    qml-pruefen.py [--qmllint PFAD] DATEI.qml …      Dateien prüfen
    qml-pruefen.py [--qmllint PFAD] --selbsttest      prüfen, dass diese Prüfung Fehler wirklich bemerkt

Ausgewertet werden der Rückgabewert von qmllint und sein Ergebnis als JSON (gemessen mit qmllint 6.12.1 von
Arch, Probe 49801446805):

  - Rückgabe 0: Die Datei ist lesbar; Warnungen können trotzdem da sein.
  - Rückgabe 255 und eine Meldung mit der Kennung „syntax“: Fehler in der Schreibweise.
  - Jede Meldung hat eine Kennung (Kategorie). Die Bausteine der App (Modul io.github.erebus04.mikoscockpit,
    Kirigami) sind im Ablauf „Prüfen“ nicht da – sie entstehen erst beim Übersetzen. Deshalb meldet qmllint
    für jede Seite Warnungen der Kategorien in OHNE_BAUSTEINE; sie sagen hier nichts aus und werden nur
    gezählt. (Ob eine Seite mit allen Bausteinen ohne Warnung lädt, prüft der Paketbau: check() im PKGBUILD
    von mikos-cockpit lädt jede Seite und bricht bei jeder QML-Meldung ab.)
  - Jede andere Kategorie ist eine echte Auffälligkeit im eigenen Code und gilt als Fehler – sie ist zu
    beheben oder, mit Begründung, in ERLAUBT aufzunehmen.
  - Liefert qmllint keine lesbare Ausgabe oder eine Rückgabe ungleich 0 ohne erkennbaren Grund, ist das
    ebenfalls ein Fehler – eine Prüfung, die nicht lief, gilt nicht als bestanden.

Ältere Fassungen von qmllint (6.4) kennen keine Kennungen und enden auch bei bloßen Import-Warnungen mit 255;
dort zählt die Art der Meldung („critical“ = Fehler in der Schreibweise).

Rückgabe: 0 in Ordnung, 1 Fehler in einer Datei, 2 die Prüfung selbst ließ sich nicht ausführen.
"""
import json
import os
import subprocess
import sys
import tempfile

# Arten von Meldungen, die für sich kein Fehler sind
HARMLOS = {"warning", "info", "hint"}
# Kategorien, die im Ablauf „Prüfen“ nur daran liegen, dass die Bausteine der App nicht übersetzt sind
OHNE_BAUSTEINE = {"import", "unresolved-type", "missing-property", "unqualified", "missing-type", "unresolved-alias",
                  "import-file-selector", "restricted-type", "incompatible-type", "unused-imports"}
# Kategorien, die bewusst hingenommen werden: Kennung → Begründung (leer: keine)
ERLAUBT = {
    # Eine Bindung soll neu rechnen, wenn sich ein Zähler ändert; dafür steht er als bloße Anweisung am Anfang
    # des Blocks („backend.revision“, „printerTick“). Gewollt – und im Paketbau ohne Meldung.
    "confusing-expression-statement": "Abhängigkeit einer Bindung als bloße Anweisung",
    # Delegaten eines Repeaters mit „required property … modelData“: Der Repeater setzt die Eigenschaft; qmllint
    # sieht das nicht, weil es den Typ des Delegaten (Kirigami.InlineMessage) hier nicht kennt.
    "required": "modelData setzt der Repeater",
}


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
    kennungen = False
    for eintrag in eintraege:
        for m in eintrag.get("warnings", []):
            art = str(m.get("type", "")).lower()
            kennung = m.get("id") or ""
            kennungen = kennungen or bool(kennung)
            zeile = f"{datei}:{m.get('line', '?')}:{m.get('column', '?')}: {m.get('message', '')}"
            if kennung == "syntax" or art not in HARMLOS:
                fehler.append((kennung or art or "unbekannt", zeile))
            elif kennung and kennung not in OHNE_BAUSTEINE and kennung not in ERLAUBT:
                fehler.append((kennung, zeile))
            else:
                warnungen.append((kennung, zeile))
    # Rückgabe ungleich 0 ohne erkannten Fehler: Mit Kennungen (qmllint ab 6.5) heißt 0 „lesbar“ – alles andere
    # darf nicht durchgehen. Ohne Kennungen (6.4) endet qmllint auch bei Import-Warnungen mit 255.
    if lauf.returncode != 0 and not fehler and (kennungen or not warnungen or lauf.returncode != 255):
        return [], warnungen, f"qmllint endete mit der Rückgabe {lauf.returncode}, ohne dass eine Meldung den Grund nennt"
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
        for kennung, _ in warnungen:
            arten[kennung or "ohne Kennung"] = arten.get(kennung or "ohne Kennung", 0) + 1
        zusatz = ", ".join(f"{n}× {k}{' (erlaubt)' if k in ERLAUBT else ''}" for k, n in sorted(arten.items())) if arten else "keine"
        if fehler:
            schlecht += 1
            print(f"FEHLER   {datei}")
            for kennung, zeile in fehler:
                print(f"           [{kennung}] {zeile}")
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
        print(f"Selbsttest bestanden: gültige Datei in Ordnung, fehlerhafter Testfall erkannt ({f_schlecht[0][1].split(': ', 1)[-1]}), fehlendes qmllint bemerkt.")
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
