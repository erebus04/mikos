# MikOS Cockpit: Durchsicht von Code und Gestaltung (19.12.2026)

Anlass: Mikes Bitte vom 19.12.2026, die App vollständig zu prüfen – Code und Gestaltung, mit Vorschlägen zum
Aufräumen, Verbessern und zu Fehlern. Stand: MikOS Cockpit 0.41.0 (`9d4da5f`). **Geändert ist nichts** – dies ist
die Liste, über die Mike entscheidet.

Dies ist eine Aufnahme dieses Tages und wird nicht nachgeführt; was daraus gilt, steht in [STAND.md](../STAND.md).

## Kurzfassung

- **Fünf Fehler**, alle klein zu beheben – der wichtigste: Nach einem Eingriff zeigt der Reiter Zustand den alten
  Stand (A1), und Kopfzeile und Startseite widersprechen sich darin, ob alles in Ordnung ist (A2).
- **Fünf Punkte zu Robustheit und Tempo** – vor allem: Keine Abfrage hat eine Zeitgrenze; antwortet ein Programm
  nicht, dreht sich die Seite für immer (B1).
- **Neun Punkte zum Aufräumen** – der größte: Der Selbsttest macht mehr als die Hälfte von `Main.qml` aus (C1).
- **Fünfzehn Punkte zur Gestaltung** – am auffälligsten: „Was ist neu“ belegt auf der Startseite die halbe
  Fensterhöhe (D1), und die Seiten sprechen zwei Gestaltungssprachen (D2).
- **Ohne Befund:** Sicherheitsmeldungen zu den Rust-Bausteinen, Abbruchstellen im Code, die Wortliste, der Umgang
  mit Texten und Adressen aus dem Netz, das Verhalten in einem leeren System.

## Was geprüft wurde und wie

| Bereich | Wie |
|---|---|
| Rust-Kern (24 400 Zeilen, 41 Dateien) | `cargo test` (235 Tests: 234 bestanden, einer übersprungen), `clippy` für Kern (sauber) und App (drei Hinweise, C9), `cargo audit` (71 Bausteine, keine Meldung); Suche nach Abbruchstellen, Merkzetteln, mehrfach vorhandenen und ungenutzten Funktionen; alle Programmaufrufe aufgelistet und auf Zeitgrenzen und Sprache der Ausgabe durchgesehen. Ganz gelesen: `run.rs`, die Teile von 0.40/0.41 (`health.rs`, `hibernate.rs`, Auszüge aus `news.rs`, `ampel.rs`) |
| Brücke zur Oberfläche (4 100 Zeilen) | `app/src/system.rs` ganz gelesen; in allen Dateien nachgesehen, was im Faden der Oberfläche läuft |
| QML-Seiten (12 300 Zeilen, 37 Dateien) | gemeinsame Bausteine und die System-Seite mit ihren Teilen gelesen; Suche nach festen Farben, Maßen, Schriftgrößen, ungenutzten Funktionen und Eigenschaften, Beschriftungen, Tastaturkürzeln; Verwendung der Bausteine je Seite gezählt |
| Werkzeug `system-aendern` (1 541 Zeilen) | Kopf, Grundeinstellungen und Verteiler gelesen; die Befehle von 0.40/0.41 sind am Vortag in der VM echt gelaufen |
| Am Bild | elf Bilder einer frischen Installation mit 0.41.0 (Lauf 50460218673 in `mikos-repo`, 1280 × 800): Start (auch im Fenster der Vorgabegröße), Software, System (Zustand, Kernel & Start, Hardware, Updates), Drucker, Theme (hell und Mitternacht), Wallpaper (Fjord). „Mein Desktop“ nur am Bild vom 17.12. (0.35.5) |
| Ausprobiert | `--zustand` und `--system` in einem leeren System ohne ein einziges Programm: beide enden ohne Absturz und sagen, was fehlt |

Nicht geprüft: die Seiten Layout, Profile, Vela, AppImages, Installieren und Info am Bild; die Dialoge; das
Verhalten bei schmalem Fenster; Bildschirmleser. Laufzeiten sind nicht gemessen – wo unten „im Faden der
Oberfläche“ steht, ist das am Code gelesen.

## A – Fehler

