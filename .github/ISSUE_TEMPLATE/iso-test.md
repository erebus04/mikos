---
name: ISO-Test
about: Protokoll eines Tests des MikOS-ISO – Checkliste zum Abhaken
title: "ISO-Test vom TT.MM.JJJJ"
---

Anleitung: [iso/README.md](https://github.com/erebus04/mikos/blob/main/iso/README.md), Abschnitt „Testen auf einem echten Rechner“ oder „Testen in VMware“

**ISO:** mikos-JJJJ.MM.TT-x86_64.iso (Release `iso`)
**Getestet auf:** Notebook / VMware

Nach „Create“ lassen sich die Kästchen anklicken. Stimmt etwas nicht: Kästchen leer lassen und
darunter eine Zeile dazuschreiben (Stift-Symbol oben rechts) oder unten kommentieren.

### A. Vorbereitung
- [ ] ISO geladen; Prüfsumme stimmt mit der Seite des Release überein
- [ ] Notebook: alles gesichert, was bleiben soll (die Platte wird gelöscht); Secure Boot aus; ISO auf dem USB-Stick
- [ ] VM: **UEFI** (Secure Boot aus), 4 GB Arbeitsspeicher, 2 Kerne, 40 GB Platte

### B. Live-System
- [ ] Bootmenü des Mediums: „MikOS installieren (Live-System)“, nirgends „Arch Linux“
- [ ] Start ohne Anmeldung bis zur grafischen Oberfläche (Plasma, MikOS-Hintergrundbild), alles auf Deutsch
- [ ] Fenster mit der Begrüßung öffnet sich; Symbol „MikOS installieren“ liegt auf dem Desktop
- [ ] Maus/Touchpad und Tastatur gehen; Tastatur ist deutsch (z, y, ä, ö, ü, ß an der richtigen Stelle)
- [ ] WLAN: Netze erscheinen unter dem Netzwerk-Symbol unten rechts, Verbinden geht (ohne Frage nach einer „Brieftasche“)
- [ ] Das Fenster meldet danach „Netz und MikOS-Paketquelle sind erreichbar“ und fragt „MikOS jetzt installieren?“

### C. Installation
- [ ] Platte wird angeboten (Nummer, Größe)
- [ ] Rechnername, Benutzer, Name und Passwort (zweimal) verständlich abgefragt
- [ ] Ohne **JA** bricht es ab, ohne etwas zu ändern
- [ ] Läuft ohne weitere Fragen durch bis „Fertig“ (Dauer notieren: ___ Minuten)
- [ ] Der Bildschirm wird währenddessen nicht gesperrt
- [ ] Unter „Prüfen“: „Bootmenü: … Einträge unter MikOS“, „Anmeldebildschirm: SDDM“, „Systemkennung: MikOS“
- [ ] Frage „Jetzt neu starten?“ – Neustart geht

### D. Erster Start
- [ ] Limine-Menü mit dem Eintrag „MikOS“ (aufgeklappt: linux, linux-lts) und Gipfel-Hintergrund
- [ ] Gipfel-Startbild (Plymouth)
- [ ] Anmeldebildschirm von MikOS: Sperrbild mit Uhr und deutschem Datum; Taste oder Klick öffnet die Anmeldung
- [ ] Anmelden mit Benutzer und Passwort geht; falsches Passwort: Meldung in Rot, Feld wackelt, danach erneut möglich
- [ ] Unten: Tastaturbelegung (falls mehrere), Bildschirmtastatur (deutsch), Ein/Aus mit Bereitschaft, Neu starten, Ausschalten
- [ ] Hintergrund des Anmeldebildschirms in MikOS Cockpit ändern – nach dem Abmelden sichtbar
- [ ] Nach der ersten Anmeldung öffnet sich kein Begrüßungsassistent von KDE (plasma-welcome ist nicht installiert)
- [ ] Desktop im MikOS-Design: dunkle, deckende Leiste in der Fensterfarbe, Gipfel-Startknopf, Breeze-Fensterrahmen mit dunkler Titelleiste
- [ ] Startmenü und Kurzinfos (Maus über ein Symbol der Leiste) sind deckend, nicht durchscheinend
- [ ] Programme (Dolphin, Kate, Systemeinstellungen): Knöpfe, Listen und Rollbalken im Breeze-Stil mit MikOS-Farben – Auswahl in Eisblau, nichts grell oder unlesbar
- [ ] Systemeinstellungen › Farben und Designs: Farbschema „MikOS Dunkel“, Plasma-Stil „MikOS“, Anwendungsstil „Breeze“ sind gewählt
- [ ] GTK-Programme (z. B. ein Datei-Dialog aus Helium, oder ein GTK-Programm aus Flathub): dunkel mit MikOS-Farben, Auswahl in Eisblau – nicht hellgrau oder im alten Colloid-Look
- [ ] MikOS Cockpit › Aussehen › Hell: auch GTK-Programme werden hell (offene Programme mit GTK 3 sofort, andere nach einem Neustart)
- [ ] Netz geht (Browser Helium öffnet eine Seite)
- [ ] Ton geht (Lautstärke ändern gibt einen Klang)
- [ ] Ein Terminal (Konsole) öffnet fish und begrüßt mit dem MikOS-Logo
- [ ] `sudo pacman -Syu` geht mit dem eigenen Passwort

### E. MikOS
- [ ] Desktop Studio startet; Seite System: Kernel linux (läuft) und linux-lts (LTS), Bootmenü gelesen
- [ ] Seite System, Karte „Hardware und Treiber“: nichts rot (in der VM: „VMware: Gastwerkzeuge“ eingerichtet)
- [ ] Notebook: WLAN und Bluetooth gehen; Ton aus den Lautsprechern; Helligkeitstasten; Zuklappen und Aufwachen
- [ ] Notebook: Fingerabdruck in den Systemeinstellungen (Benutzer) angelernt; `sudo -k; sudo true` nimmt den Finger an
- [ ] Notebook: Mobilfunk-Modem wird angeboten (unsicher – wenn nicht, bitte `mmcli -L` dazuschreiben)
- [ ] Helium und FreeCAD im Startmenü; OnlyOffice und Orca Slicer (beide von Flathub) einige Minuten nach dem ersten Start
- [ ] OnlyOffice öffnet eine Datei aus dem eigenen Ordner (Dokumente) und speichert sie wieder
- [ ] `mikos-info` zeigt Systemkennung MikOS und „Snapshots im Bootmenü 5“
- [ ] Nach einem Update (`sudo pacman -Syu`) und Neustart: im Limine-Menü Snapshot-Einträge

- [ ] (zweite Installation, auf Wunsch) Installer: „Platte verschlüsseln?“ mit j beantworten, Kennwort zweimal eingeben – ein Kennwort mit Umlaut oder unter 8 Zeichen wird abgelehnt
- [ ] verschlüsselt installiert: Nach dem Bootmenü fragt das Startbild nach dem Kennwort; mit deutscher Tastatur getippt (y, z, -, Ziffern) wird es angenommen
- [ ] verschlüsselt: ein Snapshot-Eintrag aus dem Bootmenü startet ebenfalls (fragt auch nach dem Kennwort)
- [ ] Konsole: ein neues Fenster zeigt fastfetch mit dem MIKOS-Logo (statt „Willkommen in fish …“)
- [ ] Shelly steht nicht mehr im Startmenü; Software läuft über MikOS Cockpit › Software
- [ ] MikOS Cockpit › System › Snapshots: die Liste zeigt Nummer, Zeitpunkt, Beschreibung; Einträge aus dem Bootmenü tragen „im Bootmenü“
- [ ] „Anlegen …“ mit einer Beschreibung: Rückfrage, Passwort, der neue Snapshot steht oben und trägt „bleibt“
- [ ] den eben angelegten ankreuzen, „Ausgewählte löschen“: Rückfrage nennt ihn, danach ist er weg (auch aus dem Bootmenü)
- [ ] „Jetzt aufräumen“: läuft durch, die Meldung nennt die Zahl vorher und jetzt
- [ ] (nur auf einem Testrechner oder in der VM) „Wiederherstellen …“ öffnet das Werkzeug von Limine in einem Konsolenfenster; dort lässt sich abbrechen, ohne dass etwas geschieht
- [ ] (nur Testrechner/VM) im Bootmenü unter „Snapshots“ einen Stand starten: MikOS Cockpit › System › Snapshots zeigt oben den Hinweis „läuft gerade aus Snapshot …“, Anlegen und Löschen sind gesperrt
- [ ] Symbole: Ordner in Dolphin sind die eisblauen MikOS-Ordner (Lasche schräg), Persönlicher Ordner, Downloads, Bilder … tragen ihr Zeichen; Papierkorb leer/voll unterscheidbar
- [ ] Symbole: im Startmenü sind Konsole, Dolphin, Systemeinstellungen, Kate, Ark, Spectacle, Gwenview, Okular, KCalc und Helium („He“) blaue Kacheln; in 22 px in der Leiste noch erkennbar
- [ ] Symbole: Rechtsklick auf einen Ordner › Eigenschaften › Symbol › Suche „mikos“ zeigt die Themen (3D-Druck, Rechnungen …); eines zuweisen
- [ ] Symbole in der Leiste: WLAN, Lautstärke, Akku, Bluetooth, Meldungen, Zwischenablage sind die MikOS-Linien (runde Enden, zweite Form in der Akzentfarbe); Akku zeigt den Stand als Füllung, beim Laden einen Blitz
- [ ] Symbole in Menüs und Werkzeugleisten (Dolphin, Kate): Kopieren, Einfügen, Zurück, Suchen … sind MikOS-Linien; nichts ist ein schwarzer Fleck oder leer
- [ ] Symbole: Dateien in Dolphin sind Blätter mit farbiger Ecke (Text, PDF, Bild, Archiv, Skript …); USB-Stick und Laufwerke sind blaue Platten
- [ ] Symbole: Systemeinstellungen – die Bereiche links tragen Linien-Symbole; ein Dialog mit Warnung zeigt den gelben Gipfel
- [ ] Mauszeiger: weiß mit dunklem Rand (MikOS-Schnee), auch am Anmeldebildschirm; Hand über Verweisen, Textstrich in Feldern, Doppelpfeile am Fensterrand, drehender Ring beim Start eines Programms
- [ ] Mauszeiger: MikOS Cockpit › Aussehen › Mauszeiger auf „MikOS-Nacht“ stellen – dunkel mit weißem Rand; zurückstellen geht
- [ ] Symbole: was MikOS nicht selbst zeichnet (seltene Aktionen), sieht nach Breeze aus – nichts fehlt oder zeigt ein leeres Symbol
- [ ] MikOS Cockpit › Aussehen: Hell/Dunkel umschalten – die Symbole wechseln mit (MikOS-Light/MikOS-Dark)
- [ ] Update-Hinweis: gleich nach der Anmeldung steht in der Taskleiste das Symbol mit den zwei Pfeilen (Kurzinfo: „Sucht in wenigen Minuten …“, danach „Alles ist aktuell.“); stehen Aktualisierungen an, bekommt es einige Minuten nach der Anmeldung einen Punkt und es kommt eine Meldung (sofort prüfen: `mikos-cockpit --hinweis-stand` in der Konsole nennt die Zahlen)
- [ ] Mauszeiger auf dem Symbol nennt die Zahl (Pakete, Flatpaks, AppImages); Linksklick öffnet MikOS Cockpit bei System › Aktualisierungen
- [ ] Rechtsklick: „Jetzt nachsehen“ und „Bis zur nächsten Anmeldung ausblenden“ funktionieren; das Menü zu schließen blendet das Symbol nicht aus
- [ ] nach dem Einspielen der Aktualisierungen verliert das Symbol innerhalb weniger Minuten von selbst seinen Punkt
- [ ] MikOS Cockpit › Software › AppImages: eine AppImage-Datei wählen (oder auf die Fläche ziehen) – Name und Symbol erscheinen, ohne dass das Programm startet
- [ ] (ab 0.31) Quelle bei Codeberg oder GitLab nachschlagen (Adresse der Projektseite einfügen): Release und Dateien erscheinen; der Hinweis unter der Datei sagt, was nach dem Laden geprüft wird
- [ ] (ab 0.31) feste Adresse einer .AppImage- oder .AppImage.zsync-Datei einfügen: „Nachschlagen“ zeigt die eine Datei; nach dem Aufnehmen steht die Adresse als Quelle in der Liste
- [ ] „Aufnehmen“: das Programm steht im Startmenü und startet von dort
- [ ] ein GitHub-Projekt einfügen (z. B. https://github.com/localsend/localsend), „Nachschlagen“, „Laden und aufnehmen“: lädt mit Fortschritt, meldet die geprüfte Prüfsumme, steht im Startmenü
- [ ] die Oberfläche bleibt während des Ladens bedienbar (Reiter wechseln geht)
- [ ] bei einer Datei ohne Quelle: „Quelle nachtragen …“ nimmt die Projektadresse an
- [ ] „Entfernen“ fragt nach und nimmt Starter und Datei weg
- [ ] Seite System, Karte „Paketquellen“: core, extra, mikos; Chaotic-AUR als „aus“ mit Knopf „Einbinden“
- [ ] Notebook: Akku-Symbol bietet die Energieprofile (Sparsam, Ausgeglichen, Leistung)
- [ ] MikOS Cockpit › System › Hardware zeigt „Energie und Akku“: Ladestand, Zustand, Ladezyklen stimmen ungefähr
- [ ] dort „Ladegrenze“: am HP EliteBook steht „nicht möglich“ mit dem Hinweis aufs BIOS (falls eine Zeile „Im BIOS: …“ erscheint, bitte abfotografieren)
- [ ] (auf Wunsch) „Auf TLP umstellen“: läuft durch; danach bietet das Akku-Symbol weiter die drei Energieprofile
- [ ] mit TLP: Dock ab- und anstecken, Maus/Tastatur/Monitor am Dock arbeiten weiter; Ruhezustand und Aufwachen klappen
- [ ] „Zurück zum Standard“ stellt wieder um, Energieprofile im Akku-Symbol sind da

### F. Auffälligkeiten
(alles, was komisch aussieht oder hakt – mit Foto, wenn möglich)
