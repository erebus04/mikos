---
name: Desktop Studio 0.21 testen (Zentrale mit Reitern)
about: Checkliste für die neue Oberfläche und die Neuerungen vom 13.12.2026
title: "Test Desktop Studio 0.21"
labels: test
---

Vorher: `sudo pacman -Syu`, dann `sudo mikos-apply`. Fassung prüfen: `desktop-studio --version` → 0.21.x

## mikos-apply
- [ ] Schritt „Softwareverwaltung“: Discover und plasma-meta entfernt (oder schon weg)
- [ ] Schritt „Fingerabdruck für sudo: Zeitgrenze“: meldet 10 Sekunden oder „gesetzt“
- [ ] Schritt „Firewall (ufw)“: meldet „eingeschaltet“; `sudo ufw status` zeigt „Status: active“
- [ ] Zusammenfassung ohne Warnungen

## Nach dem Einschalten der Firewall
- [ ] Internet, WLAN und Bluetooth gehen wie vorher
- [ ] Drucker (Brother im Netz) druckt, wird in „Drucker“ gefunden
- [ ] Systemeinstellungen › Firewall zeigt ufw als eingeschaltet

## Fingerabdruck
- [ ] `sudo true` mit Finger klappt
- [ ] Ohne Finger kommt nach etwa 10 Sekunden die Passwortfrage

## Oberfläche
- [ ] App startet auf „Start“; oben Reiter Start · Aussehen · System · Drucker · Vela · Info
- [ ] Oben rechts: „System in Ordnung“ (oder Hinweise) und der Knopf „Aktualisierungen“
- [ ] Start: vier Kacheln mit sinnvollen Werten (System, Aktualisierungen, Snapshots, Aufräumen)
- [ ] Ein Klick auf eine Kachel öffnet den passenden Reiter und Unterreiter
- [ ] „Mein Desktop“ zeigt Wallpaper, Layout, Theme; „Anpassen“ führt zu Aussehen
- [ ] „Einrichten“: Hardware erledigt, Knöpfe führen an die richtige Stelle
- [ ] Aussehen: Unterreiter Mein Desktop, Wallpaper, Layout, Theme, Profile – alle öffnen sich
- [ ] System: Unterreiter Kernel & Start, Hardware, Aktualisierungen, Paketquellen, Aufräumen
- [ ] Wechsel zwischen Reitern ist sofort da; Auswahl und Rollposition bleiben erhalten
- [ ] Fenster schmal ziehen und maximieren (auch am Ultrawide): nichts abgeschnitten, kein Einfrieren
- [ ] Fenster schließen: keine Absturzmeldung

## Neue Funktionen
- [ ] System › Paketquellen: „multilib“ steht als zweite Quelle da (Einbinden nur, wenn gewünscht)
- [ ] System › Aktualisierungen: Suchen klappt; danach zeigt der Knopf oben die Zahl

## Reiter Software (ab 0.22)
Vorher einmal `sudo mikos-apply` (lädt die App-Daten von Flathub).
- [ ] Reiter „Software“ öffnet sich; nach kurzer Zeit erscheinen Kategorien und „Empfohlen von MikOS“
- [ ] Apps haben Symbole (nicht nur Buchstaben)
- [ ] Suche „videoschnitt“ findet Kdenlive; Suche „firefox“ findet Firefox
- [ ] Filter Arch / MikOS / Flathub / Installiert wirken
- [ ] Kategorie anklicken: sie ist markiert, alle Kacheln bleiben sichtbar; zweiter Klick hebt die Wahl auf
- [ ] App öffnen (auch weit unten in der Liste): „Zurück“ steht oben auf der Seite und in der Titelzeile; Esc geht auch; die Liste steht danach an derselben Stelle
- [ ] In der Liste steht bei jeder App die Fassung (und von welcher Quelle)
- [ ] App anklicken: Beschreibung, Bildschirmfotos, Quelle wählbar (Arch oder Flathub), je Quelle mit Fassung
- [ ] Zwei Apps vormerken (eine von Arch, eine von Flathub): Warteschlange zeigt, was geschieht
- [ ] „Installieren“: eine Passwortabfrage, Ausgabe läuft mit, am Ende Erfolgsmeldung; beide Apps im Startmenü
- [ ] Unterreiter „Installiert“ zeigt die Apps; eine davon entfernen klappt
- [ ] `desktop-studio --software steam` nennt „braucht multilib“ bzw. nach dem Einbinden „Arch“

## Was auffällt
<!-- Fotos oder Text -->