| Nr. | Befund | Fundstelle | Vorschlag | Aufwand |
|---|---|---|---|---|
| A1 | **Der Reiter Zustand bleibt nach einem Eingriff auf dem alten Stand.** Nach jedem Eingriff liest die App den Stand der System-Seite neu, den Zustand aber nicht. Nach „Monatlich prüfen …“ steht der Knopf deshalb weiter auf „Monatlich prüfen …“, nach „Jetzt prüfen …“ steht dort nicht „läuft gerade“. Oft fällt es nicht auf, weil das Fenster nach der Passwortabfrage neu einliest – aber das Passwort gilt fünf Minuten (`auth_admin_keep`), und der zweite Eingriff kommt ohne Abfrage; außerdem liest die System-Seite beim Wiederkommen nur neu, wenn der Stand älter als eine halbe Minute ist | `app/src/system.rs:322` (nur `system::read`); `Main.qml:85–95` | eine gemeinsame Funktion „Stand und Zustand lesen“, die `load()` und `run()` benutzen | klein |
| A2 | **Kopfzeile und Startseite zählen die Hinweise verschieden – und der Zustand zählt nirgends mit.** Die Kopfzeile rechnet „Neustart empfohlen“ nicht mit, die Kachel „System“ schon: Die Kachel zeigt „1 Hinweis“, oben steht „✓ In Ordnung“. Meldet eine Platte einen Ausfall, steht oben ebenfalls „In Ordnung“ | `Main.qml:189`, `StartPage.qml:39` | die Hinweise an einer Stelle zählen (im Kern, als Liste mit Stufe und Ziel) und Kopfzeile, Kachel und Zustand daraus speisen | klein |
| A3 | **Eine Kachel kann nicht rot werden.** Die Kacheln kennen gut, Hinweis und neutral. „Handeln nötig“ beim Zustand (Platte fällt aus, Dateisystem zählt Fehler) erscheint in derselben Farbe wie „ein Dienst ist gescheitert“ | `StartPage.qml` (Baustein `Tile`, Zeile 373) | vierte Stufe „schlecht“ in Rot; dieselbe Stufe für die Kopfzeile | klein |
| A4 | **„In Ordnung“, obwohl über die Platten nichts bekannt ist.** Antwortet UDisks nicht, lautet das Urteil trotzdem „In Ordnung“ (ausprobiert: `--zustand` nennt „Nicht lesbar: Die Platten ließen sich nicht abfragen“ und davor „Zustand: In Ordnung“). Gibt die Platte keine Selbstauskunft (in der VM), sagt die Kachel „1 Platte, Dateisystem und Dienste ohne Befund“ | `core/src/health.rs:629` (`judge`), `StartPage.qml:369–372` | eigene Aussage „Nicht alles lesbar“ (neutral), und im Kacheltext nur Platten nennen, die Auskunft gegeben haben | klein |
| A5 | **Der Knopf „Sicherung einrichten“ zeigt ein weißes Quadrat statt eines Icons** (am Bild gesehen). `PillButton` malt Icons als einfarbige Maske; das Icon von Kup ist ein farbiges Programm-Icon und wird so zur Fläche | `SystemHealth.qml:252` | ein Linien-Icon nehmen (`document-save-symbolic` wie auf der Kachel) | sehr klein |

## B – Robustheit und Tempo

