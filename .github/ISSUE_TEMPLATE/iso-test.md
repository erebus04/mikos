---
name: ISO-Test
about: Protokoll eines Tests des MikOS-ISO – Checkliste zum Abhaken
title: "ISO-Test vom TT.MM.JJJJ"
---

Anleitung zu jedem Abschnitt: [docs/ISO-TEST.md](https://github.com/erebus04/mikos/blob/main/docs/ISO-TEST.md)

**ISO:** mikos-JJJJ.MM.TT-x86_64.iso
**Getestet in:** VMware

Nach „Create“ lassen sich die Kästchen anklicken. Stimmt etwas nicht: Kästchen leer lassen und
unter dem Punkt eine Zeile dazuschreiben (Stift-Symbol oben rechts) oder unten kommentieren.

### A. ISO holen
- [ ] Beide Teile geladen und zusammengesetzt
- [ ] Prüfsumme stimmt mit der Seite des Release überein

### B. Virtuelle Maschine
- [ ] Angelegt mit UEFI, Secure Boot aus
- [ ] Die Maschine startet vom ISO

### C. Live-System
- [ ] Bootmenü nennt „MikOS“ und zeigt den Gipfel-Hintergrund
- [ ] Arbeitsfläche im MikOS-Design
- [ ] Fenster „MikOS installieren / Live-System ausprobieren“ erscheint
- [ ] Kein „CachyOS Hello“

### D. Installation
- [ ] Installer heißt „MikOS“ und zeigt das Gipfel-Logo
- [ ] Seite Bootmanager: nur Limine
- [ ] „Festplatte löschen“: als Dateisystem nur Btrfs
- [ ] Keine Seite „Desktop“
- [ ] Seite Pakete: „MikOS“ und „KDE-Desktop“ fest angehakt
- [ ] Während der Installation läuft die MikOS-Bilderfolge
- [ ] Installation endet mit „Alles erledigt“

### E. Installiertes System
- [ ] Limine-Menü: Eintrag „MikOS“, dunkler Gipfel-Hintergrund
- [ ] Gipfel-Startbild
- [ ] Anmeldebildschirm SilentSDDM mit deutschen Hilfetexten
- [ ] Arbeitsfläche: dunkle Leiste, Gipfel-Startknopf, Plastik-Fensterrahmen
- [ ] Kein „CachyOS Hello“
- [ ] Terminal begrüßt mit Gipfel-Logo und „OS: MikOS“
- [ ] `mikos-info`: Systemkennung MikOS
- [ ] `mikos-info`: genau ein Bootmenü-Eintrag „MikOS“, kein „CachyOS“
- [ ] `mikos-info`: Snapshots im Bootmenü 5
- [ ] Info-Center: „MikOS“ mit Gipfel-Logo
- [ ] OnlyOffice, Helium und FreeCAD im Startmenü
- [ ] Orca Slicer erscheint einige Minuten nach dem ersten Start

Nach `sudo pacman -Syu` und Neustart:
- [ ] System startet normal und heißt weiter MikOS
- [ ] Im Limine-Menü gibt es Snapshot-Einträge
- [ ] Kein zweiter Eintrag „CachyOS“ entstanden

### F. Notebook (erst nach bestandenem Abschnitt E)
- [ ] `mikos-update` läuft ohne Fehler durch
- [ ] `mikos-info` zeigt die Paketquelle github.com/erebus04/mikos-repo
- [ ] `mikos-info` zeigt die Systemkennung MikOS
- [ ] `sudo mikos-apply`: keine Warnung bei „Systemkennung und Bootmenü“
- [ ] Nach dem Neustart: Limine-Eintrag „MikOS“, System startet normal

### Auffälligkeiten

