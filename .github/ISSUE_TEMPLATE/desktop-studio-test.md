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
- [ ] `sudo pacman -Syu mikos-desktop-studio` läuft ohne Fehler durch

### B. Starten
- [ ] „Desktop Studio“ steht im Startmenü und öffnet sich
- [ ] Das Fenster sieht aus wie die übrigen KDE-Programme (Farben, Stil, Symbole)
- [ ] Seitenleiste mit Übersicht, Wallpaper, Layout, Theme – jeweils mit Symbol

### C. Übersicht
- [ ] Oben steht der Satz zum Stand
- [ ] Neun Zeilen mit eingestellten Werten, alles lesbar, nichts abgeschnitten
- [ ] Die Werte stimmen mit `mikos-info` überein
- [ ] Anderes Farbschema gewählt → „Neu einlesen“ zeigt die Abweichung mit der Vorgabe daneben
- [ ] `desktop-studio --print` gibt dieselbe Übersicht als Text aus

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

### E. Layout und Theme
- [ ] Beide Seiten zeigen den Hinweis „folgt“
- [ ] Seitenleiste lässt sich ein- und ausklappen

### F. Nichts verbogen
- [ ] `pacman -Qkk mikos-settings mikos-sddm` meldet keine veränderten Dateien
- [ ] `mikos-look` meldet keine beiseitegelegten Dateien
- [ ] Anmeldebildschirm sieht aus wie vorher

### Aufgefallen / Wünsche für die nächsten Seiten

