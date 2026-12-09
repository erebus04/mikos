# Desktop Studio testen

Desktop Studio ist die MikOS-App für das Aussehen des Desktops, neu geschrieben in Rust mit einer
Kirigami-Oberfläche. Stand: 09.12.2026, Fassung 0.2 – Übersicht und Wallpaper.

**Checkliste zum Abhaken:** [Test-Protokoll anlegen](https://github.com/erebus04/mikos/issues/new?template=desktop-studio-test.md)
– einmal auf „Create“ klicken, danach lassen sich die Kästchen anklicken.

In dieser Fassung gibt es zwei fertige Seiten. Die **Übersicht** zeigt, was eingestellt ist, und
vergleicht es mit den Vorgaben von MikOS; sie liest nur. Die Seite **Wallpaper** setzt ein
Hintergrundbild für Desktop und Sperrbildschirm – als deine eigene Einstellung, ohne Systemrechte
und ohne Dateien von MikOS anzufassen. Layout und Theme sind Platzhalter und folgen.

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
eine Seitenleiste mit Übersicht, Wallpaper, Layout und Theme.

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

## E. Layout und Theme

Beide Seiten zeigen einen Hinweis, dass sie folgen. Die Seitenleiste lässt sich einklappen.

## F. Nichts verbogen

Die Übersicht ändert nichts; die Wallpaper-Seite ändert nur deine eigenen Einstellungen und legt
Zuschnitte in deinem Benutzerordner ab. Gegenproben nach dem Test:
```bash
ls ~/.local/share/wallpapers/desktop-studio/     # die Zuschnitte, sonst nichts
pacman -Qkk mikos-settings mikos-sddm            # keine veränderten Paketdateien
mikos-look                                       # meldet keine beiseitegelegten Dateien
```
`mikos-look` setzt dabei auch das Wallpaper wieder auf „MikOS Gipfel“. Nach dem Abmelden sieht
der Anmeldebildschirm aus wie vorher – ihn fasst die App nicht an.

## Wenn etwas nicht geht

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
