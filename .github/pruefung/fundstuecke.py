#!/usr/bin/env python3
"""Prüft die Fundstücke von MikOS Cockpit (apps/mikos-cockpit/core/data/fundstuecke.txt) gegen GitHub.

Für jeden Eintrag mit Quelltext bei GitHub: Gibt es das Repo noch, ist es archiviert, welche Lizenz nennt es?
Für jeden Eintrag mit „AppImage | ja“: Hat das neueste Release (dasselbe, das Software › AppImages nimmt:
/releases/latest, also ohne Vorabfassungen) ein AppImage für x86_64? Einträge mit „nein“ werden ebenfalls
angesehen – findet sich dort inzwischen ein AppImage, meldet das Skript es als Hinweis.

Aufruf: python3 .github/pruefung/fundstuecke.py [--stand ZIEL [--alt ALT]] [Datei]   (Token aus GITHUB_TOKEN, sonst
ohne – dann gilt die Grenze von 60 Anfragen je Stunde). Ausgabe als Tabelle; Rückgabe 1, wenn ein „ja“ nicht (mehr)
stimmt oder ein Repo fehlt. Netzfehler zählen nicht als Fehler, sondern als „nicht erreichbar“.

--stand schreibt das neueste Release je Projekt als JSON nach ZIEL. MikOS Cockpit liest diese Datei höchstens einmal
am Tag (core/src/finds.rs, parse_state) und zeigt daraus Fassung und Tag. Ist ein Projekt gerade nicht erreichbar,
bleibt sein Eintrag aus --alt stehen.
"""

import json
import os
import re
import sys
import time
import urllib.error
import urllib.request
from datetime import datetime

DATEI = "apps/mikos-cockpit/core/data/fundstuecke.txt"
GITHUB = re.compile(r"^https://github\.com/([A-Za-z0-9_.-]+)/([A-Za-z0-9_.-]+)/?$")
FREMDE_ARCH = re.compile(r"aarch64|arm64|armhf|armv7|i[36]86|riscv|ppc64|s390x", re.I)


def holen(pfad):
    kopf = {"Accept": "application/vnd.github+json", "User-Agent": "mikos-fundstuecke"}
    token = os.environ.get("GITHUB_TOKEN", "")
    if token:
        kopf["Authorization"] = "Bearer " + token
    anfrage = urllib.request.Request("https://api.github.com" + pfad, headers=kopf)
    try:
        with urllib.request.urlopen(anfrage, timeout=20) as antwort:
            return antwort.status, json.load(antwort)
    except urllib.error.HTTPError as fehler:
        return fehler.code, None
    except (urllib.error.URLError, TimeoutError, OSError):
        return 0, None


def appimages(release):
    namen = [a.get("name", "") for a in release.get("assets", [])]
    return [n for n in namen if n.lower().endswith(".appimage") and not FREMDE_ARCH.search(n)]


def eintraege(datei):
    with open(datei, encoding="utf-8") as f:
        for zeile in f:
            zeile = zeile.strip()
            if not zeile or zeile.startswith("#") or zeile.startswith("@"):
                continue
            felder = [t.strip() for t in zeile.split("|")]
            yield felder


def option(argumente, name):
    if name not in argumente:
        return ""
    i = argumente.index(name)
    wert = argumente[i + 1]
    del argumente[i:i + 2]
    return wert


def alter_stand(datei):
    try:
        with open(datei, encoding="utf-8") as f:
            stand = json.load(f)
        return stand["releases"] if stand.get("format") == 1 else {}
    except (OSError, ValueError, KeyError, TypeError):
        return {}


def main():
    argumente = sys.argv[1:]
    ziel, alt = option(argumente, "--stand"), option(argumente, "--alt")
    datei = argumente[0] if argumente else DATEI
    bisher, releases = alter_stand(alt) if alt else {}, {}
    fehler = 0
    for felder in eintraege(datei):
        name, quelle, appimage = felder[1], felder[4], felder[5]
        treffer = GITHUB.match(quelle)
        if not treffer:
            print(f"{name}\t–\t(kein Repo bei GitHub angegeben: {quelle or 'leer'})")
            continue
        besitzer, repo = treffer.groups()
        if quelle in bisher:
            releases[quelle] = bisher[quelle]
        status, info = holen(f"/repos/{besitzer}/{repo}")
        if status == 0:
            print(f"{name}\t?\tnicht erreichbar")
            continue
        if status == 404 and info is None:
            print(f"{name}\tFEHLT\tRepo {besitzer}/{repo} nicht gefunden")
            fehler += 1
            continue
        if info is None:
            print(f"{name}\t?\tAntwort {status}")
            continue
        lizenz = (info.get("license") or {}).get("spdx_id") or "keine Angabe"
        archiv = " ARCHIVIERT" if info.get("archived") else ""
        status, release = holen(f"/repos/{besitzer}/{repo}/releases/latest")
        if status == 200 and release:
            bilder = appimages(release)
            zeit = release.get("published_at") or ""
            datum = zeit[:10]
            if datum:
                sekunden = int(datetime.fromisoformat(zeit.replace("Z", "+00:00")).timestamp())
                releases[quelle] = {"fassung": release.get("tag_name", "?"), "datum": datum, "zeit": sekunden}
            stand = f"{release.get('tag_name', '?')} vom {datum}, {len(release.get('assets', []))} Dateien"
            if appimage == "ja" and not bilder:
                print(f"{name}\tFEHLER\t{stand} – kein AppImage für x86_64 · {lizenz}{archiv}")
                fehler += 1
            elif appimage != "ja" and bilder:
                print(f"{name}\tHINWEIS\t{stand} – hat jetzt ein AppImage: {bilder[0]} · {lizenz}{archiv}")
            else:
                print(f"{name}\tok\t{stand}{' – ' + bilder[0] if bilder else ''} · {lizenz}{archiv}")
        elif status == 404:
            releases.pop(quelle, None)
            status, alle = holen(f"/repos/{besitzer}/{repo}/releases?per_page=3")
            vorab = [r.get("tag_name", "?") for r in (alle or []) if r.get("prerelease")]
            zusatz = f" (nur Vorabfassungen: {', '.join(vorab)})" if vorab else ""
            if appimage == "ja":
                print(f"{name}\tFEHLER\tkein Release{zusatz} · {lizenz}{archiv}")
                fehler += 1
            else:
                print(f"{name}\tok\tkein Release{zusatz} · {lizenz}{archiv}")
        else:
            print(f"{name}\t?\tRelease: Antwort {status}")
        if archiv and appimage == "ja":
            fehler += 1
    if ziel:
        with open(ziel, "w", encoding="utf-8") as f:
            json.dump({"format": 1, "zeit": int(time.time()), "releases": releases}, f, ensure_ascii=False, indent=1, sort_keys=True)
            f.write("\n")
    print(f"\n{fehler} Fehler" if fehler else "\nalles in Ordnung")
    return 1 if fehler else 0


if __name__ == "__main__":
    sys.exit(main())
