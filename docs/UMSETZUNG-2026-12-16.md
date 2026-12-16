# Technischer Umsetzungsauftrag vom 16.12.2026 – Fortschritt

Grundlage: der Umsetzungsauftrag aus einer statischen Prüfung (Technical Review, 16.12.2026), von Mike am
16.12. freigegeben – in der hier genannten Reihenfolge, mit Probe-ISOs ohne Veröffentlichung. Jeder Befund
wurde vor der Umsetzung am Quelltext nachgeprüft (Stand: `mikos` c0a729d, `mikos-repo` f4bb54d).

Nicht Teil des Auftrags: das Signieren der Pakete (Warteliste).

## Übersicht

Statuswerte: Offen · In Bearbeitung · Implementiert · Getestet · Abgeschlossen · Blockiert · Bereits behoben.
Abgeschlossen ist ein Punkt erst, wenn er umgesetzt ist und die genannten Tests bestanden hat.

| ID | Status | Änderungen | Tests | Ergebnis |
|---|---|---|---|---|
| P1-001 | Offen | | | |
| P1-002 | Offen | | | |
| P1-003 | Implementiert | `build.sh` legt jede Quelle aus `sources.conf` auf den vorab festgehaltenen Commit fest und gleicht am Ende die Commits ab, die makepkg selbst geladen hat (Vela); `build-iso.sh` ermittelt den Commit vor dem Klonen, baut genau ihn und schreibt ihn nach `iso-state.txt` und in die Beschreibung des Release | lokal nachgestellt: Abgleich berichtigt einen überholten Eintrag; unbekannter Commit bricht ab | Paketbau steht aus; ISO-Teil mit Schritt 6 |
| P1-004 | Offen | | | |
| P2-001 | Implementiert | `pruefen.yml`: Mit Token ist jede Antwort außer 204 ein Fehler des Laufs, mit Grund je Antwort (401, 403, 404, 422, keine Antwort); ohne Token weiter nur ein Hinweis | Schritt mit nachgestelltem curl: 204 → 0; 401, 403, keine Antwort → 1; ohne Token → 0 | Lauf auf GitHub steht aus |
| P2-002 | Implementiert | `.github/pruefung/qml-pruefen.py` wertet das Ergebnis von qmllint als JSON aus; fehlerhafter Testfall `qml-fehlerhaft.txt`; Selbsttest vor jeder Prüfung | lokal (qmllint 6.4): Selbsttest bestanden, 40 Dateien in Ordnung, fehlerhafte Datei → Rückgabe 1, fehlendes qmllint → gestört | Lauf auf GitHub (neueres qmllint) steht aus |
| P2-003 | Offen | | | |
| P2-004 | Offen | | | |
| P3-001 | Implementiert | Verweis in der Beschreibung des ISO-Release zeigt auf `main` statt `arch`; weitere Verweise auf `arch` gibt es in beiden Repos nicht (außer in Geschichte und Archiv) | Suche in beiden Repos | wirkt beim nächsten ISO |
| P3-002 | Implementiert | Kopf von `build.yml` neu: Aufgabe jedes Jobs, alle Auslöser, Zeitplan alle sechs Stunden; README von `mikos-repo` angeglichen | Abgleich mit den Job-Namen und `on:` | – |
| P3-003 | Offen | | | |
| P3-004 | Offen | | | |

## Abweichungen vom Auftrag (mit Mike abgestimmt)

- **Reihenfolge:** erst die kleinen Korrekturen und P1-003, dann P2-004, P1-001, P2-003, P1-004, P1-002, zuletzt
  die Dokumente – weil P1-002 auf der Start-Probe aus P1-004 aufbaut und die ersten Schritte wenig kosten.
- **P3-003:** Die Nennungen von CachyOS in `LIZENZEN.md` sind Herkunftsangaben für übernommenes Material und bleiben.
- **P3-004:** Eine Firewall-Verwaltung hat MikOS Cockpit nicht (nur Anzeige); beschrieben wird, was es gibt.
- **P1-002:** Die verbindliche Probe wird einmal wiederholt und bekommt einen Schalter „trotzdem veröffentlichen“,
  der im Release vermerkt wird – QEMU läuft auf den Rechnern von GitHub ohne Beschleunigung.
- **namcap:** als Bericht, nicht als Hürde.

## Einzelheiten je Arbeitspaket

### P1-003 – fester Quellstand

Vorher: `source-state.sh` hielt die Commits fest, danach klonte `build.sh` den Zweig. Ein Commit dazwischen
wurde gebaut, in `state.txt` stand aber der ältere. Jetzt wird nach dem Klonen der festgehaltene Commit
ausgecheckt; fehlt er (Zweig neu geschrieben), bricht der Bau ab. Für Quelltext, den ein PKGBUILD selbst holt
(Vela-Fork, Limine-Werkzeuge über eine Marke), lädt makepkg zum Zeitpunkt des Baus – dort wird am Ende
nachgesehen, welcher Commit wirklich geladen wurde, und `state.txt` berichtigt. In beiden Fällen nennt die
Ablage den Stand, aus dem gebaut wurde.

Im Auftrag verlangte Tests, die sich nur nachstellen lassen: „neuer Commit während des Baus“ (lokal mit zwei
Commits nachgestellt) und „nicht mehr verfügbarer Commit“ (lokal: `git checkout` scheitert, der Bau bricht ab).

### P2-002 – QML-Prüfung

Der Rückgabewert von qmllint taugt im Ablauf „Prüfen“ nicht als Maßstab: Die Bausteine der App sind dort nicht
übersetzt, qmllint meldet deshalb für jede Datei Warnungen zu Importen und endet ungleich 0. Ausgewertet wird
die Art jeder Meldung; alles außer Warnung und Hinweis ist ein Fehler, ebenso ein qmllint, das gar nicht lief.
Ob eine Seite mit allen Bausteinen ohne Warnung lädt, prüft weiterhin der Paketbau (`check()` im PKGBUILD).
