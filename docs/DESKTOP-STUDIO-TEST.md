# Desktop Studio testen

Desktop Studio ist die MikOS-App für das Aussehen des Desktops, neu geschrieben in Rust mit einer
Kirigami-Oberfläche. Stand: 09.12.2026, Fassung 0.1 – das Grundgerüst.

**Checkliste zum Abhaken:** [Test-Protokoll anlegen](https://github.com/erebus04/mikos/issues/new?template=desktop-studio-test.md)
– einmal auf „Create“ klicken, danach lassen sich die Kästchen anklicken.

In dieser Fassung gibt es eine fertige Seite, die **Übersicht**. Sie zeigt, was eingestellt ist,
und vergleicht es mit den Vorgaben von MikOS. Die App liest dabei nur und ändert nichts am
System. Wallpaper, Layout und Theme sind Platzhalter und folgen.

Der Test geht auf dem Notebook und genauso in der virtuellen Maschine (anders als Vela braucht
die App keine besondere Grafikkarte).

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

## D. Übrige Seiten

Wallpaper, Layout und Theme zeigen je einen Hinweis, dass die Seite folgt. Die Seitenleiste lässt
sich einklappen.

## E. Nichts verbogen

Die App ändert in dieser Fassung nichts. Gegenprobe nach dem Schließen:
```bash
mikos-look            # meldet keine beiseitegelegten Dateien
```

## Wenn etwas nicht geht

Im Terminal starten und die Ausgabe ansehen:
```bash
desktop-studio
```
Startet kein Fenster und steht dort „Die Oberfläche ließ sich nicht laden“, fehlt eines der
Pakete `kirigami` oder `qqc2-desktop-style` – das Paket zieht beide eigentlich mit.

Entfernen: `sudo pacman -Rns mikos-desktop-studio`
