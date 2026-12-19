# Dokumentation

Was wo steht. Verbindlich ist immer der Quelltext; diese Dokumente beschreiben ihn.

## Was jetzt gilt

| Dokument | Inhalt | Für wen |
|---|---|---|
| [STAND.md](STAND.md) | Kurzfassung des Projekts: Repos, Weg einer Änderung auf die Rechner, was MikOS Cockpit kann, was geprüft ist, Warteliste und offene Punkte | alle, die hier weiterarbeiten |
| [VORGABEN.md](VORGABEN.md) | die verbindlichen Grundeinstellungen (`defaults.conf`), die Regeln für Werkzeuge und App, die Wortliste für Texte | wer etwas am Aussehen oder an Texten ändert |
| [SICHERHEIT.md](SICHERHEIT.md) | wie MikOS Cockpit gebaut ist, wo es Systemrechte braucht, wovor es schützt, was bewusst offen bleibt | wer etwas an Eingriffen ins System ändert |
| [LIZENZEN.md](LIZENZEN.md) | Lizenz von MikOS, was von anderen stammt, wo der Quelltext zu jedem Paket liegt, Marken | wer etwas weitergibt |
| [SYMBOLE.md](SYMBOLE.md) | das eigene Icon-Theme und die Mauszeiger: Idee, Bestand, Namen, wie sie erzeugt werden | wer Icons ergänzt |
| [DEPENDABOT.md](DEPENDABOT.md) | was Dependabot überwacht und was dazu in GitHub einzustellen ist | Mike |

Dazu gehören, außerhalb dieses Ordners:

| Dokument | Inhalt |
|---|---|
| [README des Repos](../README.md) | Einstieg: was MikOS ist, Bilder, Installieren |
| [iso/README.md](../iso/README.md) | das ISO: Aufbau, Bauen, Testen am Rechner und in einer VM, wie der Installer vorgeht |
| [apps/mikos-cockpit/README.md](../apps/mikos-cockpit/README.md) | die App: was sie kann, Aufbau, Bauen und Prüfen |
| [README von mikos-repo](https://github.com/erebus04/mikos-repo#readme) | Paketquelle und ISO: wie gebaut und geprüft wird |

## Testen

| Dokument | Inhalt |
|---|---|
| [Checkliste „ISO-Test“](https://github.com/erebus04/mikos/issues/new?template=iso-test.md) | Protokoll zum Abhaken für ein neues ISO (Issue-Vorlage – in Dateien lassen sich Kästchen auf GitHub nicht anklicken) |
| [VELA-TEST.md](VELA-TEST.md) | Vela auf MikOS ausprobieren; dazu die [Checkliste „Vela-Test“](https://github.com/erebus04/mikos/issues/new?template=vela-test.md) |

## Berichte

Aufnahmen eines Tages: was geprüft wurde, was gefunden, was daraufhin geändert. Sie werden nicht
nachgeführt – was daraus heute gilt, steht in den Dokumenten oben.

| Bericht | Inhalt |
|---|---|
| [APP-PRUEFUNG-2026-12-19.md](berichte/APP-PRUEFUNG-2026-12-19.md) | MikOS Cockpit 0.41.0: Durchsicht von Code und Gestaltung – fünf Fehler, Robustheit, Aufräumen, fünfzehn Punkte zur Gestaltung; Vorschläge, nichts davon umgesetzt |
| [ANMELDUNG-2026-12-18.md](berichte/ANMELDUNG-2026-12-18.md) | Anmeldebildschirm: X-Server-Fehler bei Arch, SDDM unter Wayland, Prüfung des Plasma Login Managers, Umbauplan in vier Stufen und was am selben Tag umgesetzt wurde |
| [IDEEN-2026-12-18.md](berichte/IDEEN-2026-12-18.md) | Ideensammlung: zehn Vorschläge für Erweiterungen (Update-Ampel, Nacharbeiten, Zustand, Sicherung …); 1 bis 6 sind mit 0.40.0 und 0.41.0 gebaut |
| [PAKETE-2026-12-17.md](berichte/PAKETE-2026-12-17.md) | was MikOS installiert und woran es hängt (Anlass: tesseract); Kandidaten zum Weglassen und was davon umgesetzt ist |
| [REVIEW-2026-12-17.md](berichte/REVIEW-2026-12-17.md) | Durchsicht des ganzen Projekts nach allen Umbauten: Befunde, was behoben ist, was offen bleibt; neue Einstiegsseiten |
| [FINDINGS-2026-12-17.md](berichte/FINDINGS-2026-12-17.md) | ergänzende Quellcode-Findings und FIRMWARE-001, Stand je Finding; Nachtrag Flatpak-Updates (0.35.3) |
| [UMSETZUNG-2026-12-16.md](berichte/UMSETZUNG-2026-12-16.md) | Technischer Umsetzungsauftrag: zwölf Arbeitspakete, Stand je Paket, Abschlussbericht |
| [PRUEFUNG-2026-12-16.md](berichte/PRUEFUNG-2026-12-16.md) | Gesamtprüfung: Code, Anzeigen, Abläufe, App – Themen und Lösungswege |

## Nachschlagen

| Ordner oder Dokument | Inhalt |
|---|---|
| [GESCHICHTE.md](GESCHICHTE.md) | wie es dazu kam: die CachyOS-Zeit, die Umstellung auf Arch, was jede Fassung der App brachte. Vieles darin ist überholt – hier nachschlagen, wenn die Frage „warum ist das so?“ lautet |
| [archiv/](archiv/README.md) | Dokumente eines früheren Stands, die nicht mehr gepflegt werden |
| [bilder/](bilder/README.md) | die Bildschirmfotos der Einstiegsseiten und woher sie stammen |
