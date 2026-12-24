---
name: ISO-Test
about: Protokoll eines Tests des MikOS-ISO – Checkliste zum Abhaken
title: "ISO-Test vom TT.MM.JJJJ"
---

Anleitung: [iso/README.md](https://github.com/erebus04/mikos/blob/main/iso/README.md), Abschnitt „Testen auf einem echten Rechner“ oder „Testen in VMware“

**ISO:** mikos-JJJJ.MM.TT-x86_64.iso (Release `iso`)
**Getestet auf:** Notebook / VMware

Nach „Create“ lassen sich die Kästchen anklicken. Stimmt etwas nicht: Kästchen leer lassen und
darunter eine Zeile dazuschreiben (Stift-Icon oben rechts) oder unten kommentieren.

### A. Vorbereitung
- [ ] ISO geladen; Prüfsumme stimmt mit der Seite des Release überein
- [ ] Notebook: alles gesichert, was bleiben soll (die Platte wird gelöscht); Secure Boot aus; ISO auf dem USB-Stick
- [ ] VM: **UEFI** (Secure Boot aus), 4 GB Arbeitsspeicher, 2 Kerne, 40 GB Platte

### B. Live-System
- [ ] Bootmenü des Mediums: „MikOS installieren (Live-System)“, nirgends „Arch Linux“
- [ ] Start ohne Anmeldung bis zur grafischen Oberfläche (Plasma, MikOS-Wallpaper), alles auf Deutsch
- [ ] Fenster mit der Begrüßung öffnet sich; Icon „MikOS installieren“ liegt auf dem Desktop
- [ ] Maus/Touchpad und Tastatur gehen; Tastatur ist deutsch (z, y, ä, ö, ü, ß an der richtigen Stelle)
- [ ] WLAN: Netze erscheinen unter dem Netzwerk-Icon unten rechts, Verbinden geht (ohne Frage nach einer „Brieftasche“)
- [ ] Das Fenster meldet danach „Netz und MikOS-Paketquelle sind erreichbar“ und fragt „MikOS jetzt installieren?“

### C. Installation
- [ ] Platte wird angeboten (Nummer, Größe)
- [ ] Rechnername, Benutzer, Name und Passwort (zweimal) verständlich abgefragt
- [ ] Ohne **JA** bricht es ab, ohne etwas zu ändern
- [ ] Läuft ohne weitere Fragen durch bis „Fertig“ (Dauer notieren: ___ Minuten)
- [ ] Der Bildschirm wird währenddessen nicht gesperrt
- [ ] Unter „Prüfen“: „Bootmenü: … Einträge unter MikOS“, „Anmeldebildschirm: Plasma Login Manager“, „Systemkennung: MikOS“
- [ ] Frage „Jetzt neu starten?“ – Neustart geht

### D. Erster Start
- [ ] Limine-Menü mit dem Eintrag „MikOS“ (aufgeklappt: linux, linux-lts) und Gipfel-Hintergrund
- [ ] Gipfel-Startbild (Plymouth)
- [ ] Anmeldebildschirm von MikOS: Sperrbild mit Uhr und deutschem Datum; Taste oder Klick öffnet die Anmeldung
- [ ] Anmelden mit Benutzer und Passwort geht; falsches Passwort: Meldung in Rot, Feld wackelt, danach erneut möglich
- [ ] Unten: Tastaturbelegung (falls mehrere), Bildschirmtastatur (deutsch), Ein/Aus mit Bereitschaft, Neu starten, Ausschalten
- [ ] Hintergrund des Anmeldebildschirms in MikOS Cockpit ändern – nach dem Abmelden sichtbar
- [ ] Nach der ersten Anmeldung öffnet sich kein Begrüßungsassistent von KDE (plasma-welcome ist nicht installiert)
- [ ] Desktop im MikOS-Theme: dunkle, deckende Leiste in der Fensterfarbe, Gipfel-Startknopf, Breeze-Fensterrahmen mit dunkler Titelleiste
- [ ] Startmenü und Kurzinfos (Maus über ein Icon der Leiste) sind deckend, nicht durchscheinend
- [ ] Programme (Dolphin, Kate, Systemeinstellungen): Knöpfe, Listen und Rollbalken im Breeze-Stil mit MikOS-Farben – Auswahl in Eisblau, nichts grell oder unlesbar
- [ ] Systemeinstellungen › Farben und Designs: Farbschema „MikOS Dunkel“, Plasma-Stil „MikOS“, Anwendungsstil „Breeze“ sind gewählt
- [ ] GTK-Programme (z. B. ein Datei-Dialog aus Helium, oder ein GTK-Programm aus Flathub): dunkel mit MikOS-Farben, Auswahl in Eisblau – nicht hellgrau oder im alten Colloid-Look
- [ ] MikOS Cockpit › Aussehen › Hell: auch GTK-Programme werden hell (offene Programme mit GTK 3 sofort, andere nach einem Neustart)
- [ ] Netz geht (Browser Helium öffnet eine Seite)
- [ ] Ton geht (Lautstärke ändern gibt einen Klang)
- [ ] Ein Terminal (Konsole) öffnet fish und begrüßt mit dem MikOS-Logo
- [ ] `sudo pacman -Syu` geht mit dem eigenen Passwort

### E. MikOS
- [ ] Bootmenü: ganz unten steht „MikOS Rettung“; gewählt, erscheint nach wenigen Sekunden ein deutsches Textmenü in lesbarer Größe; die Tastatur ist deutsch (y und z), „5“ startet neu, und danach schlägt das Bootmenü wieder MikOS vor
- [ ] Rettung › 3 „Protokolle sichern“ auf einen USB-Stick; das Archiv lässt sich danach unter MikOS öffnen
- [ ] (nur auf einem Testgerät) Rettung › 1: einen Snapshot zurückholen; danach startet MikOS auf dem älteren Stand, die Dateien in /home sind noch da
- [ ] MikOS Cockpit startet; Seite System: Kernel linux (läuft) und linux-lts (LTS), Bootmenü gelesen
- [ ] Seite System, Karte „Treiber und Firmware“: nichts rot (in der VM: „VMware: Gastwerkzeuge“ eingerichtet)
- [ ] Notebook: WLAN und Bluetooth gehen; Ton aus den Lautsprechern; Helligkeitstasten; Zuklappen und Aufwachen
- [ ] Notebook: Fingerabdruck in den Systemeinstellungen (Benutzer) angelernt; `sudo -k; sudo true` nimmt den Finger an
- [ ] Notebook: Mobilfunk-Modem wird angeboten (unsicher – wenn nicht, bitte `mmcli -L` dazuschreiben)
- [ ] Helium im Startmenü; OnlyOffice (von Flathub) einige Minuten nach dem ersten Start; FreeCAD und Orca Slicer nur, wenn beim Installieren gewählt
- [ ] OnlyOffice öffnet eine Datei aus dem eigenen Ordner (Dokumente) und speichert sie wieder
- [ ] `mikos-info` zeigt Systemkennung MikOS und „Snapshots im Bootmenü 5“
- [ ] Nach einem Update (`sudo pacman -Syu`) und Neustart: im Limine-Menü Snapshot-Einträge

- [ ] (zweite Installation, auf Wunsch) Installer: „Platte verschlüsseln?“ mit j beantworten, Kennwort zweimal eingeben – ein Kennwort mit Umlaut oder unter 8 Zeichen wird abgelehnt
- [ ] verschlüsselt installiert: Nach dem Bootmenü fragt das Startbild nach dem Kennwort; mit deutscher Tastatur getippt (y, z, -, Ziffern) wird es angenommen
- [ ] verschlüsselt: ein Snapshot-Eintrag aus dem Bootmenü startet ebenfalls (fragt auch nach dem Kennwort)
- [ ] Konsole: ein neues Fenster zeigt fastfetch mit dem MIKOS-Logo (statt „Willkommen in fish …“)
- [ ] Shelly steht nicht mehr im Startmenü; Software läuft über MikOS Cockpit › Software
- [ ] MikOS Cockpit › System › Snapshots: die Liste zeigt Nummer, Zeitpunkt, Beschreibung; Einträge aus dem Bootmenü tragen „im Bootmenü“
- [ ] „Anlegen“ mit einer Beschreibung: Rückfrage, Passwort, der neue Snapshot steht oben und trägt „bleibt“
- [ ] den eben angelegten ankreuzen, „Ausgewählte löschen“: Rückfrage nennt ihn, danach ist er weg (auch aus dem Bootmenü)
- [ ] „Jetzt aufräumen“: läuft durch, die Meldung nennt die Zahl vorher und jetzt
- [ ] (nur auf einem Testrechner oder in der VM) „Wiederherstellen …“ öffnet das Werkzeug von Limine in einem Konsolenfenster; dort lässt sich abbrechen, ohne dass etwas geschieht
- [ ] (nur Testrechner/VM) im Bootmenü unter „Snapshots“ einen Stand starten: MikOS Cockpit › System › Snapshots zeigt oben den Hinweis „läuft gerade aus Snapshot …“, Anlegen und Löschen sind gesperrt
- [ ] (nur Testrechner/VM) in diesem Snapshot-Start: MikOS Cockpit › System zeigt auf jedem Teil der Seite den Hinweis; „Jetzt aktualisieren“, ein Kernel oder eine App installieren wird abgelehnt, ohne dass nach dem Passwort gefragt wird (ab 0.35.2)
- [ ] (nur Testrechner/VM) in diesem Snapshot-Start: Anmelden klappt, Plasma läuft wie gewohnt; eine Testdatei unter `/etc` lässt sich anlegen und ist nach dem nächsten gewöhnlichen Start wieder weg (Schicht im Arbeitsspeicher), eine Datei im Benutzerordner bleibt
- [ ] Icons: Ordner in Dolphin sind die eisblauen MikOS-Ordner (Lasche schräg), Persönlicher Ordner, Downloads, Bilder … tragen ihr Zeichen; Papierkorb leer/voll unterscheidbar
- [ ] Icons: im Startmenü sind Konsole, Dolphin, Systemeinstellungen, Kate, Ark, Spectacle, Gwenview, Okular, KCalc und Helium („He“) blaue Kacheln; in 22 px in der Leiste noch erkennbar
- [ ] Icons: Rechtsklick auf einen Ordner › Eigenschaften › Icon › Suche „mikos“ zeigt die Themen (3D-Druck, Rechnungen …); eines zuweisen
- [ ] Icons in der Leiste: WLAN, Lautstärke, Akku, Bluetooth, Meldungen, Zwischenablage sind die MikOS-Linien (runde Enden, zweite Form in der Akzentfarbe); Akku zeigt den Stand als Füllung, beim Laden einen Blitz
- [ ] Icons in Menüs und Werkzeugleisten (Dolphin, Kate): Kopieren, Einfügen, Zurück, Suchen … sind MikOS-Linien; nichts ist ein schwarzer Fleck oder leer
- [ ] Icons: Dateien in Dolphin sind Blätter mit farbiger Ecke (Text, PDF, Bild, Archiv, Skript …); USB-Stick und Laufwerke sind blaue Platten
- [ ] Icons: Systemeinstellungen – die Bereiche links tragen Linien-Icons; ein Dialog mit Warnung zeigt den gelben Gipfel
- [ ] Mauszeiger: weiß mit dunklem Rand (MikOS-Schnee), auch am Anmeldebildschirm; Hand über Verweisen, Textstrich in Feldern, Doppelpfeile am Fensterrand, drehender Ring beim Start eines Programms
- [ ] Mauszeiger: MikOS Cockpit › Aussehen › Mauszeiger auf „MikOS-Nacht“ stellen – dunkel mit weißem Rand; zurückstellen geht
- [ ] Icons: was MikOS nicht selbst zeichnet (seltene Aktionen), sieht nach Breeze aus – nichts fehlt oder zeigt ein leeres Icon
- [ ] MikOS Cockpit › Aussehen: Hell/Dunkel umschalten – die Icons wechseln mit (MikOS-Light/MikOS-Dark)
- [ ] (ab 0.43.0) MikOS Cockpit › Aussehen › Theme: Zeile „Icons“ mit MikOS, Nordlicht, Alpenglühen, Kontur (je mit einem kleinen farbigen Ordner). Nordlicht wählen – Dolphin und Startmenü zeigen dunkle Ordner mit leuchtender Kante und Programme mit Lichtvorhang
- [ ] (ab 0.43.0) mit Nordlicht auf Hell umschalten und zurück: Die Icons bleiben Nordlicht (Systemeinstellungen › Farben und Themes › Symbole zeigt „MikOS-Nordlicht-Light“ bzw. „-Dark“)
- [ ] (ab 0.43.0) Kontur wählen, dann unter Systemeinstellungen › Farben eine andere Akzentfarbe: Ordner und Programme färben sich mit um; Alpenglühen wählen – warme Ordner mit Grat, runde Programme
- [ ] (ab 0.43.0) wieder „MikOS“ wählen: alles wie ausgeliefert
- [ ] MikOS Cockpit › Start: sechs Kacheln (System, Updates, Firmware, Snapshots, Aufräumen, Firewall); „Firewall“ zeigt „Eingeschaltet“ und öffnet die Firewall-Seite der Systemeinstellungen
- [ ] (ab 0.35.3, wenn ein Flatpak-Update ansteht – etwa einige Tage nach dem Installieren einer App aus Flathub) System › Updates › „Nach Updates suchen“: die App steht mit Name und neuer Fassung in der Liste, dahinter „Flatpak“ (für alle Benutzer installiert) oder „Flatpak, nur für dich“; der Satz darüber zählt sie mit („… 1 Flatpak.“), ebenso die Kachel „Updates“ auf der Startseite
- [ ] (ab 0.35.3) steht nur ein Flatpak-Update an und kein Paket: „Jetzt aktualisieren“ ist trotzdem da; die Rückfrage nennt die App und sagt, dass „pacman -Syu“ mitläuft. Ist die App nur für dich installiert (`flatpak install --user …`), kommt keine Passwortabfrage, und die Rückfrage sagt das
- [ ] (ab 0.38.3) nach der Installation, sobald das Update-Icon in der Taskleiste einmal gesucht hat (einige Minuten nach der Anmeldung): Die Kachel „Updates“ der Startseite zeigt „Aktuell“ oder „N bereit“ mit „vom Update-Hinweis geprüft …“, nicht „Unbekannt“; ebenso der Knopf oben rechts
- [ ] (ab mikos-settings r76) Startmenü: „Vulkan Cube“ und „Vulkan Cube PP“ erscheinen nicht mehr (auch nicht unter „Entwicklung“ oder „Grafik“); über die Suche und in der Konsole (`vkcube`) starten sie weiterhin
- [ ] (ab 0.38.4) System › Updates › „Nach Updates suchen“, danach neu starten und MikOS Cockpit öffnen: Die Kachel „Firmware“ der Startseite zeigt „Aktuell“ mit „geprüft heute um … Uhr“, nicht „Nicht geprüft“; unter System › Updates steht bei Firmware „Zuletzt gesucht …“
- [ ] (ab 18.12., Plasma Login Manager statt SDDM) Anmeldebildschirm: Uhr, nach einer Taste die Anmeldung; Maus und Tastatur gehen; Tastaturbelegung Deutsch (z/y, Umlaute); Größe auf dem großen Monitor passt – sonst Systemeinstellungen › Anmeldebildschirm › „Plasma-Einstellungen anwenden“; bei mehreren Bildschirmen auf allen das Bild; „Bildschirmtastatur anzeigen“ (unten links) schreibt ins Kennwortfeld; Fingerabdruck, falls eingerichtet; Strg+Alt+F3 führt auf die Textkonsole, Strg+Alt+F1 zurück zum Anmeldebildschirm
- [ ] (ab 18.12.) `systemctl is-enabled plasmalogin` meldet `enabled`; `pacman -Q sddm xorg-server` meldet beide als nicht gefunden
- [ ] (ab 0.39.0) MikOS Cockpit › Aussehen › Wallpaper: ein Bild wählen, „Für die Anmeldung übernehmen“ (fragt nach dem Passwort), abmelden – der Anmeldebildschirm zeigt das Bild; „Vorgabe“ stellt das Wallpaper von MikOS wieder her; „Anmeldebildschirm einstellen“ öffnet das Modul der Systemeinstellungen
- [ ] (ab dem nächsten ISO, MikOS Cockpit 0.38) Live-System: Nach dem Start öffnet sich MikOS Cockpit auf dem Reiter „Installieren“. Die Platten stehen in der Liste (nicht der USB-Stick, von dem gestartet wurde); bei nur einer passenden ist sie gewählt
- [ ] (ab 0.38) Installieren: Fehlt eine Angabe, sagt die Seite welche. „MikOS installieren“ geht erst, wenn „Alles auf … darf gelöscht werden“ angekreuzt ist
- [ ] (ab 0.38) Während der Installation: Die Schritte haken sich ab, die Uhr läuft, „Ausgabe zeigen“ zeigt die Zeilen des Installers. Am Ende „Neu starten“; der Rechner startet in das installierte MikOS
- [ ] (ab 0.38) Ohne Netz gestartet: Die Installation bricht beim ersten Schritt ab, mit „An der Platte wurde nichts geändert“; „Zurück zu den Angaben“ führt zurück, die Angaben stehen noch da
- [ ] (ab 0.38) Das Icon „MikOS installieren (Textmodus)“ öffnet die bisherige Installation im Terminal
- [ ] (ab 0.44.0) Installieren: oben „Ist der Rechner bereit?“ mit UEFI, Secure Boot, Netz, Netzteil, Arbeitsspeicher; ohne Netzkabel und WLAN steht „Netz“ rot und „MikOS installieren“ geht nicht; nach dem Verbinden „Erneut prüfen“
- [ ] (ab 0.44.0) Platte: Bei jeder Platte stehen Größe, Modell, was darauf ist (Windows, Linux, MikOS) und SMART; die Arten „Die ganze Platte“, „Den freien Bereich“ (nur mit mindestens 32 GB frei) und „MikOS neu installieren“ (nur mit vorhandenem MikOS) sind nur wählbar, wenn sie gehen
- [ ] (ab 0.44.0) Tastatur „Österreich“ oder „Schweiz“ wählen: Im Feld „Passwort“ tippen sich z/y und Umlaute nach der neuen Belegung; nach der Installation gilt sie am Anmeldebildschirm, in Plasma und auf der Konsole; die Uhr folgt der gewählten Zeitzone
- [ ] (ab 0.44.0) verschlüsselt mit Wiederherstellungsschlüssel: Am Ende zeigt die Seite den Schlüssel (8 Gruppen) und einen QR-Code; „Neu starten“ geht erst nach dem Häkchen „Ich habe den Schlüssel aufgeschrieben …“. Beim Start statt des Kennworts den Schlüssel eintippen – die Platte öffnet sich. In `/var/log/mikos-installieren.log` steht er nicht
- [ ] (ab 0.44.0, nur Testrechner/VM) „MikOS neu installieren, Dateien behalten“: Danach sind die Dateien im Persönlichen Ordner da; `sudo btrfs subvolume list /` zeigt `@home-vor-neuinstallation-…`; mit „Einstellungen zurücksetzen“ liegt der alte Stand in `~/MikOS-alte-Einstellungen-…`
- [ ] (ab 0.44.0, Rechner mit Windows) neben Windows im freien Bereich installiert: Windows startet weiterhin; im Bootmenü steht „Windows“ und startet es. Mit Windows auf einer zweiten Platte: ebenfalls ein Eintrag „Windows“
- [ ] (ab 0.44.0) Aussehen und Programme beim Installieren gewählt (etwa Hell, Kontur, ein Wallpaper, ein Programm aus der Liste): Nach der ersten Anmeldung ist alles so eingestellt; Flatpaks kommen beim ersten Start mit Netz
- [ ] (ab 0.44.0) zweite Platte als Datenplatte: `/daten` ist eingehängt, `~/Daten` zeigt dorthin; als „einbinden“: die Dateien darauf sind unverändert unter `~/Daten`
- [ ] (ab 0.44.0) Fehler (etwa Netz während der Installation trennen): Die Seite nennt den Schritt und sagt, ob die Platte schon verändert war; „Protokoll speichern …“ legt die Datei ab, „Nochmal versuchen“ beginnt von vorn
- [ ] (ab 0.37) Aussehen › Theme, Zeile „Farbton“: Dunkel, Mitternacht, Fjord – jeder Knopf stellt die Farben sofort um (Fenster, Leiste, Startmenü); Icons und Wallpaper bleiben. Bei Fjord sind Auswahl und Knöpfe türkis. „Zurücknehmen“ stellt den Stand davor wieder her
- [ ] (ab 0.37) Aussehen › Wallpaper: Nordlicht, Grat, Höhenlinien und „Gipfel (hell und dunkel)“ stehen in der Liste. Mit „Gipfel (hell und dunkel)“ oder „Höhenlinien“ als Wallpaper: Der Schalter Hell/Dunkel wechselt auch das Bild
- [ ] (ab 0.42.0) nach einem Update von MikOS Cockpit: Die Startseite zeigt oben eine Zeile „Neu in MikOS Cockpit 0.42.0 – …“; „Ansehen“ zeigt die Punkte, „Gelesen“ blendet die Zeile aus, und sie bleibt nach einem Neustart der App weg. Auf einer frischen Installation steht die Zeile nicht da
- [ ] (ab 0.36) System › Updates, unten „Verlauf“: die letzten Paketvorgänge mit Datum und Zahl der Pakete; beim letzten Update steht „Snapshot N“ – der Knopf führt zu System › Snapshots, die Nummer ist dort hervorgehoben (angekreuzt ist nichts)
- [ ] (ab 0.36, wenn Pakete anstehen) nach „Nach Updates suchen“: Hat Arch Linux seit dem letzten Update etwas gemeldet, steht es über „Jetzt aktualisieren“; „Lesen“ öffnet die Meldung im Browser. Steht ein Update von MikOS Cockpit an, steht dort, was es bringt
- [ ] System › Updates › „Nach Updates suchen“: darunter steht der Abschnitt „Firmware“ mit einem Satz (aktuell, n Updates oder warum es nicht ging); die Kachel „Firmware“ auf der Startseite zieht mit
- [ ] (nur wenn Firmware angeboten wird, am Netzteil) „Firmware einspielen“: Rückfrage nennt Gerät, alte und neue Fassung; nach dem Bestätigen fragt fwupd nach dem Passwort, die Ausgabe läuft mit; Neustart selbst
- [ ] (nur wenn Firmware angeboten wird, ab 0.35.2) nach dem Einspielen nennt die Meldung jedes Gerät mit alter und neuer Fassung und dem Ausgang: „eingespielt“, „für den nächsten Neustart vorgemerkt“ oder „gescheitert: …“; ist nur ein Teil gelungen, ist die Meldung gelb statt grün
- [ ] (ab 0.40.0) Update-Ampel: stehen Systempakete an, zeigt „Nach Updates suchen“ unter der Liste eine Zeile „Update-Ampel: Grün/Gelb/Rot – …“ mit Zeitpunkt der Probe; bei Gelb nennt sie die abweichenden Pakete mit geprüfter Fassung; der Knopf „Jetzt aktualisieren“ bleibt bedienbar
- [ ] (ab 0.40.0) nach einem Update mit systemd, Plasma, Qt oder Mesa: System › Updates zeigt „Nach dem Update – Neustart empfohlen …“, die Startseite nennt es in der Kachel System; nach dem Neustart ist beides weg
- [ ] (ab 0.40.0, nur wenn pacman eine .pacnew abgelegt hat, etwa /etc/pacman.d/mirrorlist.pacnew) die Datei steht unter „Nach dem Update“ mit Erklärung; „Unterschied“ öffnet den Vergleich (lesbar, blättert); „Verwerfen“ fragt nach, entfernt sie und nennt die Kopie; bei der Liste der Spiegelserver gibt es kein „Übernehmen“
- [ ] (ab 0.40.0, nur wenn nach einem Update Dienste genannt werden) „Dienste neu starten“ zeigt die Dienste, fragt nach dem Passwort und die Zeile verschwindet danach
- [ ] (ab 0.41.0) System › Zustand: die eingebaute Platte steht mit Modell und Größe und „In Ordnung – die Platte meldet keine Warnung“ (NVMe) oder „… keinen Fehler“ (SATA) da; in den ersten Minuten nach dem Start darf bei SATA „noch nicht ausgelesen“ stehen; Dateisystem „keine Fehler gezählt“; Platz auf System und EFI-Partition stimmt ungefähr mit Dolphin überein; „Kein Dienst ist gescheitert.“. Die Startseite zeigt dasselbe Ergebnis in der Kachel „Zustand“
- [ ] (ab 0.41.0) System › Zustand › „Jetzt prüfen“: zeigt erst, was geschieht, fragt nach dem Passwort; nach einigen Minuten und „Neu einlesen“ steht beim Prüflauf „zuletzt heute um … Uhr, ohne Fehler“. „Monatlich prüfen“ schaltet den Zeitplan ein, „Nicht mehr monatlich“ wieder aus
- [ ] (ab 0.41.0) Kachel „Sicherung“ auf der Startseite: ohne eingerichtete Sicherung steht dort „Nicht eingerichtet“; System › Zustand › „Sicherung einrichten“ öffnet die Einstellungen von Kup. Nach einer ersten Sicherung auf eine USB-Platte zeigt die Kachel deren Datum (**bitte genau hinsehen** – eine wirklich gelaufene Sicherung hat die Seite noch nie gelesen, nur eine nachgestellte Datei)
- [ ] (ab 0.41.0) System › Kernel & Start: Wartezeit auf 10 Sekunden stellen → beim nächsten Start wartet das Bootmenü so lange; zurück auf 3. „Snapshots im Bootmenü“ auf 8 stellen → der Wert steht nach „Neu einlesen“ noch da
- [ ] (ab 0.41.0) „Neu starten ins UEFI“: fragt nach, startet neu und landet in den Einstellungen der Firmware (BIOS) statt in MikOS; beim Start danach kommt wieder MikOS
- [ ] (ab 0.41.0, **auf dem echten Rechner, nicht in einer virtuellen Maschine**; Gerät am Netzteil, offene Arbeit vorher speichern) System › Hardware › Ruhezustand › „Einrichten“: zeigt Größe der Auslagerungsdatei und freien Platz, legt einen Snapshot an. Danach im Menü zum Ausschalten „Ruhezustand“ wählen: Der Rechner schaltet ganz aus (kein Blinken wie bei Bereitschaft). Einschalten: nach dem Start (bei Verschlüsselung nach dem Kennwort) ist die Sitzung mit den offenen Fenstern wieder da. WLAN, Ton und Bildschirmhelligkeit danach prüfen. **Bleibt der Rechner danach an?** Startet er innerhalb der ersten halben Minute von selbst neu, bitte melden (in QEMU-Maschinen ist das bekannt, die Seite nennt es dort)
- [ ] (ab 0.41.0) Ruhezustand › „Entfernen“: danach fehlt „Ruhezustand“ im Menü zum Ausschalten wieder, und `swapon --show` nennt nur noch zram
- [ ] (ab 0.42.0) oben rechts steht „In Ordnung“ (grün) oder „N Hinweise“ (gelb, rot bei Handeln nötig); der Mauszeiger darauf nennt sie, ein Klick führt zum ersten. Dieselbe Zahl zeigen die Kacheln „Kernel & Hardware“ und „Zustand“ zusammen
- [ ] (ab 0.42.0) System › Zustand: sechs Abschnitte mit Icon und farbigem Punkt; der Platz als Balken. „Monatlich prüfen“ drücken → nach der Passwortabfrage steht sofort „Nicht mehr monatlich“ (ohne Neu einlesen)
- [ ] (ab 0.42.0) MikOS Cockpit offen lassen und noch einmal aus dem Startmenü starten: Es öffnet sich kein zweites Fenster, das offene kommt nach vorn (oder blinkt in der Taskleiste). Klick auf den Update-Hinweis in der Taskleiste: das offene Fenster zeigt System › Updates
- [ ] (ab 0.42.0) Tastenkürzel: Strg+4 öffnet System, Strg+Tab blättert durch die Unterreiter, F5 liest neu ein, Strg+Q beendet
- [ ] (ab 0.42.0, neu installiert) System › Zustand nennt beim Prüflauf „monatlich eingeplant“ oder „der nächste am …“
- [ ] (ab 0.42.0) Erklärtexte: unter den Abschnitten steht ein Satz mit „Mehr dazu“; ein Klick klappt den Rest auf, „Weniger“ wieder zu
- [ ] Geänderte Vorgaben: erscheint nach einem Update von mikos-settings oben auf der Startseite der Hinweis „MikOS hat … geändert“, stellen „Übernehmen“ bzw. „So lassen“ ihn ab (kommt nur vor, wenn MikOS eine Vorgabe ändert)
- [ ] Update-Hinweis: gleich nach der Anmeldung steht in der Taskleiste das Icon mit den zwei Pfeilen (Kurzinfo: „Sucht in wenigen Minuten …“, danach „Alles ist aktuell.“); stehen Updates an, bekommt es einige Minuten nach der Anmeldung einen Punkt und es kommt eine Meldung (sofort prüfen: `mikos-cockpit --hinweis-stand` in der Konsole nennt die Zahlen)
- [ ] Mauszeiger auf dem Icon nennt die Zahl (Pakete, Flatpaks, AppImages); Linksklick öffnet MikOS Cockpit bei System › Updates
- [ ] Rechtsklick: „Jetzt nachsehen“ und „Bis zur nächsten Anmeldung ausblenden“ funktionieren; das Menü zu schließen blendet das Icon nicht aus
- [ ] nach dem Einspielen der Updates verliert das Icon innerhalb weniger Minuten von selbst seinen Punkt
- [ ] (ab 0.51) Aussehen › Layout › Zonen für Fenster: „Große Mitte“ auf dem breiten Bildschirm; ein Fenster mit gehaltener Umschalttaste ziehen – es füllt die Zone
- [ ] (ab 0.51) Aussehen › Profile: zwei Profile sichern (Dock, unterwegs), Dock-Automatik einschalten, je Platz eins wählen; nach dem Abstecken wechselt der Desktop innerhalb von zehn Sekunden und meldet es, nach dem Anstecken zurück; Rechtsklick auf das Icon › „Profilwechsel zurücknehmen“
- [ ] (ab 0.51) Bildschirm sperren, bis der Monitor schläft, wieder wecken: kein Profilwechsel
- [ ] (ab 0.50) System › Umzug: „Sichern …“ schreibt eine Datei; auf einem frisch installierten MikOS geöffnet, zeigt sie, was fehlt; nach „Zurückholen“ sind die Apps da, Leisten, Farben und Hintergrundbild wie vorher und der Drucker eingerichtet
- [ ] (ab 0.49) System › Geräte: jede Zeile im Geräte-Check stimmt; „Testton“ klingt erst links, dann rechts; „Pegel testen“ schlägt beim Sprechen aus; „Bild zeigen“ zeigt die Kamera, und nach dem Schließen geht ihre Lampe aus
- [ ] (ab 0.49) System › Geräte › USB-Geräte: nach einem Standby neu einlesen; hat sich ein Gerät abgemeldet, steht es oben mit Verlauf; „Neu verbinden“ beim Empfänger der Maus (Tastatur des Notebooks bereithalten) bringt sie zurück
- [ ] (ab 0.49) eine heruntergeladene .exe-Datei doppelklicken: MikOS Cockpit nennt die App, die man unter MikOS nimmt; „Ansehen“ öffnet sie unter Entdecken
- [ ] (ab 0.48) Software › Entdecken: der blaue Knopf „Datei installieren …“ steht neben der Suche; ein Flatpak öffnet unter „Aus Datei“ die Rückfrage, ein AppImage erscheint dort zum Aufnehmen
- [ ] (ab 0.48) Software › Aus Datei: ein Flatpak und ein AppImage nacheinander auf die gestrichelte Fläche ziehen; beide stehen danach in der Liste „Aus Dateien installiert“ und lassen sich dort entfernen
- [ ] (ab 0.47) eine heruntergeladene .flatpak- oder .flatpakref-Datei in Dolphin doppelklicken: MikOS Cockpit zeigt Name, Rechte und Updates; „Installieren“ fragt nach dem Passwort, danach steht die App im Startmenü und unter Software › Installiert
- [ ] (ab 0.47) dieselbe Datei noch einmal: „schon installiert“; Entfernen unter Software › Installiert
- [ ] MikOS Cockpit › Software › Aus Datei: eine AppImage-Datei wählen (oder auf die Fläche ziehen) – Name und Icon erscheinen, ohne dass das Programm startet
- [ ] (ab 0.31) Quelle bei Codeberg oder GitLab nachschlagen (Adresse der Projektseite einfügen): Release und Dateien erscheinen; der Hinweis unter der Datei sagt, was nach dem Laden geprüft wird
- [ ] (ab 0.31) feste Adresse einer .AppImage- oder .AppImage.zsync-Datei einfügen: „Nachschlagen“ zeigt die eine Datei; nach dem Aufnehmen steht die Adresse als Quelle in der Liste
- [ ] „Aufnehmen“: das Programm steht im Startmenü und startet von dort
- [ ] ein GitHub-Projekt einfügen (z. B. https://github.com/localsend/localsend), „Nachschlagen“, „Laden und aufnehmen“: lädt mit Fortschritt, meldet die geprüfte Prüfsumme, steht im Startmenü
- [ ] die Oberfläche bleibt während des Ladens bedienbar (Reiter wechseln geht)
- [ ] bei einer Datei ohne Quelle: „Quelle nachtragen …“ nimmt die Projektadresse an
- [ ] „Entfernen“ fragt nach und nimmt Starter und Datei weg
- [ ] (ab 0.46.0) Strg+K: „wartezeit“ tippen, Enter – System › Kernel & Start öffnet sich, der Abschnitt „Start“ blinkt kurz blau auf; Pfeiltasten wählen, Esc schließt; die letzte Zeile sucht im Reiter Software weiter
- [ ] (ab 0.46.0) Fenster langsam schmaler ziehen: Oben verschwinden nacheinander der Name, dann die Texte; „Updates“ bleibt immer zu sehen. Auf dem Ultrawide stehen Fundstücke und die Abschnitte von System › Zustand zu zweit nebeneinander
- [ ] (ab 0.46.0) das Logo oben links öffnet „Info“ mit den Tastenkürzeln; Vela steht unter Aussehen
- [ ] (ab 0.46.0) Fundstücke zeigen je Projekt „Release vom … (Fassung)“; „Aufnehmen“ bei zwei Fundstücken nacheinander: Beide Male steht die Adresse im Feld und wird nachgeschlagen
- [ ] (ab dem ISO nach dem 22.12., nur Testrechner/VM) MikOS mit zweiter Platte (Datenplatte oder /home) installiert, dann „MikOS neu installieren, Dateien behalten“, ohne eine zweite Platte zu wählen: Sie ist danach wieder da, mit allen Dateien
- [ ] (ab 0.45.0) Reiter „Fundstücke“: Kategorien, Suche (etwa „kalender“) und die Sammlung ArtCraft zum Aufklappen; die kleinen Knöpfe für Webseite und Quelltext öffnen den Browser
- [ ] (ab 0.45.0) bei einem Fundstück „Aufnehmen“: Software › Aus Datei öffnet sich mit der Adresse und schlägt nach; erst „Laden und aufnehmen“ dort installiert. Zurück bei den Fundstücken steht „Aufgenommen“
- [ ] Seite System, Karte „Paketquellen“: core, extra, mikos; Chaotic-AUR als „aus“ mit Knopf „Einbinden“
- [ ] Notebook: Akku-Icon bietet die Energieprofile (Sparsam, Ausgeglichen, Leistung)
- [ ] MikOS Cockpit › System › Hardware zeigt „Energie und Akku“: Ladestand, Zustand, Ladezyklen stimmen ungefähr
- [ ] dort „Ladegrenze“: am HP EliteBook steht „nicht möglich“ mit dem Hinweis aufs BIOS (falls eine Zeile „Im BIOS: …“ erscheint, bitte abfotografieren)
- [ ] (auf Wunsch) „Auf TLP umstellen“: läuft durch; danach bietet das Akku-Icon weiter die drei Energieprofile
- [ ] mit TLP: Dock ab- und anstecken, Maus/Tastatur/Monitor am Dock arbeiten weiter; Ruhezustand und Aufwachen klappen
- [ ] „Zurück zum Standard“ stellt wieder um, Energieprofile im Akku-Icon sind da

### F. Auffälligkeiten
(alles, was komisch aussieht oder hakt – mit Foto, wenn möglich)
