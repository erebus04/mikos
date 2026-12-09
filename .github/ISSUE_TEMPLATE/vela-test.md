---
name: Vela-Test
about: Protokoll eines Tests von Vela auf MikOS – Checkliste zum Abhaken
title: "Vela-Test vom TT.MM.JJJJ"
---

Anleitung zu jedem Abschnitt: [docs/VELA-TEST.md](https://github.com/erebus04/mikos/blob/main/docs/VELA-TEST.md)

**Paket:** (Ausgabe von `pacman -Q mikos-vela`)
**Rechner / Grafik:** 

Nach „Create“ lassen sich die Kästchen anklicken. Stimmt etwas nicht: Kästchen leer lassen und
unter dem Punkt eine Zeile dazuschreiben (Stift-Symbol oben rechts) oder unten kommentieren.

### A. Voraussetzungen
- [ ] `pacman -Sl mikos` zeigt `mikos-vela`
- [ ] CPU: `x86-64-v3 (supported, searched)`
- [ ] Grafik: `apiVersion` 1.4 oder höher

### B. Installieren
- [ ] `sudo pacman -Syu mikos-vela` läuft ohne Fehler durch
- [ ] `cat /usr/share/doc/mikos-vela/STAND` nennt den Stand und den Branch `i18n-de`

### C. Anmelden
- [ ] An der Anmeldung gibt es die Sitzung „Vela“
- [ ] Anmeldung klappt, die Arbeitsfläche von Vela erscheint
- [ ] Frage nach dem Passwortspeicher beantwortet (KWallet)

### D. Deutsche Übersetzung
- [ ] Leiste, Startmenü, Schnelleinstellungen und Benachrichtigungen sind deutsch
- [ ] Einstellungen: alle Seiten geöffnet, deutsch
- [ ] Dateien: Menüs, Kontextmenü und Dialoge deutsch
- [ ] Sperrbildschirm und Passwortabfrage deutsch
- [ ] Nichts abgeschnitten oder überlappend

Englisch geblieben / schief übersetzt (Ort und Text):

### E. Alltag
- [ ] Programme starten (Browser, Konsole, ein KDE-Programm)
- [ ] Fenster verschieben, andocken, wechseln
- [ ] Ton
- [ ] WLAN/Netzwerk
- [ ] Externer Bildschirm (falls vorhanden)
- [ ] Helligkeit und Akku-Anzeige
- [ ] Sperren und entsperren
- [ ] Bereitschaft und wieder aufwecken
- [ ] Abmelden und herunterfahren

### F. Zurück zu Plasma
- [ ] Anmeldung mit Plasma klappt, Plasma sieht aus wie vorher

### Aufgefallen

