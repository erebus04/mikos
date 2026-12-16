#!/usr/bin/env python3
"""Prüft die Versionslogik der MikOS-Pakete (packages/*/PKGBUILD) – für den Ablauf „Prüfen“ (pruefen.yml).

    paketversionen.py [--veroeffentlicht DATEI]

Hintergrund: Die Version eines Pakets zählt die Commits, die bestimmte Pfade anfassen
(`git rev-list --count HEAD -- <Pfade>` in pkgver()). Der Paketbau behält bei gleicher Version die schon
veröffentlichte Datei. Fehlt in der Pfadliste ein Ordner, aus dem das Paket Dateien nimmt, bekäme eine
Änderung dort keine neue Version – sie käme nie auf die Rechner, und kein Lauf würde rot. Umgekehrt darf die
Zählung nie sinken: pacman hielte die neue Fassung für älter.

Geprüft wird:

 1. Abdeckung: Jeder Pfad des Repos, den ein PKGBUILD außerhalb von pkgver() und check() liest, wird von
    seiner Zählung erfasst. (check() liest nur Prüfdaten, die nicht ins Paket gehen.)
 2. Verhalten, in einer Kopie des Repos mit echten Commits:
    - eine Änderung außerhalb aller gezählten Pfade ändert keine Version,
    - eine Änderung an einer Datei, die ein Paket liest, erhöht genau dessen Zählung um eins – und die
      eines anderen Pakets nur, wenn auch dieses den Pfad zählt.
 3. Mit --veroeffentlicht (Zeilen „Paket Version“ aus der Paketquelle): Keine Zählung liegt unter der
    veröffentlichten, und die Version von MikOS Cockpit aus Cargo.toml ist nicht kleiner.

Rückgabe: 0 in Ordnung, 1 Fehler, 2 die Prüfung ließ sich nicht ausführen.
"""
import os
import re
import shlex
import subprocess
import sys
import tempfile

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
MARKE = "\x00WURZEL\x00"