| Nr. | Befund | Fundstelle | Vorschlag | Aufwand |
|---|---|---|---|---|
| B1 | **Keine Abfrage hat eine Zeitgrenze.** `SystemRunner` wartet auf jedes Programm, bis es endet. Hängt `udisksctl`, `lpstat` oder `busctl` (ein Dienst antwortet nicht), bleibt „Wird gelesen …“ für immer stehen, und „Neu einlesen“ ist gesperrt, weil die Seite sich für beschäftigt hält. Dasselbe gilt für die Suche nach Updates ohne brauchbares Netz (`checkupdates`, `fwupdmgr refresh`, `flatpak remote-ls`). Nur `curl`, `tar`, `vulkaninfo` und die Druckersuche (`ippfind -T`) haben heute eine Grenze | `core/src/run.rs:86` (wartet ohne Frist) | lesende Abfragen mit Frist starten (etwa 20 Sekunden, Suchen im Netz 90) und danach abbrechen; die Seite sagt dann „… antwortet nicht“ statt zu warten | mittel |
| B2 | **Die Startseite fragt die Drucker im Faden der Oberfläche ab** – `lpstat -v` beim Aufbau der Seite und bei jedem Wiederkommen. Solange CUPS antwortet, merkt man nichts; antwortet es zäh, steht das Fenster | `StartPage.qml:57`, `app/src/backend.rs:255` | im Hintergrund lesen und als Eigenschaft liefern, wie den übrigen Stand | klein |
| B3 | **Die Ausgabe eines Eingriffs wird mit jeder Zeile ganz neu gebaut.** Jede Zeile von pacman oder flatpak fügt bis zu 400 Zeilen neu zusammen und setzt den ganzen Text des Felds; bei Fortschrittsanzeigen von flatpak sind das viele Zeilen je Sekunde | `app/src/system.rs:350–359`, `SystemPage.qml` (`logArea`) | Zeilen sammeln und höchstens zehnmal je Sekunde übergeben; im Feld anhängen statt ersetzen | klein |
| B4 | **Die App kann mehrfach laufen.** Nur der Update-Hinweis sorgt dafür, dass es ihn einmal gibt. Ein Klick auf das Icon in der Taskleiste öffnet jedes Mal ein weiteres Fenster, auch wenn eines offen ist – jedes mit eigenem Stand, und beide könnten gleichzeitig einen Eingriff starten | `app/src/hinweis.rs:104–111`, `app/src/main.rs:434–442` (nur der Hinweis prüft `only_instance`) | nur ein Fenster: das vorhandene nach vorn holen und zur gewünschten Seite schalten (über D-Bus) | mittel |
| B5 | **Das Protokoll eines Dienstes wird im Faden der Oberfläche gelesen** (`journalctl` beim Klick auf „Protokoll“). Bei großem Journal kann das spürbar sein | `app/src/system.rs:374–392` | im Hintergrund lesen, der Dialog zeigt so lange „Wird gelesen …“ | klein |

## C – Aufräumen

| Nr. | Befund | Vorschlag | Aufwand |
|---|---|---|---|
| C1 | **Der Selbsttest steht im Hauptfenster.** 717 der 1 334 Zeilen von `Main.qml` sind der Ablauf des Selbsttests; dazu 32 Hilfsfunktionen in den Seiten | den Ablauf in eine eigene Datei `SelfTest.qml`, die nur mit `--selftest` geladen wird; `Main.qml` wird halb so lang | mittel (der Paketbau prüft, dass danach alles gleich läuft) |
| C2 | **Die Abschnitte der System-Seite nennen ein Icon, das nie gezeigt wird.** `SysSection` hat `iconName` und `iconFallback`; elf Dateien setzen sie, der Baustein benutzt sie nicht | zeigen (siehe D2) oder entfernen | sehr klein |
| C3 | **Hilfsfunktionen gibt es mehrfach:** `tidy` dreimal (in `health.rs` mit anderem Verhalten: ohne „…“ am Ende), `write_atomic` zweimal (die Fassung in `appimage.rs` ohne `fsync` und ohne die Rechte der alten Datei), `run_ok` zweimal, „Modul der Systemeinstellungen öffnen“ viermal (`backend.rs`, `printers.rs`, `system.rs`, `wallpapers.rs`), `pacman -Q` wird von System, Drucker und Vela je für sich gelesen | je eine Fassung in einem gemeinsamen Modul (`text.rs`, `store.rs`, `open.rs`) | klein |
| C4 | **Ungenutzt:** `appimage::parse_project` (nur von Tests gerufen), `Profiles.missingJson` (aus keiner Seite gerufen; die Hintergrund-Fassung daneben ist die benutzte) | entfernen | sehr klein |
| C5 | **Die System-Seite beschreibt die Form des Stands ein zweites Mal.** Vierzehn Eigenschaften tragen einen Rückfall wie `info.boot ?? ({ state: "", conf: "", … })` für die Zeit vor dem ersten Einlesen. Kommt im Kern ein Feld dazu und fehlt hier, gibt es Warnungen | der Kern liefert von Anfang an einen leeren Stand (`State::default()` als JSON); die Rückfälle entfallen | klein |
| C6 | **Namen und Reste:** `diffDialog`/`diffText`/`diffTitle` zeigen inzwischen auch Protokolle und Fehlermeldungen; der Kommentar „Zustand in sechs Kacheln“ (es sind acht); `askFirmware()` ruft nur `firmwareDialog.open()`; in `app/src/main.rs:461–467` steht jede zweite Zeile leer | umbenennen in `textDialog`, Rest richten | sehr klein |
| C7 | **Der Hinweis unter dem Mauszeiger braucht je Knopf drei Zeilen** (`QQC2.ToolTip.text/visible/delay`) – an 21 Stellen, die meisten an Knöpfen | eine Eigenschaft `tip` in `PillButton` | sehr klein |
| C8 | **Die Aufrufarten mischen Deutsch und Englisch:** `--print`, `--report`, `--selftest`, `--crop` neben `--zustand`, `--drucker`, `--hinweis`, `--darstellung`, `--seite`, `--zeiten` | deutsche Namen dazunehmen (`--uebersicht`, `--bericht`), die alten bleiben gültig – Paketbau und Skripte nutzen sie | klein |
| C9 | **Drei Hinweise von clippy im App-Teil** (Funktionen mit 8 und 12 Argumenten: `imaging.rs:26`, `wallpapers.rs:62`, `wallpapers.rs:79`) – die einzigen; der Punkt „clippy für den App-Teil“ steht seit dem 17.12. auf der Warteliste | Argumente zu einer Struktur „Zuschnitt“ bündeln, danach clippy für die App in „Prüfen“ aufnehmen | klein |

