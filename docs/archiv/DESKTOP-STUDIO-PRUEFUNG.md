# Desktop Studio: Durchsicht des Codes (13.12.2026)

Anlass: Mikes Bitte, den Code der App genau auf Fehler und Verbesserungen durchzusehen.
Stand: Zweig `arch`, Fassung 0.19.3 → 0.19.4.

## Was geprüft wurde

| Prüfung | Umfang | Ergebnis |
|---|---|---|
| Tests der Logik (`cargo test`, core) | 133 Tests | alle bestanden |
| clippy mit strengeren Regeln (unwrap, Index, Ausschnitte) | core, ohne Tests: 73 Stellen | stichprobenweise gelesen, alle abgesichert; kein Fehler gefunden |
| shellcheck | alle Skripte in helper/, bin/, iso/ | nur Stilhinweise (`A && B \|\| C`) |
| qmllint | alle QML-Seiten | keine Fehler |
| Gelesen: `helper/system-aendern` | fast vollständig | sorgfältig; kein Fehler gefunden |
| Gelesen: Brücke App ↔ Oberfläche (`app/src/system.rs`, `backend.rs`, `main.rs`, `Main.qml`) | vollständig | drei Befunde, siehe unten |
| Selbsttest mit den Daten von Mikes Notebook | Maßstab 1 / 1,5 / 2, mehrere Fenstergrößen (CI-Probe) | Seiten bauen sich auf; Absturz beim Beenden gefunden |

Nicht geprüft: die übrigen Seiten der Brücke (`themes.rs`, `layouts.rs`, `profiles.rs`,
`wallpapers.rs`, `printers.rs`, `vela.rs`) Zeile für Zeile – dort nur clippy, Tests und Selbsttest.
Auf echter Hardware prüft nur Mike.

## Gefunden und behoben (0.19.4)

1. **Absturz beim Beenden (Rückgabe 139).** Nach dem Ende der Ereignisschleife rief `main`
   `process::exit` auf, ohne Oberfläche und Anwendung vorher abzubauen. Die Abschlussroutinen von
   Qt liefen, während die QML-Oberfläche noch bestand. In der Probe stürzte das Programm so in 7 von
   10 Läufen beim Beenden ab (bei Maßstab 1,5 und 2 immer, bei 1 gelegentlich); unter gdb nie.
   Jetzt: erst `engine`, dann `app` abbauen, dann beenden. Nachgeprüft mit dem gebauten Paket
   0.19.4.r94: dieselbe Probe, 10 von 10 Läufen enden sauber (Rückgabe 0). Auf dem Notebook hätte das beim
   Schließen des Fensters Absturzmeldungen (DrKonqi) geben können.
2. **Ein Fehler in einem Arbeitsfaden ließ die Seite ewig „lädt“ anzeigen.** Neu: `app/src/crash.rs`
   merkt sich die Meldung, `Main.qml` zeigt unten einen Fehlerbalken mit dem Text.
3. **Dieselbe Falle wie beim Einfrieren der Systemseite** (Karte übernimmt die Wunschbreite ihres
   Inhalts) steckte noch in den Kartenrastern von Profil, Layout (2×), Theme und Übersicht. Dort
   trat sie nicht auf, weil kein `Flow` darin liegt; die Karten haben jetzt trotzdem eine feste
   Wunschbreite.
4. **Systemseite baute sich bei jedem Einlesen neu auf**, auch wenn sich nichts geändert hatte.
   Jetzt wird der Stand nur gesetzt, wenn er sich unterscheidet.
5. **Paketbau prüft zusätzlich mit den Daten des Notebooks** (`testdata/system-notebook.sh`):
   11 Regeln „eingerichtet“, Bootmenü „linux, linux-lts“, keine verwaisten Pakete, Selbsttest.

## Umgesetzt in 0.20.0 (13.12., auf Mikes Wort)

- **Seiten bleiben bestehen:** `Main.qml` legt jede Seite einmal an (`livePages`, Elternteil
  `pageHolder`, damit Kirigami sie beim Leeren der Seitenreihe nicht löscht). Der Selbsttest prüft es
  („Selbsttest Seiten: bleiben erhalten (9)“).
- **Seltener neu einlesen:** System, Drucker und Vela (`costlyRefresh`) lesen beim Wiederkommen und
  beim Aktivieren des Fensters nur neu ein, wenn ihr Stand älter als 30 Sekunden ist; die übrigen
  Seiten (nur Dateien) wie bisher sofort.
- **Fingerabdruck für sudo:** `pam_fprintd.so timeout=10`. Berichtigung zum Vorschlag unten:
  pam_fprintd wartet nicht endlos, sondern von sich aus 30 Sekunden (Handbuchseite pam_fprintd(8)).
  Neue Einträge bekommen die Grenze gleich; bestehende zieht `mikos-apply` nach.
- **multilib** als zweite Quelle unter „Paketquellen“ (Quelle von Arch selbst, kein Schlüssel nötig).
- **Firewall (ufw), fwupd, 7zip** hängen an mikos-desktop; `mikos-apply` schaltet die Firewall
  einmal ein (eingehend gesperrt, ausgehend erlaubt) und lässt sie danach, wie sie eingestellt ist.

## Verbesserungen – Stand vor 0.20.0 (zur Nachvollziehbarkeit)

- **Seiten am Leben lassen.** `openPage` verwirft die Seite bei jedem Wechsel und baut sie neu;
  Auswahl und Rollposition gehen verloren, die Systemseite liest neu ein. Besser: Seiten einmal
  anlegen und nur umschalten.
- **Neu einlesen beim Aktivieren des Fensters** (`onActiveChanged`) trifft jede Seite; die
  Systemseite ruft dabei zweimal ein Werkzeug über pkexec auf. Besser: nur, wenn das letzte
  Einlesen älter als z. B. 30 Sekunden ist.
- **Kataloge (Themes, Layouts, Profile) werden im Oberflächen-Faden gelesen.** Bisher nur Dateien,
  daher schnell; bei vielen Einträgen besser im Arbeitsfaden wie die Systemseite.
- **Fingerabdruck für sudo ohne Zeitgrenze:** Ist der Deckel zu (Notebook am Monitor), wartet sudo
  auf den Finger. Eine Grenze in der PAM-Zeile (`pam_fprintd.so` mit `timeout=`/`max-tries=`) wäre
  sinnvoll; die genauen Optionen sind noch nicht am Gerät geprüft.
- **„Close Sidebar“** stammt aus Kirigami selbst und ist dort nicht übersetzt; geringe Bedeutung.
- Warnungen von Kirigami auf der Info-Seite (`AboutItem`, Bindungsschleife `implicitHeight`):
  stammen aus Kirigami, nicht aus unserem Code; ohne Wirkung auf die Anzeige.
