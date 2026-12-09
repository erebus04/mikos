# Desktop Studio testen

Desktop Studio ist die MikOS-App für das Aussehen des Desktops, neu geschrieben in Rust mit einer
Kirigami-Oberfläche. Stand: 09.12.2026, Fassung 0.3 – Übersicht, Wallpaper und Layout.

**Checkliste zum Abhaken:** [Test-Protokoll anlegen](https://github.com/erebus04/mikos/issues/new?template=desktop-studio-test.md)
– einmal auf „Create“ klicken, danach lassen sich die Kästchen anklicken.

In dieser Fassung gibt es drei fertige Seiten. Die **Übersicht** zeigt, was eingestellt ist, und
vergleicht es mit den Vorgaben von MikOS; sie liest nur. Die Seite **Wallpaper** setzt ein
Hintergrundbild für Desktop und Sperrbildschirm. Die Seite **Layout** (neu in 0.3) ordnet die
Leisten neu an und kann das wieder zurücknehmen. Alles geschieht als deine eigene Einstellung,
ohne Systemrechte und ohne Dateien von MikOS anzufassen. Die Seite Theme ist ein Platzhalter.

Der Test geht auf dem Notebook und genauso in der virtuellen Maschine (anders als Vela braucht
die App keine besondere Grafikkarte). Den Zuschnitt für den breiten Monitor siehst du am besten
am Notebook mit angeschlossenem Dock.

## A. Installieren

```bash
sudo pacman -Syu mikos-desktop-studio
```
Findet `pacman` das Paket nicht, ist die MikOS-Paketquelle noch nicht eingebunden – dann zuerst
`mikos-update`.

## B. Starten

Im Startmenü „Desktop Studio“ suchen und öffnen, oder im Terminal:
```bash
desktop-studio
```
Erwartet: ein Fenster im Aussehen der übrigen KDE-Programme (Farben und Stil von MikOS), links
eine Seitenleiste mit Übersicht, Wallpaper, Layout und Theme, darunter abgesetzt „Info“. Die
Info-Seite nennt die Fassung der App (dieselbe wie `desktop-studio --version`), die Lizenz und
die Fassung der MikOS-Vorgaben.

## C. Übersicht

- Oben steht ein Satz zum Stand: „Alles entspricht den Vorgaben von MikOS“ oder die Zahl der
  Abweichungen.
- Darunter neun Zeilen: Globales Design, Farbschema, Plasma-Stil, Anwendungsstil, Kvantum-Theme,
  GTK-Theme, Icons, Mauszeiger, Fensterdekoration – jeweils mit dem eingestellten Wert.
- Gegenprobe: `mikos-info` nennt für Globales Design, Farbschema, Anwendungsstil, Icons,
  Plasma-Stil, Dekoration und Kvantum dieselben Werte.

Zum Ausprobieren eine Abweichung herstellen: in den Systemeinstellungen ein anderes Farbschema
wählen (zum Beispiel „Breeze Hell“), in Desktop Studio oben rechts „Neu einlesen“ – die Zeile
Farbschema zeigt jetzt den neuen Wert und daneben die Vorgabe. Zurück geht es über die
Systemeinstellungen oder mit `mikos-look`.

Dieselbe Übersicht gibt es als Text:
```bash
desktop-studio --print
```

## D. Wallpaper

Aufbau der Seite: oben das gewählte Bild mit einer Vorschau im Seitenverhältnis des Bildschirms,
darunter die Auswahl. Auf einem frischen System ist „MikOS Gipfel“ der erste Eintrag, als
„gesetzt“ markiert und vorausgewählt.

1. **Bildschirm:** Sind mehrere Bildschirme angeschlossen, steht oben eine Liste
   („Zuschnitt für den Bildschirm“). Vorausgewählt ist der breiteste, am Dock also 5120 × 1440.
   Mit dem Wechsel ändert sich das Seitenverhältnis aller Vorschaubilder.
2. **Eigenes Bild:** oben rechts „Eigenes Bild …“, ein Foto wählen. Es erscheint oben in der
   Vorschau. Der Regler „Lage des Ausschnitts“ verschiebt, welcher Teil des Bildes zu sehen ist
   (bei einem normalen Foto auf dem breiten Monitor: nach oben und unten).
3. **Anwenden:** oben rechts. Der Desktop-Hintergrund wechselt sofort, oben erscheint eine grüne
   Meldung. `Super+L` zeigt dasselbe Bild auf dem Sperrbildschirm.
4. **Zurück:** „MikOS Gipfel“ anklicken und wieder „Anwenden“.

Gesetzt wird auf allen Bildschirmen dasselbe Bild. Zugeschnitten ist es für den gewählten; auf
den anderen schneidet Plasma es selbst mittig zu.

Mehr Auswahl bringt das Paket `archlinux-wallpaper` (`sudo pacman -S archlinux-wallpaper`, dann
die Seite neu öffnen): sechs dunkle Hintergründe stehen dann oben in der Auswahl, die übrigen
hinter „Alle Bilder zeigen“.

## E. Layout

Die Seite zeigt fünf Karten, jede mit einer schematischen Vorschau: der Bildschirm mit seinen
Leisten und einem Fenster. Leisten, die sich ausblenden oder Fenstern ausweichen, sind
durchscheinend gezeichnet.

| Layout | Was es tut |
|---|---|
| MikOS-Standard | eine schwebende Leiste unten – der Auslieferungszustand. Stellt auch Design und Wallpaper von MikOS wieder her (es läuft `mikos-look --layout`) |
| Fokus | schmale Leiste oben, Dock unten blendet sich aus – für den breiten Monitor gedacht |
| COSMIC-Stil | Leiste oben, Dock unten in der Mitte, das Fenstern ausweicht |
| Deepin-Stil | ein einziges Dock unten in der Mitte |
| Klassisch | eine Leiste unten über die volle Breite |

1. **Auswählen und anwenden:** Karte anklicken, oben rechts „Anwenden“. Es erscheint eine
   Rückfrage, weil alle vorhandenen Leisten ersetzt werden. Nach „Anwenden“ ordnet Plasma die
   Leisten sofort neu an, oben erscheint eine grüne Meldung.
2. **Sicherung:** Unter dem Einleitungssatz steht jetzt „Letzte Sicherung: …“ mit Datum und Uhrzeit.
3. **Rückgängig:** oben rechts. Die Leisten verschwinden für einen Moment (die Arbeitsfläche von
   Plasma startet neu) und kommen in der vorherigen Anordnung zurück. Jedes „Rückgängig“ geht
   einen Schritt weiter zurück, bis keine Sicherung mehr da ist.
4. **Zurück zum Auslieferungszustand:** „MikOS-Standard“ anwenden.

Worauf zu achten ist: ob das Startmenü in jedem Layout das Gipfel-Logo trägt, ob das Dock auf dem
richtigen Bildschirm landet (bei mehreren Bildschirmen), ob sich das Dock bei „Fokus“ ausblendet
und wieder erscheint, wenn die Maus an den unteren Rand fährt. Eigene Miniprogramme, die du
vorher in eine Leiste gelegt hast, sind nach einem Wechsel weg und kommen nur über „Rückgängig“
zurück.

Die Sicherungen liegen unter `~/.local/share/desktop-studio/layout-backups` (höchstens zehn).

## F. Theme

Die Seite zeigt einen Hinweis, dass sie folgt. Die Seitenleiste lässt sich einklappen.

## G. Nichts verbogen

Die Übersicht ändert nichts; Wallpaper- und Layout-Seite ändern nur deine eigenen Einstellungen
und legen Zuschnitte und Sicherungen in deinem Benutzerordner ab. Gegenproben nach dem Test:
```bash
ls ~/.local/share/wallpapers/desktop-studio/     # die Zuschnitte, sonst nichts
pacman -Qkk mikos-settings mikos-sddm            # keine veränderten Paketdateien
mikos-look                                       # meldet keine beiseitegelegten Dateien
```
`mikos-look` setzt dabei auch das Wallpaper wieder auf „MikOS Gipfel“. Nach dem Abmelden sieht
der Anmeldebildschirm aus wie vorher – ihn fasst die App nicht an.

## Wenn etwas nicht geht

**Das Fenster hat keine Seite „Übersicht“, oder die Layout-Seite zeigt eine einfache Liste ohne
Vorschau:** Dann startet aus dem Startmenü noch die frühere Python-Fassung. Ihr Starter liegt in
deinem Benutzerordner unter demselben Namen wie der des Pakets und hat Vorrang:
```bash
grep Exec ~/.local/share/applications/io.github.erebus04.desktopstudio.desktop
```
Zeigt das auf einen Ordner statt auf `desktop-studio`, die Datei löschen
(`rm ~/.local/share/applications/io.github.erebus04.desktopstudio.desktop`) – danach startet das
Startmenü die Fassung aus dem Paket.

Im Terminal starten und die Ausgabe ansehen:
```bash
desktop-studio
```
Startet kein Fenster und steht dort „Die Oberfläche ließ sich nicht laden“, fehlt eines der
Pakete `kirigami` oder `qqc2-desktop-style` – das Paket zieht beide eigentlich mit.

Meldet „Anwenden“ einen Fehler, steht der Grund in der roten Meldung (zum Beispiel, wenn keine
Plasma-Sitzung läuft). Zum Eingrenzen schneidet dieser Befehl ein Bild zu, ohne es zu setzen,
und nennt die erzeugte Datei:
```bash
desktop-studio --crop ~/Bilder/foto.jpg 5120x1440
```

Entfernen: `sudo pacman -Rns mikos-desktop-studio`. Die Zuschnitte unter
`~/.local/share/wallpapers/desktop-studio` bleiben liegen und können gelöscht werden.
