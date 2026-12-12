---
name: Desktop-Studio-Test
about: Protokoll eines Tests der App Desktop Studio – Checkliste zum Abhaken
title: "Desktop-Studio-Test vom TT.MM.JJJJ"
---

Anleitung zu jedem Abschnitt: [docs/DESKTOP-STUDIO-TEST.md](https://github.com/erebus04/mikos/blob/main/docs/DESKTOP-STUDIO-TEST.md)

**Paket:** (Ausgabe von `pacman -Q mikos-desktop-studio`)
**Getestet auf:** Notebook / VM

Nach „Create“ lassen sich die Kästchen anklicken. Stimmt etwas nicht: Kästchen leer lassen und
unter dem Punkt eine Zeile dazuschreiben (Stift-Symbol oben rechts) oder unten kommentieren.

### A. Installieren
- [ ] `sudo pacman -Syu` läuft ohne Fehler durch; `mikos-desktop-studio` ist danach installiert (gehört zu `mikos-desktop`)

### B. Starten
- [ ] „Desktop Studio“ steht im Startmenü und öffnet sich
- [ ] Das Fenster sieht aus wie die übrigen KDE-Programme (Farben, Stil, Symbole)
- [ ] Seitenleiste mit Übersicht, Wallpaper, Layout, Theme, Profile, System, Drucker, Vela – jeweils mit Symbol
- [ ] „Info“ unten in der Seitenleiste zeigt die Fassung der App und die Lizenz
- [ ] „Bericht kopieren“ auf der Info-Seite: Der eingefügte Text beginnt mit „Desktop Studio“ und der Fassung, nennt die Sitzung „KDE“ und die Leisten
- [ ] In der Plasma-Sitzung steht kein gelber Hinweis über den Seiten
- [ ] Etwas außerhalb der App geändert (z. B. Farbschema), Fenster wieder nach vorn geholt: Die Übersicht zeigt den neuen Stand von selbst

### C. Übersicht
- [ ] Oben eine Zeichnung des Desktops: Wallpaper, Leisten an der richtigen Stelle, Fenster in den Farben des Farbschemas
- [ ] Daneben der Stand in Worten („MikOS, wie ausgeliefert“ oder die Zahl der Änderungen) und „… von 9 wie MikOS-Vorgabe“
- [ ] Drei Kacheln Wallpaper, Layout, Theme mit Vorschau und richtigem Namen; ein Klick öffnet die Seite, die Seitenleiste zieht mit
- [ ] „Alle 9 Einstellungen anzeigen“ zeigt neun Kacheln mit Zeichnung; die Werte stimmen mit `mikos-info` überein
- [ ] Die Zeichnungen passen: Vorschaubild des Designs, Farben von Farbschema, Kvantum und GTK, vier farbige Symbole bei Icons
- [ ] Fenster größer gezogen, geschlossen, wieder geöffnet: gleiche Größe; maximiert geschlossen → öffnet maximiert
- [ ] Anderes Farbschema gewählt → „Neu einlesen“ zeigt die Abweichung mit Vorgabe und dem Knopf „Vorgabe übernehmen“
- [ ] „Vorgabe übernehmen“ stellt das Farbschema zurück, die Zeile verschwindet
- [ ] „Als Theme sichern …“ legt ein eigenes Theme an; die Übersicht nennt danach seinen Namen
- [ ] „Zurück zur MikOS-Vorgabe …“ (nur bei Abweichungen) stellt Design und Wallpaper wieder her, die Leisten bleiben
- [ ] Nach einem Layout-Wechsel zeigt die Übersicht die neuen Leisten (gegebenenfalls nach „Neu einlesen“)
- [ ] `desktop-studio --print` gibt die Übersicht als Text aus, am Ende mit Theme, Wallpaper und Layout

### D. Wallpaper
- [ ] „MikOS Gipfel“ ist der erste Eintrag, als „gesetzt“ markiert und vorausgewählt
- [ ] Vorschaubilder erscheinen, im Seitenverhältnis des Bildschirms
- [ ] Mehrere Bildschirme: Liste oben, der breiteste ist vorausgewählt; Wechsel ändert die Vorschau
- [ ] „Eigenes Bild …“: das Foto erscheint oben in der Vorschau
- [ ] Regler „Lage des Ausschnitts“ verschiebt die Vorschau
- [ ] „Anwenden“: Desktop-Hintergrund wechselt, grüne Meldung erscheint
- [ ] Der Ausschnitt auf dem Desktop entspricht der Vorschau
- [ ] Sperrbildschirm (`Super+L`) zeigt das Bild
- [ ] Zurück zu „MikOS Gipfel“ klappt
- [ ] Ohne `archlinux-wallpaper`: am Ende der Seite „Mehr Hintergründe“ mit dem Knopf „Installieren“
- [ ] „Installieren“ fragt nach dem Passwort; danach stehen die neuen Hintergründe in der Auswahl, das Angebot ist weg
- [ ] Passwortabfrage geschlossen: Meldung „Abgebrochen“, nichts installiert
- [ ] „Rückgängig“ nach einem „Anwenden“: Desktop und Sperrbildschirm zeigen wieder das Bild davor; danach ist der Knopf grau
- [ ] „Jetzt –“ nennt Desktop und Sperrbildschirm richtig; das Bild des Sperrbildschirms trägt das Schloss-Symbol
- [ ] Mit Dock: „nur auf …“ setzt das Bild nur auf dem gewählten Bildschirm; zwei Bildschirme, zwei Bilder
- [ ] Nur „Sperrbildschirm“ angehakt: `Super+L` zeigt das neue Bild, der Desktop bleibt
- [ ] „Diashow …“ mit „jede Minute“: Desktop wechselt das Bild; mit Sperrbildschirm auch dort
- [ ] „Rückgängig“ nach der Diashow: das Einzelbild davor ist zurück
- [ ] „Für die Anmeldung übernehmen“: Passwortabfrage „Hintergrund des Anmeldebildschirms ändern“; nach dem Abmelden zeigt der Anmeldebildschirm das Bild
- [ ] „Vorgabe“ beim Anmeldebildschirm: wieder der Gipfel; `pacman -Qkk mikos-sddm` meldet nichts

### E. Layout
- [ ] Fünf Karten mit Vorschau, „MikOS-Standard“ zuerst und als „Vorgabe“ markiert
- [ ] Die Karte des eingerichteten Layouts trägt „aktiv“; nach „Anwenden“ und nach „Rückgängig“ wandert die Markierung mit (spätestens nach drei Sekunden)
- [ ] „Anwenden“ fragt nach, bevor es die Leisten ersetzt
- [ ] „Fokus“: schmale Leiste oben, Dock unten blendet sich aus und kommt am unteren Rand wieder
- [ ] „COSMIC-Stil“: Leiste oben, Dock unten weicht Fenstern aus
- [ ] „Deepin-Stil“: ein Dock unten in der Mitte
- [ ] „Klassisch“: eine Leiste unten über die volle Breite
- [ ] Das Startmenü trägt in jedem Layout das Gipfel-Logo
- [ ] Leisten und Dock liegen auf dem richtigen Bildschirm
- [ ] Nach dem Anwenden: grüne Meldung, darunter „Letzte Sicherung: …“ mit Uhrzeit
- [ ] „Rückgängig“ bringt die vorherige Anordnung zurück (Leisten verschwinden kurz)
- [ ] Mehrmals „Rückgängig“ geht Schritt für Schritt zurück
- [ ] „MikOS-Standard“ stellt die Leiste des Auslieferungszustands wieder her
- [ ] Eigene Leisten eingerichtet, „Sichern …“: Karte unter „Eigene Layouts“ mit Vorschau und „aktiv“
- [ ] Nach einer Vorlage das eigene Layout angewendet: Leisten und Widgets wie gesichert, der Hintergrund ist der jetzige
- [ ] Die Übersicht nennt das eigene Layout beim Namen
- [ ] Papierkorb auf der Karte löscht das eigene Layout, die Leisten bleiben

### F. Theme
- [ ] Nach `sudo pacman -Syu`: Karte „Darstellung“ mit „Dunkel“ (gedrückt) und „Hell“
- [ ] „Hell“: Plasma, Leiste, KDE-Programme hell, Markierungen dunkelblau; Wallpaper und Leisten bleiben
- [ ] Neu gestartet hell: Qt-Programm (Kvantum), GTK-3-Programm, GTK-4-Programm, Flatpak-Programm (soweit vorhanden)
- [ ] Übersicht in hell: „9 von 9 wie MikOS-Vorgabe (hell)“, Überschrift „MikOS, helle Darstellung“
- [ ] In hell ist das erste Farbfeld „Dunkelblau (Vorgabe)“
- [ ] „Dunkel“ stellt den Auslieferungszustand wieder her
- [ ] Eine eigene Akzentfarbe übersteht den Wechsel auf hell und zurück, auch in Qt-Programmen
- [ ] Karte „Akzentfarbe“ mit Farbfeldern; das Feld der geltenden Farbe (Eisblau) ist hervorgehoben
- [ ] Ein anderes Feld anklicken: Markierungen in Plasma und KDE-Programmen wechseln sofort die Farbe
- [ ] Ein neu gestartetes Qt-Programm (Kvantum) zeigt die neue Farbe ebenfalls
- [ ] GTK-Programme und Ordner-Icons bleiben eisblau (so gewollt)
- [ ] „Eigene …“ öffnet die Farbauswahl; die gewählte Farbe wird übernommen
- [ ] Das erste Feld stellt Eisblau wieder her; die Übersicht meldet danach keine Abweichung
- [ ] Die Akzentfarbe übersteht einen Wechsel zu einem anderen Design und zurück; „MikOS“ anwenden stellt Eisblau wieder her
- [ ] Drei Abschnitte: MikOS, Eigene Themes, Installierte Designs – Karten mit Vorschau
- [ ] „MikOS“ ist als „aktiv“ markiert, solange nichts verstellt ist
- [ ] „Sichern …“ legt den jetzigen Stand unter dem eingegebenen Namen an
- [ ] Ein installiertes Design anwenden: Rückfrage, danach wechselt das Aussehen
- [ ] „Stand vor dem letzten Wechsel“ erscheint unter den eigenen Themes
- [ ] Das gesicherte Theme anwenden: alles sieht wieder aus wie vorher
- [ ] Die Übersicht zeigt danach dieselben neun Werte wie vor dem Wechsel
- [ ] Icons, Mauszeiger und Fensterrahmen stimmen wieder
- [ ] GTK-Programme (z. B. Helium, Firefox) stimmen wieder
- [ ] „Exportieren …“ schreibt eine Datei, „Importieren …“ nimmt sie wieder auf
- [ ] „Löschen“ entfernt ein eigenes Theme
- [ ] „MikOS“ anwenden stellt den Auslieferungszustand wieder her
- [ ] „Rückgängig“ (oben rechts) nach einem Theme-Wechsel oder „Hell“: der Stand davor ist zurück; danach grau
- [ ] Theme mit fehlenden Teilen: „Installieren …“ nennt die Pakete, installiert nach Passwort; danach fehlt nichts mehr
- [ ] „Exportieren …“ → „Samt Dateien“: Archiv entsteht, Meldung nennt Inhalt und Größe
- [ ] Archiv auf anderem Konto/VM importiert: Meldung zählt Eingerichtetes auf; Theme angewendet sieht aus wie im Original
- [ ] Seitenleiste lässt sich ein- und ausklappen

### G. Profile
- [ ] Ohne Profile: „Noch keine Profile“ mit „Jetzigen Desktop sichern …“
- [ ] Auslieferungszustand als „Arbeit“ gesichert: Karte mit Zeichnung (Hintergrund, Leisten, Farben), „MikOS, dunkel“, Leisten, Hintergrund, Datum, „aktiv“
- [ ] Umgebaut (Hell, Akzentfarbe, Wallpaper, Layout) und als „Abends“ gesichert
- [ ] „Arbeit“ angewendet: dunkel, Eisblau, Gipfel auf Desktop und Sperrbildschirm, Leiste unten – „aktiv“ wandert mit
- [ ] Neu gestartete Qt- und GTK-Programme passen zum angewendeten Profil
- [ ] „Rückgängig“ holt „Abends“ vollständig zurück; danach grau
- [ ] Profil mit gleichen Leisten und gleichem Hintergrund angewendet: Arbeitsfläche startet nicht neu
- [ ] Diskette überschreibt ein Profil mit dem jetzigen Desktop (mit Rückfrage), Papierkorb löscht es
- [ ] Profil mit Teilen, die hier fehlen: „Installieren …“ auf der Karte nennt die Pakete

### H. System
- [ ] Anzeige wie in 0.12 (Aktualisierungen, Kernel, Grafik, Aufräumen); `desktop-studio --system` gibt dasselbe aus
- [ ] Snapshots: Zahl, ältester und jüngster – ohne Passwortabfrage; wie bei `sudo snapper list`
- [ ] „Nach Updates suchen“: Liste wie bei `checkupdates`
- [ ] Rückfrage abbrechen: nichts passiert; Passwortabfrage abbrechen: rot „Abgebrochen – … Nichts geändert.“
- [ ] Wöchentlich aufräumen einschalten: danach „an“, `systemctl is-enabled paccache.timer` → enabled
- [ ] Zwischenspeicher aufräumen: grün mit gelöschten Dateien und frei gewordenem Platz; danach „Nichts frei zu machen“
- [ ] Verwaistes Paket (`sudo pacman -S --asdeps tree`): ohne Auswahl grau; ausgewählt entfernt, mit Snapshot-Nummern
- [ ] Kernel: kein „Entfernen“ beim laufenden und beim letzten
- [ ] (optional) LTS entfernen und wieder installieren; beide im Bootmenü (Limine)
- [ ] „Weitere Kernel“: Liquorix mit Satz und „Installieren“ (nur, was fehlt; auf Arch kein BORE)
- [ ] Liquorix installieren: steht im Bootmenü, startet; die Seite zeigt ihn mit „läuft“
- [ ] Liquorix: Rückfrage nennt Quelle und Schlüssel; danach `[liquorix]` am Ende von /etc/pacman.conf, Schlüssel mit uid Steven Barrett
- [ ] Liquorix startet; Entfernen nimmt Quelle und Schlüssel wieder mit
- [ ] Treiber: kein Knopf, wenn alles da ist
- [ ] (0.18, Arch) Karte „Hardware und Treiber“: WLAN und Bluetooth mit Treiber; unter „Erkannt“ je Regel „eingerichtet“ oder „fehlt: …“ (beim HP-Notebook: Intel-Grafik, Ton, Bluetooth, Fingerabdruck, Mobilfunk, Sensoren, Thunderbolt, Microcode)
- [ ] (0.18) Fehlt etwas: „Einrichten“ – Rückfrage nennt Pakete und Dienste; danach alles „eingerichtet“ (`desktop-studio --hardware-fehlt` gibt eine leere Zeile aus)
- [ ] (0.18) Fehlende Firmware wird gelb gemeldet (nur, wenn es welche gibt)
- [ ] (0.18) Fingerabdruck in den Systemeinstellungen (Benutzer) einrichten; danach nimmt `sudo true` den Finger an, ohne eingerichteten Finger das Passwort
- [ ] Rückfragen und Meldungen verständlich (sonst notiert, welche)
- [ ] (0.17) „Jetzt aktualisieren“: Rückfrage mit Paketen und Flatpak; Ausgabe läuft mit; danach grün, Liste leer, `checkupdates` leer
- [ ] (0.17) Kernel-Karte: „Ohne Wahl startet der zuletzt gewählte Eintrag – nach 5 Sekunden“; kein Kernel „fehlt im Bootmenü“
- [ ] (0.17) Standard-Kernel LTS festlegen: Rückfrage verständlich; `BOOT_ORDER` beginnt mit linux-lts, `remember_last_entry: no`
- [ ] (0.17) Neustart ohne Tastendruck: LTS startet (`uname -r`); einmal anderen gewählt – nächster Neustart wieder LTS
- [ ] (0.17) Zurück auf linux gestellt; startet ohne Wahl
- [ ] (0.17, optional) `sudo limine-entry-tool --remove linux-lts`: „fehlt im Bootmenü“, „Ins Bootmenü“ trägt ihn wieder ein

### H2. Drucker (neu in 0.15)
- [ ] Nach `sudo pacman -Syu` und `sudo mikos-apply`: cups, ipp-usb, nss-mdns, print-manager, system-config-printer installiert; Karte „Drucken“ ohne Rot
- [ ] `grep '^hosts:' /etc/nsswitch.conf` enthält `mdns4_minimal [NOTFOUND=return]`; `getent hosts` mit dem Namen des Brother (….local) findet eine Adresse
- [ ] Brother MFC-L8690CDW unter „Gefundene Drucker“: im Netz, „Geht ohne Treiber“
- [ ] „Einrichten“: Rückfrage verständlich; danach „Eingerichtet als …“, `lpstat -v` zeigt ihn, er ist Standard
- [ ] Testseite kommt aus dem Brother
- [ ] Aus einem Programm gedruckt: beidseitig und Farbe gehen
- [ ] „Entfernen“: danach weg, „Einrichten“ wieder da
- [ ] Druckersuche aus (`sudo systemctl disable --now avahi-daemon`): rot, gelber Hinweis; „Drucken einrichten“ schaltet sie wieder ein
- [ ] „Druckereinstellungen“ öffnet die Druckerverwaltung von KDE
- [ ] Dauer der Suche beim Öffnen der Seite: ____ Sekunden

### H3. Vela (neu in 0.16)
- [ ] Voraussetzungen: Prozessor, Grafik (Name der Grafikkarte, Vulkan 1.4) und Kernel grün
- [ ] Karte „Vela“: „Nicht installiert“, Fassung in der Paketquelle, was dazukäme
- [ ] „Vela installieren“: Rückfrage verständlich; danach grün, `pacman -Q mikos-vela` findet es, Snapshot ist da
- [ ] „Abmelden …“ öffnet den Abmelden-Dialog; im Anmeldebildschirm gibt es die Sitzung „Vela“
- [ ] Vela startet; zurück zu Plasma geht
- [ ] In Vela angemeldet: „läuft gerade“, „Vela entfernen“ gesperrt
- [ ] „Vela entfernen“ (in Plasma): danach „Nicht installiert“, keine Sitzung „Vela“ mehr, `pacman -Qdtq` ohne neue Waisen
- [ ] Dauer des Installierens: ____ Minuten

### I. Nichts verbogen
- [ ] `pacman -Qkk mikos-settings mikos-sddm` meldet keine veränderten Dateien
- [ ] `mikos-look` meldet keine beiseitegelegten Dateien
- [ ] Anmeldebildschirm nach „Vorgabe“ wieder mit dem Gipfel

### Aufgefallen / Wünsche für die nächsten Seiten