def git(args, cwd):
    return subprocess.run(["git", "-c", "safe.directory=*", "-c", "user.name=Prüfung", "-c", "user.email=pruefung@example.invalid", *args],
                          cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


def funktionen(text):
    """Zerlegt einen PKGBUILD in {Name: Rumpf} der Funktionen und den Rest außerhalb."""
    teile, rest, name, rumpf = {}, [], None, []
    for zeile in text.splitlines():
        if name is None:
            m = re.match(r"^([A-Za-z_][A-Za-z0-9_]*)\(\)\s*\{", zeile)
            if m:
                name, rumpf = m.group(1), []
            else:
                rest.append(zeile)
        elif zeile.startswith("}"):
            teile[name] = "\n".join(rumpf)
            name = None
        else:
            rumpf.append(zeile)
    return teile, "\n".join(rest)


def paket(name):
    """Gibt (Einschlüsse, Ausschlüsse, gelesene Pfade) eines Pakets zurück – Pfade ab der Wurzel des Repos."""
    eigen = f"packages/{name}"
    text = open(os.path.join(ROOT, eigen, "PKGBUILD"), encoding="utf-8").read()
    teile, rest = funktionen(text)
    if "pkgver" not in teile:
        raise ValueError(f"{name}: kein pkgver() – die Version stünde fest und stiege nie von selbst")
    m = re.search(r'git\s+-C\s+"\$(_root|startdir)"\s+rev-list\s+--count\s+HEAD\s+--\s+([^)\n]+?)\)', teile["pkgver"])
    if not m:
        raise ValueError(f"{name}: in pkgver() steht keine Zählung der Form git -C \"$_root\" rev-list --count HEAD -- <Pfade>")
    basis = "" if m.group(1) == "_root" else eigen
    ein, aus = [], []
    for spec in shlex.split(m.group(2).replace('2>', ' 2>').split(" 2>")[0]):
        ziel = aus if spec.startswith(":!") else ein
        pfad = spec[2:] if spec.startswith(":!") else spec
        pfad = os.path.normpath(os.path.join(basis, pfad)) if (basis or pfad != ".") else pfad
        ziel.append("" if pfad == "." else pfad)
    # Variablen der obersten Ebene, die auf die Wurzel des Repos zeigen ($_root, $_app, $_theme …)
    werte = {"startdir": MARKE + eigen, "_root": MARKE}
    for _ in range(4):
        for var, wert in re.findall(r'^(_[A-Za-z0-9_]+)="([^"\n]*)"\s*$', rest, flags=re.M):
            if var == "_root":
                continue
            neu = re.sub(r"\$\{?([A-Za-z_][A-Za-z0-9_]*)\}?", lambda v: werte.get(v.group(1), v.group(0)), wert)
            if MARKE in neu:
                werte[var] = neu
    quelltext = rest + "\n" + "\n".join(r for f, r in teile.items() if f not in ("pkgver", "check"))
    quelltext = re.sub(r"\$\{?([A-Za-z_][A-Za-z0-9_]*)\}?", lambda v: werte.get(v.group(1), v.group(0)), quelltext)
    gelesen = set()
    for m in re.finditer(re.escape(MARKE) + r'"?/?([A-Za-z0-9_.\-/*]*)(.?)', quelltext):
        pfad, danach = m.group(1), m.group(2)
        if "*" in pfad:                      # Muster: der Ordner davor
            pfad = pfad.split("*", 1)[0].rsplit("/", 1)[0] if "/" in pfad.split("*", 1)[0] else ""
        elif danach == "$" and not pfad.endswith("/"):   # Name aus einer Variablen: der Ordner davor
            pfad = pfad.rsplit("/", 1)[0] if "/" in pfad else ""
        pfad = os.path.normpath(pfad) if pfad else ""
        if pfad in ("", "."):
            continue                         # die Wurzel selbst (git -C "$_root" …) ist kein Lesen einer Datei
        gelesen.add(pfad)
    gelesen.add(eigen)                       # PKGBUILD, .install und Dateien aus source=() im eigenen Ordner
    return ein, aus, sorted(gelesen)


def erfasst(pfad, ein, aus):
    unter = lambda p, o: o == "" or p == o or p.startswith(o + "/")
    return any(unter(pfad, e) for e in ein) and not any(unter(pfad, a) for a in aus)


def zaehlung(repo, ein, aus):
    return int(git(["rev-list", "--count", "HEAD", "--", *[e or "." for e in ein], *[f":!{a}" for a in aus]], repo))


def teile_der_version(version):
    return [int(t) if t.isdigit() else t for t in re.findall(r"\d+|[A-Za-z]+", version)]


def main(argv):
    veroeffentlicht = {}
    if len(argv) == 2 and argv[0] == "--veroeffentlicht":
        for zeile in open(argv[1], encoding="utf-8"):
            teile = zeile.split()
            if len(teile) == 2:
                veroeffentlicht[teile[0]] = teile[1]
    elif argv:
        print(__doc__)
        return 2
    namen = sorted(n for n in os.listdir(os.path.join(ROOT, "packages")) if os.path.isfile(os.path.join(ROOT, "packages", n, "PKGBUILD")))
    fehler, pakete = [], {}
    for name in namen:
        try:
            pakete[name] = paket(name)
        except ValueError as e:
            fehler.append(str(e))
    # 1. Abdeckung
    for name, (ein, aus, gelesen) in pakete.items():
        for pfad in gelesen:
            if not os.path.exists(os.path.join(ROOT, pfad)):
                fehler.append(f"{name}: liest {pfad}, das es im Repo nicht gibt")
            elif not erfasst(pfad, ein, aus):
                fehler.append(f"{name}: liest {pfad}, zählt es aber nicht mit – eine Änderung dort bekäme keine neue Version")
        zahl = zaehlung(ROOT, ein, aus)
        print(f"{name}: Zählung {zahl}; zählt {' '.join(e or '.' for e in ein)}{''.join(' ohne ' + a for a in aus)}; liest {len(gelesen)} Pfade")
    # 2. Verhalten in einer Kopie
    with tempfile.TemporaryDirectory() as tmp:
        kopie = os.path.join(tmp, "repo")
        try:
            git(["clone", "-q", "--no-hardlinks", ROOT, kopie], tmp)
        except subprocess.CalledProcessError as e:
            print(f"Die Kopie des Repos ließ sich nicht anlegen: {e.stderr.strip()}")
            return 2
        stand = lambda: {n: zaehlung(kopie, p[0], p[1]) for n, p in pakete.items()}

        def aendern(pfad, grund):
            with open(os.path.join(kopie, pfad), "a", encoding="utf-8") as f:
                f.write("\n")
            git(["add", "--", pfad], kopie)
            git(["commit", "-q", "-m", grund], kopie)

        vorher = stand()
        frei = "docs/STAND.md"
        if any(erfasst(frei, p[0], p[1]) for p in pakete.values()):
            fehler.append(f"{frei} sollte von keinem Paket gezählt werden (Probe für „unveränderte Quellen“)")
        else:
            aendern(frei, "Probe: außerhalb aller Pakete")
            nachher = stand()
            if nachher != vorher:
                fehler.append(f"Eine Änderung an {frei} ändert Paketversionen: {vorher} → {nachher}")
            else:
                print(f"Änderung an {frei}: keine Version ändert sich")
            vorher = nachher
        for name, (ein, aus, gelesen) in pakete.items():
            # je gelesenem Pfad eine Datei ändern (bei Ordnern die erste, die git kennt)
            for pfad in gelesen:
                dateien = git(["ls-files", "--", pfad], kopie).splitlines()
                dateien = [d for d in dateien if not os.path.islink(os.path.join(kopie, d))]
                if not dateien:
                    continue
                datei = dateien[0]
                aendern(datei, f"Probe: {name} liest {pfad}")
                nachher = stand()
                for anderes, (e2, a2, _) in pakete.items():
                    soll = vorher[anderes] + (1 if erfasst(datei, e2, a2) else 0)
                    if nachher[anderes] != soll:
                        fehler.append(f"Änderung an {datei} (gelesen von {name}): Zählung von {anderes} ist {nachher[anderes]}, erwartet {soll}")
                if nachher[name] != vorher[name] + 1:
                    fehler.append(f"Änderung an {datei}: {name} liest die Datei, seine Zählung steigt aber nicht ({vorher[name]} → {nachher[name]})")
                vorher = nachher
        print(f"Verhalten geprüft: je gelesenem Pfad eine Änderung in einer Kopie ({sum(len(p[2]) for p in pakete.values())} Pfade)")
    # 3. Vergleich mit der Paketquelle
    if veroeffentlicht:
        for name, (ein, aus, _) in pakete.items():
            alt = veroeffentlicht.get(name)
            if alt is None:
                print(f"{name}: noch nicht veröffentlicht")
                continue
            marke = "m" if name == "mikos-vela" else "r"
            m = re.search(rf"(?:^|\.){marke}(\d+)(?:\.|-|$)", alt)
            if not m:
                fehler.append(f"{name}: In der veröffentlichten Version {alt} steht keine Zählung „{marke}<Zahl>“")
                continue
            zahl = zaehlung(ROOT, ein, aus)
            if zahl < int(m.group(1)):
                fehler.append(f"{name}: Die Zählung ist {zahl}, veröffentlicht ist {alt} – die Version würde sinken, pacman nähme das Paket nicht")
            else:
                print(f"{name}: veröffentlicht {alt}, Zählung jetzt {zahl}")
        alt = veroeffentlicht.get("mikos-cockpit", "")
        cargo = open(os.path.join(ROOT, "apps/mikos-cockpit/Cargo.toml"), encoding="utf-8").read()
        m = re.search(r'^\[workspace\.package\][^\[]*?^version\s*=\s*"([0-9.]+)"', cargo, flags=re.M | re.S)
        if alt and m and teile_der_version(m.group(1)) < teile_der_version(alt.split(".r")[0]):
            fehler.append(f"mikos-cockpit: Cargo.toml nennt {m.group(1)}, veröffentlicht ist {alt}")
    else:
        print("Vergleich mit der Paketquelle: nicht geprüft (keine Liste angegeben)")
    for f in fehler:
        print(f"FEHLER: {f}")
    print(f"{len(pakete)} Pakete geprüft, {len(fehler)} Fehler.")
    return 1 if fehler else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