## D – Gestaltung

Am Bild gesehen, wo nichts anderes steht.

| Nr. | Befund | Vorschlag | Aufwand |
|---|---|---|---|
| D1 | **„Was ist neu“ belegt die halbe Startseite.** Der Kasten zu 0.41.0 ist bei 1280 × 800 rund 260 Pixel hoch; im Fenster der Vorgabegröße ist darunter nur die erste Kachelreihe ganz zu sehen, „Mein Desktop“ und „Einrichten“ gar nicht. Und er erscheint auch auf einer frischen Installation – wo niemand ein Update gemacht hat | auf der Startseite eine Zeile: „Neu in 0.41.0 – Zustand, Sicherung, Ruhezustand und Start-Einstellungen“ mit „Ansehen“ (öffnet den Text im Dialog) und „Gelesen“. Bei einer frischen Installation (kein früheres Update im Protokoll von pacman) nichts zeigen | klein |
| D2 | **Zwei Gestaltungssprachen.** Die System-Reiter haben kleine Versal-Überschriften über jeder Karte („KERNEL“, „UPDATES“). Drucker und Vela setzen Icon und Überschrift in die Karte; Aussehen hat einfache Überschriften über Kartenreihen. Dazu zwei Arten von Marken (gefüllt auf System, umrandet in Software) und zwei Trennlinien (`Kirigami.Separator` und eine eigene) | eine Form für alle: Icon und Überschrift über der Karte – die Icons sind in den System-Abschnitten schon benannt (C2). Eine Marke, eine Trennlinie | mittel |
| D3 | **Die linken Kanten stehen nicht übereinander.** Fließtext beginnt bei etwa 77 Pixeln, die Abschnitts-Überschrift bei 81, die Karte bei 89 (ihr Text bei 93) – auf jeder Seite, die im Bild war. Vermutlich bringt der Baustein `Card` (ein `ItemDelegate`) einen Einzug des Stils mit; das ist nicht nachgeprüft | Kante der Karte auf die Textkante legen | klein |
| D4 | **Zustand ist eine einzige lange Karte.** Platten, Dateisystem, Platz, Dienste und Sicherung stehen als fette Zeilen untereinander; ob ein Bereich in Ordnung ist, steht erst im Text | fünf Abschnitte, jeder mit einem Punkt in Grün, Gelb oder Rot neben der Überschrift; der Platz als Balken mit „28,3 GiB frei von 38,0 GiB“; „MikOS:“ beim Dateisystem durch „Btrfs „MikOS““ ersetzen; die doppelte Klammer „(Kernel, auch die der Snapshots) (/boot)“ auflösen | mittel |
| D5 | **Kernel & Start mischt zwei Dinge.** Unter „KERNEL“ stehen die Kernel, dazwischen die Einstellungen des Bootmenüs, dann wieder Kernel („Weitere Kernel“). Die drei Einstellzeilen stehen nicht in einer Flucht (die Felder beginnen bei etwa 200, 245 und 320 Pixeln), und es gibt zwei Wörter für dasselbe („Festlegen“, „Setzen“). „Läuft: 7.3.9-arch1-1“ steht doppelt (darunter trägt der Kernel die Marke „läuft“) | zwei Abschnitte „Kernel“ und „Start“; die Einstellungen in einem Raster mit einer Spalte für die Bezeichnungen; ein Wort („Übernehmen“) | klein |
| D6 | **Auf dem Reiter Hardware steht der Ruhezustand ganz oben**, vor „Hardware und Treiber“ und vor „Energie und Akku“ | Reihenfolge: Hardware und Treiber, Energie und Akku, Ruhezustand | sehr klein |
| D7 | **Viel grauer Erklärtext.** Fast jeder Abschnitt endet mit einem Absatz von zwei bis vier Zeilen; auf Updates sind es vier Zeilen unter dem Knopf, beim Ruhezustand drei Absätze | je Abschnitt ein Satz; der Rest hinter „Mehr dazu“ zum Aufklappen | mittel |
| D8 | **Die Einleitung der System-Seite passt nicht zu jedem Reiter.** „Der Stand des Systems: Updates, Kernel, Treiber und was sich aufräumen ließe …“ steht über jedem der sieben Reiter, auch über Zustand, wo von alldem nichts zu sehen ist | weglassen – der Satz zur Rückfrage steht bei jedem Dialog ohnehin – oder je Reiter ein eigener Satz | sehr klein |
| D9 | **Startseite, Kleinigkeiten:** Die Kacheln „System“ und „Zustand“ zeigen beide „In Ordnung“, und was sie trennt, sagt nur das Kleingedruckte. Die Kachel „Sicherung“ sagt zweimal „Nicht eingerichtet“ (groß und im Text darunter). Unter der Kopfzeile steht eine ganze Zeile nur für „Neu einlesen“ | „System“ umbenennen in „Kernel & Hardware“; bei der Sicherung unten nur den zweiten Halbsatz; „Neu einlesen“ auf der Startseite neben die Begrüßung | klein |
| D10 | **„…“ an Knöpfen ist uneinheitlich** (am Code gelesen). „Einrichten …“, „Entfernen …“, „Jetzt prüfen …“ beim Ruhezustand und Zustand – aber „Entfernen“, „Installieren“, „Setzen“, „Austragen“ bei den Kerneln, „Einrichten“ bei den Druckern, „Anwenden“ bei Layout und Theme. Alle öffnen erst eine Rückfrage | eine Regel, die von KDE: „…“ nur, wo der Dialog etwas abfragt (ein Name, eine Datei) – „Sichern …“, „Importieren …“, „Eigenes Bild …“. Reine Rückfragen ohne | klein |
| D11 | **Keine Tastaturkürzel** (am Code gelesen). Es gibt keines – weder für die Reiter noch für „Neu einlesen“ | Strg+1 bis Strg+7 für die Reiter, Strg+Tab für den nächsten Unterreiter, F5 für „Neu einlesen“, Strg+Q zum Beenden | klein |
| D12 | **„In Ordnung“ oben rechts lässt sich nicht anklicken.** Steht dort „2 Hinweise“, sagt nichts, welche | als Knopf: führt zur Startseite, bei Hinweisen zum ersten davon | sehr klein (mit A2) |
| D13 | **Updates beginnt auf einer frischen Installation mit „Im Protokoll von pacman steht kein vollständiges Update.“** – richtig, aber kein Satz für den ersten Blick | „Seit der Installation gab es noch kein Update.“ | sehr klein |
| D14 | **Drucker nennt die Druckereinstellungen zweimal** – oben rechts und als Knopf in der Karte „Drucken“ | den Knopf in der Karte weglassen | sehr klein |
| D15 | **Fünf feste Farbwerte** – vier in der Vorschau des Installers (`InstallPage.qml:614–655`), einer für die Marke „Flathub“ (`SoftwarePage.qml:95`). Alles andere folgt dem Farbschema | aus dem Farbschema ableiten, wo es geht; sonst so lassen – hell, dunkel, Mitternacht und Fjord sehen am Bild stimmig aus | sehr klein |

