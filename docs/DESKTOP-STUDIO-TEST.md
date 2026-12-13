# Desktop Studio testen

> **Seit 0.21 (13.12.2026):** Die Seitenleiste gibt es nicht mehr. Oben stehen die Reiter Start,
> Aussehen, System, Drucker, Vela, Info; „Aussehen“ und „System“ haben Unterreiter. Wo unten
> „Seitenleiste“ steht, ist der entsprechende Reiter gemeint; die frühere „Übersicht“ heißt
> „Aussehen › Mein Desktop“. Checkliste zum Abhaken: Issue-Vorlage „Desktop Studio 0.21 testen“.

Desktop Studio ist die MikOS-App für das Aussehen des Desktops, neu geschrieben in Rust mit einer
Kirigami-Oberfläche. Stand: 11.12.2026, Fassung 0.15 – Übersicht, Wallpaper, Layout, Theme,
Profile, System und Drucker.

**Checkliste zum Abhaken:** [Test-Protokoll anlegen](https://github.com/erebus04/mikos/issues/new?template=desktop-studio-test.md)
– einmal auf „Create“ klicken, danach lassen sich die Kästchen anklicken.

Die **Übersicht** zeigt, was eingestellt ist, und vergleicht es mit den Vorgaben von MikOS; sie
liest nur. Die Seite **Wallpaper** setzt ein Hintergrundbild für Desktop und Sperrbildschirm. Die
Seite **Layout** ordnet die Leisten neu an, sichert eigene Anordnungen und kann das wieder
zurücknehmen. Die Seite **Theme** wechselt das Aussehen als Ganzes und sichert eigene Stände. Die
Seite **Profile** (neu in 0.7) stellt den ganzen Desktop auf einmal um. Die Seite **System** (neu in
0.12) zeigt Kernel, Treiber, was sich aufräumen ließe und den Stand der Aktualisierungen; seit 0.13
lässt sich dort auch aufräumen, ein Kernel installieren oder entfernen und ein Treiber einrichten –
jeweils erst nach einer Rückfrage und mit dem Passwort eines Verwalters. Die Seite **Drucker** (neu in
0.15) findet Drucker im Netz und am USB-Kabel und richtet die ein, die keinen Treiber brauchen. Jede Seite, die etwas ändert, hat oben rechts „Rückgängig“. Alles geschieht als
deine eigene Einstellung, ohne Systemrechte und ohne Dateien von MikOS anzufassen.

Der Test geht auf dem Notebook und genauso in der virtuellen Maschine (anders als Vela braucht
die App keine besondere Grafikkarte). Den Zuschnitt für den breiten Monitor siehst du am besten
am Notebook mit angeschlossenem Dock.

## A. Installieren

Desktop Studio gehört seit dem 10.12.2026 zu `mikos-desktop`: Bei einer neuen Installation ist es
von Anfang an da, auf einem bestehenden System kommt es mit dem nächsten Update.

```bash
sudo pacman -Syu
```
Meldet `pacman` dabei „mikos-desktop-studio“ als neues Paket, ist alles richtig. Findet es das
Paket nicht, ist die MikOS-Paketquelle noch nicht eingebunden – dann zuerst `mikos-update`.

## B. Starten

Im Startmenü „Desktop Studio“ suchen und öffnen, oder im Terminal:
```bash
desktop-studio
```
Erwartet: ein Fenster im Aussehen der übrigen KDE-Programme (Farben und Stil von MikOS), links
eine Seitenleiste mit Übersicht, Wallpaper, Layout, Theme, Profile, System, Drucker und Vela, darunter abgesetzt „Info“. Die
Info-Seite nennt die Fassung der App (dieselbe wie `desktop-studio --version`), die Lizenz und
die Fassung der MikOS-Vorgaben.

Neu in 0.5.2:

- **Bericht kopieren** (Info-Seite, oben rechts): legt einen Text in die Zwischenablage –
  Fassung, Sitzung, die erkannten Leisten und die Übersicht. Unten erscheint kurz „Der Bericht
  liegt in der Zwischenablage“. Zum Prüfen in einen Editor einfügen: Die erste Zeile lautet
  „Desktop Studio 0.5.2“, die Zeile „Sitzung“ nennt „KDE (wayland)“. Im Bericht stehen keine
  Pfade aus dem Benutzerordner. Dasselbe im Terminal: `desktop-studio --report`.
- **Nur in Plasma ohne Hinweis:** In der Plasma-Sitzung steht über den Seiten nichts. Startet
  man die App in einer anderen Sitzung (etwa Vela), steht oben ein gelber Hinweis, dass sie
  Plasma einstellt.
- **Selbst auf dem Stand:** Ändert man etwas außerhalb der App (Systemeinstellungen, Terminal)
  und holt das Fenster wieder nach vorn, zeigen Übersicht und offene Seite den neuen Stand,
  ohne „Neu einlesen“.

## C. Übersicht

**Neu in 0.8:** „Alle 9 Einstellungen anzeigen“ zeigt die Einstellungen als Kacheln, jede mit einer
kleinen Zeichnung: beim Globalen Design sein Vorschaubild, bei Farbschema, Plasma-Stil, Kvantum und
GTK ein Fenster in den Farben, die das jeweilige Theme selbst mitbringt, bei Icons vier echte
Symbole aus dem Icon-Theme (Ordner, Papierkorb, Terminal, Einstellungen). Anwendungsstil,
Mauszeiger und Fensterrahmen sind schematisch gezeichnet. Darunter der Wert und „wie die
Vorgabe“ oder die Vorgabe. Worauf zu achten ist: ob die Farben der Zeichnungen zu dem passen, was
man auf dem Bildschirm sieht (etwa Kvantum dunkel, GTK dunkel), und ob die vier Symbole farbig und
scharf sind.

**Fenstergröße (neu in 0.8):** Das Fenster größer ziehen, schließen, wieder öffnen – es kommt in
derselben Größe. Maximiert geschlossen, öffnet es sich maximiert. Die Lage auf dem Bildschirm
bestimmt unter Wayland Plasma selbst.

**Das Bild oben**

- Links eine kleine Zeichnung des Desktops: das eingestellte Wallpaper als Hintergrund, die
  Leisten dort, wo sie wirklich sind (oben, unten, schwebend oder nicht), und ein Fenster in den
  Farben des Farbschemas.
- Rechts daneben der Stand in Worten – im Auslieferungszustand „MikOS, wie ausgeliefert“ – und
  ein Feld „9 von 9 wie MikOS-Vorgabe“.

**Die drei Kacheln**

- Wallpaper, Layout und Theme, jede mit Vorschau und Namen. Auf einem frischen MikOS:
  „MikOS Gipfel“, „MikOS-Standard“ (darunter „Leiste unten, schwebend“) und „MikOS“.
- Ein Klick auf eine Kachel öffnet die zugehörige Seite; in der Seitenleiste ist danach diese
  Seite markiert.

**Abweichungen**

- Ohne Abweichung steht unten „Nichts weicht von MikOS ab“. „Alle 9 Einstellungen anzeigen“
  klappt die Liste auf: Globales Design, Farbschema, Plasma-Stil, Anwendungsstil, Kvantum-Theme,
  GTK-Theme, Icons, Mauszeiger, Fensterdekoration – jeweils mit dem eingestellten Wert.
- Gegenprobe: `mikos-info` nennt für Globales Design, Farbschema, Anwendungsstil, Icons,
  Plasma-Stil, Dekoration und Kvantum dieselben Werte.
- Eine Abweichung herstellen: in den Systemeinstellungen ein anderes Farbschema wählen (zum
  Beispiel „Breeze Hell“), in Desktop Studio oben rechts „Neu einlesen“. Erwartet: Die
  Überschrift lautet „MikOS, mit einer eigenen Änderung“, daneben „8 von 9 …“ und „1 weicht ab“;
  das Fenster in der Zeichnung ist hell; unten steht die Zeile Farbschema mit der Vorgabe und
  dem Knopf „Vorgabe übernehmen“.
- „Vorgabe übernehmen“ drücken: Das Farbschema springt zurück, oben erscheint eine grüne
  Meldung, die Zeile verschwindet aus den Abweichungen.

**Die zwei Knöpfe**

- „Als Theme sichern …“ fragt nach einem Namen; danach steht das Theme auf der Seite Theme unter
  „Eigene Themes“, und Überschrift und Theme-Kachel der Übersicht tragen diesen Namen, solange
  der Stand dazu passt.
- „Zurück zur MikOS-Vorgabe …“ erscheint nur, wenn etwas abweicht. Nach der Rückfrage stellt es
  Design und Wallpaper von MikOS wieder her; die Leisten bleiben, wie sie sind.

**Zusammenspiel mit den anderen Seiten**

- Auf der Seite Layout „Fokus“ anwenden, zurück zur Übersicht: Die Zeichnung zeigt eine Leiste
  oben und ein Dock unten, die Layout-Kachel nennt „Fokus“ und „1 Sicherung“. Plasma schreibt
  seine Dateien mit etwas Verzug – stimmt das Bild noch nicht, nach ein paar Sekunden „Neu
  einlesen“. Danach auf der Layout-Seite „Rückgängig“.
- Auf der Seite Wallpaper ein anderes Bild setzen, zurück zur Übersicht: Zeichnung und
  Wallpaper-Kachel zeigen das neue Bild.

Die Layout-Kachel vergleicht nur die Form der Leisten (Kante, volle Breite oder Dock, schwebend,
Ausblenden) mit den Vorlagen der Layout-Seite, nicht deren Inhalt. Passt keine Vorlage, steht dort
„Eigene Anordnung“.

Dieselbe Übersicht gibt es als Text, am Ende mit Theme, Wallpaper und Layout:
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

5. **Rückgängig** (neu in 0.7, oben rechts): holt den Hintergrund vor dem letzten „Anwenden“
   zurück – auf dem Desktop und auf dem Sperrbildschirm, auch wenn vorher eine Diashow oder eine
   Farbe eingestellt war. Der Knopf ist nur nach einem Setzen aktiv; sein Hinweis nennt die
   Uhrzeit. Ein Schritt zurück, danach ist er wieder grau.

**Neu in 0.9:**

- **Was jetzt zu sehen ist:** Unter der Meldung steht „Jetzt – Desktop: … · Sperrbildschirm: …“.
  Die Karte des Bildes auf dem Sperrbildschirm trägt ein Schloss-Symbol, die des Desktops „gesetzt“.
- **Nur auf einem Bildschirm:** Mit Dock steht neben „Desktop-Hintergrund“ das Kästchen
  „nur auf DP-1“ (Name des oben gewählten Bildschirms). Angehakt bekommt nur dieser Bildschirm das
  Bild, der andere behält seines. Danach oben den anderen Bildschirm wählen, ein anderes Bild,
  wieder „nur auf …“ – jetzt hat jeder Bildschirm sein eigenes. „Jetzt –“ nennt beide.
- **Eigener Sperrbildschirm:** ein Bild nur mit „Sperrbildschirm“ setzen (Desktop-Hintergrund
  abhaken). `Super+L` zeigt es, der Desktop bleibt.
- **Diashow …** (oben rechts): Ordner wählen (vorbelegt: die Arch-Hintergründe, wenn installiert),
  Wechsel („alle 15 Minuten“ …), für Desktop und/oder Sperrbildschirm, mit Dock auch nur für einen
  Bildschirm. Zum schnellen Prüfen „jede Minute“ wählen. „Rückgängig“ stellt das Bild davor wieder
  her.

**Anmeldebildschirm (neu in 0.11):** Unter „Setzen als“ steht „Anmeldebildschirm: Hintergrund von
MikOS – ändern fragt nach dem Passwort“ und der Knopf „Für die Anmeldung übernehmen“. Er übernimmt
das gewählte Bild (zugeschnitten wie für den Desktop) für den Anmeldebildschirm; das System fragt
nach dem Passwort, das Fenster nennt „Hintergrund des Anmeldebildschirms ändern“. Abmelden: Der
Anmeldebildschirm zeigt das Bild. „Vorgabe“ stellt den Gipfel wieder her (wieder mit Passwort).
Dafür braucht es das neue `mikos-sddm` (kommt mit `sudo pacman -Syu`); ohne steht dort „lässt
sich hier nicht ändern“. Gegenprobe danach: `pacman -Qkk mikos-sddm` meldet keine geänderten
Dateien – die Wahl steht in `configs/mikos.conf.user` und `/var/lib/mikos-sddm`, die dem Paket
nicht gehören.

Ohne „nur auf …“ wird auf allen Bildschirmen dasselbe Bild gesetzt. Zugeschnitten ist es für den
gewählten; auf den anderen schneidet Plasma es selbst mittig zu.

Worauf zu achten ist – geprüft ist das bisher nur mit Attrappen: ob „nur auf …“ wirklich den
richtigen Bildschirm trifft (zugeordnet wird über die Lage des Bildschirms) und ob die Diashow auf
dem Sperrbildschirm wechselt.

**Mehr Hintergründe:** Solange das Paket `archlinux-wallpaper` fehlt, steht am Ende der Seite
das Angebot „Mehr Hintergründe“ mit dem Knopf „Installieren“. Er fragt über das übliche
Fenster des Systems nach dem Passwort, lädt das Paket (rund 36 MB) und liest die Auswahl neu
ein: Sechs dunkle Hintergründe stehen dann oben, die übrigen hinter „Alle Bilder zeigen“, und
das Angebot verschwindet. Schließt man die Passwortabfrage, meldet die Seite „Abgebrochen“ und
es passiert nichts. Scheitert das Laden, steht der Grund in der roten Meldung – meist sind die
Paketlisten veraltet, dann zuerst `sudo pacman -Syu`. Wieder entfernen:
`sudo pacman -Rns archlinux-wallpaper`.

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

Die Karte des Layouts, das gerade eingerichtet ist, trägt rechts neben dem Namen ein grünes
„aktiv“ (neu in 0.5.2) – im Auslieferungszustand „MikOS-Standard“. Nach einem Wechsel wandert
die Markierung mit, spätestens nach drei Sekunden (Plasma schreibt seine Dateien mit Verzug).
Hast du die Leisten von Hand umgebaut und passt keine Vorlage mehr, ist keine Karte markiert.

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

**Eigene Layouts (neu in 0.7):** Unter den Vorlagen steht der Abschnitt „Eigene Layouts“.

1. **Sichern:** Leisten von Hand einrichten (Widgets dazu, Höhe ändern …), dann oben rechts
   „Sichern …“ und einen Namen eingeben. Die Karte erscheint mit einer Vorschau der Leisten und
   trägt „aktiv“.
2. **Wechseln:** eine Vorlage anwenden (z. B. „Fokus“).
3. **Zurückholen:** die eigene Karte anklicken, „Anwenden“. Die Rückfrage sagt, dass der
   Hintergrund bleibt. Die Arbeitsfläche startet kurz neu; danach sind Leisten, ihre Widgets und
   die Widgets auf der Arbeitsfläche wie beim Sichern. Der Desktop-Hintergrund ist der, der
   **jetzt** eingestellt ist – nicht der vom Sichern. Die Übersicht nennt das Layout beim Namen.
4. **Löschen:** Papierkorb-Symbol auf der Karte; an den Leisten ändert sich nichts.

Eigene Layouts liegen unter `~/.local/share/desktop-studio/layouts`.

## F. Theme

Ein Theme ist hier das Aussehen als Ganzes: Farbschema, Plasma-Stil, Anwendungsstil, Kvantum, GTK,
Icons, Mauszeiger und Fensterrahmen – dieselben neun Einstellungen wie in der Übersicht. Wallpaper
und Leisten gehören nicht dazu.

Die Seite hat drei Abschnitte:

| Abschnitt | Inhalt | Anwenden heißt |
|---|---|---|
| MikOS | der Auslieferungszustand | es läuft `mikos-look` – das setzt auch das Wallpaper zurück |
| Eigene Themes | Stände, die du gesichert oder importiert hast | jede Einstellung wird einzeln gesetzt |
| Installierte Designs | die Global Themes von Plasma (dieselben wie in den Systemeinstellungen) | `plasma-apply-lookandfeel`, die Leisten bleiben |

Karten zeigen das Vorschaubild des Designs oder, wo es keines gibt, eine Zeichnung aus den Farben
des Farbschemas. „aktiv“ steht an dem Eintrag, dem der jetzige Stand entspricht.

### Hell oder dunkel (neu in 0.6.1)

Oben auf der Seite steht die Karte „Darstellung“ mit den Knöpfen „Dunkel“ und „Hell“; gedrückt
ist der, der gilt – im Auslieferungszustand „Dunkel“. Vorher `sudo pacman -Syu`: Die helle
Darstellung kommt mit neuen Fassungen von `mikos-theme-kde`, `mikos-theme-gtk` und `mikos-settings`.

1. **Hell:** „Hell“ anklicken. Plasma, Leiste, Startmenü und KDE-Programme werden hell, der
   Auswahlbalken und Markierungen dunkelblau (`#3f6fb5`), die Icons dunkel. Oben erscheint eine
   grüne Meldung. Wallpaper, Leisten und Fensterrahmen bleiben, wie sie sind.
2. **Programme neu starten:** Ein Qt-Programm (Kvantum), ein GTK-3-Programm und – falls
   vorhanden – ein GTK-4-Programm (zum Beispiel aus GNOME) und ein Flatpak-Programm schließen
   und neu öffnen: alle hell.
3. **Übersicht:** Das Feld lautet „9 von 9 wie MikOS-Vorgabe (hell)“, die Überschrift
   „MikOS, helle Darstellung“, die Zeichnung ist hell. `desktop-studio --print` nennt
   „MikOS-Vorgaben: Fassung 1, helle Darstellung“.
4. **Akzentfarbe in hell:** Das erste Farbfeld ist jetzt „Dunkelblau (Vorgabe)“. Eine andere
   Farbe wählen und wieder zurück – wie in der dunklen Darstellung.
5. **Dunkel:** „Dunkel“ anklicken; alles ist wieder wie ausgeliefert. Unter „Eigene Themes“
   steht der Stand davor als „Stand vor dem letzten Wechsel“.
6. **Mit eigener Akzentfarbe wechseln:** in dunkel eine Farbe wählen, dann „Hell“ – die
   eigene Farbe bleibt, auch in Qt-Programmen.

Fehlt ein Teil der hellen Darstellung (Pakete nicht aktualisiert), sagt die rote Meldung, was
fehlt, und es ändert sich nichts. Liegt in `~/.config/gtk-4.0` eine eigene `gtk.css`, bleibt
sie, und die Meldung weist darauf hin. „MikOS“ anwenden (unten in der Liste) stellt immer
die dunkle Darstellung her.

### Akzentfarbe (neu in 0.6)

Oben auf der Seite steht die Karte „Akzentfarbe“ mit runden Farbfeldern. Das erste Feld ist
Eisblau, die Farbe der Vorgaben; daneben acht Vorschläge aus der Nord-Palette und „Eigene …“
für eine beliebige Farbe. Das geltende Feld hat einen kräftigen Rand.

1. **Farbe wählen:** zum Beispiel das rote Feld anklicken. Markierungen, Knöpfe und der
   Auswahlbalken in Plasma und in KDE-Programmen (Dolphin, Systemeinstellungen) werden sofort
   rot; oben erscheint eine grüne Meldung, rechts in der Karte steht „eigene Farbe #bf616a“.
2. **Qt-Programme:** ein Qt-Programm, das über Kvantum gezeichnet wird, schließen und neu öffnen
   (zum Beispiel den Kvantum Manager oder KeePassXC, falls installiert): Auch dort ist die
   Markierung rot. Dafür legt die App unter `~/.config/Kvantum/MikOSAkzent` eine Fassung des
   MikOS-Kvantum-Themes in der gewählten Farbe an.
3. **Was Eisblau bleibt:** GTK-Programme und die Ordner-Icons. Das ist so gewollt – dort ist die
   Farbe fest ins Theme eingebaut.
4. **Übersicht:** Die Zeichnung des Desktops zeigt den Knopf im Fenster in der neuen Farbe. Die
   Zeile „Kvantum-Theme“ steht jetzt unter den Abweichungen („MikOSAkzentDark“).
5. **Eigene Farbe:** „Eigene …“ öffnet die Farbauswahl; nach „OK“ gilt die gewählte Farbe.
6. **Zurück:** das erste Feld (Eisblau) anklicken. Alles ist wieder eisblau, in der Karte steht
   „wie vorgegeben“, die Übersicht meldet keine Abweichung mehr.
7. **Übersteht einen Theme-Wechsel:** eine Farbe wählen, dann ein anderes Design und wieder
   zurück anwenden – die Akzentfarbe bleibt. Nur „MikOS“ (und `mikos-look` im Terminal) stellt
   mit dem Auslieferungszustand auch Eisblau wieder her.

Gesicherte Themes enthalten die Akzentfarbe nicht; sie gilt unabhängig vom Theme.

### Themes

1. **Sichern:** oben rechts „Sichern …“, einen Namen eingeben. Der jetzige Stand erscheint unter
   „Eigene Themes“ und ist als „aktiv“ markiert.
2. **Wechseln:** ein installiertes Design anklicken – oben stehen seine Bestandteile – und
   „Anwenden“. Nach der Rückfrage wechselt das Aussehen; bereits geöffnete Programme übernehmen
   manches erst nach ihrem Neustart. Unter „Eigene Themes“ steht jetzt zusätzlich
   „Stand vor dem letzten Wechsel“.
3. **Zurück:** dein gesichertes Theme (oder „Stand vor dem letzten Wechsel“) anwenden. Alles soll
   wieder aussehen wie vorher: Farben, Leiste, Icons, Mauszeiger, Fensterrahmen, auch in
   GTK-Programmen.
4. **Exportieren und importieren:** Theme auswählen, „Exportieren …“, Datei speichern. Danach
   „Importieren …“ und dieselbe Datei wählen – das Theme steht ein zweites Mal in der Liste.
   Das zweite mit „Löschen“ wieder entfernen.
5. **MikOS:** zum Schluss „MikOS“ anwenden; die Übersicht meldet danach wieder, dass alles den
   Vorgaben entspricht.

Die Datei eines Themes nennt die Bestandteile nur beim Namen (lesbar mit jedem Texteditor); die
Themes selbst enthält sie nicht. Fehlt auf einem Rechner ein Bestandteil, steht das rot bei der
Einstellung, und beim Anwenden wird sie übersprungen. Eigene Themes liegen unter
`~/.local/share/desktop-studio/themes`.

Worauf zu achten ist – das Anwenden eigener Themes ist bisher nur mit Attrappen geprüft: ob nach
Schritt 3 wirklich jede der neun Einstellungen wieder stimmt (die Übersicht zeigt es), besonders
Icons, GTK-Theme, Kvantum und Fensterrahmen.

**Fehlendes nachinstallieren (neu in 0.10):** Steht bei einem Theme „nicht installiert“, zeigt die
Karte darunter „Installieren …“. Die Rückfrage nennt die Pakete, die die fehlenden Teile
mitbringen; „Installieren“ fragt nach dem Passwort. Zum Ausprobieren ein installiertes Design
wählen, dem etwas fehlt (etwa „Breeze Dämmerung“ ohne „breeze_cursors“), oder ein Profil, dessen
Icons es hier nicht gibt. Für Bestandteile außerhalb von MikOS und KDE findet die App das Paket nur,
wenn die Dateiliste der Paketquellen einmal geladen ist (`sudo pacman -Fy`); sonst sagt sie das.

**Exportieren samt Dateien (neu in 0.10):** „Exportieren …“ fragt jetzt „Nur die Namen“ oder „Samt
Dateien“. Samt Dateien entsteht ein Archiv (`.tar.gz`) mit Farbschema, Plasma-Stil, Icons,
Mauszeiger, Kvantum- und GTK-Theme; das Globale Design und Programmteile kommen nur beim Namen mit.
Die Meldung nennt, was drin ist, und die Größe. Gegenprobe: auf einem anderen Benutzerkonto (oder
in der VM) „Importieren …“ mit dem Archiv – die Meldung zählt auf, was eingerichtet wurde; was es
dort schon gibt, wird nicht ersetzt. Danach das Theme anwenden: Es sieht aus wie auf dem ersten
Rechner, auch wenn die Bestandteile dort nicht installiert waren.

**Rückgängig (neu in 0.7, oben rechts):** wendet „Stand vor dem letzten Wechsel“ an – nach einem
Theme, nach „Hell“/„Dunkel“ und nach „Vorgabe übernehmen“ in der Übersicht. Grau, wenn der
Desktop schon so aussieht.

## G. Profile (neu in 0.7)

Ein Profil hält den **ganzen** Desktop fest: die neun Einstellungen des Themes, die Akzentfarbe,
den Hintergrund von Desktop und Sperrbildschirm und die Leisten samt Widgets. Anwenden stellt
alles auf einmal um. Die Seite steht in der Seitenleiste zwischen Theme und Info.

1. **Erstes Profil:** Ohne Profile zeigt die Seite „Noch keine Profile“ und den Knopf
   „Jetzigen Desktop sichern …“. Den Auslieferungszustand als „Arbeit“ sichern. Die Karte zeigt
   eine Zeichnung des Desktops (Hintergrund, Leisten, Farben), „MikOS, dunkel“, die Leisten und
   den Hintergrund beim Namen, das Datum – und „aktiv“.
2. **Zweites Profil:** Desktop umbauen – „Hell“, eine andere Akzentfarbe, ein anderes Wallpaper
   (Desktop und Sperrbildschirm), ein anderes Layout. Dann „Sichern …“ als „Abends“.
3. **Wechseln:** auf der Karte „Arbeit“ auf „Anwenden“. Die Rückfrage nennt, was umgestellt wird.
   Danach ist alles wieder wie beim Sichern: dunkel, Eisblau, Gipfel auf Desktop und
   Sperrbildschirm (`Super+L`), die Leiste unten. Die Arbeitsfläche startet dabei kurz neu.
   Die Karte „Arbeit“ trägt „aktiv“.
4. **Rückgängig:** oben rechts. Der Stand vor dem Wechsel („Abends“) kommt vollständig zurück.
   Darunter steht, wann er festgehalten wurde; ist der Desktop schon so, ist der Knopf grau.
5. **Überschreiben:** Diskette auf einer Karte – das Profil hält danach den jetzigen Desktop fest
   (mit Rückfrage). **Löschen:** Papierkorb; am Desktop ändert sich nichts.

Worauf zu achten ist – das Anwenden ist bisher nur mit Attrappen geprüft: ob nach Schritt 3 und 4
wirklich alles stimmt (die Übersicht zeigt es), besonders Kvantum-Programme und GTK-Programme nach
einem Neustart, der Sperrbildschirm und die Leisten auf dem richtigen Bildschirm. Ändert sich nur
das Theme (Leisten und Hintergrund gleich), startet die Arbeitsfläche nicht neu.

Fehlt auf einem Rechner ein Bestandteil eines Profils (etwa ein Icon-Theme), steht das gelb auf
der Karte und wird beim Anwenden übersprungen. Profile liegen unter
`~/.local/share/desktop-studio/profiles`, der Stand vor dem letzten Wechsel im Unterordner
`vor-dem-letzten-wechsel`.

## H. System (neu in 0.12, Knöpfe seit 0.13, weitere Kernel seit 0.14, Updates und Bootmenü seit 0.17)

Die Seite steht in der Seitenleiste unter einem Strich, über „Info“. Vier Karten; jede lässt sich
mit einem Befehl im Terminal gegenprüfen. Dieselben Angaben gibt `desktop-studio --system` aus.

**Anzeigen**

1. **Aktualisierungen:** „Zuletzt vollständig aktualisiert am … – vor N Tagen (N Pakete)“. Gegenprobe:
   ```bash
   grep 'starting full system upgrade' /var/log/pacman.log | tail -n 1
   ```
   „Nach Updates suchen“ zeigt nach einigen Sekunden „N Aktualisierungen stehen aus“ mit der Liste
   (alte → neue Fassung); Gegenprobe: `checkupdates`. `pacman-contrib` kommt seit 0.13 mit.
2. **Kernel:** die installierten Kernel mit Fassung, „läuft“ beim laufenden (Gegenprobe `uname -r`),
   „LTS“ bei einem mit Langzeitpflege. Nach einem Kernel-Update ohne Neustart erscheint oben gelb
   „Neustart nötig“.
3. **Grafik und Treiber:** jede Grafikkarte mit Namen, „Treiber im Kernel: …“ und den wichtigsten
   Paketen (grün mit Fassung, rot „fehlt“). Auf Arch (Zweig `arch`, 0.18) gibt es kein chwd; die
   Karte heißt jetzt **„Hardware und Treiber“**: darunter WLAN und Bluetooth mit ihrem Treiber im
   Kernel und unter „Erkannt“ die Hardware-Regeln, die auf den Rechner zutreffen, je mit
   „eingerichtet“ oder „fehlt: …“ (Firmware, Pakete, Dienste). Beim HP-Notebook erwartet: Firmware,
   Microcode für Intel, Intel-Grafik, Ton (Sound Open Firmware), Bluetooth, Mobilfunk-Modem,
   Fingerabdruck-Leser, Sensoren, Thunderbolt. Konnte der Kernel beim Start Firmware nicht laden,
   steht das gelb darunter. Gegenproben:
   ```bash
   lspci -k | grep -A 3 -E 'VGA|3D|Display|Network|Audio'   # Name und "Kernel driver in use"
   desktop-studio --system | grep -E '^(Hardware|WLAN|Bluetooth|Firmware)'
   desktop-studio --hardware-fehlt                          # Regeln, bei denen etwas fehlt
   journalctl -k -b | grep -i firmware                      # was der Kernel geladen hat
   ```
4. **Aufräumen:** verwaiste Pakete (Gegenprobe `pacman -Qdtq`), der Paket-Zwischenspeicher und was
   sich frei machen ließe (Gegenprobe: `paccache -dk3` und `paccache -duk0`, nur Anzeige),
   `paccache.timer`. **Snapshots (neu in 0.13):** Zahl, ältester und jüngster – ohne Passwort
   (über das Werkzeug `snapshots-lesen`, das nur liest). Gegenprobe: `sudo snapper list`.

**Ändern (neu in 0.13).** Jeder Knopf öffnet erst eine Rückfrage: was im Einzelnen geschieht
(Pakete mit Fassung und Größe), ob vorher ein Snapshot entsteht, und den Knopf zum Ausführen. Danach
fragt das System nach dem Passwort eines Verwalters (einige Minuten lang nicht erneut). Während es
läuft, steht oben „Läuft: …“; danach grün, was geschehen ist (bei Paketen mit den Nummern der
Snapshots davor und danach) oder rot, was nicht geklappt hat. Die Seite liest danach neu ein.

5. **Abbrechen:** einen Knopf drücken, in der Rückfrage „Abbrechen“ – nichts passiert. Dann noch
   einmal, „Ausführen“, und bei der Passwortabfrage abbrechen: rot „Abgebrochen – … Nichts geändert.“
6. **Wöchentlich aufräumen einschalten** (Karte Aufräumen): danach „paccache.timer: an“; Gegenprobe
   `systemctl is-enabled paccache.timer`. Der Knopf heißt dann „Wöchentlich: ausschalten“. (Am
   besten eingeschaltet lassen.)
7. **Zwischenspeicher aufräumen:** nur aktiv, wenn es etwas frei zu machen gibt. Danach grün mit
   „N Paketdateien gelöscht, X frei geworden“; die Zeile „Frei zu machen“ sagt dann „Nichts frei zu
   machen“. Hierfür entsteht bewusst kein Snapshot (er hielte die Dateien fest).
8. **Verwaistes Paket entfernen** – zum Testen eins anlegen:
   ```bash
   sudo pacman -S --asdeps tree      # als Abhängigkeit installiert, von nichts gebraucht
   ```
   „Neu einlesen“: `tree` steht bei den verwaisten Paketen, mit Kästchen. Ohne Auswahl ist
   „Ausgewählte entfernen“ grau. Kästchen anhaken, entfernen: grün „Entfernt: tree. Snapshots dazu:
   …“; `pacman -Q tree` findet es nicht mehr; `sudo snapper list | tail -n 3` zeigt die Snapshots
   von snap-pac.
9. **Kernel:** Beim laufenden steht kein „Entfernen“, beim letzten auch nicht. Darunter (neu in
   0.14) „Weitere Kernel“: je eine Zeile mit Bezeichnung, Paket, einem Satz dazu und
   „Installieren“ – für LTS (`linux-lts`), Standard (`linux`) und **Liquorix** (`linux-lqx`),
   soweit sie noch fehlen (Arch, 0.18; BORE gab es nur bei CachyOS). Die Kopfdateien kommen mit,
   wenn welche installiert sind; bei NVIDIA das Modul (`nvidia-open` bzw. `nvidia-open-lts`) – für
   Liquorix gibt es keins, dort lehnt die Rückfrage ab, solange der Treiber nicht über DKMS läuft.
   Danach `pacman -Q | grep -E '^linux'` und im Bootmenü (Limine) nachsehen, ob der
   neue Kernel dort steht; einmal mit ihm starten, dann zeigt die Seite bei ihm „läuft“. Ist das
   System nicht aktuell, scheitert das Installieren mit einer Meldung – dann erst `sudo pacman -Syu`.
   **Liquorix** kommt aus einer eigenen Paketquelle. Die Rückfrage nennt deshalb zuerst zwei
   Schritte: Paketquelle liquorix.net eintragen und ihrem Schlüssel vertrauen
   (`C5AD B4F3 FEBB CE27 A3E5 4D7D 9AE4 0780 33F8 024D`, Steven Barrett). Gegenproben danach:
   ```bash
   tail -n 6 /etc/pacman.conf                                    # Abschnitt [liquorix] zwischen „>>> Liquorix“ und „<<< Liquorix“
   sudo pacman-key --list-keys C5ADB4F3FEBBCE27A3E54D7D9AE4078033F8024D   # uid: Steven Barrett <steven@liquorix.net>
   pacman -Si linux-lqx | grep -E '^(Repository|Version)'
   ```
   **Liquorix wieder entfernen:** „Entfernen“ beim Liquorix-Kernel (wenn er nicht läuft). Die
   Rückfrage sagt, dass danach Quelle und Schlüssel ausgetragen werden; `tail /etc/pacman.conf`
   zeigt dann keinen Abschnitt `[liquorix]` mehr, `sudo pacman-key --list-keys C5AD…` findet den
   Schlüssel nicht. Steht die Quelle noch da, aber kein Liquorix-Kernel, bietet die Seite
   „Austragen“ an.
10. **Hardware einrichten:** Ein Knopf erscheint nur, wenn bei einer Regel etwas fehlt
    („Einrichten“ bzw. „Alles einrichten (N)“). Die Rückfrage nennt je Regel die Pakete, Dienste
    und – bei NVIDIA – die Änderung an der Initramfs. Danach steht überall „eingerichtet“;
    `systemctl is-enabled bluetooth ModemManager` sagt `enabled`. Nach einer Neuinstallation hat
    `sudo mikos-apply` das schon erledigt (Schritt „Hardware“).
11. **Neu einlesen** (oben rechts) und das Zurückkommen ins Fenster lesen den Stand neu.

**Updates installieren (neu in 0.17).**

12. „Nach Updates suchen“, dann **„Jetzt aktualisieren“** (erscheint nur, wenn etwas aussteht). Die
    Rückfrage nennt die Zahl der Pakete und die ersten Namen, „danach die Flatpak-Apps“ und den
    Snapshot; ist ein Kernel dabei, steht „danach neu starten“ dabei. Nach dem Passwort zeigt die
    Seite unter „Läuft: …“ laufend, was pacman schreibt (`(3/12) upgrading …`), danach Flatpak.
    Am Ende grün „Das System ist aktualisiert.“ mit den Snapshot-Nummern; die Liste der
    ausstehenden Updates ist weg, „Zuletzt vollständig aktualisiert“ zeigt heute. „Ausgabe zeigen“
    in der grünen Meldung holt die Ausgabe wieder hervor. Gegenproben:
    ```bash
    checkupdates                                  # nichts mehr
    flatpak remote-ls --updates                   # nichts mehr
    sudo snapper list | tail -n 3                 # „pre“ und „post“ von snap-pac
    ```
    War ein Kernel dabei, erscheint oben gelb „Neustart nötig“.

**Bootmenü und Standard-Kernel (neu in 0.17).** Die Karte „Kernel“ liest das Bootmenü von Limine
(`/boot/limine.conf`, ohne Passwort über das Werkzeug `bootmenue-lesen`).

13. **Anzeige:** Unter den Kerneln steht „Bootmenü: Ohne Wahl startet der zuletzt gewählte Eintrag –
    nach 5 Sekunden.“ (so ist es bei dir bisher eingestellt). Fehlt ein installierter Kernel im
    Bootmenü, steht bei ihm rot „fehlt im Bootmenü“ und ein Knopf „Ins Bootmenü“. Gegenprobe:
    ```bash
    sudo grep -nE '^(timeout|default_entry|remember_last_entry):|^ *//[^/]' /boot/limine.conf
    desktop-studio --system | grep -A3 '^Bootmenü'
    ```
14. **Standard-Kernel festlegen:** in der Auswahl „Standard-Kernel“ z. B. `linux-lts`
    wählen, „Festlegen“. Die Rückfrage nennt: was ohne Wahl startet, was bisher galt, die neue
    Reihenfolge im Bootmenü und dass vorher ein Snapshot und eine Kopie der limine.conf entstehen.
    Danach grün „linux-lts startet jetzt ohne Wahl.“, beim Kernel der Hinweis „Standard“.
    Gegenproben:
    ```bash
    grep BOOT_ORDER /etc/default/limine           # BOOT_ORDER="linux-lts, *, *fallback, Snapshots"
    sudo grep -E '^(default_entry|remember_last_entry):' /boot/limine.conf   # 2 und no
    sudo limine-entry-tool --tree                  # MikOS: linux-lts zuerst
    ls /var/lib/desktop-studio/                   # limine-default.vorher, limine.conf.vorher
    ```
    **Neu starten:** Im Bootmenü steht LTS oben und ist markiert; ohne Tastendruck startet nach
    5 Sekunden LTS (`uname -r` endet auf `-lts`). Einmal im Bootmenü `linux` wählen: startet
    diesmal, beim nächsten Neustart ohne Wahl wieder LTS. Danach in der App zurück auf
    `linux` stellen.
15. **Neuer Kernel bei festem Standard:** z. B. Liquorix installieren – der Standard bleibt oben,
    Liquorix steht darunter zur Wahl.
16. **Fehlender Eintrag** (nur zum Testen): `sudo limine-entry-tool --remove linux-lts`,
    „Neu einlesen“ – bei LTS „fehlt im Bootmenü“ und „Ins Bootmenü“; eintragen, danach steht er
    wieder da.

Worauf zu achten ist: ob die Rückfragen verständlich sagen, was passiert; ob die Meldungen danach
stimmen; ob etwas gelb ist, das in Ordnung ist (oder umgekehrt); beim Bootmenü, ob nach dem
Neustart wirklich der gewählte Kernel startet.

## H2. Drucker (neu in 0.15)

Die Seite steht in der Seitenleiste unter „System“. Seit diesem Stand bringt MikOS das Drucken mit:
`mikos-desktop` zieht `cups`, `cups-filters`, `ipp-usb`, `nss-mdns`, `print-manager` und
`system-config-printer` nach – Treiberpakete bewusst nicht. Auf deinem Notebook kommen sie mit dem
nächsten Update; danach einmal `sudo mikos-apply` (schaltet Druckdienst und Druckersuche ein und
trägt nss-mdns in `/etc/nsswitch.conf` ein, damit Drucker im Netz unter ihrem Namen erreichbar
sind) – oder auf der Seite „Drucken einrichten“.

```bash
sudo pacman -Syu
sudo mikos-apply
desktop-studio --drucker          # derselbe Stand als Text (sucht ein paar Sekunden im Netz)
```

Drei Karten:

1. **Gefundene Drucker:** dein Brother MFC-L8690CDW erscheint mit „Im Netz · BRW….local“ und grün
   „Geht ohne Treiber (AirPrint / IPP Everywhere)“, darunter „Einrichten“. Gegenprobe:
   ```bash
   ippfind -T 3 _ipp._tcp -x echo '{service_name}' '{txt_ty}' \;
   ```
   Ein Drucker, der einen Treiber braucht, steht mit „Braucht einen Treiber – in den
   Druckereinstellungen einrichten“ und einem Knopf dorthin – nie mit einem geratenen Treiber.
2. **Einrichten:** die Rückfrage nennt Name, Verbindung, „Ohne Treiber (IPP Everywhere)“ und – wenn
   es noch keinen gibt – „Wird Standarddrucker“; kein Snapshot (keine Pakete). Der Drucker muss
   eingeschaltet sein. Danach grün „… ist eingerichtet als „Brother_MFC-L8690CDW_series““, und bei
   den gefundenen steht „Eingerichtet als …“. Gegenproben:
   ```bash
   lpstat -v                     # device for Brother_MFC-L8690CDW_series: dnssd://Brother%20MFC-L8690CDW%20series._ipp._tcp.local/?uuid=…
   lpstat -d                     # Standarddrucker
   lpoptions -p Brother_MFC-L8690CDW_series | tr ' ' '\n' | grep make-and-model   # … - IPP Everywhere
   ```
3. **Eingerichtete Drucker:** Name, „Standard“, „Ohne Treiber (IPP Everywhere)“ oder der Treiber,
   Verbindung. **Testseite** (ohne Passwort): kommt aus dem Brother; grün „Testseite an … geschickt
   (Auftrag …)“. Danach aus einem Programm drucken (Kate, Okular, Helium): im Druckdialog den
   Brother wählen, beidseitig und Farbe ausprobieren. **Entfernen** (mit Rückfrage): danach zeigt
   `lpstat -v` ihn nicht mehr, und „Einrichten“ ist wieder da.
4. **Drucken** (Grundausstattung): Druckdienst „bereit, startet bei Bedarf“ (oder „läuft“),
   Druckersuche „an“, Druckernamen im Netz „werden aufgelöst (nss-mdns)“, ipp-usb „installiert“,
   Druckereinstellungen „da, mit Treiber-Empfehlung“. Gegenprobe für die Namen:
   `grep '^hosts:' /etc/nsswitch.conf` (enthält `mdns4_minimal [NOTFOUND=return]`) und
   `getent hosts BRW….local` (der Name aus der Karte „Gefundene Drucker“).
   Fehlt etwas, steht oben gelb „Zum Drucken fehlt noch etwas“ mit „Drucken einrichten“. Probe:
   `sudo systemctl disable --now avahi-daemon.service`, „Neu suchen“: Druckersuche rot „aus“, im Netz
   wird nicht gesucht; „Drucken einrichten“ schaltet sie wieder ein.
5. **Druckereinstellungen** (oben rechts und auf der Karte): öffnen die Druckerverwaltung von KDE.

Worauf zu achten ist: ob dein Brother gefunden wird und ohne Treiber druckt (auch beidseitig und in
Farbe); wie lange „Suche nach Druckern im Netz …“ dauert; ob ein anderer Drucker (z. B. bei der
Arbeit) falsch eingeordnet wird.

## H3. Vela (neu in 0.16)

Die Seite steht in der Seitenleiste unter „Drucker“. Sie installiert Vela als zweite Sitzung neben
Plasma; Plasma bleibt, wie es ist. Vela ist Beta.

```bash
desktop-studio --vela             # derselbe Stand als Text
```

1. **Voraussetzungen:** Prozessor, Grafik und Kernel grün mit Häkchen. Auf deinem Notebook steht bei
   Grafik der Name der Grafikkarte und „(Vulkan 1.4)“. Gegenproben:
   ```bash
   vulkaninfo --summary | grep -E 'apiVersion|deviceName|deviceType'
   uname -r
   ```
   Fehlt eine Voraussetzung, steht sie rot, und „Vela installieren“ ist ausgegraut, mit dem Grund
   darunter. Ton (PipeWire und WirePlumber) ist nur eine Auskunft.
2. **Installieren:** Die Karte „Vela“ zeigt „Nicht installiert“, die Fassung in der
   MikOS-Paketquelle und wie viel dazukäme. Die Rückfrage nennt das Paket, die zusätzlichen Pakete,
   was herunterzuladen ist, dass Plasma bleibt, und dass vorher ein Snapshot entsteht. Nach dem
   Passwort dauert es ein paar Minuten; danach grün „Vela ist installiert. Zum Ausprobieren
   abmelden …“. Gegenproben:
   ```bash
   pacman -Q mikos-vela
   cat /usr/share/doc/mikos-vela/STAND
   ls /usr/share/wayland-sessions/          # plasma.desktop und vela.desktop
   snapper -c root list | tail -n 3         # Snapshot „vor dem Installieren von Vela“ (bzw. von snap-pac)
   ```
3. **Ausprobieren:** „Abmelden …“ öffnet den Abmelden-Dialog von Plasma. Im Anmeldebildschirm unten
   links die Sitzung „Vela“ wählen und anmelden. Zurück: abmelden, Sitzung „Plasma“ wählen. Dabei
   prüfen: ob Vela startet, auf beiden Bildschirmen des Ultrawide richtig aussieht, Ton geht und die
   deutschen Texte da sind ([VELA-TEST.md](VELA-TEST.md)).
4. **In Vela angemeldet** (Desktop Studio in Vela öffnen, oben gelber Hinweis, dass es keine
   Plasma-Sitzung ist): Die Karte zeigt „läuft gerade“ und „Du bist gerade in Vela angemeldet“;
   „Vela entfernen“ ist gesperrt.
5. **Entfernen** (wieder in Plasma): Die Rückfrage nennt die Pakete, die gehen, und dass
   `~/.config/vela` bleibt. Danach steht „Nicht installiert“, und `pacman -Q mikos-vela` findet
   nichts mehr. Im Anmeldebildschirm gibt es keine Sitzung „Vela“ mehr.

Worauf zu achten ist: ob die Voraussetzungen auf deinem Notebook stimmen (vor allem die Grafik);
wie lange das Installieren dauert; ob nach dem Entfernen etwas von Vela übrig bleibt
(`pacman -Qdtq` zeigt keine Waisen, die vorher nicht da waren).

## I. Nichts verbogen

Die Übersicht ändert nichts; Wallpaper-, Layout-, Theme- und Profil-Seite ändern nur deine eigenen
Einstellungen und legen Zuschnitte, Sicherungen, Themes, Layouts und Profile in deinem
Benutzerordner ab. Systemrechte braucht die App nur zum Nachinstallieren von Paketen, für den
Hintergrund des Anmeldebildschirms und für die Knöpfe der Seiten System, Drucker und Vela – jeweils mit
Passwortabfrage ([SICHERHEIT.md](SICHERHEIT.md)).
Gegenproben nach dem Test:
```bash
ls ~/.local/share/wallpapers/desktop-studio/     # die Zuschnitte, sonst nichts
pacman -Qkk mikos-settings mikos-sddm            # keine veränderten Paketdateien
mikos-look                                       # meldet keine beiseitegelegten Dateien
```
`mikos-look` setzt dabei auch das Wallpaper wieder auf „MikOS Gipfel“. Den Anmeldebildschirm
ändert die App nur über „Für die Anmeldung übernehmen“ (Abschnitt D); nach „Vorgabe“ zeigt er
wieder den Gipfel, und `pacman -Qkk mikos-sddm` meldet auch dann keine veränderten Dateien.

## Wenn etwas nicht geht

**Für jede Rückmeldung hilfreich:** auf der Info-Seite „Bericht kopieren“ und den Text mitschicken
(oder die Ausgabe von `desktop-studio --report`).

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