## E – Verbesserungen über das Aufräumen hinaus

| Nr. | Vorschlag | Anmerkung |
|---|---|---|
| E1 | **Den Prüflauf von Btrfs ab Werk monatlich einplanen.** Heute steht dort „nicht eingeplant“. Der Lauf liest nur und meldet beschädigte Daten, bevor man sie braucht | eine Zeile in `mikos-apply`/im Installer; auf Notebooks läuft er nur am Netzteil, wenn man das so einstellt – das wäre zu klären |
| E2 | **Der Update-Hinweis in der Taskleiste meldet auch einen schlechten Zustand** (Platte warnt, Dateisystem zählt Fehler, Platz fast aus) – einmal am Tag gelesen | heute erfährt man davon nur, wenn man MikOS Cockpit öffnet |
| E3 | **Nur ein Fenster** (B4) – dann kann der Hinweis in der Taskleiste auch gezielt zu einer Seite des offenen Fensters führen | |

## Ohne Befund

- **Sicherheitsmeldungen:** `cargo audit` über 71 Bausteine – keine.
- **Abbruchstellen:** außerhalb der Tests fünf `expect` im Kern, jede an einer Stelle, an der der Wert kurz davor
  sichergestellt ist; im App-Teil keine. Keine Merkzettel (`TODO`, `FIXME`).
- **Ungenutztes in QML:** keine Funktion und keine Eigenschaft, die nur definiert ist.
- **Wortliste:** kein Verstoß in sichtbaren Texten („Startmenü“ kommt dreimal vor und meint jedes Mal den
  Programmstarter von Plasma).
- **Texte und Adressen aus dem Netz:** Die Meldungen von Arch Linux öffnen sich nur, wenn die Adresse mit
  `https://archlinux.org/news/` beginnt; alles aus dem Netz wird als reiner Text gezeigt.
- **Werkzeug mit Verwalterrechten:** fester Suchpfad, feste Sprache, `set -euo pipefail`, jeder Befehl prüft
  seine Angaben selbst; aus einem Snapshot gestartet ändert es nichts.
- **QML-Warnungen:** Der Paketbau scheitert, sobald eine eigene Seite zur Laufzeit eine Warnung schreibt – das
  hat der Bau von 0.41.0 bestanden.
- **Leeres System:** `--zustand` und `--system` ohne ein einziges Programm im Suchpfad enden ordentlich.

## Reihenfolge, wenn Mike nichts anderes sagt

1. Die Fehler A1 bis A5 mit D12 – eine Fassung, klein.
2. B1 bis B3 und B5 – Zeitgrenzen und alles Lesen aus dem Faden der Oberfläche.
3. D1, D5, D6, D8, D9, D13, D14 – die kleinen sichtbaren Dinge.
4. D2 mit C2, D3, D4, D7 – die einheitliche Form; vorher ein Bild der neuen Form zur Entscheidung.
5. C1, C3 bis C9 – Aufräumen ohne sichtbare Wirkung.
6. B4/E3 (ein Fenster), D10, D11, E1, E2 – je nach Entscheidung.

## Umgesetzt (19.12.2026, MikOS Cockpit 0.42.0)

Mike am 19.12., 09:33 Uhr: „Ja bitte setzt alle vorgeschlagenen Punkte gewissenhaft um.“ Alle Punkte A1 bis E2 sind
mit 0.42.0 umgesetzt; was daraus gilt, steht in [STAND.md](../STAND.md). Abweichungen vom Vorschlag:

- **C7:** Acht der 21 Hinweise stehen jetzt über `tip`; die übrigen sitzen an Knöpfen in Listen mit eigener Bedingung
  (nur bei Platzmangel, nur ohne Vormerkung) oder an anderen Elementen und bleiben, wie sie sind.
- **C9:** Die drei Funktionen mit vielen Argumenten sind Schnittstellen zu QML und C++; dort ist die Grenze von clippy
  mit Begründung abgeschaltet, statt die Angaben über JSON zu bündeln.
- **D2:** Die Überschriften in Karten (Name eines Themes, eines Wallpapers) bleiben; vereinheitlicht sind die
  Überschriften über Karten und Kartenreihen.
- **D15:** Die Vorschau im Installer behält ihre festen Farben – der Text steht dort auf dem Wallpaper, nicht auf der
  Fläche des Farbschemas.
- **E1:** Ohne Bedingung „nur am Netzteil“: Sie ließe den Lauf auf Notebooks, die meist im Akkubetrieb laufen, fast nie
  zu (der Zeitplan holt einen ausgelassenen Lauf nicht nach, wenn die Bedingung scheitert).
- **Dazu gefunden:** Die Kachel „Snapshots“ der Startseite führte zum Reiter Aufräumen; die Kurzbeschreibung auf der
  Info-Seite nannte noch nur das Aussehen.

